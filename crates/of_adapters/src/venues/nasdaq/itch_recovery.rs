//! Atomic sequence admission and displayed-order recovery for Nasdaq ITCH.
//!
//! [`ItchOrderBookRecovery`] composes the transport-neutral recovery controller with the
//! fixed-capacity ITCH order table. It deliberately does not retain decoded payloads or own a
//! snapshot transport; callers choose those storage and session policies while this type keeps
//! sequence and book state aligned.

use std::error::Error;
use std::fmt;

use crate::itch::ItchMessage;
use crate::{
    ItchOrderBook, ItchOrderBookConfigError, ItchOrderBookError, ItchOrderBookSnapshotError,
    ItchOrderBookTransition, RecoveryController, RecoveryDecision, RecoveryError, RecoveryState,
    SequenceDomain, SequenceObservation,
};

/// Failure returned while configuring or advancing [`ItchOrderBookRecovery`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchOrderBookRecoveryError {
    /// The fixed-capacity order table could not be configured.
    Configuration(ItchOrderBookConfigError),
    /// The recovery state machine rejected a lifecycle operation or buffer admission.
    Recovery(RecoveryError),
    /// A complete snapshot failed validation before installation.
    Snapshot(ItchOrderBookSnapshotError),
    /// An incremental could not be applied to the displayed-order state.
    OrderBook(ItchOrderBookError),
    /// A retained incremental is newer than the accepted snapshot/replay
    /// boundary and must be replayed rather than discarded.
    UncoveredReplaySequence {
        /// Sequence the caller attempted to discard.
        sequence: u64,
    },
}

impl fmt::Display for ItchOrderBookRecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuration(error) => write!(f, "ITCH recovery configuration failed: {error}"),
            Self::Recovery(error) => write!(f, "ITCH recovery state transition failed: {error}"),
            Self::Snapshot(error) => write!(f, "ITCH recovery snapshot failed: {error}"),
            Self::OrderBook(error) => write!(f, "ITCH recovery order-book update failed: {error}"),
            Self::UncoveredReplaySequence { sequence } => write!(
                f,
                "ITCH retained sequence {sequence} is not covered by the accepted recovery boundary"
            ),
        }
    }
}

impl Error for ItchOrderBookRecoveryError {}

impl From<ItchOrderBookConfigError> for ItchOrderBookRecoveryError {
    fn from(error: ItchOrderBookConfigError) -> Self {
        Self::Configuration(error)
    }
}

impl From<RecoveryError> for ItchOrderBookRecoveryError {
    fn from(error: RecoveryError) -> Self {
        Self::Recovery(error)
    }
}

impl From<ItchOrderBookSnapshotError> for ItchOrderBookRecoveryError {
    fn from(error: ItchOrderBookSnapshotError) -> Self {
        Self::Snapshot(error)
    }
}

impl From<ItchOrderBookError> for ItchOrderBookRecoveryError {
    fn from(error: ItchOrderBookError) -> Self {
        Self::OrderBook(error)
    }
}

/// Result of admitting one sequenced ITCH message to the recovery boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchOrderBookRecoveryDecision {
    /// The sequence was accepted and the message was either applied to the
    /// displayed-order table or recognized as a valid non-book message.
    Applied {
        /// Sequence classification produced by the recovery controller.
        observation: SequenceObservation,
        /// Detailed order transition for a book-changing message. This is
        /// `None` for valid ITCH messages that do not mutate displayed orders.
        transition: Option<ItchOrderBookTransition>,
    },
    /// The message arrived before a trusted snapshot and must be retained by
    /// the caller in its own bounded payload storage.
    Buffered {
        /// Sequence value that the caller must retain.
        sequence: u64,
        /// Number of retained incrementals after this admission.
        buffered: usize,
    },
    /// A discontinuity was observed. The message is counted against the
    /// caller's bounded retention budget but is not applied to the book.
    Gap {
        /// Sequence value required for continuity.
        expected: u64,
        /// Sequence value that exposed the gap.
        received: u64,
        /// Number of incrementals the caller must retain.
        buffered: usize,
    },
    /// The message repeated the last accepted sequence and was not applied.
    Duplicate {
        /// Last accepted sequence.
        last: u64,
    },
    /// The message was older than the last accepted sequence and was not applied.
    OutOfOrder {
        /// Last accepted sequence.
        last: u64,
        /// Received older sequence.
        received: u64,
    },
    /// The sequence domain could not advance beyond its maximum value.
    Exhausted {
        /// Last accepted sequence.
        last: u64,
        /// Received sequence after exhaustion.
        received: u64,
    },
}

impl ItchOrderBookRecoveryDecision {
    /// Returns `true` when the sequence was admitted for state processing.
    pub const fn is_applied(&self) -> bool {
        matches!(self, Self::Applied { .. })
    }
}

/// Transport-neutral, bounded recovery composition for one Nasdaq ITCH book.
///
/// The coordinator owns a [`RecoveryController`] and an [`ItchOrderBook`]. It
/// applies an incremental only after sequence admission succeeds, and commits
/// the sequence boundary only after a book-changing message succeeds. This
/// prevents a malformed or semantically invalid order update from advancing
/// the recovery cursor past a state that was never installed.
///
/// The type does not store payloads returned as `Buffered` or `Gap`, request a
/// snapshot, open a socket, or manage credentials. A host adapter retains those
/// messages in a bounded queue, performs its venue-specific snapshot operation,
/// calls [`Self::install_snapshot`], and feeds retained messages back through
/// [`Self::observe_message`] in sequence order. Entries already represented by
/// the accepted boundary are accounted for with [`Self::discard_replayed`].
#[derive(Debug)]
pub struct ItchOrderBookRecovery {
    recovery: RecoveryController,
    order_book: ItchOrderBook,
}

impl ItchOrderBookRecovery {
    /// Creates a bounded recovery coordinator.
    ///
    /// `order_capacity` must be a nonzero power of two because it configures
    /// the underlying open-addressed order table. `max_buffered_incrementals`
    /// must be nonzero and bounds how many pre-snapshot or post-gap payloads
    /// the caller may retain.
    pub fn new(
        domain: SequenceDomain,
        order_capacity: usize,
        max_buffered_incrementals: usize,
    ) -> Result<Self, ItchOrderBookRecoveryError> {
        let order_book = ItchOrderBook::new(order_capacity)?;
        let recovery = RecoveryController::new(domain, max_buffered_incrementals)?;
        Ok(Self {
            recovery,
            order_book,
        })
    }

    /// Returns the current snapshot, replay, live, gap, or failed state.
    pub const fn state(&self) -> RecoveryState {
        self.recovery.state()
    }

    /// Returns the sequence domain used by this coordinator.
    pub const fn domain(&self) -> SequenceDomain {
        self.recovery.domain()
    }

    /// Returns the last snapshot or incremental sequence accepted.
    pub const fn last_sequence(&self) -> Option<u64> {
        self.recovery.last_sequence()
    }

    /// Returns the next contiguous sequence expected by the coordinator.
    pub const fn next_expected(&self) -> Option<u64> {
        self.recovery.next_expected()
    }

    /// Returns the maximum number of payloads the caller may retain.
    pub const fn max_buffered_incrementals(&self) -> usize {
        self.recovery.max_buffered_incrementals()
    }

    /// Returns the number of caller-retained incrementals awaiting replay.
    pub const fn buffered_incrementals(&self) -> usize {
        self.recovery.buffered_incrementals()
    }

    /// Returns the composed recovery controller for diagnostics and policy inspection.
    pub const fn recovery(&self) -> &RecoveryController {
        &self.recovery
    }

    /// Returns the fixed-capacity displayed-order table.
    pub const fn order_book(&self) -> &ItchOrderBook {
        &self.order_book
    }

    /// Marks a trusted stream boundary live without installing a snapshot.
    pub fn mark_live(&mut self, last_sequence: u64) -> Result<(), ItchOrderBookRecoveryError> {
        self.recovery.mark_live(last_sequence)?;
        Ok(())
    }

    /// Moves a detected gap to the snapshot-waiting state.
    pub fn request_snapshot(&mut self) -> Result<(), ItchOrderBookRecoveryError> {
        self.recovery.request_snapshot()?;
        Ok(())
    }

    /// Completes replay after every caller-retained incremental was applied.
    pub fn complete_replay(&mut self) -> Result<(), ItchOrderBookRecoveryError> {
        self.recovery.complete_replay()?;
        Ok(())
    }

    /// Accounts for one retained incremental already covered by accepted state.
    ///
    /// After installing a snapshot, discard retained messages at or below
    /// [`Self::last_sequence`] instead of applying their book actions again.
    /// This also covers duplicates of an incremental already applied during
    /// replay. A successful call decrements the replay barrier by one without
    /// changing the book, sequence boundary, or readiness state. Call
    /// [`Self::complete_replay`] only after every retained entry is accounted for.
    ///
    /// The caller owns payload storage: each call must correspond to one
    /// not-yet-accounted retained entry, released only after success. This
    /// method verifies sequence coverage and the pending count, not payload
    /// provenance or whether a particular entry was previously discarded.
    /// It performs no allocation, I/O, or callbacks.
    ///
    /// # Errors
    /// Returns [`ItchOrderBookRecoveryError::Recovery`] unless replay is active
    /// with at least one pending entry. Returns
    /// [`ItchOrderBookRecoveryError::UncoveredReplaySequence`] if `sequence`
    /// is beyond the accepted boundary. Every error leaves the book, sequence,
    /// replay count, and recovery state unchanged.
    ///
    /// # Example
    /// ```
    /// use of_adapters::itch::decode_itch5;
    /// use of_adapters::{ItchOrderBookRecovery, RecoveryState, SequenceDomain};
    /// let mut recovery = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 2)?;
    /// // A system-event message received while waiting for a snapshot.
    /// let mut wire = [0; 12];
    /// wire[0] = b'S';
    /// wire[11] = b'O';
    /// recovery.observe_message(10, &decode_itch5(&wire)?)?;
    /// recovery.install_snapshot(10, &[])?;
    /// recovery.discard_replayed(10)?;
    /// assert_eq!(recovery.state(), RecoveryState::Replaying);
    /// recovery.complete_replay()?;
    /// assert_eq!(recovery.state(), RecoveryState::Live);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn discard_replayed(&mut self, sequence: u64) -> Result<(), ItchOrderBookRecoveryError> {
        let mut candidate = self.recovery;
        candidate.discard_replayed()?;
        if !candidate
            .last_sequence()
            .is_some_and(|last| sequence <= last)
        {
            return Err(ItchOrderBookRecoveryError::UncoveredReplaySequence { sequence });
        }
        self.recovery = candidate;
        Ok(())
    }

    /// Replaces the displayed book and installs its verified sequence boundary.
    ///
    /// The snapshot is validated before either component is changed. If the
    /// order slice is invalid, the previous book and recovery state remain
    /// available for diagnostics or another recovery attempt. The caller must
    /// verify snapshot completeness and provider-specific end markers before
    /// invoking this method.
    pub fn install_snapshot(
        &mut self,
        last_sequence: u64,
        orders: &[crate::ItchOrder],
    ) -> Result<(), ItchOrderBookRecoveryError> {
        let mut candidate = self.recovery;
        candidate.install_snapshot(last_sequence)?;
        self.order_book.install_snapshot(orders)?;
        self.recovery = candidate;
        Ok(())
    }

    /// Admits one sequenced ITCH message and applies it atomically when needed.
    ///
    /// Valid non-book messages advance sequence state and return `Applied` with
    /// no transition. Book-changing messages return copied before/after evidence.
    /// A book error leaves both the order book and sequence boundary unchanged;
    /// a recovery buffer error preserves the controller's failed state so the
    /// caller can observe that an explicit reset is required.
    pub fn observe_message<'a>(
        &mut self,
        sequence: u64,
        message: &ItchMessage<'a>,
    ) -> Result<ItchOrderBookRecoveryDecision, ItchOrderBookRecoveryError> {
        let mut candidate = self.recovery;
        let decision = match candidate.observe_incremental(sequence) {
            Ok(decision) => decision,
            Err(error) => {
                self.recovery = candidate;
                return Err(error.into());
            }
        };

        match decision {
            RecoveryDecision::Applied(observation) => {
                let transition = match self.order_book.apply_message_detailed(message) {
                    Ok(transition) => Some(transition),
                    Err(ItchOrderBookError::UnsupportedMessageType { .. }) => None,
                    Err(error) => return Err(error.into()),
                };
                self.recovery = candidate;
                Ok(ItchOrderBookRecoveryDecision::Applied {
                    observation,
                    transition,
                })
            }
            RecoveryDecision::Buffered { sequence, buffered } => {
                self.recovery = candidate;
                Ok(ItchOrderBookRecoveryDecision::Buffered { sequence, buffered })
            }
            RecoveryDecision::Gap {
                expected,
                received,
                buffered,
            } => {
                self.recovery = candidate;
                Ok(ItchOrderBookRecoveryDecision::Gap {
                    expected,
                    received,
                    buffered,
                })
            }
            RecoveryDecision::Duplicate { last } => {
                self.recovery = candidate;
                Ok(ItchOrderBookRecoveryDecision::Duplicate { last })
            }
            RecoveryDecision::OutOfOrder { last, received } => {
                self.recovery = candidate;
                Ok(ItchOrderBookRecoveryDecision::OutOfOrder { last, received })
            }
            RecoveryDecision::Exhausted { last, received } => {
                self.recovery = candidate;
                Ok(ItchOrderBookRecoveryDecision::Exhausted { last, received })
            }
        }
    }

    /// Closes readiness after an owning buffer fails, preserving book and counts.
    pub(crate) fn fail_recovery(&mut self) {
        self.recovery.fail();
    }

    // Transaction scratch copies only scalar progress. Its book is replaced by
    // snapshot admission before any retained incremental can be replayed.
    pub(crate) fn stage_recovery_from(&mut self, source: &Self) {
        self.recovery = source.recovery;
    }

    /// Clears the book and returns the coordinator to the snapshot barrier.
    pub fn reset(&mut self) {
        self.recovery.reset();
        self.order_book.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itch::{ItchAddOrder, ItchHeader, ItchMessageType, ItchOrderCancel, ItchTrade};

    fn header(message_type: ItchMessageType, stock_locate: u16) -> ItchHeader {
        ItchHeader {
            message_type,
            stock_locate,
            tracking_number: 1,
            timestamp_ns: 2,
        }
    }

    fn add(reference: u64, stock_locate: u16, shares: u32) -> ItchMessage<'static> {
        ItchMessage::AddOrder(ItchAddOrder {
            header: header(ItchMessageType::AddOrder, stock_locate),
            order_reference_number: reference,
            buy_sell_indicator: b'B',
            shares,
            stock: b"AAPL    ",
            price: 100_000,
        })
    }

    fn cancel(reference: u64, stock_locate: u16, shares: u32) -> ItchMessage<'static> {
        ItchMessage::OrderCancel(ItchOrderCancel {
            header: header(ItchMessageType::OrderCancel, stock_locate),
            order_reference_number: reference,
            canceled_shares: shares,
        })
    }

    fn trade() -> ItchMessage<'static> {
        ItchMessage::Trade(ItchTrade {
            header: header(ItchMessageType::Trade, 0),
            order_reference_number: 0,
            buy_sell_indicator: b'B',
            shares: 10,
            stock: b"AAPL    ",
            price: 100_000,
            match_number: 7,
        })
    }

    fn snapshot_order(reference: u64) -> crate::ItchOrder {
        crate::ItchOrder {
            order_reference_number: reference,
            stock_locate: 1,
            buy_sell_indicator: b'B',
            shares: 100,
            stock: *b"AAPL    ",
            price: 100_000,
            attribution: [b' '; 4],
            has_attribution: false,
        }
    }

    #[test]
    fn snapshot_replay_and_live_processing_are_composed() {
        let mut coordinator = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4).unwrap();
        let incremental = add(11, 1, 25);

        assert_eq!(
            coordinator.observe_message(11, &incremental).unwrap(),
            ItchOrderBookRecoveryDecision::Buffered {
                sequence: 11,
                buffered: 1,
            }
        );
        assert!(coordinator.order_book().is_empty());

        coordinator
            .install_snapshot(10, &[snapshot_order(10)])
            .unwrap();
        assert_eq!(coordinator.state(), RecoveryState::Replaying);
        assert_eq!(coordinator.order_book().len(), 1);

        let decision = coordinator.observe_message(11, &incremental).unwrap();
        assert!(decision.is_applied());
        assert!(matches!(
            decision,
            ItchOrderBookRecoveryDecision::Applied {
                observation: SequenceObservation::Next { received: 11 },
                transition: Some(ItchOrderBookTransition { .. }),
            }
        ));
        assert_eq!(coordinator.buffered_incrementals(), 0);
        coordinator.complete_replay().unwrap();
        assert_eq!(coordinator.state(), RecoveryState::Live);
        assert_eq!(coordinator.order_book().get(11).unwrap().shares, 25);
    }

    #[test]
    fn invalid_book_update_does_not_advance_sequence() {
        let mut coordinator = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4).unwrap();
        coordinator.mark_live(10).unwrap();

        assert!(matches!(
            coordinator.observe_message(11, &cancel(99, 1, 1)),
            Err(ItchOrderBookRecoveryError::OrderBook(
                ItchOrderBookError::MissingOrder {
                    order_reference_number: 99
                }
            ))
        ));
        assert_eq!(coordinator.last_sequence(), Some(10));
        assert_eq!(coordinator.state(), RecoveryState::Live);
    }

    #[test]
    fn non_book_messages_advance_sequence_without_a_transition() {
        let mut coordinator = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4).unwrap();
        coordinator.mark_live(10).unwrap();

        assert_eq!(
            coordinator.observe_message(11, &trade()).unwrap(),
            ItchOrderBookRecoveryDecision::Applied {
                observation: SequenceObservation::Next { received: 11 },
                transition: None,
            }
        );
        assert_eq!(coordinator.last_sequence(), Some(11));
    }

    #[test]
    fn gap_is_reported_without_mutating_the_book() {
        let mut coordinator = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4).unwrap();
        coordinator.mark_live(10).unwrap();
        let incremental = add(11, 1, 25);
        coordinator.observe_message(11, &incremental).unwrap();

        assert_eq!(
            coordinator.observe_message(13, &add(13, 1, 30)).unwrap(),
            ItchOrderBookRecoveryDecision::Gap {
                expected: 12,
                received: 13,
                buffered: 1,
            }
        );
        assert_eq!(coordinator.order_book().len(), 1);
        assert_eq!(coordinator.order_book().get(13), None);
        assert_eq!(coordinator.state(), RecoveryState::GapDetected);
    }

    #[test]
    fn invalid_snapshot_preserves_existing_recovery_state() {
        let mut coordinator = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4).unwrap();
        coordinator.mark_live(10).unwrap();
        coordinator.observe_message(11, &add(11, 1, 25)).unwrap();
        assert_eq!(coordinator.order_book().get(11).unwrap().shares, 25);
        assert!(matches!(
            coordinator.observe_message(13, &add(13, 1, 30)).unwrap(),
            ItchOrderBookRecoveryDecision::Gap { .. }
        ));
        coordinator.request_snapshot().unwrap();

        let invalid = [crate::ItchOrder {
            buy_sell_indicator: b'?',
            ..snapshot_order(20)
        }];
        assert!(matches!(
            coordinator.install_snapshot(11, &invalid),
            Err(ItchOrderBookRecoveryError::Snapshot(
                ItchOrderBookSnapshotError::InvalidOrder { index: 0, .. }
            ))
        ));
        assert_eq!(coordinator.state(), RecoveryState::AwaitingSnapshot);
        assert_eq!(coordinator.last_sequence(), Some(11));
        assert_eq!(coordinator.order_book().get(11).unwrap().shares, 25);
    }

    #[test]
    fn buffer_exhaustion_enters_failed_state_without_applying_payloads() {
        let mut coordinator = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 1).unwrap();
        let first = add(1, 1, 10);
        let second = add(2, 1, 20);

        assert!(matches!(
            coordinator.observe_message(1, &first).unwrap(),
            ItchOrderBookRecoveryDecision::Buffered {
                sequence: 1,
                buffered: 1
            }
        ));
        assert!(matches!(
            coordinator.observe_message(2, &second),
            Err(ItchOrderBookRecoveryError::Recovery(
                RecoveryError::BufferFull { capacity: 1 }
            ))
        ));
        assert_eq!(coordinator.state(), RecoveryState::Failed);
        assert!(coordinator.order_book().is_empty());
    }

    #[test]
    fn constructor_preserves_both_configuration_errors() {
        assert!(matches!(
            ItchOrderBookRecovery::new(SequenceDomain::Channel, 3, 4),
            Err(ItchOrderBookRecoveryError::Configuration(
                ItchOrderBookConfigError::CapacityNotPowerOfTwo { capacity: 3 }
            ))
        ));
        assert!(matches!(
            ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 0),
            Err(ItchOrderBookRecoveryError::Recovery(
                RecoveryError::ZeroBufferCapacity
            ))
        ));
    }
}
