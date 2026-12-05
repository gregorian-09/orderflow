# Runtime Configuration, Clocks, and Owned Shutdown

This page describes three runtime edges that applications must make explicit:
loading and validating startup configuration, supplying time for runtime
decisions, and transferring an engine into bounded-wait shutdown. Configuration
loading does not mutate a running engine. Owned shutdown consumes the engine so
there is one owner while polling, persistence barriers, checkpointing, and
resource release complete.

## Load and validate startup configuration

[`load_engine_config_from_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L53)
loads a `.json` or `.toml` file and returns its
[`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L24).
Use [`load_engine_config_report_from_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L58)
when the caller needs to distinguish strict parsing from a supported legacy
flat-key fallback. The returned
[`ConfigLoadReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L34)
contains the parsed configuration, detected format, compatibility mode, and
optional migration warning. [`used_legacy_fallback`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L47)
is a convenience check for
[`ConfigCompatibilityMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L25)::[`LegacyFallback`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L29);
[`Strict`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L27) means the typed
loader accepted the file without that fallback.

The loader chooses format from the filename suffix, not file contents. Other
suffixes return a configuration error. Read and parse errors are returned
before an engine is built. Call
[`validate_startup_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L72)
after constructing or loading the configuration and before
[`build_default_engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L2560).
Validation checks nonempty instance/audit paths, a positive signal threshold,
audit bounds, persistence retention configuration, and provider-specific
endpoint and credential environment-variable requirements. It does not test
venue connectivity or authenticate credentials.

```rust
use of_runtime::{load_engine_config_report_from_path, validate_startup_config};

fn load_config(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let report = load_engine_config_report_from_path(path)?;
    validate_startup_config(&report.config)?;
    if report.used_legacy_fallback() {
        eprintln!("configuration used the supported legacy format");
    }
    Ok(())
}
```

## Runtime clock contract

[`RuntimeClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs#L17) supplies
nanosecond timestamps to runtime supervision and timing decisions. Its contract
requires nondecreasing values. The default
[`SystemRuntimeClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs#L24)
returns Unix-epoch nanoseconds, saturates to `u64`, and uses an atomic maximum
so a backward wall-clock adjustment does not make observed time regress.

[`ManualRuntimeClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs#L60)
provides an atomic virtual clock for deterministic replay and host-controlled
time. Clones share the same counter. [`set_now_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs#L73)
sets a lower bound rather than moving time backward, and
[`advance_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs#L82) advances by a
delta with saturating arithmetic. Neither operation sleeps. Time units are
nanoseconds throughout; the runtime clock is not necessarily the venue's
exchange timestamp or an operating-system monotonic instant. The host should
choose a clock consistent with the semantics expected by its supervision and
replay workflow.

## Transfer ownership into shutdown

[`RuntimeShutdownPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L12)
sets a timeout and total poll/event admission budgets. Its constructor rejects
zero or greater-than-one-million poll/event budgets. The timeout controls when
new drain/checkpoint work stops; it cannot interrupt a callback or OS sync
already in progress.

[`Engine::shutdown_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L176)
consumes the engine and returns a
[`RuntimeShutdownTask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L89).
The worker revokes consumer permissions, polls and ingests ready events under
the configured budgets, shuts down and synchronizes an engine-owned WAL, then
releases resources. It does not request a native checkpoint.
[`Engine::shutdown_owned_with_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L195)
also saves complete native runtime state at the confirmed WAL barrier. Its
preflight requires configured checkpoint capture, an engine-owned normalized
WAL, and a checkpoint store configured to sync before publishing the file.
Preflight or worker-spawn failures preserve the engine inside
[`RuntimeShutdownStartError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L172);
[`into_engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L183)
returns it for correction or retry. A transfer failure can return the engine
with consumer permissions already revoked.

Poll progress through [`report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L109)
or bounded [`wait`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L133).
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L104)
requests cooperative cancellation, and
[`cancellation_token`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L99)
returns the same shutdown's token for coordination. Cancellation and timeout
stop new work at control boundaries; they do not prove that cleanup or the
worker has finished. Keep the task and continue polling its report until
[`worker_finished`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L117)
is true before assuming resource release.

The [`RuntimeShutdownReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L111)
separates [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L113)
from [`phase`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L115)
and completion evidence. A [`TimedOut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L73)
reason does not imply [`Finished`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L57)
phase, `worker_finished`, `engine_released`, or [`wal_synced`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L134).
The report distinguishes observed, applied, and
[`unconfirmed_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L130);
unconfirmed counts are not a rollback claim because a failed callback may
have had partial effects. A checkpoint is included only when the requested
checkpoint operation succeeded at the barrier. Failure categories are
redacted; detailed provider credentials and filesystem messages are not
returned in the report.

### Shutdown worker phases and outcomes

The owned worker's [`RuntimeShutdownPhase`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L45)
reports [`Starting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L47),
[`Draining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L49),
[`WalBarrier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L51),
[`Checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L53),
[`Releasing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L55), or
[`Finished`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L57).
[`RuntimeShutdownReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L63)
separately reports the drain/control result: [`Running`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L65),
[`Drained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L67),
[`BudgetReached`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L69),
[`Cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L71),
[`TimedOut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L73),
[`NotRunning`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L75), or
[`Failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L77).
A timeout or budget result does not mean the worker finished; poll/join the
worker and inspect its terminal report before releasing dependent process state.

Worker creation failures use [`RuntimeShutdownStartFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L150):
[`InvalidPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L152),
[`CheckpointNotConfigured`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L154),
[`WalNotOwned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L156),
[`UnsyncedCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L158),
[`SpawnFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L160), or
[`TransferFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L162).
These errors reject the launch before worker ownership is fully transferred; the
enclosing start error returns the engine for correction or retry. Start failure
categories are not the same as asynchronous worker failure categories.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`ConfigLoadReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L34)

| Field | Meaning |
| --- | --- |
| [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L36) | Loaded runtime configuration. |
| [`format`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L38) | Source file format (`json` or `toml`). |
| [`warning`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L42) | Optional compatibility warning for callers who want to surface migration guidance. |
| [`compatibility_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config.rs#L40) | Indicates whether strict parsing or legacy fallback was used. |

### [`RuntimeShutdownReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L111)

| Field | Meaning |
| --- | --- |
| [`engine_released`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L119) | True only after engine destruction returned successfully. |
| [`polls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L123) | Source poll callbacks begun, including a currently blocked callback. |
| [`failure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L132) | First failure category, if one is confirmed. |
| [`wal_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L140) | Final observed writer metrics, when a normalized producer was configured. |
| [`checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L144) | Saved native checkpoint at the same confirmed WAL barrier, if requested. Store policy requires file sync before atomic rename; filesystem namespace power-loss guarantees remain those of the existing checkpoint store. |
| [`drain_complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L121) | True when a successful empty poll proved no immediately ready batch. |
| [`observed_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L125) | Complete canonical records returned by source polls so far. |
| [`applied_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L127) | Native ingestion calls that returned success. |
| [`wal_rejected_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L136) | Native persistence submissions rejected during this engine's lifetime. |
| [`wal_memory_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L138) | True when runtime policy disabled further journaling after a rejection. |

## See also

- [Runtime Engine and Market-Data Ingestion](runtime-engine.md) — ordinary
  engine construction, start/stop, readiness, polling, and ingestion.
- [Runtime WAL and Market-Data Checkpoints](runtime-persistence.md) — WAL
  configuration and durability boundaries.
- [Native Runtime Checkpoints and Restore](runtime-native-checkpoints.md) —
  checkpoint frame and recovery semantics.
- [Runtime Configuration Reload](runtime-config-reload.md) — supported live
  prepare/commit settings.
