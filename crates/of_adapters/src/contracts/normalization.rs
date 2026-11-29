//! Checked timestamp and fixed-point conversion primitives for venue profiles.
//!
//! Key declarations and helpers are `NANOS_PER_SECOND`, `TimestampUnit`,
//! `TimestampConversionError`, `fn`, `FixedPointScale`, plus related private support code. The file
//! is grouped under `crates/of_adapters/src/contracts` beside `adapter_config`, `adapter_contract`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use std::error::Error;
use std::fmt;

const NANOS_PER_SECOND: u64 = 1_000_000_000;

/// Wire timestamp unit that can be converted to Orderflow nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimestampUnit {
    /// Whole seconds.
    Seconds,
    /// Whole milliseconds.
    Milliseconds,
    /// Whole microseconds.
    Microseconds,
    /// Whole nanoseconds.
    Nanoseconds,
}

impl TimestampUnit {
    /// Returns the number of nanoseconds represented by one wire unit.
    pub const fn nanoseconds_multiplier(self) -> u64 {
        match self {
            Self::Seconds => NANOS_PER_SECOND,
            Self::Milliseconds => 1_000_000,
            Self::Microseconds => 1_000,
            Self::Nanoseconds => 1,
        }
    }

    /// Converts a non-negative wire timestamp into canonical nanoseconds.
    pub const fn to_nanoseconds(self, value: u64) -> Result<u64, TimestampConversionError> {
        match value.checked_mul(self.nanoseconds_multiplier()) {
            Some(nanoseconds) => Ok(nanoseconds),
            None => Err(TimestampConversionError::Overflow),
        }
    }

    /// Converts canonical nanoseconds to this unit without truncating precision.
    #[allow(clippy::manual_is_multiple_of)]
    pub const fn from_nanoseconds(self, nanoseconds: u64) -> Result<u64, TimestampConversionError> {
        let multiplier = self.nanoseconds_multiplier();
        if nanoseconds % multiplier != 0 {
            return Err(TimestampConversionError::PrecisionLoss { unit: self });
        }
        Ok(nanoseconds / multiplier)
    }
}

/// Failure returned by checked timestamp conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimestampConversionError {
    /// The conversion would exceed the `u64` canonical timestamp range.
    Overflow,
    /// Converting nanoseconds to the requested coarser unit would discard data.
    PrecisionLoss {
        /// Unit that could not represent the exact nanosecond value.
        unit: TimestampUnit,
    },
    /// The subsecond component is not a valid nanosecond fraction.
    InvalidSubsecond {
        /// Supplied subsecond value, which must be less than one second.
        nanoseconds: u64,
    },
}

impl fmt::Display for TimestampConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "timestamp conversion overflowed u64 nanoseconds"),
            Self::PrecisionLoss { unit } => {
                write!(
                    f,
                    "nanosecond timestamp cannot be represented exactly in {unit:?}"
                )
            }
            Self::InvalidSubsecond { nanoseconds } => write!(
                f,
                "subsecond timestamp component {nanoseconds} is not less than one second"
            ),
        }
    }
}

impl Error for TimestampConversionError {}

/// Combines whole seconds and a nanosecond fraction into canonical nanoseconds.
pub const fn combine_timestamp_parts(
    seconds: u64,
    subsecond_nanoseconds: u64,
) -> Result<u64, TimestampConversionError> {
    if subsecond_nanoseconds >= NANOS_PER_SECOND {
        return Err(TimestampConversionError::InvalidSubsecond {
            nanoseconds: subsecond_nanoseconds,
        });
    }
    match seconds.checked_mul(NANOS_PER_SECOND) {
        Some(whole) => match whole.checked_add(subsecond_nanoseconds) {
            Some(timestamp) => Ok(timestamp),
            None => Err(TimestampConversionError::Overflow),
        },
        None => Err(TimestampConversionError::Overflow),
    }
}

/// Checked decimal scale used to convert textual prices or quantities to integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedPointScale {
    decimal_places: u8,
    factor: u64,
}

impl FixedPointScale {
    /// Creates a scale with up to 18 decimal places.
    pub const fn new(decimal_places: u8) -> Result<Self, FixedPointError> {
        if decimal_places > 18 {
            return Err(FixedPointError::InvalidScale { decimal_places });
        }
        let mut factor = 1_u64;
        let mut index = 0;
        while index < decimal_places {
            factor *= 10;
            index += 1;
        }
        Ok(Self {
            decimal_places,
            factor,
        })
    }

    /// Returns the number of digits to the right of the decimal point.
    pub const fn decimal_places(self) -> u8 {
        self.decimal_places
    }

    /// Returns the integer multiplier represented by this scale.
    pub const fn factor(self) -> u64 {
        self.factor
    }
}

/// Failure returned by fixed-point parsing or formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FixedPointError {
    /// More than 18 decimal places were requested.
    InvalidScale {
        /// Requested number of decimal places.
        decimal_places: u8,
    },
    /// The input contained no bytes.
    Empty,
    /// The input contained a sign or decimal point but no digits.
    NoDigits,
    /// The input byte is not part of the supported decimal grammar.
    InvalidCharacter {
        /// Zero-based byte offset of the invalid input.
        offset: usize,
    },
    /// A second decimal point was found.
    MultipleDecimalPoints {
        /// Zero-based byte offset of the second decimal point.
        offset: usize,
    },
    /// The input has non-zero fractional digits beyond the configured scale.
    TooManyFractionalDigits {
        /// Zero-based byte offset of the excess digit.
        offset: usize,
        /// Maximum number of fractional digits accepted.
        max: u8,
    },
    /// The scaled value cannot be represented by `i64`.
    Overflow,
    /// The output slice is shorter than the exact formatted representation.
    BufferTooSmall {
        /// Number of bytes required, excluding no terminator because formatting
        /// does not write one.
        required: usize,
    },
}

impl fmt::Display for FixedPointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScale { decimal_places } => {
                write!(
                    f,
                    "fixed-point scale {decimal_places} exceeds 18 decimal places"
                )
            }
            Self::Empty => write!(f, "fixed-point input is empty"),
            Self::NoDigits => write!(f, "fixed-point input contains no digits"),
            Self::InvalidCharacter { offset } => {
                write!(f, "invalid fixed-point character at byte offset {offset}")
            }
            Self::MultipleDecimalPoints { offset } => {
                write!(
                    f,
                    "second fixed-point decimal point at byte offset {offset}"
                )
            }
            Self::TooManyFractionalDigits { offset, max } => write!(
                f,
                "fixed-point fractional digit at byte offset {offset} exceeds scale {max}"
            ),
            Self::Overflow => write!(f, "fixed-point value overflowed i64"),
            Self::BufferTooSmall { required } => {
                write!(f, "fixed-point output requires {required} bytes")
            }
        }
    }
}

impl Error for FixedPointError {}

/// Parses an ASCII decimal value into an integer at `scale` precision.
///
/// The parser accepts an optional leading sign, an optional decimal point, and
/// digits. It rejects exponent notation, whitespace, invalid bytes, excess
/// fractional precision, and overflow. It never allocates or rounds.
pub fn parse_fixed_point(input: &[u8], scale: FixedPointScale) -> Result<i64, FixedPointError> {
    if input.is_empty() {
        return Err(FixedPointError::Empty);
    }
    let mut index = 0;
    let negative = match input[0] {
        b'-' => {
            index = 1;
            true
        }
        b'+' => {
            index = 1;
            false
        }
        _ => false,
    };
    let mut saw_digit = false;
    let mut decimal_point = false;
    let mut whole = 0_u128;
    let mut fraction = 0_u128;
    let mut fractional_digits = 0_u8;

    while index < input.len() {
        match input[index] {
            b'0'..=b'9' => {
                saw_digit = true;
                let digit = u128::from(input[index] - b'0');
                if decimal_point {
                    if fractional_digits >= scale.decimal_places {
                        if digit != 0 {
                            return Err(FixedPointError::TooManyFractionalDigits {
                                offset: index,
                                max: scale.decimal_places,
                            });
                        }
                    } else {
                        fraction = fraction
                            .checked_mul(10)
                            .and_then(|value| value.checked_add(digit))
                            .ok_or(FixedPointError::Overflow)?;
                        fractional_digits += 1;
                    }
                } else {
                    whole = whole
                        .checked_mul(10)
                        .and_then(|value| value.checked_add(digit))
                        .ok_or(FixedPointError::Overflow)?;
                }
            }
            b'.' if !decimal_point => decimal_point = true,
            b'.' => {
                return Err(FixedPointError::MultipleDecimalPoints { offset: index });
            }
            _ => return Err(FixedPointError::InvalidCharacter { offset: index }),
        }
        index += 1;
    }

    if !saw_digit {
        return Err(FixedPointError::NoDigits);
    }

    let mut remaining = scale.decimal_places - fractional_digits;
    while remaining != 0 {
        fraction *= 10;
        remaining -= 1;
    }
    let scaled = whole
        .checked_mul(u128::from(scale.factor))
        .and_then(|value| value.checked_add(fraction))
        .ok_or(FixedPointError::Overflow)?;
    let maximum = if negative {
        u128::from(i64::MAX as u64) + 1
    } else {
        u128::from(i64::MAX as u64)
    };
    if scaled > maximum {
        return Err(FixedPointError::Overflow);
    }
    if negative {
        if scaled == maximum {
            Ok(i64::MIN)
        } else {
            Ok(-(scaled as i64))
        }
    } else {
        Ok(scaled as i64)
    }
}

/// Formats a scaled integer into an ASCII decimal representation.
///
/// The output has exactly the number of fractional digits configured by
/// `scale`. No terminator is written. The caller can use the returned length
/// to construct a wire field without allocating a temporary `String`.
pub fn format_fixed_point(
    value: i64,
    scale: FixedPointScale,
    out: &mut [u8],
) -> Result<usize, FixedPointError> {
    let factor = u128::from(scale.factor);
    let magnitude = if value < 0 {
        (-(value as i128)) as u128
    } else {
        value as u128
    };
    let whole = magnitude / factor;
    let fractional = magnitude % factor;

    let mut digits = [0_u8; 20];
    let mut digit_count = 0;
    let mut remaining = whole;
    if remaining == 0 {
        digits[0] = b'0';
        digit_count = 1;
    } else {
        while remaining != 0 {
            digits[digit_count] = b'0' + (remaining % 10) as u8;
            digit_count += 1;
            remaining /= 10;
        }
    }

    let required = usize::from(value < 0)
        + digit_count
        + usize::from(scale.decimal_places > 0)
        + usize::from(scale.decimal_places);
    if out.len() < required {
        return Err(FixedPointError::BufferTooSmall { required });
    }

    let mut offset = 0;
    if value < 0 {
        out[offset] = b'-';
        offset += 1;
    }
    for index in (0..digit_count).rev() {
        out[offset] = digits[index];
        offset += 1;
    }
    if scale.decimal_places > 0 {
        out[offset] = b'.';
        offset += 1;
        let mut place = factor / 10;
        let mut index = 0;
        while index < u16::from(scale.decimal_places) {
            out[offset] = b'0' + ((fractional / place) % 10) as u8;
            offset += 1;
            place /= 10;
            index += 1;
        }
    }
    Ok(offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_units_convert_without_float_rounding() {
        assert_eq!(
            TimestampUnit::Seconds.to_nanoseconds(2).unwrap(),
            2_000_000_000
        );
        assert_eq!(
            TimestampUnit::Milliseconds.to_nanoseconds(2).unwrap(),
            2_000_000
        );
        assert_eq!(
            TimestampUnit::Microseconds.to_nanoseconds(2).unwrap(),
            2_000
        );
        assert_eq!(TimestampUnit::Nanoseconds.to_nanoseconds(2).unwrap(), 2);
        assert_eq!(
            TimestampUnit::Microseconds.from_nanoseconds(2_000).unwrap(),
            2
        );
    }

    #[test]
    fn timestamp_conversion_rejects_overflow_precision_loss_and_bad_parts() {
        assert_eq!(
            TimestampUnit::Seconds.to_nanoseconds(u64::MAX),
            Err(TimestampConversionError::Overflow)
        );
        assert_eq!(
            TimestampUnit::Milliseconds.from_nanoseconds(1),
            Err(TimestampConversionError::PrecisionLoss {
                unit: TimestampUnit::Milliseconds
            })
        );
        assert_eq!(
            combine_timestamp_parts(1, NANOS_PER_SECOND),
            Err(TimestampConversionError::InvalidSubsecond {
                nanoseconds: NANOS_PER_SECOND
            })
        );
        assert_eq!(combine_timestamp_parts(2, 3).unwrap(), 2_000_000_003);
    }

    #[test]
    fn fixed_point_parser_handles_signs_padding_and_fractional_values() {
        let scale = FixedPointScale::new(4).unwrap();
        assert_eq!(
            parse_fixed_point(b"65000.5000", scale).unwrap(),
            650_005_000
        );
        assert_eq!(parse_fixed_point(b"+0.25", scale).unwrap(), 2_500);
        assert_eq!(parse_fixed_point(b"-.5", scale).unwrap(), -5_000);
        assert_eq!(parse_fixed_point(b"7", scale).unwrap(), 70_000);
        assert_eq!(parse_fixed_point(b"1.2300", scale).unwrap(), 12_300);
    }

    #[test]
    fn fixed_point_parser_rejects_ambiguous_or_unsafe_input() {
        let scale = FixedPointScale::new(2).unwrap();
        assert_eq!(
            FixedPointScale::new(19),
            Err(FixedPointError::InvalidScale { decimal_places: 19 })
        );
        assert_eq!(parse_fixed_point(b"", scale), Err(FixedPointError::Empty));
        assert_eq!(
            parse_fixed_point(b"+", scale),
            Err(FixedPointError::NoDigits)
        );
        assert_eq!(
            parse_fixed_point(b"1.234", scale),
            Err(FixedPointError::TooManyFractionalDigits { offset: 4, max: 2 })
        );
        assert_eq!(
            parse_fixed_point(b"1.2301", scale),
            Err(FixedPointError::TooManyFractionalDigits { offset: 5, max: 2 })
        );
        assert_eq!(
            parse_fixed_point(b"1e2", scale),
            Err(FixedPointError::InvalidCharacter { offset: 1 })
        );
        assert_eq!(
            parse_fixed_point(b"1.2.3", scale),
            Err(FixedPointError::MultipleDecimalPoints { offset: 3 })
        );
        assert_eq!(
            parse_fixed_point(b"92233720368547758.08", scale),
            Err(FixedPointError::Overflow)
        );
    }

    #[test]
    fn fixed_point_formatter_is_exact_and_bounded() {
        let scale = FixedPointScale::new(4).unwrap();
        let mut out = [0_u8; 32];
        let len = format_fixed_point(-5_000, scale, &mut out).unwrap();
        assert_eq!(&out[..len], b"-0.5000");
        let len = format_fixed_point(i64::MIN, FixedPointScale::new(0).unwrap(), &mut out).unwrap();
        assert_eq!(&out[..len], b"-9223372036854775808");
        assert_eq!(
            format_fixed_point(1, scale, &mut [0_u8; 5]),
            Err(FixedPointError::BufferTooSmall { required: 6 })
        );
    }
}
