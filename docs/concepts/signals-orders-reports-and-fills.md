# Signals, Orders, Reports, and Fills

A signal is an evaluation result. An order is an explicit request to trade. An
execution report records an observation or state transition from the
execution path. A fill is a report of executed quantity and price. These are
related in an application workflow, but they are separate data and control
boundaries in Orderflow.

## Signal result

[`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28)
reports a module identifier, state, confidence in basis
points, quality-flag bits, and a human-readable reason. Its state may be
[`SignalState::Neutral`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L17),
[`SignalState::LongBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L19),
[`SignalState::ShortBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L21),
or [`SignalState::Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L23)
by quality gating.

A signal expresses the model's current output. It does not create an order,
reserve risk, check an execution route, or prove that a consumer is permitted
to trade. The host decides how to interpret the result and whether to act.

## Order request

The execution domain uses typed request values, including a client order ID,
account and route identities, strategy attribution, symbol, side, order type,
time-in-force, quantity, and price data as appropriate. Integer price and
quantity wrappers do not supply instrument tick or lot scales.

[`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs) applies its configured
route, capability, and risk checks before
dispatching through an
[`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239).
The [`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16)
and journal may record local
intent and results. An order request is not evidence that a venue accepted the
order.

## Reports and order state

[`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L290)
records acknowledgements, rejects, trades, pending or
completed cancels/replaces, expiry, status, restatement, and adapter
degradation. Applying events updates the order's state machine. States include
pending, new, partially filled, filled, cancelled, rejected, expired,
suspended, and unknown.

[`OrderStatus::Filled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L127)
is terminal in the canonical status model.
[`OrderStatus::PartiallyFilled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L125) means
some quantity has traded while leaves quantity remains. A cancel request or
replace request can be pending and is not complete until the corresponding
result is observed.

## What a fill means

A fill is execution data reported through
[`ExecutionType::Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L165)
by an adapter or a simulator. It must be
correlated with the relevant order and interpreted according to the source's
execution-report contract. Simulated fills support development and deterministic
workflows; they do not predict or certify venue behavior.

## The host connects the steps

```mermaid
flowchart LR
    Events["Market events"] --> Signal["Signal result"] --> Policy["Host policy"] --> Request["Explicit order request"]
    Request --> Execution["Risk, route, and adapter"] --> Reports["Reports and fills"]
```

The host owns the policy that translates signal output into an order, including
position sizing, permissions, and any readiness gate. Execution algorithms
plan child orders but do not submit them; the host submits child requests
through an execution engine. Reconciliation compares observed reports with
other sources of order state and does not silently make conflicting evidence
disappear.

The signal contract is [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24);
new orders use [`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191).
