# Persistence and Recovery Boundaries

Persistence records data and provides bounded inspection, replay, and recovery
evidence. It does not independently decide that reconstructed domain state is
valid for signal or order admission. The host/runtime owns reconstruction,
consistency checks, and readiness publication.

## Storage paths

```mermaid
flowchart TD
    Event[Normalized event] --> Runtime[Runtime event processing]
    Runtime -->|best-effort JSONL integration| JSONL[RollingStore history]
    Runtime -->|policy-controlled enqueue| Queue[Bounded WAL writer]
    Queue --> WAL[Segmented normalized WAL]
    Raw[Provider wire bytes] --> Capture[Raw capture writer]
    WAL --> Inspect[Integrity validation and bounded replay]
    JSONL --> Read[Filtered history read]
    Inspect --> Rebuild[Host/runtime state reconstruction]
    Read --> Rebuild
    Capture --> Evidence[Provider diagnostics and replay evidence]
    Checkpoint[Validated checkpoint files] --> Rebuild
    Rebuild --> Validate[Validate state and feed continuity]
    Validate --> Ready[Host publishes readiness evidence]
```

[`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21)
stores normalized book and trade history as per-symbol JSONL files, supports
filtered reads, and can apply size/age retention. Runtime integration ignores
its append errors, so it is useful as a simple history facility but should not
be treated as a durable admission barrier.

The recovery-oriented binary
[`MarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L14) is the
single-file format. It assigns its own record sequence, validates existing
frames on open, and maintains a checksum chain. Production runtime configuration
uses [`SegmentedMarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L204)
with bounded asynchronous admission, segment rotation, and explicit sync
policy. [`SegmentedMarketDataWal::append_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L300)
and [`sync_data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L362)
define write and durability operations. Queue acceptance is distinct from
record persistence; use the runtime's flush or shutdown barrier when a
durability boundary is required.

[`BoundedRawCaptureWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L543)
keeps provider-message records and metadata separately. It supports protocol
diagnostics and fixture replay; raw bytes are not interchangeable with
normalized events or a validated market-state checkpoint. A
[`FileMarketDataCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L197)
stores checkpoint payloads and manifests. Checkpoints provide a starting point
for reconstruction; they do not certify that a provider feed has caught up.

## Recovery handoff

The replay layer returns records or a bounded recovery result, including
integrity and recovery-plan evidence. The runtime
applies them to its own state and must preserve symbol identity, sequence
scope, timestamps, quality flags, and feature configuration. A recovered book
does not prove trade-history completeness; a checkpoint does not prove the
current feed has caught up.

[`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs#L1) owns storage and recovery
contracts. [`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs#L1) owns
scoped evidence and admission primitives. The runtime or host binds that
evidence to its reconstructed state and publishes readiness only after
validation. This separation prevents a successful file read from being
treated as permission to emit signals or submit orders.

## Durability is a configured property

Append, flush, and sync behavior depend on the selected store and policy.
[`Engine::configure_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L226)
installs a bounded writer and its failure action;
[`Engine::flush_market_data_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L258)
establishes a writer barrier when the engine owns that writer. A record
accepted into an in-memory queue is not yet a durability barrier. Hosts should
inspect persistence health and require a successful flush or shutdown result
before claiming a recoverable boundary.
