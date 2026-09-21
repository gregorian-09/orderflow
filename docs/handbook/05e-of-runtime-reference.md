# `of_runtime` Reference

`of_runtime` is the orchestration layer that connects adapters, analytics,
signals, book state, persistence, health reporting, and external ingest flows.

## Public API Map

| Item | Kind | Purpose |
| --- | --- | --- |
| `EngineConfig` | struct | Runtime control-plane configuration |
| `RuntimeError` | enum | Runtime error contract |
| `RuntimeReadiness` | enum | Explicit market-data synchronization and recovery state |
| `RuntimeCheckpointReport` | struct | Durable checkpoint barrier result |
| `AdapterSupervisor` | struct | Synchronous owner for multiple adapters |
| `AdapterSupervisorSnapshot` | struct | Aggregate and per-adapter health |
| `AdapterRestartPolicy` | struct | Bounded, non-blocking reconnect budget and backoff |
| `AdapterRestartStatus` | struct | Per-adapter reconnect state in a snapshot |
| `AsyncAdapterSupervisor` | struct | Optional Tokio actor around the synchronous supervisor |
| `AsyncAdapterSupervisorConfig` | struct | Bounded async channel and poll settings |
| `AsyncAdapterSupervisorHandle` | struct | Cloneable asynchronous control-plane handle |
| `AsyncSupervisorShutdownReport` | struct | Async actor delivery and final-health report |
| `AsyncSupervisorError` | enum | Async runtime, channel, adapter, and task failures |
| `AsyncEventPollError` | enum | Nonblocking async event-receive result |
| `AdapterAggregateHealth` | enum | Aggregate healthy/degraded/ unavailable state |
| `SupervisedAdapterEvent` | struct | Event tagged with its adapter handle |
| `IngressPolicy` | enum | Action for an over-limit adapter poll |
| `RuntimeClock` | trait | Injectable nanosecond time source for supervision |
| `SystemRuntimeClock` | struct | Default monotonic high-water-mark system clock |
| `ManualRuntimeClock` | struct | Atomic virtual clock for deterministic tests and replay |
| `ExternalFeedPolicy` | struct | External ingest supervision rules |
| `RuntimeAdapterStatus` | struct | Descriptor, compatibility health, and typed operational status |
| `RuntimeMetricsSnapshot` | struct | Typed runtime counters and fixed-bucket latency snapshots |
| `RuntimeLatencyHistogramSnapshot` | struct | Cumulative latency count, sum, maximum, and bucket values |
| `RuntimeMetricsExporter` | trait | Custom formatter contract for runtime metric snapshots |
| `PrometheusTextExporter` | struct | Built-in label-free Prometheus text formatter |
| `RUNTIME_LATENCY_BUCKETS_NS` | constant | Finite nanosecond bounds shared by latency histograms |
| `Engine<A, S>` | struct | Generic runtime |
| `DefaultEngine` | type alias | Runtime with boxed adapter and default signal |
| `ConfigCompatibilityMode` | enum | Config loader compatibility state |
| `ConfigLoadReport` | struct | Detailed config loading result |
| `build_default_engine` | fn | Convenience constructor |
| `load_engine_config_from_path` | fn | Loads config only |
| `load_engine_config_report_from_path` | fn | Loads config plus compatibility report |
| `validate_startup_config` | fn | Validates config and env prerequisites |
| `adapter_inventory_json` | fn | Lists known adapter descriptors for this build |

| RuntimeFault | enum | Deterministic poll-boundary fault action for validation |
| RuntimeFaultPlan | struct | Validated one-based fault schedule |
| RuntimeFaultPlanError | enum | Invalid fault schedule or parameter |
| RuntimeFaultReport | struct | Cumulative evidence of injected fault actions |
| RuntimeStateHash | struct | Versioned SHA-256 digest of canonical replay state |
| RUNTIME_STATE_HASH_SCHEMA_VERSION | constant | Canonical state-hash encoding version |

## Configuration Types

### `EngineConfig`

| Field | Type | Meaning |
| --- | --- | --- |
| `instance_id` | `String` | Logical runtime name for logs/metrics |
| `enable_persistence` | `bool` | Enables JSONL persistence |
| `data_root` | `String` | Persistence root |
| `audit_log_path` | `String` | Audit log file path |
| `audit_max_bytes` | `u64` | Audit rotation size |
| `audit_max_files` | `u32` | Max rotated audit files retained |
| `audit_redact_tokens` | `Vec<String>` | Tokens redacted from audit details |
| `data_retention_max_bytes` | `u64` | Persistence byte cap |
| `data_retention_max_age_secs` | `u64` | Persistence age cap |
| `adapter` | `AdapterConfig` | Adapter/provider config |
| `signal_threshold` | `i64` | Default threshold used by `build_default_engine` |

### `ExternalFeedPolicy`

| Field | Type | Meaning |
| --- | --- | --- |
| `stale_after_ms` | `u64` | Max ingest silence before stale status |
| `enforce_sequence` | `bool` | Enables sequence-gap/out-of-order checks |

### `RuntimeError`

| Variant | Meaning |
| --- | --- |
| `Adapter(String)` | Adapter/provider failure |
| `Config(String)` | Invalid config or missing prerequisite |
| `Io(String)` | Filesystem or I/O failure |
| `NotStarted` | Operation requires a started engine |

### `RuntimeReadiness`

| Variant | Meaning |
| --- | --- |
| `Stopped` | The engine is not accepting runtime work |
| `Synchronizing` | The adapter is connected, but the initial market-data barrier is not complete |
| `MarketDataReady` | A clean snapshot/incremental continuity barrier has been published |
| `Recovering` | The runtime is rebuilding state after a gap, reconnect, or recovery trigger |
| `Degraded` | Quality or supervision conditions make the current state unsafe to promote |
| `FailedClosed` | The runtime was deliberately disabled and requires a fresh start |

`RuntimeReadiness` is intentionally separate from adapter connectivity. A
transport can be connected while its book is incomplete, its sequence is being
repaired, or its feed is degraded. Hosts that produce signals or submit orders
should require `MarketDataReady`, not merely `started` or a streaming adapter
connection.

The `id()` method returns the stable lowercase identifier used in diagnostics.
The `is_market_data_ready()` method is the allocation-free readiness predicate.

### `IngressPolicy`

| Variant | Meaning |
| --- | --- |
| `LegacyDrop` | Process the configured prefix, count the remainder as dropped, and return backpressure; this is the default for compatibility |
| `FailClosed` | Process no event from an over-limit batch, mark the runtime failed closed, and require a fresh recovery/start cycle |

`FailClosed` is deliberately explicit about the current adapter ownership
contract. `poll()` hands its returned batch to the runtime and cannot push
unprocessed records back into an adapter. A production adapter using this mode
must therefore recover from an authoritative snapshot or provider replay after
the runtime refuses further input.

### Runtime clocks

`RuntimeClock::now_ns()` supplies the time used by stale-feed supervision and
circuit-breaker deadlines. Implementations must return nondecreasing
nanoseconds. `SystemRuntimeClock` uses Unix-epoch nanoseconds for compatibility
with existing diagnostics but keeps an atomic high-water mark so a backward
wall-clock correction cannot move a deadline backward. `ManualRuntimeClock`
provides `new`, `set_now_ns`, and `advance_ns`; clones share one atomic counter,
so tests can advance time without sleeping or taking a mutex.

## Config Compatibility Types

### `ConfigCompatibilityMode`

| Variant | Meaning |
| --- | --- |
| `Strict` | Typed TOML/JSON parsing succeeded directly |
| `LegacyFallback` | Older flat-key config shape was accepted through compatibility loader |

### `ConfigLoadReport`

| Field | Type | Meaning |
| --- | --- | --- |
| `config` | `EngineConfig` | Loaded runtime config |
| `format` | `&'static str` | Source format, currently `json` or `toml` |
| `compatibility_mode` | `ConfigCompatibilityMode` | Strict or fallback mode |
| `warning` | `Option<String>` | Optional migration warning for callers |

#### Method

| Method | Returns | Meaning |
| --- | --- | --- |
| `used_legacy_fallback()` | `bool` | True when compatibility parsing was required |

## Engine Constructors and Top-Level Functions

| Function | Returns | Meaning |
| --- | --- | --- |
| `build_default_engine(cfg)` | `Result<DefaultEngine, RuntimeError>` | Builds runtime with factory adapter and default signal |
| `load_engine_config_from_path(path)` | `Result<EngineConfig, RuntimeError>` | Loads config file only |
| `load_engine_config_report_from_path(path)` | `Result<ConfigLoadReport, RuntimeError>` | Loads config plus compatibility diagnostics |
| `validate_startup_config(cfg)` | `Result<(), RuntimeError>` | Validates startup config and env vars |
| `adapter_inventory_json()` | `String` | Lists known adapter descriptors for this build |
| `signal_descriptor_inventory_json()` | `String` | Lists built-in signal descriptors for this build |

## `Engine<A, S>`

### Constructors and setup

| Method | Returns | Meaning |
| --- | --- | --- |
| `new(cfg, adapter, signal_module)` | `Engine<A, S>` | Creates engine with explicit adapter and signal |
| `with_persistence(persistence)` | `Engine<A, S>` | Attaches optional `RollingStore` |
| `with_market_data_wal_producer(producer, action)` | `Engine<A, S>` | Attaches a host-owned nonblocking WAL producer |
| `configure_market_data_wal(wal, writer, action)` | `Result<(), RuntimeError>` | Opens and owns a bounded segmented WAL writer |
| `flush_market_data_persistence()` | `Result<(), RuntimeError>` | Runs a blocking durability barrier for an owned writer |
| `shutdown_market_data_persistence()` | `Result<Option<Metrics>, RuntimeError>` | Drains, syncs, joins, and disables persistence |
| `save_market_data_checkpoint(store, checkpoint)` | `Result<RuntimeCheckpointReport, RuntimeError>` | Flushes an owned WAL and atomically saves a durable checkpoint |
| `last_checkpoint()` | `Option<&RuntimeCheckpointReport>` | Returns the latest runtime-coordinated checkpoint |

### Multi-adapter supervision methods

| Method | Return | Meaning |
| --- | --- | --- |
| `AdapterSupervisor::new()` | `AdapterSupervisor` | Creates a supervisor requiring one healthy adapter |
| `AdapterSupervisor::with_config(config)` | `AdapterSupervisor` | Creates a supervisor with an explicit minimum-health policy |
| `add_adapter(id, adapter)` | `Result<AdapterHandle, AdapterSupervisorError>` | Registers one boxed adapter before connection |
| `connect_all()` | `&AdapterSupervisorSnapshot` | Attempts every adapter independently and refreshes aggregate health |
| `poll_all(out)` | `&AdapterSupervisorSnapshot` | Polls connected adapters and tags emitted events with handles |
| `snapshot()` | `&AdapterSupervisorSnapshot` | Reads the latest aggregate status without polling |
| `with_restart_policy(policy)` | `AdapterSupervisor` | Builder that enables bounded reconnect scheduling |
| `set_restart_policy(policy)` | `()` | Replaces policy and clears pending reconnect state |
| `restart_policy()` | `AdapterRestartPolicy` | Reads the current reconnect policy |
| `with_clock(clock)` | `AdapterSupervisor` | Builder that injects a deterministic deadline clock |
| `market_data_persistence_health()` | `MarketDataPersistenceHealth` | Typed queue/durability/failure health |
| `market_data_persistence_health_json()` | `String` | Stable compact operational JSON |
| `market_data_persistence_blocks_trading()` | `bool` | Safety-policy readiness gate |

### Lifecycle methods

| Method | Returns | Meaning |
| --- | --- | --- |
| `start()` | `Result<(), RuntimeError>` | Validates config and starts adapter/session |
| `stop()` | `()` | Stops runtime and adapter/session |
| `readiness()` | `RuntimeReadiness` | Returns the typed market-data readiness state |
| `begin_recovery()` | `Result<(), RuntimeError>` | Enters recovery before snapshot and incremental replay |
| `mark_market_data_ready()` | `Result<(), RuntimeError>` | Publishes a clean snapshot/incremental continuity barrier |
| `fail_closed()` | `Result<(), RuntimeError>` | Disables processing until a fresh `start()` |
| `subscribe(symbol, depth_levels)` | `Result<(), RuntimeError>` | Adds or refreshes one symbol |
| `unsubscribe(symbol)` | `Result<(), RuntimeError>` | Removes one symbol |
| `reset_symbol_session(symbol)` | `Result<(), RuntimeError>` | Clears per-symbol session analytics |

### External ingest supervision

| Method | Returns | Meaning |
| --- | --- | --- |
| `configure_external_feed(policy)` | `Result<(), RuntimeError>` | Enables supervision for external ingest mode |
| `set_external_reconnecting(reconnecting)` | `Result<(), RuntimeError>` | Marks external bridge degraded/reconnecting state |
| `external_health_tick()` | `Result<(), RuntimeError>` | Re-evaluates stale/degraded status without ingest |

### Event processing

| Method | Returns | Meaning |
| --- | --- | --- |
| `ingest_trade(trade, quality_flags)` | `Result<(), RuntimeError>` | Processes one external trade |
| `ingest_book(book, quality_flags)` | `Result<(), RuntimeError>` | Processes one external book update |
| `poll_once(quality_flags)` | `Result<usize, RuntimeError>` | Polls adapter once and processes any ready events |
| `replay_normalized_wal_record(record)` | `Result<(), RuntimeError>` | Applies validated WAL event without re-journaling |

### Snapshot getters

| Method | Returns | Meaning |
| --- | --- | --- |
| `analytics_snapshot(symbol)` | `Option<AnalyticsSnapshot>` | Base analytics snapshot |
| `derived_analytics_snapshot(symbol)` | `Option<DerivedAnalyticsSnapshot>` | Additive totals snapshot |
| `session_candle_snapshot(symbol)` | `Option<SessionCandleSnapshot>` | Session candle snapshot |
| `interval_candle_snapshot(symbol, window_ns)` | `Option<IntervalCandleSnapshot>` | Rolling-window candle snapshot |
| `book_snapshot(symbol)` | `Option<BookSnapshot>` | Materialized book snapshot |
| `signal_snapshot(symbol)` | `Option<SignalSnapshot>` | Current signal snapshot |
| `signal_explanation_json(symbol)` | `Option<String>` | Latest signal explanation JSON |
| `signal_metrics_json()` | `String` | Signal state and explanation coverage metrics |

### Fault injection and state validation methods

| Method | Returns | Meaning |
| --- | --- | --- |
| with_fault_plan(plan) | Engine | Installs an explicit deterministic poll-boundary fault schedule |
| set_fault_plan(plan) | () | Replaces the schedule and resets its cursor and report |
| fault_plan() | &RuntimeFaultPlan | Reads the currently configured schedule |
| fault_injection_report() | RuntimeFaultReport | Reads cumulative injected-fault evidence |
| state_hash() | RuntimeStateHash | Computes the canonical replay-state digest |
| state_hash_hex() | String | Returns the canonical digest as lowercase hexadecimal |

### Health, metrics, and diagnostics

| Method | Returns | Meaning |
| --- | --- | --- |
| `adapter_descriptor()` | `AdapterDescriptor` | Static descriptor for configured provider |
| `adapter_status()` | `RuntimeAdapterStatus` | Active adapter descriptor and health |
| `adapter_inventory_json()` | `String` | Adapter descriptor inventory with active marker |
| `active_adapter_status_json()` | `String` | Active adapter status JSON |
| `signal_descriptor_inventory_json()` | `String` | Built-in signal descriptor inventory JSON |
| `metrics_json()` | `String` | Counter-oriented metrics JSON |
| `runtime_metrics()` | `RuntimeMetricsSnapshot` | Typed counters and fixed-bucket latency snapshot |
| `export_metrics(exporter)` | `String` | Formats a typed snapshot through a caller-provided exporter |
| `metrics_prometheus()` | `String` | Formats current metrics using the built-in Prometheus exporter |
| `health_seq()` | `u64` | Monotonic health-change sequence |
| `health_json()` | `String` | Operational health JSON |
| `last_events()` | `&[RawEvent]` | Last processed raw event batch |
| `current_quality_flags_bits()` | `u32` | Current runtime quality bitset |
| `with_max_events_per_poll(max)` | `Engine` | Enables or disables an optional per-poll drain limit |
| `with_ingress_policy(policy)` | `Engine` | Selects legacy-drop or fail-closed overload behavior |
| `ingress_policy()` | `IngressPolicy` | Returns the configured overload behavior |
| `with_clock(clock)` | `Engine` | Injects a custom supervision clock without changing engine type parameters |
| `with_circuit_breaker(failure_threshold, cooldown_ms)` | `Engine` | Enables or disables adapter poll circuit breaking |

## Deterministic Fault Injection and State Validation

RuntimeFaultPlan is an opt-in replay and recovery harness. An empty plan is
the default, and the runtime never reads a plan from environment variables or
market-data input. Hosts install it with Engine::with_fault_plan or
Engine::set_fault_plan. This makes failure testing explicit and prevents a
production adapter from accidentally entering a synthetic failure mode.

Poll numbers start at one. Multiple actions may be attached to one poll and
are applied in insertion order. A reconnect storm is represented by placing
AdapterPollFailure on consecutive poll numbers. The schedule is deterministic:
the same plan and same adapter batch produce the same injected behavior without
sleeping, random seeds, or network access.

| Fault | Runtime behavior |
| --- | --- |
| AdapterPollFailure | Returns a deterministic adapter error before the adapter is called |
| DuplicateEvents | Appends a copy of the drained adapter batch |
| OutOfOrderEvents | Reverses the batch and raises OUT_OF_ORDER |
| DropEvents | Removes a bounded suffix and raises ADAPTER_DEGRADED |
| QueueSaturation | Truncates the synthetic queue and records dropped events |
| SequenceGap | Raises SEQUENCE_GAP without rewriting provider sequence values |
| StaleTimestamp | Raises STALE_FEED without waiting for a real timeout |
| PersistenceFailure | Returns an I/O error before the first event mutates state |

Plan construction rejects poll zero, zero drop counts, zero sequence advances,
and zero stale ages. RuntimeFaultReport records plan polls, actions, injected
poll failures, duplicated events, dropped events, queue saturation,
persistence failures, and quality flags. Replacing a plan resets its report
and its poll cursor.

~~~rust
let plan = RuntimeFaultPlan::new()
    .with_fault(1, RuntimeFault::DuplicateEvents)?;
let mut engine = Engine::new(config, adapter, signal).with_fault_plan(plan);
engine.start()?;
engine.subscribe(symbol, 10)?;
let processed = engine.poll_once(DataQualityFlags::NONE)?;
assert_eq!(processed, 2);
~~~

RuntimeStateHash validates canonical replay state at an explicit boundary. The
engine sorts symbols and external sequence maps before hashing, encodes lengths
and numbers explicitly, and includes readiness, quality, counters, books,
canonical analytics, session candles, signals, explanations, and the last
normalized event batch. It excludes the runtime clock, latency metrics,
adapter identity, persistence queues, audit fingerprints, and fault-plan
counters because those operational observations can legitimately differ between
equivalent live and replay executions.

The digest is SHA-256 and can be read as raw bytes or lowercase hexadecimal.
RUNTIME_STATE_HASH_SCHEMA_VERSION is part of the canonical input and must be
stored with any fixture, checkpoint report, or replay evidence. A schema
version change requires an explicit comparison migration; old digest strings
must not be silently compared to a new encoding.

Hashing is a control-plane operation. It walks current state and may allocate
temporary sorted symbol storage, so it is not performed after every event.
Hosts should choose poll, checkpoint, or recovery boundaries and record the WAL
cursor, fault report, and hash schema with the resulting digest.

## Lifecycle Rules

1. Build the engine.
2. Optionally attach persistence.
3. Call `start()`.
4. Keep the engine in `Synchronizing` while the adapter or bridge establishes
   its authoritative snapshot and sequence continuity.
5. Call `mark_market_data_ready()` only after that barrier succeeds.
6. Use either adapter polling or external ingest.
7. Read snapshots, health, and metrics.
8. Call `stop()` when done.

Important rules:

- `subscribe`, `unsubscribe`, `poll_once`, and external-ingest calls require a
  started engine.
- `start()` does not imply market-data readiness. Use `readiness()` and require
  `RuntimeReadiness::MarketDataReady` for safety-sensitive consumers.
- `begin_recovery()` marks a recovery boundary without mutating books or
  analytics. Call `mark_market_data_ready()` only after the snapshot and all
  buffered increments have been validated.
- Quality flags demote `Synchronizing` or `MarketDataReady` to `Degraded`.
  `mark_market_data_ready()` rejects while quality flags remain active.
- `fail_closed()` leaves the engine unable to poll or ingest until a new
  `start()` call establishes a fresh synchronization cycle.
- Snapshot getters return `None` until enough data has been observed for the
  requested symbol.
- `reset_symbol_session` clears session analytics without removing the symbol
  from runtime tracking.

## Snapshot Semantics

- `book_snapshot` appears only after book updates have been seen.
- `derived_analytics_snapshot`, `session_candle_snapshot`, and
  `interval_candle_snapshot` are additive APIs and do not alter the older
  `analytics_snapshot` contract.
- Snapshot getters are side-effect free and return cloned state suitable for
  callers to retain.

## Health and Metrics Contracts

- `health_json()` is the user-facing operational snapshot.
- `metrics_json()` is the counter-focused operational snapshot. It keeps the
  existing flat adapter counters and also includes an additive `adapters` array
  with low-cardinality descriptor and health metadata for dashboards.
- `adapter_inventory_json()` is the build/provider catalog used by dashboards,
  bindings, and CLIs before attempting provider-specific configuration.
- `active_adapter_status_json()` combines static descriptor fields with current
  adapter health, typed operational status, `health_seq`, and circuit-breaker
  state.
- `signal_descriptor_inventory_json()` is the built-in signal catalog used by
  dashboards, config tools, and binding discovery helpers.
- `signal_explanation_json(symbol)` is the latest per-symbol signal
  explanation cache for audit and dashboard paths.
- `signal_metrics_json()` is the aggregate signal diagnostics summary for
  dashboards and bindings.
- JSON field names are treated as stable once published.
- New fields are added additively rather than replacing existing fields.
- Aggregate fields such as `adapter_total_count`, `adapter_healthy_count`, and
  `runtime_health_status` summarize runtime health without replacing the
  adapter-specific fields.
- `runtime_readiness` is an additive stable identifier for
  `RuntimeReadiness`; it is independent from `runtime_health_status` and
  should be used as the market-data consumer gate.
- Circuit-breaker state is exposed as additive `circuit_breaker_*` fields.
- `max_events_per_poll` and `backpressure_dropped_events` are included when
  inspecting runtime health/metrics payloads.
- `IngressPolicy::LegacyDrop` preserves the existing partial-processing behavior;
  use `IngressPolicy::FailClosed` when a partial batch cannot be trusted.

### Typed latency metrics and exporters

`RuntimeMetricsSnapshot` is the typed, allocation-free-to-record counterpart to
the existing JSON diagnostics. The runtime records four bounded values while it
is doing normal work: poll attempts, poll failures, normalized events processed,
and events rejected by the configured ingress limit. It also records two
latency histograms: the duration of each adapter `poll()` call and the duration
of each normalized event-processing call. A histogram observation includes a
count, a saturating nanosecond sum, a maximum, and cumulative counts for
`RUNTIME_LATENCY_BUCKETS_NS`. Observations above the final finite bound remain
visible through the implicit `+Inf` bucket and are never discarded.

The hot-path representation is intentionally fixed-size. Recording a latency
scans the nine compile-time bounds and increments one array slot; it does not
create a string, allocate a map, or attach a symbol, order, provider, or
sequence identifier. This makes the metrics suitable for operational visibility
without turning high-cardinality market data into an unbounded time-series
problem. The snapshot and exporter methods are control-plane operations and may
allocate while constructing their return values.

| Item | Meaning |
| --- | --- |
| `RuntimeMetricsSnapshot::polls` | Number of calls that entered adapter polling |
| `RuntimeMetricsSnapshot::poll_errors` | Poll failures and circuit-open poll rejections |
| `RuntimeMetricsSnapshot::processed_events` | Runtime-wide normalized events processed so far |
| `RuntimeMetricsSnapshot::backpressure_dropped_events` | Events rejected by the configured per-poll ingress limit |
| `RuntimeMetricsSnapshot::event_processing_latency` | Histogram for normalized event processing |
| `RuntimeMetricsSnapshot::poll_latency` | Histogram for adapter polling |
| `RuntimeLatencyHistogramSnapshot::count` | Total observations, including values above the final finite bound |
| `RuntimeLatencyHistogramSnapshot::sum_ns` | Saturating sum in nanoseconds for coarse average calculations |
| `RuntimeLatencyHistogramSnapshot::max_ns` | Largest observed latency in nanoseconds |
| `RuntimeLatencyHistogramSnapshot::buckets` | Cumulative counts in the order of `RUNTIME_LATENCY_BUCKETS_NS` |

`Engine::runtime_metrics()` returns a copy of the current snapshot. Use it when
an in-process monitor wants typed values or when a custom exporter needs to
apply its own naming, transport, or aggregation rules. Implement
`RuntimeMetricsExporter` when the monitoring system is not Prometheus; the
trait receives one stable snapshot and returns the backend representation.
`Engine::metrics_prometheus()` is the convenience path for a scrape endpoint or
an existing Prometheus bridge. The built-in exporter emits counters and
cumulative histograms with fixed metric names. The only label is the required
numeric `le` label on histogram buckets, so callers must add deployment identity
outside the runtime if their monitoring system needs instance or environment
dimensions.

The metrics are process-local cumulative observations. They are not a durable
checkpoint, a replay input, or a trading signal. Resetting an engine resets its
metrics, while a long-running host should treat the counters as monotonic until
engine replacement and let the monitoring backend calculate rates and
percentiles from successive scrapes. A zero count means no observation has yet
been made; it does not mean that latency is zero.

### Active adapter operational fields

The status object and each `metrics_json().adapters[]` entry retain the original
descriptor/health fields and add this stable structured surface:

| Field | Meaning |
| --- | --- |
| `mode` | `mock`, `live`, `replay`, `bridge`, or `unknown` |
| `connection_state` | Disconnected/connecting/streaming/reconnecting/backoff/replay state |
| `endpoint_redacted` | Scheme and authority only, or `null` |
| `app_name` | Non-secret provider application name, or `null` |
| `reconnect_attempt` | Current consecutive reconnect attempt |
| `subscription_count` | Unique active symbol count |
| `subscribed_symbols` | Sorted `{venue, symbol}` records |
| `queue_depth`, `queue_capacity` | Adapter-side buffering utilization |
| `dropped_events`, `gap_count` | Loss/integrity counters |
| `stale` | Provider-specific freshness failure |
| `raw_capture_enabled`, `raw_capture_depth`, `raw_capture_capacity` | Bounded raw-message capture state |
| `last_message_age_ms`, `last_market_data_age_ms` | Optional freshness ages |

Status collection is a control-plane operation. It may clone and sort symbol
ids, but it is never executed by the event hot path. Endpoint values remove
userinfo, path, query, and fragment components to avoid exposing provider
credentials, listen keys, and private stream identifiers. Unknown fields remain
zero or `null`; hosts should use adapter descriptors to distinguish unsupported
capabilities from observed zero activity.

## Backpressure Rules

- Backpressure is disabled by default.
- Set `OF_RUNTIME_MAX_EVENTS_PER_POLL` for default engines, or call
  `with_max_events_per_poll(Some(n))` when constructing an engine directly.
- If an adapter poll drains more than the limit, the runtime processes up to the
  limit, drops the remainder from that drain, sets the `ADAPTER_DEGRADED`
  quality flag, and returns a backpressure error.
- C ABI callers receive `OF_ERR_BACKPRESSURE` for that condition.

## Circuit Breaker Rules

- Circuit breaking is disabled by default.
- Set `OF_RUNTIME_CIRCUIT_BREAKER_FAILURES` for default engines, or call
  `with_circuit_breaker(failure_threshold, cooldown_ms)` when constructing an
  engine directly.
- `OF_RUNTIME_CIRCUIT_BREAKER_COOLDOWN_MS` overrides the default 1000 ms
  cooldown for default engines.
- When consecutive adapter poll failures reach the threshold, later polls during
  the cooldown return a `circuit_open` adapter error and mark the runtime
  degraded.

## Config Loading Rules

- Preferred config shape is typed TOML/JSON with nested `adapter` and
  `adapter.credentials` sections.
- Legacy flat-key config shapes are still accepted.
- Call `load_engine_config_report_from_path` in user-facing CLIs or services if
  you want to surface compatibility warnings.
- `validate_startup_config` enforces endpoint rules, required auth env vars, and
  persistence-retention sanity before startup.

## Persistence Integration

When enabled, the runtime persists normalized events through `of_persist`.

- Persistence does not change runtime snapshot semantics.
- The runtime stores normalized `book` and `trade` streams, not provider-native
  wire payloads.
- Readback and replay consumers should use `of_persist` and `examples/replay_cli`.

### Runtime checkpoint barriers

`Engine::save_market_data_checkpoint` is the runtime coordination layer around
`of_persist::FileMarketDataCheckpointStore`. The caller supplies a versioned
opaque payload representing state it knows how to restore, such as a book and
analytics snapshot or a provider-specific sequence cache. The runtime does not
invent a universal serialization format for private analytics trackers,
provider state, or custom signal modules.

The ordering contract is:

1. If an engine-owned normalized WAL exists, the runtime sends a blocking flush
   barrier to its writer.
2. The writer drains records accepted before that barrier and synchronizes the
   active segment.
3. The runtime reads the writer's last synchronized WAL sequence and replaces
   the request's sequence anchor with that value.
4. `FileMarketDataCheckpointStore` writes a checkpoint frame to a temporary
   path, optionally synchronizes it, and renames it into place.
5. The returned `RuntimeCheckpointReport` identifies the manifest and records
   whether the WAL flush was established.

This is conservative: a checkpoint may point to an earlier durable WAL
boundary, but it cannot claim queued or unsynchronized records are recoverable.
A checkpoint-store failure leaves the WAL intact, so recovery can use the
previous valid checkpoint and replay forward. Configure
`MarketDataCheckpointConfig::with_sync_on_save(true)` when the checkpoint must
survive a process or host failure.

The operation can block on I/O and must run outside the feed-handler hot path.
A host-owned WAL producer is rejected because `Engine` does not own its flush
lifecycle; the host must flush it and call the `of_persist` store directly.
Without a normalized WAL, the runtime preserves the caller-provided sequence
and returns `persistence_flushed: false`.

## Multi-adapter supervision

`AdapterSupervisor` is a separate synchronous orchestration component for
hosts that use more than one venue, feed, or recovery source. It is additive:
the existing `Engine<A, S>` remains the right choice for one adapter, and the
existing language bindings are unchanged. The supervisor owns boxed
`MarketDataAdapter` values, assigns each a stable `AdapterHandle`, and tags
each normalized event with that handle so the host can route it to the correct
runtime or symbol partition.

```rust,no_run
use of_adapters::MockAdapter;
use of_runtime::{
    AdapterSupervisor, AdapterSupervisorConfig, SupervisedAdapterEvent,
};

let mut supervisor = AdapterSupervisor::with_config(
    AdapterSupervisorConfig::new().with_minimum_healthy(1),
);
let primary = supervisor.add_adapter("primary", Box::new(MockAdapter::default()))?;
let backup = supervisor.add_adapter("backup", Box::new(MockAdapter::default()))?;

let health = supervisor.connect_all();
assert!(health.is_available());

let mut events: Vec<SupervisedAdapterEvent> = Vec::new();
let health = supervisor.poll_all(&mut events);
for routed in &events {
    let adapter_name = supervisor.adapter_id(routed.adapter).unwrap_or("unknown");
    // Route `routed.event` to the engine or symbol partition owned by
    // `adapter_name`. The event is moved only after this inspection.
    let _ = (adapter_name, primary, backup);
}
assert!(health.is_available());
# Ok::<(), Box<dyn std::error::Error>>(())
```

`AdapterSupervisorConfig::with_minimum_healthy` defines the readiness gate.
With two adapters and a threshold of one, one healthy adapter yields
`AdapterAggregateHealth::Degraded` and remains available; with a threshold of
two, the same condition yields `Unavailable`. `Healthy` means every registered
adapter is streaming and healthy. `Empty` means no adapter has been
registered. A connection failure is isolated to that adapter, while other
adapters are still attempted.

`poll_all` clears and reuses its caller-provided output vector and one internal
scratch event vector. An adapter that returns an error after appending a
partial batch has that partial batch discarded, because admitting an incomplete
provider batch can corrupt sequence continuity. The snapshot records the
discard count, poll error count, consecutive failures, adapter health, and
typed operational status. Diagnostics allocate when snapshots are refreshed;
the existing `Engine` ingestion path remains the latency-sensitive path.

The supervisor never sleeps in `poll_all`. By default it also does not retry,
preserving the observation-only behavior of the original supervisor. A host
that wants bounded in-process recovery can provide an
`AdapterRestartPolicy`:

```rust,no_run
use of_runtime::{
    AdapterRestartPolicy, AdapterSupervisor, ManualRuntimeClock,
};
use of_adapters::MockAdapter;

let clock = ManualRuntimeClock::new(0);
let policy = AdapterRestartPolicy::new(3, 100, 5_000).with_jitter_bps(500);
let mut supervisor = AdapterSupervisor::new()
    .with_restart_policy(policy)
    .with_clock(clock.clone());
supervisor.add_adapter("primary", Box::new(MockAdapter::default()))?;

// `connect_all` attempts every adapter once. A failed adapter gets a
// deadline; `poll_all` retries only after the host's clock reaches it.
let _ = supervisor.connect_all();
let mut events = Vec::new();
let _ = supervisor.poll_all(&mut events);
clock.advance_ns(110_000_000);
let health = supervisor.poll_all(&mut events);

// Downstream signals and execution should still require this readiness gate.
if health.is_available() {
    // Route admitted events to the appropriate engine or symbol partition.
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

`max_attempts` is a finite budget for one failure episode. Delays double from
`base_delay_ms` until `max_delay_ms`; jitter is deterministic for a given
adapter id and attempt, which separates simultaneous failures without adding
random state to replay. A successful reconnect resets the episode budget. An
exhausted adapter has no pending deadline and is reported through
`AdapterRestartStatus::restart_exhausted` and
`AdapterSupervisorSnapshot::restart_exhausted_adapters`; an outer circuit
breaker or operator can then decide whether to replace the adapter or call
`connect_all` after changing policy. The supervisor continues polling other
connected adapters and never blocks waiting for a provider.

## Optional asynchronous supervision

The `async-supervisor` Cargo feature adds Tokio only for Rust hosts that opt
into it:

```toml
[dependencies]
of_runtime = { version = "0.5", features = ["async-supervisor"] }
```

The feature wraps the existing synchronous `AdapterSupervisor` in an actor.
The actor receives bounded commands, schedules `poll_all` at a configured
interval, and publishes bounded `SupervisedAdapterEvent` values. The original
supervisor remains the owner of adapter registration, health classification,
restart budgets, partial-batch rejection, and aggregate readiness. The async
layer therefore adds scheduling and transport-facing control flow without
creating a second market-data state machine.

```rust,no_run
use of_adapters::MockAdapter;
use of_runtime::{
    AdapterSupervisor, AsyncAdapterSupervisor, AsyncAdapterSupervisorConfig,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let supervisor = AdapterSupervisor::new();
    let mut async_supervisor = AsyncAdapterSupervisor::start(
        supervisor,
        AsyncAdapterSupervisorConfig::new(1, 64, 4_096),
    )?;
    let control = async_supervisor.handle();
    control
        .add_adapter("primary", Box::new(MockAdapter::default()))
        .await?;
    let health = control.connect_all().await?;
    if !health.is_available() {
        return Err("no healthy market-data adapter".into());
    }

    // A real host normally awaits `recv_event()` in its event loop. This mock
    // adapter has no queued events, so a nonblocking receive is appropriate.
    let _ = async_supervisor.try_recv_event();

    let report = async_supervisor.shutdown().await?;
    assert!(report.final_snapshot.is_available());
    Ok(())
}
```

`AsyncAdapterSupervisorConfig::new` clamps the poll interval and both channel
capacities to at least one. The command channel is multi-producer and can be
used through cloned `AsyncAdapterSupervisorHandle` values. The event channel
is single-consumer and bounded; when it is full, the actor waits rather than
discarding events. This is the correct default for normalized market data, but
it means the host must keep receiving events. Before awaiting `shutdown`, the
host should continue draining the event receiver so the actor can finish its
current batch and observe the shutdown command. The report records polls,
delivered events, in-flight events abandoned when delivery cannot continue,
and the final synchronous supervisor snapshot.

The actor invokes the existing synchronous `MarketDataAdapter::poll` method
from a Tokio task. It does not make a blocking provider SDK asynchronous. A
blocking adapter can stall a Tokio worker and must instead isolate its SDK call
behind a dedicated thread/process adapter whose `poll` method remains bounded.
The default build, synchronous `AdapterSupervisor`, `Engine<A, S>`, C ABI, and
Python/Java bindings do not depend on Tokio.
