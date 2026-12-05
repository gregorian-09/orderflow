# System and Data Flow

Orderflow is a collection of Rust crates and language bindings that an
application composes. Its market-data path turns provider or host input into
normalized events, updates runtime state, and exposes analytics and signals.
Its execution path accepts order intent, applies route and risk rules, calls an
execution adapter, and records reports. The host owns the application policy
and connects these paths when its workflow requires both.

## Market-data path

```mermaid
flowchart TD
    Source["Provider messages or host-created events"] --> Adapter["of_adapters: transport and decoder"]
    Adapter --> Event["Normalized market-data event"]
    Event --> Runtime["of_runtime"]
    Runtime --> Book["Per-symbol book state"]
    Runtime --> Analytics["of_core analytics"]
    Runtime --> Signal["of_signals evaluation"]
    Book --> Output["Snapshots and diagnostics"]
    Analytics --> Output
    Signal --> Output
    Runtime -. optional persistence .-> Persist["of_persist"]
```

An adapter owns provider-specific connection, decoding, and source conventions.
The [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
contract hands the runtime normalized
[`RawEvent::Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L16)
or [`RawEvent::Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L14)
values. The runtime's
[`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47) applies events
to per-symbol state and can expose book and analytics snapshots. Persistence is
optional. Signals consume market state through a
[`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24) and
its quality policy.

The core layer can also be used without an adapter or runtime: an application
may construct [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93)
values and update
[`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22)
directly.
That is useful when the application already owns input and scheduling.

## Execution path

```mermaid
flowchart TD
    Actor["Strategy or operator"] --> Request["Typed order request"]
    Request --> Checks["Route, capability, and risk checks"]
    Checks --> Dispatch["Journal and execution adapter"]
    Dispatch --> Reports["Reports and order-state updates"]
    Reports --> Recovery["Recovery, reconciliation, and audit"]
```

The execution crates are separate from
[`of_runtime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lib.rs). A strategy or host may
read runtime analytics and then submit an order through
[`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs)'s
[`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16), but
the project does not implicitly turn a signal into an order. The host chooses
when to connect the two paths and what readiness, permission, and risk rules to
apply.

## Where responsibilities live

| Responsibility | Main owner | Boundary |
| --- | --- | --- |
| Provider-neutral events and analytics state | [`of_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/lib.rs) | Does not open provider connections or persist events |
| Provider protocols and adapters | [`of_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs) | Converts provider data into normalized events; provider-specific semantics stay at this boundary |
| Event orchestration | [`of_runtime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lib.rs) | Applies events to runtime-owned book, analytics, and signal state |
| Signal models | [`of_signals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/lib.rs) | Evaluates configured signal logic; does not itself submit orders |
| Persistence and recovery primitives | [`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs) | Stores and validates records; host/runtime owns state reconstruction and publication decisions |
| Readiness admission | [`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs) | Checks scoped host evidence and consumer permissions; does not verify provider truth |
| Order domain and OMS | [`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs), [`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs) | Represents, routes, checks, dispatches, and records order activity |
| FIX protocol/session building blocks | [`of_fix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/lib.rs), [`of_execution_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/lib.rs) | Provide transport-independent primitives; the host supplies transport and external operational controls |

## A useful mental model

Treat each boundary as an explicit handoff:

1. **Source to adapter:** bytes, provider SDK objects, or host-provided data.
2. **Adapter to runtime:** normalized events with source identity, sequence,
   timestamps, and any quality information available at that layer.
3. **Runtime to consumer:** current snapshots and signal outputs, which describe
   the runtime's state rather than proving that the source is complete.
4. **Host to execution:** an explicit order request after host policy and
   required admission checks.
5. **Execution back to host:** reports, journal records, and reconciliation
   state that describe what the execution layer observed.

See [Trades, Book Updates, and Book Snapshots](trades-books-and-snapshots.md)
for the event distinction, and [Signals, Orders, Reports, and Fills](signals-orders-reports-and-fills.md)
for the separation between a signal and an order.
