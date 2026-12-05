# Runtime Source and Instrument Isolation

[`IsolatedRuntime<S>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/mod.rs#L99)
provides an opt-in bounded processing owner beneath a shared normalized
adapter. It separates resources and native analytics by source, partition, and
exact instrument while keeping transport and readiness evidence in host-owned
systems. Use it when one source or instrument must not consume another one's
reserved queue, native-state budget, or processing work.

The topology is static after start. It does not open or duplicate sockets,
perform persistence I/O, create a background worker, retry events, or make
provider-specific sequence guarantees. The host retains transport provenance,
WAL ownership, source recovery, and coordination with the separate readiness
authority.

```mermaid
flowchart TD
    ROOT[IsolatedRuntime root budget] --> SRC[Source reservation]
    SRC --> PART[Partition reservation]
    PART --> SCOPE[Exact source / partition / venue / instrument scope]
    SCOPE --> QUEUE[Fixed compact event queue]
    QUEUE --> DRAIN[Round-robin bounded drain]
    DRAIN --> NATIVE[Independent native analytics and signal state]
    NATIVE --> GATE[ReadinessScope: separate consumer authority]
```

## Reservations and limits

[`IsolationBudget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L67)
reserves instrument slots, compact queue bytes, conservatively accounted native
state bytes, and drain work. [`IsolationBudget::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L79)
requires 1–4,096 scopes, 1 byte–1 GiB of queue storage, and 1 byte–1 TiB of
accounted state. Its initial work quota equals the scope count.
[`multiplied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L102)
builds an aggregate reservation for identical children with checked arithmetic;
[`with_work_per_drain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L124)
sets total work between the scope count and 1,000,000. The
[`scopes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L132),
[`queue_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L136),
[`state_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L140), and
[`work_per_drain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L144)
accessors report those declared maxima.

Every child reserves its complete maximum from its parent before registration
commits. The root, source, and partition budgets are hard fences; unused
capacity in one child cannot be borrowed by a peer. The 256 MiB per-instrument
native reservation is logical accounting, not an eager allocation or an RSS
limit. Caller-owned buffers, allocator overhead, transport allocations, and
checkpoint scratch have separate ownership.

[`IsolationScopeLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L183)
sets each instrument's queue, book depth, profile capacity, analytics window,
recovery-epoch event maximum, per-drain attempt maximum, sequence policy,
numeric envelope, and optional tickbar interval.
[`IsolationScopeLimits::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L204)
accepts queue slots 1–65,536, book/profile bounds 1–4,096, window 1–256, and
epoch work 1–1,000,000. Defaults are one attempt per drain, per-kind contiguous
sequences, absolute price at most 1,000,000,000, event size at most 1,000,000,
and no tickbar.
[`with_sequence_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L235)
selects either [`PerKindContiguous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L48)
or [`SourceValidated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L53).
The latter is an explicit host assertion that a pinned upstream owner already
checks real wire/session continuity; it does not disable quality checks,
global WAL checks, or observed-watermark recovery checks.
[`with_numeric_limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L248)
selects a checked absolute-price and event-size envelope.
[`with_work_per_drain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L272)
sets the instrument's independent work quota. With the optional `tickbar`
feature, [`with_tickbar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L284)
requires a whole-second-or-longer interval and reserves bounded per-owner bar
history. [`reservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L292)
returns the complete budget this instrument requires from its parent.

## Register a static topology

[`IsolatedRuntime::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/mod.rs#L118)
creates an empty runtime with maximum source and partition counts, a root
[`IsolationBudget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L67),
and a shared [`RuntimeClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs#L17).
Each maximum count is 1–4,096, and the root scope reservation must be nonzero.
Register in parent-first order before the first call to
[`start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L111):

1. [`add_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/topology.rs#L36)
   reserves a full source budget at the root.
2. [`add_partition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/topology.rs#L68)
   reserves a full partition budget below its exact source. Partition IDs are
   unique within a source.
3. [`add_scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/topology.rs#L117)
   reserves an exact instrument below its partition and creates independent
   native state.

Source and partition identifiers must be nonblank and at most 128 bytes.
[`add_scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/topology.rs#L117) requires
the supplied [`ReadinessScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L45)
to bind the same source, partition, venue, and instrument. It also takes a
signal implementing the sealed [`NativeCheckpointSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/builtin_checkpoint/independent.rs#L19)
contract, the instrument limits, and a nonzero 32-byte deployment identity for
complete checkpoints. The registration reserves its queue and completes all
fallible native setup before publishing the new scope; failure preserves
existing registrations and parent reservations.

The returned [`IsolationSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L12),
[`IsolationPartition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L26),
and [`IsolationScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L40)
handles carry owner identity. Clones refer to the same registered owner. Their
[`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L18),
[`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L32), and
[`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L46) accessors are
for diagnostics only and cannot reconstruct a valid handle. Passing a handle
from another isolated runtime returns a foreign-handle error.

[`start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L111) freezes
registration and enables resource admission. It revokes all consumer scopes and
sets the internal native engines to synchronizing. A resource state of
[`Running`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L307) does not
mean the market data is ready or grant consumer permission; the separate
[`ReadinessScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L45) must receive
fresh evidence and signal publication.

## Enqueue and drain

The host offers normalized [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12)
records with explicit scope or partition provenance:

- [`enqueue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L142) targets
  one exact [`IsolationScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L40).
- [`enqueue_partition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L19)
  finds the exact instrument only inside the supplied
  [`IsolationPartition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/handles.rs#L26).

Venue/symbol text alone cannot establish which partition delivered a record.
The host must preserve provenance from the source boundary. Input is copied
into compact fixed-size queue records without retaining event-derived strings;
native analytics update later during drain, not during enqueue.

Before enqueueing, the runtime records offered book/trade sequence high-water
marks, including records later rejected for quality, numeric, or queue limits.
Every record must match the registered symbol, have zero quality flags, use a
nonzero sequence, have exchange time representable as signed nanoseconds, and
fit the scope's configured price and size envelope. Under
[`PerKindContiguous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L48),
book and trade counters are checked independently. Under
[`SourceValidated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L53),
the trusted host supplies actual continuity validation, but recovery still
must cover the highest sequence offered to this runtime.

Unknown instrument or mismatched identity rejects without closing a correctly
bound scope. Invalid quality or numeric data, queue overflow, or exhausted
observation capacity closes only the affected scope, discards its pending queue,
and revokes its consumer authority. A paused parent or scope rejects and counts
the offered event as discarded. Peer scopes retain their queues and state.

[`drain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L224) attempts at
most the minimum of caller `max_work` and the root work reservation; the caller
bound cannot exceed 1,000,000. Zero is a no-op. A persistent round-robin cursor
gives each eligible instrument one record per turn while also enforcing each
source, partition, and scope's independent work quota. A failed attempt consumes
work. Native arithmetic failure or a caught host-clock panic closes that one
scope and its pending queue; other eligible instruments continue in the same
call. No failed event is retried.

[`IsolationDrainReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L342)
reports [`attempted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L344),
[`applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L346), and
[`paused`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L348) counts.
[`scope_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L291)
returns per-instrument [`IsolationScopeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L315)
counters, including queue depth, applied/discarded counts, pauses, observed
sequence watermarks, and the last automatic error. Its public fields are
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L317),
[`queued`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L319),
[`epoch_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L321),
[`drain_work`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L323),
[`applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L325),
[`discarded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L327),
[`pauses`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L329),
[`observed_book_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L331),
[`observed_trade_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L333),
and [`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L336).
[`source_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L49)
and [`partition_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L66)
return [`IsolationGroupSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L354)
reservations, reserved capacity, queue totals, running/paused children, and
work usage. Its [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L356),
[`budget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L358),
[`reserved`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L360),
[`queued`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L362),
[`running_scopes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L364),
[`paused_scopes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L366),
and [`drain_work`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L368)
fields show the aggregate.

## Read isolated state

[`analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L314)
and [`book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L325)
read the isolated native engine for diagnostics, including its last successfully
applied prefix. They return `Option` snapshots and do not authorize a consumer
action. To obtain a signal for an actual consumer, use
[`signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/processing.rs#L338).
That method requires a started runtime, open source and partition parents, a
running scope, current readiness evidence, and a signal published under that
evidence. It returns [`ReadinessSignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs#L14)
with the signal and its admission stamp. Resource or readiness failure returns
[`IsolationError::NotReady`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L39);
a caught signal/clock panic revokes only that consumer scope.

## Pause and recover

Automatic resource closure and explicit
[`pause_scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L44)
discard that instrument's pending queue and revoke its readiness epoch.
[`pause_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L60)
and [`pause_partition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L82)
close their descendants while leaving siblings outside that parent untouched.
[`resume_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L105)
and [`resume_partition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L125)
remove only the selected parent resource fence; they do not reopen child scopes
or restore consumer permission.

A paused scope can obtain an owner- and closure-generation-bound
[`IsolationRecoveryTicket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L14)
through [`recovery_ticket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L145).
The host supplies a complete checkpoint plus checksum-validated
[`MarketDataWalRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L175) values to
[`prepare_scope_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L244).
Preparation builds an independent candidate, checks limits/configuration and
replay, and verifies that restored native book/trade state covers every
observed watermark. It does not mutate the live native state, queue, or
consumer admission. [`commit_scope_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L302)
publishes only if the ticket and offered-input generation are still current and
the parent fences are open. After publication the scope is resource-running,
but cached readiness stamps remain revoked: publish fresh exact-scope evidence
and ingest a fresh signal before resuming consumer actions.

[`capture_scope_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L197)
captures only a running, unpaused scope with an empty queue. The host owns the
durable WAL anchor passed as [`MarketDataWalSequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L44)
and retains responsibility for WAL persistence and checksum validation.
Checkpoint and restore values use the runtime's complete native checkpoint
contracts: [`RuntimeStateCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L28)
and [`RuntimeRestoreReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/mod.rs#L221).

When a full trade-history checkpoint is unavailable, the separate
[`prepare_scope_snapshot_reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L109)
path explicitly stages a book baseline and post-snapshot replay while resetting
analytics history. Its [`IsolationSnapshotResetBoundary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L16)
requires both a trusted WAL sequence and an acknowledged trade-history discard
boundary. Commit uses [`commit_scope_snapshot_reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L197)
and still leaves readiness revoked. This path does not present a book-only
snapshot as complete recovered analytics history.

## Errors and boundaries

[`IsolationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L13)
is a non-exhaustive, copyable error enum for invalid configuration, foreign
handles, lifecycle, capacity/allocation, paused scopes, invalid input, native
failure, stale recovery, uncovered input, restore errors, and missing readiness.
Registration errors preserve prior topology and reservations. Runtime-local
faults close only the affected scope unless the host explicitly pauses a parent.
Because recovery tickets bind exact closure generations, repeated closure or
new offered input invalidates previously staged restore plans.

Provider-specific recovery drivers are separate opt-in APIs. This isolation
contract accepts already normalized events and trusted host-owned snapshots and
WAL records; it does not itself call Binance, CME, Nasdaq, or another venue.

### Snapshot reset and native restore plans

Use [`IsolationRestorePlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/recovery.rs#L24)
when the supplied checkpoint restores complete native state and trade history.
It is staged independently and published only through the corresponding
recovery operation; dropping a plan leaves live state paused and unchanged.
For an authoritative book snapshot without full trade history,
[`IsolationSnapshotResetPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L51)
stages a book-only baseline with analytics reset. Its staged snapshot sequence,
trade reset boundary, discarded analytics count, and depth stay candidate-owned;
preparation does not change live domain state or reopen admission.

The published [`IsolationSnapshotResetReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L76)
contains native publication/replay counts in [`native`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L78),
the initial [`snapshot_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L80),
acknowledged [`trade_history_reset_through`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L82),
discarded [`discarded_analytics_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L84),
and loaded [`snapshot_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/snapshot_reset.rs#L86).
This makes history loss explicit: a book snapshot does not claim to reconstruct
the prior trade-driven analytics state.

[`IsolationSequencePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L45)
defines who validates input continuity. [`PerKindContiguous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L48)
requires separate contiguous counters for books and trades;
[`SourceValidated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L53)
is a trust assertion that the pinned source owner has already validated actual
wire continuity. The latter still retains runtime quality and recovery checks.
[`IsolationState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L305)
reports resource admission as [`Running`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L307)
or [`Paused`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/contracts.rs#L309); Running
does not grant consumer readiness or market-data permission.

## See also

- [Runtime Engine and Market-Data Ingestion](runtime-engine.md)
- [Runtime Subscription Batches](runtime-subscriptions.md)
- [Runtime Persistence and Recovery](../architecture/persistence-and-recovery-boundaries.md)
- [Persistence, Replay, and Evidence](../concepts/persistence-replay-and-evidence.md)
- [Sequences, Quality, Readiness, and Recovery](../concepts/sequences-quality-readiness-recovery.md)
