# Execution Order Contracts

[`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs#L1) defines
venue-neutral order values and the deterministic local order state machine.
These contracts are shared by the execution engine, venue adapters, persistence
and language bindings. They do not submit orders or establish venue behavior.
Prices and quantities are positive integer units selected by the host; the
types do not encode a tick size, currency scale, or lot size.

## Identities and numeric values

[`FixedAscii<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L29)
stores validated ASCII identifiers inline. Create one with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L50),
read it through [`as_str()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L70),
and inspect [`capacity()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L76)
or [`is_empty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L81).
The public aliases define capacities: [`ClientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L119)
40 bytes, [`VenueOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L121)
48, [`ExecutionId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L123)
48, [`AccountId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L125)
32, [`RouteId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L127)
32, [`StrategyId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L129)
32, [`VenueId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L131)
16, [`InstrumentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L133)
32, and [`ExecutionText`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L135)
128.

[`ExecutionSymbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L17)
contains [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L19)
and [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L21)
identities and is constructed with
[`ExecutionSymbol::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L30).
[`OrderQty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L41)
and [`OrderPrice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L60)
wrap signed 64-bit integers; use their respective
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L49)
and [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L68)
constructors to require a positive value. Their tuple field is public, so
structural construction can bypass that validation; call
[`OrderRequest::validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L227)
at trust boundaries.

## Submit a canonical request

[`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191)
is a `repr(C)` value with [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L193),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L195),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L197),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L199),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L201),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L203),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L205),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L207),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L209),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L211),
[`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L213),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L215),
and [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L217).
Timestamps are nanoseconds. `limit_price` and `stop_price` may be zero when
the selected order type does not use them. Validation requires positive
quantity, a positive limit price for limit/stop-limit, and a positive stop
price for stop/stop-limit; it does not enforce route, account, risk, or venue
constraints.

[`OrderSide`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L79)
is [`Buy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L81)
or [`Sell`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L83).
[`OrderType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L89)
is [`Market`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L91),
[`Limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L93),
[`Stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L95),
or [`StopLimit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L97).
[`TimeInForce`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L103)
is [`Day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L105),
[`Gtc`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L107),
[`Ioc`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L109),
[`Fok`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L111),
or [`Gtd`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L113).

[`OrderStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L119)
includes [`PendingNew`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L121),
[`New`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L123),
[`PartiallyFilled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L125),
[`Filled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L127),
[`PendingCancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L129),
[`Cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L131),
[`PendingReplace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L133),
[`Replaced`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L135),
[`Rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L137),
[`Expired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L139),
[`Suspended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L141),
and [`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L143).
The foundational [`ExecutionCoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L139)
includes [`InvalidQuantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L150),
[`InvalidPrice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L152),
and [`InvalidTransition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L154).

```rust
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, InstrumentId, OrderPrice,
    ExecutionCoreError, OrderQty, OrderRequest, OrderSide, OrderType, RouteId, StrategyId,
    TimeInForce, VenueId,
};

let request = OrderRequest {
    client_order_id: ClientOrderId::new("client-42")?,
    account_id: AccountId::new("acct-main")?,
    route_id: RouteId::new("sim-route")?,
    strategy_id: StrategyId::new("alpha")?,
    symbol: ExecutionSymbol {
        venue: VenueId::new("SIM")?,
        instrument: InstrumentId::new("ES")?,
    },
    side: OrderSide::Buy,
    order_type: OrderType::Limit,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty::new(2)?,
    limit_price: OrderPrice::new(5_000_000)?,
    stop_price: OrderPrice(0),
    ts_exchange_ns: 0,
    ts_recv_ns: 1_000,
};
request.validate()?;
# Ok::<(), ExecutionCoreError>(())
```

## Apply execution reports

[`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L290)
is a `repr(C)` normalized report. Its fields cover [`exec_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L292),
[`order_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L294),
client/original/venue/execution identities at
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L296),
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L298),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L300),
and [`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L302),
account/route/symbol at [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L304),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L306),
and [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L308),
fill and aggregate quantities at [`last_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L310),
[`last_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L312),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L314),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L316),
and [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L318),
timestamps [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L320)
and [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L322),
and diagnostics [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L324)
and [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L326).
[`ExecutionType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L159)
defines [`Ack`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L161),
[`Reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L163),
[`Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L165),
[`CancelPending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L167),
[`CancelAck`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L169),
[`CancelReject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L171),
[`ReplacePending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L173),
[`ReplaceAck`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L175),
[`ReplaceReject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L177),
[`Expire`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L179),
[`Status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L181),
[`Restated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L183),
and [`AdapterDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L185).
Convenience constructors
[`accepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L331)
and [`rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L355)
build new-order responses.

[`OrderState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L382)
is the current client-visible state, created initially by
[`pending_new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L413).
Its fields are [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L384),
[`last_accepted_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L386),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L388),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L390),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L392),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L394),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L396),
[`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L398),
[`order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L400),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L402),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L404),
[`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L406),
and [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L408).
[`OrderStateMachine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L434)
starts from a request with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L440),
exposes state via [`state()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L447),
and applies reports through [`apply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L457).
`apply` rejects invalid transitions without updating state. It rejects
non-status events after a terminal state; status reports remain applicable for
reconciliation. [`OrderStatus::is_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L148)
returns true for filled, cancelled, rejected, and expired states.

[`CancelRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L246)
and [`AmendRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L266)
carry the new client id, original accepted id, optional venue id, account,
route, symbol, and request time; amend additionally supplies replacement
quantity and limit price. These are protocol-neutral values. Venue adapters
must map them to venue requirements and the OMS must journal, risk-check,
route, and reconcile the corresponding lifecycle.

The cancel fields are [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L248),
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L250),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L252),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L254),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L256),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L258),
and [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L260).
The amend fields are [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L268),
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L270),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L272),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L274),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L276),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L278),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L280),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L282),
and [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L284).
