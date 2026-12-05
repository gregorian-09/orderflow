# FIX adapter certification harness

The FIX certification module evaluates a FIX execution profile and adapter against explicit scenarios, expected transcript frames, capability claims, and host-supplied latency/allocation evidence. It is deterministic local conformance infrastructure. It does not connect to a broker, make a regulatory finding, or certify a counterparty integration.

## Scenario coverage

[`FixCertificationScenario`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L25) enumerates required behaviors: session lifecycle, heartbeat/liveness, sequence-gap recovery, peer resend, duplicate execution reports, partial fills, cancel/replace races, disconnect/reconnect recovery, malformed messages, session/business rejects, and bounded backpressure. [`FixCertificationScenario::ALL`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L56) provides the stable default inventory; [`as_str`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L73) supplies stable identifiers for reports and CI output.

Application support claims use [`FixCertificationCapability`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L95), covering order types, time-in-force values, amend support, and native client-order identity. A capability is only successful when it is both advertised by [`ExecutionCapabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L155) and explicitly exercised by the harness. An advertised capability is not evidence that the live counterparty supports it.

## Configure the suite and record evidence

[`FixCertificationConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L435) defaults to all required scenarios and requires latency evidence, allocation evidence, and a complete transcript. Its builders allow a deliberately smaller local suite, explicit required capabilities, bounded retained failure detail, and optional latency/allocation thresholds. [`FixCertificationHarness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L657)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L676) rejects blank profile names, empty required scenario sets, and zero failure capacity.

Use [`with_required_scenarios`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L470)
to change the mandatory scenario list and [`required_scenarios`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L529)
to read it back. A report exposes its [`profile_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L595),
[`unsupported_capabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L630),
and [`unexercised_capabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L635)
along with the metrics described below. Unsupported means the profile did not
advertise a required capability; unexercised means it advertised one without a
passing scenario that exercises it.

Record scenario outcomes with [`record_scenario`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L710), or compare an observed session transcript with [`assert_transcript`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L742). A transcript expectation uses [`FixFrameExpectation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L297), [`FixExpectedField`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L270), and [`FixTranscriptDirection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L17). For example, this expectation describes one outbound NewOrderSingle (`35=D`) at sequence 1:

```rust
use of_execution_adapters::fix::{FixExpectedField, FixFrameExpectation};
use of_fix::FixTranscriptDirection;

let expected = FixFrameExpectation::new(FixTranscriptDirection::Outbound, b"D".to_vec())
    .with_sequence(1)
    .with_field(FixExpectedField::new(35, b"D".to_vec()));
```

Mark an advertised capability exercised with [`exercise_capability`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L785). Supply latency samples through [`record_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L790) and externally measured allocation totals through [`set_allocation_evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L795). The harness does not instrument allocator calls itself; the host profiler owns that measurement and must identify workload/message count consistently.

## Read the report

[`report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L800) builds [`FixCertificationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L578) from the recorded outcomes, advertised capabilities, and [`FixTranscriptMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L262). Inspect [`passed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L605), [`scenarios`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L610), [`missing_scenarios`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L615), [`failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L620), unsupported/unexercised capabilities, evidence summaries, transcript metrics, and dropped failure-detail count. [`FixCertificationFailureKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L189) distinguishes message/assertion errors, bound failures, capability gaps, missing evidence, latency/allocation thresholds, incomplete transcripts, and custom profile failures. Harness/configuration errors are [`FixCertificationHarnessError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1044).

The [`FixCertificationFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L230) values in `failures` are bounded to the configured maximum; when the limit is reached the report tracks omitted details separately. A report that passes proves only that the recorded assertions and supplied evidence satisfy the selected configuration. It does not validate scenario authenticity, guarantee all live timing/race conditions were exercised, or prove counterparty certification.

[`FixCertificationScenarioResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L541)
is one result row. Read its [`scenario`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L551),
[`passed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L556),
[`assertions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L561),
[`transcript_frames`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L566),
and [`failure_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L571).
[`FixCertificationLatencyEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L350)
accumulates externally sampled nanosecond values through
[`record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L359),
with [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L371),
[`min_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L376),
[`max_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L381), and
[`average_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L386)
accessors. [`FixCertificationAllocationEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L397)
wraps host-measured message count, hot-path allocation count, and allocated bytes;
construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L405)
and read the measurements through [`measured_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L418),
[`hot_path_allocations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L423),
and [`hot_path_allocated_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L428).
The harness accepts these as supplied evidence and does not independently measure them.

## Scripted transport and clock

[`FixScriptedTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1178) implements the production adapter's [`FixFrameTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L66) seam with bounded inbound/outbound frames and deterministic failure injection. Use [`FixScriptedTransportConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1076), [`enqueue_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1224), and [`fail_next`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1240) to control test behavior. Its transcript and captured outbound frames are local test evidence, not network traces.

The harness can inspect queued [`inbound_frames`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1255)
and archived [`outbound_frames`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1260),
then clear the outbound archive with
[`clear_outbound_frames`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1270).
[`FixCertificationClock::set_sending_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1390)
replaces the encoded FIX timestamp bytes for subsequent samples; it does not
advance monotonic time, which is controlled separately by
[`advance_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1384).

[`FixScriptedTransportFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1118)
injects the next [`Connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1120),
[`Send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1122),
[`Receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1124), or
[`Disconnect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1126)
failure. [`FixScriptedTransportError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1132)
distinguishes zero capacity, disconnected calls, inbound/outbound bound exhaustion,
short receive buffers, injected failures, and transcript validation. A short buffer
reports required and available frame bytes without silently truncating a frame.
[`FixCertificationClockError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1397)
means its configured FIX sending-time value does not fit the caller's destination;
increase the buffer or correct the test fixture rather than accepting a partial value.

[`FixCertificationClock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1360) implements [`FixTimeSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L125) using explicitly advanced monotonic time and configured sending-time bytes. Advance with [`advance_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1384); the harness does not sleep or depend on wall-clock timing.

## See also

- [FIX execution adapter](fix-execution-adapter.md)
- [FIX codec and session contracts](fix-codec-and-session.md)
- [Execution operations and evidence](execution-operations.md)
