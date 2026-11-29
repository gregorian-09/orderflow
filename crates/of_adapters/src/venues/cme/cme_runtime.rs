//! Normalization from validated CME futures MBP rows to runtime events.
//!
//! Key declarations and helpers are `CmeMdpRuntimeTimestamps`, `CmeMdpRuntimeEventError`,
//! `append_cme_mdp_futures_book_snapshot_delta`,
//! `append_cme_mdp_futures_book_snapshot_delta_through_depth`, `validate_snapshot_pair`, plus
//! related private support code. The file is grouped under `crates/of_adapters/src/venues/cme`
//! beside `cme_buffered`, `cme_channel`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use crate::{
    BookUpdate, CmeMdpDecimalPriceScale, CmeMdpDecodedFuturesDefinitionWithPriceDisplay,
    CmeMdpInstrumentDirectoryEntry, CmeMdpMbpBookEntry, CmeMdpMbpBookKind, CmeMdpMbpEntryError,
    CmeMdpMbpSide, CmeMdpMbpUpdateAction, CmeMdpPriceDisplayFormat, CmeMdpPriceNormalizationError,
    RawEvent, SymbolId,
};
use of_core::{BookAction, Side};
use std::{error::Error, fmt, str};

/// Exchange and host receive times for one CME event, in the runtime's UTC
/// nanosecond epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRuntimeTimestamps {
    /// Exchange transaction time for the event.
    pub exchange_time_ns: u64,
    /// Host UTC time at packet ingress.
    pub receive_time_ns: u64,
}

/// Failure while converting an outright CME futures row into a runtime event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpRuntimeEventError {
    /// The decoded row, current definition, and symbol identity disagree.
    SecurityIdMismatch {
        /// SecurityID stored in the identity directory entry.
        identity_security_id: i32,
        /// SecurityID carried by the MBP row.
        entry_security_id: i32,
        /// SecurityID carried by the decoded futures definition.
        definition_security_id: i32,
    },
    /// The supplied futures definition is a deletion rather than active identity.
    DeletedDefinition,
    /// The snapshots do not represent the same ready instrument boundary.
    IncompatibleSnapshots,
    /// Implied depth is not the outright book consumed by the runtime event API.
    ImpliedBook,
    /// The supplied identity symbol is not valid UTF-8.
    InvalidSymbol,
    /// Allocating the owned runtime symbol failed.
    AllocationFailed,
    /// The CME quantity cannot be represented by the runtime event contract.
    QuantityOverflow,
    /// A populated CME book level has zero quantity.
    InvalidQuantity,
    /// The row's required fields or values are invalid.
    Entry(CmeMdpMbpEntryError),
    /// The price cannot be represented at the requested scale.
    Price(CmeMdpPriceNormalizationError),
}

impl fmt::Display for CmeMdpRuntimeEventError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SecurityIdMismatch {
                identity_security_id,
                entry_security_id,
                definition_security_id,
            } => write!(
                formatter,
                "CME row SecurityID {entry_security_id}, definition SecurityID {definition_security_id}, and identity SecurityID {identity_security_id} do not match"
            ),
            Self::DeletedDefinition => {
                formatter.write_str("CME futures definition is deleted")
            }
            Self::IncompatibleSnapshots => {
                formatter.write_str("CME snapshots do not share a ready instrument boundary")
            }
            Self::ImpliedBook => {
                formatter.write_str("CME implied depth cannot be published as outright runtime depth")
            }
            Self::InvalidSymbol => formatter.write_str("CME identity symbol is not valid UTF-8"),
            Self::AllocationFailed => formatter.write_str("CME runtime symbol allocation failed"),
            Self::QuantityOverflow => {
                formatter.write_str("CME book quantity exceeds the runtime event range")
            }
            Self::InvalidQuantity => formatter.write_str("CME book level has zero quantity"),
            Self::Entry(error) => write!(formatter, "CME MBP row cannot be normalized: {error}"),
            Self::Price(error) => write!(formatter, "CME MBP price cannot be normalized: {error}"),
        }
    }
}

impl Error for CmeMdpRuntimeEventError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Entry(error) => Some(error),
            Self::Price(error) => Some(error),
            Self::SecurityIdMismatch { .. }
            | Self::DeletedDefinition
            | Self::IncompatibleSnapshots
            | Self::ImpliedBook
            | Self::InvalidSymbol
            | Self::AllocationFailed
            | Self::QuantityOverflow
            | Self::InvalidQuantity => None,
        }
    }
}

/// Appends the changes between two ready CME futures books as runtime events.
///
/// The sessions must describe the same instrument and depth. Every populated
/// level is compared by side and price level; changed levels become upserts and
/// levels removed from the new snapshot become deletes. Sequence comes from the
/// new session's `RptSeq`; timestamps are supplied in the runtime's UTC
/// nanosecond epoch. Events are staged and validated before `out` is changed.
///
/// # Errors
/// Rejects unready or incompatible sessions, mismatched identities or deleted
/// definitions, unsupported price display formats, invalid symbols, quantity
/// overflow, price precision loss, and allocation failure. `out` is unchanged
/// for every error.
pub fn append_cme_mdp_futures_book_snapshot_delta<
    const SYMBOL_CAPACITY: usize,
    const CAPACITY: usize,
>(
    previous: &crate::CmeMdpMbpRecoverySession<CAPACITY>,
    current: &crate::CmeMdpMbpRecoverySession<CAPACITY>,
    identity: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    definition: CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'_>,
    scale: CmeMdpDecimalPriceScale,
    timestamps: CmeMdpRuntimeTimestamps,
    out: &mut Vec<RawEvent>,
) -> Result<usize, CmeMdpRuntimeEventError> {
    append_cme_mdp_futures_book_snapshot_delta_through_depth(
        previous,
        current,
        identity,
        definition,
        scale,
        timestamps,
        current.depth(),
        out,
    )
}

/// Appends changed CME futures levels up to the requested subscribed depth.
///
/// This has the same snapshot, identity, timestamp, and failure-atomicity
/// contract as [`append_cme_mdp_futures_book_snapshot_delta`], while allowing
/// an adapter to publish a shallower view of its retained book.
///
/// # Errors
/// Also rejects a zero requested depth or a depth beyond the retained sessions.
#[allow(
    clippy::too_many_arguments,
    reason = "depth is an explicit per-call subscription policy"
)]
pub fn append_cme_mdp_futures_book_snapshot_delta_through_depth<
    const SYMBOL_CAPACITY: usize,
    const CAPACITY: usize,
>(
    previous: &crate::CmeMdpMbpRecoverySession<CAPACITY>,
    current: &crate::CmeMdpMbpRecoverySession<CAPACITY>,
    identity: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    definition: CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'_>,
    scale: CmeMdpDecimalPriceScale,
    timestamps: CmeMdpRuntimeTimestamps,
    depth: usize,
    out: &mut Vec<RawEvent>,
) -> Result<usize, CmeMdpRuntimeEventError> {
    validate_snapshot_pair(previous, current, identity, definition)?;
    if depth == 0 || depth > current.depth() {
        return Err(CmeMdpRuntimeEventError::IncompatibleSnapshots);
    }

    let mut staged = Vec::new();
    let maximum = depth
        .checked_mul(2)
        .ok_or(CmeMdpRuntimeEventError::AllocationFailed)?;
    staged
        .try_reserve_exact(maximum)
        .map_err(|_| CmeMdpRuntimeEventError::AllocationFailed)?;

    let sequence = current
        .recovery()
        .last_rpt_seq()
        .ok_or(CmeMdpRuntimeEventError::IncompatibleSnapshots)?;
    for (side, previous_levels, current_levels) in [
        (
            CmeMdpMbpSide::Bid,
            previous.book().bids(),
            current.book().bids(),
        ),
        (
            CmeMdpMbpSide::Offer,
            previous.book().offers(),
            current.book().offers(),
        ),
    ] {
        for (index, (previous_level, current_level)) in previous_levels
            .iter()
            .zip(current_levels)
            .take(depth)
            .enumerate()
        {
            if previous_level == current_level {
                continue;
            }
            let level = u16::try_from(index + 1)
                .map_err(|_| CmeMdpRuntimeEventError::IncompatibleSnapshots)?;
            let value = current_level.or(*previous_level);
            let Some(value) = value else {
                continue;
            };
            let price = scale.normalize_globex_price(
                value.price,
                definition.definition.price.display_factor_mantissa,
            )?;
            let (action, size) = match current_level {
                Some(level) if level.quantity > 0 => (
                    BookAction::Upsert,
                    i64::try_from(level.quantity)
                        .map_err(|_| CmeMdpRuntimeEventError::QuantityOverflow)?,
                ),
                Some(_) => return Err(CmeMdpRuntimeEventError::InvalidQuantity),
                None => (BookAction::Delete, 0),
            };
            staged.push(RawEvent::Book(BookUpdate {
                symbol: runtime_symbol(identity)?,
                side: match side {
                    CmeMdpMbpSide::Bid => Side::Bid,
                    CmeMdpMbpSide::Offer => Side::Ask,
                },
                level,
                price,
                size,
                action,
                sequence: u64::from(sequence),
                ts_exchange_ns: timestamps.exchange_time_ns,
                ts_recv_ns: timestamps.receive_time_ns,
            }));
        }
    }

    out.try_reserve(staged.len())
        .map_err(|_| CmeMdpRuntimeEventError::AllocationFailed)?;
    let count = staged.len();
    out.append(&mut staged);
    Ok(count)
}

fn validate_snapshot_pair<const SYMBOL_CAPACITY: usize, const CAPACITY: usize>(
    previous: &crate::CmeMdpMbpRecoverySession<CAPACITY>,
    current: &crate::CmeMdpMbpRecoverySession<CAPACITY>,
    identity: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    definition: CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'_>,
) -> Result<(), CmeMdpRuntimeEventError> {
    let previous_sequence = previous.recovery().last_rpt_seq();
    let current_sequence = current.recovery().last_rpt_seq();
    let book_changed = previous.book().bids() != current.book().bids()
        || previous.book().offers() != current.book().offers();
    let definition_security_id = definition
        .definition
        .definition
        .decoded
        .definition
        .security_id;
    if !previous.is_ready()
        || !current.is_ready()
        || previous.security_id() != current.security_id()
        || previous.security_id() != identity.security_id()
        || current.security_id() != definition_security_id
        || previous.depth() != current.depth()
        || previous_sequence.is_none()
        || current_sequence
            .is_none_or(|sequence| previous_sequence.is_some_and(|previous| sequence < previous))
        || (book_changed && current_sequence == previous_sequence)
    {
        return Err(CmeMdpRuntimeEventError::IncompatibleSnapshots);
    }
    if matches!(
        definition.definition.definition.decoded.action,
        crate::CmeMdpInstrumentDefinitionAction::Delete
    ) {
        return Err(CmeMdpRuntimeEventError::DeletedDefinition);
    }
    match definition.definition.display_format {
        CmeMdpPriceDisplayFormat::NonFractional => Ok(()),
        CmeMdpPriceDisplayFormat::Fractional => {
            Err(CmeMdpPriceNormalizationError::FractionalProduct.into())
        }
        CmeMdpPriceDisplayFormat::Unknown => {
            Err(CmeMdpPriceNormalizationError::UnknownDisplayFormat.into())
        }
    }
}

fn runtime_symbol<const SYMBOL_CAPACITY: usize>(
    identity: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
) -> Result<SymbolId, CmeMdpRuntimeEventError> {
    let symbol_text =
        str::from_utf8(identity.symbol()).map_err(|_| CmeMdpRuntimeEventError::InvalidSymbol)?;
    Ok(SymbolId {
        venue: try_copy_string("CME")?,
        symbol: try_copy_string(symbol_text)?,
    })
}

impl From<CmeMdpMbpEntryError> for CmeMdpRuntimeEventError {
    fn from(error: CmeMdpMbpEntryError) -> Self {
        Self::Entry(error)
    }
}

impl From<CmeMdpPriceNormalizationError> for CmeMdpRuntimeEventError {
    fn from(error: CmeMdpPriceNormalizationError) -> Self {
        Self::Price(error)
    }
}

/// Converts one validated outright futures MBP row to the existing runtime event.
///
/// `definition` must be the current definition for `identity`, and `scale` must
/// come from an established non-fractional decimal display profile. The CME
/// row's RptSeq becomes the runtime sequence. `receive_time_ns` is supplied by
/// the caller in the runtime's exchange timestamp epoch and unit.
///
/// # Errors
/// Rejects implied rows, mismatched SecurityIDs, unsupported display formats,
/// invalid row fields, precision loss, invalid symbols, and allocation failure.
pub fn normalize_cme_mdp_futures_book_entry<const SYMBOL_CAPACITY: usize>(
    entry: CmeMdpMbpBookEntry,
    identity: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    definition: CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'_>,
    scale: CmeMdpDecimalPriceScale,
    exchange_time_ns: u64,
    receive_time_ns: u64,
) -> Result<RawEvent, CmeMdpRuntimeEventError> {
    if entry.book_kind != CmeMdpMbpBookKind::Outright {
        return Err(CmeMdpRuntimeEventError::ImpliedBook);
    }

    let definition_security_id = definition
        .definition
        .definition
        .decoded
        .definition
        .security_id;
    if entry.entry.security_id != identity.security_id()
        || definition_security_id != identity.security_id()
    {
        return Err(CmeMdpRuntimeEventError::SecurityIdMismatch {
            identity_security_id: identity.security_id(),
            entry_security_id: entry.entry.security_id,
            definition_security_id,
        });
    }
    if matches!(
        definition.definition.definition.decoded.action,
        crate::CmeMdpInstrumentDefinitionAction::Delete
    ) {
        return Err(CmeMdpRuntimeEventError::DeletedDefinition);
    }

    match definition.definition.display_format {
        CmeMdpPriceDisplayFormat::NonFractional => {}
        CmeMdpPriceDisplayFormat::Fractional => {
            return Err(CmeMdpPriceNormalizationError::FractionalProduct.into());
        }
        CmeMdpPriceDisplayFormat::Unknown => {
            return Err(CmeMdpPriceNormalizationError::UnknownDisplayFormat.into());
        }
    }

    let update = entry.entry.into_update()?;
    let price = scale.normalize_globex_price(
        update.value.price,
        definition.definition.price.display_factor_mantissa,
    )?;
    let symbol_text =
        str::from_utf8(identity.symbol()).map_err(|_| CmeMdpRuntimeEventError::InvalidSymbol)?;
    let symbol = try_copy_string(symbol_text)?;
    let venue = try_copy_string("CME")?;
    let size = match update.action {
        CmeMdpMbpUpdateAction::Delete => 0,
        CmeMdpMbpUpdateAction::New
        | CmeMdpMbpUpdateAction::Change
        | CmeMdpMbpUpdateAction::Overlay => update.value.quantity as i64,
    };

    Ok(RawEvent::Book(BookUpdate {
        symbol: SymbolId { venue, symbol },
        side: match update.side {
            CmeMdpMbpSide::Bid => Side::Bid,
            CmeMdpMbpSide::Offer => Side::Ask,
        },
        level: u16::from(entry.entry.price_level),
        price,
        size,
        action: match update.action {
            CmeMdpMbpUpdateAction::Delete => BookAction::Delete,
            CmeMdpMbpUpdateAction::New
            | CmeMdpMbpUpdateAction::Change
            | CmeMdpMbpUpdateAction::Overlay => BookAction::Upsert,
        },
        sequence: u64::from(entry.entry.rpt_seq),
        ts_exchange_ns: exchange_time_ns,
        ts_recv_ns: receive_time_ns,
    }))
}

fn try_copy_string(value: &str) -> Result<String, CmeMdpRuntimeEventError> {
    let mut owned = String::new();
    owned
        .try_reserve_exact(value.len())
        .map_err(|_| CmeMdpRuntimeEventError::AllocationFailed)?;
    owned.push_str(value);
    Ok(owned)
}
