//! Bounded SoupBinTCP 3.0 framing and session primitives.
//!
//! The module stops at the SoupBinTCP envelope. It does not open sockets,
//! schedule reconnects, or interpret the higher-level payload carried by a
//! sequenced data packet. A caller can therefore compose it with an existing
//! synchronous transport, a custom event loop, the Nasdaq ITCH codec, or a
//! replay source without paying for an async runtime or an allocation on the
//! packet path.

use std::error::Error;
use std::fmt;

use crate::{FramingError, LengthPrefixedFramer};

/// The exact SoupBinTCP specification represented by this module.
pub const SOUPBINTCP_3_SPECIFICATION: &str = "SoupBinTCP Version 3.00";

/// The width of the SoupBinTCP length field in bytes.
pub const SOUPBINTCP_LENGTH_PREFIX_LEN: usize = 2;

/// The largest payload that can follow a SoupBinTCP packet type.
pub const SOUPBINTCP_MAX_PAYLOAD_LEN: usize = u16::MAX as usize - 1;

/// The fixed width of a SoupBinTCP username field.
pub const SOUPBINTCP_USERNAME_LEN: usize = 6;

/// The fixed width of a SoupBinTCP password field.
pub const SOUPBINTCP_PASSWORD_LEN: usize = 10;

/// The fixed width of a SoupBinTCP session identifier.
pub const SOUPBINTCP_SESSION_LEN: usize = 10;

/// The fixed width of an ASCII SoupBinTCP sequence field.
pub const SOUPBINTCP_SEQUENCE_LEN: usize = 20;

/// The packet types defined by SoupBinTCP 3.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SoupBinTcpPacketType {
    /// Human-readable diagnostic text that either side may send.
    Debug,
    /// Server response indicating that login succeeded.
    LoginAccepted,
    /// Server response indicating that login failed.
    LoginRejected,
    /// Server envelope containing one sequenced higher-level message.
    SequencedData,
    /// Server liveness packet sent when no server data was recently sent.
    ServerHeartbeat,
    /// Server marker indicating that the current session has ended.
    EndOfSession,
    /// Client request containing credentials and a requested sequence.
    LoginRequest,
    /// Client envelope containing one unsequenced higher-level message.
    UnsequencedData,
    /// Client liveness packet sent when no client data was recently sent.
    ClientHeartbeat,
    /// Client request to terminate the connection.
    LogoutRequest,
    /// An extension or future packet type not defined by SoupBinTCP 3.0.
    Unknown(u8),
}

impl SoupBinTcpPacketType {
    /// Converts a wire packet-type byte into its typed representation.
    pub const fn from_byte(value: u8) -> Self {
        match value {
            b'+' => Self::Debug,
            b'A' => Self::LoginAccepted,
            b'J' => Self::LoginRejected,
            b'S' => Self::SequencedData,
            b'H' => Self::ServerHeartbeat,
            b'Z' => Self::EndOfSession,
            b'L' => Self::LoginRequest,
            b'U' => Self::UnsequencedData,
            b'R' => Self::ClientHeartbeat,
            b'O' => Self::LogoutRequest,
            other => Self::Unknown(other),
        }
    }

    /// Returns the byte used for this packet type on the wire.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Debug => b'+',
            Self::LoginAccepted => b'A',
            Self::LoginRejected => b'J',
            Self::SequencedData => b'S',
            Self::ServerHeartbeat => b'H',
            Self::EndOfSession => b'Z',
            Self::LoginRequest => b'L',
            Self::UnsequencedData => b'U',
            Self::ClientHeartbeat => b'R',
            Self::LogoutRequest => b'O',
            Self::Unknown(value) => value,
        }
    }

    /// Returns whether this packet is normally sent by a SoupBinTCP server.
    pub const fn is_server_packet(self) -> bool {
        matches!(
            self,
            Self::Debug
                | Self::LoginAccepted
                | Self::LoginRejected
                | Self::SequencedData
                | Self::ServerHeartbeat
                | Self::EndOfSession
        )
    }

    /// Returns whether this packet is normally sent by a SoupBinTCP client.
    pub const fn is_client_packet(self) -> bool {
        matches!(
            self,
            Self::Debug
                | Self::LoginRequest
                | Self::UnsequencedData
                | Self::ClientHeartbeat
                | Self::LogoutRequest
        )
    }
}

impl fmt::Display for SoupBinTcpPacketType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Debug => f.write_str("Debug (+)"),
            Self::LoginAccepted => f.write_str("LoginAccepted (A)"),
            Self::LoginRejected => f.write_str("LoginRejected (J)"),
            Self::SequencedData => f.write_str("SequencedData (S)"),
            Self::ServerHeartbeat => f.write_str("ServerHeartbeat (H)"),
            Self::EndOfSession => f.write_str("EndOfSession (Z)"),
            Self::LoginRequest => f.write_str("LoginRequest (L)"),
            Self::UnsequencedData => f.write_str("UnsequencedData (U)"),
            Self::ClientHeartbeat => f.write_str("ClientHeartbeat (R)"),
            Self::LogoutRequest => f.write_str("LogoutRequest (O)"),
            Self::Unknown(value) => write!(f, "Unknown (0x{value:02X})"),
        }
    }
}

/// A failure encountered while framing or decoding a SoupBinTCP packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SoupBinTcpDecodeError {
    /// The bounded stream framer rejected the input or configuration.
    Framing(FramingError),
    /// The packet length included no packet-type byte.
    EmptyPacket,
    /// A typed decoder was called for a different packet type.
    UnexpectedPacketType {
        /// Packet type required by the typed decoder.
        expected: SoupBinTcpPacketType,
        /// Packet type present on the wire.
        actual: SoupBinTcpPacketType,
    },
    /// A typed packet did not contain its required fixed-width payload.
    InvalidPayloadLength {
        /// Packet whose payload was checked.
        packet_type: SoupBinTcpPacketType,
        /// Required payload length, when fixed by the protocol.
        expected: usize,
        /// Actual payload length.
        actual: usize,
    },
    /// A fixed-width ASCII field contained a byte outside ASCII.
    NonAscii {
        /// Field containing the invalid byte.
        field: &'static str,
        /// Offset within that field.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
    /// A fixed-width decimal sequence field was malformed.
    InvalidSequence {
        /// Offset within the sequence field.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
}

impl fmt::Display for SoupBinTcpDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Framing(error) => write!(f, "SoupBinTCP framing failed: {error}"),
            Self::EmptyPacket => f.write_str("SoupBinTCP packet has no packet type"),
            Self::UnexpectedPacketType { expected, actual } => {
                write!(f, "expected {expected}, received {actual}")
            }
            Self::InvalidPayloadLength {
                packet_type,
                expected,
                actual,
            } => write!(
                f,
                "{packet_type} requires payload length {expected}, received {actual}"
            ),
            Self::NonAscii {
                field,
                offset,
                value,
            } => write!(
                f,
                "SoupBinTCP field {field} contains non-ASCII byte 0x{value:02X} at offset {offset}"
            ),
            Self::InvalidSequence { offset, value } => write!(
                f,
                "SoupBinTCP sequence field contains byte 0x{value:02X} at offset {offset}"
            ),
        }
    }
}

impl Error for SoupBinTcpDecodeError {}

impl From<FramingError> for SoupBinTcpDecodeError {
    fn from(value: FramingError) -> Self {
        Self::Framing(value)
    }
}

/// A failure encountered while encoding a SoupBinTCP packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SoupBinTcpEncodeError {
    /// The caller's output buffer cannot hold the encoded packet.
    BufferTooSmall {
        /// Required output length in bytes.
        required: usize,
        /// Available output capacity in bytes.
        capacity: usize,
    },
    /// The payload cannot be represented by the 16-bit wire length.
    PayloadTooLarge {
        /// Supplied payload length.
        payload_len: usize,
        /// Largest representable payload length.
        max_payload_len: usize,
    },
    /// A login field exceeded its fixed wire width.
    FieldTooLong {
        /// Field name.
        field: &'static str,
        /// Supplied field length.
        actual: usize,
        /// Fixed field width.
        max: usize,
    },
    /// A login field contained a byte outside ASCII.
    NonAscii {
        /// Field name.
        field: &'static str,
        /// Offset within the field.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
}

impl fmt::Display for SoupBinTcpEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooSmall { required, capacity } => write!(
                f,
                "SoupBinTCP output buffer requires {required} bytes, capacity is {capacity}"
            ),
            Self::PayloadTooLarge {
                payload_len,
                max_payload_len,
            } => write!(
                f,
                "SoupBinTCP payload length {payload_len} exceeds maximum {max_payload_len}"
            ),
            Self::FieldTooLong { field, actual, max } => write!(
                f,
                "SoupBinTCP field {field} has length {actual}, maximum is {max}"
            ),
            Self::NonAscii {
                field,
                offset,
                value,
            } => write!(
                f,
                "SoupBinTCP field {field} contains non-ASCII byte 0x{value:02X} at offset {offset}"
            ),
        }
    }
}

impl Error for SoupBinTcpEncodeError {}

/// A borrowed packet returned by [`SoupBinTcpFramer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoupBinTcpPacket<'a> {
    packet_type: SoupBinTcpPacketType,
    payload: &'a [u8],
}

impl<'a> SoupBinTcpPacket<'a> {
    /// Returns the decoded packet type.
    pub const fn packet_type(self) -> SoupBinTcpPacketType {
        self.packet_type
    }

    /// Returns the opaque higher-level payload without copying it.
    pub const fn payload(self) -> &'a [u8] {
        self.payload
    }

    /// Returns the payload length in bytes.
    pub const fn payload_len(self) -> usize {
        self.payload.len()
    }

    /// Parses a login-accepted packet and validates its fixed fields.
    pub fn login_accepted(self) -> Result<SoupBinTcpLoginAccepted<'a>, SoupBinTcpDecodeError> {
        self.expect_type(SoupBinTcpPacketType::LoginAccepted)?;
        if self.payload.len() != SOUPBINTCP_SESSION_LEN + SOUPBINTCP_SEQUENCE_LEN {
            return Err(SoupBinTcpDecodeError::InvalidPayloadLength {
                packet_type: self.packet_type,
                expected: SOUPBINTCP_SESSION_LEN + SOUPBINTCP_SEQUENCE_LEN,
                actual: self.payload.len(),
            });
        }
        let session = &self.payload[..SOUPBINTCP_SESSION_LEN];
        validate_ascii("session", session)?;
        let sequence = &self.payload[SOUPBINTCP_SESSION_LEN..];
        let next_sequence = parse_sequence(sequence)?;
        Ok(SoupBinTcpLoginAccepted {
            session,
            next_sequence,
        })
    }

    /// Parses a login-rejected packet and returns its reason code.
    pub fn login_rejected(self) -> Result<SoupBinTcpLoginRejected, SoupBinTcpDecodeError> {
        self.expect_type(SoupBinTcpPacketType::LoginRejected)?;
        if self.payload.len() != 1 {
            return Err(SoupBinTcpDecodeError::InvalidPayloadLength {
                packet_type: self.packet_type,
                expected: 1,
                actual: self.payload.len(),
            });
        }
        Ok(SoupBinTcpLoginRejected {
            reason: SoupBinTcpRejectReason::from_byte(self.payload[0]),
        })
    }

    /// Returns the higher-level message in a sequenced data packet.
    pub fn sequenced_data(self) -> Result<&'a [u8], SoupBinTcpDecodeError> {
        self.expect_type(SoupBinTcpPacketType::SequencedData)?;
        Ok(self.payload)
    }

    /// Returns the higher-level message in an unsequenced data packet.
    pub fn unsequenced_data(self) -> Result<&'a [u8], SoupBinTcpDecodeError> {
        self.expect_type(SoupBinTcpPacketType::UnsequencedData)?;
        Ok(self.payload)
    }

    fn expect_type(self, expected: SoupBinTcpPacketType) -> Result<(), SoupBinTcpDecodeError> {
        if self.packet_type != expected {
            return Err(SoupBinTcpDecodeError::UnexpectedPacketType {
                expected,
                actual: self.packet_type,
            });
        }
        Ok(())
    }
}

/// Incremental, bounded SoupBinTCP packet framer.
pub struct SoupBinTcpFramer<'a> {
    inner: LengthPrefixedFramer<'a>,
    max_payload_len: usize,
}

impl<'a> SoupBinTcpFramer<'a> {
    /// Creates a framer over caller-owned scratch storage.
    ///
    /// `max_payload_len` is an application safety limit. The SoupBinTCP wire
    /// length is 16-bit and counts the packet type byte plus the payload, so
    /// no caller can configure a limit above [`SOUPBINTCP_MAX_PAYLOAD_LEN`].
    pub fn new(
        storage: &'a mut [u8],
        max_payload_len: usize,
    ) -> Result<Self, SoupBinTcpDecodeError> {
        if max_payload_len > SOUPBINTCP_MAX_PAYLOAD_LEN {
            return Err(SoupBinTcpDecodeError::Framing(
                FramingError::FrameTooLarge {
                    length: max_payload_len,
                    max_payload_len: SOUPBINTCP_MAX_PAYLOAD_LEN,
                },
            ));
        }
        let max_body_len = max_payload_len.saturating_add(1);
        Ok(Self {
            inner: LengthPrefixedFramer::new(
                storage,
                SOUPBINTCP_LENGTH_PREFIX_LEN,
                crate::BinaryByteOrder::BigEndian,
                max_body_len,
            )?,
            max_payload_len,
        })
    }

    /// Returns the configured maximum higher-level payload length.
    pub const fn max_payload_len(&self) -> usize {
        self.max_payload_len
    }

    /// Checks that buffered stream input ends at a complete framing boundary.
    ///
    /// Complete packets may remain unconsumed. This neither consumes nor closes
    /// the framer, and additional input may be supplied after a failed check.
    /// Use [`Self::next_packet`] and the appropriate typed packet/session
    /// decoders to validate protocol semantics. This check alone does not
    /// establish a clean SoupBinTCP session end.
    ///
    /// # Errors
    /// Returns [`SoupBinTcpDecodeError::Framing`] for a truncated prefix,
    /// truncated payload, or invalid length anywhere in the buffered input.
    /// Both framer state and scratch bytes remain unchanged on every result.
    pub fn validate_end_of_input(&self) -> Result<(), SoupBinTcpDecodeError> {
        self.inner.validate_end_of_input().map_err(Into::into)
    }

    /// Returns the number of bytes currently buffered.
    pub const fn buffered_len(&self) -> usize {
        self.inner.buffered_len()
    }

    /// Appends one TCP read chunk without allocating.
    pub fn push(&mut self, input: &[u8]) -> Result<usize, SoupBinTcpDecodeError> {
        Ok(self.inner.push(input)?)
    }

    /// Returns the next complete borrowed SoupBinTCP packet.
    pub fn next_packet(&mut self) -> Result<Option<SoupBinTcpPacket<'_>>, SoupBinTcpDecodeError> {
        let Some(frame) = self.inner.next_frame()? else {
            return Ok(None);
        };
        let body = frame.payload();
        let Some((&packet_type, payload)) = body.split_first() else {
            return Err(SoupBinTcpDecodeError::EmptyPacket);
        };
        Ok(Some(SoupBinTcpPacket {
            packet_type: SoupBinTcpPacketType::from_byte(packet_type),
            payload,
        }))
    }

    /// Discards buffered bytes while retaining the configured limit.
    pub fn reset(&mut self) {
        self.inner.reset();
    }
}

/// Encodes one SoupBinTCP packet into caller-provided storage.
pub fn encode_soupbintcp_packet(
    packet_type: SoupBinTcpPacketType,
    payload: &[u8],
    output: &mut [u8],
) -> Result<usize, SoupBinTcpEncodeError> {
    let body_len = payload
        .len()
        .checked_add(1)
        .ok_or(SoupBinTcpEncodeError::PayloadTooLarge {
            payload_len: payload.len(),
            max_payload_len: SOUPBINTCP_MAX_PAYLOAD_LEN,
        })?;
    if body_len > u16::MAX as usize {
        return Err(SoupBinTcpEncodeError::PayloadTooLarge {
            payload_len: payload.len(),
            max_payload_len: SOUPBINTCP_MAX_PAYLOAD_LEN,
        });
    }
    let required = body_len + SOUPBINTCP_LENGTH_PREFIX_LEN;
    if output.len() < required {
        return Err(SoupBinTcpEncodeError::BufferTooSmall {
            required,
            capacity: output.len(),
        });
    }
    output[..SOUPBINTCP_LENGTH_PREFIX_LEN].copy_from_slice(&(body_len as u16).to_be_bytes());
    output[SOUPBINTCP_LENGTH_PREFIX_LEN] = packet_type.as_byte();
    output[SOUPBINTCP_LENGTH_PREFIX_LEN + 1..required].copy_from_slice(payload);
    Ok(required)
}

/// A validated, borrowed SoupBinTCP login request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoupBinTcpLoginRequest<'a> {
    username: &'a [u8],
    password: &'a [u8],
    requested_session: &'a [u8],
    requested_sequence: u64,
}

impl<'a> SoupBinTcpLoginRequest<'a> {
    /// Creates a login request from caller-owned credential and session bytes.
    ///
    /// The fields are validated as ASCII and right-padded with spaces only
    /// when encoded. Credentials are never copied into this view or retained
    /// by the session state machine.
    pub fn new(
        username: &'a [u8],
        password: &'a [u8],
        requested_session: &'a [u8],
        requested_sequence: u64,
    ) -> Result<Self, SoupBinTcpEncodeError> {
        validate_encode_field("username", username, SOUPBINTCP_USERNAME_LEN)?;
        validate_encode_field("password", password, SOUPBINTCP_PASSWORD_LEN)?;
        validate_encode_field(
            "requested_session",
            requested_session,
            SOUPBINTCP_SESSION_LEN,
        )?;
        Ok(Self {
            username,
            password,
            requested_session,
            requested_sequence,
        })
    }

    /// Returns the username bytes supplied by the caller.
    pub const fn username(&self) -> &'a [u8] {
        self.username
    }

    /// Returns the password bytes supplied by the caller.
    pub const fn password(&self) -> &'a [u8] {
        self.password
    }

    /// Returns the requested session bytes supplied by the caller.
    pub const fn requested_session(&self) -> &'a [u8] {
        self.requested_session
    }

    /// Returns the next sequence number requested from the server.
    pub const fn requested_sequence(&self) -> u64 {
        self.requested_sequence
    }

    /// Encodes the fixed-width login packet into caller-provided storage.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, SoupBinTcpEncodeError> {
        const BODY_LEN: usize = 1
            + SOUPBINTCP_USERNAME_LEN
            + SOUPBINTCP_PASSWORD_LEN
            + SOUPBINTCP_SESSION_LEN
            + SOUPBINTCP_SEQUENCE_LEN;
        const PACKET_LEN: usize = SOUPBINTCP_LENGTH_PREFIX_LEN + BODY_LEN;
        if output.len() < PACKET_LEN {
            return Err(SoupBinTcpEncodeError::BufferTooSmall {
                required: PACKET_LEN,
                capacity: output.len(),
            });
        }
        output[..2].copy_from_slice(&(BODY_LEN as u16).to_be_bytes());
        output[2] = SoupBinTcpPacketType::LoginRequest.as_byte();
        write_right_padded(&mut output[3..9], self.username);
        write_right_padded(&mut output[9..19], self.password);
        write_right_padded(&mut output[19..29], self.requested_session);
        write_sequence(&mut output[29..49], self.requested_sequence);
        Ok(PACKET_LEN)
    }
}

/// A successful SoupBinTCP login response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoupBinTcpLoginAccepted<'a> {
    session: &'a [u8],
    next_sequence: u64,
}

impl<'a> SoupBinTcpLoginAccepted<'a> {
    /// Returns the fixed-width session identifier without trimming or copying.
    pub const fn session(&self) -> &'a [u8] {
        self.session
    }

    /// Returns the first sequenced message number that the server will send.
    pub const fn next_sequence(&self) -> u64 {
        self.next_sequence
    }
}

/// The reason supplied by a SoupBinTCP login rejection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SoupBinTcpRejectReason {
    /// Username or password was not authorized.
    NotAuthorized,
    /// Requested session was invalid or unavailable.
    SessionNotAvailable,
    /// A venue-specific reason code was returned.
    Unknown(u8),
}

impl SoupBinTcpRejectReason {
    /// Converts the one-byte wire reason code to a typed value.
    pub const fn from_byte(value: u8) -> Self {
        match value {
            b'A' => Self::NotAuthorized,
            b'S' => Self::SessionNotAvailable,
            other => Self::Unknown(other),
        }
    }
}

/// A failed SoupBinTCP login response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoupBinTcpLoginRejected {
    reason: SoupBinTcpRejectReason,
}

impl SoupBinTcpLoginRejected {
    /// Returns the server's rejection reason.
    pub const fn reason(&self) -> SoupBinTcpRejectReason {
        self.reason
    }
}

/// Session phase tracked by [`SoupBinTcpSession`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoupBinTcpSessionPhase {
    /// No login is currently in progress.
    Disconnected,
    /// A login request was sent and a server response is expected.
    AwaitingLogin,
    /// Login succeeded and server packets may be consumed.
    Active,
    /// The server rejected the last login attempt.
    Rejected,
    /// The server marked the current session as finished.
    Ended,
}

/// An event emitted after a SoupBinTCP session consumes a server packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoupBinTcpSessionEvent<'a> {
    /// Diagnostic bytes that may be ignored by higher-level application code.
    Debug {
        /// Borrowed diagnostic payload.
        payload: &'a [u8],
    },
    /// Login succeeded and the session sequence starts at `next_sequence`.
    LoginAccepted {
        /// Session identifier from the server.
        session: &'a [u8],
        /// First sequenced message number from the server.
        next_sequence: u64,
    },
    /// Login failed and the server will close the connection.
    LoginRejected {
        /// Typed server rejection reason.
        reason: SoupBinTcpRejectReason,
    },
    /// One sequenced higher-level message with its locally assigned number.
    SequencedData {
        /// Sequence number assigned from the login-accepted boundary.
        sequence: u64,
        /// Borrowed higher-level message bytes.
        payload: &'a [u8],
    },
    /// Server heartbeat received while the session is active.
    ServerHeartbeat,
    /// Server ended the current session.
    EndOfSession,
}

/// A failure caused by an invalid SoupBinTCP session transition or sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SoupBinTcpSessionError {
    /// A typed packet could not be decoded.
    Decode(SoupBinTcpDecodeError),
    /// The requested operation is invalid in the current phase.
    InvalidTransition {
        /// Current session phase.
        phase: SoupBinTcpSessionPhase,
        /// Operation that was attempted.
        operation: &'static str,
    },
    /// A client-originated or otherwise invalid packet arrived from the server.
    UnexpectedPacket {
        /// Current session phase.
        phase: SoupBinTcpSessionPhase,
        /// Received packet type.
        packet_type: SoupBinTcpPacketType,
    },
    /// The accepted login reported an invalid first sequence number.
    InvalidSequenceStart {
        /// Sequence number reported by the server.
        sequence: u64,
    },
    /// The local sequence counter cannot advance past `u64::MAX`.
    SequenceExhausted,
}

impl fmt::Display for SoupBinTcpSessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "SoupBinTCP session decode failed: {error}"),
            Self::InvalidTransition { phase, operation } => {
                write!(
                    f,
                    "cannot {operation} while SoupBinTCP session is {phase:?}"
                )
            }
            Self::UnexpectedPacket { phase, packet_type } => write!(
                f,
                "received {packet_type} while SoupBinTCP session is {phase:?}"
            ),
            Self::InvalidSequenceStart { sequence } => {
                write!(
                    f,
                    "SoupBinTCP login accepted invalid first sequence {sequence}"
                )
            }
            Self::SequenceExhausted => f.write_str("SoupBinTCP local sequence counter exhausted"),
        }
    }
}

impl Error for SoupBinTcpSessionError {}

impl From<SoupBinTcpDecodeError> for SoupBinTcpSessionError {
    fn from(value: SoupBinTcpDecodeError) -> Self {
        Self::Decode(value)
    }
}

/// Allocation-free state machine for one SoupBinTCP client session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoupBinTcpSession {
    phase: SoupBinTcpSessionPhase,
    session: [u8; SOUPBINTCP_SESSION_LEN],
    next_sequence: Option<u64>,
}

impl Default for SoupBinTcpSession {
    fn default() -> Self {
        Self::new()
    }
}

impl SoupBinTcpSession {
    /// Creates a disconnected session with no retained server credentials.
    pub const fn new() -> Self {
        Self {
            phase: SoupBinTcpSessionPhase::Disconnected,
            session: [b' '; SOUPBINTCP_SESSION_LEN],
            next_sequence: None,
        }
    }

    /// Returns the current session phase.
    pub const fn phase(&self) -> SoupBinTcpSessionPhase {
        self.phase
    }

    /// Returns the server session identifier retained after login acceptance.
    pub const fn session(&self) -> &[u8; SOUPBINTCP_SESSION_LEN] {
        &self.session
    }

    /// Returns the next locally assigned sequence number, if logged in.
    pub const fn next_sequence(&self) -> Option<u64> {
        self.next_sequence
    }

    /// Marks that the caller has sent a login request.
    pub fn begin_login(&mut self) -> Result<(), SoupBinTcpSessionError> {
        if matches!(
            self.phase,
            SoupBinTcpSessionPhase::AwaitingLogin | SoupBinTcpSessionPhase::Active
        ) {
            return Err(SoupBinTcpSessionError::InvalidTransition {
                phase: self.phase,
                operation: "begin login",
            });
        }
        self.phase = SoupBinTcpSessionPhase::AwaitingLogin;
        self.next_sequence = None;
        Ok(())
    }

    /// Forgets the connection and returns to the disconnected phase.
    pub const fn disconnect(&mut self) {
        self.phase = SoupBinTcpSessionPhase::Disconnected;
        self.session = [b' '; SOUPBINTCP_SESSION_LEN];
        self.next_sequence = None;
    }

    /// Applies one server packet and returns the resulting borrowed event.
    pub fn on_server_packet<'a>(
        &mut self,
        packet: SoupBinTcpPacket<'a>,
    ) -> Result<SoupBinTcpSessionEvent<'a>, SoupBinTcpSessionError> {
        if packet.packet_type == SoupBinTcpPacketType::Debug {
            return Ok(SoupBinTcpSessionEvent::Debug {
                payload: packet.payload,
            });
        }
        match self.phase {
            SoupBinTcpSessionPhase::AwaitingLogin => match packet.packet_type {
                SoupBinTcpPacketType::LoginAccepted => {
                    let accepted = packet.login_accepted()?;
                    if accepted.next_sequence == 0 {
                        return Err(SoupBinTcpSessionError::InvalidSequenceStart {
                            sequence: accepted.next_sequence,
                        });
                    }
                    self.session.copy_from_slice(accepted.session);
                    self.next_sequence = Some(accepted.next_sequence);
                    self.phase = SoupBinTcpSessionPhase::Active;
                    Ok(SoupBinTcpSessionEvent::LoginAccepted {
                        session: accepted.session,
                        next_sequence: accepted.next_sequence,
                    })
                }
                SoupBinTcpPacketType::LoginRejected => {
                    let rejected = packet.login_rejected()?;
                    self.phase = SoupBinTcpSessionPhase::Rejected;
                    self.next_sequence = None;
                    Ok(SoupBinTcpSessionEvent::LoginRejected {
                        reason: rejected.reason,
                    })
                }
                _ => Err(SoupBinTcpSessionError::UnexpectedPacket {
                    phase: self.phase,
                    packet_type: packet.packet_type,
                }),
            },
            SoupBinTcpSessionPhase::Active => match packet.packet_type {
                SoupBinTcpPacketType::SequencedData => {
                    let sequence = self
                        .next_sequence
                        .ok_or(SoupBinTcpSessionError::SequenceExhausted)?;
                    let payload = packet.payload;
                    self.next_sequence = sequence.checked_add(1);
                    Ok(SoupBinTcpSessionEvent::SequencedData { sequence, payload })
                }
                SoupBinTcpPacketType::ServerHeartbeat => {
                    if !packet.payload.is_empty() {
                        return Err(SoupBinTcpDecodeError::InvalidPayloadLength {
                            packet_type: packet.packet_type,
                            expected: 0,
                            actual: packet.payload.len(),
                        }
                        .into());
                    }
                    Ok(SoupBinTcpSessionEvent::ServerHeartbeat)
                }
                SoupBinTcpPacketType::EndOfSession => {
                    if !packet.payload.is_empty() {
                        return Err(SoupBinTcpDecodeError::InvalidPayloadLength {
                            packet_type: packet.packet_type,
                            expected: 0,
                            actual: packet.payload.len(),
                        }
                        .into());
                    }
                    self.phase = SoupBinTcpSessionPhase::Ended;
                    self.next_sequence = None;
                    Ok(SoupBinTcpSessionEvent::EndOfSession)
                }
                _ => Err(SoupBinTcpSessionError::UnexpectedPacket {
                    phase: self.phase,
                    packet_type: packet.packet_type,
                }),
            },
            phase => Err(SoupBinTcpSessionError::UnexpectedPacket {
                phase,
                packet_type: packet.packet_type,
            }),
        }
    }
}

fn validate_ascii(field: &'static str, bytes: &[u8]) -> Result<(), SoupBinTcpDecodeError> {
    for (offset, &value) in bytes.iter().enumerate() {
        if !value.is_ascii() {
            return Err(SoupBinTcpDecodeError::NonAscii {
                field,
                offset,
                value,
            });
        }
    }
    Ok(())
}

fn validate_encode_field(
    field: &'static str,
    bytes: &[u8],
    max: usize,
) -> Result<(), SoupBinTcpEncodeError> {
    if bytes.len() > max {
        return Err(SoupBinTcpEncodeError::FieldTooLong {
            field,
            actual: bytes.len(),
            max,
        });
    }
    for (offset, &value) in bytes.iter().enumerate() {
        if !value.is_ascii() {
            return Err(SoupBinTcpEncodeError::NonAscii {
                field,
                offset,
                value,
            });
        }
    }
    Ok(())
}

fn write_right_padded(output: &mut [u8], value: &[u8]) {
    output.fill(b' ');
    output[..value.len()].copy_from_slice(value);
}

fn write_sequence(output: &mut [u8], value: u64) {
    output.fill(b' ');
    let mut value = value;
    let mut cursor = output.len();
    if value == 0 {
        output[cursor - 1] = b'0';
        return;
    }
    while value != 0 {
        cursor -= 1;
        output[cursor] = b'0' + (value % 10) as u8;
        value /= 10;
    }
}

fn parse_sequence(bytes: &[u8]) -> Result<u64, SoupBinTcpDecodeError> {
    let mut value = 0_u64;
    let mut saw_digit = false;
    for (offset, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            if saw_digit {
                return Err(SoupBinTcpDecodeError::InvalidSequence {
                    offset,
                    value: byte,
                });
            }
            continue;
        }
        if !byte.is_ascii_digit() {
            return Err(SoupBinTcpDecodeError::InvalidSequence {
                offset,
                value: byte,
            });
        }
        saw_digit = true;
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add((byte - b'0') as u64))
            .ok_or(SoupBinTcpDecodeError::InvalidSequence {
                offset,
                value: byte,
            })?;
    }
    if !saw_digit {
        return Err(SoupBinTcpDecodeError::InvalidSequence {
            offset: 0,
            value: b' ',
        });
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(packet_type: SoupBinTcpPacketType, payload: &[u8]) -> Vec<u8> {
        let mut output = vec![0; payload.len() + 3];
        let len = encode_soupbintcp_packet(packet_type, payload, &mut output).unwrap();
        output.truncate(len);
        output
    }

    #[test]
    fn packet_type_round_trips_known_and_unknown_values() {
        for packet_type in [
            SoupBinTcpPacketType::Debug,
            SoupBinTcpPacketType::LoginAccepted,
            SoupBinTcpPacketType::LoginRejected,
            SoupBinTcpPacketType::SequencedData,
            SoupBinTcpPacketType::ServerHeartbeat,
            SoupBinTcpPacketType::EndOfSession,
            SoupBinTcpPacketType::UnsequencedData,
            SoupBinTcpPacketType::ClientHeartbeat,
            SoupBinTcpPacketType::LogoutRequest,
            SoupBinTcpPacketType::Unknown(0xFE),
        ] {
            assert_eq!(
                SoupBinTcpPacketType::from_byte(packet_type.as_byte()),
                packet_type
            );
        }
    }

    #[test]
    fn framer_handles_tcp_fragmentation_and_aggregation() {
        let first = packet(SoupBinTcpPacketType::SequencedData, b"A");
        let second = packet(SoupBinTcpPacketType::ServerHeartbeat, b"");
        let mut storage = [0; 64];
        let mut framer = SoupBinTcpFramer::new(&mut storage, 32).unwrap();
        framer.push(&first[..2]).unwrap();
        assert!(framer.next_packet().unwrap().is_none());
        framer.push(&first[2..]).unwrap();
        framer.push(&second).unwrap();
        let first_decoded = framer.next_packet().unwrap().unwrap();
        assert_eq!(
            first_decoded.packet_type(),
            SoupBinTcpPacketType::SequencedData
        );
        assert_eq!(first_decoded.payload(), b"A");
        let second_decoded = framer.next_packet().unwrap().unwrap();
        assert_eq!(
            second_decoded.packet_type(),
            SoupBinTcpPacketType::ServerHeartbeat
        );
        assert!(second_decoded.payload().is_empty());
        assert!(framer.next_packet().unwrap().is_none());
    }

    #[test]
    fn zero_length_body_is_rejected() {
        let mut storage = [0; 8];
        let mut framer = SoupBinTcpFramer::new(&mut storage, 4).unwrap();
        framer.push(&[0, 0]).unwrap();
        assert_eq!(
            framer.next_packet(),
            Err(SoupBinTcpDecodeError::EmptyPacket)
        );
    }

    #[test]
    fn encoder_writes_big_endian_length_and_rejects_limits() {
        let mut output = [0; 8];
        let len =
            encode_soupbintcp_packet(SoupBinTcpPacketType::UnsequencedData, b"OK", &mut output)
                .unwrap();
        assert_eq!(&output[..len], &[0, 3, b'U', b'O', b'K']);
        assert_eq!(
            encode_soupbintcp_packet(SoupBinTcpPacketType::Debug, &[0; 4], &mut [0; 4]),
            Err(SoupBinTcpEncodeError::BufferTooSmall {
                required: 7,
                capacity: 4
            })
        );
        assert!(matches!(
            encode_soupbintcp_packet(
                SoupBinTcpPacketType::Debug,
                &[0; SOUPBINTCP_MAX_PAYLOAD_LEN + 1],
                &mut []
            ),
            Err(SoupBinTcpEncodeError::PayloadTooLarge { .. })
        ));
    }

    #[test]
    fn login_request_is_fixed_width_and_space_padded() {
        let login = SoupBinTcpLoginRequest::new(b"user", b"secret", b"", 42).unwrap();
        let mut output = [0; 49];
        assert_eq!(login.encode_into(&mut output).unwrap(), 49);
        assert_eq!(&output[..3], &[0, 47, b'L']);
        assert_eq!(&output[3..9], b"user  ");
        assert_eq!(&output[9..19], b"secret    ");
        assert_eq!(&output[19..29], b"          ");
        assert_eq!(&output[29..49], b"                  42");
    }

    #[test]
    fn login_fields_reject_overflow_and_non_ascii() {
        assert!(matches!(
            SoupBinTcpLoginRequest::new(b"toolong", b"pw", b"", 1),
            Err(SoupBinTcpEncodeError::FieldTooLong {
                field: "username",
                ..
            })
        ));
        assert!(matches!(
            SoupBinTcpLoginRequest::new(b"user", &[0x80], b"", 1),
            Err(SoupBinTcpEncodeError::NonAscii {
                field: "password",
                ..
            })
        ));
    }

    #[test]
    fn login_acceptance_and_rejection_are_typed() {
        let mut accepted_payload = [b' '; SOUPBINTCP_SESSION_LEN + SOUPBINTCP_SEQUENCE_LEN];
        accepted_payload[..SOUPBINTCP_SESSION_LEN].copy_from_slice(b"SESSION   ");
        accepted_payload[27..].copy_from_slice(b"123");
        let accepted = packet(SoupBinTcpPacketType::LoginAccepted, &accepted_payload);
        let mut storage = [0; 128];
        let mut framer = SoupBinTcpFramer::new(&mut storage, 64).unwrap();
        framer.push(&accepted).unwrap();
        let accepted_packet = framer.next_packet().unwrap().unwrap();
        let login = accepted_packet.login_accepted().unwrap();
        assert_eq!(login.session(), b"SESSION   ");
        assert_eq!(login.next_sequence(), 123);

        let rejected = packet(SoupBinTcpPacketType::LoginRejected, b"A");
        framer.push(&rejected).unwrap();
        let rejected_packet = framer.next_packet().unwrap().unwrap();
        assert_eq!(
            rejected_packet.login_rejected().unwrap().reason(),
            SoupBinTcpRejectReason::NotAuthorized
        );
    }

    #[test]
    fn session_assigns_sequenced_numbers_and_transitions() {
        let mut accepted_payload = [b' '; SOUPBINTCP_SESSION_LEN + SOUPBINTCP_SEQUENCE_LEN];
        accepted_payload[..SOUPBINTCP_SESSION_LEN].copy_from_slice(b"SESSION   ");
        accepted_payload[29] = b'1';
        let accepted = packet(SoupBinTcpPacketType::LoginAccepted, &accepted_payload);
        let data = packet(SoupBinTcpPacketType::SequencedData, b"ITCH");
        let heartbeat = packet(SoupBinTcpPacketType::ServerHeartbeat, b"");
        let end = packet(SoupBinTcpPacketType::EndOfSession, b"");
        let mut storage = [0; 128];
        let mut framer = SoupBinTcpFramer::new(&mut storage, 64).unwrap();
        let mut session = SoupBinTcpSession::new();
        session.begin_login().unwrap();
        for bytes in [&accepted, &data, &heartbeat, &end] {
            framer.push(bytes).unwrap();
            let packet = framer.next_packet().unwrap().unwrap();
            let event = session.on_server_packet(packet).unwrap();
            match event {
                SoupBinTcpSessionEvent::LoginAccepted { next_sequence, .. } => {
                    assert_eq!(next_sequence, 1)
                }
                SoupBinTcpSessionEvent::SequencedData { sequence, payload } => {
                    assert_eq!(sequence, 1);
                    assert_eq!(payload, b"ITCH");
                }
                SoupBinTcpSessionEvent::ServerHeartbeat => {}
                SoupBinTcpSessionEvent::EndOfSession => {}
                SoupBinTcpSessionEvent::Debug { .. }
                | SoupBinTcpSessionEvent::LoginRejected { .. } => panic!("unexpected event"),
            }
        }
        assert_eq!(session.phase(), SoupBinTcpSessionPhase::Ended);
        assert_eq!(session.next_sequence(), None);
    }

    #[test]
    fn session_rejects_server_data_before_login() {
        let data = packet(SoupBinTcpPacketType::SequencedData, b"data");
        let mut storage = [0; 32];
        let mut framer = SoupBinTcpFramer::new(&mut storage, 16).unwrap();
        framer.push(&data).unwrap();
        let packet = framer.next_packet().unwrap().unwrap();
        assert_eq!(
            SoupBinTcpSession::new().on_server_packet(packet),
            Err(SoupBinTcpSessionError::UnexpectedPacket {
                phase: SoupBinTcpSessionPhase::Disconnected,
                packet_type: SoupBinTcpPacketType::SequencedData,
            })
        );
    }
}
