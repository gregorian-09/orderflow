# OMS order intents and child lifecycle

[`OrderIntentLifecycle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L451)
tracks the OMS-owned parent intent and bounded child-order tree. It plans
children, records their submission transitions, folds canonical execution
reports, and produces cancel targets. The caller still performs risk checks,
journals commands, submits them through an execution route, and reconciles
uncertain outcomes.

## Intent and child contracts

The 40-byte identifier capacity is
[`OMS_ORDER_TREE_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L18).
The aliases [`OrderIntentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L21),
[`OmsParentOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L23),
and [`OmsChildOrderId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L25)
are distinct domain names over that bounded representation.
[`OrderIntent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L180)
contains [`intent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L182),
[`parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L184),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L186),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L188),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L190),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L192),
[`total_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L194),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L196),
[`max_child_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L198),
[`max_open_children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L200),
[`participation_target_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L202),
[`start_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L204),
[`end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L206),
and [`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L208).
Quantities/prices use execution-core integer units, participation is basis
points, and timestamps are nanoseconds. A zero end time means no lifecycle
deadline. [`OrderIntent::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L214)
validates required IDs, positive bounded quantities, a nonzero concurrency
limit, participation no greater than 10,000 bps, and the optional time window.

[`ExecutionInstruction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L104)
sets a child's [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L106),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L108),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L110),
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L112),
[`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L114),
[`display_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L116),
[`minimum_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L118),
[`post_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L120), and
[`reduce_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L122).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L127) sets the
required route/type/TIF/limit value; the `with_*` builders at
[`with_stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L147),
[`with_display_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L153),
[`with_minimum_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L159),
[`with_post_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L165),
and [`with_reduce_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L171)
set optional instructions. Venue support and tick/lot rules must be validated
by the execution route.

[`OmsChildOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L276)
stores [`child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L278),
[`parent_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L280),
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L282),
replacement lineage in [`replaces_child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L284)
and [`replaced_by_child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L286),
the [`instruction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L288),
[`order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L290),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L292),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L294),
exact [`fill_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L296),
derived [`average_fill_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L298),
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L300),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L302),
and [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L304).
Fill notional is accumulated in a wider integer; the average is derived from
the exact aggregate rather than rounded per-fill prices.

## Parent and child lifecycle

[`OrderIntentState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L31)
includes pending, active, paused, pending-cancel, completed, cancelled,
rejected, failed, and recovering states. Use
[`is_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L54)
instead of duplicating the terminal set. Pausing prevents new child release
but existing children remain managed. Recovery state must be reconciled before
activation. [`OmsChildOrderState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L66)
includes planned, submitted, working, partially-filled, filled, pending-cancel,
cancelled, replaced, rejected, expired, and unknown. Its
[`is_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L93)
predicate defines when the child no longer owns working leaves; `Unknown` is
not terminal because uncertainty must be reconciled.

Create a lifecycle with [`OrderIntentLifecycle::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L467)
and a child capacity at least as large as the intent's maximum simultaneous
children. Every mutation requires an advancing nonzero sequence and a host
timestamp. [`activate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L488),
[`pause`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L502),
[`resume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L513),
[`reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L524), and
[`fail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L535) enforce
parent transitions.

[`plan_child`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L550)
allocates only while active, within the intent time window, parent leaves,
maximum child quantity, open-child count, and preallocated child capacity. It
returns a planned child; the host should validate an
[`OrderRequest`](execution-order-contracts.md), check risk, journal, and submit
through the existing execution engine before recording the transition with
[`mark_submitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L640).
[`replace_child`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L587)
validates replacement identity and allocation before committing either record.
On failure, old child and aggregate state are preserved. On success, the old
child becomes replaced and the new child records its lineage.

[`apply_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L656)
finds the child by client order ID and validates account, symbol, route,
cumulative quantity, and lifecycle progress before updating parent/child
aggregates. It is a state fold, not a report deduplicator; use the report
identity protection in [Execution ledger and drop copy](execution-ledger-and-drop-copy.md)
first.

## Snapshots, cancellation, and recovery

[`OrderIntentSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L310)
contains [`intent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L312),
parent [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L314),
[`filled_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L316),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L318),
[`working_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L320),
[`allocatable_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L322),
[`fill_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L324),
[`average_fill_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L326),
[`child_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L328),
[`open_child_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L330),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L332),
and [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L334).
Read it through [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L821)
or retrieve a child with
[`child`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L848).

[`request_cancel_tree`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L750)
selects venue-working children in stable child-ID order and writes
[`OmsChildCancelTarget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L401)
values into a caller-owned [`OmsChildCancelBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L414).
It checks output capacity before lifecycle mutation; a full buffer returns
`CancelBufferFull` without changing state or output. The returned targets are
commands to submit, not evidence that the venue canceled the children.

[`recovery_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L853)
captures [`OrderIntentRecoverySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L442)
with the parent and child records. [`restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L863)
validates recovered identities, quantities, sequences, indexes, and capacity
before publication. Failures use [`OrderIntentError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L340),
covering invalid identifiers/quantities/transitions, sequence regression,
duplicate or missing children, capacity limits, invalid report progress,
undersized cancel output, and inconsistent snapshots.

## See also

- [Execution order contracts](execution-order-contracts.md) — requests and
  execution reports.
- [Execution algorithms](execution-algorithms.md) — planners calculate child
  decisions but do not submit them.
- [Execution engine and routes](execution-engine-and-routes.md) — admission,
  risk, routing, and external command effects.
