# Execution operations, operator controls, and evidence

Operational APIs observe or govern execution behavior around the order lifecycle. They provide bounded metrics, authenticated operator command contracts, deterministic certification scenarios, and integrity-checked audit bundles. The host application remains responsible for identity authentication, authorization policy, durable storage, alert delivery, operational approval, and deciding whether a report is sufficient evidence for a release or venue connection.

## Execution SLO observations

[`ExecutionOperationalObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L216) is the input record for command outcomes, queue measurements, route health, and latency observations. Its [`ExecutionLatencyKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L19), [`ExecutionQueueKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L60), and [`ExecutionRouteHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L82) variants keep those dimensions separate. Command outcomes use [`ExecutionSubmitOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L97), [`ExecutionCancelOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L107), and [`ExecutionReplaceOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L117), with details carried by the corresponding observation structs.

[`ExecutionSloCollector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L605) aggregates the observations into [`ExecutionSloSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L526). Latency distributions are represented by [`ExecutionLatencyHistogram`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L370) and [`ExecutionLatencySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L348); queue and rate gauges are represented by [`ExecutionGaugeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L463) and [`ExecutionRateSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L483). [`ExecutionSloTargets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L913) expresses operator-selected thresholds, and [`ExecutionSloReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1187) reports violations using [`ExecutionSloViolationKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1110) and [`ExecutionSloViolationFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1161).

These aggregates are not a metrics exporter, clock source, or SLO definition for a particular deployment. The host controls sampling cadence, timestamp monotonicity, reset windows, labels, export, and alert action. Avoid combining samples with different clock domains or units. Treat threshold violations as observations for an operations policy, not as automatic cancellation unless the host explicitly wires that action.

Feed timestamped samples to [`observe_submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L675),
[`observe_cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L747),
[`observe_replace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L766),
[`observe_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L787),
and [`observe_operational`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L813).
The collector validates ordering before updating histograms/counters; invalid
samples return [`ExecutionMetricsError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L317)
without a partial metric update. Use `observe_fill` for additional partial fills
after the initial submit observation.

[`ExecutionSubmitObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L130),
[`ExecutionCancelObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L170),
and [`ExecutionReplaceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L193)
are timestamped command inputs. The submit record contains
[`submit_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L132),
[`send_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L134),
[`ack_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L136),
optional [`fill_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L138),
and [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L140);
create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L145)
and attach a fill using
[`with_fill_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L161).
Cancel and replace samples carry [`request_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L172),
[`ack_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L174),
and [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L176)
or [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L199);
construct them with [`ExecutionCancelObservation::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L181)
and [`ExecutionReplaceObservation::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L204).
All timestamps must use one host-monotonic clock domain. Invalid samples return
[`ExecutionMetricsError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L317):
[`MissingTimestamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L319),
[`NonMonotonicTimestamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L321),
[`WalSequenceAhead`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L323),
or [`InvalidObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L325).
[`ExecutionRouteHealthSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L511)
reports [`current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L513),
[`observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L515),
[`transitions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L517),
[`degraded_observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L519),
and [`disconnected_observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L521).
This collector summary reports supplied samples and is not a transport health probe.

## Timestamp traces and discipline

[`NormalizedOrderType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L55)
holds canonical [`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L57)
and [`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L59).
[`normalize_order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L63)
validates both against [`VenueOrderCapabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L16)
and returns a risk rejection when either is unsupported; it does not map values
to a venue wire protocol.

[`ExecutionTelemetry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L95)
is a lightweight counter snapshot with [`command_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L97),
[`report_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L99),
[`latency_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L101),
[`min_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L103),
[`max_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L105),
and [`total_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L107).
[`record_latency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L112)
updates saturating aggregates; [`average_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L124)
returns zero before the first sample.

[`TimestampSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L136)
records provenance as [`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L139),
[`SystemClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L141),
[`MonotonicClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L143),
[`HardwareClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L145),
[`Venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L147),
[`DropCopy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L149),
[`Journal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L151),
[`Checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L153),
or [`External`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L155).
[`TimestampPointKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L161)
labels [`StrategyDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L163),
[`OmsReceive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L165),
[`WalAppend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L167),
[`AdapterSend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L169),
[`Exchange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L171),
[`OmsReceiveReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L173),
[`DropCopyReceive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L175),
and [`Checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L177)
points. Sources identify provenance; they do not synchronize clock domains.

[`ExecutionTimestampSources`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L183)
assigns provenance separately to each timestamp:
[`strategy_decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L185),
[`oms_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L187),
[`wal_append`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L189),
[`adapter_send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L191),
[`exchange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L193),
[`oms_receive_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L195),
[`drop_copy_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L197),
and [`checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L199).
[`ExecutionTimestampTrace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L205)
contains corresponding nanosecond values in
[`strategy_decision_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L207),
[`oms_receive_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L209),
[`wal_append_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L211),
[`adapter_send_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L213),
[`exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L215),
[`oms_receive_report_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L217),
[`drop_copy_receive_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L219),
[`checkpoint_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L221),
and [`sources`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L223).
Build incrementally with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L228),
[`from_order_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L252),
[`with_strategy_decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L259),
[`with_oms_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L270),
[`with_wal_append`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L277),
[`with_adapter_send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L284),
[`with_exchange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L291),
[`with_oms_receive_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L298),
[`with_drop_copy_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L309),
and [`with_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L320).
[`observe_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L327)
adds event-sourced timestamps. Derive optional stage durations with
[`latency_attribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L338);
missing, zero, or out-of-order endpoints remain absent rather than becoming a
negative duration.

[`ExecutionLatencyAttribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L369)
contains optional strategy-to-OMS, OMS-to-WAL, WAL-to-adapter, adapter-to-
exchange, exchange-to-report, report-to-drop-copy, report-to-checkpoint, and
end-to-end durations in nanoseconds. Validate the trace with
[`TimestampDisciplineConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L391)
using [`max_clock_skew_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L393),
[`require_internal_monotonic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L395),
and [`require_exchange_timestamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L397).
[`TimestampDisciplineIssueKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L413)
classifies [`MissingTimestamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L415),
[`NonMonotonic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L417),
and [`ClockSkewExceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L419).
Each [`TimestampDisciplineIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L425)
identifies [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L427),
[`first`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L429),
[`second`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L431),
[`first_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L433),
[`second_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L435), and
[`delta_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L437).
[`TimestampDisciplineReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L443)
aggregates [`issue_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L445),
[`max_clock_skew_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L447),
and [`issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L449);
[`is_clean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L454)
reports whether validation found anything. The host chooses the skew budget and
clock conversion policy; validation does not correct timestamps.

## Operator command authorization and audit

[`ExecutionOperatorAuthorization`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L132) captures an actor and permission set. [`ExecutionOperatorPermission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L63) and [`ExecutionOperatorPermissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L100) model granted command capabilities. [`ExecutionOperatorCommand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L287) combines a stable command ID, scope, action, actor authorization, and reason. The command constructor [`from_reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L326) helps build a complete command record; it does not authenticate the actor. The application must verify the source identity and permission grants before constructing/dispatching an authorized command.

[`ExecutionOperatorController`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L908) executes controls through a host-supplied [`ExecutionOperatorServices`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L666) implementation and an audit sink. [`execute`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L1068) returns an [`ExecutionOperatorOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L402) and [`ExecutionOperatorReceipt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L455), while [`ExecutionOperatorStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L360) and [`ExecutionOperatorFailureCode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L375) provide machine-readable result categories. The controller's bounded receipt capacity and [`ExecutionStuckOrderBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L874) make capacity outcomes explicit.

Persist command records through [`ExecutionOperatorAuditSink`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L491). [`InMemoryExecutionOperatorAudit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L513) is volatile and useful for tests; [`FileExecutionOperatorAudit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L570) is file-backed and exposes [`replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L625). The file sink does not replace secure filesystem permissions, backup, access review, or tamper-resistant centralized audit storage.

The host-supplied [`ExecutionOperatorActorId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L32)
is a bounded ASCII alias. [`ExecutionOperatorCommandId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L37)
is constructed with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L45),
which rejects zero, and read with [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L54).
[`ExecutionOperatorOrderScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L178)
selects [`Global`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L180),
[`Route`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L182),
[`Account`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L184),
[`Strategy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L186),
[`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L188),
or [`Order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L190)
work. [`ExecutionOperatorAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L196)
contains the typed control commands, including pause/resume, route drain/restore,
scoped cancel, recovery, reconciliation, export, stuck-order inspection, WAL
rotation, checkpoint, route-health, and kill-switch actions. The controller
checks the action's permission and appends an intent before dispatch.

Each [`ExecutionOperatorAuditRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L473)
stores [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L475),
[`command`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L477),
[`actor_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L479),
[`authorization_permissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L481),
[`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L483),
[`recorded_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L485),
and [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L487).
The non-exhaustive [`ExecutionOperatorError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L802)
distinguishes invalid IDs/time/reason/capacity, command regression or collision,
receipt/audit capacity, intent/outcome audit failures, repair-required state,
audit I/O/corruption/sequence errors, completion-time regression, and core
identifier errors. An outcome-audit failure occurs after dispatch and pauses
submissions; repair that evidence before retrying a non-idempotent action.

Deployment-owned actions are supplied through
[`ExecutionOperatorServices`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L666).
[`NoExternalExecutionOperatorServices`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L716)
intentionally returns [`ExecutionOperatorServiceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L779)
for reconciliation, audit export, WAL rotation, checkpoint, and kill-switch
clear; construct a service error with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L786).
This makes unsupported deployment operations explicit instead of silently
pretending they succeeded.

## Venue certification scenarios

[`CertificationVenue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L640) is a deterministic scripted venue used to exercise OMS and adapter behavior. [`CertificationVenueConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L261) defines bounds and behavior; [`CertificationScenario`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L129) and [`CertificationScenarioKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L55) describe scripted outcomes, including races. Use [`enqueue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L703) or [`enqueue_all`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L722) to install bounded scenarios, and inspect [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L751), retained [`CertificationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L405) records, and [`CertificationTranscriptEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L434) values.

This venue can verify deterministic behavior under its configured script. It cannot certify a broker, exchange, FIX counterparty, network, credential set, or regulatory workflow. Live provider certification requires external evidence and procedures.

The non-exhaustive [`CertificationCommandKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L28)
labels [`Submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L30),
[`Cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L32),
[`Amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L34),
[`Poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L36),
or [`Recover`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L38)
operations expected by a scenario. [`CertificationRaceOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L44)
models the post-fill request response as [`Ack`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L46)
or [`Reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L48).
Each consumed scenario returns [`CertificationStepResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L425),
either [`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L427)
or [`InjectedFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L429),
which distinguishes expected simulated behavior from an injected provider error.

[`CertificationVenueError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L340)
distinguishes invalid bounds, full scenario/order/pending-report storage,
sequence exhaustion, exhausted or mismatched scripts, unknown orders, invalid
scenario state, and insufficient retained report history. Treat these as
scenario or harness failures; they are not live-venue errors. The immutable
[`CertificationCoverage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L483)
offers [`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L490),
[`count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L495),
[`is_complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L500),
and [`mask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L505)
for built-in scenario progress. [`CertificationVenueSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L512)
exposes connection/degradation, sequence and poll counters, remaining scenario
and retained-report counts, eviction counts, delivery delay, and coverage
through read-only accessors such as [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L531),
[`remaining_scenarios`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L551),
[`retained_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L563),
and [`coverage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L583).

Create the actor/permission pair through
[`ExecutionOperatorAuthorization::from_actor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L154)
when actor identity arrives as text; invalid or over-capacity identifiers fail
construction. [`InMemoryExecutionOperatorAudit::remaining_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L540)
reports how many records it can still retain. Read completed command
[`receipts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L1001)
from the controller. [`restore_engine_controls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L1010)
replays only local pause/drain/degraded-route controls into the engine; it does
not reissue cancel, export, checkpoint, or kill-switch-clear side effects.
[`CertificationVenue::clear_script`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L741)
discards unconsumed scripted certification scenarios without changing the
simulated venue state.

## Incident audit bundles

[`ExecutionAuditBundleRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L282) identifies an incident and its requested time range/profile. Attach [`ExecutionAuditArtifact`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L189) inputs from files or bytes; each artifact has a declared [`ExecutionAuditArtifactKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L31). [`ExecutionAuditBundleConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L359) selects an export root and resource limits. [`ExecutionAuditBundleExporter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L727) stages and writes the bundle, returning [`ExecutionAuditBundleReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L463). Verify the result with [`verify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L883), which returns [`ExecutionAuditBundleVerification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L524); failures use [`ExecutionAuditBundleError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L580).

The evidence-coverage setting is [`ExecutionAuditBundleProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L129): [`ProductionIncident`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L132) requires the production incident evidence classes, while [`Custom`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L134) checks only explicitly required artifacts. [`as_str`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L139) returns the stable manifest spelling. [`ExecutionAuditTimeRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L157) represents an inclusive Unix-nanosecond window; construct with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L166), then read [`start_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L171) and [`end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L176). The constructor preserves inputs; export validates range ordering.

Build artifacts with [`ExecutionAuditArtifact::from_file`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L213)
or [`from_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L230),
and attach a non-sensitive manifest [`with_source_label`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L245).
The artifact's [`bundle_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L265)
is a relative destination inside the bundle; [`source_label`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L270)
is a logical label, not a filesystem path. Append request inputs with
[`push_artifact`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L327).
The request's [`incident_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L332)
is copied into the generated manifest. After export, read the installed
[`bundle_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L477),
[`manifest_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L482),
and [`incident_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L487)
from the report; the independent verification result exposes its verified
[`bundle_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L537)
and [`incident_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L542).

Bundle checksums and manifest verification show that packaged bytes match the generated bundle metadata. They do not prove that source artifacts were complete, truthful, authorized for disclosure, or collected from an authoritative system. Apply data-retention, privacy, and access policy before exporting incident evidence.

### Operator identity and audit-bundle defaults

Operator control stores actor IDs in the fixed bound [`EXECUTION_OPERATOR_ACTOR_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L26). The audit bundle's [`PRODUCTION_REQUIRED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L64) artifact set identifies evidence required by its production profile. [`DEFAULT_MAX_ARTIFACTS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L371), [`DEFAULT_MAX_ARTIFACT_BYTES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L373), [`DEFAULT_MAX_TOTAL_BYTES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L375), [`DEFAULT_MAX_MANIFEST_BYTES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L377), and [`DEFAULT_COPY_BUFFER_BYTES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L379) bound default collection and copying. These are constructor defaults; deployments can choose stricter limits through the corresponding configuration values.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`VenueOrderCapabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L16)

| Field | Meaning |
| --- | --- |
| [`market`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L18) | Market orders are supported. |
| [`limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L20) | Limit orders are supported. |
| [`stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L22) | Stop orders are supported. |
| [`stop_limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L24) | Stop-limit orders are supported. |
| [`tif_gtd`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L34) | GTD orders are supported. |
| [`tif_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L26) | Day orders are supported. |
| [`tif_gtc`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L28) | GTC orders are supported. |
| [`tif_ioc`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L30) | IOC orders are supported. |
| [`tif_fok`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L32) | FOK orders are supported. |

### [`ExecutionLatencyAttribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L369)

| Field | Meaning |
| --- | --- |
| [`strategy_to_oms_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L371) | Strategy decision to OMS receive latency. |
| [`oms_to_wal_append_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L373) | OMS receive to WAL append latency. |
| [`wal_to_adapter_send_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L375) | WAL append to adapter send latency. |
| [`adapter_to_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L377) | Adapter send to exchange timestamp latency. |
| [`exchange_to_oms_report_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L379) | Exchange timestamp to OMS report receive latency. |
| [`oms_report_to_drop_copy_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L381) | OMS report receive to drop-copy receive latency. |
| [`report_to_checkpoint_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L383) | OMS report receive to checkpoint latency. |
| [`end_to_end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_telemetry.rs#L385) | First observed timestamp to last observed timestamp latency. |

### [`ExecutionOperatorReceipt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L455)

| Field | Meaning |
| --- | --- |
| [`command`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L457) | Original command. |
| [`actor_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L459) | Authenticated actor. |
| [`authorization_permissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L461) | Permission set supplied by the host for the original decision. |
| [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L463) | Final command status. |
| [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L467) | Typed action outcome. |
| [`completed_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L465) | Completion timestamp supplied to [`ExecutionOperatorController::execute`]. |

### [`ExecutionOperationalObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L216)

| Field | Meaning |
| --- | --- |
| [`now_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L218) | Observation timestamp in nanoseconds. |
| [`adapter_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L220) | Adapter work queue depth. |
| [`command_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L222) | OMS command queue depth. |
| [`checkpoint_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L232) | Timestamp of the latest validated checkpoint when known. |
| [`route_health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L238) | Current route/session health. |
| [`event_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L224) | Canonical execution-event queue depth. |
| [`wal_head_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L226) | Latest appended WAL sequence. |
| [`wal_durable_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L228) | Latest durably synchronized WAL sequence. |
| [`wal_durable_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L230) | Timestamp of the latest durable WAL progress when known. |
| [`recovery_duration_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L234) | Most recent recovery-cycle duration when sampled. |
| [`reconciliation_mismatch_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L236) | Current reconciliation mismatch count. |
| [`drop_copy_lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L240) | Current receive-minus-exchange drop-copy lag when known. |

### [`ExecutionLatencySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L348)

| Field | Meaning |
| --- | --- |
| [`count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L350) | Recorded sample count. |
| [`min_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L352) | Minimum observed value in nanoseconds. |
| [`max_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L360) | Maximum observed value in nanoseconds. |
| [`p50_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L354) | Approximate 50th percentile upper bound in nanoseconds. |
| [`p95_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L356) | Approximate 95th percentile upper bound in nanoseconds. |
| [`p99_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L358) | Approximate 99th percentile upper bound in nanoseconds. |
| [`mean_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L362) | Arithmetic mean in nanoseconds. |

### [`ExecutionRateSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L483)

| Field | Meaning |
| --- | --- |
| [`numerator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L485) | Events matching the rate numerator. |
| [`denominator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L487) | Total eligible events. |
| [`parts_per_million`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L489) | Saturating rate in parts per million. |

### [`ExecutionSloReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1187)

| Field | Meaning |
| --- | --- |
| [`violations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1193) | Machine-readable violation flags. |
| [`objectives_evaluated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1189) | Number of enabled objectives evaluated. |
| [`objectives_violated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L1191) | Number of enabled objectives that failed. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`CertificationScenario`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L129)

| Variant field | Meaning |
| --- | --- |
| [`Reject.reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L135) | Structured rejection reason. |
| [`Reject.text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L137) | Bounded provider diagnostic. |
| [`PartialFill.quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L142) | Fill quantity; must be less than the submitted quantity. |
| [`PartialFill.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L144) | Fill price. |
| [`FullFill.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L149) | Fill price. |
| [`CancelReject.text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L156) | Bounded provider diagnostic. |
| [`ReplaceReject.text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L163) | Bounded provider diagnostic. |
| [`CancelReplaceRace.fill_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L170) | Fill price. |
| [`CancelReplaceRace.outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L172) | Request result delivered after the fill. |
| [`DuplicateReports.copies`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L177) | Number of duplicate copies to emit. |
| [`Resend.from_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L188) | First retained sequence to resend. |
| [`SequenceReset.next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L193) | Next report sequence; must be greater than zero. |
| [`SlowVenue.polls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L200) | Deterministic delivery delay in poll calls. |
| [`MalformedProviderResponse.text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L205) | Bounded decoding or validation diagnostic. |
| [`CancelReplaceRace.fill_quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L168) | Fill quantity applied before the request result. |

### [`ExecutionOperatorOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L402)

| Field | Meaning |
| --- | --- |
| [`selected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L404) | Objects selected before dispatch. |
| [`attempted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L406) | Actions attempted. |
| [`succeeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L408) | Actions that succeeded. |
| [`failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L410) | Actions that failed. |
| [`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L412) | Canonical execution events emitted into the caller buffer. |
| [`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L414) | Deployment-specific numeric result, such as checkpoint or segment id. |
| [`failure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L416) | Stable failure classification. |

### [`ExecutionOperatorServiceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L779)

| Field | Meaning |
| --- | --- |
| [`code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L781) | Stable failure class. |

### [`ExecutionReplaceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L193)

| Field | Meaning |
| --- | --- |
| [`request_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L195) | Replace request timestamp in nanoseconds. |
| [`ack_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L197) | Replace acknowledgement/rejection receipt timestamp in nanoseconds. |

### [`ExecutionGaugeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L463)

| Field | Meaning |
| --- | --- |
| [`current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L465) | Latest observed value. |
| [`max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L467) | Maximum observed value since reset. |
| [`observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/execution_slo.rs#L469) | Number of observations. |

### [`ExecutionOperatorAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L196)

| Variant field | Meaning |
| --- | --- |
| [`InspectStuckOrders.scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L218) | Selection scope. |
| [`InspectStuckOrders.stale_after_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L220) | Minimum age relative to command issue time. |
| [`MarkRouteDegraded.route`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L229) | Complete route key. |
| [`MarkRouteDegraded.degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L231) | True to degrade, false to restore. |
| [`ClearKillSwitch.switch_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L236) | Stable kill-switch activation identity. |
| [`ClearKillSwitch.force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/operator_control.rs#L238) | Explicitly permit forced clear when policy and host authorization allow it. |

### [`CertificationVenueError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L340)

| Variant field | Meaning |
| --- | --- |
| [`ScriptExhausted.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L354) | Operation that required a scenario. |
| [`UnexpectedCommand.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L359) | Operation expected by the next scenario. |
| [`UnexpectedCommand.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/certification_venue.rs#L361) | Operation invoked by the adapter host. |

### [`ExecutionAuditBundleError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L580)

| Variant field | Meaning |
| --- | --- |
| [`ArtifactCapacityExceeded.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L596) | Observed entry count. |
| [`ArtifactCapacityExceeded.maximum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L598) | Configured entry ceiling. |
| [`ArtifactTooLarge.path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L603) | Logical artifact or filesystem path. |
| [`ArtifactTooLarge.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L605) | Observed byte count. |
| [`ArtifactTooLarge.maximum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L607) | Configured per-artifact byte ceiling. |
| [`BundleTooLarge.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L612) | Observed or conservatively saturated aggregate byte count. |
| [`BundleTooLarge.maximum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L614) | Configured aggregate byte ceiling. |
| [`MissingRequiredArtifact.kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L619) | Evidence class whose source is missing. |
| [`MissingRequiredArtifact.path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L621) | Missing source or logical artifact path. |
| [`DigestMismatch.path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L636) | Manifest or artifact path whose bytes failed verification. |
| [`Io.operation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L641) | Static filesystem operation description. |
| [`Io.path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L643) | Filesystem path involved in the failed operation. |
| [`Io.message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L645) | Operating-system error text. |

## See also

- [Execution ledger, drop copy, and reconciliation](execution-ledger-and-drop-copy.md)
- [Execution engine and routes](execution-engine-and-routes.md)
- [Production risk and kill-switch contracts](production-risk-and-kill-switch.md)
- [Execution latency and observability](runtime-observability.md)
