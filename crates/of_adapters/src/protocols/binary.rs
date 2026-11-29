//! Bounded, allocation-free primitives for binary market-data codecs.
//!
//! Key declarations and helpers are `BinaryByteOrder`, `BinaryDecodeError`, `ByteCursor`. The file
//! is grouped under `crates/of_adapters/src/protocols` beside `datagram`, `framing`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::error::Error;
use std::fmt;

/// Byte order used by a binary field or message profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryByteOrder {
    /// Most-significant byte first.
    BigEndian,
    /// Least-significant byte first.
    LittleEndian,
}

/// Failure returned when a binary frame cannot be read safely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinaryDecodeError {
    /// The frame ended before the requested bytes were available.
    UnexpectedEof {
        /// Offset at which the read was attempted.
        offset: usize,
        /// Number of bytes requested.
        needed: usize,
        /// Number of bytes still available.
        remaining: usize,
    },
    /// A requested length overflowed the cursor's addressable range.
    LengthOverflow {
        /// Offset at which the overflowing read was attempted.
        offset: usize,
        /// Requested byte count.
        length: usize,
    },
    /// A field contained a value outside the codec's accepted domain.
    InvalidValue {
        /// Offset of the invalid field.
        offset: usize,
        /// Static description of the violated field rule.
        context: &'static str,
    },
}

impl fmt::Display for BinaryDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof {
                offset,
                needed,
                remaining,
            } => write!(
                f,
                "binary frame ended at offset {offset}: needed {needed} bytes, only {remaining} remain"
            ),
            Self::LengthOverflow { offset, length } => {
                write!(f, "binary read length {length} overflowed at offset {offset}")
            }
            Self::InvalidValue { offset, context } => {
                write!(f, "invalid binary value at offset {offset}: {context}")
            }
        }
    }
}

impl Error for BinaryDecodeError {}

/// Borrowed cursor for checked, allocation-free binary decoding.
///
/// The cursor never advances when a read fails. This makes it suitable for a
/// decoder that needs to classify a truncated frame as incomplete and retry it
/// after more bytes arrive. The cursor owns no storage and does not copy the
/// returned byte slices.
#[derive(Debug, Clone, Copy)]
pub struct ByteCursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> ByteCursor<'a> {
    /// Creates a cursor over one borrowed frame.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    /// Returns the current byte offset from the start of the frame.
    pub const fn position(&self) -> usize {
        self.offset
    }

    /// Returns the number of unread bytes.
    pub const fn remaining(&self) -> usize {
        self.bytes.len() - self.offset
    }

    /// Returns the unread borrowed bytes without advancing the cursor.
    pub fn remaining_bytes(&self) -> &'a [u8] {
        &self.bytes[self.offset..]
    }

    /// Returns whether the cursor has consumed the complete frame.
    pub const fn is_empty(&self) -> bool {
        self.offset == self.bytes.len()
    }

    /// Returns the next byte without advancing the cursor.
    pub fn peek_u8(&self) -> Result<u8, BinaryDecodeError> {
        self.bytes
            .get(self.offset)
            .copied()
            .ok_or(BinaryDecodeError::UnexpectedEof {
                offset: self.offset,
                needed: 1,
                remaining: 0,
            })
    }

    /// Reads one unsigned byte.
    pub fn read_u8(&mut self) -> Result<u8, BinaryDecodeError> {
        let value = self.peek_u8()?;
        self.offset += 1;
        Ok(value)
    }

    /// Reads one signed byte.
    pub fn read_i8(&mut self) -> Result<i8, BinaryDecodeError> {
        Ok(i8::from_ne_bytes([self.read_u8()?]))
    }

    /// Reads a borrowed byte slice and advances by `length` bytes.
    pub fn read_bytes(&mut self, length: usize) -> Result<&'a [u8], BinaryDecodeError> {
        let end = self
            .offset
            .checked_add(length)
            .ok_or(BinaryDecodeError::LengthOverflow {
                offset: self.offset,
                length,
            })?;
        if end > self.bytes.len() {
            return Err(BinaryDecodeError::UnexpectedEof {
                offset: self.offset,
                needed: length,
                remaining: self.remaining(),
            });
        }
        let value = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(value)
    }

    /// Skips `length` bytes without copying them.
    pub fn skip(&mut self, length: usize) -> Result<(), BinaryDecodeError> {
        self.read_bytes(length).map(|_| ())
    }

    /// Reads a fixed-size borrowed byte array and advances the cursor.
    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], BinaryDecodeError> {
        let bytes = self.read_bytes(N)?;
        let mut value = [0_u8; N];
        value.copy_from_slice(bytes);
        Ok(value)
    }

    /// Reads a two-byte unsigned integer in the requested byte order.
    pub fn read_u16(&mut self, order: BinaryByteOrder) -> Result<u16, BinaryDecodeError> {
        let bytes = self.read_array::<2>()?;
        Ok(match order {
            BinaryByteOrder::BigEndian => u16::from_be_bytes(bytes),
            BinaryByteOrder::LittleEndian => u16::from_le_bytes(bytes),
        })
    }

    /// Reads a four-byte unsigned integer in the requested byte order.
    pub fn read_u32(&mut self, order: BinaryByteOrder) -> Result<u32, BinaryDecodeError> {
        let bytes = self.read_array::<4>()?;
        Ok(match order {
            BinaryByteOrder::BigEndian => u32::from_be_bytes(bytes),
            BinaryByteOrder::LittleEndian => u32::from_le_bytes(bytes),
        })
    }

    /// Reads an eight-byte unsigned integer in the requested byte order.
    pub fn read_u64(&mut self, order: BinaryByteOrder) -> Result<u64, BinaryDecodeError> {
        let bytes = self.read_array::<8>()?;
        Ok(match order {
            BinaryByteOrder::BigEndian => u64::from_be_bytes(bytes),
            BinaryByteOrder::LittleEndian => u64::from_le_bytes(bytes),
        })
    }

    /// Reads a two-byte signed integer in the requested byte order.
    pub fn read_i16(&mut self, order: BinaryByteOrder) -> Result<i16, BinaryDecodeError> {
        let bytes = self.read_array::<2>()?;
        Ok(match order {
            BinaryByteOrder::BigEndian => i16::from_be_bytes(bytes),
            BinaryByteOrder::LittleEndian => i16::from_le_bytes(bytes),
        })
    }

    /// Reads a four-byte signed integer in the requested byte order.
    pub fn read_i32(&mut self, order: BinaryByteOrder) -> Result<i32, BinaryDecodeError> {
        let bytes = self.read_array::<4>()?;
        Ok(match order {
            BinaryByteOrder::BigEndian => i32::from_be_bytes(bytes),
            BinaryByteOrder::LittleEndian => i32::from_le_bytes(bytes),
        })
    }

    /// Reads an eight-byte signed integer in the requested byte order.
    pub fn read_i64(&mut self, order: BinaryByteOrder) -> Result<i64, BinaryDecodeError> {
        let bytes = self.read_array::<8>()?;
        Ok(match order {
            BinaryByteOrder::BigEndian => i64::from_be_bytes(bytes),
            BinaryByteOrder::LittleEndian => i64::from_le_bytes(bytes),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_byte_orders_without_copying_variable_payloads() {
        let bytes = [0x12, 0x34, 0x78, 0x56, 0xaa, 0xbb];
        let mut cursor = ByteCursor::new(&bytes);
        assert_eq!(cursor.read_u16(BinaryByteOrder::BigEndian).unwrap(), 0x1234);
        assert_eq!(
            cursor.read_u16(BinaryByteOrder::LittleEndian).unwrap(),
            0x5678
        );
        let payload = cursor.read_bytes(2).unwrap();
        assert_eq!(payload, &[0xaa, 0xbb]);
        assert!(cursor.is_empty());
    }

    #[test]
    fn failed_reads_do_not_advance_the_cursor() {
        let mut cursor = ByteCursor::new(&[0x01]);
        assert!(matches!(
            cursor.read_u32(BinaryByteOrder::BigEndian),
            Err(BinaryDecodeError::UnexpectedEof {
                offset: 0,
                needed: 4,
                remaining: 1
            })
        ));
        assert_eq!(cursor.position(), 0);
        assert_eq!(cursor.peek_u8().unwrap(), 0x01);
    }

    #[test]
    fn zero_length_reads_are_valid_at_end_of_frame() {
        let mut cursor = ByteCursor::new(&[]);
        assert!(cursor.read_bytes(0).unwrap().is_empty());
        assert!(cursor.is_empty());
    }
}
