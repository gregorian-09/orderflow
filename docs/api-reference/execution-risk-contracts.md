# Execution Risk Contracts

The [`of_execution_core` risk API](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L1)
passes typed market/account/route context into a pre-trade check and returns a
structured allow or reject decision. It provides contract types and a basic
deterministic gate; it does not source authoritative positions, enforce venue
entitlements, or replace an account-specific risk service.

## Request and decision

[`RiskCheck`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L150)
is the `Send + Sync` contract. Implement
[`check_new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L152),
[`check_amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L154),
and [`check_cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L156).
Each returns a [`RiskDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L49)
with [`allowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L51),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L53),
and bounded [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L55).
Construct the conventional decisions with
[`allow()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L60)
and [`reject()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L69).

[`RiskRejectReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L17)
includes [`None`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L19),
[`KillSwitch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L21),
[`AccountDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L23),
[`RouteDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L25),
[`SymbolDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L27),
[`MaxOrderQty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L29),
[`MaxOrderNotional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L31),
[`MaxOpenOrders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L33),
[`MaxOpenNotional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L35),
[`PriceBand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L37),
[`DuplicateClientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L39),
[`UnsupportedOrderType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L41),
and [`UnsupportedTimeInForce`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L43).

## Supply a risk context

[`RiskContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L112)
is supplied by orchestration and includes [`open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L114),
[`open_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L116),
[`reference_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L118),
[`duplicate_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L120),
[`account_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L122),
[`route_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L124),
[`symbol_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L126),
[`order_type_supported`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L128),
and [`tif_supported`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L130).
Its [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L133)
is fail closed for enabled account/route/symbol and order-type support: those
booleans are false. Populate it from authoritative host state before checking.

## Use the basic risk gate

[`RiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L81)
configures [`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L83),
[`max_order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L85),
[`max_order_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L87),
[`max_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L89),
[`max_open_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L91),
and [`price_band_ticks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L93).
Zero disables each numeric limit. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L96)
sets `kill_switch` to true, so construct explicit live limits before using the
gate. [`BasicRiskGate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L161)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/risk/execution_core_risk.rs#L167)
stores the limits.

For new and amended orders, the gate checks kill switch, enabled account/route/
symbol, duplicate client id, supported order type/time-in-force, open count and
open notional, then order quantity, notional, and price band. Notional uses a
saturating product of the integer quantity and submitted price units. The
price band compares absolute integer distance to the context reference price;
the host must ensure those units mean price ticks. For market orders whose
limit price is zero, this basic check sees zero price for notional and band;
hosts needing market-price exposure checks must supply a stronger risk model.
Cancel checks kill switch and enabled account/route, but intentionally does not
apply the new-order symbol, type, count, or notional gates.

```rust
use of_execution_core::{
    AccountId, BasicRiskGate, ClientOrderId, ExecutionCoreError, ExecutionSymbol,
    InstrumentId, OrderPrice, OrderQty, OrderRequest, OrderSide, OrderType,
    RiskCheck, RiskContext, RiskLimits, RouteId, StrategyId, TimeInForce, VenueId,
};

let gate = BasicRiskGate::new(RiskLimits {
    kill_switch: false,
    max_order_qty: 10,
    max_order_notional: 50_000_000,
    max_open_orders: 20,
    max_open_notional: 200_000_000,
    price_band_ticks: 1_000,
});
let context = RiskContext {
    account_enabled: true,
    route_enabled: true,
    symbol_enabled: true,
    order_type_supported: true,
    tif_supported: true,
    reference_price: OrderPrice(5_000_000),
    ..RiskContext::default()
};
let request = OrderRequest {
    client_order_id: ClientOrderId::new("client-1")?,
    account_id: AccountId::new("acct")?,
    route_id: RouteId::new("route")?,
    strategy_id: StrategyId::new("alpha")?,
    symbol: ExecutionSymbol {
        venue: VenueId::new("SIM")?,
        instrument: InstrumentId::new("ES")?,
    },
    side: OrderSide::Buy,
    order_type: OrderType::Market,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty::new(2)?,
    limit_price: OrderPrice(0),
    stop_price: OrderPrice(0),
    ts_exchange_ns: 0,
    ts_recv_ns: 10,
};
assert!(gate.check_new(&request, &context).allowed);
# Ok::<(), ExecutionCoreError>(())
```

The compact example establishes a context and limits; the order request shape
is shown in [execution order contracts](execution-order-contracts.md). The
basic gate is deterministic but only as accurate as the supplied context and
units. The execution host remains responsible for obtaining fresh positions,
tracking in-flight orders, applying policy changes atomically, and deciding
how risk failures affect order submission.
