# Ownership, Concurrency, and Failure Boundaries

The architecture keeps mutable state with the narrowest component that can
enforce its invariants. A process may host every component, but process
co-location does not merge ownership or make one subsystem's health evidence
valid for another.

## Ownership map

| State or decision | Owner | Boundary |
| --- | --- | --- |
| Provider session, wire decoder, source sequence, venue recovery | Market-data adapter | Publishes normalized [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12); runtime does not inspect provider messages. |
| Canonical symbols, book mutations, trade analytics | Core and runtime | [`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22) owns aggregation; [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47) owns per-symbol orchestration. |
| Signal interpretation | Signal module | [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24) reads runtime-supplied analytics; it does not submit orders. |
| Market-data persistence bytes and replay results | Persistence | [`MarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L14) stores records; runtime decides how to rebuild state. |
| Canonical order lifecycle | Execution core and OMS | [`OrderStateMachine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L434) applies reports; [`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16) controls routes, risk, and journaling. |
| Child-order schedule and progress | Algorithm crate plus host | [`ChildOrderPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L498) is a plan; host submits it and associates reports. |
| Foreign-language handle and memory ownership | C ABI and binding | [`of_ffi_c`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/lib.rs#L1) validates handles and buffers; language wrappers close handles. |

## Synchronous and worker boundaries

The Rust runtime exposes a host-controlled
[`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95)
boundary. It uses exclusive mutable access to process a batch; snapshot reads
borrow current state. Adapters may own sockets or internal recovery services,
but those internal mechanisms do not change the runtime's explicit poll
contract.

The execution crate also exposes
[`ConcurrentExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L328),
which places commands behind bounded worker queues. That worker is an explicit
API choice, not an implicit property of
[`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16).
Likewise, the bounded market-data WAL writer is separate from synchronous
`RollingStore` calls. Market-data WAL producers use nonblocking admission and
receive the rejected record back when record-count or payload-byte capacity is
full. Runtime policy then determines whether to mark persistence degraded,
switch to memory-only, stop market-data processing, or fail closed. The
concurrent execution command API offers blocking sends and explicit try-send
operations; its queue behavior depends on which method the host calls.

## Failure ownership

| Failure | State that may already have changed | Owner response |
| --- | --- | --- |
| Adapter returns an error after appending events | Adapter may have consumed input; runtime discards that poll's batch | Mark health degraded, record failure, and recover according to provider sequence policy. |
| Runtime event processing fails mid-batch | Earlier events may already be applied | Inspect quality and readiness; restore from a validated checkpoint/WAL when required. |
| RollingStore append fails | The event is already applied to runtime state; the current integration ignores the append error | Use the bounded WAL path and its health/failure policy when persistence must affect admission. |
| WAL append or sync fails | File may contain a complete or partial record | Stop trusting the append position; inspect integrity before reopening. |
| Execution adapter submit fails after command dispatch | The venue may have received the command even when local confirmation failed | Preserve uncertainty, use idempotency and venue reconciliation; do not blindly retry. |
| Venue snapshot disagrees with OMS | Local and venue state differ | Apply host policy, record evidence, and block submissions if required. |
| Binding receives invalid pointer/capacity | Caller memory and engine state have different owners | Return a typed ABI error; never expose native pointers beyond the documented lifetime. |

## Operational rule

No subsystem should claim evidence owned by another. Transport connected is
not book-ready; book-ready is not metadata-ready; a signal is not an order;
local submit is not venue acceptance; a successful replay read is not safe
readiness. The architecture pages describe these boundaries in the
[market-data](market-data-processing-path.md),
[execution](execution-and-oms-path.md), and
[persistence](persistence-and-recovery-boundaries.md) paths.
