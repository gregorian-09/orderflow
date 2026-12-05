# Adapter Timestamp and Fixed-Point Normalization

These helpers convert wire timestamps and ASCII decimal values without
floating-point arithmetic. They are provider-neutral building blocks; the
adapter profile must still choose the correct timestamp unit and decimal scale
for each venue field. They do not infer a symbol's price or quantity scale.

## Timestamp units

[`TimestampUnit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L16)
describes [`Seconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L18),
[`Milliseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L20),
[`Microseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L22),
or [`Nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L24).
[`nanoseconds_multiplier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L29)
returns the number of nanoseconds in one selected unit.

[`to_nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L39)
multiplies a nonnegative `u64` wire value by that factor with checked
arithmetic. It returns `Overflow` instead of wrapping. The result is an
integer nanosecond count; calendar interpretation, epoch selection, and
timezone policy are outside this API.

[`from_nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L48)
converts in the other direction only when the input is exactly representable
in the selected unit. For example, 1,500 nanoseconds cannot convert to
microseconds without loss and returns `PrecisionLoss`; this function never
truncates or rounds.

[`combine_timestamp_parts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L96)
combines whole seconds and a nanosecond fraction. The fraction must be less
than 1,000,000,000. An invalid fraction returns
[`TimestampConversionError::InvalidSubsecond`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L69);
overflow in either multiplication or addition returns
[`Overflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L62).
The other conversion error is
[`PrecisionLoss`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L64),
which carries the [`unit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L66)
that cannot exactly represent the value. The error enum is non-exhaustive.

```rust
use of_adapters::{combine_timestamp_parts, TimestampUnit};

let event_time_ns = TimestampUnit::Microseconds.to_nanoseconds(1_234_567)?;
assert_eq!(event_time_ns, 1_234_567_000);
assert_eq!(combine_timestamp_parts(1, 250_000_000)?, 1_250_000_000);
# Ok::<(), of_adapters::TimestampConversionError>(())
```

## Fixed-point scale

[`FixedPointScale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L116)
stores a decimal precision and its integer multiplier. Construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L123); values
from zero through 18 decimal places are accepted. A zero scale has factor 1.
[`decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L140)
and [`factor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L145)
return the validated configuration. Its fields are private, so callers cannot
create an inconsistent multiplier.

The scale is selected by the adapter for the particular value and instrument.
Do not assume one global scale for all venues or symbols, and do not use this
type to convert a decimal unless the venue's wire contract establishes the
scale.

## Parse ASCII decimal values

[`parse_fixed_point`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L229)
parses an ASCII byte slice into signed `i64` units at the supplied scale. It
accepts an optional leading `+` or `-`, decimal digits, and at most one
decimal point. The point may be omitted; values such as `.5` and `1.` are
accepted when at least one digit is present. Exponent notation, whitespace,
non-ASCII bytes, and all other characters are rejected.

The parser never allocates, rounds, or truncates. Fractional digits beyond
the configured scale are accepted only when every excess digit is zero; any
nonzero excess digit returns
[`TooManyFractionalDigits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L174).
Missing digits return [`Empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L160)
for an empty slice or [`NoDigits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L162)
for inputs such as `+` or `.`. Other errors identify
[`InvalidCharacter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L164),
[`MultipleDecimalPoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L169),
or [`Overflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L181).
Overflow covers intermediate arithmetic and values that do not fit the signed
`i64` result, including the negative minimum boundary.

[`FixedPointError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L153)
also includes [`InvalidScale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L155)
from scale construction and [`BufferTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L183)
from formatting. It is non-exhaustive; branch on variants rather than parsing
display text.

```rust
use of_adapters::{parse_fixed_point, FixedPointScale};

let cents = parse_fixed_point(b"-12.34", FixedPointScale::new(2)?)?;
assert_eq!(cents, -1_234);
# Ok::<(), of_adapters::FixedPointError>(())
```

At scale two, the returned integer counts hundredths. The function does not
know whether that count represents a price, quantity, fee, or another domain
value.

## Format fixed-point values

[`format_fixed_point`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L324)
writes an `i64` scaled value into caller-provided storage. It emits exactly
the configured number of fractional digits, including trailing zeroes, and
does not append a NUL terminator. The returned `usize` is the number of bytes
written. A scale of zero emits an integer with no decimal point.

The function calculates the required output size before writing. If the
buffer is too short, it returns
[`FixedPointError::BufferTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L183)
with the required byte count and leaves the output slice unchanged. Supply a
buffer at least as large as that count, then use only the returned prefix.

```rust
use of_adapters::{format_fixed_point, FixedPointScale};

let mut output = [0_u8; 32];
let length = format_fixed_point(-1_234, FixedPointScale::new(2)?, &mut output)?;
assert_eq!(&output[..length], b"-12.34");
# Ok::<(), of_adapters::FixedPointError>(())
```

## See also

- [Market-data domain values](core-domain-values.md)
- [Exact adapter wire profiles](adapter-wire-profiles.md)
- [Binary Decoding and Stream Framing](binary-framing.md)
