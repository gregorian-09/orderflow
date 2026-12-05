# Signal Feature and Model Contracts

Signal features describe the ordered values presented to a model-backed signal.
The schema defines identity, units, optional bounds, missing-value handling,
and freshness limits. A vector is a borrowed view over those values and their
quality flags. These contracts validate shape and declared constraints; they
do not extract features from market data, load model artifacts, or execute a
particular inference runtime.

## Define a feature schema

[`FeatureSchema`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L182)
owns a stable schema id and version, a host-defined configuration hash, and
the ordered [`FeatureDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L113)
entries. Create it with
[`FeatureSchema::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L195),
then add descriptors with
[`with_feature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L211)
or [`push_feature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L217).
The order is significant: each vector position corresponds to the descriptor
at that position. [`feature_index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L222)
and [`feature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L227)
perform an id lookup without changing that ordering.

Each descriptor has an [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L115),
[`value_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L117),
human-readable [`unit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L119)
and [`description`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L121),
[`missing_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L123),
optional inclusive [`min_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L125)
and [`max_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L127),
and optional [`freshness_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L129).
[`FeatureValueKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L79)
labels the interpretation of the `f64` payload; it does not convert values.
[`FeatureMissingPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L98)
can reject a missing value, treat it as zero, select a configured default, or
mark it unavailable. This validator reports quality and does not itself apply
imputation or default substitution.

Construct descriptors with
[`FeatureDescriptor::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L134)
and attach optional metadata using
[`with_unit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L148),
[`with_description`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L154),
[`with_missing_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L160),
[`with_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L166), and
[`with_freshness_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L173).
Keep ids and schema versions stable when consumers persist or exchange model
inputs; changing order, units, or meanings is a schema compatibility change.

## Build and validate a borrowed vector

[`FeatureVectorView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L236)
borrows the [`schema`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L238),
[`values`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L240) and per-position
[`quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L242)
flags, and carries an inference [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L244).
[`FeatureVectorView::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L249)
does not allocate or validate the slices. Use
[`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L264) and
[`quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L271) for id-based
lookups, and [`validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L278)
before inference when the model requires validated inputs.

The free function
[`validate_feature_vector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L349)
returns a [`FeatureVectorValidationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L332).
It reports [`LengthMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L288)
when value or quality lengths differ from the schema, and reports
[`MissingFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L297)
only when a missing flag conflicts with the descriptor's reject policy. It
reports [`OutOfRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L315)
for values outside the descriptor bounds, and
[`StaleFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L304)
when a supplied `now_ns` makes the vector timestamp older than a descriptor's
freshness limit. With `now_ns: None`, freshness is not checked. A future vector
timestamp has age zero because age calculation saturates; callers needing
future-time rejection must enforce it separately.

[`FeatureQualityFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L16)
is a bitset: [`MISSING`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L22),
[`STALE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L24),
[`OUT_OF_RANGE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L26),
[`IMPUTED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L28), and
[`DEGRADED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L30) identify
individual conditions. The report's aggregate flags combine supplied and
detected conditions. The validator returns a report instead of short-circuiting,
so consumers can present all detected issues at once. Its public issue enum,
[`FeatureVectorValidationIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L286),
is non-exhaustive; downstream matches must include a fallback arm. It reports
shape mismatch, missing required values, out-of-range values, or stale values
through [`LengthMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L288),
[`MissingFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L297),
[`OutOfRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L315), and
[`StaleFeature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L304).

## Model metadata and input bindings

[`SignalModelMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L49)
identifies a model artifact and its expected feature schema. Its
[`model_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L51),
[`model_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L53),
[`feature_schema_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L57), and
[`feature_schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L59)
are application compatibility identifiers. Optional artifact hash, training
window, and calibration id are descriptive metadata; this crate does not
verify an artifact hash or enforce a training cutoff. Select the artifact
family with [`SignalModelKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L17)
and result interpretation with
[`SignalModelOutputKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L36).
The metadata constructor defaults to unknown model kind, directional-state
output, and deterministic inference; builder methods attach the model kind,
hash, training window, calibration id, or output kind.
Attach a supplied artifact digest with
[`with_artifact_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L104).
This stores the string for host policy or diagnostics and does not verify its
contents against a model file.

[`SignalModelInputBinding`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L132)
maps one model input name to an ordered list of feature ids. Its
[`is_compatible_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L149)
checks that every listed id exists in a
[`FeatureSchema`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L182);
it does not check tensor shape, units, dtype, or runtime-specific input names.

Implement [`ModelBackedSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L199)
to expose metadata and a feature schema, then implement
[`infer_features`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L207) for the
host's model runtime. The trait contract expects a validated borrowed view;
implementations should still reject schema id/version mismatches because
validation of ranges and lengths alone cannot prove semantic compatibility.
Return [`SignalModelOutput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L159)
with a [`SignalState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L15),
confidence, optional continuous score, and reason. Its constructor clamps
confidence to 10,000 basis points. A score has no universal scale or bounded
range in this contract.
[`SignalModelOutput::with_reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L188)
sets the human-readable explanation carried with the output. Keep it concise
and avoid credentials or other sensitive provider data.

## Example: validate before inference

```rust
use of_signals::{
    FeatureDescriptor, FeatureMissingPolicy, FeatureQualityFlags,
    FeatureSchema, FeatureValueKind, FeatureVectorView,
};

let schema = FeatureSchema::new("book-v1", "1")
    .with_feature(
        FeatureDescriptor::new("spread_bps", FeatureValueKind::BasisPoints)
            .with_unit("basis points")
            .with_missing_policy(FeatureMissingPolicy::Reject)
            .with_range(0.0, 10_000.0)
            .with_freshness_ns(250_000_000),
    );
let values = [4.5];
let quality = [FeatureQualityFlags::NONE];
let view = FeatureVectorView::new(&schema, &values, &quality, 1_000_000_000);
let report = view.validate(Some(1_100_000_000));
assert!(report.valid);
```

The timestamp and freshness limit above are nanoseconds. The example only
establishes that the vector satisfies this schema; the host remains responsible
for translating market data into the declared feature and selecting the model
runtime.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`SignalModelMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L49)

| Field | Meaning |
| --- | --- |
| [`model_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L55) | Model artifact/runtime kind. |
| [`training_start_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L63) | Optional training window start timestamp. |
| [`training_end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L65) | Optional training window end timestamp. |
| [`output_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L69) | Output semantics. |

### [`SignalModelInputBinding`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L132)

| Field | Meaning |
| --- | --- |
| [`input_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L134) | Model input name. |
| [`feature_ids`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L136) | Ordered feature ids required by this input. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`FeatureVectorValidationIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L286)

| Variant field | Meaning |
| --- | --- |
| [`LengthMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L290) | Number of descriptors in the schema. |
| [`LengthMismatch.values`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L292) | Number of values supplied. |
| [`LengthMismatch.quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L294) | Number of quality entries supplied. |
| [`MissingFeature.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L299) | Feature index. |
| [`MissingFeature.feature_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L301) | Feature id. |
| [`StaleFeature.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L306) | Feature index. |
| [`StaleFeature.feature_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L308) | Feature id. |
| [`StaleFeature.age_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L310) | Observed age in nanoseconds. |
| [`StaleFeature.freshness_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L312) | Accepted freshness in nanoseconds. |
| [`OutOfRange.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L317) | Feature index. |
| [`OutOfRange.feature_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L319) | Feature id. |
| [`OutOfRange.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L321) | Feature value. |
| [`OutOfRange.min`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L323) | Minimum accepted value. |
| [`OutOfRange.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L325) | Maximum accepted value. |

## See also

- [Signal contracts and built-ins](signal-contracts-and-builtins.md) — signal
  registration and runtime-facing model lifecycle.
- [Analytics feature schemas and vectors](analytics-feature-schemas.md) — the
  separate fixed-capacity integer feature contract in `of_analytics`.
- [Signal calibration and outcomes](signal-calibration-and-outcomes.md) —
  calibration evidence for emitted confidence values.
