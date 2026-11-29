//! Shared generation deadline, bounded socket work, and atomic publication.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_service` beside `contracts`, `glimpse`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::{
    contracts::transport, glimpse::Glimpse, ItchRecoveryService, ItchServiceError as Error,
    ItchServiceState as State,
};
use crate::{
    moldupd64::{MoldUdp64Packet, MoldUdp64PacketKind, MoldUdp64Request},
    transport::{DatagramReceive, DatagramSend, TransportControl},
};
use std::time::Instant;

impl ItchRecoveryService {
    fn check(&self) -> Result<(), Error> {
        if self.cancellation.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if self.state == State::Closed {
            return Err(Error::Closed);
        }
        if let Some(control) = &self.control {
            control.remaining().map_err(transport)?;
        }
        Ok(())
    }
    pub(super) fn advance(
        &mut self,
        received_ns: u64,
        observer: &mut impl super::ServiceObserver,
    ) -> Result<(), Error> {
        self.check()?;
        let mut loss_observed = false;
        let mut contiguous = self.current.recovery().last_sequence();
        // One bounded read budget per socket prevents either lane starving the other.
        for recovery in [false, true] {
            for _ in 0..self.config.limits.work {
                self.check()?;
                let control = self.io_control()?;
                let socket = if recovery {
                    &mut self.recovery
                } else {
                    &mut self.live
                };
                let outcome = socket
                    .as_mut()
                    .ok_or(Error::Closed)?
                    .try_receive(&mut self.receive, &control)
                    .map_err(transport)?;
                let allowed = if recovery {
                    self.config.recovery_peer
                } else {
                    self.config.live_source
                };
                let (bytes, source) = match outcome {
                    DatagramReceive::Pending => break,
                    DatagramReceive::Data { bytes, source } => (bytes, source),
                    DatagramReceive::Oversized {
                        source: Some(source),
                        ..
                    } if source != allowed => continue,
                    DatagramReceive::Oversized { .. } => return Err(Error::Capacity),
                };
                if source != allowed || (recovery && self.requested.is_none()) {
                    continue;
                }
                let packet = MoldUdp64Packet::decode(&self.receive[..bytes], 65_534)
                    .map_err(|_| Error::Protocol)?;
                if packet.session() != self.config.glimpse.session {
                    return Err(Error::SessionMismatch);
                }
                if packet.kind() == MoldUdp64PacketKind::EndOfSession {
                    return Err(Error::Closed);
                }
                if recovery {
                    let Some((first, last)) = self.requested else {
                        continue;
                    };
                    if packet.kind() != MoldUdp64PacketKind::Data
                        || packet.first_sequence() < first
                        || packet.last_sequence().is_none_or(|end| end > last)
                    {
                        continue;
                    }
                }
                let high = packet
                    .last_sequence()
                    .or_else(|| packet.first_sequence().checked_sub(1));
                self.pending.admit(
                    &packet,
                    self.current.recovery().last_sequence(),
                    received_ns,
                    recovery,
                )?;
                if let Some(high) = high.filter(|_| !recovery) {
                    self.target = Some(self.target.map_or(high, |old| old.max(high)));
                }
                if self.state == State::Live && !loss_observed {
                    let anchor = contiguous.ok_or(Error::Book)?;
                    // MoldUDP64 assigns a contiguous range to each packet.
                    // Until the first hole, an endpoint suffices; do not rescan
                    // the retained replay buffer for every live packet.
                    if packet.first_sequence() > anchor.saturating_add(1) {
                        observer.unavailable();
                        loss_observed = true;
                    } else if let Some(high) = high {
                        contiguous = Some(anchor.max(high));
                    }
                }
            }
        }
        if self.state == State::Live {
            let anchor = self.current.recovery().last_sequence().ok_or(Error::Book)?;
            if self.pending.len() == 0 && self.target.is_none_or(|target| target <= anchor) {
                return Ok(());
            }
            self.begin_recovery()?;
            self.snapshot
                .capture_book(anchor, self.current.recovery().order_book())
                .map_err(|_| Error::Book)?;
            self.state = State::Retransmission;
        }
        if self.state == State::Snapshot {
            self.drive_glimpse()?;
        }
        if let Some(anchor) = self.snapshot.snapshot_sequence() {
            if anchor == u64::MAX {
                return Err(Error::Protocol);
            }
            if self
                .current
                .recovery()
                .last_sequence()
                .or(self.minimum_snapshot)
                .is_some_and(|last| anchor < last)
            {
                return Err(Error::Protocol);
            }
            if self
                .pending
                .missing(anchor, self.target.unwrap_or(anchor))
                .is_none()
            {
                return self.publish(anchor, received_ns, observer);
            }
            // A sealed GLIMPSE snapshot can still need missing incrementals.
            self.state = State::Retransmission;
            self.glimpse = None;
            self.drive_request(anchor)?;
        }
        self.check()
    }
    fn io_control(&self) -> Result<TransportControl, Error> {
        match &self.control {
            Some(control) => Ok(control.clone()),
            None => TransportControl::new(
                self.config.limits.attempt_timeout,
                self.cancellation.clone(),
            )
            .map_err(transport),
        }
    }
    fn begin_recovery(&mut self) -> Result<(), Error> {
        let now = Instant::now();
        self.deadline = now
            .checked_add(self.config.limits.timeout)
            .ok_or(Error::InvalidConfiguration)?;
        self.control = Some(TransportControl::at_deadline(
            self.deadline,
            self.cancellation.clone(),
        ));
        self.due = now;
        self.requests = 0;
        self.requested = None;
        self.attempts = 0;
        Ok(())
    }
    fn drive_request(&mut self, anchor: u64) -> Result<(), Error> {
        let now = Instant::now();
        if now < self.due {
            return Ok(());
        }
        if self.requests >= self.config.limits.requests {
            self.snapshot.reset();
            self.glimpse = None;
            self.state = State::Snapshot;
            self.due = now;
            return Ok(());
        }
        let Some((first, count)) = self.pending.missing(anchor, self.target.unwrap_or(anchor))
        else {
            return Ok(());
        };
        let mut request = [0u8; 20];
        let len = MoldUdp64Request::new(&self.config.glimpse.session, first, count)
            .and_then(|r| r.encode_into(&mut request))
            .map_err(|_| Error::Protocol)?;
        let control = self.io_control()?;
        match self
            .recovery
            .as_mut()
            .ok_or(Error::Closed)?
            .try_send_to(&request[..len], self.config.recovery_peer, &control)
            .map_err(transport)?
        {
            DatagramSend::Sent(_) => {
                self.requests += 1;
                self.requested = Some((first, first + u64::from(count) - 1));
                self.due = now
                    .checked_add(self.config.limits.retry_interval)
                    .ok_or(Error::InvalidConfiguration)?;
            }
            DatagramSend::Pending => {}
        }
        Ok(())
    }
    fn drive_glimpse(&mut self) -> Result<(), Error> {
        let now = Instant::now();
        if self.glimpse.as_ref().is_some_and(|g| now >= g.deadline()) {
            self.retry_glimpse()?;
        }
        if self.glimpse.is_none() && now >= self.due {
            if self.attempts >= self.config.limits.attempts {
                return Err(Error::RetryExhausted);
            }
            self.attempts += 1;
            let deadline = now
                .checked_add(self.config.limits.attempt_timeout)
                .ok_or(Error::InvalidConfiguration)?
                .min(self.deadline);
            let control = TransportControl::at_deadline(deadline, self.cancellation.clone());
            match Glimpse::connect(&self.config.glimpse, control, deadline) {
                Ok(glimpse) => self.glimpse = Some(glimpse),
                Err(Error::Transport | Error::TimedOut) => {
                    self.retry_glimpse()?;
                    return Ok(());
                }
                Err(error) => return Err(error),
            }
        }
        if let Some(glimpse) = &mut self.glimpse {
            match glimpse.poll(&mut self.snapshot, self.config.limits.work) {
                Ok(()) => {}
                Err(Error::Transport | Error::TimedOut) => self.retry_glimpse()?,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
    fn retry_glimpse(&mut self) -> Result<(), Error> {
        self.glimpse = None;
        self.snapshot.reset();
        self.check()?;
        if self.attempts >= self.config.limits.attempts {
            return Err(Error::RetryExhausted);
        }
        self.due = Instant::now()
            .checked_add(self.config.limits.retry_interval)
            .ok_or(Error::InvalidConfiguration)?;
        Ok(())
    }
    fn publish(
        &mut self,
        anchor: u64,
        received_ns: u64,
        observer: &mut impl super::ServiceObserver,
    ) -> Result<(), Error> {
        observer.begin(super::ServiceCommit {
            generation: self.generation,
            session: self.config.glimpse.session,
            previous: self
                .current
                .recovery()
                .last_sequence()
                .or(self.minimum_snapshot),
            snapshot: anchor,
            received_ns,
        })?;
        self.candidate.reset();
        for (seq, payload) in self.pending.iter().filter(|(seq, _)| *seq > anchor) {
            self.candidate
                .observe_payload(seq, payload)
                .map_err(|_| Error::Book)?;
        }
        self.candidate.install_snapshot_replay_with(
            &self.snapshot,
            &mut self.scratch,
            |observation| match observation {
                crate::itch_buffered_recovery::ReplayObservation::Snapshot(book) => {
                    observer.baseline(book)
                }
                crate::itch_buffered_recovery::ReplayObservation::Message {
                    sequence,
                    payload,
                    decision,
                } => {
                    let message = self.pending.provenance(sequence).ok_or(Error::Book)?;
                    let transition = match decision {
                        crate::ItchOrderBookRecoveryDecision::Applied { transition, .. } => {
                            transition
                        }
                        _ => return Err(Error::Book),
                    };
                    observer.message(message, payload, transition)
                }
            },
        )?;
        let sequence = self
            .candidate
            .recovery()
            .last_sequence()
            .ok_or(Error::Book)?;
        observer.book(self.candidate.recovery().order_book(), sequence)?;
        self.check()?;
        std::mem::swap(&mut self.current, &mut self.candidate);
        self.pending.reset();
        self.requested = None;
        self.glimpse = None;
        self.control = None;
        self.state = State::Live;
        Ok(())
    }
}
