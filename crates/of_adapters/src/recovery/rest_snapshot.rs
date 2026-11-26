//! Range-aware recovery for REST snapshots paired with incremental streams.
//!
//! The module deliberately stops at the transport boundary. It does not issue
//! HTTP requests, retain JSON, or own order-book payloads. A host supplies the
//! snapshot's final update identifier and feeds borrowed stream metadata into
//! this allocation-free coordinator.

use std::error::Error;
use std::fmt;

use crate::{
    RecoveryController, RecoveryDecision, RecoveryError, RecoveryState, SequenceDomain,
    SequenceObservation,
};

/// A validated inclusive range of provider update identifiers.
///
/// Many WebSocket feeds describe one update with a first identifier (`U`) and
/// a final identifier (`u`). The range is metadata only: it does not contain
/// the price levels or trades carried by the update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UpdateRange {
    first: u64,
    last: u64,
}

impl UpdateRange {
    /// Creates an inclusive update range.
    ///
    /// # Errors
    /// Returns [`UpdateRangeError::Reversed`] when `first` is greater than
    /// `last`. Rejecting this at the boundary prevents malformed provider
    /// metadata from reaching sequence or book state.
    pub const fn new(first: u64, last: u64) -> Result<Self, UpdateRangeError> {
        if first > last {
            return Err(UpdateRangeError::Reversed { first, last });
        }
        Ok(Self { first, last })
    }

    /// Returns the first update identifier in the inclusive range.
    pub const fn first(self) -> u64 {
        self.first
    }

    /// Returns the final update identifier in the inclusive range.
    pub const fn last(self) -> u64 {
        self.last
    }

    /// Returns whether `sequence` is represented by this range.
    pub const fn contains(self, sequence: u64) -> bool {
        sequence >= self.first && sequence <= self.last
    }
}

/// Validation failure for [`UpdateRange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UpdateRangeError {
    /// The provider reported a final identifier before its first identifier.
    Reversed {
        /// Reported first identifier.
        first: u64,
        /// Reported final identifier.
        last: u64,
    },
}

impl fmt::Display for UpdateRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reversed { first, last } => {
                write!(f, "update range is reversed: first={first}, last={last}")
            }
        }
    }
}

impl Error for UpdateRangeError {}

/// Failure raised while coordinating a REST snapshot with a stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RestSnapshotRecoveryError {
    /// The underlying scalar recovery controller rejected an operation.
    Recovery(RecoveryError),
    /// The snapshot is older than the first update retained from the stream.
    ///
    /// The host must fetch a newer snapshot. Installing the stale snapshot
    /// would make the first buffered update impossible to reconcile safely.
    SnapshotBehindFirstUpdate {
        /// Final identifier represented by the snapshot.
        snapshot_last_update_id: u64,
        /// First identifier in the first retained stream update.
        first_buffered_update_id: u64,
    },
    /// A retained update skipped the next identifier during replay.
    ///
    /// The host must discard the candidate recovery attempt and obtain a fresh
    /// snapshot. The coordinator does not advance its sequence boundary.
    ReplayGap {
        /// Next identifier required by the installed snapshot boundary.
        expected: u64,
        /// First identifier in the retained update.
        first: u64,
        /// Final identifier in the retained update.
        last: u64,
    },
}

impl fmt::Display for RestSnapshotRecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Recovery(error) => error.fmt(f),
            Self::SnapshotBehindFirstUpdate {
                snapshot_last_update_id,
                first_buffered_update_id,
            } => write!(
                f,
                "snapshot boundary {snapshot_last_update_id} is behind first buffered update {first_buffered_update_id}"
            ),
            Self::ReplayGap {
                expected,
                first,
                last,
            } => write!(
                f,
                "replay range {first}..={last} skips expected update {expected}"
            ),
        }
    }
}

impl Error for RestSnapshotRecoveryError {}

impl From<RecoveryError> for RestSnapshotRecoveryError {
    fn from(error: RecoveryError) -> Self {
        Self::Recovery(error)
    }
}

/// Result of admitting one range-based incremental update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RestSnapshotRecoveryDecision {
    /// The update must be retained by the caller until a snapshot is installed.
    Buffered {
        /// Range carried by the retained update.
        range: UpdateRange,
        /// Number of retained updates, including this update.
        buffered: usize,
    },
    /// The update can be applied to the canonical state.
    Applied {
        /// Range admitted as contiguous or overlapping the next expected id.
        range: UpdateRange,
        /// Scalar sequence observation for the range's final identifier.
        observation: SequenceObservation,
    },
    /// The snapshot already represents the complete update.
    Discarded {
        /// Range represented by the snapshot.
        range: UpdateRange,
        /// Final identifier represented by the installed snapshot.
        snapshot_last_update_id: u64,
    },
    /// The update is fully at or before the current live boundary.
    Duplicate {
        /// Repeated range.
        range: UpdateRange,
        /// Current accepted final identifier.
        last_update_id: u64,
    },
    /// The update is older than the current live boundary but is not equal to it.
    OutOfOrder {
        /// Older range.
        range: UpdateRange,
        /// Current accepted final identifier.
        last_update_id: u64,
    },
    /// The update skips the next expected identifier and recovery is required.
    Gap {
        /// Range that exposed the gap.
        range: UpdateRange,
        /// Next identifier required for continuity.
        expected: u64,
        /// Number of retained updates, including this update.
        buffered: usize,
    },
    /// The sequence domain cannot advance beyond its maximum value.
    Exhausted {
        /// Range observed after sequence exhaustion.
        range: UpdateRange,
        /// Last accepted identifier.
        last_update_id: u64,
    },
}

impl RestSnapshotRecoveryDecision {
    /// Returns whether the decision permits applying the update payload.
    pub const fn is_applied(self) -> bool {
        matches!(self, Self::Applied { .. })
    }

    /// Returns the update range carried by the decision.
    pub const fn range(self) -> UpdateRange {
        match self {
            Self::Buffered { range, .. }
            | Self::Applied { range, .. }
            | Self::Discarded { range, .. }
            | Self::Duplicate { range, .. }
            | Self::OutOfOrder { range, .. }
            | Self::Gap { range, .. }
            | Self::Exhausted { range, .. } => range,
        }
    }
}

/// Allocation-free coordinator for a REST snapshot and range-based stream.
///
/// The coordinator owns only identifiers and counters. The host owns HTTP,
/// authentication, TLS, decoded payloads, and the actual order book. Before a
/// snapshot is installed, `observe_incremental` records a bounded count so the
/// host can retain the corresponding payloads. After installation, the host
/// feeds those retained updates back through the same method in arrival order.
/// Ranges fully represented by the snapshot are explicitly discarded and still
/// decrement the replay barrier.
#[derive(Debug, Clone, Copy)]
pub struct RestSnapshotRecovery {
    recovery: RecoveryController,
    first_buffered_update_id: Option<u64>,
}

impl RestSnapshotRecovery {
    /// Creates a recovery coordinator for one sequence domain.
    pub const fn new(
        domain: SequenceDomain,
        max_buffered_incrementals: usize,
    ) -> Result<Self, RestSnapshotRecoveryError> {
        match RecoveryController::new(domain, max_buffered_incrementals) {
            Ok(recovery) => Ok(Self {
                recovery,
                first_buffered_update_id: None,
            }),
            Err(error) => Err(RestSnapshotRecoveryError::Recovery(error)),
        }
    }

    /// Returns the current recovery state.
    pub const fn state(&self) -> RecoveryState {
        self.recovery.state()
    }

    /// Returns the configured sequence domain.
    pub const fn domain(&self) -> SequenceDomain {
        self.recovery.domain()
    }

    /// Returns the last snapshot or incremental boundary accepted.
    pub const fn last_sequence(&self) -> Option<u64> {
        self.recovery.last_sequence()
    }

    /// Returns the next scalar identifier required for continuity.
    pub const fn next_expected(&self) -> Option<u64> {
        self.recovery.next_expected()
    }

    /// Returns the configured maximum number of retained incrementals.
    pub const fn max_buffered_incrementals(&self) -> usize {
        self.recovery.max_buffered_incrementals()
    }

    /// Returns the number of incrementals awaiting replay.
    pub const fn buffered_incrementals(&self) -> usize {
        self.recovery.buffered_incrementals()
    }

    /// Returns the first stream identifier retained before the snapshot.
    pub const fn first_buffered_update_id(&self) -> Option<u64> {
        self.first_buffered_update_id
    }

    /// Starts a stream that has no separate snapshot boundary.
    ///
    /// This method does not make a snapshot-based feed safe. It is intended
    /// for providers whose first delivered range is explicitly authoritative.
    /// The first range must be passed to [`Self::observe_live_range`] next.
    pub fn start_live(&mut self) -> Result<(), RestSnapshotRecoveryError> {
        self.recovery.start_live().map_err(Into::into)
    }

    /// Marks a known scalar boundary as live without installing a snapshot.
    pub fn mark_live(&mut self, last_sequence: u64) -> Result<(), RestSnapshotRecoveryError> {
        self.recovery.mark_live(last_sequence).map_err(Into::into)
    }

    /// Moves a detected gap back to the snapshot-waiting state.
    pub fn request_snapshot(&mut self) -> Result<(), RestSnapshotRecoveryError> {
        self.recovery.request_snapshot().map_err(Into::into)
    }

    /// Observes one range from a stream that requires REST snapshot recovery.
    ///
    /// Before a snapshot, the returned `Buffered` count tells the host how many
    /// payloads it must retain. After a snapshot, the host must first replay
    /// those retained payloads. A range fully represented by the snapshot is
    /// returned as `Discarded`; it must not be applied to the book.
    pub fn observe_incremental(
        &mut self,
        range: UpdateRange,
    ) -> Result<RestSnapshotRecoveryDecision, RestSnapshotRecoveryError> {
        if matches!(
            self.state(),
            RecoveryState::AwaitingSnapshot | RecoveryState::GapDetected
        ) {
            let decision = self.recovery.observe_range(range.first(), range.last())?;
            if let RecoveryDecision::Buffered { .. } = decision {
                self.first_buffered_update_id.get_or_insert(range.first());
            }
            return Ok(self.map_decision(range, decision));
        }

        if self.state() == RecoveryState::Replaying {
            let last = self
                .recovery
                .last_sequence()
                .ok_or(RestSnapshotRecoveryError::Recovery(
                    RecoveryError::InvalidTransition {
                        state: RecoveryState::Replaying,
                        operation: crate::RecoveryOperation::ObserveIncremental,
                    },
                ))?;
            if range.last() <= last {
                self.recovery.discard_replayed()?;
                return Ok(RestSnapshotRecoveryDecision::Discarded {
                    range,
                    snapshot_last_update_id: last,
                });
            }
            if let Some(expected) = self.recovery.next_expected() {
                if range.first() > expected {
                    return Err(RestSnapshotRecoveryError::ReplayGap {
                        expected,
                        first: range.first(),
                        last: range.last(),
                    });
                }
            }
        }

        let decision = self.recovery.observe_range(range.first(), range.last())?;
        Ok(self.map_decision(range, decision))
    }

    /// Observes one authoritative range on a stream without a separate snapshot.
    ///
    /// The first call starts the live boundary. Later calls accept a range when
    /// it overlaps or begins at the next expected identifier, and reject gaps
    /// through the same bounded recovery path as snapshot-backed streams.
    pub fn observe_live_range(
        &mut self,
        range: UpdateRange,
    ) -> Result<RestSnapshotRecoveryDecision, RestSnapshotRecoveryError> {
        if self.state() == RecoveryState::AwaitingSnapshot && self.buffered_incrementals() == 0 {
            self.start_live()?;
        }
        if self.state() == RecoveryState::Replaying {
            return Err(RestSnapshotRecoveryError::Recovery(
                RecoveryError::InvalidTransition {
                    state: RecoveryState::Replaying,
                    operation: crate::RecoveryOperation::ObserveIncremental,
                },
            ));
        }
        let decision = self.recovery.observe_range(range.first(), range.last())?;
        Ok(self.map_decision(range, decision))
    }

    /// Installs a verified REST snapshot boundary and starts replay.
    ///
    /// A snapshot older than the first retained stream update is rejected so
    /// the host can refetch it before mutating its canonical book.
    pub fn install_snapshot(
        &mut self,
        last_update_id: u64,
    ) -> Result<(), RestSnapshotRecoveryError> {
        if let Some(first_buffered_update_id) = self.first_buffered_update_id {
            if last_update_id < first_buffered_update_id {
                return Err(RestSnapshotRecoveryError::SnapshotBehindFirstUpdate {
                    snapshot_last_update_id: last_update_id,
                    first_buffered_update_id,
                });
            }
        }
        self.recovery.install_snapshot(last_update_id)?;
        Ok(())
    }

    /// Completes replay after every retained update was applied or discarded.
    pub fn complete_replay(&mut self) -> Result<(), RestSnapshotRecoveryError> {
        self.recovery.complete_replay()?;
        self.first_buffered_update_id = None;
        Ok(())
    }

    /// Resets the coordinator to its initial snapshot barrier.
    pub const fn reset(&mut self) {
        self.recovery.reset();
        self.first_buffered_update_id = None;
    }

    fn map_decision(
        &self,
        range: UpdateRange,
        decision: RecoveryDecision,
    ) -> RestSnapshotRecoveryDecision {
        match decision {
            RecoveryDecision::Applied(observation) => {
                RestSnapshotRecoveryDecision::Applied { range, observation }
            }
            RecoveryDecision::Buffered { buffered, .. } => {
                RestSnapshotRecoveryDecision::Buffered { range, buffered }
            }
            RecoveryDecision::Gap {
                expected, buffered, ..
            } => RestSnapshotRecoveryDecision::Gap {
                range,
                expected,
                buffered,
            },
            RecoveryDecision::Duplicate { last } => RestSnapshotRecoveryDecision::Duplicate {
                range,
                last_update_id: last,
            },
            RecoveryDecision::OutOfOrder { last, .. } => RestSnapshotRecoveryDecision::OutOfOrder {
                range,
                last_update_id: last,
            },
            RecoveryDecision::Exhausted { last, .. } => RestSnapshotRecoveryDecision::Exhausted {
                range,
                last_update_id: last,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(first: u64, last: u64) -> UpdateRange {
        UpdateRange::new(first, last).expect("valid range")
    }

    #[test]
    fn rejects_reversed_ranges() {
        assert_eq!(
            UpdateRange::new(10, 9),
            Err(UpdateRangeError::Reversed { first: 10, last: 9 })
        );
    }

    #[test]
    fn stale_snapshot_is_rejected_before_replay() {
        let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Instrument, 4).unwrap();
        assert!(matches!(
            recovery.observe_incremental(range(101, 103)).unwrap(),
            RestSnapshotRecoveryDecision::Buffered { buffered: 1, .. }
        ));
        assert_eq!(
            recovery.install_snapshot(100),
            Err(RestSnapshotRecoveryError::SnapshotBehindFirstUpdate {
                snapshot_last_update_id: 100,
                first_buffered_update_id: 101,
            })
        );
        assert_eq!(recovery.state(), RecoveryState::AwaitingSnapshot);
    }

    #[test]
    fn snapshot_boundary_discards_old_range_and_replays_overlap() {
        let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Instrument, 4).unwrap();
        recovery.observe_incremental(range(100, 100)).unwrap();
        recovery.observe_incremental(range(101, 103)).unwrap();
        recovery.install_snapshot(101).unwrap();

        assert!(matches!(
            recovery.observe_incremental(range(100, 100)).unwrap(),
            RestSnapshotRecoveryDecision::Discarded {
                snapshot_last_update_id: 101,
                ..
            }
        ));
        assert!(matches!(
            recovery.observe_incremental(range(101, 103)).unwrap(),
            RestSnapshotRecoveryDecision::Applied { .. }
        ));
        recovery.complete_replay().unwrap();
        assert_eq!(recovery.state(), RecoveryState::Live);
        assert_eq!(recovery.last_sequence(), Some(103));
    }

    #[test]
    fn replay_gap_does_not_advance_boundary() {
        let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Channel, 2).unwrap();
        recovery.observe_incremental(range(11, 11)).unwrap();
        recovery.install_snapshot(11).unwrap();
        assert_eq!(
            recovery.observe_incremental(range(13, 14)),
            Err(RestSnapshotRecoveryError::ReplayGap {
                expected: 12,
                first: 13,
                last: 14,
            })
        );
        assert_eq!(recovery.last_sequence(), Some(11));
        assert_eq!(recovery.state(), RecoveryState::Replaying);
    }

    #[test]
    fn live_range_mode_accepts_overlap_and_reports_gap() {
        let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Instrument, 2).unwrap();
        assert!(recovery
            .observe_live_range(range(5, 7))
            .unwrap()
            .is_applied());
        assert!(matches!(
            recovery.observe_live_range(range(6, 7)).unwrap(),
            RestSnapshotRecoveryDecision::Duplicate { .. }
        ));
        assert!(matches!(
            recovery.observe_live_range(range(9, 10)).unwrap(),
            RestSnapshotRecoveryDecision::Gap {
                expected: 8,
                buffered: 1,
                ..
            }
        ));
    }

    #[test]
    fn replay_buffer_is_bounded_and_fails_closed() {
        let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Channel, 1).unwrap();
        recovery.observe_incremental(range(2, 2)).unwrap();
        assert!(matches!(
            recovery.observe_incremental(range(3, 3)),
            Err(RestSnapshotRecoveryError::Recovery(
                RecoveryError::BufferFull { capacity: 1 }
            ))
        ));
        assert_eq!(recovery.state(), RecoveryState::Failed);
    }
}
