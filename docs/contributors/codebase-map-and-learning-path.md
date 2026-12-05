# Codebase Map and Learning Path

Orderflow separates normalized market data, runtime orchestration, persistence,
signals, and execution into crates. The
[Architecture section](../architecture/README.md) explains why those boundaries
exist. This page gives a reading route through them and points to representative
test locations.

## Learn the system before learning every file

1. Read [System and Data Flow](../concepts/system-and-data-flow.md) for the
   project vocabulary and the separation between market data and execution.
2. Read [Workspace and Crate Responsibilities](../architecture/workspace-and-crate-responsibilities.md)
   for package ownership and dependency direction.
3. Follow [Market-Data Processing Path](../architecture/market-data-processing-path.md)
   and [Execution and OMS Path](../architecture/execution-and-oms-path.md).
4. Pick one public API page from the
   [API Reference](../api-reference/README.md), then trace its linked
   declaration, implementation, and tests.
5. Read the relevant guide and operations page to understand how an application
   uses the contract and what remains host-owned.

Do not try to memorize the whole workspace. Build understanding by following
one concrete event or request across each boundary.

## Market-data trace

```mermaid
flowchart LR
    W[Provider wire event] --> A[Adapter decode and normalize]
    A --> E[RawEvent]
    E --> R[Runtime poll and apply]
    R --> C[Core book and analytics]
    R --> S[Signal evaluation]
    R --> P[Optional persistence]
    C --> O[Snapshots and diagnostics]
    S --> O
```

Read the trace in this order:

1. [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
   defines the adapter lifecycle, while [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12)
   is the normalized event boundary.
2. [`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95)
   polls the adapter and applies its returned batch.
3. [`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22)
   owns per-symbol accumulator state; the runtime decides when incoming events
   reach it.
4. [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24)
   defines signal evaluation. A signal result does not itself submit an order.
5. [`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs#L1) provides storage and
   replay components. The host/runtime owns reconstruction and readiness
   publication decisions.

Use [Add a Market-Data Adapter](../guides/add-a-market-data-adapter.md) for a
complete adapter integration example, and
[Persistence and Recovery](../operations-and-compatibility/persistence-and-recovery.md)
when the question is how stored evidence becomes restored runtime state.

## Execution trace

```mermaid
flowchart LR
    H[Host strategy or operator] --> I[Order intent]
    I --> C[Canonical request]
    C --> X[Execution engine]
    X --> V[Execution adapter]
    V --> R[Venue reports]
    R --> X
    X --> H
```

Read the execution path separately from market-data processing:

1. [`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191)
   represents canonical order intent.
2. [`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16)
   owns routing and the OMS workflow.
3. [`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239)
   is the boundary for provider commands and reports.
4. The host connects signals to order intent. The runtime does not turn a
   signal snapshot into an order automatically.

Start with [Submit and Reconcile an Order](../guides/submit-and-reconcile-an-order.md),
then use the [Execution and OMS Path](../architecture/execution-and-oms-path.md)
and the [execution API references](../api-reference/README.md#execution-and-oms).

## Crate and test map

Each crate README gives a package-level orientation. The source link opens its
crate root; the test link is a representative starting point, not an exhaustive
list. Unit tests may live beside a module or in a crate's `testing` module;
integration tests live under `tests/`.

| Package | Begin with | Representative test entry |
| --- | --- | --- |
| [`of_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/lib.rs#L1) | [`owner_state.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/tests/persistence/owner_state.rs) |
| [`of_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L1) | [`tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs) |
| [`of_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L1) | [`itch_runtime_bridge.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_runtime_bridge.rs) |
| [`of_signals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/lib.rs#L1) | [`builtin_checkpoint.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/tests/persistence/builtin_checkpoint.rs) |
| [`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs#L1) | [`bounded_replay.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/tests/recovery/bounded_replay.rs) |
| [`of_persist_parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/lib.rs#L1) | [`parquet_tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/testing/parquet_tests.rs) |
| [`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs#L1) | [`admission.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/tests/gate/admission.rs) |
| [`of_runtime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lib.rs#L1) | [`poll_buffer.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/engine/poll_buffer.rs) |
| [`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs#L1) | [`execution_core_tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/testing/execution_core_tests.rs) |
| [`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs#L1) | [`oms_tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/testing/oms_tests.rs) |
| [`of_execution_algos`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L1) | [`tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/testing/tests.rs) |
| [`of_fix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/lib.rs#L1) | [`tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/testing/tests.rs) |
| [`of_execution_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/lib.rs#L1) | [`fix_tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/testing/fix_tests.rs) |
| [`of_ffi_c`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/README.md) | [`lib.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/lib.rs#L1) | [`tests.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/testing/tests.rs) |

The workspace also contains [`replay_cli`](https://github.com/gregorian-09/orderflow/blob/main/examples/replay_cli/Cargo.toml)
and [`perf_harness`](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/Cargo.toml). Python and Java
facades are in [`bindings/python`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/README.md) and
[`bindings/java`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/README.md). Their behavior ultimately
crosses the [`of_ffi_c` ABI](../api-reference/c-abi-runtime.md).

## Find the right layer

If a change seems to touch many packages, first identify the stable contract
that crosses those boundaries. A provider-specific message belongs in the
adapter; a canonical trade or book contract belongs in core; event scheduling
and state ownership belong in runtime; persistence encoding belongs in
persistence; order lifecycle belongs in execution. Bindings should expose
existing native behavior without creating a second domain implementation.

The [ownership, concurrency, and failure boundaries](../architecture/ownership-concurrency-and-failure-boundaries.md)
page is a useful check before adding a new dependency or shared abstraction.
