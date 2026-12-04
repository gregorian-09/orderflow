# `of_runtime`

[![Crates.io](https://img.shields.io/crates/v/of_runtime.svg)](https://crates.io/crates/of_runtime)
[![Docs.rs](https://docs.rs/of_runtime/badge.svg)](https://docs.rs/of_runtime)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

[`Engine::shutdown_owned`](src/lifecycle/shutdown/mod.rs#L176) consumes the engine into a task with bounded caller
waits, cooperative cancellation and explicit drain/durability/resource reports.
[`Engine::shutdown_owned_with_checkpoint`](src/lifecycle/shutdown/mod.rs#L195) adds complete native capture after one actual
owned-WAL shutdown barrier. The native prefix must already be source-attested
and the checkpoint store must sync files. Blocked callbacks/OS I/O remain owned
by the worker and are reported as unfinished; timeout does not pretend to kill
them. Existing [`Engine::stop`](src/engine/engine_core.rs#L485) and
[`Engine::shutdown_gracefully`](src/engine/engine_core.rs#L527) keep their behavior. See
[`Engine::shutdown_owned`](src/lifecycle/shutdown/mod.rs#L176) and
[`Engine::shutdown_owned_with_checkpoint`](src/lifecycle/shutdown/mod.rs#L195).

The opt-in `nasdaq-recovery` feature exposes
[`NasdaqRecoveryDriver`](src/isolation/nasdaq_recovery/mod.rs#L55), which
exclusively owns a connected Nasdaq adapter and its metadata state. Continuous
retransmission preserves native analytics and queued verified input. Cold start,
explicit restart and snapshot-covered history gaps deliberately reset analytics
at the actual source baseline, then replay available later trades. Fixed source
bindings close consumers before source/metadata changes; native coverage, actual
metadata identity/freshness and independent host permissions gate reopening.
Native resource faults do not reset during continuous recovery, parent fences
remain explicit, and cached signals need a fresh subsequent trade. Existing
runtime/adapter defaults are unchanged. Its implementation lives in the
[`nasdaq_recovery` module](src/isolation/nasdaq_recovery/mod.rs), which owns the
recovery lifecycle, clock handling, metadata rebuild and explicit history-loss
policy.

`of_runtime` is the orchestration layer for live, replay, and external-ingest workflows.
It wires adapter events into book state and analytics, applies quality-aware signal logic, and exposes snapshots plus health/metrics payloads.

## Runtime Responsibilities

1. Connect and supervise a [`MarketDataAdapter`](../of_adapters/src/contracts/adapter_contract.rs#L49).
2. Process normalized [`RawEvent`](../of_adapters/src/contracts/adapter_contract.rs#L12) streams.
3. Materialize book snapshots from normalized book updates.
4. Update analytics using `of_core`.
5. Evaluate signal modules from `of_signals`.
6. Gate risk-sensitive output using [`DataQualityFlags`](../of_core/src/analytics/quality.rs#L43).
7. Optionally persist event streams via `of_persist`.

## Scoped runtime resource isolation

[`IsolatedRuntime`](src/isolation/mod.rs#L99) consumes explicitly source/partition-bound normalized input
below a shared adapter. Register sources, partitions and instruments, then call
`start` to freeze topology. Parent `IsolationBudget` values reserve each child's
complete compact queue, native-state allowance and per-drain work quota. A hot
instrument cannot borrow an idle peer's reservation. Each instrument owns its
own native analytics and one of the six sealed native signal models.
Strict per-kind sequence checks remain the default. Explicit `SourceValidated`
policy supports multi-row packet sequences and sparse counters when the pinned
adapter/service owner already validates actual wire/session continuity.
For explicitly acknowledged book-only recovery, `prepare_scope_snapshot_reset`
stages the actual book image with fresh analytics/model observations and bounded
post-snapshot replay. `commit_scope_snapshot_reset` retains atomic scope/input
fences and revokes consumer stamps. It reports discarded history and requires
fresh evidence and a fresh signal. Source-specific orchestration is separate
from this staging primitive.

With `binance-recovery`, [`BinanceRecoveryDriver`](src/isolation/binance_recovery/mod.rs#L43) owns an already connected and
subscribed snapshot adapter and drives actual REST/stream recovery into fixed
scopes. `new_resetting_analytics` explicitly acknowledges unrecovered trade history;
fresh validated book images reset analytics before independently checked metadata
and permission publish scoped readiness. Peers continue live processing. A fresh
trade must then evaluate a new signal. Its implementation documents bounds,
lifecycle and history-loss policy in
[`binance_recovery`](src/isolation/binance_recovery/mod.rs).

With `cme-recovery`, [`CmeMdpRecoveryDriver`](src/isolation/cme_recovery/mod.rs#L34) owns a configured channel-310
bridge and binds every subscribed CME instrument to fixed isolated scopes. A
trusted complete-event baseline resets the native book with explicit analytics
loss; source gaps close the channel's consumers, and a newer baseline plus
matching definition metadata is required before readiness can reopen. Hosts
retain multicast, snapshot acquisition, credentials and WAL ownership. See the
[`cme_recovery` implementation](src/isolation/cme_recovery/mod.rs).

```rust
use of_adapters::RawEvent;
use of_core::{DataQualityFlags, Side, SymbolId, TradePrint};
use of_runtime::{IsolatedRuntime, IsolationScopeLimits, ManualRuntimeClock};
use of_runtime::readiness::{ReadinessAuthority, ReadinessScopeDefinition};
use of_signals::DeltaMomentumSignal;

let limits = IsolationScopeLimits::new(64, 512, 512, 64, 100_000)?;
let budget = limits.reservation();
let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(0))?;
let source = runtime.add_source("feed", budget)?;
let partition = runtime.add_partition(&source, "p", budget)?;
let mut authority = ReadinessAuthority::new(1, || 0)?;
let gate = authority.add_scope(
    ReadinessScopeDefinition::new("feed", "p", "TEST", "ABC", "profile-v1")?)?;
// Stand-in for the host-validated SHA-256 identity of actual pinned owners.
let scope = runtime.add_scope(&partition, gate, DeltaMomentumSignal::new(100), limits, [1; 32])?;
runtime.start()?;
runtime.enqueue_partition(&partition, &RawEvent::Trade(TradePrint {
    symbol: SymbolId { venue: "TEST".into(), symbol: "ABC".into() },
    price: 100, size: 2, aggressor_side: Side::Ask,
    sequence: 1, ts_exchange_ns: 1, ts_recv_ns: 2,
}), DataQualityFlags::NONE)?;
assert_eq!(runtime.drain(1)?.applied, 1);
assert_eq!(runtime.analytics_snapshot(&scope)?.unwrap().buy_volume, 2);
// Processing data never substitutes for fresh metadata/recovery/permission evidence.
assert!(runtime.signal_snapshot(&scope).is_err());
# Ok::<(), Box<dyn std::error::Error>>(())
```

Overflow, invalid quality, exhausted epoch work and native failures close only
their identified instrument. Parent closure explicitly closes its descendants;
parent reopening cannot reopen them. Complete checkpoint recovery must cover
all offered native sequence watermarks, including discarded records. Input
observed during staging makes a plan stale. Recovery publication revokes cached
stamps; fresh exact-scope evidence and a fresh signal are required for orders.

Queues retain fixed-size scalar records rather than event strings. Book/profile
growth and tracker windows have explicit leaf bounds; tickbar gap advancement is
limited to 64 windows per live event. The 256 MiB logical native reservation per
instrument is conservative accounting, rather than eagerly allocated memory or
an RSS limit. Caller-owned input, snapshots, checkpoint frames/plans, allocator
overhead and transport callbacks require separate host budgets.
`with_numeric_limits` selects explicit instrument scales without rescaling input.
Derived deployment identities bind the complete leaf policy, and recovery checks
each auxiliary owner's effective parameters before replay starts.

See [`IsolatedRuntime`](src/isolation/mod.rs#L99) and its configuration types
for numeric input limits, hierarchy sizing, work fairness and recovery controls.
Legacy [`Engine`](src/engine/engine_core.rs#L47), adapter polling, public event layouts and C bindings retain their
existing defaults and signatures.

## Complete native runtime checkpoints

Enable [`Engine::configure_runtime_checkpoints`](src/persistence/domain_checkpoint/engine.rs#L48) while stopped, before the first
event, with a host-validated deployment identity and `RuntimeCheckpointLimits`.
The six sealed `NativeCheckpointSignal` models support independent construction;
custom and composite models have no complete-runtime restore API.

After an explicit successful `mark_market_data_ready` attests a complete native
prefix, [`capture_runtime_state`](src/persistence/domain_checkpoint/engine.rs#L92) captures books, accumulators, all 25 auxiliary
owners, signal state/cached outputs, sequence tracking and pending tickbars.
The frame binds exact configuration, deployment identity and a trusted WAL
anchor. `save_runtime_state_checkpoint` instead derives that anchor from one
durability barrier on an engine-owned normalized WAL.

Prepare with [`prepare_runtime_restore`](src/persistence/domain_checkpoint/engine.rs#L203), or use
`prepare_stored_runtime_restore_from_wal_segments` with bounded checkpoint loading
and immutable durable WAL snapshots. Preparation validates schema, integrity,
identity/configuration, native state, budgets and contiguous replay in detached
owners without live adapter callbacks or I/O writes. Empty storage segment seals
advance WAL sequence without becoming market events. Other control/raw records
require a separately validated source snapshot rather than being skipped.

[`commit_runtime_restore`](src/persistence/domain_checkpoint/engine.rs#L517) requires the same unchanged engine revision, an active
recovery state and healthy transport. It replaces native state only after all
fallible checks and revokes every saved consumer admission stamp. Fresh scoped
profile/metadata/recovery evidence and a fresh signal are required to resume
admission. Transport, permissions, clocks and persistence handles are never
restored. Failed native ingestion closes checkpoint eligibility until restoration;
existing ungated defaults and public layouts retain their contracts.

[`capture_runtime_state`](src/persistence/domain_checkpoint/engine.rs#L92),
[`prepare_runtime_restore`](src/persistence/domain_checkpoint/engine.rs#L203),
and [`commit_runtime_restore`](src/persistence/domain_checkpoint/engine.rs#L517)
define checkpoint framing, trust boundaries, quotas, replay semantics and
recovery behavior.

## Source latency and recovery telemetry

[`Engine::source_metrics`](src/observability/source_metrics/engine.rs#L26)() and [`AdapterSupervisor::source_metrics`](src/supervision/supervisor.rs#L650)() expose
fixed-memory histograms for adapter polling, synchronous batch waiting,
receive-to-ingest age, processing, explicit market-data recovery, transport
recovery and async delivery. Each registered adapter has a numeric slot;
market symbols, sequences, endpoints and host-assigned IDs never create metric
labels. Registration is a host control-plane operation, so memory and label
cardinality grow with configured sources, not incoming market events.

```rust
use of_adapters::MockAdapter;
use of_core::DataQualityFlags;
use of_runtime::{Engine, EngineConfig, RuntimeLatencyStage};
use of_signals::DeltaMomentumSignal;

let mut engine = Engine::new(
    EngineConfig::default(), MockAdapter::default(), DeltaMomentumSignal::default());
engine.start()?;
engine.poll_once(DataQualityFlags::NONE)?;
let source = engine.source_metrics();
assert_eq!(source.source_slot, 0);
assert_eq!(source.histogram(RuntimeLatencyStage::AdapterPoll).count, 1);
let prometheus = engine.source_metrics_prometheus();
assert!(prometheus.contains("source_slot=\"0\""));
# Ok::<(), of_runtime::RuntimeError>(())
```

Receive-age measurement defaults to disabled. Enable it through
`with_receive_latency_metrics(true)` only when event receive timestamps and the
injected [`RuntimeClock`](src/engine/clock.rs#L17) share a time origin and nanosecond scale. Disabled or
missing timestamps increment an unavailable counter. Future/reversed timestamps
increment an invalid-observation counter rather than adding zero-latency samples.
Queue and processing measurements use the runtime clock directly.

Repeated recovery starts preserve the first start time. Engine market-data
recovery completes only at `mark_market_data_ready`; stop, fail-closed admission
and clock replacement cancel the span without inventing successful recovery.
Supervisor transport recovery measures failure/degradation until healthy
connectivity, which reports `TransportReady` and never implies a valid book.
Readiness follows the owning state machine, with an active span and its age
reported separately. Provider queue depth, optional capacity, drops, gaps and
staleness remain source-specific samples. Provider counters are exported as
gauges because providers can reset them on reconnect.

With `async-supervisor`, `handle().source_metrics().await` remains available
under output backpressure. Async measurements include waiting in staging and
the bounded channel until consumer receipt. Source `outstanding` includes the
unsent suffix; channel capacity is shared and does not bound that suffix or the
legacy adapter's batch allocation. Private envelopes account for both unsent
and unread events when dropped. Shutdown reports include final source metrics
after both queues are destroyed, with terminal readiness and unfinished recovery
spans cancelled. The legacy final supervisor snapshot retains its last transport
observation. Existing `events_emitted` and
`events_abandoned` retain their channel-send and unsent-suffix meanings.
Atomic async snapshots are sampled concurrently: histogram buckets/count are
internally consistent, while sum/max and queue gauges may reflect nearby
instants. Scrape requests allocate; histogram/counter recording does not build
maps, labels or strings. The actor reuses a batch-sized envelope vector.

Use `source_metrics_prometheus` for the new source series. Existing
[`RuntimeMetricsSnapshot`](src/observability/metrics.rs#L54), [`RuntimeMetricsExporter`](src/observability/metrics.rs#L70), `metrics_prometheus()`,
health/metrics JSON fields, public event layouts, Cargo defaults and C/binding
APIs retain their contracts. These are measurements of runtime-owned stages;
provider-internal decoder sub-stages need separate venue instrumentation.

## What's New in the 0.6.0 Candidate

The `0.6.0` candidate adds scoped consumer readiness, complete native runtime
checkpoints, owned shutdown tasks, and provider recovery coordination. These
features let hosts close signal admission during recovery, restore runtime state
from validated storage evidence, and report unfinished shutdown work without
changing the existing engine lifecycle contract. Execution and OMS state remain
separate in `of_execution`.

Runtime capabilities and integration:

- existing lifecycle, subscription, polling, ingest, snapshot, health, and
  metrics APIs remain stable;
- adapter inventory and active-status diagnostics are now exposed as additive
  JSON helpers for dashboards and bindings;
- active status now includes typed transport/session state, redacted endpoint,
  subscriptions, queue utilization, loss counters, freshness, and raw-capture
  utilization while preserving every existing JSON field;
- strategies can pair `of_runtime` snapshots with `of_execution` order routing
  in the host application;
- the recommended live architecture is now two explicit planes: market-data
  runtime for analytics and execution engine for orders;
- the [signal guide](../../docs_v1/guides/evaluate-a-signal.md) shows how to gate execution intent using signal snapshots,
  [`DataQualityFlags`](../of_core/src/analytics/quality.rs#L43), risk limits, and route capabilities;
- dashboard and metrics workflows continue to observe market-data health while
  execution health is exposed through the execution APIs.
- runtime-coordinated checkpoints can flush an engine-owned normalized WAL,
  anchor the checkpoint to its actual durable sequence, and save through the
  existing atomic `of_persist` checkpoint store.
- multi-venue hosts can use the additive synchronous [`AdapterSupervisor`](src/supervision/supervisor.rs#L383) to
  connect and poll several adapters while applying one explicit minimum-health
  gate to downstream consumers.
- Rust hosts can opt into the `async-supervisor` feature for a Tokio-backed,
  bounded command/event control plane around [`AdapterSupervisor`](src/supervision/supervisor.rs#L383); Tokio remains
  absent from the default dependency graph and existing sync users are unchanged.
- hosts can read typed fixed-bucket poll and event-processing latency metrics
  through `runtime_metrics()`, or export the same snapshot through a custom
  [`RuntimeMetricsExporter`](src/observability/metrics.rs#L70) or the built-in Prometheus text exporter. Metric
  recording is bounded and label-free on the event path.

- Rust replay and recovery harnesses can install a [`RuntimeFaultPlan`](src/validation/validation.rs#L84) for
   deterministic adapter, ordering, quality, queue, and persistence failures;
   the plan is empty by default and never changes live behavior unless a host
   explicitly installs it.

Version policy:

- `of_runtime` is part of the coordinated `0.6.0` candidate;
- `of_execution` retains its independent `0.2.1` candidate version;
- keeping those versions separate preserves the non-breaking runtime API while
  allowing execution traits to mature independently.
See the [release notes](../../RELEASE_NOTES.md) for the package matrix and
candidate status.

## Main Types

- [`EngineConfig`](src/engine/engine_types.rs#L24) - runtime, adapter, audit, and retention config.
- [`ConfigReloadPlan`](src/config/config_reload.rs#L128) / [`ConfigReloadReport`](src/config/config_reload.rs#L162) - staged live audit/JSONL policy changes.
- [`Engine<A, S>`](src/engine/engine_core.rs#L47) - generic runtime over adapter and signal module.
- [`DefaultEngine`](src/engine/engine_core.rs#L80) - boxed adapter + default delta signal.
- [`RuntimeError`](src/engine/engine_types.rs#L74) - lifecycle/config/adapter/io errors.
- [`RuntimeReadiness`](src/engine/engine_types.rs#L119) - explicit market-data synchronization and recovery state.
- [`RuntimeCheckpointReport`](src/persistence/checkpoint.rs#L19) - result of a runtime durability barrier and checkpoint save.
- [`AdapterSupervisor`](src/supervision/supervisor.rs#L383) - synchronous owner for multiple boxed market-data adapters.
- [`AdapterSupervisorConfig`](src/supervision/supervisor.rs#L116) - minimum healthy-adapter policy.
- [`AdapterSupervisorSnapshot`](src/supervision/supervisor.rs#L308) - aggregate and per-adapter health view.
- [`AdapterRestartStatus`](src/supervision/supervisor.rs#L291) - per-adapter reconnect budget state in a snapshot.
- [`AdapterSupervisorError`](src/supervision/supervisor.rs#L34) - adapter-registration validation error.
- [`AdapterRestartPolicy`](src/supervision/supervisor.rs#L160) - bounded, non-blocking reconnect budget and backoff.
- [`AsyncAdapterSupervisor`](src/supervision/async_supervisor.rs#L239) - optional Tokio actor around the synchronous supervisor.
- [`AsyncAdapterSupervisorConfig`](src/supervision/async_supervisor.rs#L23) - bounded async poll, command, and event-channel settings.
- [`AsyncAdapterSupervisorHandle`](src/supervision/async_supervisor.rs#L162) - cloneable asynchronous control-plane handle.
- [`AsyncSupervisorShutdownReport`](src/supervision/async_supervisor.rs#L146) - actor poll, delivery, abandonment, and final-health report.
- [`AsyncSupervisorError`](src/supervision/async_supervisor.rs#L84) - asynchronous runtime, channel, adapter, and task failure.
- [`AsyncEventPollError`](src/supervision/async_supervisor.rs#L125) - nonblocking event-receive result.
- [`AdapterHandle`](src/supervision/supervisor.rs#L22) - stable adapter slot identifier for routed events.
- [`SupervisedAdapterEvent`](src/supervision/supervisor.rs#L258) - normalized event tagged with its adapter handle.
- [`SupervisedAdapterState`](src/supervision/supervisor.rs#L57) - per-adapter lifecycle and health state.
- [`AdapterAggregateHealth`](src/supervision/supervisor.rs#L84) - aggregate available/degraded/unavailable state.
- [`SupervisedAdapterStatus`](src/supervision/supervisor.rs#L267) - per-adapter counters and typed status.
- [`IngressPolicy`](src/engine/engine_types.rs#L162) - explicit overload action for bounded adapter polling.
- [`RuntimeClock`](src/engine/clock.rs#L17) - injectable nanosecond time source for supervision decisions.
- [`SystemRuntimeClock`](src/engine/clock.rs#L24) - monotonic high-water-mark system clock used by default.
- [`ManualRuntimeClock`](src/engine/clock.rs#L60) - atomic virtual clock for deterministic tests and replay.
- [`ExternalFeedPolicy`](src/engine/engine_types.rs#L182) - stale and sequence policy for non-adapter ingest mode.
- [`RuntimeAdapterStatus`](src/engine/engine_types.rs#L192) - active adapter descriptor, compatibility health,
  and typed operational snapshot.
- [`RuntimeMetricsSnapshot`](src/observability/metrics.rs#L54) - typed counters and fixed-bucket latency snapshots.
- [`RuntimeLatencyHistogramSnapshot`](src/observability/metrics.rs#L29) - cumulative latency observations with
  count, sum, maximum, and fixed nanosecond buckets.
- [`RuntimeMetricsExporter`](src/observability/metrics.rs#L70) - extension point for monitoring backends.
- [`PrometheusTextExporter`](src/observability/metrics.rs#L77) - label-free Prometheus text exposition exporter.
- [`RUNTIME_LATENCY_BUCKETS_NS`](src/observability/metrics.rs#L14) - finite nanosecond bounds shared by the
  latency snapshots and exporters.
- [`RuntimeFault`](src/validation/validation.rs#L22) - one deterministic poll-boundary failure or delivery
  distortion used by replay and recovery validation.
- [`RuntimeFaultPlan`](src/validation/validation.rs#L84) - validated one-based schedule of runtime faults.
- [`RuntimeFaultPlanError`](src/validation/validation.rs#L56) - rejected fault schedules.
- [`RuntimeFaultReport`](src/validation/validation.rs#L144) - cumulative evidence of injected fault actions.
- [`RuntimeStateHash`](src/validation/validation.rs#L165) - versioned SHA-256 digest of canonical replay state.
- [`RUNTIME_STATE_HASH_SCHEMA_VERSION`](src/validation/validation.rs#L17) - encoding version for state hashes.
- Snapshot accessors:
  - [`Engine::book_snapshot`](src/engine/engine_core.rs#L831)
  - [`Engine::analytics_snapshot`](src/engine/engine_core.rs#L768)
  - [`Engine::derived_analytics_snapshot`](src/engine/engine_core.rs#L776)
  - [`Engine::session_candle_snapshot`](src/engine/engine_core.rs#L787)
  - [`Engine::interval_candle_snapshot`](src/engine/engine_core.rs#L795)
  - [`Engine::signal_snapshot`](src/engine/engine_core.rs#L1192)

## Public API Inventory

Public types:

- [`EngineConfig`](src/engine/engine_types.rs#L24)
- [`RuntimeError`](src/engine/engine_types.rs#L74)
- [`RuntimeReadiness`](src/engine/engine_types.rs#L119)
- [`IngressPolicy`](src/engine/engine_types.rs#L162)
- [`RuntimeClock`](src/engine/clock.rs#L17)
- [`SystemRuntimeClock`](src/engine/clock.rs#L24)
- [`ManualRuntimeClock`](src/engine/clock.rs#L60)
- [`ExternalFeedPolicy`](src/engine/engine_types.rs#L182)
- [`RuntimeAdapterStatus`](src/engine/engine_types.rs#L192)
- [`Engine<A, S>`](src/engine/engine_core.rs#L47)
- [`DefaultEngine`](src/engine/engine_core.rs#L80)
- [`ConfigCompatibilityMode`](src/config/config.rs#L25)
- [`ConfigLoadReport`](src/config/config.rs#L34)

Public top-level functions:

- [`build_default_engine`](src/engine/engine_core.rs#L2560)
- [`load_engine_config_from_path`](src/config/config.rs#L53)
- [`load_engine_config_report_from_path`](src/config/config.rs#L58)
- [`validate_startup_config`](src/config/config.rs#L72)
- [`adapter_inventory_json`](src/engine/engine_core.rs#L83)
- [`signal_descriptor_inventory_json`](src/engine/engine_core.rs#L88)

Feature-gated `async-supervisor` types:

- [`AsyncAdapterSupervisor`](src/supervision/async_supervisor.rs#L239)
- [`AsyncAdapterSupervisorConfig`](src/supervision/async_supervisor.rs#L23)
- [`AsyncAdapterSupervisorHandle`](src/supervision/async_supervisor.rs#L162)
- [`AsyncSupervisorError`](src/supervision/async_supervisor.rs#L84)
- [`AsyncEventPollError`](src/supervision/async_supervisor.rs#L125)
- [`AsyncSupervisorShutdownReport`](src/supervision/async_supervisor.rs#L146)

Public [`ConfigLoadReport`](src/config/config.rs#L34) method:

- [`ConfigLoadReport::used_legacy_fallback`](src/config/config.rs#L47)

Public [`Engine<A, S>`](src/engine/engine_core.rs#L47) methods:

- [`Engine::new`](src/engine/engine_core.rs#L95)
- [`Engine::with_persistence`](src/engine/engine_core.rs#L176)
- [`Engine::with_market_data_wal_producer`](src/engine/engine_core.rs#L188)
- [`Engine::set_market_data_wal_producer`](src/engine/engine_core.rs#L198)
- [`Engine::configure_market_data_wal`](src/engine/engine_core.rs#L226)
- [`Engine::flush_market_data_persistence`](src/engine/engine_core.rs#L258)
- [`Engine::shutdown_market_data_persistence`](src/engine/engine_core.rs#L280)
- [`Engine::market_data_writer_metrics`](src/engine/engine_core.rs#L378)
- [`Engine::market_data_persistence_health`](src/engine/engine_core.rs#L385)
- [`Engine::market_data_persistence_policy`](src/engine/engine_core.rs#L393)
- [`Engine::market_data_persistence_blocks_trading`](src/engine/engine_core.rs#L401)
- [`Engine::market_data_persistence_health_json`](src/engine/engine_core.rs#L408)
- [`Engine::save_market_data_checkpoint`](src/engine/engine_core.rs#L322)
- [`Engine::last_checkpoint`](src/engine/engine_core.rs#L348)
- [`Engine::replay_normalized_wal_record`](src/engine/engine_core.rs#L1593)
- [`Engine::start`](src/engine/engine_core.rs#L457)
- [`Engine::stop`](src/engine/engine_core.rs#L485)
- [`Engine::readiness`](src/engine/engine_core.rs#L534)
- [`Engine::begin_recovery`](src/engine/engine_core.rs#L543)
- [`Engine::mark_market_data_ready`](src/engine/engine_core.rs#L563)
- [`Engine::fail_closed`](src/engine/engine_core.rs#L603)
- [`Engine::subscribe`](src/engine/engine_core.rs#L614)
- [`Engine::unsubscribe`](src/engine/engine_core.rs#L624)
- [`Engine::reset_symbol_session`](src/engine/engine_core.rs#L631)
- [`Engine::configure_external_feed`](src/engine/engine_core.rs#L658)
- [`Engine::set_external_reconnecting`](src/engine/engine_core.rs#L680)
- [`Engine::external_health_tick`](src/engine/engine_core.rs#L696)
- [`Engine::ingest_trade`](src/engine/engine_core.rs#L707)
- [`Engine::ingest_book`](src/engine/engine_core.rs#L716)
- [`Engine::poll_once`](src/engine/engine_poll.rs#L95)
- [`Engine::with_poll_buffer_retention`](src/engine/engine_poll.rs#L54)
- [`Engine::set_poll_buffer_retention`](src/engine/engine_poll.rs#L63)
- [`Engine::poll_buffer_retention`](src/engine/engine_poll.rs#L71)
- [`Engine::poll_buffer_capacity`](src/engine/engine_poll.rs#L79)
- [`Engine::analytics_snapshot`](src/engine/engine_core.rs#L768)
- [`Engine::derived_analytics_snapshot`](src/engine/engine_core.rs#L776)
- [`Engine::session_candle_snapshot`](src/engine/engine_core.rs#L787)
- [`Engine::interval_candle_snapshot`](src/engine/engine_core.rs#L795)
- [`Engine::book_snapshot`](src/engine/engine_core.rs#L831)
- [`Engine::signal_snapshot`](src/engine/engine_core.rs#L1192)
- [`Engine::signal_explanation_json`](src/engine/engine_core.rs#L1204)
- [`Engine::signal_metrics_json`](src/engine/engine_core.rs#L1284)
- [`Engine::adapter_descriptor`](src/engine/engine_core.rs#L1212)
- [`Engine::adapter_status`](src/engine/engine_core.rs#L1217)
- [`Engine::adapter_inventory_json`](src/engine/engine_core.rs#L1269)
- [`Engine::active_adapter_status_json`](src/engine/engine_core.rs#L1274)
- [`Engine::signal_descriptor_inventory_json`](src/engine/engine_core.rs#L1279)
- [`Engine::metrics_json`](src/engine/engine_core.rs#L1334)
- [`Engine::runtime_metrics`](src/engine/engine_core.rs#L1419)
- [`Engine::export_metrics`](src/engine/engine_core.rs#L1427)
- [`Engine::metrics_prometheus`](src/engine/engine_core.rs#L1432)
- [`Engine::health_seq`](src/engine/engine_core.rs#L1508)
- [`Engine::health_json`](src/engine/engine_core.rs#L1513)
- [`Engine::last_events`](src/engine/engine_core.rs#L1584)
- [`Engine::current_quality_flags_bits`](src/engine/engine_core.rs#L1634)
- [`Engine::with_max_events_per_poll`](src/engine/engine_core.rs#L424)
- [`Engine::with_ingress_policy`](src/engine/engine_core.rs#L435)
- [`Engine::ingress_policy`](src/engine/engine_core.rs#L441)
- [`Engine::with_clock`](src/engine/engine_core.rs#L142)
- [`Engine::with_circuit_breaker`](src/engine/engine_core.rs#L451)

Public validation methods:

- [`Engine::with_fault_plan`](src/engine/engine_core.rs#L153)
- [`Engine::set_fault_plan`](src/engine/engine_core.rs#L159)
- [`Engine::fault_plan`](src/engine/engine_core.rs#L164)
- [`Engine::fault_injection_report`](src/engine/engine_core.rs#L169)
- [`Engine::state_hash`](src/engine/engine_core.rs#L1443)
- [`Engine::state_hash_hex`](src/engine/engine_core.rs#L1503)

Public supervisor methods:

- [`AdapterSupervisor::new`](src/supervision/supervisor.rs#L404)
- [`AdapterSupervisor::with_config`](src/supervision/supervisor.rs#L409)
- [`AdapterSupervisor::add_adapter`](src/supervision/supervisor.rs#L432)
- [`AdapterSupervisor::connect_all`](src/supervision/supervisor.rs#L518)
- [`AdapterSupervisor::poll_all`](src/supervision/supervisor.rs#L540)
- [`AdapterSupervisor::snapshot`](src/supervision/supervisor.rs#L631)
- [`AdapterSupervisor::adapter_count`](src/supervision/supervisor.rs#L472)
- [`AdapterSupervisor::adapter_id`](src/supervision/supervisor.rs#L477)
- [`AdapterSupervisor::with_restart_policy`](src/supervision/supervisor.rs#L482)
- [`AdapterSupervisor::set_restart_policy`](src/supervision/supervisor.rs#L488)
- [`AdapterSupervisor::restart_policy`](src/supervision/supervisor.rs#L499)
- [`AdapterSupervisor::with_clock`](src/supervision/supervisor.rs#L505)

Optional `async-supervisor` methods:

- [`AsyncAdapterSupervisor::start`](src/supervision/async_supervisor.rs#L254)
- [`AsyncAdapterSupervisor::handle`](src/supervision/async_supervisor.rs#L279)
- [`AsyncAdapterSupervisor::recv_event`](src/supervision/async_supervisor.rs#L284)
- [`AsyncAdapterSupervisor::try_recv_event`](src/supervision/async_supervisor.rs#L289)
- [`AsyncAdapterSupervisor::shutdown`](src/supervision/async_supervisor.rs#L303)
- [`AsyncAdapterSupervisorHandle::add_adapter`](src/supervision/async_supervisor.rs#L168)
- [`AsyncAdapterSupervisorHandle::connect_all`](src/supervision/async_supervisor.rs#L189)
- [`AsyncAdapterSupervisorHandle::snapshot`](src/supervision/async_supervisor.rs#L220)

### What the public runtime items mean

[`Engine<A, S>`](src/engine/engine_core.rs#L47) owns the deterministic orchestration loop for one adapter and
signal module. [`EngineConfig`](src/engine/engine_types.rs#L24) configures lifecycle, limits, persistence,
external-feed policy, and supervision; [`DefaultEngine`](src/engine/engine_core.rs#L80) is the convenient boxed
configuration for common hosts. [`RuntimeError`](src/engine/engine_types.rs#L74) reports failures at those
boundaries, while [`ExternalFeedPolicy`](src/engine/engine_types.rs#L182) applies stale and sequence rules when a
host injects events instead of using an adapter.

[`RuntimeReadiness`](src/engine/engine_types.rs#L119) is the explicit consumer safety boundary. `start()` places
the engine in `Synchronizing`; a connected adapter is not automatically a
ready market-data source. After an adapter or external bridge has established
an authoritative snapshot and replayed all required increments, the host calls
`mark_market_data_ready()`. `begin_recovery()` moves the engine to
`Recovering` before a gap or reconnect repair, and the same readiness method
publishes the completion barrier. Quality flags demote an active ready state to
`Degraded`, while `fail_closed()` disables processing until a fresh `start()`.
Consumers should gate signals and execution on `readiness().is_market_data_ready()`.

Lifecycle methods (`start`, `stop`, subscription, and reset) define ownership
and session boundaries. Ingest and `poll_once` advance state. Snapshot methods
return read-only market, analytics, candle, signal, and book views. Health,
adapter inventory, signal inventory, and metrics methods are diagnostics and
may allocate or serialize; they are not intended for the event hot path.

The WAL producer/configuration methods separate event admission from flush and
shutdown barriers. Persistence health and policy methods tell a host whether
degradation should be observed, block trading, or fail the runtime.
`with_max_events_per_poll` bounds work per tick; `with_ingress_policy` controls
what happens when that bound is exceeded; circuit-breaker configuration limits
reconnect storms and exposes degraded state rather than hiding failure.

[`RuntimeClock`](src/engine/clock.rs#L17) isolates supervision time from the operating system. The default
[`SystemRuntimeClock`](src/engine/clock.rs#L24) retains the greatest Unix-epoch nanosecond value it has
observed, so wall-clock corrections cannot make a feed appear younger or a
circuit-breaker deadline move backward. [`ManualRuntimeClock`](src/engine/clock.rs#L60) shares an atomic
counter across clones and is useful for replay and tests that must advance
stale-feed or cooldown deadlines without sleeping. Custom clocks must return
nondecreasing nanoseconds.

[`RuntimeCheckpointReport`](src/persistence/checkpoint.rs#L19) acknowledges a durable checkpoint boundary. Its
manifest is the file-store record, `wal_sequence` is the exact sequence
represented by that record, and `persistence_flushed` tells the host whether
an engine-owned normalized WAL was flushed first. The payload remains caller
owned and versioned because providers and hosts may need different book,
analytics, sequence, or signal-state encodings.

[`AdapterSupervisor`](src/supervision/supervisor.rs#L383) is the additive multi-venue runtime owner. It does not
change the existing [`Engine<A, S>`](src/engine/engine_core.rs#L47) generic shape or the C/Python/Java binding
surface. A host registers adapters before connecting them, receives a stable
[`AdapterHandle`](src/supervision/supervisor.rs#L22) for each registration, and uses the handle on each
[`SupervisedAdapterEvent`](src/supervision/supervisor.rs#L258) to route events into the appropriate engine or symbol
partition. [`AdapterSupervisorSnapshot`](src/supervision/supervisor.rs#L308) distinguishes a fully healthy group
from a partially available group and from a group below its configured
minimum. The supervisor records per-adapter poll failures and discards partial
failed batches so one broken venue cannot silently inject an incomplete batch.
Restart details are exposed separately through `restart_statuses`, aligned with
the snapshot's `adapters` vector, so the original [`SupervisedAdapterStatus`](src/supervision/supervisor.rs#L267)
layout remains source-compatible for existing hosts.

The supervisor deliberately never sleeps. Hosts that want in-process
reconnection can opt into [`AdapterRestartPolicy`](src/supervision/supervisor.rs#L160) with
[`AdapterSupervisor::with_restart_policy`](src/supervision/supervisor.rs#L482). The policy uses a bounded
exponential delay, optional deterministic jitter, and a finite attempt budget;
`poll_all` checks deadlines against the configured [`RuntimeClock`](src/engine/clock.rs#L17) and only
calls `connect` when an attempt is due. The default policy is disabled, so
existing hosts retain observation-only behavior. A successful reconnect clears
the episode budget, while an exhausted budget remains visible in
[`AdapterSupervisorSnapshot::restart_exhausted_adapters`](src/supervision/supervisor.rs#L326) for an outer circuit
breaker or operator action. A failed adapter is recorded while other adapters
continue to be polled, which keeps the failure domain explicit and avoids
turning a local provider failure into a synchronous cascade.

The restart policy is control-plane state, not an event-loop sleep mechanism.
The adapter poll path still reuses its scratch buffer, discards partial failed
batches, and returns immediately when a reconnect deadline has not arrived.
Use [`ManualRuntimeClock`](src/engine/clock.rs#L60) in deterministic tests and replay harnesses; the
default [`SystemRuntimeClock`](src/engine/clock.rs#L24) supplies production deadlines.

The optional asynchronous layer is a control-plane adapter, not a replacement
for the synchronous engine and not a blocking-call adapter. It invokes the
existing synchronous `MarketDataAdapter::poll` contract from its Tokio task,
so a provider SDK that can block must be isolated in a dedicated adapter thread
or process. The event channel is bounded and applies backpressure when full;
this preserves normalized events instead of silently dropping market data.
Language bindings remain synchronous and do not acquire a Tokio dependency.

## EngineConfig Field Reference

[`EngineConfig`](src/engine/engine_types.rs#L24) is the runtime control plane.

- `instance_id`: logical engine name used in audit/metrics output.
- `enable_persistence`: enables JSONL persistence through [`RollingStore`](../of_persist/src/storage/rolling.rs#L21).
- `data_root`: persistence root directory when persistence is enabled.
- `audit_log_path`: audit log file path used by runtime audit output.
- `audit_max_bytes`: max bytes before audit rotation.
- `audit_max_files`: max rotated audit files retained.
- `audit_redact_tokens`: case-insensitive token list scrubbed from audit text.
- `data_retention_max_bytes`: persisted-data byte cap; `0` disables the limit.
- `data_retention_max_age_secs`: persisted-data age cap in seconds; `0` disables the limit.
- `adapter`: provider configuration forwarded to [`of_adapters`](../of_adapters/README.md).
- `signal_threshold`: default threshold used by [`build_default_engine`](src/engine/engine_core.rs#L2560).

## Lifecycle Contract

The runtime has a simple state machine:

1. Build an [`Engine`](src/engine/engine_core.rs#L47) with [`Engine::new`](src/engine/engine_core.rs#L95) or [`build_default_engine`](src/engine/engine_core.rs#L2560).
2. Optionally attach persistence with [`Engine::with_persistence`](src/engine/engine_core.rs#L176).
3. Call [`Engine::start`](src/engine/engine_core.rs#L457) before subscribe, poll, or external-ingest operations.
4. Wait for the provider snapshot and sequence barrier, then call
   [`Engine::mark_market_data_ready`](src/engine/engine_core.rs#L563).
5. Use either adapter polling or external ingest.
6. Read snapshots and health/metrics as needed.
7. Call [`Engine::stop`](src/engine/engine_core.rs#L485) when done.

Operational rules:

- [`Engine::start`](src/engine/engine_core.rs#L457) validates config and connects the adapter.
- [`Engine::start`](src/engine/engine_core.rs#L457) leaves readiness in `Synchronizing`; connection alone does
  not authorize signal or execution consumers.
- [`Engine::subscribe`](src/engine/engine_core.rs#L614) and [`Engine::unsubscribe`](src/engine/engine_core.rs#L624) require a started engine.
- [`Engine::poll_once`](src/engine/engine_poll.rs#L95) is for adapter-driven mode.
- [`Engine::ingest_trade`](src/engine/engine_core.rs#L707) and [`Engine::ingest_book`](src/engine/engine_core.rs#L716) are for externally-fed mode.
- Snapshot getters return `Option<_>` and remain `None` until enough symbol data has been observed.
- [`Engine::reset_symbol_session`](src/engine/engine_core.rs#L631) clears session analytics for one symbol without dropping the subscription itself.

## External Ingest Contract

Use external ingest when a separate bridge, broker API, or custom parser already owns transport.

- [`Engine::configure_external_feed`](src/engine/engine_core.rs#L658) enables stale/sequence supervision rules.
- [`Engine::set_external_reconnecting`](src/engine/engine_core.rs#L680) lets a bridge tell the runtime it is currently degraded/reconnecting.
- [`Engine::external_health_tick`](src/engine/engine_core.rs#L696) advances stale-feed supervision when no data has arrived recently.
- [`Engine::ingest_trade`](src/engine/engine_core.rs#L707) and [`Engine::ingest_book`](src/engine/engine_core.rs#L716) accept caller-supplied [`DataQualityFlags`](../of_core/src/analytics/quality.rs#L43) so upstream bridges can forward their own quality judgments.

The runtime still applies its own sequence and stale checks on top of caller-supplied flags.

## Snapshot Semantics

All snapshot getters are additive and side-effect free.

- [`Engine::analytics_snapshot`](src/engine/engine_core.rs#L768) returns the base analytics payload for one symbol.
- [`Engine::derived_analytics_snapshot`](src/engine/engine_core.rs#L776) returns the additive totals view for one symbol.
- [`Engine::session_candle_snapshot`](src/engine/engine_core.rs#L787) returns one session candle for one symbol.
- [`Engine::interval_candle_snapshot`](src/engine/engine_core.rs#L795) computes one rolling-window candle for one symbol using the provided `window_ns`.
- [`Engine::book_snapshot`](src/engine/engine_core.rs#L831) returns the materialized book when book updates have been seen.
- [`Engine::signal_snapshot`](src/engine/engine_core.rs#L1192) returns the latest evaluated signal state for one symbol.

Return behavior:

- `None` means the runtime has not yet observed enough data to build that snapshot for the requested symbol.
- Returned snapshots are clones of runtime state; callers can keep them without affecting engine internals.

## Health and Metrics Reference

- [`Engine::health_seq`](src/engine/engine_core.rs#L1508) is the cheap monotonic change counter for external polling loops.
- [`Engine::health_json`](src/engine/engine_core.rs#L1513) is the user-facing operational snapshot and includes connectivity, degradation, quality flags, supervision metadata, and tracked symbol counts.
- `health_json()` and `metrics_json()` add the stable `runtime_readiness` field;
  existing fields remain unchanged.
- [`Engine::metrics_json`](src/engine/engine_core.rs#L1334) is the counter-oriented metrics payload and includes processed event counts, quality flag detail, subsystem counts, and a low-cardinality `adapters` array with active adapter descriptor/health metadata.
- [`Engine::runtime_metrics`](src/engine/engine_core.rs#L1419) returns a typed, copyable metrics snapshot with
  poll/error counters and fixed-bucket nanosecond histograms for adapter polls
  and normalized event processing. The snapshot is intended for control-plane
  sampling; it does not expose symbol, order, provider, or sequence labels.
- [`Engine::export_metrics`](src/engine/engine_core.rs#L1427) passes that typed snapshot to any implementation
  of [`RuntimeMetricsExporter`](src/observability/metrics.rs#L70). Exporters own formatting and transport, so a
  host can integrate another monitoring system without changing the runtime or
  adding a backend dependency to the hot path.
- [`Engine::metrics_prometheus`](src/engine/engine_core.rs#L1432) uses [`PrometheusTextExporter`](src/observability/metrics.rs#L77) to produce
  scrape-ready Prometheus text. It emits counters and cumulative histograms
  using only fixed metric names and the required numeric `le` bucket label.
- [`RUNTIME_LATENCY_BUCKETS_NS`](src/observability/metrics.rs#L14) defines the finite histogram bounds. Values
  above the final bound remain represented by the implicit `+Inf` bucket, so
  recording never grows a map or allocates for a new label/value.
- [`adapter_inventory_json`](src/engine/engine_core.rs#L83) returns known adapter descriptors for the current
  build without requiring an engine, including additive capability flags for
  backpressure, raw capture, fixture replay, stale detection, and latency
  metrics when a provider supports them.
- [`Engine::adapter_inventory_json`](src/engine/engine_core.rs#L1269) returns the same descriptor inventory with
  the configured provider marked active.
- [`Engine::active_adapter_status_json`](src/engine/engine_core.rs#L1274) returns the configured adapter
  descriptor, current health, typed operational state, health sequence, and
  circuit-breaker state. Operational fields are `mode`, `connection_state`,
  `endpoint_redacted`, `app_name`, `reconnect_attempt`, subscription inventory,
  queue depth/capacity, drop/gap counters, stale state, raw-capture utilization,
  and optional message/market-data ages.
- [`signal_descriptor_inventory_json`](src/engine/engine_core.rs#L88) and
  [`Engine::signal_descriptor_inventory_json`](src/engine/engine_core.rs#L1279) expose built-in signal metadata
  as read-only JSON for dashboards, config tools, and bindings.
- [`Engine::signal_explanation_json`](src/engine/engine_core.rs#L1204) returns the latest per-symbol signal
  explanation JSON when the configured signal module exposes one.
- [`Engine::signal_metrics_json`](src/engine/engine_core.rs#L1284) summarizes current signal state counts,
  average confidence, quality flags, and explanation coverage.
- [`Engine::adapter_status`](src/engine/engine_core.rs#L1217) returns the typed Rust form for hosts that do not
  need JSON.
- [`Engine::current_quality_flags_bits`](src/engine/engine_core.rs#L1634) exposes the current runtime quality bitset directly for low-allocation callers.
- [`Engine::last_events`](src/engine/engine_core.rs#L1584) exposes the last processed raw event batch for inspection/testing.
- [`Engine::with_max_events_per_poll`](src/engine/engine_core.rs#L424) optionally enables a per-poll drain limit
  for hosts that need explicit backpressure. The same limit can be set for
  default engines with `OF_RUNTIME_MAX_EVENTS_PER_POLL`.

## Deterministic Fault Injection and State Validation

RuntimeFaultPlan is an explicit test and replay harness. It is not enabled by
default, it is not read from environment variables, and it cannot be activated
by an adapter or an incoming market-data message. A host must construct a plan
and pass it to Engine::with_fault_plan, or install one later with
Engine::set_fault_plan. This keeps production deployments on the existing
behavior while allowing recovery drills to exercise the same Engine boundary
used by live and replay workflows.

Poll numbers are one-based and deterministic. Multiple faults can be attached
to one poll, and they are applied in insertion order. A repeated failure
sequence is represented by scheduling the same fault at consecutive polls;
this models a reconnect storm without adding sleeps, randomness, or a second
adapter implementation.

| Fault | Effect |
| --- | --- |
| AdapterPollFailure | Returns an adapter error before the wrapped adapter is called and exercises circuit-breaker handling |
| DuplicateEvents | Appends a copy of the drained batch to test duplicate delivery and idempotency assumptions |
| OutOfOrderEvents | Reverses the drained batch and raises the OUT_OF_ORDER quality flag |
| DropEvents | Removes a bounded number of events and raises ADAPTER_DEGRADED |
| QueueSaturation | Truncates the synthetic queue to a configured capacity and records the dropped count |
| SequenceGap | Raises SEQUENCE_GAP without rewriting the source event sequence |
| StaleTimestamp | Raises STALE_FEED without waiting for wall-clock time |
| PersistenceFailure | Returns a deterministic I/O error before the first polled event mutates state |

The plan builder rejects poll number zero, zero drop counts, zero sequence
advances, and zero stale ages. Invalid plans therefore fail before a test
starts. RuntimeFaultReport is cumulative for the installed plan and records
polls, fault actions, injected failures, duplicated and dropped events, queue
saturation, persistence failures, and quality flags. Replacing a plan resets
its report and poll cursor.

~~~rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
use of_adapters::MockAdapter;
use of_core::{DataQualityFlags, Side, SymbolId, TradePrint};
use of_runtime::{Engine, EngineConfig, RuntimeFault, RuntimeFaultPlan};
use of_signals::DeltaMomentumSignal;

let symbol = SymbolId {
    venue: String::from("CME"),
    symbol: String::from("ESM6"),
};
let mut adapter = MockAdapter::default();
adapter.push_event(of_adapters::RawEvent::Trade(TradePrint {
    symbol: symbol.clone(),
    price: 505000,
    size: 1,
    aggressor_side: Side::Ask,
    sequence: 1,
    ts_exchange_ns: 1,
    ts_recv_ns: 2,
}));

let plan = RuntimeFaultPlan::new()
    .with_fault(1, RuntimeFault::DuplicateEvents)?;
let mut engine = Engine::new(
    EngineConfig::default(),
    adapter,
    DeltaMomentumSignal::new(5),
)
.with_fault_plan(plan);
engine.start()?;
engine.subscribe(symbol, 10)?;
let processed = engine.poll_once(DataQualityFlags::NONE)?;
assert_eq!(processed, 2);
assert_eq!(engine.fault_injection_report().duplicated_events, 1);
Ok(())
}
~~~

State validation is separate from fault scheduling. Engine::state_hash computes
the versioned canonical digest after a poll or replay step. It sorts symbols
and external sequence maps before encoding them, writes lengths and numeric
values explicitly, and hashes the canonical book, analytics, session-candle,
signal, explanation, readiness, quality, counter, and last-event state. The
hash does not include the runtime clock, latency observations, adapter
identity, persistence queues, audit fingerprints, or fault-plan counters.
Those values are operational observations and can legitimately differ between
two equivalent executions.

RuntimeStateHash uses SHA-256 and exposes both raw bytes and lowercase
hexadecimal output. RUNTIME_STATE_HASH_SCHEMA_VERSION is part of the encoded
input and must be recorded with any fixture or replay report. A schema version
change means that old digest strings must not be compared with new ones without
an explicit migration or compatibility rule.

~~~rust
use of_runtime::RuntimeStateHash;

fn compare_replay_hashes(live_hash: RuntimeStateHash, replay_hash: RuntimeStateHash) {
    assert_eq!(live_hash, replay_hash);
    println!("state_hash={}", live_hash.to_hex());
}
~~~

Hashing is a control-plane operation. It walks current state and may allocate
temporary sorted symbol storage; it is deliberately not performed after every
event. Hosts that need continuous evidence should choose explicit poll,
checkpoint, or recovery boundaries and record the poll sequence, WAL cursor,
fault report, and state-hash schema alongside the digest.

Compatibility rule:

- field names in JSON payloads are treated as stable once published
- new metrics/health fields are added additively rather than replacing old fields
- endpoint diagnostics never contain user information, paths, queries, or
  fragments; malformed configured endpoints serialize as `null`

The runtime asks the adapter for operational status only when
`adapter_status()`, `active_adapter_status_json()`, or `metrics_json()` is
called. Polling and event processing do not allocate or sort status symbols.
For third-party adapters that rely on the trait default, the runtime derives a
conservative mode and connection state from existing config and health while
leaving unsupported counters at zero or `null`.

## Config Loading and Validation Reference

- [`load_engine_config_from_path`](src/config/config.rs#L53) returns only the parsed [`EngineConfig`](src/engine/engine_types.rs#L24).
- [`load_engine_config_report_from_path`](src/config/config.rs#L58) also returns file format, compatibility mode, and optional warning text.
- [`validate_startup_config`](src/config/config.rs#L72) checks required env vars, retention settings, adapter endpoint rules, and signal/audit sanity before going live.
- [`ConfigCompatibilityMode::Strict`](src/config/config.rs#L27) means typed TOML/JSON parsing succeeded directly.
- [`ConfigCompatibilityMode::LegacyFallback`](src/config/config.rs#L29) means an older flat-key config was accepted through the compatibility loader.
- [`ConfigLoadReport::used_legacy_fallback`](src/config/config.rs#L47) is the simplest check for surfacing upgrade guidance in hosts or CLIs.

## Persistence Integration

When persistence is enabled, the runtime writes normalized `book` and `trade` streams through [`RollingStore`](../of_persist/src/storage/rolling.rs#L21).

- Persistence is optional and does not change runtime snapshot semantics.
- Retention limits are enforced through [`RetentionPolicy`](../of_persist/src/storage/rolling.rs#L12).
- The runtime persists normalized events, not provider-native wire payloads.
- Readback and replay are handled by `of_persist` and `examples/replay_cli`.

### Production normalized WAL

[`Engine::configure_market_data_wal`](src/engine/engine_core.rs#L226) is the additive production path. It opens
and owns a [`SegmentedMarketDataWalConfig`](../of_persist/src/market_data/market_data_segmented.rs#L50)
and [`BoundedMarketDataWriterConfig`](../of_persist/src/market_data/market_data_writer.rs#L99).
The runtime moves each canonical event and its effective quality bits into a
bounded queue; the worker performs binary encoding and filesystem writes.
Existing `with_persistence` JSONL behavior is unchanged.

```rust,no_run
use of_adapters::MockAdapter;
use of_persist::{
    BoundedMarketDataWriterConfig, MarketDataPersistenceFailureAction,
    MarketDataWalSyncPolicy, SegmentedMarketDataWalConfig,
};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;

let mut engine = Engine::new(
    EngineConfig::default(),
    MockAdapter::default(),
    DeltaMomentumSignal::new(100),
);
engine.configure_market_data_wal(
    SegmentedMarketDataWalConfig::new("data/normalized-wal")
        .with_sync_policy(MarketDataWalSyncPolicy::EveryRecords(1_000)),
    BoundedMarketDataWriterConfig::new()
        .with_queue_capacity(8_192)
        .with_max_queued_payload_bytes(128 * 1024 * 1024),
    MarketDataPersistenceFailureAction::StopTrading,
)?;
engine.start()?;
// subscribe/poll or configure external ingest here
engine.flush_market_data_persistence()?; // blocking control-plane barrier
let final_metrics = engine.shutdown_market_data_persistence()?;
assert!(final_metrics.is_some());
# Ok::<(), of_runtime::RuntimeError>(())
```

`with_market_data_wal_producer` supports host-owned writer lifecycle. An
engine-owned writer is automatically shut down during drop, but production
hosts should call `shutdown_market_data_persistence` and handle its result.
`flush` and `shutdown` block and must not run on a feed hot thread.

Failure behavior is explicit: mark degraded, stop market data, stop trading,
fail processing, or switch to memory-only. The event whose admission first
fails has already been applied consistently to analytics; stop policies block
subsequent processing. `market_data_persistence_blocks_trading` exposes the OMS
gate. Health and metrics JSON include queue depth, record/byte high-water marks,
event-time lag, rejected/abandoned records, write/sync failures, and last
written/durable WAL sequence.

[`Engine::replay_normalized_wal_record`](src/engine/engine_core.rs#L1593) validates and applies one normalized
WAL record without writing it back into the WAL. Persisted quality flags are
restored, so signal gates match the original live path.

### Runtime checkpoint barrier

Use [`Engine::save_market_data_checkpoint`](src/engine/engine_core.rs#L322) when a host needs a durable restart
anchor. The operation is deliberately a control-plane barrier: it can block
while the engine-owned WAL drains and synchronizes, so it must not run from a
feed-handler callback or other latency-sensitive event path.

```rust,no_run
use of_adapters::MockAdapter;
use of_persist::{
    FileMarketDataCheckpointStore, MarketDataCheckpoint, MarketDataCheckpointConfig,
    MarketDataCheckpointKind, MarketDataWalSequence,
};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;

let store = FileMarketDataCheckpointStore::open(
    MarketDataCheckpointConfig::new("data/checkpoints").with_sync_on_save(true),
)?;
let mut engine = Engine::new(
    EngineConfig::default(),
    MockAdapter::default(),
    DeltaMomentumSignal::new(100),
);
let checkpoint = MarketDataCheckpoint::new(
    MarketDataCheckpointKind::BookAndAnalytics,
    "CME",
    "ESM6",
    MarketDataWalSequence(0),
    br#"{\"schema_version\":1,\"state\":{}}"#.to_vec(),
);
let report = engine.save_market_data_checkpoint(&store, &checkpoint)?;
assert_eq!(report.manifest.wal_sequence, report.wal_sequence);
# Ok::<(), Box<dyn std::error::Error>>(())
```

With an engine-owned normalized WAL, the runtime flushes first and replaces
the supplied sequence with the last sequence acknowledged by that barrier.
With no normalized WAL, the supplied sequence is preserved and the report sets
`persistence_flushed` to `false`. A host-owned WAL producer is rejected because
the runtime cannot prove that a separate writer was flushed; the host should
flush that writer and save through `of_persist` directly. The checkpoint
payload is opaque to the runtime, so restoration code must validate its own
payload version before applying state.

## End-to-End Example (Adapter Polling)

```rust,no_run
use of_adapters::MockAdapter;
use of_core::{DataQualityFlags, SymbolId};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;

let adapter = MockAdapter::default();
let signal = DeltaMomentumSignal::new(100);
let mut engine = Engine::new(EngineConfig::default(), adapter, signal);

engine.start()?;
engine.subscribe(SymbolId {
    venue: "SIM".to_string(),
    symbol: "ESM6".to_string(),
}, 10)?;

let _processed = engine.poll_once(DataQualityFlags::NONE)?;
engine.stop();
# Ok::<(), of_runtime::RuntimeError>(())
```

## External Ingest Example (Broker Bridge)

```rust,no_run
use of_adapters::MockAdapter;
use of_core::{DataQualityFlags, Side, SymbolId, TradePrint};
use of_runtime::{Engine, EngineConfig, ExternalFeedPolicy};
use of_signals::DeltaMomentumSignal;

let mut engine = Engine::new(
    EngineConfig::default(),
    MockAdapter::default(),
    DeltaMomentumSignal::default(),
);

engine.start()?;
engine.configure_external_feed(ExternalFeedPolicy {
    stale_after_ms: 15_000,
    enforce_sequence: true,
})?;

engine.ingest_trade(TradePrint {
    symbol: SymbolId { venue: "BINANCE".into(), symbol: "BTCUSDT".into() },
    price: 62_500_00,
    size: 100,
    aggressor_side: Side::Ask,
    sequence: 1,
    ts_exchange_ns: 1,
    ts_recv_ns: 2,
}, DataQualityFlags::NONE)?;

let health = engine.health_json();
assert!(health.contains("\"started\":true"));
# Ok::<(), of_runtime::RuntimeError>(())
```

## Snapshot Contracts

- [`Engine::book_snapshot`](src/engine/engine_core.rs#L831) returns the materialized book state for a symbol when book updates have been observed.
- Book snapshots contain `bids` and `asks` arrays, each ordered by `level`.
- [`Engine::analytics_snapshot`](src/engine/engine_core.rs#L768) and [`Engine::signal_snapshot`](src/engine/engine_core.rs#L1192) retain their current payload semantics.
- [`Engine::derived_analytics_snapshot`](src/engine/engine_core.rs#L776) exposes additive session metrics without changing the original analytics snapshot contract.
- [`Engine::session_candle_snapshot`](src/engine/engine_core.rs#L787) exposes additive candle-style session state with `open`, `high`, `low`,
  `close`, `trade_count`, and first/last exchange timestamps.
- [`Engine::interval_candle_snapshot`](src/engine/engine_core.rs#L795) exposes a rolling-window candle view for a caller-supplied `window_ns`
  with `open`, `high`, `low`, `close`, `trade_count`, `total_volume`, `vwap`, and first/last exchange timestamps.

## Health and Metrics Contracts

- [`Engine::metrics_json`](src/engine/engine_core.rs#L1334) exposes runtime counters and adapter status.
- [`Engine::health_json`](src/engine/engine_core.rs#L1513) exposes connectivity/degradation/reconnect state and active quality flags.
- [`Engine::health_seq`](src/engine/engine_core.rs#L1508) increments on meaningful health transitions for cheap external polling.
- Existing JSON field names remain stable; new observability fields are added additively.
- [`Engine::health_json`](src/engine/engine_core.rs#L1513) also includes `quality_flags_detail`, `tracked_symbols`,
  `processed_events`, and external supervision fields such as `external_last_ingest_ns`.
- [`Engine::metrics_json`](src/engine/engine_core.rs#L1334) also includes `health_seq`, per-subsystem symbol counts,
  `quality_flags_detail`, external sequence-cache counts, aggregate adapter
  health, circuit-breaker state, `max_events_per_poll`, and
  `backpressure_dropped_events` for live diagnostics.

## Poll Input Storage

`poll_once` reuses its input event vector across calls. The engine lazily retains
at most 4,096 empty event slots by default. Set a different retention budget with
`with_poll_buffer_retention` or `set_poll_buffer_retention`; zero disables reuse.
`poll_buffer_capacity` reports the currently retained allocation capacity in
event slots, while `poll_buffer_retention` reports the configured bound.

```rust
use of_runtime::{Engine, EngineConfig};
let mut engine = Engine::new(
    EngineConfig::default(),
    of_adapters::MockAdapter::default(),
    of_signals::DeltaMomentumSignal::new(5),
).with_poll_buffer_retention(256);
assert_eq!(engine.poll_buffer_retention(), 256);
assert_eq!(engine.poll_buffer_capacity(), 0); // Allocation is lazy.
engine.set_poll_buffer_retention(0); // Release idle input storage.
```

Every returned poll result clears input payloads. Within-budget vector storage
is reused after success, adapter errors, processing errors and backpressure;
oversized allocations are released, including an adapter reserving a large
buffer before failing. Lowering the budget releases oversized idle storage
immediately without changing the last-event snapshot. Unprocessed input from
an error is not carried into the next poll. Circuit-open and not-started calls
leave idle storage alone because they do not call the adapter.

This is a retention budget, not an input-batch or transient-allocation limit:
the adapter can grow its caller-provided vector during polling. It also does
not bound payload strings, `last_events()`, analytics or signal allocations.
Admission limits and fail-closed policy remain separate controls below. Buffer
reuse preserves event ordering, last-event semantics, fault reports and state
hashes; it does not make event processing transactional after a processing
error. `tests/poll_buffer.rs` measures warm-up/growth decisions and verifies
failure cleanup, burst release, and equivalent behavior with retention disabled.

## Backpressure Policy

Backpressure is disabled by default to preserve existing poll behavior. When
`with_max_events_per_poll(Some(n))` or `OF_RUNTIME_MAX_EVENTS_PER_POLL=n` is
set, a poll that drains more than `n` adapter events applies the configured
[`IngressPolicy`](src/engine/engine_types.rs#L162). `LegacyDrop` is the compatibility default: it processes the
first `n` events, drops the remainder from that drain, sets the
`ADAPTER_DEGRADED` quality flag, and returns a backpressure error. The C ABI
maps that condition to `OF_ERR_BACKPRESSURE`.

For a live feed where processing a prefix is unsafe, select
[`IngressPolicy::FailClosed`](src/engine/engine_types.rs#L166):

```rust
use of_runtime::{Engine, EngineConfig, IngressPolicy};

# let adapter = of_adapters::MockAdapter::default();
# let signal = of_signals::DeltaMomentumSignal::new(5);
let engine = Engine::new(EngineConfig::default(), adapter, signal)
    .with_max_events_per_poll(Some(10_000))
    .with_ingress_policy(IngressPolicy::FailClosed);
```

An over-limit batch is then not partially admitted. The runtime enters
[`RuntimeReadiness::FailedClosed`](src/engine/engine_types.rs#L132), rejects later polling and external ingest,
and returns a backpressure error. The adapter or host must perform its own
snapshot/sequence recovery and start a fresh runtime cycle. This mode is
explicitly fail-closed because the current adapter contract transfers the
polled batch to the runtime and does not provide a push-back operation.

## Circuit Breaker Policy

Adapter circuit breaking is disabled by default to preserve existing polling
semantics. Direct Rust callers can opt in with
`with_circuit_breaker(failure_threshold, cooldown_ms)`. Default engines can opt
in with `OF_RUNTIME_CIRCUIT_BREAKER_FAILURES`; the cooldown defaults to 1000 ms
and can be overridden with `OF_RUNTIME_CIRCUIT_BREAKER_COOLDOWN_MS`.

When enabled, consecutive adapter poll failures open the circuit for the
configured cooldown window. Polls attempted during that window return a
`circuit_open` adapter error, mark the runtime degraded, and expose
`circuit_breaker_*`, `adapter_total_count`, `adapter_healthy_count`, and
`runtime_health_status` fields through health and metrics JSON.

## Config Loading

Use [`load_engine_config_from_path`](src/config/config.rs#L53) to load TOML config files, [`load_engine_config_report_from_path`](src/config/config.rs#L58)
when you also want compatibility diagnostics, and [`validate_startup_config`](src/config/config.rs#L72) to fail fast on
missing credentials or invalid startup settings before going live.

Preferred config files use typed TOML/JSON shapes with nested `adapter` and `adapter.credentials`
sections. Legacy flat config shapes are still accepted through a compatibility fallback so older
deployments continue to load without source changes. [`ConfigLoadReport`](src/config/config.rs#L34) tells you whether strict
parsing succeeded or the legacy fallback path was required.

## Operational Guidance

- Call [`Engine::start`](src/engine/engine_core.rs#L457) before subscribe/poll/ingest operations.
- Use `configure_external_feed` + `external_health_tick` when ingesting from non-adapter bridges.
- For deterministic simulation, pair `MockAdapter` with replayed events and fixed timestamps.
- Prefer [`load_engine_config_report_from_path`](src/config/config.rs#L58) in user-facing CLIs or services so you can warn when a config only loaded through compatibility fallback.

## Real-World Use Cases

### 1. Live runtime with adapter-managed transport

Use the engine as the orchestration layer when the adapter owns connectivity and
you want signal generation, health, persistence, and snapshots in one place.

### 2. Broker bridge or gateway ingestion

If another process already owns the transport, use `configure_external_feed`,
`ingest_trade`, and `ingest_book` to keep quality supervision and analytics
inside the runtime.

### 3. Deterministic replay and regression testing

Pair `MockAdapter` or external ingest with fixed event sequences and compare
snapshots, health transitions, and signal outputs.

## Detailed Example: Bridge-Driven Runtime

```rust,no_run
use of_adapters::MockAdapter;
use of_core::{BookAction, BookUpdate, DataQualityFlags, Side, SymbolId, TradePrint};
use of_runtime::{Engine, EngineConfig, ExternalFeedPolicy};
use of_signals::CompositeSignal;

let symbol = SymbolId {
    venue: "BINANCE".into(),
    symbol: "BTCUSDT".into(),
};

let mut engine = Engine::new(
    EngineConfig::default(),
    MockAdapter::default(),
    CompositeSignal::default(),
);

engine.start()?;
engine.configure_external_feed(ExternalFeedPolicy {
    stale_after_ms: 5_000,
    enforce_sequence: true,
})?;

engine.ingest_book(
    BookUpdate {
        symbol: symbol.clone(),
        side: Side::Bid,
        level: 0,
        price: 6_250_000,
        size: 10,
        action: BookAction::Upsert,
        sequence: 1,
        ts_exchange_ns: 1_000,
        ts_recv_ns: 1_200,
    },
    DataQualityFlags::NONE,
)?;

engine.ingest_trade(
    TradePrint {
        symbol: symbol.clone(),
        price: 6_250_100,
        size: 2,
        aggressor_side: Side::Ask,
        sequence: 2,
        ts_exchange_ns: 2_000,
        ts_recv_ns: 2_100,
    },
    DataQualityFlags::NONE,
)?;

if let Some(book) = engine.book_snapshot(&symbol) {
    println!("best bid levels={}", book.bids.len());
}
if let Some(derived) = engine.derived_analytics_snapshot(&symbol) {
    println!("trade_count={} vwap={}", derived.trade_count, derived.vwap);
}
# Ok::<(), of_runtime::RuntimeError>(())
```

## Strategy Construction Pattern With `of_runtime`

A practical runtime-backed strategy flow is:

1. subscribe one or more symbols
2. ingest or poll normalized events
3. read `analytics_snapshot` and `derived_analytics_snapshot` for context
4. use `signal_snapshot` as the strategy-facing decision surface
5. block action whenever `current_quality_flags_bits()` or `signal_snapshot.quality_flags` indicates degradation
6. persist the session so the same sequence can be replayed later
# Exact wire-profile discovery

[`wire_profile_inventory_json`](src/observability/wire_discovery.rs#L32)() returns schema-version-1 metadata for all exact
wire profiles, including feature-disabled entries. [`wire_profile_json`](src/observability/wire_discovery.rs#L57)(id) returns
the same descriptor under `profile`, or `profile: null` for an unknown exact ID.
IDs are case-sensitive and are not trimmed. Inventory envelopes contain
`profiles`, `total_count` and `compiled_count`.

Descriptor JSON preserves registry field names, including specifications,
supported message types, sequence/timestamp/precision metadata, build availability,
evidence, limitations and conservative capability flags. Optional fields are
null, and enums use lowercase identifiers. `compiled` describes build availability;
it does not assert a live transport, factory support or certification. Discovery
is independent of engine lifecycle and performs no I/O. Existing provider
inventory and `ProviderKind` remain unchanged.

## Staged configuration hot reload

Rust hosts can reload audit size/file limits/redaction tokens and JSONL byte/age
retention through [`Engine::prepare_config_reload`](src/config/config_reload.rs#L227) followed by
[`Engine::apply_config_reload`](src/config/config_reload.rs#L347). Both started and stopped engines support this
exclusive control-plane boundary. It preserves books, sequences, analytics,
signal state and readiness. No automatic watcher or restart is installed.

```rust,no_run
use of_runtime::{build_default_engine, EngineConfig};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut engine = build_default_engine(EngineConfig::default())?;
let mut candidate = engine.configuration().clone();
candidate.audit_max_files = 10;
let plan = engine.prepare_config_reload(candidate)?;
// Inspect plan.changes() before committing at the host's control-plane boundary.
let report = engine.apply_config_reload(plan)?;
assert_eq!(report.revision(), 1);
# Ok(())
# }
```

To reload a file, pass the existing [`load_engine_config_report_from_path`](src/config/config.rs#L58) result's
`config` into preparation and inspect its compatibility mode. Preparation owns
the candidate, validates it without I/O, and rejects changes to identity, paths,
persistence enablement, adapter configuration or signal threshold as
[`ConfigReloadError::RestartRequired`](src/config/config_reload.rs#L60). Changed policies need their backend attached.
Revision-bound plans reject stale, foreign or replaced-backend contexts before
writing. No-op plans perform no I/O or revision increment, even at revision exhaustion.

Apply first writes `runtime_config_reload_intent` using the current audit policy,
with field names and revisions only. An audit error preserves all in-memory
configuration and policies; audit filesystem prefixes/rotations cannot be rolled
back. Following successful admission, assignment is infallible. Subsequent audit
writes use the new policy; subsequent JSONL appends enforce retention. Applying
does not immediately prune JSONL files or change normalized WAL settings. Without
an audit backend, JSONL-only reload is permitted and reports `audit_recorded = false`.
Configuration commits are in memory; the audit intent does not promise durable
configuration after restart. Existing constructors, config schema and bindings
remain unchanged; this opt-in boundary is exposed to Rust hosts.

## Subscription batches

Rust hosts can use `prepare_subscription_batch` and `apply_subscription_batch`
to validate/freeze a bounded ordered set of subscribe/unsubscribe commands before
submitting any of them. Choose [`SubscriptionBatchPolicy::StopOnError`](src/engine/subscriptions.rs#L49) or
`ContinueOnError` explicitly. Each exact venue/symbol pair may occur once, with
nonblank components of at most 256 UTF-8 bytes and at most 1024 commands. Zero
depth retains the selected adapter's existing meaning.

```rust
use of_adapters::{MockAdapter, SubscribeReq};
use of_core::SymbolId;
use of_runtime::{Engine, EngineConfig, SubscriptionBatchPolicy, SubscriptionChange,
    SubscriptionOutcome};
use of_signals::DeltaMomentumSignal;
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut engine = Engine::new(EngineConfig::default(), MockAdapter::default(),
    DeltaMomentumSignal::new(100));
engine.start()?;
let changes = [SubscriptionChange::Subscribe(SubscribeReq {
    symbol: SymbolId { venue: "TEST".into(), symbol: "ES".into() }, depth_levels: 5,
})];
let plan = engine.prepare_subscription_batch(&changes, SubscriptionBatchPolicy::StopOnError)?;
let report = engine.apply_subscription_batch(plan)?;
assert!(matches!(report.results()[0].outcome(), SubscriptionOutcome::Applied));
# Ok(())
# }
```

Validation, invalid-plan or audit-admission errors submit no commands. Once
admitted, the API returns one ordered result per command, including failures and
unattempted commands. An adapter error can occur after a remote side effect;
`AdapterFailed` deliberately reports that uncertainty. `AppliedAuditFailed`
means the adapter succeeded and subsequent audit failed. No compensation or
retry is inferred; hosts reconcile uncertain remote state before retrying.
`Ok(report)` does not assert that all commands succeeded or the feed is ready.

Plans belong to one engine and control-plane context. Individual subscription
attempts, another nonempty batch, start/stop, changed configuration reloads and
backend replacement invalidate earlier plans. Empty plans perform no I/O and
invalidate nothing. Ordinary adapter polling can still change remote state;
plans freeze commands rather than remote snapshots. The audit intent records
only count/policy. Existing individual subscription APIs and adapter traits
remain compatible, sharing the same adapter/audit execution helper.

## Source organization

| Area | Source and Tests | Responsibility |
| --- | --- | --- |
| Public facade | [`src/lib.rs`](src/lib.rs) | Re-exports the runtime engine, configuration, supervision, metrics, checkpoint, isolation, and recovery APIs; exposes `of_readiness` as `readiness`. |
| Configuration | [`src/config/config.rs`](src/config/config.rs), [`src/config/config_reload.rs`](src/config/config_reload.rs) | Loads and validates TOML/JSON configuration, reports compatibility fallback, and stages/applies revision-bound live policy reloads. |
| Engine lifecycle and event path | [`src/engine/engine_core.rs`](src/engine/engine_core.rs), [`src/engine/engine.rs`](src/engine/engine.rs), [`src/engine/engine_poll.rs`](src/engine/engine_poll.rs) | Owns adapter connection, readiness transitions, subscriptions, normalized ingest/polling, persistence coordination, snapshots, signal evaluation, and health. |
| Engine contracts and diagnostics | [`src/engine/engine_types.rs`](src/engine/engine_types.rs), [`src/engine/engine_diagnostics.rs`](src/engine/engine_diagnostics.rs), [`src/engine/clock.rs`](src/engine/clock.rs) | Defines public engine/config/status contracts, diagnostics, injected clocks, and deterministic fault/hash behavior. |
| Subscription planning | [`src/engine/subscriptions.rs`](src/engine/subscriptions.rs) | Validates and applies bounded ordered subscription batches with explicit per-command outcomes. |
| Consumer readiness | [`src/safety/consumer_gate.rs`](src/safety/consumer_gate.rs) | Binds symbols to readiness scopes, admits signal evaluation, and exposes stamped signals for downstream execution. |
| Isolation topology and processing | [`src/isolation/topology.rs`](src/isolation/topology.rs), [`src/isolation/handles.rs`](src/isolation/handles.rs), [`src/isolation/contracts.rs`](src/isolation/contracts.rs), [`src/isolation/processing.rs`](src/isolation/processing.rs), [`src/isolation/queue.rs`](src/isolation/queue.rs) | Defines source/partition/instrument ownership, bounded budgets, handles, and isolated normalized event processing. |
| Isolation recovery and state | [`src/isolation/recovery.rs`](src/isolation/recovery.rs), [`src/isolation/native.rs`](src/isolation/native.rs), [`src/isolation/snapshot_reset.rs`](src/isolation/snapshot_reset.rs), [`src/isolation/testing/invariants.rs`](src/isolation/testing/invariants.rs) | Closes scopes and parents, validates native replay coverage, stages checkpoint restores and snapshot resets, and checks isolation invariants. |
| Provider recovery drivers | [`src/isolation/binance_recovery/mod.rs`](src/isolation/binance_recovery/mod.rs), [`src/isolation/cme_recovery/mod.rs`](src/isolation/cme_recovery/mod.rs), [`src/isolation/nasdaq_recovery/mod.rs`](src/isolation/nasdaq_recovery/mod.rs) | Composes provider metadata, snapshot/replay state, and scoped readiness publication for opt-in venue features. |
| Runtime checkpoints | [`src/persistence/checkpoint.rs`](src/persistence/checkpoint.rs), [`src/persistence/domain_checkpoint/mod.rs`](src/persistence/domain_checkpoint/mod.rs) | Captures, validates, serializes, prepares, and atomically commits complete native runtime state under explicit WAL boundaries and resource limits. |
| Persistence tests | [`src/persistence/domain_checkpoint/testing/codec.rs`](src/persistence/domain_checkpoint/testing/codec.rs), [`src/persistence/domain_checkpoint/testing/domain.rs`](src/persistence/domain_checkpoint/testing/domain.rs) | Covers checkpoint wire encoding, bounds, validation, replay, and domain restoration. |
| Shutdown | [`src/lifecycle/shutdown/contracts.rs`](src/lifecycle/shutdown/contracts.rs), [`src/lifecycle/shutdown/worker.rs`](src/lifecycle/shutdown/worker.rs), [`src/lifecycle/shutdown/mod.rs`](src/lifecycle/shutdown/mod.rs) | Owns bounded-wait shutdown tasks, cancellation, drain/durability phases, and completion/failure reports. |
| Supervision | [`src/supervision/supervisor.rs`](src/supervision/supervisor.rs), [`src/supervision/async_supervisor.rs`](src/supervision/async_supervisor.rs) | Connects and polls multiple adapters, tracks health and restart budgets, and optionally exposes a bounded Tokio command/event actor. |
| Observability and discovery | [`src/observability/metrics.rs`](src/observability/metrics.rs), [`src/observability/source_metrics/mod.rs`](src/observability/source_metrics/mod.rs), [`src/observability/wire_discovery.rs`](src/observability/wire_discovery.rs) | Records fixed-memory runtime/source metrics and exports adapter, signal, and exact wire-profile inventories. |
| Validation and unit tests | [`src/validation/validation.rs`](src/validation/validation.rs), [`src/testing/tests.rs`](src/testing/tests.rs), [`src/testing/subscription_audit_tests.rs`](src/testing/subscription_audit_tests.rs) | Implements startup/fault/state validation and covers core lifecycle, ingest, persistence, and audit behavior. |
| Configuration, engine, and subscription tests | [`tests/config/config_reload.rs`](tests/config/config_reload.rs), [`tests/engine/poll_buffer.rs`](tests/engine/poll_buffer.rs), [`tests/subscriptions/subscription_batch.rs`](tests/subscriptions/subscription_batch.rs) | Verifies configuration reload outcomes, poll-buffer retention/failure cleanup, and bounded subscription-plan behavior. |
| Adapter composition tests | [`tests/composition/sdk_composition.rs`](tests/composition/sdk_composition.rs), [`tests/composition/nasdaq_composition.rs`](tests/composition/nasdaq_composition.rs) | Exercises public adapter/runtime composition, including Nasdaq canonical event flow. |
| Isolation and recovery tests | [`tests/isolation/runtime_isolation.rs`](tests/isolation/runtime_isolation.rs), [`tests/isolation/snapshot_reset.rs`](tests/isolation/snapshot_reset.rs), [`tests/recovery/binance_recovery.rs`](tests/recovery/binance_recovery.rs), [`tests/recovery/cme_recovery.rs`](tests/recovery/cme_recovery.rs), [`tests/recovery/nasdaq_recovery.rs`](tests/recovery/nasdaq_recovery.rs) | Checks per-scope bounds, parent closure, snapshot reset, provider recovery, and readiness publication. |
| Checkpoint, shutdown, and observability tests | [`tests/persistence/runtime_checkpoint.rs`](tests/persistence/runtime_checkpoint.rs), [`tests/lifecycle/shutdown_owned.rs`](tests/lifecycle/shutdown_owned.rs), [`tests/lifecycle/shutdown_owned/concurrency.rs`](tests/lifecycle/shutdown_owned/concurrency.rs), [`tests/lifecycle/shutdown_owned/durability.rs`](tests/lifecycle/shutdown_owned/durability.rs), [`tests/observability/source_metrics.rs`](tests/observability/source_metrics.rs), [`tests/safety/consumer_gate.rs`](tests/safety/consumer_gate.rs) | Verifies native checkpoint restore, bounded shutdown and durability reporting, runtime/source telemetry, and final consumer admission. Explicit Cargo test targets preserve their established names. |

## Nasdaq canonical adapter composition

The additive `nasdaq-itch` feature forwards `of_adapters/nasdaq_itch`.
Construct `ItchMarketDataAdapter` with explicit canonical mappings, integer
scales, a source-midnight epoch anchor, and a trade-classification policy, then
pass it to the existing generic [`Engine::new`](src/engine/engine_core.rs#L95). The provider factory and default
feature set remain unchanged. Native composition tests verify quotes, classified
trade volume/delta, and signal state through the unchanged engine contract.
See the [`nasdaq_recovery` implementation](src/isolation/nasdaq_recovery/mod.rs)
for classification provenance, snapshot-covered trade gaps and failure bounds.

## Opt-in scoped consumer readiness

Use the re-exported `readiness` contract (`of_readiness`) to register immutable
source/partition/venue/instrument/profile scopes. Retain the trusted authority and
clone consumer handles into `configure_consumer_gate` before starting the engine.
The runtime closes scopes on start, stop, recovery, failure, bad event quality,
reset and unsubscribe; transport/global external-feed failures close all scopes.
Fresh metadata and a validated recovery barrier must be published after startup.
Legacy `mark_market_data_ready` and a permissive strategy quality gate cannot
open consumer admission.

The controller must read the actual pinned-profile metadata/recovery owners,
validate their generation, freshness, recovery anchor and permission decisions,
call `begin_recovery`, construct epoch-bound evidence, then prepare and publish.
Revoke before any metadata, permission, source or session replacement. Evidence
is a trusted-host attestation, not artifact authentication, venue entitlement or
an automatic network-recovery service. Use one shared scope for the market-data
engine and each execution route consuming that exact feed partition/instrument.

Read `of_runtime::Engine::readiness_signal_snapshot` and pass its stamp to execution's
`submit_with_readiness`/`amend_with_readiness`. Concurrent users pass it through
`command_sender().send_with_readiness` or `try_send_with_readiness`; the worker
rechecks readiness after queue residence. Missing, stale, foreign, expired or
forbidden evidence blocks before order journal, OMS, output or adapter mutation.
Readiness failures use the existing `SymbolDisabled` risk result; inspect
`last_readiness_rejection` for the typed cause on the synchronous engine. Risk
rejection counters advance. Cancels and reconciliation retain their contracts.

Reopening does not revive cached signals or queued stamps; evaluate a new trade.
The runtime's legacy signal getter returns `Blocked` for closed or unknown gated
symbols and explanations are unavailable for stale epochs. Analytics can continue
while signal callbacks are blocked. Admissions hold no lock over caller code or
I/O; operations already admitted may finish after revocation. The final consumer
must validate the copied stamp. Unwinding while admitted revokes the scope.
Ungated engines retain their existing behavior and APIs.

Legacy readiness snapshots and runtime state hashes retain their existing scope;
they do not replace current stamped consumer admission.
