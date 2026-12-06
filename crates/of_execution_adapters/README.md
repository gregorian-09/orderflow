# `of_execution_adapters`

[![Crates.io](https://img.shields.io/crates/v/of_execution_adapters.svg)](https://crates.io/crates/of_execution_adapters)
[![Docs.rs](https://docs.rs/of_execution_adapters/badge.svg)](https://docs.rs/of_execution_adapters)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

`of_execution_adapters` contains optional execution adapter infrastructure for
Orderflow venues, brokers, and execution protocols.

This crate is separate from [`of_execution`](../of_execution/README.md) so provider-specific dependencies
can remain feature-gated and so the core execution engine does not depend on a
particular broker SDK, FIX stack, REST client, WebSocket implementation, or
native transport.

Current FIX surfaces:

- [`FixTransportExecutionAdapter`](src/fix/live.rs#L806): a live, transport-injected FIX 4.2/4.4
  execution runtime built on [`of_fix`](../of_fix/README.md);
- [`StandardFixExecutionProfile`](src/fix/live.rs#L393): standard order-entry/report mapping that can
  be replaced with a venue-certified profile;
- [`FixExecutionAdapter`](src/fix/fix_shell.rs#L13): the original fail-closed compatibility shell.

## Package Version and Release Scope

This crate declares version `0.2.1` in [`Cargo.toml`](Cargo.toml#L3). The
Orderflow `0.6.0` release notes list `of_execution_adapters 0.2.1` as the
candidate version; see the [release notes](../../RELEASE_NOTES.md) for the
coordinated release scope. The API index below documents the current checkout.

`of_execution_adapters 0.1.0` was published with Orderflow `0.4.0`. Version
`0.2.0` added the transport-injected FIX runtime, standard profile,
request/report mapping, durable resend hooks, recovery context, operational
health and metrics, and deterministic certification harness. These additions
do not claim counterparty certification: provider-specific behavior remains
the host's responsibility and must be verified against venue evidence.

The [`fix`](Cargo.toml#L22) integration remains opt-in and depends on
[`of_execution`](../of_execution/README.md),
[`of_execution_core`](../of_execution_core/README.md), and
[`of_fix`](../of_fix/README.md). Compatibility shells stay fail closed until
the required live boundaries are configured.

An application that uses the example below should declare the crates whose
types it imports directly, with versions aligned to its release:

```toml
[dependencies]
of_execution = "0.2.1"
of_execution_core = "0.2.0"
of_execution_adapters = { version = "0.2.1", features = ["fix"] }
of_fix = "0.1.0"
```

## Design Goals

- Keep provider-specific code outside the execution core.
- Keep optional transports behind feature flags.
- Map provider reports into canonical [`ExecutionEvent`](../of_execution_core/src/contracts/execution_core_orders.rs#L290) values.
- Fail closed until a transport, clock, profile, and recovery policy are wired.
- Expose honest capabilities and health.
- Preserve low-latency typed request/report boundaries.
- Avoid claiming venue production readiness without certification evidence.

## Feature Flags

| Feature | Default | Purpose |
| --- | --- | --- |
| [`fix`](Cargo.toml#L22) | no | Enables [`of_execution_adapters::fix`](src/lib.rs#L12) and its `of_fix` parser bridge |

The crate has `default = []`. Consumers opt in to provider integrations explicitly:

```toml
[dependencies]
of_execution_adapters = { version = "0.2.1", features = ["fix"] }
```

## Public API Reference

This index links each public type and module-level item to its declaration. Public fields, enum variants, trait methods, and inherent methods link to their exact source lines. The [`fix`](Cargo.toml#L22) feature is required for every item in this index.

### [`src/fix/certification.rs`](src/fix/certification.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`FixCertificationScenario`](src/fix/certification.rs#L25) | Required deterministic FIX certification scenarios. | [`FixCertificationScenario::SessionLifecycle`](src/fix/certification.rs#L27) — Connect, Logon, Ready, Logout, and physical disconnect lifecycle.<br>[`FixCertificationScenario::HeartbeatLiveness`](src/fix/certification.rs#L29) — Heartbeat, TestRequest, correlated Heartbeat, and liveness timeout.<br>[`FixCertificationScenario::SequenceGapRecovery`](src/fix/certification.rs#L31) — Future inbound sequence detection and ordered gap recovery.<br>[`FixCertificationScenario::PeerResend`](src/fix/certification.rs#L33) — Peer ResendRequest handling with replay and SequenceReset gap fills.<br>[`FixCertificationScenario::DuplicateExecutionReport`](src/fix/certification.rs#L35) — Possible-duplicate execution report suppression and identity behavior.<br>[`FixCertificationScenario::PartialFill`](src/fix/certification.rs#L37) — New, partial-fill, and full-fill execution progression.<br>[`FixCertificationScenario::CancelRace`](src/fix/certification.rs#L39) — Cancel acknowledgement/rejection and cancel-versus-fill races.<br>[`FixCertificationScenario::ReplaceRace`](src/fix/certification.rs#L41) — Replace acknowledgement/rejection and replace-versus-fill races.<br>[`FixCertificationScenario::DisconnectReconnect`](src/fix/certification.rs#L43) — Abnormal disconnect, reconnect, sequence restore, and open-order recovery.<br>[`FixCertificationScenario::MalformedMessage`](src/fix/certification.rs#L45) — Invalid framing, checksum, body length, required fields, and values.<br>[`FixCertificationScenario::SessionReject`](src/fix/certification.rs#L47) — Session Reject tag 3 mapping and safe degradation.<br>[`FixCertificationScenario::BusinessReject`](src/fix/certification.rs#L49) — BusinessMessageReject tag j mapping and safe degradation.<br>[`FixCertificationScenario::BackpressureAndBounds`](src/fix/certification.rs#L51) — Frame, queue, retained-gap, resend-work, and output backpressure bounds.<br>[`FixCertificationScenario::ALL`](src/fix/certification.rs#L56) — Complete required scenario inventory in stable report order.<br>[`FixCertificationScenario::as_str`](src/fix/certification.rs#L73) — Stable scenario identifier for reports and CI output. |
| `enum` [`FixCertificationCapability`](src/fix/certification.rs#L95) | FIX application capability that certification can require and exercise. | [`FixCertificationCapability::Market`](src/fix/certification.rs#L97) — Market order submission.<br>[`FixCertificationCapability::Limit`](src/fix/certification.rs#L99) — Limit order submission.<br>[`FixCertificationCapability::Stop`](src/fix/certification.rs#L101) — Stop order submission.<br>[`FixCertificationCapability::StopLimit`](src/fix/certification.rs#L103) — Stop-limit order submission.<br>[`FixCertificationCapability::Day`](src/fix/certification.rs#L105) — Day time-in-force.<br>[`FixCertificationCapability::GoodTillCancel`](src/fix/certification.rs#L107) — Good-till-cancel time-in-force.<br>[`FixCertificationCapability::ImmediateOrCancel`](src/fix/certification.rs#L109) — Immediate-or-cancel time-in-force.<br>[`FixCertificationCapability::FillOrKill`](src/fix/certification.rs#L111) — Fill-or-kill time-in-force.<br>[`FixCertificationCapability::GoodTillDate`](src/fix/certification.rs#L113) — Good-till-date time-in-force.<br>[`FixCertificationCapability::Amend`](src/fix/certification.rs#L115) — Cancel/replace support.<br>[`FixCertificationCapability::NativeClientOrderId`](src/fix/certification.rs#L117) — Native preservation of caller client-order ids.<br>[`FixCertificationCapability::ALL`](src/fix/certification.rs#L122) — Complete capability inventory in stable report order.<br>[`FixCertificationCapability::as_str`](src/fix/certification.rs#L153) — Stable capability identifier for reports and CI output. |
| `enum` [`FixCertificationFailureKind`](src/fix/certification.rs#L189) | Certification assertion failure category. | [`FixCertificationFailureKind::MissingFrame`](src/fix/certification.rs#L191) — An expected frame was absent.<br>[`FixCertificationFailureKind::UnexpectedFrame`](src/fix/certification.rs#L193) — More frames were observed than the exact transcript allowed.<br>[`FixCertificationFailureKind::Direction`](src/fix/certification.rs#L195) — Frame direction did not match.<br>[`FixCertificationFailureKind::MessageType`](src/fix/certification.rs#L197) — Message type did not match.<br>[`FixCertificationFailureKind::Sequence`](src/fix/certification.rs#L199) — Message sequence number did not match.<br>[`FixCertificationFailureKind::MissingTag`](src/fix/certification.rs#L201) — A required FIX tag was absent.<br>[`FixCertificationFailureKind::TagValue`](src/fix/certification.rs#L203) — A FIX tag value did not match.<br>[`FixCertificationFailureKind::MalformedFrame`](src/fix/certification.rs#L205) — A frame could not be parsed and validated.<br>[`FixCertificationFailureKind::Behavior`](src/fix/certification.rs#L207) — Adapter behavior or returned event did not match the scenario.<br>[`FixCertificationFailureKind::BoundNotEnforced`](src/fix/certification.rs#L209) — A configured capacity was not enforced.<br>[`FixCertificationFailureKind::CapabilityNotAdvertised`](src/fix/certification.rs#L211) — A required advertised capability was missing.<br>[`FixCertificationFailureKind::CapabilityNotExercised`](src/fix/certification.rs#L213) — An advertised capability was not exercised.<br>[`FixCertificationFailureKind::LatencyEvidenceMissing`](src/fix/certification.rs#L215) — Required latency evidence was absent.<br>[`FixCertificationFailureKind::AllocationEvidenceMissing`](src/fix/certification.rs#L217) — Required allocation evidence was absent.<br>[`FixCertificationFailureKind::LatencyLimitExceeded`](src/fix/certification.rs#L219) — Observed latency exceeded the configured certification threshold.<br>[`FixCertificationFailureKind::AllocationLimitExceeded`](src/fix/certification.rs#L221) — Observed allocation count or bytes exceeded a configured threshold.<br>[`FixCertificationFailureKind::TranscriptIncomplete`](src/fix/certification.rs#L223) — Transcript records/raw bytes were dropped or evicted.<br>[`FixCertificationFailureKind::Custom`](src/fix/certification.rs#L225) — Harness failure supplied by a profile-specific scenario. |
| `struct` [`FixCertificationFailure`](src/fix/certification.rs#L230) | One bounded certification failure. | [`FixCertificationFailure::new`](src/fix/certification.rs#L238) — Creates one failure with bounded diagnostic text.<br>[`FixCertificationFailure::scenario`](src/fix/certification.rs#L253) — Returns the scenario, or None for suite-level failure.<br>[`FixCertificationFailure::kind`](src/fix/certification.rs#L258) — Returns the failure category.<br>[`FixCertificationFailure::detail`](src/fix/certification.rs#L263) — Returns bounded diagnostic detail. |
| `struct` [`FixExpectedField`](src/fix/certification.rs#L270) | One expected FIX tag/value pair in a transcript frame. | [`FixExpectedField::new`](src/fix/certification.rs#L277) — Creates an exact field expectation.<br>[`FixExpectedField::tag`](src/fix/certification.rs#L285) — Returns the expected tag.<br>[`FixExpectedField::value`](src/fix/certification.rs#L290) — Returns the expected wire value. |
| `struct` [`FixFrameExpectation`](src/fix/certification.rs#L297) | Exact metadata and field expectations for one transcript frame. | [`FixFrameExpectation::new`](src/fix/certification.rs#L306) — Creates an expectation for a direction and message type.<br>[`FixFrameExpectation::with_sequence`](src/fix/certification.rs#L316) — Requires an exact MsgSeqNum(34).<br>[`FixFrameExpectation::with_field`](src/fix/certification.rs#L322) — Adds an exact required field.<br>[`FixFrameExpectation::direction`](src/fix/certification.rs#L328) — Returns expected direction.<br>[`FixFrameExpectation::message_type`](src/fix/certification.rs#L333) — Returns expected message type bytes.<br>[`FixFrameExpectation::sequence`](src/fix/certification.rs#L338) — Returns expected sequence, when constrained.<br>[`FixFrameExpectation::fields`](src/fix/certification.rs#L343) — Returns exact required fields. |
| `struct` [`FixCertificationLatencyEvidence`](src/fix/certification.rs#L350) | Aggregate latency evidence collected outside the adapter hot path. | [`FixCertificationLatencyEvidence::record`](src/fix/certification.rs#L359) — Records one non-negative latency sample.<br>[`FixCertificationLatencyEvidence::samples`](src/fix/certification.rs#L371) — Returns sample count.<br>[`FixCertificationLatencyEvidence::min_ns`](src/fix/certification.rs#L376) — Returns minimum observed latency.<br>[`FixCertificationLatencyEvidence::max_ns`](src/fix/certification.rs#L381) — Returns maximum observed latency.<br>[`FixCertificationLatencyEvidence::average_ns`](src/fix/certification.rs#L386) — Returns integer average latency. |
| `struct` [`FixCertificationAllocationEvidence`](src/fix/certification.rs#L397) | Allocation evidence measured by a host-provided allocator/profiler. | [`FixCertificationAllocationEvidence::new`](src/fix/certification.rs#L405) — Creates externally measured allocation evidence.<br>[`FixCertificationAllocationEvidence::measured_messages`](src/fix/certification.rs#L418) — Returns measured message count.<br>[`FixCertificationAllocationEvidence::hot_path_allocations`](src/fix/certification.rs#L423) — Returns measured hot-path allocation count.<br>[`FixCertificationAllocationEvidence::hot_path_allocated_bytes`](src/fix/certification.rs#L428) — Returns measured allocated bytes. |
| `struct` [`FixCertificationConfig`](src/fix/certification.rs#L435) | Bounded certification harness configuration. | [`FixCertificationConfig::new`](src/fix/certification.rs#L465) — Creates a full-suite configuration.<br>[`FixCertificationConfig::with_required_scenarios`](src/fix/certification.rs#L470) — Replaces required scenarios, sorting and deduplicating them.<br>[`FixCertificationConfig::require_capability`](src/fix/certification.rs#L481) — Requires evidence for an advertised application capability.<br>[`FixCertificationConfig::with_max_failures`](src/fix/certification.rs#L487) — Sets the retained failure bound.<br>[`FixCertificationConfig::with_latency_evidence_required`](src/fix/certification.rs#L493) — Configures whether at least one latency sample is mandatory.<br>[`FixCertificationConfig::with_allocation_evidence_required`](src/fix/certification.rs#L499) — Configures whether allocation evidence is mandatory.<br>[`FixCertificationConfig::with_complete_transcript_required`](src/fix/certification.rs#L505) — Configures whether dropped/evicted transcript evidence fails the suite.<br>[`FixCertificationConfig::with_max_observed_latency_ns`](src/fix/certification.rs#L511) — Sets a maximum observed adapter latency threshold.<br>[`FixCertificationConfig::with_max_hot_path_allocations`](src/fix/certification.rs#L517) — Sets the maximum total allocations accepted in measured hot-path work.<br>[`FixCertificationConfig::with_max_hot_path_allocated_bytes`](src/fix/certification.rs#L523) — Sets the maximum total allocated bytes accepted in measured hot-path work.<br>[`FixCertificationConfig::required_scenarios`](src/fix/certification.rs#L529) — Returns required scenarios.<br>[`FixCertificationConfig::max_failures`](src/fix/certification.rs#L534) — Returns the retained failure-detail bound. |
| `struct` [`FixCertificationScenarioResult`](src/fix/certification.rs#L541) | Result for one certification scenario. | [`FixCertificationScenarioResult::scenario`](src/fix/certification.rs#L551) — Returns scenario identity.<br>[`FixCertificationScenarioResult::passed`](src/fix/certification.rs#L556) — Returns whether every scenario assertion passed.<br>[`FixCertificationScenarioResult::assertions`](src/fix/certification.rs#L561) — Returns assertion count.<br>[`FixCertificationScenarioResult::transcript_frames`](src/fix/certification.rs#L566) — Returns frames covered by transcript assertions.<br>[`FixCertificationScenarioResult::failure_count`](src/fix/certification.rs#L571) — Returns failure count, including failures beyond retained detail bounds. |
| `struct` [`FixCertificationReport`](src/fix/certification.rs#L578) | Immutable FIX certification conformance report. | [`FixCertificationReport::profile_name`](src/fix/certification.rs#L595) — Returns profile/report name.<br>[`FixCertificationReport::version`](src/fix/certification.rs#L600) — Returns FIX version under test.<br>[`FixCertificationReport::passed`](src/fix/certification.rs#L605) — Returns true only when scenarios, capabilities, and required evidence pass.<br>[`FixCertificationReport::scenarios`](src/fix/certification.rs#L610) — Returns scenario results in stable order.<br>[`FixCertificationReport::missing_scenarios`](src/fix/certification.rs#L615) — Returns required scenarios that were never recorded.<br>[`FixCertificationReport::failures`](src/fix/certification.rs#L620) — Returns bounded failure details.<br>[`FixCertificationReport::dropped_failure_details`](src/fix/certification.rs#L625) — Returns failures omitted after the configured detail bound.<br>[`FixCertificationReport::unsupported_capabilities`](src/fix/certification.rs#L630) — Returns required capabilities not advertised by the profile.<br>[`FixCertificationReport::unexercised_capabilities`](src/fix/certification.rs#L635) — Returns required advertised capabilities not exercised by the suite.<br>[`FixCertificationReport::latency`](src/fix/certification.rs#L640) — Returns latency evidence.<br>[`FixCertificationReport::allocation`](src/fix/certification.rs#L645) — Returns external allocation evidence.<br>[`FixCertificationReport::transcript`](src/fix/certification.rs#L650) — Returns transcript archive metrics/hash. |
| `struct` [`FixCertificationHarness`](src/fix/certification.rs#L657) | Stateful bounded certification report builder. | [`FixCertificationHarness::new`](src/fix/certification.rs#L676) — Creates an empty harness.<br>[`FixCertificationHarness::record_scenario`](src/fix/certification.rs#L710) — Records a manually evaluated scenario.<br>[`FixCertificationHarness::assert_transcript`](src/fix/certification.rs#L742) — Compares a transcript slice with exact ordered frame expectations.<br>[`FixCertificationHarness::exercise_capability`](src/fix/certification.rs#L785) — Marks one advertised capability as exercised by a passing scenario.<br>[`FixCertificationHarness::record_latency_ns`](src/fix/certification.rs#L790) — Records one externally measured adapter latency sample.<br>[`FixCertificationHarness::set_allocation_evidence`](src/fix/certification.rs#L795) — Installs host-profiler allocation evidence.<br>[`FixCertificationHarness::report`](src/fix/certification.rs#L800) — Builds an immutable conformance report. |
| `enum` [`FixCertificationHarnessError`](src/fix/certification.rs#L1044) | Certification harness configuration/state error. | [`FixCertificationHarnessError::EmptyProfileName`](src/fix/certification.rs#L1046) — Profile name was empty.<br>[`FixCertificationHarnessError::NoRequiredScenarios`](src/fix/certification.rs#L1048) — Required scenario inventory was empty.<br>[`FixCertificationHarnessError::ZeroFailureCapacity`](src/fix/certification.rs#L1050) — Failure detail capacity was zero.<br>[`FixCertificationHarnessError::DuplicateScenario`](src/fix/certification.rs#L1052) — A scenario was recorded more than once. |
| `struct` [`FixScriptedTransportConfig`](src/fix/certification.rs#L1076) | Bounded scripted counterparty transport configuration. | [`FixScriptedTransportConfig::new`](src/fix/certification.rs#L1086) — Creates transport bounds. |
| `enum` [`FixScriptedTransportFailure`](src/fix/certification.rs#L1118) | Injected scripted-transport failure point. | [`FixScriptedTransportFailure::Connect`](src/fix/certification.rs#L1120) — Fail the next connect call.<br>[`FixScriptedTransportFailure::Send`](src/fix/certification.rs#L1122) — Fail the next send call.<br>[`FixScriptedTransportFailure::Receive`](src/fix/certification.rs#L1124) — Fail the next receive poll.<br>[`FixScriptedTransportFailure::Disconnect`](src/fix/certification.rs#L1126) — Fail the next disconnect call. |
| `enum` [`FixScriptedTransportError`](src/fix/certification.rs#L1132) | Scripted transport error. | [`FixScriptedTransportError::ZeroCapacity`](src/fix/certification.rs#L1134) — Configuration has a zero capacity.<br>[`FixScriptedTransportError::Disconnected`](src/fix/certification.rs#L1136) — Operation requires an established transport.<br>[`FixScriptedTransportError::InboundCapacity`](src/fix/certification.rs#L1138) — Inbound queue limits were exceeded.<br>[`FixScriptedTransportError::OutboundCapacity`](src/fix/certification.rs#L1140) — Outbound archive limits were exceeded.<br>[`FixScriptedTransportError::ReceiveBufferTooSmall`](src/fix/certification.rs#L1142) — Destination receive buffer is smaller than the next frame.<br>[`FixScriptedTransportError::Injected`](src/fix/certification.rs#L1149) — Requested deterministic failure was injected.<br>[`FixScriptedTransportError::Transcript`](src/fix/certification.rs#L1151) — Transcript capture rejected frame metadata. |
| `struct` [`FixScriptedTransport`](src/fix/certification.rs#L1178) | Bounded deterministic counterparty transport for adapter certification. | [`FixScriptedTransport::new`](src/fix/certification.rs#L1197) — Creates an empty scripted transport.<br>[`FixScriptedTransport::enqueue_inbound`](src/fix/certification.rs#L1224) — Enqueues one complete inbound counterparty frame.<br>[`FixScriptedTransport::fail_next`](src/fix/certification.rs#L1240) — Injects one deterministic failure at the next matching operation.<br>[`FixScriptedTransport::set_timestamp_ns`](src/fix/certification.rs#L1245) — Advances transcript capture time.<br>[`FixScriptedTransport::is_connected`](src/fix/certification.rs#L1250) — Returns whether the physical test transport is connected.<br>[`FixScriptedTransport::inbound_frames`](src/fix/certification.rs#L1255) — Returns queued inbound frame count.<br>[`FixScriptedTransport::outbound_frames`](src/fix/certification.rs#L1260) — Returns retained outbound frames in send order.<br>[`FixScriptedTransport::transcript`](src/fix/certification.rs#L1265) — Returns transcript archive.<br>[`FixScriptedTransport::clear_outbound_frames`](src/fix/certification.rs#L1270) — Clears sent frame retention while preserving transcript evidence. |
| `struct` [`FixCertificationClock`](src/fix/certification.rs#L1360) | Deterministic coherent clock for FIX adapter certification. | [`FixCertificationClock::new`](src/fix/certification.rs#L1369) — Creates a deterministic clock and fixed valid FIX UTC timestamp.<br>[`FixCertificationClock::advance_ns`](src/fix/certification.rs#L1384) — Advances both clocks explicitly.<br>[`FixCertificationClock::set_sending_time`](src/fix/certification.rs#L1390) — Replaces FIX SendingTime(52) bytes. |
| `struct` [`FixCertificationClockError`](src/fix/certification.rs#L1397) | Deterministic certification clock error. | No public members. |
### [`src/fix/fix_mapping.rs`](src/fix/fix_mapping.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `function` [`parse_execution_report`](src/fix/fix_mapping.rs#L22) | Parses a validated FIX ExecutionReport(35=8) into a normalized report. | No public members. |
| `function` [`parse_order_cancel_reject`](src/fix/fix_mapping.rs#L95) | Parses a validated FIX OrderCancelReject(35=9) into a normalized report. | No public members. |
| `function` [`encode_order_request`](src/fix/fix_mapping.rs#L145) | Encodes a canonical new-order request as FIX NewOrderSingle &lt;D&gt;. | No public members. |
| `function` [`encode_cancel_request`](src/fix/fix_mapping.rs#L203) | Encodes a canonical cancel request as FIX OrderCancelRequest &lt;F&gt;. | No public members. |
| `function` [`encode_amend_request`](src/fix/fix_mapping.rs#L232) | Encodes a canonical amend request as FIX OrderCancelReplaceRequest &lt;G&gt;. | No public members. |
| `function` [`encode_stop_amend_request`](src/fix/fix_mapping.rs#L286) | Encodes a stop/stop-limit amend request as FIX OrderCancelReplaceRequest &lt;G&gt;. | No public members. |
| `function` [`map_execution_report`](src/fix/fix_mapping.rs#L339) | Maps a parsed FIX execution report into a canonical execution event. | No public members. |
| `function` [`map_order_cancel_reject`](src/fix/fix_mapping.rs#L367) | Maps a parsed FIX OrderCancelReject into a canonical execution event. | No public members. |
### [`src/fix/fix_model.rs`](src/fix/fix_model.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`FixSessionConfig`](src/fix/fix_model.rs#L16) | FIX sender/target configuration. | [`FixSessionConfig::begin_string`](src/fix/fix_model.rs#L18) — FIX begin string, such as FIX.4.4.<br>[`FixSessionConfig::sender_comp_id`](src/fix/fix_model.rs#L20) — SenderCompID.<br>[`FixSessionConfig::target_comp_id`](src/fix/fix_model.rs#L22) — TargetCompID.<br>[`FixSessionConfig::heartbeat_secs`](src/fix/fix_model.rs#L24) — Heartbeat interval in seconds.<br>[`FixSessionConfig::new`](src/fix/fix_model.rs#L33) — Creates a FIX session config from ASCII fields. |
| `struct` [`FixExecutionReport`](src/fix/fix_model.rs#L50) | Minimal FIX execution-report payload after transport parsing. | [`FixExecutionReport::exec_type`](src/fix/fix_model.rs#L52) — ExecType value.<br>[`FixExecutionReport::ord_status`](src/fix/fix_model.rs#L54) — OrdStatus value.<br>[`FixExecutionReport::cl_ord_id`](src/fix/fix_model.rs#L56) — ClOrdID.<br>[`FixExecutionReport::orig_cl_ord_id`](src/fix/fix_model.rs#L58) — OrigClOrdID.<br>[`FixExecutionReport::order_id`](src/fix/fix_model.rs#L60) — OrderID.<br>[`FixExecutionReport::exec_id`](src/fix/fix_model.rs#L62) — ExecID.<br>[`FixExecutionReport::account_id`](src/fix/fix_model.rs#L64) — Account.<br>[`FixExecutionReport::route_id`](src/fix/fix_model.rs#L66) — Route id associated with the session.<br>[`FixExecutionReport::symbol`](src/fix/fix_model.rs#L68) — Symbol.<br>[`FixExecutionReport::last_qty`](src/fix/fix_model.rs#L70) — LastQty.<br>[`FixExecutionReport::last_price`](src/fix/fix_model.rs#L72) — LastPx.<br>[`FixExecutionReport::cumulative_qty`](src/fix/fix_model.rs#L74) — CumQty.<br>[`FixExecutionReport::leaves_qty`](src/fix/fix_model.rs#L76) — LeavesQty.<br>[`FixExecutionReport::average_price`](src/fix/fix_model.rs#L78) — AvgPx.<br>[`FixExecutionReport::ts_exchange_ns`](src/fix/fix_model.rs#L80) — TransactTime in nanoseconds when available.<br>[`FixExecutionReport::ts_recv_ns`](src/fix/fix_model.rs#L82) — Local receive timestamp in nanoseconds.<br>[`FixExecutionReport::text`](src/fix/fix_model.rs#L84) — Text. |
| `struct` [`FixOrderCancelReject`](src/fix/fix_model.rs#L89) | Minimal FIX OrderCancelReject payload after transport parsing. | [`FixOrderCancelReject::response_to`](src/fix/fix_model.rs#L91) — Cancel-reject response target.<br>[`FixOrderCancelReject::ord_status`](src/fix/fix_model.rs#L93) — Current order status reported by the venue.<br>[`FixOrderCancelReject::cl_ord_id`](src/fix/fix_model.rs#L95) — ClOrdID of the rejected cancel or replace request.<br>[`FixOrderCancelReject::orig_cl_ord_id`](src/fix/fix_model.rs#L97) — OrigClOrdID identifying the order that was being cancelled/replaced.<br>[`FixOrderCancelReject::order_id`](src/fix/fix_model.rs#L99) — Venue order id when provided.<br>[`FixOrderCancelReject::account_id`](src/fix/fix_model.rs#L101) — Account.<br>[`FixOrderCancelReject::route_id`](src/fix/fix_model.rs#L103) — Route id associated with the session.<br>[`FixOrderCancelReject::symbol`](src/fix/fix_model.rs#L105) — Symbol when provided by the counterparty.<br>[`FixOrderCancelReject::cxl_rej_reason`](src/fix/fix_model.rs#L107) — Raw CxlRejReason(102) value when provided.<br>[`FixOrderCancelReject::ts_exchange_ns`](src/fix/fix_model.rs#L109) — TransactTime in nanoseconds when available.<br>[`FixOrderCancelReject::ts_recv_ns`](src/fix/fix_model.rs#L111) — Local receive timestamp in nanoseconds.<br>[`FixOrderCancelReject::text`](src/fix/fix_model.rs#L113) — Text. |
| `struct` [`FixReportParseConfig`](src/fix/fix_model.rs#L118) | Context required to map raw FIX execution reports into canonical OMS fields. | [`FixReportParseConfig::account_id`](src/fix/fix_model.rs#L120) — Default account used when Account(1) is absent.<br>[`FixReportParseConfig::route_id`](src/fix/fix_model.rs#L122) — Route associated with this FIX session.<br>[`FixReportParseConfig::venue`](src/fix/fix_model.rs#L124) — Venue/exchange identifier assigned to parsed Symbol(55) values.<br>[`FixReportParseConfig::quantity_scale`](src/fix/fix_model.rs#L127) — Decimal scale for quantity fields.<br>[`FixReportParseConfig::price_scale`](src/fix/fix_model.rs#L130) — Decimal scale for price fields.<br>[`FixReportParseConfig::new`](src/fix/fix_model.rs#L135) — Creates a parse config with unit quantity and price scales.<br>[`FixReportParseConfig::with_quantity_scale`](src/fix/fix_model.rs#L146) — Sets the quantity scale.<br>[`FixReportParseConfig::with_price_scale`](src/fix/fix_model.rs#L156) — Sets the price scale. |
| `struct` [`FixRequestEncodeConfig`](src/fix/fix_model.rs#L164) | Context required to encode canonical OMS requests as FIX order-entry frames. | [`FixRequestEncodeConfig::quantity_scale`](src/fix/fix_model.rs#L167) — Decimal scale for quantity fields.<br>[`FixRequestEncodeConfig::price_scale`](src/fix/fix_model.rs#L170) — Decimal scale for price fields.<br>[`FixRequestEncodeConfig::new`](src/fix/fix_model.rs#L175) — Creates a request encode config with unit quantity and price scales.<br>[`FixRequestEncodeConfig::with_quantity_scale`](src/fix/fix_model.rs#L183) — Sets the quantity scale.<br>[`FixRequestEncodeConfig::with_price_scale`](src/fix/fix_model.rs#L193) — Sets the price scale. |
| `struct` [`FixCancelEncodeContext`](src/fix/fix_model.rs#L207) | Extra fields required to encode a canonical cancel request as FIX. | [`FixCancelEncodeContext::side`](src/fix/fix_model.rs#L209) — Side of the original order.<br>[`FixCancelEncodeContext::transact_time`](src/fix/fix_model.rs#L211) — FIX wire-format TransactTime(60) bytes.<br>[`FixCancelEncodeContext::new`](src/fix/fix_model.rs#L216) — Creates cancel encode context. |
| `struct` [`FixAmendEncodeContext`](src/fix/fix_model.rs#L226) | Extra fields required to encode a canonical amend request as FIX. | [`FixAmendEncodeContext::side`](src/fix/fix_model.rs#L228) — Side of the original order.<br>[`FixAmendEncodeContext::order_type`](src/fix/fix_model.rs#L230) — Replacement FIX order type.<br>[`FixAmendEncodeContext::time_in_force`](src/fix/fix_model.rs#L232) — Replacement time-in-force.<br>[`FixAmendEncodeContext::transact_time`](src/fix/fix_model.rs#L234) — FIX wire-format TransactTime(60) bytes.<br>[`FixAmendEncodeContext::new`](src/fix/fix_model.rs#L239) — Creates amend encode context. |
| `struct` [`FixStopAmendEncodeContext`](src/fix/fix_model.rs#L256) | Extra fields required to encode a stop/stop-limit amend request as FIX. | [`FixStopAmendEncodeContext::side`](src/fix/fix_model.rs#L258) — Side of the original order.<br>[`FixStopAmendEncodeContext::order_type`](src/fix/fix_model.rs#L260) — Replacement FIX order type.<br>[`FixStopAmendEncodeContext::time_in_force`](src/fix/fix_model.rs#L262) — Replacement time-in-force.<br>[`FixStopAmendEncodeContext::stop_price`](src/fix/fix_model.rs#L264) — Replacement stop price.<br>[`FixStopAmendEncodeContext::transact_time`](src/fix/fix_model.rs#L266) — FIX wire-format TransactTime(60) bytes.<br>[`FixStopAmendEncodeContext::new`](src/fix/fix_model.rs#L271) — Creates stop-amend encode context. |
| `enum` [`FixRequestEncodeError`](src/fix/fix_model.rs#L291) | Errors returned while encoding canonical OMS requests as FIX frames. | [`FixRequestEncodeError::InvalidScale`](src/fix/fix_model.rs#L293) — Quantity scale or price scale is not a positive power of ten.<br>[`FixRequestEncodeError::InvalidQuantity`](src/fix/fix_model.rs#L295) — Quantity must be positive.<br>[`FixRequestEncodeError::InvalidPrice`](src/fix/fix_model.rs#L297) — Price must be positive for this order type.<br>[`FixRequestEncodeError::UnsupportedOrderType`](src/fix/fix_model.rs#L299) — The canonical order type needs fields this bridge does not encode yet.<br>[`FixRequestEncodeError::Encode`](src/fix/fix_model.rs#L301) — The underlying FIX encoder rejected the frame. |
| `enum` [`FixReportParseError`](src/fix/fix_model.rs#L330) | Errors returned while converting a parsed FIX execution report. | [`FixReportParseError::InvalidMsgType`](src/fix/fix_model.rs#L332) — The message is not ExecutionReport(35=8).<br>[`FixReportParseError::MissingTag`](src/fix/fix_model.rs#L334) — A required tag is missing.<br>[`FixReportParseError::InvalidExecType`](src/fix/fix_model.rs#L336) — ExecType(150) is not supported by the mapper.<br>[`FixReportParseError::InvalidOrdStatus`](src/fix/fix_model.rs#L338) — OrdStatus(39) is not supported by the mapper.<br>[`FixReportParseError::InvalidCancelRejectResponseTo`](src/fix/fix_model.rs#L340) — CxlRejResponseTo(434) is not supported by the mapper.<br>[`FixReportParseError::InvalidAscii`](src/fix/fix_model.rs#L342) — A fixed ASCII canonical field could not be built from this tag.<br>[`FixReportParseError::InvalidNumber`](src/fix/fix_model.rs#L349) — A numeric field could not be parsed or scaled. |
| `enum` [`FixExecType`](src/fix/fix_model.rs#L378) | FIX ExecType values normalized for mapping. | [`FixExecType::New`](src/fix/fix_model.rs#L380) — New/accepted.<br>[`FixExecType::Rejected`](src/fix/fix_model.rs#L382) — Rejected.<br>[`FixExecType::Trade`](src/fix/fix_model.rs#L384) — Trade.<br>[`FixExecType::PendingCancel`](src/fix/fix_model.rs#L386) — Pending cancel.<br>[`FixExecType::Canceled`](src/fix/fix_model.rs#L388) — Canceled.<br>[`FixExecType::PendingReplace`](src/fix/fix_model.rs#L390) — Pending replace.<br>[`FixExecType::Replaced`](src/fix/fix_model.rs#L392) — Replaced.<br>[`FixExecType::Expired`](src/fix/fix_model.rs#L394) — Expired.<br>[`FixExecType::Restated`](src/fix/fix_model.rs#L396) — Restated/status. |
| `enum` [`FixOrdStatus`](src/fix/fix_model.rs#L402) | FIX OrdStatus values normalized for mapping. | [`FixOrdStatus::New`](src/fix/fix_model.rs#L404) — New.<br>[`FixOrdStatus::PartiallyFilled`](src/fix/fix_model.rs#L406) — Partially filled.<br>[`FixOrdStatus::Filled`](src/fix/fix_model.rs#L408) — Filled.<br>[`FixOrdStatus::DoneForDay`](src/fix/fix_model.rs#L410) — Done for day.<br>[`FixOrdStatus::Canceled`](src/fix/fix_model.rs#L412) — Canceled.<br>[`FixOrdStatus::Replaced`](src/fix/fix_model.rs#L414) — Replaced.<br>[`FixOrdStatus::PendingCancel`](src/fix/fix_model.rs#L416) — Pending cancel.<br>[`FixOrdStatus::Stopped`](src/fix/fix_model.rs#L418) — Stopped.<br>[`FixOrdStatus::Rejected`](src/fix/fix_model.rs#L420) — Rejected.<br>[`FixOrdStatus::Suspended`](src/fix/fix_model.rs#L422) — Suspended.<br>[`FixOrdStatus::PendingNew`](src/fix/fix_model.rs#L424) — Pending new.<br>[`FixOrdStatus::Expired`](src/fix/fix_model.rs#L426) — Expired.<br>[`FixOrdStatus::PendingReplace`](src/fix/fix_model.rs#L428) — Pending replace. |
| `enum` [`FixCancelRejectResponseTo`](src/fix/fix_model.rs#L434) | FIX CxlRejResponseTo values normalized for mapping. | [`FixCancelRejectResponseTo::OrderCancelRequest`](src/fix/fix_model.rs#L436) — Response to OrderCancelRequest &lt;F&gt;.<br>[`FixCancelRejectResponseTo::OrderCancelReplaceRequest`](src/fix/fix_model.rs#L438) — Response to OrderCancelReplaceRequest &lt;G&gt;. |
### [`src/fix/fix_shell.rs`](src/fix/fix_shell.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`FixExecutionAdapter`](src/fix/fix_shell.rs#L13) | FIX execution adapter shell. | [`FixExecutionAdapter::new`](src/fix/fix_shell.rs#L21) — Creates a FIX adapter shell.<br>[`FixExecutionAdapter::config`](src/fix/fix_shell.rs#L30) — Returns FIX session config. |
### [`src/fix/live.rs`](src/fix/live.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`FixTransportPoll`](src/fix/live.rs#L48) | Result of one non-blocking transport receive attempt. | [`FixTransportPoll::Idle`](src/fix/live.rs#L50) — No complete frame is currently available.<br>[`FixTransportPoll::Frame`](src/fix/live.rs#L52) — One complete FIX frame was written to the supplied receive buffer.<br>[`FixTransportPoll::Disconnected`](src/fix/live.rs#L57) — The peer or underlying transport closed the connection. |
| `trait` [`FixFrameTransport`](src/fix/live.rs#L66) | Frame-oriented transport contract for a live FIX session. | [`FixFrameTransport::connect`](src/fix/live.rs#L71) — Establishes the physical transport.<br>[`FixFrameTransport::send`](src/fix/live.rs#L74) — Sends one complete FIX frame.<br>[`FixFrameTransport::poll_receive`](src/fix/live.rs#L77) — Attempts to receive one complete FIX frame without blocking.<br>[`FixFrameTransport::disconnect`](src/fix/live.rs#L80) — Closes the physical transport. |
| `struct` [`FixTimeSample`](src/fix/live.rs#L85) | One monotonic/wall-clock sample for FIX protocol work. | [`FixTimeSample::new`](src/fix/live.rs#L96) — Creates a timestamp sample.<br>[`FixTimeSample::monotonic_ns`](src/fix/live.rs#L105) — Returns the monotonic timestamp used for liveness and latency tracking.<br>[`FixTimeSample::unix_ns`](src/fix/live.rs#L111) — Returns UTC nanoseconds since the Unix epoch for canonical receive timestamping and exchange-to-adapter latency.<br>[`FixTimeSample::sending_time_len`](src/fix/live.rs#L116) — Returns initialized FIX SendingTime(52) bytes. |
| `trait` [`FixTimeSource`](src/fix/live.rs#L125) | Injected monotonic clock and FIX UTC timestamp formatter. | [`FixTimeSource::sample`](src/fix/live.rs#L131) — Writes SendingTime(52) into out and returns its initialized length together with a monotonic nanosecond timestamp. |
| `trait` [`FixOutboundJournal`](src/fix/live.rs#L140) | Durable original-message journal used before transport transmission. | [`FixOutboundJournal::record_sent`](src/fix/live.rs#L145) — Records one newly sequenced original frame. |
| `struct` [`NoopFixOutboundJournal`](src/fix/live.rs#L155) | Outbound journal that performs no durable I/O. | No public members. |
| `enum` [`InfallibleFixJournalError`](src/fix/live.rs#L172) | Uninhabited error used by [`NoopFixOutboundJournal`](src/fix/live.rs#L155). | No public members. |
| `struct` [`DurableFixOutboundJournal`](src/fix/live.rs#L184) | Adapts an offix durable resend store to the live-adapter journal hook. | [`DurableFixOutboundJournal::new`](src/fix/live.rs#L190) — Wraps a durable resend-message store.<br>[`DurableFixOutboundJournal::store`](src/fix/live.rs#L195) — Returns immutable store access.<br>[`DurableFixOutboundJournal::store_mut`](src/fix/live.rs#L200) — Returns mutable store access.<br>[`DurableFixOutboundJournal::into_inner`](src/fix/live.rs#L205) — Consumes the wrapper and returns the underlying store. |
| `struct` [`FixWorkingOrderContext`](src/fix/live.rs#L228) | Original-order context needed by FIX cancel and replace messages. | [`FixWorkingOrderContext::new`](src/fix/live.rs#L237) — Creates original-order context.<br>[`FixWorkingOrderContext::side`](src/fix/live.rs#L252) — Returns order side.<br>[`FixWorkingOrderContext::order_type`](src/fix/live.rs#L257) — Returns original order type.<br>[`FixWorkingOrderContext::time_in_force`](src/fix/live.rs#L262) — Returns original time in force.<br>[`FixWorkingOrderContext::stop_price`](src/fix/live.rs#L267) — Returns original stop price. |
| `trait` [`FixExecutionProfile`](src/fix/live.rs#L278) | Venue/profile policy used by the transport adapter. | [`FixExecutionProfile::version`](src/fix/live.rs#L283) — Returns the FIX begin-string version for this profile.<br>[`FixExecutionProfile::capabilities`](src/fix/live.rs#L286) — Returns truthful order-entry capabilities.<br>[`FixExecutionProfile::encode_submit`](src/fix/live.rs#L289) — Encodes a new order into out.<br>[`FixExecutionProfile::encode_cancel`](src/fix/live.rs#L298) — Encodes an order cancel into out.<br>[`FixExecutionProfile::encode_amend`](src/fix/live.rs#L308) — Encodes an order cancel/replace into out.<br>[`FixExecutionProfile::map_application`](src/fix/live.rs#L321) — Maps one session-validated application message.<br>[`FixExecutionProfile::encode_open_order_recovery`](src/fix/live.rs#L331) — Encodes an open-order recovery request. |
| `enum` [`StandardFixProfileError`](src/fix/live.rs#L344) | Error from the standard FIX execution profile. | [`StandardFixProfileError::Request`](src/fix/live.rs#L346) — Outbound canonical request could not be encoded.<br>[`StandardFixProfileError::Report`](src/fix/live.rs#L348) — Inbound execution message could not be mapped.<br>[`StandardFixProfileError::Encode`](src/fix/live.rs#L350) — A standard recovery request could not be encoded. |
| `struct` [`StandardFixExecutionProfile`](src/fix/live.rs#L393) | Standard FIX 4.2/4.4 application profile. | [`StandardFixExecutionProfile::new`](src/fix/live.rs#L402) — Creates a standard application profile.<br>[`StandardFixExecutionProfile::with_capabilities`](src/fix/live.rs#L429) — Overrides profile capabilities after counterparty certification. |
| `enum` [`FixLiveAdapterConfigError`](src/fix/live.rs#L565) | Invalid live FIX adapter configuration. | [`FixLiveAdapterConfigError::UnsupportedVersion`](src/fix/live.rs#L567) — Begin string is not a known FIX version.<br>[`FixLiveAdapterConfigError::ProfileVersionMismatch`](src/fix/live.rs#L569) — Profile and session begin-string versions differ.<br>[`FixLiveAdapterConfigError::SessionConfig`](src/fix/live.rs#L571) — Heartbeat interval is invalid.<br>[`FixLiveAdapterConfigError::ZeroCapacity`](src/fix/live.rs#L573) — A bounded capacity is zero.<br>[`FixLiveAdapterConfigError::SessionIdentity`](src/fix/live.rs#L575) — Session identity contains an invalid FIX value. |
| `struct` [`FixLiveAdapterConfig`](src/fix/live.rs#L596) | Bounded configuration for a transport-injected FIX execution adapter. | [`FixLiveAdapterConfig::new`](src/fix/live.rs#L615) — Creates a bounded live adapter configuration.<br>[`FixLiveAdapterConfig::with_session_engine`](src/fix/live.rs#L634) — Overrides session-engine liveness/reset policy.<br>[`FixLiveAdapterConfig::with_resend_store`](src/fix/live.rs#L640) — Overrides in-memory resend retention bounds.<br>[`FixLiveAdapterConfig::with_max_frame_bytes`](src/fix/live.rs#L650) — Sets the maximum complete frame size.<br>[`FixLiveAdapterConfig::with_max_frames_per_poll`](src/fix/live.rs#L657) — Sets the maximum transport frames processed by one poll call.<br>[`FixLiveAdapterConfig::with_max_pending_gap_frames`](src/fix/live.rs#L667) — Sets the maximum held out-of-order frames.<br>[`FixLiveAdapterConfig::with_max_working_orders`](src/fix/live.rs#L677) — Sets the maximum locally tracked working orders.<br>[`FixLiveAdapterConfig::with_max_resend_sequences`](src/fix/live.rs#L687) — Sets maximum sequence span served by one peer resend request.<br>[`FixLiveAdapterConfig::with_max_resend_actions`](src/fix/live.rs#L697) — Sets maximum replay/gap-fill actions generated by one resend request.<br>[`FixLiveAdapterConfig::session`](src/fix/live.rs#L707) — Returns legacy session identity/configuration.<br>[`FixLiveAdapterConfig::session_engine`](src/fix/live.rs#L712) — Returns session-engine policy.<br>[`FixLiveAdapterConfig::max_frame_bytes`](src/fix/live.rs#L717) — Returns maximum frame bytes.<br>[`FixLiveAdapterConfig::max_frames_per_poll`](src/fix/live.rs#L722) — Returns maximum frames per poll.<br>[`FixLiveAdapterConfig::max_pending_gap_frames`](src/fix/live.rs#L727) — Returns maximum held gap frames.<br>[`FixLiveAdapterConfig::max_working_orders`](src/fix/live.rs#L732) — Returns maximum locally tracked working orders. |
| `struct` [`FixLiveAdapterMetrics`](src/fix/live.rs#L740) | Allocation-free operational counters for the live FIX adapter. | [`FixLiveAdapterMetrics::frames_received`](src/fix/live.rs#L742) — Transport frames received.<br>[`FixLiveAdapterMetrics::bytes_received`](src/fix/live.rs#L744) — Transport bytes received.<br>[`FixLiveAdapterMetrics::frames_sent`](src/fix/live.rs#L746) — Original frames sent, excluding replay/gap-fill responses.<br>[`FixLiveAdapterMetrics::bytes_sent`](src/fix/live.rs#L748) — Original bytes sent.<br>[`FixLiveAdapterMetrics::events_emitted`](src/fix/live.rs#L750) — Canonical execution events emitted.<br>[`FixLiveAdapterMetrics::inbound_errors`](src/fix/live.rs#L752) — Malformed/profile-invalid inbound frames.<br>[`FixLiveAdapterMetrics::send_errors`](src/fix/live.rs#L754) — Transport send failures.<br>[`FixLiveAdapterMetrics::gap_frames_held`](src/fix/live.rs#L756) — Out-of-order frames retained while recovering a gap.<br>[`FixLiveAdapterMetrics::gap_frame_duplicates`](src/fix/live.rs#L758) — Duplicate held frames suppressed.<br>[`FixLiveAdapterMetrics::gap_frames_discarded`](src/fix/live.rs#L760) — Held frames discarded because a SequenceReset advanced beyond them.<br>[`FixLiveAdapterMetrics::replay_frames_sent`](src/fix/live.rs#L762) — Replay frames sent for peer resend requests.<br>[`FixLiveAdapterMetrics::gap_fill_frames_sent`](src/fix/live.rs#L764) — Gap-fill frames sent for peer resend requests.<br>[`FixLiveAdapterMetrics::resend_requests_rejected`](src/fix/live.rs#L766) — Peer resend requests rejected by configured work bounds.<br>[`FixLiveAdapterMetrics::recovery_requests_sent`](src/fix/live.rs#L768) — Open-order recovery requests sent.<br>[`FixLiveAdapterMetrics::session_rejects`](src/fix/live.rs#L770) — Session Reject tag 3 messages accepted and diagnosed.<br>[`FixLiveAdapterMetrics::business_rejects`](src/fix/live.rs#L772) — BusinessMessageReject tag j messages accepted and diagnosed.<br>[`FixLiveAdapterMetrics::last_exchange_to_receive_ns`](src/fix/live.rs#L774) — Latest non-negative exchange-to-local receive latency.<br>[`FixLiveAdapterMetrics::max_exchange_to_receive_ns`](src/fix/live.rs#L776) — Maximum observed exchange-to-local receive latency.<br>[`FixLiveAdapterMetrics::exchange_clock_skew_reports`](src/fix/live.rs#L778) — Reports whose exchange timestamp was ahead of local receive time. |
| `struct` [`FixTransportExecutionAdapter`](src/fix/live.rs#L806) | Synchronous, single-owner FIX execution adapter over injected infrastructure. | [`FixTransportExecutionAdapter::new`](src/fix/live.rs#L849) — Creates a live adapter with sequence numbers starting at one.<br>[`FixTransportExecutionAdapter::with_sequences`](src/fix/live.rs#L867) — Creates a live adapter from restored FIX sequence counters.<br>[`FixTransportExecutionAdapter::with_journal`](src/fix/live.rs#L894) — Creates an adapter with a caller-owned durable outbound journal.<br>[`FixTransportExecutionAdapter::with_journal_and_resend_store`](src/fix/live.rs#L922) — Creates an adapter from validated, caller-restored resend and sequence state plus a durable outbound journal.<br>[`FixTransportExecutionAdapter::config`](src/fix/live.rs#L973) — Returns adapter configuration.<br>[`FixTransportExecutionAdapter::session_state`](src/fix/live.rs#L978) — Returns FIX session state.<br>[`FixTransportExecutionAdapter::session_metrics`](src/fix/live.rs#L983) — Returns FIX session counters.<br>[`FixTransportExecutionAdapter::metrics`](src/fix/live.rs#L988) — Returns adapter counters.<br>[`FixTransportExecutionAdapter::sequences`](src/fix/live.rs#L993) — Returns the next inbound and outbound sequence tracker.<br>[`FixTransportExecutionAdapter::transport`](src/fix/live.rs#L998) — Returns immutable transport access for diagnostics/tests.<br>[`FixTransportExecutionAdapter::transport_mut`](src/fix/live.rs#L1003) — Returns mutable transport access for host integration.<br>[`FixTransportExecutionAdapter::profile`](src/fix/live.rs#L1008) — Returns immutable profile access.<br>[`FixTransportExecutionAdapter::profile_mut`](src/fix/live.rs#L1013) — Returns mutable profile access.<br>[`FixTransportExecutionAdapter::journal`](src/fix/live.rs#L1018) — Returns immutable outbound-journal access.<br>[`FixTransportExecutionAdapter::journal_mut`](src/fix/live.rs#L1023) — Returns mutable outbound-journal access.<br>[`FixTransportExecutionAdapter::sequence_snapshot`](src/fix/live.rs#L1033) — Builds an owned, checksummed sequence snapshot for an atomic offix::FixSequenceSnapshotStore checkpoint.<br>[`FixTransportExecutionAdapter::restore_working_order`](src/fix/live.rs#L1056) — Restores original-order context needed for post-restart cancel/replace.<br>[`FixTransportExecutionAdapter::working_order_count`](src/fix/live.rs#L1084) — Returns locally tracked working-order count.<br>[`FixTransportExecutionAdapter::acknowledge_protocol_degradation`](src/fix/live.rs#L1091) — Clears an operator-observed protocol reject degradation.<br>[`FixTransportExecutionAdapter::request_logout`](src/fix/live.rs#L1103) — Sends a graceful FIX Logout when the session is active.<br>[`FixTransportExecutionAdapter::disconnect`](src/fix/live.rs#L1122) — Forces transport closure and informs the session state machine. |

### What the public FIX adapter items mean

The parse/config types define how FIX fields are interpreted and which optional
fields a venue accepts. [`parse_execution_report`](src/fix/fix_mapping.rs#L22) and
[`parse_order_cancel_reject`](src/fix/fix_mapping.rs#L95) borrow fields from a validated FIX message and
return typed provider observations; mapping functions convert those
observations into canonical execution events. Encoding functions perform the
inverse operation for order, cancel, amend, and stop-amend commands.

[`FixTransportExecutionAdapter`](src/fix/live.rs#L806) is the generic live session runtime. The host
owns transport I/O, time, credentials, and scheduling through
[`FixFrameTransport`](src/fix/live.rs#L66), [`FixTimeSource`](src/fix/live.rs#L125), and the drive/poll contract. A
[`FixExecutionProfile`](src/fix/live.rs#L278) owns venue-specific fields and capability rules;
[`StandardFixExecutionProfile`](src/fix/live.rs#L393) is protocol-capable but is not evidence of venue
certification. [`FixExecutionAdapter`](src/fix/fix_shell.rs#L13) remains the compatibility shell.

Outbound journals, working-order context, metrics, and health make uncertain
sends and restart recovery explicit. Certification types are deterministic test
fixtures and transcript expectations, not a substitute for counterparty
certification. All transport and certification abstractions are additive and
must keep malformed frames, duplicate reports, sequence gaps, and uncertain
outcomes fail-closed.

## FIX Module Boundaries

The module has three deliberately separate surfaces: the live generic runtime,
the original compatibility shell, and certification/control-plane tooling.

[`FixTransportExecutionAdapter`](src/fix/live.rs#L806) implements the reusable protocol runtime:

- Logon/Logout, Heartbeat/TestRequest, and liveness timeout;
- strict begin-string/component-id/session sequence validation;
- bounded out-of-order frame retention;
- ResendRequest, possible-duplicate replay, and SequenceReset gap-fill;
- order submit/cancel/replace mapping;
- execution-report and order-cancel-reject mapping;
- session/business reject diagnostics;
- asynchronous open-order recovery requests;
- restored sequence, resend, and working-order context;
- durable pre-send outbound journal hooks;
- health and fixed-size operational counters.

It deliberately does not open sockets, configure TLS, read the system clock,
spawn threads/tasks, hold credentials, or claim venue certification. Those are
injected through [`FixFrameTransport`](src/fix/live.rs#L66), [`FixTimeSource`](src/fix/live.rs#L125), and
[`FixExecutionProfile`](src/fix/live.rs#L278).

The original [`FixExecutionAdapter`](src/fix/fix_shell.rs#L13) remains an unchanged fail-closed shell for
source compatibility. Shared bridge pieces remain available independently:

- session configuration shape,
- normalized execution-report struct,
- normalized order-cancel-reject struct,
- validated `of_fix::FixMessageView` to [`FixExecutionReport`](src/fix/fix_model.rs#L50) conversion,
- validated `of_fix::FixMessageView` to [`FixOrderCancelReject`](src/fix/fix_model.rs#L89) conversion,
- canonical OMS request to FIX NewOrderSingle, OrderCancelRequest, and
  OrderCancelReplaceRequest encoding helpers,
- FIX-style exec type/status enums,
- mapping into the canonical execution model,
- standard and venue-specific adapter construction.

## FixSessionConfig

[`fix::FixSessionConfig`](src/fix/fix_model.rs#L16) describes a FIX session identity:

- `begin_string`: FIX version such as `FIX.4.4`
- `sender_comp_id`: SenderCompID
- `target_comp_id`: TargetCompID
- `heartbeat_secs`: negotiated heartbeat interval

The string fields use fixed ASCII identifiers from [`of_execution_core`](../of_execution_core/README.md). This
keeps the same low-allocation and FFI-safe identity discipline as the rest of
the execution model.

```rust
# #[cfg(feature = "fix")]
# {
use of_execution_adapters::fix::FixSessionConfig;

let cfg = FixSessionConfig::new("FIX.4.4", "BUY_SIDE", "BROKER", 30)?;
assert_eq!(cfg.heartbeat_secs, 30);
# }
# Ok::<(), of_execution_core::ExecutionCoreError>(())
```

## FixExecutionReport

[`fix::FixExecutionReport`](src/fix/fix_model.rs#L50) is the normalized result of parsing a provider FIX
execution report. It is not a raw tag map.

Important fields:

- `exec_type`
- `ord_status`
- `cl_ord_id`
- `orig_cl_ord_id`
- `order_id`
- `exec_id`
- `account_id`
- `route_id`
- `symbol`
- `last_qty`
- `last_price`
- `cumulative_qty`
- `leaves_qty`
- `average_price`
- `ts_exchange_ns`
- `ts_recv_ns`
- `text`

A real FIX adapter can parse bytes with `of_fix::parse_message`, call
[`fix::parse_execution_report`](src/fix/fix_mapping.rs#L22) to produce this struct, then call
[`fix::map_execution_report`](src/fix/fix_mapping.rs#L339) to produce a canonical `ExecutionEvent`.

## FixReportParseConfig

[`fix::FixReportParseConfig`](src/fix/fix_model.rs#L118) supplies the venue/session context that raw FIX
execution reports do not fully encode in a canonical Orderflow form:

- default `account_id` when `Account(1)` is absent;
- `route_id` associated with the session;
- `venue` assigned to parsed `Symbol(55)` values;
- quantity scale for integer-normalized [`OrderQty`](../of_execution_core/src/contracts/execution_core_orders.rs#L41);
- price scale for integer-normalized [`OrderPrice`](../of_execution_core/src/contracts/execution_core_orders.rs#L60).

This keeps decimal/tick-size assumptions out of the parser. For example, a
quantity scale of `100` maps `LastQty(32)=1.25` to `OrderQty(125)`.

## FixRequestEncodeConfig

[`fix::FixRequestEncodeConfig`](src/fix/fix_model.rs#L164) supplies the inverse scaling policy for
canonical OMS requests:

- quantity scale for integer-normalized [`OrderQty`](../of_execution_core/src/contracts/execution_core_orders.rs#L41);
- price scale for integer-normalized [`OrderPrice`](../of_execution_core/src/contracts/execution_core_orders.rs#L60).

The encode helpers require scales to be powers of ten. This keeps decimal
rendering deterministic and avoids silently converting fixed-point quantities
into ambiguous FIX decimals.

## parse_execution_report

[`fix::parse_execution_report`](src/fix/fix_mapping.rs#L22) converts a validated `of_fix::FixMessageView`
with `MsgType(35)=8` into [`fix::FixExecutionReport`](src/fix/fix_model.rs#L50).

It requires common report identifiers such as `ExecType(150)`, `OrdStatus(39)`,
`ClOrdID(11)`, `OrderID(37)`, `ExecID(17)`, and `Symbol(55)`. Optional fill
fields default to zero when absent. Decimal fields must be representable with
the configured scale; otherwise the parser fails closed with
[`fix::FixReportParseError`](src/fix/fix_model.rs#L330).

## parse_order_cancel_reject

[`fix::parse_order_cancel_reject`](src/fix/fix_mapping.rs#L95) converts a validated
`of_fix::FixMessageView` with `MsgType(35)=9` into
[`fix::FixOrderCancelReject`](src/fix/fix_model.rs#L89).

It requires `ClOrdID(11)`, `OrigClOrdID(41)`, `OrdStatus(39)`, and
`CxlRejResponseTo(434)`. Optional `OrderID(37)`, `Account(1)`, `Symbol(55)`,
`CxlRejReason(102)`, `TransactTime(60)`, and `Text(58)` are copied when
present. The mapper emits `ExecutionType::CancelReject` for rejected cancel
requests and `ExecutionType::ReplaceReject` for rejected cancel/replace
requests.

## Request Encoding

The outbound bridge converts canonical OMS requests into low-allocation FIX
wire frames through [`of_fix`](../of_fix/README.md) builders:

- [`fix::encode_order_request`](src/fix/fix_mapping.rs#L145) -> NewOrderSingle &lt;D&gt;
- [`fix::encode_cancel_request`](src/fix/fix_mapping.rs#L203) -> OrderCancelRequest &lt;F&gt;
- [`fix::encode_amend_request`](src/fix/fix_mapping.rs#L232) -> OrderCancelReplaceRequest &lt;G&gt;
- [`fix::encode_stop_amend_request`](src/fix/fix_mapping.rs#L286) -> OrderCancelReplaceRequest &lt;G&gt; with
  explicit `StopPx(99)`

The helpers encode into caller-owned `Vec<u8>` buffers. The caller supplies a
[`FixSessionHeader`](../of_fix/src/contracts/profile.rs#L270) with sequence and sending-time fields, and supplies
wire-format `TransactTime(60)` bytes explicitly so venue profiles can choose
the exact timestamp representation.

Cancel and amend encoding use explicit context structs because the canonical
[`CancelRequest`](../of_execution_core/src/contracts/execution_core_orders.rs#L246) and [`AmendRequest`](../of_execution_core/src/contracts/execution_core_orders.rs#L266) do not carry every FIX-required field:

- [`fix::FixCancelEncodeContext`](src/fix/fix_model.rs#L207) supplies original side and transact time.
- [`fix::FixAmendEncodeContext`](src/fix/fix_model.rs#L226) supplies original side, replacement order
  type, replacement TIF, and transact time.
- [`fix::FixStopAmendEncodeContext`](src/fix/fix_model.rs#L256) supplies original side, stop/stop-limit
  order type, replacement TIF, explicit stop price, and transact time.

The bridge encodes market, limit, stop, and stop-limit new orders. Plain amend
encoding supports market and limit replacements; stop and stop-limit
replacements use [`fix::encode_stop_amend_request`](src/fix/fix_mapping.rs#L286) so the replacement
`StopPx(99)` is explicit.

## FIX Exec Type And Status

[`fix::FixExecType`](src/fix/fix_model.rs#L378) represents FIX-style execution report reasons:

- `New`
- `Canceled`
- `Replaced`
- `PendingCancel`
- `Rejected`
- `Trade`
- `Expired`
- `PendingReplace`
- `Restated`
- `Status`

[`fix::FixOrdStatus`](src/fix/fix_model.rs#L402) represents FIX-style order status:

- `New`
- `PartiallyFilled`
- `Filled`
- `DoneForDay`
- `Canceled`
- `Replaced`
- `PendingCancel`
- `Stopped`
- `Rejected`
- `Suspended`
- `PendingNew`
- `Calculated`
- `Expired`
- `AcceptedForBidding`
- `PendingReplace`

The mapper converts these into canonical [`ExecutionType`](../of_execution_core/src/contracts/execution_core_orders.rs#L159) and [`OrderStatus`](../of_execution_core/src/contracts/execution_core_orders.rs#L119)
values from [`of_execution_core`](../of_execution_core/README.md).

## Mapping Semantics

[`fix::map_execution_report`](src/fix/fix_mapping.rs#L339) maps normalized FIX reports into canonical
execution events.

Examples:

| FIX concept | Canonical event |
| --- | --- |
| New | `ExecutionType::Ack`, `OrderStatus::New` |
| Trade | `ExecutionType::Trade`, filled or partially filled status |
| Rejected | `ExecutionType::Reject`, `OrderStatus::Rejected` |
| PendingCancel | `ExecutionType::CancelPending` |
| Canceled | `ExecutionType::CancelAck`, `OrderStatus::Cancelled` |
| PendingReplace | `ExecutionType::ReplacePending` |
| Replaced | `ExecutionType::ReplaceAck`, `OrderStatus::Replaced` |
| Expired | `ExecutionType::Expired`, `OrderStatus::Expired` |
| Restated | `ExecutionType::Restated` |
| Status | `ExecutionType::Status` |

The mapper preserves:

- client order id,
- original client order id,
- venue order id,
- execution id,
- account and route,
- symbol,
- fill quantities and prices,
- cumulative and leaves quantities,
- average price,
- exchange and receive timestamps,
- bounded text.

The standalone mapper does not handle transport ordering, sequence recovery,
or certification. [`FixTransportExecutionAdapter`](src/fix/live.rs#L806) composes those protocol
responsibilities around the mapper; venue-specific rules stay in the profile.

## Live Transport-Injected Adapter

[`fix::FixTransportExecutionAdapter<T, C, P, J>`](src/fix/live.rs#L806) implements
`of_execution::ExecutionAdapter` with static dispatch over four host-owned
boundaries:

| Parameter | Responsibility | Hot-path contract |
| --- | --- | --- |
| `T: FixFrameTransport` | TCP/TLS/WebSocket/native transport and complete frame extraction | non-blocking receive into caller-provided memory; complete sends |
| `C: FixTimeSource` | monotonic liveness time, UTC epoch time, FIX `SendingTime(52)` formatting | one coherent, allocation-free sample |
| `P: FixExecutionProfile` | venue fields, capabilities, request encoding, report mapping, recovery message | statically dispatched; no trait object required |
| `J: FixOutboundJournal` | durable original-frame retention before network transmission | return success only at configured durability point |

`J` defaults to [`NoopFixOutboundJournal`](src/fix/live.rs#L155), preserving a simple four-argument
constructor. Production hosts can inject
[`DurableFixOutboundJournal<FileFixDurableResendStore>`](src/fix/live.rs#L184) or a bounded
asynchronous journal implementation.

### Drive Model

The adapter is synchronous and single-owner. `connect()` opens the injected
transport and sends Logon. The host calls `poll()` from its selected thread,
event loop, or pinned worker. Each poll:

1. emits a previously backpressured event if capacity is available;
2. drains now-contiguous held gap frames;
3. processes at most `max_frames_per_poll` transport frames;
4. performs one heartbeat/TestRequest/Logout timer action;
5. returns canonical events through the bounded [`ExecutionEventBuffer`](../of_execution/src/engine/execution_contract.rs#L60).

There is no internal Tokio runtime, mutex, callback thread, sleep, or socket.
An async application can place this owner on one dedicated task/thread while
many strategies submit through the existing bounded concurrent OMS layer.

### Configuration And Bounds

[`FixLiveAdapterConfig`](src/fix/live.rs#L596) derives the session engine from [`FixSessionConfig`](src/fix/fix_model.rs#L16) and
has explicit bounds for:

- complete frame bytes;
- frames processed per poll;
- held out-of-order frames;
- locally tracked working orders;
- sequences served by one peer resend request;
- replay/gap-fill actions generated by one request;
- in-memory resend messages/bytes through [`FixResendStoreConfig`](../of_fix/src/session/sequence.rs#L653).

Zero capacities are rejected. Frames, held-gap state, working-order context,
resend planning, and output events cannot grow without a configured bound.
Reject text rendered into health diagnostics is truncated. Bound exhaustion
returns `ExecutionError::BufferFull` or an adapter error and leaves health
degraded rather than dropping state silently.

### Send Ordering And Uncertain Outcomes

For every newly sequenced original message the adapter performs:

```text
validate request -> encode -> assign sequence -> durable journal
                 -> in-memory resend retention -> transport send
```

Sequence numbers are never rolled back. A journal or send failure therefore
represents an uncertain command with a consumed sequence, exactly as a real FIX
session requires. The OMS command WAL and idempotency layer must retain the
canonical request before calling the adapter. Recovery then uses the outbound
journal/resend store, OMS WAL, venue status, and reconciliation policy instead
of issuing a new client-order id blindly.

### Receive And Gap Recovery

Inbound frames are checksum/body-length validated by [`of_fix`](../of_fix/README.md), then session
identity and sequence are checked before profile mapping. A future sequence
causes one ResendRequest and the triggering frame is retained in a bounded,
sorted buffer. Missing replay messages are accepted in order. SequenceReset
advancement discards held frames made obsolete by the gap fill and records the
count. Duplicate sequence numbers are suppressed only when FIX duplicate flags
permit it; unflagged regressions fail closed.

A peer ResendRequest is capped by `max_resend_sequences` and
`max_resend_actions`. Retained application/reject messages are re-encoded with
`PossDupFlag(43)=Y` and `OrigSendingTime(122)`. Administrative/missing messages
become coalesced SequenceReset gap fills. Replays keep their original sequence
and are not re-journaled as new sends.

### Persistence And Restart

Before reconnecting a production session:

1. load and checksum-validate the latest [`FixOwnedSequenceSnapshot`](../of_fix/src/session/sequence.rs#L334);
2. load the durable outbound log into a bounded [`FixResendStore`](../of_fix/src/session/resend.rs#L19);
3. build [`FixSequenceTracker`](../of_fix/src/session/resend.rs#L239) from the snapshot;
4. construct with `with_journal_and_resend_store(...)`;
5. restore each OMS open order with `restore_working_order(...)`;
6. connect and complete FIX Logon;
7. call `recover_open_orders(...)` and reconcile venue truth;
8. enable new submissions only after the OMS recovery-readiness gate passes.

`sequence_snapshot(trading_day)` exports an owned checksummed snapshot for
[`FileFixSequenceSnapshotStore`](../of_fix/src/session/sequence.rs#L553). `restore_working_order` is idempotent for exact
context and fails on conflicting context, so post-restart cancel/replace has
the original side/order-type/TIF/stop-price fields FIX requires.

For FIX 4.3/4.4, [`StandardFixExecutionProfile`](src/fix/live.rs#L393) sends one idempotent
OrderMassStatusRequest `<AF>` when `recover_open_orders` is first called and
then continues draining reports on later calls. FIX 4.2 venues require a custom
profile because the recovery workflow is counterparty-specific.

### Profiles And Certification

[`StandardFixExecutionProfile`](src/fix/live.rs#L393) supports standard FIX 4.2/4.4 NewOrderSingle,
OrderCancelRequest, OrderCancelReplaceRequest, ExecutionReport, and
OrderCancelReject fields. It accepts an explicit capability set and decimal
quantity/price scales. The adapter checks order type/TIF/amend capability before
assigning a sequence.

Implement [`FixExecutionProfile`](src/fix/live.rs#L278) for counterparty requirements such as:

- SecurityID/SecurityIDSource instead of Symbol;
- custom Logon/application tags;
- account/party and self-trade-prevention fields;
- trading-session/destination fields;
- venue-specific reject and execution variants;
- cancel/replace restrictions;
- proprietary open-order status workflows;
- certified order-type/TIF capability limits.

[`StandardFixExecutionProfile`](src/fix/live.rs#L393) is protocol-capable, not venue-certified. A live
deployment still needs the counterparty specification, TLS/authentication,
session schedule, certificates, certification transcript, rate policy,
cancel-on-disconnect policy, and operational evidence.

### Deterministic Certification Harness

[`FixCertificationHarness`](src/fix/certification.rs#L657) and [`FixScriptedTransport`](src/fix/certification.rs#L1178) provide the reusable
wire-level certification layer around the live adapter. This is deliberately
test/control-plane code: it may retain owned frames and diagnostics, while the
production adapter hot path remains bounded and single-owner.

The stable required scenario inventory covers:

- session lifecycle and heartbeat/TestRequest liveness;
- inbound gaps and peer resend replay/gap fills;
- duplicate reports and partial fills;
- cancel/fill and replace/fill races;
- disconnect/reconnect and restart recovery;
- malformed frames, session rejects, and business rejects;
- frame, queue, retained-gap, resend-work, and event-buffer bounds.

[`FixScriptedTransport`](src/fix/certification.rs#L1178) implements [`FixFrameTransport`](src/fix/live.rs#L66), so the same
[`FixTransportExecutionAdapter`](src/fix/live.rs#L806) used by a host can be driven with queued inbound
frames and deterministic send/receive failures. It enforces separate inbound
and outbound frame/byte bounds and archives both directions through
[`FixTranscriptCapture`](../of_fix/src/session/transcript.rs#L336). [`FixCertificationClock`](src/fix/certification.rs#L1360) supplies repeatable coherent
monotonic/UTC samples without system-clock reads.

Use [`FixFrameExpectation`](src/fix/certification.rs#L297) for ordered direction, message-type, sequence, and
exact tag assertions. Use `record_scenario` for event/state/race assertions that
are richer than a wire predicate. A report passes only when:

1. every configured scenario has a non-empty passing result;
2. every required capability is advertised and explicitly exercised;
3. required latency and allocator-profiler evidence has real samples;
4. configured latency/allocation thresholds are satisfied;
5. transcript records/raw bytes were not dropped or evicted;
6. no failure detail overflow occurred.

The harness never installs a global allocator or clock and therefore cannot
distort the measurements it is evaluating. The host records physical-wire
latency and supplies [`FixCertificationAllocationEvidence`](src/fix/certification.rs#L397) from its selected
profiler. CI can inspect typed [`FixCertificationReport`](src/fix/certification.rs#L578) fields, retained raw
transcript records, and the deterministic transcript rolling hash.

A passing local report means the implementation passed the configured suite.
It does not mean a broker/exchange certified the profile. Archive the exact
counterparty specification revision, environment, endpoint/TLS policy,
profile/config hash, harness report, raw transcript, performance evidence, and
counterparty approval together before changing a public adapter quality claim.

### Health And Metrics

`health()` reports readiness only when transport and FIX session are ready. It
marks sequence recovery, protocol rejects, liveness failure, disconnects, and
bound failures as degraded. [`FixLiveAdapterMetrics`](src/fix/live.rs#L740) exposes frame/byte counts,
events, parse/send errors, held/duplicate/discarded gap frames, replay/gap-fill
counts, rejected resend work, recovery requests, reject counts, clock skew,
and latest/maximum exchange-to-local receive latency. Metrics snapshots do not
allocate; `health()` allocates only when explicitly queried.

Transport implementations are the correct place for raw inbound/outbound
capture and wire-level latency because they see physical read/write completion.
Use bounded `of_fix::FixTranscriptCapture` there; never place unbounded capture
or synchronous logging on the adapter owner thread.

## FixExecutionAdapter

[`fix::FixExecutionAdapter`](src/fix/fix_shell.rs#L13) implements `of_execution::ExecutionAdapter`, but
it is a fail-closed shell.

Current behavior:

- `connect()` returns an adapter error saying transport is not configured.
- `submit()`, `cancel()`, `amend()`, `poll()`, and `recover_open_orders()`
  return disconnected errors.
- `capabilities()` reports ordinary FIX-style order support.
- `health()` reports disconnected/degraded state with protocol info.
- `config()` returns the stored [`fix::FixSessionConfig`](src/fix/fix_model.rs#L16).

This compatibility type is intentionally unchanged. New integrations should
use [`FixTransportExecutionAdapter`](src/fix/live.rs#L806); existing users retain the same constructor
and fail-closed behavior with no source or runtime semantic break.

## Implementing A Venue Adapter

A production venue integration usually supplies a transport, clock, persistence
store, and venue profile to the live adapter. The following example shows a FIX
4.4 broker route with integer-scaled quantities and prices. The transport and
clock are application-owned implementations of [`FixFrameTransport`](src/fix/live.rs#L66)
and [`FixTimeSource`](src/fix/live.rs#L125); they must provide complete frame
boundaries, bounded non-blocking receive, and a coherent UTC/monotonic time
sample. The builder combines [`FixLiveAdapterConfig`](src/fix/live.rs#L596),
[`FixResendStore`](../of_fix/src/session/resend.rs#L19),
[`FixSequenceTracker`](../of_fix/src/session/resend.rs#L239), and
[`with_journal_and_resend_store`](src/fix/live.rs#L922). The durable message
store and sequence counters must be restored from validated host persistence
before connecting.

```rust,ignore
use of_execution_adapters::fix::{
    DurableFixOutboundJournal, FixExecutionProfile, FixLiveAdapterConfig, FixReportParseConfig,
    FixRequestEncodeConfig, FixSessionConfig, FixTimeSource, FixFrameTransport,
    FixTransportExecutionAdapter, StandardFixExecutionProfile,
};
use of_execution_core::{AccountId, RouteId, VenueId};
use of_fix::{
    FileFixDurableResendStore, FixDurableResendMessageStore,
    FixDurableResendStoreConfig, FixResendStore, FixResendStoreConfig,
    FixSequenceTracker, FixVersion,
};

fn build_broker_adapter<T, C, P>(
    transport: T,
    clock: C,
    profile: P,
    mut durable_messages: FileFixDurableResendStore,
    next_inbound: u64,
    next_outbound: u64,
) -> Result<
    FixTransportExecutionAdapter<
        T,
        C,
        P,
        DurableFixOutboundJournal<FileFixDurableResendStore>,
    >,
    Box<dyn std::error::Error>,
>
where
    T: FixFrameTransport,
    C: FixTimeSource,
    P: FixExecutionProfile,
{
    let session = FixSessionConfig::new("FIX.4.4", "ORDERFLOW", "BROKER", 30)?;

    // Restore original outbound frames before Logon so peer ResendRequests can
    // be served from the same durable history as the restored sequence state.
    let mut resend_store = FixResendStore::new(FixResendStoreConfig::default());
    durable_messages.load_into(&mut resend_store)?;
    let sequences = FixSequenceTracker::from_next(next_inbound, next_outbound);

    let config = FixLiveAdapterConfig::new(session)?
        .with_max_frame_bytes(64 * 1024)?
        .with_max_frames_per_poll(64)?
        .with_max_working_orders(16_384)?;

    Ok(FixTransportExecutionAdapter::with_journal_and_resend_store(
        config,
        transport,
        clock,
        profile,
        DurableFixOutboundJournal::new(durable_messages),
        resend_store,
        sequences,
    )?)
}

fn open_resend_journal(
    path: impl Into<std::path::PathBuf>,
) -> Result<FileFixDurableResendStore, Box<dyn std::error::Error>> {
    Ok(FileFixDurableResendStore::open(
        FixDurableResendStoreConfig::new(path).with_sync_on_record(true),
    )?)
}

let profile = StandardFixExecutionProfile::new(
    FixVersion::Fix44,
    FixRequestEncodeConfig::new()
        .with_quantity_scale(1_000)
        .with_price_scale(10_000),
    FixReportParseConfig::new(
        AccountId::new("acct-primary")?,
        RouteId::new("broker-fix")?,
        VenueId::new("XNAS")?,
    )
    .with_quantity_scale(1_000)
    .with_price_scale(10_000),
);
let durable_messages = open_resend_journal("/var/lib/orderflow/fix/resend.log")?;
let mut adapter = build_broker_adapter(
    transport,
    clock,
    profile,
    durable_messages,
    restored_next_inbound,
    restored_next_outbound,
)?;
```

The integer scales must match the broker's contract and the rest of the OMS:
with a scale of `1_000`, canonical quantity `1_250` encodes as `1.25`; with a
price scale of `10_000`, canonical price `1_234_500` encodes as `123.45`. Keep
one source of truth for those scales across request encoding, report parsing,
risk limits, and persisted order state. The standard profile is only a starting
point; do not advertise capabilities until the counterparty's supported order
types, time-in-force values, tags, and recovery behavior have been verified.

Drive the adapter from one owner thread or task. [`ExecutionAdapter::connect`](../of_execution/src/engine/execution_contract.rs#L241)
opens the supplied transport and sends Logon; it does not mean the FIX session
is ready. Wait for
[`ExecutionAdapter::health`](../of_execution/src/engine/execution_contract.rs#L260)
to report `connected`, issue open-order recovery, reconcile the resulting events
with the OMS, and only then enable new submissions:

```rust,ignore
use of_execution::{ExecutionAdapter, ExecutionEventBuffer};

adapter.connect()?;
let mut events = ExecutionEventBuffer::with_capacity(256);
let mut recovery_requested = false;

loop {
    events.clear();
    adapter.poll(&mut events)?;

    for event in events.as_slice() {
        // Persist/apply each canonical report to the host-owned OMS here.
        oms.apply_execution_event(event)?;
    }

    if adapter.health().connected && !recovery_requested {
        events.clear();
        adapter.recover_open_orders(&mut events)?;
        for event in events.as_slice() {
            oms.apply_execution_event(event)?;
        }
        recovery_requested = true;
    }

    // Enable submissions only after the host has reconciled the complete
    // recovery response. Continue polling to drive heartbeats and reports.
}
```

`oms` above is the application's durable order state, not a type provided by
this crate. A host should also restore each live order's cancel/replace context
with [`restore_working_order`](src/fix/live.rs#L1056) before accepting commands.
On disconnect, stop routing new commands, retain the last validated sequence and
order checkpoints, reconnect through the host's retry policy, and repeat session
readiness and open-order reconciliation before reopening the route. Configure
bounded command/event queues and alert on degraded health, rejected reports,
sequence gaps, and failed journal writes.

When the venue's application messages differ from the standard FIX mappings,
implement [`FixExecutionProfile`](src/fix/live.rs#L278). Its contract owns
[`encode_submit`](src/fix/live.rs#L289),
[`encode_cancel`](src/fix/live.rs#L298),
[`encode_amend`](src/fix/live.rs#L308),
[`map_application`](src/fix/live.rs#L321), and
[`encode_open_order_recovery`](src/fix/live.rs#L331); the runtime still owns FIX session sequencing,
heartbeats, resend handling, transport lifecycle, and bounded buffering. Keep
the profile narrow: vendor tags and report interpretation belong there, while
network I/O, credential loading, retries, and durable OMS reconciliation remain
in the host.

For a counterparty that supports the standard wire mapping but only a subset of
its order types or time-in-force values, wrap the standard profile and narrow
its advertised capabilities. The adapter checks those capabilities before
encoding an order, so unsupported commands fail closed:

```rust,ignore
use of_execution::ExecutionCapabilities;
use of_execution_adapters::fix::{
    FixExecutionProfile, FixSessionHeader, FixWorkingOrderContext,
    StandardFixExecutionProfile, StandardFixProfileError,
};
use of_execution_core::{AmendRequest, CancelRequest, ExecutionEvent, OrderRequest};
use of_fix::FixMessageView;

struct CertifiedBrokerProfile {
    standard: StandardFixExecutionProfile,
}

impl FixExecutionProfile for CertifiedBrokerProfile {
    type Error = StandardFixProfileError;

    fn version(&self) -> of_fix::FixVersion {
        self.standard.version()
    }

    fn capabilities(&self) -> ExecutionCapabilities {
        ExecutionCapabilities {
            stop: false,
            stop_limit: false,
            tif_fok: false,
            ..self.standard.capabilities()
        }
    }

    fn encode_submit(
        &mut self,
        out: &mut Vec<u8>,
        header: FixSessionHeader<'_>,
        request: &OrderRequest,
        transact_time: &[u8],
    ) -> Result<(), Self::Error> {
        self.standard.encode_submit(out, header, request, transact_time)
    }

    fn encode_cancel(
        &mut self,
        out: &mut Vec<u8>,
        header: FixSessionHeader<'_>,
        request: &CancelRequest,
        original: FixWorkingOrderContext,
        transact_time: &[u8],
    ) -> Result<(), Self::Error> {
        self.standard
            .encode_cancel(out, header, request, original, transact_time)
    }

    fn encode_amend(
        &mut self,
        out: &mut Vec<u8>,
        header: FixSessionHeader<'_>,
        request: &AmendRequest,
        original: FixWorkingOrderContext,
        transact_time: &[u8],
    ) -> Result<(), Self::Error> {
        self.standard
            .encode_amend(out, header, request, original, transact_time)
    }

    fn map_application(
        &mut self,
        message: &FixMessageView<'_>,
        ts_recv_ns: u64,
    ) -> Result<Option<ExecutionEvent>, Self::Error> {
        self.standard.map_application(message, ts_recv_ns)
    }

    fn encode_open_order_recovery(
        &mut self,
        out: &mut Vec<u8>,
        header: FixSessionHeader<'_>,
        request_id: &[u8],
    ) -> Result<bool, Self::Error> {
        self.standard
            .encode_open_order_recovery(out, header, request_id)
    }
}
```

In the adapter builder above, pass `CertifiedBrokerProfile` as the `profile`
argument, constructed around the same configured standard profile. The wrapper
is suitable only after certification confirms that the standard
field mapping matches that counterparty. If its specification adds required
tags, nonstandard execution reports, or a different open-order recovery flow,
implement those rules in the relevant profile methods rather than changing
session framing or sequencing. Use the deterministic
[`FixCertificationHarness`](src/fix/certification.rs#L657) to exercise recorded
counterparty scenarios, then retain the specification revision and certification
evidence with the deployment. A local harness pass alone does not certify a
venue connection.

A counterparty adapter built from this infrastructure should also:

1. Own the provider session or transport.
2. Validate lifecycle before accepting commands.
3. Translate [`OrderRequest`](../of_execution_core/src/contracts/execution_core_orders.rs#L191), [`CancelRequest`](../of_execution_core/src/contracts/execution_core_orders.rs#L246), and [`AmendRequest`](../of_execution_core/src/contracts/execution_core_orders.rs#L266) into provider
   messages.
4. Parse provider reports into [`FixExecutionReport`](src/fix/fix_model.rs#L50) or an equivalent internal
   normalized report.
5. Convert reports into [`ExecutionEvent`](../of_execution_core/src/contracts/execution_core_orders.rs#L290) values.
6. Preserve client-order-id semantics where the venue supports them.
7. Implement `recover_open_orders` with restatement reports.
8. Expose accurate [`ExecutionCapabilities`](../of_execution/src/engine/execution_contract.rs#L155).
9. Expose meaningful [`ExecutionHealth`](../of_execution/src/engine/execution_contract.rs#L225).
10. Keep command and report queues bounded.
11. Handle duplicate or out-of-order provider messages explicitly.
12. Keep credentials and secrets out of logs and diagnostic text.

## Request Mapping Guidance

Canonical fields should map explicitly:

| Canonical field | FIX-style mapping |
| --- | --- |
| `client_order_id` | `ClOrdID` |
| `orig_client_order_id` | `OrigClOrdID` |
| `account_id` | `Account` |
| `route_id` | session, destination, or broker route |
| `symbol` | `Symbol` or provider-native instrument fields |
| `side` | `Side` |
| `order_type` | `OrdType` |
| `time_in_force` | [`TimeInForce`](../of_execution_core/src/contracts/execution_core_orders.rs#L103) |
| `quantity` | [`OrderQty`](../of_execution_core/src/contracts/execution_core_orders.rs#L41) |
| `limit_price` | `Price` |
| `stop_price` | `StopPx` |

Do not silently coerce unsupported order types or TIFs. Return a structured
error or let capability checks reject the command before routing.

## Report Mapping Guidance

Provider reports should become canonical [`ExecutionEvent`](../of_execution_core/src/contracts/execution_core_orders.rs#L290) values:

- provider order id -> `venue_order_id`
- provider execution id -> `execution_id`
- last fill quantity/price -> `last_qty` and `last_price`
- cumulative quantity -> `cumulative_qty`
- leaves quantity -> `leaves_qty`
- average price -> `average_price`
- status and exec reason -> `exec_type` and `order_status`
- provider text -> bounded `text`

If a provider omits a field, use the canonical empty or zero value and document
that behavior in the adapter.

## Capabilities And Health

[`ExecutionCapabilities`](../of_execution/src/engine/execution_contract.rs#L155) should be honest:

- set unsupported order types to `false`,
- set unsupported TIFs to `false`,
- set `native_client_order_id` according to provider behavior,
- choose a realistic [`LatencyClass`](../of_execution/src/engine/execution_contract.rs#L140).

[`ExecutionHealth`](../of_execution/src/engine/execution_contract.rs#L225) should report:

- `connected`,
- `degraded`,
- `health_seq`,
- `last_error`,
- `protocol_info`.

Increment health sequence when meaningful lifecycle state changes.

## Low-Latency Guidance

- Parse provider messages into canonical reports quickly.
- Use bounded queues for inbound and outbound reports.
- Avoid string formatting on command and report hot paths.
- Do not call strategy callbacks while holding adapter locks.
- Apply venue throttles before sending.
- Prefer fixed-size IDs and integer-normalized prices/quantities.
- Surface backpressure, disconnects, and degraded states explicitly.

## Testing Checklist

Every real adapter should test:

- connect and health reporting,
- command rejection before connect,
- new-order ack mapping,
- venue reject mapping,
- partial fill mapping,
- full fill mapping,
- cancel pending and cancel ack mapping,
- cancel reject mapping,
- replace pending and replace ack mapping,
- replace reject mapping,
- expired/restated/status reports,
- duplicate provider reports,
- out-of-order provider reports,
- bounded event buffer pressure,
- recovery/open-order restatement,
- capability reporting,
- reconnect lifecycle transitions.

## What This Crate Does Not Do

The FIX runtime deliberately does not provide:

- a concrete TCP/TLS, leased-line, or WebSocket transport;
- REST or WebSocket execution adapters;
- credential or certificate management;
- a counterparty-certified venue profile;
- a process-wide scheduler or async runtime;
- OMS command-WAL ownership or venue-truth reconciliation policy;
- order throttling by itself.

Session sequence recovery, bounded in-memory resend retention, durable resend
store integration, and SequenceReset handling are provided. Their concrete
storage paths, sync policy, transport wiring, and certification evidence remain
deployment decisions.

Use [`of_execution`](../of_execution/README.md) for the execution engine, simulated execution, journals,
reconciliation, safety policies, throttling helpers, and provider SDK helpers.

## Related References

- [`of_execution`](../of_execution/README.md) documents route dispatch, order
  state, risk, journaling, reconciliation, and the canonical adapter contract.
- [`of_execution_core`](../of_execution_core/README.md) documents canonical
  order requests, reports, quantities, prices, identifiers, and state changes.
- [`of_fix`](../of_fix/README.md) documents FIX framing, session sequencing,
  resend storage, and wire-level validation.

## Source organization

[`src/lib.rs`](src/lib.rs) keeps the crate surface small and exposes the FIX
module only when the [`fix`](Cargo.toml#L22) feature is enabled. The FIX facade re-exports the
protocol adapter, mapping contracts, and certification support; tests live in
a dedicated module.

| Area | Source and tests | Responsibility |
| --- | --- | --- |
| Crate facade | [`src/lib.rs`](src/lib.rs) | Declares the feature-gated `fix` module and includes the crate README in rustdoc. |
| FIX public facade | [`fix/mod.rs`](src/fix/mod.rs) | Re-exports the FIX API, imports shared contracts, declares implementation modules, and includes FIX tests. |
| FIX data contracts | [`fix/fix_model.rs`](src/fix/fix_model.rs) | Session, report, request-encoding, response, and provider-profile data types. |
| FIX report and request mapping | [`fix/fix_mapping.rs`](src/fix/fix_mapping.rs) | Parses validated FIX reports and encodes canonical order, cancel, amend, and stop-amend requests. |
| Compatibility adapter | [`fix/fix_shell.rs`](src/fix/fix_shell.rs) | Preserves the original fail-closed `FixExecutionAdapter` surface. |
| Shared FIX support | [`fix/fix_support.rs`](src/fix/fix_support.rs) | Internal conversion and validation helpers shared by FIX modules. |
| Transport-injected live runtime | [`fix/live.rs`](src/fix/live.rs) | Host-driven FIX session lifecycle, bounded sequencing, recovery, outbound journaling, and health. |
| Certification tools | [`fix/certification.rs`](src/fix/certification.rs) | Deterministic scripted transport, scenario execution, and transcript-based certification reports. |
| FIX tests | [`testing/fix_tests.rs`](src/testing/fix_tests.rs) | Feature-gated behavior, failure-path, sequencing, mapping, and certification tests; included by [`fix/mod.rs`](src/fix/mod.rs). |
