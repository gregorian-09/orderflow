# Execution-algorithm shared contracts

[`of_execution_algos`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L1) exposes
strategy planners that turn a parent order and market context into bounded
child decisions. These shared contracts define their inputs, output limits,
risk checks, simulation, metrics, and recovery. A planner does not submit a
child to a venue: the host validates the decision, applies its execution/risk
policy, journals the command, and handles the resulting reports.

## Parent and child inputs

The 40-byte identifiers are [`ParentOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L26),
[`ChildOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L28),
[`AlgoIntentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L30),
and [`AlgoInstanceId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L32).
[`ParentOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L238)
is created with [`ParentOrder::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L269)
and validated with [`validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L316).
The constructor requires a positive target, valid order shape, start before
end, and positive ordered clip bounds. Accessors expose identity, ownership,
symbol, side/order parameters, schedule, clips, participation cap, and status;
each is declared inline on the implementation at
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L329),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L334),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L339),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L344),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L349),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L354),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L359),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L364),
[`total_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L369),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L374),
[`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L379),
[`start_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L384),
[`end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L389),
[`min_clip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L394),
[`max_clip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L399),
[`participation_cap_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L405),
and [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L410).
[`with_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L415)
returns a copy with a changed lifecycle status.

[`ParentOrderStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L38)
models pending, active, paused, completed, cancelled, rejected, expired,
failed, and recovering parent states. Its
[`is_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L61)
predicate is the shared no-further-release check.
[`ChildOrderStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L73)
models child submission, venue acknowledgement, partial/full fills, cancel or
replace pending, terminal outcomes, and unknown recovery state.
[`from_order_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L100)
maps canonical OMS states; [`is_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L116)
identifies states with no further expected venue activity.

[`ChildOrderPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L498)
contains a generated child identity, parent identity, canonical order request,
release deadline, and status. Construct with
[`ChildOrderPlan::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L512);
inspect through [`child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L529),
[`parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L534),
[`request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L539),
[`due_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L544),
and [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L549).
[`with_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L554)
updates the planned status without sending or changing an OMS order.

[`AlgoProgress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L562)
tracks target, released, completed, open, unreleased, rejected-child, and
terminal-child quantities/counts. Initialize with
[`AlgoProgress::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L574),
record released plans using
[`on_child_released`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L637),
and fold canonical events with
[`on_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L652).
The accessors are declared at lines 587–627; progress is algorithm accounting
and should be reconciled with authoritative OMS state after recovery.

## Decisions and risk

[`AlgoAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L679)
is a bounded plan/cancel/pause/resume/complete-style action emitted by a
planner. [`AlgoDecision<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L701)
is a fixed-capacity, sequence-tagged collection. Its capacity defaults to
[`DEFAULT_ALGO_DECISION_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L16);
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L709),
[`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L737),
and [`actions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L747)
provide initialization, checked insertion, and iteration. A full buffer
returns [`AlgoError::DecisionFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L151)
instead of growing.

[`AlgoRiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L863)
sets maximum parent/child quantity, child notional, participation, price
collar, open quantity, children per decision, and child orders per time
window. Construct with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L885)
or explicitly choose [`unbounded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L916);
accessors are linked at lines 930–966. Unbounded limits are suitable for
offline planning only unless a separate host gate enforces production risk.
[`AlgoRiskContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L979)
supplies a positive reference price and host-observed volume, open orders,
market freshness, route/persistence health, kill-switch state, and operator
pause. Its builder methods at lines 998–1103 let the caller supply those
facts; the planner does not discover them itself.

[`AlgoRiskPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1186)
evaluates a child or complete decision with
[`evaluate_child`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1206)
and [`evaluate_decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1226).
[`AlgoRiskOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L762)
reports whether the decision is allowed, while
[`AlgoRiskViolationKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L775)
classifies limit and operational failures.
[`AlgoRiskViolation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L812)
stores the violation kind, optional child ID, measured value, and limit; use
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L821),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L836),
[`child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L841),
[`measured`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L846),
and [`limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L851).
[`AlgoRiskReport<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1111)
retains a bounded violation list, outcome, and truncation indicator; its
accessors at lines 1120–1162 include
[`first_violation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1162).
If truncated, inspect `truncated` before interpreting the retained list as
complete.

## Checkpoint recovery and simulation

[`AlgoCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1492)
captures schema, parent/progress, and sequence state. Create it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1507); its
schema is [`ALGO_CHECKPOINT_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L20).
[`AlgoRecoveryPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1560)
controls pause-on-recovery, reconciliation requirement, and completion when
progress is complete. [`AlgoRecoveryPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1622)
is built from the checkpoint and policy with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1637), then
exposes the selected [`AlgoRecoveryAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1475),
replay sequence, next decision sequence, and reconciliation requirement using
the accessors at lines 1665–1685. It describes recovery handling but does not
itself replay a journal or enable order submission.

[`AlgoSimMarket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1709)
is a deterministic caller-supplied market/fill model. Its constructor
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1724)
accepts available quantity, fill price, rejection/cancel behavior, and latency.
[`AlgoSimulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1903)
uses it through [`simulate_child`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1924)
or [`simulate_decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2036).
The resulting [`AlgoSimReport<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1820)
contains bounded [`AlgoSimStep`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L1771)
records, aggregate fills/rejections/cancellations, and truncation state. These
are synthetic outcomes from the supplied model, not evidence of venue fills.

## Metrics and configuration facade

[`AlgoTcaBenchmark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2056)
captures arrival, VWAP, and TWAP reference prices. Pair it with
[`AlgoMetricsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2203),
which receives child submissions through
[`on_child_submitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2247)
and execution events through
[`on_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2256).
[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2288)
returns [`AlgoMetricsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2104)
with submitted/filled/rejected/cancelled child counts, completion, average
price, slippage against each benchmark, timestamps, and average latency.

[`AlgoKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2327)
selects a strategy family; [`AlgoParentConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2358)
contains the common parent ticket. Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2387),
[`from_parent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2428),
and [`to_parent_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2454)
methods construct or validate that boundary.
[`AlgoConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2558)
combines strategy kind, parent settings, risk limits, and recovery policy;
configure it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2567),
[`with_risk_limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2597),
and [`with_recovery_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2603).
[`to_parent_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2613)
validates the complete parent and
[`to_risk_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L2618)
produces the corresponding evaluator.

All strategy-specific validation failures use
[`AlgoError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/contracts/model.rs#L127),
including invalid schedules, intervals, clips, risk/recovery/simulation
parameters, fixed-buffer exhaustion, and per-family configuration failures.
See [Execution algorithm families](execution-algorithm-families.md) for each
planner's input data and planning behavior.
