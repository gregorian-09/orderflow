# Persistence and Recovery

Persistence preserves records and checkpoints. Recovery decides which records
are trustworthy, reconstructs local state from them, and gathers any external
evidence that the local files cannot provide. A valid file checksum is evidence
of file integrity; it does not prove that the checkpoint belongs to the current
provider profile, that the replay is complete, or that a venue agrees with the
recovered state.

## Choose the evidence that matches the state being recovered

Orderflow has several persistence formats because they answer different
questions. A normalized log is not a provider-wire archive, and a checksum-valid
checkpoint is not a complete recovery decision.

| Stored data | What it preserves | What it does not establish |
| --- | --- | --- |
| [Rolling JSONL store](../api-reference/rolling-jsonl-store.md) | Readable normalized trades and book events organized by venue and symbol. | Original provider payloads, complete ordering guarantees, or reconstructed runtime state. |
| [Normalized WAL](../api-reference/normalized-market-data-wal.md) | Ordered normalized records, sequence anchors, framing, and integrity information for replay. | Provider-wire evidence or the in-memory domain state produced by applying those records. |
| [Raw provider capture](../api-reference/raw-provider-capture.md) | Provider-native messages with capture metadata for protocol diagnosis and deterministic decoder input. | A canonical book, analytics state, signal state, or execution ledger. |
| [Market-data checkpoint](../api-reference/checkpoints-and-recovery.md) | A caller-owned opaque payload and its source, instrument, schema, and sequence metadata. | Payload meaning or safe restoration; the host must decode and validate the payload. |
| [Native runtime checkpoint](../api-reference/runtime-native-checkpoints.md) | A versioned snapshot of supported runtime books, analytics, sequence state, and built-in signal state. | Venue authentication or state outside the captured runtime boundary. |
| [Execution checkpoint and WAL](../api-reference/execution-recovery.md) | Local OMS orders, positions, kill-switch state, and ordered journal effects. | Current venue orders, fills, or external position truth. |

Select a recovery path that matches the failed component. Market-data recovery
can reconstruct local books from a trusted checkpoint and a contiguous WAL
tail. Execution recovery reconstructs the local OMS ledger, then compares it
with venue and position evidence before submissions resume.

## Recovery sequence

```mermaid
flowchart TD
    A[Stop new risky work] --> B[Inspect checkpoint and journal integrity]
    B --> C{Identity and replay interval valid}
    C -->|Yes| D[Stage restored local state]
    C -->|Gap| E[Request a fresh provider snapshot]
    C -->|Corrupt or mismatched| F[Keep admission closed]
    D --> G[Reconcile external state where required]
    E --> G
    G --> H[Publish fresh readiness evidence]
    F --> I[Preserve files and investigate]
```

### 1. Close admission and preserve evidence

Do not submit new orders or treat incoming market data as continuous while the
source of truth is uncertain. Use
[`Engine::begin_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L543)
to revoke runtime consumer scopes during a market-data recovery. If continued
polling or ingestion would make the state less trustworthy, use
[`Engine::fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L603).
For order entry, keep the execution recovery policy and host dispatch gate
closed until both local replay and required venue reconciliation are complete.

Preserve the relevant WAL segments, checkpoint files and manifests, provider
profile identity, deployment configuration identity, and runtime/release
version. Avoid pruning or rewriting recovery files while assessing an incident;
inspection and recovery planning should precede repair or retention actions.

### 2. Inspect integrity and durability

For a single-file market-data WAL,
[`MarketDataWal::inspect_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L145)
returns framing and integrity evidence without replaying events into the
runtime. For segmented storage,
[`SegmentedMarketDataWal::inspect_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L422)
checks the segment set and its manifest/sequence links. For checkpoint files,
[`FileMarketDataCheckpointStore::validate_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L366)
reports validity, checksum failures, and truncation.

Treat an accepted asynchronous WAL record and a synchronized record as
different states. If the writer is still active, inspect
[`Engine::market_data_persistence_health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L385)
and [`Engine::market_data_writer_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L378).
The latter returns [`BoundedMarketDataWriterMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L292),
including [`last_synced_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L340),
which can anchor a checkpoint. An engine-owned writer can
establish a blocking barrier with
[`Engine::flush_market_data_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L258).
An externally owned writer must be flushed by its owner. A shutdown report's
[`wal_synced`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L134)
field is explicit evidence that the engine-owned WAL barrier succeeded; a
timeout or cancellation reason alone does not establish durability.

For recovery after process failure, the writer may no longer be available to
flush. In that case, rely on the persisted WAL's integrity report, sequence
range, and checkpoint anchor. Do not promote the last observed or enqueued
sequence to a durable checkpoint boundary without a successful barrier.

### 3. Select a checkpoint and plan replay

Confirm that the checkpoint matches the expected source, venue, partition,
instrument, provider profile, runtime identity, and payload/schema version.
[`FileMarketDataCheckpointStore::load_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L329)
returns the newest valid checkpoint by identifier (optionally constrained by
kind), but validity alone does not prove that its identity or WAL anchor matches
the current deployment. Check the returned
[`MarketDataCheckpointManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L143)
against the intended recovery set.

Feed the selected checkpoint and WAL integrity result into
[`plan_market_data_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L585).
The default [`MarketDataRecoveryPolicy::fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L472)
requires a checkpoint, rejects truncated tails and sequence gaps, and disables
trading unless recovery is clean. Its
[`MarketDataRecoveryPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L559)
reports the recovery status, replay range, whether a fresh snapshot is needed,
whether trading remains disabled, and the ordered host actions.

The plan is a decision record, not a replay executor. The host applies its
actions, uses bounded replay limits appropriate to the deployment, rebuilds
state in isolation, and validates the resulting barrier. A plan that contains
[`AbortRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L451)
must not be interpreted as permission to skip the failed checks and continue.

| Finding | Recovery meaning | Safe next step |
| --- | --- | --- |
| Clean replay | The checkpoint anchor and WAL interval satisfy the selected policy. | Stage the checkpoint and replay its contiguous tail; validate the final anchor before publishing readiness. |
| Missing checkpoint | No checkpoint is available for the selected recovery kind. | Replay from the beginning only if the complete required WAL exists; otherwise obtain a fresh provider snapshot and rebuild. |
| Sequence gap | The local log cannot prove a continuous event history. | Keep admission closed and request a provider snapshot or other authoritative baseline. |
| Truncated tail | The persisted log ends inside an incomplete frame or record. | Preserve the damaged files; accept a truncated tail only under an explicit policy and after establishing a clean replacement baseline. |
| Corrupt WAL or checkpoint | Integrity validation failed. | Do not restore from the failed artifact. Preserve it for diagnosis and recover from an independently validated source. |
| Identity or schema mismatch | The data belongs to a different configuration, source profile, or supported schema. | Do not decode it as current state; use a compatible reader/migration path or rebuild from a trusted source. |

### 4. Stage state before replacing live state

An opaque [`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63)
payload is decoded and validated by its owner. The persistence crate validates
the container and returns the payload; it does not deserialize that payload
into [`of_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/lib.rs#L1) state or publish runtime
readiness.

For supported native state, configure capture before processing, establish a
trusted WAL barrier, and restore into an isolated candidate with
[`Engine::prepare_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L203).
After the market-data source is in recovery state, publish the validated
candidate with
[`Engine::commit_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L517).
The preparation step does not mutate the live domain; a failed or stale plan
must be handled without treating partial candidate data as active state.

For native runtime checkpoints, a valid SHA-256 digest detects accidental
corruption but does not authenticate who created the file. Compare the
checkpoint's deployment identity and effective configuration with the trusted
current deployment identity before restoration.

### 5. Reconcile state that local logs cannot prove

Market-data logs can reconstruct only the events they recorded. Provider truth
may still be required to recover a missing sequence range, validate the current
book, or establish a fresh snapshot barrier.

Execution journals establish the local OMS history, not the exchange's current
view. [`ExecutionCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L31)
captures local open orders and positions at a WAL sequence;
[`RecoveryPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L444)
and [`recover_oms_state_from_segmented_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L1011)
reconstruct that local ledger. Compare the recovered orders and positions with
venue order status, fills, drop-copy records, and the configured position
source through the applicable
[`OmsReconciliationCoordinator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L437).
Its [`blocks_submissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L211)
policy result must be enforced at the host's execution boundary; the
reconciliation report does not itself submit cancels or mutate the venue.

### 6. Reopen only after the evidence is complete

For market data, publish readiness only after the recovered state is complete,
sequence continuity is established, and active quality flags are clear. The
runtime uses [`Engine::mark_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L563)
to publish that barrier. If consumers use scoped admission, publish new
scope-matched [`ReadinessEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L121)
after restore and revalidate stamps immediately before dispatch.

For execution, use the configured
[`evaluate_recovery_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L872)
decision and require its blockers to be clear, including full replay to the
latest WAL sequence, required reconciliation, and any operator approval. The
host remains responsible for enforcing the decision; a readiness report does
not replace the final command gate.

## Capture and shutdown boundaries

Checkpoint cadence determines the amount of WAL work and state reconstruction
required after a failure. It does not determine durability by itself. A
checkpoint sequence must refer to the exact event prefix represented by its
payload and must not exceed the last confirmed durable WAL sequence.

Use [`Engine::save_runtime_state_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L146)
when the runtime owns the normalized WAL and checkpoint store. The operation
flushes the writer and records the synchronized sequence as the checkpoint
anchor. For an externally owned writer, its host establishes the barrier and
supplies that trusted anchor. See the
[runtime persistence API](../api-reference/runtime-persistence.md) and
[native checkpoint API](../api-reference/runtime-native-checkpoints.md) for
ownership, staging, and failure semantics.

Before planned shutdown, retain the
[`RuntimeShutdownReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L111)
and inspect whether [`worker_finished`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L117),
[`engine_released`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L119), and
[`wal_synced`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L134)
confirm the outcomes required by the deployment. A timed-out worker may still
be cleaning up; do not assume resources are released or records are durable
until the report confirms those facts.

## Related references

- [Market-data checkpoints and recovery plans](../api-reference/checkpoints-and-recovery.md)
- [Bounded WAL replay](../api-reference/bounded-wal-replay.md)
- [Runtime WAL and market-data persistence](../api-reference/runtime-persistence.md)
- [Native runtime checkpoints and restore](../api-reference/runtime-native-checkpoints.md)
- [Execution checkpoints and recovery](../api-reference/execution-recovery.md)
- [OMS reconciliation](../api-reference/execution-oms-reconciliation.md)
- [Sequences, quality, readiness, and recovery](../concepts/sequences-quality-readiness-recovery.md)
- [Persistence, replay, and evidence](../concepts/persistence-replay-and-evidence.md)
