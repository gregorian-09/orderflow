//! Normalization from validated CME futures MBP rows to runtime events.

use crate::{
    BookUpdate, CmeMdpDecimalPriceScale, CmeMdpDecodedFuturesDefinitionWithPriceDisplay,
    CmeMdpInstrumentDirectoryEntry, CmeMdpMbpBookEntry, CmeMdpMbpBookKind, CmeMdpMbpEntryError,
    CmeMdpMbpSide, CmeMdpMbpUpdateAction, CmeMdpPriceDisplayFormat, CmeMdpPriceNormalizationError,
    RawEvent, SymbolId,
};
use of_core::{BookAction, Side};
use std::{error::Error, fmt, str};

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
    /// Implied depth is not the outright book consumed by the runtime event API.
    ImpliedBook,
    /// The supplied identity symbol is not valid UTF-8.
    InvalidSymbol,
    /// Allocating the owned runtime symbol failed.
    AllocationFailed,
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
            Self::ImpliedBook => {
                formatter.write_str("CME implied depth cannot be published as outright runtime depth")
            }
            Self::InvalidSymbol => formatter.write_str("CME identity symbol is not valid UTF-8"),
            Self::AllocationFailed => formatter.write_str("CME runtime symbol allocation failed"),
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
            | Self::ImpliedBook
            | Self::InvalidSymbol
            | Self::AllocationFailed => None,
        }
    }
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
