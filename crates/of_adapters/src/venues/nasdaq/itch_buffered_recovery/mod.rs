//! Owned bounded payload retention paired with one ITCH recovery generation.
//!
//! Key declarations and helpers are `storage`, `transaction`, `ItchBufferedRecoveryError`,
//! `ItchBufferedReplayDecision`, `ItchBufferedOrderBookRecovery`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery` beside `storage`, `transaction`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt, time::Instant};

use crate::itch::{decode_itch5, ItchDecodeError};
use crate::{
    ItchGlimpseOrderSnapshot, ItchGlimpseSnapshotError, ItchOrderBookRecovery,
    ItchOrderBookRecoveryDecision, ItchOrderBookRecoveryError, RecoveryDeadline,
    RecoveryDeadlineError, RecoveryDecision, RecoveryError, RecoveryState, SequenceDomain,
};

mod storage;
mod transaction;
use storage::PayloadQueue;
pub(crate) use transaction::ReplayObservation;

/// Failure during bounded ITCH capture or replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchBufferedRecoveryError {
    /// Message-count and payload-byte capacities must both be nonzero.
    ZeroCapacity,
    /// The payload or descriptor reservation could not be allocated.
    BufferAllocationFailed,
    /// Replay scratch must have the same sequence domain, order capacity, and
    /// retained-message limit as the destination coordinator.
    IncompatibleReplayScratch,
    /// One more retained message would exceed the count budget.
    MessageCapacityExceeded {
        /// Configured maximum retained message count.
        capacity: usize,
    },
    /// One more retained payload would exceed the byte budget.
    ByteCapacityExceeded {
        /// Configured maximum retained payload bytes, excluding descriptors.
        capacity: usize,
        /// Payload bytes already retained.
        retained: usize,
        /// Payload bytes rejected by this admission.
        incoming: usize,
    },
    /// The payload failed the pinned ITCH decoder.
    Decode(ItchDecodeError),
    /// The underlying sequence/book coordinator rejected the operation.
    Recovery(ItchOrderBookRecoveryError),
    /// GLIMPSE installation failed without changing captured entries.
    Snapshot(ItchGlimpseSnapshotError),
    /// A host-supplied recovery deadline expired or received an invalid clock sample.
    Deadline(RecoveryDeadlineError),
    /// A deadline check cannot restart a failed recovery generation.
    RecoveryAlreadyFailed,
    /// New input cannot be admitted during replay.
    ReplayInProgress,
    /// Replay requires an installed snapshot in `Replaying` state.
    ReplayNotActive {
        /// Current recovery state.
        state: RecoveryState,
    },
    /// The front entry is newer than the boundary but not contiguous.
    ReplayNotContiguous {
        /// Next required sequence, if representable.
        expected: Option<u64>,
        /// Sequence of the retained front entry.
        received: u64,
    },
}

impl fmt::Display for ItchBufferedRecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => f.write_str("ITCH capture capacities must be nonzero"),
            Self::BufferAllocationFailed => f.write_str("ITCH capture buffer reservation failed"),
            Self::IncompatibleReplayScratch => f.write_str("ITCH atomic replay scratch configuration differs from destination"),
            Self::MessageCapacityExceeded { capacity } => write!(f, "ITCH capture exceeds {capacity} messages"),
            Self::ByteCapacityExceeded { capacity, retained, incoming } => write!(f, "ITCH capture byte limit {capacity} exceeded: retained={retained}, incoming={incoming}"),
            Self::Decode(error) => write!(f, "ITCH capture decode failed: {error}"),
            Self::Recovery(error) => write!(f, "ITCH buffered recovery failed: {error}"),
            Self::Snapshot(error) => write!(f, "ITCH buffered snapshot failed: {error}"),
            Self::Deadline(error) => write!(f, "ITCH buffered recovery deadline failed: {error}"),
            Self::RecoveryAlreadyFailed => f.write_str("ITCH recovery has failed; reset required"),
            Self::ReplayInProgress => f.write_str("ITCH capture is paused during replay"),
            Self::ReplayNotActive { state } => write!(f, "ITCH replay is not active in {state:?}"),
            Self::ReplayNotContiguous { expected, received } => write!(f, "ITCH replay sequence {received} is not contiguous with expected {expected:?}"),
        }
    }
}

impl Error for ItchBufferedRecoveryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            Self::Recovery(error) => Some(error),
            Self::Snapshot(error) => Some(error),
            Self::Deadline(error) => Some(error),
            _ => None,
        }
    }
}

/// Result of accounting for one retained front entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchBufferedReplayDecision {
    /// A contiguous entry was applied through the recovery coordinator.
    Replayed {
        /// Sequence of the released retained entry.
        sequence: u64,
        /// Accepted transition, including copied order evidence when applicable.
        decision: ItchOrderBookRecoveryDecision,
    },
    /// An entry covered by accepted state was released without applying it.
    Discarded {
        /// Sequence of the released retained entry.
        sequence: u64,
    },
}

/// ITCH sequence/book recovery with preallocated owned incremental storage.
///
/// Enabled by `nasdaq_itch`. Complete decoded payloads returned as `Buffered`
/// or `Gap` are copied with their sequence in arrival order. Live applied,
/// duplicate, and out-of-order messages are not retained. Message and payload-
/// byte budgets are independent; bytes exclude descriptors and book storage.
/// Admission and replay do not allocate after construction.
///
/// The coordinator is read-only externally, keeping pending counts aligned
/// with storage. Use one instance per domain and capture generation. Pause
/// input admission during replay and drain retained entries before reading
/// more transport data. Entries are never sorted or evicted. Overflow preserves
/// captured entries, book, pending count, and sequence, but closes readiness
/// as `Failed` until reset. Reset clears the book and queue together.
///
/// The host owns transport, snapshot provenance/metadata, deadline scheduling, and
/// publication. This type cannot request missing messages or repair a replay
/// gap. Storage is reused without securely erasing old bytes.
///
/// # Example
/// ```
/// use of_adapters::{ItchBufferedOrderBookRecovery, ItchGlimpseOrderSnapshot,
///     ItchBufferedReplayDecision, RecoveryState, SequenceDomain};
/// let mut buffered = ItchBufferedOrderBookRecovery::new(
///     SequenceDomain::Channel, 8, 2, 64,
/// )?;
/// let mut wire = [0; 12]; // Complete ITCH system-event payload.
/// wire[0] = b'S';
/// wire[11] = b'O';
/// buffered.observe_payload(11, &wire)?;
/// let mut snapshot = ItchGlimpseOrderSnapshot::new(8)?;
/// snapshot.push_payload(b"G00000000000000000010")?;
/// buffered.install_snapshot(&snapshot)?;
/// assert!(matches!(buffered.replay_next()?,
///     Some(ItchBufferedReplayDecision::Replayed { sequence: 11, .. })));
/// assert_eq!(buffered.replay_next()?, None);
/// buffered.complete_replay()?;
/// assert_eq!(buffered.recovery().state(), RecoveryState::Live);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ItchBufferedOrderBookRecovery {
    recovery: ItchOrderBookRecovery,
    payloads: PayloadQueue,
}

impl ItchBufferedOrderBookRecovery {
    /// Creates an order table and preallocates fixed capture budgets.
    ///
    /// # Errors
    /// Returns a configuration/allocation error for invalid capture budgets,
    /// or a recovery configuration error for invalid order-table capacity.
    pub fn new(
        domain: SequenceDomain,
        order_capacity: usize,
        max_messages: usize,
        max_payload_bytes: usize,
    ) -> Result<Self, ItchBufferedRecoveryError> {
        let payloads = PayloadQueue::new(max_messages, max_payload_bytes)?;
        let recovery = ItchOrderBookRecovery::new(domain, order_capacity, max_messages)
            .map_err(ItchBufferedRecoveryError::Recovery)?;
        Ok(Self { recovery, payloads })
    }

    /// Borrows the coordinator for book, sequence, and readiness inspection.
    pub const fn recovery(&self) -> &ItchOrderBookRecovery {
        &self.recovery
    }

    /// Returns the number of pending owned payload entries.
    pub fn retained_messages(&self) -> usize {
        self.payloads.len()
    }

    /// Returns the bytes in pending payloads, excluding descriptors.
    pub fn retained_bytes(&self) -> usize {
        self.payloads.byte_len()
    }

    /// Returns the configured retained message limit.
    pub fn max_retained_messages(&self) -> usize {
        self.payloads.max_messages()
    }

    /// Returns the configured retained payload-byte limit.
    pub fn max_retained_bytes(&self) -> usize {
        self.payloads.max_bytes()
    }

    /// Borrows the front sequence and payload without releasing it.
    pub fn front(&self) -> Option<(u64, &[u8])> {
        self.payloads.front()
    }

    /// Marks a trusted initial stream boundary live.
    ///
    /// # Errors
    /// Returns a recovery error unless the coordinator can enter live mode.
    pub fn mark_live(&mut self, last_sequence: u64) -> Result<(), ItchBufferedRecoveryError> {
        self.recovery
            .mark_live(last_sequence)
            .map_err(ItchBufferedRecoveryError::Recovery)
    }

    /// Admits a complete ITCH payload, copying it only when recovery needs it.
    ///
    /// # Errors
    /// Decode, book, and lifecycle errors preserve all state. Input during
    /// replay is rejected before decoding. Count/byte overflow preserves data
    /// and sequence but sets `Failed`; reset before starting a new capture.
    pub fn observe_payload(
        &mut self,
        sequence: u64,
        payload: &[u8],
    ) -> Result<ItchOrderBookRecoveryDecision, ItchBufferedRecoveryError> {
        if self.recovery.state() == RecoveryState::Replaying {
            return Err(ItchBufferedRecoveryError::ReplayInProgress);
        }
        let message = decode_itch5(payload).map_err(ItchBufferedRecoveryError::Decode)?;
        // Preview only the scalar controller; no book or payload storage is copied.
        let mut candidate = *self.recovery.recovery();
        let preview = match candidate.observe_incremental(sequence) {
            Ok(decision) => decision,
            Err(RecoveryError::BufferFull { capacity }) => {
                self.recovery.fail_recovery();
                return Err(ItchBufferedRecoveryError::MessageCapacityExceeded { capacity });
            }
            Err(error) => return Err(ItchBufferedRecoveryError::Recovery(error.into())),
        };
        let retain = matches!(
            preview,
            RecoveryDecision::Buffered { .. } | RecoveryDecision::Gap { .. }
        );
        if retain {
            if let Err(error) = self.payloads.check_push(payload.len()) {
                self.recovery.fail_recovery();
                return Err(error);
            }
        }
        let decision = self
            .recovery
            .observe_message(sequence, &message)
            .map_err(ItchBufferedRecoveryError::Recovery)?;
        if retain {
            self.payloads.push_prechecked(sequence, payload);
        }
        Ok(decision)
    }

    /// Moves a detected gap to snapshot-waiting state without releasing entries.
    ///
    /// # Errors
    /// Returns a recovery lifecycle error without changing captured entries.
    pub fn request_snapshot(&mut self) -> Result<(), ItchBufferedRecoveryError> {
        self.recovery
            .request_snapshot()
            .map_err(ItchBufferedRecoveryError::Recovery)
    }

    /// Installs a sealed GLIMPSE snapshot while retaining all incrementals.
    ///
    /// # Errors
    /// Returns an installation error, preserving both queue and recovery.
    pub fn install_snapshot(
        &mut self,
        snapshot: &ItchGlimpseOrderSnapshot,
    ) -> Result<(), ItchBufferedRecoveryError> {
        snapshot
            .install_into(&mut self.recovery)
            .map_err(ItchBufferedRecoveryError::Snapshot)
    }

    /// Applies or discards one front entry, releasing it only after success.
    ///
    /// Returns `None` for active replay with no entries. Covered sequences are
    /// discarded; newer entries must be exactly contiguous before reaching the
    /// book. This does not automatically complete recovery.
    ///
    /// # Errors
    /// Lifecycle, gap, decode, or book errors preserve queue, book, sequence,
    /// readiness, and pending count. Repeated failure leaves the same front
    /// available for diagnosis. A new capture requires [`Self::reset`], not
    /// removal of the failed entry.
    pub fn replay_next(
        &mut self,
    ) -> Result<Option<ItchBufferedReplayDecision>, ItchBufferedRecoveryError> {
        if self.recovery.state() != RecoveryState::Replaying {
            return Err(ItchBufferedRecoveryError::ReplayNotActive {
                state: self.recovery.state(),
            });
        }
        let Some((sequence, payload)) = self.payloads.front() else {
            return Ok(None);
        };
        let outcome = if self
            .recovery
            .last_sequence()
            .is_some_and(|last| sequence <= last)
        {
            self.recovery
                .discard_replayed(sequence)
                .map_err(ItchBufferedRecoveryError::Recovery)?;
            ItchBufferedReplayDecision::Discarded { sequence }
        } else {
            let expected = self.recovery.next_expected();
            if expected != Some(sequence) {
                return Err(ItchBufferedRecoveryError::ReplayNotContiguous {
                    expected,
                    received: sequence,
                });
            }
            let message = decode_itch5(payload).map_err(ItchBufferedRecoveryError::Decode)?;
            let decision = self
                .recovery
                .observe_message(sequence, &message)
                .map_err(ItchBufferedRecoveryError::Recovery)?;
            ItchBufferedReplayDecision::Replayed { sequence, decision }
        };
        self.payloads.release_front();
        Ok(Some(outcome))
    }

    /// Enforces a host-owned deadline during snapshot collection or replay.
    ///
    /// Checks `AwaitingSnapshot`, `GapDetected`, and `Replaying`; live state is
    /// a no-op. Expiry closes readiness as `Failed` without changing the book,
    /// sequence, queue, or pending count. Reset is required before a new attempt.
    /// The supplied deadline is immutable and must belong to this attempt.
    ///
    /// This is opt-in and performs no automatic scheduling. The host must call
    /// it regularly, including while the feed is idle and immediately before
    /// [`Self::complete_replay`]. Neither messages nor replay progress extend
    /// the budget. A successful check is not itself a readiness assertion.
    ///
    /// # Errors
    /// Returns [`ItchBufferedRecoveryError::Deadline`] on expiry or a sample
    /// preceding the deadline start. Invalid clock samples leave all state
    /// unchanged. Returns [`ItchBufferedRecoveryError::RecoveryAlreadyFailed`]
    /// for failed recovery without checking the clock or reopening readiness.
    pub fn check_recovery_deadline(
        &mut self,
        deadline: &RecoveryDeadline,
        now: Instant,
    ) -> Result<(), ItchBufferedRecoveryError> {
        match self.recovery.state() {
            RecoveryState::Live => return Ok(()),
            RecoveryState::Failed => return Err(ItchBufferedRecoveryError::RecoveryAlreadyFailed),
            RecoveryState::AwaitingSnapshot
            | RecoveryState::GapDetected
            | RecoveryState::Replaying => {}
        }
        match deadline.check(now) {
            Ok(()) => Ok(()),
            Err(error) => {
                if matches!(error, RecoveryDeadlineError::Expired { .. }) {
                    self.recovery.fail_recovery();
                }
                Err(ItchBufferedRecoveryError::Deadline(error))
            }
        }
    }

    /// Opens live readiness after every retained entry has been accounted for.
    ///
    /// # Errors
    /// Returns a recovery error while entries remain or replay is not active.
    pub fn complete_replay(&mut self) -> Result<(), ItchBufferedRecoveryError> {
        self.recovery
            .complete_replay()
            .map_err(ItchBufferedRecoveryError::Recovery)
    }

    /// Clears book and queue together while retaining all reserved capacities.
    pub fn reset(&mut self) {
        self.recovery.reset();
        self.payloads.reset();
    }
}
