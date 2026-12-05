# Python Execution API

The Python execution facade wraps separate native execution handles. Its
`ExecutionEngine` exposes synchronous OMS calls and `ConcurrentExecutionEngine`
queues commands to a single native worker. Both currently construct simulated
routes from [`RouteConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L554);
neither connects to an external venue. The deterministic
[`TwapExecutionAlgo`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1002) plans child
orders but does not submit them.

## Requests, routes, and units

[`RiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L542) contains
[`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L545),
[`max_order_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L546),
[`max_order_notional`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L547),
[`max_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L548),
[`max_open_notional`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L549), and
[`price_band_ticks`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L550). Zero disables
numeric limits. [`RouteConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L554)
selects [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L557),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L558),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L559),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L560),
[`enabled`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L561), and nested
[`risk_limits`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L562).

[`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L566) contains
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L569),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L570),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L571),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L572),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L573),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L574),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L575),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L576),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L577),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L578),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L579),
[`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L580),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L581), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L582). Numeric price and quantity values are integer-normalized according
to the selected instrument contract; the wrapper does not convert floats.
Enums are integer constants exposed as
[`ExecutionSide`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L120),
[`ExecutionOrderType`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L127), and
[`ExecutionTimeInForce`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L136).

[`CancelRequest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L586) contains
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L589),
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L590),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L591),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L592),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L593),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L594),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L595), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L596).
[`AmendRequest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L600) contains
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L603),
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L604),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L605),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L606),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L607),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L608),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L609),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L610),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L611), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L612). Side, order type,
and time-in-force needed by venue encoders are recovered from tracked order
state or adapter/profile context; they are not fields on this Python amend DTO.

## Synchronous engine

Create [`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1171) with a
single [`RouteConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L554) or route
list. It supports the context-manager methods, [`api_version`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1205),
[`start`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1209),
[`stop`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1215), and
[`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1221). Lifecycle errors are
raised as `OrderflowError` subclasses; context exit calls close.

Submit through [`submit_order`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1227),
cancel through [`cancel_order`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1239),
amend through [`amend_order`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1251),
and poll delayed reports through
[`poll_execution`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1263). Each returns
a list of [`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L616) values.
Its fields are [`exec_type`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L619),
[`order_status`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L620),
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L621),
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L622),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L623),
[`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L624),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L625),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L626),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L627),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L628),
[`last_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L629),
[`last_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L630),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L631),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L632),
[`average_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L633),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L634),
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L635),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L636), and
[`text`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L637). Query current state with
[`order_state`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1272), operational
status with [`execution_health`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1295),
and counters with [`execution_metrics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1307).
[`ExecutionOrderState`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L641) reports
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L644),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L645), account/route/
symbol identifiers, [`status`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L650),
[`order_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L651),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L652),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L653),
[`average_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L654), and
[`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L655). The health result is
[`ExecutionHealth`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L659), and counters
are [`ExecutionMetrics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L668).

## Concurrent engine

[`ConcurrentExecutionConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L751)
sets [`command_capacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L754),
[`report_capacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L755), and
[`event_buffer_capacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L756); all
must be positive after native defaults are applied. Construct
[`ConcurrentExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1446)
with route configuration and optional queue config. Its
[`submit_order`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1484),
[`cancel_order`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1495),
[`amend_order`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1506), and
[`poll_execution`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1517) return a
monotonic command sequence on admission. Admission is not completion.
[`try_recv_report`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1537) returns an
optional [`ExecutionCommandReport`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L760)
containing [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L763),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L764),
[`result_code`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L765),
[`event_count`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L766), and
[`events`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L767). Poll reports until
`None` before shutdown if the caller needs to consume all completed results.
[`stop`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1527) requests worker shutdown;
[`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1478) releases the handle.

## TWAP planner handshake

[`TwapConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L771) specifies
[`parent_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L774),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L775),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L776),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L777),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L778),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L779),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L780),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L781),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L782),
[`total_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L783),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L784),
[`start_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L785),
[`end_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L786),
[`min_clip`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L787),
[`max_clip`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L788),
[`slice_interval_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L789),
[`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L790), and
[`participation_cap_bps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L791).
Construct
[`TwapExecutionAlgo`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1002) with that
config. [`plan`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1057) can return an
optional [`AlgoChildPlan`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L795), whose
[`child_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L798),
[`parent_order_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L799),
[`due_ns`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L800), and
[`request`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L801) identify the proposed
child, and is
retry-stable while a child is pending. Submit its request through the OMS,
then call [`commit_pending`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1100) only
after acceptance; call [`discard_pending`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1108)
when it was rejected or abandoned. Apply fills with
[`record_execution`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1116) and read
[`progress`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1131), which returns
[`AlgoProgress`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L805) with
[`target_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L808),
[`released_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L809),
[`completed_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L810),
[`open_qty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L811),
[`rejected_children`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L812),
[`terminal_children`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L813), and
[`has_pending_plan`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L814). The planner does
not perform risk, journaling, routing, or venue submission.

## Offline recovery reports

The module exposes read-only inspectors:
[`inspect_execution_wal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L817),
[`inspect_execution_segmented_wal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L850),
[`inspect_execution_checkpoint_store`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L885),
and [`inspect_execution_recovery`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L922).
They return typed integrity/recovery dataclasses, including
[`ExecutionRecoveryReport`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L733).
These report file evidence; they do not construct an engine, alter files, or
claim venue state is reconciled.

## Example

```python
from orderflow import (
    ExecutionEngine, ExecutionOrderType, ExecutionSide, ExecutionTimeInForce,
    OrderRequest, RiskLimits, RouteConfig,
)

limits = RiskLimits(False, 100, 1_000_000, 10, 10_000_000, 0)
route = RouteConfig("SIM", "ACC", "SIM", "ES", True, limits)
request = OrderRequest(
    "client-1", "ACC", "SIM", "strategy-1", "SIM", "ES",
    ExecutionSide.BUY, ExecutionOrderType.LIMIT, ExecutionTimeInForce.DAY,
    10, 5000,
)
with ExecutionEngine(route) as execution:
    execution.start()
    events = execution.submit_order(request)
```

Field and return behavior is also described in the
[Rust execution contracts](execution-order-contracts.md),
[risk reference](execution-risk-contracts.md), and
[concurrent execution reference](concurrent-execution.md).
