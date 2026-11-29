//! Bounded, borrowed primitives for FIX Simple Binary Encoding profiles.
//!
//! This module deliberately stops at the SBE wire boundary. It decodes the standard message header,
//! optional two-byte message-size prefix used by several transports, and repeating-group
//! dimensions. It does not assign venue meaning to template identifiers, sequence fields, or
//! timestamps.

use std::error::Error;
use std::fmt;

use crate::{BinaryByteOrder, BinaryDecodeError, ByteCursor};

/// The standard SBE message-header size in bytes.
pub const SBE_MESSAGE_HEADER_LEN: usize = 8;

/// The standard SBE repeating-group dimension-header size in bytes.
pub const SBE_GROUP_DIMENSION_HEADER_LEN: usize = 4;

/// Schema-selected width of a repeating group's `numInGroup` field.
///
/// The supported dimension composite consists of a `uint16` block length
/// followed immediately by this unsigned count. Select the width from the
/// exact schema's `dimensionType`; it cannot be inferred from packet bytes.
/// Composites containing additional dimension fields require another decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SbeGroupCountWidth {
    /// One-byte unsigned entry count.
    U8,
    /// Two-byte unsigned entry count in the selected byte order.
    U16,
}

/// Failure returned when an SBE frame or schema-shaped value is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SbeDecodeError {
    /// A bounded binary read failed.
    Binary(BinaryDecodeError),
    /// A length-prefixed message is shorter than its own size prefix or header.
    DeclaredLengthTooSmall {
        /// Length declared by the transport prefix.
        declared: usize,
        /// Minimum number of bytes required for an SBE message.
        minimum: usize,
    },
    /// The transport prefix declares more bytes than the supplied frame.
    DeclaredLengthExceedsFrame {
        /// Length declared by the transport prefix.
        declared: usize,
        /// Bytes available after the prefix.
        available: usize,
    },
    /// A message header does not match the expected schema or template.
    HeaderMismatch {
        /// Expected schema identifier.
        expected_schema_id: u16,
        /// Received schema identifier.
        actual_schema_id: u16,
        /// Expected template identifier.
        expected_template_id: u16,
        /// Received template identifier.
        actual_template_id: u16,
    },
    /// The header-declared block is smaller than the profile's known minimum.
    BlockLengthBelowMinimum {
        /// Header-declared fixed block length.
        declared: usize,
        /// Minimum fixed block length required by the profile.
        minimum: usize,
    },
    /// The message body is shorter than the header-declared fixed block.
    BlockLengthExceedsBody {
        /// Header-declared fixed block length.
        declared: usize,
        /// Bytes available in the message body.
        available: usize,
    },
    /// A repeating group exceeds its configured resource budget.
    GroupLimitExceeded {
        /// Number of entries declared by the group.
        count: usize,
        /// Bytes in each entry.
        block_length: usize,
        /// Maximum permitted entries.
        max_entries: usize,
        /// Maximum permitted aggregate entry bytes.
        max_total_bytes: usize,
    },
    /// Multiplying group count by entry size overflowed `usize`.
    GroupLengthOverflow {
        /// Number of entries declared by the group.
        count: usize,
        /// Bytes in each entry.
        block_length: usize,
    },
    /// A group limit was configured with a zero budget.
    ZeroGroupLimit {
        /// Name of the invalid limit.
        field: &'static str,
    },
}

impl fmt::Display for SbeDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => write!(f, "SBE binary decode failed: {error}"),
            Self::DeclaredLengthTooSmall { declared, minimum } => write!(
                f,
                "SBE declared message length {declared} is smaller than the {minimum}-byte minimum"
            ),
            Self::DeclaredLengthExceedsFrame {
                declared,
                available,
            } => write!(
                f,
                "SBE declared message length {declared} exceeds {available} bytes available"
            ),
            Self::HeaderMismatch {
                expected_schema_id,
                actual_schema_id,
                expected_template_id,
                actual_template_id,
            } => write!(
                f,
                "SBE header mismatch: schema expected {expected_schema_id}, got {actual_schema_id}; template expected {expected_template_id}, got {actual_template_id}"
            ),
            Self::BlockLengthBelowMinimum { declared, minimum } => write!(
                f,
                "SBE block length {declared} is smaller than the profile minimum {minimum}"
            ),
            Self::BlockLengthExceedsBody {
                declared,
                available,
            } => write!(
                f,
                "SBE block length {declared} exceeds {available} message-body bytes"
            ),
            Self::GroupLimitExceeded {
                count,
                block_length,
                max_entries,
                max_total_bytes,
            } => write!(
                f,
                "SBE repeating group exceeds limits: count={count}, block_length={block_length}, max_entries={max_entries}, max_total_bytes={max_total_bytes}"
            ),
            Self::GroupLengthOverflow {
                count,
                block_length,
            } => write!(
                f,
                "SBE repeating group length overflowed usize: count={count}, block_length={block_length}"
            ),
            Self::ZeroGroupLimit { field } => {
                write!(f, "SBE repeating-group limit {field} must be greater than zero")
            }
        }
    }
}

impl Error for SbeDecodeError {}

impl From<BinaryDecodeError> for SbeDecodeError {
    fn from(value: BinaryDecodeError) -> Self {
        Self::Binary(value)
    }
}

/// The standard eight-byte SBE message header.
///
/// SBE encodes the header as four unsigned 16-bit values: fixed block length,
/// template identifier, schema identifier, and schema version. The byte order
/// is a property of the schema and must be supplied by the profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeMessageHeader {
    block_length: u16,
    template_id: u16,
    schema_id: u16,
    version: u16,
}

impl SbeMessageHeader {
    /// The encoded header length in bytes.
    pub const ENCODED_LEN: usize = SBE_MESSAGE_HEADER_LEN;

    /// Creates a message header from decoded schema metadata.
    pub const fn new(block_length: u16, template_id: u16, schema_id: u16, version: u16) -> Self {
        Self {
            block_length,
            template_id,
            schema_id,
            version,
        }
    }

    /// Decodes one header from the beginning of `bytes` without copying it.
    pub fn decode(bytes: &[u8], order: BinaryByteOrder) -> Result<Self, SbeDecodeError> {
        let mut cursor = ByteCursor::new(bytes);
        Self::decode_from(&mut cursor, order)
    }

    /// Decodes one header from a caller-owned binary cursor.
    pub fn decode_from(
        cursor: &mut ByteCursor<'_>,
        order: BinaryByteOrder,
    ) -> Result<Self, SbeDecodeError> {
        Ok(Self {
            block_length: cursor.read_u16(order)?,
            template_id: cursor.read_u16(order)?,
            schema_id: cursor.read_u16(order)?,
            version: cursor.read_u16(order)?,
        })
    }

    /// Returns the fixed root block length declared by the schema header.
    pub const fn block_length(self) -> u16 {
        self.block_length
    }

    /// Returns the schema template identifier.
    pub const fn template_id(self) -> u16 {
        self.template_id
    }

    /// Returns the schema identifier.
    pub const fn schema_id(self) -> u16 {
        self.schema_id
    }

    /// Returns the schema version carried by the message.
    pub const fn version(self) -> u16 {
        self.version
    }

    /// Validates schema/template identity and the minimum known block length.
    pub fn validate(
        self,
        expected_schema_id: u16,
        expected_template_id: u16,
        minimum_block_length: u16,
    ) -> Result<(), SbeDecodeError> {
        if self.schema_id != expected_schema_id || self.template_id != expected_template_id {
            return Err(SbeDecodeError::HeaderMismatch {
                expected_schema_id,
                actual_schema_id: self.schema_id,
                expected_template_id,
                actual_template_id: self.template_id,
            });
        }
        if self.block_length < minimum_block_length {
            return Err(SbeDecodeError::BlockLengthBelowMinimum {
                declared: usize::from(self.block_length),
                minimum: usize::from(minimum_block_length),
            });
        }
        Ok(())
    }
}

/// One complete borrowed SBE message frame.
///
/// The transport or caller supplies exactly one message frame. `body` includes
/// the fixed root block, repeating-group dimensions, and variable data that
/// follow the header. The view owns no bytes and performs no allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeMessage<'a> {
    header: SbeMessageHeader,
    body: &'a [u8],
}

impl<'a> SbeMessage<'a> {
    /// Decodes a complete, unprefixed SBE frame.
    pub fn decode(bytes: &'a [u8], order: BinaryByteOrder) -> Result<Self, SbeDecodeError> {
        let mut cursor = ByteCursor::new(bytes);
        let header = SbeMessageHeader::decode_from(&mut cursor, order)?;
        let body = cursor.read_bytes(cursor.remaining())?;
        Ok(Self { header, body })
    }

    /// Decodes a two-byte length-prefixed SBE frame and returns trailing bytes.
    ///
    /// The prefix describes the bytes after the prefix, including the SBE
    /// header. This is useful for transports that aggregate several SBE
    /// messages into one packet. The prefix byte order is explicit because it
    /// is a transport/profile decision rather than an SBE universal rule.
    pub fn decode_sized(
        bytes: &'a [u8],
        prefix_order: BinaryByteOrder,
        message_order: BinaryByteOrder,
    ) -> Result<(Self, &'a [u8]), SbeDecodeError> {
        let mut cursor = ByteCursor::new(bytes);
        let declared = usize::from(cursor.read_u16(prefix_order)?);
        if declared < SBE_MESSAGE_HEADER_LEN {
            return Err(SbeDecodeError::DeclaredLengthTooSmall {
                declared,
                minimum: SBE_MESSAGE_HEADER_LEN,
            });
        }
        let payload = cursor.read_bytes(declared).map_err(|error| match error {
            BinaryDecodeError::UnexpectedEof { remaining, .. } => {
                SbeDecodeError::DeclaredLengthExceedsFrame {
                    declared,
                    available: remaining,
                }
            }
            other => SbeDecodeError::Binary(other),
        })?;
        let message = Self::decode(payload, message_order)?;
        let trailing = cursor.read_bytes(cursor.remaining())?;
        Ok((message, trailing))
    }

    /// Returns the decoded standard header.
    pub const fn header(self) -> SbeMessageHeader {
        self.header
    }

    /// Returns the complete borrowed message body after the header.
    pub const fn body(self) -> &'a [u8] {
        self.body
    }

    /// Returns the fixed root block after validating its declared size.
    pub fn fixed_body(self) -> Result<&'a [u8], SbeDecodeError> {
        let block_length = usize::from(self.header.block_length());
        if block_length > self.body.len() {
            return Err(SbeDecodeError::BlockLengthExceedsBody {
                declared: block_length,
                available: self.body.len(),
            });
        }
        Ok(&self.body[..block_length])
    }

    /// Returns bytes following the declared fixed root block.
    pub fn extension_body(self) -> Result<&'a [u8], SbeDecodeError> {
        let block_length = usize::from(self.header.block_length());
        self.fixed_body()?;
        Ok(&self.body[block_length..])
    }
}

/// Resource limits for one SBE repeating group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeGroupLimits {
    max_entries: usize,
    max_total_bytes: usize,
}

impl SbeGroupLimits {
    /// Creates non-zero entry and aggregate-byte budgets.
    pub const fn new(max_entries: usize, max_total_bytes: usize) -> Result<Self, SbeDecodeError> {
        if max_entries == 0 {
            return Err(SbeDecodeError::ZeroGroupLimit {
                field: "max_entries",
            });
        }
        if max_total_bytes == 0 {
            return Err(SbeDecodeError::ZeroGroupLimit {
                field: "max_total_bytes",
            });
        }
        Ok(Self {
            max_entries,
            max_total_bytes,
        })
    }

    /// Returns the maximum number of entries.
    pub const fn max_entries(self) -> usize {
        self.max_entries
    }

    /// Returns the maximum aggregate entry bytes.
    pub const fn max_total_bytes(self) -> usize {
        self.max_total_bytes
    }
}

/// Reads and validates SBE group dimensions for fixed or cursor-based views.
pub(crate) fn decode_group_dimensions(
    cursor: &mut ByteCursor<'_>,
    order: BinaryByteOrder,
    limits: SbeGroupLimits,
) -> Result<(usize, usize, usize), SbeDecodeError> {
    decode_group_dimensions_with_count_width(cursor, order, limits, SbeGroupCountWidth::U16)
}

pub(crate) fn decode_group_dimensions_with_count_width(
    cursor: &mut ByteCursor<'_>,
    order: BinaryByteOrder,
    limits: SbeGroupLimits,
    count_width: SbeGroupCountWidth,
) -> Result<(usize, usize, usize), SbeDecodeError> {
    let block_length = usize::from(cursor.read_u16(order)?);
    let count = match count_width {
        SbeGroupCountWidth::U8 => usize::from(cursor.read_u8()?),
        SbeGroupCountWidth::U16 => usize::from(cursor.read_u16(order)?),
    };
    if count > limits.max_entries {
        return Err(SbeDecodeError::GroupLimitExceeded {
            count,
            block_length,
            max_entries: limits.max_entries,
            max_total_bytes: limits.max_total_bytes,
        });
    }
    let total_bytes =
        count
            .checked_mul(block_length)
            .ok_or(SbeDecodeError::GroupLengthOverflow {
                count,
                block_length,
            })?;
    if total_bytes > limits.max_total_bytes {
        return Err(SbeDecodeError::GroupLimitExceeded {
            count,
            block_length,
            max_entries: limits.max_entries,
            max_total_bytes: limits.max_total_bytes,
        });
    }
    Ok((block_length, count, total_bytes))
}

/// A validated, borrowed SBE repeating group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeRepeatingGroup<'a> {
    block_length: usize,
    count: usize,
    entries: &'a [u8],
}

impl<'a> SbeRepeatingGroup<'a> {
    /// Decodes group dimensions and borrows all validated entry bytes.
    pub fn decode(
        cursor: &mut ByteCursor<'a>,
        order: BinaryByteOrder,
        limits: SbeGroupLimits,
    ) -> Result<Self, SbeDecodeError> {
        let (block_length, count, total_bytes) = decode_group_dimensions(cursor, order, limits)?;
        let entries = cursor.read_bytes(total_bytes)?;
        Ok(Self {
            block_length,
            count,
            entries,
        })
    }

    /// Decodes a fixed-entry group using the schema's explicit count width.
    ///
    /// Entry bytes remain borrowed. A successful read advances `cursor` past
    /// the dimensions and entries, leaving subsequent groups untouched.
    /// Unlike the legacy [`Self::decode`], an error leaves `cursor` unchanged.
    ///
    /// # Errors
    /// Rejects truncated dimensions/entries and count or aggregate-byte budget
    /// overflow. This supports only a `uint16` block length followed by the
    /// selected count, with no additional dimension fields or entry tails.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{BinaryByteOrder, ByteCursor, SbeGroupCountWidth,
    ///     SbeGroupLimits, SbeRepeatingGroup};
    /// let mut cursor = ByteCursor::new(&[2, 0, 1, 7, 8, 99]);
    /// let group = SbeRepeatingGroup::decode_with_count_width(
    ///     &mut cursor, BinaryByteOrder::LittleEndian,
    ///     SbeGroupLimits::new(4, 16)?, SbeGroupCountWidth::U8)?;
    /// assert_eq!(group.entries().next().unwrap().bytes(), &[7, 8]);
    /// assert_eq!(cursor.remaining_bytes(), &[99]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn decode_with_count_width(
        cursor: &mut ByteCursor<'a>,
        order: BinaryByteOrder,
        limits: SbeGroupLimits,
        count_width: SbeGroupCountWidth,
    ) -> Result<Self, SbeDecodeError> {
        let mut candidate = *cursor;
        let (block_length, count, total_bytes) =
            decode_group_dimensions_with_count_width(&mut candidate, order, limits, count_width)?;
        let entries = candidate.read_bytes(total_bytes)?;
        *cursor = candidate;
        Ok(Self {
            block_length,
            count,
            entries,
        })
    }

    /// Returns the fixed encoded size of each group entry.
    pub const fn block_length(self) -> usize {
        self.block_length
    }

    /// Returns the number of group entries.
    pub const fn len(self) -> usize {
        self.count
    }

    /// Returns whether the group contains no entries.
    pub const fn is_empty(self) -> bool {
        self.count == 0
    }

    /// Iterates over borrowed fixed-size entry payloads.
    pub fn entries(self) -> SbeRepeatingGroupIter<'a> {
        SbeRepeatingGroupIter {
            block_length: self.block_length,
            remaining: self.count,
            next_index: 0,
            bytes: self.entries,
        }
    }
}

/// One borrowed entry returned by [`SbeRepeatingGroup::entries`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeGroupEntry<'a> {
    index: usize,
    bytes: &'a [u8],
}

impl<'a> SbeGroupEntry<'a> {
    pub(crate) const fn new(index: usize, bytes: &'a [u8]) -> Self {
        Self { index, bytes }
    }

    /// Returns the zero-based entry index.
    pub const fn index(self) -> usize {
        self.index
    }

    /// Returns the borrowed fixed-size entry payload.
    pub const fn bytes(self) -> &'a [u8] {
        self.bytes
    }

    /// Creates a cursor over this entry for nested groups or variable data.
    ///
    /// SBE encodes nested groups and variable fields depth-first within an
    /// entry. The cursor borrows the entry and performs no allocation, so a
    /// schema decoder can recursively call [`SbeRepeatingGroup::decode`] or
    /// [`crate::SbeVariableData::decode`] with the entry's own bounds.
    pub const fn cursor(self) -> ByteCursor<'a> {
        ByteCursor::new(self.bytes)
    }
}

/// Allocation-free iterator over validated SBE repeating-group entries.
#[derive(Debug, Clone, Copy)]
pub struct SbeRepeatingGroupIter<'a> {
    block_length: usize,
    remaining: usize,
    next_index: usize,
    bytes: &'a [u8],
}

impl<'a> Iterator for SbeRepeatingGroupIter<'a> {
    type Item = SbeGroupEntry<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let split_at = self.block_length;
        let (entry, remaining) = self.bytes.split_at(split_at);
        let index = self.next_index;
        self.remaining -= 1;
        self.next_index += 1;
        self.bytes = remaining;
        Some(SbeGroupEntry {
            index,
            bytes: entry,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for SbeRepeatingGroupIter<'_> {}

#[cfg(test)]
mod tests {
    use super::*;

    fn group_limits() -> SbeGroupLimits {
        SbeGroupLimits::new(4, 16).expect("valid limits")
    }

    #[test]
    fn decodes_header_and_borrows_body() {
        let frame = [4, 0, 7, 0, 9, 0, 2, 0, 10, 11, 12, 13, 99];
        let message = SbeMessage::decode(&frame, BinaryByteOrder::LittleEndian).unwrap();
        assert_eq!(message.header().block_length(), 4);
        assert_eq!(message.header().template_id(), 7);
        assert_eq!(message.header().schema_id(), 9);
        assert_eq!(message.header().version(), 2);
        assert_eq!(message.fixed_body().unwrap(), &[10, 11, 12, 13]);
        assert_eq!(message.extension_body().unwrap(), &[99]);
        assert_eq!(message.body().as_ptr(), frame[8..].as_ptr());
    }

    #[test]
    fn sized_messages_return_trailing_frames() {
        let bytes = [14, 0, 4, 0, 7, 0, 9, 0, 2, 0, 10, 11, 12, 13, 99, 42];
        let (message, trailing) = SbeMessage::decode_sized(
            &bytes,
            BinaryByteOrder::LittleEndian,
            BinaryByteOrder::LittleEndian,
        )
        .unwrap();
        assert_eq!(message.header().template_id(), 7);
        assert_eq!(message.extension_body().unwrap(), &[99, 42]);
        assert!(trailing.is_empty());
    }

    #[test]
    fn rejects_sized_frame_that_is_truncated() {
        let bytes = [10, 0, 4, 0, 7, 0, 9, 0, 2, 0, 10];
        assert!(matches!(
            SbeMessage::decode_sized(
                &bytes,
                BinaryByteOrder::LittleEndian,
                BinaryByteOrder::LittleEndian,
            ),
            Err(SbeDecodeError::DeclaredLengthExceedsFrame {
                declared: 10,
                available: 9
            })
        ));
    }

    #[test]
    fn validates_header_identity_and_minimum_block_length() {
        let header = SbeMessageHeader::new(4, 7, 9, 2);
        header.validate(9, 7, 4).unwrap();
        assert!(matches!(
            header.validate(9, 8, 4),
            Err(SbeDecodeError::HeaderMismatch { .. })
        ));
        assert!(matches!(
            header.validate(9, 7, 5),
            Err(SbeDecodeError::BlockLengthBelowMinimum {
                declared: 4,
                minimum: 5
            })
        ));
    }

    #[test]
    fn decodes_bounded_repeating_group_without_copying_entries() {
        let bytes = [2, 0, 2, 0, 1, 2, 3, 4];
        let mut cursor = ByteCursor::new(&bytes);
        let group =
            SbeRepeatingGroup::decode(&mut cursor, BinaryByteOrder::LittleEndian, group_limits())
                .unwrap();
        let entries: Vec<_> = group.entries().collect();
        assert_eq!(group.block_length(), 2);
        assert_eq!(entries[0].index(), 0);
        assert_eq!(entries[0].bytes(), &[1, 2]);
        assert_eq!(entries[1].index(), 1);
        assert_eq!(entries[1].bytes(), &[3, 4]);
        assert!(cursor.is_empty());
    }

    #[test]
    fn rejects_group_budget_and_truncation_before_state_is_advanced() {
        let bytes = [8, 0, 3, 0, 1, 2, 3];
        let mut cursor = ByteCursor::new(&bytes);
        assert!(matches!(
            SbeRepeatingGroup::decode(&mut cursor, BinaryByteOrder::LittleEndian, group_limits(),),
            Err(SbeDecodeError::GroupLimitExceeded { .. })
        ));
        assert_eq!(cursor.position(), SBE_GROUP_DIMENSION_HEADER_LEN);

        let bytes = [2, 0, 2, 0, 1, 2, 3];
        let mut cursor = ByteCursor::new(&bytes);
        assert!(matches!(
            SbeRepeatingGroup::decode(&mut cursor, BinaryByteOrder::LittleEndian, group_limits(),),
            Err(SbeDecodeError::Binary(
                BinaryDecodeError::UnexpectedEof { .. }
            ))
        ));
        assert_eq!(cursor.position(), SBE_GROUP_DIMENSION_HEADER_LEN);
    }
}
