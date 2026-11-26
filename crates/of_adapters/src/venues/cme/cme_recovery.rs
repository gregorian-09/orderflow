//! CME MBP snapshot and incremental recovery coordination.
//!
//! CME packet arbitration, instrument `RptSeq`, book mutation, and market
//! recovery are separate boundaries. This module coordinates only the
//! relationship between an instrument's incremental packet observations and a
//! decoded Market Recovery Snapshot. It deliberately does not retain message
//! payloads, queue incrementals, decode SBE templates, or open a transport.

use std::error::Error;
use std::fmt;

/// Readiness state for one instrument's CME MBP recovery boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpRecoveryState {
    /// No authoritative live sequence boundary has been installed.
    AwaitingLiveBoundary,
    /// Incrementals may be applied to the verified book.
    Live,
    /// An external sequence or book check requires market recovery.
    RecoveryRequired,
    /// A snapshot boundary has been accepted and the host is synchronizing it
    /// with incrementals retained outside this coordinator.
    Synchronizing,
    /// The snapshot has been installed; the host is replaying retained
    /// incrementals before returning to live application.
    Ready,
    /// A recovery invariant failed and an explicit reset is required.
    Failed,
}

/// Operation named by an invalid CME recovery transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpRecoveryOperation {
    /// Install the initial live boundary.
    MarkLive,
    /// Mark a live instrument as requiring recovery.
    MarkRecoveryRequired,
    /// Observe one incremental boundary.
    ObserveIncremental,
    /// Replay one caller-retained incremental after snapshot installation.
    ObserveReplayIncremental,
    /// Observe one decoded market-recovery snapshot.
    ObserveSnapshot,
    /// Confirm that the caller atomically installed the snapshot book.
    CompleteSnapshotInstallation,
    /// Confirm that the caller replayed every retained incremental.
    CompleteRecovery,
    /// Advance a validated channel boundary without inventing an instrument update.
    ObserveChannelProgress,
}

/// Failure returned by [`CmeMdpMbpRecoveryCoordinator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpRecoveryError {
    /// An operation is not valid in the current state.
    InvalidTransition {
        /// Current coordinator state.
        state: CmeMdpMbpRecoveryState,
        /// Operation the caller attempted.
        operation: CmeMdpMbpRecoveryOperation,
    },
    /// An incremental packet sequence regressed after packet arbitration.
    PacketRegression {
        /// Most recent packet sequence observed.
        last: u32,
        /// Older sequence supplied by the caller.
        received: u32,
    },
    /// The snapshot refers to an instrument owned by another coordinator.
    SecurityMismatch {
        /// Coordinator instrument identifier.
        expected: i32,
        /// Snapshot instrument identifier.
        received: i32,
    },
    /// The snapshot boundary is ahead of the latest incremental boundary.
    SnapshotAhead {
        /// Snapshot tag 369 value.
        snapshot_sequence: u32,
        /// Latest accepted incremental packet sequence.
        latest_sequence: u32,
    },
    /// The caller tried to finish installation before a snapshot was accepted.
    SnapshotMissing,
    /// The caller tried to finish recovery before replaying the latest packet.
    ReplayBehind {
        /// Latest packet observed while synchronizing.
        expected: u32,
        /// Packet through which the caller says it replayed.
        received: u32,
    },
}

impl fmt::Display for CmeMdpMbpRecoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTransition { state, operation } => write!(
                formatter,
                "CME MBP recovery operation {operation:?} is invalid in state {state:?}"
            ),
            Self::PacketRegression { last, received } => write!(
                formatter,
                "CME MBP packet sequence regressed from {last} to {received}"
            ),
            Self::SecurityMismatch { expected, received } => write!(
                formatter,
                "CME MBP recovery security mismatch: expected {expected}, received {received}"
            ),
            Self::SnapshotAhead {
                snapshot_sequence,
                latest_sequence,
            } => write!(
                formatter,
                "CME MBP snapshot sequence {snapshot_sequence} is ahead of latest incremental {latest_sequence}"
            ),
            Self::SnapshotMissing => formatter.write_str("CME MBP recovery snapshot is missing"),
            Self::ReplayBehind { expected, received } => write!(
                formatter,
                "CME MBP recovery replay ends at {received}, behind required packet {expected}"
            ),
        }
    }
}

impl Error for CmeMdpMbpRecoveryError {}

/// A decoded CME Market Recovery Snapshot boundary.
///
/// The fields correspond to the profile-decoded recovery message: tag 48
/// `SecurityID`, tag 369 `LastMsgSeqNumProcessed`, tag 83 `RptSeq`, and tag 60
/// `TransactTime`. The coordinator does not retain the snapshot's SBE bytes or
/// book levels; the host installs those through its selected book state owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpRecoverySnapshot {
    security_id: i32,
    last_msg_seq_num_processed: u32,
    rpt_seq: u32,
    transact_time_ns: u64,
}

impl CmeMdpMbpRecoverySnapshot {
    /// Creates one decoded snapshot boundary.
    pub const fn new(
        security_id: i32,
        last_msg_seq_num_processed: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Self {
        Self {
            security_id,
            last_msg_seq_num_processed,
            rpt_seq,
            transact_time_ns,
        }
    }

    /// Returns tag 48 `SecurityID`.
    pub const fn security_id(self) -> i32 {
        self.security_id
    }

    /// Returns tag 369 `LastMsgSeqNumProcessed`.
    pub const fn last_msg_seq_num_processed(self) -> u32 {
        self.last_msg_seq_num_processed
    }

    /// Returns tag 83 `RptSeq` represented by the snapshot.
    pub const fn rpt_seq(self) -> u32 {
        self.rpt_seq
    }

    /// Returns tag 60 `TransactTime` in UTC nanoseconds.
    pub const fn transact_time_ns(self) -> u64 {
        self.transact_time_ns
    }
}

/// Classification returned while coordinating a CME snapshot and live feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpRecoveryDecision {
    /// An incremental was applied to a live book by the caller.
    Applied {
        /// Incremental packet sequence.
        packet_sequence: u32,
        /// Instrument `RptSeq` carried by the update.
        rpt_seq: u32,
    },
    /// An incremental must be retained by the caller until recovery replay.
    Buffered {
        /// Incremental packet sequence.
        packet_sequence: u32,
        /// Instrument `RptSeq` carried by the update.
        rpt_seq: u32,
    },
    /// An incremental is already represented by the accepted snapshot boundary.
    Discarded {
        /// Incremental packet sequence discarded by the caller.
        packet_sequence: u32,
        /// Snapshot tag 369 boundary.
        snapshot_sequence: u32,
    },
    /// A snapshot cannot be finalized until the live feed reaches tag 369.
    SnapshotPending {
        /// Snapshot tag 369 boundary still required.
        snapshot_sequence: u32,
        /// Latest incremental packet seen so far.
        latest_sequence: u32,
    },
    /// The snapshot and incremental stream describe different event times at
    /// the same packet boundary; the host must use another recovery cycle.
    SnapshotNeedsNextCycle {
        /// Snapshot tag 60 value.
        snapshot_time_ns: u64,
        /// Incremental tag 60 value.
        incremental_time_ns: u64,
    },
    /// The snapshot boundary was accepted and may be installed into the book.
    SnapshotAccepted {
        /// Snapshot tag 369 boundary.
        snapshot_sequence: u32,
        /// Snapshot tag 83 boundary.
        rpt_seq: u32,
    },
}

/// Allocation-free CME MBP recovery coordinator for one `SecurityID`.
///
/// The caller owns the book, snapshot payload, and any bounded queue of live
/// incrementals. The coordinator records only scalar sequence and timestamp
/// boundaries. It must be used after [`crate::CmeMdpArbitrator`] has admitted a
/// packet and alongside [`crate::CmeMdpInstrumentSequenceTable`] for tag 83.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpRecoveryCoordinator {
    security_id: i32,
    state: CmeMdpMbpRecoveryState,
    last_packet_sequence: Option<u32>,
    last_channel_sequence: Option<u32>,
    last_rpt_seq: Option<u32>,
    last_transact_time_ns: Option<u64>,
    snapshot: Option<CmeMdpMbpRecoverySnapshot>,
}

impl CmeMdpMbpRecoveryCoordinator {
    /// Creates an uninitialized coordinator for one instrument.
    pub const fn new(security_id: i32) -> Self {
        Self {
            security_id,
            state: CmeMdpMbpRecoveryState::AwaitingLiveBoundary,
            last_packet_sequence: None,
            last_channel_sequence: None,
            last_rpt_seq: None,
            last_transact_time_ns: None,
            snapshot: None,
        }
    }

    /// Returns the instrument identifier owned by this coordinator.
    pub const fn security_id(&self) -> i32 {
        self.security_id
    }

    /// Returns the current recovery/readiness state.
    pub const fn state(&self) -> CmeMdpMbpRecoveryState {
        self.state
    }

    /// Returns the last instrument-update or explicitly installed/completed
    /// recovery boundary. Channel-only progress never changes this evidence.
    pub const fn last_packet_sequence(&self) -> Option<u32> {
        self.last_packet_sequence
    }

    /// Returns the latest admitted channel boundary, including packets without
    /// an update for this instrument. Instrument evidence remains available
    /// separately through [`Self::last_packet_sequence`], `last_rpt_seq` and
    /// `last_transact_time_ns`.
    pub const fn last_channel_sequence(&self) -> Option<u32> {
        self.last_channel_sequence
    }

    /// Advances channel progress without changing instrument `RptSeq` or event time.
    ///
    /// Call only after the channel owner validated/admitted the whole packet.
    /// This allows quiet instruments to reach a snapshot's channel-scoped tag
    /// 369 boundary without fabricating an incremental update or timestamp.
    /// Equal boundaries are idempotent. This does not mark recovery complete,
    /// clear a snapshot, update a book or establish transport continuity itself.
    ///
    /// # Errors
    /// Uninitialized/failed recovery or a regressing channel boundary rejects
    /// without changing any state. Subsequent live instrument observations must
    /// respect this admitted channel boundary; replay has its separate API.
    pub fn observe_channel_progress(
        &mut self,
        packet_sequence: u32,
    ) -> Result<(), CmeMdpMbpRecoveryError> {
        if matches!(
            self.state,
            CmeMdpMbpRecoveryState::AwaitingLiveBoundary | CmeMdpMbpRecoveryState::Failed
        ) {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::ObserveChannelProgress));
        }
        if let Some(last) = self.last_channel_sequence {
            if packet_sequence < last {
                return Err(CmeMdpMbpRecoveryError::PacketRegression {
                    last,
                    received: packet_sequence,
                });
            }
        }
        self.last_channel_sequence = Some(packet_sequence);
        Ok(())
    }

    /// Returns the most recent instrument `RptSeq` supplied by the profile.
    pub const fn last_rpt_seq(&self) -> Option<u32> {
        self.last_rpt_seq
    }

    /// Returns the most recent instrument transaction timestamp.
    pub const fn last_transact_time_ns(&self) -> Option<u64> {
        self.last_transact_time_ns
    }

    /// Returns the accepted snapshot boundary, if one exists.
    pub const fn snapshot(&self) -> Option<CmeMdpMbpRecoverySnapshot> {
        self.snapshot
    }

    /// Installs the initial live boundary for an instrument.
    pub fn mark_live(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Result<(), CmeMdpMbpRecoveryError> {
        if self.state != CmeMdpMbpRecoveryState::AwaitingLiveBoundary {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::MarkLive));
        }
        self.last_packet_sequence = Some(packet_sequence);
        self.last_channel_sequence = Some(packet_sequence);
        self.last_rpt_seq = Some(rpt_seq);
        self.last_transact_time_ns = Some(transact_time_ns);
        self.state = CmeMdpMbpRecoveryState::Live;
        Ok(())
    }

    /// Marks the instrument fail-closed after a packet or instrument gap.
    pub fn mark_recovery_required(&mut self) -> Result<(), CmeMdpMbpRecoveryError> {
        match self.state {
            CmeMdpMbpRecoveryState::Live | CmeMdpMbpRecoveryState::Ready => {
                self.state = CmeMdpMbpRecoveryState::RecoveryRequired;
                self.snapshot = None;
                Ok(())
            }
            CmeMdpMbpRecoveryState::RecoveryRequired | CmeMdpMbpRecoveryState::Synchronizing => {
                Ok(())
            }
            state => Err(CmeMdpMbpRecoveryError::InvalidTransition {
                state,
                operation: CmeMdpMbpRecoveryOperation::MarkRecoveryRequired,
            }),
        }
    }

    /// Observes one already packet-arbitrated instrument update.
    ///
    /// In a recovery state this method classifies the update for the caller's
    /// external bounded queue. It never stores the update payload.
    pub fn observe_incremental(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Result<CmeMdpMbpRecoveryDecision, CmeMdpMbpRecoveryError> {
        if matches!(
            self.state,
            CmeMdpMbpRecoveryState::AwaitingLiveBoundary | CmeMdpMbpRecoveryState::Failed
        ) {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::ObserveIncremental));
        }
        if let Some(last) = self.last_channel_sequence {
            if packet_sequence < last {
                return Err(CmeMdpMbpRecoveryError::PacketRegression {
                    last,
                    received: packet_sequence,
                });
            }
        }
        self.last_packet_sequence = Some(packet_sequence);
        self.last_channel_sequence = Some(packet_sequence);
        self.last_rpt_seq = Some(rpt_seq);
        self.last_transact_time_ns = Some(transact_time_ns);

        if self.state == CmeMdpMbpRecoveryState::Live {
            return Ok(CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence,
                rpt_seq,
            });
        }

        let Some(snapshot) = self.snapshot else {
            return Ok(CmeMdpMbpRecoveryDecision::Buffered {
                packet_sequence,
                rpt_seq,
            });
        };
        if packet_sequence < snapshot.last_msg_seq_num_processed {
            return Ok(CmeMdpMbpRecoveryDecision::Discarded {
                packet_sequence,
                snapshot_sequence: snapshot.last_msg_seq_num_processed,
            });
        }
        if packet_sequence == snapshot.last_msg_seq_num_processed {
            if transact_time_ns == snapshot.transact_time_ns {
                return Ok(CmeMdpMbpRecoveryDecision::Discarded {
                    packet_sequence,
                    snapshot_sequence: snapshot.last_msg_seq_num_processed,
                });
            }
            self.state = CmeMdpMbpRecoveryState::RecoveryRequired;
            self.snapshot = None;
            return Ok(CmeMdpMbpRecoveryDecision::SnapshotNeedsNextCycle {
                snapshot_time_ns: snapshot.transact_time_ns,
                incremental_time_ns: transact_time_ns,
            });
        }
        Ok(CmeMdpMbpRecoveryDecision::Buffered {
            packet_sequence,
            rpt_seq,
        })
    }

    /// Classifies one caller-retained incremental during snapshot replay.
    ///
    /// Replay is intentionally separate from [`Self::observe_incremental`].
    /// Live arrivals must be monotonic after packet arbitration, while a
    /// caller-owned recovery queue is replayed from the snapshot boundary and
    /// therefore legitimately contains packet numbers older than the latest
    /// live packet observed by this coordinator.
    pub fn observe_replay_incremental(
        &mut self,
        packet_sequence: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Result<CmeMdpMbpRecoveryDecision, CmeMdpMbpRecoveryError> {
        if self.state != CmeMdpMbpRecoveryState::Ready {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::ObserveReplayIncremental));
        }
        let snapshot = self
            .snapshot
            .ok_or(CmeMdpMbpRecoveryError::SnapshotMissing)?;
        if packet_sequence < snapshot.last_msg_seq_num_processed {
            return Ok(CmeMdpMbpRecoveryDecision::Discarded {
                packet_sequence,
                snapshot_sequence: snapshot.last_msg_seq_num_processed,
            });
        }
        if packet_sequence == snapshot.last_msg_seq_num_processed {
            if transact_time_ns == snapshot.transact_time_ns {
                return Ok(CmeMdpMbpRecoveryDecision::Discarded {
                    packet_sequence,
                    snapshot_sequence: snapshot.last_msg_seq_num_processed,
                });
            }
            self.state = CmeMdpMbpRecoveryState::RecoveryRequired;
            self.snapshot = None;
            return Ok(CmeMdpMbpRecoveryDecision::SnapshotNeedsNextCycle {
                snapshot_time_ns: snapshot.transact_time_ns,
                incremental_time_ns: transact_time_ns,
            });
        }
        Ok(CmeMdpMbpRecoveryDecision::Applied {
            packet_sequence,
            rpt_seq,
        })
    }

    /// Offers one decoded market-recovery snapshot boundary.
    ///
    /// The snapshot is accepted only after the live feed has reached tag 369.
    /// If the two streams meet at the same packet but carry different event
    /// timestamps, the coordinator rejects that cycle and remains fail-closed.
    pub fn observe_snapshot(
        &mut self,
        snapshot: CmeMdpMbpRecoverySnapshot,
    ) -> Result<CmeMdpMbpRecoveryDecision, CmeMdpMbpRecoveryError> {
        if snapshot.security_id != self.security_id {
            return Err(CmeMdpMbpRecoveryError::SecurityMismatch {
                expected: self.security_id,
                received: snapshot.security_id,
            });
        }
        if !matches!(
            self.state,
            CmeMdpMbpRecoveryState::RecoveryRequired
                | CmeMdpMbpRecoveryState::Synchronizing
                | CmeMdpMbpRecoveryState::Ready
        ) {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::ObserveSnapshot));
        }
        let Some(latest_sequence) = self.last_channel_sequence else {
            self.state = CmeMdpMbpRecoveryState::Synchronizing;
            return Ok(CmeMdpMbpRecoveryDecision::SnapshotPending {
                snapshot_sequence: snapshot.last_msg_seq_num_processed,
                latest_sequence: 0,
            });
        };
        if snapshot.last_msg_seq_num_processed > latest_sequence {
            self.state = CmeMdpMbpRecoveryState::Synchronizing;
            return Ok(CmeMdpMbpRecoveryDecision::SnapshotPending {
                snapshot_sequence: snapshot.last_msg_seq_num_processed,
                latest_sequence,
            });
        }
        // Channel-only progress cannot invent matching instrument event-time
        // evidence. Retain the exact instrument boundary for this comparison,
        // including when the channel has subsequently progressed further.
        if Some(snapshot.last_msg_seq_num_processed) == self.last_packet_sequence {
            if let Some(incremental_time_ns) = self.last_transact_time_ns {
                if incremental_time_ns != snapshot.transact_time_ns {
                    self.state = CmeMdpMbpRecoveryState::RecoveryRequired;
                    self.snapshot = None;
                    return Ok(CmeMdpMbpRecoveryDecision::SnapshotNeedsNextCycle {
                        snapshot_time_ns: snapshot.transact_time_ns,
                        incremental_time_ns,
                    });
                }
            }
        }
        self.snapshot = Some(snapshot);
        self.state = CmeMdpMbpRecoveryState::Synchronizing;
        Ok(CmeMdpMbpRecoveryDecision::SnapshotAccepted {
            snapshot_sequence: snapshot.last_msg_seq_num_processed,
            rpt_seq: snapshot.rpt_seq,
        })
    }

    /// Confirms that the caller atomically installed the accepted snapshot.
    pub fn complete_snapshot_installation(&mut self) -> Result<(), CmeMdpMbpRecoveryError> {
        if self.state != CmeMdpMbpRecoveryState::Synchronizing {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::CompleteSnapshotInstallation));
        }
        let snapshot = self
            .snapshot
            .ok_or(CmeMdpMbpRecoveryError::SnapshotMissing)?;
        let latest_sequence = self
            .last_channel_sequence
            .ok_or(CmeMdpMbpRecoveryError::SnapshotMissing)?;
        if snapshot.last_msg_seq_num_processed > latest_sequence {
            return Err(CmeMdpMbpRecoveryError::SnapshotAhead {
                snapshot_sequence: snapshot.last_msg_seq_num_processed,
                latest_sequence,
            });
        }
        self.state = CmeMdpMbpRecoveryState::Ready;
        Ok(())
    }

    /// Completes external replay and returns the instrument to live state.
    pub fn complete_recovery(
        &mut self,
        replayed_through_packet: u32,
        rpt_seq: u32,
        transact_time_ns: u64,
    ) -> Result<(), CmeMdpMbpRecoveryError> {
        if self.state != CmeMdpMbpRecoveryState::Ready {
            return Err(self.invalid(CmeMdpMbpRecoveryOperation::CompleteRecovery));
        }
        let snapshot = self
            .snapshot
            .ok_or(CmeMdpMbpRecoveryError::SnapshotMissing)?;
        let expected = self
            .last_channel_sequence
            .unwrap_or(snapshot.last_msg_seq_num_processed);
        if replayed_through_packet < expected
            || replayed_through_packet < snapshot.last_msg_seq_num_processed
        {
            return Err(CmeMdpMbpRecoveryError::ReplayBehind {
                expected,
                received: replayed_through_packet,
            });
        }
        self.last_packet_sequence = Some(replayed_through_packet);
        self.last_channel_sequence = Some(replayed_through_packet);
        self.last_rpt_seq = Some(rpt_seq);
        self.last_transact_time_ns = Some(transact_time_ns);
        self.snapshot = None;
        self.state = CmeMdpMbpRecoveryState::Live;
        Ok(())
    }

    /// Clears all boundaries and starts a new instrument lifecycle.
    pub const fn reset(&mut self) {
        self.state = CmeMdpMbpRecoveryState::AwaitingLiveBoundary;
        self.last_packet_sequence = None;
        self.last_channel_sequence = None;
        self.last_rpt_seq = None;
        self.last_transact_time_ns = None;
        self.snapshot = None;
    }

    const fn invalid(&self, operation: CmeMdpMbpRecoveryOperation) -> CmeMdpMbpRecoveryError {
        CmeMdpMbpRecoveryError::InvalidTransition {
            state: self.state,
            operation,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(sequence: u32, rpt_seq: u32, time: u64) -> CmeMdpMbpRecoverySnapshot {
        CmeMdpMbpRecoverySnapshot::new(7, sequence, rpt_seq, time)
    }

    #[test]
    fn coordinates_gap_snapshot_and_external_replay() {
        let mut recovery = CmeMdpMbpRecoveryCoordinator::new(7);
        recovery.mark_live(100, 20, 1_000).unwrap();
        assert_eq!(
            recovery.observe_incremental(101, 21, 1_001).unwrap(),
            CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence: 101,
                rpt_seq: 21
            }
        );
        recovery.mark_recovery_required().unwrap();
        assert_eq!(
            recovery.observe_incremental(102, 22, 1_002).unwrap(),
            CmeMdpMbpRecoveryDecision::Buffered {
                packet_sequence: 102,
                rpt_seq: 22
            }
        );
        assert_eq!(
            recovery.observe_snapshot(snapshot(101, 21, 1_001)).unwrap(),
            CmeMdpMbpRecoveryDecision::SnapshotAccepted {
                snapshot_sequence: 101,
                rpt_seq: 21
            }
        );
        recovery.complete_snapshot_installation().unwrap();
        recovery.complete_recovery(102, 22, 1_002).unwrap();
        assert_eq!(recovery.state(), CmeMdpMbpRecoveryState::Live);
        assert_eq!(recovery.last_packet_sequence(), Some(102));
    }

    #[test]
    fn discards_snapshot_covered_packets_and_buffers_newer_packets() {
        let mut recovery = CmeMdpMbpRecoveryCoordinator::new(7);
        recovery.mark_live(100, 20, 1_000).unwrap();
        recovery.mark_recovery_required().unwrap();
        recovery.observe_incremental(103, 23, 1_003).unwrap();
        recovery.observe_snapshot(snapshot(101, 21, 1_001)).unwrap();
        recovery.complete_snapshot_installation().unwrap();
        assert_eq!(
            recovery.observe_replay_incremental(101, 21, 1_001).unwrap(),
            CmeMdpMbpRecoveryDecision::Discarded {
                packet_sequence: 101,
                snapshot_sequence: 101
            }
        );
        assert_eq!(
            recovery.observe_replay_incremental(104, 24, 1_004).unwrap(),
            CmeMdpMbpRecoveryDecision::Applied {
                packet_sequence: 104,
                rpt_seq: 24
            }
        );
    }

    #[test]
    fn timestamp_conflict_requires_a_new_recovery_cycle() {
        let mut recovery = CmeMdpMbpRecoveryCoordinator::new(7);
        recovery.mark_live(100, 20, 1_000).unwrap();
        recovery.mark_recovery_required().unwrap();
        assert_eq!(
            recovery.observe_snapshot(snapshot(100, 20, 2_000)).unwrap(),
            CmeMdpMbpRecoveryDecision::SnapshotNeedsNextCycle {
                snapshot_time_ns: 2_000,
                incremental_time_ns: 1_000
            }
        );
        assert_eq!(recovery.state(), CmeMdpMbpRecoveryState::RecoveryRequired);
        assert_eq!(recovery.snapshot(), None);
    }

    #[test]
    fn snapshot_ahead_waits_for_live_boundary_without_accepting_it() {
        let mut recovery = CmeMdpMbpRecoveryCoordinator::new(7);
        recovery.mark_live(100, 20, 1_000).unwrap();
        recovery.mark_recovery_required().unwrap();
        assert_eq!(
            recovery.observe_snapshot(snapshot(101, 21, 1_001)).unwrap(),
            CmeMdpMbpRecoveryDecision::SnapshotPending {
                snapshot_sequence: 101,
                latest_sequence: 100
            }
        );
        assert_eq!(recovery.snapshot(), None);
        assert_eq!(recovery.state(), CmeMdpMbpRecoveryState::Synchronizing);
    }

    #[test]
    fn regression_and_invalid_transitions_fail_closed() {
        let mut recovery = CmeMdpMbpRecoveryCoordinator::new(7);
        assert!(matches!(
            recovery.observe_incremental(1, 1, 1),
            Err(CmeMdpMbpRecoveryError::InvalidTransition { .. })
        ));
        recovery.mark_live(10, 1, 1).unwrap();
        assert!(matches!(
            recovery.observe_incremental(9, 2, 2),
            Err(CmeMdpMbpRecoveryError::PacketRegression { .. })
        ));
        assert!(matches!(
            recovery.observe_snapshot(snapshot(10, 1, 1)),
            Err(CmeMdpMbpRecoveryError::InvalidTransition { .. })
        ));
        recovery.reset();
        assert_eq!(
            recovery.state(),
            CmeMdpMbpRecoveryState::AwaitingLiveBoundary
        );
    }
}
