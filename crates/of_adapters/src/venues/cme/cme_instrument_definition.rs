//! Fixed-capacity CME MDP instrument-definition state.
//!
//! CME Security Definition messages establish the reference-data facts that a
//! market-data profile needs before it can interpret an instrument's book. This
//! module stores the validated scalar subset needed by the generic MBP boundary:
//! `SecurityID`, `ApplID`, `MarketSegmentID`, `MarketDepth`, `LastUpdateTime`,
//! and the raw `MDSecurityTradingStatus` value. The selected venue profile owns
//! SBE template decoding and may hand its borrowed symbol to the existing
//! bounded identity directory.

use std::{error::Error, fmt};

use crate::{
    BinaryDecodeError, ByteCursor, CmeMdpInstrumentDirectory, CmeMdpInstrumentDirectoryApply,
    CmeMdpInstrumentDirectoryError, SbeDecodeError, SbeGroupCountWidth, SbeGroupLimits, SbeMessage,
    SbeRepeatingGroup, CME_MDP_BYTE_ORDER, CME_MDP_CHANNEL_310_SCHEMA_VERSION,
    CME_MDP_CORE_SCHEMA_ID,
};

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

/// The lifecycle action represented by one validated CME definition update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionAction {
    /// Add or establish a definition from an instrument replay/snapshot.
    Initial,
    /// Modify an existing definition from an incremental update.
    Modify,
    /// Remove an existing definition from an incremental update.
    Delete,
}

impl CmeMdpInstrumentDefinitionAction {
    /// Decodes the `SecurityUpdateAction` wire value used by CME updates.
    ///
    /// CME uses `A` for an added definition, `M` for modification, and `D` for
    /// deletion. `A` is also used for definitions received from instrument replay.
    pub const fn from_wire(value: u8) -> Option<Self> {
        match value {
            b'A' => Some(Self::Initial),
            b'M' => Some(Self::Modify),
            b'D' => Some(Self::Delete),
            _ => None,
        }
    }

    /// Returns the wire value for an incremental action, if it has one.
    pub const fn wire_value(self) -> Option<u8> {
        match self {
            Self::Initial => None,
            Self::Modify => Some(b'M'),
            Self::Delete => Some(b'D'),
        }
    }
}

/// One decoded channel-310 futures definition and its lifecycle action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinition {
    /// Lifecycle action from CME tag 980 `SecurityUpdateAction`.
    pub action: CmeMdpInstrumentDefinitionAction,
    /// Scalar reference-data fields used by the channel-310 MBP runtime.
    pub definition: CmeMdpInstrumentDefinition,
}

/// A decoded channel-310 definition paired with its borrowed tag 55 symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinitionWithSymbol<'a> {
    /// The decoded scalar definition and lifecycle action.
    pub decoded: CmeMdpDecodedInstrumentDefinition,
    /// Borrowed fixed-width tag 55 symbol, including CME padding bytes.
    pub symbol: &'a [u8],
}

/// Exact fixed-point price metadata retained by a schema-13 CME definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentPriceMetadata {
    /// Tag 969 `MinPriceIncrement` mantissa at the schema's fixed exponent -9.
    /// `None` represents the schema null sentinel used by optional templates.
    pub min_price_increment_mantissa: Option<i64>,
    /// Tag 9787 `DisplayFactor` mantissa at the schema's fixed exponent -9.
    pub display_factor_mantissa: i64,
}

/// Decimal output scale for non-fractional CME Globex prices.
///
/// Construct this only after the selected instrument profile establishes that
/// the product uses decimal display with `DisplayFactor`. CME fractional-price
/// products and variable-tick-table instruments need additional profile data
/// and are outside this conversion boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecimalPriceScale {
    decimal_places: u8,
}

impl CmeMdpDecimalPriceScale {
    /// Creates an exact decimal output scale with at most 18 decimal places.
    ///
    /// # Errors
    /// Returns [`CmeMdpPriceNormalizationError::InvalidScale`] when the
    /// requested scale exceeds 18 decimal places.
    pub const fn new(decimal_places: u8) -> Result<Self, CmeMdpPriceNormalizationError> {
        if decimal_places > 18 {
            return Err(CmeMdpPriceNormalizationError::InvalidScale { decimal_places });
        }
        Ok(Self { decimal_places })
    }

    /// Creates a scale only when definition metadata establishes a
    /// non-fractional display format.
    ///
    /// Variable-tick-table and option strike-price rules still require
    /// separate profile validation before using the returned scale.
    ///
    /// # Errors
    /// Returns an error for an invalid decimal scale, fractional or unknown
    /// display format.
    pub const fn for_display_format(
        decimal_places: u8,
        display_format: CmeMdpPriceDisplayFormat,
    ) -> Result<Self, CmeMdpPriceNormalizationError> {
        match display_format {
            CmeMdpPriceDisplayFormat::NonFractional => Self::new(decimal_places),
            CmeMdpPriceDisplayFormat::Fractional => {
                Err(CmeMdpPriceNormalizationError::FractionalProduct)
            }
            CmeMdpPriceDisplayFormat::Unknown => {
                Err(CmeMdpPriceNormalizationError::UnknownDisplayFormat)
            }
        }
    }

    /// Returns the number of fractional decimal places in the integer output.
    pub const fn decimal_places(self) -> u8 {
        self.decimal_places
    }

    /// Applies CME's display factor to one Decimal9 Globex price mantissa.
    ///
    /// Both inputs use the schema-13 Decimal9 exponent of -9. The returned
    /// integer is scaled by `10^decimal_places`. The conversion rejects
    /// precision loss and overflow instead of rounding.
    ///
    /// # Errors
    /// Returns an error for a non-positive display factor, an unrepresentable
    /// result at this scale, or an output outside the `i64` range.
    pub fn normalize_globex_price(
        self,
        price_mantissa: i64,
        display_factor_mantissa: i64,
    ) -> Result<i64, CmeMdpPriceNormalizationError> {
        normalize_cme_decimal9(
            price_mantissa,
            display_factor_mantissa,
            self.decimal_places,
            false,
        )
    }

    /// Applies CME's display factor to an optional Decimal9 Globex tick.
    ///
    /// A `None` tick is preserved because some definitions do not carry a
    /// fixed minimum increment. No tick value is inferred in that case.
    ///
    /// # Errors
    /// Returns an error for a non-positive display factor or tick, precision
    /// loss, or an output outside the `i64` range.
    pub fn normalize_globex_tick(
        self,
        tick_mantissa: Option<i64>,
        display_factor_mantissa: i64,
    ) -> Result<Option<i64>, CmeMdpPriceNormalizationError> {
        let Some(tick_mantissa) = tick_mantissa else {
            return Ok(None);
        };
        if tick_mantissa <= 0 {
            return Err(CmeMdpPriceNormalizationError::InvalidTick);
        }
        normalize_cme_decimal9(
            tick_mantissa,
            display_factor_mantissa,
            self.decimal_places,
            true,
        )
        .map(Some)
    }
}

/// Failure while converting a Decimal9 CME price to an integer decimal scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpPriceNormalizationError {
    /// The requested output scale exceeds 18 decimal places.
    InvalidScale {
        /// Requested number of fractional decimal places.
        decimal_places: u8,
    },
    /// CME `DisplayFactor` must be a positive Decimal9 value.
    InvalidDisplayFactor,
    /// A minimum price increment must be positive when present.
    InvalidTick,
    /// Decimal display scaling was requested for a fractional-price product.
    FractionalProduct,
    /// The definition did not establish whether the product is fractional.
    UnknownDisplayFormat,
    /// The exact result cannot be represented at the requested output scale.
    PrecisionLoss,
    /// The exact result is outside the `i64` range.
    Overflow,
    /// CME has no supported tick-band table for this VTT code.
    UnsupportedVariableTickRule {
        /// Unrecognized CME tag-6350 code.
        code: u8,
    },
}

impl fmt::Display for CmeMdpPriceNormalizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScale { decimal_places } => write!(
                f,
                "CME decimal price scale {decimal_places} exceeds 18 places"
            ),
            Self::InvalidDisplayFactor => write!(f, "CME display factor must be positive"),
            Self::InvalidTick => write!(f, "CME minimum price increment must be positive"),
            Self::FractionalProduct => {
                write!(
                    f,
                    "fractional CME products cannot use decimal display scaling"
                )
            }
            Self::UnknownDisplayFormat => {
                write!(
                    f,
                    "CME definition did not establish a decimal display format"
                )
            }
            Self::PrecisionLoss => write!(f, "CME price cannot be represented at this scale"),
            Self::Overflow => write!(f, "normalized CME price exceeds i64"),
            Self::UnsupportedVariableTickRule { code } => {
                write!(f, "unsupported CME variable tick rule {code}")
            }
        }
    }
}

impl Error for CmeMdpPriceNormalizationError {}

fn normalize_cme_decimal9(
    value_mantissa: i64,
    display_factor_mantissa: i64,
    decimal_places: u8,
    positive_value: bool,
) -> Result<i64, CmeMdpPriceNormalizationError> {
    if display_factor_mantissa <= 0 {
        return Err(CmeMdpPriceNormalizationError::InvalidDisplayFactor);
    }
    if positive_value && value_mantissa <= 0 {
        return Err(CmeMdpPriceNormalizationError::InvalidTick);
    }

    let denominator = 10_i128.pow(u32::from(18 - decimal_places));
    let product = i128::from(value_mantissa) * i128::from(display_factor_mantissa);
    if product % denominator != 0 {
        return Err(CmeMdpPriceNormalizationError::PrecisionLoss);
    }
    i64::try_from(product / denominator).map_err(|_| CmeMdpPriceNormalizationError::Overflow)
}

/// A decoded definition with its borrowed symbol and exact price metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinitionWithPriceMetadata<'a> {
    /// Common scalar definition, action, and borrowed symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Price conversion metadata from the template-specific root offsets.
    pub price: CmeMdpInstrumentPriceMetadata,
}

/// Price display format indicated by CME tag 872 eligibility bit 11.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpPriceDisplayFormat {
    /// The definition identifies a fractional-display instrument.
    Fractional,
    /// The definition carries eligibility attributes with the fractional bit clear.
    /// This does not establish variable-tick-table eligibility.
    NonFractional,
    /// The definition does not carry eligibility attributes to establish format.
    Unknown,
}

/// A definition with exact price values and its schema-reported display format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'a> {
    /// The decoded scalar fields, lifecycle action, and borrowed symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Exact tag 969 and tag 9787 Decimal9 mantissas.
    pub price: CmeMdpInstrumentPriceMetadata,
    /// Fractional-product eligibility from tag 872 bit 11, when present.
    pub display_format: CmeMdpPriceDisplayFormat,
}

/// Tick-rule classification from the option definition's tag 6350.
///
/// CME uses a null value when an option is not variable-tick-table eligible,
/// zero for the standard tick in tag 969, and nonzero values as variable tick
/// table codes. The code is retained without interpreting price bands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpOptionTickRule {
    /// Tag 6350 is null; the option does not use a variable tick table.
    NotVttEligible,
    /// Tag 6350 is zero; tag 969 supplies the fixed minimum increment.
    Standard,
    /// Tag 6350 references a variable tick table.
    Variable {
        /// CME's tick-rule code, retained as sent on the wire.
        code: u8,
    },
}

impl CmeMdpOptionTickRule {
    const fn from_wire(value: u8) -> Self {
        match value {
            u8::MAX => Self::NotVttEligible,
            0 => Self::Standard,
            code => Self::Variable { code },
        }
    }
}

/// One CME Globex variable-tick table from the published channel-310 rules.
///
/// Prices and returned ticks use the schema's Decimal9 Globex units. The
/// supported codes and bands reflect CME's published current table; callers
/// should reject an unsupported code rather than substituting tag 969.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpVariableTickTable {
    code: u8,
}

impl CmeMdpVariableTickTable {
    /// Selects one VTT code documented by CME's current pricing table.
    ///
    /// # Errors
    /// Returns [`CmeMdpPriceNormalizationError::UnsupportedVariableTickRule`]
    /// for codes without a locally defined table.
    pub const fn from_code(code: u8) -> Result<Self, CmeMdpPriceNormalizationError> {
        match code {
            1..=4 | 10..=18 => Ok(Self { code }),
            _ => Err(CmeMdpPriceNormalizationError::UnsupportedVariableTickRule { code }),
        }
    }

    /// Returns the CME tag-6350 code for this table.
    pub const fn code(self) -> u8 {
        self.code
    }

    /// Returns the exact Decimal9 tick size for one Decimal9 Globex price.
    ///
    /// The CME pricing table uses inclusive/exclusive thresholds; this method
    /// implements those boundaries directly without floating-point conversion.
    ///
    /// # Errors
    /// Returns [`CmeMdpPriceNormalizationError::UnsupportedVariableTickRule`]
    /// if this table contains a code without a known band definition.
    pub fn tick_mantissa_for_price(
        self,
        price_mantissa: i64,
    ) -> Result<i64, CmeMdpPriceNormalizationError> {
        const PRICE_SCALE: i64 = 1_000_000_000;
        const TICK_5: i64 = 5 * PRICE_SCALE;
        const TICK_10: i64 = 10 * PRICE_SCALE;
        const TICK_25: i64 = 25 * PRICE_SCALE;
        const TICK_50: i64 = 50 * PRICE_SCALE;
        const TICK_100: i64 = 100 * PRICE_SCALE;
        let price = i128::from(price_mantissa);
        let scale = i128::from(PRICE_SCALE);
        let abs_band = |threshold: i64, inner: i64, outer: i64| {
            if price < -i128::from(threshold) * scale || price > i128::from(threshold) * scale {
                outer
            } else {
                inner
            }
        };
        let tick = match self.code {
            1 => abs_band(500, TICK_5, TICK_10),
            2 => abs_band(5, 500_000_000, PRICE_SCALE),
            3 => abs_band(10, PRICE_SCALE, 2 * PRICE_SCALE),
            4 => abs_band(500, TICK_5, TICK_25),
            10 => abs_band(300, TICK_5, TICK_25),
            11 => abs_band(300, TICK_5, TICK_10),
            12 => abs_band(5, 250_000_000, 500_000_000),
            13 => abs_band(25, PRICE_SCALE, 5 * PRICE_SCALE),
            14 => abs_band(25, 2_500_000_000, 5 * PRICE_SCALE),
            15 => abs_band(1_000, TICK_5, TICK_25),
            16 => abs_band(5_000, TICK_25, TICK_50),
            17 => {
                let minus_10_000 = -10_000_i128 * scale;
                let minus_2_000 = -2_000_i128 * scale;
                let minus_500 = -500_i128 * scale;
                let plus_500 = 500_i128 * scale;
                let plus_2_000 = 2_000_i128 * scale;
                let plus_10_000 = 10_000_i128 * scale;
                if price < minus_10_000 || price > plus_10_000 {
                    TICK_50
                } else if price < minus_2_000 || price > plus_2_000 {
                    TICK_25
                } else if price < minus_500 || price > plus_500 {
                    TICK_10
                } else {
                    TICK_5
                }
            }
            18 => {
                let minus_50_000 = -50_000_i128 * scale;
                let minus_10_000 = -10_000_i128 * scale;
                let minus_500 = -500_i128 * scale;
                let plus_500 = 500_i128 * scale;
                let plus_10_000 = 10_000_i128 * scale;
                let plus_50_000 = 50_000_i128 * scale;
                if price < minus_50_000 || price > plus_50_000 {
                    TICK_100
                } else if price < minus_10_000 || price > plus_10_000 {
                    TICK_50
                } else if price < minus_500 || price > plus_500 {
                    TICK_25
                } else {
                    TICK_5
                }
            }
            code => {
                return Err(CmeMdpPriceNormalizationError::UnsupportedVariableTickRule { code });
            }
        };
        Ok(tick)
    }

    /// Returns the price-dependent tick at the selected integer output scale.
    ///
    /// The VTT lookup uses the original Decimal9 Globex price. The returned
    /// tick then uses the supplied CME display factor and decimal output scale.
    ///
    /// # Errors
    /// Returns an error for an unsupported table code, invalid display factor,
    /// precision loss, invalid output scale, or integer overflow.
    pub fn normalize_tick_for_price(
        self,
        price_mantissa: i64,
        display_factor_mantissa: i64,
        decimal_places: u8,
    ) -> Result<i64, CmeMdpPriceNormalizationError> {
        let tick_mantissa = self.tick_mantissa_for_price(price_mantissa)?;
        CmeMdpDecimalPriceScale::new(decimal_places)?
            .normalize_globex_tick(Some(tick_mantissa), display_factor_mantissa)?
            .ok_or(CmeMdpPriceNormalizationError::InvalidTick)
    }
}

/// An option definition with its display eligibility and tag-6350 tick rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithTickRule<'a> {
    /// Common definition fields, price metadata, and display eligibility.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'a>,
    /// Tag 6350 classification. Variable bands require separate table data.
    pub tick_rule: CmeMdpOptionTickRule,
}

/// An option definition with its exact schema-13 tag-202 strike and tick rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithPricing<'a> {
    /// Decoded option fields, price metadata, display format, and tick rule.
    pub definition: CmeMdpDecodedOptionDefinitionWithTickRule<'a>,
    /// Optional tag-202 Decimal9 strike mantissa; `i64::MAX` is null.
    pub strike_price_mantissa: Option<i64>,
}

/// An option's exact pricing data paired with its borrowed underlying IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithPricingAndUnderlyings<'a> {
    /// Option strike, VTT code, and price display metadata.
    pub pricing: CmeMdpDecodedOptionDefinitionWithPricing<'a>,
    /// Underlying SecurityIDs and symbols from the validated schema group.
    pub underlyings: CmeMdpOptionUnderlyings<'a>,
}

/// A schema-13 futures definition with exact price and display metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'a> {
    /// Common futures definition, symbol, price metadata, and display format.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'a>,
}

/// Failure while resolving an option strike through its underlying future.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpOptionStrikeNormalizationError {
    /// The option must identify exactly one underlying future for this rule.
    UnderlyingCount {
        /// Number of underlyings declared by the option definition.
        count: usize,
    },
    /// The supplied future definition does not match the option's underlying ID.
    UnderlyingSecurityIdMismatch {
        /// SecurityID required by the option definition.
        expected_security_id: i32,
        /// SecurityID in the supplied future definition.
        actual_security_id: i32,
    },
    /// Exact Decimal9 normalization failed.
    Price(CmeMdpPriceNormalizationError),
}

impl fmt::Display for CmeMdpOptionStrikeNormalizationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnderlyingCount { count } => write!(
                formatter,
                "CME option has {count} underlying rows; exactly one is required"
            ),
            Self::UnderlyingSecurityIdMismatch {
                expected_security_id,
                actual_security_id,
            } => write!(
                formatter,
                "CME option underlying SecurityID {expected_security_id} does not match future definition {actual_security_id}"
            ),
            Self::Price(error) => write!(formatter, "CME option strike normalization failed: {error}"),
        }
    }
}

impl Error for CmeMdpOptionStrikeNormalizationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Price(error) => Some(error),
            Self::UnderlyingCount { .. } | Self::UnderlyingSecurityIdMismatch { .. } => None,
        }
    }
}

impl From<CmeMdpPriceNormalizationError> for CmeMdpOptionStrikeNormalizationError {
    fn from(error: CmeMdpPriceNormalizationError) -> Self {
        Self::Price(error)
    }
}

/// One option underlying from the schema-13 `NoUnderlyings` group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpOptionUnderlying<'a> {
    /// Underlying CME `SecurityID` from tag 309.
    pub security_id: i32,
    /// Borrowed fixed-width underlying symbol from tag 311, including padding.
    pub symbol: &'a [u8],
}

/// Allocation-free view of an option definition's underlying instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpOptionUnderlyings<'a> {
    entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpOptionUnderlyings<'a> {
    /// Returns the number of underlying rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether this option has no underlying rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one borrowed underlying row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpOptionUnderlying<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        Some(CmeMdpOptionUnderlying {
            security_id: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            symbol: &bytes[4..24],
        })
    }
}

/// One spread leg from the schema-13 `NoLegs` group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpSpreadLeg {
    /// Leg CME `SecurityID` from tag 602.
    pub security_id: i32,
    /// Raw tag-624 side: 1 means buy and 2 means sell.
    pub side: u8,
    /// Optional tag-623 quantity ratio; 255 is the schema null sentinel.
    pub ratio_quantity: Option<u8>,
    /// Optional tag-566 Decimal9 price mantissa; `i64::MIN` is null.
    pub price_mantissa: Option<i64>,
    /// Optional tag-1017 Decimal32 delta mantissa; `i32::MIN` is null.
    pub option_delta_mantissa: Option<i32>,
}

/// Allocation-free view of a spread definition's legs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpSpreadLegs<'a> {
    entries: SbeRepeatingGroup<'a>,
}

impl CmeMdpSpreadLegs<'_> {
    /// Returns the number of spread leg rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the spread has no leg rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one decoded leg without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpSpreadLeg> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        let price_mantissa = i64::from_le_bytes(bytes[6..14].try_into().ok()?);
        let option_delta_mantissa = i32::from_le_bytes(bytes[14..18].try_into().ok()?);
        Some(CmeMdpSpreadLeg {
            security_id: i32::from_le_bytes(bytes[0..4].try_into().ok()?),
            side: bytes[4],
            ratio_quantity: (bytes[5] != u8::MAX).then_some(bytes[5]),
            price_mantissa: (price_mantissa != i64::MIN).then_some(price_mantissa),
            option_delta_mantissa: (option_delta_mantissa != i32::MIN)
                .then_some(option_delta_mantissa),
        })
    }
}

/// A spread definition with its borrowed, typed leg rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedSpreadDefinitionWithLegs<'a> {
    /// Scalar definition, lifecycle action, and borrowed spread symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed leg values from the schema-13 repeating group.
    pub legs: CmeMdpSpreadLegs<'a>,
}

/// One related repo instrument from the schema-13 `NoRelatedInstruments` group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoRelatedInstrument<'a> {
    /// Related CME `SecurityID` from tag 1650.
    pub security_id: i32,
    /// Borrowed fixed-width tag-1649 related symbol, including padding.
    pub symbol: &'a [u8],
    /// Optional tag-37724 instrument GUID; `u64::MAX` is the null sentinel.
    pub instrument_guid: Option<u64>,
}

/// Allocation-free view of a repo definition's related instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoRelatedInstruments<'a> {
    entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpRepoRelatedInstruments<'a> {
    /// Returns the number of related repo rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the repo has no related instrument rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one related repo instrument without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpRepoRelatedInstrument<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        let instrument_guid = u64::from_le_bytes(bytes[24..32].try_into().ok()?);
        Some(CmeMdpRepoRelatedInstrument {
            security_id: i32::from_le_bytes(bytes[0..4].try_into().ok()?),
            symbol: &bytes[4..24],
            instrument_guid: (instrument_guid != u64::MAX).then_some(instrument_guid),
        })
    }
}

/// A repo definition with its borrowed related-instrument rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedRepoDefinitionWithRelatedInstruments<'a> {
    /// Scalar definition, lifecycle action, and borrowed repo symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed related repo IDs, symbols, and optional GUIDs.
    pub related_instruments: CmeMdpRepoRelatedInstruments<'a>,
}

/// One collateral instrument from a schema-13 repo `NoUnderlyings` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoUnderlying<'a> {
    /// Optional CME `SecurityID` from tag 309; `i32::MIN` is the null sentinel.
    pub security_id: Option<i32>,
    /// Borrowed fixed-width tag-311 symbol, including padding.
    pub symbol: &'a [u8],
    /// Borrowed fixed-width tag-458 alternate identifier, including padding.
    pub alternate_id: &'a [u8],
    /// Tag 459 alternate-identifier source (1 is CUSIP, 4 is ISIN).
    pub alternate_id_source: i32,
    /// Borrowed fixed-width tag-2720 full name, including padding.
    pub full_name: &'a [u8],
    /// Borrowed fixed-width tag-310 security type, including padding.
    pub security_type: &'a [u8],
    /// Borrowed fixed-width tag-592 country code, including padding.
    pub country_of_issue: &'a [u8],
    /// Borrowed fixed-width tag-306 issuer, including padding.
    pub issuer: &'a [u8],
    /// Optional maximum lifetime in years from tag 37717; 255 is null.
    pub max_lifetime_years: Option<u8>,
    /// Optional minimum days to maturity from tag 37718; 65535 is null.
    pub min_days_to_maturity: Option<u16>,
    /// Optional tag-37519 underlying instrument GUID; `u64::MAX` is null.
    pub instrument_guid: Option<u64>,
    /// Optional tag-542 maturity date as days since the Unix epoch; 65535 is null.
    pub maturity_date_days: Option<u16>,
}

/// Allocation-free view of a repo definition's collateral instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoUnderlyings<'a> {
    entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpRepoUnderlyings<'a> {
    /// Returns the number of collateral rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether this repo has no collateral rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one decoded collateral row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpRepoUnderlying<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        let security_id = i32::from_le_bytes(bytes[20..24].try_into().ok()?);
        let alternate_id_source = i32::from_le_bytes(bytes[36..40].try_into().ok()?);
        let min_days_to_maturity = u16::from_le_bytes(bytes[106..108].try_into().ok()?);
        let instrument_guid = u64::from_le_bytes(bytes[108..116].try_into().ok()?);
        let maturity_date_days = u16::from_le_bytes(bytes[116..118].try_into().ok()?);
        Some(CmeMdpRepoUnderlying {
            symbol: &bytes[0..20],
            security_id: (security_id != i32::MIN).then_some(security_id),
            alternate_id: &bytes[24..36],
            alternate_id_source,
            full_name: &bytes[40..70],
            security_type: &bytes[70..78],
            country_of_issue: &bytes[78..80],
            issuer: &bytes[80..105],
            max_lifetime_years: (bytes[105] != u8::MAX).then_some(bytes[105]),
            min_days_to_maturity: (min_days_to_maturity != u16::MAX)
                .then_some(min_days_to_maturity),
            instrument_guid: (instrument_guid != u64::MAX).then_some(instrument_guid),
            maturity_date_days: (maturity_date_days != u16::MAX).then_some(maturity_date_days),
        })
    }
}

/// A repo definition with its borrowed collateral rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedRepoDefinitionWithUnderlyings<'a> {
    /// Scalar definition, lifecycle action, and borrowed repo symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed repo collateral values from the schema-13 repeating group.
    pub underlyings: CmeMdpRepoUnderlyings<'a>,
}

/// One tailor-made repo broken-date contract from the schema-13 group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoBrokenDate {
    /// External broken-date contract identifier from tag 39031.
    pub guid: u64,
    /// CME instrument identifier from tag 39027.
    pub security_id: i32,
    /// Start date from tag 6748 as days since the Unix epoch.
    pub start_date_days: u16,
    /// End date from tag 6741 as days since the Unix epoch.
    pub end_date_days: u16,
}

/// Allocation-free view of a repo definition's broken-date rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoBrokenDates<'a> {
    entries: SbeRepeatingGroup<'a>,
}

impl CmeMdpRepoBrokenDates<'_> {
    /// Returns the number of broken-date rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the repo has no broken-date rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one broken-date row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpRepoBrokenDate> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        Some(CmeMdpRepoBrokenDate {
            guid: u64::from_le_bytes(bytes[0..8].try_into().ok()?),
            security_id: i32::from_le_bytes(bytes[8..12].try_into().ok()?),
            start_date_days: u16::from_le_bytes(bytes[12..14].try_into().ok()?),
            end_date_days: u16::from_le_bytes(bytes[14..16].try_into().ok()?),
        })
    }
}

/// A repo definition with its related instruments and broken-date rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedRepoDefinitionWithRelationships<'a> {
    /// Scalar definition, lifecycle action, and borrowed repo symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed related repo IDs, symbols, and optional GUIDs.
    pub related_instruments: CmeMdpRepoRelatedInstruments<'a>,
    /// Borrowed broken-date contract identifiers and date ranges.
    pub broken_dates: CmeMdpRepoBrokenDates<'a>,
}

/// An option definition with its borrowed, typed underlying rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithUnderlyings<'a> {
    /// Scalar definition, lifecycle action, and borrowed option symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed underlying IDs and symbols from the schema-13 repeating group.
    pub underlyings: CmeMdpOptionUnderlyings<'a>,
}

/// One borrowed FX trading-session row from a schema-13 template-63 definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpFxTradingSession<'a> {
    /// Tag 75 trade date as days since the Unix epoch, or `None` when null.
    pub trade_date: Option<u16>,
    /// Tag 64 settlement date as days since the Unix epoch, or `None` when null.
    pub settlement_date: Option<u16>,
    /// Tag 541 maturity date as days since the Unix epoch, or `None` when null.
    pub maturity_date: Option<u16>,
    /// Borrowed, fixed-width tag 455 ISIN bytes, including padding.
    pub security_alt_id: &'a [u8],
}

/// Allocation-free view of the FX trading-session rows in one definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpFxTradingSessions<'a> {
    entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpFxTradingSessions<'a> {
    /// Returns the number of trading-session rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the definition has no trading-session rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one decoded trading-session row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpFxTradingSession<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        // The schema decoder validates the block length before this view is
        // constructed, so each entry contains all 18 bytes used below.
        let date = |offset| {
            let raw = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
            (raw != u16::MAX).then_some(raw)
        };
        Some(CmeMdpFxTradingSession {
            trade_date: date(0),
            settlement_date: date(2),
            maturity_date: date(4),
            security_alt_id: &bytes[6..18],
        })
    }
}

/// An FX definition with its borrowed symbol and typed trading-session view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedFxInstrumentDefinitionWithSessions<'a> {
    /// Common scalar definition and lifecycle action.
    pub decoded: CmeMdpDecodedInstrumentDefinition,
    /// Borrowed fixed-width tag 55 symbol, including CME padding bytes.
    pub symbol: &'a [u8],
    /// Borrowed per-trade-date settlement and maturity schedule.
    pub trading_sessions: CmeMdpFxTradingSessions<'a>,
}

impl CmeMdpDecodedInstrumentDefinitionWithSymbol<'_> {
    /// Applies this decoded action to the existing fixed-capacity identity owner.
    ///
    /// Initial/modify actions pass the decoded tag 55 symbol to the directory;
    /// delete ignores it according to the directory contract. The directory
    /// validates timestamp order and stages symbol validation before mutation.
    ///
    /// # Errors
    /// Returns the directory's capacity, symbol, missing-entry, stale-update,
    /// or ambiguous-update failure without partially changing the directory.
    pub fn apply_to_directory<const CAPACITY: usize, const SYMBOL_CAPACITY: usize>(
        &self,
        directory: &mut CmeMdpInstrumentDirectory<CAPACITY, SYMBOL_CAPACITY>,
    ) -> Result<CmeMdpInstrumentDirectoryApply<SYMBOL_CAPACITY>, CmeMdpInstrumentDirectoryError>
    {
        directory.apply(
            self.decoded.action,
            self.decoded.definition,
            Some(self.symbol),
        )
    }
}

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
/// [`CmeMdpInstrumentDirectory`]. The returned symbol borrows the message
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

/// Normalizes an option strike with the display factor of its exact underlying future.
///
/// The option must have exactly one decoded underlying, and its SecurityID
/// must match the supplied futures definition. A null strike returns `None`
/// after the identity check. The conversion uses the future's tag-9787 display
/// factor, as CME recommends for comparing option strikes to the underlying
/// future's book and trade prices.
///
/// # Errors
/// Returns an error when the option has zero or multiple underlyings, the
/// future SecurityID does not match, or exact integer scaling fails.
pub fn normalize_cme_mdp_option_strike(
    option: CmeMdpDecodedOptionDefinitionWithPricingAndUnderlyings<'_>,
    underlying: CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'_>,
    scale: CmeMdpDecimalPriceScale,
) -> Result<Option<i64>, CmeMdpOptionStrikeNormalizationError> {
    if option.underlyings.len() != 1 {
        return Err(CmeMdpOptionStrikeNormalizationError::UnderlyingCount {
            count: option.underlyings.len(),
        });
    }

    let Some(option_underlying) = option.underlyings.get(0) else {
        return Err(CmeMdpOptionStrikeNormalizationError::UnderlyingCount {
            count: option.underlyings.len(),
        });
    };
    let expected_security_id = option_underlying.security_id;
    let actual_security_id = underlying
        .definition
        .definition
        .decoded
        .definition
        .security_id;
    if actual_security_id != expected_security_id {
        return Err(
            CmeMdpOptionStrikeNormalizationError::UnderlyingSecurityIdMismatch {
                expected_security_id,
                actual_security_id,
            },
        );
    }

    option
        .pricing
        .strike_price_mantissa
        .map(|strike| {
            scale
                .normalize_globex_price(strike, underlying.definition.price.display_factor_mantissa)
                .map_err(Into::into)
        })
        .transpose()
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

/// One profile-decoded CME Security Definition boundary.
///
/// The fields are intentionally scalar and copyable so a definition can be
/// passed through a fixed-capacity table without allocating. `trading_status`
/// preserves the raw tag 1682 value because products and delivery profiles can
/// expose different status subsets; callers should apply their documented
/// venue policy instead of treating this value as a universal tradability
/// decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentDefinition {
    /// Tag 48 `SecurityID` identifying the instrument on this channel.
    pub security_id: i32,
    /// Tag 1180 `ApplID` identifying the channel/application.
    pub appl_id: i16,
    /// Tag 1300 `MarketSegmentID` identifying the market segment.
    pub market_segment_id: u8,
    /// Tag 264 `MarketDepth` advertised for the instrument.
    pub market_depth: u16,
    /// Tag 779 `LastUpdateTime` in UTC nanoseconds since the Unix epoch.
    pub last_update_time_ns: u64,
    /// Raw tag 1682 `MDSecurityTradingStatus` value.
    pub trading_status: i32,
}

impl CmeMdpInstrumentDefinition {
    /// Creates a validated scalar instrument definition.
    ///
    /// # Errors
    /// Returns [`CmeMdpInstrumentDefinitionError::InvalidMarketDepth`] when
    /// `market_depth` is zero. The compile-time capacity of an eventual book
    /// is validated by [`crate::CmeMdpMbpBook`], not by this reference-data
    /// value object.
    pub const fn new(
        security_id: i32,
        appl_id: i16,
        market_segment_id: u8,
        market_depth: u16,
        last_update_time_ns: u64,
        trading_status: i32,
    ) -> Result<Self, CmeMdpInstrumentDefinitionError> {
        if market_depth == 0 {
            return Err(CmeMdpInstrumentDefinitionError::InvalidMarketDepth);
        }
        Ok(Self {
            security_id,
            appl_id,
            market_segment_id,
            market_depth,
            last_update_time_ns,
            trading_status,
        })
    }
}

/// Outcome of applying one CME instrument-definition update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionApply {
    /// A new instrument definition was inserted.
    Inserted,
    /// An existing definition was replaced.
    Updated {
        /// Definition that was present before the update.
        previous: CmeMdpInstrumentDefinition,
    },
    /// The update repeated the already stored definition at the same timestamp.
    Duplicate,
    /// An existing definition was removed.
    Deleted {
        /// Definition that was removed.
        previous: CmeMdpInstrumentDefinition,
    },
}

/// Configuration or ordering error from the CME definition table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionError {
    /// A zero-capacity table cannot admit an instrument.
    ZeroCapacity,
    /// No free slot remains for a new instrument.
    CapacityExceeded {
        /// Instrument that could not be inserted.
        security_id: i32,
        /// Configured table capacity.
        capacity: usize,
    },
    /// A definition advertised no market depth.
    InvalidMarketDepth,
    /// An incremental update was supplied for an unknown instrument.
    MissingDefinition {
        /// Instrument that was not found.
        security_id: i32,
    },
    /// An update would move reference data backwards in time.
    StaleUpdate {
        /// Instrument being updated.
        security_id: i32,
        /// Existing tag 779 value.
        existing_time_ns: u64,
        /// Received tag 779 value.
        received_time_ns: u64,
    },
    /// Two different definitions arrived with the same tag 779 timestamp.
    AmbiguousUpdate {
        /// Instrument being updated.
        security_id: i32,
        /// Shared tag 779 value.
        update_time_ns: u64,
    },
}

impl fmt::Display for CmeMdpInstrumentDefinitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => {
                formatter.write_str("CME instrument definition capacity must be positive")
            }
            Self::CapacityExceeded {
                security_id,
                capacity,
            } => write!(
                formatter,
                "CME instrument definition table is full at capacity {capacity}; security_id={security_id}"
            ),
            Self::InvalidMarketDepth => {
                formatter.write_str("CME instrument definition market depth must be positive")
            }
            Self::MissingDefinition { security_id } => write!(
                formatter,
                "CME instrument definition is missing for security_id={security_id}"
            ),
            Self::StaleUpdate {
                security_id,
                existing_time_ns,
                received_time_ns,
            } => write!(
                formatter,
                "CME instrument definition update is stale for security_id={security_id}: existing={existing_time_ns}, received={received_time_ns}"
            ),
            Self::AmbiguousUpdate {
                security_id,
                update_time_ns,
            } => write!(
                formatter,
                "CME instrument definition update is ambiguous for security_id={security_id} at timestamp {update_time_ns}"
            ),
        }
    }
}

impl Error for CmeMdpInstrumentDefinitionError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InstrumentDefinitionSlot {
    definition: CmeMdpInstrumentDefinition,
}

/// Fixed-capacity reference-data table keyed by CME `SecurityID`.
///
/// The table uses caller-owned open-addressed storage. It performs no heap
/// allocation or locking after construction, and every lookup is bounded by
/// `CAPACITY`. A definition's tag 779 timestamp must not move backwards. This
/// prevents a delayed replay or duplicate feed from replacing newer reference
/// data while leaving the choice of channel/session boundary to the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentDefinitionTable<const CAPACITY: usize> {
    slots: [Option<InstrumentDefinitionSlot>; CAPACITY],
    len: usize,
}

impl<const CAPACITY: usize> CmeMdpInstrumentDefinitionTable<CAPACITY> {
    /// Creates an empty definition table.
    pub const fn new() -> Result<Self, CmeMdpInstrumentDefinitionError> {
        if CAPACITY == 0 {
            return Err(CmeMdpInstrumentDefinitionError::ZeroCapacity);
        }
        Ok(Self {
            slots: [None; CAPACITY],
            len: 0,
        })
    }

    /// Returns the configured instrument-definition capacity.
    pub const fn capacity(&self) -> usize {
        CAPACITY
    }

    /// Returns the number of definitions currently stored.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the table has no definitions.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a copied definition for one `SecurityID`.
    pub fn get(&self, security_id: i32) -> Option<CmeMdpInstrumentDefinition> {
        self.find_index(security_id)
            .and_then(|index| self.slots[index].map(|slot| slot.definition))
    }

    /// Returns whether a definition exists for one `SecurityID`.
    pub fn contains(&self, security_id: i32) -> bool {
        self.find_index(security_id).is_some()
    }

    /// Iterates copied definitions in table-slot order.
    ///
    /// Slot order is deterministic for a fixed capacity and insertion history,
    /// but callers must not treat it as exchange order. Sort or index by
    /// `security_id` outside the hot path when presentation order is required.
    pub fn iter(&self) -> impl Iterator<Item = CmeMdpInstrumentDefinition> + '_ {
        self.slots
            .iter()
            .filter_map(|slot| slot.map(|value| value.definition))
    }

    /// Applies an initial, modify, or delete definition update.
    ///
    /// The timestamp check occurs before mutation. A duplicate update at the
    /// same timestamp is harmless and returns `Duplicate`; a changed payload at
    /// that timestamp is rejected as stale because the feed does not provide a
    /// deterministic ordering between the two values.
    pub fn apply(
        &mut self,
        action: CmeMdpInstrumentDefinitionAction,
        definition: CmeMdpInstrumentDefinition,
    ) -> Result<CmeMdpInstrumentDefinitionApply, CmeMdpInstrumentDefinitionError> {
        if definition.market_depth == 0 {
            return Err(CmeMdpInstrumentDefinitionError::InvalidMarketDepth);
        }
        let existing_index = self.find_index(definition.security_id);
        match action {
            CmeMdpInstrumentDefinitionAction::Initial => match existing_index {
                None => {
                    self.insert(definition)?;
                    Ok(CmeMdpInstrumentDefinitionApply::Inserted)
                }
                Some(index) => self.replace_existing(index, definition),
            },
            CmeMdpInstrumentDefinitionAction::Modify => {
                let index =
                    existing_index.ok_or(CmeMdpInstrumentDefinitionError::MissingDefinition {
                        security_id: definition.security_id,
                    })?;
                self.replace_existing(index, definition)
            }
            CmeMdpInstrumentDefinitionAction::Delete => {
                let index =
                    existing_index.ok_or(CmeMdpInstrumentDefinitionError::MissingDefinition {
                        security_id: definition.security_id,
                    })?;
                let previous = self.slots[index]
                    .expect("definition slot exists")
                    .definition;
                if definition.last_update_time_ns < previous.last_update_time_ns {
                    return Err(CmeMdpInstrumentDefinitionError::StaleUpdate {
                        security_id: definition.security_id,
                        existing_time_ns: previous.last_update_time_ns,
                        received_time_ns: definition.last_update_time_ns,
                    });
                }
                self.slots[index] = None;
                self.len -= 1;
                self.rehash_after_remove(index);
                Ok(CmeMdpInstrumentDefinitionApply::Deleted { previous })
            }
        }
    }

    /// Removes a definition without fabricating a wire update.
    pub fn remove(
        &mut self,
        security_id: i32,
    ) -> Result<CmeMdpInstrumentDefinition, CmeMdpInstrumentDefinitionError> {
        let index = self
            .find_index(security_id)
            .ok_or(CmeMdpInstrumentDefinitionError::MissingDefinition { security_id })?;
        let previous = self.slots[index]
            .expect("definition slot exists")
            .definition;
        self.slots[index] = None;
        self.len -= 1;
        self.rehash_after_remove(index);
        Ok(previous)
    }

    /// Clears all definitions without reallocating.
    pub const fn reset(&mut self) {
        self.slots = [None; CAPACITY];
        self.len = 0;
    }

    fn replace_existing(
        &mut self,
        index: usize,
        definition: CmeMdpInstrumentDefinition,
    ) -> Result<CmeMdpInstrumentDefinitionApply, CmeMdpInstrumentDefinitionError> {
        let previous = self.slots[index]
            .expect("definition slot exists")
            .definition;
        if definition.last_update_time_ns < previous.last_update_time_ns {
            return Err(CmeMdpInstrumentDefinitionError::StaleUpdate {
                security_id: definition.security_id,
                existing_time_ns: previous.last_update_time_ns,
                received_time_ns: definition.last_update_time_ns,
            });
        }
        if definition == previous {
            return Ok(CmeMdpInstrumentDefinitionApply::Duplicate);
        }
        if definition.last_update_time_ns == previous.last_update_time_ns {
            return Err(CmeMdpInstrumentDefinitionError::AmbiguousUpdate {
                security_id: definition.security_id,
                update_time_ns: definition.last_update_time_ns,
            });
        }
        self.slots[index] = Some(InstrumentDefinitionSlot { definition });
        Ok(CmeMdpInstrumentDefinitionApply::Updated { previous })
    }

    fn insert(
        &mut self,
        definition: CmeMdpInstrumentDefinition,
    ) -> Result<(), CmeMdpInstrumentDefinitionError> {
        let start = Self::hash(definition.security_id);
        for offset in 0..CAPACITY {
            let index = (start + offset) % CAPACITY;
            if self.slots[index].is_none() {
                self.slots[index] = Some(InstrumentDefinitionSlot { definition });
                self.len += 1;
                return Ok(());
            }
        }
        Err(CmeMdpInstrumentDefinitionError::CapacityExceeded {
            security_id: definition.security_id,
            capacity: CAPACITY,
        })
    }

    fn hash(security_id: i32) -> usize {
        let value = (security_id as u32).wrapping_mul(0x9e37_79b9);
        value as usize % CAPACITY
    }

    fn find_index(&self, security_id: i32) -> Option<usize> {
        if CAPACITY == 0 {
            return None;
        }
        let start = Self::hash(security_id);
        for offset in 0..CAPACITY {
            let index = (start + offset) % CAPACITY;
            match self.slots[index] {
                Some(slot) if slot.definition.security_id == security_id => return Some(index),
                None => return None,
                Some(_) => {}
            }
        }
        None
    }

    fn rehash_after_remove(&mut self, removed: usize) {
        if CAPACITY == 0 {
            return;
        }
        let mut index = (removed + 1) % CAPACITY;
        while let Some(slot) = self.slots[index].take() {
            self.len -= 1;
            self.insert(slot.definition)
                .expect("rehash has a removed slot");
            index = (index + 1) % CAPACITY;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_price_scale_applies_display_factor_without_rounding() {
        let cents = CmeMdpDecimalPriceScale::new(2).unwrap();
        assert_eq!(
            cents.normalize_globex_price(113_700 * 1_000_000_000, 10_000_000),
            Ok(113_700)
        );
        assert_eq!(
            cents.normalize_globex_tick(Some(25 * 1_000_000_000), 10_000_000),
            Ok(Some(25))
        );

        let mills = CmeMdpDecimalPriceScale::new(3).unwrap();
        assert_eq!(
            mills.normalize_globex_price(9_886_500_000_000, 10_000_000),
            Ok(98_865)
        );
        assert_eq!(
            mills.normalize_globex_tick(Some(500_000_000), 10_000_000),
            Ok(Some(5))
        );
    }

    #[test]
    fn decimal_price_scale_preserves_negative_prices_and_optional_ticks() {
        let integer = CmeMdpDecimalPriceScale::new(0).unwrap();
        assert_eq!(
            integer.normalize_globex_price(-25_000_000_000, 1_000_000_000),
            Ok(-25)
        );
        assert_eq!(integer.normalize_globex_tick(None, 1_000_000_000), Ok(None));
    }

    #[test]
    fn decimal_price_scale_rejects_unsupported_or_inexact_values() {
        assert_eq!(
            CmeMdpDecimalPriceScale::new(19),
            Err(CmeMdpPriceNormalizationError::InvalidScale { decimal_places: 19 })
        );
        let integer = CmeMdpDecimalPriceScale::new(0).unwrap();
        assert_eq!(
            integer.normalize_globex_price(1, 1_000_000_000),
            Err(CmeMdpPriceNormalizationError::PrecisionLoss)
        );
        assert_eq!(
            CmeMdpDecimalPriceScale::new(18)
                .unwrap()
                .normalize_globex_price(i64::MAX, i64::MAX),
            Err(CmeMdpPriceNormalizationError::Overflow)
        );
        assert_eq!(
            integer.normalize_globex_price(1, 0),
            Err(CmeMdpPriceNormalizationError::InvalidDisplayFactor)
        );
        assert_eq!(
            integer.normalize_globex_tick(Some(0), 1_000_000_000),
            Err(CmeMdpPriceNormalizationError::InvalidTick)
        );
        assert_eq!(
            CmeMdpDecimalPriceScale::for_display_format(2, CmeMdpPriceDisplayFormat::Fractional),
            Err(CmeMdpPriceNormalizationError::FractionalProduct)
        );
        assert_eq!(
            CmeMdpDecimalPriceScale::for_display_format(2, CmeMdpPriceDisplayFormat::Unknown),
            Err(CmeMdpPriceNormalizationError::UnknownDisplayFormat)
        );
    }

    fn definition(security_id: i32, update_time_ns: u64) -> CmeMdpInstrumentDefinition {
        CmeMdpInstrumentDefinition::new(security_id, 7, 2, 10, update_time_ns, 17).unwrap()
    }

    #[test]
    fn maps_wire_actions_and_rejects_zero_depth() {
        assert_eq!(
            CmeMdpInstrumentDefinitionAction::from_wire(b'M'),
            Some(CmeMdpInstrumentDefinitionAction::Modify)
        );
        assert_eq!(
            CmeMdpInstrumentDefinitionAction::from_wire(b'D'),
            Some(CmeMdpInstrumentDefinitionAction::Delete)
        );
        assert_eq!(
            CmeMdpInstrumentDefinitionAction::from_wire(b'A'),
            Some(CmeMdpInstrumentDefinitionAction::Initial)
        );
        assert_eq!(CmeMdpInstrumentDefinitionAction::from_wire(b'X'), None);
        assert_eq!(CmeMdpInstrumentDefinitionAction::Initial.wire_value(), None);
        assert_eq!(
            CmeMdpInstrumentDefinition::new(1, 1, 1, 0, 1, 17),
            Err(CmeMdpInstrumentDefinitionError::InvalidMarketDepth)
        );
    }

    fn definition_message(
        template_id: u16,
        root_block_length: usize,
        action: u8,
        feed: &[u8],
        trailing_groups: &[u16],
    ) -> Vec<u8> {
        let mut bytes = Vec::new();
        for field in [root_block_length as u16, template_id, 1, 13] {
            bytes.extend_from_slice(&field.to_le_bytes());
        }
        let mut root = vec![0_u8; root_block_length];
        root[5] = action;
        root[6..14].copy_from_slice(&1234_u64.to_le_bytes());
        root[14] = 17;
        root[15..17].copy_from_slice(&7_i16.to_le_bytes());
        root[17] = 2;
        root[35..39].copy_from_slice(b"ESM6");
        root[39..55].fill(b' ');
        root[55..59].copy_from_slice(&42_i32.to_le_bytes());
        bytes.extend_from_slice(&root);
        bytes.extend_from_slice(&[9, 0, 0]); // NoEvents
        bytes.extend_from_slice(&[4, 0, 1]); // One NoMDFeedTypes entry
        bytes.extend_from_slice(feed);
        bytes.extend_from_slice(&[4, 0, 0]); // NoInstAttrib
        bytes.extend_from_slice(&[5, 0, 0]); // NoLotTypeRules
        for block_length in trailing_groups {
            bytes.extend_from_slice(&block_length.to_le_bytes());
            bytes.push(0);
        }
        bytes
    }

    fn definition_with_eligibility(flags: u32) -> Vec<u8> {
        let mut wire = futures_definition(b'A', b"GBX\x0a");
        let root_length = usize::from(u16::from_le_bytes([wire[0], wire[1]]));
        let attributes_offset = 8 + root_length + 10;
        wire[attributes_offset + 2] = 1;
        wire.splice(
            attributes_offset + 3..attributes_offset + 3,
            flags.to_le_bytes(),
        );
        wire
    }

    fn option_definition_with_underlying() -> Vec<u8> {
        let mut wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        let underlyings_offset = 8 + 221 + 3 + 7 + 3 + 3;
        wire[underlyings_offset + 2] = 1;
        let mut entry = Vec::with_capacity(24);
        entry.extend_from_slice(&901_i32.to_le_bytes());
        entry.extend_from_slice(b"ESH7                ");
        wire.splice(underlyings_offset + 3..underlyings_offset + 3, entry);
        wire
    }

    fn spread_definition_with_leg() -> Vec<u8> {
        let mut wire = definition_message(56, 255, b'A', b"GBX\x0a", &[18]);
        let legs_offset = 8 + 255 + 3 + 7 + 3 + 3;
        wire[legs_offset + 2] = 1;
        let mut entry = Vec::with_capacity(18);
        entry.extend_from_slice(&902_i32.to_le_bytes());
        entry.extend_from_slice(&[2, 3]); // sell three leg contracts
        entry.extend_from_slice(&(-125_i64).to_le_bytes());
        entry.extend_from_slice(&1500_i32.to_le_bytes());
        wire.splice(legs_offset + 3..legs_offset + 3, entry);
        wire
    }

    fn repo_definition_with_related_instrument() -> Vec<u8> {
        let mut wire = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        let related_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3;
        wire[related_offset + 2] = 1;
        let mut entry = Vec::with_capacity(32);
        entry.extend_from_slice(&903_i32.to_le_bytes());
        entry.extend_from_slice(b"REPO-AON            ");
        entry.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
        wire.splice(related_offset + 3..related_offset + 3, entry);
        wire
    }

    fn repo_definition_with_underlying() -> Vec<u8> {
        let mut wire = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        let underlyings_offset = 8 + 276 + 3 + 7 + 3 + 3;
        wire[underlyings_offset + 2] = 1;
        let mut entry = vec![b' '; 118];
        entry[0..5].copy_from_slice(b"TBOND");
        entry[20..24].copy_from_slice(&905_i32.to_le_bytes());
        entry[24..36].copy_from_slice(b"US91282CJL63");
        entry[36..40].copy_from_slice(&4_i32.to_le_bytes());
        entry[40..52].copy_from_slice(b"UST 4.5 2033");
        entry[70..76].copy_from_slice(b"TBOND ");
        entry[78..80].copy_from_slice(b"US");
        entry[80..102].copy_from_slice(b"UNITED STATES TREASURY");
        entry[105] = 30;
        entry[106..108].copy_from_slice(&45_u16.to_le_bytes());
        entry[108..116].copy_from_slice(&0x2122_2324_2526_2728_u64.to_le_bytes());
        entry[116..118].copy_from_slice(&20_000_u16.to_le_bytes());
        wire.splice(underlyings_offset + 3..underlyings_offset + 3, entry);
        wire
    }

    fn repo_definition_with_broken_date() -> Vec<u8> {
        let mut wire = repo_definition_with_related_instrument();
        let broken_dates_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3 + 3 + 32;
        wire[broken_dates_offset + 2] = 1;
        let mut entry = Vec::with_capacity(16);
        entry.extend_from_slice(&0x1112_1314_1516_1718_u64.to_le_bytes());
        entry.extend_from_slice(&904_i32.to_le_bytes());
        entry.extend_from_slice(&20_000_u16.to_le_bytes());
        entry.extend_from_slice(&20_030_u16.to_le_bytes());
        wire.splice(broken_dates_offset + 3..broken_dates_offset + 3, entry);
        wire
    }

    fn futures_definition(action: u8, feed: &[u8]) -> Vec<u8> {
        definition_message(54, FUTURES_DEFINITION_BLOCK_LEN, action, feed, &[])
    }

    #[test]
    fn decodes_v13_futures_definition_using_gbx_depth() {
        let wire = futures_definition(b'A', b"GBX\x0a");
        let message = SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap();
        assert_eq!(
            decode_cme_mdp_futures_definition(message),
            Ok(CmeMdpDecodedInstrumentDefinition {
                action: CmeMdpInstrumentDefinitionAction::Initial,
                definition: CmeMdpInstrumentDefinition::new(42, 7, 2, 10, 1234, 17).unwrap(),
            })
        );
    }

    #[test]
    fn price_metadata_uses_the_template_specific_v13_root_offsets() {
        let mut cases = [
            (
                definition_message(54, 224, b'A', b"GBX\x0a", &[]),
                91,
                99,
                false,
            ),
            (
                definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]),
                111,
                127,
                true,
            ),
            (
                definition_message(56, 255, b'A', b"GBX\x0a", &[18]),
                94,
                102,
                true,
            ),
            (
                definition_message(57, 338, b'A', b"GBX\x0a", &[]),
                86,
                94,
                true,
            ),
            (
                definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]),
                86,
                94,
                false,
            ),
            (
                definition_message(63, 337, b'A', b"GBX\x0a", &[18]),
                89,
                97,
                false,
            ),
        ];
        for (index, (wire, increment_offset, factor_offset, optional)) in
            cases.iter_mut().enumerate()
        {
            if wire[2..4] == 63_u16.to_le_bytes() {
                let lot_rules_offset = 8 + 337 + 3 + 7 + 3;
                wire[lot_rules_offset] = 9;
            }
            let root = &mut wire[8..];
            let increment = 123_456_000_i64 + index as i64;
            let factor = 1_000_000_000_i64 + index as i64;
            root[*increment_offset..*increment_offset + 8]
                .copy_from_slice(&increment.to_le_bytes());
            root[*factor_offset..*factor_offset + 8].copy_from_slice(&factor.to_le_bytes());
            let decoded = decode_cme_mdp_instrument_definition_with_price_metadata(
                SbeMessage::decode(wire, CME_MDP_BYTE_ORDER).unwrap(),
            )
            .unwrap();
            assert_eq!(
                decoded.price.min_price_increment_mantissa,
                Some(increment),
                "template {}",
                wire[2]
            );
            assert_eq!(decoded.price.display_factor_mantissa, factor);
            assert_eq!(*optional, matches!(wire[2], 55..=57));
            let display = decode_cme_mdp_instrument_definition_with_price_display(
                SbeMessage::decode(wire, CME_MDP_BYTE_ORDER).unwrap(),
            )
            .unwrap();
            assert_eq!(display.display_format, CmeMdpPriceDisplayFormat::Unknown);
        }

        let mut optional_null = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        optional_null[8 + 111..8 + 119].copy_from_slice(&i64::MAX.to_le_bytes());
        assert_eq!(
            decode_cme_mdp_instrument_definition_with_price_metadata(
                SbeMessage::decode(&optional_null, CME_MDP_BYTE_ORDER).unwrap(),
            )
            .unwrap()
            .price
            .min_price_increment_mantissa,
            None
        );
    }

    #[test]
    fn price_display_decoder_reports_fractional_decimal_and_unknown_formats() {
        let fractional_wire = definition_with_eligibility(1 << 11);
        let fractional = decode_cme_mdp_instrument_definition_with_price_display(
            SbeMessage::decode(&fractional_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(
            fractional.display_format,
            CmeMdpPriceDisplayFormat::Fractional
        );

        let non_fractional_wire = definition_with_eligibility(1);
        let non_fractional = decode_cme_mdp_instrument_definition_with_price_display(
            SbeMessage::decode(&non_fractional_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(
            non_fractional.display_format,
            CmeMdpPriceDisplayFormat::NonFractional
        );

        let unknown_wire = futures_definition(b'A', b"GBX\x0a");
        let unknown = decode_cme_mdp_instrument_definition_with_price_display(
            SbeMessage::decode(&unknown_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(unknown.display_format, CmeMdpPriceDisplayFormat::Unknown);
    }

    #[test]
    fn option_tick_rule_distinguishes_null_standard_and_vtt_codes() {
        let cases = [
            (u8::MAX, CmeMdpOptionTickRule::NotVttEligible),
            (0, CmeMdpOptionTickRule::Standard),
            (17, CmeMdpOptionTickRule::Variable { code: 17 }),
        ];

        for (wire_value, expected) in cases {
            let mut wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
            wire[8 + 135] = wire_value;
            let decoded = decode_cme_mdp_option_definition_with_tick_rule(
                SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
            )
            .unwrap();
            assert_eq!(decoded.tick_rule, expected);
        }

        let wrong_template = futures_definition(b'A', b"GBX\x0a");
        assert!(matches!(
            decode_cme_mdp_option_definition_with_tick_rule(
                SbeMessage::decode(&wrong_template, CME_MDP_BYTE_ORDER).unwrap(),
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)
        ));
    }

    #[test]
    fn option_pricing_decoder_preserves_decimal9_strike_and_null() {
        let mut populated = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        populated[8 + 80..8 + 88].copy_from_slice(&(-12_345_000_000_i64).to_le_bytes());
        let decoded = decode_cme_mdp_option_definition_with_pricing(
            SbeMessage::decode(&populated, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.strike_price_mantissa, Some(-12_345_000_000));

        let mut null = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        null[8 + 80..8 + 88].copy_from_slice(&i64::MAX.to_le_bytes());
        let decoded = decode_cme_mdp_option_definition_with_pricing(
            SbeMessage::decode(&null, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.strike_price_mantissa, None);

        let wrong_template = futures_definition(b'A', b"GBX\x0a");
        assert!(matches!(
            decode_cme_mdp_option_definition_with_pricing(
                SbeMessage::decode(&wrong_template, CME_MDP_BYTE_ORDER).unwrap(),
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)
        ));
    }

    #[test]
    fn option_strike_uses_only_the_matching_underlying_future_factor() {
        let mut option_wire = option_definition_with_underlying();
        option_wire[8 + 80..8 + 88].copy_from_slice(&(120_i64 * 1_000_000_000).to_le_bytes());
        let option = decode_cme_mdp_option_definition_with_pricing_and_underlyings(
            SbeMessage::decode(&option_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();

        let mut future_wire = futures_definition(b'A', b"GBX\x0a");
        future_wire[8 + 55..8 + 59].copy_from_slice(&901_i32.to_le_bytes());
        future_wire[8 + 99..8 + 107].copy_from_slice(&10_000_000_i64.to_le_bytes());
        let future = decode_cme_mdp_futures_definition_with_price_display(
            SbeMessage::decode(&future_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();

        assert_eq!(
            normalize_cme_mdp_option_strike(
                option,
                future,
                CmeMdpDecimalPriceScale::new(2).unwrap()
            ),
            Ok(Some(120))
        );

        let mut unrelated_future_wire = future_wire.clone();
        unrelated_future_wire[8 + 55..8 + 59].copy_from_slice(&902_i32.to_le_bytes());
        let unrelated_future = decode_cme_mdp_futures_definition_with_price_display(
            SbeMessage::decode(&unrelated_future_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(
            normalize_cme_mdp_option_strike(
                option,
                unrelated_future,
                CmeMdpDecimalPriceScale::new(2).unwrap()
            ),
            Err(
                CmeMdpOptionStrikeNormalizationError::UnderlyingSecurityIdMismatch {
                    expected_security_id: 901,
                    actual_security_id: 902,
                }
            )
        );

        let empty_option_wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        let empty_option = decode_cme_mdp_option_definition_with_pricing_and_underlyings(
            SbeMessage::decode(&empty_option_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(
            normalize_cme_mdp_option_strike(
                empty_option,
                future,
                CmeMdpDecimalPriceScale::new(2).unwrap()
            ),
            Err(CmeMdpOptionStrikeNormalizationError::UnderlyingCount { count: 0 })
        );
    }

    #[test]
    fn current_vtt_tables_use_exact_globex_decimal9_boundaries() {
        const SCALE: i64 = 1_000_000_000;
        let cases = [
            (1, 500 * SCALE, 5 * SCALE),
            (1, 500 * SCALE + 1, 10 * SCALE),
            (2, 5 * SCALE, 500_000_000),
            (2, 5 * SCALE + 1, SCALE),
            (3, 10 * SCALE, SCALE),
            (3, 10 * SCALE + 1, 2 * SCALE),
            (4, 500 * SCALE, 5 * SCALE),
            (4, 500 * SCALE + 1, 25 * SCALE),
            (10, 300 * SCALE, 5 * SCALE),
            (10, 300 * SCALE + 1, 25 * SCALE),
            (11, -300 * SCALE, 5 * SCALE),
            (11, -300 * SCALE - 1, 10 * SCALE),
            (12, -5 * SCALE, 250_000_000),
            (12, -5 * SCALE - 1, 500_000_000),
            (13, 25 * SCALE, SCALE),
            (13, 25 * SCALE + 1, 5 * SCALE),
            (14, -25 * SCALE, 2_500_000_000),
            (14, -25 * SCALE - 1, 5 * SCALE),
            (15, 1_000 * SCALE, 5 * SCALE),
            (15, 1_000 * SCALE + 1, 25 * SCALE),
            (16, -5_000 * SCALE, 25 * SCALE),
            (16, -5_000 * SCALE - 1, 50 * SCALE),
            (17, -10_000 * SCALE, 25 * SCALE),
            (17, -2_000 * SCALE, 10 * SCALE),
            (17, -500 * SCALE, 5 * SCALE),
            (17, 500 * SCALE + 1, 10 * SCALE),
            (17, 2_000 * SCALE + 1, 25 * SCALE),
            (17, 10_000 * SCALE + 1, 50 * SCALE),
            (18, -50_000 * SCALE, 50 * SCALE),
            (18, -10_000 * SCALE, 25 * SCALE),
            (18, -500 * SCALE, 5 * SCALE),
            (18, 500 * SCALE + 1, 25 * SCALE),
            (18, 10_000 * SCALE + 1, 50 * SCALE),
            (18, 50_000 * SCALE + 1, 100 * SCALE),
        ];

        for (code, price, expected_tick) in cases {
            let table = CmeMdpVariableTickTable::from_code(code).unwrap();
            assert_eq!(
                table.tick_mantissa_for_price(price),
                Ok(expected_tick),
                "VTT {code} at Decimal9 price {price}"
            );
        }
    }

    #[test]
    fn vtt_table_selection_rejects_codes_without_a_published_table() {
        for code in [0, 5, 9, 19, u8::MAX] {
            assert_eq!(
                CmeMdpVariableTickTable::from_code(code),
                Err(CmeMdpPriceNormalizationError::UnsupportedVariableTickRule { code })
            );
        }
    }

    #[test]
    fn vtt_tick_normalization_uses_globex_price_then_display_factor() {
        let table = CmeMdpVariableTickTable::from_code(1).unwrap();
        assert_eq!(
            table.normalize_tick_for_price(510_000_000_000, 10_000_000, 2),
            Ok(10)
        );
        assert_eq!(
            table.normalize_tick_for_price(510_000_000_000, 0, 2),
            Err(CmeMdpPriceNormalizationError::InvalidDisplayFactor)
        );
    }

    #[test]
    fn malformed_price_display_attribute_preserves_decode_failure() {
        let mut wire = definition_with_eligibility(1 << 11);
        wire.truncate(wire.len() - 4);
        assert!(matches!(
            decode_cme_mdp_instrument_definition_with_price_display(
                SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
        ));
    }

    #[test]
    fn decoded_definition_applies_to_the_existing_identity_directory() {
        let wire = futures_definition(b'A', b"GBX\x0a");
        let decoded = decode_cme_mdp_futures_definition_with_symbol(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.symbol, &wire[8 + 35..8 + 55]);
        let mut directory = CmeMdpInstrumentDirectory::<4, 16>::new().unwrap();
        assert_eq!(
            decoded.apply_to_directory(&mut directory),
            Ok(CmeMdpInstrumentDirectoryApply::Inserted)
        );
        let identity = directory.get(42).unwrap();
        assert_eq!(identity.symbol(), b"ESM6");
        assert_eq!(identity.definition().market_depth, 10);

        let mut modify_wire = futures_definition(b'M', b"GBX\x0c");
        modify_wire[8 + 6..8 + 14].copy_from_slice(&1235_u64.to_le_bytes());
        let modify = decode_cme_mdp_futures_definition_with_symbol(
            SbeMessage::decode(&modify_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            modify.apply_to_directory(&mut directory),
            Ok(CmeMdpInstrumentDirectoryApply::Updated { .. })
        ));
        assert_eq!(directory.get(42).unwrap().definition().market_depth, 12);

        let mut delete_wire = futures_definition(b'D', b"GBX\x0c");
        delete_wire[8 + 6..8 + 14].copy_from_slice(&1236_u64.to_le_bytes());
        let delete = decode_cme_mdp_futures_definition_with_symbol(
            SbeMessage::decode(&delete_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            delete.apply_to_directory(&mut directory),
            Ok(CmeMdpInstrumentDirectoryApply::Deleted { .. })
        ));
        assert!(directory.get(42).is_none());
    }

    #[test]
    fn decodes_option_and_spread_templates_with_their_trailing_groups() {
        let option_wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        let option = decode_cme_mdp_option_definition_with_symbol(
            SbeMessage::decode(&option_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(option.symbol, &option_wire[8 + 35..8 + 55]);
        assert_eq!(option.decoded.definition.security_id, 42);
        assert_eq!(option.decoded.definition.market_depth, 10);

        let mut spread_wire = definition_message(56, 255, b'M', b"GBX\x0c", &[18]);
        spread_wire[8 + 6..8 + 14].copy_from_slice(&1235_u64.to_le_bytes());
        let decoded = decode_cme_mdp_spread_definition_with_symbol(
            SbeMessage::decode(&spread_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(
            decoded.decoded.action,
            CmeMdpInstrumentDefinitionAction::Modify
        );
        assert_eq!(decoded.decoded.definition.market_depth, 12);

        let mut directory = CmeMdpInstrumentDirectory::<4, 16>::new().unwrap();
        assert_eq!(
            option.apply_to_directory(&mut directory),
            Ok(CmeMdpInstrumentDirectoryApply::Inserted)
        );
        assert!(matches!(
            decoded.apply_to_directory(&mut directory),
            Ok(CmeMdpInstrumentDirectoryApply::Updated { .. })
        ));
        assert_eq!(directory.get(42).unwrap().symbol(), b"ESM6");
    }

    #[test]
    fn option_decoder_preserves_borrowed_underlying_id_and_symbol() {
        let wire = option_definition_with_underlying();
        let decoded = decode_cme_mdp_option_definition_with_underlyings(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.definition.decoded.definition.security_id, 42);
        assert_eq!(decoded.underlyings.len(), 1);
        let underlying = decoded.underlyings.get(0).unwrap();
        assert_eq!(underlying.security_id, 901);
        assert_eq!(underlying.symbol, b"ESH7                ");
        assert!(decoded.underlyings.get(1).is_none());

        let empty = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        assert!(decode_cme_mdp_option_definition_with_underlyings(
            SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap()
        .underlyings
        .is_empty());
    }

    #[test]
    fn option_underlying_decoder_rejects_short_or_truncated_rows() {
        let mut short_group = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        let underlyings_offset = 8 + 221 + 3 + 7 + 3 + 3;
        short_group[underlyings_offset..underlyings_offset + 2]
            .copy_from_slice(&23_u16.to_le_bytes());
        assert!(matches!(
            decode_cme_mdp_option_definition_with_underlyings(
                SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
                declared: 23,
                minimum: 24,
            })
        ));

        let mut truncated = option_definition_with_underlying();
        truncated.truncate(truncated.len() - 10);
        assert!(decode_cme_mdp_option_definition_with_underlyings(
            SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .is_err());
    }

    #[test]
    fn spread_decoder_preserves_leg_values_and_null_sentinels() {
        let wire = spread_definition_with_leg();
        let decoded = decode_cme_mdp_spread_definition_with_legs(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.definition.decoded.definition.security_id, 42);
        assert_eq!(decoded.legs.len(), 1);
        assert_eq!(
            decoded.legs.get(0),
            Some(CmeMdpSpreadLeg {
                security_id: 902,
                side: 2,
                ratio_quantity: Some(3),
                price_mantissa: Some(-125),
                option_delta_mantissa: Some(1500),
            })
        );
        assert!(decoded.legs.get(1).is_none());

        let mut null_leg = spread_definition_with_leg();
        let legs_offset = 8 + 255 + 3 + 7 + 3 + 3;
        let entry_offset = legs_offset + 3;
        null_leg[entry_offset + 5] = u8::MAX;
        null_leg[entry_offset + 6..entry_offset + 14].copy_from_slice(&i64::MIN.to_le_bytes());
        null_leg[entry_offset + 14..entry_offset + 18].copy_from_slice(&i32::MIN.to_le_bytes());
        assert_eq!(
            decode_cme_mdp_spread_definition_with_legs(
                SbeMessage::decode(&null_leg, CME_MDP_BYTE_ORDER).unwrap(),
            )
            .unwrap()
            .legs
            .get(0),
            Some(CmeMdpSpreadLeg {
                security_id: 902,
                side: 2,
                ratio_quantity: None,
                price_mantissa: None,
                option_delta_mantissa: None,
            })
        );
    }

    #[test]
    fn spread_leg_decoder_rejects_short_or_truncated_rows() {
        let mut short_group = definition_message(56, 255, b'A', b"GBX\x0a", &[18]);
        let legs_offset = 8 + 255 + 3 + 7 + 3 + 3;
        short_group[legs_offset..legs_offset + 2].copy_from_slice(&17_u16.to_le_bytes());
        assert!(matches!(
            decode_cme_mdp_spread_definition_with_legs(
                SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
                declared: 17,
                minimum: 18,
            })
        ));

        let mut truncated = spread_definition_with_leg();
        truncated.truncate(truncated.len() - 8);
        assert!(decode_cme_mdp_spread_definition_with_legs(
            SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .is_err());
    }

    #[test]
    fn repo_decoder_preserves_related_instrument_id_symbol_and_guid() {
        let wire = repo_definition_with_related_instrument();
        let decoded = decode_cme_mdp_repo_definition_with_related_instruments(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.definition.decoded.definition.security_id, 42);
        assert_eq!(decoded.related_instruments.len(), 1);
        assert_eq!(
            decoded.related_instruments.get(0),
            Some(CmeMdpRepoRelatedInstrument {
                security_id: 903,
                symbol: b"REPO-AON            ",
                instrument_guid: Some(0x0102_0304_0506_0708),
            })
        );
        assert!(decoded.related_instruments.get(1).is_none());

        let mut null_guid = repo_definition_with_related_instrument();
        let related_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3;
        null_guid[related_offset + 3 + 24..related_offset + 3 + 32]
            .copy_from_slice(&u64::MAX.to_le_bytes());
        assert_eq!(
            decode_cme_mdp_repo_definition_with_related_instruments(
                SbeMessage::decode(&null_guid, CME_MDP_BYTE_ORDER).unwrap(),
            )
            .unwrap()
            .related_instruments
            .get(0)
            .unwrap()
            .instrument_guid,
            None
        );

        let empty = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        assert!(decode_cme_mdp_repo_definition_with_related_instruments(
            SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap()
        .related_instruments
        .is_empty());
    }

    #[test]
    fn repo_related_instrument_decoder_rejects_short_or_truncated_rows() {
        let mut short_group = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        let related_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3;
        short_group[related_offset..related_offset + 2].copy_from_slice(&31_u16.to_le_bytes());
        assert!(matches!(
            decode_cme_mdp_repo_definition_with_related_instruments(
                SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
                declared: 31,
                minimum: 32,
            })
        ));

        let mut truncated = repo_definition_with_related_instrument();
        truncated.truncate(truncated.len() - 8);
        assert!(decode_cme_mdp_repo_definition_with_related_instruments(
            SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .is_err());
    }

    #[test]
    fn repo_definition_relationship_decoder_preserves_broken_dates() {
        let wire = repo_definition_with_broken_date();
        let decoded = decode_cme_mdp_repo_definition_with_relationships(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.related_instruments.len(), 1);
        assert_eq!(decoded.broken_dates.len(), 1);
        assert_eq!(
            decoded.broken_dates.get(0),
            Some(CmeMdpRepoBrokenDate {
                guid: 0x1112_1314_1516_1718,
                security_id: 904,
                start_date_days: 20_000,
                end_date_days: 20_030,
            })
        );
        assert!(decoded.broken_dates.get(1).is_none());

        let empty = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        assert!(decode_cme_mdp_repo_definition_with_relationships(
            SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap()
        .broken_dates
        .is_empty());
    }

    #[test]
    fn repo_broken_date_decoder_rejects_short_or_truncated_rows() {
        let mut short_group = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        let broken_dates_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3 + 3;
        short_group[broken_dates_offset..broken_dates_offset + 2]
            .copy_from_slice(&15_u16.to_le_bytes());
        assert!(matches!(
            decode_cme_mdp_repo_definition_with_relationships(
                SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
                declared: 15,
                minimum: 16,
            })
        ));

        let mut truncated = repo_definition_with_broken_date();
        truncated.truncate(truncated.len() - 4);
        assert!(decode_cme_mdp_repo_definition_with_relationships(
            SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .is_err());
    }

    #[test]
    fn repo_decoder_preserves_collateral_instrument_details() {
        let wire = repo_definition_with_underlying();
        let decoded = decode_cme_mdp_repo_definition_with_underlyings(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.underlyings.len(), 1);
        let mut full_name = [b' '; 30];
        full_name[..12].copy_from_slice(b"UST 4.5 2033");
        let mut issuer = [b' '; 25];
        issuer[..22].copy_from_slice(b"UNITED STATES TREASURY");
        assert_eq!(
            decoded.underlyings.get(0),
            Some(CmeMdpRepoUnderlying {
                security_id: Some(905),
                symbol: b"TBOND               ",
                alternate_id: b"US91282CJL63",
                alternate_id_source: 4,
                full_name: &full_name,
                security_type: b"TBOND   ",
                country_of_issue: b"US",
                issuer: &issuer,
                max_lifetime_years: Some(30),
                min_days_to_maturity: Some(45),
                instrument_guid: Some(0x2122_2324_2526_2728),
                maturity_date_days: Some(20_000),
            })
        );

        let empty = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        let empty = decode_cme_mdp_repo_definition_with_underlyings(
            SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert!(empty.underlyings.is_empty());
        assert_eq!(empty.underlyings.get(0), None);
    }

    #[test]
    fn repo_underlying_decoder_preserves_schema_nulls_and_rejects_bad_rows() {
        let mut nulls = repo_definition_with_underlying();
        let row = 8 + 276 + 3 + 7 + 3 + 3;
        nulls[row + 3 + 20..row + 3 + 24].copy_from_slice(&i32::MIN.to_le_bytes());
        nulls[row + 3 + 105] = u8::MAX;
        nulls[row + 3 + 106..row + 3 + 108].copy_from_slice(&u16::MAX.to_le_bytes());
        nulls[row + 3 + 108..row + 3 + 116].copy_from_slice(&u64::MAX.to_le_bytes());
        nulls[row + 3 + 116..row + 3 + 118].copy_from_slice(&u16::MAX.to_le_bytes());
        let decoded = decode_cme_mdp_repo_definition_with_underlyings(
            SbeMessage::decode(&nulls, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        let underlying = decoded.underlyings.get(0).unwrap();
        assert_eq!(underlying.security_id, None);
        assert_eq!(underlying.max_lifetime_years, None);
        assert_eq!(underlying.min_days_to_maturity, None);
        assert_eq!(underlying.instrument_guid, None);
        assert_eq!(underlying.maturity_date_days, None);

        let mut short_block = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
        let group = 8 + 276 + 3 + 7 + 3 + 3;
        short_block[group..group + 2].copy_from_slice(&117_u16.to_le_bytes());
        assert!(decode_cme_mdp_repo_definition_with_underlyings(
            SbeMessage::decode(&short_block, CME_MDP_BYTE_ORDER).unwrap()
        )
        .is_err());

        let mut truncated = repo_definition_with_underlying();
        truncated.truncate(truncated.len() - 1);
        assert!(decode_cme_mdp_repo_definition_with_underlyings(
            SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap()
        )
        .is_err());
    }

    #[test]
    fn option_and_spread_decoders_reject_missing_schema_groups() {
        let mut option = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        option.truncate(option.len() - 3);
        assert!(matches!(
            decode_cme_mdp_option_definition(
                SbeMessage::decode(&option, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
        ));

        let spread = definition_message(56, 255, b'A', b"GBX\x0a", &[]);
        assert!(matches!(
            decode_cme_mdp_spread_definition(
                SbeMessage::decode(&spread, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
        ));
    }

    #[test]
    fn decodes_fixed_income_and_repo_templates_with_v13_group_tails() {
        let fixed_income = definition_message(57, 338, b'A', b"GBX\x0a", &[]);
        let fixed_income = decode_cme_mdp_fixed_income_definition(
            SbeMessage::decode(&fixed_income, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(fixed_income.definition.security_id, 42);
        assert_eq!(fixed_income.definition.market_depth, 10);

        let repo_wire = definition_message(58, 276, b'A', b"GBX\x0c", &[118, 32, 16]);
        let repo = decode_cme_mdp_repo_definition_with_symbol(
            SbeMessage::decode(&repo_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(repo.symbol, &repo_wire[8 + 35..8 + 55]);
        assert_eq!(repo.decoded.definition.market_depth, 12);
    }

    #[test]
    fn repo_decoder_rejects_missing_broken_date_group() {
        let repo = definition_message(58, 276, b'A', b"GBX\x0c", &[118, 32]);
        assert!(matches!(
            decode_cme_mdp_repo_definition(SbeMessage::decode(&repo, CME_MDP_BYTE_ORDER).unwrap()),
            Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
        ));
    }

    #[test]
    fn decodes_fx_template_and_bounds_its_trading_sessions() {
        let mut fx_wire = definition_message(63, 337, b'A', b"GBX\x0a", &[18]);
        let lot_type_rules_block_length = 8 + 337 + 3 + 7 + 3;
        fx_wire[lot_type_rules_block_length] = 9;
        let sessions_group_offset = lot_type_rules_block_length + 3;
        fx_wire[sessions_group_offset + 2] = 1;
        let mut session = [b' '; 18];
        session[0..2].copy_from_slice(&20_000_u16.to_le_bytes());
        session[2..4].copy_from_slice(&u16::MAX.to_le_bytes());
        session[4..6].copy_from_slice(&20_100_u16.to_le_bytes());
        session[6..18].copy_from_slice(b"US1234567890");
        fx_wire.extend_from_slice(&session);

        let decoded = decode_cme_mdp_fx_definition_with_sessions(
            SbeMessage::decode(&fx_wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.symbol, &fx_wire[8 + 35..8 + 55]);
        assert_eq!(decoded.decoded.definition.appl_id, 7);
        assert_eq!(decoded.trading_sessions.len(), 1);
        assert_eq!(
            decoded.trading_sessions.get(0),
            Some(CmeMdpFxTradingSession {
                trade_date: Some(20_000),
                settlement_date: None,
                maturity_date: Some(20_100),
                security_alt_id: b"US1234567890",
            })
        );
        assert_eq!(decoded.trading_sessions.get(1), None);

        let mut malformed = definition_message(63, 337, b'A', b"GBX\x0a", &[18]);
        malformed[lot_type_rules_block_length] = 9;
        malformed.truncate(malformed.len() - 3);
        assert!(matches!(
            decode_cme_mdp_fx_definition(
                SbeMessage::decode(&malformed, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
        ));
    }

    #[test]
    fn rejects_wrong_profile_missing_gbx_and_malformed_group_tail() {
        let mut wrong_profile = futures_definition(b'A', b"GBX\x0a");
        wrong_profile[2..4].copy_from_slice(&55_u16.to_le_bytes());
        assert_eq!(
            decode_cme_mdp_futures_definition(
                SbeMessage::decode(&wrong_profile, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)
        );

        let missing_gbx = futures_definition(b'A', b"GBI\x02");
        assert_eq!(
            decode_cme_mdp_futures_definition(
                SbeMessage::decode(&missing_gbx, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::MissingGbxDepth)
        );

        let mut malformed_tail = futures_definition(b'A', b"GBX\x0a");
        malformed_tail.pop();
        assert!(matches!(
            decode_cme_mdp_futures_definition(
                SbeMessage::decode(&malformed_tail, CME_MDP_BYTE_ORDER).unwrap()
            ),
            Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
        ));
    }

    #[test]
    fn applies_initial_modify_and_delete_updates() {
        let mut table = CmeMdpInstrumentDefinitionTable::<8>::new().unwrap();
        let initial = definition(123, 10);
        assert_eq!(
            table
                .apply(CmeMdpInstrumentDefinitionAction::Initial, initial)
                .unwrap(),
            CmeMdpInstrumentDefinitionApply::Inserted
        );
        assert_eq!(table.get(123), Some(initial));
        assert_eq!(table.len(), 1);

        let modified = CmeMdpInstrumentDefinition {
            market_depth: 5,
            last_update_time_ns: 11,
            ..initial
        };
        assert!(matches!(
            table.apply(CmeMdpInstrumentDefinitionAction::Modify, modified),
            Ok(CmeMdpInstrumentDefinitionApply::Updated { previous }) if previous == initial
        ));
        assert_eq!(table.get(123), Some(modified));
        assert!(matches!(
            table.apply(
                CmeMdpInstrumentDefinitionAction::Delete,
                definition(123, 12)
            ),
            Ok(CmeMdpInstrumentDefinitionApply::Deleted { previous }) if previous == modified
        ));
        assert!(!table.contains(123));
        assert!(table.is_empty());
    }

    #[test]
    fn stale_and_unknown_updates_fail_without_mutation() {
        let mut table = CmeMdpInstrumentDefinitionTable::<4>::new().unwrap();
        let current = definition(9, 20);
        table
            .apply(CmeMdpInstrumentDefinitionAction::Initial, current)
            .unwrap();
        assert_eq!(
            table.apply(CmeMdpInstrumentDefinitionAction::Modify, definition(9, 19)),
            Err(CmeMdpInstrumentDefinitionError::StaleUpdate {
                security_id: 9,
                existing_time_ns: 20,
                received_time_ns: 19,
            })
        );
        assert_eq!(table.get(9), Some(current));
        assert_eq!(
            table.apply(
                CmeMdpInstrumentDefinitionAction::Modify,
                CmeMdpInstrumentDefinition {
                    market_depth: 5,
                    ..current
                }
            ),
            Err(CmeMdpInstrumentDefinitionError::AmbiguousUpdate {
                security_id: 9,
                update_time_ns: 20,
            })
        );
        assert_eq!(
            table.apply(CmeMdpInstrumentDefinitionAction::Modify, definition(10, 21)),
            Err(CmeMdpInstrumentDefinitionError::MissingDefinition { security_id: 10 })
        );
    }

    #[test]
    fn fixed_capacity_and_rehash_preserve_definitions() {
        let mut table = CmeMdpInstrumentDefinitionTable::<2>::new().unwrap();
        let first = definition(0, 1);
        let second = definition(2, 1);
        table
            .apply(CmeMdpInstrumentDefinitionAction::Initial, first)
            .unwrap();
        table
            .apply(CmeMdpInstrumentDefinitionAction::Initial, second)
            .unwrap();
        assert!(matches!(
            table.apply(CmeMdpInstrumentDefinitionAction::Initial, definition(4, 1)),
            Err(CmeMdpInstrumentDefinitionError::CapacityExceeded { .. })
        ));
        assert_eq!(table.remove(0).unwrap(), first);
        assert_eq!(table.get(2), Some(second));
        assert_eq!(table.iter().count(), 1);
        table.reset();
        assert!(table.is_empty());
    }
}
