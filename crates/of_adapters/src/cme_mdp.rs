//! Bounded packet and arbitration primitives for CME MDP 3.0.
//!
//! This module stops before venue-template semantics. It validates the CME UDP
//! technical header, exposes borrowed size-prefixed SBE messages, and provides
//! the packet-sequence arbitration required when Incremental Feed A and Feed B
//! are consumed together. It does not own sockets, multicast membership,
//! recovery connections, credentials, or a market-by-price/order book.

use std::error::Error;
use std::fmt;

use crate::{BinaryByteOrder, BinaryDecodeError, ByteCursor, SbeDecodeError, SbeMessage};

/// CME MDP UDP technical-header length in bytes.
pub const CME_MDP_UDP_PACKET_HEADER_LEN: usize = 12;

/// The packet and SBE byte order used by CME MDP 3.0 UDP feeds.
pub const CME_MDP_BYTE_ORDER: BinaryByteOrder = BinaryByteOrder::LittleEndian;

/// Failure returned when a CME MDP packet or embedded SBE message is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpDecodeError {
    /// The packet technical header could not be read safely.
    Binary(BinaryDecodeError),
    /// An embedded size-prefixed SBE message failed validation.
    Sbe(SbeDecodeError),
}

impl fmt::Display for CmeMdpDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => write!(f, "CME MDP packet decode failed: {error}"),
            Self::Sbe(error) => write!(f, "CME MDP SBE message decode failed: {error}"),
        }
    }
}

impl Error for CmeMdpDecodeError {}

impl From<BinaryDecodeError> for CmeMdpDecodeError {
    fn from(value: BinaryDecodeError) -> Self {
        Self::Binary(value)
    }
}

impl From<SbeDecodeError> for CmeMdpDecodeError {
    fn from(value: SbeDecodeError) -> Self {
        Self::Sbe(value)
    }
}

/// One validated CME MDP UDP packet header and borrowed message region.
///
/// CME defines the packet sequence per channel. The sequence is shared by
/// redundant Incremental Feed A and Feed B packets, so callers should pass
/// packets from both feeds to [`CmeMdpArbitrator`] before applying messages to
/// a book. `sending_time_ns` is UTC nanoseconds since the Unix epoch as
/// supplied by the MDP gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpUdpPacket<'a> {
    sequence: u32,
    sending_time_ns: u64,
    message_bytes: &'a [u8],
}

impl<'a> CmeMdpUdpPacket<'a> {
    /// Decodes one complete CME MDP UDP packet without copying its payload.
    pub fn decode(bytes: &'a [u8]) -> Result<Self, CmeMdpDecodeError> {
        let mut cursor = ByteCursor::new(bytes);
        let sequence = cursor.read_u32(CME_MDP_BYTE_ORDER)?;
        let sending_time_ns = cursor.read_u64(CME_MDP_BYTE_ORDER)?;
        let message_bytes = cursor.read_bytes(cursor.remaining())?;
        Ok(Self {
            sequence,
            sending_time_ns,
            message_bytes,
        })
    }

    /// Returns the channel-local packet sequence number.
    pub const fn sequence(self) -> u32 {
        self.sequence
    }

    /// Returns the gateway UTC sending timestamp in nanoseconds.
    pub const fn sending_time_ns(self) -> u64 {
        self.sending_time_ns
    }

    /// Returns the bytes containing one or more size-prefixed SBE messages.
    pub const fn message_bytes(self) -> &'a [u8] {
        self.message_bytes
    }

    /// Returns the legacy generic-prefix iterator over embedded SBE messages.
    /// Its length excludes the two-byte prefix. Use [`Self::wire_messages`] for
    /// canonical CME `MsgSize`, which includes the size field itself.
    pub const fn messages(self) -> CmeMdpMessageIter<'a> {
        CmeMdpMessageIter {
            remaining: self.message_bytes,
            failed: false,
        }
    }
}

/// Lazy borrowed iterator over CME MDP size-prefixed SBE messages.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpMessageIter<'a> {
    remaining: &'a [u8],
    failed: bool,
}

impl<'a> CmeMdpMessageIter<'a> {
    /// Returns the bytes not yet visited by the iterator.
    pub const fn remaining_bytes(&self) -> &'a [u8] {
        self.remaining
    }

    /// Returns whether no message bytes remain.
    pub const fn is_empty(&self) -> bool {
        self.remaining.is_empty()
    }
}

impl<'a> Iterator for CmeMdpMessageIter<'a> {
    type Item = Result<SbeMessage<'a>, CmeMdpDecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() || self.failed {
            return None;
        }
        match SbeMessage::decode_sized(self.remaining, CME_MDP_BYTE_ORDER, CME_MDP_BYTE_ORDER) {
            Ok((message, remaining)) => {
                self.remaining = remaining;
                Some(Ok(message))
            }
            Err(error) => {
                self.failed = true;
                self.remaining = &[];
                Some(Err(error.into()))
            }
        }
    }
}

/// Result of offering one packet to the redundant-feed arbitrator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpPacketObservation {
    /// The first packet establishes the channel sequence boundary.
    First {
        /// Sequence number accepted as the first packet.
        sequence: u32,
    },
    /// The packet is the next contiguous packet and may be applied.
    Applied {
        /// Sequence number accepted for application.
        sequence: u32,
    },
    /// The packet was already represented by an earlier packet from either
    /// redundant feed.
    Duplicate {
        /// Duplicate or stale packet sequence.
        sequence: u32,
        /// Next sequence expected before any gap was detected.
        expected: u32,
    },
    /// A packet was missed on both redundant feeds and recovery is required.
    Gap {
        /// First sequence that was not received.
        expected: u32,
        /// Sequence observed after the missing range.
        received: u32,
        /// Number of missing sequence values.
        missing: u64,
    },
    /// The channel is fail-closed until an external recovery procedure
    /// establishes a new boundary.
    AwaitingRecovery {
        /// Sequence boundary required to resume application.
        expected: u32,
        /// Sequence offered while recovery is pending.
        received: u32,
    },
}

/// Sequence failure caused by exhausting the finite CME packet sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmeMdpSequenceError {
    /// Sequence `u32::MAX` was already applied and the channel must be reset.
    Exhausted {
        /// Last sequence accepted before exhaustion.
        last_sequence: u32,
    },
}

impl fmt::Display for CmeMdpSequenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted { last_sequence } => write!(
                f,
                "CME MDP packet sequence exhausted after {last_sequence}; reset the channel boundary"
            ),
        }
    }
}

impl Error for CmeMdpSequenceError {}

/// Allocation-free packet-sequence arbitration for CME Incremental Feed A/B.
///
/// The arbitrator does not retain packets. It classifies each packet before a
/// caller applies its borrowed SBE messages. A duplicate is safe to discard.
/// A gap is a fail-closed boundary: later packets are reported as
/// `AwaitingRecovery` until the host completes TCP replay or market recovery
/// and calls [`CmeMdpArbitrator::reset_after_recovery`].
#[derive(Debug, Clone, Copy, Default)]
pub struct CmeMdpArbitrator {
    next_sequence: Option<u32>,
    last_sequence: Option<u32>,
    recovery_required: bool,
    gap_count: u64,
    duplicate_count: u64,
}

impl CmeMdpArbitrator {
    /// Creates an empty channel boundary.
    pub const fn new() -> Self {
        Self {
            next_sequence: None,
            last_sequence: None,
            recovery_required: false,
            gap_count: 0,
            duplicate_count: 0,
        }
    }

    /// Offers a decoded packet from either redundant feed.
    pub fn observe_packet(
        &mut self,
        packet: CmeMdpUdpPacket<'_>,
    ) -> Result<CmeMdpPacketObservation, CmeMdpSequenceError> {
        self.observe_sequence(packet.sequence())
    }

    /// Offers a packet sequence without requiring a packet payload.
    pub fn observe_sequence(
        &mut self,
        sequence: u32,
    ) -> Result<CmeMdpPacketObservation, CmeMdpSequenceError> {
        let Some(expected) = self.next_sequence else {
            if self.last_sequence == Some(u32::MAX) {
                return Err(CmeMdpSequenceError::Exhausted {
                    last_sequence: u32::MAX,
                });
            }
            self.last_sequence = Some(sequence);
            self.next_sequence = sequence.checked_add(1);
            return Ok(CmeMdpPacketObservation::First { sequence });
        };

        if self.recovery_required {
            return Ok(CmeMdpPacketObservation::AwaitingRecovery {
                expected,
                received: sequence,
            });
        }

        if sequence < expected {
            self.duplicate_count = self.duplicate_count.saturating_add(1);
            return Ok(CmeMdpPacketObservation::Duplicate { sequence, expected });
        }

        if sequence > expected {
            self.recovery_required = true;
            self.gap_count = self.gap_count.saturating_add(1);
            return Ok(CmeMdpPacketObservation::Gap {
                expected,
                received: sequence,
                missing: u64::from(sequence - expected),
            });
        }

        self.last_sequence = Some(sequence);
        self.next_sequence = sequence.checked_add(1);
        Ok(CmeMdpPacketObservation::Applied { sequence })
    }

    /// Installs the last packet sequence proven by an external recovery flow.
    pub const fn reset_after_recovery(&mut self, last_sequence: u32) {
        self.last_sequence = Some(last_sequence);
        self.next_sequence = last_sequence.checked_add(1);
        self.recovery_required = false;
    }

    /// Clears packet and recovery state for a new channel/session boundary.
    pub const fn reset(&mut self) {
        self.next_sequence = None;
        self.last_sequence = None;
        self.recovery_required = false;
        self.gap_count = 0;
        self.duplicate_count = 0;
    }

    /// Returns the next sequence required for live application, if available.
    pub const fn next_sequence(&self) -> Option<u32> {
        self.next_sequence
    }

    /// Returns the last sequence accepted as applied.
    pub const fn last_sequence(&self) -> Option<u32> {
        self.last_sequence
    }

    /// Returns whether an external recovery boundary is required.
    pub const fn recovery_required(&self) -> bool {
        self.recovery_required
    }

    /// Returns the number of detected packet gaps.
    pub const fn gap_count(&self) -> u64 {
        self.gap_count
    }

    /// Returns the number of duplicate or stale packets.
    pub const fn duplicate_count(&self) -> u64 {
        self.duplicate_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sbe_message(template_id: u16, value: u8) -> Vec<u8> {
        vec![
            10,
            0,
            2,
            0,
            template_id as u8,
            (template_id >> 8) as u8,
            9,
            0,
            1,
            0,
            value,
            value.saturating_add(1),
        ]
    }

    #[test]
    fn decodes_cme_header_and_embedded_messages_without_copying() {
        let first = sbe_message(7, 10);
        let second = sbe_message(8, 20);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&42_u32.to_le_bytes());
        bytes.extend_from_slice(&1_000_u64.to_le_bytes());
        bytes.extend_from_slice(&first);
        bytes.extend_from_slice(&second);

        let packet = CmeMdpUdpPacket::decode(&bytes).unwrap();
        assert_eq!(packet.sequence(), 42);
        assert_eq!(packet.sending_time_ns(), 1_000);
        let messages: Vec<_> = packet.messages().map(Result::unwrap).collect();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].header().template_id(), 7);
        assert_eq!(messages[1].header().template_id(), 8);
        assert_eq!(messages[0].body().as_ptr(), bytes[22..].as_ptr());
    }

    #[test]
    fn malformed_embedded_message_fails_once_and_does_not_loop() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&2_u64.to_le_bytes());
        bytes.extend_from_slice(&[20, 0, 0, 0]);
        let packet = CmeMdpUdpPacket::decode(&bytes).unwrap();
        let mut messages = packet.messages();
        assert!(messages.next().is_some_and(|result| result.is_err()));
        assert!(messages.next().is_none());
    }

    #[test]
    fn arbitrates_redundant_feeds_and_enters_recovery_on_gap() {
        let mut arbitrator = CmeMdpArbitrator::new();
        assert_eq!(
            arbitrator.observe_sequence(100).unwrap(),
            CmeMdpPacketObservation::First { sequence: 100 }
        );
        assert_eq!(
            arbitrator.observe_sequence(100).unwrap(),
            CmeMdpPacketObservation::Duplicate {
                sequence: 100,
                expected: 101
            }
        );
        assert_eq!(
            arbitrator.observe_sequence(101).unwrap(),
            CmeMdpPacketObservation::Applied { sequence: 101 }
        );
        assert_eq!(
            arbitrator.observe_sequence(103).unwrap(),
            CmeMdpPacketObservation::Gap {
                expected: 102,
                received: 103,
                missing: 1
            }
        );
        assert!(arbitrator.recovery_required());
        assert_eq!(
            arbitrator.observe_sequence(102).unwrap(),
            CmeMdpPacketObservation::AwaitingRecovery {
                expected: 102,
                received: 102
            }
        );
        arbitrator.reset_after_recovery(103);
        assert_eq!(arbitrator.next_sequence(), Some(104));
        assert_eq!(
            arbitrator.observe_sequence(104).unwrap(),
            CmeMdpPacketObservation::Applied { sequence: 104 }
        );
        assert_eq!(arbitrator.gap_count(), 1);
        assert_eq!(arbitrator.duplicate_count(), 1);
    }

    #[test]
    fn sequence_maximum_requires_explicit_reset() {
        let mut arbitrator = CmeMdpArbitrator::new();
        assert!(matches!(
            arbitrator.observe_sequence(u32::MAX),
            Ok(CmeMdpPacketObservation::First { .. })
        ));
        assert!(matches!(
            arbitrator.observe_sequence(0),
            Err(CmeMdpSequenceError::Exhausted { .. })
        ));
        arbitrator.reset();
        assert!(arbitrator.observe_sequence(0).is_ok());
    }
}
