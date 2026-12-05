# Runtime Engine and Market-Data Ingestion

[`Engine<A, S>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47)
coordinates an adapter, signal module, normalized market events, per-symbol
domain state, and runtime readiness. Use it when an application needs a single
owner for polling or externally supplied market data and wants analytics and
signals to update from the same ordered event path. The runtime does not own
venue sockets or establish provider-specific sequence correctness; those
responsibilities stay with the adapter or upstream bridge.

## Construction

[`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L24)
contains runtime instance, persistence, audit, adapter, retention, and default
signal settings. [`EngineConfig::default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L50)
disables JSONL persistence, uses `data` as the data root, selects the default
adapter configuration, and sets the default signal threshold to 100.
The public fields are [`instance_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L26),
[`enable_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L28),
[`data_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L30),
[`audit_log_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L32),
[`audit_max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L34),
[`audit_max_files`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L36),
[`audit_redact_tokens`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L38),
[`data_retention_max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L40),
[`data_retention_max_age_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L42),
[`adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L44), and
[`signal_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L46).
[`Engine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L95)
accepts an already constructed adapter and signal module. The resulting engine
owns both values. [`DefaultEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L80)
is the boxed-adapter type alias used by standard integrations. The signal
module must implement [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24).

For the factory-backed path,
[`build_default_engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L2560)
validates configuration, creates the configured adapter and default delta
signal, and initializes the optional JSONL and audit stores. It returns a
[`RuntimeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L74) if
startup configuration or local initialization fails. Applications that already
have a custom adapter and signal should use `Engine::new` and configure the
needed persistence and audit owners explicitly.

```rust
use of_adapters::MarketDataAdapter;
use of_core::{DataQualityFlags, TradePrint};
use of_runtime::{Engine, EngineConfig, RuntimeError, RuntimeReadiness};
use of_signals::SignalModule;

fn create_engine<A, S>(adapter: A, signals: S) -> Engine<A, S>
where
    A: MarketDataAdapter,
    S: SignalModule,
{
    Engine::new(EngineConfig::default(), adapter, signals)
}

fn start_and_ingest<A, S>(mut engine: Engine<A, S>, trade: TradePrint)
    -> Result<(), RuntimeError>
where
    A: MarketDataAdapter,
    S: SignalModule,
{
    engine.start()?;
    // The host has already established a complete snapshot/sequence barrier.
    engine.mark_market_data_ready()?;
    debug_assert_eq!(engine.readiness(), RuntimeReadiness::MarketDataReady);
    engine.ingest_trade(trade, DataQualityFlags::NONE)?;
    engine.stop();
    Ok(())
}
```

The snippet shows the generic ownership shape and lifecycle calls; a host must
provide a valid adapter, signal implementation, and initialized
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93). A successful
`start` initially reports synchronizing, so a real feed must complete its
initial snapshot/continuity barrier before ingestion should be treated as
ready. Do not use transport connectivity as a substitute for that barrier.

## Lifecycle and readiness

[`start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L457) connects the
adapter, invalidates prepared subscription plans, revokes consumer scopes,
marks the engine started, and sets readiness to
[`RuntimeReadiness::Synchronizing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L124).
Adapter connection success does not promote market data to ready.
[`stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L485) best-effort
polls and processes events already available, then marks the runtime stopped;
its signature cannot return drain or audit errors. It does not expose an adapter
disconnect call. [`shutdown_gracefully`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L527)
adds audit markers around that stop path.

[`readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L534)
returns one of the non-exhaustive [`RuntimeReadiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L119)
states: [`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L122),
[`Synchronizing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L124),
[`MarketDataReady`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L126),
[`Recovering`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L128),
[`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L130), or
[`FailedClosed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L132).
Consumers should gate trading and other sensitive actions on
`MarketDataReady`, not merely on the adapter's
[`AdapterConnectionState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L65).
The readiness enum's [`is_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L149)
and [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L137) helpers
provide a direct check and stable diagnostics label.

Call [`begin_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L543)
when a gap, reconnect, or other recovery trigger invalidates the current
continuity claim. It revokes consumer scopes and marks the runtime recovering;
it does not fetch a snapshot or mutate the book. After the adapter/bridge has
established a complete snapshot plus continuous updates and active quality
flags have cleared, call
[`mark_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L563).
That method rejects stopped engines, poisoned checkpoint state, active quality
flags, and a failed-closed state. Call
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L603)
when the host must stop runtime polling and external ingestion until a fresh
start; it changes runtime state but does not itself disconnect the adapter.

## Subscriptions and adapter polling

[`subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L614) and
[`unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L624) apply
symbol changes through the adapter and invalidate outstanding batch plans.
For a prevalidated multi-symbol change, use
[`prepare_subscription_batch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L256)
and [`apply_subscription_batch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L298)
instead of issuing independent changes. They use
[`SubscriptionBatchPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L110)
and return a [`SubscriptionBatchReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L166).

[`poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95)
polls the adapter once, then processes returned events in their original order.
Trades and books flow through the same normalized event processing path and
update analytics, signals, health, and any configured persistence. An adapter
error discards the events it appended for that failed poll, records poll
failure, revokes consumer scopes, and contributes to the configured circuit
breaker. Event processing itself is not a transaction: an error partway through
a batch can follow earlier events that were already applied.

The optional [`with_max_events_per_poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L424)
limit controls admission from an oversized adapter batch. The
[`IngressPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L162)
default, [`LegacyDrop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L165),
processes the allowed prefix, reports backpressure, and counts the remainder as
dropped. [`FailClosed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L167)
processes no event from the
oversized batch and sets readiness to `FailedClosed`. A backpressure result is
still an error even if the legacy policy admitted a prefix; check
[`RuntimeError::is_backpressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L100)
and [`is_circuit_open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L105)
to classify those adapter errors.

The separate poll-buffer retention setting only controls reuse of an empty
event vector. [`with_poll_buffer_retention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L54),
[`set_poll_buffer_retention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L63),
[`poll_buffer_retention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L71),
and [`poll_buffer_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L79)
do not limit adapter batch size or event payload allocations. Use the explicit
ingress limit for event admission.

## External ingestion

For a bridge or externally polled source, call
[`ingest_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L707) or
[`ingest_book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L716) with a
normalized [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) or
[`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42) and current
[`DataQualityFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L43).
Both methods require a started engine. The runtime combines supplied flags with
its external-feed supervision and sequence checks before applying the event.
The example's no-flags value is [`DataQualityFlags::NONE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L47).
With [`ExternalFeedPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L182),
hosts configure the [`stale_after_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L184)
and [`enforce_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L186)
fields through
[`configure_external_feed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L658),
report reconnecting status with
[`set_external_reconnecting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L680),
and reevaluate staleness with
[`external_health_tick`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L696).

An externally supplied event uses the runtime's configured sequence checks; it
is not automatically trusted as source-validated. Source-scoped recovery APIs
have distinct validation and publication rules; see the [sequence and snapshot
recovery reference](sequence-and-snapshot-recovery.md).

## Read current state

The runtime returns owned snapshots for caller inspection. For trade-derived
state, use [`analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L768),
[`derived_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L776),
[`session_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L787),
or [`interval_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L795).
The latter's `window_ns` argument is a nanosecond duration.
[`book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L831)
returns the current materialized book if one exists; it does not imply that the
runtime's readiness barrier has been published.

These methods return `None` when the requested per-symbol state has not been
created. The detailed fields and derived-value semantics are in the [core
domain reference](core-domain-values.md) and [analytics accumulator
reference](analytics-accumulator.md). Other book-derived analytics and
execution-cost queries are documented in the [runtime analytics
reference](runtime-analytics.md).

## Errors and operational boundaries

[`RuntimeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L74)
distinguishes [`Adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L76),
[`Config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L78),
[`Io`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L80), and
[`NotStarted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L82) errors. Methods that
return `Result` can still have applied earlier events or effects before a later
failure; inspect readiness and health before resuming work. In particular,
`poll_once` preserves input order but does not promise all-or-nothing mutation
for an entire batch. `stop` and `shutdown_gracefully` are best-effort lifecycle
calls with no returned error.

[`RuntimeAdapterStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L192)
exposes [`descriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L194),
[`health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L196),
[`operational`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L198),
[`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L200),
[`started`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L202), and
[`circuit_breaker_open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L204).
Use it for supervision diagnostics, not as a replacement for the typed readiness barrier.

## Policy hooks and descriptor inventory

[`with_fault_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L153)
attaches a deterministic poll-boundary fault schedule, while
[`set_fault_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L159)
replaces it on a running engine. Inspect the configured
[`fault_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L164) and
accumulated [`fault_injection_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L169)
to understand applied faults. The engine method
[`signal_descriptor_inventory_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1279)
returns the serialized built-in/custom descriptor inventory; the free
[`signal_descriptor_inventory_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L88)
provides the same global inventory without requiring an engine instance.

The external-ingress admission behavior can be set with
[`with_ingress_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L435)
and inspected with [`ingress_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L441).
[`with_circuit_breaker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L451)
configures the consecutive-failure threshold and cooldown for adapter polling.
These are host-visible controls; they do not validate whether an upstream
provider's sequence recovery is complete.

The read-only consumer gate helper
[`readiness_signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs#L85)
returns the current readiness/signal view under one gate read. It does not
change signal state or grant permission; consumers still need to evaluate the
snapshot against the current readiness contract.

## See also

- [Market-Data Adapter Contract](../api-reference/market-data-adapter-contract.md)
- [Composable Adapter SDK](../api-reference/adapter-sdk.md)
- [Sequences, Quality, Readiness, and Recovery](../concepts/sequences-quality-readiness-recovery.md)
- [Execution and OMS Path](../architecture/execution-and-oms-path.md)
