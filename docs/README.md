# Orderflow Reference

Orderflow turns market events into inspectable market state, analytics, and
signals. It also provides the contracts and components for readiness, order
management, persistence, and recovery. The integrating application connects
those pieces and owns its strategy decisions, venue configuration, and final
permission to trade.

This reference follows the path from the first market event to an order and
its later review. Every section links important API symbols inline to their
source declarations or implementations.

```mermaid
flowchart LR
    FEED[Provider feed] --> ADAPTER[Market-data adapter]
    ADAPTER --> RUNTIME[Runtime]
    RUNTIME --> CORE[Books and analytics]
    CORE --> SIGNAL[Signal module]
    SIGNAL --> HOST[Integrating application]
    HOST --> READY[Readiness and risk checks]
    READY --> OMS[Execution and OMS]
    OMS --> VENUE[Execution venue]
    RUNTIME --> STORE[Persistence and replay]
    OMS --> STORE
    STORE -. reviewed evidence .-> HOST
```

The arrows show major responsibility handoffs; they do not mean every
component is automatically connected. The host controls how inputs are joined,
which signals become intents, and when readiness evidence permits an order.

## Choose a route

| If you want to… | Start here |
|---|---|
| Understand the vocabulary and system boundaries | [Concepts](concepts/README.md) — begin with [System and Data Flow](concepts/system-and-data-flow.md), then read [Symbols, Prices, Quantities, and Time](concepts/symbols-prices-quantities-time.md). |
| Implement a task in an application | [Guides](guides/README.md) — each page follows a practical task and includes code to adapt in your own IDE or application. |
| Understand which layer owns a behavior | [Architecture](architecture/README.md) — trace market data, execution, persistence, concurrency, and failure boundaries. |
| Look up a type, field, method, or exact behavior | [API Reference](api-reference/README.md) — browse contracts with inline links to source declarations and implementations. |
| Operate, recover, or assess compatibility | [Operations and Compatibility](operations-and-compatibility/README.md) — readiness, recovery, provider evidence, deployment limits, security, and migration. |
| Change or contribute to the codebase | [Contributors](contributors/README.md) — follow the codebase learning path, contribution guidance, and verification commands. |

## Concepts to know first

These topics explain what the later guides and API pages mean:

- [System and Data Flow](concepts/system-and-data-flow.md) — how events cross the workspace.
- [Symbols, Prices, Quantities, and Time](concepts/symbols-prices-quantities-time.md) — identity, integer scales, and timestamp meaning.
- [Trades, Book Updates, and Book Snapshots](concepts/trades-books-and-snapshots.md) — event and state representations.
- [Sequences, Quality Flags, Readiness, and Recovery](concepts/sequences-quality-readiness-recovery.md) — what data validity and admission evidence establish.
- [Analytics Windows and Checkpoints](concepts/analytics-windows-and-checkpoints.md) — aggregation state and restoration.
- [Signals, Orders, Reports, and Fills](concepts/signals-orders-reports-and-fills.md) — how analysis and execution remain distinct.
- [Persistence, Replay, and Evidence](concepts/persistence-replay-and-evidence.md) — what can be reconstructed and what still needs reconciliation.

## Use the reference by section

- [Guides](guides/README.md): ingest a trade, add an adapter, evaluate a signal, replay data, submit orders, and integrate a language binding.
- [Architecture](architecture/README.md): follow the market-data, OMS, persistence, ownership, and failure paths.
- [API Reference](api-reference/README.md): browse the complete public API catalog, grouped by domain and responsibility.
- [Operations and Compatibility](operations-and-compatibility/README.md): prepare startup, verify evidence, recover state, and plan upgrades.
- [Contributors](contributors/README.md): understand the source and tests, make a focused change, and choose appropriate checks.

## Rust workspace packages

Use this map to jump from a documented responsibility to its crate README. The
workspace also includes command-line and performance tools; the Python and Java
bindings are packages outside the Rust workspace.

| Package | Responsibility |
| --- | --- |
| [`of_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/README.md) | Provider-neutral market-data types, in-memory analytics, snapshots, and accumulator checkpoints |
| [`of_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/README.md) | Market-data adapter contracts, provider integrations, transports, protocol decoding, capture, and recovery components |
| [`of_runtime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/README.md) | Event orchestration, per-symbol books and analytics, signals, supervision, persistence integration, and diagnostics |
| [`of_signals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/README.md) | Signal-module contracts, built-in models, evaluation, validation, and calibration support |
| [`of_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/README.md) | Additional market-quality, liquidity, execution, and related analytics |
| [`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/README.md) | Scoped admission based on host-provided identity, recovery, metadata, and permission evidence |
| [`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/README.md) | JSONL and WAL storage, raw capture, checkpoints, bounded replay, and recovery evidence |
| [`of_persist_parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/README.md) | Parquet cold-storage export and output verification |
| [`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/README.md) | Canonical order types, lifecycle primitives, risk contracts, and WAL records |
| [`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/README.md) | Execution routing and OMS engine, risk checks, adapters, journals, recovery, and reports |
| [`of_execution_algos`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/README.md) | Parent/child execution planning and deterministic algorithm planners |
| [`of_fix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/README.md) | Transport-independent FIX framing, validation, and session primitives |
| [`of_execution_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/README.md) | Execution-adapter infrastructure, including transport-injected FIX integration components |
| [`of_ffi_c`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/README.md) | C ABI exports and the native interface used by language bindings |
| [`replay_cli`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/Cargo.toml) | Command-line replay for the supported JSONL store format |
| [`perf_harness`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/Cargo.toml) | Deterministic workload profiling and performance measurements |

For language-specific entry points, see the [Python binding](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/README.md)
and [Java binding](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/README.md) references.
