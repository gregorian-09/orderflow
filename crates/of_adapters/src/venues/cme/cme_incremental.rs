//! Schema-layout-driven CME MDP incremental MBP decoding.
//!
//! CME publishes the SBE template and schema artifacts separately from the
//! transport. This module decodes the MBP portion of template 46 after the
//! caller supplies offsets from the exact schema selected for deployment. The
//! decoder validates those offsets against the wire-declared root and group
//! block lengths, borrows every entry, and leaves any following group bytes
//! available to a separate MBO decoder.

use std::error::Error;
use std::fmt;

use crate::{
    BinaryByteOrder, BinaryDecodeError, ByteCursor, CmeMdpBookTemplate,
    CmeMdpChannel310BookProfile, CmeMdpMbpLevel, CmeMdpMbpSide, CmeMdpMbpUpdate,
    CmeMdpMbpUpdateAction, SbeDecodeError, SbeGroupCountWidth, SbeGroupLimits, SbeMessage,
    SbeRepeatingGroup, SbeRepeatingGroupIter,
};

const I64_WIDTH: usize = 8;
const I32_WIDTH: usize = 4;
const U32_WIDTH: usize = 4;
const U8_WIDTH: usize = 1;

/// Null sentinels used by the CME `PRICENULL9` and `Int32NULL` encodings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpNullValues {
    /// Wire value representing a missing price.
    pub price: i64,
    /// Wire value representing a missing quantity or order count.
    pub signed_quantity: i32,
}

impl CmeMdpMbpNullValues {
    /// Creates custom null sentinels for a schema profile.
    pub const fn new(price: i64, signed_quantity: i32) -> Self {
        Self {
            price,
            signed_quantity,
        }
    }
}

impl Default for CmeMdpMbpNullValues {
    fn default() -> Self {
        Self::new(i64::MIN, i32::MIN)
    }
}

/// Fixed-field offsets for one CME MBP `MDEntries` group entry.
///
/// Offsets are measured from the beginning of an SBE group entry. They must
/// come from the exact CME `templates.xml` used by the deployment. The
/// decoder permits a larger wire block so appended schema fields can be
/// ignored safely, but it never permits a required field to extend beyond the
/// declared block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpEntryLayout {
    block_length_min: u16,
    price_offset: u16,
    size_offset: u16,
    security_id_offset: u16,
    rpt_seq_offset: u16,
    order_count_offset: u16,
    price_level_offset: u16,
    update_action_offset: u16,
    entry_type_offset: u16,
    null_values: CmeMdpMbpNullValues,
}

impl CmeMdpMbpEntryLayout {
    /// Creates a layout for the required MBP entry fields.
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        block_length_min: u16,
        price_offset: u16,
        size_offset: u16,
        security_id_offset: u16,
        rpt_seq_offset: u16,
        order_count_offset: u16,
        price_level_offset: u16,
        update_action_offset: u16,
        entry_type_offset: u16,
    ) -> Self {
        Self {
            block_length_min,
            price_offset,
            size_offset,
            security_id_offset,
            rpt_seq_offset,
            order_count_offset,
            price_level_offset,
            update_action_offset,
            entry_type_offset,
            null_values: CmeMdpMbpNullValues::new(i64::MIN, i32::MIN),
        }
    }

    /// Replaces the default null sentinels with schema-specific values.
    pub const fn with_null_values(mut self, null_values: CmeMdpMbpNullValues) -> Self {
        self.null_values = null_values;
        self
    }

    /// Returns the minimum encoded group-entry block length.
    pub const fn block_length_min(self) -> u16 {
        self.block_length_min
    }

    /// Returns the configured null sentinels.
    pub const fn null_values(self) -> CmeMdpMbpNullValues {
        self.null_values
    }

    fn validate(self, block_length: usize) -> Result<(), CmeMdpMbpDecodeError> {
        if self.block_length_min == 0 {
            return Err(CmeMdpMbpDecodeError::InvalidLayout {
                field: "entry_block_length_min",
            });
        }
        if block_length < usize::from(self.block_length_min) {
            return Err(CmeMdpMbpDecodeError::EntryBlockLengthBelowMinimum {
                declared: block_length,
                minimum: usize::from(self.block_length_min),
            });
        }
        validate_field("price_offset", self.price_offset, I64_WIDTH, block_length)?;
        validate_field("size_offset", self.size_offset, I32_WIDTH, block_length)?;
        validate_field(
            "security_id_offset",
            self.security_id_offset,
            I32_WIDTH,
            block_length,
        )?;
        validate_field(
            "rpt_seq_offset",
            self.rpt_seq_offset,
            U32_WIDTH,
            block_length,
        )?;
        validate_field(
            "order_count_offset",
            self.order_count_offset,
            I32_WIDTH,
            block_length,
        )?;
        validate_field(
            "price_level_offset",
            self.price_level_offset,
            U8_WIDTH,
            block_length,
        )?;
        validate_field(
            "update_action_offset",
            self.update_action_offset,
            U8_WIDTH,
            block_length,
        )?;
        validate_field(
            "entry_type_offset",
            self.entry_type_offset,
            U8_WIDTH,
            block_length,
        )?;
        Ok(())
    }
}

/// Root and group layout needed to decode a CME template-46 MBP refresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpIncrementalLayout {
    root_block_length_min: u16,
    transact_time_offset: u16,
    match_event_indicator_offset: u16,
    entry: CmeMdpMbpEntryLayout,
}

impl CmeMdpMbpIncrementalLayout {
    /// Creates a schema-derived root and MBP-entry layout.
    pub const fn new(
        root_block_length_min: u16,
        transact_time_offset: u16,
        match_event_indicator_offset: u16,
        entry: CmeMdpMbpEntryLayout,
    ) -> Self {
        Self {
            root_block_length_min,
            transact_time_offset,
            match_event_indicator_offset,
            entry,
        }
    }

    /// Returns the minimum root block length required by this layout.
    pub const fn root_block_length_min(self) -> u16 {
        self.root_block_length_min
    }

    /// Returns the configured MBP entry layout.
    pub const fn entry(self) -> CmeMdpMbpEntryLayout {
        self.entry
    }

    fn validate(self, root_block_length: usize) -> Result<(), CmeMdpMbpDecodeError> {
        if self.root_block_length_min == 0 {
            return Err(CmeMdpMbpDecodeError::InvalidLayout {
                field: "root_block_length_min",
            });
        }
        if root_block_length < usize::from(self.root_block_length_min) {
            return Err(CmeMdpMbpDecodeError::RootBlockLengthBelowMinimum {
                declared: root_block_length,
                minimum: usize::from(self.root_block_length_min),
            });
        }
        validate_field(
            "transact_time_offset",
            self.transact_time_offset,
            I64_WIDTH,
            root_block_length,
        )?;
        validate_field(
            "match_event_indicator_offset",
            self.match_event_indicator_offset,
            U8_WIDTH,
            root_block_length,
        )?;
        Ok(())
    }
}

/// Failure returned while decoding a schema-layout-driven CME MBP refresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpDecodeError {
    /// The channel profile rejected the SBE header or root block.
    Profile(crate::CmeMdpProfileError),
    /// A group or root SBE boundary could not be read safely.
    Sbe(SbeDecodeError),
    /// A supplied schema layout contains a zero or invalid field definition.
    InvalidLayout {
        /// Name of the invalid layout component.
        field: &'static str,
    },
    /// The message root block is shorter than the layout requires.
    RootBlockLengthBelowMinimum {
        /// Root block length carried by the wire header.
        declared: usize,
        /// Minimum root block length required by the layout.
        minimum: usize,
    },
    /// The group entry block is shorter than the layout requires.
    EntryBlockLengthBelowMinimum {
        /// Group entry block length carried by the wire dimensions.
        declared: usize,
        /// Minimum entry block length required by the layout.
        minimum: usize,
    },
    /// A required field would extend beyond its containing block.
    FieldOutOfBounds {
        /// Name of the field whose range is invalid.
        field: &'static str,
        /// Field offset from the containing block.
        offset: usize,
        /// Field width in bytes.
        width: usize,
        /// Containing block length.
        block_length: usize,
    },
    /// Template 47 carries MBOFD entries and cannot be decoded as MBP.
    TemplateNotMbp {
        /// Unsupported template identifier.
        template_id: u16,
    },
    /// An MBP entry contained an unknown wire enum or malformed scalar.
    Entry(CmeMdpMbpEntryError),
}

impl fmt::Display for CmeMdpMbpDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(error) => write!(formatter, "CME MDP profile rejected MBP refresh: {error}"),
            Self::Sbe(error) => write!(formatter, "CME MDP MBP SBE decode failed: {error}"),
            Self::InvalidLayout { field } => write!(formatter, "invalid CME MBP layout field {field}"),
            Self::RootBlockLengthBelowMinimum { declared, minimum } => write!(
                formatter,
                "CME MBP root block length {declared} is below layout minimum {minimum}"
            ),
            Self::EntryBlockLengthBelowMinimum { declared, minimum } => write!(
                formatter,
                "CME MBP entry block length {declared} is below layout minimum {minimum}"
            ),
            Self::FieldOutOfBounds {
                field,
                offset,
                width,
                block_length,
            } => write!(
                formatter,
                "CME MBP field {field} at offset {offset} with width {width} exceeds block length {block_length}"
            ),
            Self::TemplateNotMbp { template_id } => {
                write!(formatter, "CME MDP template {template_id} is not an MBP refresh")
            }
            Self::Entry(error) => write!(formatter, "CME MDP MBP entry decode failed: {error}"),
        }
    }
}

impl Error for CmeMdpMbpDecodeError {}

impl From<crate::CmeMdpProfileError> for CmeMdpMbpDecodeError {
    fn from(value: crate::CmeMdpProfileError) -> Self {
        Self::Profile(value)
    }
}

impl From<SbeDecodeError> for CmeMdpMbpDecodeError {
    fn from(value: SbeDecodeError) -> Self {
        Self::Sbe(value)
    }
}

impl From<BinaryDecodeError> for CmeMdpMbpDecodeError {
    fn from(value: BinaryDecodeError) -> Self {
        Self::Sbe(SbeDecodeError::Binary(value))
    }
}

/// Failure returned while decoding one borrowed MBP group entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpEntryError {
    /// A fixed scalar could not be read from the validated entry block.
    Binary(BinaryDecodeError),
    /// The entry type is not bid or offer.
    UnsupportedEntryType {
        /// Wire value carried by tag 269.
        value: u8,
    },
    /// The update action is not supported by the MBP state machine.
    UnsupportedUpdateAction {
        /// Wire value carried by tag 279.
        value: u8,
    },
    /// The one-based price level was zero.
    InvalidPriceLevel,
    /// A required field was null for the selected action.
    MissingField {
        /// Field that was null.
        field: &'static str,
    },
    /// A non-null quantity was negative.
    NegativeQuantity {
        /// Signed wire quantity.
        value: i32,
    },
    /// A non-null order count was negative.
    NegativeOrderCount {
        /// Signed wire order count.
        value: i32,
    },
}

impl fmt::Display for CmeMdpMbpEntryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => write!(formatter, "CME MBP entry binary read failed: {error}"),
            Self::UnsupportedEntryType { value } => {
                write!(
                    formatter,
                    "unsupported CME MBP MDEntryType wire value {value}"
                )
            }
            Self::UnsupportedUpdateAction { value } => {
                write!(
                    formatter,
                    "unsupported CME MBP MDUpdateAction wire value {value}"
                )
            }
            Self::InvalidPriceLevel => formatter.write_str("CME MBP price level must be positive"),
            Self::MissingField { field } => write!(formatter, "CME MBP field {field} is null"),
            Self::NegativeQuantity { value } => {
                write!(formatter, "CME MBP quantity {value} is negative")
            }
            Self::NegativeOrderCount { value } => {
                write!(formatter, "CME MBP order count {value} is negative")
            }
        }
    }
}

impl Error for CmeMdpMbpEntryError {}

impl From<BinaryDecodeError> for CmeMdpMbpEntryError {
    fn from(value: BinaryDecodeError) -> Self {
        Self::Binary(value)
    }
}

/// One decoded CME MBP `MDEntries` row with borrowed-message provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpEntry {
    /// Zero-based row index in the SBE group.
    pub index: usize,
    /// CME tag 48 `SecurityID`.
    pub security_id: i32,
    /// CME tag 83 `RptSeq`.
    pub rpt_seq: u32,
    /// CME tag 1023 `MDPriceLevel`, retained as one-based level.
    pub price_level: u8,
    /// Bid or offer from CME tag 269 `MDEntryType`.
    pub side: CmeMdpMbpSide,
    /// CME tag 279 `MDUpdateAction`.
    pub action: CmeMdpMbpUpdateAction,
    /// CME tag 270 `MDEntryPx`, absent when its schema null sentinel is used.
    pub price: Option<i64>,
    /// CME tag 271 `MDEntrySize`, absent when its schema null sentinel is used.
    pub quantity: Option<i32>,
    /// CME tag 346 `NumberOfOrders`, absent when its schema null sentinel is used.
    pub order_count: Option<i32>,
}

/// Identifies the aggregate book updated by an MDP incremental row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpBookKind {
    /// Customer outright bid/offer book.
    Outright,
    /// Separate implied bid/offer book.
    Implied,
}

/// One decoded MBP row together with its outright/implied book classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpBookEntry {
    /// Decoded row fields and instrument sequence.
    pub entry: CmeMdpMbpEntry,
    /// Whether the row updates the outright or implied book.
    pub book_kind: CmeMdpMbpBookKind,
}

impl CmeMdpMbpEntry {
    /// Converts a decoded entry into the atomic MBP state-update contract.
    ///
    /// Delete entries may omit quantity and order count because the existing
    /// book level supplies those values. All other actions require non-null,
    /// non-negative values for both fields.
    pub fn into_update(self) -> Result<CmeMdpMbpUpdate, CmeMdpMbpEntryError> {
        let price = self
            .price
            .ok_or(CmeMdpMbpEntryError::MissingField { field: "MDEntryPx" })?;
        let quantity = match self.quantity {
            Some(value) if value >= 0 => value as u64,
            Some(value) => {
                return Err(CmeMdpMbpEntryError::NegativeQuantity { value });
            }
            None if self.action == CmeMdpMbpUpdateAction::Delete => 0,
            None => {
                return Err(CmeMdpMbpEntryError::MissingField {
                    field: "MDEntrySize",
                });
            }
        };
        let order_count = match self.order_count {
            Some(value) if value >= 0 => value as u32,
            Some(value) => {
                return Err(CmeMdpMbpEntryError::NegativeOrderCount { value });
            }
            None if self.action == CmeMdpMbpUpdateAction::Delete => 0,
            None => {
                return Err(CmeMdpMbpEntryError::MissingField {
                    field: "NumberOfOrders",
                });
            }
        };
        Ok(CmeMdpMbpUpdate::new(
            self.security_id,
            self.side,
            self.action,
            usize::from(self.price_level),
            CmeMdpMbpLevel::new(price, quantity, order_count),
        ))
    }
}

/// Borrowed, validated view over the MBP part of a CME template-46 refresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpIncremental<'a> {
    template: CmeMdpBookTemplate,
    transact_time_ns: u64,
    match_event_indicator: u8,
    entries: SbeRepeatingGroup<'a>,
    trailing_bytes: &'a [u8],
    layout: CmeMdpMbpEntryLayout,
    order: BinaryByteOrder,
}

impl<'a> CmeMdpMbpIncremental<'a> {
    /// Decodes the MBP group of one validated CME channel-310 message.
    ///
    /// Template 46 is accepted because CME documents it as the combined
    /// MBOFD/MBP book template. Template 47 is rejected here because it is an
    /// MBOFD-only template and needs an order-level decoder. Bytes after the
    /// MBP group are retained as a borrowed slice so a profile can decode the
    /// linked MBO group separately.
    pub fn decode(
        message: SbeMessage<'a>,
        profile: CmeMdpChannel310BookProfile,
        layout: CmeMdpMbpIncrementalLayout,
        limits: SbeGroupLimits,
    ) -> Result<Self, CmeMdpMbpDecodeError> {
        Self::decode_with_count_width(message, profile, layout, limits, SbeGroupCountWidth::U16)
    }

    /// Decodes the MBP group with an explicit schema-selected count width.
    ///
    /// Select `count_width` from the exact deployment schema's group dimension
    /// composite. This method does not acquire or authenticate that artifact.
    /// The root and entry layout, channel-310 schema identity and template-46
    /// checks are the same as [`Self::decode`], which retains its `uint16`
    /// count behavior for existing callers. Following MBO bytes remain borrowed
    /// and require separate schema validation before complete-message acceptance.
    ///
    /// # Errors
    /// Rejects unsupported headers, invalid layout offsets, truncated dimensions
    /// or fixed entries, and group-budget overflow. Individual entry semantics
    /// are validated lazily by [`Self::entries`].
    pub fn decode_with_count_width(
        message: SbeMessage<'a>,
        profile: CmeMdpChannel310BookProfile,
        layout: CmeMdpMbpIncrementalLayout,
        limits: SbeGroupLimits,
        count_width: SbeGroupCountWidth,
    ) -> Result<Self, CmeMdpMbpDecodeError> {
        let template = profile.validate_message(message, layout.root_block_length_min())?;
        if template != CmeMdpBookTemplate::MboMbpCombined {
            return Err(CmeMdpMbpDecodeError::TemplateNotMbp {
                template_id: message.header().template_id(),
            });
        }
        let root = message.fixed_body()?;
        layout.validate(root.len())?;
        let order = profile.byte_order();
        let transact_time_ns = read_u64(root, usize::from(layout.transact_time_offset), order)?;
        let match_event_indicator =
            read_u8(root, usize::from(layout.match_event_indicator_offset))?;
        let mut extension = crate::ByteCursor::new(message.extension_body()?);
        let entries =
            SbeRepeatingGroup::decode_with_count_width(&mut extension, order, limits, count_width)?;
        layout.entry.validate(entries.block_length())?;
        let trailing_bytes = extension.remaining_bytes();
        Ok(Self {
            template,
            transact_time_ns,
            match_event_indicator,
            entries,
            trailing_bytes,
            layout: layout.entry,
            order,
        })
    }

    /// Returns the selected book template.
    pub const fn template(self) -> CmeMdpBookTemplate {
        self.template
    }

    /// Returns CME tag 60 `TransactTime` as UTC nanoseconds.
    pub const fn transact_time_ns(self) -> u64 {
        self.transact_time_ns
    }

    /// Returns the raw CME tag 5799 `MatchEventIndicator` bitmap.
    pub const fn match_event_indicator(self) -> u8 {
        self.match_event_indicator
    }

    /// Returns the number of decoded MBP rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the refresh contains no MBP rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Iterates decoded MBP rows without allocating or copying fields.
    pub fn entries(self) -> CmeMdpMbpEntryIter<'a> {
        CmeMdpMbpEntryIter {
            inner: self.entries.entries(),
            layout: self.layout,
            order: self.order,
        }
    }

    /// Iterates outright and implied bid/offer rows without allocating.
    ///
    /// CME wire types `0`/`1` update the outright book and `E`/`F` update the
    /// separate implied book. The returned entry's `side` is bid or offer in
    /// either case. [`Self::entries`] retains its original outright-only
    /// behavior for compatibility.
    pub fn entries_with_book_kind(self) -> CmeMdpMbpBookEntryIter<'a> {
        CmeMdpMbpBookEntryIter {
            inner: self.entries.entries(),
            layout: self.layout,
            order: self.order,
        }
    }

    /// Combines tag 60 with packet and host timestamps for latency attribution.
    ///
    /// `gateway_time_ns` normally comes from
    /// [`crate::CmeMdpUdpPacket::sending_time_ns`]
    /// and `receive_time_ns` is captured by the host at datagram ingress. The
    /// method preserves all three clock domains and does not reject skewed
    /// values; callers can use [`crate::CmeMdpEventTimestamps::is_ordered`] and the
    /// checked latency accessors to apply their clock-quality policy.
    pub const fn event_timestamps(
        self,
        gateway_time_ns: u64,
        receive_time_ns: u64,
    ) -> crate::CmeMdpEventTimestamps {
        crate::CmeMdpEventTimestamps::new(self.transact_time_ns, gateway_time_ns, receive_time_ns)
    }

    /// Returns bytes after the MBP group, usually the linked MBO group.
    pub const fn trailing_bytes(self) -> &'a [u8] {
        self.trailing_bytes
    }
}

/// Allocation-free iterator over decoded CME MBP group entries.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpMbpEntryIter<'a> {
    inner: SbeRepeatingGroupIter<'a>,
    layout: CmeMdpMbpEntryLayout,
    order: BinaryByteOrder,
}

impl Iterator for CmeMdpMbpEntryIter<'_> {
    type Item = Result<CmeMdpMbpEntry, CmeMdpMbpEntryError>;

    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.inner.next()?;
        Some(decode_entry(
            entry.index(),
            entry.bytes(),
            self.layout,
            self.order,
        ))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl ExactSizeIterator for CmeMdpMbpEntryIter<'_> {}

/// Allocation-free iterator over outright and implied CME MBP rows.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpMbpBookEntryIter<'a> {
    inner: SbeRepeatingGroupIter<'a>,
    layout: CmeMdpMbpEntryLayout,
    order: BinaryByteOrder,
}

impl Iterator for CmeMdpMbpBookEntryIter<'_> {
    type Item = Result<CmeMdpMbpBookEntry, CmeMdpMbpEntryError>;

    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.inner.next()?;
        Some(decode_entry_with_book_kind(
            entry.index(),
            entry.bytes(),
            self.layout,
            self.order,
        ))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl ExactSizeIterator for CmeMdpMbpBookEntryIter<'_> {}

fn validate_field(
    field: &'static str,
    offset: u16,
    width: usize,
    block_length: usize,
) -> Result<(), CmeMdpMbpDecodeError> {
    let offset = usize::from(offset);
    let end = offset
        .checked_add(width)
        .ok_or(CmeMdpMbpDecodeError::FieldOutOfBounds {
            field,
            offset,
            width,
            block_length,
        })?;
    if end > block_length {
        return Err(CmeMdpMbpDecodeError::FieldOutOfBounds {
            field,
            offset,
            width,
            block_length,
        });
    }
    Ok(())
}

fn field_bytes(bytes: &[u8], offset: usize, width: usize) -> Result<&[u8], BinaryDecodeError> {
    let end = offset
        .checked_add(width)
        .ok_or(BinaryDecodeError::LengthOverflow {
            offset,
            length: width,
        })?;
    bytes
        .get(offset..end)
        .ok_or(BinaryDecodeError::UnexpectedEof {
            offset,
            needed: width,
            remaining: bytes.len().saturating_sub(offset),
        })
}

fn read_u8(bytes: &[u8], offset: usize) -> Result<u8, BinaryDecodeError> {
    field_bytes(bytes, offset, U8_WIDTH).map(|value| value[0])
}

fn read_i32(bytes: &[u8], offset: usize, order: BinaryByteOrder) -> Result<i32, BinaryDecodeError> {
    ByteCursor::new(field_bytes(bytes, offset, I32_WIDTH)?).read_i32(order)
}

fn read_u32(bytes: &[u8], offset: usize, order: BinaryByteOrder) -> Result<u32, BinaryDecodeError> {
    ByteCursor::new(field_bytes(bytes, offset, U32_WIDTH)?).read_u32(order)
}

fn read_u64(bytes: &[u8], offset: usize, order: BinaryByteOrder) -> Result<u64, BinaryDecodeError> {
    ByteCursor::new(field_bytes(bytes, offset, I64_WIDTH)?).read_u64(order)
}

fn read_i64(bytes: &[u8], offset: usize, order: BinaryByteOrder) -> Result<i64, BinaryDecodeError> {
    ByteCursor::new(field_bytes(bytes, offset, I64_WIDTH)?).read_i64(order)
}

fn decode_entry(
    index: usize,
    bytes: &[u8],
    layout: CmeMdpMbpEntryLayout,
    order: BinaryByteOrder,
) -> Result<CmeMdpMbpEntry, CmeMdpMbpEntryError> {
    let decoded = decode_entry_with_book_kind(index, bytes, layout, order)?;
    if decoded.book_kind != CmeMdpMbpBookKind::Outright {
        return Err(CmeMdpMbpEntryError::UnsupportedEntryType {
            value: read_u8(bytes, usize::from(layout.entry_type_offset))?,
        });
    }
    Ok(decoded.entry)
}

fn decode_entry_with_book_kind(
    index: usize,
    bytes: &[u8],
    layout: CmeMdpMbpEntryLayout,
    order: BinaryByteOrder,
) -> Result<CmeMdpMbpBookEntry, CmeMdpMbpEntryError> {
    let nulls = layout.null_values;
    let raw_price = read_i64(bytes, usize::from(layout.price_offset), order)?;
    let raw_quantity = read_i32(bytes, usize::from(layout.size_offset), order)?;
    let raw_security_id = read_i32(bytes, usize::from(layout.security_id_offset), order)?;
    let rpt_seq = read_u32(bytes, usize::from(layout.rpt_seq_offset), order)?;
    let raw_order_count = read_i32(bytes, usize::from(layout.order_count_offset), order)?;
    let price_level = read_u8(bytes, usize::from(layout.price_level_offset))?;
    if price_level == 0 {
        return Err(CmeMdpMbpEntryError::InvalidPriceLevel);
    }
    let action_value = read_u8(bytes, usize::from(layout.update_action_offset))?;
    let action = CmeMdpMbpUpdateAction::from_wire(action_value).ok_or(
        CmeMdpMbpEntryError::UnsupportedUpdateAction {
            value: action_value,
        },
    )?;
    let entry_type = read_u8(bytes, usize::from(layout.entry_type_offset))?;
    let (side, book_kind) = match entry_type {
        b'0' => (CmeMdpMbpSide::Bid, CmeMdpMbpBookKind::Outright),
        b'1' => (CmeMdpMbpSide::Offer, CmeMdpMbpBookKind::Outright),
        b'E' => (CmeMdpMbpSide::Bid, CmeMdpMbpBookKind::Implied),
        b'F' => (CmeMdpMbpSide::Offer, CmeMdpMbpBookKind::Implied),
        value => {
            return Err(CmeMdpMbpEntryError::UnsupportedEntryType { value });
        }
    };
    let entry = CmeMdpMbpEntry {
        index,
        security_id: raw_security_id,
        rpt_seq,
        price_level,
        side,
        action,
        price: (raw_price != nulls.price).then_some(raw_price),
        quantity: (raw_quantity != nulls.signed_quantity).then_some(raw_quantity),
        order_count: (raw_order_count != nulls.signed_quantity).then_some(raw_order_count),
    };
    Ok(CmeMdpMbpBookEntry { entry, book_kind })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> CmeMdpMbpIncrementalLayout {
        CmeMdpMbpIncrementalLayout::new(
            16,
            0,
            8,
            CmeMdpMbpEntryLayout::new(32, 0, 8, 12, 16, 20, 24, 25, 26),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn entry(
        price: i64,
        quantity: i32,
        security_id: i32,
        rpt_seq: u32,
        order_count: i32,
        level: u8,
        action: u8,
        entry_type: u8,
    ) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        bytes[0..8].copy_from_slice(&price.to_le_bytes());
        bytes[8..12].copy_from_slice(&quantity.to_le_bytes());
        bytes[12..16].copy_from_slice(&security_id.to_le_bytes());
        bytes[16..20].copy_from_slice(&rpt_seq.to_le_bytes());
        bytes[20..24].copy_from_slice(&order_count.to_le_bytes());
        bytes[24] = level;
        bytes[25] = action;
        bytes[26] = entry_type;
        bytes
    }

    #[test]
    fn decodes_template_46_mbp_rows_without_copying() {
        let first = entry(5_000, 7, 42, 11, 2, 1, 0, b'0');
        let second = entry(5_001, 9, 42, 12, 1, 1, 0, b'1');
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&16_u16.to_le_bytes());
        bytes.extend_from_slice(&46_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&13_u16.to_le_bytes());
        bytes.extend_from_slice(&123_u64.to_le_bytes());
        bytes.push(0b0000_0100);
        bytes.extend_from_slice(&[0; 7]);
        bytes.extend_from_slice(&32_u16.to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        bytes.extend_from_slice(&first);
        bytes.extend_from_slice(&second);
        bytes.extend_from_slice(&[0xaa, 0xbb]);
        let message = SbeMessage::decode(&bytes, BinaryByteOrder::LittleEndian).unwrap();
        let refresh = CmeMdpMbpIncremental::decode(
            message,
            CmeMdpChannel310BookProfile::new(),
            layout(),
            SbeGroupLimits::new(4, 128).unwrap(),
        )
        .unwrap();
        assert_eq!(refresh.transact_time_ns(), 123);
        assert_eq!(refresh.match_event_indicator(), 0b0000_0100);
        let timestamps = refresh.event_timestamps(130, 140);
        assert_eq!(timestamps.gateway_latency_ns(), Some(7));
        assert_eq!(timestamps.end_to_end_latency_ns(), Some(17));
        assert_eq!(refresh.len(), 2);
        let entries: Vec<_> = refresh.entries().map(Result::unwrap).collect();
        assert_eq!(entries[0].side, CmeMdpMbpSide::Bid);
        assert_eq!(entries[1].side, CmeMdpMbpSide::Offer);
        assert_eq!(entries[0].into_update().unwrap().value.quantity, 7);
        assert_eq!(refresh.trailing_bytes(), &[0xaa, 0xbb]);
        assert_eq!(message.body().as_ptr(), bytes[8..].as_ptr());
    }

    #[test]
    fn separate_iterator_classifies_implied_rows_without_changing_legacy_iterator() {
        let implied = entry(5_000, 7, 42, 11, 2, 1, 0, b'E');
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&16_u16.to_le_bytes());
        bytes.extend_from_slice(&46_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&13_u16.to_le_bytes());
        bytes.extend_from_slice(&123_u64.to_le_bytes());
        bytes.push(0b0001_0000);
        bytes.extend_from_slice(&[0; 7]);
        bytes.extend_from_slice(&32_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&implied);
        let message = SbeMessage::decode(&bytes, BinaryByteOrder::LittleEndian).unwrap();
        let refresh = CmeMdpMbpIncremental::decode(
            message,
            CmeMdpChannel310BookProfile::new(),
            layout(),
            SbeGroupLimits::new(4, 128).unwrap(),
        )
        .unwrap();

        let decoded = refresh.entries_with_book_kind().next().unwrap().unwrap();
        assert_eq!(decoded.book_kind, CmeMdpMbpBookKind::Implied);
        assert_eq!(decoded.entry.side, CmeMdpMbpSide::Bid);
        assert!(matches!(
            refresh.entries().next().unwrap(),
            Err(CmeMdpMbpEntryError::UnsupportedEntryType { value: b'E' })
        ));
    }

    #[test]
    fn allows_appended_root_and_entry_fields() {
        let mut bytes = vec![0_u8; 8 + 24];
        bytes[0..2].copy_from_slice(&24_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&46_u16.to_le_bytes());
        bytes[4..6].copy_from_slice(&1_u16.to_le_bytes());
        bytes[6..8].copy_from_slice(&13_u16.to_le_bytes());
        bytes[8..16].copy_from_slice(&44_u64.to_le_bytes());
        bytes[16] = 1;
        bytes.extend_from_slice(&34_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&entry(10, 1, 7, 1, 1, 1, 0, b'0'));
        bytes.extend_from_slice(&[0, 0]);
        let message = SbeMessage::decode(&bytes, BinaryByteOrder::LittleEndian).unwrap();
        let mut extended = layout();
        extended.root_block_length_min = 16;
        let refresh = CmeMdpMbpIncremental::decode(
            message,
            CmeMdpChannel310BookProfile::new(),
            extended,
            SbeGroupLimits::new(4, 128).unwrap(),
        )
        .unwrap();
        assert_eq!(refresh.entries().count(), 1);
    }

    #[test]
    fn rejects_mbo_only_template_and_invalid_wire_values() {
        let message = SbeMessage::decode(
            &[32, 0, 47, 0, 1, 0, 13, 0, 0][..],
            BinaryByteOrder::LittleEndian,
        );
        assert!(message.is_ok());

        let mut bad_entry = entry(5_000, 7, 42, 11, 2, 1, 9, b'0');
        let error = decode_entry(
            0,
            &bad_entry,
            layout().entry(),
            BinaryByteOrder::LittleEndian,
        );
        assert!(matches!(
            error,
            Err(CmeMdpMbpEntryError::UnsupportedUpdateAction { value: 9 })
        ));
        bad_entry[25] = 0;
        bad_entry[26] = b'2';
        assert!(matches!(
            decode_entry(
                0,
                &bad_entry,
                layout().entry(),
                BinaryByteOrder::LittleEndian
            ),
            Err(CmeMdpMbpEntryError::UnsupportedEntryType { value: b'2' })
        ));
    }

    #[test]
    fn rejects_layout_fields_outside_declared_blocks() {
        let invalid = CmeMdpMbpIncrementalLayout::new(
            16,
            0,
            8,
            CmeMdpMbpEntryLayout::new(8, 0, 8, 12, 16, 20, 24, 25, 26),
        );
        assert!(matches!(
            invalid.entry().validate(8),
            Err(CmeMdpMbpDecodeError::FieldOutOfBounds {
                field: "size_offset",
                ..
            })
        ));
    }
}
