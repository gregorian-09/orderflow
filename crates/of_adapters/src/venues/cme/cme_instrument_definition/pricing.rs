//! Exact Decimal9 display scaling, tick-table selection, and option-strike joins.
//!
//! Key declarations and helpers are `CmeMdpDecimalPriceScale`, `CmeMdpPriceNormalizationError`,
//! `normalize_cme_decimal9`, `CmeMdpOptionTickRule`, `CmeMdpVariableTickTable`, plus related
//! private support code. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_instrument_definition` beside `contracts`, `decoder`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use std::{error::Error, fmt};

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
    pub(super) const fn from_wire(value: u8) -> Self {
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
