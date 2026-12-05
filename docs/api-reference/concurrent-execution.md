# Concurrent Execution Commands

[`ConcurrentExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L328)
owns a synchronous [`ExecutionEngine`](execution-engine-and-routes.md) on one
worker thread and accepts commands from concurrent producer threads. It
serializes adapter and journal calls; it does not make the adapter internally
concurrent or make a successful enqueue equivalent to a successful order.
Every accepted command later produces a sequenced report.

## Bound both channels

[`ConcurrentExecutionConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L17)
sets [`command_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L19),
[`report_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L21),
and [`event_buffer_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L23).
Its [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L26)
is 1,024 commands, 1,024 reports, and 64 events per command. The channels are
bounded independently. If reports are not drained, the report channel can
backpressure the worker, eventually filling the command queue.

[`ExecutionCommand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L55)
variants are [`Submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L57),
[`Cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L59),
[`Amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L61),
[`Poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L63),
[`RecoverOpenOrders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L65),
and [`Stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L67).
[`kind()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L72)
returns the corresponding [`ExecutionCommandKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L38).

## Start and submit commands

Start by calling [`ConcurrentExecutionEngine::spawn`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L341)
with a fully constructed synchronous engine and config. `spawn` starts the
adapter on the worker and returns only after startup succeeds. Get a cloneable
[`ExecutionCommandSender`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L176)
using [`command_sender()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L386).
[`send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L187)
waits for queue capacity; [`try_send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L226)
returns [`Backpressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L139)
immediately if the queue is full. Both return a local command sequence after
enqueue, not the execution result. Convenience methods
[`submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L264),
[`try_submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L273),
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L282),
[`amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L291),
[`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L300),
[`recover_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L309),
and [`stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L318)
wrap command construction and submission.

When the caller has a
[`ReadinessStamp`](readiness-admission.md),
[`send_with_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L195)
or [`try_send_with_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L234)
queues it for validation at worker dispatch. Queue insertion does not check or
reserve readiness. A stale stamp fails in the command's eventual report.

## Receive reports and stop

[`ExecutionCommandReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L124)
contains [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L126),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L128),
[`result`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L130),
and produced [`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L132).
The `Ok` result is the event count; command processing errors are carried in
the report rather than returned from `send`.

Receive with blocking [`recv_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L414),
nonblocking [`try_recv_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L429),
or timed [`recv_report_timeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L446).
The latter two use `Backpressure` to mean “no report now” or timeout. Explicit
shutdown is two steps: [`request_stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L466)
queues stop after earlier commands, then [`join`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L475)
waits for the worker. Dropping the owner attempts a nonblocking stop and joins;
drain reports during normal shutdown to keep the bounded report channel from
blocking progress.

[`ConcurrentExecutionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L137)
also distinguishes [`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L141),
[`WorkerPanic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L143),
and wrapped [`Execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L145)
errors.

```rust
use of_execution::{
    ConcurrentExecutionConfig, ConcurrentExecutionEngine, ExecutionCommand,
};

let concurrent = ConcurrentExecutionEngine::spawn(engine, ConcurrentExecutionConfig::default())?;
let sequence = concurrent.send(ExecutionCommand::Poll)?;
let report = concurrent.recv_report()?;
assert_eq!(report.sequence, sequence);
concurrent.request_stop()?;
let mut concurrent = concurrent;
concurrent.join()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The engine value in this example is the already configured adapter/risk/
journal/routes composition. Producers should retain request ownership until
`send` succeeds; after enqueue, use the sequence and report stream to correlate
completion. See [readiness admission](readiness-admission.md) for final
dispatch validation and [execution order contracts](execution-order-contracts.md)
for command payloads.
