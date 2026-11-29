//! Bounded schema-13 decoder for CME channel-310 template 46.
//!
//! Key declarations and helpers are `ROOT_BLOCK_LENGTH`, `MBO_ENTRY_BLOCK_LENGTH`,
//! `MBO_DIMENSION_LENGTH`, `MBO_REFERENCE_CAPACITY`, `MboReference`, plus related private support
//! code. The file is grouped under `crates/of_adapters/src/venues/cme/cme_match_event` beside
//! `application`, `contracts`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::{CmeMdpMatchEventApplication, CmeMdpMatchEventError};
use crate::{
    BinaryByteOrder, ByteCursor, CmeMdpBufferedError, CmeMdpChannel310BookProfile, CmeMdpMboUpdate,
    CmeMdpMboUpdateAction, CmeMdpMbpBookKind, CmeMdpMbpEntryLayout, CmeMdpMbpIncremental,
    CmeMdpMbpIncrementalLayout, CmeMdpMbpNullValues, CmeMdpMbpSide, SbeDecodeError,
    SbeGroupCountWidth, SbeGroupLimits, SbeMessage,
};

const ROOT_BLOCK_LENGTH: u16 = 11;
const MBO_ENTRY_BLOCK_LENGTH: u16 = 24;
const MBO_DIMENSION_LENGTH: usize = 8;
const MBO_REFERENCE_CAPACITY: usize = u8::MAX as usize;

#[derive(Clone, Copy)]
struct MboReference {
    security_id: i32,
    side: CmeMdpMbpSide,
    price: Option<i64>,
}

#[derive(Clone, Copy)]
struct MboRow {
    order_id: u64,
    priority: Option<u64>,
    display_quantity: Option<i32>,
    reference_id: Option<u8>,
    action: CmeMdpMboUpdateAction,
}

/// Decodes a CME channel-310 schema-13 template-46 message into private event staging.
///
/// The profile and offsets are pinned to CME's production template 46 in
/// `templates_FixBinary.xml` schema version 13. MBP bid/offer updates are
/// applied to the event candidate. The following aligned MBO group is bounded
/// and its supported fields are validated and applied when the owner has an
/// MBO baseline. Without one, updates are counted but order state is not retained.
/// Implied `E`/`F` rows use the separate two-level implied book in each recovery
/// session and require its trusted baseline. Unsupported MBP entry types,
/// MBO actions, truncated fields, and trailing bytes fail closed. This decoder
/// does not authenticate the schema artifact or prove deployment provenance.
///
/// # Errors
/// Rejects a non-template-46 header, malformed MBP/MBO groups, unsupported
/// entry semantics, invalid registered-instrument updates, and resource limits.
pub fn decode_cme_channel_310_template_46<const CAPACITY: usize>(
    message: SbeMessage<'_>,
    application: &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
    limits: SbeGroupLimits,
) -> Result<(), CmeMdpMatchEventError> {
    let result = decode_template_46(message, application, limits);
    if let Err(error) = result {
        application.reject(error);
    }
    result
}

fn decode_template_46<const CAPACITY: usize>(
    message: SbeMessage<'_>,
    application: &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
    limits: SbeGroupLimits,
) -> Result<(), CmeMdpMatchEventError> {
    let mbp_layout = CmeMdpMbpEntryLayout::new(32, 0, 8, 12, 16, 20, 24, 25, 26)
        .with_null_values(CmeMdpMbpNullValues::new(i64::MAX, i32::MAX));
    let layout = CmeMdpMbpIncrementalLayout::new(ROOT_BLOCK_LENGTH, 0, 8, mbp_layout);
    let refresh = CmeMdpMbpIncremental::decode_with_count_width(
        message,
        CmeMdpChannel310BookProfile::new(),
        layout,
        limits,
        SbeGroupCountWidth::U8,
    )
    .map_err(CmeMdpBufferedError::from)?;

    let mut references = [None; MBO_REFERENCE_CAPACITY];
    for decoded in refresh.entries_with_book_kind() {
        let decoded = decoded.map_err(CmeMdpBufferedError::from)?;
        let entry = decoded.entry;
        if decoded.book_kind == CmeMdpMbpBookKind::Outright && entry.index < references.len() {
            references[entry.index] = Some(MboReference {
                security_id: entry.security_id,
                side: entry.side,
                price: entry.price,
            });
        }
        match decoded.book_kind {
            CmeMdpMbpBookKind::Outright => {
                application.observe_entry(entry, refresh.transact_time_ns())?;
            }
            CmeMdpMbpBookKind::Implied => {
                application.observe_implied_entry(entry, refresh.transact_time_ns())?;
            }
        }
    }

    validate_mbo_group(refresh.trailing_bytes(), limits, application, &references)
}

fn validate_mbo_group<const CAPACITY: usize>(
    bytes: &[u8],
    limits: SbeGroupLimits,
    application: &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
    references: &[Option<MboReference>; MBO_REFERENCE_CAPACITY],
) -> Result<(), CmeMdpMatchEventError> {
    let mut cursor = ByteCursor::new(bytes);
    let block_length = usize::from(
        cursor
            .read_u16(BinaryByteOrder::LittleEndian)
            .map_err(SbeDecodeError::from)?,
    );
    cursor
        .read_bytes(MBO_DIMENSION_LENGTH - 3)
        .map_err(SbeDecodeError::from)?;
    let count = usize::from(cursor.read_u8().map_err(SbeDecodeError::from)?);
    if block_length < usize::from(MBO_ENTRY_BLOCK_LENGTH) {
        return Err(SbeDecodeError::BlockLengthBelowMinimum {
            declared: block_length,
            minimum: usize::from(MBO_ENTRY_BLOCK_LENGTH),
        }
        .into());
    }
    if count > limits.max_entries() {
        return Err(SbeDecodeError::GroupLimitExceeded {
            count,
            block_length,
            max_entries: limits.max_entries(),
            max_total_bytes: limits.max_total_bytes(),
        }
        .into());
    }
    let total_bytes =
        count
            .checked_mul(block_length)
            .ok_or(SbeDecodeError::GroupLengthOverflow {
                count,
                block_length,
            })?;
    if total_bytes > limits.max_total_bytes() {
        return Err(SbeDecodeError::GroupLimitExceeded {
            count,
            block_length,
            max_entries: limits.max_entries(),
            max_total_bytes: limits.max_total_bytes(),
        }
        .into());
    }
    let entries = cursor
        .read_bytes(total_bytes)
        .map_err(SbeDecodeError::from)?;
    if !cursor.is_empty() {
        return Err(CmeMdpBufferedError::ProtocolRejected(
            "trailing bytes after template-46 MBO group",
        )
        .into());
    }
    for bytes in entries.chunks_exact(block_length) {
        let row = decode_mbo_entry(bytes)?;
        if application.has_mbo_state() {
            let existing = application.find_mbo_order(row.order_id);
            let reference = match row.reference_id {
                Some(index) => references
                    .get(usize::from(index))
                    .copied()
                    .flatten()
                    .ok_or_else(|| {
                        CmeMdpMatchEventError::from(CmeMdpBufferedError::ProtocolRejected(
                            "MBO reference ID does not identify an MBP row",
                        ))
                    })?,
                None => {
                    let existing = existing.ok_or_else(|| {
                        CmeMdpMatchEventError::from(CmeMdpBufferedError::ProtocolRejected(
                            "MBO row without a reference has no retained order",
                        ))
                    })?;
                    MboReference {
                        security_id: existing.security_id,
                        side: existing.side,
                        price: Some(existing.price),
                    }
                }
            };
            let price = reference
                .price
                .or_else(|| {
                    existing
                        .filter(|order| order.security_id == reference.security_id)
                        .map(|order| order.price)
                })
                .ok_or_else(|| {
                    CmeMdpMatchEventError::from(CmeMdpBufferedError::ProtocolRejected(
                        "MBO row has no usable referenced or retained price",
                    ))
                })?;
            application.observe_mbo_order_update(CmeMdpMboUpdate {
                security_id: reference.security_id,
                order_id: row.order_id,
                priority: row.priority,
                display_quantity: row.display_quantity,
                side: reference.side,
                price,
                action: row.action,
            })?;
        } else {
            if let Some(index) = row.reference_id {
                if references
                    .get(usize::from(index))
                    .is_none_or(Option::is_none)
                {
                    return Err(CmeMdpMatchEventError::from(
                        CmeMdpBufferedError::ProtocolRejected(
                            "MBO reference ID does not identify an MBP row",
                        ),
                    ));
                }
            }
            application.observe_mbo_update()?;
        }
    }
    Ok(())
}

fn decode_mbo_entry(bytes: &[u8]) -> Result<MboRow, CmeMdpMatchEventError> {
    let order = BinaryByteOrder::LittleEndian;
    let mut cursor = ByteCursor::new(bytes);
    // Reading these fields checks every schema-defined entry boundary. Nulls
    // are legal for the nullable fields and need no state conversion here.
    let order_id = cursor.read_u64(order).map_err(SbeDecodeError::from)?;
    let priority = cursor.read_u64(order).map_err(SbeDecodeError::from)?;
    let display_quantity = cursor.read_i32(order).map_err(SbeDecodeError::from)?;
    let reference_id = cursor.read_u8().map_err(SbeDecodeError::from)?;
    let action = cursor.read_u8().map_err(SbeDecodeError::from)?;
    let action = CmeMdpMboUpdateAction::from_wire(action)
        .ok_or(CmeMdpMatchEventError::UnsupportedMboAction(action))?;
    Ok(MboRow {
        order_id,
        priority: (priority != u64::MAX).then_some(priority),
        display_quantity: (display_quantity != i32::MIN).then_some(display_quantity),
        reference_id: (reference_id != u8::MAX).then_some(reference_id),
        action,
    })
}
