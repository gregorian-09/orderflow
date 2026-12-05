# Native Runtime Checkpoints and Restore

The native checkpoint API captures and reconstructs the runtime's complete
domain state: books, analytics owners, sequence caches, signal state, and
related derived state. Use it when recovery must resume the same native
analytics history, rather than restore a provider-defined opaque payload or
reset analytics from a book-only snapshot.

[`RuntimeStateCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L28)
is not the generic [`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63).
The runtime frame has a versioned schema and validates effective runtime
configuration, a host-attested deployment identity, native state, and replay
before publication. Its SHA-256 digest detects corruption; it does not
authenticate the host, deployment, or checkpoint source.

## Enable before processing

[`RuntimeCheckpointLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L64)
defines byte, symbol, row, accounted-heap, replay-event, tickbar-history, and
WAL-file bounds. [`RuntimeCheckpointLimits::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L79)
accepts encoded frames from 256 bytes through 256 MiB, 1–4,096 symbols,
1–1,048,576 aggregate rows, 1 byte–1 GiB of accounted heap, and up to
1,048,576 replay events. Defaults are 16 MiB, 1,024 symbols, 1,048,576 rows,
256 MiB heap, 100,000 replay events, 16,384 retained tickbar inputs, and 256
WAL files. The heap number is conservative reconstruction accounting, not an
RSS limit. [`with_wal_file_limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L108)
and [`with_tickbar_tick_limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L119)
override those respective bounds.

Call [`Engine::configure_runtime_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L48)
while the engine is stopped and before its first event. It rejects repeated or
late configuration, nonempty domain state, and an all-zero identity without
changing the existing engine. The 32-byte identity is a host-attested digest
for the exact source/partition/profile owners and symbol bindings. The runtime
stores and compares it but does not fetch or validate the host's artifacts.
The engine's signal type must implement the sealed
[`NativeCheckpointSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/independent.rs#L19)
contract; arbitrary user signal implementations do not automatically qualify.

```rust
use of_adapters::MarketDataAdapter;
use of_runtime::{Engine, RuntimeCheckpointLimits, RuntimeRestoreError};
use of_signals::DeltaMomentumSignal;

fn enable_checkpoints<A: MarketDataAdapter>(
    engine: &mut Engine<A, DeltaMomentumSignal>,
    deployment_identity: [u8; 32],
) -> Result<(), RuntimeRestoreError> {
    let limits = RuntimeCheckpointLimits::new(
        16 * 1024 * 1024,
        1024,
        1_048_576,
        256 * 1024 * 1024,
        100_000,
    )?;
    engine.configure_runtime_checkpoints(deployment_identity, limits)
}
```

Configuration does not start the adapter, mark the feed ready, or grant
consumer permission. The caller must provide the correct identity from its
validated deployment configuration.

## Capture a complete native frame

[`Engine::capture_runtime_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L92)
requires checkpoint support and a complete, valid native prefix. Call
[`Engine::mark_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L563)
only after a complete snapshot/sequence barrier has been established; that
transition marks the current native prefix valid for capture. Failed,
quality-blocked, or otherwise invalid native processing can invalidate or
poison that state until validated restoration. Capture validates the encoded
candidate by independently decoding and checking it before returning. It does
not mutate live engine state or drain completed tickbars.

The `wal_sequence` argument is an anchor supplied by the owner coordinating
durability. Reject `u64::MAX`; the anchor must correspond to the exact durable
event prefix represented by the native state. For an engine-owned normalized
WAL, use [`Engine::save_runtime_state_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L146)
to flush first and save with the same synchronized sequence inside and outside
the frame. It requires an engine-owned normalized WAL and a
[`FileMarketDataCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L197).
The saved outer [`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63)
uses kind `RuntimeState`, the configured runtime instance ID, and the native
schema version as its payload version.

For a host-owned writer, the host must establish its own durability barrier,
call [`capture_runtime_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L92)
with that trusted anchor, and persist the returned frame bytes. The method
[`RuntimeStateCheckpoint::as_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L82)
borrows the complete immutable frame. The frame's
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L86)
and [`deployment_identity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L92)
accessors read the bound values for validation and storage coordination.

The caller can reconstruct a frame from persisted bytes with
[`RuntimeStateCheckpoint::from_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L46).
It checks bounded length, magic, schema version, framing length, and SHA-256
before copying. It does not by itself validate nested domain fields or current
engine compatibility; restore preparation performs those checks.

## Prepare isolated restore

[`Engine::prepare_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L203)
reconstructs the checkpoint in an independent candidate, validates all
supplied [`MarketDataWalRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L175)
values, and replays a contiguous interval from checkpoint sequence + 1 through
the exact `target`. Records must already be checksum-validated by the trusted
WAL owner. The method rejects gaps, duplicates, filtering, unsupported record
kinds, invalid payloads, quality-blocked events, and replay beyond configured
limits. Empty, zero-metadata segment-seal records advance the WAL sequence but
do not update native state. Normalized WAL does not preserve physical poll
batch boundaries.

[`Engine::prepare_runtime_restore_from_wal_segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L363)
can perform bounded file scanning itself. It takes segment paths in chain
order, a trusted [`MarketDataWalReadAnchor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L15),
and a target sequence. The initial anchor must come from a validated manifest
for the same deployment; subsequent anchors are derived from validated bytes.
It reads files without opening them for append, validates the full segment
chain including records before the checkpoint, and enforces file, scan-byte,
record, replay, and copy bounds.

Both methods return a [`RuntimeRestorePlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L113)
bound to the engine's current identity, configuration fingerprint, and domain
revision. It contains no live adapter, persistence owner, readiness authority,
or admission stamps. Dropping it does not change the engine. Its
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L204),
[`replayed_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L208),
and [`validated_wal_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L212)
accessors describe the staged candidate; validated records include storage-only
segment seals.

Any failed preparation preserves the live domain, readiness, metrics,
persistence, and consumer admission. Candidate panics are caught and reported
as restore errors.

## Commit after recovery is active

Use [`Engine::begin_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L543)
to revoke consumer scopes and move the active runtime into `Recovering` before
publishing a prepared plan. [`Engine::commit_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L517)
checks that the plan still belongs to this engine/revision, the effective
configuration is unchanged, the engine remains started and recovering, the
adapter is connected and healthy, and external supervision is not reconnecting.
All fallible checks happen before live-domain replacement. On a returned error,
the old domain and existing admission remain unchanged.

On success, the candidate domain and its sequence caches replace the old state;
the adapter, persistence, runtime clock, and telemetry owners remain live. The
runtime sets local readiness to `MarketDataReady` and reports the final
[`RuntimeRestoreReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L221),
whose [`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L223),
[`replayed_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L225),
and [`validated_wal_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L227)
describe the published state. It also revokes consumer scopes and clears cached
admission stamps. The host must publish fresh exact-scope profile/metadata/
recovery evidence and a new signal before execution consumers can resume.

```rust
use of_adapters::MarketDataAdapter;
use of_persist::{MarketDataWalRecord, MarketDataWalSequence};
use of_runtime::{
    Engine, RuntimeRestoreError, RuntimeRestoreReport, RuntimeStateCheckpoint,
};
use of_signals::DeltaMomentumSignal;

fn restore<A: MarketDataAdapter>(
    engine: &mut Engine<A, DeltaMomentumSignal>,
    checkpoint: &RuntimeStateCheckpoint,
    records: &[MarketDataWalRecord],
    target: MarketDataWalSequence,
) -> Result<RuntimeRestoreReport, Box<dyn std::error::Error>> {
    engine.begin_recovery()?;
    let plan = engine.prepare_runtime_restore(checkpoint, records, target)?;
    Ok(engine.commit_runtime_restore(plan)?)
}
```

The host must establish the source recovery barrier and validate the WAL
records before calling this function. The code shows the runtime portion of the
sequence; it does not fetch snapshots or publish readiness evidence.

## Limits and error handling

[`RuntimeRestoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L16)
is non-exhaustive. It distinguishes invalid framing/state, unsupported schema,
integrity, identity/configuration mismatch, capacity/allocation, missing
checkpoint setup, tickbar compatibility, invalid WAL anchors/read, invalid
replay, caught candidate panic, stale plan, and a runtime that is not in the
required recovery state. Handle unknown future variants conservatively.

[`RuntimeCheckpointLimits::with_wal_file_limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L108)
sets the segment-count maximum from 1 through 4,096.
[`with_tickbar_tick_limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L119)
sets retained ticks per owner, from 1 through the aggregate row maximum.
Checkpoint bytes, symbol count, row count, heap, and replay count all apply to
the complete candidate, including histories and replay growth. The same bytes
are not a guaranteed hard cap on total process memory because the live engine,
caller buffers, allocation overhead, and external objects are separate owners.

The [`RuntimeRestoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L16)
variants include [`InvalidState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L18),
[`UnsupportedVersion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L20),
[`Integrity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L22),
[`Identity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L24),
[`Configuration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L26),
[`Capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L28),
[`AllocationFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L30),
[`NotConfigured`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L32),
[`Tickbar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L34),
[`WalAnchor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L36),
[`WalRead`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L38),
[`Replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L40),
[`CandidatePanic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L42),
[`StalePlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L44),
and [`NotRecovering`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L46).

## See also

- [Runtime WAL and Market-Data Checkpoints](runtime-persistence.md)
- [Runtime Source and Instrument Isolation](runtime-isolation.md)
- [Persistence, Replay, and Evidence](../concepts/persistence-replay-and-evidence.md)
- [Persistence and Recovery Boundaries](../architecture/persistence-and-recovery-boundaries.md)
