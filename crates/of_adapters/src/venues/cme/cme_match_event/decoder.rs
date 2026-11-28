//! Bounded schema-13 decoder for CME channel-310 template 46.

use super::{CmeMdpMatchEventApplication, CmeMdpMatchEventError};
use crate::{
    BinaryByteOrder, ByteCursor, CmeMdpBufferedError, CmeMdpChannel310BookProfile,
    CmeMdpMbpEntryLayout, CmeMdpMbpIncremental, CmeMdpMbpIncrementalLayout, CmeMdpMbpNullValues,
    SbeDecodeError, SbeGroupCountWidth, SbeGroupLimits, SbeMessage,
};

const ROOT_BLOCK_LENGTH: u16 = 11;
const MBO_ENTRY_BLOCK_LENGTH: u16 = 24;
const MBO_DIMENSION_LENGTH: usize = 8;

/// Decodes a CME channel-310 schema-13 template-46 message into private event staging.
///
/// The profile and offsets are pinned to CME's production template 46 in
/// `templates_FixBinary.xml` schema version 13. MBP bid/offer updates are
/// applied to the event candidate. The following aligned MBO group is bounded
/// and its supported fields are validated, but its order-level state is not
/// represented by the MBP recovery sessions. Unsupported MBP entry types,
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

    for entry in refresh.entries() {
        let entry = entry.map_err(CmeMdpBufferedError::from)?;
        application.observe_entry(entry, refresh.transact_time_ns())?;
    }

    validate_mbo_group(refresh.trailing_bytes(), limits, application)
}

fn validate_mbo_group<const CAPACITY: usize>(
    bytes: &[u8],
    limits: SbeGroupLimits,
    application: &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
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
        validate_mbo_entry(bytes)?;
        application.observe_mbo_update()?;
    }
    Ok(())
}

fn validate_mbo_entry(bytes: &[u8]) -> Result<(), CmeMdpMatchEventError> {
    let order = BinaryByteOrder::LittleEndian;
    let mut cursor = ByteCursor::new(bytes);
    // Reading these fields checks every schema-defined entry boundary. Nulls
    // are legal for the nullable fields and need no state conversion here.
    let _order_id = cursor.read_u64(order).map_err(SbeDecodeError::from)?;
    let _priority = cursor.read_u64(order).map_err(SbeDecodeError::from)?;
    let _display_quantity = cursor.read_i32(order).map_err(SbeDecodeError::from)?;
    let _reference_id = cursor.read_u8().map_err(SbeDecodeError::from)?;
    match cursor.read_u8().map_err(SbeDecodeError::from)? {
        0..=2 => Ok(()),
        action => Err(CmeMdpMatchEventError::UnsupportedMboAction(action)),
    }
}
