# Scoped native runtime resource isolation

`IsolatedRuntime<S>` is an opt-in normalized data-plane owner below a shared
adapter. R15's boundary covers independent source, partition and instrument
reservations, retained queues/native state, bounded native work scheduling and
independent closure/recovery/admission decisions. It does not duplicate transport
connections or infer provenance from venue/instrument strings. The host supplies
the actual source and partition identity established by its adapter/service owner.
Supported signal owners are the six sealed native checkpoint models.

## Configure immutable resource owners

Construct `IsolationScopeLimits`, then use `reservation()` to size parent budgets.
`IsolationBudget::multiplied` supports identical children; heterogeneous children
can use explicit aggregate slot/queue/state maxima. Budgets default to one drain
turn per reserved instrument; `with_work_per_drain` adds bounded throughput.
Source/partition work quotas must also cover complete child work reservations.
The leaf `IsolationScopeLimits::with_work_per_drain` independently sets each
instrument's maximum attempts per call; it defaults to one. A parent with spare
work cannot enlarge that leaf maximum.

Register source IDs, partition IDs and exact `ReadinessScope` bindings through
`add_source`, `add_partition` and `add_scope`. Scope definitions must match actual
source, partition, venue and instrument. Supply the host-validated nonzero
deployment SHA-256 identity from the pinned source/profile owners. Use a distinct
consumer scope for each owner; sharing one authority gate between independently
owned runtimes is a host ownership error. Identical venue/instrument strings in
different sources remain independent owners.
The runtime composes that host identity with exact scope labels and every frozen
leaf policy field. Native frames carry this derived identity, so a changed leaf
policy cannot silently import a checkpoint from an older resource configuration.

Registration first validates topology/remaining capacity, then reserves storage,
then publishes the child and parent reservation together. Failed registration
preserves existing bindings, reservations and host consumer gates. Queue vectors
reserve actual allocation capacity before publication. There are at most 4096
sources, partitions and instrument slots, subject to stricter host constructor
limits. Bound source, partition, venue, instrument and profile components inherit
the readiness authority's 128-byte ASCII identity contract.

`start` freezes registration and revokes consumer scopes without opening a
transport, writing persistence or invoking a clock. Resource admission starts;
metadata, permission and market-data readiness still require fresh host evidence.
Existing `Engine`, `EngineConfig`, provider interfaces and C/binding defaults are
unchanged. Hosts can continue to use the legacy runtime independently.

## Admit and drain shared-source input

Offer borrowed normalized records through `enqueue` with a configured handle,
or `enqueue_partition` with explicit partition provenance. Unknown/misrouted
instruments reject without adding a dynamic queue or metric series. Once bound,
queues retain scalar native event records, not incoming string allocation
capacity. They cannot grow beyond the leaf reservation, and parent maxima cover
the sum of complete child reservations; peers cannot borrow unused capacity.

The default input envelope permits prices within ±1,000,000,000 integer units,
sizes 0 through 1,000,000, nonzero native sequence numbers and exchange timestamps
that fit signed 64-bit nanoseconds. Scaling belongs to the upstream normalizer.
Book limits count both sides together, profile limits count distinct cumulative
prices, tracker windows lie in 1 through 256, and an epoch applies at most the
configured 1 through 1,000,000 live native events. `with_numeric_limits` supports
instrument-specific scales up to 1,000,000,000,000 absolute price units and
1,000,000,000 size units, with price × size × 4096 fitting `i64`. This conservative
bound covers maximum-depth native integer price/volume reductions without
silently rescaling input. VPIN buckets use the selected event-size maximum;
the native algorithm emits at most one completed bucket per event. Optional
tickbars use intervals of at least
one second, retain at most 16,384 inputs and advance at most 64 windows per live
event. Bar queries drain their instrument's retained output.

`drain(max_work)` attempts at most the requested count and root/source/partition
quotas. One instrument gets one event per turn; the cursor persists across calls.
Idle scanning ends after one full topology pass without progress. Failed attempts
consume work like successful ones. Scope counters and group snapshots expose
applied/discarded work, queue occupancy, reservations, closure and drain charges.
This is bounded cooperative native work, not a wall-clock deadline or preemption
of a host clock callback. Transport polling and its transient buffers remain under
the bounded adapter/service and host scheduling contracts.

The default `PerKindContiguous` sequence policy retains strict consecutive book
and trade counters. For a pinned protocol owner that already validates actual
wire/session continuity, explicitly select `SourceValidated`. It preserves
repeated multi-row packet sequences and sparse per-instrument counters rather
than inventing new provider sequences. It still enforces quality rejection,
observed book/trade watermarks, native numeric/state bounds and contiguous global
WAL replay. Replay rebuilds source-owned sequence high-water marks in the detached
candidate and rechecks full encoded size/allocation budgets before publication.
The policy is configuration-bound; selecting it is a trusted-host assertion about
the real adapter/service owner, not permission to ignore unresolved wire gaps.

Queue overflow, numeric/quality rejection, unsafe native processing, epoch-work
exhaustion or a caught native/host-clock panic closes that instrument, discards
its queue and revokes its consumer epoch. Other eligible instruments continue in
the same drain call. Book/profile preflight rejects growth before native mutation.
An unexpected native failure can leave a partial private prefix; it remains
closed until complete validated restoration. Existing public diagnostics can
inspect the closed prefix without authorizing consumer actions.

## Recover independently

`pause_scope`, `pause_partition` and `pause_source` close exactly their named
descendants. Closures invoke no transport, persistence or host-clock callback.
Closure generations never wrap; exhaustion remains permanently closed. Parent
closures invalidate older child tickets and plans. `resume_source` and
`resume_partition` remove only their own resource fences; instruments and consumer
epochs stay closed until their own recovery completes.

Capture a complete, drained prefix with `capture_scope_checkpoint` and a trusted
durable host-WAL anchor. This explicit host attestation does not open consumer
permission. After closure, obtain `recovery_ticket`; prepare complete native state
and validated contiguous replay with `prepare_scope_restore`. Its staging inherits
the [runtime checkpoint](runtime-checkpoints.md) schema, identity, configuration,
checksum and native arithmetic checks. Recovery record count also cannot exceed
the leaf epoch-work limit.
Before any replay update, every restored auxiliary owner's effective window and
parameters must match the immutable scope factory, independently of the saved
global analytics settings. The core's allocation-free configuration comparison
ignores observations and compares floating parameters by exact bits. All 25
owner schemas classify fields explicitly as state or configuration. Standalone
and generic runtime restores retain their existing effective-configuration
replacement behavior; this stricter policy belongs to the isolated owner.
Replay input also passes the same bound instrument/numeric/quality envelope as
live input before native processing.

Candidates must contain only the bound instrument, fit combined book/profile
limits and retain conservative native-storage headroom. Offered native book and
trade sequence watermarks include discarded input; a candidate cannot stop below
them. A new offer while a plan is staged invalidates publication, even when the
queue is already closed. The same closure ticket can stage an updated complete
tail without resetting the closure generation. Hosts coordinate a quiet source
boundary or repeat staging with the new observations. Sequence/session reset
requires a newly pinned owner/runtime; it cannot roll back an existing owner's
monotonic watermarks.

`commit_scope_restore` rechecks exact runtime/scope/parent generations, observed
input revision and parent resource fences, then performs exclusive native
publication. Returned failure preserves live native state and resource counters;
successful publication resets only that instrument's scheduled epoch-work count.
It never restores consumer stamps. The host must publish fresh exact-scope
profile/metadata/recovery/permission evidence, then ingest a fresh signal before
OMS admission. A cached-signal read while waiting does not revoke newly published
evidence. One instrument's restored authority cannot reopen another instrument.

## Explicit book-only recovery

When a source can recover its book but cannot recover intervening trades, use
`prepare_scope_snapshot_reset` with an `IsolationSnapshotResetBoundary`. Supply
the actual source-validated `BookSnapshot`, its coordinated normalized-WAL anchor,
and an explicit acknowledgement of discarded native trade history. The snapshot
book counter, trade-history counter and WAL ordinal are distinct sequence domains.
The snapshot alone does not prove metadata freshness or source authenticity.

This path deliberately clears all accumulators, auxiliary observations, pending
bars, cached signals and model observations, retaining exact model parameters and
frozen scope policy. It seeds the actual book without inventing book/trade events;
empty books retain their provider sequence. Bounded contiguous post-snapshot WAL
replay creates only fresh analytics. Both observed book and trade watermarks must
be covered. Malformed images, invalid tails and stale plans preserve the old paused
domain. Preparation invokes no live clock, transport or permission callback.

`commit_scope_snapshot_reset` applies the same atomic publication fences as full
checkpoint recovery. Its report distinguishes the snapshot boundary, acknowledged
trade reset, discarded accumulator trade count and replayed tail. Consumer stamps
remain revoked; peers retain their state and admission. This explicit host-driven
primitive supports R11 but does not drive adapter services or publish readiness.

## Memory accounting and verification

Each leaf logically reserves 256 MiB for retained native state, without allocating
that memory eagerly. Native books/profiles have at most 4096 entries each; live
tracker windows are capped at 256; recent history and pattern collections retain
their fixed core bounds. Reconstruction allows at most one symbol and 1,048,576
aggregate native rows, and accepts at most half the native byte reservation in
conservatively accounted reconstructed storage. Remaining headroom covers future
fixed pattern/history growth and creation of bounded native owners. The explicit
native settings/closed owner list require a resource review when models change.

Queue bytes cover compact retained records. Native accounting excludes allocator
bookkeeping, runtime control metadata, caller-owned input/snapshots/checkpoint
frames/plans and checkpoint staging scratch. Source/partition counts bound control
metadata separately. These are conservative logical reservations, not an RSS cap
or an allocator sandbox. Standard-container allocation failure can still abort the
process where no fallible allocation API exists. Host control-plane concurrency,
transport buffers, persistence and exported snapshots need their own budgets.

Public journeys exercise same-partition floods, identical symbols in independent
sources, per-parent work quotas, book/profile/epoch/tickbar limits, clock failure,
late-input fencing, full native replay and fresh signal admission. A real simulator
OMS journey proves a closed scope rejects without journal/order/output effects
while a peer order dispatches. Private hostile-frame and generation-exhaustion
tests guard shape expansion, registration rollback and permanent closure. Native,
minimal-feature, optimized, Miri and sanitizer checks complement API/docs gates.
The opt-in [Binance recovery driver](binance-runtime-recovery.md) now drives actual
REST/stream recovery and scoped publication with explicit analytics resets.
The [Nasdaq recovery driver](nasdaq-runtime-recovery.md) preserves queued native
history through continuous replay and explicitly resets only at real snapshot
boundaries, combining actual metadata age with independent host permissions.
Remaining CME-driven scoped recovery stays R11; checkpoint-aware shutdown is
R12, and complete performance/fault-matrix evidence remains E07/E08.
