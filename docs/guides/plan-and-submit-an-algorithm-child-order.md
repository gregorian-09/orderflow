# Plan and Submit an Algorithm Child Order

An execution algorithm plans child orders from a parent target and current
progress. It does not submit to a venue: the host retains order identifiers,
OMS submission, risk admission, acknowledgement handling, and fill
reconciliation.

## Define a parent and plan a due slice

[`ParentOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L238)
captures the target, route, schedule, and clip bounds. Construct it with
[`ParentOrder::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L269),
which validates the time window, quantity, order shape, and clip bounds. The
[`TwapSlicePlanner`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L16)
uses caller-provided time and
[`TwapSlicePlanner::plan_due_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L57)
returns either one due plan or `None` when no additional quantity is due.

```rust
use of_execution_algos::{
    AlgoProgress, ChildOrderId, ParentOrder, ParentOrderId, TwapSlicePlanner,
};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty, OrderSide,
    OrderType, RouteId, StrategyId, TimeInForce,
};

fn plan_one_slice() -> Result<(), Box<dyn std::error::Error>> {
    let parent = ParentOrder::new(
        ParentOrderId::new("parent-1")?,
        AccountId::new("account-1")?,
        RouteId::new("route-1")?,
        StrategyId::new("twap")?,
        ExecutionSymbol::new("SIM", "ES")?,
        OrderSide::Buy,
        OrderType::Limit,
        TimeInForce::Day,
        OrderQty::new(10)?,
        OrderPrice::new(5_000)?,
        OrderPrice::default(),
        1_000,
        11_000,
        OrderQty::new(1)?,
        OrderQty::new(4)?,
        10_000,
    )?;
    let progress = AlgoProgress::new(parent.id(), parent.total_qty());
    let planner = TwapSlicePlanner::try_new(2_000)?;
    let plan = planner.plan_due_slice(
        &parent,
        progress,
        1_000,
        ChildOrderId::new("child-1")?,
        ClientOrderId::new("client-1")?,
        1_000,
    )?;

    if let Some(plan) = plan {
        println!("planned quantity={}", plan.request().quantity.0);
    }
    Ok(())
}
```

The parent schedule and target are read through
[`ParentOrder::start_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L384),
[`ParentOrder::end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L389),
and [`ParentOrder::total_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L369).
The resulting [`ChildOrderPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L498)
contains a canonical
[`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191),
available through [`ChildOrderPlan::request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L547).
The [`due_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L553)
field records the planned release time. The host decides when it is safe to
submit and uses the request's own
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L193)
for OMS idempotency and tracking.

## Submit through the OMS and fold reports into progress

After host policy approves a plan, pass its request to
[`ExecutionEngine::submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L267)
and record the accepted release with
[`AlgoProgress::on_child_released`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L637).
As canonical reports arrive, update progress through
[`AlgoProgress::on_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L652).
Progress tracks target, released, completed, and estimated open quantities; it
does not replace durable OMS order state or venue reconciliation.

The planner uses caller-provided timestamps and integer arithmetic. The host
owns the clock, child ID allocation, persistence, rescheduling after
rejection/cancel, and handling for late or duplicate reports. A planned child
is not evidence that the venue accepted or filled it. See [Submit and
Reconcile an Order](submit-and-reconcile-an-order.md) for route admission and
venue-state recovery.
