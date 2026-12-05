# Analytics Feature Schemas and Vectors

The `of_analytics` feature contract gives producers and consumers a shared way
to identify integer-valued features, record their units and missing-value
semantics, and preserve a stable ordering. It is useful when an application
passes extracted analytics into a model, calibration step, or another process
that must agree on the feature layout. It does not define a universal price
scale, model input format, serialization, or feature extraction algorithm.

## Define a stable feature

[`FeatureId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L16) wraps a
nonzero `u32`. Create one with
[`FeatureId::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L26);
zero returns [`AnalyticsError::InvalidFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L26).
Read its numeric value with
[`FeatureId::raw`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L34).
Applications should assign IDs deliberately and keep an ID's meaning stable
across versions of the feature contract.

[`FeatureDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L126)
describes one feature through its private fields, accessed by
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L160),
[`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L165),
[`unit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L170),
[`scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L175), and
[`missing_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L180).
Create it with
[`FeatureDefinition::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L140).
The constructor rejects an empty name with `InvalidFeature`; the scale is
metadata and is not applied to values by the schema or writer. Producers and
consumers must agree on the integer encoding and scale themselves.

[`FeatureUnit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L43)
describes interpretation, not conversion. Its variants are
[`Raw`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L45),
[`Price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L47),
[`Quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L49),
[`BasisPoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L51),
[`PartsPerMillion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L53),
[`Boolean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L55),
[`Nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L57), and
[`ScoreBasisPoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L59).
All feature values remain `i64`; for example, choosing `Price` does not make
the library convert a host's price representation.

## Register features in a schema

[`FeatureSchema<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L187)
stores up to `N` definitions in registration order. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L198) constructor
rejects `N == 0`. Register each definition using
[`register`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L214); the
returned `usize` is that feature's vector index. Registration fails with
[`InvalidFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L26) if
the schema is full or the ID already exists. A failed registration does not
append a definition. The alias
[`FeatureRegistry<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L273)
names the same type and adds no behavior.

Use [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L225),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L230), and
[`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L235) to
inspect registration order. Look up a stable ID with
[`index_of`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L249) or
[`contains_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L244).
[`schema_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L261)
returns a deterministic hash over the registered definitions and their order.
Use it to detect a layout mismatch; it is not a cryptographic signature or an
authentication mechanism.

## Represent missing and degraded values

[`FeatureQuality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L81)
describes the condition of each extracted value. The variants are
[`Good`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L83),
[`Missing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L85),
[`Stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L87),
[`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L89), and
[`Invalid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L91). A value
and its quality are stored separately, so a numeric zero can be either an
actual usable value or a placeholder marked `Missing`.

[`MissingValuePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L97)
selects the initial integer fill: [`Zero`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L99),
[`Sentinel(value)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L101),
or [`LastKnown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L103).
[`fill_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L108)
returns `0` for both `Zero` and `LastKnown`, and returns the configured value
for `Sentinel`. `LastKnown` does not maintain history in this crate; a host
must supply any remembered value itself. On writer reset, every position is
initialized to the policy's fill value and quality `Missing`. The host or
extractor then replaces available positions and assigns an appropriate
quality.

## Write and read a vector

[`FeatureVectorWriter<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L323)
is a fixed-capacity, reusable buffer. Construct it for a schema with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L332), and prepare
it for another extraction with
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L344). Reset
copies the schema's active length and hash and reapplies missing-value defaults.
Set a position with
[`set`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L361); an index
outside the active schema length returns `InvalidFeature`. Call
[`finish`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L376) to copy
the current buffer into an immutable
[`FeatureVector<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L277).

The vector exposes ordered values with
[`values`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L286), matching
quality entries with
[`qualities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L291),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L296),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L301), and
the originating [`schema_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L306).
[`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L311) and
[`quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L316) return
`None` for an index outside the vector. Both writer and vector use fixed-size
arrays; finishing copies the arrays and performs no heap allocation.

```rust
use of_analytics::{
    FeatureDefinition, FeatureId, FeatureQuality, FeatureSchema,
    FeatureUnit, FeatureVectorWriter, MissingValuePolicy,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spread_id = FeatureId::new(1)?;
    let mut schema = FeatureSchema::<2>::new()?;
    let spread = FeatureDefinition::new(
        spread_id,
        "quoted_spread",
        FeatureUnit::Price,
        1,
        MissingValuePolicy::Sentinel(-1),
    )?;
    let spread_index = schema.register(spread)?;

    let mut writer = FeatureVectorWriter::new(&schema);
    writer.set(spread_index, 50, FeatureQuality::Good)?;
    let vector = writer.finish();

    assert_eq!(vector.value(spread_index), Some(50));
    assert_eq!(vector.quality(spread_index), Some(FeatureQuality::Good));
    assert_eq!(vector.schema_hash(), schema.schema_hash());
    Ok(())
}
```

Here, `50` is an application-defined integer price amount. The `Price` unit and
scale `1` do not tell the crate whether that means ticks, cents, or another
host-defined quantity.

## Implement an extractor

[`FeatureExtractor<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L387)
is the producer contract. Its associated [`Input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L389)
type is the input consumed by the extractor;
[`schema`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L392)
identifies the layout and [`extract`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L400)
writes a [`FeatureVector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L277)
through a caller-owned [`FeatureVectorWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L323).
The method returns [`AnalyticsError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L16)
when its input cannot be represented as a valid vector. A typical implementation
resets the writer to its schema, sets each available observation and quality,
and returns `finish()`. An extractor should not silently change the schema
layout while retaining the same consumer contract.

[`AnalyticsError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L16) is
non-exhaustive. Besides [`InvalidFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L26),
the crate defines input-specific variants including
[`InvalidQuote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L18),
[`InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20),
[`InvalidQuality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L24),
and [`MissingQuote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L42).
Propagate or handle errors by variant; callers should not parse their display
strings.

## See also

- [Signal contracts and built-ins](signal-contracts-and-builtins.md) — signal
  module inputs, outputs, descriptors, and model registration.
- [Signal calibration and outcomes](signal-calibration-and-outcomes.md) —
  calibrate downstream confidence against labeled outcomes.
- [`of_analytics` public entry point](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L1)
  — crate feature profiles and public re-exports.
