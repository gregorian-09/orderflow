//! Capture, worker scheduling and symbol-scoped candidate publication.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::transport::TransportErrorKind;
use BinanceSnapshotError as Error;
use BinanceSnapshotState as State;

impl BinanceSnapshotAdapter {
    pub(super) fn advance(&mut self) -> Result<(), Error> {
        self.collect_input()?;
        self.complete_fetch()?;
        let mut batch = std::mem::take(&mut self.inbound);
        let result = batch
            .iter()
            .try_for_each(|message| self.process_text(&message.payload, message.received));
        if result.is_err() {
            self.readiness.revoke_all();
        }
        batch.clear();
        self.inbound = batch;
        result?;
        self.expire_slots()?;
        // No global fallible work follows candidate publication. In particular,
        // thread creation/endpoint ownership failures happen before any book commits.
        self.schedule_fetch()?;
        for index in 0..self.slots.len() {
            if self.slots[index].state == State::Ready {
                self.commit_live(index);
            } else if self.slots[index].needs_replay {
                self.replay(index);
            }
        }
        if self.slots.iter().all(|slot| slot.state == State::Ready) {
            self.last_error = None;
        }
        Ok(())
    }

    fn collect_input(&mut self) -> Result<(), Error> {
        self.inbound.clear();
        let mut bytes = 0usize;
        for _ in 0..self.policy.ingress {
            let result = match &mut self.inner.transport {
                BinanceTransport::Mock => break,
                BinanceTransport::Live(socket) => socket.recv_text(),
            };
            match result {
                Ok(Some(payload)) => {
                    bytes = bytes
                        .checked_add(payload.len())
                        .filter(|bytes| *bytes <= self.policy.bytes)
                        .ok_or(Error::Capacity)?;
                    if payload.len() > self.policy.payload {
                        return Err(Error::Depth(BinanceDepthError::PayloadCapacity));
                    }
                    self.inbound.push(Inbound {
                        payload,
                        received: BinanceAdapter::now_ns(),
                    });
                }
                Ok(None) => break,
                Err(_) => {
                    self.connection_lost()?;
                    return Err(Error::WebSocket);
                }
            }
        }
        Ok(())
    }

    fn complete_fetch(&mut self) -> Result<(), Error> {
        let Some(fetch) = &mut self.fetch else {
            return Ok(());
        };
        let Some((endpoint, response)) = fetch.complete()? else {
            return Ok(());
        };
        let id = fetch.id;
        self.fetch.take();
        self.endpoint = Some(endpoint);
        let Some(index) = self
            .slots
            .iter()
            .position(|slot| slot.id == id && slot.state == State::Fetching)
        else {
            return Ok(());
        };
        if Instant::now() >= self.slots[index].deadline {
            self.fail_symbol(index, Error::TimedOut);
            return Ok(());
        }
        match response {
            Ok(response) => self.http_response(index, response),
            Err(error)
                if error
                    .transport_error()
                    .is_some_and(|error| error.kind() == TransportErrorKind::FeatureDisabled) =>
            {
                self.fail_symbol(index, Error::Http(error))
            }
            Err(error) => self.retry(index, Error::Http(error), self.policy.retry_delay),
        }
        Ok(())
    }

    pub(super) fn schedule_fetch(&mut self) -> Result<(), Error> {
        if self.fetch.is_some() {
            return Ok(());
        }
        if self.rest_blocked {
            for index in 0..self.slots.len() {
                if matches!(
                    self.slots[index].state,
                    State::WaitingForStream | State::Retrying
                ) {
                    self.fail_symbol(index, Error::RetryAfter);
                }
            }
            return Ok(());
        }
        let now = Instant::now();
        if self.rest_not_before.is_some_and(|until| now < until) {
            return Ok(());
        }
        let selected = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| {
                matches!(slot.state, State::WaitingForStream | State::Retrying)
                    && slot.first.is_some()
                    && now >= slot.next_attempt
            })
            .min_by_key(|(_, slot)| slot.next_attempt)
            .map(|(index, _)| index);
        let Some(index) = selected else {
            return Ok(());
        };
        if self.slots[index].attempts >= self.policy.attempts {
            self.fail_symbol(index, Error::AttemptsExhausted);
            return Ok(());
        }
        let prepared = match worker::PreparedFetch::new(
            &self.slots[index].symbol.symbol,
            self.policy,
            self.slots[index].deadline,
        ) {
            Ok(prepared) => prepared,
            Err(error) => {
                self.fail_symbol(index, error);
                return Ok(());
            }
        };
        let endpoint = self.endpoint.take().ok_or(Error::Worker)?;
        let fetch = worker::Fetch::start(self.slots[index].id, endpoint, prepared)?;
        self.slots[index].attempts += 1;
        self.slots[index].state = State::Fetching;
        self.fetch = Some(fetch);
        Ok(())
    }

    pub(super) fn expire_slots(&mut self) -> Result<(), Error> {
        for index in 0..self.slots.len() {
            if !matches!(self.slots[index].state, State::Ready | State::Failed)
                && Instant::now() >= self.slots[index].deadline
            {
                self.readiness.revoke_symbol(&self.slots[index].symbol);
                self.cancel_for(self.slots[index].id)?;
                self.fail_symbol(index, Error::TimedOut);
            }
        }
        Ok(())
    }
    pub(super) fn fail_symbol(&mut self, index: usize, error: Error) {
        self.readiness.revoke_symbol(&self.slots[index].symbol);
        if !matches!(error, Error::AttemptsExhausted | Error::TimedOut) {
            self.slots[index].last_attempt_error = Some(error);
        }
        self.clear_capture(index);
        self.inner
            .invalidate_reconciled_book(&self.slots[index].symbol);
        self.slots[index].candidate = None;
        self.slots[index].needs_replay = false;
        self.slots[index].state = State::Failed;
        self.slots[index].last_error = Some(error);
    }
    pub(super) fn release_snapshot(&mut self, index: usize) {
        if let Some(snapshot) = self.slots[index].snapshot.take() {
            self.bytes -= snapshot.payload.len();
        }
    }
    pub(super) fn clear_capture(&mut self, index: usize) {
        self.release_snapshot(index);
        let id = self.slots[index].id;
        let mut freed = 0;
        self.records.retain(|record| {
            if record.id == id {
                freed += record.payload.len();
                false
            } else {
                true
            }
        });
        self.bytes -= freed;
    }
    pub(super) fn next_generation(&mut self) -> Result<u64, Error> {
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or(Error::GenerationExhausted)?;
        Ok(self.generation)
    }
    pub(super) fn cancel_for(&mut self, id: u64) -> Result<(), Error> {
        if self.fetch.as_ref().is_some_and(|fetch| fetch.id == id) {
            match self.fetch.take().expect("selected flight").cancel() {
                Ok(endpoint) => self.endpoint = Some(endpoint),
                Err(error) => {
                    self.fail_service(error);
                    return Err(error);
                }
            }
        }
        Ok(())
    }
    pub(super) fn reset_all(&mut self, now: Instant) -> Result<(), Error> {
        self.readiness.revoke_all();
        if let Some(fetch) = self.fetch.take() {
            self.endpoint = Some(fetch.cancel()?);
        }
        for index in 0..self.slots.len() {
            let id = self.next_generation()?;
            self.clear_capture(index);
            let symbol = self.slots[index].symbol.clone();
            self.inner.invalidate_reconciled_book(&symbol);
            self.slots[index] = Slot::new(symbol, id, now, self.policy);
        }
        Ok(())
    }
    pub(super) fn connection_lost(&mut self) -> Result<(), Error> {
        self.readiness.revoke_all();
        self.inner.connected = false;
        self.inner.websocket_policy.disconnected();
        self.reset_all(Instant::now())?;
        if self.inner.next_reconnect_at.is_none() {
            self.inner.schedule_reconnect();
        }
        self.last_error = Some(Error::WebSocket);
        Ok(())
    }
    pub(super) fn fail_service(&mut self, error: Error) {
        self.readiness.revoke_all();
        if let Some(fetch) = self.fetch.take() {
            if let Ok(endpoint) = fetch.cancel() {
                self.endpoint = Some(endpoint);
            }
        }
        self.inner.connected = false;
        self.inner.websocket_policy.disconnected();
        drop(std::mem::replace(
            &mut self.inner.transport,
            BinanceTransport::Mock,
        ));
        for index in 0..self.slots.len() {
            self.fail_symbol(index, error);
        }
        self.stopped = true;
        self.last_error = Some(error);
    }
}
