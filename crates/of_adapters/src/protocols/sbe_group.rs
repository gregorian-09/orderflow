//! Cursor-based SBE repeating-group traversal.
//!
//! [`crate::SbeRepeatingGroup`] is the fast view for groups whose entries are
//! fixed-width and contiguous. SBE also permits nested groups and variable
//! data after an entry's fixed block. In that layout the next entry does not
//! begin at `block_length * index`, so this module provides an explicit cursor
//! that lets a schema decoder consume each entry's tail before advancing.

use std::error::Error;
use std::fmt;

use crate::sbe::decode_group_dimensions_with_count_width;
use crate::{
    BinaryByteOrder, BinaryDecodeError, ByteCursor, SbeDecodeError, SbeGroupCountWidth,
    SbeGroupEntry, SbeGroupLimits,
};

/// Failure returned while traversing a nested or variable-data SBE group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SbeGroupCursorError {
    /// A fixed block or group dimension could not be read safely.
    Sbe(SbeDecodeError),
    /// The caller requested another entry before consuming the current entry's
    /// nested-group and variable-data tail.
    EntryAlreadyOpen,
    /// The caller attempted to inspect or finish a tail without an open entry.
    EntryNotOpen,
    /// The caller tried to finish an entry with more tail bytes than remain.
    TailExceedsFrame {
        /// Bytes the caller attempted to consume.
        requested: usize,
        /// Bytes available after the fixed block.
        available: usize,
    },
    /// The caller requested the group cursor before every entry was finished.
    Incomplete {
        /// Number of fixed entries that still need to be traversed.
        remaining_entries: usize,
    },
}

impl fmt::Display for SbeGroupCursorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sbe(error) => write!(formatter, "SBE group traversal failed: {error}"),
            Self::EntryAlreadyOpen => {
                formatter.write_str("SBE group entry tail must be finished before the next entry")
            }
            Self::EntryNotOpen => formatter.write_str("SBE group has no open entry tail"),
            Self::TailExceedsFrame {
                requested,
                available,
            } => write!(
                formatter,
                "SBE group entry tail consumes {requested} bytes but only {available} remain"
            ),
            Self::Incomplete { remaining_entries } => write!(
                formatter,
                "SBE group still has {remaining_entries} entries to traverse"
            ),
        }
    }
}

impl Error for SbeGroupCursorError {}

impl From<SbeDecodeError> for SbeGroupCursorError {
    fn from(value: SbeDecodeError) -> Self {
        Self::Sbe(value)
    }
}

impl From<BinaryDecodeError> for SbeGroupCursorError {
    fn from(value: BinaryDecodeError) -> Self {
        Self::Sbe(SbeDecodeError::Binary(value))
    }
}

/// Allocation-free cursor for a repeating group with nested or variable tails.
///
/// The cursor owns only a copy of a borrowed [`ByteCursor`]. A caller obtains
/// the fixed portion of one entry with [`Self::next_fixed`], parses its nested
/// groups or variable fields through [`Self::entry_tail_cursor`], and commits
/// the number of tail bytes consumed with [`Self::finish_entry`]. This explicit
/// commit makes the depth-first SBE layout visible and prevents the parser
/// from treating nested bytes as the next entry.
#[derive(Debug, Clone, Copy)]
pub struct SbeRepeatingGroupCursor<'a> {
    block_length: usize,
    remaining_entries: usize,
    next_index: usize,
    cursor: ByteCursor<'a>,
    entry_open: bool,
}

impl<'a> SbeRepeatingGroupCursor<'a> {
    /// Decodes group dimensions from the beginning of `bytes`.
    ///
    /// Unlike [`crate::SbeRepeatingGroup::decode`], this method does not
    /// consume all entries up front because nested groups and variable data
    /// make each entry's total encoded size schema-dependent.
    pub fn decode(
        bytes: &'a [u8],
        order: BinaryByteOrder,
        limits: SbeGroupLimits,
    ) -> Result<Self, SbeDecodeError> {
        Self::decode_with_count_width(bytes, order, limits, SbeGroupCountWidth::U16)
    }

    /// Opens a group with a schema-selected `numInGroup` width.
    ///
    /// Dimensions contain a `uint16` block length followed by the selected
    /// count, without additional dimension fields. Nested groups and variable
    /// entry tails retain the explicit traversal contract of [`Self::decode`].
    ///
    /// # Errors
    /// Rejects truncated dimensions and count/aggregate-fixed-byte budget
    /// overflow. Fixed entries and their tails are checked during traversal;
    /// successful construction alone does not validate the complete group.
    pub fn decode_with_count_width(
        bytes: &'a [u8],
        order: BinaryByteOrder,
        limits: SbeGroupLimits,
        count_width: SbeGroupCountWidth,
    ) -> Result<Self, SbeDecodeError> {
        let mut cursor = ByteCursor::new(bytes);
        let (block_length, count, _) =
            decode_group_dimensions_with_count_width(&mut cursor, order, limits, count_width)?;
        Ok(Self {
            block_length,
            remaining_entries: count,
            next_index: 0,
            cursor,
            entry_open: false,
        })
    }

    /// Returns the fixed encoded length of each entry.
    pub const fn block_length(self) -> usize {
        self.block_length
    }

    /// Returns the number of entries not yet opened.
    pub const fn remaining_entries(self) -> usize {
        self.remaining_entries
    }

    /// Returns whether all entries have been opened and finished.
    pub const fn is_complete(self) -> bool {
        self.remaining_entries == 0 && !self.entry_open
    }

    /// Returns the unread bytes after the group's current cursor position.
    pub fn remaining_bytes(self) -> &'a [u8] {
        self.cursor.remaining_bytes()
    }

    /// Opens the next entry and returns its fixed-width field block.
    ///
    /// The returned [`SbeGroupEntry`] contains only the entry's fixed block.
    /// Call [`Self::entry_tail_cursor`] to parse nested groups or variable
    /// data, then call [`Self::finish_entry`] before opening another entry.
    pub fn next_fixed(&mut self) -> Result<Option<SbeGroupEntry<'a>>, SbeGroupCursorError> {
        if self.entry_open {
            return Err(SbeGroupCursorError::EntryAlreadyOpen);
        }
        if self.remaining_entries == 0 {
            return Ok(None);
        }
        let bytes = self.cursor.read_bytes(self.block_length)?;
        self.entry_open = true;
        Ok(Some(SbeGroupEntry::new(self.next_index, bytes)))
    }

    /// Returns a fresh cursor over the current entry's nested/variable tail.
    pub fn entry_tail_cursor(&self) -> Result<ByteCursor<'a>, SbeGroupCursorError> {
        if !self.entry_open {
            return Err(SbeGroupCursorError::EntryNotOpen);
        }
        Ok(ByteCursor::new(self.cursor.remaining_bytes()))
    }

    /// Commits the number of tail bytes consumed for the current entry.
    pub fn finish_entry(&mut self, tail_bytes: usize) -> Result<(), SbeGroupCursorError> {
        if !self.entry_open {
            return Err(SbeGroupCursorError::EntryNotOpen);
        }
        let available = self.cursor.remaining();
        if tail_bytes > available {
            return Err(SbeGroupCursorError::TailExceedsFrame {
                requested: tail_bytes,
                available,
            });
        }
        self.cursor.skip(tail_bytes)?;
        self.remaining_entries -= 1;
        self.next_index += 1;
        self.entry_open = false;
        Ok(())
    }

    /// Returns the cursor after the complete group has been traversed.
    pub fn into_cursor(self) -> Result<ByteCursor<'a>, SbeGroupCursorError> {
        if self.entry_open {
            return Err(SbeGroupCursorError::EntryAlreadyOpen);
        }
        if self.remaining_entries != 0 {
            return Err(SbeGroupCursorError::Incomplete {
                remaining_entries: self.remaining_entries,
            });
        }
        Ok(self.cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SbeVariableData, SbeVariableDataLength};

    fn limits() -> SbeGroupLimits {
        SbeGroupLimits::new(4, 16).expect("valid group limits")
    }

    #[test]
    fn traverses_nested_entry_tails_without_flattening_or_copying() {
        let bytes = [
            1, 0, 2, 0, // outer group: one fixed byte, two entries
            7, 1, b'A', // entry 0 fixed block, then a uint8 variable field
            8, 0, 0,  // entry 1 fixed block, then an empty uint16 variable field
            99, // trailing bytes after the complete group
        ];
        let mut group =
            SbeRepeatingGroupCursor::decode(&bytes, BinaryByteOrder::LittleEndian, limits())
                .unwrap();

        let first = group.next_fixed().unwrap().unwrap();
        assert_eq!(first.index(), 0);
        assert_eq!(first.bytes(), &[7]);
        let mut first_tail = group.entry_tail_cursor().unwrap();
        let first_data = SbeVariableData::decode(
            &mut first_tail,
            BinaryByteOrder::LittleEndian,
            SbeVariableDataLength::U8,
            1,
        )
        .unwrap();
        assert_eq!(first_data.bytes(), b"A");
        group.finish_entry(first_tail.position()).unwrap();

        let second = group.next_fixed().unwrap().unwrap();
        assert_eq!(second.index(), 1);
        assert_eq!(second.bytes(), &[8]);
        let mut second_tail = group.entry_tail_cursor().unwrap();
        let second_data = SbeVariableData::decode(
            &mut second_tail,
            BinaryByteOrder::LittleEndian,
            SbeVariableDataLength::U16,
            0,
        )
        .unwrap();
        assert!(second_data.is_empty());
        group.finish_entry(second_tail.position()).unwrap();

        let trailing = group.into_cursor().unwrap();
        assert_eq!(trailing.remaining_bytes(), &[99]);
    }

    #[test]
    fn requires_explicit_entry_tail_completion() {
        let bytes = [1, 0, 1, 0, 7, 0];
        let mut group =
            SbeRepeatingGroupCursor::decode(&bytes, BinaryByteOrder::LittleEndian, limits())
                .unwrap();
        group.next_fixed().unwrap();
        assert!(matches!(
            group.next_fixed(),
            Err(SbeGroupCursorError::EntryAlreadyOpen)
        ));
        assert!(matches!(
            group.into_cursor(),
            Err(SbeGroupCursorError::EntryAlreadyOpen)
        ));
        assert!(matches!(
            group.finish_entry(2),
            Err(SbeGroupCursorError::TailExceedsFrame {
                requested: 2,
                available: 1
            })
        ));
        group.finish_entry(1).unwrap();
        assert!(group.is_complete());
    }

    #[test]
    fn rejects_incomplete_and_truncated_groups_before_exposing_state() {
        let bytes = [1, 0, 2, 0, 7];
        let mut group =
            SbeRepeatingGroupCursor::decode(&bytes, BinaryByteOrder::LittleEndian, limits())
                .unwrap();
        group.next_fixed().unwrap();
        group.finish_entry(0).unwrap();
        assert!(matches!(
            group.into_cursor(),
            Err(SbeGroupCursorError::Incomplete {
                remaining_entries: 1
            })
        ));
        assert!(matches!(
            group.next_fixed(),
            Err(SbeGroupCursorError::Sbe(SbeDecodeError::Binary(
                BinaryDecodeError::UnexpectedEof { .. }
            )))
        ));
    }
}
