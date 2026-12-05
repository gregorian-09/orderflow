# Signal Checkpoints

Signal checkpoints carry model identity, output metadata, and an optional signal-owned payload so a host can save and restore signal state. The shared checkpoint API defines compatibility metadata and validation; each signal implementation defines its payload format and restore behavior. A valid metadata report does not establish that payload bytes are intact or that a runtime is ready to trade.

## Checkpoint contents

[`SIGNAL_CHECKPOINT_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L16) is currently `1`. [`SignalCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L25) contains:

| Field | Meaning |
| --- | --- |
| [`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L27) | Version of the shared checkpoint metadata schema. |
| [`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L29), [`signal_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L31) | Stable model identity and implementation or descriptor version. |
| [`config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L33) | Host/model-defined configuration fingerprint. The generic type does not calculate or authenticate it. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L35) | Optional symbol associated with this state. |
| [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L37), [`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L39), [`quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L41), [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L43) | Last visible signal output metadata. Confidence is in basis points. |
| [`lifecycle_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L45), [`calibration_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L47) | Optional host lifecycle and calibration identifiers. |
| [`created_at_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L49), [`last_update_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L51) | Creation and last signal update times, expressed in nanoseconds and supplied by the host. |
| [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L53) | Opaque bytes interpreted by the signal implementation. |

[`SignalCheckpoint::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L58) sets the current schema, supplied identity and state, and defaults optional metadata to absent or zero. Use [`from_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L82) to copy a [`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28); it copies module id, state, confidence (capped at 10,000), quality flags, and reason, but does not capture model-internal state. Attach metadata with [`with_config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L102), [`with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L108), [`with_lifecycle_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L114), [`with_calibration_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L120), [`with_timestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L126), and [`with_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L133).

The generic checkpoint structure is not a serializer or storage backend. A host chooses how to encode and persist it, and must preserve payload bytes exactly. The type does not provide authentication, encryption, checksums, or durability guarantees.

## Validate compatibility before restore

[`SignalCheckpointRestorePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L142) specifies expectations that a checkpoint must meet. Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L163) constructor accepts only the current schema version and leaves identity, configuration, symbol, time, and calibration checks unset. Add expectations with [`with_signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L177), [`with_config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L184), [`with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L190), [`with_schema_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L196), [`with_min_last_update_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L207), and [`with_calibration_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L213).

[`validate_signal_checkpoint_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L325) compares metadata against the supplied policy and returns a [`SignalCheckpointValidationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L285). The report's [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L287) field is true only when its [`issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L289) list is empty; [`has_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L294) is the inverse. Issues identify schema range, module id, signal version, configuration hash, symbol, calibration id, or minimum update timestamp mismatches through the variants of [`SignalCheckpointValidationIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L228): [`SchemaVersionOutOfRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L230), [`ModuleIdMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L239), [`SignalVersionMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L246), [`ConfigHashMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L253), [`SymbolMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L260), [`CalibrationMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L267), and [`NonMonotonicTimestamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L274).

Validation checks only fields selected by the policy. If an expectation is unset, that metadata is not checked. A passing report does not decode or validate [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L53), recompute output metadata, restore a signal, or grant runtime readiness.

## Implement checkpoint support

[`CheckpointableSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L313) is an optional extension of [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24). Implement [`checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L315) to capture state and [`restore_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L318) to validate and apply it. The generic API permits custom implementations and does not impose a common payload codec. A robust implementation should decode into temporary state, validate decoded data and output invariants, and replace live state only after every check succeeds.

The six built-in threshold models expose the sealed [`NativeCheckpointSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/independent.rs#L19) extension: [`DeltaMomentumSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L19), [`VolumeImbalanceSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L106), [`CumulativeDeltaSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L206), [`AbsorptionSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L296), [`ExhaustionSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L403), and [`SweepDetectionSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L502). For these models, [`try_native_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/independent.rs#L33) returns a typed [`BuiltinCheckpointError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/mod.rs#L16) on capture failure, while [`independent_from_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/independent.rs#L40) constructs a separate candidate using the current model's exact configuration. It does not evaluate or mutate the current signal and does not establish runtime readiness.

The built-in codec stores a fixed-layout little-endian payload with its own magic and payload version in [`wire::encode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/wire.rs#L26) and [`wire::decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/wire.rs#L54). Built-in capture validates analytics and stores a diagnostic configuration fingerprint via [`capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/mod.rs#L29) and [`config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/wire.rs#L12). That hash is not authentication. Restore verifies metadata, payload structure, exact model parameters, analytics validity, and agreement between restored output and the checkpoint's visible output fields. It stages on a clone and assigns to the receiver only after the candidate passes those checks; see [`restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/mod.rs#L53) and the built-in [`restore_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/mod.rs#L104) implementation.

For built-ins, the generic [`CheckpointableSignal::checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L315) method cannot return a capture error, so it returns a blocked unsupported marker when capture fails. Use the inherent fallible [`try_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/mod.rs#L93) method (or [`try_native_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/independent.rs#L33)) when the caller must distinguish invalid state and allocation failure.

## Restore workflow

```mermaid
flowchart TD
    A[Load checkpoint bytes] --> B[Decode host envelope]
    B --> C[Validate identity schema config symbol and freshness]
    C -->|issues| X[Reject and preserve live state]
    C -->|metadata passes| D[Signal decodes opaque payload]
    D -->|invalid or unsupported| X
    D -->|valid| E[Stage restored signal state]
    E --> F[Host evaluates readiness and recovery policy]
    F --> G[Publish only when host policy permits]
```

Generic validation and signal restore are separate steps. The host owns persistence, authenticated storage, freshness policy, recovery ordering, readiness, and publication. The signal owns its internal payload format and state validation. A signal checkpoint alone is not a complete runtime recovery image.

## Example: validate and stage a native model

```rust
use of_signals::{
    DeltaMomentumSignal, NativeCheckpointSignal, SignalCheckpointRestorePolicy,
    validate_signal_checkpoint_restore,
};

fn main() {
    let configured = DeltaMomentumSignal::new(100);
    let checkpoint = configured.try_native_checkpoint().expect("valid signal checkpoint");

    let policy = SignalCheckpointRestorePolicy::new()
        .with_signal(checkpoint.module_id.clone(), checkpoint.signal_version.clone())
        .with_config_hash(checkpoint.config_hash);
    let validation = validate_signal_checkpoint_restore(&checkpoint, &policy);
    if validation.has_errors() {
        eprintln!("checkpoint metadata rejected: {:?}", validation.issues);
        return;
    }

    // This is a separate instance; the configured signal remains untouched.
    let restored = configured.independent_from_checkpoint(&checkpoint).expect("compatible checkpoint");
    let _ = restored;
}
```

The example demonstrates native capture and staged restoration. A production host should also bind symbol, configuration, calibration, and freshness metadata to its recovery policy, persist the frame with suitable integrity and durability guarantees, and separately decide when restored state is ready for publication.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`SignalCheckpointRestorePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L142)

| Field | Meaning |
| --- | --- |
| [`min_last_update_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L156) | Minimum accepted last-update timestamp. |
| [`expected_module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L144) | Expected signal module id. |
| [`expected_signal_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L146) | Expected signal implementation/descriptor version. |
| [`expected_config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L148) | Expected config hash. |
| [`expected_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L150) | Expected symbol. |
| [`min_schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L152) | Minimum accepted checkpoint schema version. |
| [`max_schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L154) | Maximum accepted checkpoint schema version. |
| [`expected_calibration_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L158) | Expected calibration artifact id. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`SignalCheckpointValidationIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L228)

| Variant field | Meaning |
| --- | --- |
| [`SchemaVersionOutOfRange.min`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L232) | Minimum accepted schema version. |
| [`SchemaVersionOutOfRange.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L234) | Maximum accepted schema version. |
| [`SchemaVersionOutOfRange.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L236) | Actual checkpoint schema version. |
| [`ModuleIdMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L241) | Expected module id. |
| [`ModuleIdMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L243) | Actual module id. |
| [`SignalVersionMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L248) | Expected signal version. |
| [`SignalVersionMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L250) | Actual signal version. |
| [`ConfigHashMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L255) | Expected config hash. |
| [`ConfigHashMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L257) | Actual config hash. |
| [`SymbolMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L262) | Expected symbol. |
| [`SymbolMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L264) | Actual symbol. |
| [`CalibrationMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L269) | Expected calibration id. |
| [`CalibrationMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L271) | Actual calibration id. |
| [`NonMonotonicTimestamp.min_last_update_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L276) | Minimum accepted last-update timestamp. |
| [`NonMonotonicTimestamp.checkpoint_last_update_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L278) | Actual checkpoint last-update timestamp. |

## See also

- [Runtime WAL and market-data checkpoints](runtime-persistence.md) — runtime persistence hooks and caller-owned checkpoint payloads.
- [Native runtime checkpoints and restore](runtime-native-checkpoints.md) — complete runtime-state frames and guarded restore publication.
- [Signal calibration and outcomes](signal-calibration-and-outcomes.md) — calibration artifact identity and outcome mapping.
