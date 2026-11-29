//! Transport-neutral snapshot and incremental recovery state machine.
//!
//! Key declarations and helpers are `RecoveryState`, `RecoveryOperation`, `RecoveryError`,
//! `RecoveryDecision`, `RecoveryController`. The file is grouped under
//! `crates/of_adapters/src/recovery` beside `recovery_deadline`, `rest_snapshot`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::error::Error;
use std::fmt;

use crate::{SequenceDomain, SequenceObservation, SequenceTracker};

/// Readiness state of one sequenced market-data recovery domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryState {
    /// No trusted snapshot has been installed yet.
    AwaitingSnapshot,
    /// Incrementals are safe to apply to the current canonical state.
    Live,
    /// A sequence discontinuity was observed and a snapshot is required.
    GapDetected,
    /// A snapshot is installed and buffered incrementals are being replayed.
    Replaying,
    /// Recovery failed closed and requires an explicit reset.
    Failed,
}

/// State-machine operation used in an invalid-transition error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryOperation {
    /// Start a live sequence without a separate snapshot boundary.
    StartLive,
    /// Mark a known sequence boundary as live without installing a snapshot.
    MarkLive,
    /// Move a detected gap into snapshot-request state.
    RequestSnapshot,
    /// Install a verified snapshot boundary.
    InstallSnapshot,
    /// Complete replay of all buffered incrementals.
    CompleteReplay,
    /// Observe one incremental sequence value.
    ObserveIncremental,
    /// Buffer one incremental while waiting for a snapshot.
    BufferIncremental,
    /// Discard one buffered incremental already represented by a snapshot.
    DiscardReplay,
}

/// Configuration or transition failure from [`RecoveryController`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecoveryError {
    /// The controller cannot buffer zero incrementals.
    ZeroBufferCapacity,
    /// An operation is not valid for the current recovery state.
    InvalidTransition {
        /// Current state at the time of the operation.
        state: RecoveryState,
        /// Operation the caller attempted.
        operation: RecoveryOperation,
    },
    /// The next incremental would exceed the configured bounded buffer.
    BufferFull {
        /// Configured maximum number of buffered incrementals.
        capacity: usize,
    },
    /// Replay cannot complete while post-snapshot incrementals remain buffered.
    ReplayPending {
        /// Number of incrementals still expected from the caller.
        buffered: usize,
    },
    /// No buffered incremental is available to discard during replay.
    NoBufferedReplay,
}

impl fmt::Display for RecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroBufferCapacity => {
                write!(f, "recovery buffer capacity must be greater than zero")
            }
            Self::InvalidTransition { state, operation } => {
                write!(
                    f,
                    "recovery operation {operation:?} is invalid in state {state:?}"
                )
            }
            Self::BufferFull { capacity } => {
                write!(
                    f,
                    "recovery incremental buffer is full at capacity {capacity}"
                )
            }
            Self::ReplayPending { buffered } => {
                write!(
                    f,
                    "recovery replay still has {buffered} buffered incrementals"
                )
            }
            Self::NoBufferedReplay => write!(f, "recovery replay has no buffered incremental"),
        }
    }
}

impl Error for RecoveryError {}

/// Result of admitting one incremental into the recovery state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecoveryDecision {
    /// The sequence was first or contiguous and can be applied.
    Applied(SequenceObservation),
    /// The sequence was retained for later replay.
    Buffered {
        /// Sequence value retained by the caller's bounded buffer.
        sequence: u64,
        /// Number of buffered incrementals including this value.
        buffered: usize,
    },
    /// A gap was detected; the incremental is counted as buffered.
    Gap {
        /// Next sequence required for continuity.
        expected: u64,
        /// Received sequence that exposed the gap.
        received: u64,
        /// Number of incrementals the caller must retain for replay.
        buffered: usize,
    },
    /// The incremental repeated the last accepted sequence.
    Duplicate {
        /// Last accepted sequence.
        last: u64,
    },
    /// The incremental was older than the last accepted sequence.
    OutOfOrder {
        /// Last accepted sequence.
        last: u64,
        /// Received older sequence.
        received: u64,
    },
    /// The sequence domain cannot advance beyond its maximum value.
    Exhausted {
        /// Last accepted sequence.
        last: u64,
        /// Received sequence after exhaustion.
        received: u64,
    },
}

/// Allocation-free recovery coordinator for one sequence domain.
///
/// The controller tracks readiness and sequence boundaries but never stores
/// market-data payloads. The owner must retain the payloads associated with
/// `Buffered` and `Gap` decisions in its own bounded storage, then feed them
/// back in sequence after `install_snapshot` returns.
#[derive(Debug, Clone, Copy)]
pub struct RecoveryController {
    state: RecoveryState,
    tracker: SequenceTracker,
    max_buffered_incrementals: usize,
    buffered_incrementals: usize,
}

impl RecoveryController {
    /// Creates a controller that starts without a trusted snapshot.
    pub const fn new(
        domain: SequenceDomain,
        max_buffered_incrementals: usize,
    ) -> Result<Self, RecoveryError> {
        if max_buffered_incrementals == 0 {
            return Err(RecoveryError::ZeroBufferCapacity);
        }
        Ok(Self {
            state: RecoveryState::AwaitingSnapshot,
            tracker: SequenceTracker::new(domain),
            max_buffered_incrementals,
            buffered_incrementals: 0,
        })
    }

    /// Returns the current readiness/recovery state.
    pub const fn state(&self) -> RecoveryState {
        self.state
    }

    /// Returns the sequence domain controlled by this instance.
    pub const fn domain(&self) -> SequenceDomain {
        self.tracker.domain()
    }

    /// Returns the last sequence accepted from a snapshot or incremental.
    pub const fn last_sequence(&self) -> Option<u64> {
        self.tracker.last()
    }

    /// Returns the next contiguous sequence expected by the controller.
    pub const fn next_expected(&self) -> Option<u64> {
        self.tracker.next_expected()
    }

    /// Returns the maximum number of incrementals the owner may buffer.
    pub const fn max_buffered_incrementals(&self) -> usize {
        self.max_buffered_incrementals
    }

    /// Returns the number of incrementals awaiting replay.
    pub const fn buffered_incrementals(&self) -> usize {
        self.buffered_incrementals
    }

    /// Marks a trusted sequence boundary as live without a snapshot.
    ///
    /// This is for feeds whose initial stream itself is the authoritative
    /// boundary. It is only allowed before buffering begins or after replay is
    /// complete; ordinary snapshot-based profiles should use `install_snapshot`
    /// and `complete_replay` instead.
    pub fn mark_live(&mut self, last_sequence: u64) -> Result<(), RecoveryError> {
        if !matches!(
            self.state,
            RecoveryState::AwaitingSnapshot | RecoveryState::Replaying
        ) || self.buffered_incrementals != 0
        {
            return Err(RecoveryError::InvalidTransition {
                state: self.state,
                operation: RecoveryOperation::MarkLive,
            });
        }
        self.tracker = SequenceTracker::with_last(self.domain(), last_sequence);
        self.state = RecoveryState::Live;
        Ok(())
    }

    /// Starts a live sequence whose first observed incremental is authoritative.
    ///
    /// This is the range-recovery counterpart to [`Self::mark_live`]. It is
    /// useful for feeds that do not expose a separate REST or binary snapshot:
    /// the caller enters live mode first, then passes the first range to
    /// `observe_incremental`. It is rejected after buffering or once a live
    /// boundary already exists.
    pub fn start_live(&mut self) -> Result<(), RecoveryError> {
        if self.state != RecoveryState::AwaitingSnapshot || self.buffered_incrementals != 0 {
            return Err(RecoveryError::InvalidTransition {
                state: self.state,
                operation: RecoveryOperation::StartLive,
            });
        }
        self.tracker.reset();
        self.state = RecoveryState::Live;
        Ok(())
    }

    /// Moves a detected gap into the snapshot-waiting state.
    pub fn request_snapshot(&mut self) -> Result<(), RecoveryError> {
        match self.state {
            RecoveryState::AwaitingSnapshot => Ok(()),
            RecoveryState::GapDetected => {
                self.state = RecoveryState::AwaitingSnapshot;
                Ok(())
            }
            state => Err(RecoveryError::InvalidTransition {
                state,
                operation: RecoveryOperation::RequestSnapshot,
            }),
        }
    }

    /// Installs a verified snapshot boundary and starts incremental replay.
    pub fn install_snapshot(&mut self, last_sequence: u64) -> Result<(), RecoveryError> {
        if !matches!(
            self.state,
            RecoveryState::AwaitingSnapshot | RecoveryState::GapDetected
        ) {
            return Err(RecoveryError::InvalidTransition {
                state: self.state,
                operation: RecoveryOperation::InstallSnapshot,
            });
        }
        self.tracker = SequenceTracker::with_last(self.domain(), last_sequence);
        self.state = RecoveryState::Replaying;
        Ok(())
    }

    /// Completes replay after every caller-retained incremental was reapplied.
    pub fn complete_replay(&mut self) -> Result<(), RecoveryError> {
        if self.state != RecoveryState::Replaying {
            return Err(RecoveryError::InvalidTransition {
                state: self.state,
                operation: RecoveryOperation::CompleteReplay,
            });
        }
        if self.buffered_incrementals != 0 {
            return Err(RecoveryError::ReplayPending {
                buffered: self.buffered_incrementals,
            });
        }
        self.state = RecoveryState::Live;
        Ok(())
    }

    /// Marks one caller-retained incremental as discarded during replay.
    ///
    /// A snapshot may already represent a buffered update. The caller must
    /// discard that payload rather than feed it to the book, then call this
    /// method so the bounded replay barrier can reach zero. Payload ownership
    /// remains with the caller.
    pub fn discard_replayed(&mut self) -> Result<(), RecoveryError> {
        if self.state != RecoveryState::Replaying {
            return Err(RecoveryError::InvalidTransition {
                state: self.state,
                operation: RecoveryOperation::DiscardReplay,
            });
        }
        if self.buffered_incrementals == 0 {
            return Err(RecoveryError::NoBufferedReplay);
        }
        self.buffered_incrementals -= 1;
        Ok(())
    }

    /// Observes one incremental and either applies, buffers, or flags it.
    pub fn observe_incremental(
        &mut self,
        sequence: u64,
    ) -> Result<RecoveryDecision, RecoveryError> {
        match self.state {
            RecoveryState::AwaitingSnapshot | RecoveryState::GapDetected => {
                self.buffer_incremental(sequence)
            }
            RecoveryState::Live | RecoveryState::Replaying => {
                let observation = self.tracker.observe(sequence);
                match observation {
                    SequenceObservation::First { .. } | SequenceObservation::Next { .. } => {
                        if self.state == RecoveryState::Replaying {
                            self.buffered_incrementals =
                                self.buffered_incrementals.saturating_sub(1);
                        }
                        Ok(RecoveryDecision::Applied(observation))
                    }
                    SequenceObservation::Duplicate { last } => {
                        Ok(RecoveryDecision::Duplicate { last })
                    }
                    SequenceObservation::Gap { expected, received } => {
                        self.state = RecoveryState::GapDetected;
                        let buffered = self.reserve_buffered_incremental(received)?;
                        Ok(RecoveryDecision::Gap {
                            expected,
                            received,
                            buffered,
                        })
                    }
                    SequenceObservation::OutOfOrder { last, received } => {
                        Ok(RecoveryDecision::OutOfOrder { last, received })
                    }
                    SequenceObservation::Exhausted { last, received } => {
                        self.state = RecoveryState::Failed;
                        Ok(RecoveryDecision::Exhausted { last, received })
                    }
                }
            }
            state => Err(RecoveryError::InvalidTransition {
                state,
                operation: RecoveryOperation::ObserveIncremental,
            }),
        }
    }

    pub(crate) fn observe_range(
        &mut self,
        first: u64,
        last: u64,
    ) -> Result<RecoveryDecision, RecoveryError> {
        match self.state {
            RecoveryState::AwaitingSnapshot | RecoveryState::GapDetected => {
                self.buffer_incremental(last)
            }
            RecoveryState::Live | RecoveryState::Replaying => {
                let observation = self.tracker.observe_range(first, last);
                match observation {
                    SequenceObservation::First { .. } | SequenceObservation::Next { .. } => {
                        if self.state == RecoveryState::Replaying {
                            self.buffered_incrementals =
                                self.buffered_incrementals.saturating_sub(1);
                        }
                        Ok(RecoveryDecision::Applied(observation))
                    }
                    SequenceObservation::Duplicate { last } => {
                        Ok(RecoveryDecision::Duplicate { last })
                    }
                    SequenceObservation::Gap { expected, received } => {
                        self.state = RecoveryState::GapDetected;
                        let buffered = self.reserve_buffered_incremental(received)?;
                        Ok(RecoveryDecision::Gap {
                            expected,
                            received,
                            buffered,
                        })
                    }
                    SequenceObservation::OutOfOrder { last, received } => {
                        Ok(RecoveryDecision::OutOfOrder { last, received })
                    }
                    SequenceObservation::Exhausted { last, received } => {
                        self.state = RecoveryState::Failed;
                        Ok(RecoveryDecision::Exhausted { last, received })
                    }
                }
            }
            state => Err(RecoveryError::InvalidTransition {
                state,
                operation: RecoveryOperation::ObserveIncremental,
            }),
        }
    }

    /// Closes readiness after an owning payload buffer rejects admission.
    /// Sequence and retained-count diagnostics remain unchanged until reset.
    #[cfg(feature = "nasdaq_itch")]
    pub(crate) fn fail(&mut self) {
        self.state = RecoveryState::Failed;
    }

    /// Clears recovery state and returns to the initial snapshot barrier.
    pub const fn reset(&mut self) {
        self.state = RecoveryState::AwaitingSnapshot;
        self.tracker.reset();
        self.buffered_incrementals = 0;
    }

    fn buffer_incremental(&mut self, sequence: u64) -> Result<RecoveryDecision, RecoveryError> {
        let buffered = self.reserve_buffered_incremental(sequence)?;
        Ok(RecoveryDecision::Buffered { sequence, buffered })
    }

    fn reserve_buffered_incremental(&mut self, _sequence: u64) -> Result<usize, RecoveryError> {
        if self.buffered_incrementals >= self.max_buffered_incrementals {
            self.state = RecoveryState::Failed;
            return Err(RecoveryError::BufferFull {
                capacity: self.max_buffered_incrementals,
            });
        }
        self.buffered_incrementals += 1;
        Ok(self.buffered_incrementals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_replay_restores_live_readiness_without_storing_payloads() {
        let mut recovery = RecoveryController::new(SequenceDomain::Channel, 4).unwrap();
        assert_eq!(recovery.state(), RecoveryState::AwaitingSnapshot);
        assert!(matches!(
            recovery.observe_incremental(11).unwrap(),
            RecoveryDecision::Buffered {
                sequence: 11,
                buffered: 1
            }
        ));
        recovery.install_snapshot(10).unwrap();
        assert_eq!(recovery.state(), RecoveryState::Replaying);
        assert!(matches!(
            recovery.observe_incremental(11).unwrap(),
            RecoveryDecision::Applied(SequenceObservation::Next { received: 11 })
        ));
        assert_eq!(recovery.buffered_incrementals(), 0);
        recovery.complete_replay().unwrap();
        assert_eq!(recovery.state(), RecoveryState::Live);
        assert_eq!(recovery.last_sequence(), Some(11));
    }

    #[test]
    fn gap_is_fail_closed_and_later_input_is_bounded() {
        let mut recovery = RecoveryController::new(SequenceDomain::Partition, 2).unwrap();
        recovery.mark_live(5).unwrap();
        assert!(matches!(
            recovery.observe_incremental(7).unwrap(),
            RecoveryDecision::Gap {
                expected: 6,
                received: 7,
                buffered: 1
            }
        ));
        assert_eq!(recovery.state(), RecoveryState::GapDetected);
        recovery.request_snapshot().unwrap();
        assert!(matches!(
            recovery.observe_incremental(8).unwrap(),
            RecoveryDecision::Buffered {
                sequence: 8,
                buffered: 2
            }
        ));
        assert!(matches!(
            recovery.observe_incremental(9),
            Err(RecoveryError::BufferFull { capacity: 2 })
        ));
        assert_eq!(recovery.state(), RecoveryState::Failed);
    }

    #[test]
    fn duplicate_and_older_values_do_not_trigger_recovery() {
        let mut recovery = RecoveryController::new(SequenceDomain::Instrument, 2).unwrap();
        recovery.mark_live(5).unwrap();
        assert_eq!(
            recovery.observe_incremental(5).unwrap(),
            RecoveryDecision::Duplicate { last: 5 }
        );
        assert_eq!(
            recovery.observe_incremental(4).unwrap(),
            RecoveryDecision::OutOfOrder {
                last: 5,
                received: 4
            }
        );
        assert_eq!(recovery.state(), RecoveryState::Live);
    }

    #[test]
    fn invalid_transitions_and_zero_capacity_are_explicit() {
        assert!(matches!(
            RecoveryController::new(SequenceDomain::Packet, 0),
            Err(RecoveryError::ZeroBufferCapacity)
        ));
        let mut recovery = RecoveryController::new(SequenceDomain::Packet, 1).unwrap();
        assert!(matches!(
            recovery.complete_replay(),
            Err(RecoveryError::InvalidTransition {
                state: RecoveryState::AwaitingSnapshot,
                operation: RecoveryOperation::CompleteReplay
            })
        ));
        recovery.mark_live(1).unwrap();
        assert!(matches!(
            recovery.install_snapshot(1),
            Err(RecoveryError::InvalidTransition {
                state: RecoveryState::Live,
                operation: RecoveryOperation::InstallSnapshot
            })
        ));
    }
}
