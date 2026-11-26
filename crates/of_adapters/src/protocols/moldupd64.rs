//! Bounded MoldUDP64 packet, retransmission, and sequence primitives.
//!
//! This module implements the protocol envelope from MoldUDP64 Version 1.00.
//! It does not open multicast sockets, join groups, issue network requests, or
//! interpret the higher-level message bytes. Those responsibilities remain in
//! the host transport and venue profile so the packet path can stay borrowed,
//! deterministic, and independent of an async runtime.

use std::error::Error;
use std::fmt;

/// The exact MoldUDP64 specification represented by this module.
pub const MOLDUDP64_SPECIFICATION: &str = "MoldUDP64 Protocol Specification V 1.00";

/// The fixed downstream and re-request header width in bytes.
pub const MOLDUDP64_HEADER_LEN: usize = 20;

/// The fixed MoldUDP64 session identifier width in bytes.
pub const MOLDUDP64_SESSION_LEN: usize = 10;

/// The message-count value reserved for a heartbeat packet.
pub const MOLDUDP64_HEARTBEAT_COUNT: u16 = 0;

/// The message-count value reserved for an end-of-session packet.
pub const MOLDUDP64_END_OF_SESSION_COUNT: u16 = u16::MAX;

/// The largest count that represents actual data messages.
pub const MOLDUDP64_MAX_DATA_MESSAGE_COUNT: u16 = u16::MAX - 1;

/// The standard MoldUDP64 packet category determined by message count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoldUdp64PacketKind {
    /// A packet carrying one or more variable-length message blocks.
    Data,
    /// A packet with no message blocks that advertises the next sequence.
    Heartbeat,
    /// A packet with no message blocks that terminates the current session.
    EndOfSession,
}

/// Failure returned while decoding a bounded MoldUDP64 datagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoldUdp64DecodeError {
    /// The fixed 20-byte header was incomplete.
    HeaderTooShort {
        /// Bytes supplied by the caller.
        actual: usize,
    },
    /// The session field contains a non-ASCII byte.
    NonAscii {
        /// Offset within the session field.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
    /// A data packet ended before the declared message block was complete.
    TruncatedMessageBlock {
        /// Zero-based block index.
        index: usize,
        /// Length declared by the block.
        declared_len: usize,
        /// Bytes remaining after the block length field.
        remaining: usize,
    },
    /// A message exceeds the host's configured per-message safety bound.
    MessageTooLarge {
        /// Zero-based block index.
        index: usize,
        /// Length declared by the block.
        length: usize,
        /// Configured maximum message length.
        max_message_len: usize,
    },
    /// A heartbeat or end marker contained bytes after its fixed header.
    ControlPacketHasPayload {
        /// Packet category that was decoded.
        kind: MoldUdp64PacketKind,
        /// Unexpected trailing byte count.
        trailing: usize,
    },
    /// A data packet contained bytes after all declared message blocks.
    TrailingBytes {
        /// Number of bytes not covered by the declared blocks.
        trailing: usize,
    },
    /// The packet's sequence range cannot be represented by `u64`.
    SequenceOverflow,
}

impl fmt::Display for MoldUdp64DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HeaderTooShort { actual } => {
                write!(f, "MoldUDP64 header requires 20 bytes, received {actual}")
            }
            Self::NonAscii { offset, value } => write!(
                f,
                "MoldUDP64 session contains non-ASCII byte 0x{value:02X} at offset {offset}"
            ),
            Self::TruncatedMessageBlock {
                index,
                declared_len,
                remaining,
            } => write!(
                f,
                "MoldUDP64 message block {index} declares {declared_len} bytes but only {remaining} remain"
            ),
            Self::MessageTooLarge {
                index,
                length,
                max_message_len,
            } => write!(
                f,
                "MoldUDP64 message block {index} has length {length}, maximum is {max_message_len}"
            ),
            Self::ControlPacketHasPayload { kind, trailing } => {
                write!(f, "MoldUDP64 {kind:?} packet has {trailing} trailing bytes")
            }
            Self::TrailingBytes { trailing } => {
                write!(f, "MoldUDP64 data packet has {trailing} trailing bytes")
            }
            Self::SequenceOverflow => f.write_str("MoldUDP64 sequence range overflowed u64"),
        }
    }
}

impl Error for MoldUdp64DecodeError {}

/// Failure returned while encoding a bounded MoldUDP64 packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoldUdp64EncodeError {
    /// The supplied session is not exactly ten ASCII bytes.
    InvalidSession {
        /// Supplied session length.
        actual: usize,
    },
    /// The session contains a non-ASCII byte.
    NonAscii {
        /// Offset within the session field.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
    /// The packet cannot contain zero or the reserved end-of-session count.
    InvalidMessageCount {
        /// Supplied message count.
        count: usize,
    },
    /// A message exceeds the 16-bit block length field.
    MessageTooLarge {
        /// Zero-based block index.
        index: usize,
        /// Supplied message length.
        length: usize,
    },
    /// The output buffer cannot hold the complete packet.
    BufferTooSmall {
        /// Required output length.
        required: usize,
        /// Available output capacity.
        capacity: usize,
    },
    /// The packet's sequence range cannot be represented by `u64`.
    SequenceOverflow,
}

impl fmt::Display for MoldUdp64EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSession { actual } => {
                write!(f, "MoldUDP64 session requires 10 bytes, received {actual}")
            }
            Self::NonAscii { offset, value } => write!(
                f,
                "MoldUDP64 session contains non-ASCII byte 0x{value:02X} at offset {offset}"
            ),
            Self::InvalidMessageCount { count } => {
                write!(
                    f,
                    "MoldUDP64 data message count {count} is reserved or invalid"
                )
            }
            Self::MessageTooLarge { index, length } => write!(
                f,
                "MoldUDP64 message block {index} has length {length}, maximum is {}",
                u16::MAX
            ),
            Self::BufferTooSmall { required, capacity } => write!(
                f,
                "MoldUDP64 output requires {required} bytes, capacity is {capacity}"
            ),
            Self::SequenceOverflow => f.write_str("MoldUDP64 sequence range overflowed u64"),
        }
    }
}

impl Error for MoldUdp64EncodeError {}

/// A borrowed variable-length message block with its implicit sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoldUdp64Message<'a> {
    sequence: u64,
    payload: &'a [u8],
}

impl<'a> MoldUdp64Message<'a> {
    /// Returns the sequence number assigned by the packet header and block index.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    /// Returns the higher-level message bytes without copying them.
    pub const fn payload(self) -> &'a [u8] {
        self.payload
    }

    /// Returns the message payload length.
    pub const fn len(self) -> usize {
        self.payload.len()
    }

    /// Returns whether the higher-level message is zero-length.
    pub const fn is_empty(self) -> bool {
        self.payload.is_empty()
    }
}

/// Iterator over the validated message blocks in one MoldUDP64 packet.
pub struct MoldUdp64MessageIter<'a> {
    bytes: &'a [u8],
    sequence: u64,
    remaining: usize,
}

impl<'a> Iterator for MoldUdp64MessageIter<'a> {
    type Item = MoldUdp64Message<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let length = u16::from_be_bytes([self.bytes[0], self.bytes[1]]) as usize;
        let end = 2 + length;
        let payload = &self.bytes[2..end];
        self.bytes = &self.bytes[end..];
        let message = MoldUdp64Message {
            sequence: self.sequence,
            payload,
        };
        self.remaining -= 1;
        if self.remaining != 0 {
            self.sequence = self
                .sequence
                .checked_add(1)
                .expect("validated sequence range");
        }
        Some(message)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for MoldUdp64MessageIter<'_> {}

/// A fully validated borrowed MoldUDP64 downstream datagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoldUdp64Packet<'a> {
    session: &'a [u8],
    sequence: u64,
    message_count: u16,
    blocks: &'a [u8],
    kind: MoldUdp64PacketKind,
}

impl<'a> MoldUdp64Packet<'a> {
    /// Decodes one complete UDP datagram with a bounded message size.
    ///
    /// Every declared message block is validated before the packet is
    /// returned, so iteration cannot encounter a truncated block later.
    pub fn decode(
        datagram: &'a [u8],
        max_message_len: usize,
    ) -> Result<Self, MoldUdp64DecodeError> {
        if datagram.len() < MOLDUDP64_HEADER_LEN {
            return Err(MoldUdp64DecodeError::HeaderTooShort {
                actual: datagram.len(),
            });
        }
        let session = &datagram[..MOLDUDP64_SESSION_LEN];
        for (offset, &value) in session.iter().enumerate() {
            if !value.is_ascii() {
                return Err(MoldUdp64DecodeError::NonAscii { offset, value });
            }
        }
        let sequence = u64::from_be_bytes(datagram[10..18].try_into().unwrap());
        let message_count = u16::from_be_bytes([datagram[18], datagram[19]]);
        let kind = match message_count {
            MOLDUDP64_HEARTBEAT_COUNT => MoldUdp64PacketKind::Heartbeat,
            MOLDUDP64_END_OF_SESSION_COUNT => MoldUdp64PacketKind::EndOfSession,
            _ => MoldUdp64PacketKind::Data,
        };
        let blocks = &datagram[MOLDUDP64_HEADER_LEN..];
        if kind != MoldUdp64PacketKind::Data {
            if !blocks.is_empty() {
                return Err(MoldUdp64DecodeError::ControlPacketHasPayload {
                    kind,
                    trailing: blocks.len(),
                });
            }
            return Ok(Self {
                session,
                sequence,
                message_count,
                blocks,
                kind,
            });
        }

        let mut offset = 0;
        for index in 0..message_count as usize {
            if blocks.len().saturating_sub(offset) < 2 {
                return Err(MoldUdp64DecodeError::TruncatedMessageBlock {
                    index,
                    declared_len: 0,
                    remaining: blocks.len().saturating_sub(offset),
                });
            }
            let length = u16::from_be_bytes([blocks[offset], blocks[offset + 1]]) as usize;
            if length > max_message_len {
                return Err(MoldUdp64DecodeError::MessageTooLarge {
                    index,
                    length,
                    max_message_len,
                });
            }
            let data_start = offset + 2;
            let data_end = data_start.saturating_add(length);
            if data_end > blocks.len() {
                return Err(MoldUdp64DecodeError::TruncatedMessageBlock {
                    index,
                    declared_len: length,
                    remaining: blocks.len() - data_start,
                });
            }
            offset = data_end;
        }
        if offset != blocks.len() {
            return Err(MoldUdp64DecodeError::TrailingBytes {
                trailing: blocks.len() - offset,
            });
        }
        sequence
            .checked_add(message_count as u64 - 1)
            .ok_or(MoldUdp64DecodeError::SequenceOverflow)?;
        Ok(Self {
            session,
            sequence,
            message_count,
            blocks,
            kind,
        })
    }

    /// Returns the fixed-width session identifier without copying it.
    pub const fn session(&self) -> &'a [u8] {
        self.session
    }

    /// Returns the first message sequence represented by this packet.
    pub const fn first_sequence(&self) -> u64 {
        self.sequence
    }

    /// Returns the packet message count, including the heartbeat/end markers.
    pub const fn message_count(&self) -> u16 {
        self.message_count
    }

    /// Returns the packet category determined by `message_count`.
    pub const fn kind(&self) -> MoldUdp64PacketKind {
        self.kind
    }

    /// Returns the final data-message sequence, if this is a data packet.
    pub fn last_sequence(&self) -> Option<u64> {
        if self.kind != MoldUdp64PacketKind::Data {
            return None;
        }
        self.sequence.checked_add(self.message_count as u64 - 1)
    }

    /// Returns the next sequence advertised by this packet.
    pub fn next_sequence(&self) -> Result<u64, MoldUdp64DecodeError> {
        match self.kind {
            MoldUdp64PacketKind::Data => self
                .last_sequence()
                .and_then(|last| last.checked_add(1))
                .ok_or(MoldUdp64DecodeError::SequenceOverflow),
            MoldUdp64PacketKind::Heartbeat | MoldUdp64PacketKind::EndOfSession => Ok(self.sequence),
        }
    }

    /// Iterates validated data messages in wire order with implicit sequences.
    pub fn messages(&self) -> MoldUdp64MessageIter<'a> {
        MoldUdp64MessageIter {
            bytes: self.blocks,
            sequence: self.sequence,
            remaining: if self.kind == MoldUdp64PacketKind::Data {
                self.message_count as usize
            } else {
                0
            },
        }
    }
}

/// A receiver-level state after packet sequence classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoldUdp64ReceiverState {
    /// No session has been accepted yet.
    AwaitingSession,
    /// Packets are contiguous and may be applied to the higher-level state.
    Live,
    /// A sequence gap was observed and recovery is required.
    GapDetected,
    /// The current session ended cleanly at a trusted sequence boundary.
    Ended,
}

/// Classification returned for one validated MoldUDP64 packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoldUdp64SequenceObservation {
    /// The first data packet established the session boundary.
    FirstData {
        /// First sequence in the packet.
        first_sequence: u64,
        /// Number of data messages in the packet.
        message_count: u16,
    },
    /// A data packet begins at the expected next sequence.
    NextData {
        /// First sequence in the packet.
        first_sequence: u64,
        /// Number of data messages in the packet.
        message_count: u16,
    },
    /// A heartbeat advertised the current next expected sequence.
    Heartbeat {
        /// Sequence advertised by the heartbeat.
        next_sequence: u64,
    },
    /// An end marker advertised the current next expected sequence.
    EndOfSession {
        /// Sequence advertised by the end marker.
        next_sequence: u64,
    },
    /// A packet starts after the next expected sequence.
    Gap {
        /// First sequence required for continuity.
        expected: u64,
        /// First sequence received.
        received: u64,
    },
    /// A packet is entirely older than the next expected sequence.
    Duplicate {
        /// Next sequence still required.
        expected: u64,
        /// First sequence received.
        received: u64,
    },
    /// A packet overlaps or otherwise precedes the next expected sequence.
    OutOfOrder {
        /// Next sequence still required.
        expected: u64,
        /// First sequence received.
        received: u64,
    },
}

impl MoldUdp64SequenceObservation {
    /// Returns whether the packet can be applied without recovery.
    pub const fn is_contiguous(self) -> bool {
        matches!(
            self,
            Self::FirstData { .. }
                | Self::NextData { .. }
                | Self::Heartbeat { .. }
                | Self::EndOfSession { .. }
        )
    }

    /// Returns whether the packet proves that a sequence range is missing.
    pub const fn requires_recovery(self) -> bool {
        matches!(self, Self::Gap { .. })
    }
}

/// A receiver-level failure while applying a MoldUDP64 packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MoldUdp64ReceiverError {
    /// The datagram did not satisfy the packet codec.
    Decode(MoldUdp64DecodeError),
    /// The packet session differs from the configured or established session.
    SessionMismatch {
        /// Established or configured session.
        expected: [u8; MOLDUDP64_SESSION_LEN],
        /// Session present in the packet.
        received: [u8; MOLDUDP64_SESSION_LEN],
    },
    /// A caller supplied a session with the wrong length.
    InvalidSessionLength {
        /// Supplied session length.
        actual: usize,
    },
    /// A caller supplied a non-ASCII session identifier.
    InvalidSessionNonAscii {
        /// Offset within the supplied session.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
    /// A packet arrived after a trusted end marker.
    AfterEndOfSession,
}

impl fmt::Display for MoldUdp64ReceiverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "MoldUDP64 receiver decode failed: {error}"),
            Self::SessionMismatch { .. } => f.write_str("MoldUDP64 session identifier changed"),
            Self::InvalidSessionLength { actual } => {
                write!(f, "MoldUDP64 session requires 10 bytes, received {actual}")
            }
            Self::InvalidSessionNonAscii { offset, value } => write!(
                f,
                "MoldUDP64 configured session contains non-ASCII byte 0x{value:02X} at offset {offset}"
            ),
            Self::AfterEndOfSession => f.write_str("MoldUDP64 packet arrived after end of session"),
        }
    }
}

impl Error for MoldUdp64ReceiverError {}

impl From<MoldUdp64DecodeError> for MoldUdp64ReceiverError {
    fn from(value: MoldUdp64DecodeError) -> Self {
        Self::Decode(value)
    }
}

/// Allocation-free sequence and session classifier for one MoldUDP64 stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoldUdp64Receiver {
    session: [u8; MOLDUDP64_SESSION_LEN],
    has_session: bool,
    next_sequence: Option<u64>,
    state: MoldUdp64ReceiverState,
}

impl Default for MoldUdp64Receiver {
    fn default() -> Self {
        Self::new()
    }
}

impl MoldUdp64Receiver {
    /// Creates a receiver that establishes its session from the first packet.
    pub const fn new() -> Self {
        Self {
            session: [b' '; MOLDUDP64_SESSION_LEN],
            has_session: false,
            next_sequence: None,
            state: MoldUdp64ReceiverState::AwaitingSession,
        }
    }

    /// Creates a receiver pinned to a known ten-byte ASCII session identifier.
    pub fn for_session(session: &[u8]) -> Result<Self, MoldUdp64ReceiverError> {
        if session.len() != MOLDUDP64_SESSION_LEN {
            return Err(MoldUdp64ReceiverError::InvalidSessionLength {
                actual: session.len(),
            });
        }
        for (offset, &value) in session.iter().enumerate() {
            if !value.is_ascii() {
                return Err(MoldUdp64ReceiverError::InvalidSessionNonAscii { offset, value });
            }
        }
        let mut receiver = Self::new();
        receiver.session.copy_from_slice(session);
        receiver.has_session = true;
        Ok(receiver)
    }

    /// Returns the receiver's current lifecycle state.
    pub const fn state(&self) -> MoldUdp64ReceiverState {
        self.state
    }

    /// Returns the established or configured session identifier.
    pub const fn session(&self) -> Option<&[u8; MOLDUDP64_SESSION_LEN]> {
        if self.has_session {
            Some(&self.session)
        } else {
            None
        }
    }

    /// Returns the next data sequence required for continuity.
    pub const fn next_expected_sequence(&self) -> Option<u64> {
        self.next_sequence
    }

    /// Classifies one decoded packet without applying its higher-level messages.
    ///
    /// Data packets advance the expected sequence only when their complete
    /// range is contiguous. Gaps and older packets do not advance state, so a
    /// recovery owner can request the missing range and retry the same packet.
    pub fn observe_packet(
        &mut self,
        packet: &MoldUdp64Packet<'_>,
    ) -> Result<MoldUdp64SequenceObservation, MoldUdp64ReceiverError> {
        if self.state == MoldUdp64ReceiverState::Ended {
            return Err(MoldUdp64ReceiverError::AfterEndOfSession);
        }
        let mut received_session = [0; MOLDUDP64_SESSION_LEN];
        received_session.copy_from_slice(packet.session());
        if self.has_session {
            if self.session != received_session {
                return Err(MoldUdp64ReceiverError::SessionMismatch {
                    expected: self.session,
                    received: received_session,
                });
            }
        } else {
            self.session = received_session;
            self.has_session = true;
        }

        let received = packet.first_sequence();
        let expected = self.next_sequence;
        let observation = match packet.kind() {
            MoldUdp64PacketKind::Data => {
                let next = packet.next_sequence()?;
                let observation = match expected {
                    None => MoldUdp64SequenceObservation::FirstData {
                        first_sequence: received,
                        message_count: packet.message_count(),
                    },
                    Some(expected) if received == expected => {
                        MoldUdp64SequenceObservation::NextData {
                            first_sequence: received,
                            message_count: packet.message_count(),
                        }
                    }
                    Some(expected) if received > expected => {
                        self.state = MoldUdp64ReceiverState::GapDetected;
                        return Ok(MoldUdp64SequenceObservation::Gap { expected, received });
                    }
                    Some(expected)
                        if packet.last_sequence().is_some_and(|last| last < expected) =>
                    {
                        return Ok(MoldUdp64SequenceObservation::Duplicate { expected, received });
                    }
                    Some(expected) => {
                        return Ok(MoldUdp64SequenceObservation::OutOfOrder { expected, received });
                    }
                };
                self.next_sequence = Some(next);
                self.state = MoldUdp64ReceiverState::Live;
                observation
            }
            MoldUdp64PacketKind::Heartbeat => {
                if let Some(expected) = expected {
                    if received > expected {
                        self.state = MoldUdp64ReceiverState::GapDetected;
                        return Ok(MoldUdp64SequenceObservation::Gap { expected, received });
                    }
                    if received < expected {
                        return Ok(MoldUdp64SequenceObservation::Duplicate { expected, received });
                    }
                }
                MoldUdp64SequenceObservation::Heartbeat {
                    next_sequence: received,
                }
            }
            MoldUdp64PacketKind::EndOfSession => {
                if let Some(expected) = expected {
                    if received > expected {
                        self.state = MoldUdp64ReceiverState::GapDetected;
                        return Ok(MoldUdp64SequenceObservation::Gap { expected, received });
                    }
                    if received < expected {
                        return Ok(MoldUdp64SequenceObservation::OutOfOrder { expected, received });
                    }
                }
                self.state = MoldUdp64ReceiverState::Ended;
                MoldUdp64SequenceObservation::EndOfSession {
                    next_sequence: received,
                }
            }
        };
        if packet.kind() != MoldUdp64PacketKind::Data {
            self.next_sequence = Some(received);
        }
        Ok(observation)
    }
}

/// A borrowed re-request packet definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoldUdp64Request<'a> {
    session: &'a [u8],
    sequence: u64,
    message_count: u16,
}

impl<'a> MoldUdp64Request<'a> {
    /// Creates a request for a non-empty sequence range.
    pub fn new(
        session: &'a [u8],
        sequence: u64,
        message_count: u16,
    ) -> Result<Self, MoldUdp64EncodeError> {
        validate_session_for_encode(session)?;
        if message_count == 0 || message_count == MOLDUDP64_END_OF_SESSION_COUNT {
            return Err(MoldUdp64EncodeError::InvalidMessageCount {
                count: message_count as usize,
            });
        }
        Ok(Self {
            session,
            sequence,
            message_count,
        })
    }

    /// Returns the request session bytes.
    pub const fn session(&self) -> &'a [u8] {
        self.session
    }

    /// Returns the first requested sequence.
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }

    /// Returns the number of requested messages.
    pub const fn message_count(&self) -> u16 {
        self.message_count
    }

    /// Encodes the 20-byte request packet into caller-provided storage.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, MoldUdp64EncodeError> {
        encode_header(self.session, self.sequence, self.message_count, output)
    }
}

/// Encodes one MoldUDP64 downstream data packet from borrowed message slices.
pub fn encode_moldupd64_packet(
    session: &[u8],
    first_sequence: u64,
    messages: &[&[u8]],
    output: &mut [u8],
) -> Result<usize, MoldUdp64EncodeError> {
    validate_session_for_encode(session)?;
    if messages.is_empty() || messages.len() > MOLDUDP64_MAX_DATA_MESSAGE_COUNT as usize {
        return Err(MoldUdp64EncodeError::InvalidMessageCount {
            count: messages.len(),
        });
    }
    first_sequence
        .checked_add(messages.len() as u64 - 1)
        .ok_or(MoldUdp64EncodeError::SequenceOverflow)?;
    let mut required = MOLDUDP64_HEADER_LEN;
    for (index, message) in messages.iter().enumerate() {
        if message.len() > u16::MAX as usize {
            return Err(MoldUdp64EncodeError::MessageTooLarge {
                index,
                length: message.len(),
            });
        }
        required = required.checked_add(2 + message.len()).ok_or(
            MoldUdp64EncodeError::BufferTooSmall {
                required: usize::MAX,
                capacity: output.len(),
            },
        )?;
    }
    if output.len() < required {
        return Err(MoldUdp64EncodeError::BufferTooSmall {
            required,
            capacity: output.len(),
        });
    }
    encode_header(
        session,
        first_sequence,
        messages.len() as u16,
        &mut output[..MOLDUDP64_HEADER_LEN],
    )?;
    let mut offset = MOLDUDP64_HEADER_LEN;
    for message in messages {
        let length = message.len() as u16;
        output[offset..offset + 2].copy_from_slice(&length.to_be_bytes());
        offset += 2;
        output[offset..offset + message.len()].copy_from_slice(message);
        offset += message.len();
    }
    Ok(required)
}

/// Encodes a MoldUDP64 heartbeat or end-of-session marker.
pub fn encode_moldupd64_control(
    session: &[u8],
    next_sequence: u64,
    kind: MoldUdp64PacketKind,
    output: &mut [u8],
) -> Result<usize, MoldUdp64EncodeError> {
    let count = match kind {
        MoldUdp64PacketKind::Heartbeat => MOLDUDP64_HEARTBEAT_COUNT,
        MoldUdp64PacketKind::EndOfSession => MOLDUDP64_END_OF_SESSION_COUNT,
        MoldUdp64PacketKind::Data => {
            return Err(MoldUdp64EncodeError::InvalidMessageCount { count: 1 });
        }
    };
    encode_header(session, next_sequence, count, output)
}

fn encode_header(
    session: &[u8],
    sequence: u64,
    message_count: u16,
    output: &mut [u8],
) -> Result<usize, MoldUdp64EncodeError> {
    validate_session_for_encode(session)?;
    if output.len() < MOLDUDP64_HEADER_LEN {
        return Err(MoldUdp64EncodeError::BufferTooSmall {
            required: MOLDUDP64_HEADER_LEN,
            capacity: output.len(),
        });
    }
    output[..MOLDUDP64_SESSION_LEN].copy_from_slice(session);
    output[10..18].copy_from_slice(&sequence.to_be_bytes());
    output[18..20].copy_from_slice(&message_count.to_be_bytes());
    Ok(MOLDUDP64_HEADER_LEN)
}

fn validate_session_for_encode(session: &[u8]) -> Result<(), MoldUdp64EncodeError> {
    if session.len() != MOLDUDP64_SESSION_LEN {
        return Err(MoldUdp64EncodeError::InvalidSession {
            actual: session.len(),
        });
    }
    for (offset, &value) in session.iter().enumerate() {
        if !value.is_ascii() {
            return Err(MoldUdp64EncodeError::NonAscii { offset, value });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> &'static [u8] {
        b"SESSION   "
    }

    fn data_packet(sequence: u64, messages: &[&[u8]]) -> Vec<u8> {
        let capacity = MOLDUDP64_HEADER_LEN
            + messages
                .iter()
                .map(|message| 2 + message.len())
                .sum::<usize>();
        let mut output = vec![0; capacity];
        let length = encode_moldupd64_packet(session(), sequence, messages, &mut output).unwrap();
        output.truncate(length);
        output
    }

    fn control_packet(sequence: u64, kind: MoldUdp64PacketKind) -> Vec<u8> {
        let mut output = [0; MOLDUDP64_HEADER_LEN];
        let length = encode_moldupd64_control(session(), sequence, kind, &mut output).unwrap();
        output[..length].to_vec()
    }

    #[test]
    fn decodes_variable_messages_and_assigns_implicit_sequences() {
        let wire = data_packet(100, &[b"A", b"", b"ITCH"]);
        let packet = MoldUdp64Packet::decode(&wire, 32).unwrap();
        assert_eq!(packet.session(), session());
        assert_eq!(packet.kind(), MoldUdp64PacketKind::Data);
        assert_eq!(packet.first_sequence(), 100);
        assert_eq!(packet.message_count(), 3);
        assert_eq!(packet.last_sequence(), Some(102));
        let messages: Vec<_> = packet.messages().collect();
        assert_eq!(
            messages[0],
            MoldUdp64Message {
                sequence: 100,
                payload: b"A"
            }
        );
        assert_eq!(
            messages[1],
            MoldUdp64Message {
                sequence: 101,
                payload: b""
            }
        );
        assert_eq!(
            messages[2],
            MoldUdp64Message {
                sequence: 102,
                payload: b"ITCH"
            }
        );
    }

    #[test]
    fn heartbeat_and_end_markers_have_no_blocks() {
        for kind in [
            MoldUdp64PacketKind::Heartbeat,
            MoldUdp64PacketKind::EndOfSession,
        ] {
            let wire = control_packet(55, kind);
            let packet = MoldUdp64Packet::decode(&wire, 16).unwrap();
            assert_eq!(packet.kind(), kind);
            assert_eq!(packet.next_sequence().unwrap(), 55);
            assert_eq!(packet.messages().count(), 0);
        }
    }

    #[test]
    fn malformed_blocks_and_control_payloads_fail_closed() {
        let mut truncated = data_packet(1, &[b"abc"]);
        truncated.truncate(truncated.len() - 1);
        assert!(matches!(
            MoldUdp64Packet::decode(&truncated, 32),
            Err(MoldUdp64DecodeError::TruncatedMessageBlock { index: 0, .. })
        ));

        let mut trailing = data_packet(1, &[b"abc"]);
        trailing.push(0);
        assert_eq!(
            MoldUdp64Packet::decode(&trailing, 32),
            Err(MoldUdp64DecodeError::TrailingBytes { trailing: 1 })
        );

        let mut heartbeat = control_packet(1, MoldUdp64PacketKind::Heartbeat);
        heartbeat.push(1);
        assert!(matches!(
            MoldUdp64Packet::decode(&heartbeat, 32),
            Err(MoldUdp64DecodeError::ControlPacketHasPayload {
                kind: MoldUdp64PacketKind::Heartbeat,
                trailing: 1
            })
        ));
    }

    #[test]
    fn configured_message_bound_and_session_ascii_are_enforced() {
        let wire = data_packet(1, &[b"long"]);
        assert!(matches!(
            MoldUdp64Packet::decode(&wire, 3),
            Err(MoldUdp64DecodeError::MessageTooLarge {
                index: 0,
                length: 4,
                max_message_len: 3
            })
        ));
        let mut invalid = data_packet(1, &[b"x"]);
        invalid[0] = 0x80;
        assert!(matches!(
            MoldUdp64Packet::decode(&invalid, 16),
            Err(MoldUdp64DecodeError::NonAscii { offset: 0, .. })
        ));
    }

    #[test]
    fn requests_and_downstream_packets_encode_big_endian_fields() {
        let request = MoldUdp64Request::new(session(), 0x0102_0304_0506_0708, 7).unwrap();
        let mut output = [0; MOLDUDP64_HEADER_LEN];
        assert_eq!(request.encode_into(&mut output).unwrap(), 20);
        assert_eq!(&output[10..18], &0x0102_0304_0506_0708_u64.to_be_bytes());
        assert_eq!(&output[18..20], &7_u16.to_be_bytes());

        let packet = data_packet(10, &[b"one", b"two"]);
        assert_eq!(&packet[18..20], &2_u16.to_be_bytes());
        assert_eq!(&packet[20..22], &3_u16.to_be_bytes());
    }

    #[test]
    fn receiver_preserves_gap_boundary_and_accepts_recovery() {
        let first = data_packet(10, &[b"A", b"B"]);
        let gap = data_packet(14, &[b"E"]);
        let recovered = data_packet(12, &[b"C", b"D"]);
        let mut receiver = MoldUdp64Receiver::for_session(session()).unwrap();

        let first_packet = MoldUdp64Packet::decode(&first, 16).unwrap();
        assert_eq!(
            receiver.observe_packet(&first_packet).unwrap(),
            MoldUdp64SequenceObservation::FirstData {
                first_sequence: 10,
                message_count: 2
            }
        );
        assert_eq!(receiver.next_expected_sequence(), Some(12));

        let gap_packet = MoldUdp64Packet::decode(&gap, 16).unwrap();
        assert_eq!(
            receiver.observe_packet(&gap_packet).unwrap(),
            MoldUdp64SequenceObservation::Gap {
                expected: 12,
                received: 14
            }
        );
        assert_eq!(receiver.next_expected_sequence(), Some(12));

        let recovered_packet = MoldUdp64Packet::decode(&recovered, 16).unwrap();
        assert_eq!(
            receiver.observe_packet(&recovered_packet).unwrap(),
            MoldUdp64SequenceObservation::NextData {
                first_sequence: 12,
                message_count: 2
            }
        );
        assert_eq!(receiver.state(), MoldUdp64ReceiverState::Live);
        assert_eq!(receiver.next_expected_sequence(), Some(14));
    }

    #[test]
    fn receiver_handles_heartbeat_end_and_session_mismatch() {
        let heartbeat = control_packet(5, MoldUdp64PacketKind::Heartbeat);
        let end = control_packet(5, MoldUdp64PacketKind::EndOfSession);
        let mut receiver = MoldUdp64Receiver::new();
        let heartbeat_packet = MoldUdp64Packet::decode(&heartbeat, 16).unwrap();
        assert_eq!(
            receiver.observe_packet(&heartbeat_packet).unwrap(),
            MoldUdp64SequenceObservation::Heartbeat { next_sequence: 5 }
        );
        let end_packet = MoldUdp64Packet::decode(&end, 16).unwrap();
        assert_eq!(
            receiver.observe_packet(&end_packet).unwrap(),
            MoldUdp64SequenceObservation::EndOfSession { next_sequence: 5 }
        );
        assert_eq!(receiver.state(), MoldUdp64ReceiverState::Ended);
        assert_eq!(
            receiver.observe_packet(&heartbeat_packet),
            Err(MoldUdp64ReceiverError::AfterEndOfSession)
        );

        let other = data_packet(5, &[b"x"]);
        let other_packet = MoldUdp64Packet::decode(&other, 16).unwrap();
        let mut pinned = MoldUdp64Receiver::for_session(b"OTHER     ").unwrap();
        assert!(matches!(
            pinned.observe_packet(&other_packet),
            Err(MoldUdp64ReceiverError::SessionMismatch { .. })
        ));
    }
}
