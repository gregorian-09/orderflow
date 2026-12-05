# Workspace and Crate Responsibilities

Orderflow separates canonical market data, analytics, orchestration,
execution, and language bindings into packages with explicit ownership. The
workspace membership is declared in the root
[`Cargo.toml`](https://github.com/gregorian-09/orderflow/blob/main/Cargo.toml#L1); crate roots expose or re-export each
package's public surface.

## Package map

| Package | Responsibility and source entry |
| --- | --- |
| `of_core` | Normalized symbols, trades, books, analytics state, and checkpoints; begin at [`of_core::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/lib.rs#L1). |
| `of_adapters` | Provider contracts, venue bridges, transports, protocol codecs, and recovery components; begin at [`of_adapters::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L1). |
| `of_runtime` | Adapter lifecycle, event polling, per-symbol state, signal evaluation, persistence integration, and readiness; begin at [`of_runtime::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lib.rs#L1). |
| `of_signals` | Signal contracts, built-in models, validation, and evaluation; begin at [`of_signals::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/lib.rs#L1). |
| `of_analytics` | Additional reusable analytics, independent from runtime orchestration; begin at [`of_analytics::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L1). |
| `of_readiness` | Scoped evidence and admission contracts shared by runtime and execution; begin at [`of_readiness::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs#L1). |
| `of_persist` | JSONL storage, WALs, raw capture, checkpoints, bounded reads, and replay; begin at [`of_persist::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs#L1). |
| `of_persist_parquet` | Verified columnar export from persisted data; begin at [`of_persist_parquet::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/lib.rs#L1). |
| `of_execution_core` | Canonical order contracts, state rules, risk primitives, and execution persistence records; begin at [`of_execution_core::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs#L1). |
| `of_execution` | Order routing, risk admission, adapters, journals, recovery, and reconciliation; begin at [`of_execution::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs#L1). |
| `of_execution_algos` | Parent-order progress and deterministic child-order planning; begin at [`of_execution_algos::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L1). |
| `of_fix` | Transport-independent FIX framing, session state, validation, and actions; begin at [`of_fix::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/lib.rs#L1). |
| `of_execution_adapters` | Execution venue integration components, including FIX composition; begin at [`of_execution_adapters::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/lib.rs#L1). |
| `of_ffi_c` | Opaque handles, C-compatible values, and exported C functions; begin at [`of_ffi_c::lib`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/lib.rs#L1). |

The root workspace also includes [`replay_cli`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/Cargo.toml)
and [`perf_harness`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/Cargo.toml). The Python and
Java packages live under [`bindings/python`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/README.md)
and [`bindings/java`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/README.md); both call the C ABI.

## Dependency direction

```mermaid
flowchart LR
    Adapters[of_adapters] --> Core[of_core]
    Runtime[of_runtime] --> Adapters
    Runtime --> Core
    Runtime --> Signals[of_signals]
    Runtime --> Persist[of_persist]
    Analytics[of_analytics] --> Core
    Persist --> Core
    Parquet[of_persist_parquet] --> Persist

    Exec[of_execution] --> ExecCore[of_execution_core]
    Algos[of_execution_algos] --> ExecCore
    ExecAdapters[of_execution_adapters] --> ExecCore
    ExecAdapters --> Exec
    ExecAdapters --> Fix[of_fix]
    FFI[of_ffi_c] --> Runtime
    FFI --> Exec
    Bindings[C / Python / Java] --> FFI
```

The diagram shows the primary dependency paths. A dependency edge does not
transfer ownership of another crate's state: for example,
[`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22)
owns analytics state, while
[`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47) decides when
an event reaches it.

## Two operational planes

The [market-data path](market-data-processing-path.md) produces normalized
events, analytics, signals, and persisted records. The
[execution path](execution-and-oms-path.md) validates order intent, applies
risk and route policy, dispatches commands, and reconciles reports. A signal
snapshot is not an order; an execution report does not rewrite market-data
history. The host connects the planes by deciding whether an observed signal
creates an order request.
