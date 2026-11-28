//! Atomic CME MBP recovery and book-readiness composition.
//!
//! [`CmeMdpMbpRecoveryCoordinator`] deliberately owns only scalar boundaries.
//! This module adds fixed-capacity outright MBP state and an optional, separately
//! baselined two-level implied book. Candidate updates validate before the
//! shared recovery boundary advances, then commit with the accepted sequence.

use std::error::Error;
use std::fmt;

use crate::{
    CmeMdpMbpApply, CmeMdpMbpBook, CmeMdpMbpBookError, CmeMdpMbpLevel,
    CmeMdpMbpRecoveryCoordinator, CmeMdpMbpRecoveryDecision, CmeMdpMbpRecoveryError,
    CmeMdpMbpRecoverySnapshot, CmeMdpMbpRecoveryState, CmeMdpMbpUpdate,
};

/// Failure returned by the composed CME MBP recovery session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpRecoverySessionError {
    /// The candidate book update or snapshot is invalid.
    Book(CmeMdpMbpBookError),
    /// The recovery boundary is invalid for the current session state.
    Recovery(CmeMdpMbpRecoveryError),
    /// An implied-book incremental arrived before an implied baseline was installed.
    ImpliedBookUninitialized,
    /// A trusted implied baseline cannot replace the current live book.
    ImpliedBookAlreadyLive,
}

impl fmt::Display for CmeMdpMbpRecoverySessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Book(error) => write!(formatter, "CME MBP recovery book failed: {error}"),
            Self::Recovery(error) => {
                write!(formatter, "CME MBP recovery boundary failed: {error}")
            }
            Self::ImpliedBookUninitialized => {
                formatter.write_str("CME implied book has no trusted baseline")
            }
            Self::ImpliedBookAlreadyLive => {
                formatter.write_str("cannot replace a live CME implied-book baseline")
            }
        }
    }
}

impl Error for CmeMdpMbpRecoverySessionError {}

impl From<CmeMdpMbpBookError> for CmeMdpMbpRecoverySessionError {
    fn from(value: CmeMdpMbpBookError) -> Self {
        Self::Book(value)
    }
}

impl From<CmeMdpMbpRecoveryError> for CmeMdpMbpRecoverySessionError {
    fn from(value: CmeMdpMbpRecoveryError) -> Self {
        Self::Recovery(value)
    }
}

/// Result of processing one incremental through a recovery session.
///
/// `Applied` is the only outcome that mutates the book. Other outcomes expose
/// the scalar recovery decision and require the host to retain, discard, or
/// recover the corresponding payload according to its bounded queue policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpRecoverySessionDecision {
    /// The update was applied atomically to the live book.
    Applied {
        /// Incremental packet sequence.
        packet_sequence: u32,
        /// Instrument `RptSeq` carried by the update.
        rpt_seq: u32,
        /// Book mutation result.
        book: CmeMdpMbpApply,
    },
    /// The update is outside the live book and must be retained for replay.
    Boundary(CmeMdpMbpRecoveryDecision),
}

impl CmeMdpMbpRecoverySessionDecision {
    /// Returns whether this decision committed a book mutation.
    pub const fn is_applied(self) -> bool {
        matches!(self, Self::Applied { .. })
    }

    /// Returns the book mutation when the update was applied.
    pub const fn book_apply(self) -> Option<CmeMdpMbpApply> {
        match self {
            Self::Applied { book, .. } => Some(book),
            Self::Boundary(_) => None,
        }
    }

    /// Returns the underlying recovery decision.
    pub const fn recovery_decision(self) -> CmeMdpMbpRecoveryDecision {
        match self {
            Self::Applied {
                packet_sequence,
                rpt_seq,
                ..
            } => CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence,
                rpt_seq,
            },
            Self::Boundary(decision) => decision,
        }
    }
}

/// Fixed-capacity CME book state and recovery boundary for one instrument.
///
/// The session is the convenient composition boundary for a profile that
/// wants the library to own outright and optional implied book readiness. It
/// does not own packet buffers,
/// retained incrementals, SBE messages, or transport connections. A live
/// update is first applied to a copied book candidate; only after that
/// validation succeeds does the coordinator advance. Snapshot installation
/// follows the same order. This prevents a malformed book payload from
/// claiming a sequence boundary that the book never accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpRecoverySession<const CAPACITY: usize> {
    book: CmeMdpMbpBook<CAPACITY>,
    implied_book: Option<CmeMdpMbpBook<2>>,
    implied_expected: bool,
    recovery: CmeMdpMbpRecoveryCoordinator,
}

impl<const CAPACITY: usize> CmeMdpMbpRecoverySession<CAPACITY> {
    /// Creates an empty recovery session for one instrument.
    pub fn new(security_id: i32, depth: usize) -> Result<Self, CmeMdpMbpRecoverySessionError> {
        Ok(Self {
            book: CmeMdpMbpBook::new(security_id, depth)?,
            implied_book: None,
            implied_expected: false,
            recovery: CmeMdpMbpRecoveryCoordinator::new(security_id),
        })
    }

    /// Returns the instrument `SecurityID` owned by the session.
    pub const fn security_id(&self) -> i32 {
        self.recovery.security_id()
    }

    /// Returns the configured MBP storage depth.
    pub const fn depth(&self) -> usize {
        self.book.depth()
    }

    /// Returns the current recovery/readiness state.
    pub const fn state(&self) -> CmeMdpMbpRecoveryState {
        self.recovery.state()
    }

    /// Returns whether the book is ready for live consumers.
    ///
    /// `Ready` means a snapshot is installed but replay is still pending, so
    /// it intentionally returns `false`. Only the `Live` state permits a
    /// strategy or downstream adapter to treat the book as current.
    pub const fn is_ready(&self) -> bool {
        matches!(self.state(), CmeMdpMbpRecoveryState::Live)
    }

    /// Returns the current immutable book view.
    pub const fn book(&self) -> &CmeMdpMbpBook<CAPACITY> {
        &self.book
    }

    /// Returns the implied book only when a trusted two-level baseline exists.
    pub const fn implied_book(&self) -> Option<&CmeMdpMbpBook<2>> {
        self.implied_book.as_ref()
    }

    /// Installs a complete, validated two-level implied-book baseline.
    ///
    /// Call this when the host's trusted snapshot includes CME implied depth,
    /// before `mark_live` or before completing recovery. The instrument's
    /// eligibility is determined from its Security Definition; non-eligible
    /// instruments can leave the implied book uninitialized.
    pub fn install_implied_snapshot(
        &mut self,
        bids: &[CmeMdpMbpLevel],
        offers: &[CmeMdpMbpLevel],
    ) -> Result<(), CmeMdpMbpRecoverySessionError> {
        if self.is_ready() {
            return Err(CmeMdpMbpRecoverySessionError::ImpliedBookAlreadyLive);
        }
        let mut candidate = CmeMdpMbpBook::new(self.security_id(), 2)?;
        candidate.install_snapshot(bids, offers)?;
        self.implied_book = Some(candidate);
        self.implied_expected = true;
        Ok(())
    }

    /// Returns the current recovery boundary view.
    pub const fn recovery(&self) -> &CmeMdpMbpRecoveryCoordinator {
        &self.recovery
    }

    /// Installs the initial packet, `RptSeq`, and timestamp live boundary.
    pub fn mark_live(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Result<(), CmeMdpMbpRecoverySessionError> {
        self.recovery
            .mark_live(packet_sequence, rpt_seq, transact_time_ns)
            .map_err(Into::into)
    }

    /// Marks the session fail-closed until a recovery cycle completes.
    pub fn mark_recovery_required(&mut self) -> Result<(), CmeMdpMbpRecoverySessionError> {
        self.recovery.mark_recovery_required().map_err(Into::into)
    }

    /// Closes this session and empties its MBP book for a CME channel reset.
    ///
    /// The recovery state changes before the infallible book clear, so a
    /// rejected transition leaves both owners unchanged. Daily statistics are
    /// outside this MBP session and must follow the current CME recovery rules.
    pub(crate) fn invalidate_for_channel_reset(
        &mut self,
    ) -> Result<(), CmeMdpMbpRecoverySessionError> {
        let mut candidate = *self;
        candidate.mark_recovery_required()?;
        candidate.book.reset();
        candidate.implied_book = None;
        *self = candidate;
        Ok(())
    }

    /// Records validated channel progress without changing this instrument's book,
    /// `RptSeq`, event time or readiness. Quiet instruments can thereby reach a
    /// snapshot's channel boundary even when only other instruments updated.
    ///
    /// # Errors
    /// Uninitialized/failed recovery or regressing channel progress preserves
    /// both the recovery coordinator and book. The caller owns packet admission.
    pub fn observe_channel_progress(
        &mut self,
        packet_sequence: u32,
    ) -> Result<(), CmeMdpMbpRecoverySessionError> {
        self.recovery
            .observe_channel_progress(packet_sequence)
            .map_err(Into::into)
    }

    /// Observes and, when live, applies one incremental update atomically.
    ///
    /// A non-live update is classified by the coordinator but never applied
    /// to the book. A live update is first applied to a copied book; if book
    /// validation succeeds, the sequence boundary and copied book are both
    /// committed. If either validation fails, neither state owner is advanced.
    pub fn observe_incremental(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
        update: CmeMdpMbpUpdate,
    ) -> Result<CmeMdpMbpRecoverySessionDecision, CmeMdpMbpRecoverySessionError> {
        self.ensure_update_identity(update)?;
        if !self.is_ready() {
            return Ok(CmeMdpMbpRecoverySessionDecision::Boundary(
                self.recovery
                    .observe_incremental(packet_sequence, rpt_seq, transact_time_ns)?,
            ));
        }

        let mut candidate = self.book;
        let book = candidate.apply(update)?;
        let decision =
            self.recovery
                .observe_incremental(packet_sequence, rpt_seq, transact_time_ns)?;
        match decision {
            CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence,
                rpt_seq,
            } => {
                self.book = candidate;
                Ok(CmeMdpMbpRecoverySessionDecision::Applied {
                    packet_sequence,
                    rpt_seq,
                    book,
                })
            }
            decision => Ok(CmeMdpMbpRecoverySessionDecision::Boundary(decision)),
        }
    }

    /// Observes one implied-book update against this instrument's `RptSeq`.
    ///
    /// The outright book is unchanged. A live update is applied to a copied
    /// two-level candidate before the shared recovery coordinator advances.
    ///
    /// # Errors
    /// Rejects updates before a trusted implied baseline, invalid rows, and
    /// sequence errors without mutating either book or the recovery boundary.
    pub fn observe_implied_incremental(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
        update: CmeMdpMbpUpdate,
    ) -> Result<CmeMdpMbpRecoverySessionDecision, CmeMdpMbpRecoverySessionError> {
        self.ensure_update_identity(update)?;
        if !self.is_ready() {
            return Ok(CmeMdpMbpRecoverySessionDecision::Boundary(
                self.recovery
                    .observe_incremental(packet_sequence, rpt_seq, transact_time_ns)?,
            ));
        }
        let mut candidate = self
            .implied_book
            .ok_or(CmeMdpMbpRecoverySessionError::ImpliedBookUninitialized)?;
        let book = candidate.apply(update)?;
        let decision =
            self.recovery
                .observe_incremental(packet_sequence, rpt_seq, transact_time_ns)?;
        match decision {
            CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence,
                rpt_seq,
            } => {
                self.implied_book = Some(candidate);
                Ok(CmeMdpMbpRecoverySessionDecision::Applied {
                    packet_sequence,
                    rpt_seq,
                    book,
                })
            }
            decision => Ok(CmeMdpMbpRecoverySessionDecision::Boundary(decision)),
        }
    }

    /// Classifies or applies one caller-retained incremental during replay.
    ///
    /// Only a `Ready` session may apply replay data. The candidate book is
    /// validated before the coordinator advances, using the same atomic rule
    /// as live updates.
    pub fn observe_replay_incremental(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
        update: CmeMdpMbpUpdate,
    ) -> Result<CmeMdpMbpRecoverySessionDecision, CmeMdpMbpRecoverySessionError> {
        self.ensure_update_identity(update)?;
        if self.state() != CmeMdpMbpRecoveryState::Ready {
            return Ok(CmeMdpMbpRecoverySessionDecision::Boundary(
                self.recovery.observe_replay_incremental(
                    packet_sequence,
                    rpt_seq,
                    transact_time_ns,
                )?,
            ));
        }

        let mut candidate = self.book;
        let book = candidate.apply(update)?;
        let decision =
            self.recovery
                .observe_replay_incremental(packet_sequence, rpt_seq, transact_time_ns)?;
        match decision {
            CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence,
                rpt_seq,
            } => {
                self.book = candidate;
                Ok(CmeMdpMbpRecoverySessionDecision::Applied {
                    packet_sequence,
                    rpt_seq,
                    book,
                })
            }
            decision => Ok(CmeMdpMbpRecoverySessionDecision::Boundary(decision)),
        }
    }

    /// Offers and, when accepted, atomically installs one decoded snapshot.
    ///
    /// The levels are validated against a copied book before the snapshot
    /// boundary is offered to the coordinator. A pending or rejected boundary
    /// leaves the current book untouched. An accepted boundary commits the
    /// candidate outright book and invalidates any prior implied baseline; the
    /// host must restore required implied depth before completing recovery. The
    /// session remains not-ready until
    /// [`Self::complete_snapshot_installation`] and replay complete.
    pub fn observe_snapshot(
        &mut self,
        snapshot: CmeMdpMbpRecoverySnapshot,
        bids: &[CmeMdpMbpLevel],
        offers: &[CmeMdpMbpLevel],
    ) -> Result<CmeMdpMbpRecoverySessionDecision, CmeMdpMbpRecoverySessionError> {
        let mut candidate = self.book;
        candidate.install_snapshot(bids, offers)?;
        let decision = self.recovery.observe_snapshot(snapshot)?;
        if matches!(decision, CmeMdpMbpRecoveryDecision::SnapshotAccepted { .. }) {
            self.book = candidate;
            self.implied_book = None;
        }
        Ok(CmeMdpMbpRecoverySessionDecision::Boundary(decision))
    }

    /// Confirms that the accepted snapshot is installed and replay may begin.
    pub fn complete_snapshot_installation(&mut self) -> Result<(), CmeMdpMbpRecoverySessionError> {
        self.recovery
            .complete_snapshot_installation()
            .map_err(Into::into)
    }

    /// Completes retained incremental replay and returns the session to live.
    pub fn complete_recovery(
        &mut self,
        replayed_through_packet: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Result<(), CmeMdpMbpRecoverySessionError> {
        if self.implied_expected && self.implied_book.is_none() {
            return Err(CmeMdpMbpRecoverySessionError::ImpliedBookUninitialized);
        }
        self.recovery
            .complete_recovery(replayed_through_packet, rpt_seq, transact_time_ns)
            .map_err(Into::into)
    }

    /// Clears book and recovery state for a new instrument lifecycle.
    pub const fn reset(&mut self) {
        self.book.reset();
        self.implied_book = None;
        self.implied_expected = false;
        self.recovery.reset();
    }

    fn ensure_update_identity(
        &self,
        update: CmeMdpMbpUpdate,
    ) -> Result<(), CmeMdpMbpRecoverySessionError> {
        if update.security_id != self.security_id() {
            return Err(CmeMdpMbpBookError::SecurityMismatch {
                expected: self.security_id(),
                received: update.security_id,
            }
            .into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(price: i64, level: usize) -> CmeMdpMbpUpdate {
        CmeMdpMbpUpdate::new(
            7,
            crate::CmeMdpMbpSide::Bid,
            crate::CmeMdpMbpUpdateAction::New,
            level,
            CmeMdpMbpLevel::new(price, 10, 1),
        )
    }

    fn snapshot(sequence: u32, rpt_seq: u32, time_ns: u64) -> CmeMdpMbpRecoverySnapshot {
        CmeMdpMbpRecoverySnapshot::new(7, sequence, rpt_seq, time_ns)
    }

    #[test]
    fn applies_live_update_only_after_both_state_owners_validate() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.mark_live(10, 20, 1_000).unwrap();
        let decision = session.observe_incremental(11, 21, 1_001, update(100, 1));
        assert!(matches!(
            decision,
            Ok(CmeMdpMbpRecoverySessionDecision::Applied {
                packet_sequence: 11,
                rpt_seq: 21,
                book: CmeMdpMbpApply::Inserted { .. }
            })
        ));
        assert_eq!(session.book().best_bid().unwrap().price, 100);
        assert_eq!(session.recovery().last_packet_sequence(), Some(11));
    }

    #[test]
    fn implied_updates_share_rptseq_without_mutating_the_outright_book() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session
            .install_implied_snapshot(&[CmeMdpMbpLevel::new(100, 5, 1)], &[])
            .unwrap();
        session.mark_live(10, 20, 1_000).unwrap();
        let update = CmeMdpMbpUpdate::new(
            7,
            crate::CmeMdpMbpSide::Bid,
            crate::CmeMdpMbpUpdateAction::Change,
            1,
            CmeMdpMbpLevel::new(100, 8, 2),
        );

        assert!(session
            .observe_implied_incremental(11, 21, 1_001, update)
            .unwrap()
            .is_applied());
        assert_eq!(session.recovery().last_rpt_seq(), Some(21));
        assert_eq!(session.book().bid(1).unwrap(), None);
        assert_eq!(
            session
                .implied_book()
                .unwrap()
                .bid(1)
                .unwrap()
                .unwrap()
                .quantity,
            8
        );
    }

    #[test]
    fn implied_update_without_a_baseline_preserves_sequence_and_book_state() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.mark_live(10, 20, 1_000).unwrap();
        let update = CmeMdpMbpUpdate::new(
            7,
            crate::CmeMdpMbpSide::Bid,
            crate::CmeMdpMbpUpdateAction::New,
            1,
            CmeMdpMbpLevel::new(100, 8, 2),
        );

        assert_eq!(
            session.observe_implied_incremental(11, 21, 1_001, update),
            Err(CmeMdpMbpRecoverySessionError::ImpliedBookUninitialized)
        );
        assert_eq!(session.recovery().last_rpt_seq(), Some(20));
        assert!(session.implied_book().is_none());
        assert_eq!(session.book().bid(1).unwrap(), None);
    }

    #[test]
    fn implied_recovery_requires_a_new_baseline_before_reopening() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.install_implied_snapshot(&[], &[]).unwrap();
        session.mark_live(100, 20, 1_000).unwrap();
        session.mark_recovery_required().unwrap();
        session
            .observe_snapshot(snapshot(100, 20, 1_000), &[], &[])
            .unwrap();
        session.complete_snapshot_installation().unwrap();

        assert_eq!(
            session.complete_recovery(100, 20, 1_000),
            Err(CmeMdpMbpRecoverySessionError::ImpliedBookUninitialized)
        );
        assert!(!session.is_ready());
        session.install_implied_snapshot(&[], &[]).unwrap();
        session.complete_recovery(100, 20, 1_000).unwrap();
        assert!(session.is_ready());
    }

    #[test]
    fn malformed_live_update_does_not_advance_recovery_boundary() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.mark_live(10, 20, 1_000).unwrap();
        assert!(matches!(
            session.observe_incremental(11, 21, 1_001, update(100, 2)),
            Err(CmeMdpMbpRecoverySessionError::Book(
                CmeMdpMbpBookError::NonContiguousLevel { .. }
            ))
        ));
        assert_eq!(session.recovery().last_packet_sequence(), Some(10));
        assert!(session.book().is_empty());
    }

    #[test]
    fn snapshot_installation_and_replay_gate_readiness() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.mark_live(100, 20, 1_000).unwrap();
        session.mark_recovery_required().unwrap();
        let buffered = session
            .observe_incremental(101, 21, 1_001, update(100, 1))
            .unwrap();
        assert!(matches!(
            buffered,
            CmeMdpMbpRecoverySessionDecision::Boundary(CmeMdpMbpRecoveryDecision::Buffered { .. })
        ));

        let accepted = session
            .observe_snapshot(
                snapshot(100, 20, 1_000),
                &[CmeMdpMbpLevel::new(99, 5, 1)],
                &[],
            )
            .unwrap();
        assert!(matches!(
            accepted,
            CmeMdpMbpRecoverySessionDecision::Boundary(
                CmeMdpMbpRecoveryDecision::SnapshotAccepted { .. }
            )
        ));
        assert!(!session.is_ready());
        session.complete_snapshot_installation().unwrap();
        assert_eq!(session.state(), CmeMdpMbpRecoveryState::Ready);

        let replayed = session
            .observe_replay_incremental(101, 21, 1_001, update(100, 1))
            .unwrap();
        assert!(replayed.is_applied());
        session.complete_recovery(101, 21, 1_001).unwrap();
        assert!(session.is_ready());
        assert_eq!(session.book().best_bid().unwrap().price, 100);
    }

    #[test]
    fn invalid_snapshot_does_not_change_book_or_accept_boundary() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.mark_live(100, 20, 1_000).unwrap();
        session.mark_recovery_required().unwrap();
        assert!(matches!(
            session.observe_snapshot(
                snapshot(100, 20, 1_000),
                &[],
                &[CmeMdpMbpLevel::new(2, 1, 1), CmeMdpMbpLevel::new(1, 1, 1),],
            ),
            Err(CmeMdpMbpRecoverySessionError::Book(
                CmeMdpMbpBookError::SnapshotNotSorted { .. }
            ))
        ));
        assert_eq!(session.state(), CmeMdpMbpRecoveryState::RecoveryRequired);
        assert!(session.book().is_empty());
    }

    #[test]
    fn rejects_updates_for_another_instrument_before_recovery_changes() {
        let mut session = CmeMdpMbpRecoverySession::<4>::new(7, 2).unwrap();
        session.mark_live(100, 20, 1_000).unwrap();
        let wrong = CmeMdpMbpUpdate {
            security_id: 8,
            ..update(100, 1)
        };
        assert!(matches!(
            session.observe_incremental(101, 21, 1_001, wrong),
            Err(CmeMdpMbpRecoverySessionError::Book(
                CmeMdpMbpBookError::SecurityMismatch { .. }
            ))
        ));
        assert_eq!(session.recovery().last_packet_sequence(), Some(100));
    }
}
