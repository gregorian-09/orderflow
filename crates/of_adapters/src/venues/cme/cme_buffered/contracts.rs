//! Bounded retention, recovery and application contracts.
//!
//! Key declarations and helpers are `CmeMdpRetentionLimits`, `CmeMdpRetentionFailure`,
//! `CmeMdpBufferedState`, `CmeMdpBufferedAdmission`, `CmeMdpBufferedChannelResetOutcome`, plus
//! related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_buffered` beside `application`, `replay`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use crate::{
    CmeMdpChannelError, CmeMdpChannelResetDecodeError, CmeMdpDecodeError, CmeMdpFeed,
    CmeMdpMbpBookError, CmeMdpMbpDecodeError, CmeMdpMbpEntryError, CmeMdpMbpLevel,
    CmeMdpMbpRecoverySessionError, CmeMdpMbpRecoverySnapshot, CmeMdpRecoverySnapshotDecodeError,
    CmeMdpUdpPacket,
};
use std::{fmt, sync::Arc};

/// Fixed construction-time budgets, including decoder input and book-owner count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRetentionLimits {
    pub(super) packets: usize,
    pub(super) bytes: usize,
    pub(super) packet_bytes: usize,
    pub(super) instruments: usize,
}
impl CmeMdpRetentionLimits {
    /// Validates positive packet/count/byte/instrument budgets without allocation.
    ///
    /// # Errors
    /// Rejects any zero budget. Payload bytes exclude bounded descriptor/book storage.
    pub fn new(
        packets: usize,
        bytes: usize,
        packet_bytes: usize,
        instruments: usize,
    ) -> Result<Self, CmeMdpBufferedError> {
        if [packets, bytes, packet_bytes, instruments].contains(&0) {
            return Err(CmeMdpBufferedError::InvalidConfiguration(
                "zero retention budget",
            ));
        }
        Ok(Self {
            packets,
            bytes,
            packet_bytes,
            instruments,
        })
    }
    /// Returns the maximum number of distinct retained packets.
    pub const fn packets(self) -> usize {
        self.packets
    }
    /// Returns the maximum retained complete-packet bytes.
    pub const fn bytes(self) -> usize {
        self.bytes
    }
    /// Returns the maximum accepted input datagram length, even while live.
    pub const fn packet_bytes(self) -> usize {
        self.packet_bytes
    }
    /// Returns the maximum registered book owners.
    pub const fn instruments(self) -> usize {
        self.instruments
    }
}

/// Terminal loss-of-integrity reason; existing retained bytes are preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpRetentionFailure {
    /// The next distinct packet would exceed the retained count budget.
    PacketCapacity,
    /// The next distinct packet would exceed retained byte capacity.
    ByteCapacity,
    /// A retained sequence was offered with different complete packet bytes.
    ConflictingCopy,
    /// A finite channel sequence can no longer advance without wrapping.
    SequenceExhausted,
}

/// Aggregate publication gate for all registered instrument books.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBufferedState {
    /// Every registered book agrees with the committed channel boundary.
    Live,
    /// Books are closed to publication while packets/snapshots are being gathered.
    Capturing,
    /// An explicit new generation with a trusted live baseline is required.
    Failed(CmeMdpRetentionFailure),
}

/// Outcome of offering one raw packet to the owned channel boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBufferedAdmission {
    /// The complete application transaction committed through this packet.
    Applied(u32),
    /// A distinct packet was copied and retained for recovery.
    Retained(u32),
    /// An already represented packet was ignored or its retained source mask merged.
    Duplicate(u32),
    /// Integrity/capacity failure closed the owner without dropping retained bytes.
    Failed(CmeMdpRetentionFailure),
}

/// Result of applying one profile-validated CME channel-reset packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBufferedChannelResetOutcome {
    /// The reset covers this owner; all books are empty and publication is closed.
    ResetStarted(u32),
    /// The reset targets another application ID; normal channel sequencing advanced.
    NotAffected(u32),
    /// The packet was already represented by an admitted copy.
    Duplicate(u32),
    /// An unrelated reset packet exposed a gap and ordinary recovery began.
    GapRecoveryStarted(u32),
}

/// Outcome of one checked decoded entry inside a packet transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBufferedEntryOutcome {
    /// The candidate book accepted the update.
    Applied,
    /// Capture recorded the instrument boundary without changing its book.
    Buffered,
    /// An accepted snapshot already represents the entry.
    SnapshotCovered,
    /// The instrument sequence is already represented by candidate state.
    Duplicate,
}

/// Recovery result; pending snapshots publish nothing and retain the entire queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBufferedReplay {
    /// The channel has not yet reached one snapshot's tag-369 boundary.
    Pending {
        /// Instrument whose snapshot is ahead.
        security_id: i32,
        /// Snapshot's required packet boundary.
        required: u32,
        /// Greatest channel packet observed so far.
        reached: u32,
    },
    /// All candidate books and the channel committed together; retained storage was released.
    Complete {
        /// New committed channel boundary.
        through_packet: u32,
        /// Retained packets covered by every configured snapshot.
        covered_packets: usize,
        /// Retained packets passed through accepted replay application.
        replayed_packets: usize,
    },
}

/// Borrowed owned-packet view with A/B source provenance.
/// During live application it borrows the caller's input; retained views borrow storage.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpRetainedPacket<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) packet: CmeMdpUdpPacket<'a>,
    pub(super) first_source: CmeMdpFeed,
    pub(super) sources: u8,
}
impl<'a> CmeMdpRetainedPacket<'a> {
    /// Returns the complete validated datagram, including technical header.
    pub const fn bytes(self) -> &'a [u8] {
        self.bytes
    }
    /// Returns the validated borrowed packet and lazy SBE message iterator.
    pub const fn packet(self) -> CmeMdpUdpPacket<'a> {
        self.packet
    }
    /// Returns the first source which supplied this accepted copy.
    pub const fn first_source(self) -> CmeMdpFeed {
        self.first_source
    }
    /// Reports whether this exact copy was observed on the requested redundant source.
    pub const fn seen_on(self, source: CmeMdpFeed) -> bool {
        self.sources & source_bit(source) != 0
    }
}
pub(super) const fn source_bit(source: CmeMdpFeed) -> u8 {
    match source {
        CmeMdpFeed::A => 1,
        CmeMdpFeed::B => 2,
    }
}

/// Validated snapshot levels borrowed under one owner/generation context.
/// Construction through the owner prevents accidentally reusing a foreign/reset plan.
#[derive(Debug, Clone)]
pub struct CmeMdpPreparedBookSnapshot<'a> {
    pub(super) context: Arc<()>,
    pub(super) boundary: CmeMdpMbpRecoverySnapshot,
    pub(super) bids: &'a [CmeMdpMbpLevel],
    pub(super) offers: &'a [CmeMdpMbpLevel],
}
impl CmeMdpPreparedBookSnapshot<'_> {
    /// Returns the decoded, caller-validated source snapshot boundary.
    pub const fn boundary(&self) -> CmeMdpMbpRecoverySnapshot {
        self.boundary
    }
}

/// Rejected operation; committed books, channel, phase and retained data stay unchanged.
/// Scratch candidates and external effects of a host callback are not published state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBufferedError {
    /// Invalid construction/reset configuration.
    InvalidConfiguration(&'static str),
    /// A fixed reservation could not be allocated, including capacity overflow.
    AllocationFailed,
    /// Input exceeds the configured per-datagram bound.
    PacketTooLarge,
    /// Operation is unavailable in the current aggregate phase.
    InvalidPhase,
    /// Snapshot plan belongs to another owner or a previous generation.
    ForeignSnapshot,
    /// Snapshot batch does not contain exactly one plan for every registered instrument.
    IncompleteSnapshots,
    /// A decoded row/snapshot targets an unregistered instrument.
    UnknownInstrument(i32),
    /// Application sequence is not the next instrument update.
    InstrumentGap {
        /// Affected SecurityID.
        security_id: i32,
        /// Required sequence; `None` means the instrument domain is exhausted.
        expected: Option<u32>,
        /// Received sequence.
        received: u32,
    },
    /// Retained packets do not continuously cover the range after the snapshot floor.
    ReplayGap {
        /// Required channel sequence, if representable.
        expected: Option<u32>,
        /// Received retained sequence/boundary.
        received: u32,
    },
    /// Snapshot time conflicts with the last retained instrument row at that packet.
    SnapshotTimeConflict(i32),
    /// The existing recovery owner did not accept the required application boundary.
    ApplicationNotAccepted,
    /// Host protocol decoder rejected application semantics.
    ProtocolRejected(&'static str),
    /// Packet or embedded SBE framing failed validation.
    Decode(CmeMdpDecodeError),
    /// The channel-reset template or its application group was invalid.
    ChannelResetDecode(CmeMdpChannelResetDecodeError),
    /// A schema-13 Market Recovery Snapshot was malformed or invalid.
    RecoverySnapshotDecode(CmeMdpRecoverySnapshotDecodeError),
    /// Channel admission rejected a finite sequence boundary.
    Channel(CmeMdpChannelError),
    /// The pinned MBP decoder rejected a message.
    MbpDecode(CmeMdpMbpDecodeError),
    /// A decoded MBP row could not become a valid book update.
    Entry(CmeMdpMbpEntryError),
    /// Snapshot/book validation rejected candidate levels.
    Book(CmeMdpMbpBookError),
    /// The candidate book/recovery session rejected application.
    Session(CmeMdpMbpRecoverySessionError),
}
impl fmt::Display for CmeMdpBufferedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration(reason) => {
                write!(f, "invalid CME retention configuration: {reason}")
            }
            Self::AllocationFailed => f.write_str("CME retention reservation failed"),
            Self::PacketTooLarge => f.write_str("CME input exceeds the configured datagram bound"),
            Self::InvalidPhase => {
                f.write_str("CME retention operation is unavailable in this phase")
            }
            Self::ForeignSnapshot => {
                f.write_str("CME snapshot belongs to another owner or generation")
            }
            Self::IncompleteSnapshots => {
                f.write_str("CME recovery requires one snapshot per registered instrument")
            }
            Self::UnknownInstrument(id) => {
                write!(f, "CME retention has no registered SecurityID {id}")
            }
            Self::InstrumentGap {
                security_id,
                expected,
                received,
            } => {
                write!(f,
                "CME instrument {security_id} requires RptSeq {expected:?}, received {received}")
            }
            Self::ReplayGap { expected, received } => write!(
                f,
                "CME retained replay requires packet {expected:?}, received {received}"
            ),
            Self::SnapshotTimeConflict(id) => write!(
                f,
                "CME snapshot time conflicts with retained instrument {id}"
            ),
            Self::ApplicationNotAccepted => {
                f.write_str("CME candidate application boundary was not accepted")
            }
            Self::ProtocolRejected(reason) => {
                write!(f, "CME application decoder rejected packet: {reason}")
            }
            Self::Decode(error) => write!(f, "CME retained packet decode failed: {error}"),
            Self::ChannelResetDecode(error) => {
                write!(f, "CME channel reset rejected: {error}")
            }
            Self::RecoverySnapshotDecode(error) => {
                write!(f, "CME recovery snapshot rejected: {error}")
            }
            Self::Channel(error) => write!(f, "CME retained channel rejected packet: {error}"),
            Self::MbpDecode(error) => write!(f, "CME retained MBP decode failed: {error}"),
            Self::Entry(error) => write!(f, "CME retained entry rejected: {error}"),
            Self::Book(error) => write!(f, "CME retained book rejected: {error}"),
            Self::Session(error) => write!(f, "CME retained recovery session rejected: {error}"),
        }
    }
}
impl std::error::Error for CmeMdpBufferedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Decode(e) => Some(e),
            Self::ChannelResetDecode(e) => Some(e),
            Self::RecoverySnapshotDecode(e) => Some(e),
            Self::Channel(e) => Some(e),
            Self::MbpDecode(e) => Some(e),
            Self::Entry(e) => Some(e),
            Self::Book(e) => Some(e),
            Self::Session(e) => Some(e),
            _ => None,
        }
    }
}
macro_rules! convert {
    ($source:ty, $variant:ident) => {
        impl From<$source> for CmeMdpBufferedError {
            fn from(value: $source) -> Self {
                Self::$variant(value)
            }
        }
    };
}
convert!(CmeMdpDecodeError, Decode);
convert!(CmeMdpChannelResetDecodeError, ChannelResetDecode);
convert!(CmeMdpRecoverySnapshotDecodeError, RecoverySnapshotDecode);
convert!(CmeMdpChannelError, Channel);
convert!(CmeMdpMbpDecodeError, MbpDecode);
convert!(CmeMdpMbpEntryError, Entry);
convert!(CmeMdpMbpBookError, Book);
convert!(CmeMdpMbpRecoverySessionError, Session);
