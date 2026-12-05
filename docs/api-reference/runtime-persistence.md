# Runtime WAL and Market-Data Checkpoints

The runtime persistence API connects accepted normalized events to a bounded
asynchronous WAL and coordinates caller-defined market-data checkpoint files.
It keeps storage policy visible to runtime health and exposes explicit flush
and shutdown barriers. It does not define a provider's book/analytics payload
format or reconstruct domain state from the generic checkpoint payload.

There are two distinct checkpoint contracts in the workspace:

- [`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63)
  is an opaque caller-provided payload with WAL/provider sequence metadata.
- [`RuntimeStateCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L28)
  captures the runtime's complete native domain under typed schema, configuration,
  and signal compatibility checks.

This page covers runtime integration for normalized WAL and opaque market-data
checkpoints. Native state capture and staged restore are covered separately in
the [native checkpoint reference](runtime-native-checkpoints.md).

```mermaid
flowchart LR
    E[Runtime applies normalized event] --> Q[BoundedMarketDataWalWriter producer]
    Q --> W[Background writer encodes and appends]
    W --> B[Explicit flush / sync barrier]
    B --> C[Save caller checkpoint with durable WAL sequence]
    C --> M[Checkpoint manifest]
```

## JSONL store and normalized WAL are separate

[`EngineConfig::enable_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L28)
selects the legacy JSONL [`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21)
when [`build_default_engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L2560)
constructs the configured engine. [`with_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L176)
attaches or replaces that store directly. It is separate from the normalized
WAL below. The runtime's event path does not use the JSONL store as a WAL
barrier, and append errors from those legacy JSONL calls are intentionally
ignored by the engine.

## Configure bounded normalized WAL writing

[`configure_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L226)
opens a [`SegmentedMarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L204)
and starts a [`BoundedMarketDataWalWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L701)
owned by the engine. This is a blocking control-plane operation; it validates
and opens the files before returning. It rejects a second configured producer
or a WAL/writer setup error without replacing the existing persistence owner.
The [`SegmentedMarketDataWalConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L50)
sets segment size, payload size, sync policy, and manifest sync behavior. The
[`BoundedMarketDataWriterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L99)
sets bounded record count and aggregate queued payload bytes; defaults are
available through its [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L105)
implementation.

For a writer created elsewhere,
[`with_market_data_wal_producer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L188)
and [`set_market_data_wal_producer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L198)
attach a cloneable [`MarketDataWalProducer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L484).
The host keeps its writer handle and owns its explicit flush/shutdown. Passing
`None` to the setter detaches normalized persistence. The legacy JSONL store
and its defaults remain independent.

```rust
use of_persist::{
    BoundedMarketDataWriterConfig, MarketDataPersistenceFailureAction,
    SegmentedMarketDataWalConfig,
};
use of_runtime::{DefaultEngine, RuntimeError};

fn enable_normalized_wal(engine: &mut DefaultEngine) -> Result<(), RuntimeError> {
    engine.configure_market_data_wal(
        SegmentedMarketDataWalConfig::new("data/market-wal"),
        BoundedMarketDataWriterConfig::default(),
        MarketDataPersistenceFailureAction::StopTrading,
    )
}
```

Each accepted canonical book/trade event is offered to the WAL producer without
waiting for encoding on the runtime thread; the worker encodes and writes it.
The enqueue happens after the event has updated in-memory domain state. If WAL
admission fails, the runtime cannot roll back that event's analytics or book
mutation. Under stop-market-data policy the caller may receive an error after
the event was applied in memory, so reconcile state and the last durable WAL
sequence before retry or restart.

## Failure actions and policy

[`MarketDataPersistenceFailureAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L63)
is selected when persistence is attached. On rejected WAL admission, the
runtime applies these actions:

| Action | Runtime behavior |
| --- | --- |
| [`MarkDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L66) | Records the rejection and continues event processing with degraded persistence health. |
| [`StopTrading`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L70) | Continues market-data processing; reports that persistence policy blocks trading. The host must enforce that result at execution admission. |
| [`StopMarketData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L68) | Returns an event-processing error and blocks later event processing while the persistence failure remains. The rejected event may already be applied in memory. |
| [`FailProcess`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L72) | Returns an event-processing error and marks policy as blocking trading and market data. The host decides whether to terminate the process. |
| [`MemoryOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L74) | Switches the runtime persistence owner to memory-only behavior and continues processing; subsequent events are not offered to the WAL. |

[`MarketDataPersistencePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L80)
exposes [`mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L82),
[`max_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L84), and
[`failure_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L86).
The runtime reports [`MarketDataPersistenceMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L48)::[`BoundedAsync`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L55)
for an attached producer.
Runtime-attached producers report bounded asynchronous mode. The policy
constructor [`bounded_async`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L109)
sets that mode and an advertised queue depth;
[`with_failure_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L118)
selects the host action. This policy type is descriptive; the engine's
configured producer and failure action drive actual event admission.
The standalone [`inline_strict`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L100)
policy describes synchronous strict writing for callers that own that path;
the runtime's attached producer uses [`bounded_async`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L109)
and does not become inline merely because a policy value is constructed.

## Flush and shutdown ownership

[`flush_market_data_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L258)
is a blocking durability barrier for an engine-owned writer. It waits for all
earlier accepted records to be written and synchronized. It errors if
persistence is disabled, if the producer is externally owned, or if the writer
cannot complete the barrier. Do not call it on the market-data hot path.

[`shutdown_market_data_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L280)
stops an engine-owned writer, drains accepted records, synchronizes, joins its
worker, and returns final [`BoundedMarketDataWriterMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L292).
For an externally owned producer it only detaches the producer and returns its
current metrics; the host still shuts down the writer. With no configured
producer it returns `Ok(None)`. Dropping an engine also attempts to shut down
an owned writer, but that drop path cannot return a shutdown error; call the
explicit method when the durability result matters.

[`market_data_writer_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L378)
returns an optional live metrics copy. Useful fields include accepted and
written records, abandoned records, queue depth, queued bytes, write/sync
failures, and last written/synchronized sequences; each is linked in the
[`BoundedMarketDataWriterMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L292)
declaration. Metrics are a snapshot and can change immediately after return.

## Health and host policy checks

[`market_data_persistence_health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L385)
returns [`MarketDataPersistenceHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L141),
or its default disabled/healthy value when no producer is attached. Its
[`mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L143),
[`enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L145),
[`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L147),
[`queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L149),
[`records_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L151),
[`lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L153),
[`bytes_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L155),
[`dropped_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L157),
[`write_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L159),
[`sync_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L161), and
[`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L163) expose
current writer status without granting or revoking execution permission.

[`market_data_persistence_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L393)
returns the configured policy or disabled default.
[`market_data_persistence_blocks_trading`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L401)
is the direct host-facing safety query. The host must apply it to its execution
admission path; a persistence failure action does not itself own or stop an
execution engine. [`market_data_persistence_health_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L408)
provides the stable compact JSON representation used in runtime diagnostics.

## Opaque market-data checkpoints

[`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63)
contains a caller-defined encoded payload and its identity/sequence metadata.
[`MarketDataCheckpoint::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L88)
sets a zero identifier (store assigns the next ID), zero provider and event
sequence anchors, zero creation time (store uses current Unix nanoseconds), and
payload version 1. The checkpoint kind is one of
[`Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L88),
[`Analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L90),
[`BookAndAnalytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L92),
[`SignalState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L94),
[`SequenceState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L96),
[`RuntimeState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L98), or
[`Custom`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L100).

The public checkpoint fields are [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L65),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L67),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L69),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L71),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L73),
[`provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L75),
[`event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L77),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L79),
[`payload_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L81),
and [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L83).
The runtime treats `payload` as opaque and does not verify that it matches the
selected kind, venue, symbol, or payload version; the host must validate those
contracts before restore.

[`MarketDataCheckpointConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L14)
sets the file root, per-symbol retention, and whether saves call `sync_data`.
[`FileMarketDataCheckpointStore::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L203)
opens or creates that root. Its [`save_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L217)
assigns an ID when zero, rejects reused/lower IDs, writes the checkpoint, and
returns a [`MarketDataCheckpointManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L143)
with the persisted sequence, checksum, payload length, and path.
The manifest exposes [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L145),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L147),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L149),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L151),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L153),
[`provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L155),
[`event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L157),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L159),
[`payload_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L161),
[`payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L163),
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L165), and
[`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L167).

[`Engine::save_market_data_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L322)
coordinates the store with WAL ownership:

- With an engine-owned normalized WAL, it blocks on a writer barrier, replaces
  the checkpoint's supplied `wal_sequence` with the last synchronized sequence,
  then saves the checkpoint.
- With no normalized WAL configured, it preserves the caller's sequence and
  reports `persistence_flushed == false`.
- With an externally owned WAL producer, it returns a configuration error
  because the runtime cannot establish a barrier. The host flushes its writer
  and calls [`FileMarketDataCheckpointStore::save_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L217)
  directly.

The result [`RuntimeCheckpointReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/checkpoint.rs#L19)
contains [`manifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/checkpoint.rs#L21),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/checkpoint.rs#L23),
and [`persistence_flushed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/checkpoint.rs#L25).
[`last_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L348)
returns the latest report retained by the engine. A successful file save is
followed by an audit append; if that audit fails, the method returns an error
even though the checkpoint file and `last_checkpoint` report may already exist.

For host-owned writers, [`MarketDataCheckpointConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L22),
[`with_retain_last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L33),
[`with_sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L39),
and [`FileMarketDataCheckpointStore::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L203)
support direct store ownership after the host establishes its own WAL barrier.

## Native runtime state is a separate contract

[`configure_runtime_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L48),
[`capture_runtime_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L92),
[`prepare_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L203),
and [`commit_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L517)
operate on typed [`RuntimeStateCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L28)
and isolated [`RuntimeRestorePlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L113)
candidates. They serialize runtime-owned books, analytics, sequence state, and
native checkpoint-compatible signals. They do not use the generic opaque
payload or the audit JSONL format as a substitute for a WAL durability barrier.
See the [native runtime checkpoint reference](runtime-native-checkpoints.md)
for their schema, limits, and publication rules.

[`replay_normalized_wal_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1593)
passes one already validated normalized WAL record through the runtime's ingest
path. It does not itself scan or authenticate a WAL file; the host must supply
records in sequence order and enforce any persistence/recovery barrier.

For stored native checkpoint recovery,
[`prepare_stored_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L442)
prepares a candidate from the selected stored checkpoint, while
[`prepare_stored_runtime_restore_from_wal_segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L466)
prepares from segmented WAL roots using the supplied recovery bounds. Both
return a staged restore plan. Preparation does not mutate the live engine or
publish readiness; the caller must validate provenance and coverage before
committing the plan.

### Runtime checkpoint schema version

[`RUNTIME_CHECKPOINT_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L11) labels the runtime domain-checkpoint representation. It is distinct from the market-data WAL frame version and opaque persistence checkpoint versions. A restore must validate the schema version before handing checkpoint state to runtime reconstruction.

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`MarketDataRecoveryPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L457)

| Field | Meaning |
| --- | --- |
| [`require_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L459) | Require a checkpoint before replaying WAL records. |
| [`allow_truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L461) | Allow recovery from a WAL that ends with a truncated tail. |
| [`allow_sequence_gaps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L463) | Allow recovery when WAL sequence gaps are detected. |
| [`request_snapshot_on_gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L465) | Request a fresh provider snapshot when gaps are detected. |
| [`disable_trading_until_clean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L467) | Disable trading unless recovery is fully clean. |

## See also

- [Persistence, Replay, and Evidence](../concepts/persistence-replay-and-evidence.md)
- [Persistence and Recovery Boundaries](../architecture/persistence-and-recovery-boundaries.md)
- [Runtime Source and Instrument Isolation](runtime-isolation.md)
- [Runtime Analytics and Signal Queries](runtime-analytics.md)
