# Runtime Observability

Runtime observability answers three related but distinct questions: whether the
adapter is connected, whether the engine has accepted market data as ready, and
how much work or latency the runtime has observed. A healthy transport does not
prove that a book is synchronized or safe for consumers.

## Choose a view

| Need | API |
| --- | --- |
| Inspect active adapter and declared capabilities | [`Engine::adapter_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1217) or [`Engine::adapter_descriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1212) |
| Read operator health | [`Engine::health_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1513) |
| Read runtime counters as JSON | [`Engine::metrics_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1334) |
| Export typed counters and histograms | [`Engine::runtime_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1419), [`Engine::metrics_prometheus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1432), or [`Engine::export_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1427) |
| Inspect per-source queues, losses, readiness, and latency | [`Engine::source_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/engine.rs#L26) or [`AdapterSupervisor::source_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L650) |
| Compare replay state across runs | [`Engine::state_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1443) or [`Engine::state_hash_hex`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1503) |
| Inspect the last batch or active quality bits | [`Engine::last_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1584) and [`Engine::current_quality_flags_bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1634) |

## Adapter status and runtime health

[`Engine::adapter_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1217)
returns a typed [`RuntimeAdapterStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L192).
Its [`descriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L194)
describes the configured provider and compiled capabilities;
[`health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L196)
is the adapter's connection/quality report; and
[`operational`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L198)
contains connection, queue, freshness, and redacted endpoint details.
[`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L200)
identifies the runtime health update observed, while
[`started`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L202) and
[`circuit_breaker_open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L204)
report runtime lifecycle and admission protection.

The underlying [`AdapterHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L21)
contains `connected`, `degraded`, `last_error`, and `protocol_info`.
[`AdapterOperationalStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L107)
adds an adapter-owned snapshot. An adapter may leave fields unknown; the Engine
fills a few defaults from configuration and health in
[`resolved_adapter_operational_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1229).
Endpoint details follow the adapter contract's redaction rules.

[`Engine::health_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1513)
and [`Engine::metrics_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1334)
are compact diagnostic payloads. Both report `runtime_health_status` separately
from `runtime_readiness`. Health is `disconnected` when the Engine is stopped
or the adapter is disconnected; it is `degraded` for adapter degradation,
external-feed reconnecting, an open circuit breaker, active quality flags, or
degraded market-data persistence; otherwise it is `healthy`. Readiness comes
from the runtime readiness state machine. Treat these JSON payloads as
diagnostic output, not typed Rust contracts: parse only the fields needed and
tolerate added fields as the payload evolves.

[`Engine::health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1508)
returns a monotonic health-change sequence. It helps detect a changed health
observation; it is not a market-data event sequence.

## Runtime counters and latency histograms

[`Engine::runtime_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1419)
returns a copyable [`RuntimeMetricsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L54).
Its [`polls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L56),
[`poll_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L58),
[`processed_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L60),
and [`backpressure_dropped_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L62)
fields are cumulative counters. Its
[`event_processing_latency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L64)
and [`poll_latency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L66)
fields are [`RuntimeLatencyHistogramSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L29)
values.

Each histogram has [`count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L31),
[`sum_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L33),
[`max_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L35), and
cumulative [`buckets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L37).
The fixed nanosecond bounds are
[`RUNTIME_LATENCY_BUCKETS_NS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L14);
the implicit `+Inf` bucket equals `count`. Observations above the largest
finite bound still contribute to `count`, `sum_ns`, and `max_ns`.

Implement [`RuntimeMetricsExporter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L70)
to render a snapshot for another monitoring system, or use the built-in
[`PrometheusTextExporter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs#L77).
[`Engine::metrics_prometheus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1432)
uses that exporter. Built-in series have no dynamic symbol, order, or provider
labels, keeping cardinality bounded.

```rust
let snapshot = engine.runtime_metrics();
println!("processed events: {}", snapshot.processed_events);
println!("Prometheus metrics:\n{}", snapshot.prometheus_text());
```

## Per-source queue, recovery, and stage telemetry

Source telemetry adds diagnostics without changing legacy metrics output. An
Engine reports its one source slot through
[`Engine::source_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/engine.rs#L26);
a synchronous or asynchronous supervisor reports a sample per registered
adapter slot through
[`AdapterSupervisor::source_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L650).
Both export with [`source_metrics_prometheus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/export.rs#L19).
Labels contain only fixed owner/stage/readiness values and numeric source slot;
they omit host adapter IDs, endpoints, symbols, errors, and sequence IDs.

[`RuntimeSourceMetricsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L148)
is the owned per-source sample. Its
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L150),
[`source_slot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L152),
and [`readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L154)
identify the source and readiness reported by its owner. Event and poll
accounting is represented by
[`event_attempts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L156),
[`event_successes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L158),
[`event_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L160),
[`discarded_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L162),
and [`poll_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L164).
An error can follow partial Engine mutation; success alone does not prove
persistence or a valid book.

Queue observations separate runtime
[`batch_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L166)
and [`batch_queue_peak`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L168)
from adapter-reported
[`adapter_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L170),
[`adapter_queue_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L172),
[`adapter_dropped_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L174),
[`adapter_gap_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L176),
and [`adapter_stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L178).
Provider counters can reset on reconnect and are exported as gauges. Async
actors additionally populate
[`async_queue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L180),
a [`RuntimeAsyncQueueSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L124).
Its [`channel_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L126)
counts shared-channel entries, while
[`outstanding`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L130)
also includes the actor's staged unsent suffix. Capacity is shared among
registered sources rather than reserved per source.

Recovery counts are
[`recoveries_started`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L182),
[`recoveries_completed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L184),
and [`recoveries_cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L186).
[`active_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L188)
and [`recovery_age_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L190)
describe an active recovery when timing is available. Receive-to-ingest timing
is opt-in through
[`Engine::with_receive_latency_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/engine.rs#L16).
Enable it only when event receive timestamps and the runtime clock share a time
origin and nanosecond scale. The snapshot records
[`receive_timing_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L192),
[`receive_timing_unavailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L194),
and [`invalid_timing_observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L196),
so missing or incompatible timestamps are not fabricated as zero latency.

Latency dimensions use the non-exhaustive
[`RuntimeLatencyStage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L32):
`AdapterPoll`, `IngressQueue`, `ReceiveToIngest`, `EventProcessing`,
`MarketDataRecovery`, `TransportRecovery`, and `AsyncQueue`. Their measured
boundaries are documented on the corresponding enum variants. Retrieve a
fixed-bound histogram with
[`RuntimeSourceMetricsSnapshot::histogram`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L201).
The [`RuntimeSourceReadiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L86)
variants deliberately distinguish `TransportReady` from `MarketDataReady`:
connectivity does not prove that initial synchronization or a recovery barrier
has completed.

```rust
let source = engine.source_metrics();
let processing = source.histogram(RuntimeLatencyStage::EventProcessing);
println!("events attempted: {}", source.event_attempts);
println!("processing samples: {}", processing.count);
println!("source metrics:\n{}", engine.source_metrics_prometheus());
```

## Replay state hashes and recent events

[`Engine::state_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1443)
computes a deterministic digest over canonical replay state, including
readiness, quality, event counters, sequence continuity, books, analytics,
signals, explanations, and the last normalized event batch. It excludes clocks,
latency metrics, adapter identity, and persistence queues. The returned
[`RuntimeStateHash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L165)
contains 32 digest bytes and exposes
[`as_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L174),
[`to_hex`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L179), and
[`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L169).
The schema version identifies canonical encoding and can change when that
encoding changes. Use the digest to compare replay states or detect state
divergence; it is not an authenticated integrity proof or readiness
certificate.

[`Engine::last_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1584)
borrows the batch processed in the most recent poll or ingest cycle. The slice
is tied to the Engine borrow and is replaced by later processing. Clone events
while the borrow is valid if an independent copy is needed. Current quality
flags are exposed as raw bits by
[`Engine::current_quality_flags_bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1634);
interpret them through the quality flag definitions rather than treating a
nonzero value as a detailed explanation.

### Source attribution and deterministic fault injection

[`RuntimeSourceKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L13)
labels the runtime owner boundary: [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L15)
or [`Supervisor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L17).
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L21)
returns the fixed exporter label. This is an instrumentation dimension, not a
provider or venue identifier.

For deterministic fault-path evaluation,
[`RuntimeFault`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L22)
injects adapter poll failure, duplicate/out-of-order/drop events, queue
saturation, sequence gaps, stale timestamps, or persistence failure at a poll
boundary. Parameterized faults carry explicit counts, capacities, sequence
advances, or nanosecond ages. [`RuntimeFaultPlanError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L56)
rejects a zero poll number or zero-valued parameter before changing the plan.
[`RuntimeFaultPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L84)
is built with [`with_fault`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L98),
and inspected with [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L109)
and [`scheduled_poll_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L114).
Poll numbers begin at one; multiple faults on one poll run in insertion order.

[`RuntimeFaultReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L144)
counts [`polls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L146),
[`faults_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L148),
[`poll_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L150),
[`duplicated_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L152),
[`dropped_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L154),
[`queue_saturations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L156),
[`persistence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L158),
and aggregated [`quality_flags_bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L160).
Fault injection is a local verification tool, not a substitute for testing the
provider's real recovery path or certifying venue behavior.

### Replay hash schema version

[`RUNTIME_STATE_HASH_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L17) identifies the canonical state-hash input schema used for deterministic replay comparisons. Persist this version alongside a hash; equal hash bytes from different schema versions are not evidence that the same state fields were included.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`RuntimeAsyncQueueSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L124)

| Field | Meaning |
| --- | --- |
| [`channel_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L128) | Configured shared channel capacity, or `None` outside an async actor. |
| [`peak_outstanding`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L132) | Largest outstanding count observed for this source. |
| [`received_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L134) | Entries actually returned to the consumer. |
| [`abandoned_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/source_metrics/contracts.rs#L136) | Staged or channel entries dropped without consumer receipt, including shutdown. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`RuntimeFault`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L22)

| Variant field | Meaning |
| --- | --- |
| [`DropEvents.count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L32) | Maximum number of events to remove. |
| [`QueueSaturation.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L37) | Maximum number of events allowed through the synthetic queue. |
| [`StaleTimestamp.age_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L47) | Synthetic age recorded in the fault report, in nanoseconds. |
| [`SequenceGap.advance_by`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs#L42) | Synthetic sequence advance used in the fault report. |

## See also

- [Runtime Engine and Market-Data Ingestion](runtime-engine.md) for lifecycle,
  readiness, polling, and ingestion.
- [Runtime Source and Instrument Isolation](runtime-isolation.md) for scoped
  state ownership and isolated ingress.
- [Runtime WAL and Market-Data Checkpoints](runtime-persistence.md) for
  persistence health and durability boundaries.
- [Adapter Configuration and Discovery](adapter-configuration-and-discovery.md)
  for capability descriptors and feature availability.
