# Execution and OMS Path

Execution starts from an explicit host-created order request. The execution
engine validates it, identifies the configured route, applies readiness and
risk checks, journals the accepted command, dispatches it to an execution
adapter, then folds returned events into local order state. Venue state still
requires reconciliation after uncertainty or recovery.

## Order lifecycle

```mermaid
sequenceDiagram
    participant Host
    participant Planner as Optional algorithm planner
    participant OMS as ExecutionEngine
    participant Gate as Readiness and risk
    participant Journal
    participant Adapter as ExecutionAdapter
    participant Venue
    participant Reconcile as Host reconciliation

    Host->>Planner: ParentOrder and current progress
    Planner-->>Host: ChildOrderPlan (no submission)
    Host->>OMS: OrderRequest
    OMS->>OMS: validate request and route
    OMS->>Gate: readiness, operator, route and risk checks
    Gate-->>OMS: allow or typed rejection
    OMS->>Journal: persist submit intent
    OMS->>Adapter: submit request
    Adapter->>Venue: venue command
    opt Adapter returns immediate events
        Adapter-->>OMS: canonical ExecutionEvent batch
        OMS->>Journal: record events and update order state
    end
    Venue-->>Adapter: later acknowledgement / fill / reject
    Host->>OMS: poll adapter
    OMS->>Adapter: ExecutionEngine::poll
    Adapter-->>OMS: canonical ExecutionEvent batch
    OMS->>Journal: record events and update order state
    Host->>Reconcile: compare local orders with venue snapshot
```

## Submission and reports

[`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16)
owns one execution adapter, risk checker, journal, and configured route set.
[`ExecutionEngine::submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L267)
validates [`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191),
checks the matching route and admission controls, journals the request, then
calls the adapter. The adapter may return immediate events into the caller's
buffer; it may also deliver venue reports later through
[`ExecutionEngine::poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L441).
The engine applies canonical
[`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L290)
reports to order state through its internal event application path and records
each applied report in the journal. A successful `submit` means the adapter
accepted the local dispatch call; it does not itself mean the venue accepted
the order.

The engine records the submit intent and inserts local order state before it
calls the adapter. If adapter dispatch or a later event application fails,
local state or venue state may already have changed. Treat the result as
potentially uncertain: inspect local state and journal, poll/recover adapter
reports, and reconcile with the venue before retrying. A return error is not a
transaction rollback.

The order lifecycle types and validation live in
[`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs#L1). The
execution engine does not make a venue report true: an adapter must map
provider acknowledgements and fills accurately, and recovery must compare
local state to provider truth.

## Reconciliation boundary

[`ExecutionEngine::open_order_states`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L229)
returns local nonterminal orders. Reconciliation utilities compare those
orders with a host-supplied venue snapshot and classify differences. They do
not fetch the snapshot, mutate venue orders, or authorize resumed trading. A
host chooses actions and keeps submission blocked when policy requires it.
The comparison entry points are
[`reconcile_open_orders_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L238)
and [`evaluate_reconciliation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L247).
Adapter open-order recovery is a separate operation exposed by
[`recover_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L451);
it applies recovered adapter events to local state and does not replace the
host's venue reconciliation policy.

## Algorithm boundary

[`TwapSlicePlanner::plan_due_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L57)
and other planners return child plans. They do not call the OMS. The host owns
child identifiers, admission timing, calls to
[`ExecutionEngine::submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L267),
and delivery of canonical execution events to
[`AlgoProgress::on_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L652).
This boundary keeps planning deterministic and leaves route safety, durable
order state, and venue reconciliation in the execution layer.
