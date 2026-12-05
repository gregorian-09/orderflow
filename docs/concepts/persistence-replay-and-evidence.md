# Persistence, Replay, and Evidence

Persistence stores records beyond the lifetime of an in-memory process. Replay
reads stored records in a defined order. Evidence describes what was stored,
validated, or attested. None of these terms alone means that a complete runtime
has been reconstructed or that a consumer is safe to reopen.

## Storage forms

[`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs) provides several distinct
storage responsibilities, including:

- JSONL rolling storage for normalized trade and book records through
  [`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21);
- normalized market-data WALs, including segmented storage, through
  [`MarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L14);
- raw provider capture through
  [`RawCaptureRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L401)
  and its input/metadata types;
- bounded writers and producer queues;
- checkpoints and bounded replay/recovery helpers, including
  [`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63).

[`of_persist_parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/lib.rs) provides
cold export into Parquet through
[`MarketDataParquetWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L15).
These formats have
different goals. A raw capture preserves provider input; normalized storage
preserves decoded domain events; a checkpoint stores state for a defined owner.
Choose the format based on what must be inspected or recovered later.

## Replay

Replay reads records subject to sequence ranges, filters, limits, and format
rules. It can validate framing and integrity and supply events to a caller.
The caller or runtime still decides how those events rebuild books, analytics,
signals, and other state.

An event-log replay is not necessarily a complete runtime restore. Runtime
state may include books, accumulator internals, signal state, sequence trackers,
pending bars, metadata, and external recovery anchors. If the chosen stored
records do not cover all required state, recovery needs an appropriate
checkpoint, source snapshot, or an explicit acknowledgment of lost history.

## Evidence

Persistence APIs may return integrity reports, manifests, sequence anchors,
checkpoint validation results, durability outcomes, or replay results. These
are evidence about the storage operation and records the library observed.
They do not authenticate the provider or establish venue permission unless a
separate trusted host process supplies that fact.

Readiness evidence is a separate host attestation bound to a scope and recovery
epoch. The host derives it from actual pinned owners, metadata, and permissions.
Storage validation does not create readiness evidence automatically.

## Durability and recovery boundary

Writing a record, flushing a buffer, syncing durable storage, validating a
checkpoint, replaying events, restoring an owner, and publishing readiness are
different steps. Consult the selected API's guarantees to determine which step
completed and what may remain incomplete after an error.

```mermaid
flowchart TD
    Capture["Capture or write"] --> Durable["Flush or sync"]
    Durable --> Validate["Validate or scan"]
    Validate --> Replay["Replay or restore"]
    Replay --> Host["Host checks scope and policy"]
    Host --> Ready["Publish readiness evidence"]
```

The storage crate reports storage and validation outcomes. The host/runtime
owns domain reconstruction and the decision to publish readiness. A successful
storage or replay result must not be presented as provider certification or as
proof that every runtime subsystem is ready.

## Related concepts

- [Sequences, Quality Flags, Readiness, and Recovery](sequences-quality-readiness-recovery.md)
- [Analytics Windows and Checkpoints](analytics-windows-and-checkpoints.md)
- [System and Data Flow](system-and-data-flow.md)
