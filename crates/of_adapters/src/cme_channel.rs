//! Transport-neutral CME MDP channel admission.
//!
//! A CME MDP channel can be received from redundant Feed A and Feed B
//! multicast sources. Both feeds share one channel packet sequence space, so
//! the receiver must decode each datagram, classify its sequence, and only
//! pass the first or next contiguous packet to the message decoder. This
//! module composes the existing borrowed packet view and arbitrator into that
//! boundary without opening a socket or retaining packet bytes.

use std::error::Error;
use std::fmt;

use crate::{
    CmeMdpArbitrator, CmeMdpDecodeError, CmeMdpPacketObservation, CmeMdpSequenceError,
    CmeMdpUdpPacket,
};

/// Checks all canonical frames/root bounds before arbitration or owned retention.
/// Template/application semantics remain the selected decoder's responsibility.
pub(crate) fn validate_wire_packet(packet: CmeMdpUdpPacket<'_>) -> Result<(), CmeMdpChannelError> {
    for message in packet.wire_messages() {
        message?;
    }
    Ok(())
}

/// The redundant CME MDP multicast source that delivered a packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpFeed {
    /// Primary redundant source.
    A,
    /// Secondary redundant source.
    B,
}

/// Failure returned while admitting one CME MDP datagram to a channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpChannelError {
    /// The datagram failed CME UDP or embedded SBE framing validation.
    Decode(CmeMdpDecodeError),
    /// The channel packet sequence reached its finite wire boundary.
    Sequence(CmeMdpSequenceError),
}

impl fmt::Display for CmeMdpChannelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(formatter, "CME MDP channel decode failed: {error}"),
            Self::Sequence(error) => write!(formatter, "CME MDP channel sequence failed: {error}"),
        }
    }
}

impl Error for CmeMdpChannelError {}

impl From<CmeMdpDecodeError> for CmeMdpChannelError {
    fn from(value: CmeMdpDecodeError) -> Self {
        Self::Decode(value)
    }
}

impl From<CmeMdpSequenceError> for CmeMdpChannelError {
    fn from(value: CmeMdpSequenceError) -> Self {
        Self::Sequence(value)
    }
}

/// A packet admitted as the first or next contiguous channel packet.
///
/// The packet and all embedded message bodies remain borrowed from the input
/// datagram. The caller must finish using the value before reusing or
/// modifying the receive buffer that supplied it.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpAdmittedPacket<'a> {
    source: CmeMdpFeed,
    packet: CmeMdpUdpPacket<'a>,
}

impl<'a> CmeMdpAdmittedPacket<'a> {
    fn new(source: CmeMdpFeed, packet: CmeMdpUdpPacket<'a>) -> Self {
        Self { source, packet }
    }

    /// Returns the redundant feed that supplied the admitted packet.
    pub const fn source(self) -> CmeMdpFeed {
        self.source
    }

    /// Returns the packet sequence admitted for application.
    pub const fn sequence(self) -> u32 {
        self.packet.sequence()
    }

    /// Returns the gateway UTC sending timestamp in nanoseconds.
    pub const fn sending_time_ns(self) -> u64 {
        self.packet.sending_time_ns()
    }

    /// Returns the borrowed packet payload containing size-prefixed SBE messages.
    pub const fn message_bytes(self) -> &'a [u8] {
        self.packet.message_bytes()
    }

    /// Returns a lazy iterator over the packet's borrowed SBE messages.
    pub const fn messages(self) -> crate::CmeMdpMessageIter<'a> {
        self.packet.messages()
    }

    /// Returns the underlying validated packet view.
    pub const fn packet(self) -> CmeMdpUdpPacket<'a> {
        self.packet
    }
}

/// Result of admitting one packet to a CME channel sequence boundary.
///
/// Only [`First`](Self::First) and [`Applied`](Self::Applied) carry a packet
/// that may be decoded and applied. A duplicate is safe to discard. A gap or
/// recovery-pending result must stop state mutation until an external recovery
/// procedure calls [`CmeMdpChannelSequencer::reset_after_recovery`].
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum CmeMdpChannelAdmission<'a> {
    /// The first packet established the channel boundary.
    First {
        /// The packet admitted from the redundant source.
        packet: CmeMdpAdmittedPacket<'a>,
    },
    /// The next contiguous packet may be applied.
    Applied {
        /// The packet admitted from the redundant source.
        packet: CmeMdpAdmittedPacket<'a>,
    },
    /// The packet was already admitted from either redundant source.
    Duplicate {
        /// Redundant source of the discarded packet.
        source: CmeMdpFeed,
        /// Sequence of the discarded packet.
        sequence: u32,
        /// Sequence required for the next application.
        expected: u32,
    },
    /// A sequence range was missed on both redundant sources.
    Gap {
        /// Redundant source of the packet after the missing range.
        source: CmeMdpFeed,
        /// First missing sequence.
        expected: u32,
        /// Sequence observed after the missing range.
        received: u32,
        /// Number of missing packet sequences.
        missing: u64,
    },
    /// The channel is fail-closed while recovery is pending.
    AwaitingRecovery {
        /// Redundant source of the discarded packet.
        source: CmeMdpFeed,
        /// Sequence required after recovery.
        expected: u32,
        /// Sequence offered while recovery is pending.
        received: u32,
    },
}

impl<'a> CmeMdpChannelAdmission<'a> {
    /// Returns the admitted packet for `First` or `Applied` outcomes.
    pub const fn packet(self) -> Option<CmeMdpAdmittedPacket<'a>> {
        match self {
            Self::First { packet } | Self::Applied { packet } => Some(packet),
            Self::Duplicate { .. } | Self::Gap { .. } | Self::AwaitingRecovery { .. } => None,
        }
    }

    /// Returns whether the packet may be passed to the message decoder.
    pub const fn is_admitted(self) -> bool {
        matches!(self, Self::First { .. } | Self::Applied { .. })
    }

    /// Returns the source for any admission result.
    pub const fn source(self) -> CmeMdpFeed {
        match self {
            Self::First { packet } | Self::Applied { packet } => packet.source(),
            Self::Duplicate { source, .. }
            | Self::Gap { source, .. }
            | Self::AwaitingRecovery { source, .. } => source,
        }
    }
}

/// Allocation-free packet admission for one CME MDP channel.
///
/// The sequencer owns only scalar sequence state. It accepts raw datagrams or
/// already-decoded packet views, delegates sequence classification to
/// [`CmeMdpArbitrator`], and returns borrowed packets for the caller's SBE and
/// venue-profile processing. Multicast membership, socket configuration,
/// receive buffers, and TCP recovery remain host-owned by design.
#[derive(Debug, Clone, Copy, Default)]
pub struct CmeMdpChannelSequencer {
    arbitrator: CmeMdpArbitrator,
}

impl CmeMdpChannelSequencer {
    /// Creates an empty channel sequence boundary.
    pub const fn new() -> Self {
        Self {
            arbitrator: CmeMdpArbitrator::new(),
        }
    }

    /// Decodes and admits one caller-owned datagram.
    ///
    /// A malformed technical header is rejected before sequence state changes. A
    /// duplicate, gap, or recovery-pending datagram updates only the scalar
    /// arbitrator state and never exposes its payload for application. Embedded
    /// messages remain lazily decoded under the legacy iterator convention;
    /// use [`Self::admit_wire_bytes`] for full canonical CME framing validation.
    pub fn admit_bytes<'a>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &'a [u8],
    ) -> Result<CmeMdpChannelAdmission<'a>, CmeMdpChannelError> {
        let packet = CmeMdpUdpPacket::decode(bytes)?;
        self.admit_packet(source, packet)
    }

    /// Admits one already-decoded packet without copying its payload.
    pub fn admit_packet<'a>(
        &mut self,
        source: CmeMdpFeed,
        packet: CmeMdpUdpPacket<'a>,
    ) -> Result<CmeMdpChannelAdmission<'a>, CmeMdpChannelError> {
        let observation = self.arbitrator.observe_packet(packet)?;
        let admission = match observation {
            CmeMdpPacketObservation::First { .. } => CmeMdpChannelAdmission::First {
                packet: CmeMdpAdmittedPacket::new(source, packet),
            },
            CmeMdpPacketObservation::Applied { .. } => CmeMdpChannelAdmission::Applied {
                packet: CmeMdpAdmittedPacket::new(source, packet),
            },
            CmeMdpPacketObservation::Duplicate { sequence, expected } => {
                CmeMdpChannelAdmission::Duplicate {
                    source,
                    sequence,
                    expected,
                }
            }
            CmeMdpPacketObservation::Gap {
                expected,
                received,
                missing,
            } => CmeMdpChannelAdmission::Gap {
                source,
                expected,
                received,
                missing,
            },
            CmeMdpPacketObservation::AwaitingRecovery { expected, received } => {
                CmeMdpChannelAdmission::AwaitingRecovery {
                    source,
                    expected,
                    received,
                }
            }
        };
        Ok(admission)
    }

    /// Installs a packet boundary proven by an external recovery procedure.
    pub const fn reset_after_recovery(&mut self, last_sequence: u32) {
        self.arbitrator.reset_after_recovery(last_sequence);
    }

    /// Clears sequence, duplicate, and recovery state for a new channel session.
    pub const fn reset(&mut self) {
        self.arbitrator.reset();
    }

    /// Returns the next channel sequence required for application.
    pub const fn next_sequence(&self) -> Option<u32> {
        self.arbitrator.next_sequence()
    }

    /// Returns the last sequence accepted for application.
    pub const fn last_sequence(&self) -> Option<u32> {
        self.arbitrator.last_sequence()
    }

    /// Returns whether the channel requires external recovery.
    pub const fn recovery_required(&self) -> bool {
        self.arbitrator.recovery_required()
    }

    /// Returns the number of packet gaps observed by the channel.
    pub const fn gap_count(&self) -> u64 {
        self.arbitrator.gap_count()
    }

    /// Returns the number of duplicate or stale packets discarded.
    pub const fn duplicate_count(&self) -> u64 {
        self.arbitrator.duplicate_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(sequence: u32, value: u8) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(23);
        bytes.extend_from_slice(&sequence.to_le_bytes());
        bytes.extend_from_slice(&1_000_u64.to_le_bytes());
        bytes.extend_from_slice(&[11, 0, 2, 0, 7, 0, 9, 0, value, value + 1, value + 2]);
        bytes
    }

    #[test]
    fn admits_contiguous_packets_and_preserves_source_and_borrowing() {
        let first = packet(10, 1);
        let second = packet(11, 2);
        let mut channel = CmeMdpChannelSequencer::new();

        let admission = channel.admit_bytes(CmeMdpFeed::A, &first).unwrap();
        let admitted = admission.packet().unwrap();
        assert_eq!(admitted.source(), CmeMdpFeed::A);
        assert_eq!(admitted.sequence(), 10);
        assert_eq!(admitted.message_bytes().as_ptr(), first[12..].as_ptr());

        let admission = channel.admit_bytes(CmeMdpFeed::B, &second).unwrap();
        assert!(admission.is_admitted());
        assert_eq!(admission.source(), CmeMdpFeed::B);
        assert_eq!(admission.packet().unwrap().sequence(), 11);
    }

    #[test]
    fn suppresses_redundant_duplicates_and_fails_closed_on_gap() {
        let first = packet(20, 1);
        let duplicate = packet(20, 2);
        let after_gap = packet(22, 3);
        let while_recovering = packet(21, 4);
        let mut channel = CmeMdpChannelSequencer::new();

        assert!(matches!(
            channel.admit_bytes(CmeMdpFeed::A, &first),
            Ok(CmeMdpChannelAdmission::First { .. })
        ));
        assert!(matches!(
            channel.admit_bytes(CmeMdpFeed::B, &duplicate),
            Ok(CmeMdpChannelAdmission::Duplicate {
                source: CmeMdpFeed::B,
                sequence: 20,
                expected: 21
            })
        ));
        assert!(matches!(
            channel.admit_bytes(CmeMdpFeed::A, &after_gap),
            Ok(CmeMdpChannelAdmission::Gap {
                expected: 21,
                received: 22,
                missing: 1,
                ..
            })
        ));
        assert!(channel.recovery_required());
        assert!(matches!(
            channel.admit_bytes(CmeMdpFeed::B, &while_recovering),
            Ok(CmeMdpChannelAdmission::AwaitingRecovery {
                expected: 21,
                received: 21,
                ..
            })
        ));
        assert_eq!(channel.duplicate_count(), 1);
        assert_eq!(channel.gap_count(), 1);
    }

    #[test]
    fn recovery_boundary_reopens_contiguous_admission() {
        let first = packet(30, 1);
        let next = packet(32, 2);
        let recovered = packet(33, 3);
        let mut channel = CmeMdpChannelSequencer::new();

        channel.admit_bytes(CmeMdpFeed::A, &first).unwrap();
        channel.admit_bytes(CmeMdpFeed::A, &next).unwrap();
        channel.reset_after_recovery(32);
        assert_eq!(channel.next_sequence(), Some(33));
        assert!(matches!(
            channel.admit_bytes(CmeMdpFeed::B, &recovered),
            Ok(CmeMdpChannelAdmission::Applied { .. })
        ));
        assert!(!channel.recovery_required());
    }

    #[test]
    fn malformed_datagram_does_not_establish_sequence() {
        let mut channel = CmeMdpChannelSequencer::new();
        assert!(matches!(
            channel.admit_bytes(CmeMdpFeed::A, &[1, 2, 3]),
            Err(CmeMdpChannelError::Decode(_))
        ));
        assert_eq!(channel.next_sequence(), None);
        assert_eq!(channel.last_sequence(), None);
    }
}
