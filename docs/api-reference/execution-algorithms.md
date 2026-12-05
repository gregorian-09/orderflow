# Execution Algorithms

[`of_execution_algos`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L1)
contains deterministic parent/child order planners. A planner produces bounded
decisions and child requests; the host evaluates algorithm risk, applies
readiness/operator controls, journals, submits children through
[`ExecutionEngine`](execution-engine-and-routes.md), and feeds resulting
[`ExecutionEvent`](execution-order-contracts.md) values back into progress.
Planners do not own venue connections, submit orders, schedule timers, or
certify market data.

## Parent, child, and decision contracts

[`ParentOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L238)
is created with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L269)
and validated with [`validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L316).
Its getters expose identity, route, symbol, side, type, TIF, quantity, prices,
time window, clip limits, participation cap, and status through
[`id()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L329),
[`account_id()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L334),
[`route_id()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L339),
[`strategy_id()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L344),
[`symbol()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L349),
[`side()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L354),
[`order_type()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L359),
[`time_in_force()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L364),
[`total_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L369),
[`limit_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L374),
[`stop_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L379),
[`start_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L384),
[`end_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L389),
[`min_clip()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L394),
[`max_clip()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L399),
[`participation_cap_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L405),
and [`status()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L410).

[`ChildOrderPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L498)
contains the [`child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L529),
[`parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L534),
canonical [`request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L539),
[`due_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L544), and
[`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L549). The
planner result is [`AlgoDecision<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L701),
a fixed-capacity action list. Construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L709), append
actions with [`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L737),
and inspect [`decision_seq()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L718),
[`len()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L723),
[`is_empty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L728),
and [`actions()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L747).
The default capacity is exposed as
[`DEFAULT_ALGO_DECISION_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L22).
Capacity errors are returned instead of growing the hot-path action vector.

`AlgoProgress` tracks [`target_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L592),
[`released_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L597),
[`completed_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L602),
[`open_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L607),
[`unreleased_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L622),
rejected/terminal child counts, and
[`is_complete()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L627).
Update it through [`on_child_released`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L637)
and [`on_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L652).

## Algorithm risk

[`AlgoRiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L863)
and [`AlgoRiskPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1186)
evaluate both an individual child and a whole decision. Inputs include
[`AlgoRiskContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L979),
created with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L998)
and populated with market volume, open child orders, window counts, stale feed,
degraded route/persistence, kill-switch, and operator-pause facts through the
[`with_*`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1061)
builders. [`evaluate_child`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1206)
checks a child; [`evaluate_decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1226)
checks a bounded action batch. The
[`AlgoRiskReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1111)
reports allowed/blocked status, retained violations, and whether its fixed
capacity truncated additional violations. A host should reject a decision if
the report blocks it or if completeness requires a nontruncated report.

## Planner families

The shared model is used by these focused planners:

- [`TwapSlicePlanner::plan_due_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L57)
  emits due time slices.
- [`PovSlicePlanner::plan_volume_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L200)
  caps release by observed market volume and participation.
- [`VwapSlicePlanner::plan_curve_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L383)
  uses a caller-supplied volume curve.
- [`IcebergSlicePlanner::plan_replenishment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L514)
  emits replenishment slices.
- [`PassiveQueuePlanner::plan_passive_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/passive.rs#L384)
  uses caller-provided queue estimates for passive releases.
- [`ImplementationShortfallPlanner::plan_shortfall_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/shortfall.rs#L261)
  applies arrival-price execution policy.
- [`LiquiditySeekingPlanner::plan_liquidity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/liquidity_seeking.rs#L329)
  selects releases from available liquidity inputs.
- [`MarketMakerPlanner::plan_quotes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/market_making.rs#L375)
  returns quote actions from fair value, spread, inventory, and adverse-selection inputs.
- [`SweepPlanner::plan_sweep`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/sweep.rs#L196)
  builds child requests against supplied depth.
- [`SorPlanner::plan_routes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/sor.rs#L550)
  allocates requests over supplied route candidates.
- [`BasketPlanner::plan_synchronized_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/portfolio.rs#L191)
  coordinates instruments within a supplied basket.
- [`SpreadPlanner::plan_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/portfolio.rs#L461)
  creates paired spread legs from caller-supplied prices and quantities.

The function inputs and config types are specific to each planner; no common
trait pretends their market-data prerequisites are interchangeable. See each
planner declaration for its required context and bounds. Market making, SOR,
basket, spread, and sweep planners return intentions only. The host decides
which child requests to submit and reconciles partial outcomes.

The strategy-specific scoring helpers remain available for hosts that need to
inspect intermediate decisions: [`total_weight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L338)
computes normalized time-slice weight; [`score_candidate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/liquidity_seeking.rs#L294)
scores a supplied liquidity candidate under planner configuration; and
[`score_route`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/sor.rs#L490)
scores one supplied route before the planner allocates across candidates. These
helpers do not query live books, routes, fees, or venue capabilities; their
inputs must be gathered and validated by the host.

## Checkpoint and simulation helpers

[`AlgoCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1492)
captures parent progress, next decision sequence, and last processed input
sequence. [`AlgoRecoveryPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1622)
combines a checkpoint with [`AlgoRecoveryPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1560)
and chooses whether to pause, reconcile, replay, or resume. These types restore
planner state; they do not restore venue order state or replace OMS recovery.

[`AlgoSimulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1903)
and [`AlgoSimMarket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1709)
produce deterministic local outcome records for review. A simulated fill or
reject is not evidence of venue execution semantics. For trade-cost summaries,
[`AlgoMetricsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2203)
collects child events and publishes
[`AlgoMetricsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2104),
including completion and arrival/VWAP/TWAP slippage metrics.

The normal application boundary is: form a parent, collect the planner's
inputs, call one planner, check [`AlgoRiskPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1186),
then submit permitted children through the host's
[execution engine](execution-engine-and-routes.md). Feed acknowledgements,
fills, rejects, and cancels back into progress and checkpoints.

## Default risk violation capacity

[`DEFAULT_ALGO_RISK_VIOLATION_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L18) bounds the default number of risk violations retained in an algorithm decision. The crate-level re-export refers to the same contract constant at [`of_execution_algos::DEFAULT_ALGO_RISK_VIOLATION_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L24). Configure a larger explicit capacity when the caller needs more diagnostic violations; the default is not a maximum for all algorithm configurations.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`AlgoReplayEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/replay/replay.rs#L21)

| Variant field | Meaning |
| --- | --- |
| [`Timer.timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/replay/replay.rs#L25) | Timer timestamp in nanoseconds. |
| [`ParentStatus.status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/replay/replay.rs#L32) | New parent status. |

### [`AlgoError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L127)

| Variant field | Meaning |
| --- | --- |
| [`DecisionFull.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L153) | Configured decision capacity. |

### [`AlgoAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L679)

| Variant field | Meaning |
| --- | --- |
| [`PauseParent.parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L685) | Parent to pause. |
| [`CompleteParent.parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L690) | Parent to complete. |
| [`EscalateRisk.parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L695) | Parent requiring attention. |
