# Submit and Reconcile an Order

An OMS submission passes a canonical request through route lookup, readiness
admission, risk checks, journaling, and an execution adapter. Start with the
[`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16)
and its [`submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L267)
operation. It requires a started engine and a configured route matching the
request's route, account, and symbol.

## Build a request and submit it

The request contract is
[`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191).
Its [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L211)
must be positive; limit and stop prices are required for order types that use
them. The integer price and quantity scales follow the host's instrument
convention.

```rust
use of_execution::{
    simulated_engine_with_routes, ExecutionEventBuffer, RouteConfig,
};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty, OrderRequest,
    OrderSide, OrderType, RiskLimits, RouteId, StrategyId, TimeInForce,
};

fn submit_demo() -> Result<(), Box<dyn std::error::Error>> {
    let account_id = AccountId::new("account-1")?;
    let route_id = RouteId::new("sim-route")?;
    let symbol = ExecutionSymbol::new("SIM", "ES")?;
    let route = RouteConfig {
        route_id,
        account_id,
        symbol,
        enabled: true,
        risk_limits: RiskLimits {
            kill_switch: false,
            ..RiskLimits::default()
        },
    };
    let mut engine = simulated_engine_with_routes(vec![route]);
    engine.start()?;

    let request = OrderRequest {
        client_order_id: ClientOrderId::new("order-1")?,
        account_id,
        route_id,
        strategy_id: StrategyId::new("manual")?,
        symbol,
        side: OrderSide::Buy,
        order_type: OrderType::Limit,
        time_in_force: TimeInForce::Day,
        quantity: OrderQty::new(2)?,
        limit_price: OrderPrice::new(5_000)?,
        stop_price: OrderPrice::default(),
        ts_exchange_ns: 0,
        ts_recv_ns: 1_000_000_000,
    };
    let mut events = ExecutionEventBuffer::with_capacity(8);
    engine.submit(request, &mut events)?;

    for event in events.as_slice() {
        println!("{:?} {:?}", event.exec_type, event.order_status);
    }
    Ok(())
}
```

The demo uses
[`simulated_engine_with_routes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L230)
to illustrate the API locally. Its adapter emits simulated acknowledgements
and fills; it does not model venue queue priority or establish real exchange
behavior. A production host supplies its own adapter, risk check, journal,
route limits, and readiness evidence to
[`ExecutionEngine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L38).
[`ExecutionEventBuffer::with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L67)
sets the caller-owned bound, and
[`ExecutionEventBuffer::as_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L93)
exposes buffered reports; a full buffer returns an error, so size it for the
adapter's event burst and drain it promptly.

The request's identity and execution fields are declared individually on
[`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191),
including [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L193),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L195),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L197),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L201),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L203),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L205),
and [`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L207).
The [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L211),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L213),
and [`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L215)
fields follow the selected order type's validation rules.
The configured route is a
[`RouteConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L307);
its [`enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L317)
flag and [`risk_limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L319)
are part of route admission. The default
[`RiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L81)
sets [`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L83)
to true, so the local demo explicitly disables that route-level switch. A
production host must set limits from its own risk policy.

## Reconcile after reconnect or recovery

Reconciliation compares local open-order state with a venue snapshot supplied
by the host. Obtain local orders with
[`open_order_states`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L229),
then compare them with venue orders using
[`reconcile_open_orders_detailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L268).
The returned [`VenueReconciliationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L94)
classifies matched, local-only, venue-only, and mismatched orders. Evaluate
that report with
[`evaluate_reconciliation_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L309)
and a host-selected
[`ReconciliationPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L142).

These functions compare supplied snapshots; they do not contact a venue,
mutate the OMS, or decide that trading may resume. The host must fetch
authoritative venue state, apply required cancels or local restatements through
its recovery workflow, and keep submissions blocked when the policy requests
it. Continue to [Plan and Submit an Algorithm Child Order](plan-and-submit-an-algorithm-child-order.md)
for parent-order workflows.
