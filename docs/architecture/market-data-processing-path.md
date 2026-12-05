# Market-Data Processing Path

Market data enters through a provider adapter or an explicit host-ingest call.
The runtime owns polling, subscription state, per-symbol books and analytics,
signal evaluation, quality propagation, and configured persistence. Provider
wire formats stop at the adapter boundary.

## Event path

```mermaid
sequenceDiagram
    participant Venue as Venue feed
    participant Adapter as MarketDataAdapter
    participant Runtime as Engine
    participant Book as Per-symbol book state
    participant Core as AnalyticsAccumulator
    participant Signal as SignalModule
    participant Store as Persistence

    Venue-->>Adapter: wire message (transport-specific)
    Adapter->>Adapter: decode, validate sequence, normalize
    Runtime->>Adapter: poll from Engine::poll_once
    Adapter-->>Runtime: append ready RawEvent batch
    loop Each accepted event, in adapter order
        alt RawEvent::Book
            Runtime->>Book: apply update and feed book trackers
            Runtime->>Store: enqueue configured normalized WAL record
        else RawEvent::Trade
            Runtime->>Core: update analytics
            Runtime->>Signal: evaluate analytics and quality
            Signal-->>Runtime: SignalSnapshot
            Runtime->>Store: enqueue configured normalized WAL record
        end
    end
```

The adapter contract is
[`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49).
Its [`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L57)
appends normalized [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12)
values; it does not mutate runtime books or analytics. Events are either
[`RawEvent::Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L14)
carrying [`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42), or
[`RawEvent::Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L16)
carrying [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93).

## Runtime admission and application

[`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95)
polls the adapter and drains the returned batch through event processing. An
adapter error discards the batch, updates health, and contributes to circuit
breaker state. Backpressure policy may discard excess events or fail the
runtime closed. Event processing is **not** a batch transaction: an error on
a later event can follow earlier successfully applied events. The source
documents that guarantee on
[`poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L91).

For each accepted event,
[`Engine::process_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1706)
performs quality/readiness checks before
[`Engine::process_event_inner`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1791)
updates domain state. A book event mutates the per-symbol book and feeds book
trackers. A trade event reaches
[`AnalyticsAccumulator::on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L71)
or the checkpoint-aware equivalent, then evaluates the configured signal and
updates the per-symbol signal snapshot. Signal evaluation is on the trade
path; book updates alone do not run the signal callback.

The optional [`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21)
is a separate JSONL path. Its append result is ignored by the current runtime
integration, so its write errors do not fail event application. The configured
normalized WAL has an explicit failure policy: the runtime enqueues a record
after applying the corresponding book or trade state, and that policy may mark
health degraded, switch to memory-only, stop market-data processing, or fail
closed. These are different persistence contracts and should be monitored
through the configured store's health interface.

## Signals are downstream observations

The runtime calls the configured signal through its analytics callback and
stores the result. It does not translate that result into an order. A host may
read [`Engine::analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L768)
and [`Engine::signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1192),
then apply its own strategy and risk policy. The separate decision to submit
belongs to the [execution path](execution-and-oms-path.md).

## Direct host ingestion

When the host already owns transport, it may call
[`Engine::ingest_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L707)
or the corresponding book-ingest method. This follows event application and
quality rules but skips adapter polling. The host must preserve source
sequence, timestamp, symbol, and quality semantics; an ingested event is not
proof that the external feed was continuous.
