//! Borrowed CME channel-310 Market Recovery Snapshot decoding.
//!
//! Key declarations and helpers are `CME_MDP_SNAPSHOT_FULL_REFRESH_TEMPLATE_ID`,
//! `ROOT_BLOCK_LENGTH`, `ENTRY_BLOCK_LENGTH`, `GROUP_COUNT_WIDTH`, `MD_ENTRY_BID`, plus related
//! private support code. The file is grouped under `crates/of_adapters/src/venues/cme` beside
//! `cme_buffered`, `cme_channel`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use crate::{
    BinaryDecodeError, ByteCursor, CmeMdpMbpLevel, CmeMdpMbpRecoverySnapshot, CmeMdpMbpSide,
    SbeDecodeError, SbeGroupCountWidth, SbeGroupLimits, SbeMessage, SbeRepeatingGroup,
    SbeRepeatingGroupIter, CME_MDP_BYTE_ORDER, CME_MDP_CHANNEL_310_SCHEMA_VERSION,
    CME_MDP_CORE_SCHEMA_ID,
};
use std::{error::Error, fmt};

/// CME MDP `SnapshotFullRefresh` template used by the MBP Market Recovery feed.
pub const CME_MDP_SNAPSHOT_FULL_REFRESH_TEMPLATE_ID: u16 = 52;

const ROOT_BLOCK_LENGTH: u16 = 59;
const ENTRY_BLOCK_LENGTH: usize = 22;
const GROUP_COUNT_WIDTH: SbeGroupCountWidth = SbeGroupCountWidth::U8;
const MD_ENTRY_BID: u8 = b'0';
const MD_ENTRY_OFFER: u8 = b'1';
const NULL_I32: i32 = i32::MAX;
const NULL_I64: i64 = i64::MAX;
const NULL_I8: i8 = i8::MAX;

/// Failure while decoding a CME channel-310 recovery snapshot message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpRecoverySnapshotDecodeError {
    /// The message is not the pinned core schema 1/version 13/template 52.
    WrongProfile,
    /// The fixed root or repeating group is malformed or exceeds its budget.
    Sbe(SbeDecodeError),
    /// The schema-defined root or entry block is shorter than version 13.
    BlockLengthBelowMinimum {
        /// Block length carried by the wire.
        declared: usize,
        /// Minimum block length required by the pinned schema.
        minimum: usize,
    },
    /// Bytes remain after the complete snapshot entry group.
    TrailingBytes {
        /// Unconsumed bytes after the final entry.
        remaining: usize,
    },
    /// A book row has a null or invalid price level.
    InvalidBookLevel {
        /// Zero-based row index in the snapshot group.
        index: usize,
        /// Wire value, including the null sentinel when absent.
        value: i8,
    },
    /// A bid or offer row has a null price, quantity, or order count.
    MissingBookField {
        /// Zero-based row index in the snapshot group.
        index: usize,
        /// CME field that used its null sentinel.
        field: &'static str,
    },
    /// A bid or offer row has a negative quantity or order count.
    NegativeBookField {
        /// Zero-based row index in the snapshot group.
        index: usize,
        /// CME field with a negative value.
        field: &'static str,
        /// Negative wire value.
        value: i32,
    },
    /// Caller-provided book-level storage is too small for a decoded side.
    BookBufferTooSmall {
        /// Side that exceeded the supplied storage.
        side: CmeMdpMbpSide,
        /// Number of decoded levels required.
        required: usize,
        /// Number of levels supplied.
        capacity: usize,
    },
    /// Snapshot book levels are not contiguous and one-based.
    NonContiguousBookLevel {
        /// Side whose level numbering is invalid.
        side: CmeMdpMbpSide,
        /// Zero-based row index in the snapshot group.
        index: usize,
        /// Expected one-based level.
        expected: usize,
        /// Received one-based level.
        received: usize,
    },
    /// Snapshot prices do not follow side-specific best-to-worst order.
    BookPriceOrder {
        /// Side whose price order is invalid.
        side: CmeMdpMbpSide,
        /// Zero-based row index in the snapshot group.
        index: usize,
        /// Previous price on this side.
        previous: i64,
        /// Current price.
        current: i64,
    },
}

impl fmt::Display for CmeMdpRecoverySnapshotDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongProfile => formatter
                .write_str("CME recovery snapshot is not core schema 1/version 13/template 52"),
            Self::Sbe(error) => write!(
                formatter,
                "CME recovery snapshot SBE decode failed: {error}"
            ),
            Self::BlockLengthBelowMinimum { declared, minimum } => write!(
                formatter,
                "CME recovery snapshot block length {declared} is below minimum {minimum}"
            ),
            Self::TrailingBytes { remaining } => write!(
                formatter,
                "CME recovery snapshot has {remaining} trailing bytes after entries"
            ),
            Self::InvalidBookLevel { index, value } => write!(
                formatter,
                "CME recovery snapshot book row {index} has invalid MDPriceLevel {value}"
            ),
            Self::MissingBookField { index, field } => {
                write!(
                    formatter,
                    "CME recovery snapshot book row {index} has null {field}"
                )
            }
            Self::NegativeBookField {
                index,
                field,
                value,
            } => write!(
                formatter,
                "CME recovery snapshot book row {index} has negative {field} {value}"
            ),
            Self::BookBufferTooSmall {
                side,
                required,
                capacity,
            } => write!(
                formatter,
                "CME recovery snapshot {side:?} buffer has capacity {capacity}, requires {required}"
            ),
            Self::NonContiguousBookLevel {
                side,
                index,
                expected,
                received,
            } => write!(
                formatter,
                "CME recovery snapshot {side:?} row {index} has level {received}, expected {expected}"
            ),
            Self::BookPriceOrder {
                side,
                index,
                previous,
                current,
            } => write!(
                formatter,
                "CME recovery snapshot {side:?} row {index} price {current} violates order after {previous}"
            ),
        }
    }
}

impl Error for CmeMdpRecoverySnapshotDecodeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Sbe(error) => Some(error),
            _ => None,
        }
    }
}

impl From<SbeDecodeError> for CmeMdpRecoverySnapshotDecodeError {
    fn from(error: SbeDecodeError) -> Self {
        Self::Sbe(error)
    }
}

impl From<BinaryDecodeError> for CmeMdpRecoverySnapshotDecodeError {
    fn from(error: BinaryDecodeError) -> Self {
        Self::Sbe(SbeDecodeError::Binary(error))
    }
}

/// One borrowed, profile-validated CME Market Recovery Snapshot.
///
/// The entry group contains both book rows and statistics. Its borrowed iterator
/// exposes all rows; [`CmeMdpRecoverySnapshotEntry::into_book_level`] selects
/// bids and offers while leaving non-book statistics available to the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRecoverySnapshotMessage<'a> {
    boundary: CmeMdpMbpRecoverySnapshot,
    total_reports: u32,
    entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpRecoverySnapshotMessage<'a> {
    /// Decodes one schema-13 template-52 snapshot with caller-selected resource limits.
    ///
    /// The fixed root and entry offsets follow CME's published production schema
    /// v13. Appended root/entry extensions are accepted; their declared block
    /// lengths determine the next group boundary and entry stride.
    ///
    /// # Errors
    /// Rejects another schema/template, truncated blocks, malformed group
    /// dimensions, resource-limit overflow, or trailing message bytes.
    pub fn decode(
        message: SbeMessage<'a>,
        limits: SbeGroupLimits,
    ) -> Result<Self, CmeMdpRecoverySnapshotDecodeError> {
        let header = message.header();
        if header.schema_id() != CME_MDP_CORE_SCHEMA_ID
            || header.version() != CME_MDP_CHANNEL_310_SCHEMA_VERSION
            || header.template_id() != CME_MDP_SNAPSHOT_FULL_REFRESH_TEMPLATE_ID
        {
            return Err(CmeMdpRecoverySnapshotDecodeError::WrongProfile);
        }
        let root_length = usize::from(header.block_length());
        if root_length < usize::from(ROOT_BLOCK_LENGTH) {
            return Err(CmeMdpRecoverySnapshotDecodeError::BlockLengthBelowMinimum {
                declared: root_length,
                minimum: usize::from(ROOT_BLOCK_LENGTH),
            });
        }
        let root = message.fixed_body()?;
        let boundary = CmeMdpMbpRecoverySnapshot::new(
            read_i32(root, 8)?,
            read_u32(root, 0)?,
            read_u32(root, 12)?,
            read_u64(root, 16)?,
        );
        let total_reports = read_u32(root, 4)?;
        let mut extension = ByteCursor::new(message.extension_body()?);
        let entries = SbeRepeatingGroup::decode_with_count_width(
            &mut extension,
            CME_MDP_BYTE_ORDER,
            limits,
            GROUP_COUNT_WIDTH,
        )?;
        if entries.block_length() < ENTRY_BLOCK_LENGTH {
            return Err(CmeMdpRecoverySnapshotDecodeError::BlockLengthBelowMinimum {
                declared: entries.block_length(),
                minimum: ENTRY_BLOCK_LENGTH,
            });
        }
        if !extension.is_empty() {
            return Err(CmeMdpRecoverySnapshotDecodeError::TrailingBytes {
                remaining: extension.remaining(),
            });
        }
        Ok(Self {
            boundary,
            total_reports,
            entries,
        })
    }

    /// Returns the snapshot's SecurityID, sequence boundary, RptSeq and event time.
    pub const fn boundary(self) -> CmeMdpMbpRecoverySnapshot {
        self.boundary
    }

    /// Returns CME tag 911 `TotNumReports`.
    pub const fn total_reports(self) -> u32 {
        self.total_reports
    }

    /// Returns the number of entries, including non-book statistics.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the snapshot contains no entries.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Iterates the borrowed entries without allocation or copying.
    pub fn entries(self) -> CmeMdpRecoverySnapshotEntryIter<'a> {
        CmeMdpRecoverySnapshotEntryIter {
            inner: self.entries.entries(),
        }
    }

    /// Copies bid and offer levels into caller-owned storage.
    ///
    /// The method validates every book row, both buffer capacities, contiguous
    /// one-based levels and side-specific price order before writing either
    /// buffer. Non-book statistics are skipped. Returned counts identify the
    /// initialized prefixes.
    ///
    /// # Errors
    /// Returns an error without modifying either buffer when the book rows or
    /// supplied capacities are invalid.
    pub fn copy_book_levels(
        self,
        bids: &mut [CmeMdpMbpLevel],
        offers: &mut [CmeMdpMbpLevel],
    ) -> Result<(usize, usize), CmeMdpRecoverySnapshotDecodeError> {
        let counts = self.validate_book_levels(bids.len(), offers.len())?;
        let (mut bid_index, mut offer_index) = (0, 0);
        for row in self.entries() {
            if let Some((side, _, level)) = row?.into_book_level()? {
                match side {
                    CmeMdpMbpSide::Bid => {
                        bids[bid_index] = level;
                        bid_index += 1;
                    }
                    CmeMdpMbpSide::Offer => {
                        offers[offer_index] = level;
                        offer_index += 1;
                    }
                }
            }
        }
        Ok(counts)
    }

    pub(crate) fn validate_book_levels(
        self,
        bid_capacity: usize,
        offer_capacity: usize,
    ) -> Result<(usize, usize), CmeMdpRecoverySnapshotDecodeError> {
        let (mut bid_count, mut offer_count) = (0, 0);
        let (mut previous_bid, mut previous_offer) = (None, None);
        for row in self.entries() {
            let row = row?;
            let Some((side, received, level)) = row.into_book_level()? else {
                continue;
            };
            let (count, previous, capacity) = match side {
                CmeMdpMbpSide::Bid => (&mut bid_count, &mut previous_bid, bid_capacity),
                CmeMdpMbpSide::Offer => (&mut offer_count, &mut previous_offer, offer_capacity),
            };
            let expected = *count + 1;
            if received != expected {
                return Err(CmeMdpRecoverySnapshotDecodeError::NonContiguousBookLevel {
                    side,
                    index: row.index,
                    expected,
                    received,
                });
            }
            if expected > capacity {
                return Err(CmeMdpRecoverySnapshotDecodeError::BookBufferTooSmall {
                    side,
                    required: expected,
                    capacity,
                });
            }
            if let Some(previous_price) = *previous {
                let ordered = match side {
                    CmeMdpMbpSide::Bid => previous_price > level.price,
                    CmeMdpMbpSide::Offer => previous_price < level.price,
                };
                if !ordered {
                    return Err(CmeMdpRecoverySnapshotDecodeError::BookPriceOrder {
                        side,
                        index: row.index,
                        previous: previous_price,
                        current: level.price,
                    });
                }
            }
            *previous = Some(level.price);
            *count = expected;
        }
        Ok((bid_count, offer_count))
    }
}

/// One decoded Market Recovery Snapshot entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRecoverySnapshotEntry {
    /// Zero-based row index in the snapshot group.
    pub index: usize,
    /// Raw CME tag 269 `MDEntryType`.
    pub entry_type: u8,
    /// Raw tag 270 `MDEntryPx` mantissa, absent for the schema null sentinel.
    pub price: Option<i64>,
    /// Raw tag 271 `MDEntrySize`, absent for the schema null sentinel.
    pub quantity: Option<i32>,
    /// Raw tag 346 `NumberOfOrders`, absent for the schema null sentinel.
    pub order_count: Option<i32>,
    /// CME tag 1023 `MDPriceLevel`, absent for the schema null sentinel.
    pub price_level: Option<i8>,
}

impl CmeMdpRecoverySnapshotEntry {
    /// Converts a bid/offer row into a validated aggregate book level.
    ///
    /// Statistics and trade rows return `Ok(None)`. Book rows return their side,
    /// one-based level, and values; null or negative book fields are errors.
    pub fn into_book_level(
        self,
    ) -> Result<Option<(CmeMdpMbpSide, usize, CmeMdpMbpLevel)>, CmeMdpRecoverySnapshotDecodeError>
    {
        let side = match self.entry_type {
            MD_ENTRY_BID => CmeMdpMbpSide::Bid,
            MD_ENTRY_OFFER => CmeMdpMbpSide::Offer,
            _ => return Ok(None),
        };
        let price_level = self.price_level.filter(|value| *value > 0).ok_or(
            CmeMdpRecoverySnapshotDecodeError::InvalidBookLevel {
                index: self.index,
                value: self.price_level.unwrap_or(NULL_I8),
            },
        )?;
        let price = self
            .price
            .ok_or(CmeMdpRecoverySnapshotDecodeError::MissingBookField {
                index: self.index,
                field: "MDEntryPx",
            })?;
        let quantity =
            self.quantity
                .ok_or(CmeMdpRecoverySnapshotDecodeError::MissingBookField {
                    index: self.index,
                    field: "MDEntrySize",
                })?;
        if quantity < 0 {
            return Err(CmeMdpRecoverySnapshotDecodeError::NegativeBookField {
                index: self.index,
                field: "MDEntrySize",
                value: quantity,
            });
        }
        let order_count =
            self.order_count
                .ok_or(CmeMdpRecoverySnapshotDecodeError::MissingBookField {
                    index: self.index,
                    field: "NumberOfOrders",
                })?;
        if order_count < 0 {
            return Err(CmeMdpRecoverySnapshotDecodeError::NegativeBookField {
                index: self.index,
                field: "NumberOfOrders",
                value: order_count,
            });
        }
        Ok(Some((
            side,
            usize::try_from(price_level).expect("positive i8 fits usize"),
            CmeMdpMbpLevel::new(price, quantity as u64, order_count as u32),
        )))
    }
}

/// Allocation-free iterator over decoded recovery snapshot entries.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpRecoverySnapshotEntryIter<'a> {
    inner: SbeRepeatingGroupIter<'a>,
}

impl Iterator for CmeMdpRecoverySnapshotEntryIter<'_> {
    type Item = Result<CmeMdpRecoverySnapshotEntry, CmeMdpRecoverySnapshotDecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.inner.next()?;
        Some(decode_entry(entry.index(), entry.bytes()))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl ExactSizeIterator for CmeMdpRecoverySnapshotEntryIter<'_> {}

fn decode_entry(
    index: usize,
    bytes: &[u8],
) -> Result<CmeMdpRecoverySnapshotEntry, CmeMdpRecoverySnapshotDecodeError> {
    let price = read_i64(bytes, 0)?;
    let quantity = read_i32(bytes, 8)?;
    let order_count = read_i32(bytes, 12)?;
    let price_level = read_i8(bytes, 16)?;
    Ok(CmeMdpRecoverySnapshotEntry {
        index,
        entry_type: *bytes.get(21).ok_or(BinaryDecodeError::UnexpectedEof {
            offset: 21,
            needed: 1,
            remaining: bytes.len().saturating_sub(21),
        })?,
        price: (price != NULL_I64).then_some(price),
        quantity: (quantity != NULL_I32).then_some(quantity),
        order_count: (order_count != NULL_I32).then_some(order_count),
        price_level: (price_level != NULL_I8).then_some(price_level),
    })
}

fn read_i8(bytes: &[u8], offset: usize) -> Result<i8, BinaryDecodeError> {
    let value = bytes
        .get(offset)
        .copied()
        .ok_or(BinaryDecodeError::UnexpectedEof {
            offset,
            needed: 1,
            remaining: bytes.len().saturating_sub(offset),
        })?;
    Ok(i8::from_ne_bytes([value]))
}

fn read_i32(bytes: &[u8], offset: usize) -> Result<i32, BinaryDecodeError> {
    let end = offset
        .checked_add(4)
        .ok_or(BinaryDecodeError::LengthOverflow { offset, length: 4 })?;
    let value = bytes
        .get(offset..end)
        .ok_or(BinaryDecodeError::UnexpectedEof {
            offset,
            needed: 4,
            remaining: bytes.len().saturating_sub(offset),
        })?;
    Ok(i32::from_le_bytes(
        value.try_into().expect("checked four-byte slice"),
    ))
}

fn read_i64(bytes: &[u8], offset: usize) -> Result<i64, BinaryDecodeError> {
    let end = offset
        .checked_add(8)
        .ok_or(BinaryDecodeError::LengthOverflow { offset, length: 8 })?;
    let value = bytes
        .get(offset..end)
        .ok_or(BinaryDecodeError::UnexpectedEof {
            offset,
            needed: 8,
            remaining: bytes.len().saturating_sub(offset),
        })?;
    Ok(i64::from_le_bytes(
        value.try_into().expect("checked eight-byte slice"),
    ))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, BinaryDecodeError> {
    let end = offset
        .checked_add(4)
        .ok_or(BinaryDecodeError::LengthOverflow { offset, length: 4 })?;
    let value = bytes
        .get(offset..end)
        .ok_or(BinaryDecodeError::UnexpectedEof {
            offset,
            needed: 4,
            remaining: bytes.len().saturating_sub(offset),
        })?;
    Ok(u32::from_le_bytes(
        value.try_into().expect("checked four-byte slice"),
    ))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, BinaryDecodeError> {
    let end = offset
        .checked_add(8)
        .ok_or(BinaryDecodeError::LengthOverflow { offset, length: 8 })?;
    let value = bytes
        .get(offset..end)
        .ok_or(BinaryDecodeError::UnexpectedEof {
            offset,
            needed: 8,
            remaining: bytes.len().saturating_sub(offset),
        })?;
    Ok(u64::from_le_bytes(
        value.try_into().expect("checked eight-byte slice"),
    ))
}
