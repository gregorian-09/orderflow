//! Snapshot and complete retained replay with a single publication boundary.
//!
//! Key declarations and helpers are `ReplayObservation`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery` beside `storage`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::{ItchBufferedOrderBookRecovery, ItchBufferedRecoveryError};
use crate::{itch::decode_itch5, ItchGlimpseOrderSnapshot, ItchOrderBookRecovery};

pub(crate) enum ReplayObservation<'a> {
    Snapshot(&'a crate::ItchOrderBook),
    Message {
        sequence: u64,
        payload: &'a [u8],
        decision: crate::ItchOrderBookRecoveryDecision,
    },
}

impl ItchBufferedOrderBookRecovery {
    /// Installs a sealed snapshot and replays all retained payloads atomically.
    ///
    /// A caller-owned, disposable coordinator supplies the second fixed-capacity
    /// order table. It must match this owner's sequence domain, order capacity,
    /// and retained-message limit. No allocation, payload copying, sorting, or
    /// socket I/O occurs here. Covered entries are discarded in arrival order;
    /// every newer entry must extend the accepted boundary by exactly one.
    ///
    /// Success swaps the complete `Live` book into this owner and clears its
    /// retained queue. Scratch then contains the previous coordinator. Failure
    /// preserves this owner's book, readiness, sequence, pending count, queue,
    /// and capacity, and preserves the snapshot. Scratch is workspace: its
    /// contents are unspecified after failure and may be reused on a retry.
    ///
    /// The caller must verify snapshot/session provenance and metadata, enforce
    /// deadlines/cancellation, and authorize publication. This operation alone
    /// does not own a recovery service or establish those external guarantees.
    ///
    /// # Errors
    /// Rejects incompatible scratch, an unsealed snapshot, invalid recovery
    /// lifecycle, invalid snapshot orders, a replay gap, or an incremental book
    /// error. No successful replay prefix reaches this owner on any error.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{ItchBufferedOrderBookRecovery, ItchGlimpseOrderSnapshot,
    ///     ItchOrderBookRecovery, RecoveryState, SequenceDomain};
    /// let mut owner = ItchBufferedOrderBookRecovery::new(
    ///     SequenceDomain::Channel, 8, 4, 256)?;
    /// let mut scratch = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4)?;
    /// let mut snapshot = ItchGlimpseOrderSnapshot::new(8)?;
    /// snapshot.push_payload(b"G00000000000000000010")?;
    /// owner.install_snapshot_replay(&snapshot, &mut scratch)?;
    /// assert_eq!(owner.recovery().state(), RecoveryState::Live);
    /// assert_eq!(owner.recovery().last_sequence(), Some(10));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn install_snapshot_replay(
        &mut self,
        snapshot: &ItchGlimpseOrderSnapshot,
        scratch: &mut ItchOrderBookRecovery,
    ) -> Result<(), ItchBufferedRecoveryError> {
        self.install_snapshot_replay_with(snapshot, scratch, |_| Ok(()))
    }

    /// Observes tentative baseline/messages before destination publication.
    /// Observer effects must stay private: a later replay error preserves this
    /// owner but does not roll back the observer's disposable workspace.
    pub(crate) fn install_snapshot_replay_with<E, F>(
        &mut self,
        snapshot: &ItchGlimpseOrderSnapshot,
        scratch: &mut ItchOrderBookRecovery,
        mut observe: F,
    ) -> Result<(), E>
    where
        E: From<ItchBufferedRecoveryError>,
        F: FnMut(ReplayObservation<'_>) -> Result<(), E>,
    {
        if scratch.domain() != self.recovery.domain()
            || scratch.order_book().capacity() != self.recovery.order_book().capacity()
            || scratch.max_buffered_incrementals() != self.recovery.max_buffered_incrementals()
        {
            return Err(ItchBufferedRecoveryError::IncompatibleReplayScratch.into());
        }
        scratch.stage_recovery_from(&self.recovery);
        snapshot
            .install_into(scratch)
            .map_err(ItchBufferedRecoveryError::Snapshot)?;
        observe(ReplayObservation::Snapshot(scratch.order_book()))?;
        for (sequence, payload) in self.payloads.iter() {
            if scratch.last_sequence().is_some_and(|last| sequence <= last) {
                scratch
                    .discard_replayed(sequence)
                    .map_err(ItchBufferedRecoveryError::Recovery)?;
                continue;
            }
            if scratch.next_expected() != Some(sequence) {
                return Err(ItchBufferedRecoveryError::ReplayNotContiguous {
                    expected: scratch.next_expected(),
                    received: sequence,
                }
                .into());
            }
            let message = decode_itch5(payload).map_err(ItchBufferedRecoveryError::Decode)?;
            let decision = scratch
                .observe_message(sequence, &message)
                .map_err(ItchBufferedRecoveryError::Recovery)?;
            observe(ReplayObservation::Message {
                sequence,
                payload,
                decision,
            })?;
        }
        scratch
            .complete_replay()
            .map_err(ItchBufferedRecoveryError::Recovery)?;
        std::mem::swap(&mut self.recovery, scratch);
        self.payloads.reset();
        Ok(())
    }
}
