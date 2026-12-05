# Runtime adapter supervision

[`AdapterSupervisor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L383)
owns a fixed set of market-data adapters and polls them independently. Use it
when an application needs one host-controlled poll loop, a minimum healthy
source threshold, and observable adapter failure state. It does not combine
venue sequence spaces, synchronize books, or declare market data ready; that
remains the responsibility of the runtime/readiness boundary.

## Register and configure sources

Construct with [`AdapterSupervisor::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L404)
or [`with_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L409).
[`AdapterSupervisorConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L116)
defaults to requiring one healthy source. The builder
[`with_minimum_healthy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L136)
normalizes zero to one, preventing an empty supervisor from becoming
available; [`minimum_healthy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L146)
returns the effective threshold.

Register each boxed market-data adapter using
[`add_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L432)
with a stable nonblank unique identifier. It returns an
[`AdapterHandle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L22),
whose [`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L26)
is a diagnostic slot number. Handles remain stable because the API does not
remove registrations. Registration fails with
[`AdapterSupervisorError::EmptyId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L36)
or [`DuplicateId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L38);
[`adapter_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L477)
resolves a valid handle back to its identifier.

Reconnect is opt-in. The default
[`AdapterRestartPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L160)
has zero attempts, so supervision observes failures without reconnecting.
[`AdapterRestartPolicy::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L184)
sets attempt count and exponential delay bounds; zero delay values are clamped
to one millisecond and the maximum is raised to at least the base. Optional
[`with_jitter_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L205)
caps deterministic jitter at 10,000 basis points. The policy's
[`delay_ms_for_attempt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L240)
calculates a delay but never sleeps. Install it with
[`set_restart_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L488)
or [`with_restart_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L482);
changing policy clears pending attempts. Supply a deterministic or production
clock through [`with_clock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L505).

## Connect, poll, and interpret health

[`connect_all`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L518)
attempts every adapter even if one fails, resets the cycle counters, and
returns the aggregate snapshot. [`poll_all`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L540)
clears the caller's output vector, polls each connected adapter into scratch
storage, and appends only successful batches with their source handle. If a
poll returns an error after partially appending, that adapter's whole scratch
batch is discarded; peers still get polled. A successful reconnect begins a
new poll cycle, so it does not immediately admit events from the new session.
The supervisor computes retry deadlines; the host's repeated polling drives
the due attempt.

Per-source [`SupervisedAdapterState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L57)
is `Stopped`, `Streaming`, `Degraded`, or `Failed`. Aggregate
[`AdapterAggregateHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L84)
is `Empty`, `Healthy`, `Degraded`, or `Unavailable`; its
[`is_available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L108)
means only that the configured healthy-adapter count is met. It is not a
readiness or signal-admission verdict. Read the latest
[`AdapterSupervisorSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L308)
with [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L631).
The snapshot contains [`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L310),
aggregate counts, per-adapter [`SupervisedAdapterStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L267),
and [`AdapterRestartStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L291)
entries. Status records include lifecycle state, adapter health, operational
status, failures, poll errors, discarded events, and successfully processed
events. Restart records expose attempts, next monotonic deadline, and whether
the configured attempts are exhausted.

Use [`with_receive_latency_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L638)
to enable receive-latency telemetry before polling. Query source snapshots with
[`source_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L650)
or render their text format with
[`source_metrics_prometheus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L676).
These are operational measurements; they do not add event ordering guarantees.

## Optional Tokio actor

With the `async-supervisor` Cargo feature,
[`AsyncAdapterSupervisor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L239)
owns the synchronous supervisor on a Tokio task. Its
[`AsyncAdapterSupervisorConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L23)
sets poll interval and bounded command/event channel capacities; its
constructor clamps each zero to one. Start it with
[`AsyncAdapterSupervisor::start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L254)
inside a Tokio runtime, then obtain an
[`AsyncAdapterSupervisorHandle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L162)
using [`handle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L279).
The handle registers adapters, connects sources, and retrieves snapshots via
[`add_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L168),
[`connect_all`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L189),
and [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L220).

Consume events with [`recv_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L284)
or [`try_recv_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L289).
The bounded event queue applies backpressure rather than silently dropping
normalized events. `try_recv_event` distinguishes
[`AsyncEventPollError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L125)::[`Empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L127)
from [`Closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L129).
[`shutdown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L303)
drains and joins the actor and returns an
[`AsyncSupervisorShutdownReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L146)
with poll/event totals, abandoned in-flight events, final snapshot, and final
source telemetry. Failures are reported by
[`AsyncSupervisorError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L84),
including missing Tokio runtime, closed channels, and task failure.

[`SupervisedAdapterEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L258)
is the event envelope emitted by supervisor polling. Its [`adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L260)
identifies the registered adapter slot, and [`event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L262)
contains that source's normalized [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12).
The supervisor reports events only after the adapter poll batch is accepted; on
a failed poll it discards partial output instead of mixing an incomplete batch
with later events. The event envelope identifies the source slot, not an
exchange/provider credential or durable source identity.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`AsyncSupervisorShutdownReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L146)

| Field | Meaning |
| --- | --- |
| [`polls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L148) | Number of scheduled adapter polls completed by the actor. |
| [`events_emitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L150) | Number of events delivered to the bounded event channel. |
| [`source_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L157) | Final per-source telemetry after both staging and receiver queues are dropped. Unlike events_abandoned, source counts include unread channel entries. |
| [`events_abandoned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L152) | Number of in-flight events abandoned because delivery could not continue. |
| [`final_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs#L154) | Final synchronous supervisor snapshot at actor shutdown. |

### [`SupervisedAdapterStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L267)

| Field | Meaning |
| --- | --- |
| [`handle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L269) | Stable supervisor handle. |
| [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L271) | Host-assigned adapter identifier. |
| [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L273) | Supervisor lifecycle state. |
| [`health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L275) | Latest adapter health snapshot. |
| [`operational`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L277) | Latest typed operational status. |
| [`poll_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L281) | Total poll failures observed by this supervisor. |
| [`discarded_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L283) | Events discarded from a failed poll because partial admission is unsafe. |
| [`consecutive_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L279) | Consecutive poll failures since the last successful poll. |
| [`events_processed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L285) | Events emitted successfully by this adapter through this supervisor. |

### [`AdapterRestartStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L291)

| Field | Meaning |
| --- | --- |
| [`handle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L293) | Stable supervisor handle for the adapter. |
| [`restart_attempts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L298) | Number of one-based reconnect attempts consumed by the current failure episode.  The value is zero while no reconnect has been scheduled and remains at the last consumed attempt after the budget is exhausted. |
| [`next_restart_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L300) | Runtime-clock deadline for the next reconnect attempt. |
| [`restart_exhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L302) | True when the configured reconnect budget has been exhausted. |

### [`AdapterSupervisorSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L308)

| Field | Meaning |
| --- | --- |
| [`aggregate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L312) | Aggregate health classification. |
| [`minimum_healthy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L314) | Minimum healthy-adapter threshold used for `aggregate`. |
| [`adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L328) | Per-adapter diagnostic status in registration order. |
| [`total_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L316) | Number of registered adapters. |
| [`healthy_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L318) | Number of adapters in healthy streaming state. |
| [`degraded_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L320) | Number of adapters reporting degraded state. |
| [`failed_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L322) | Number of adapters that failed to connect. |
| [`restart_policy_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L324) | True when automatic reconnect is enabled. |
| [`restart_exhausted_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L326) | Number of adapters that exhausted their reconnect budget. |
| [`restart_statuses`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L330) | Per-adapter reconnect state in the same registration order as `adapters`. |

## See also

- [Runtime engine](runtime-engine.md) — single-adapter orchestration and
  readiness transitions.
- [Runtime observability](runtime-observability.md) — metrics and diagnostics.
- [Runtime source and instrument isolation](runtime-isolation.md) — bounded
  per-source and per-instrument state ownership.
- [Async supervisor feature](feature-index.md) — feature gate and dependency.
