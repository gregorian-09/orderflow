# Java Execution API

[`OrderflowExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L14)
wraps a synchronous execution handle. Its current constructors create simulated
execution routes; the native Java API does not open a venue connection.
[`ConcurrentOrderflowExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L15)
queues commands to a single worker. The separate
[`TwapExecutionAlgo`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L10)
plans children for an OMS to submit. None of these classes makes a planner an
order-submission path.

## Routes and requests

[`RiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L4)
contains [`killSwitch`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L6),
[`maxOrderQty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L8),
[`maxOrderNotional`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L10),
[`maxOpenOrders`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L12),
[`maxOpenNotional`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L14),
and [`priceBandTicks`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RiskLimits.java#L16).
Zero disables numeric limits. [`RouteConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L4)
selects [`routeId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L6),
[`accountId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L8),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L10),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L12),
[`enabled`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L14),
and [`riskLimits`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/RouteConfig.java#L16).

[`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L4)
contains [`clientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L6),
[`accountId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L8),
[`routeId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L10),
[`strategyId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L12),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L14),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L16),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L18),
[`orderType`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L20),
[`timeInForce`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L22),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L24),
[`limitPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L26),
[`stopPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L28),
[`tsExchangeNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L30),
and [`tsRecvNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderRequest.java#L32).
Use [`ExecutionSide`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionSide.java#L4),
[`ExecutionOrderType`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L4),
and [`ExecutionTimeInForce`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L4)
constants instead of arbitrary values. Price and quantity are integer units
agreed with the instrument/route contract.

[`CancelRequest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L4)
contains [`clientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L6),
[`origClientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L8),
[`venueOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L10),
[`accountId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L12),
[`routeId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L14),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L16),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L18),
and [`tsRecvNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/CancelRequest.java#L20).
[`AmendRequest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L4)
contains [`clientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L6),
[`origClientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L8),
[`venueOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L10),
[`accountId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L12),
[`routeId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L14),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L16),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L18),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L20),
[`limitPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L22),
and [`tsRecvNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AmendRequest.java#L24).
Neither DTO contains all
original-order fields; adapters need the order context from the OMS or their
venue profile.

## Synchronous engine lifecycle

Create with [`OrderflowExecutionEngine(String, RouteConfig)`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L26)
or [`OrderflowExecutionEngine(String, List<RouteConfig>)`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L42).
Call [`start`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L218),
then use [`submitOrder`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L240),
[`cancelOrder`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L252),
[`amendOrder`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L264),
and [`pollExecution`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L276).
Each returns a list of typed
[`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L4)
values. The event fields are:
[`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L4)
contains [`execType`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L6),
[`orderStatus`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L8),
[`clientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L10),
[`origClientOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L12),
[`venueOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L14),
[`executionId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L16),
[`accountId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L18),
[`routeId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L20),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L22),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L24),
[`lastQty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L26),
[`lastPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L28),
[`cumulativeQty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L30),
[`leavesQty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L32),
[`averagePrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L34),
[`tsExchangeNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L36),
[`tsRecvNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L38),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L40),
and [`text`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ExecutionEvent.java#L42).
Query state/health/metrics through
[`orderState`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L286),
[`executionHealth`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L309),
and [`executionMetrics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L319).
Stop with [`stop`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L224)
and release with [`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L232).
Use try-with-resources for deterministic cleanup.

## Concurrent commands

[`ConcurrentExecutionConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentExecutionConfig.java#L4)
sets [`commandCapacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentExecutionConfig.java#L6),
[`reportCapacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentExecutionConfig.java#L8),
and [`eventBufferCapacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentExecutionConfig.java#L10).
Construct [`ConcurrentOrderflowExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L15)
with routes and optionally the queue config. Its
[`submitOrder`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L42),
[`cancelOrder`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L52),
[`amendOrder`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L62),
and [`pollExecution`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L72)
return sequence IDs indicating command admission. Retrieve completion using
[`tryRecvReport`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L88),
which returns `Optional<ExecutionCommandReport>`. Admission sequence is not
completion; consume reports before closing when results matter. Request worker
shutdown with [`stop`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L80)
and release the handle with
[`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L110).

## TWAP planning handshake

[`TwapConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L4)
provides [`parentOrderId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L5),
[`accountId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L6),
[`routeId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L7),
[`strategyId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L8),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L9),
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L10),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L11),
[`orderType`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L12),
[`timeInForce`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L13),
[`totalQty`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L14),
[`limitPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L15),
[`stopPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L16),
[`startNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L17),
[`endNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L18),
[`minClip`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L19),
[`maxClip`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L20),
[`participationCapBps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L21),
and [`sliceIntervalNs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapConfig.java#L22).
[`TwapExecutionAlgo`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L10)
creates a native planner. [`plan`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L26)
returns an optional [`AlgoChildPlan`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AlgoChildPlan.java#L4).
The plan is retry-stable while pending. Submit its
[`request`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/AlgoChildPlan.java#L8)
through the OMS, then call [`commitPending`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L51)
after acceptance or [`discardPending`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L57)
if it was not accepted. Record fills with
[`recordExecution`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L63)
and read [`progress`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L72).

## Offline recovery inspection

Static inspectors [`inspectWal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L67),
[`inspectSegmentedWal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L96),
[`inspectCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L125),
and [`inspectRecovery`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L160)
return typed integrity/recovery reports without starting an engine or modifying
storage. Recovery inspection does not establish that remote venue orders or
positions are reconciled.

See [C ABI execution](c-abi-execution.md) for native buffer contracts,
[execution risk](execution-risk-contracts.md) for the limit model, and
[execution engine and routes](execution-engine-and-routes.md) for OMS ownership.
