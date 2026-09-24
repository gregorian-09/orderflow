//! Bounded borrowed SBE variable-data fields.
//!
//! SBE encodes variable data as an unsigned length member immediately
//! followed by that many octets. The length member is commonly `uint8` or
//! `uint16`; this module keeps the choice explicit because it is part of the
//! schema, not a universal property of the message. The returned payload is
//! borrowed from the caller's frame and is never copied.

use std::error::Error;
use std::fmt;

use crate::{BinaryByteOrder, BinaryDecodeError, ByteCursor};

/// Primitive width used by an SBE variable-data length member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SbeVariableDataLength {
    /// One-octet unsigned length, with a maximum encoded value of 255.
    U8,
    /// Two-octet unsigned length decoded using the selected byte order.
    U16,
}

impl SbeVariableDataLength {
    /// Returns the encoded width of the length member.
    pub const fn encoded_len(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::U16 => 2,
        }
    }

    /// Reads one length member from a borrowed cursor.
    pub fn read(
        self,
        cursor: &mut ByteCursor<'_>,
        order: BinaryByteOrder,
    ) -> Result<usize, BinaryDecodeError> {
        match self {
            Self::U8 => cursor.read_u8().map(usize::from),
            Self::U16 => cursor.read_u16(order).map(usize::from),
        }
    }
}

/// Failure returned when an SBE variable-data field cannot be borrowed safely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SbeVariableDataError {
    /// The length prefix or payload could not be read from the frame.
    Binary(BinaryDecodeError),
    /// The wire length exceeds the caller's explicit resource budget.
    LengthLimitExceeded {
        /// Length declared by the wire prefix.
        declared: usize,
        /// Maximum payload bytes permitted by the caller.
        max_bytes: usize,
    },
}

impl fmt::Display for SbeVariableDataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => write!(formatter, "SBE variable data decode failed: {error}"),
            Self::LengthLimitExceeded {
                declared,
                max_bytes,
            } => write!(
                formatter,
                "SBE variable data length {declared} exceeds the {max_bytes}-byte limit"
            ),
        }
    }
}

impl Error for SbeVariableDataError {}

impl From<BinaryDecodeError> for SbeVariableDataError {
    fn from(value: BinaryDecodeError) -> Self {
        Self::Binary(value)
    }
}

/// One validated, borrowed SBE variable-data field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeVariableData<'a> {
    length_encoding: SbeVariableDataLength,
    bytes: &'a [u8],
}

impl<'a> SbeVariableData<'a> {
    /// Reads a length-prefixed field and borrows exactly its payload bytes.
    ///
    /// `max_bytes` is a caller-owned resource budget. When the wire length is
    /// too large, the cursor remains immediately after the length prefix and
    /// no payload is exposed. A zero limit is valid and permits only an empty
    /// variable-data field.
    pub fn decode(
        cursor: &mut ByteCursor<'a>,
        order: BinaryByteOrder,
        length_encoding: SbeVariableDataLength,
        max_bytes: usize,
    ) -> Result<Self, SbeVariableDataError> {
        let length = length_encoding.read(cursor, order)?;
        if length > max_bytes {
            return Err(SbeVariableDataError::LengthLimitExceeded {
                declared: length,
                max_bytes,
            });
        }
        let bytes = cursor.read_bytes(length)?;
        Ok(Self {
            length_encoding,
            bytes,
        })
    }

    /// Returns the schema-selected length encoding.
    pub const fn length_encoding(self) -> SbeVariableDataLength {
        self.length_encoding
    }

    /// Returns the number of payload octets declared on the wire.
    pub const fn len(self) -> usize {
        self.bytes.len()
    }

    /// Returns whether the variable-data payload is empty.
    pub const fn is_empty(self) -> bool {
        self.bytes.is_empty()
    }

    /// Returns the borrowed payload without copying it.
    pub const fn bytes(self) -> &'a [u8] {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_borrowed_u8_variable_data() {
        let bytes = [3, b'A', b'B', b'C', 99];
        let mut cursor = ByteCursor::new(&bytes);
        let data = SbeVariableData::decode(
            &mut cursor,
            BinaryByteOrder::LittleEndian,
            SbeVariableDataLength::U8,
            8,
        )
        .unwrap();
        assert_eq!(data.length_encoding(), SbeVariableDataLength::U8);
        assert_eq!(data.bytes(), b"ABC");
        assert_eq!(cursor.position(), 4);
        assert_eq!(cursor.read_u8().unwrap(), 99);
    }

    #[test]
    fn decodes_little_and_big_endian_u16_lengths() {
        let little = [3, 0, 10, 11, 12];
        let mut cursor = ByteCursor::new(&little);
        let data = SbeVariableData::decode(
            &mut cursor,
            BinaryByteOrder::LittleEndian,
            SbeVariableDataLength::U16,
            3,
        )
        .unwrap();
        assert_eq!(data.bytes(), &[10, 11, 12]);

        let big = [0, 2, 20, 21];
        let mut cursor = ByteCursor::new(&big);
        let data = SbeVariableData::decode(
            &mut cursor,
            BinaryByteOrder::BigEndian,
            SbeVariableDataLength::U16,
            2,
        )
        .unwrap();
        assert_eq!(data.bytes(), &[20, 21]);
    }

    #[test]
    fn permits_empty_data_and_zero_budget() {
        let mut cursor = ByteCursor::new(&[0, 0]);
        let data = SbeVariableData::decode(
            &mut cursor,
            BinaryByteOrder::LittleEndian,
            SbeVariableDataLength::U16,
            0,
        )
        .unwrap();
        assert!(data.is_empty());
        assert!(cursor.is_empty());
    }

    #[test]
    fn rejects_over_budget_without_consuming_payload() {
        let bytes = [4, 0, 1, 2, 3, 4];
        let mut cursor = ByteCursor::new(&bytes);
        assert!(matches!(
            SbeVariableData::decode(
                &mut cursor,
                BinaryByteOrder::LittleEndian,
                SbeVariableDataLength::U16,
                3,
            ),
            Err(SbeVariableDataError::LengthLimitExceeded {
                declared: 4,
                max_bytes: 3
            })
        ));
        assert_eq!(cursor.position(), 2);
    }

    #[test]
    fn rejects_truncated_payload_without_advancing_after_prefix() {
        let bytes = [4, 0, 1, 2];
        let mut cursor = ByteCursor::new(&bytes);
        assert!(matches!(
            SbeVariableData::decode(
                &mut cursor,
                BinaryByteOrder::LittleEndian,
                SbeVariableDataLength::U16,
                4,
            ),
            Err(SbeVariableDataError::Binary(
                BinaryDecodeError::UnexpectedEof { .. }
            ))
        ));
        assert_eq!(cursor.position(), 2);
    }
}
