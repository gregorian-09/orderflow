//! Candidate-only decoded entry application; no live state is exposed to callbacks.
//!
//! Key declarations and helpers are `Progress`, `Mode`, `CmeMdpPacketApplication`. The file is
//! grouped under `crates/of_adapters/src/venues/cme/cme_buffered` beside `contracts`, `replay`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::{CmeMdpMbpEntry, CmeMdpMbpRecoveryDecision};

#[derive(Clone, Copy, Default)]
pub(super) struct Progress {
    pub(super) rpt_seq: u32,
    pub(super) time: u64,
    pub(super) snapshot_sequence: Option<u32>,
    pub(super) boundary_time: Option<u64>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Live,
    Capture,
    Replay,
}

/// Borrowed candidate transaction supplied to a statically dispatched packet decoder.
///
/// Decode every applicable MBP row into [`Self::observe_entry`] before returning
/// `Ok(())`. The owner publishes candidates only after complete acceptance.
/// Callbacks must be deterministic/idempotent and avoid external publication:
/// recovery invokes them for capture validation and again for newer replay rows.
/// External callback effects cannot be rolled back by this owner.
pub struct CmeMdpPacketApplication<'a, const CAPACITY: usize> {
    pub(super) sessions: &'a mut [CmeMdpMbpRecoverySession<CAPACITY>],
    pub(super) progress: &'a mut [Progress],
    pub(super) sequence: u32,
    pub(super) mode: Mode,
    pub(super) error: Option<CmeMdpBufferedError>,
}
impl<const CAPACITY: usize> CmeMdpPacketApplication<'_, CAPACITY> {
    /// Reports whether this transaction owns the instrument's book.
    /// A full-channel decoder can explicitly skip out-of-scope rows without
    /// duplicating the registered symbol set or borrowing the parent owner.
    pub fn contains_instrument(&self, security_id: i32) -> bool {
        self.sessions
            .binary_search_by_key(&security_id, |s| s.security_id())
            .is_ok()
    }

    /// Applies one validated decoded row to the private packet/recovery candidate.
    /// Snapshot-covered and duplicate rows are explicitly classified, never
    /// reapplied. Packet-boundary snapshot time checks use the last instrument
    /// row from the capture pass rather than requiring every earlier row to match.
    ///
    /// # Errors
    /// Unknown instruments, invalid rows/books, instrument gaps or rejected
    /// recovery decisions fail the transaction. Committed owner state is untouched;
    /// callers must propagate any error instead of treating a partial decode as accepted.
    /// A checked-entry error poisons the transaction, so swallowing it cannot commit.
    pub fn observe_entry(
        &mut self,
        entry: CmeMdpMbpEntry,
        transact_time_ns: u64,
    ) -> Result<CmeMdpBufferedEntryOutcome, CmeMdpBufferedError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let result = self.observe_entry_impl(entry, transact_time_ns);
        if let Err(error) = result {
            self.error = Some(error);
        }
        result
    }

    fn observe_entry_impl(
        &mut self,
        entry: CmeMdpMbpEntry,
        transact_time_ns: u64,
    ) -> Result<CmeMdpBufferedEntryOutcome, CmeMdpBufferedError> {
        use CmeMdpBufferedEntryOutcome as Outcome;
        let update = entry.into_update()?;
        let index = self
            .sessions
            .binary_search_by_key(&entry.security_id, |s| s.security_id())
            .map_err(|_| CmeMdpBufferedError::UnknownInstrument(entry.security_id))?;
        let progress = &mut self.progress[index];
        let session = &mut self.sessions[index];
        if self.mode == Mode::Capture {
            let decision = session.observe_incremental(
                self.sequence,
                entry.rpt_seq,
                transact_time_ns,
                update,
            )?;
            if !matches!(
                decision.recovery_decision(),
                CmeMdpMbpRecoveryDecision::Buffered { .. }
            ) {
                return Err(CmeMdpBufferedError::ApplicationNotAccepted);
            }
            if progress.snapshot_sequence == Some(self.sequence) {
                progress.boundary_time = Some(transact_time_ns);
            }
            return Ok(Outcome::Buffered);
        }
        if self.mode == Mode::Replay
            && progress
                .snapshot_sequence
                .is_some_and(|anchor| self.sequence <= anchor)
        {
            return Ok(Outcome::SnapshotCovered);
        }
        let expected = progress.rpt_seq.checked_add(1);
        if expected.is_none() {
            return Err(CmeMdpBufferedError::InstrumentGap {
                security_id: entry.security_id,
                expected,
                received: entry.rpt_seq,
            });
        }
        if entry.rpt_seq <= progress.rpt_seq {
            return Ok(Outcome::Duplicate);
        }
        if expected != Some(entry.rpt_seq) {
            return Err(CmeMdpBufferedError::InstrumentGap {
                security_id: entry.security_id,
                expected,
                received: entry.rpt_seq,
            });
        }
        let result = if self.mode == Mode::Live {
            session.observe_incremental(self.sequence, entry.rpt_seq, transact_time_ns, update)?
        } else {
            session.observe_replay_incremental(
                self.sequence,
                entry.rpt_seq,
                transact_time_ns,
                update,
            )?
        };
        if !result.is_applied() {
            return Err(CmeMdpBufferedError::ApplicationNotAccepted);
        }
        progress.rpt_seq = entry.rpt_seq;
        progress.time = transact_time_ns;
        Ok(Outcome::Applied)
    }

    pub(super) fn finish(&mut self) -> Result<(), CmeMdpBufferedError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if self.mode != Mode::Replay {
            for session in self.sessions.iter_mut() {
                session.observe_channel_progress(self.sequence)?;
            }
        }
        Ok(())
    }
}
