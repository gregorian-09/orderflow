//! Schema-13 CME Security Definition wire templates and bounded group decoding.
//!
//! Key declarations and helpers are `CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID`,
//! `CME_MDP_OPTION_DEFINITION_TEMPLATE_ID`, `CME_MDP_SPREAD_DEFINITION_TEMPLATE_ID`,
//! `CME_MDP_FIXED_INCOME_DEFINITION_TEMPLATE_ID`, `CME_MDP_REPO_DEFINITION_TEMPLATE_ID`, plus
//! related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_instrument_definition` beside `contracts`, `pricing`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::{
    BinaryDecodeError, ByteCursor, SbeDecodeError, SbeGroupCountWidth, SbeGroupLimits, SbeMessage,
    SbeRepeatingGroup, CME_MDP_BYTE_ORDER, CME_MDP_CHANNEL_310_SCHEMA_VERSION,
    CME_MDP_CORE_SCHEMA_ID,
};
use std::{error::Error, fmt};

/// CME channel-310 futures Security Definition template in schema version 13.
pub const CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID: u16 = 54;
/// CME options Security Definition template in schema version 13.
pub const CME_MDP_OPTION_DEFINITION_TEMPLATE_ID: u16 = 55;
/// CME spread Security Definition template in schema version 13.
pub const CME_MDP_SPREAD_DEFINITION_TEMPLATE_ID: u16 = 56;
/// CME fixed-income Security Definition template in schema version 13.
pub const CME_MDP_FIXED_INCOME_DEFINITION_TEMPLATE_ID: u16 = 57;
/// CME repo Security Definition template in schema version 13.
pub const CME_MDP_REPO_DEFINITION_TEMPLATE_ID: u16 = 58;
/// CME FX Security Definition template in schema version 13.
pub const CME_MDP_FX_DEFINITION_TEMPLATE_ID: u16 = 63;

const FUTURES_DEFINITION_BLOCK_LEN: usize = 224;
const MAX_DEFINITION_GROUP_ENTRIES: usize = 4096;
const MAX_DEFINITION_GROUP_BYTES: usize = 262_144;

/// Failure while decoding a CME definition template into the runtime contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionDecodeError {
    /// The message does not match the pinned schema/template identity.
    WrongProfile,
    /// The root or one of its repeating groups is structurally invalid.
    Sbe(SbeDecodeError),
    /// A schema-defined repeating group is shorter than its version-13 layout.
    GroupBlockTooShort {
        /// Block length carried by the definition group.
        declared: usize,
        /// Minimum block length required by the pinned schema.
        minimum: usize,
    },
    /// Bytes remain after the complete template 54 group sequence.
    TrailingBytes {
        /// Unconsumed bytes after the complete definition group sequence.
        remaining: usize,
    },
    /// The message does not carry a supported add, modify, or delete action.
    InvalidAction,
    /// The futures definition does not advertise a positive GBX market depth.
    MissingGbxDepth,
    /// The decoded scalar fields violate the runtime definition contract.
    InvalidDefinition(CmeMdpInstrumentDefinitionError),
}

impl fmt::Display for CmeMdpInstrumentDefinitionDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongProfile => {
                formatter.write_str("CME definition does not match the selected schema-13 template")
            }
            Self::Sbe(error) => write!(formatter, "CME definition decode failed: {error}"),
            Self::GroupBlockTooShort { declared, minimum } => write!(
                formatter,
                "CME template 54 group block is {declared} bytes; at least {minimum} are required"
            ),
            Self::TrailingBytes { remaining } => {
                write!(formatter, "CME template 54 has {remaining} trailing bytes")
            }
            Self::InvalidAction => {
                formatter.write_str("CME template 54 has an invalid SecurityUpdateAction")
            }
            Self::MissingGbxDepth => {
                formatter.write_str("CME template 54 has no positive GBX market depth")
            }
            Self::InvalidDefinition(error) => {
                write!(formatter, "CME template 54 definition is invalid: {error}")
            }
        }
    }
}

impl Error for CmeMdpInstrumentDefinitionDecodeError {}

impl From<SbeDecodeError> for CmeMdpInstrumentDefinitionDecodeError {
    fn from(error: SbeDecodeError) -> Self {
        Self::Sbe(error)
    }
}

impl From<BinaryDecodeError> for CmeMdpInstrumentDefinitionDecodeError {
    fn from(error: BinaryDecodeError) -> Self {
        Self::Sbe(SbeDecodeError::Binary(error))
    }
}

/// Decodes one exact channel-310 version-13 futures Security Definition.
///
/// The decoder reads the template 54 fields used by the runtime and locates
/// `MarketDepth` only in the `GBX` feed-type entry. All four repeating groups
/// are bounds-checked; unrelated reference-data fields remain borrowed input.
///
/// # Errors
/// Rejects a different schema/template, truncated or oversized groups,
/// unsupported actions, absent GBX depth, and invalid runtime fields.
pub fn decode_cme_mdp_futures_definition(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinition, CmeMdpInstrumentDefinitionDecodeError> {
    decode_cme_mdp_futures_definition_with_symbol(message).map(|decoded| decoded.decoded)
}

/// Decodes template 54 and preserves its tag 55 symbol as a borrowed slice.
///
/// Use this entry point when applying the result to a
/// [`crate::CmeMdpInstrumentDirectory`]. The returned symbol borrows the message
/// buffer, so the directory copies it into its configured fixed-capacity
/// storage during application.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_futures_definition`].
pub fn decode_cme_mdp_futures_definition_with_symbol(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol(
        message,
        CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID,
        FUTURES_DEFINITION_BLOCK_LEN,
        5,
        &[],
    )
}

/// Decodes one exact schema-13 CME options Security Definition.
///
/// The scalar runtime fields and borrowed symbol follow the existing
/// `CmeMdpInstrumentDefinition` contract. The two option-specific trailing
/// groups (underlyings and related instruments) are bounds-checked before the
/// result is returned; their richer relationships are not stored by that
/// scalar contract.
///
/// # Errors
/// Rejects a different schema/template, truncated or oversized groups,
/// unsupported actions, absent GBX depth, and invalid runtime fields.
pub fn decode_cme_mdp_option_definition(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinition, CmeMdpInstrumentDefinitionDecodeError> {
    decode_cme_mdp_option_definition_with_symbol(message).map(|decoded| decoded.decoded)
}

/// Decodes template 55 and preserves its tag 55 symbol as a borrowed slice.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_option_definition`].
pub fn decode_cme_mdp_option_definition_with_symbol(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol(
        message,
        CME_MDP_OPTION_DEFINITION_TEMPLATE_ID,
        221,
        5,
        &[24, 24],
    )
}

/// Decodes template 55 and preserves its typed, borrowed underlying rows.
///
/// Tag 305 `UnderlyingSecurityIDSource` is the schema constant 8, so each
/// repeating-group row stores the four-byte tag 309 ID followed by the
/// fixed-width tag 311 symbol. The existing scalar and symbol entry points
/// remain available when the caller does not need these relationships.
///
/// # Errors
/// Returns the same profile and definition errors as
/// [`decode_cme_mdp_option_definition`], including malformed underlying or
/// related-instrument group dimensions.
pub fn decode_cme_mdp_option_definition_with_underlyings(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedOptionDefinitionWithUnderlyings<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    let definition = decode_cme_mdp_option_definition_with_symbol(message)?;
    let mut groups = ByteCursor::new(message.extension_body()?);
    skip_definition_group(&mut groups, 9)?; // NoEvents
    skip_definition_group(&mut groups, 4)?; // NoMDFeedTypes
    skip_definition_group(&mut groups, 4)?; // NoInstAttrib
    skip_definition_group(&mut groups, 5)?; // NoLotTypeRules
    let underlyings = decode_definition_group(&mut groups, 24)?; // NoUnderlyings
    Ok(CmeMdpDecodedOptionDefinitionWithUnderlyings {
        definition,
        underlyings: CmeMdpOptionUnderlyings {
            entries: underlyings,
        },
    })
}

/// Decodes template 56 and preserves its typed spread legs.
///
/// The schema encodes tag 603 `LegSecurityIDSource` as constant 8, so each
/// 18-byte leg row contains the ID, side, ratio, optional Decimal9 price, and
/// optional Decimal32 option delta. Null numeric values remain `None`.
///
/// # Errors
/// Returns the same profile and definition errors as
/// [`decode_cme_mdp_spread_definition`], including malformed leg dimensions.
pub fn decode_cme_mdp_spread_definition_with_legs(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedSpreadDefinitionWithLegs<'_>, CmeMdpInstrumentDefinitionDecodeError> {
    let definition = decode_cme_mdp_spread_definition_with_symbol(message)?;
    let mut groups = ByteCursor::new(message.extension_body()?);
    skip_definition_group(&mut groups, 9)?; // NoEvents
    skip_definition_group(&mut groups, 4)?; // NoMDFeedTypes
    skip_definition_group(&mut groups, 4)?; // NoInstAttrib
    skip_definition_group(&mut groups, 5)?; // NoLotTypeRules
    let legs = decode_definition_group(&mut groups, 18)?; // NoLegs
    Ok(CmeMdpDecodedSpreadDefinitionWithLegs {
        definition,
        legs: CmeMdpSpreadLegs { entries: legs },
    })
}

/// Decodes template 58 and preserves related repo instrument references.
///
/// The schema encodes tag 1651 `RelatedSecurityIDSource` as a constant, leaving
/// a 32-byte row containing the related ID, fixed-width symbol, and optional
/// GUID. The underlying and broken-date groups are still fully validated.
///
/// # Errors
/// Returns the same profile and definition errors as
/// [`decode_cme_mdp_repo_definition`], including malformed trailing groups.
pub fn decode_cme_mdp_repo_definition_with_related_instruments(
    message: SbeMessage<'_>,
) -> Result<
    CmeMdpDecodedRepoDefinitionWithRelatedInstruments<'_>,
    CmeMdpInstrumentDefinitionDecodeError,
> {
    let definition = decode_cme_mdp_repo_definition_with_symbol(message)?;
    let (related_instruments, _) = decode_repo_relationship_groups(message)?;
    Ok(CmeMdpDecodedRepoDefinitionWithRelatedInstruments {
        definition,
        related_instruments: CmeMdpRepoRelatedInstruments {
            entries: related_instruments,
        },
    })
}

/// Decodes template 58 and preserves its repo collateral instruments.
///
/// Each schema-13 collateral row is validated before a borrowed view is
/// returned. The view includes the fixed-width identifiers and names plus the
/// optional security ID, lifetime, maturity, and GUID values.
///
/// # Errors
/// Returns the same profile and definition errors as
/// [`decode_cme_mdp_repo_definition`], including malformed trailing groups.
pub fn decode_cme_mdp_repo_definition_with_underlyings(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedRepoDefinitionWithUnderlyings<'_>, CmeMdpInstrumentDefinitionDecodeError> {
    let definition = decode_cme_mdp_repo_definition_with_symbol(message)?;
    let underlyings = decode_repo_underlyings(message)?;
    Ok(CmeMdpDecodedRepoDefinitionWithUnderlyings {
        definition,
        underlyings: CmeMdpRepoUnderlyings {
            entries: underlyings,
        },
    })
}

/// Decodes template 58 and preserves related repo instruments and broken dates.
///
/// The underlying, related-instrument, and broken-date groups are all validated
/// before either borrowed view is returned. Broken dates retain the wire date
/// values as days since the Unix epoch.
///
/// # Errors
/// Returns the same profile and definition errors as
/// [`decode_cme_mdp_repo_definition`], including malformed trailing groups.
pub fn decode_cme_mdp_repo_definition_with_relationships(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedRepoDefinitionWithRelationships<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    let definition = decode_cme_mdp_repo_definition_with_symbol(message)?;
    let (related_instruments, broken_dates) = decode_repo_relationship_groups(message)?;
    Ok(CmeMdpDecodedRepoDefinitionWithRelationships {
        definition,
        related_instruments: CmeMdpRepoRelatedInstruments {
            entries: related_instruments,
        },
        broken_dates: CmeMdpRepoBrokenDates {
            entries: broken_dates,
        },
    })
}

fn decode_repo_relationship_groups(
    message: SbeMessage<'_>,
) -> Result<(SbeRepeatingGroup<'_>, SbeRepeatingGroup<'_>), CmeMdpInstrumentDefinitionDecodeError> {
    let (_, related_instruments, broken_dates) = decode_repo_groups(message)?;
    Ok((related_instruments, broken_dates))
}

fn decode_repo_underlyings(
    message: SbeMessage<'_>,
) -> Result<SbeRepeatingGroup<'_>, CmeMdpInstrumentDefinitionDecodeError> {
    let (underlyings, _, _) = decode_repo_groups(message)?;
    Ok(underlyings)
}

fn decode_repo_groups(
    message: SbeMessage<'_>,
) -> Result<
    (
        SbeRepeatingGroup<'_>,
        SbeRepeatingGroup<'_>,
        SbeRepeatingGroup<'_>,
    ),
    CmeMdpInstrumentDefinitionDecodeError,
> {
    let mut groups = ByteCursor::new(message.extension_body()?);
    skip_definition_group(&mut groups, 9)?; // NoEvents
    skip_definition_group(&mut groups, 4)?; // NoMDFeedTypes
    skip_definition_group(&mut groups, 4)?; // NoInstAttrib
    skip_definition_group(&mut groups, 5)?; // NoLotTypeRules
    let underlyings = decode_definition_group(&mut groups, 118)?;
    let related_instruments = decode_definition_group(&mut groups, 32)?;
    let broken_dates = decode_definition_group(&mut groups, 16)?;
    if !groups.is_empty() {
        return Err(CmeMdpInstrumentDefinitionDecodeError::TrailingBytes {
            remaining: groups.remaining(),
        });
    }
    Ok((underlyings, related_instruments, broken_dates))
}

/// Decodes one exact schema-13 CME spread Security Definition.
///
/// The scalar runtime fields and borrowed symbol follow the existing
/// `CmeMdpInstrumentDefinition` contract. The spread's leg group is
/// bounds-checked before the result is returned; leg relationships are not
/// stored by that scalar contract.
///
/// # Errors
/// Rejects a different schema/template, truncated or oversized groups,
/// unsupported actions, absent GBX depth, and invalid runtime fields.
pub fn decode_cme_mdp_spread_definition(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinition, CmeMdpInstrumentDefinitionDecodeError> {
    decode_cme_mdp_spread_definition_with_symbol(message).map(|decoded| decoded.decoded)
}

/// Decodes template 56 and preserves its tag 55 symbol as a borrowed slice.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_spread_definition`].
pub fn decode_cme_mdp_spread_definition_with_symbol(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol(
        message,
        CME_MDP_SPREAD_DEFINITION_TEMPLATE_ID,
        255,
        5,
        &[18],
    )
}

/// Decodes one exact schema-13 CME fixed-income Security Definition.
///
/// The scalar runtime fields and borrowed symbol follow the existing
/// `CmeMdpInstrumentDefinition` contract. The template's event, feed,
/// instrument-attribute and lot-rule groups are bounds-checked; fields outside
/// that scalar contract are not retained.
///
/// # Errors
/// Rejects a different schema/template, truncated or oversized groups,
/// unsupported actions, absent GBX depth, and invalid runtime fields.
pub fn decode_cme_mdp_fixed_income_definition(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinition, CmeMdpInstrumentDefinitionDecodeError> {
    decode_cme_mdp_fixed_income_definition_with_symbol(message).map(|decoded| decoded.decoded)
}

/// Decodes template 57 and preserves its tag 55 symbol as a borrowed slice.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_fixed_income_definition`].
pub fn decode_cme_mdp_fixed_income_definition_with_symbol(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol(
        message,
        CME_MDP_FIXED_INCOME_DEFINITION_TEMPLATE_ID,
        338,
        5,
        &[],
    )
}

/// Decodes one exact schema-13 CME repo Security Definition.
///
/// The scalar runtime fields and borrowed symbol follow the existing
/// `CmeMdpInstrumentDefinition` contract. Underlying, related-instrument and
/// broken-date groups are bounds-checked but their richer relationships are
/// not retained by that scalar contract.
///
/// # Errors
/// Rejects a different schema/template, truncated or oversized groups,
/// unsupported actions, absent GBX depth, and invalid runtime fields.
pub fn decode_cme_mdp_repo_definition(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinition, CmeMdpInstrumentDefinitionDecodeError> {
    decode_cme_mdp_repo_definition_with_symbol(message).map(|decoded| decoded.decoded)
}

/// Decodes template 58 and preserves its tag 55 symbol as a borrowed slice.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_repo_definition`].
pub fn decode_cme_mdp_repo_definition_with_symbol(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol(
        message,
        CME_MDP_REPO_DEFINITION_TEMPLATE_ID,
        276,
        5,
        &[118, 32, 16],
    )
}

/// Decodes one exact schema-13 CME FX Security Definition (template 63).
///
/// This scalar entry point leaves the product-specific trading-session
/// schedule available only through [`decode_cme_mdp_fx_definition_with_sessions`].
///
/// # Errors
/// Rejects a different schema/template, truncated or oversized groups,
/// unsupported actions, absent GBX depth, and invalid runtime fields.
pub fn decode_cme_mdp_fx_definition(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinition, CmeMdpInstrumentDefinitionDecodeError> {
    decode_cme_mdp_fx_definition_with_symbol(message).map(|decoded| decoded.decoded)
}

/// Decodes template 63 and preserves its tag 55 symbol as a borrowed slice.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_fx_definition`].
pub fn decode_cme_mdp_fx_definition_with_symbol(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol(message, CME_MDP_FX_DEFINITION_TEMPLATE_ID, 337, 9, &[18])
}

/// Decodes template 63 and preserves its typed, borrowed trading-session rows.
///
/// Session rows and the symbol borrow the input message. No allocation is
/// performed, and the scalar entry points remain available for callers that
/// need only runtime book metadata.
///
/// # Errors
/// Returns the same profile, structure, action, depth, or field errors as
/// [`decode_cme_mdp_fx_definition`].
pub fn decode_cme_mdp_fx_definition_with_sessions(
    message: SbeMessage<'_>,
) -> Result<
    CmeMdpDecodedFxInstrumentDefinitionWithSessions<'_>,
    CmeMdpInstrumentDefinitionDecodeError,
> {
    let (decoded, sessions) = decode_definition_with_symbol_and_tail(
        message,
        CME_MDP_FX_DEFINITION_TEMPLATE_ID,
        337,
        9,
        &[18],
    )?;
    let trading_sessions = sessions.ok_or(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)?;
    Ok(CmeMdpDecodedFxInstrumentDefinitionWithSessions {
        decoded: decoded.decoded,
        symbol: decoded.symbol,
        trading_sessions: CmeMdpFxTradingSessions {
            entries: trading_sessions,
        },
    })
}

/// Decodes a supported schema-13 definition and retains its fixed-point price metadata.
///
/// This dispatcher accepts futures 54, options 55, spreads 56, fixed-income
/// 57, repo 58, and FX 63. Tag 969 `MinPriceIncrement` and tag 9787
/// `DisplayFactor` are returned as their exact wire mantissas; both use the
/// schema's fixed exponent -9. Optional min-price-increment nulls remain `None`.
///
/// # Errors
/// Returns the selected template decoder's errors, rejects unsupported
/// templates, and rejects malformed SBE fields or repeating groups.
pub fn decode_cme_mdp_instrument_definition_with_price_metadata(
    message: SbeMessage<'_>,
) -> Result<
    CmeMdpDecodedInstrumentDefinitionWithPriceMetadata<'_>,
    CmeMdpInstrumentDefinitionDecodeError,
> {
    let template_id = message.header().template_id();
    let definition = match template_id {
        CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID => {
            decode_cme_mdp_futures_definition_with_symbol(message)?
        }
        CME_MDP_OPTION_DEFINITION_TEMPLATE_ID => {
            decode_cme_mdp_option_definition_with_symbol(message)?
        }
        CME_MDP_SPREAD_DEFINITION_TEMPLATE_ID => {
            decode_cme_mdp_spread_definition_with_symbol(message)?
        }
        CME_MDP_FIXED_INCOME_DEFINITION_TEMPLATE_ID => {
            decode_cme_mdp_fixed_income_definition_with_symbol(message)?
        }
        CME_MDP_REPO_DEFINITION_TEMPLATE_ID => decode_cme_mdp_repo_definition_with_symbol(message)?,
        CME_MDP_FX_DEFINITION_TEMPLATE_ID => decode_cme_mdp_fx_definition_with_symbol(message)?,
        _ => return Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile),
    };
    let (increment_offset, display_factor_offset, increment_optional) = match template_id {
        CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID => (91, 99, false),
        CME_MDP_OPTION_DEFINITION_TEMPLATE_ID => (111, 127, true),
        CME_MDP_SPREAD_DEFINITION_TEMPLATE_ID => (94, 102, true),
        CME_MDP_FIXED_INCOME_DEFINITION_TEMPLATE_ID => (86, 94, true),
        CME_MDP_REPO_DEFINITION_TEMPLATE_ID => (86, 94, false),
        CME_MDP_FX_DEFINITION_TEMPLATE_ID => (89, 97, false),
        _ => return Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile),
    };
    let root = message.fixed_body()?;
    let increment = read_definition_i64(root, increment_offset)?;
    let min_price_increment_mantissa = if increment_optional && increment == i64::MAX {
        None
    } else {
        Some(increment)
    };
    let display_factor_mantissa = read_definition_i64(root, display_factor_offset)?;
    Ok(CmeMdpDecodedInstrumentDefinitionWithPriceMetadata {
        definition,
        price: CmeMdpInstrumentPriceMetadata {
            min_price_increment_mantissa,
            display_factor_mantissa,
        },
    })
}

/// Decodes price metadata and the schema-13 fractional-display eligibility bit.
///
/// This accepts futures 54, options 55, spreads 56, fixed-income 57, repo 58,
/// and FX 63. The value is `Unknown` if the definition has no instrument
/// eligibility entry. This does not determine variable-tick-table eligibility
/// or option strike-price conventions.
///
/// # Errors
/// Returns the selected template decoder's errors, rejects unsupported
/// templates, and rejects malformed SBE fields or repeating groups.
pub fn decode_cme_mdp_instrument_definition_with_price_display(
    message: SbeMessage<'_>,
) -> Result<
    CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'_>,
    CmeMdpInstrumentDefinitionDecodeError,
> {
    let decoded = decode_cme_mdp_instrument_definition_with_price_metadata(message)?;
    let fractional = decode_fractional_eligibility(message)?;
    let display_format = match fractional {
        Some(true) => CmeMdpPriceDisplayFormat::Fractional,
        Some(false) => CmeMdpPriceDisplayFormat::NonFractional,
        None => CmeMdpPriceDisplayFormat::Unknown,
    };
    Ok(CmeMdpDecodedInstrumentDefinitionWithPriceDisplay {
        definition: decoded.definition,
        price: decoded.price,
        display_format,
    })
}

/// Decodes an option definition's price metadata, display eligibility, and tick rule.
///
/// The schema-13 option template stores tag 6350 as an `Int8NULL` at root
/// offset 135. This decoder preserves nonzero VTT codes, but does not infer
/// their band tables or use tag 969 as a substitute when the tick rule is
/// variable.
///
/// # Errors
/// Returns [`CmeMdpInstrumentDefinitionDecodeError::WrongProfile`] for a
/// non-option template, or the selected definition decoder's error for a
/// malformed message.
pub fn decode_cme_mdp_option_definition_with_tick_rule(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedOptionDefinitionWithTickRule<'_>, CmeMdpInstrumentDefinitionDecodeError> {
    if message.header().template_id() != CME_MDP_OPTION_DEFINITION_TEMPLATE_ID {
        return Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile);
    }

    let definition = decode_cme_mdp_instrument_definition_with_price_display(message)?;
    let tick_rule = CmeMdpOptionTickRule::from_wire(message.fixed_body()?[135]);
    Ok(CmeMdpDecodedOptionDefinitionWithTickRule {
        definition,
        tick_rule,
    })
}

/// Decodes an option definition with exact tag-202 strike and tag-6350 tick rule.
///
/// The strike remains an unscaled Decimal9 Globex mantissa. CME's option strike
/// display rule uses the underlying future's display factor, so callers must
/// join the decoded underlying SecurityID to that future's current definition
/// before normalizing it.
///
/// # Errors
/// Returns [`CmeMdpInstrumentDefinitionDecodeError::WrongProfile`] for a
/// non-option template, or the selected definition decoder's error for a
/// malformed message.
pub fn decode_cme_mdp_option_definition_with_pricing(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedOptionDefinitionWithPricing<'_>, CmeMdpInstrumentDefinitionDecodeError> {
    let definition = decode_cme_mdp_option_definition_with_tick_rule(message)?;
    let strike = read_definition_i64(message.fixed_body()?, 80)?;
    Ok(CmeMdpDecodedOptionDefinitionWithPricing {
        definition,
        strike_price_mantissa: (strike != i64::MAX).then_some(strike),
    })
}

/// Decodes option pricing metadata together with its validated underlying rows.
///
/// # Errors
/// Returns the selected option decoder's error for a different profile,
/// malformed fixed fields, or malformed underlying groups.
pub fn decode_cme_mdp_option_definition_with_pricing_and_underlyings(
    message: SbeMessage<'_>,
) -> Result<
    CmeMdpDecodedOptionDefinitionWithPricingAndUnderlyings<'_>,
    CmeMdpInstrumentDefinitionDecodeError,
> {
    Ok(CmeMdpDecodedOptionDefinitionWithPricingAndUnderlyings {
        pricing: decode_cme_mdp_option_definition_with_pricing(message)?,
        underlyings: decode_cme_mdp_option_definition_with_underlyings(message)?.underlyings,
    })
}

/// Decodes a futures-only price-display result for option strike normalization.
///
/// This typed wrapper prevents callers from supplying another option or spread
/// definition as the strike's underlying display-factor source.
///
/// # Errors
/// Returns [`CmeMdpInstrumentDefinitionDecodeError::WrongProfile`] for a
/// non-futures template, or the selected definition decoder's error for a
/// malformed message.
pub fn decode_cme_mdp_futures_definition_with_price_display(
    message: SbeMessage<'_>,
) -> Result<CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'_>, CmeMdpInstrumentDefinitionDecodeError>
{
    if message.header().template_id() != CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID {
        return Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile);
    }
    Ok(CmeMdpDecodedFuturesDefinitionWithPriceDisplay {
        definition: decode_cme_mdp_instrument_definition_with_price_display(message)?,
    })
}

fn decode_fractional_eligibility(
    message: SbeMessage<'_>,
) -> Result<Option<bool>, CmeMdpInstrumentDefinitionDecodeError> {
    let mut groups = ByteCursor::new(message.extension_body()?);
    skip_definition_group(&mut groups, 9)?; // NoEvents
    skip_definition_group(&mut groups, 4)?; // NoMDFeedTypes
    let attributes = decode_definition_group(&mut groups, 4)?; // NoInstAttrib
    if attributes.is_empty() {
        return Ok(None);
    }

    const FRACTIONAL_ELIGIBILITY: u32 = 1 << 11;
    Ok(Some(attributes.entries().any(|entry| {
        let bytes = entry.bytes();
        let value = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        value & FRACTIONAL_ELIGIBILITY != 0
    })))
}

fn read_definition_i64(
    root: &[u8],
    offset: usize,
) -> Result<i64, CmeMdpInstrumentDefinitionDecodeError> {
    let mut field = ByteCursor::new(&root[offset..]);
    Ok(field.read_i64(CME_MDP_BYTE_ORDER)?)
}

fn decode_definition_with_symbol<'a>(
    message: SbeMessage<'a>,
    template_id: u16,
    root_block_length: usize,
    lot_rules_block_length: usize,
    trailing_groups: &[usize],
) -> Result<CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>, CmeMdpInstrumentDefinitionDecodeError>
{
    decode_definition_with_symbol_and_tail(
        message,
        template_id,
        root_block_length,
        lot_rules_block_length,
        trailing_groups,
    )
    .map(|(decoded, _)| decoded)
}

fn decode_definition_with_symbol_and_tail<'a>(
    message: SbeMessage<'a>,
    template_id: u16,
    root_block_length: usize,
    lot_rules_block_length: usize,
    trailing_groups: &[usize],
) -> Result<
    (
        CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
        Option<SbeRepeatingGroup<'a>>,
    ),
    CmeMdpInstrumentDefinitionDecodeError,
> {
    let header = message.header();
    if header.template_id() != template_id
        || header.schema_id() != CME_MDP_CORE_SCHEMA_ID
        || header.version() != CME_MDP_CHANNEL_310_SCHEMA_VERSION
        || usize::from(header.block_length()) < root_block_length
    {
        return Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile);
    }
    let root = message.fixed_body()?;
    let symbol = &root[35..55];
    let mut fields = ByteCursor::new(root);
    fields.read_bytes(5)?;
    let action = CmeMdpInstrumentDefinitionAction::from_wire(fields.read_u8()?)
        .ok_or(CmeMdpInstrumentDefinitionDecodeError::InvalidAction)?;
    let last_update_time_ns = fields.read_u64(CME_MDP_BYTE_ORDER)?;
    let trading_status = i32::from(fields.read_u8()?);
    let appl_id = fields.read_i16(CME_MDP_BYTE_ORDER)?;
    let market_segment_id = fields.read_u8()?;
    fields.read_bytes(55 - fields.position())?;
    let security_id = fields.read_i32(CME_MDP_BYTE_ORDER)?;

    let mut groups = ByteCursor::new(message.extension_body()?);
    skip_definition_group(&mut groups, 9)?; // NoEvents
    let feeds = SbeRepeatingGroup::decode_with_count_width(
        &mut groups,
        CME_MDP_BYTE_ORDER,
        definition_group_limits(),
        SbeGroupCountWidth::U8,
    )?;
    if feeds.block_length() < 4 {
        return Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
            declared: feeds.block_length(),
            minimum: 4,
        });
    }
    let mut gbx_depth = None;
    for entry in feeds.entries() {
        let mut bytes = ByteCursor::new(entry.bytes());
        if bytes.read_bytes(3)? == b"GBX" {
            let depth = bytes.read_u8()?;
            if depth == 0 || gbx_depth.replace(u16::from(depth)).is_some() {
                return Err(CmeMdpInstrumentDefinitionDecodeError::MissingGbxDepth);
            }
        }
    }
    let market_depth = gbx_depth.ok_or(CmeMdpInstrumentDefinitionDecodeError::MissingGbxDepth)?;
    skip_definition_group(&mut groups, 4)?; // NoInstAttrib
    skip_definition_group(&mut groups, lot_rules_block_length)?; // NoLotTypeRules
    let mut trailing_group = None;
    for (index, minimum_block_length) in trailing_groups.iter().enumerate() {
        let group = decode_definition_group(&mut groups, *minimum_block_length)?;
        if index + 1 == trailing_groups.len() {
            trailing_group = Some(group);
        }
    }
    if !groups.is_empty() {
        return Err(CmeMdpInstrumentDefinitionDecodeError::TrailingBytes {
            remaining: groups.remaining(),
        });
    }
    let definition = CmeMdpInstrumentDefinition::new(
        security_id,
        appl_id,
        market_segment_id,
        market_depth,
        last_update_time_ns,
        trading_status,
    )
    .map_err(CmeMdpInstrumentDefinitionDecodeError::InvalidDefinition)?;
    Ok((
        CmeMdpDecodedInstrumentDefinitionWithSymbol {
            decoded: CmeMdpDecodedInstrumentDefinition { action, definition },
            symbol,
        },
        trailing_group,
    ))
}

fn definition_group_limits() -> SbeGroupLimits {
    SbeGroupLimits::new(MAX_DEFINITION_GROUP_ENTRIES, MAX_DEFINITION_GROUP_BYTES)
        .expect("static CME definition group limits are positive")
}

fn skip_definition_group(
    cursor: &mut ByteCursor<'_>,
    minimum_block_length: usize,
) -> Result<(), CmeMdpInstrumentDefinitionDecodeError> {
    decode_definition_group(cursor, minimum_block_length).map(|_| ())
}

fn decode_definition_group<'a>(
    cursor: &mut ByteCursor<'a>,
    minimum_block_length: usize,
) -> Result<SbeRepeatingGroup<'a>, CmeMdpInstrumentDefinitionDecodeError> {
    let group = SbeRepeatingGroup::decode_with_count_width(
        cursor,
        CME_MDP_BYTE_ORDER,
        definition_group_limits(),
        SbeGroupCountWidth::U8,
    )?;
    if group.block_length() < minimum_block_length {
        return Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
            declared: group.block_length(),
            minimum: minimum_block_length,
        });
    }
    Ok(group)
}
