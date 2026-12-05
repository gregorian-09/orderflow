# FIX Order Mapping

The FIX mapping layer converts between canonical execution requests/events and
FIX application messages. It is deliberately separate from session sequencing
and transport I/O: mapping functions parse or build values, while the live
adapter journals, sends, applies session rules, and emits events. Quantity and
price scales are supplied by the host because Orderflow's integer units are
instrument/profile-defined.

## Set session identity and numeric scales

[`FixSessionConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L16)
contains [`begin_string`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L18),
[`sender_comp_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L20),
[`target_comp_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L22),
and [`heartbeat_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L24).
Build it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L33),
which validates fixed ASCII field capacity. The live adapter additionally
checks that the begin string is a supported [`FixVersion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L139).

[`FixRequestEncodeConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L164)
provides [`quantity_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L167)
and [`price_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L170).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L175);
[`with_quantity_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L183)
and [`with_price_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L193)
clamp values below one to one. The encode scale maps an integer quantity or
price into decimal FIX text by dividing by the scale. For example, canonical
`OrderQty(125)` with scale 100 becomes wire quantity `1.25`.

[`FixReportParseConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L118)
associates the parsed report with [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L120),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L122),
and [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L124),
and defines [`quantity_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L127)
and [`price_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L130).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L135) uses unit
scales; [`with_quantity_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L146)
and [`with_price_scale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L156)
clamp values below one. Parsing multiplies wire decimal values by the scale
into canonical integers. The request and report scales must match or the values
will not round-trip.

## Parse reports and map canonical events

[`parse_execution_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L22)
accepts an already parsed [`FixMessageView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L618),
report configuration, and local receive timestamp. It requires message type
`8`, required execution/status/client/order/execution identifiers and symbol,
then scales optional `LastQty`, `LastPx`, `CumQty`, `LeavesQty`, and `AvgPx`.
The returned [`FixExecutionReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L50)
contains [`exec_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L52),
[`ord_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L54),
[`cl_ord_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L56),
[`orig_cl_ord_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L58),
[`order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L60),
[`exec_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L62),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L64),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L66),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L68),
[`last_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L70),
[`last_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L72),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L74),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L76),
[`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L78),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L80),
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L82),
and [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L84).
If `Account(1)` is missing, the configured account is used. The parsed
`TransactTime` is represented as nanoseconds when available; local receive time
always comes from the caller.

[`map_execution_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L339)
converts this report into a canonical [`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L290).
It maps FIX execution and order statuses, preserves the fill quantities,
prices, IDs, timestamps, route/symbol and text, and assigns a generic
`UnsupportedOrderType` reason to a FIX rejection. That generic reason does not
preserve every venue-specific rejection code; keep the original text or a
separate audit record when venue reason fidelity is required.

[`parse_order_cancel_reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L95)
requires message type `9`, response-to, status, client IDs, and account fallback.
It returns [`FixOrderCancelReject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L89)
with [`response_to`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L91),
[`ord_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L93),
[`cl_ord_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L95),
[`orig_cl_ord_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L97),
[`order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L99),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L101),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L103),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L105),
[`cxl_rej_reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L107),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L109),
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L111),
and [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L113).
[`map_order_cancel_reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L367)
maps response-to into canonical cancel-reject or replace-reject execution type;
the event has zero fill quantities because this message is not a fill report.

Both parsers return [`FixReportParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L330)
for invalid message type, missing required fields, unsupported enum values,
invalid identifiers, malformed decimal/timestamp values, or overflow. The
mapping layer does not mutate order state; the OMS applies the resulting event
and performs sequence/idempotency checks.

## Encode order requests

[`encode_order_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L145)
converts a canonical [`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191)
to NewOrderSingle. It uses request-side scales, the caller's validated session
header and profile-formatted `TransactTime`, and emits only fields required by
the canonical order type. Unsupported order types or invalid positive
quantity/price requirements return [`FixRequestEncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L291).

Canonical [`CancelRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L246)
does not carry the original order side, so
[`FixCancelEncodeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L207)
supplies [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L209)
and [`transact_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L211).
[`encode_cancel_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L203)
builds an OrderCancelRequest and includes the account.

Canonical [`AmendRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L266)
does not carry original side, order type, or TIF. For ordinary limit/market
replace, [`FixAmendEncodeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L226)
supplies [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L228),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L230),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L232),
and [`transact_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L234) to
[`encode_amend_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L232).
Stop and stop-limit replace use the separate
[`FixStopAmendEncodeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L256)
supplies [`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L264)
and [`encode_stop_amend_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_mapping.rs#L286),
because the canonical amend has one replacement limit price and needs an
explicit stop price. These functions encode frames only; the caller remains
responsible for sequence assignment, journaling, send, and state transition.

## Worked scale example

```rust
use of_execution_adapters::fix::{FixReportParseConfig, FixRequestEncodeConfig};
use of_execution_core::{AccountId, RouteId, VenueId};

fn main() -> Result<(), Box<dyn std::error::Error>> {
let account = AccountId::new("ACC")?;
let route = RouteId::new("ROUTE")?;
let venue = VenueId::new("CME")?;
let request_scale = FixRequestEncodeConfig::new()
    .with_quantity_scale(100)
    .with_price_scale(10);
let report_scale = FixReportParseConfig::new(account, route, venue)
    .with_quantity_scale(100)
    .with_price_scale(10);
// OrderQty(125) encodes as 1.25; wire LastQty=1.25 parses back as 125.
let _ = (request_scale, report_scale);
Ok(())
}
```

The example uses [`AccountId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L125),
[`RouteId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L127),
and [`VenueId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L131),
each created by [`FixedAscii::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L50),
for host-owned canonical IDs. See
[FIX Execution Adapter](fix-execution-adapter.md) for profile and transport
composition and [execution order contracts](execution-order-contracts.md) for
the canonical request/event lifecycle.
