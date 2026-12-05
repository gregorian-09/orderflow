# Production risk and kill-switch contracts

This page covers the decision components that sit before execution commands: scoped production risk policies and an independent kill-switch registry. They return decisions and bounded state; the application must place them in the submit/cancel path, persist their evidence, and define who is authorized to change policy. Construction of these values alone does not protect an execution route.

## Production risk policies

[`ProductionRiskPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L207) combines a stable policy identifier, evaluation priority, [`ProductionRiskScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L37), and [`ProductionRiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L114). Scope can target global, account, strategy, route, symbol, venue, or instrument group. Limits express order size/notional, position and exposure, price collars, loss/drawdown, order/cancel rates, and trading-window rules. The policy constructor and validation reject negative bounds and rate values over [`MAX_PRODUCTION_RISK_RATE_PER_SEC`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L24).

[`ProductionRiskCommand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L269) identifies submit, amend, or cancel intent and includes the command's timestamp and routing identity. [`ProductionRiskContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L379) supplies the host-owned account/position/exposure/market inputs used for evaluation. Those inputs must be current and scoped correctly; the engine does not query positions, market data, or venue state itself.

[`ProductionRiskEngine::with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L785) creates a bounded, initially empty engine. Add policies using [`add_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L799); duplicates, capacity exhaustion, and invalid rate limits return [`ProductionRiskError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L592). Policies evaluate in deterministic priority/ID order. If no policy matches the command scope, evaluation fails closed with `NoMatchingPolicy`. [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L857) mutates matched rate windows, so do not retry the same command as a new decision without considering the rate-count side effect. [`evaluate_and_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L889) records the decision through [`ProductionRiskDecisionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L646); journal failure changes the returned decision to a fail-closed rejection.

[`ProductionRiskDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L507) records allow/reject, policy version, matched checks, reason, measurements, and journal status. [`ProductionRiskReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L437) is the machine-readable explanation. Preserve the exact command identity when recording and when correlating a decision to an order attempt.

Remove an installed policy with [`remove_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L828)
and inspect registry size using [`policy_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L847).
Removal changes future evaluations only; it does not rewrite decisions already
recorded in the journal.

### Identifiers, trading windows, and decision journal

[`ProductionRiskPolicyId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L30)
and [`RiskInstrumentGroupId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L32)
are fixed-capacity ASCII identifiers. Instrument-group membership is host-defined;
the risk engine does not infer product relationships. A policy can associate a
window through [`RiskTradingWindow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L59).
[`RiskTradingWindow::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L71)
validates UTC nanoseconds-of-day, [`start_ns_of_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L85)
and [`end_ns_of_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L90)
read its bounds, and [`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L95)
tests a timestamp. Equal endpoints mean a full day; start greater than end means
the window crosses UTC midnight.

[`ProductionRiskCommandKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L257)
classifies [`Submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L259),
[`Amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L261), and
[`Cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L263) evaluations.
The optional [`ProductionRiskDecisionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L646)
must record an allowed decision before routing; its error causes a fail-closed
result. [`ProductionRiskJournalStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L495)
reports [`NotRequested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L497),
[`Recorded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L499), or
[`Failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L501).
[`ProductionRiskJournalError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L627)
distinguishes [`Full`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L629)
from [`Unavailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L631).
[`InMemoryProductionRiskJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L660)
is a bounded test/handoff implementation, created with
[`with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L668),
controlled by [`set_available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L677),
read through [`decisions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L682),
and cleared with [`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L687).
It is not durable and does not satisfy production audit retention on its own.

## Route and system safety policies

[`DisconnectPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L17)
defines route behavior during a disconnect:
[`Hold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L19),
[`RejectNew`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L21),
[`CancelOpenOrders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L23),
or [`Freeze`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L25).
[`RouteSafetyPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L30)
binds that choice to a [`route`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L32),
[`disconnect_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L34),
[`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L36), and
[`allow_cancels_when_killed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L38).
[`reject_new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L43)
evaluates the current disconnect flag; [`allow_cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L54)
separately preserves risk-reducing cancel behavior where policy permits it.
These values do not detect a disconnect or dispatch cancellation commands.

For a system-wide policy matrix,
[`SafetyCondition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L64)
classifies [`MarketDataStale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L66),
[`MarketDataPersistenceDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L68),
[`OmsWalDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L70),
[`CheckpointFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L72),
[`AdapterDisconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L74),
[`DropCopyDisconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L76),
[`ReconciliationMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L78),
[`RiskUnavailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L80),
[`PositionLedgerMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L82),
and [`RouteHealthDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L84).
The corresponding non-exhaustive
[`SafetyPolicyAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L90)
is [`Allow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L92),
[`AllowDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L94),
[`RejectNew`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L97),
[`RejectAll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L99), or
[`RequireOperatorApproval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L101).
Its [`allows_new_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L106),
[`allows_cancels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L111), and
[`is_fail_open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L116)
predicates centralize the action semantics.

[`SafetyContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L124)
provides the current boolean condition snapshot through
[`market_data_stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L126),
[`market_data_persistence_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L128),
[`oms_wal_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L130),
[`checkpoint_failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L132),
[`adapter_disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L134),
[`drop_copy_disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L136),
[`reconciliation_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L138),
[`risk_unavailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L140),
[`position_ledger_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L142),
and [`route_health_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L144). Use
[`any_active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L149)
to test whether at least one condition is active. The
[`SafetyPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L166)
maps each condition to an action using corresponding fields
[`market_data_stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L168),
[`market_data_persistence_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L170),
[`oms_wal_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L172),
[`checkpoint_failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L174),
[`adapter_disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L176),
[`drop_copy_disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L178),
[`reconciliation_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L180),
[`risk_unavailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L182),
[`position_ledger_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L184),
and [`route_health_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L186). Start from
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L207),
which rejects new submissions while permitting cancels, or explicitly choose
[`fail_open_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L213).
Override one mapping with
[`with_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L218);
[`action_for`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L241)
reads it. [`evaluate_safety_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L309)
returns a [`SafetyPolicyDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L276)
whose [`items`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L278)
contain [`SafetyPolicyDecisionItem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L266)
[`condition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L268)/
[`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L270) pairs. Its
[`submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L280),
[`cancels_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L282),
[`operator_approval_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L284),
[`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L286),
[`fail_open_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L288),
and [`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L291)
summarize the combined result. The host must enforce the decision at the final
order boundary; evaluation alone does not gate an `ExecutionEngine`.

[`AdvancedRiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L376)
combines basic [`basic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L378)
limits with [`max_message_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L380),
[`max_position_abs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L382),
[`max_gross_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L384),
and [`reduce_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L386)
constraints in addition to
[`RiskLimits`](execution-risk-contracts.md). Wrap it in
[`AdvancedRiskGate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L417)
using [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L424) to provide
a [`RiskCheck`](execution-risk-contracts.md) implementation. The gate mutates
its one-second message-rate window while checking; a rejected retry may still
be subject to that admission history. Its inputs remain host supplied and it
does not load positions or exposure from an external account system.

## Kill-switch state

[`KillSwitchRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L719) holds a bounded set of [`ActiveKillSwitch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L606) entries and bounded affected-order cancellation results. [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L730) begins in [`Uncertain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L185) state, which denies new orders until restored state is confirmed; [`confirmed_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L742) is only appropriate when the host can establish that the session truly has no active switches. [`confirm_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L749) and [`mark_state_uncertain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L754) make this boundary explicit.

A [`KillSwitchActivation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L461) defines a source, [`KillSwitchScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L106), [`KillSwitchMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L129), reason, timestamp, and optional journal sequence. Scope variants are [`Global`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L108), [`Venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L110), [`Route`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L112), [`Account`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L114), [`Strategy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L116), [`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L118), [`OrderType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L120), and [`AdapterSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L122). Modes are [`RejectNew`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L131), [`CancelAll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L133), [`CancelScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L135), [`ReduceOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L137), [`PauseStrategy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L139), and [`HardStopAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L141). [`activate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L779) captures matching currently open orders into the caller-provided [`KillSwitchAffectedOrderBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L405). The registry records how many were affected and whether the bounded capture was truncated; the host must not interpret the captured list as the complete open-order set when truncation is true.

For cancellation-requiring modes, the application sends cancellation commands and records each unique result with [`record_cancel_result`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L846). Activation itself does not send cancels. Clear through [`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L897) only after required cancellations have succeeded, or under an explicit forced override. A forced clear is auditable event context, not proof that orders are canceled.

Evaluate every prospective order using [`evaluate_new_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L927) or [`evaluate_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L982). If registry certainty is uncertain, the decision denies. [`KillSwitchDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L661) reports whether the order is allowed and whether cancels, strategy pause, reduce-only, or adapter hard stop apply. The host must apply this decision at final dispatch, after any queue delay, and must not cache it across registry mutations.

Switch identifiers use bounded [`KillSwitchSessionId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L24)
and [`KillSwitchActorId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L26)
ASCII aliases. [`KillSwitchId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L31)
is a nonzero lifecycle identity created by
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L39) and read with
[`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L48).
[`KillSwitchSourceKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L57)
attributes an action to [`Operator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L59),
[`RiskSystem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L61),
[`Supervisor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L63),
[`Venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L65), or
[`Recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L67).
[`KillSwitchSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L72)
combines the category and actor identity; use
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L79) or validate text
with [`from_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L88), then
read [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L93) and
[`actor_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L98).

[`KillSwitchReasonCode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L156)
distinguishes [`Manual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L158),
[`RiskLimit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L160),
[`MarketDataStale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L162),
[`AdapterDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L164),
[`PersistenceDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L166),
[`ReconciliationMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L168),
[`RunawayFlow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L170),
[`Regulatory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L172),
[`RecoveryUncertain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L174),
and host-defined [`Custom`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L176)
codes. [`KillSwitchStateCertainty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L182)
is [`Uncertain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L185) until
restoration is confirmed, then [`Confirmed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L187).
Uncertain state denies new orders. Audit events classify
[`Activated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L196),
[`CancelProgress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L198), and
[`Cleared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L200) transitions
through [`KillSwitchEventKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L194).

[`KillSwitchOrderContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L278)
contains the order and exposure facts used for matching:
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L280),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L282),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L284),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L286),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L288),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L290),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L292),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L294),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L296),
[`current_position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L298),
[`adapter_session_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L300),
and [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L302).
[`from_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L307)
builds a prospective new-order context; the caller must supply the current
signed position and session identity for reduce-only/session scope checks.

Record cancellation attempts using
[`KillSwitchCancelResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L503),
whose [`switch_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L505),
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L507),
[`succeeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L509),
[`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L511),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L513),
[`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L515), and
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L517)
preserve identity and result evidence. The aggregate
[`KillSwitchCancelOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L207)
is [`NotRequired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L209),
[`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L211),
[`AllSucceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L213),
[`PartiallyFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L215),
or [`AllFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L217).
[`KillSwitchClear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L522)
contains [`switch_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L524),
[`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L526),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L528),
[`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L530),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L532), and
explicit [`force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L534)
flag. Start
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L539), which
requires clean cancellations, and opt into override only with
[`with_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L557).

Every state transition emits [`KillSwitchEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L566)
with [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L568),
[`switch_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L570),
[`scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L572),
[`mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L574),
[`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L576),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L578),
[`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L580),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L582),
[`affected_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L584),
[`captured_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L586),
[`affected_orders_truncated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L588),
[`cancel_attempted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L590),
[`cancel_succeeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L592),
[`cancel_failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L594),
[`cancel_outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L596),
[`state_confirmed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L598),
and [`forced`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L600).
[`KillSwitchDecisionReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L643)
classifies [`Allowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L645),
[`StateUncertain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L647),
[`RejectNew`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L649),
[`ReduceOnlyViolation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L651),
[`StrategyPaused`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L653), and
[`AdapterHardStop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L655).
The allocation-free [`KillSwitchDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L661)
exposes [`allow_new_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L663),
[`allow_cancels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L665),
[`reduce_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L667),
[`pause_strategy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L669),
[`hard_stop_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L671),
[`matched_switches`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L673),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L675), and
[`blocking_switch_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L677).
The registry's [`active_switches`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L764)
iterates currently active entries, and [`active_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L769)
returns their count. Expired/cleared records are not active blockers, but remain
available through the event/audit interfaces described above.

## Consumer admission and wiring

[`ExecutionEngine::configure_consumer_gate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/safety/consumer_gate.rs#L19) installs immutable route-to-market-scope bindings before start; [`submit_with_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/safety/consumer_gate.rs#L56) requires an explicit current [`ReadinessStamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60). Readiness admission is separate from quantitative risk and kill-switch decisions: all configured gates should be checked at the order boundary. Keep a clear order of operations in the host: validate request, evaluate scoped readiness, evaluate kill switches, evaluate risk, record required evidence, then dispatch only if every required decision allows it.

The corresponding [`amend_with_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/safety/consumer_gate.rs#L68)
requires the current readiness stamp for the amended request. Cancellation
remains separately available under the configured kill-switch policy so a
stale market-data gate cannot prevent risk-reducing cleanup.

### Fixed identifier capacities

The production-risk identifiers use [`PRODUCTION_RISK_POLICY_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L20) bytes for policy IDs and [`RISK_INSTRUMENT_GROUP_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L22) for instrument-group IDs. The independent kill-switch stores [`KILL_SWITCH_SESSION_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L19) bytes per session ID and [`KILL_SWITCH_ACTOR_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L21) per actor ID. These bounds are part of validation and checkpoint representation; callers should reject over-capacity identifiers instead of truncating them.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`ProductionRiskLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L114)

| Field | Meaning |
| --- | --- |
| [`max_order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L116) | Maximum quantity per submit or amend. |
| [`max_order_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L118) | Maximum normalized notional per submit or amend. |
| [`max_position_abs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L120) | Maximum projected absolute position. |
| [`max_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L126) | Maximum projected open-order count. |
| [`restricted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L136) | Reject every new/amend command matching this policy. |
| [`reduce_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L142) | Permit only strict exposure-reducing commands. |
| [`max_gross_exposure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L122) | Maximum projected gross exposure. |
| [`max_net_exposure_abs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L124) | Maximum projected absolute net exposure. |
| [`max_order_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L128) | Maximum submit/amend messages in a trailing one-second window. |
| [`max_cancel_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L130) | Maximum cancel messages in a trailing one-second window. |
| [`price_collar_ticks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L132) | Maximum absolute limit-price distance from reference price. |
| [`max_typical_qty_multiple_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L134) | Maximum quantity as basis points of typical quantity. |
| [`block_self_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L138) | Reject when the host self-trade hook reports a collision. |
| [`trading_window`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L140) | Optional UTC trading window. |
| [`max_loss`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L144) | Maximum absolute daily loss in normalized money units. |
| [`max_daily_drawdown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L146) | Maximum decline from peak daily PnL. |
| [`block_stale_market_data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L148) | Block new/amend commands on stale market data. |
| [`block_degraded_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L150) | Block new/amend commands on degraded adapter health. |
| [`block_degraded_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L152) | Block new/amend commands on degraded required persistence. |
| [`block_unavailable_risk_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L154) | Block new/amend commands when risk/ledger state is unavailable. |

### [`ProductionRiskPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L207)

| Field | Meaning |
| --- | --- |
| [`scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L211) | Scope matched by this policy. |
| [`priority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L213) | Lower values evaluate first and determine the primary rejection. |
| [`limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L215) | Configured limits and safety controls. |
| [`policy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L209) | Stable policy identifier included in every matching decision. |

### [`ProductionRiskCommand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L269)

| Field | Meaning |
| --- | --- |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L271) | Command kind. |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L273) | Client order id. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L275) | Trading account. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L277) | Execution route. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L279) | Strategy attribution. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L281) | Venue-native symbol. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L285) | Side for submit/amend; ignored for cancel. |
| [`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L287) | Order type for submit/amend; ignored for cancel. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L289) | New quantity for submit/amend; zero for cancel. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L291) | New limit/referenceable price; zero when not supplied. |
| [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L297) | Caller-supplied receive timestamp in nanoseconds. |
| [`instrument_group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L283) | Host-defined instrument group. |
| [`existing_quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L293) | Existing quantity replaced by an amend; zero otherwise. |
| [`existing_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L295) | Existing price replaced by an amend; zero otherwise. |

### [`ProductionRiskContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L379)

| Field | Meaning |
| --- | --- |
| [`duplicate_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L383) | True when client order id already exists in the relevant lifecycle. |
| [`open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L387) | Current open-order count for this scope. |
| [`current_position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L389) | Current signed position. |
| [`reference_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L395) | Current market/reference price. |
| [`market_data_stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L403) | True when required market data is stale. |
| [`persistence_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L407) | True when required command/event persistence is degraded. |
| [`risk_state_available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L381) | True when position, exposure, PnL, and open-order state is authoritative. |
| [`self_trade_risk`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L385) | Result from the host self-trade prevention hook. |
| [`current_gross_exposure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L391) | Current gross exposure, including the existing order on amend. |
| [`current_net_exposure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L393) | Current signed net exposure, including the existing order on amend. |
| [`typical_order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L397) | Typical order quantity used by fat-finger multiple checks. |
| [`daily_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L399) | Current daily realized plus marked PnL. |
| [`peak_daily_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L401) | Highest daily PnL observed before this decision. |
| [`adapter_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L405) | True when the selected execution adapter is degraded. |

### [`ProductionRiskDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L507)

| Field | Meaning |
| --- | --- |
| [`allowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L509) | True when every matching policy allowed the command. |
| [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L511) | Primary allow/reject reason. |
| [`scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L515) | Matching policy scope when available. |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L519) | Client order id. |
| [`observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L521) | Observed value associated with the primary reason. |
| [`limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L523) | Configured limit associated with the primary reason. |
| [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L525) | Caller-supplied command timestamp. |
| [`policy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L513) | Policy producing the primary rejection, or empty for engine-level failure. |
| [`command_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L517) | Command kind. |
| [`policy_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L527) | Risk policy-set version. |
| [`checked_policies`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L529) | Number of matching policies evaluated. |
| [`journal_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L531) | Journal outcome for this decision. |

### [`KillSwitchAffectedOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L372)

| Field | Meaning |
| --- | --- |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L374) | Client order id. |
| [`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L376) | Venue order id when known. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L378) | Trading account. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L380) | Route id. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L382) | Strategy id. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L384) | Venue-native symbol. |
| [`adapter_session_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L386) | Adapter/session identity. |

### [`KillSwitchActivation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L461)

| Field | Meaning |
| --- | --- |
| [`switch_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L463) | Switch lifecycle id. |
| [`scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L465) | Scope selected by the switch. |
| [`mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L467) | Operational mode. |
| [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L469) | Actor or system responsible for activation. |
| [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L471) | Structured activation reason. |
| [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L473) | Caller-supplied activation timestamp in nanoseconds. |
| [`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L475) | WAL sequence assigned to the activation record. |

## See also

- [Execution risk contracts](execution-risk-contracts.md)
- [Readiness admission](readiness-admission.md)
- [Execution engine and routes](execution-engine-and-routes.md)
- [Concurrent execution commands](concurrent-execution.md)
