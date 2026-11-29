//! Bounded raw retention and live per-poll candidate staging.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service` beside `contracts`, `controller`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use BinanceSnapshotError as Error;
use BinanceSnapshotState as State;

impl BinanceSnapshotAdapter {
    pub(super) fn process_text(&mut self, payload: &str, received: u64) -> Result<(), Error> {
        let Some(delta) = depth::delta(payload, self.policy.payload)? else {
            if self.strict_trades {
                return self.process_strict_trade(payload, received);
            }
            let dropped = self.inner.dropped_events;
            self.inner.process_raw_message(payload, received);
            if self.inner.dropped_events != dropped {
                return Err(Error::Capacity);
            }
            return Ok(());
        };
        self.inner.last_message_at = Some(Instant::now());
        self.inner.messages_received = self.inner.messages_received.saturating_add(1);
        let Some(index) = self
            .slots
            .iter()
            .position(|slot| slot.symbol.symbol == delta.symbol)
        else {
            return Ok(());
        };
        if self.slots[index].state == State::Failed {
            return Ok(());
        }
        if delta.first > delta.last {
            self.fail_symbol(index, Error::Depth(BinanceDepthError::InvalidRange));
            return Ok(());
        }
        self.retain(index, payload, delta.first, received)?;
        self.inner.last_market_data_at = Some(Instant::now());
        if self.slots[index].state == State::Ready {
            let base = self.slots[index].candidate.take().or_else(|| {
                self.inner
                    .depth_recovery_candidate(&self.slots[index].symbol)
            });
            let Some(base) = base else {
                return Err(Error::Depth(BinanceDepthError::SnapshotRequired));
            };
            match base.updated(delta, self.policy.levels, received) {
                Ok(Some(candidate)) => self.slots[index].candidate = Some(candidate),
                Ok(None) => self.slots[index].candidate = Some(base),
                Err(BinanceDepthError::SequenceGap) => self.begin_gap(index)?,
                Err(error) => self.fail_symbol(index, Error::Depth(error)),
            }
        } else {
            self.slots[index].first.get_or_insert(delta.first);
            self.slots[index].needs_replay = self.slots[index].snapshot.is_some();
        }
        Ok(())
    }

    fn retain(
        &mut self,
        index: usize,
        payload: &str,
        first: u64,
        received: u64,
    ) -> Result<(), Error> {
        if self.records.len() == self.policy.messages
            || payload.len() > self.policy.bytes - self.bytes
        {
            return Err(Error::Capacity);
        }
        let payload = copy_text(payload)?;
        self.bytes += payload.len();
        self.records.push(Retained {
            id: self.slots[index].id,
            payload,
            first,
            received,
        });
        Ok(())
    }

    pub(super) fn begin_gap(&mut self, index: usize) -> Result<(), Error> {
        self.readiness.revoke_symbol(&self.slots[index].symbol);
        let old = self.slots[index].id;
        let id = self.next_generation()?;
        let mut replacement = Slot::new(
            self.slots[index].symbol.clone(),
            id,
            Instant::now(),
            self.policy,
        );
        for record in &mut self.records {
            if record.id == old {
                record.id = id;
                replacement.first.get_or_insert(record.first);
            }
        }
        self.inner.invalidate_reconciled_book(&replacement.symbol);
        self.inner.gap_count = self.inner.gap_count.saturating_add(1);
        self.slots[index] = replacement;
        Ok(())
    }

    pub(super) fn commit_live(&mut self, index: usize) {
        let Some(candidate) = self.slots[index].candidate.take() else {
            return;
        };
        let symbol = &self.slots[index].symbol;
        let depth = usize::from(self.inner.subscribed[symbol]);
        match self.inner.commit_depth_book(symbol, candidate, depth) {
            Ok(()) => self.clear_capture(index),
            Err(error) => self.fail_symbol(index, Error::Depth(error)),
        }
    }
}
