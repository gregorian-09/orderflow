//! Borrowed Nasdaq GLIMPSE 5.0 snapshot decoding.
//!
//! GLIMPSE reuses the Nasdaq TotalView-ITCH message layouts and adds a
//! terminal `G` snapshot message containing the TotalView-ITCH sequence
//! represented by the snapshot. This module decodes that payload boundary only;
//! SoupBinTCP transport, credentials, snapshot collection, and recovery policy
//! remain explicit composition points.

use std::error::Error;
use std::fmt;

use crate::itch::{decode_itch5, ItchDecodeError, ItchMessage};

/// Official specification family implemented by [`NasdaqGlimpse5Codec`].
pub const NASDAQ_GLIMPSE_5_SPECIFICATION: &str = "Nasdaq GLIMPSE 5.0";

const SNAPSHOT_END_LENGTH: usize = 21;

/// Failure while decoding one complete Nasdaq GLIMPSE 5.0 payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchGlimpseDecodeError {
    /// The payload was a regular TotalView-ITCH message but failed ITCH validation.
    Itch(ItchDecodeError),
    /// The terminal snapshot message was not exactly one type byte plus 20 digits.
    InvalidSnapshotEndLength {
        /// Required `G` message length.
        expected: usize,
        /// Supplied payload length.
        actual: usize,
    },
    /// A terminal snapshot sequence field contained a non-ASCII digit.
    InvalidSnapshotSequenceByte {
        /// Zero-based payload offset of the invalid byte.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
    /// The 20-digit snapshot sequence cannot be represented by `u64`.
    SnapshotSequenceOverflow,
}

impl fmt::Display for ItchGlimpseDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Itch(error) => write!(f, "GLIMPSE ITCH payload failed: {error}"),
            Self::InvalidSnapshotEndLength { expected, actual } => write!(
                f,
                "GLIMPSE snapshot-end message requires {expected} bytes, received {actual}"
            ),
            Self::InvalidSnapshotSequenceByte { offset, value } => write!(
                f,
                "GLIMPSE snapshot sequence byte at offset {offset} is not a digit: 0x{value:02x}"
            ),
            Self::SnapshotSequenceOverflow => f.write_str("GLIMPSE snapshot sequence exceeds u64"),
        }
    }
}

impl Error for ItchGlimpseDecodeError {}

impl From<ItchDecodeError> for ItchGlimpseDecodeError {
    fn from(error: ItchDecodeError) -> Self {
        Self::Itch(error)
    }
}

/// One decoded GLIMPSE payload message.
///
/// The `Itch` variant borrows the caller's SoupBinTCP packet storage exactly as
/// [`decode_itch5`] does. `SnapshotEnd` is the
/// provider's authoritative boundary for the sequence represented by the
/// preceding snapshot messages. Neither variant owns transport state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchGlimpseMessage<'a> {
    /// A regular borrowed TotalView-ITCH message from the snapshot stream.
    Itch(ItchMessage<'a>),
    /// The `G` message terminating a snapshot and reporting its ITCH sequence.
    SnapshotEnd {
        /// TotalView-ITCH sequence represented when the snapshot was taken.
        sequence: u64,
    },
}

impl<'a> ItchGlimpseMessage<'a> {
    /// Returns whether this message is the terminal `G` snapshot marker.
    pub const fn is_snapshot_end(self) -> bool {
        matches!(self, Self::SnapshotEnd { .. })
    }

    /// Returns the sequence represented by a terminal snapshot marker.
    ///
    /// Regular ITCH messages do not carry a GLIMPSE boundary, so this returns
    /// `None` for [`Self::Itch`].
    pub const fn snapshot_sequence(self) -> Option<u64> {
        match self {
            Self::Itch(_) => None,
            Self::SnapshotEnd { sequence } => Some(sequence),
        }
    }

    /// Returns the borrowed ITCH message when this is not the terminal marker.
    pub const fn as_itch(self) -> Option<ItchMessage<'a>> {
        match self {
            Self::Itch(message) => Some(message),
            Self::SnapshotEnd { .. } => None,
        }
    }
}

/// Zero-sized decoder for the pinned Nasdaq GLIMPSE 5.0 payload contract.
#[derive(Debug, Clone, Copy, Default)]
pub struct NasdaqGlimpse5Codec;

impl NasdaqGlimpse5Codec {
    /// Creates the stateless GLIMPSE payload decoder.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes one complete GLIMPSE payload without allocating or copying ITCH fields.
    pub fn decode<'a>(
        &self,
        frame: &'a [u8],
    ) -> Result<ItchGlimpseMessage<'a>, ItchGlimpseDecodeError> {
        decode_glimpse5(frame)
    }
}

/// Decodes one complete Nasdaq GLIMPSE 5.0 payload.
///
/// Every message except `G` is delegated to the pinned TotalView-ITCH codec.
/// A `G` payload is exactly 21 bytes: the type byte followed by a 20-byte
/// ASCII decimal sequence. The returned sequence is the last TotalView-ITCH
/// sequence represented by the snapshot, not the next sequence to apply.
pub fn decode_glimpse5<'a>(
    frame: &'a [u8],
) -> Result<ItchGlimpseMessage<'a>, ItchGlimpseDecodeError> {
    if frame.first().copied() != Some(b'G') {
        return Ok(ItchGlimpseMessage::Itch(decode_itch5(frame)?));
    }
    if frame.len() != SNAPSHOT_END_LENGTH {
        return Err(ItchGlimpseDecodeError::InvalidSnapshotEndLength {
            expected: SNAPSHOT_END_LENGTH,
            actual: frame.len(),
        });
    }
    let mut sequence = 0_u64;
    for (offset, &value) in frame[1..].iter().enumerate() {
        if !value.is_ascii_digit() {
            return Err(ItchGlimpseDecodeError::InvalidSnapshotSequenceByte {
                offset: offset + 1,
                value,
            });
        }
        let digit = u64::from(value - b'0');
        sequence = sequence
            .checked_mul(10)
            .and_then(|value| value.checked_add(digit))
            .ok_or(ItchGlimpseDecodeError::SnapshotSequenceOverflow)?;
    }
    Ok(ItchGlimpseMessage::SnapshotEnd { sequence })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itch::ItchMessageType;

    fn add_payload() -> Vec<u8> {
        let mut payload = vec![b'A', 0, 7, 0, 8, 0, 0, 0, 1, 2, 3];
        payload.extend_from_slice(&42_u64.to_be_bytes());
        payload.push(b'B');
        payload.extend_from_slice(&100_u32.to_be_bytes());
        payload.extend_from_slice(b"AAPL    ");
        payload.extend_from_slice(&1_234_500_u32.to_be_bytes());
        payload
    }

    #[test]
    fn decodes_regular_itch_messages_without_copying_them() {
        let payload = add_payload();
        let decoded = decode_glimpse5(&payload).unwrap();
        let ItchGlimpseMessage::Itch(message) = decoded else {
            panic!("expected regular ITCH message");
        };
        assert_eq!(message.message_type(), ItchMessageType::AddOrder);
        assert_eq!(message.header().timestamp_ns, 66_051);
    }

    #[test]
    fn decodes_snapshot_end_sequence_and_exposes_boundary_helpers() {
        let decoded = decode_glimpse5(b"G00000000000000000123").unwrap();
        assert!(decoded.is_snapshot_end());
        assert_eq!(decoded.snapshot_sequence(), Some(123));
        assert!(decoded.as_itch().is_none());
        assert_eq!(
            NasdaqGlimpse5Codec::new().decode(b"G00000000000000000123"),
            Ok(decoded)
        );
    }

    #[test]
    fn rejects_malformed_snapshot_end_messages() {
        assert!(matches!(
            decode_glimpse5(b"G123"),
            Err(ItchGlimpseDecodeError::InvalidSnapshotEndLength { .. })
        ));
        assert!(matches!(
            decode_glimpse5(b"G00000000000000000A23"),
            Err(ItchGlimpseDecodeError::InvalidSnapshotSequenceByte {
                offset: 18,
                value: b'A'
            })
        ));
        assert!(matches!(
            decode_glimpse5(b"G99999999999999999999"),
            Err(ItchGlimpseDecodeError::SnapshotSequenceOverflow)
        ));
    }
}
