# `of_execution`

[![Crates.io](https://img.shields.io/crates/v/of_execution.svg)](https://crates.io/crates/of_execution)
[![Docs.rs](https://docs.rs/of_execution/badge.svg)](https://docs.rs/of_execution)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

`of_execution` is the execution routing and OMS crate for Orderflow. It builds
on [`of_execution_core`](../of_execution_core/README.md) by adding adapter contracts, route configuration,
bounded event buffers, simulated execution, journals, route-scoped risk,
concurrent command ownership, and reusable order-management helpers.

The crate is additive to the analytics runtime. It does not change market-data
adapter behavior and does not merge execution state into `of_runtime`.
Strategies can read analytics from `of_runtime` and send orders through
`of_execution`, while those two domains stay separate.

## Package Version and Release Scope

The package declares version `0.2.1` in [`Cargo.toml`](Cargo.toml#L3). The
Orderflow `0.6.0` release notes list `of_execution 0.2.1` as the candidate
version for this execution update; see the [release notes](../../RELEASE_NOTES.md)
for the coordinated release scope. The API inventory below describes the
current source checkout and links each item to its implementation.

`of_execution 0.1.0` was published with Orderflow `0.4.0`. Version `0.2.0`
expanded the OMS with recovery, reconciliation, drop copy, position-ledger,
operator-control, certification, SLO, and audit-bundle facilities. This crate
maintains its own compatibility line because execution routing and order state
have a different release cadence from market-data analytics.

The crate depends on [`of_execution_core`](../of_execution_core/README.md),
which owns canonical order and execution contracts. Analytics crates remain
independent of this execution crate; hosts compose market-data and execution
workflows at the application boundary.

## Design Goals

- Keep the synchronous engine deterministic and single-owner.
- Preserve route/account/symbol scoped risk accounting.
- Use typed requests and reports on the hot path.
- Use caller-owned bounded event buffers.
- Surface backpressure explicitly instead of hiding it in unbounded queues.
- Keep adapter contracts provider-neutral.
- Provide a concurrent worker without forcing a Tokio/async runtime.
- Make journaling, recovery, and reconciliation additive and replaceable.
- Keep incident evidence collection bounded, verifiable, and outside hot paths.

## Public API Reference

Each public type and module-level item links to its declaration. Public fields, enum variants, trait methods, and inherent methods link to their individual declaration or implementation lines. The purpose column summarizes source documentation; the guides below explain behavior and workflows.

### [`src/engine/execution_concurrent.rs`](src/engine/execution_concurrent.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`ConcurrentExecutionConfig`](src/engine/execution_concurrent.rs#L17) | Configuration for the concurrent execution worker. | [`ConcurrentExecutionConfig::command_capacity`](src/engine/execution_concurrent.rs#L19) — Bounded command queue capacity.<br>[`ConcurrentExecutionConfig::report_capacity`](src/engine/execution_concurrent.rs#L21) — Bounded report queue capacity.<br>[`ConcurrentExecutionConfig::event_buffer_capacity`](src/engine/execution_concurrent.rs#L23) — Per-command event buffer capacity used by the worker. |
| `enum` [`ExecutionCommandKind`](src/engine/execution_concurrent.rs#L38) | Command kind sent to a concurrent execution worker. | [`ExecutionCommandKind::Submit`](src/engine/execution_concurrent.rs#L40) — Submit a new order.<br>[`ExecutionCommandKind::Cancel`](src/engine/execution_concurrent.rs#L42) — Cancel an order.<br>[`ExecutionCommandKind::Amend`](src/engine/execution_concurrent.rs#L44) — Amend an order.<br>[`ExecutionCommandKind::Poll`](src/engine/execution_concurrent.rs#L46) — Poll adapter events.<br>[`ExecutionCommandKind::RecoverOpenOrders`](src/engine/execution_concurrent.rs#L48) — Recover open orders.<br>[`ExecutionCommandKind::Stop`](src/engine/execution_concurrent.rs#L50) — Stop the worker. |
| `enum` [`ExecutionCommand`](src/engine/execution_concurrent.rs#L55) | Command payload sent to a concurrent execution worker. | [`ExecutionCommand::Submit`](src/engine/execution_concurrent.rs#L57) — Submit a new order.<br>[`ExecutionCommand::Cancel`](src/engine/execution_concurrent.rs#L59) — Cancel an existing order.<br>[`ExecutionCommand::Amend`](src/engine/execution_concurrent.rs#L61) — Amend an existing order.<br>[`ExecutionCommand::Poll`](src/engine/execution_concurrent.rs#L63) — Poll adapter events.<br>[`ExecutionCommand::RecoverOpenOrders`](src/engine/execution_concurrent.rs#L65) — Recover open orders.<br>[`ExecutionCommand::Stop`](src/engine/execution_concurrent.rs#L67) — Stop the worker after prior queued commands are processed.<br>[`ExecutionCommand::kind`](src/engine/execution_concurrent.rs#L72) — Returns this command's kind. |
| `struct` [`ExecutionCommandReport`](src/engine/execution_concurrent.rs#L124) | Result report emitted by a concurrent execution worker. | [`ExecutionCommandReport::sequence`](src/engine/execution_concurrent.rs#L126) — Monotonic local command sequence assigned by the sender.<br>[`ExecutionCommandReport::kind`](src/engine/execution_concurrent.rs#L128) — Command kind.<br>[`ExecutionCommandReport::result`](src/engine/execution_concurrent.rs#L130) — Command result.<br>[`ExecutionCommandReport::events`](src/engine/execution_concurrent.rs#L132) — Events produced while processing the command. |
| `enum` [`ConcurrentExecutionError`](src/engine/execution_concurrent.rs#L137) | Error returned by the concurrent execution wrapper. | [`ConcurrentExecutionError::Backpressure`](src/engine/execution_concurrent.rs#L139) — The bounded command queue is full.<br>[`ConcurrentExecutionError::Stopped`](src/engine/execution_concurrent.rs#L141) — The worker has stopped or the channel is disconnected.<br>[`ConcurrentExecutionError::WorkerPanic`](src/engine/execution_concurrent.rs#L143) — The worker thread panicked.<br>[`ConcurrentExecutionError::Execution`](src/engine/execution_concurrent.rs#L145) — The synchronous execution engine failed. |
| `struct` [`ExecutionCommandSender`](src/engine/execution_concurrent.rs#L176) | Cloneable concurrent command handle for an execution worker. | [`ExecutionCommandSender::send`](src/engine/execution_concurrent.rs#L187) — Sends a command, blocking when the bounded command queue is full.<br>[`ExecutionCommandSender::send_with_readiness`](src/engine/execution_concurrent.rs#L195) — Enqueues an intent stamp for validation at worker dispatch, not queue insertion.<br>[`ExecutionCommandSender::try_send`](src/engine/execution_concurrent.rs#L226) — Attempts to send a command without blocking.<br>[`ExecutionCommandSender::try_send_with_readiness`](src/engine/execution_concurrent.rs#L234) — Attempts to enqueue a stamped intent without blocking; dispatch rechecks readiness.<br>[`ExecutionCommandSender::submit`](src/engine/execution_concurrent.rs#L264) — Sends a submit command, blocking on command-queue capacity.<br>[`ExecutionCommandSender::try_submit`](src/engine/execution_concurrent.rs#L273) — Attempts to send a submit command without blocking.<br>[`ExecutionCommandSender::cancel`](src/engine/execution_concurrent.rs#L282) — Sends a cancel command, blocking on command-queue capacity.<br>[`ExecutionCommandSender::amend`](src/engine/execution_concurrent.rs#L291) — Sends an amend command, blocking on command-queue capacity.<br>[`ExecutionCommandSender::poll`](src/engine/execution_concurrent.rs#L300) — Sends a poll command, blocking on command-queue capacity.<br>[`ExecutionCommandSender::recover_open_orders`](src/engine/execution_concurrent.rs#L309) — Sends a recovery command, blocking on command-queue capacity.<br>[`ExecutionCommandSender::stop`](src/engine/execution_concurrent.rs#L318) — Requests worker shutdown after previously queued commands complete. |
| `struct` [`ConcurrentExecutionEngine`](src/engine/execution_concurrent.rs#L328) | Concurrent owner for a synchronous execution engine. | [`ConcurrentExecutionEngine::spawn`](src/engine/execution_concurrent.rs#L341) — Spawns a worker thread that owns and serially drives engine.<br>[`ConcurrentExecutionEngine::command_sender`](src/engine/execution_concurrent.rs#L386) — Returns a cloneable command sender for concurrent producer threads.<br>[`ConcurrentExecutionEngine::send`](src/engine/execution_concurrent.rs#L395) — Sends a command, blocking when the bounded command queue is full.<br>[`ConcurrentExecutionEngine::try_send`](src/engine/execution_concurrent.rs#L404) — Attempts to send a command without blocking.<br>[`ConcurrentExecutionEngine::recv_report`](src/engine/execution_concurrent.rs#L414) — Receives the next command report.<br>[`ConcurrentExecutionEngine::try_recv_report`](src/engine/execution_concurrent.rs#L429) — Attempts to receive the next command report without blocking.<br>[`ConcurrentExecutionEngine::recv_report_timeout`](src/engine/execution_concurrent.rs#L446) — Receives the next report with a timeout.<br>[`ConcurrentExecutionEngine::request_stop`](src/engine/execution_concurrent.rs#L466) — Requests worker shutdown after previously queued commands complete.<br>[`ConcurrentExecutionEngine::join`](src/engine/execution_concurrent.rs#L475) — Joins the worker thread. |
### [`src/engine/execution_contract.rs`](src/engine/execution_contract.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `type` [`ExecutionResult`](src/engine/execution_contract.rs#L15) | Execution result alias. | No public members. |
| `enum` [`ExecutionError`](src/engine/execution_contract.rs#L19) | Execution-layer error. | [`ExecutionError::Disconnected`](src/engine/execution_contract.rs#L21) — Adapter is disconnected.<br>[`ExecutionError::BufferFull`](src/engine/execution_contract.rs#L23) — Command or event buffer has reached its configured bound.<br>[`ExecutionError::RouteNotFound`](src/engine/execution_contract.rs#L25) — Route/account/symbol is not configured.<br>[`ExecutionError::RiskRejected`](src/engine/execution_contract.rs#L27) — Pre-trade risk rejected the request.<br>[`ExecutionError::Core`](src/engine/execution_contract.rs#L29) — Core model/state-machine error.<br>[`ExecutionError::Adapter`](src/engine/execution_contract.rs#L31) — Adapter-specific error.<br>[`ExecutionError::Journal`](src/engine/execution_contract.rs#L33) — Journal-specific error. |
| `struct` [`ExecutionEventBuffer`](src/engine/execution_contract.rs#L60) | Caller-owned event buffer used by execution adapters. | [`ExecutionEventBuffer::with_capacity`](src/engine/execution_contract.rs#L67) — Creates an empty event buffer with bounded capacity.<br>[`ExecutionEventBuffer::push`](src/engine/execution_contract.rs#L79) — Appends one event.<br>[`ExecutionEventBuffer::clear`](src/engine/execution_contract.rs#L88) — Clears all buffered events without releasing capacity.<br>[`ExecutionEventBuffer::as_slice`](src/engine/execution_contract.rs#L93) — Returns buffered events.<br>[`ExecutionEventBuffer::as_mut_slice`](src/engine/execution_contract.rs#L98) — Returns mutable buffered events.<br>[`ExecutionEventBuffer::drain_into`](src/engine/execution_contract.rs#L107) — Drains events into out.<br>[`ExecutionEventBuffer::len`](src/engine/execution_contract.rs#L117) — Returns the number of buffered events.<br>[`ExecutionEventBuffer::is_empty`](src/engine/execution_contract.rs#L122) — Returns true when the buffer is empty.<br>[`ExecutionEventBuffer::max_len`](src/engine/execution_contract.rs#L127) — Returns the configured maximum event count. |
| `enum` [`LatencyClass`](src/engine/execution_contract.rs#L140) | Adapter latency classification. | [`LatencyClass::NativeFix`](src/engine/execution_contract.rs#L142) — Native FIX session.<br>[`LatencyClass::NativeBinary`](src/engine/execution_contract.rs#L144) — Native binary exchange protocol.<br>[`LatencyClass::StreamingWebSocket`](src/engine/execution_contract.rs#L146) — Streaming websocket protocol.<br>[`LatencyClass::RestConvenience`](src/engine/execution_contract.rs#L148) — REST or request/response convenience protocol.<br>[`LatencyClass::Simulated`](src/engine/execution_contract.rs#L150) — Deterministic simulation. |
| `struct` [`ExecutionCapabilities`](src/engine/execution_contract.rs#L155) | Execution adapter capabilities. | [`ExecutionCapabilities::latency_class`](src/engine/execution_contract.rs#L157) — Latency class.<br>[`ExecutionCapabilities::market`](src/engine/execution_contract.rs#L159) — Market orders are supported.<br>[`ExecutionCapabilities::limit`](src/engine/execution_contract.rs#L161) — Limit orders are supported.<br>[`ExecutionCapabilities::stop`](src/engine/execution_contract.rs#L163) — Stop orders are supported.<br>[`ExecutionCapabilities::stop_limit`](src/engine/execution_contract.rs#L165) — Stop-limit orders are supported.<br>[`ExecutionCapabilities::tif_day`](src/engine/execution_contract.rs#L167) — Day TIF is supported.<br>[`ExecutionCapabilities::tif_gtc`](src/engine/execution_contract.rs#L169) — GTC TIF is supported.<br>[`ExecutionCapabilities::tif_ioc`](src/engine/execution_contract.rs#L171) — IOC TIF is supported.<br>[`ExecutionCapabilities::tif_fok`](src/engine/execution_contract.rs#L173) — FOK TIF is supported.<br>[`ExecutionCapabilities::tif_gtd`](src/engine/execution_contract.rs#L175) — GTD TIF is supported.<br>[`ExecutionCapabilities::amend`](src/engine/execution_contract.rs#L177) — Cancel/replace is supported.<br>[`ExecutionCapabilities::native_client_order_id`](src/engine/execution_contract.rs#L179) — Venue preserves client-order-id semantics.<br>[`ExecutionCapabilities::simulated`](src/engine/execution_contract.rs#L184) — Returns deterministic simulation capabilities.<br>[`ExecutionCapabilities::supports_order_type`](src/engine/execution_contract.rs#L202) — Returns true when an order type is supported.<br>[`ExecutionCapabilities::supports_tif`](src/engine/execution_contract.rs#L212) — Returns true when a time-in-force value is supported. |
| `struct` [`ExecutionHealth`](src/engine/execution_contract.rs#L225) | Execution adapter health snapshot. | [`ExecutionHealth::connected`](src/engine/execution_contract.rs#L227) — True when transport/session is connected.<br>[`ExecutionHealth::degraded`](src/engine/execution_contract.rs#L229) — True when transport/session is degraded.<br>[`ExecutionHealth::health_seq`](src/engine/execution_contract.rs#L231) — Monotonic health sequence.<br>[`ExecutionHealth::last_error`](src/engine/execution_contract.rs#L233) — Last error text.<br>[`ExecutionHealth::protocol_info`](src/engine/execution_contract.rs#L235) — Protocol/session diagnostics. |
| `trait` [`ExecutionAdapter`](src/engine/execution_contract.rs#L239) | Common execution adapter interface. | [`ExecutionAdapter::connect`](src/engine/execution_contract.rs#L241) — Establishes adapter transport/session.<br>[`ExecutionAdapter::submit`](src/engine/execution_contract.rs#L243) — Submits a new order.<br>[`ExecutionAdapter::cancel`](src/engine/execution_contract.rs#L246) — Cancels an existing order.<br>[`ExecutionAdapter::amend`](src/engine/execution_contract.rs#L252) — Amends an existing order.<br>[`ExecutionAdapter::poll`](src/engine/execution_contract.rs#L254) — Drains ready execution events.<br>[`ExecutionAdapter::recover_open_orders`](src/engine/execution_contract.rs#L256) — Emits open-order recovery state.<br>[`ExecutionAdapter::capabilities`](src/engine/execution_contract.rs#L258) — Returns adapter capabilities.<br>[`ExecutionAdapter::health`](src/engine/execution_contract.rs#L260) — Returns adapter health. |
| `struct` [`RouteConfig`](src/engine/execution_contract.rs#L307) | Execution route configuration. | [`RouteConfig::route_id`](src/engine/execution_contract.rs#L309) — Route id.<br>[`RouteConfig::account_id`](src/engine/execution_contract.rs#L311) — Account id.<br>[`RouteConfig::symbol`](src/engine/execution_contract.rs#L313) — Symbol allowed on the route.<br>[`RouteConfig::enabled`](src/engine/execution_contract.rs#L315) — Route enabled flag.<br>[`RouteConfig::risk_limits`](src/engine/execution_contract.rs#L317) — Static route risk limits. |
| `struct` [`RouteKey`](src/engine/execution_contract.rs#L322) | Stable lookup key for a configured execution route. | [`RouteKey::route_id`](src/engine/execution_contract.rs#L324) — Route id.<br>[`RouteKey::account_id`](src/engine/execution_contract.rs#L326) — Trading account.<br>[`RouteKey::symbol`](src/engine/execution_contract.rs#L328) — Venue-native execution symbol.<br>[`RouteKey::new`](src/engine/execution_contract.rs#L333) — Creates a route lookup key. |
| `struct` [`AllowAllRiskGate`](src/engine/execution_contract.rs#L344) | Pass-through risk hook for engines that rely on route-scoped limits. | No public members. |
| `enum` [`JournalCommandKind`](src/engine/execution_contract.rs#L374) | Journal command kind. | [`JournalCommandKind::Submit`](src/engine/execution_contract.rs#L376) — New order command.<br>[`JournalCommandKind::Cancel`](src/engine/execution_contract.rs#L378) — Cancel command.<br>[`JournalCommandKind::Amend`](src/engine/execution_contract.rs#L380) — Amend command. |
| `enum` [`JournalRecord`](src/engine/execution_contract.rs#L385) | Execution journal record. | [`JournalRecord::Command`](src/engine/execution_contract.rs#L387) — Command accepted by the local engine.<br>[`JournalRecord::Event`](src/engine/execution_contract.rs#L396) — Execution event. |
| `trait` [`ExecutionJournal`](src/engine/execution_contract.rs#L400) | Execution journal hook. | [`ExecutionJournal::record_command`](src/engine/execution_contract.rs#L402) — Records a command.<br>[`ExecutionJournal::record_submit`](src/engine/execution_contract.rs#L413) — Records a new-order request with its recovery payload.<br>[`ExecutionJournal::record_cancel`](src/engine/execution_contract.rs#L423) — Records a cancel request with its recovery payload.<br>[`ExecutionJournal::record_amend`](src/engine/execution_contract.rs#L433) — Records an amend request with its recovery payload.<br>[`ExecutionJournal::record_event`](src/engine/execution_contract.rs#L441) — Records an execution event.<br>[`ExecutionJournal::replay`](src/engine/execution_contract.rs#L443) — Replays known records into out. |
| `struct` [`InMemoryJournal`](src/engine/execution_contract.rs#L448) | In-memory execution journal for tests and embedded hosts. | [`InMemoryJournal::records`](src/engine/execution_contract.rs#L454) — Returns journal records. |
| `struct` [`ExecutionMetrics`](src/engine/execution_contract.rs#L489) | Execution metrics snapshot. | [`ExecutionMetrics::submitted`](src/engine/execution_contract.rs#L491) — Submitted orders accepted by local engine.<br>[`ExecutionMetrics::cancelled`](src/engine/execution_contract.rs#L493) — Cancel commands accepted by local engine.<br>[`ExecutionMetrics::amended`](src/engine/execution_contract.rs#L495) — Amend commands accepted by local engine.<br>[`ExecutionMetrics::events_applied`](src/engine/execution_contract.rs#L497) — Events applied to state machines.<br>[`ExecutionMetrics::risk_rejected`](src/engine/execution_contract.rs#L499) — Risk rejections.<br>[`ExecutionMetrics::adapter_errors`](src/engine/execution_contract.rs#L501) — Adapter errors.<br>[`ExecutionMetrics::recovered`](src/engine/execution_contract.rs#L503) — Recovery events applied. |
| `struct` [`ExecutionRunbookSnapshot`](src/engine/execution_contract.rs#L509) | Read-only operator runbook summary for an execution engine. | [`ExecutionRunbookSnapshot::started`](src/engine/execution_contract.rs#L511) — True when the engine has started its adapter.<br>[`ExecutionRunbookSnapshot::connected`](src/engine/execution_contract.rs#L513) — True when the adapter reports connected.<br>[`ExecutionRunbookSnapshot::degraded`](src/engine/execution_contract.rs#L515) — True when the adapter reports degraded.<br>[`ExecutionRunbookSnapshot::health_seq`](src/engine/execution_contract.rs#L517) — Latest adapter health sequence.<br>[`ExecutionRunbookSnapshot::route_count`](src/engine/execution_contract.rs#L519) — Configured route count.<br>[`ExecutionRunbookSnapshot::enabled_route_count`](src/engine/execution_contract.rs#L521) — Enabled route count.<br>[`ExecutionRunbookSnapshot::disabled_route_count`](src/engine/execution_contract.rs#L523) — Disabled route count.<br>[`ExecutionRunbookSnapshot::kill_switch_route_count`](src/engine/execution_contract.rs#L525) — Enabled route count with route-level kill switch active.<br>[`ExecutionRunbookSnapshot::open_order_count`](src/engine/execution_contract.rs#L527) — Locally known non-terminal order count.<br>[`ExecutionRunbookSnapshot::terminal_order_count`](src/engine/execution_contract.rs#L529) — Locally known terminal order count.<br>[`ExecutionRunbookSnapshot::submitted`](src/engine/execution_contract.rs#L531) — Submitted orders accepted by the local engine.<br>[`ExecutionRunbookSnapshot::cancelled`](src/engine/execution_contract.rs#L533) — Cancel commands accepted by the local engine.<br>[`ExecutionRunbookSnapshot::amended`](src/engine/execution_contract.rs#L535) — Amend commands accepted by the local engine.<br>[`ExecutionRunbookSnapshot::events_applied`](src/engine/execution_contract.rs#L537) — Execution events applied to state machines.<br>[`ExecutionRunbookSnapshot::risk_rejected`](src/engine/execution_contract.rs#L539) — Risk rejection count.<br>[`ExecutionRunbookSnapshot::adapter_errors`](src/engine/execution_contract.rs#L541) — Adapter error count.<br>[`ExecutionRunbookSnapshot::recovered`](src/engine/execution_contract.rs#L543) — Recovery event count.<br>[`ExecutionRunbookSnapshot::submissions_paused`](src/engine/execution_contract.rs#L545) — True when an operator has paused all new submissions.<br>[`ExecutionRunbookSnapshot::draining_route_count`](src/engine/execution_contract.rs#L547) — Number of configured routes currently draining.<br>[`ExecutionRunbookSnapshot::degraded_route_count`](src/engine/execution_contract.rs#L549) — Number of configured routes marked degraded by operator control.<br>[`ExecutionRunbookSnapshot::available_route_count`](src/engine/execution_contract.rs#L551) — Enabled routes currently eligible for new submissions.<br>[`ExecutionRunbookSnapshot::new_submissions_blocked`](src/engine/execution_contract.rs#L553) — True when new submissions are blocked for all configured routes.<br>[`ExecutionRunbookSnapshot::operator_attention_required`](src/engine/execution_contract.rs#L555) — True when an operator should inspect the route or adapter state.<br>[`ExecutionRunbookSnapshot::can_submit_new_orders`](src/engine/execution_contract.rs#L560) — Returns true when the engine can accept at least one new-order route. |
| `struct` [`ExecutionAuditBundleManifest`](src/engine/execution_contract.rs#L568) | Read-only manifest describing the current execution incident bundle inputs. | [`ExecutionAuditBundleManifest::schema_version`](src/engine/execution_contract.rs#L570) — Manifest schema version.<br>[`ExecutionAuditBundleManifest::generated_ns`](src/engine/execution_contract.rs#L572) — Manifest creation timestamp in Unix nanoseconds.<br>[`ExecutionAuditBundleManifest::runbook`](src/engine/execution_contract.rs#L574) — Operator runbook snapshot captured with the manifest.<br>[`ExecutionAuditBundleManifest::route_count`](src/engine/execution_contract.rs#L576) — Configured route count.<br>[`ExecutionAuditBundleManifest::enabled_route_count`](src/engine/execution_contract.rs#L578) — Enabled route count.<br>[`ExecutionAuditBundleManifest::open_order_count`](src/engine/execution_contract.rs#L580) — Locally known non-terminal order count.<br>[`ExecutionAuditBundleManifest::terminal_order_count`](src/engine/execution_contract.rs#L582) — Locally known terminal order count.<br>[`ExecutionAuditBundleManifest::journal_record_count`](src/engine/execution_contract.rs#L584) — Journal records visible through the configured journal.<br>[`ExecutionAuditBundleManifest::journal_command_count`](src/engine/execution_contract.rs#L586) — Journal command records visible through the configured journal.<br>[`ExecutionAuditBundleManifest::journal_event_count`](src/engine/execution_contract.rs#L588) — Journal execution-event records visible through the configured journal.<br>[`ExecutionAuditBundleManifest::metrics`](src/engine/execution_contract.rs#L590) — Execution metrics captured with the manifest.<br>[`ExecutionAuditBundleManifest::submissions_enabled`](src/engine/execution_contract.rs#L592) — True when the engine can accept at least one new-order route.<br>[`ExecutionAuditBundleManifest::operator_attention_required`](src/engine/execution_contract.rs#L594) — True when an operator should inspect the bundle before resuming flow.<br>[`ExecutionAuditBundleManifest::SCHEMA_VERSION`](src/engine/execution_contract.rs#L599) — Current manifest schema version.<br>[`ExecutionAuditBundleManifest::requires_operator_review`](src/engine/execution_contract.rs#L602) — Returns true when the manifest indicates operator review is needed. |
### [`src/engine/execution_engine.rs`](src/engine/execution_engine.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`ExecutionEngine`](src/engine/execution_engine.rs#L16) | Execution engine for one adapter and one route set. | [`ExecutionEngine::new`](src/engine/execution_engine.rs#L38) — Creates an execution engine.<br>[`ExecutionEngine::start`](src/engine/execution_engine.rs#L62) — Starts the execution adapter.<br>[`ExecutionEngine::started`](src/engine/execution_engine.rs#L69) — Returns true when the engine is started.<br>[`ExecutionEngine::metrics`](src/engine/execution_engine.rs#L74) — Returns execution metrics.<br>[`ExecutionEngine::health`](src/engine/execution_engine.rs#L79) — Returns adapter health.<br>[`ExecutionEngine::journal`](src/engine/execution_engine.rs#L88) — Returns the configured execution journal.<br>[`ExecutionEngine::journal_mut`](src/engine/execution_engine.rs#L97) — Returns the configured execution journal mutably.<br>[`ExecutionEngine::runbook_snapshot`](src/engine/execution_engine.rs#L102) — Returns a read-only operator runbook summary.<br>[`ExecutionEngine::audit_bundle_manifest`](src/engine/execution_engine.rs#L181) — Returns an audit-bundle manifest with a wall-clock creation timestamp.<br>[`ExecutionEngine::audit_bundle_manifest_at`](src/engine/execution_engine.rs#L190) — Returns an audit-bundle manifest with a caller-provided timestamp.<br>[`ExecutionEngine::order_state`](src/engine/execution_engine.rs#L224) — Returns an order state by client id.<br>[`ExecutionEngine::open_order_states`](src/engine/execution_engine.rs#L229) — Returns all non-terminal local order states.<br>[`ExecutionEngine::reconcile_open_orders_with`](src/engine/execution_engine.rs#L238) — Builds a detailed reconciliation report for a venue open-order snapshot.<br>[`ExecutionEngine::evaluate_reconciliation`](src/engine/execution_engine.rs#L247) — Evaluates a venue open-order snapshot against a reconciliation policy.<br>[`ExecutionEngine::replay_journal`](src/engine/execution_engine.rs#L257) — Returns journal records.<br>[`ExecutionEngine::routes`](src/engine/execution_engine.rs#L262) — Returns configured execution routes.<br>[`ExecutionEngine::submit`](src/engine/execution_engine.rs#L267) — Submits an order.<br>[`ExecutionEngine::cancel`](src/engine/execution_engine.rs#L353) — Cancels an order.<br>[`ExecutionEngine::amend`](src/engine/execution_engine.rs#L385) — Amends an order.<br>[`ExecutionEngine::poll`](src/engine/execution_engine.rs#L441) — Polls adapter events and applies them to local state.<br>[`ExecutionEngine::recover_open_orders`](src/engine/execution_engine.rs#L451) — Recovers open orders from the adapter. |
### [`src/engine/execution_sim.rs`](src/engine/execution_sim.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`SimExecutionAdapter`](src/engine/execution_sim.rs#L17) | Deterministic simulated execution adapter. | [`SimExecutionAdapter::with_partial_fill`](src/engine/execution_sim.rs#L43) — Enables or disables deterministic partial fills. |
| `function` [`simulated_engine`](src/engine/execution_sim.rs#L218) | Creates a one-route simulated execution engine. | No public members. |
| `function` [`simulated_engine_with_routes`](src/engine/execution_sim.rs#L230) | Creates a simulated execution engine for multiple configured routes. | No public members. |
### [`src/oms/oms_allocation.rs`](src/oms/oms_allocation.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`AllocationMethod`](src/oms/oms_allocation.rs#L17) | Allocation method for splitting a block fill across accounts. | [`AllocationMethod::Proportional`](src/oms/oms_allocation.rs#L20) — Allocate proportionally by each leg's configured weight.<br>[`AllocationMethod::Priority`](src/oms/oms_allocation.rs#L22) — Allocate sequentially by leg priority until each target quantity is met. |
| `struct` [`AllocationLeg`](src/oms/oms_allocation.rs#L28) | One account/route target in an allocation group. | [`AllocationLeg::account_id`](src/oms/oms_allocation.rs#L30) — Destination account.<br>[`AllocationLeg::route_id`](src/oms/oms_allocation.rs#L32) — Destination route.<br>[`AllocationLeg::strategy_id`](src/oms/oms_allocation.rs#L34) — Destination strategy.<br>[`AllocationLeg::weight`](src/oms/oms_allocation.rs#L36) — Positive proportional weight.<br>[`AllocationLeg::target_qty`](src/oms/oms_allocation.rs#L38) — Optional target quantity for priority allocation.<br>[`AllocationLeg::priority`](src/oms/oms_allocation.rs#L40) — Lower values receive priority allocation first.<br>[`AllocationLeg::proportional`](src/oms/oms_allocation.rs#L45) — Creates a proportional allocation leg.<br>[`AllocationLeg::priority`](src/oms/oms_allocation.rs#L62) — Creates a priority allocation leg. |
| `struct` [`AllocationGroup`](src/oms/oms_allocation.rs#L83) | Allocation group definition. | [`AllocationGroup::method`](src/oms/oms_allocation.rs#L85) — Allocation method.<br>[`AllocationGroup::legs`](src/oms/oms_allocation.rs#L87) — Allocation legs.<br>[`AllocationGroup::new`](src/oms/oms_allocation.rs#L92) — Creates an allocation group. |
| `struct` [`AllocationFill`](src/oms/oms_allocation.rs#L100) | One allocated fill destination. | [`AllocationFill::account_id`](src/oms/oms_allocation.rs#L102) — Destination account.<br>[`AllocationFill::route_id`](src/oms/oms_allocation.rs#L104) — Destination route.<br>[`AllocationFill::strategy_id`](src/oms/oms_allocation.rs#L106) — Destination strategy.<br>[`AllocationFill::quantity`](src/oms/oms_allocation.rs#L108) — Allocated quantity.<br>[`AllocationFill::average_price`](src/oms/oms_allocation.rs#L110) — Average allocation price. |
| `struct` [`AllocationReport`](src/oms/oms_allocation.rs#L116) | Allocation report for one block fill. | [`AllocationReport::method`](src/oms/oms_allocation.rs#L118) — Allocation method used.<br>[`AllocationReport::block_qty`](src/oms/oms_allocation.rs#L120) — Original block quantity.<br>[`AllocationReport::average_price`](src/oms/oms_allocation.rs#L122) — Average block price.<br>[`AllocationReport::fills`](src/oms/oms_allocation.rs#L124) — Allocation fills.<br>[`AllocationReport::balanced`](src/oms/oms_allocation.rs#L126) — True when allocated quantity equals block quantity.<br>[`AllocationReport::unallocated_qty`](src/oms/oms_allocation.rs#L128) — Quantity that could not be allocated.<br>[`AllocationReport::allocated_qty`](src/oms/oms_allocation.rs#L133) — Returns allocated quantity. |
| `enum` [`AllocationError`](src/oms/oms_allocation.rs#L141) | Allocation validation error. | [`AllocationError::EmptyGroup`](src/oms/oms_allocation.rs#L143) — Allocation group has no legs.<br>[`AllocationError::EmptyBlock`](src/oms/oms_allocation.rs#L145) — Block quantity is zero or negative.<br>[`AllocationError::ZeroTotalWeight`](src/oms/oms_allocation.rs#L147) — A proportional group has no positive weight. |
| `function` [`allocate_block_fill`](src/oms/oms_allocation.rs#L163) | Allocates a block fill across an allocation group. | No public members. |
| `enum` [`AllocationReconciliationIssue`](src/oms/oms_allocation.rs#L274) | Allocation reconciliation issue classification. | [`AllocationReconciliationIssue::Matched`](src/oms/oms_allocation.rs#L276) — Expected and actual allocation match.<br>[`AllocationReconciliationIssue::MissingActual`](src/oms/oms_allocation.rs#L278) — Expected allocation is missing from actual allocations.<br>[`AllocationReconciliationIssue::UnexpectedActual`](src/oms/oms_allocation.rs#L280) — Actual allocation was not expected.<br>[`AllocationReconciliationIssue::QuantityMismatch`](src/oms/oms_allocation.rs#L282) — Allocated quantity differs.<br>[`AllocationReconciliationIssue::PriceMismatch`](src/oms/oms_allocation.rs#L284) — Average allocation price differs. |
| `struct` [`AllocationReconciliationDetail`](src/oms/oms_allocation.rs#L290) | One allocation reconciliation finding. | [`AllocationReconciliationDetail::account_id`](src/oms/oms_allocation.rs#L292) — Destination account.<br>[`AllocationReconciliationDetail::route_id`](src/oms/oms_allocation.rs#L294) — Destination route.<br>[`AllocationReconciliationDetail::strategy_id`](src/oms/oms_allocation.rs#L296) — Destination strategy.<br>[`AllocationReconciliationDetail::issue`](src/oms/oms_allocation.rs#L298) — Issue found.<br>[`AllocationReconciliationDetail::expected`](src/oms/oms_allocation.rs#L300) — Expected fill when present.<br>[`AllocationReconciliationDetail::actual`](src/oms/oms_allocation.rs#L302) — Actual fill when present. |
| `struct` [`AllocationReconciliationReport`](src/oms/oms_allocation.rs#L308) | Allocation reconciliation report. | [`AllocationReconciliationReport::details`](src/oms/oms_allocation.rs#L310) — Per-destination reconciliation findings.<br>[`AllocationReconciliationReport::is_clean`](src/oms/oms_allocation.rs#L315) — Returns true when all allocation destinations match. |
| `function` [`reconcile_allocations`](src/oms/oms_allocation.rs#L323) | Compares expected allocation fills to actual allocation fills. | No public members. |
### [`src/oms/oms_foundation.rs`](src/oms/oms_foundation.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`CommandId`](src/oms/oms_foundation.rs#L17) | Monotonic command identifier assigned before a command enters an OMS queue. | [`CommandId::0`](src/oms/oms_foundation.rs#L17) — Public tuple field 0. |
| `struct` [`RequestId`](src/oms/oms_foundation.rs#L23) | Request identifier used to correlate strategy intent, command queue entry, and downstream execution reports. | [`RequestId::0`](src/oms/oms_foundation.rs#L23) — Public tuple field 0.<br>[`RequestId::new`](src/oms/oms_foundation.rs#L31) — Creates a request id from ASCII text.<br>[`RequestId::as_str`](src/oms/oms_foundation.rs#L36) — Returns the request id as a string slice. |
| `struct` [`CommandIdGenerator`](src/oms/oms_foundation.rs#L43) | Lock-free monotonic command id generator. | [`CommandIdGenerator::new`](src/oms/oms_foundation.rs#L49) — Creates a generator starting at first.<br>[`CommandIdGenerator::next`](src/oms/oms_foundation.rs#L56) — Returns the next command id. |
| `struct` [`CommandCorrelation`](src/oms/oms_foundation.rs#L63) | Correlation envelope for an execution command. | [`CommandCorrelation::command_id`](src/oms/oms_foundation.rs#L65) — Monotonic command id.<br>[`CommandCorrelation::request_id`](src/oms/oms_foundation.rs#L67) — Optional strategy/request id.<br>[`CommandCorrelation::client_order_id`](src/oms/oms_foundation.rs#L69) — Client order id associated with the command.<br>[`CommandCorrelation::kind`](src/oms/oms_foundation.rs#L71) — Command kind.<br>[`CommandCorrelation::new`](src/oms/oms_foundation.rs#L76) — Creates a command correlation envelope. |
| `struct` [`ExecutionEventSubscriber`](src/oms/oms_foundation.rs#L93) | Event subscriber for execution fanout. | [`ExecutionEventSubscriber::recv`](src/oms/oms_foundation.rs#L103) — Receives the next execution event.<br>[`ExecutionEventSubscriber::try_recv`](src/oms/oms_foundation.rs#L110) — Attempts to receive one execution event without blocking. |
| `struct` [`ExecutionEventFanout`](src/oms/oms_foundation.rs#L123) | Bounded execution-event fanout for multiple consumers. | [`ExecutionEventFanout::new`](src/oms/oms_foundation.rs#L130) — Creates an empty fanout with per-subscriber queue capacity.<br>[`ExecutionEventFanout::subscribe`](src/oms/oms_foundation.rs#L141) — Adds a subscriber.<br>[`ExecutionEventFanout::publish`](src/oms/oms_foundation.rs#L149) — Publishes an event to all active subscribers.<br>[`ExecutionEventFanout::publish_buffer`](src/oms/oms_foundation.rs#L166) — Publishes all events in events.<br>[`ExecutionEventFanout::dropped_events`](src/oms/oms_foundation.rs#L174) — Returns the number of event deliveries dropped because a subscriber queue was full.<br>[`ExecutionEventFanout::subscriber_count`](src/oms/oms_foundation.rs#L179) — Returns current active subscriber count. |
| `enum` [`ExecutionAdapterState`](src/oms/oms_foundation.rs#L187) | Venue adapter/session lifecycle state. | [`ExecutionAdapterState::Disconnected`](src/oms/oms_foundation.rs#L190) — Transport is disconnected.<br>[`ExecutionAdapterState::Connecting`](src/oms/oms_foundation.rs#L192) — Transport connect is in progress.<br>[`ExecutionAdapterState::LogonPending`](src/oms/oms_foundation.rs#L194) — Protocol logon/authentication is in progress.<br>[`ExecutionAdapterState::Ready`](src/oms/oms_foundation.rs#L196) — Session is ready for order flow.<br>[`ExecutionAdapterState::Recovering`](src/oms/oms_foundation.rs#L198) — Session is recovering state after reconnect.<br>[`ExecutionAdapterState::Degraded`](src/oms/oms_foundation.rs#L200) — Session is connected but degraded.<br>[`ExecutionAdapterState::Stopped`](src/oms/oms_foundation.rs#L202) — Session is stopped intentionally. |
| `struct` [`ExecutionLifecycleSnapshot`](src/oms/oms_foundation.rs#L207) | Execution lifecycle snapshot. | [`ExecutionLifecycleSnapshot::state`](src/oms/oms_foundation.rs#L209) — Current adapter/session state.<br>[`ExecutionLifecycleSnapshot::sequence`](src/oms/oms_foundation.rs#L211) — Monotonic lifecycle sequence.<br>[`ExecutionLifecycleSnapshot::updated_ns`](src/oms/oms_foundation.rs#L213) — Last transition timestamp in nanoseconds.<br>[`ExecutionLifecycleSnapshot::last_error`](src/oms/oms_foundation.rs#L215) — Last lifecycle error. |
| `struct` [`ExecutionLifecycle`](src/oms/oms_foundation.rs#L220) | Mutable lifecycle tracker for adapters and supervisors. | [`ExecutionLifecycle::new`](src/oms/oms_foundation.rs#L226) — Creates a disconnected lifecycle tracker.<br>[`ExecutionLifecycle::transition`](src/oms/oms_foundation.rs#L231) — Transitions to state.<br>[`ExecutionLifecycle::snapshot`](src/oms/oms_foundation.rs#L245) — Returns current lifecycle snapshot. |
### [`src/oms/oms_journal.rs`](src/oms/oms_journal.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`FileExecutionJournal`](src/oms/oms_journal.rs#L16) | Durable append-only execution journal. | [`FileExecutionJournal::open`](src/oms/oms_journal.rs#L28) — Opens or creates a file-backed execution journal.<br>[`FileExecutionJournal::path`](src/oms/oms_journal.rs#L44) — Returns the journal path. |
| `struct` [`WalJournalConfig`](src/oms/oms_journal.rs#L96) | Configuration for [WalExecutionJournal]. | [`WalJournalConfig::new`](src/oms/oms_journal.rs#L103) — Creates a WAL journal config for path.<br>[`WalJournalConfig::with_sync_policy`](src/oms/oms_journal.rs#L111) — Sets the durability sync policy.<br>[`WalJournalConfig::path`](src/oms/oms_journal.rs#L117) — Returns the WAL file path.<br>[`WalJournalConfig::sync_policy`](src/oms/oms_journal.rs#L122) — Returns the configured sync policy. |
| `struct` [`WalReplayResult`](src/oms/oms_journal.rs#L130) | Replay summary returned by WAL replay helpers. | [`WalReplayResult::records`](src/oms/oms_journal.rs#L132) — Number of records replayed into the output vector.<br>[`WalReplayResult::bytes`](src/oms/oms_journal.rs#L134) — Number of encoded bytes consumed by replay.<br>[`WalReplayResult::first_sequence`](src/oms/oms_journal.rs#L136) — First replayed sequence.<br>[`WalReplayResult::last_sequence`](src/oms/oms_journal.rs#L138) — Last replayed sequence. |
| `struct` [`WalJournalMetrics`](src/oms/oms_journal.rs#L144) | Low-latency execution WAL metrics snapshot. | [`WalJournalMetrics::records_written`](src/oms/oms_journal.rs#L146) — Number of WAL frames written successfully.<br>[`WalJournalMetrics::bytes_written`](src/oms/oms_journal.rs#L148) — Number of encoded WAL bytes written successfully.<br>[`WalJournalMetrics::sync_count`](src/oms/oms_journal.rs#L150) — Number of durable sync operations completed successfully.<br>[`WalJournalMetrics::segment_rotations`](src/oms/oms_journal.rs#L152) — Number of segment rotations completed successfully.<br>[`WalJournalMetrics::manifest_writes`](src/oms/oms_journal.rs#L154) — Number of manifest writes completed successfully.<br>[`WalJournalMetrics::write_failures`](src/oms/oms_journal.rs#L156) — Number of WAL frame write failures.<br>[`WalJournalMetrics::sync_failures`](src/oms/oms_journal.rs#L158) — Number of sync failures.<br>[`WalJournalMetrics::manifest_write_failures`](src/oms/oms_journal.rs#L160) — Number of manifest write failures.<br>[`WalJournalMetrics::total_write_latency_ns`](src/oms/oms_journal.rs#L162) — Cumulative write latency in nanoseconds.<br>[`WalJournalMetrics::max_write_latency_ns`](src/oms/oms_journal.rs#L164) — Maximum observed write latency in nanoseconds.<br>[`WalJournalMetrics::total_sync_latency_ns`](src/oms/oms_journal.rs#L166) — Cumulative sync latency in nanoseconds.<br>[`WalJournalMetrics::max_sync_latency_ns`](src/oms/oms_journal.rs#L168) — Maximum observed sync latency in nanoseconds.<br>[`WalJournalMetrics::average_write_latency_ns`](src/oms/oms_journal.rs#L173) — Returns average successful write latency in nanoseconds.<br>[`WalJournalMetrics::average_sync_latency_ns`](src/oms/oms_journal.rs#L182) — Returns average successful sync latency in nanoseconds. |
| `struct` [`WalSegmentConfig`](src/oms/oms_journal.rs#L210) | Configuration for [SegmentedWalExecutionJournal]. | [`WalSegmentConfig::new`](src/oms/oms_journal.rs#L219) — Creates a segmented WAL config rooted at root.<br>[`WalSegmentConfig::with_sync_policy`](src/oms/oms_journal.rs#L229) — Sets the durability sync policy.<br>[`WalSegmentConfig::with_max_segment_bytes`](src/oms/oms_journal.rs#L235) — Sets the segment rotation threshold in bytes.<br>[`WalSegmentConfig::with_max_segment_records`](src/oms/oms_journal.rs#L241) — Sets the segment rotation threshold in WAL records.<br>[`WalSegmentConfig::root`](src/oms/oms_journal.rs#L247) — Returns the segmented WAL root directory.<br>[`WalSegmentConfig::sync_policy`](src/oms/oms_journal.rs#L252) — Returns the configured sync policy.<br>[`WalSegmentConfig::max_segment_bytes`](src/oms/oms_journal.rs#L257) — Returns the segment rotation threshold in bytes.<br>[`WalSegmentConfig::max_segment_records`](src/oms/oms_journal.rs#L262) — Returns the segment rotation threshold in WAL records. |
| `struct` [`WalSegmentMetadata`](src/oms/oms_journal.rs#L270) | Metadata for one execution WAL segment file. | [`WalSegmentMetadata::segment_id`](src/oms/oms_journal.rs#L272) — Segment identifier.<br>[`WalSegmentMetadata::path`](src/oms/oms_journal.rs#L274) — Segment file path.<br>[`WalSegmentMetadata::first_sequence`](src/oms/oms_journal.rs#L276) — First WAL sequence observed in the segment.<br>[`WalSegmentMetadata::last_sequence`](src/oms/oms_journal.rs#L278) — Last WAL sequence observed in the segment.<br>[`WalSegmentMetadata::records`](src/oms/oms_journal.rs#L280) — Number of WAL frames in the segment.<br>[`WalSegmentMetadata::bytes`](src/oms/oms_journal.rs#L282) — Number of encoded bytes in the segment.<br>[`WalSegmentMetadata::sealed`](src/oms/oms_journal.rs#L284) — True when the segment ends with a segment-seal marker.<br>[`WalSegmentMetadata::created_ns`](src/oms/oms_journal.rs#L286) — Segment creation timestamp in nanoseconds.<br>[`WalSegmentMetadata::updated_ns`](src/oms/oms_journal.rs#L288) — Last metadata update timestamp in nanoseconds. |
| `struct` [`WalSegmentManifest`](src/oms/oms_journal.rs#L319) | Manifest inventory for a segmented execution WAL. | [`WalSegmentManifest::segments`](src/oms/oms_journal.rs#L321) — Segment metadata ordered by segment id.<br>[`WalSegmentManifest::active_segment`](src/oms/oms_journal.rs#L326) — Returns the currently active segment metadata.<br>[`WalSegmentManifest::first_sequence`](src/oms/oms_journal.rs#L331) — Returns the first WAL sequence in the manifest.<br>[`WalSegmentManifest::last_sequence`](src/oms/oms_journal.rs#L338) — Returns the last WAL sequence in the manifest. |
| `struct` [`WalSegmentIntegrityReport`](src/oms/oms_journal.rs#L349) | Integrity summary for a segmented execution WAL. | [`WalSegmentIntegrityReport::segments`](src/oms/oms_journal.rs#L351) — Number of segment files inspected.<br>[`WalSegmentIntegrityReport::records`](src/oms/oms_journal.rs#L353) — Number of valid WAL frames decoded.<br>[`WalSegmentIntegrityReport::bytes`](src/oms/oms_journal.rs#L355) — Number of encoded bytes consumed.<br>[`WalSegmentIntegrityReport::first_sequence`](src/oms/oms_journal.rs#L357) — First decoded WAL sequence.<br>[`WalSegmentIntegrityReport::last_sequence`](src/oms/oms_journal.rs#L359) — Last decoded WAL sequence.<br>[`WalSegmentIntegrityReport::checksum_failures`](src/oms/oms_journal.rs#L361) — Number of checksum-link failures.<br>[`WalSegmentIntegrityReport::sequence_failures`](src/oms/oms_journal.rs#L363) — Number of sequence gaps or regressions.<br>[`WalSegmentIntegrityReport::valid`](src/oms/oms_journal.rs#L365) — True when all inspected segments decoded cleanly. |
| `struct` [`WalExecutionJournal`](src/oms/oms_journal.rs#L374) | Binary append-only execution WAL journal. | [`WalExecutionJournal::open`](src/oms/oms_journal.rs#L415) — Opens or creates a binary WAL-backed execution journal.<br>[`WalExecutionJournal::open_path`](src/oms/oms_journal.rs#L442) — Opens a WAL journal at path with a durability sync policy.<br>[`WalExecutionJournal::path`](src/oms/oms_journal.rs#L447) — Returns the WAL file path.<br>[`WalExecutionJournal::sync_policy`](src/oms/oms_journal.rs#L452) — Returns the configured sync policy.<br>[`WalExecutionJournal::next_sequence`](src/oms/oms_journal.rs#L457) — Returns the next sequence that will be assigned.<br>[`WalExecutionJournal::metrics`](src/oms/oms_journal.rs#L462) — Returns the current WAL metrics snapshot.<br>[`WalExecutionJournal::sync`](src/oms/oms_journal.rs#L472) — Flushes and syncs the WAL file.<br>[`WalExecutionJournal::integrity_report`](src/oms/oms_journal.rs#L490) — Returns an integrity report for the WAL file.<br>[`WalExecutionJournal::replay_from`](src/oms/oms_journal.rs#L507) — Replays records with sequence greater than or equal to sequence. |
| `struct` [`SegmentedWalExecutionJournal`](src/oms/oms_journal.rs#L610) | Segmented binary execution WAL journal. | [`SegmentedWalExecutionJournal::open`](src/oms/oms_journal.rs#L634) — Opens or creates a segmented binary WAL-backed execution journal.<br>[`SegmentedWalExecutionJournal::open_root`](src/oms/oms_journal.rs#L691) — Opens a segmented WAL at root with a durability sync policy.<br>[`SegmentedWalExecutionJournal::root`](src/oms/oms_journal.rs#L696) — Returns the segmented WAL root directory.<br>[`SegmentedWalExecutionJournal::sync_policy`](src/oms/oms_journal.rs#L701) — Returns the configured sync policy.<br>[`SegmentedWalExecutionJournal::next_sequence`](src/oms/oms_journal.rs#L706) — Returns the next sequence that will be assigned.<br>[`SegmentedWalExecutionJournal::manifest`](src/oms/oms_journal.rs#L711) — Returns the current manifest snapshot.<br>[`SegmentedWalExecutionJournal::metrics`](src/oms/oms_journal.rs#L716) — Returns the current segmented WAL metrics snapshot.<br>[`SegmentedWalExecutionJournal::inspect_root`](src/oms/oms_journal.rs#L731) — Inspects a segmented WAL root without opening it for append.<br>[`SegmentedWalExecutionJournal::sync`](src/oms/oms_journal.rs#L741) — Flushes and syncs the active segment file.<br>[`SegmentedWalExecutionJournal::rotate_segment`](src/oms/oms_journal.rs#L766) — Rotates to a new empty WAL segment.<br>[`SegmentedWalExecutionJournal::integrity_report`](src/oms/oms_journal.rs#L800) — Returns an aggregate integrity report across all segment files.<br>[`SegmentedWalExecutionJournal::replay_from`](src/oms/oms_journal.rs#L842) — Replays records with sequence greater than or equal to sequence. |
### [`src/oms/oms_reconciliation.rs`](src/oms/oms_reconciliation.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`ReconciliationAction`](src/oms/oms_reconciliation.rs#L17) | Open-order reconciliation action. | [`ReconciliationAction::Matched`](src/oms/oms_reconciliation.rs#L19) — Local and venue state match.<br>[`ReconciliationAction::VenueOnly`](src/oms/oms_reconciliation.rs#L21) — Venue has an order not present locally.<br>[`ReconciliationAction::LocalOnly`](src/oms/oms_reconciliation.rs#L23) — Local has an order not present at the venue.<br>[`ReconciliationAction::RestateFromVenue`](src/oms/oms_reconciliation.rs#L25) — Local state should be restated from venue state. |
| `struct` [`ReconciliationItem`](src/oms/oms_reconciliation.rs#L30) | One reconciliation difference. | [`ReconciliationItem::client_order_id`](src/oms/oms_reconciliation.rs#L32) — Client order id.<br>[`ReconciliationItem::action`](src/oms/oms_reconciliation.rs#L34) — Reconciliation action.<br>[`ReconciliationItem::local`](src/oms/oms_reconciliation.rs#L36) — Local state when present.<br>[`ReconciliationItem::venue`](src/oms/oms_reconciliation.rs#L38) — Venue state when present. |
| `struct` [`ReconciliationReport`](src/oms/oms_reconciliation.rs#L43) | Open-order reconciliation report. | [`ReconciliationReport::items`](src/oms/oms_reconciliation.rs#L45) — Reconciliation items.<br>[`ReconciliationReport::is_clean`](src/oms/oms_reconciliation.rs#L50) — Returns true when no local/venue differences were found. |
| `enum` [`ReconciliationIssueKind`](src/oms/oms_reconciliation.rs#L60) | Fine-grained reconciliation issue classification. | [`ReconciliationIssueKind::Matched`](src/oms/oms_reconciliation.rs#L62) — Local and venue state match.<br>[`ReconciliationIssueKind::VenueOnly`](src/oms/oms_reconciliation.rs#L64) — Venue has an order not present locally.<br>[`ReconciliationIssueKind::LocalOnly`](src/oms/oms_reconciliation.rs#L66) — Local has an order not present at the venue.<br>[`ReconciliationIssueKind::QuantityMismatch`](src/oms/oms_reconciliation.rs#L68) — Cumulative, leaves, or original quantity differs.<br>[`ReconciliationIssueKind::StatusMismatch`](src/oms/oms_reconciliation.rs#L70) — Local and venue lifecycle statuses differ.<br>[`ReconciliationIssueKind::PriceMismatch`](src/oms/oms_reconciliation.rs#L72) — Average execution price differs.<br>[`ReconciliationIssueKind::Unknown`](src/oms/oms_reconciliation.rs#L74) — The discrepancy does not fit a more specific category. |
| `struct` [`ReconciliationDetail`](src/oms/oms_reconciliation.rs#L80) | One detailed reconciliation finding. | [`ReconciliationDetail::client_order_id`](src/oms/oms_reconciliation.rs#L82) — Client order id.<br>[`ReconciliationDetail::issue`](src/oms/oms_reconciliation.rs#L84) — Fine-grained issue kind.<br>[`ReconciliationDetail::local`](src/oms/oms_reconciliation.rs#L86) — Local state when present.<br>[`ReconciliationDetail::venue`](src/oms/oms_reconciliation.rs#L88) — Venue state when present. |
| `struct` [`VenueReconciliationReport`](src/oms/oms_reconciliation.rs#L94) | Detailed venue reconciliation report. | [`VenueReconciliationReport::details`](src/oms/oms_reconciliation.rs#L96) — Detailed reconciliation findings.<br>[`VenueReconciliationReport::is_clean`](src/oms/oms_reconciliation.rs#L101) — Returns true when all details are matched.<br>[`VenueReconciliationReport::has_discrepancies`](src/oms/oms_reconciliation.rs#L108) — Returns true when at least one detail requires reconciliation action. |
| `enum` [`ReconciliationPolicyAction`](src/oms/oms_reconciliation.rs#L116) | Host action selected for a reconciliation issue. | [`ReconciliationPolicyAction::Noop`](src/oms/oms_reconciliation.rs#L119) — No action is required.<br>[`ReconciliationPolicyAction::FailClosed`](src/oms/oms_reconciliation.rs#L121) — Stop recovery or live submissions until a human or host system resolves it.<br>[`ReconciliationPolicyAction::AcceptVenueTruth`](src/oms/oms_reconciliation.rs#L123) — Accept venue state as truth and restate local cache.<br>[`ReconciliationPolicyAction::CancelVenueOrder`](src/oms/oms_reconciliation.rs#L125) — Cancel the venue-only order before resuming submissions.<br>[`ReconciliationPolicyAction::RestateVenueOrder`](src/oms/oms_reconciliation.rs#L127) — Restate a venue-only order locally before resuming submissions.<br>[`ReconciliationPolicyAction::RequireOperatorApproval`](src/oms/oms_reconciliation.rs#L129) — Require explicit operator approval.<br>[`ReconciliationPolicyAction::blocks_submissions`](src/oms/oms_reconciliation.rs#L134) — Returns true when the action blocks immediate strategy submissions. |
| `struct` [`ReconciliationPolicy`](src/oms/oms_reconciliation.rs#L142) | Policy for mapping reconciliation issues to host actions. | [`ReconciliationPolicy::fail_closed`](src/oms/oms_reconciliation.rs#L153) — Creates a fail-closed reconciliation policy.<br>[`ReconciliationPolicy::require_operator_approval`](src/oms/oms_reconciliation.rs#L165) — Creates an operator-approval reconciliation policy.<br>[`ReconciliationPolicy::with_venue_only`](src/oms/oms_reconciliation.rs#L177) — Sets the action for venue-only orders.<br>[`ReconciliationPolicy::with_local_only`](src/oms/oms_reconciliation.rs#L183) — Sets the action for local-only orders.<br>[`ReconciliationPolicy::with_quantity_mismatch`](src/oms/oms_reconciliation.rs#L189) — Sets the action for quantity mismatches.<br>[`ReconciliationPolicy::with_status_mismatch`](src/oms/oms_reconciliation.rs#L195) — Sets the action for status mismatches.<br>[`ReconciliationPolicy::with_price_mismatch`](src/oms/oms_reconciliation.rs#L201) — Sets the action for price mismatches.<br>[`ReconciliationPolicy::with_unknown`](src/oms/oms_reconciliation.rs#L207) — Sets the action for unknown mismatches.<br>[`ReconciliationPolicy::action_for`](src/oms/oms_reconciliation.rs#L213) — Returns the action for issue. |
| `struct` [`ReconciliationPolicyItem`](src/oms/oms_reconciliation.rs#L235) | Policy decision for one reconciliation finding. | [`ReconciliationPolicyItem::client_order_id`](src/oms/oms_reconciliation.rs#L237) — Client order id.<br>[`ReconciliationPolicyItem::issue`](src/oms/oms_reconciliation.rs#L239) — Issue found during reconciliation.<br>[`ReconciliationPolicyItem::action`](src/oms/oms_reconciliation.rs#L241) — Action selected by policy.<br>[`ReconciliationPolicyItem::local`](src/oms/oms_reconciliation.rs#L243) — Local state when present.<br>[`ReconciliationPolicyItem::venue`](src/oms/oms_reconciliation.rs#L245) — Venue state when present. |
| `struct` [`ReconciliationPolicyDecision`](src/oms/oms_reconciliation.rs#L251) | Aggregate policy decision for a reconciliation report. | [`ReconciliationPolicyDecision::items`](src/oms/oms_reconciliation.rs#L253) — Per-order policy decisions.<br>[`ReconciliationPolicyDecision::submissions_enabled`](src/oms/oms_reconciliation.rs#L255) — True when submissions may resume immediately.<br>[`ReconciliationPolicyDecision::fail_closed`](src/oms/oms_reconciliation.rs#L257) — True when at least one action fails closed.<br>[`ReconciliationPolicyDecision::operator_approval_required`](src/oms/oms_reconciliation.rs#L259) — True when at least one action requires operator approval.<br>[`ReconciliationPolicyDecision::venue_cancels_required`](src/oms/oms_reconciliation.rs#L261) — True when at least one venue order should be cancelled.<br>[`ReconciliationPolicyDecision::local_restates_required`](src/oms/oms_reconciliation.rs#L263) — True when local state must be restated from venue truth. |
| `function` [`reconcile_open_orders_detailed`](src/oms/oms_reconciliation.rs#L268) | Compares local open-order state against venue open-order state with fine-grained discrepancy classification. | No public members. |
| `function` [`evaluate_reconciliation_policy`](src/oms/oms_reconciliation.rs#L309) | Evaluates a detailed reconciliation report against a host policy. | No public members. |
| `function` [`reconcile_open_orders`](src/oms/oms_reconciliation.rs#L345) | Reconciles local open-order state against venue state. | No public members. |
### [`src/oms/oms_recovery.rs`](src/oms/oms_recovery.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`CheckpointPosition`](src/oms/oms_recovery.rs#L21) | Snapshot of one position included in an execution checkpoint. | [`CheckpointPosition::key`](src/oms/oms_recovery.rs#L23) — Position key.<br>[`CheckpointPosition::position`](src/oms/oms_recovery.rs#L25) — Position value. |
| `struct` [`ExecutionCheckpoint`](src/oms/oms_recovery.rs#L31) | Versioned OMS checkpoint payload. | [`ExecutionCheckpoint::schema_version`](src/oms/oms_recovery.rs#L33) — Checkpoint schema version.<br>[`ExecutionCheckpoint::checkpoint_id`](src/oms/oms_recovery.rs#L35) — Caller-assigned checkpoint identifier.<br>[`ExecutionCheckpoint::created_ns`](src/oms/oms_recovery.rs#L37) — Creation timestamp in nanoseconds.<br>[`ExecutionCheckpoint::last_applied_sequence`](src/oms/oms_recovery.rs#L39) — Last fully applied WAL sequence covered by this checkpoint.<br>[`ExecutionCheckpoint::route_config_hash`](src/oms/oms_recovery.rs#L41) — Route/account/symbol configuration hash selected by the host.<br>[`ExecutionCheckpoint::open_orders`](src/oms/oms_recovery.rs#L43) — Open order states captured in this checkpoint.<br>[`ExecutionCheckpoint::positions`](src/oms/oms_recovery.rs#L45) — Position snapshots captured in this checkpoint.<br>[`ExecutionCheckpoint::kill_switch`](src/oms/oms_recovery.rs#L47) — Kill-switch state at checkpoint time.<br>[`ExecutionCheckpoint::checksum`](src/oms/oms_recovery.rs#L49) — Deterministic checksum over the checkpoint payload.<br>[`ExecutionCheckpoint::new`](src/oms/oms_recovery.rs#L54) — Creates an empty checkpoint.<br>[`ExecutionCheckpoint::with_route_config_hash`](src/oms/oms_recovery.rs#L71) — Sets route configuration hash metadata.<br>[`ExecutionCheckpoint::with_open_orders`](src/oms/oms_recovery.rs#L78) — Sets open order states.<br>[`ExecutionCheckpoint::with_positions`](src/oms/oms_recovery.rs#L85) — Sets position snapshots.<br>[`ExecutionCheckpoint::with_kill_switch`](src/oms/oms_recovery.rs#L92) — Sets kill-switch state.<br>[`ExecutionCheckpoint::refresh_checksum`](src/oms/oms_recovery.rs#L99) — Recomputes and stores the checkpoint checksum.<br>[`ExecutionCheckpoint::validate_checksum`](src/oms/oms_recovery.rs#L104) — Returns true when the stored checksum matches the checkpoint payload. |
| `enum` [`CheckpointPolicy`](src/oms/oms_recovery.rs#L112) | Checkpoint creation policy vocabulary. | [`CheckpointPolicy::Manual`](src/oms/oms_recovery.rs#L115) — Caller explicitly decides when to save checkpoints.<br>[`CheckpointPolicy::EveryNWalRecords`](src/oms/oms_recovery.rs#L117) — Save after every configured number of WAL records.<br>[`CheckpointPolicy::EveryDurationNs`](src/oms/oms_recovery.rs#L119) — Save after the configured elapsed nanoseconds budget.<br>[`CheckpointPolicy::AfterRiskBoundary`](src/oms/oms_recovery.rs#L121) — Save after risk-sensitive transitions.<br>[`CheckpointPolicy::OnShutdown`](src/oms/oms_recovery.rs#L123) — Save during clean shutdown. |
| `struct` [`CheckpointConfig`](src/oms/oms_recovery.rs#L128) | File-backed checkpoint store configuration. | [`CheckpointConfig::new`](src/oms/oms_recovery.rs#L137) — Creates checkpoint config rooted at root.<br>[`CheckpointConfig::with_sync_on_save`](src/oms/oms_recovery.rs#L147) — Sets whether checkpoint files are synced before atomic rename.<br>[`CheckpointConfig::with_max_retained`](src/oms/oms_recovery.rs#L153) — Sets the maximum retained checkpoints used by checkpoint-store pruning.<br>[`CheckpointConfig::with_policy`](src/oms/oms_recovery.rs#L159) — Sets checkpoint creation policy metadata.<br>[`CheckpointConfig::root`](src/oms/oms_recovery.rs#L165) — Returns checkpoint root directory.<br>[`CheckpointConfig::sync_on_save`](src/oms/oms_recovery.rs#L170) — Returns whether save operations sync checkpoint files.<br>[`CheckpointConfig::max_retained`](src/oms/oms_recovery.rs#L175) — Returns maximum retained checkpoints.<br>[`CheckpointConfig::policy`](src/oms/oms_recovery.rs#L180) — Returns configured checkpoint policy. |
| `struct` [`CheckpointManifest`](src/oms/oms_recovery.rs#L188) | Metadata for one checkpoint file. | [`CheckpointManifest::checkpoint_id`](src/oms/oms_recovery.rs#L190) — Checkpoint identifier.<br>[`CheckpointManifest::last_applied_sequence`](src/oms/oms_recovery.rs#L192) — Last WAL sequence covered by the checkpoint.<br>[`CheckpointManifest::created_ns`](src/oms/oms_recovery.rs#L194) — Checkpoint creation timestamp.<br>[`CheckpointManifest::path`](src/oms/oms_recovery.rs#L196) — Checkpoint file path.<br>[`CheckpointManifest::bytes`](src/oms/oms_recovery.rs#L198) — Encoded checkpoint bytes.<br>[`CheckpointManifest::checksum`](src/oms/oms_recovery.rs#L200) — Checkpoint checksum. |
| `struct` [`CheckpointStoreIntegrityReport`](src/oms/oms_recovery.rs#L206) | Read-only integrity summary for a checkpoint store root. | [`CheckpointStoreIntegrityReport::checkpoint_files`](src/oms/oms_recovery.rs#L208) — Number of checkpoint files discovered.<br>[`CheckpointStoreIntegrityReport::valid_checkpoints`](src/oms/oms_recovery.rs#L210) — Number of checkpoint files decoded and checksum-validated.<br>[`CheckpointStoreIntegrityReport::invalid_checkpoints`](src/oms/oms_recovery.rs#L212) — Number of checkpoint files that failed decode or checksum validation.<br>[`CheckpointStoreIntegrityReport::bytes`](src/oms/oms_recovery.rs#L214) — Total bytes across discovered checkpoint files.<br>[`CheckpointStoreIntegrityReport::latest_checkpoint_id`](src/oms/oms_recovery.rs#L216) — Latest valid checkpoint id, when one exists.<br>[`CheckpointStoreIntegrityReport::latest_last_applied_sequence`](src/oms/oms_recovery.rs#L218) — Last WAL sequence covered by the latest valid checkpoint.<br>[`CheckpointStoreIntegrityReport::latest_created_ns`](src/oms/oms_recovery.rs#L220) — Creation timestamp for the latest valid checkpoint.<br>[`CheckpointStoreIntegrityReport::valid`](src/oms/oms_recovery.rs#L222) — True when all discovered checkpoint files are valid. |
| `trait` [`ExecutionCheckpointStore`](src/oms/oms_recovery.rs#L239) | Execution checkpoint store contract. | [`ExecutionCheckpointStore::save_checkpoint`](src/oms/oms_recovery.rs#L241) — Saves a checkpoint and returns installed file metadata.<br>[`ExecutionCheckpointStore::load_latest`](src/oms/oms_recovery.rs#L247) — Loads the latest valid checkpoint, if any.<br>[`ExecutionCheckpointStore::list_checkpoints`](src/oms/oms_recovery.rs#L250) — Lists valid checkpoints.<br>[`ExecutionCheckpointStore::validate_checkpoint`](src/oms/oms_recovery.rs#L253) — Validates a checkpoint payload.<br>[`ExecutionCheckpointStore::prune_old`](src/oms/oms_recovery.rs#L256) — Prunes old checkpoints according to the store policy. |
| `struct` [`FileExecutionCheckpointStore`](src/oms/oms_recovery.rs#L261) | Atomic file-backed execution checkpoint store. | [`FileExecutionCheckpointStore::open`](src/oms/oms_recovery.rs#L272) — Opens or creates a file-backed checkpoint store.<br>[`FileExecutionCheckpointStore::config`](src/oms/oms_recovery.rs#L279) — Returns checkpoint store config.<br>[`FileExecutionCheckpointStore::checkpoint_path`](src/oms/oms_recovery.rs#L284) — Builds a checkpoint path for checkpoint.<br>[`FileExecutionCheckpointStore::inspect_root`](src/oms/oms_recovery.rs#L307) — Inspects a checkpoint root without creating or deleting files.<br>[`FileExecutionCheckpointStore::load_latest_from_root`](src/oms/oms_recovery.rs#L319) — Loads the latest valid checkpoint from an existing root without creating or modifying the directory. |
| `enum` [`RecoveryCorruptionPolicy`](src/oms/oms_recovery.rs#L424) | Recovery behavior when WAL replay encounters unusable data. | [`RecoveryCorruptionPolicy::FailClosed`](src/oms/oms_recovery.rs#L427) — Fail recovery on the first invalid, corrupt, or incomplete transition. |
| `enum` [`RecoveryVenuePolicy`](src/oms/oms_recovery.rs#L433) | Venue reconciliation requirement selected for a recovery run. | [`RecoveryVenuePolicy::RequireReconciliation`](src/oms/oms_recovery.rs#L436) — Require the host to reconcile against venue truth before submissions.<br>[`RecoveryVenuePolicy::HostControlled`](src/oms/oms_recovery.rs#L438) — Let the host decide whether reconciliation is required. |
| `struct` [`RecoveryPlan`](src/oms/oms_recovery.rs#L444) | Deterministic OMS recovery plan. | [`RecoveryPlan::new`](src/oms/oms_recovery.rs#L454) — Creates a recovery plan that replays from replayfrom.<br>[`RecoveryPlan::from_checkpoint`](src/oms/oms_recovery.rs#L465) — Creates a recovery plan that starts after checkpoint.<br>[`RecoveryPlan::with_expected_latest_sequence`](src/oms/oms_recovery.rs#L470) — Sets the latest WAL sequence expected by the caller.<br>[`RecoveryPlan::with_corruption_policy`](src/oms/oms_recovery.rs#L479) — Sets the corruption policy.<br>[`RecoveryPlan::with_venue_policy`](src/oms/oms_recovery.rs#L485) — Sets the venue reconciliation policy.<br>[`RecoveryPlan::with_submissions_disabled`](src/oms/oms_recovery.rs#L491) — Sets whether strategy submissions stay disabled after recovery.<br>[`RecoveryPlan::replay_from`](src/oms/oms_recovery.rs#L497) — Returns the first WAL sequence to replay.<br>[`RecoveryPlan::expected_latest_sequence`](src/oms/oms_recovery.rs#L502) — Returns the optional latest expected WAL sequence.<br>[`RecoveryPlan::corruption_policy`](src/oms/oms_recovery.rs#L507) — Returns the corruption policy.<br>[`RecoveryPlan::venue_policy`](src/oms/oms_recovery.rs#L512) — Returns the venue reconciliation policy.<br>[`RecoveryPlan::submissions_disabled`](src/oms/oms_recovery.rs#L517) — Returns true when submissions should remain disabled after recovery. |
| `struct` [`RecoveredOmsState`](src/oms/oms_recovery.rs#L531) | Recovered OMS state reconstructed from a checkpoint and WAL replay. | [`RecoveredOmsState::new`](src/oms/oms_recovery.rs#L541) — Creates an empty recovered state.<br>[`RecoveredOmsState::from_checkpoint`](src/oms/oms_recovery.rs#L546) — Creates recovered state from a checkpoint.<br>[`RecoveredOmsState::checkpoint_id`](src/oms/oms_recovery.rs#L557) — Returns the checkpoint id used for recovery, if any.<br>[`RecoveredOmsState::route_config_hash`](src/oms/oms_recovery.rs#L562) — Returns the recovered route config hash.<br>[`RecoveredOmsState::kill_switch`](src/oms/oms_recovery.rs#L567) — Returns whether the recovered kill switch is active.<br>[`RecoveredOmsState::orders`](src/oms/oms_recovery.rs#L572) — Returns all recovered order states.<br>[`RecoveredOmsState::open_orders`](src/oms/oms_recovery.rs#L577) — Returns recovered non-terminal order states.<br>[`RecoveredOmsState::open_order_count`](src/oms/oms_recovery.rs#L586) — Returns the number of recovered non-terminal orders without allocating.<br>[`RecoveredOmsState::positions`](src/oms/oms_recovery.rs#L594) — Returns recovered checkpoint positions. |
| `struct` [`RecoveryResult`](src/oms/oms_recovery.rs#L602) | Summary of one deterministic recovery run. | [`RecoveryResult::plan`](src/oms/oms_recovery.rs#L604) — Recovery plan used for the run.<br>[`RecoveryResult::state`](src/oms/oms_recovery.rs#L606) — Recovered OMS state.<br>[`RecoveryResult::replay`](src/oms/oms_recovery.rs#L608) — WAL replay summary.<br>[`RecoveryResult::commands_seen`](src/oms/oms_recovery.rs#L610) — Number of command records observed during replay.<br>[`RecoveryResult::events_applied`](src/oms/oms_recovery.rs#L612) — Number of execution events applied during replay.<br>[`RecoveryResult::venue_reconciliation_required`](src/oms/oms_recovery.rs#L614) — True when venue reconciliation must run before submissions resume.<br>[`RecoveryResult::submissions_enabled`](src/oms/oms_recovery.rs#L616) — True when strategy submissions may resume after recovery.<br>[`RecoveryResult::json_report`](src/oms/oms_recovery.rs#L626) — Serializes a bounded operational recovery summary as schema-versioned JSON. |
| `enum` [`RecoveryReadinessBlocker`](src/oms/oms_recovery.rs#L672) | Fail-closed reason emitted by recovery-readiness evaluation. | [`RecoveryReadinessBlocker::WalIntegrityFailed`](src/oms/oms_recovery.rs#L674) — Segmented WAL integrity inspection reported corruption or sequence issues.<br>[`RecoveryReadinessBlocker::CheckpointMissing`](src/oms/oms_recovery.rs#L676) — A checkpoint is required but no valid checkpoint was discovered.<br>[`RecoveryReadinessBlocker::CheckpointIntegrityFailed`](src/oms/oms_recovery.rs#L678) — Checkpoint-store integrity inspection reported at least one invalid file.<br>[`RecoveryReadinessBlocker::RecoveryDidNotReachLatestWal`](src/oms/oms_recovery.rs#L680) — Recovery did not replay through the latest inspected WAL sequence.<br>[`RecoveryReadinessBlocker::RecoverySubmissionsDisabled`](src/oms/oms_recovery.rs#L682) — The recovery plan/result keeps strategy submissions disabled.<br>[`RecoveryReadinessBlocker::VenueReconciliationMissing`](src/oms/oms_recovery.rs#L684) — Venue reconciliation is required but no policy decision was supplied.<br>[`RecoveryReadinessBlocker::ReconciliationPolicyBlocks`](src/oms/oms_recovery.rs#L686) — Reconciliation policy selected at least one blocking action.<br>[`RecoveryReadinessBlocker::OperatorApprovalRequired`](src/oms/oms_recovery.rs#L688) — Reconciliation requires explicit operator approval.<br>[`RecoveryReadinessBlocker::VenueCancelsRequired`](src/oms/oms_recovery.rs#L690) — Reconciliation requires cancelling venue-side orders before resume.<br>[`RecoveryReadinessBlocker::LocalRestatesRequired`](src/oms/oms_recovery.rs#L692) — Reconciliation requires restating local state from venue truth.<br>[`RecoveryReadinessBlocker::requires_operator_attention`](src/oms/oms_recovery.rs#L697) — Returns true when this blocker requires human/operator attention. |
| `struct` [`RecoveryReadinessConfig`](src/oms/oms_recovery.rs#L712) | Policy for evaluating whether recovered OMS state may resume submissions. | [`RecoveryReadinessConfig::strict`](src/oms/oms_recovery.rs#L724) — Creates a fail-closed recovery-readiness policy.<br>[`RecoveryReadinessConfig::with_require_valid_wal`](src/oms/oms_recovery.rs#L737) — Sets whether WAL integrity must be valid.<br>[`RecoveryReadinessConfig::with_require_checkpoint`](src/oms/oms_recovery.rs#L743) — Sets whether at least one valid checkpoint is required.<br>[`RecoveryReadinessConfig::with_require_valid_checkpoint_store`](src/oms/oms_recovery.rs#L749) — Sets whether every discovered checkpoint file must validate.<br>[`RecoveryReadinessConfig::with_require_recovery_latest_wal`](src/oms/oms_recovery.rs#L758) — Sets whether recovery must reach the latest inspected WAL sequence.<br>[`RecoveryReadinessConfig::with_require_recovery_submissions_enabled`](src/oms/oms_recovery.rs#L767) — Sets whether the recovery result itself must enable submissions.<br>[`RecoveryReadinessConfig::with_require_reconciliation_when_required`](src/oms/oms_recovery.rs#L776) — Sets whether required venue reconciliation must be represented.<br>[`RecoveryReadinessConfig::with_require_reconciliation_policy_allows_submissions`](src/oms/oms_recovery.rs#L785) — Sets whether reconciliation policy must allow submissions.<br>[`RecoveryReadinessConfig::require_valid_wal`](src/oms/oms_recovery.rs#L795) — Returns whether WAL integrity must be valid.<br>[`RecoveryReadinessConfig::require_checkpoint`](src/oms/oms_recovery.rs#L800) — Returns whether a valid checkpoint is required.<br>[`RecoveryReadinessConfig::require_valid_checkpoint_store`](src/oms/oms_recovery.rs#L805) — Returns whether every discovered checkpoint file must validate.<br>[`RecoveryReadinessConfig::require_recovery_latest_wal`](src/oms/oms_recovery.rs#L810) — Returns whether recovery must reach the latest inspected WAL sequence.<br>[`RecoveryReadinessConfig::require_recovery_submissions_enabled`](src/oms/oms_recovery.rs#L815) — Returns whether recovery must enable submissions.<br>[`RecoveryReadinessConfig::require_reconciliation_when_required`](src/oms/oms_recovery.rs#L820) — Returns whether required venue reconciliation must be represented.<br>[`RecoveryReadinessConfig::require_reconciliation_policy_allows_submissions`](src/oms/oms_recovery.rs#L825) — Returns whether reconciliation policy must allow submissions. |
| `struct` [`RecoveryReadinessDecision`](src/oms/oms_recovery.rs#L839) | Aggregate recovery-readiness decision for restart workflows. | [`RecoveryReadinessDecision::submissions_enabled`](src/oms/oms_recovery.rs#L841) — True when strategy submissions may resume under the selected policy.<br>[`RecoveryReadinessDecision::fail_closed`](src/oms/oms_recovery.rs#L843) — True when at least one blocker requires fail-closed behavior.<br>[`RecoveryReadinessDecision::operator_attention_required`](src/oms/oms_recovery.rs#L845) — True when at least one blocker requires operator attention.<br>[`RecoveryReadinessDecision::latest_wal_sequence`](src/oms/oms_recovery.rs#L847) — Latest sequence decoded during WAL integrity inspection.<br>[`RecoveryReadinessDecision::latest_checkpoint_sequence`](src/oms/oms_recovery.rs#L849) — Latest sequence covered by a valid checkpoint.<br>[`RecoveryReadinessDecision::latest_recovered_sequence`](src/oms/oms_recovery.rs#L851) — Latest sequence applied by recovery.<br>[`RecoveryReadinessDecision::reconciliation_items`](src/oms/oms_recovery.rs#L853) — Number of reconciliation policy items evaluated.<br>[`RecoveryReadinessDecision::blockers`](src/oms/oms_recovery.rs#L855) — Fail-closed blockers found by the evaluator.<br>[`RecoveryReadinessDecision::is_ready`](src/oms/oms_recovery.rs#L860) — Returns true when the decision contains no blockers.<br>[`RecoveryReadinessDecision::has_blocker`](src/oms/oms_recovery.rs#L865) — Returns true when blocker is present. |
| `function` [`evaluate_recovery_readiness`](src/oms/oms_recovery.rs#L872) | Evaluates WAL, checkpoint, recovery, and reconciliation evidence before live submissions resume. | No public members. |
| `function` [`recover_oms_state_from_records`](src/oms/oms_recovery.rs#L961) | Recovers OMS state from already decoded journal records. | No public members. |
| `function` [`recover_oms_state_from_segmented_wal`](src/oms/oms_recovery.rs#L1011) | Recovers OMS state from a segmented WAL and an optional checkpoint. | No public members. |
| `function` [`recover_oms_state_from_segmented_wal_root`](src/oms/oms_recovery.rs#L1029) | Recovers OMS state from an existing segmented WAL root without creating an append handle or modifying files. | No public members. |
| `function` [`recover_latest_checkpoint_from_segmented_wal`](src/oms/oms_recovery.rs#L1210) | Loads the latest checkpoint and recovers state from a segmented WAL. | No public members. |
| `function` [`recover_latest_checkpoint_from_segmented_wal_roots`](src/oms/oms_recovery.rs#L1238) | Loads an optional latest checkpoint and recovers an existing segmented WAL root without creating or modifying either root. | No public members. |
### [`src/oms/oms_routing.rs`](src/oms/oms_routing.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`ShardKey`](src/oms/oms_routing.rs#L16) | Route sharding key. | [`ShardKey::route_id`](src/oms/oms_routing.rs#L18) — Route id.<br>[`ShardKey::account_id`](src/oms/oms_routing.rs#L20) — Account id.<br>[`ShardKey::symbol`](src/oms/oms_routing.rs#L22) — Symbol. |
| `struct` [`ShardRouter`](src/oms/oms_routing.rs#L37) | Deterministic sharding helper. | [`ShardRouter::shard_count`](src/oms/oms_routing.rs#L39) — Number of configured shards.<br>[`ShardRouter::new`](src/oms/oms_routing.rs#L44) — Creates a sharding helper.<br>[`ShardRouter::shard_for`](src/oms/oms_routing.rs#L49) — Returns the shard index for key. |
| `struct` [`OrderThrottle`](src/oms/oms_routing.rs#L77) | Token-bucket style order throttler. | [`OrderThrottle::new`](src/oms/oms_routing.rs#L86) — Creates a throttler.<br>[`OrderThrottle::allow`](src/oms/oms_routing.rs#L96) — Attempts to consume one token at nowns.<br>[`OrderThrottle::tokens`](src/oms/oms_routing.rs#L106) — Returns currently available tokens. |
| `struct` [`ReplayDecision`](src/oms/oms_routing.rs#L126) | Replay decision used by the OMS simulation harness. | [`ReplayDecision::ts_recv_ns`](src/oms/oms_routing.rs#L128) — Decision timestamp.<br>[`ReplayDecision::command`](src/oms/oms_routing.rs#L130) — Command to execute. |
| `struct` [`ReplayResult`](src/oms/oms_routing.rs#L135) | Replay result for deterministic OMS simulation. | [`ReplayResult::reports`](src/oms/oms_routing.rs#L137) — Command reports in replay order.<br>[`ReplayResult::metrics`](src/oms/oms_routing.rs#L139) — Final execution metrics. |
| `function` [`replay_simulated_oms`](src/oms/oms_routing.rs#L143) | Runs a deterministic simulated OMS replay. | No public members. |
| `struct` [`ProviderAdapterContext`](src/oms/oms_routing.rs#L173) | Provider adapter context supplied to convenience adapter builders. | [`ProviderAdapterContext::name`](src/oms/oms_routing.rs#L175) — Adapter name.<br>[`ProviderAdapterContext::routes`](src/oms/oms_routing.rs#L177) — Route configs handled by the adapter.<br>[`ProviderAdapterContext::lifecycle`](src/oms/oms_routing.rs#L179) — Lifecycle state. |
| `trait` [`ExecutionAdapterFactory`](src/oms/oms_routing.rs#L183) | Factory trait for provider-specific execution adapters. | [`ExecutionAdapterFactory::build`](src/oms/oms_routing.rs#L193) — Builds an adapter for context. |
| `struct` [`ProviderAdapterSdk`](src/oms/oms_routing.rs#L198) | Convenience SDK helpers for provider adapters. | [`ProviderAdapterSdk::simulated_capabilities`](src/oms/oms_routing.rs#L202) — Returns default simulated capabilities for adapter tests.<br>[`ProviderAdapterSdk::validate_routes`](src/oms/oms_routing.rs#L211) — Validates route configs for a provider adapter. |
### [`src/oms/oms_safety.rs`](src/oms/oms_safety.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`DisconnectPolicy`](src/oms/oms_safety.rs#L17) | Route safety behavior during disconnects and kill switches. | [`DisconnectPolicy::Hold`](src/oms/oms_safety.rs#L19) — Leave working orders untouched.<br>[`DisconnectPolicy::RejectNew`](src/oms/oms_safety.rs#L21) — Reject new orders while allowing cancels.<br>[`DisconnectPolicy::CancelOpenOrders`](src/oms/oms_safety.rs#L23) — Cancel open orders on disconnect.<br>[`DisconnectPolicy::Freeze`](src/oms/oms_safety.rs#L25) — Reject all order commands. |
| `struct` [`RouteSafetyPolicy`](src/oms/oms_safety.rs#L30) | Safety policy for one route scope. | [`RouteSafetyPolicy::route`](src/oms/oms_safety.rs#L32) — Route key.<br>[`RouteSafetyPolicy::disconnect_policy`](src/oms/oms_safety.rs#L34) — Disconnect behavior.<br>[`RouteSafetyPolicy::kill_switch`](src/oms/oms_safety.rs#L36) — Non-zero rejects new order flow.<br>[`RouteSafetyPolicy::allow_cancels_when_killed`](src/oms/oms_safety.rs#L38) — Non-zero allows cancel commands while killed/frozen.<br>[`RouteSafetyPolicy::reject_new`](src/oms/oms_safety.rs#L43) — Returns true when a new order should be rejected.<br>[`RouteSafetyPolicy::allow_cancel`](src/oms/oms_safety.rs#L54) — Returns true when a cancel command should be allowed. |
| `enum` [`SafetyCondition`](src/oms/oms_safety.rs#L64) | Production safety condition that may require fail-open or fail-closed action. | [`SafetyCondition::MarketDataStale`](src/oms/oms_safety.rs#L66) — Market data is stale for the relevant execution decision.<br>[`SafetyCondition::MarketDataPersistenceDegraded`](src/oms/oms_safety.rs#L68) — Market-data persistence is degraded.<br>[`SafetyCondition::OmsWalDegraded`](src/oms/oms_safety.rs#L70) — OMS WAL or journal persistence is degraded.<br>[`SafetyCondition::CheckpointFailed`](src/oms/oms_safety.rs#L72) — Checkpoint creation or validation failed.<br>[`SafetyCondition::AdapterDisconnected`](src/oms/oms_safety.rs#L74) — Execution adapter/session is disconnected.<br>[`SafetyCondition::DropCopyDisconnected`](src/oms/oms_safety.rs#L76) — Drop-copy channel is disconnected.<br>[`SafetyCondition::ReconciliationMismatch`](src/oms/oms_safety.rs#L78) — Venue/local reconciliation found a mismatch.<br>[`SafetyCondition::RiskUnavailable`](src/oms/oms_safety.rs#L80) — Risk engine or risk dependency is unavailable.<br>[`SafetyCondition::PositionLedgerMismatch`](src/oms/oms_safety.rs#L82) — Position ledger differs from the source of truth.<br>[`SafetyCondition::RouteHealthDegraded`](src/oms/oms_safety.rs#L84) — Route health is degraded. |
| `enum` [`SafetyPolicyAction`](src/oms/oms_safety.rs#L90) | Safety action applied when a condition is active. | [`SafetyPolicyAction::Allow`](src/oms/oms_safety.rs#L92) — Continue without degradation.<br>[`SafetyPolicyAction::AllowDegraded`](src/oms/oms_safety.rs#L94) — Continue in a visible degraded/fail-open mode.<br>[`SafetyPolicyAction::RejectNew`](src/oms/oms_safety.rs#L97) — Reject new orders while allowing cancels.<br>[`SafetyPolicyAction::RejectAll`](src/oms/oms_safety.rs#L99) — Reject all order commands.<br>[`SafetyPolicyAction::RequireOperatorApproval`](src/oms/oms_safety.rs#L101) — Block new submissions until an operator approves recovery.<br>[`SafetyPolicyAction::allows_new_orders`](src/oms/oms_safety.rs#L106) — Returns true when the action allows new submissions.<br>[`SafetyPolicyAction::allows_cancels`](src/oms/oms_safety.rs#L111) — Returns true when the action allows cancels.<br>[`SafetyPolicyAction::is_fail_open`](src/oms/oms_safety.rs#L116) — Returns true when the action represents an explicit degraded allowance. |
| `struct` [`SafetyContext`](src/oms/oms_safety.rs#L124) | Boolean safety condition snapshot for one evaluation. | [`SafetyContext::market_data_stale`](src/oms/oms_safety.rs#L126) — Market data is stale.<br>[`SafetyContext::market_data_persistence_degraded`](src/oms/oms_safety.rs#L128) — Market-data persistence is degraded.<br>[`SafetyContext::oms_wal_degraded`](src/oms/oms_safety.rs#L130) — OMS WAL or journal persistence is degraded.<br>[`SafetyContext::checkpoint_failed`](src/oms/oms_safety.rs#L132) — Checkpoint creation or validation failed.<br>[`SafetyContext::adapter_disconnected`](src/oms/oms_safety.rs#L134) — Execution adapter/session is disconnected.<br>[`SafetyContext::drop_copy_disconnected`](src/oms/oms_safety.rs#L136) — Drop-copy channel is disconnected.<br>[`SafetyContext::reconciliation_mismatch`](src/oms/oms_safety.rs#L138) — Venue/local reconciliation found a mismatch.<br>[`SafetyContext::risk_unavailable`](src/oms/oms_safety.rs#L140) — Risk engine or risk dependency is unavailable.<br>[`SafetyContext::position_ledger_mismatch`](src/oms/oms_safety.rs#L142) — Position ledger differs from the source of truth.<br>[`SafetyContext::route_health_degraded`](src/oms/oms_safety.rs#L144) — Route health is degraded.<br>[`SafetyContext::any_active`](src/oms/oms_safety.rs#L149) — Returns true when any safety condition is active. |
| `struct` [`SafetyPolicy`](src/oms/oms_safety.rs#L166) | Configurable safety policy matrix. | [`SafetyPolicy::market_data_stale`](src/oms/oms_safety.rs#L168) — Action for stale market data.<br>[`SafetyPolicy::market_data_persistence_degraded`](src/oms/oms_safety.rs#L170) — Action for degraded market-data persistence.<br>[`SafetyPolicy::oms_wal_degraded`](src/oms/oms_safety.rs#L172) — Action for degraded OMS WAL or journal.<br>[`SafetyPolicy::checkpoint_failed`](src/oms/oms_safety.rs#L174) — Action for checkpoint failures.<br>[`SafetyPolicy::adapter_disconnected`](src/oms/oms_safety.rs#L176) — Action for disconnected execution adapters.<br>[`SafetyPolicy::drop_copy_disconnected`](src/oms/oms_safety.rs#L178) — Action for disconnected drop-copy.<br>[`SafetyPolicy::reconciliation_mismatch`](src/oms/oms_safety.rs#L180) — Action for reconciliation mismatch.<br>[`SafetyPolicy::risk_unavailable`](src/oms/oms_safety.rs#L182) — Action for unavailable risk dependencies.<br>[`SafetyPolicy::position_ledger_mismatch`](src/oms/oms_safety.rs#L184) — Action for position ledger mismatch.<br>[`SafetyPolicy::route_health_degraded`](src/oms/oms_safety.rs#L186) — Action for degraded route health.<br>[`SafetyPolicy::fail_closed`](src/oms/oms_safety.rs#L207) — Creates a conservative fail-closed policy that rejects new orders for every active condition while still allowing cancels.<br>[`SafetyPolicy::fail_open_degraded`](src/oms/oms_safety.rs#L213) — Creates a visible degraded policy that allows new orders for every active condition and records each allowance as fail-open.<br>[`SafetyPolicy::with_action`](src/oms/oms_safety.rs#L218) — Sets the action for one condition.<br>[`SafetyPolicy::action_for`](src/oms/oms_safety.rs#L241) — Returns the configured action for a condition. |
| `struct` [`SafetyPolicyDecisionItem`](src/oms/oms_safety.rs#L266) | One active safety policy decision item. | [`SafetyPolicyDecisionItem::condition`](src/oms/oms_safety.rs#L268) — Active condition.<br>[`SafetyPolicyDecisionItem::action`](src/oms/oms_safety.rs#L270) — Action selected by the policy. |
| `struct` [`SafetyPolicyDecision`](src/oms/oms_safety.rs#L276) | Safety policy evaluation report. | [`SafetyPolicyDecision::items`](src/oms/oms_safety.rs#L278) — Active condition decisions.<br>[`SafetyPolicyDecision::submissions_enabled`](src/oms/oms_safety.rs#L280) — True when new submissions may continue.<br>[`SafetyPolicyDecision::cancels_enabled`](src/oms/oms_safety.rs#L282) — True when cancel commands may continue.<br>[`SafetyPolicyDecision::operator_approval_required`](src/oms/oms_safety.rs#L284) — True when operator approval is required before submissions resume.<br>[`SafetyPolicyDecision::degraded`](src/oms/oms_safety.rs#L286) — True when at least one active condition is allowed in degraded mode.<br>[`SafetyPolicyDecision::fail_open_count`](src/oms/oms_safety.rs#L288) — Number of active conditions allowed in fail-open degraded mode.<br>[`SafetyPolicyDecision::fail_closed`](src/oms/oms_safety.rs#L291) — True when at least one active condition blocks new submissions or all commands. |
| `function` [`evaluate_safety_policy`](src/oms/oms_safety.rs#L309) | Evaluates a safety policy against current condition flags. | No public members. |
| `struct` [`AdvancedRiskLimits`](src/oms/oms_safety.rs#L376) | Advanced additive risk limits. | [`AdvancedRiskLimits::basic`](src/oms/oms_safety.rs#L378) — Basic route limits.<br>[`AdvancedRiskLimits::max_message_rate_per_sec`](src/oms/oms_safety.rs#L380) — Maximum messages per one-second window.<br>[`AdvancedRiskLimits::max_position_abs`](src/oms/oms_safety.rs#L382) — Maximum absolute net position.<br>[`AdvancedRiskLimits::max_gross_notional`](src/oms/oms_safety.rs#L384) — Maximum gross notional.<br>[`AdvancedRiskLimits::reduce_only`](src/oms/oms_safety.rs#L386) — Reduce-only mode rejects orders that increase exposure. |
| `struct` [`AdvancedRiskGate`](src/oms/oms_safety.rs#L417) | Advanced risk gate with basic limits plus message-rate checks. | [`AdvancedRiskGate::new`](src/oms/oms_safety.rs#L424) — Creates an advanced risk gate. |
| `struct` [`Position`](src/oms/oms_safety.rs#L502) | Position for one account/strategy/symbol scope. | [`Position::net_qty`](src/oms/oms_safety.rs#L504) — Net signed quantity.<br>[`Position::buy_qty`](src/oms/oms_safety.rs#L506) — Buy quantity.<br>[`Position::sell_qty`](src/oms/oms_safety.rs#L508) — Sell quantity.<br>[`Position::gross_notional`](src/oms/oms_safety.rs#L510) — Gross traded notional.<br>[`Position::average_price`](src/oms/oms_safety.rs#L512) — Average price of the current net position. |
| `struct` [`PositionKey`](src/oms/oms_safety.rs#L517) | Position key. | [`PositionKey::account_id`](src/oms/oms_safety.rs#L519) — Account id.<br>[`PositionKey::strategy_id`](src/oms/oms_safety.rs#L521) — Strategy id.<br>[`PositionKey::symbol`](src/oms/oms_safety.rs#L523) — Symbol. |
| `struct` [`PositionLedger`](src/oms/oms_safety.rs#L528) | Fill and position ledger. | [`PositionLedger::new`](src/oms/oms_safety.rs#L534) — Creates an empty ledger.<br>[`PositionLedger::apply_fill`](src/oms/oms_safety.rs#L539) — Applies a trade execution report to the ledger.<br>[`PositionLedger::position`](src/oms/oms_safety.rs#L571) — Returns a position by key.<br>[`PositionLedger::positions`](src/oms/oms_safety.rs#L576) — Returns all positions. |
### [`src/oms/oms_telemetry.rs`](src/oms/oms_telemetry.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`VenueOrderCapabilities`](src/oms/oms_telemetry.rs#L16) | Venue-specific order type and TIF capabilities. | [`VenueOrderCapabilities::market`](src/oms/oms_telemetry.rs#L18) — Market orders are supported.<br>[`VenueOrderCapabilities::limit`](src/oms/oms_telemetry.rs#L20) — Limit orders are supported.<br>[`VenueOrderCapabilities::stop`](src/oms/oms_telemetry.rs#L22) — Stop orders are supported.<br>[`VenueOrderCapabilities::stop_limit`](src/oms/oms_telemetry.rs#L24) — Stop-limit orders are supported.<br>[`VenueOrderCapabilities::tif_day`](src/oms/oms_telemetry.rs#L26) — Day orders are supported.<br>[`VenueOrderCapabilities::tif_gtc`](src/oms/oms_telemetry.rs#L28) — GTC orders are supported.<br>[`VenueOrderCapabilities::tif_ioc`](src/oms/oms_telemetry.rs#L30) — IOC orders are supported.<br>[`VenueOrderCapabilities::tif_fok`](src/oms/oms_telemetry.rs#L32) — FOK orders are supported.<br>[`VenueOrderCapabilities::tif_gtd`](src/oms/oms_telemetry.rs#L34) — GTD orders are supported. |
| `struct` [`NormalizedOrderType`](src/oms/oms_telemetry.rs#L55) | Normalized venue order encoding. | [`NormalizedOrderType::order_type`](src/oms/oms_telemetry.rs#L57) — Canonical order type.<br>[`NormalizedOrderType::time_in_force`](src/oms/oms_telemetry.rs#L59) — Canonical time-in-force. |
| `function` [`normalize_order_type`](src/oms/oms_telemetry.rs#L63) | Validates and normalizes order type/TIF against venue capabilities. | No public members. |
| `struct` [`ExecutionTelemetry`](src/oms/oms_telemetry.rs#L95) | Additive execution telemetry. | [`ExecutionTelemetry::command_queue_depth`](src/oms/oms_telemetry.rs#L97) — Last observed command queue depth.<br>[`ExecutionTelemetry::report_queue_depth`](src/oms/oms_telemetry.rs#L99) — Last observed report queue depth.<br>[`ExecutionTelemetry::latency_samples`](src/oms/oms_telemetry.rs#L101) — Submit-to-report latency sample count.<br>[`ExecutionTelemetry::min_latency_ns`](src/oms/oms_telemetry.rs#L103) — Minimum latency in nanoseconds.<br>[`ExecutionTelemetry::max_latency_ns`](src/oms/oms_telemetry.rs#L105) — Maximum latency in nanoseconds.<br>[`ExecutionTelemetry::total_latency_ns`](src/oms/oms_telemetry.rs#L107) — Sum of latency samples in nanoseconds.<br>[`ExecutionTelemetry::record_latency`](src/oms/oms_telemetry.rs#L112) — Records one latency sample.<br>[`ExecutionTelemetry::average_latency_ns`](src/oms/oms_telemetry.rs#L124) — Returns average latency in nanoseconds. |
| `enum` [`TimestampSource`](src/oms/oms_telemetry.rs#L136) | Timestamp source metadata used for audit and latency attribution. | [`TimestampSource::Unknown`](src/oms/oms_telemetry.rs#L139) — Source is unknown or was not supplied by the host.<br>[`TimestampSource::SystemClock`](src/oms/oms_telemetry.rs#L141) — Host software wall clock, typically Unix nanoseconds.<br>[`TimestampSource::MonotonicClock`](src/oms/oms_telemetry.rs#L143) — Host monotonic clock converted into the trace's nanosecond domain.<br>[`TimestampSource::HardwareClock`](src/oms/oms_telemetry.rs#L145) — Hardware timestamp from a NIC, switch, capture card, or feed appliance.<br>[`TimestampSource::Venue`](src/oms/oms_telemetry.rs#L147) — Venue/exchange supplied timestamp.<br>[`TimestampSource::DropCopy`](src/oms/oms_telemetry.rs#L149) — Drop-copy or post-trade channel timestamp.<br>[`TimestampSource::Journal`](src/oms/oms_telemetry.rs#L151) — WAL or journal append timestamp.<br>[`TimestampSource::Checkpoint`](src/oms/oms_telemetry.rs#L153) — Checkpoint creation timestamp.<br>[`TimestampSource::External`](src/oms/oms_telemetry.rs#L155) — External host-specific timestamp source. |
| `enum` [`TimestampPointKind`](src/oms/oms_telemetry.rs#L161) | Timestamp point kind in a production execution workflow. | [`TimestampPointKind::StrategyDecision`](src/oms/oms_telemetry.rs#L163) — Strategy decision timestamp.<br>[`TimestampPointKind::OmsReceive`](src/oms/oms_telemetry.rs#L165) — OMS command receive/create timestamp.<br>[`TimestampPointKind::WalAppend`](src/oms/oms_telemetry.rs#L167) — WAL append timestamp.<br>[`TimestampPointKind::AdapterSend`](src/oms/oms_telemetry.rs#L169) — Adapter send timestamp.<br>[`TimestampPointKind::Exchange`](src/oms/oms_telemetry.rs#L171) — Exchange or venue timestamp.<br>[`TimestampPointKind::OmsReceiveReport`](src/oms/oms_telemetry.rs#L173) — OMS execution-report receive timestamp.<br>[`TimestampPointKind::DropCopyReceive`](src/oms/oms_telemetry.rs#L175) — Drop-copy receive timestamp.<br>[`TimestampPointKind::Checkpoint`](src/oms/oms_telemetry.rs#L177) — Checkpoint creation timestamp. |
| `struct` [`ExecutionTimestampSources`](src/oms/oms_telemetry.rs#L183) | Source metadata for every timestamp in an execution trace. | [`ExecutionTimestampSources::strategy_decision`](src/oms/oms_telemetry.rs#L185) — Source for [`ExecutionTimestampTrace::strategy_decision_ns`](src/oms/oms_telemetry.rs#L207).<br>[`ExecutionTimestampSources::oms_receive`](src/oms/oms_telemetry.rs#L187) — Source for [`ExecutionTimestampTrace::oms_receive_ns`](src/oms/oms_telemetry.rs#L209).<br>[`ExecutionTimestampSources::wal_append`](src/oms/oms_telemetry.rs#L189) — Source for [`ExecutionTimestampTrace::wal_append_ns`](src/oms/oms_telemetry.rs#L211).<br>[`ExecutionTimestampSources::adapter_send`](src/oms/oms_telemetry.rs#L191) — Source for [`ExecutionTimestampTrace::adapter_send_ns`](src/oms/oms_telemetry.rs#L213).<br>[`ExecutionTimestampSources::exchange`](src/oms/oms_telemetry.rs#L193) — Source for [`ExecutionTimestampTrace::exchange_ns`](src/oms/oms_telemetry.rs#L215).<br>[`ExecutionTimestampSources::oms_receive_report`](src/oms/oms_telemetry.rs#L195) — Source for [`ExecutionTimestampTrace::oms_receive_report_ns`](src/oms/oms_telemetry.rs#L217).<br>[`ExecutionTimestampSources::drop_copy_receive`](src/oms/oms_telemetry.rs#L197) — Source for [`ExecutionTimestampTrace::drop_copy_receive_ns`](src/oms/oms_telemetry.rs#L219).<br>[`ExecutionTimestampSources::checkpoint`](src/oms/oms_telemetry.rs#L199) — Source for [`ExecutionTimestampTrace::checkpoint_ns`](src/oms/oms_telemetry.rs#L221). |
| `struct` [`ExecutionTimestampTrace`](src/oms/oms_telemetry.rs#L205) | Explicit timestamp trace for one execution workflow. | [`ExecutionTimestampTrace::strategy_decision_ns`](src/oms/oms_telemetry.rs#L207) — Strategy decision timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::oms_receive_ns`](src/oms/oms_telemetry.rs#L209) — OMS command receive/create timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::wal_append_ns`](src/oms/oms_telemetry.rs#L211) — WAL append timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::adapter_send_ns`](src/oms/oms_telemetry.rs#L213) — Adapter send timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::exchange_ns`](src/oms/oms_telemetry.rs#L215) — Exchange or venue timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::oms_receive_report_ns`](src/oms/oms_telemetry.rs#L217) — OMS execution-report receive timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::drop_copy_receive_ns`](src/oms/oms_telemetry.rs#L219) — Drop-copy receive timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::checkpoint_ns`](src/oms/oms_telemetry.rs#L221) — Checkpoint creation timestamp in nanoseconds.<br>[`ExecutionTimestampTrace::sources`](src/oms/oms_telemetry.rs#L223) — Source metadata for every timestamp.<br>[`ExecutionTimestampTrace::new`](src/oms/oms_telemetry.rs#L228) — Creates an empty timestamp trace.<br>[`ExecutionTimestampTrace::from_order_request`](src/oms/oms_telemetry.rs#L252) — Creates a trace from a new-order request.<br>[`ExecutionTimestampTrace::with_strategy_decision`](src/oms/oms_telemetry.rs#L259) — Adds strategy decision time.<br>[`ExecutionTimestampTrace::with_oms_receive`](src/oms/oms_telemetry.rs#L270) — Adds OMS receive time.<br>[`ExecutionTimestampTrace::with_wal_append`](src/oms/oms_telemetry.rs#L277) — Adds WAL append time.<br>[`ExecutionTimestampTrace::with_adapter_send`](src/oms/oms_telemetry.rs#L284) — Adds adapter send time.<br>[`ExecutionTimestampTrace::with_exchange`](src/oms/oms_telemetry.rs#L291) — Adds exchange or venue time.<br>[`ExecutionTimestampTrace::with_oms_receive_report`](src/oms/oms_telemetry.rs#L298) — Adds OMS execution-report receive time.<br>[`ExecutionTimestampTrace::with_drop_copy_receive`](src/oms/oms_telemetry.rs#L309) — Adds drop-copy receive time.<br>[`ExecutionTimestampTrace::with_checkpoint`](src/oms/oms_telemetry.rs#L320) — Adds checkpoint creation time.<br>[`ExecutionTimestampTrace::observe_event`](src/oms/oms_telemetry.rs#L327) — Adds exchange and OMS report receive times from an execution event.<br>[`ExecutionTimestampTrace::latency_attribution`](src/oms/oms_telemetry.rs#L338) — Computes latency attribution from the trace.<br>[`ExecutionTimestampTrace::validate`](src/oms/oms_telemetry.rs#L361) — Validates timestamp ordering and exchange clock skew. |
| `struct` [`ExecutionLatencyAttribution`](src/oms/oms_telemetry.rs#L369) | Latency attribution derived from [ExecutionTimestampTrace]. | [`ExecutionLatencyAttribution::strategy_to_oms_ns`](src/oms/oms_telemetry.rs#L371) — Strategy decision to OMS receive latency.<br>[`ExecutionLatencyAttribution::oms_to_wal_append_ns`](src/oms/oms_telemetry.rs#L373) — OMS receive to WAL append latency.<br>[`ExecutionLatencyAttribution::wal_to_adapter_send_ns`](src/oms/oms_telemetry.rs#L375) — WAL append to adapter send latency.<br>[`ExecutionLatencyAttribution::adapter_to_exchange_ns`](src/oms/oms_telemetry.rs#L377) — Adapter send to exchange timestamp latency.<br>[`ExecutionLatencyAttribution::exchange_to_oms_report_ns`](src/oms/oms_telemetry.rs#L379) — Exchange timestamp to OMS report receive latency.<br>[`ExecutionLatencyAttribution::oms_report_to_drop_copy_ns`](src/oms/oms_telemetry.rs#L381) — OMS report receive to drop-copy receive latency.<br>[`ExecutionLatencyAttribution::report_to_checkpoint_ns`](src/oms/oms_telemetry.rs#L383) — OMS report receive to checkpoint latency.<br>[`ExecutionLatencyAttribution::end_to_end_ns`](src/oms/oms_telemetry.rs#L385) — First observed timestamp to last observed timestamp latency. |
| `struct` [`TimestampDisciplineConfig`](src/oms/oms_telemetry.rs#L391) | Timestamp validation configuration. | [`TimestampDisciplineConfig::max_clock_skew_ns`](src/oms/oms_telemetry.rs#L393) — Maximum tolerated exchange-vs-OMS clock skew in nanoseconds.<br>[`TimestampDisciplineConfig::require_internal_monotonic`](src/oms/oms_telemetry.rs#L395) — Validate monotonic order for known internal timestamps.<br>[`TimestampDisciplineConfig::require_exchange_timestamp`](src/oms/oms_telemetry.rs#L397) — Require a non-zero exchange timestamp when validating events. |
| `enum` [`TimestampDisciplineIssueKind`](src/oms/oms_telemetry.rs#L413) | Timestamp validation issue kind. | [`TimestampDisciplineIssueKind::MissingTimestamp`](src/oms/oms_telemetry.rs#L415) — A required timestamp is missing.<br>[`TimestampDisciplineIssueKind::NonMonotonic`](src/oms/oms_telemetry.rs#L417) — A later workflow point has an earlier timestamp.<br>[`TimestampDisciplineIssueKind::ClockSkewExceeded`](src/oms/oms_telemetry.rs#L419) — Exchange and OMS report timestamps exceed the configured skew budget. |
| `struct` [`TimestampDisciplineIssue`](src/oms/oms_telemetry.rs#L425) | One timestamp validation issue. | [`TimestampDisciplineIssue::kind`](src/oms/oms_telemetry.rs#L427) — Issue kind.<br>[`TimestampDisciplineIssue::first`](src/oms/oms_telemetry.rs#L429) — Earlier point in the comparison, or the missing point.<br>[`TimestampDisciplineIssue::second`](src/oms/oms_telemetry.rs#L431) — Later point in the comparison, or the missing point.<br>[`TimestampDisciplineIssue::first_ns`](src/oms/oms_telemetry.rs#L433) — First timestamp value.<br>[`TimestampDisciplineIssue::second_ns`](src/oms/oms_telemetry.rs#L435) — Second timestamp value.<br>[`TimestampDisciplineIssue::delta_ns`](src/oms/oms_telemetry.rs#L437) — Observed absolute delta in nanoseconds. |
| `struct` [`TimestampDisciplineReport`](src/oms/oms_telemetry.rs#L443) | Timestamp validation summary. | [`TimestampDisciplineReport::issue_count`](src/oms/oms_telemetry.rs#L445) — Number of validation issues.<br>[`TimestampDisciplineReport::max_clock_skew_ns`](src/oms/oms_telemetry.rs#L447) — Maximum observed exchange-vs-OMS clock skew in nanoseconds.<br>[`TimestampDisciplineReport::issues`](src/oms/oms_telemetry.rs#L449) — Per-issue detail.<br>[`TimestampDisciplineReport::is_clean`](src/oms/oms_telemetry.rs#L454) — Returns true when no timestamp issues were found. |
### [`src/operations/audit_bundle.rs`](src/operations/audit_bundle.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`ExecutionAuditArtifactKind`](src/operations/audit_bundle.rs#L31) | Evidence class stored in an execution incident bundle. | [`ExecutionAuditArtifactKind::ExecutionWal`](src/operations/audit_bundle.rs#L33) — One or more execution write-ahead-log segments.<br>[`ExecutionAuditArtifactKind::ExecutionCheckpoint`](src/operations/audit_bundle.rs#L35) — Latest execution checkpoint covering the incident range.<br>[`ExecutionAuditArtifactKind::RecoveryReport`](src/operations/audit_bundle.rs#L37) — Recovery plan, execution result, or integrity report.<br>[`ExecutionAuditArtifactKind::ReconciliationReport`](src/operations/audit_bundle.rs#L39) — Venue or drop-copy reconciliation report.<br>[`ExecutionAuditArtifactKind::RouteConfig`](src/operations/audit_bundle.rs#L41) — Redacted route configuration.<br>[`ExecutionAuditArtifactKind::RiskConfig`](src/operations/audit_bundle.rs#L43) — Redacted risk configuration.<br>[`ExecutionAuditArtifactKind::AdapterHealth`](src/operations/audit_bundle.rs#L45) — Adapter health snapshot or transition history.<br>[`ExecutionAuditArtifactKind::ExecutionMetrics`](src/operations/audit_bundle.rs#L47) — Execution metrics and service-level objective snapshot.<br>[`ExecutionAuditArtifactKind::MarketDataWal`](src/operations/audit_bundle.rs#L49) — Relevant normalized or raw market-data WAL range.<br>[`ExecutionAuditArtifactKind::StrategyIntent`](src/operations/audit_bundle.rs#L51) — Strategy intent and parent/child lineage records.<br>[`ExecutionAuditArtifactKind::DropCopy`](src/operations/audit_bundle.rs#L53) — Drop-copy execution records.<br>[`ExecutionAuditArtifactKind::BuildMetadata`](src/operations/audit_bundle.rs#L55) — Version, build, dependency, and deployment metadata.<br>[`ExecutionAuditArtifactKind::OperatorAudit`](src/operations/audit_bundle.rs#L57) — Operator-command audit records.<br>[`ExecutionAuditArtifactKind::Other`](src/operations/audit_bundle.rs#L59) — Deployment-specific evidence not represented by another kind.<br>[`ExecutionAuditArtifactKind::PRODUCTION_REQUIRED`](src/operations/audit_bundle.rs#L64) — Evidence classes required by the production incident profile.<br>[`ExecutionAuditArtifactKind::as_str`](src/operations/audit_bundle.rs#L80) — Returns the stable manifest spelling for this evidence class. |
| `enum` [`ExecutionAuditBundleProfile`](src/operations/audit_bundle.rs#L129) | Evidence-coverage policy applied to an audit bundle. | [`ExecutionAuditBundleProfile::ProductionIncident`](src/operations/audit_bundle.rs#L132) — Require every production incident evidence class.<br>[`ExecutionAuditBundleProfile::Custom`](src/operations/audit_bundle.rs#L134) — Require only artifacts explicitly marked as required.<br>[`ExecutionAuditBundleProfile::as_str`](src/operations/audit_bundle.rs#L139) — Returns the stable manifest spelling for this profile. |
| `struct` [`ExecutionAuditTimeRange`](src/operations/audit_bundle.rs#L157) | Inclusive incident time range in Unix nanoseconds. | [`ExecutionAuditTimeRange::new`](src/operations/audit_bundle.rs#L166) — Creates an inclusive incident time range.<br>[`ExecutionAuditTimeRange::start_ns`](src/operations/audit_bundle.rs#L171) — Returns the inclusive range start in Unix nanoseconds.<br>[`ExecutionAuditTimeRange::end_ns`](src/operations/audit_bundle.rs#L176) — Returns the inclusive range end in Unix nanoseconds. |
| `struct` [`ExecutionAuditArtifact`](src/operations/audit_bundle.rs#L189) | One file or in-memory payload requested for an audit bundle. | [`ExecutionAuditArtifact::from_file`](src/operations/audit_bundle.rs#L213) — Creates an artifact copied from an existing regular file.<br>[`ExecutionAuditArtifact::from_bytes`](src/operations/audit_bundle.rs#L230) — Creates an artifact from caller-owned bytes.<br>[`ExecutionAuditArtifact::with_source_label`](src/operations/audit_bundle.rs#L245) — Sets a non-sensitive logical source label recorded in the manifest.<br>[`ExecutionAuditArtifact::optional`](src/operations/audit_bundle.rs#L254) — Marks this artifact optional for a custom bundle.<br>[`ExecutionAuditArtifact::kind`](src/operations/audit_bundle.rs#L260) — Returns the evidence class.<br>[`ExecutionAuditArtifact::bundle_path`](src/operations/audit_bundle.rs#L265) — Returns the relative destination path inside the bundle.<br>[`ExecutionAuditArtifact::source_label`](src/operations/audit_bundle.rs#L270) — Returns the non-sensitive logical source label.<br>[`ExecutionAuditArtifact::is_required`](src/operations/audit_bundle.rs#L275) — Returns whether absence must fail export. |
| `struct` [`ExecutionAuditBundleRequest`](src/operations/audit_bundle.rs#L282) | Caller-built request for one incident audit bundle. | [`ExecutionAuditBundleRequest::new`](src/operations/audit_bundle.rs#L293) — Creates a production-profile request with no artifacts.<br>[`ExecutionAuditBundleRequest::with_profile`](src/operations/audit_bundle.rs#L309) — Selects the bundle evidence profile.<br>[`ExecutionAuditBundleRequest::with_execution_manifest`](src/operations/audit_bundle.rs#L315) — Attaches the engine's read-only incident manifest.<br>[`ExecutionAuditBundleRequest::with_artifact`](src/operations/audit_bundle.rs#L321) — Appends one artifact while preserving caller order in the manifest.<br>[`ExecutionAuditBundleRequest::push_artifact`](src/operations/audit_bundle.rs#L327) — Appends one artifact while preserving caller order in the manifest.<br>[`ExecutionAuditBundleRequest::incident_id`](src/operations/audit_bundle.rs#L332) — Returns the incident identifier.<br>[`ExecutionAuditBundleRequest::generated_ns`](src/operations/audit_bundle.rs#L337) — Returns the manifest creation timestamp in Unix nanoseconds.<br>[`ExecutionAuditBundleRequest::time_range`](src/operations/audit_bundle.rs#L342) — Returns the inclusive incident time range.<br>[`ExecutionAuditBundleRequest::profile`](src/operations/audit_bundle.rs#L347) — Returns the evidence profile.<br>[`ExecutionAuditBundleRequest::artifacts`](src/operations/audit_bundle.rs#L352) — Returns requested artifacts in deterministic manifest order. |
| `struct` [`ExecutionAuditBundleConfig`](src/operations/audit_bundle.rs#L359) | Filesystem and capacity policy for audit bundle export. | [`ExecutionAuditBundleConfig::DEFAULT_MAX_ARTIFACTS`](src/operations/audit_bundle.rs#L371) — Default maximum number of manifest artifact entries.<br>[`ExecutionAuditBundleConfig::DEFAULT_MAX_ARTIFACT_BYTES`](src/operations/audit_bundle.rs#L373) — Default maximum bytes for one artifact (4 GiB).<br>[`ExecutionAuditBundleConfig::DEFAULT_MAX_TOTAL_BYTES`](src/operations/audit_bundle.rs#L375) — Default maximum bytes across present artifacts (32 GiB).<br>[`ExecutionAuditBundleConfig::DEFAULT_MAX_MANIFEST_BYTES`](src/operations/audit_bundle.rs#L377) — Default maximum encoded manifest bytes (4 MiB).<br>[`ExecutionAuditBundleConfig::DEFAULT_COPY_BUFFER_BYTES`](src/operations/audit_bundle.rs#L379) — Default streaming copy buffer bytes.<br>[`ExecutionAuditBundleConfig::new`](src/operations/audit_bundle.rs#L382) — Creates a conservative, durability-enabled export policy.<br>[`ExecutionAuditBundleConfig::with_limits`](src/operations/audit_bundle.rs#L395) — Sets artifact-count and byte ceilings.<br>[`ExecutionAuditBundleConfig::with_max_manifest_bytes`](src/operations/audit_bundle.rs#L408) — Sets the encoded manifest byte ceiling.<br>[`ExecutionAuditBundleConfig::with_copy_buffer_bytes`](src/operations/audit_bundle.rs#L414) — Sets the streaming copy buffer size.<br>[`ExecutionAuditBundleConfig::with_sync_on_write`](src/operations/audit_bundle.rs#L420) — Sets whether files and the destination directory are synchronized.<br>[`ExecutionAuditBundleConfig::root`](src/operations/audit_bundle.rs#L426) — Returns the destination root.<br>[`ExecutionAuditBundleConfig::max_artifacts`](src/operations/audit_bundle.rs#L431) — Returns the maximum manifest artifact count.<br>[`ExecutionAuditBundleConfig::max_artifact_bytes`](src/operations/audit_bundle.rs#L436) — Returns the maximum bytes for one artifact.<br>[`ExecutionAuditBundleConfig::max_total_bytes`](src/operations/audit_bundle.rs#L441) — Returns the maximum aggregate artifact bytes.<br>[`ExecutionAuditBundleConfig::max_manifest_bytes`](src/operations/audit_bundle.rs#L446) — Returns the maximum encoded manifest bytes.<br>[`ExecutionAuditBundleConfig::copy_buffer_bytes`](src/operations/audit_bundle.rs#L451) — Returns the streaming copy buffer size.<br>[`ExecutionAuditBundleConfig::sync_on_write`](src/operations/audit_bundle.rs#L456) — Returns whether durable file and directory synchronization is enabled. |
| `struct` [`ExecutionAuditBundleReport`](src/operations/audit_bundle.rs#L463) | Successful audit bundle installation result. | [`ExecutionAuditBundleReport::bundle_path`](src/operations/audit_bundle.rs#L477) — Returns the atomically installed bundle directory.<br>[`ExecutionAuditBundleReport::manifest_path`](src/operations/audit_bundle.rs#L482) — Returns the JSON manifest path.<br>[`ExecutionAuditBundleReport::incident_id`](src/operations/audit_bundle.rs#L487) — Returns the incident identifier.<br>[`ExecutionAuditBundleReport::profile`](src/operations/audit_bundle.rs#L492) — Returns the evidence profile.<br>[`ExecutionAuditBundleReport::artifact_count`](src/operations/audit_bundle.rs#L497) — Returns the number of manifest artifact entries.<br>[`ExecutionAuditBundleReport::present_artifact_count`](src/operations/audit_bundle.rs#L502) — Returns the number of copied or generated artifacts.<br>[`ExecutionAuditBundleReport::missing_optional_count`](src/operations/audit_bundle.rs#L507) — Returns the number of absent optional artifacts.<br>[`ExecutionAuditBundleReport::total_artifact_bytes`](src/operations/audit_bundle.rs#L512) — Returns aggregate bytes across present artifacts.<br>[`ExecutionAuditBundleReport::manifest_sha256`](src/operations/audit_bundle.rs#L517) — Returns the SHA-256 digest of the exact JSON manifest bytes. |
| `struct` [`ExecutionAuditBundleVerification`](src/operations/audit_bundle.rs#L524) | Successful independent bundle verification result. | [`ExecutionAuditBundleVerification::bundle_path`](src/operations/audit_bundle.rs#L537) — Returns the verified bundle directory.<br>[`ExecutionAuditBundleVerification::incident_id`](src/operations/audit_bundle.rs#L542) — Returns the verified incident identifier.<br>[`ExecutionAuditBundleVerification::profile`](src/operations/audit_bundle.rs#L547) — Returns the verified evidence profile.<br>[`ExecutionAuditBundleVerification::artifact_count`](src/operations/audit_bundle.rs#L552) — Returns the number of verified manifest artifact entries.<br>[`ExecutionAuditBundleVerification::present_artifact_count`](src/operations/audit_bundle.rs#L557) — Returns the number of verified present artifacts.<br>[`ExecutionAuditBundleVerification::missing_optional_count`](src/operations/audit_bundle.rs#L562) — Returns the number of verified absent optional artifacts.<br>[`ExecutionAuditBundleVerification::total_artifact_bytes`](src/operations/audit_bundle.rs#L567) — Returns aggregate verified artifact bytes.<br>[`ExecutionAuditBundleVerification::manifest_sha256`](src/operations/audit_bundle.rs#L572) — Returns the verified SHA-256 digest of the manifest bytes. |
| `enum` [`ExecutionAuditBundleError`](src/operations/audit_bundle.rs#L580) | Audit bundle validation, export, or verification error. | [`ExecutionAuditBundleError::InvalidConfig`](src/operations/audit_bundle.rs#L582) — Export configuration is internally inconsistent.<br>[`ExecutionAuditBundleError::InvalidIncidentId`](src/operations/audit_bundle.rs#L584) — Incident identifier is empty, too long, or not filename-safe ASCII.<br>[`ExecutionAuditBundleError::InvalidTimeRange`](src/operations/audit_bundle.rs#L586) — Incident range ends before it starts.<br>[`ExecutionAuditBundleError::InvalidBundlePath`](src/operations/audit_bundle.rs#L588) — Artifact path is absolute, non-portable, too long, or contains traversal.<br>[`ExecutionAuditBundleError::ReservedBundlePath`](src/operations/audit_bundle.rs#L590) — Artifact path collides with a reserved manifest path.<br>[`ExecutionAuditBundleError::DuplicateBundlePath`](src/operations/audit_bundle.rs#L592) — Two artifact paths collide, including case-insensitive platforms.<br>[`ExecutionAuditBundleError::ArtifactCapacityExceeded`](src/operations/audit_bundle.rs#L594) — Artifact count exceeds the configured ceiling.<br>[`ExecutionAuditBundleError::ArtifactTooLarge`](src/operations/audit_bundle.rs#L601) — One artifact exceeds the configured byte ceiling.<br>[`ExecutionAuditBundleError::BundleTooLarge`](src/operations/audit_bundle.rs#L610) — Aggregate artifact bytes exceed the configured ceiling.<br>[`ExecutionAuditBundleError::MissingRequiredArtifact`](src/operations/audit_bundle.rs#L617) — An explicitly required source file is absent.<br>[`ExecutionAuditBundleError::MissingProductionArtifact`](src/operations/audit_bundle.rs#L624) — The production profile is missing an evidence class.<br>[`ExecutionAuditBundleError::SymbolicLink`](src/operations/audit_bundle.rs#L626) — Source or bundle entry is a symbolic link.<br>[`ExecutionAuditBundleError::NotRegularFile`](src/operations/audit_bundle.rs#L628) — Source or bundle entry is not a regular file.<br>[`ExecutionAuditBundleError::DestinationExists`](src/operations/audit_bundle.rs#L630) — Final bundle destination already exists.<br>[`ExecutionAuditBundleError::InvalidManifest`](src/operations/audit_bundle.rs#L632) — Manifest is missing, malformed, inconsistent, or unsupported.<br>[`ExecutionAuditBundleError::DigestMismatch`](src/operations/audit_bundle.rs#L634) — A payload or manifest digest differs from its recorded digest.<br>[`ExecutionAuditBundleError::Io`](src/operations/audit_bundle.rs#L639) — Filesystem operation failed. |
| `struct` [`ExecutionAuditBundleExporter`](src/operations/audit_bundle.rs#L727) | Control-plane exporter and verifier for execution incident bundles. | [`ExecutionAuditBundleExporter::new`](src/operations/audit_bundle.rs#L733) — Creates an exporter without touching the filesystem.<br>[`ExecutionAuditBundleExporter::config`](src/operations/audit_bundle.rs#L738) — Returns exporter configuration.<br>[`ExecutionAuditBundleExporter::export`](src/operations/audit_bundle.rs#L751) — Exports, verifies, and atomically installs one bundle directory.<br>[`ExecutionAuditBundleExporter::verify`](src/operations/audit_bundle.rs#L883) — Independently verifies a previously installed bundle below this root. |
### [`src/operations/certification_venue.rs`](src/operations/certification_venue.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`CertificationCommandKind`](src/operations/certification_venue.rs#L28) | A command expected by a scripted certification scenario. | [`CertificationCommandKind::Submit`](src/operations/certification_venue.rs#L30) — New-order submission.<br>[`CertificationCommandKind::Cancel`](src/operations/certification_venue.rs#L32) — Order cancellation.<br>[`CertificationCommandKind::Amend`](src/operations/certification_venue.rs#L34) — Cancel/replace request.<br>[`CertificationCommandKind::Poll`](src/operations/certification_venue.rs#L36) — Adapter polling/control-plane processing.<br>[`CertificationCommandKind::Recover`](src/operations/certification_venue.rs#L38) — Open-order recovery. |
| `enum` [`CertificationRaceOutcome`](src/operations/certification_venue.rs#L44) | Outcome for the request side of a fill-versus-cancel/replace race. | [`CertificationRaceOutcome::Ack`](src/operations/certification_venue.rs#L46) — The cancel or replace request is acknowledged after the fill.<br>[`CertificationRaceOutcome::Reject`](src/operations/certification_venue.rs#L48) — The cancel or replace request is rejected after the fill. |
| `enum` [`CertificationScenarioKind`](src/operations/certification_venue.rs#L55) | Stable classification for certification scenarios and coverage reports. | [`CertificationScenarioKind::Accept`](src/operations/certification_venue.rs#L57) — New order accepted without a fill.<br>[`CertificationScenarioKind::Reject`](src/operations/certification_venue.rs#L59) — New order rejected.<br>[`CertificationScenarioKind::PartialFill`](src/operations/certification_venue.rs#L61) — New order accepted and partially filled.<br>[`CertificationScenarioKind::FullFill`](src/operations/certification_venue.rs#L63) — New order accepted and fully filled.<br>[`CertificationScenarioKind::CancelAck`](src/operations/certification_venue.rs#L65) — Cancel acknowledged.<br>[`CertificationScenarioKind::CancelReject`](src/operations/certification_venue.rs#L67) — Cancel rejected.<br>[`CertificationScenarioKind::ReplaceAck`](src/operations/certification_venue.rs#L69) — Replace acknowledged.<br>[`CertificationScenarioKind::ReplaceReject`](src/operations/certification_venue.rs#L71) — Replace rejected.<br>[`CertificationScenarioKind::CancelReplaceRace`](src/operations/certification_venue.rs#L73) — Fill raced with cancel or replace processing.<br>[`CertificationScenarioKind::DuplicateReports`](src/operations/certification_venue.rs#L75) — A retained report was delivered more than once.<br>[`CertificationScenarioKind::OutOfOrderReports`](src/operations/certification_venue.rs#L77) — The latest two retained reports were delivered in reverse order.<br>[`CertificationScenarioKind::Disconnect`](src/operations/certification_venue.rs#L79) — Session disconnected.<br>[`CertificationScenarioKind::Reconnect`](src/operations/certification_venue.rs#L81) — Session reconnected.<br>[`CertificationScenarioKind::Resend`](src/operations/certification_venue.rs#L83) — Retained reports were resent from a sequence number.<br>[`CertificationScenarioKind::SequenceReset`](src/operations/certification_venue.rs#L85) — Outbound report sequence was reset.<br>[`CertificationScenarioKind::RecoveryRestatement`](src/operations/certification_venue.rs#L87) — Open orders were restated during recovery.<br>[`CertificationScenarioKind::SlowVenue`](src/operations/certification_venue.rs#L89) — Report delivery was delayed by a deterministic poll count.<br>[`CertificationScenarioKind::MalformedProviderResponse`](src/operations/certification_venue.rs#L91) — Provider input failed canonical decoding or validation.<br>[`CertificationScenarioKind::ALL`](src/operations/certification_venue.rs#L96) — Every scenario kind in stable discriminant order. |
| `enum` [`CertificationScenario`](src/operations/certification_venue.rs#L129) | One deterministic venue behavior in a certification script. | [`CertificationScenario::Accept`](src/operations/certification_venue.rs#L131) — Accepts a new order and leaves it working.<br>[`CertificationScenario::Reject`](src/operations/certification_venue.rs#L133) — Rejects a new order with structured diagnostics.<br>[`CertificationScenario::PartialFill`](src/operations/certification_venue.rs#L140) — Accepts a new order and reports a partial fill.<br>[`CertificationScenario::FullFill`](src/operations/certification_venue.rs#L147) — Accepts a new order and reports a complete fill.<br>[`CertificationScenario::CancelAck`](src/operations/certification_venue.rs#L152) — Acknowledges a cancel request.<br>[`CertificationScenario::CancelReject`](src/operations/certification_venue.rs#L154) — Rejects a cancel request while preserving the current order state.<br>[`CertificationScenario::ReplaceAck`](src/operations/certification_venue.rs#L159) — Acknowledges a cancel/replace request.<br>[`CertificationScenario::ReplaceReject`](src/operations/certification_venue.rs#L161) — Rejects a cancel/replace request while preserving current order state.<br>[`CertificationScenario::CancelReplaceRace`](src/operations/certification_venue.rs#L166) — Emits a fill before the result of an in-flight cancel or replace.<br>[`CertificationScenario::DuplicateReports`](src/operations/certification_venue.rs#L175) — Re-delivers the latest retained report without assigning a new sequence.<br>[`CertificationScenario::OutOfOrderReports`](src/operations/certification_venue.rs#L180) — Re-delivers the latest two retained reports newest-first.<br>[`CertificationScenario::Disconnect`](src/operations/certification_venue.rs#L182) — Marks the venue disconnected.<br>[`CertificationScenario::Reconnect`](src/operations/certification_venue.rs#L184) — Marks the venue reconnected.<br>[`CertificationScenario::Resend`](src/operations/certification_venue.rs#L186) — Re-delivers retained reports from an inclusive report sequence.<br>[`CertificationScenario::SequenceReset`](src/operations/certification_venue.rs#L191) — Sets the next newly generated report sequence.<br>[`CertificationScenario::RecoveryRestatement`](src/operations/certification_venue.rs#L196) — Restates every non-terminal order through recoveropenorders.<br>[`CertificationScenario::SlowVenue`](src/operations/certification_venue.rs#L198) — Delays subsequently generated reports by this many poll calls.<br>[`CertificationScenario::MalformedProviderResponse`](src/operations/certification_venue.rs#L203) — Simulates provider bytes that cannot become a canonical event.<br>[`CertificationScenario::kind`](src/operations/certification_venue.rs#L211) — Returns the stable scenario classification.<br>[`CertificationScenario::expected_command`](src/operations/certification_venue.rs#L237) — Returns the adapter operation that consumes this scenario. |
| `struct` [`CertificationVenueConfig`](src/operations/certification_venue.rs#L261) | Fixed resource bounds for a certification venue. | [`CertificationVenueConfig::new`](src/operations/certification_venue.rs#L275) — Creates a configuration with explicit fixed bounds.<br>[`CertificationVenueConfig::scenario_capacity`](src/operations/certification_venue.rs#L300) — Returns the maximum scripted scenario count.<br>[`CertificationVenueConfig::order_capacity`](src/operations/certification_venue.rs#L305) — Returns the maximum tracked order count.<br>[`CertificationVenueConfig::pending_report_capacity`](src/operations/certification_venue.rs#L310) — Returns the maximum delayed report count.<br>[`CertificationVenueConfig::retained_report_capacity`](src/operations/certification_venue.rs#L315) — Returns the retained report count used by duplicate/resend scenarios.<br>[`CertificationVenueConfig::transcript_capacity`](src/operations/certification_venue.rs#L320) — Returns the retained transcript-entry count. |
| `enum` [`CertificationVenueError`](src/operations/certification_venue.rs#L340) | Typed certification-venue failure. | [`CertificationVenueError::InvalidConfig`](src/operations/certification_venue.rs#L342) — One or more configured bounds are zero.<br>[`CertificationVenueError::ScenarioBufferFull`](src/operations/certification_venue.rs#L344) — The scenario queue reached its configured capacity.<br>[`CertificationVenueError::OrderCapacityExceeded`](src/operations/certification_venue.rs#L346) — The tracked-order table reached its configured capacity.<br>[`CertificationVenueError::PendingReportBufferFull`](src/operations/certification_venue.rs#L348) — The delayed-report queue reached its configured capacity.<br>[`CertificationVenueError::ReportSequenceExhausted`](src/operations/certification_venue.rs#L350) — Newly generated report sequence space is exhausted.<br>[`CertificationVenueError::ScriptExhausted`](src/operations/certification_venue.rs#L352) — No scripted scenario is available for the requested operation.<br>[`CertificationVenueError::UnexpectedCommand`](src/operations/certification_venue.rs#L357) — The next scenario expects a different operation.<br>[`CertificationVenueError::UnknownOrder`](src/operations/certification_venue.rs#L364) — The requested order is unknown to this venue.<br>[`CertificationVenueError::InvalidScenario`](src/operations/certification_venue.rs#L366) — Scenario quantity or sequence data is invalid for current state.<br>[`CertificationVenueError::InsufficientReportHistory`](src/operations/certification_venue.rs#L368) — Retained history does not contain enough reports for the scenario. |
| `struct` [`CertificationReport`](src/operations/certification_venue.rs#L405) | One generated canonical report with its venue session sequence. | [`CertificationReport::sequence`](src/operations/certification_venue.rs#L412) — Returns the venue report sequence.<br>[`CertificationReport::event`](src/operations/certification_venue.rs#L417) — Returns the canonical execution event. |
| `enum` [`CertificationStepResult`](src/operations/certification_venue.rs#L425) | Result recorded after consuming one scripted scenario. | [`CertificationStepResult::Applied`](src/operations/certification_venue.rs#L427) — Scenario completed and generated its expected effect.<br>[`CertificationStepResult::InjectedFailure`](src/operations/certification_venue.rs#L429) — Scenario deliberately produced a provider failure. |
| `struct` [`CertificationTranscriptEntry`](src/operations/certification_venue.rs#L434) | Bounded transcript metadata for one consumed scenario. | [`CertificationTranscriptEntry::ordinal`](src/operations/certification_venue.rs#L446) — Returns the monotonic transcript ordinal.<br>[`CertificationTranscriptEntry::poll_index`](src/operations/certification_venue.rs#L451) — Returns the poll index at which the scenario was consumed.<br>[`CertificationTranscriptEntry::scenario`](src/operations/certification_venue.rs#L456) — Returns the consumed scenario kind.<br>[`CertificationTranscriptEntry::command`](src/operations/certification_venue.rs#L461) — Returns the operation that consumed the scenario.<br>[`CertificationTranscriptEntry::result`](src/operations/certification_venue.rs#L466) — Returns the scenario outcome classification.<br>[`CertificationTranscriptEntry::first_report_sequence`](src/operations/certification_venue.rs#L471) — Returns the first newly assigned report sequence, or zero if none.<br>[`CertificationTranscriptEntry::report_count`](src/operations/certification_venue.rs#L476) — Returns the number of reports generated or replayed by the scenario. |
| `struct` [`CertificationCoverage`](src/operations/certification_venue.rs#L483) | Immutable scenario coverage report. | [`CertificationCoverage::contains`](src/operations/certification_venue.rs#L490) — Returns true if the scenario has completed at least once.<br>[`CertificationCoverage::count`](src/operations/certification_venue.rs#L495) — Returns the completed count for a scenario kind.<br>[`CertificationCoverage::is_complete`](src/operations/certification_venue.rs#L500) — Returns true when every built-in scenario kind has completed.<br>[`CertificationCoverage::mask`](src/operations/certification_venue.rs#L505) — Returns the raw stable coverage bit mask. |
| `struct` [`CertificationVenueSnapshot`](src/operations/certification_venue.rs#L512) | Operational snapshot of a deterministic certification venue. | [`CertificationVenueSnapshot::connected`](src/operations/certification_venue.rs#L531) — Returns true when the simulated session is connected.<br>[`CertificationVenueSnapshot::degraded`](src/operations/certification_venue.rs#L535) — Returns true when the simulated session is degraded.<br>[`CertificationVenueSnapshot::health_seq`](src/operations/certification_venue.rs#L539) — Returns the monotonic health sequence.<br>[`CertificationVenueSnapshot::next_report_sequence`](src/operations/certification_venue.rs#L543) — Returns the next sequence assigned to a newly generated report.<br>[`CertificationVenueSnapshot::poll_index`](src/operations/certification_venue.rs#L547) — Returns the number of adapter polls performed.<br>[`CertificationVenueSnapshot::remaining_scenarios`](src/operations/certification_venue.rs#L551) — Returns the number of unconsumed scripted scenarios.<br>[`CertificationVenueSnapshot::tracked_orders`](src/operations/certification_venue.rs#L555) — Returns the number of retained order records.<br>[`CertificationVenueSnapshot::pending_reports`](src/operations/certification_venue.rs#L559) — Returns the number of delayed reports awaiting release.<br>[`CertificationVenueSnapshot::retained_reports`](src/operations/certification_venue.rs#L563) — Returns the number of reports retained for replay.<br>[`CertificationVenueSnapshot::retained_report_evictions`](src/operations/certification_venue.rs#L567) — Returns the number of reports evicted from bounded replay history.<br>[`CertificationVenueSnapshot::transcript_entries`](src/operations/certification_venue.rs#L571) — Returns the number of retained transcript entries.<br>[`CertificationVenueSnapshot::transcript_evictions`](src/operations/certification_venue.rs#L575) — Returns the number of transcript entries evicted by the ring bound.<br>[`CertificationVenueSnapshot::delivery_delay_polls`](src/operations/certification_venue.rs#L579) — Returns the active deterministic report delay.<br>[`CertificationVenueSnapshot::coverage`](src/operations/certification_venue.rs#L583) — Returns scenario coverage and completion counts. |
| `struct` [`CertificationVenue`](src/operations/certification_venue.rs#L640) | Script-driven mock exchange for deterministic OMS and adapter certification. | [`CertificationVenue::new`](src/operations/certification_venue.rs#L666) — Creates an empty venue and reserves every configured bounded collection.<br>[`CertificationVenue::enqueue`](src/operations/certification_venue.rs#L703) — Appends one scenario to the bounded script.<br>[`CertificationVenue::enqueue_all`](src/operations/certification_venue.rs#L722) — Appends scenarios in iterator order.<br>[`CertificationVenue::clear_script`](src/operations/certification_venue.rs#L741) — Removes all unconsumed scenarios without changing venue state.<br>[`CertificationVenue::config`](src/operations/certification_venue.rs#L746) — Returns the configured resource bounds.<br>[`CertificationVenue::snapshot`](src/operations/certification_venue.rs#L751) — Returns an operational and coverage snapshot.<br>[`CertificationVenue::retained_reports`](src/operations/certification_venue.rs#L771) — Iterates retained report metadata from oldest to newest.<br>[`CertificationVenue::transcript`](src/operations/certification_venue.rs#L776) — Iterates bounded transcript metadata from oldest to newest. |
### [`src/operations/execution_slo.rs`](src/operations/execution_slo.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`ExecutionLatencyKind`](src/operations/execution_slo.rs#L19) | Execution latency population tracked by [ExecutionSloCollector]. | [`ExecutionLatencyKind::SubmitToSend`](src/operations/execution_slo.rs#L21) — Local submit receipt to adapter send.<br>[`ExecutionLatencyKind::SendToAck`](src/operations/execution_slo.rs#L23) — Adapter send to venue acknowledgement or rejection.<br>[`ExecutionLatencyKind::SubmitToAck`](src/operations/execution_slo.rs#L25) — Local submit receipt to venue acknowledgement or rejection.<br>[`ExecutionLatencyKind::CancelToAck`](src/operations/execution_slo.rs#L27) — Cancel request to cancel acknowledgement or rejection.<br>[`ExecutionLatencyKind::ReplaceToAck`](src/operations/execution_slo.rs#L29) — Replace request to replace acknowledgement or rejection.<br>[`ExecutionLatencyKind::Fill`](src/operations/execution_slo.rs#L31) — Local submit receipt to a fill report.<br>[`ExecutionLatencyKind::Recovery`](src/operations/execution_slo.rs#L33) — One recovery cycle duration.<br>[`ExecutionLatencyKind::DropCopyLag`](src/operations/execution_slo.rs#L35) — Exchange/drop-copy timestamp to local drop-copy receipt.<br>[`ExecutionLatencyKind::ALL`](src/operations/execution_slo.rs#L40) — Every latency kind in stable discriminant order. |
| `enum` [`ExecutionQueueKind`](src/operations/execution_slo.rs#L60) | Queue population tracked by [ExecutionSloCollector]. | [`ExecutionQueueKind::Adapter`](src/operations/execution_slo.rs#L62) — Provider adapter's outbound/inbound work queue.<br>[`ExecutionQueueKind::Command`](src/operations/execution_slo.rs#L64) — Concurrent OMS command queue.<br>[`ExecutionQueueKind::Event`](src/operations/execution_slo.rs#L66) — Canonical execution-event/report queue.<br>[`ExecutionQueueKind::ALL`](src/operations/execution_slo.rs#L71) — Every queue kind in stable discriminant order. |
| `enum` [`ExecutionRouteHealth`](src/operations/execution_slo.rs#L82) | Route/session health classification used by execution SLO evaluation. | [`ExecutionRouteHealth::Unknown`](src/operations/execution_slo.rs#L85) — No authoritative health sample has been supplied.<br>[`ExecutionRouteHealth::Healthy`](src/operations/execution_slo.rs#L87) — Route and execution session are healthy.<br>[`ExecutionRouteHealth::Degraded`](src/operations/execution_slo.rs#L89) — Route remains connected but is degraded.<br>[`ExecutionRouteHealth::Disconnected`](src/operations/execution_slo.rs#L91) — Route or execution session is disconnected. |
| `enum` [`ExecutionSubmitOutcome`](src/operations/execution_slo.rs#L97) | Order acknowledgement outcome used for reject-rate accounting. | [`ExecutionSubmitOutcome::Ack`](src/operations/execution_slo.rs#L99) — Venue accepted the new order.<br>[`ExecutionSubmitOutcome::Reject`](src/operations/execution_slo.rs#L101) — Venue or adapter rejected the new order. |
| `enum` [`ExecutionCancelOutcome`](src/operations/execution_slo.rs#L107) | Cancel acknowledgement outcome used for cancel-reject accounting. | [`ExecutionCancelOutcome::Ack`](src/operations/execution_slo.rs#L109) — Venue accepted the cancellation.<br>[`ExecutionCancelOutcome::Reject`](src/operations/execution_slo.rs#L111) — Venue or adapter rejected the cancellation. |
| `enum` [`ExecutionReplaceOutcome`](src/operations/execution_slo.rs#L117) | Replace acknowledgement outcome. | [`ExecutionReplaceOutcome::Ack`](src/operations/execution_slo.rs#L119) — Venue accepted the replacement.<br>[`ExecutionReplaceOutcome::Reject`](src/operations/execution_slo.rs#L121) — Venue or adapter rejected the replacement. |
| `struct` [`ExecutionSubmitObservation`](src/operations/execution_slo.rs#L130) | Complete timestamps for one new-order acknowledgement and optional fill. | [`ExecutionSubmitObservation::submit_ns`](src/operations/execution_slo.rs#L132) — Local OMS receipt/create timestamp in nanoseconds.<br>[`ExecutionSubmitObservation::send_ns`](src/operations/execution_slo.rs#L134) — Adapter send/ownership timestamp in nanoseconds.<br>[`ExecutionSubmitObservation::ack_ns`](src/operations/execution_slo.rs#L136) — Venue acknowledgement or rejection receipt timestamp in nanoseconds.<br>[`ExecutionSubmitObservation::fill_ns`](src/operations/execution_slo.rs#L138) — Fill receipt timestamp in nanoseconds when a fill accompanies the acknowledgement.<br>[`ExecutionSubmitObservation::outcome`](src/operations/execution_slo.rs#L140) — Venue acknowledgement outcome.<br>[`ExecutionSubmitObservation::new`](src/operations/execution_slo.rs#L145) — Creates an acknowledgement observation without an accompanying fill.<br>[`ExecutionSubmitObservation::with_fill_ns`](src/operations/execution_slo.rs#L161) — Attaches a fill received with the acknowledgement. |
| `struct` [`ExecutionCancelObservation`](src/operations/execution_slo.rs#L170) | Complete timestamps for one cancel acknowledgement. | [`ExecutionCancelObservation::request_ns`](src/operations/execution_slo.rs#L172) — Cancel request timestamp in nanoseconds.<br>[`ExecutionCancelObservation::ack_ns`](src/operations/execution_slo.rs#L174) — Cancel acknowledgement/rejection receipt timestamp in nanoseconds.<br>[`ExecutionCancelObservation::outcome`](src/operations/execution_slo.rs#L176) — Venue acknowledgement outcome.<br>[`ExecutionCancelObservation::new`](src/operations/execution_slo.rs#L181) — Creates a cancel acknowledgement observation. |
| `struct` [`ExecutionReplaceObservation`](src/operations/execution_slo.rs#L193) | Complete timestamps for one replace acknowledgement. | [`ExecutionReplaceObservation::request_ns`](src/operations/execution_slo.rs#L195) — Replace request timestamp in nanoseconds.<br>[`ExecutionReplaceObservation::ack_ns`](src/operations/execution_slo.rs#L197) — Replace acknowledgement/rejection receipt timestamp in nanoseconds.<br>[`ExecutionReplaceObservation::outcome`](src/operations/execution_slo.rs#L199) — Venue acknowledgement outcome.<br>[`ExecutionReplaceObservation::new`](src/operations/execution_slo.rs#L204) — Creates a replace acknowledgement observation. |
| `struct` [`ExecutionOperationalObservation`](src/operations/execution_slo.rs#L216) | Host-supplied operational state sampled at one timestamp. | [`ExecutionOperationalObservation::now_ns`](src/operations/execution_slo.rs#L218) — Observation timestamp in nanoseconds.<br>[`ExecutionOperationalObservation::adapter_queue_depth`](src/operations/execution_slo.rs#L220) — Adapter work queue depth.<br>[`ExecutionOperationalObservation::command_queue_depth`](src/operations/execution_slo.rs#L222) — OMS command queue depth.<br>[`ExecutionOperationalObservation::event_queue_depth`](src/operations/execution_slo.rs#L224) — Canonical execution-event queue depth.<br>[`ExecutionOperationalObservation::wal_head_sequence`](src/operations/execution_slo.rs#L226) — Latest appended WAL sequence.<br>[`ExecutionOperationalObservation::wal_durable_sequence`](src/operations/execution_slo.rs#L228) — Latest durably synchronized WAL sequence.<br>[`ExecutionOperationalObservation::wal_durable_ns`](src/operations/execution_slo.rs#L230) — Timestamp of the latest durable WAL progress when known.<br>[`ExecutionOperationalObservation::checkpoint_ns`](src/operations/execution_slo.rs#L232) — Timestamp of the latest validated checkpoint when known.<br>[`ExecutionOperationalObservation::recovery_duration_ns`](src/operations/execution_slo.rs#L234) — Most recent recovery-cycle duration when sampled.<br>[`ExecutionOperationalObservation::reconciliation_mismatch_count`](src/operations/execution_slo.rs#L236) — Current reconciliation mismatch count.<br>[`ExecutionOperationalObservation::route_health`](src/operations/execution_slo.rs#L238) — Current route/session health.<br>[`ExecutionOperationalObservation::drop_copy_lag_ns`](src/operations/execution_slo.rs#L240) — Current receive-minus-exchange drop-copy lag when known.<br>[`ExecutionOperationalObservation::new`](src/operations/execution_slo.rs#L245) — Creates an operational sample with zero depths and unknown optional state.<br>[`ExecutionOperationalObservation::with_queue_depths`](src/operations/execution_slo.rs#L263) — Sets adapter, command, and canonical event queue depths.<br>[`ExecutionOperationalObservation::with_wal_progress`](src/operations/execution_slo.rs#L271) — Sets WAL head/durable progress and optional durable-progress timestamp.<br>[`ExecutionOperationalObservation::with_checkpoint_ns`](src/operations/execution_slo.rs#L284) — Sets the latest validated checkpoint timestamp.<br>[`ExecutionOperationalObservation::with_recovery_duration_ns`](src/operations/execution_slo.rs#L290) — Sets the latest recovery-cycle duration.<br>[`ExecutionOperationalObservation::with_reconciliation_mismatches`](src/operations/execution_slo.rs#L296) — Sets the current reconciliation mismatch count.<br>[`ExecutionOperationalObservation::with_route_health`](src/operations/execution_slo.rs#L302) — Sets current route/session health.<br>[`ExecutionOperationalObservation::with_drop_copy_lag_ns`](src/operations/execution_slo.rs#L308) — Sets the current receive-minus-exchange drop-copy lag. |
| `enum` [`ExecutionMetricsError`](src/operations/execution_slo.rs#L317) | Error returned while validating an execution metric observation. | [`ExecutionMetricsError::MissingTimestamp`](src/operations/execution_slo.rs#L319) — A required timestamp is zero.<br>[`ExecutionMetricsError::NonMonotonicTimestamp`](src/operations/execution_slo.rs#L321) — A later timestamp precedes an earlier timestamp.<br>[`ExecutionMetricsError::WalSequenceAhead`](src/operations/execution_slo.rs#L323) — Durable WAL progress exceeds the appended WAL head.<br>[`ExecutionMetricsError::InvalidObservation`](src/operations/execution_slo.rs#L325) — Observation fields describe an impossible semantic outcome. |
| `struct` [`ExecutionLatencySnapshot`](src/operations/execution_slo.rs#L348) | Quantile and aggregate snapshot from a fixed logarithmic histogram. | [`ExecutionLatencySnapshot::count`](src/operations/execution_slo.rs#L350) — Recorded sample count.<br>[`ExecutionLatencySnapshot::min_ns`](src/operations/execution_slo.rs#L352) — Minimum observed value in nanoseconds.<br>[`ExecutionLatencySnapshot::p50_ns`](src/operations/execution_slo.rs#L354) — Approximate 50th percentile upper bound in nanoseconds.<br>[`ExecutionLatencySnapshot::p95_ns`](src/operations/execution_slo.rs#L356) — Approximate 95th percentile upper bound in nanoseconds.<br>[`ExecutionLatencySnapshot::p99_ns`](src/operations/execution_slo.rs#L358) — Approximate 99th percentile upper bound in nanoseconds.<br>[`ExecutionLatencySnapshot::max_ns`](src/operations/execution_slo.rs#L360) — Maximum observed value in nanoseconds.<br>[`ExecutionLatencySnapshot::mean_ns`](src/operations/execution_slo.rs#L362) — Arithmetic mean in nanoseconds. |
| `struct` [`ExecutionLatencyHistogram`](src/operations/execution_slo.rs#L370) | Fixed-memory logarithmic latency histogram. | [`ExecutionLatencyHistogram::new`](src/operations/execution_slo.rs#L380) — Creates an empty fixed-memory histogram.<br>[`ExecutionLatencyHistogram::record`](src/operations/execution_slo.rs#L391) — Records one non-negative nanosecond value without allocation.<br>[`ExecutionLatencyHistogram::len`](src/operations/execution_slo.rs#L405) — Returns the number of recorded samples.<br>[`ExecutionLatencyHistogram::is_empty`](src/operations/execution_slo.rs#L410) — Returns true when no sample has been recorded.<br>[`ExecutionLatencyHistogram::clear`](src/operations/execution_slo.rs#L415) — Clears all samples while retaining fixed storage.<br>[`ExecutionLatencyHistogram::snapshot`](src/operations/execution_slo.rs#L424) — Returns aggregate and p50/p95/p99 upper-bound estimates. |
| `struct` [`ExecutionGaugeSnapshot`](src/operations/execution_slo.rs#L463) | Current and maximum value for one sampled gauge. | [`ExecutionGaugeSnapshot::current`](src/operations/execution_slo.rs#L465) — Latest observed value.<br>[`ExecutionGaugeSnapshot::max`](src/operations/execution_slo.rs#L467) — Maximum observed value since reset.<br>[`ExecutionGaugeSnapshot::observations`](src/operations/execution_slo.rs#L469) — Number of observations. |
| `struct` [`ExecutionRateSnapshot`](src/operations/execution_slo.rs#L483) | Numerator/denominator rate represented in parts per million. | [`ExecutionRateSnapshot::numerator`](src/operations/execution_slo.rs#L485) — Events matching the rate numerator.<br>[`ExecutionRateSnapshot::denominator`](src/operations/execution_slo.rs#L487) — Total eligible events.<br>[`ExecutionRateSnapshot::parts_per_million`](src/operations/execution_slo.rs#L489) — Saturating rate in parts per million. |
| `struct` [`ExecutionRouteHealthSnapshot`](src/operations/execution_slo.rs#L511) | Route-health counters and latest state. | [`ExecutionRouteHealthSnapshot::current`](src/operations/execution_slo.rs#L513) — Latest route health.<br>[`ExecutionRouteHealthSnapshot::observations`](src/operations/execution_slo.rs#L515) — Number of supplied samples.<br>[`ExecutionRouteHealthSnapshot::transitions`](src/operations/execution_slo.rs#L517) — Number of state changes after the first sample.<br>[`ExecutionRouteHealthSnapshot::degraded_observations`](src/operations/execution_slo.rs#L519) — Number of degraded samples.<br>[`ExecutionRouteHealthSnapshot::disconnected_observations`](src/operations/execution_slo.rs#L521) — Number of disconnected samples. |
| `struct` [`ExecutionSloSnapshot`](src/operations/execution_slo.rs#L526) | Immutable execution SLI snapshot suitable for host exporters. | [`ExecutionSloSnapshot::latency`](src/operations/execution_slo.rs#L542) — Returns one latency population.<br>[`ExecutionSloSnapshot::queue_depth`](src/operations/execution_slo.rs#L547) — Returns one queue-depth gauge.<br>[`ExecutionSloSnapshot::reject_rate`](src/operations/execution_slo.rs#L552) — Returns the submit reject rate.<br>[`ExecutionSloSnapshot::cancel_reject_rate`](src/operations/execution_slo.rs#L557) — Returns the cancel reject rate.<br>[`ExecutionSloSnapshot::replace_reject_rate`](src/operations/execution_slo.rs#L562) — Returns the replace reject rate.<br>[`ExecutionSloSnapshot::wal_lag_records`](src/operations/execution_slo.rs#L567) — Returns WAL sequence lag (head - durable).<br>[`ExecutionSloSnapshot::wal_lag_ns`](src/operations/execution_slo.rs#L572) — Returns age of the latest durable WAL progress.<br>[`ExecutionSloSnapshot::checkpoint_age_ns`](src/operations/execution_slo.rs#L577) — Returns latest validated checkpoint age.<br>[`ExecutionSloSnapshot::reconciliation_mismatches`](src/operations/execution_slo.rs#L582) — Returns reconciliation mismatch count.<br>[`ExecutionSloSnapshot::route_health`](src/operations/execution_slo.rs#L587) — Returns route-health state and counters.<br>[`ExecutionSloSnapshot::operational_observations`](src/operations/execution_slo.rs#L592) — Returns the number of valid operational observations.<br>[`ExecutionSloSnapshot::evaluate`](src/operations/execution_slo.rs#L1205) — Evaluates this snapshot against host-selected objectives. |
| `struct` [`ExecutionSloCollector`](src/operations/execution_slo.rs#L605) | Single-owner fixed-memory execution SLI collector. | [`ExecutionSloCollector::new`](src/operations/execution_slo.rs#L624) — Creates an empty fixed-memory collector.<br>[`ExecutionSloCollector::observe_submit`](src/operations/execution_slo.rs#L675) — Records a validated submit acknowledgement and optional fill.<br>[`ExecutionSloCollector::observe_cancel`](src/operations/execution_slo.rs#L747) — Records a validated cancel acknowledgement.<br>[`ExecutionSloCollector::observe_replace`](src/operations/execution_slo.rs#L766) — Records a validated replace acknowledgement.<br>[`ExecutionSloCollector::observe_fill`](src/operations/execution_slo.rs#L787) — Records one fill latency from submit receipt to fill receipt.<br>[`ExecutionSloCollector::record_latency`](src/operations/execution_slo.rs#L800) — Records one caller-derived latency value.<br>[`ExecutionSloCollector::observe_operational`](src/operations/execution_slo.rs#L813) — Records one atomic operational sample.<br>[`ExecutionSloCollector::snapshot`](src/operations/execution_slo.rs#L854) — Returns an immutable typed SLI snapshot.<br>[`ExecutionSloCollector::clear`](src/operations/execution_slo.rs#L881) — Clears every metric without reallocating. |
| `struct` [`ExecutionSloTargets`](src/operations/execution_slo.rs#L913) | Optional thresholds used to evaluate an [ExecutionSloSnapshot]. | [`ExecutionSloTargets::new`](src/operations/execution_slo.rs#L960) — Creates conservative sample handling with every objective disabled.<br>[`ExecutionSloTargets::with_latency_p99_ns`](src/operations/execution_slo.rs#L987) — Enables or replaces one p99 latency objective.<br>[`ExecutionSloTargets::latency_p99_ns`](src/operations/execution_slo.rs#L1002) — Returns the configured p99 latency objective for kind.<br>[`ExecutionSloTargets::with_reject_rate_ppm`](src/operations/execution_slo.rs#L1016) — Enables or replaces the submit reject-rate objective in parts per million.<br>[`ExecutionSloTargets::with_cancel_reject_rate_ppm`](src/operations/execution_slo.rs#L1026) — Enables or replaces the cancel reject-rate objective in parts per million.<br>[`ExecutionSloTargets::with_replace_reject_rate_ppm`](src/operations/execution_slo.rs#L1036) — Enables or replaces the replace reject-rate objective in parts per million.<br>[`ExecutionSloTargets::with_queue_depth`](src/operations/execution_slo.rs#L1046) — Enables or replaces one current queue-depth objective.<br>[`ExecutionSloTargets::with_wal_lag_records`](src/operations/execution_slo.rs#L1056) — Enables or replaces the WAL sequence-lag objective.<br>[`ExecutionSloTargets::with_wal_lag_ns`](src/operations/execution_slo.rs#L1062) — Enables or replaces the durable-WAL age objective.<br>[`ExecutionSloTargets::with_checkpoint_age_ns`](src/operations/execution_slo.rs#L1068) — Enables or replaces the checkpoint-age objective.<br>[`ExecutionSloTargets::with_reconciliation_mismatch_count`](src/operations/execution_slo.rs#L1074) — Enables or replaces the reconciliation mismatch-count objective.<br>[`ExecutionSloTargets::with_healthy_route_required`](src/operations/execution_slo.rs#L1080) — Requires the latest observed route state to be healthy when required.<br>[`ExecutionSloTargets::with_minimum_samples`](src/operations/execution_slo.rs#L1088) — Sets the minimum population required by each latency and rate objective.<br>[`ExecutionSloTargets::with_fail_on_insufficient_samples`](src/operations/execution_slo.rs#L1094) — Selects whether missing or undersized populations violate enabled objectives. |
| `enum` [`ExecutionSloViolationKind`](src/operations/execution_slo.rs#L1110) | Machine-readable execution SLO violation classification. | [`ExecutionSloViolationKind::InsufficientSamples`](src/operations/execution_slo.rs#L1112) — An enabled objective lacks its minimum sample population.<br>[`ExecutionSloViolationKind::SubmitToSendLatency`](src/operations/execution_slo.rs#L1114) — Submit-to-send p99 exceeded its target.<br>[`ExecutionSloViolationKind::SendToAckLatency`](src/operations/execution_slo.rs#L1116) — Send-to-ack p99 exceeded its target.<br>[`ExecutionSloViolationKind::SubmitToAckLatency`](src/operations/execution_slo.rs#L1118) — Submit-to-ack p99 exceeded its target.<br>[`ExecutionSloViolationKind::CancelToAckLatency`](src/operations/execution_slo.rs#L1120) — Cancel-to-ack p99 exceeded its target.<br>[`ExecutionSloViolationKind::ReplaceToAckLatency`](src/operations/execution_slo.rs#L1122) — Replace-to-ack p99 exceeded its target.<br>[`ExecutionSloViolationKind::FillLatency`](src/operations/execution_slo.rs#L1124) — Fill p99 exceeded its target.<br>[`ExecutionSloViolationKind::RejectRate`](src/operations/execution_slo.rs#L1126) — Submit reject rate exceeded its target.<br>[`ExecutionSloViolationKind::CancelRejectRate`](src/operations/execution_slo.rs#L1128) — Cancel reject rate exceeded its target.<br>[`ExecutionSloViolationKind::AdapterQueueDepth`](src/operations/execution_slo.rs#L1130) — Adapter queue depth exceeded its target.<br>[`ExecutionSloViolationKind::CommandQueueDepth`](src/operations/execution_slo.rs#L1132) — Command queue depth exceeded its target.<br>[`ExecutionSloViolationKind::EventQueueDepth`](src/operations/execution_slo.rs#L1134) — Event queue depth exceeded its target.<br>[`ExecutionSloViolationKind::WalLagRecords`](src/operations/execution_slo.rs#L1136) — WAL sequence lag exceeded its target.<br>[`ExecutionSloViolationKind::WalLagTime`](src/operations/execution_slo.rs#L1138) — Durable WAL age exceeded its target.<br>[`ExecutionSloViolationKind::CheckpointAge`](src/operations/execution_slo.rs#L1140) — Checkpoint age exceeded its target.<br>[`ExecutionSloViolationKind::RecoveryDuration`](src/operations/execution_slo.rs#L1142) — Recovery p99 exceeded its target.<br>[`ExecutionSloViolationKind::ReconciliationMismatch`](src/operations/execution_slo.rs#L1144) — Reconciliation mismatch count exceeded its target.<br>[`ExecutionSloViolationKind::RouteHealth`](src/operations/execution_slo.rs#L1146) — Route health is not healthy.<br>[`ExecutionSloViolationKind::DropCopyLag`](src/operations/execution_slo.rs#L1148) — Drop-copy p99 lag exceeded its target.<br>[`ExecutionSloViolationKind::ReplaceRejectRate`](src/operations/execution_slo.rs#L1150) — Replace reject rate exceeded its target. |
| `struct` [`ExecutionSloViolationFlags`](src/operations/execution_slo.rs#L1161) | Allocation-free bitset of execution SLO violations. | [`ExecutionSloViolationFlags::contains`](src/operations/execution_slo.rs#L1165) — Returns true when a violation kind is present.<br>[`ExecutionSloViolationFlags::is_empty`](src/operations/execution_slo.rs#L1170) — Returns true when no objective was violated.<br>[`ExecutionSloViolationFlags::bits`](src/operations/execution_slo.rs#L1175) — Returns the stable raw bit mask. |
| `struct` [`ExecutionSloReport`](src/operations/execution_slo.rs#L1187) | Result of evaluating one SLI snapshot against configured objectives. | [`ExecutionSloReport::objectives_evaluated`](src/operations/execution_slo.rs#L1189) — Number of enabled objectives evaluated.<br>[`ExecutionSloReport::objectives_violated`](src/operations/execution_slo.rs#L1191) — Number of enabled objectives that failed.<br>[`ExecutionSloReport::violations`](src/operations/execution_slo.rs#L1193) — Machine-readable violation flags.<br>[`ExecutionSloReport::is_compliant`](src/operations/execution_slo.rs#L1198) — Returns true when every enabled objective passed. |
### [`src/operations/operator_control.rs`](src/operations/operator_control.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`EXECUTION_OPERATOR_ACTOR_CAPACITY`](src/operations/operator_control.rs#L26) | Maximum bytes retained for an operator identity. | No public members. |
| `type` [`ExecutionOperatorActorId`](src/operations/operator_control.rs#L32) | Authenticated human or system identity supplied by the host. | No public members. |
| `struct` [`ExecutionOperatorCommandId`](src/operations/operator_control.rs#L37) | Stable nonzero identity for one operator command. | [`ExecutionOperatorCommandId::new`](src/operations/operator_control.rs#L45) — Creates a stable command identity.<br>[`ExecutionOperatorCommandId::get`](src/operations/operator_control.rs#L54) — Returns the numeric command identity. |
| `enum` [`ExecutionOperatorPermission`](src/operations/operator_control.rs#L63) | Permission checked by the controller before one operator action. | [`ExecutionOperatorPermission::PauseSubmissions`](src/operations/operator_control.rs#L65) — Pause all new submissions.<br>[`ExecutionOperatorPermission::ResumeSubmissions`](src/operations/operator_control.rs#L67) — Resume globally paused submissions.<br>[`ExecutionOperatorPermission::ManageRouteDrain`](src/operations/operator_control.rs#L69) — Drain or restore one route.<br>[`ExecutionOperatorPermission::CancelAll`](src/operations/operator_control.rs#L71) — Cancel every open order.<br>[`ExecutionOperatorPermission::CancelScope`](src/operations/operator_control.rs#L73) — Cancel orders in a narrower scope.<br>[`ExecutionOperatorPermission::RecoverOpenOrders`](src/operations/operator_control.rs#L75) — Request provider open-order recovery.<br>[`ExecutionOperatorPermission::Reconcile`](src/operations/operator_control.rs#L77) — Run reconciliation.<br>[`ExecutionOperatorPermission::ExportAuditBundle`](src/operations/operator_control.rs#L79) — Export an incident audit bundle.<br>[`ExecutionOperatorPermission::InspectStuckOrders`](src/operations/operator_control.rs#L81) — Inspect locally stuck orders.<br>[`ExecutionOperatorPermission::RotateWalSegment`](src/operations/operator_control.rs#L83) — Rotate the execution WAL.<br>[`ExecutionOperatorPermission::ForceCheckpoint`](src/operations/operator_control.rs#L85) — Force an execution checkpoint.<br>[`ExecutionOperatorPermission::ManageRouteHealth`](src/operations/operator_control.rs#L87) — Mark or restore route health.<br>[`ExecutionOperatorPermission::ClearKillSwitch`](src/operations/operator_control.rs#L89) — Clear a kill switch with explicit evidence. |
| `struct` [`ExecutionOperatorPermissions`](src/operations/operator_control.rs#L100) | Fixed permission set authenticated and supplied by the host application. | [`ExecutionOperatorPermissions::none`](src/operations/operator_control.rs#L104) — Creates an empty permission set.<br>[`ExecutionOperatorPermissions::all`](src/operations/operator_control.rs#L109) — Creates a permission set containing every built-in command permission.<br>[`ExecutionOperatorPermissions::with`](src/operations/operator_control.rs#L114) — Adds one permission.<br>[`ExecutionOperatorPermissions::contains`](src/operations/operator_control.rs#L120) — Returns true when one permission is present.<br>[`ExecutionOperatorPermissions::bits`](src/operations/operator_control.rs#L125) — Returns the stable raw bit mask. |
| `struct` [`ExecutionOperatorAuthorization`](src/operations/operator_control.rs#L132) | Host-authenticated operator and its current authorization set. | [`ExecutionOperatorAuthorization::new`](src/operations/operator_control.rs#L139) — Creates host-supplied authorization evidence.<br>[`ExecutionOperatorAuthorization::from_actor`](src/operations/operator_control.rs#L154) — Creates authorization from an ASCII actor id.<br>[`ExecutionOperatorAuthorization::actor_id`](src/operations/operator_control.rs#L165) — Returns the authenticated actor.<br>[`ExecutionOperatorAuthorization::permissions`](src/operations/operator_control.rs#L170) — Returns the host-authorized permission set. |
| `enum` [`ExecutionOperatorOrderScope`](src/operations/operator_control.rs#L178) | Order selection used by scoped cancellation and stuck-order inspection. | [`ExecutionOperatorOrderScope::Global`](src/operations/operator_control.rs#L180) — Every locally open order.<br>[`ExecutionOperatorOrderScope::Route`](src/operations/operator_control.rs#L182) — Orders on one complete route/account/symbol key.<br>[`ExecutionOperatorOrderScope::Account`](src/operations/operator_control.rs#L184) — Orders for one account.<br>[`ExecutionOperatorOrderScope::Strategy`](src/operations/operator_control.rs#L186) — Orders attributed to one strategy.<br>[`ExecutionOperatorOrderScope::Symbol`](src/operations/operator_control.rs#L188) — Orders for one venue-native symbol.<br>[`ExecutionOperatorOrderScope::Order`](src/operations/operator_control.rs#L190) — One client order lifecycle. |
| `enum` [`ExecutionOperatorAction`](src/operations/operator_control.rs#L196) | One typed operator action. | [`ExecutionOperatorAction::PauseSubmissions`](src/operations/operator_control.rs#L198) — Pause all new submissions while preserving cancel/report flow.<br>[`ExecutionOperatorAction::ResumeSubmissions`](src/operations/operator_control.rs#L200) — Resume the global operator pause; route controls remain intact.<br>[`ExecutionOperatorAction::DrainRoute`](src/operations/operator_control.rs#L202) — Stop new submissions on one route while existing orders remain managed.<br>[`ExecutionOperatorAction::RestoreRoute`](src/operations/operator_control.rs#L204) — Remove the draining state from one route.<br>[`ExecutionOperatorAction::CancelAll`](src/operations/operator_control.rs#L206) — Cancel every locally open order.<br>[`ExecutionOperatorAction::CancelScope`](src/operations/operator_control.rs#L208) — Cancel locally open orders matching one scope.<br>[`ExecutionOperatorAction::RecoverOpenOrders`](src/operations/operator_control.rs#L210) — Ask the adapter to restate open orders.<br>[`ExecutionOperatorAction::Reconcile`](src/operations/operator_control.rs#L212) — Run the host's authoritative multi-source reconciliation workflow.<br>[`ExecutionOperatorAction::ExportAuditBundle`](src/operations/operator_control.rs#L214) — Export the host's configured incident audit bundle.<br>[`ExecutionOperatorAction::InspectStuckOrders`](src/operations/operator_control.rs#L216) — Select orders with no update inside the supplied duration.<br>[`ExecutionOperatorAction::RotateWalSegment`](src/operations/operator_control.rs#L223) — Rotate the configured execution WAL segment.<br>[`ExecutionOperatorAction::ForceCheckpoint`](src/operations/operator_control.rs#L225) — Force creation and durable installation of an OMS checkpoint.<br>[`ExecutionOperatorAction::MarkRouteDegraded`](src/operations/operator_control.rs#L227) — Mark or clear operator degradation for one route.<br>[`ExecutionOperatorAction::ClearKillSwitch`](src/operations/operator_control.rs#L234) — Clear one scoped kill switch through deployment-owned registry logic.<br>[`ExecutionOperatorAction::required_permission`](src/operations/operator_control.rs#L244) — Returns the permission required for this action.<br>[`ExecutionOperatorAction::code`](src/operations/operator_control.rs#L265) — Returns a stable action discriminant for audit exporters. |
| `struct` [`ExecutionOperatorCommand`](src/operations/operator_control.rs#L287) | Validated operator command envelope. | [`ExecutionOperatorCommand::new`](src/operations/operator_control.rs#L301) — Creates a command with caller-owned id, timestamp, and reason.<br>[`ExecutionOperatorCommand::from_reason`](src/operations/operator_control.rs#L326) — Creates a command from an ASCII reason.<br>[`ExecutionOperatorCommand::id`](src/operations/operator_control.rs#L336) — Returns the command id.<br>[`ExecutionOperatorCommand::action`](src/operations/operator_control.rs#L341) — Returns the selected action.<br>[`ExecutionOperatorCommand::issued_ns`](src/operations/operator_control.rs#L346) — Returns the caller-supplied issue timestamp.<br>[`ExecutionOperatorCommand::reason`](src/operations/operator_control.rs#L351) — Returns the required operator reason. |
| `enum` [`ExecutionOperatorStatus`](src/operations/operator_control.rs#L360) | Stable command completion classification. | [`ExecutionOperatorStatus::Requested`](src/operations/operator_control.rs#L362) — Intent was durably accepted before action dispatch.<br>[`ExecutionOperatorStatus::Denied`](src/operations/operator_control.rs#L364) — Host authorization denied the action; no mutation occurred.<br>[`ExecutionOperatorStatus::Succeeded`](src/operations/operator_control.rs#L366) — Action completed without a reported failure.<br>[`ExecutionOperatorStatus::Failed`](src/operations/operator_control.rs#L368) — Action ran but reported one or more failures. |
| `enum` [`ExecutionOperatorFailureCode`](src/operations/operator_control.rs#L375) | Stable failure code suitable for audit records and bindings. | [`ExecutionOperatorFailureCode::None`](src/operations/operator_control.rs#L378) — No failure.<br>[`ExecutionOperatorFailureCode::PermissionDenied`](src/operations/operator_control.rs#L380) — Host authorization denied the command.<br>[`ExecutionOperatorFailureCode::RouteNotFound`](src/operations/operator_control.rs#L382) — Target route was not configured.<br>[`ExecutionOperatorFailureCode::Execution`](src/operations/operator_control.rs#L384) — Adapter, engine, or bounded event output failed.<br>[`ExecutionOperatorFailureCode::Reconciliation`](src/operations/operator_control.rs#L386) — Reconciliation did not establish safe convergence.<br>[`ExecutionOperatorFailureCode::AuditExport`](src/operations/operator_control.rs#L388) — Audit bundle export failed.<br>[`ExecutionOperatorFailureCode::WalRotation`](src/operations/operator_control.rs#L390) — WAL rotation failed.<br>[`ExecutionOperatorFailureCode::Checkpoint`](src/operations/operator_control.rs#L392) — Checkpoint creation or installation failed.<br>[`ExecutionOperatorFailureCode::KillSwitch`](src/operations/operator_control.rs#L394) — Kill-switch clear was rejected.<br>[`ExecutionOperatorFailureCode::Unsupported`](src/operations/operator_control.rs#L396) — Deployment does not configure the selected service. |
| `struct` [`ExecutionOperatorOutcome`](src/operations/operator_control.rs#L402) | Fixed command outcome counters. | [`ExecutionOperatorOutcome::selected`](src/operations/operator_control.rs#L404) — Objects selected before dispatch.<br>[`ExecutionOperatorOutcome::attempted`](src/operations/operator_control.rs#L406) — Actions attempted.<br>[`ExecutionOperatorOutcome::succeeded`](src/operations/operator_control.rs#L408) — Actions that succeeded.<br>[`ExecutionOperatorOutcome::failed`](src/operations/operator_control.rs#L410) — Actions that failed.<br>[`ExecutionOperatorOutcome::events`](src/operations/operator_control.rs#L412) — Canonical execution events emitted into the caller buffer.<br>[`ExecutionOperatorOutcome::value`](src/operations/operator_control.rs#L414) — Deployment-specific numeric result, such as checkpoint or segment id.<br>[`ExecutionOperatorOutcome::failure`](src/operations/operator_control.rs#L416) — Stable failure classification.<br>[`ExecutionOperatorOutcome::success`](src/operations/operator_control.rs#L421) — Creates a successful single-action outcome.<br>[`ExecutionOperatorOutcome::failure`](src/operations/operator_control.rs#L434) — Creates a failed single-action outcome.<br>[`ExecutionOperatorOutcome::is_success`](src/operations/operator_control.rs#L447) — Returns true when no sub-action failed. |
| `struct` [`ExecutionOperatorReceipt`](src/operations/operator_control.rs#L455) | Immutable idempotent result retained by the controller. | [`ExecutionOperatorReceipt::command`](src/operations/operator_control.rs#L457) — Original command.<br>[`ExecutionOperatorReceipt::actor_id`](src/operations/operator_control.rs#L459) — Authenticated actor.<br>[`ExecutionOperatorReceipt::authorization_permissions`](src/operations/operator_control.rs#L461) — Permission set supplied by the host for the original decision.<br>[`ExecutionOperatorReceipt::status`](src/operations/operator_control.rs#L463) — Final command status.<br>[`ExecutionOperatorReceipt::completed_ns`](src/operations/operator_control.rs#L465) — Completion timestamp supplied to [ExecutionOperatorController::execute].<br>[`ExecutionOperatorReceipt::outcome`](src/operations/operator_control.rs#L467) — Typed action outcome. |
| `struct` [`ExecutionOperatorAuditRecord`](src/operations/operator_control.rs#L473) | One command audit phase written before or after dispatch. | [`ExecutionOperatorAuditRecord::sequence`](src/operations/operator_control.rs#L475) — Monotonic audit sequence assigned by the controller.<br>[`ExecutionOperatorAuditRecord::command`](src/operations/operator_control.rs#L477) — Command envelope.<br>[`ExecutionOperatorAuditRecord::actor_id`](src/operations/operator_control.rs#L479) — Authenticated actor.<br>[`ExecutionOperatorAuditRecord::authorization_permissions`](src/operations/operator_control.rs#L481) — Permission set supplied by the host for this decision.<br>[`ExecutionOperatorAuditRecord::status`](src/operations/operator_control.rs#L483) — Requested, denied, succeeded, or failed phase.<br>[`ExecutionOperatorAuditRecord::recorded_ns`](src/operations/operator_control.rs#L485) — Record timestamp supplied by the host.<br>[`ExecutionOperatorAuditRecord::outcome`](src/operations/operator_control.rs#L487) — Outcome counters; zero for the requested phase. |
| `trait` [`ExecutionOperatorAuditSink`](src/operations/operator_control.rs#L491) | Replaceable operator audit sink. | [`ExecutionOperatorAuditSink::reserve`](src/operations/operator_control.rs#L498) — Reserves capacity for a complete intent/outcome pair.<br>[`ExecutionOperatorAuditSink::append`](src/operations/operator_control.rs#L505) — Appends one ordered audit record. |
| `struct` [`InMemoryExecutionOperatorAudit`](src/operations/operator_control.rs#L513) | Bounded preallocated audit sink for embedded hosts and tests. | [`InMemoryExecutionOperatorAudit::with_capacity`](src/operations/operator_control.rs#L524) — Creates an empty bounded sink and reserves its complete storage.<br>[`InMemoryExecutionOperatorAudit::records`](src/operations/operator_control.rs#L535) — Returns retained records in audit sequence order.<br>[`InMemoryExecutionOperatorAudit::remaining_capacity`](src/operations/operator_control.rs#L540) — Returns remaining record capacity. |
| `struct` [`FileExecutionOperatorAudit`](src/operations/operator_control.rs#L570) | Append-only checksummed operator audit journal. | [`FileExecutionOperatorAudit::open`](src/operations/operator_control.rs#L585) — Opens or creates a single-writer operator audit journal.<br>[`FileExecutionOperatorAudit::path`](src/operations/operator_control.rs#L611) — Returns the backing file path.<br>[`FileExecutionOperatorAudit::record_count`](src/operations/operator_control.rs#L616) — Returns the number of validated records including current-process appends.<br>[`FileExecutionOperatorAudit::replay`](src/operations/operator_control.rs#L625) — Loads and validates every record from disk. |
| `trait` [`ExecutionOperatorServices`](src/operations/operator_control.rs#L666) | Host-owned services for control-plane operations outside the core engine. | [`ExecutionOperatorServices::reconcile`](src/operations/operator_control.rs#L673) — Runs authoritative reconciliation and returns its machine result.<br>[`ExecutionOperatorServices::export_audit_bundle`](src/operations/operator_control.rs#L680) — Creates an incident audit bundle at the configured destination.<br>[`ExecutionOperatorServices::rotate_wal_segment`](src/operations/operator_control.rs#L687) — Rotates the active execution WAL segment.<br>[`ExecutionOperatorServices::force_checkpoint`](src/operations/operator_control.rs#L694) — Creates and durably installs an execution checkpoint.<br>[`ExecutionOperatorServices::clear_kill_switch`](src/operations/operator_control.rs#L701) — Clears one kill-switch activation under host policy. |
| `struct` [`NoExternalExecutionOperatorServices`](src/operations/operator_control.rs#L716) | Explicit service set for deployments using only engine-native commands. | No public members. |
| `struct` [`ExecutionOperatorServiceError`](src/operations/operator_control.rs#L779) | Deployment-service failure returned to the operator controller. | [`ExecutionOperatorServiceError::code`](src/operations/operator_control.rs#L781) — Stable failure class.<br>[`ExecutionOperatorServiceError::new`](src/operations/operator_control.rs#L786) — Creates a typed service failure. |
| `enum` [`ExecutionOperatorError`](src/operations/operator_control.rs#L802) | Error returned before a command can produce a journaled receipt. | [`ExecutionOperatorError::InvalidCommandId`](src/operations/operator_control.rs#L804) — Command ids must be nonzero.<br>[`ExecutionOperatorError::MissingTimestamp`](src/operations/operator_control.rs#L806) — Required timestamp is zero.<br>[`ExecutionOperatorError::MissingReason`](src/operations/operator_control.rs#L808) — A reason is required for every operator command.<br>[`ExecutionOperatorError::InvalidCapacity`](src/operations/operator_control.rs#L810) — Controller or sink capacity must be nonzero.<br>[`ExecutionOperatorError::CommandIdRegression`](src/operations/operator_control.rs#L812) — A new command id regressed behind the accepted sequence.<br>[`ExecutionOperatorError::CommandIdCollision`](src/operations/operator_control.rs#L814) — A retained command id was reused with different semantics or actor.<br>[`ExecutionOperatorError::ReceiptCapacityExceeded`](src/operations/operator_control.rs#L816) — Idempotency receipt capacity is exhausted.<br>[`ExecutionOperatorError::AuditCapacityExceeded`](src/operations/operator_control.rs#L818) — Audit capacity cannot hold the complete intent/outcome pair.<br>[`ExecutionOperatorError::AuditIntentFailed`](src/operations/operator_control.rs#L820) — Intent could not be journaled; no action ran.<br>[`ExecutionOperatorError::AuditOutcomeFailed`](src/operations/operator_control.rs#L822) — Outcome journaling failed after dispatch; submissions were paused.<br>[`ExecutionOperatorError::AuditRepairRequired`](src/operations/operator_control.rs#L824) — A prior post-mutation outcome record must be repaired before new commands.<br>[`ExecutionOperatorError::AuditIo`](src/operations/operator_control.rs#L826) — File-backed audit I/O failed.<br>[`ExecutionOperatorError::AuditCorrupt`](src/operations/operator_control.rs#L828) — File-backed audit data is truncated, corrupt, or unsupported.<br>[`ExecutionOperatorError::AuditSequence`](src/operations/operator_control.rs#L830) — Audit record sequences are not contiguous.<br>[`ExecutionOperatorError::CompletionTimeRegression`](src/operations/operator_control.rs#L832) — Completion time precedes command issue time.<br>[`ExecutionOperatorError::Core`](src/operations/operator_control.rs#L834) — Fixed identifier text was invalid. |
| `struct` [`ExecutionStuckOrderBuffer`](src/operations/operator_control.rs#L874) | Caller-owned bounded result for stuck-order inspection. | [`ExecutionStuckOrderBuffer::with_capacity`](src/operations/operator_control.rs#L885) — Creates an empty preallocated output buffer.<br>[`ExecutionStuckOrderBuffer::as_slice`](src/operations/operator_control.rs#L896) — Returns selected orders in deterministic route/account/symbol/id order.<br>[`ExecutionStuckOrderBuffer::clear`](src/operations/operator_control.rs#L901) — Clears retained output without releasing storage. |
| `struct` [`ExecutionOperatorController`](src/operations/operator_control.rs#L908) | Bounded idempotent operator command coordinator. | [`ExecutionOperatorController::with_capacity`](src/operations/operator_control.rs#L922) — Creates a controller with preallocated, fail-closed receipt retention.<br>[`ExecutionOperatorController::restore`](src/operations/operator_control.rs#L944) — Restores idempotency state from validated intent/outcome audit pairs.<br>[`ExecutionOperatorController::receipts`](src/operations/operator_control.rs#L1001) — Returns retained command receipts in accepted-id order.<br>[`ExecutionOperatorController::restore_engine_controls`](src/operations/operator_control.rs#L1010) — Restores local pause, drain, and route-degradation controls into an engine.<br>[`ExecutionOperatorController::execute`](src/operations/operator_control.rs#L1068) — Executes one authenticated command with intent-before-effect journaling. |
### [`src/risk/kill_switch.rs`](src/risk/kill_switch.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`KILL_SWITCH_SESSION_ID_CAPACITY`](src/risk/kill_switch.rs#L19) | Maximum bytes stored in an adapter-session identifier. | No public members. |
| `const` [`KILL_SWITCH_ACTOR_ID_CAPACITY`](src/risk/kill_switch.rs#L21) | Maximum bytes stored in a kill-switch actor identifier. | No public members. |
| `type` [`KillSwitchSessionId`](src/risk/kill_switch.rs#L24) | Adapter or protocol-session identity used by session-scoped switches. | No public members. |
| `type` [`KillSwitchActorId`](src/risk/kill_switch.rs#L26) | Human or system identity recorded with kill-switch operations. | No public members. |
| `struct` [`KillSwitchId`](src/risk/kill_switch.rs#L31) | Stable identifier for one kill-switch activation lifecycle. | [`KillSwitchId::new`](src/risk/kill_switch.rs#L39) — Creates a nonzero kill-switch id.<br>[`KillSwitchId::get`](src/risk/kill_switch.rs#L48) — Returns the numeric identifier. |
| `enum` [`KillSwitchSourceKind`](src/risk/kill_switch.rs#L57) | Source category responsible for a kill-switch operation. | [`KillSwitchSourceKind::Operator`](src/risk/kill_switch.rs#L59) — Authenticated human operator.<br>[`KillSwitchSourceKind::RiskSystem`](src/risk/kill_switch.rs#L61) — Automated risk policy.<br>[`KillSwitchSourceKind::Supervisor`](src/risk/kill_switch.rs#L63) — OMS or adapter supervisor.<br>[`KillSwitchSourceKind::Venue`](src/risk/kill_switch.rs#L65) — Venue or broker control plane.<br>[`KillSwitchSourceKind::Recovery`](src/risk/kill_switch.rs#L67) — Recovery or reconciliation workflow. |
| `struct` [`KillSwitchSource`](src/risk/kill_switch.rs#L72) | Actor responsible for activating, updating, or clearing a switch. | [`KillSwitchSource::new`](src/risk/kill_switch.rs#L79) — Creates a source from a typed category and fixed-size actor id.<br>[`KillSwitchSource::from_id`](src/risk/kill_switch.rs#L88) — Creates a source from an ASCII actor id.<br>[`KillSwitchSource::kind`](src/risk/kill_switch.rs#L93) — Returns the source category.<br>[`KillSwitchSource::actor_id`](src/risk/kill_switch.rs#L98) — Returns the actor identifier. |
| `enum` [`KillSwitchScope`](src/risk/kill_switch.rs#L106) | Scope selected by a kill switch. | [`KillSwitchScope::Global`](src/risk/kill_switch.rs#L108) — Every route and order managed by the host.<br>[`KillSwitchScope::Venue`](src/risk/kill_switch.rs#L110) — One venue or exchange.<br>[`KillSwitchScope::Route`](src/risk/kill_switch.rs#L112) — One execution route.<br>[`KillSwitchScope::Account`](src/risk/kill_switch.rs#L114) — One trading account.<br>[`KillSwitchScope::Strategy`](src/risk/kill_switch.rs#L116) — One strategy.<br>[`KillSwitchScope::Symbol`](src/risk/kill_switch.rs#L118) — One venue-native symbol.<br>[`KillSwitchScope::OrderType`](src/risk/kill_switch.rs#L120) — One canonical order type.<br>[`KillSwitchScope::AdapterSession`](src/risk/kill_switch.rs#L122) — One adapter or protocol session. |
| `enum` [`KillSwitchMode`](src/risk/kill_switch.rs#L129) | Operational behavior selected by an active switch. | [`KillSwitchMode::RejectNew`](src/risk/kill_switch.rs#L131) — Reject matching new orders while preserving cancel flow.<br>[`KillSwitchMode::CancelAll`](src/risk/kill_switch.rs#L133) — Reject all new orders and cancel every supplied open order.<br>[`KillSwitchMode::CancelScope`](src/risk/kill_switch.rs#L135) — Reject matching new orders and cancel matching open orders.<br>[`KillSwitchMode::ReduceOnly`](src/risk/kill_switch.rs#L137) — Permit only orders that strictly reduce the supplied position.<br>[`KillSwitchMode::PauseStrategy`](src/risk/kill_switch.rs#L139) — Pause matching strategy submissions while preserving cancel flow.<br>[`KillSwitchMode::HardStopAdapter`](src/risk/kill_switch.rs#L141) — Stop matching adapter flow after cancellation is attempted. |
| `enum` [`KillSwitchReasonCode`](src/risk/kill_switch.rs#L156) | Structured reason for a kill-switch operation. | [`KillSwitchReasonCode::Manual`](src/risk/kill_switch.rs#L158) — Manual operator intervention.<br>[`KillSwitchReasonCode::RiskLimit`](src/risk/kill_switch.rs#L160) — A configured risk limit was breached.<br>[`KillSwitchReasonCode::MarketDataStale`](src/risk/kill_switch.rs#L162) — Market data is stale or unavailable.<br>[`KillSwitchReasonCode::AdapterDegraded`](src/risk/kill_switch.rs#L164) — Execution adapter or session is degraded.<br>[`KillSwitchReasonCode::PersistenceDegraded`](src/risk/kill_switch.rs#L166) — Required persistence is degraded.<br>[`KillSwitchReasonCode::ReconciliationMismatch`](src/risk/kill_switch.rs#L168) — Recovery or reconciliation found a mismatch.<br>[`KillSwitchReasonCode::RunawayFlow`](src/risk/kill_switch.rs#L170) — A strategy or system is emitting runaway flow.<br>[`KillSwitchReasonCode::Regulatory`](src/risk/kill_switch.rs#L172) — Regulatory, compliance, or venue direction.<br>[`KillSwitchReasonCode::RecoveryUncertain`](src/risk/kill_switch.rs#L174) — Recovery state is incomplete or uncertain.<br>[`KillSwitchReasonCode::Custom`](src/risk/kill_switch.rs#L176) — Host-defined reason code. |
| `enum` [`KillSwitchStateCertainty`](src/risk/kill_switch.rs#L182) | Registry certainty used to enforce fail-closed startup and recovery. | [`KillSwitchStateCertainty::Uncertain`](src/risk/kill_switch.rs#L185) — Active switch state has not been authoritatively restored.<br>[`KillSwitchStateCertainty::Confirmed`](src/risk/kill_switch.rs#L187) — Active switch state is known and can be evaluated. |
| `enum` [`KillSwitchEventKind`](src/risk/kill_switch.rs#L194) | Kind of auditable kill-switch event. | [`KillSwitchEventKind::Activated`](src/risk/kill_switch.rs#L196) — A switch became active.<br>[`KillSwitchEventKind::CancelProgress`](src/risk/kill_switch.rs#L198) — One order cancellation result was recorded.<br>[`KillSwitchEventKind::Cleared`](src/risk/kill_switch.rs#L200) — A switch was cleared. |
| `enum` [`KillSwitchCancelOutcome`](src/risk/kill_switch.rs#L207) | Aggregate cancellation state for one switch activation. | [`KillSwitchCancelOutcome::NotRequired`](src/risk/kill_switch.rs#L209) — Selected mode does not require cancellation.<br>[`KillSwitchCancelOutcome::Pending`](src/risk/kill_switch.rs#L211) — One or more affected orders still lack a recorded attempt.<br>[`KillSwitchCancelOutcome::AllSucceeded`](src/risk/kill_switch.rs#L213) — Every affected order cancellation succeeded.<br>[`KillSwitchCancelOutcome::PartiallyFailed`](src/risk/kill_switch.rs#L215) — All attempts completed and at least one succeeded and one failed.<br>[`KillSwitchCancelOutcome::AllFailed`](src/risk/kill_switch.rs#L217) — All completed attempts failed. |
| `enum` [`KillSwitchError`](src/risk/kill_switch.rs#L223) | Errors returned by bounded kill-switch state management. | [`KillSwitchError::InvalidSwitchId`](src/risk/kill_switch.rs#L225) — Switch ids must be nonzero.<br>[`KillSwitchError::SwitchCapacityExceeded`](src/risk/kill_switch.rs#L227) — Active-switch capacity is exhausted.<br>[`KillSwitchError::CancelResultCapacityExceeded`](src/risk/kill_switch.rs#L229) — Cancel-result retention capacity is exhausted.<br>[`KillSwitchError::DuplicateSwitchId`](src/risk/kill_switch.rs#L231) — The switch id is already active.<br>[`KillSwitchError::SwitchNotFound`](src/risk/kill_switch.rs#L233) — The switch id is not active.<br>[`KillSwitchError::DuplicateCancelResult`](src/risk/kill_switch.rs#L235) — A cancel result for this switch/order pair was already recorded.<br>[`KillSwitchError::UnexpectedCancelResult`](src/risk/kill_switch.rs#L237) — Cancel result does not identify a captured affected order.<br>[`KillSwitchError::CancellationNotRequired`](src/risk/kill_switch.rs#L239) — Selected mode does not track order cancellation.<br>[`KillSwitchError::OutstandingCancellations`](src/risk/kill_switch.rs#L241) — Clear was requested before required cancellation completed cleanly. |
| `struct` [`KillSwitchOrderContext`](src/risk/kill_switch.rs#L278) | Order metadata needed for scope matching and reduce-only evaluation. | [`KillSwitchOrderContext::client_order_id`](src/risk/kill_switch.rs#L280) — Current client order id.<br>[`KillSwitchOrderContext::venue_order_id`](src/risk/kill_switch.rs#L282) — Venue order id when known.<br>[`KillSwitchOrderContext::account_id`](src/risk/kill_switch.rs#L284) — Trading account.<br>[`KillSwitchOrderContext::route_id`](src/risk/kill_switch.rs#L286) — Execution route.<br>[`KillSwitchOrderContext::strategy_id`](src/risk/kill_switch.rs#L288) — Strategy attribution.<br>[`KillSwitchOrderContext::symbol`](src/risk/kill_switch.rs#L290) — Venue-native symbol.<br>[`KillSwitchOrderContext::side`](src/risk/kill_switch.rs#L292) — Canonical order side.<br>[`KillSwitchOrderContext::order_type`](src/risk/kill_switch.rs#L294) — Canonical order type.<br>[`KillSwitchOrderContext::quantity`](src/risk/kill_switch.rs#L296) — Requested or original quantity.<br>[`KillSwitchOrderContext::current_position`](src/risk/kill_switch.rs#L298) — Current signed position for reduce-only evaluation.<br>[`KillSwitchOrderContext::adapter_session_id`](src/risk/kill_switch.rs#L300) — Adapter/session identity when known.<br>[`KillSwitchOrderContext::open`](src/risk/kill_switch.rs#L302) — True when this context represents a currently open order.<br>[`KillSwitchOrderContext::from_request`](src/risk/kill_switch.rs#L307) — Creates a new-order evaluation context.<br>[`KillSwitchOrderContext::from_state`](src/risk/kill_switch.rs#L330) — Creates an open-order scope context from local OMS state plus metadata not retained by [OrderState]. |
| `struct` [`KillSwitchAffectedOrder`](src/risk/kill_switch.rs#L372) | One affected open order emitted into a caller-owned cancellation buffer. | [`KillSwitchAffectedOrder::client_order_id`](src/risk/kill_switch.rs#L374) — Client order id.<br>[`KillSwitchAffectedOrder::venue_order_id`](src/risk/kill_switch.rs#L376) — Venue order id when known.<br>[`KillSwitchAffectedOrder::account_id`](src/risk/kill_switch.rs#L378) — Trading account.<br>[`KillSwitchAffectedOrder::route_id`](src/risk/kill_switch.rs#L380) — Route id.<br>[`KillSwitchAffectedOrder::strategy_id`](src/risk/kill_switch.rs#L382) — Strategy id.<br>[`KillSwitchAffectedOrder::symbol`](src/risk/kill_switch.rs#L384) — Venue-native symbol.<br>[`KillSwitchAffectedOrder::adapter_session_id`](src/risk/kill_switch.rs#L386) — Adapter/session identity. |
| `struct` [`KillSwitchAffectedOrderBuffer`](src/risk/kill_switch.rs#L405) | Caller-owned bounded output for affected open orders. | [`KillSwitchAffectedOrderBuffer::with_capacity`](src/risk/kill_switch.rs#L412) — Creates an empty output buffer with a hard maximum length.<br>[`KillSwitchAffectedOrderBuffer::as_slice`](src/risk/kill_switch.rs#L420) — Returns captured affected orders.<br>[`KillSwitchAffectedOrderBuffer::clear`](src/risk/kill_switch.rs#L425) — Clears captured orders without releasing capacity.<br>[`KillSwitchAffectedOrderBuffer::len`](src/risk/kill_switch.rs#L430) — Returns captured order count.<br>[`KillSwitchAffectedOrderBuffer::is_empty`](src/risk/kill_switch.rs#L435) — Returns true when no order was captured.<br>[`KillSwitchAffectedOrderBuffer::max_len`](src/risk/kill_switch.rs#L440) — Returns configured maximum captured order count. |
| `struct` [`KillSwitchActivation`](src/risk/kill_switch.rs#L461) | Command that activates a scoped kill switch. | [`KillSwitchActivation::switch_id`](src/risk/kill_switch.rs#L463) — Switch lifecycle id.<br>[`KillSwitchActivation::scope`](src/risk/kill_switch.rs#L465) — Scope selected by the switch.<br>[`KillSwitchActivation::mode`](src/risk/kill_switch.rs#L467) — Operational mode.<br>[`KillSwitchActivation::source`](src/risk/kill_switch.rs#L469) — Actor or system responsible for activation.<br>[`KillSwitchActivation::reason`](src/risk/kill_switch.rs#L471) — Structured activation reason.<br>[`KillSwitchActivation::timestamp_ns`](src/risk/kill_switch.rs#L473) — Caller-supplied activation timestamp in nanoseconds.<br>[`KillSwitchActivation::wal_sequence`](src/risk/kill_switch.rs#L475) — WAL sequence assigned to the activation record.<br>[`KillSwitchActivation::new`](src/risk/kill_switch.rs#L480) — Creates an activation command with complete audit metadata. |
| `struct` [`KillSwitchCancelResult`](src/risk/kill_switch.rs#L503) | Command that records one attempted cancellation for an active switch. | [`KillSwitchCancelResult::switch_id`](src/risk/kill_switch.rs#L505) — Active switch id.<br>[`KillSwitchCancelResult::client_order_id`](src/risk/kill_switch.rs#L507) — Affected client order id.<br>[`KillSwitchCancelResult::succeeded`](src/risk/kill_switch.rs#L509) — True when the cancellation request succeeded or was acknowledged.<br>[`KillSwitchCancelResult::source`](src/risk/kill_switch.rs#L511) — Actor or system recording the result.<br>[`KillSwitchCancelResult::reason`](src/risk/kill_switch.rs#L513) — Structured result reason.<br>[`KillSwitchCancelResult::timestamp_ns`](src/risk/kill_switch.rs#L515) — Caller-supplied result timestamp in nanoseconds.<br>[`KillSwitchCancelResult::wal_sequence`](src/risk/kill_switch.rs#L517) — WAL sequence assigned to this result record. |
| `struct` [`KillSwitchClear`](src/risk/kill_switch.rs#L522) | Command that clears one active switch. | [`KillSwitchClear::switch_id`](src/risk/kill_switch.rs#L524) — Active switch id.<br>[`KillSwitchClear::source`](src/risk/kill_switch.rs#L526) — Actor or system responsible for clearing.<br>[`KillSwitchClear::reason`](src/risk/kill_switch.rs#L528) — Structured clear reason.<br>[`KillSwitchClear::timestamp_ns`](src/risk/kill_switch.rs#L530) — Caller-supplied clear timestamp in nanoseconds.<br>[`KillSwitchClear::wal_sequence`](src/risk/kill_switch.rs#L532) — WAL sequence assigned to the clear record.<br>[`KillSwitchClear::force`](src/risk/kill_switch.rs#L534) — Allows an explicit operator override of incomplete/failed cancels.<br>[`KillSwitchClear::new`](src/risk/kill_switch.rs#L539) — Creates a conservative clear command that requires clean cancellation.<br>[`KillSwitchClear::with_force`](src/risk/kill_switch.rs#L557) — Enables or disables explicit forced clearing. |
| `struct` [`KillSwitchEvent`](src/risk/kill_switch.rs#L566) | Immutable audit event emitted for kill-switch state transitions. | [`KillSwitchEvent::kind`](src/risk/kill_switch.rs#L568) — Event kind.<br>[`KillSwitchEvent::switch_id`](src/risk/kill_switch.rs#L570) — Switch lifecycle id.<br>[`KillSwitchEvent::scope`](src/risk/kill_switch.rs#L572) — Active scope.<br>[`KillSwitchEvent::mode`](src/risk/kill_switch.rs#L574) — Active mode.<br>[`KillSwitchEvent::source`](src/risk/kill_switch.rs#L576) — Actor or system responsible for this event.<br>[`KillSwitchEvent::reason`](src/risk/kill_switch.rs#L578) — Structured event reason.<br>[`KillSwitchEvent::timestamp_ns`](src/risk/kill_switch.rs#L580) — Caller-supplied event timestamp in nanoseconds.<br>[`KillSwitchEvent::wal_sequence`](src/risk/kill_switch.rs#L582) — WAL sequence assigned to this event.<br>[`KillSwitchEvent::affected_order_count`](src/risk/kill_switch.rs#L584) — Number of matching open orders at activation.<br>[`KillSwitchEvent::captured_order_count`](src/risk/kill_switch.rs#L586) — Number of affected ids captured in the caller-owned output buffer.<br>[`KillSwitchEvent::affected_orders_truncated`](src/risk/kill_switch.rs#L588) — True when affected ids exceeded output capacity.<br>[`KillSwitchEvent::cancel_attempted`](src/risk/kill_switch.rs#L590) — Number of unique cancellation attempts recorded.<br>[`KillSwitchEvent::cancel_succeeded`](src/risk/kill_switch.rs#L592) — Number of successful cancellation attempts.<br>[`KillSwitchEvent::cancel_failed`](src/risk/kill_switch.rs#L594) — Number of failed cancellation attempts.<br>[`KillSwitchEvent::cancel_outcome`](src/risk/kill_switch.rs#L596) — Aggregate cancellation outcome.<br>[`KillSwitchEvent::state_confirmed`](src/risk/kill_switch.rs#L598) — True when registry state was authoritatively confirmed.<br>[`KillSwitchEvent::forced`](src/risk/kill_switch.rs#L600) — True when clear bypassed incomplete or failed cancellations. |
| `struct` [`ActiveKillSwitch`](src/risk/kill_switch.rs#L606) | Read-only active switch entry retained by [KillSwitchRegistry]. | [`ActiveKillSwitch::activation`](src/risk/kill_switch.rs#L618) — Returns activation metadata.<br>[`ActiveKillSwitch::affected_order_count`](src/risk/kill_switch.rs#L623) — Returns matching open-order count captured at activation.<br>[`ActiveKillSwitch::cancel_outcome`](src/risk/kill_switch.rs#L628) — Returns aggregate cancellation outcome. |
| `enum` [`KillSwitchDecisionReason`](src/risk/kill_switch.rs#L643) | Reason selected by a kill-switch order decision. | [`KillSwitchDecisionReason::Allowed`](src/risk/kill_switch.rs#L645) — No active switch blocks the order.<br>[`KillSwitchDecisionReason::StateUncertain`](src/risk/kill_switch.rs#L647) — Registry state is uncertain, so evaluation fails closed.<br>[`KillSwitchDecisionReason::RejectNew`](src/risk/kill_switch.rs#L649) — Matching switch rejects new orders.<br>[`KillSwitchDecisionReason::ReduceOnlyViolation`](src/risk/kill_switch.rs#L651) — Order would not strictly reduce the supplied position.<br>[`KillSwitchDecisionReason::StrategyPaused`](src/risk/kill_switch.rs#L653) — Matching strategy flow is paused.<br>[`KillSwitchDecisionReason::AdapterHardStop`](src/risk/kill_switch.rs#L655) — Matching adapter/session must be stopped. |
| `struct` [`KillSwitchDecision`](src/risk/kill_switch.rs#L661) | Allocation-free decision for one prospective order. | [`KillSwitchDecision::allow_new_order`](src/risk/kill_switch.rs#L663) — True when the new order may continue to normal risk checks.<br>[`KillSwitchDecision::allow_cancels`](src/risk/kill_switch.rs#L665) — True when cancel flow should remain available.<br>[`KillSwitchDecision::reduce_only`](src/risk/kill_switch.rs#L667) — True when a matching reduce-only policy is active.<br>[`KillSwitchDecision::pause_strategy`](src/risk/kill_switch.rs#L669) — True when matching strategy commands should pause.<br>[`KillSwitchDecision::hard_stop_adapter`](src/risk/kill_switch.rs#L671) — True when matching adapter/session shutdown is required.<br>[`KillSwitchDecision::matched_switches`](src/risk/kill_switch.rs#L673) — Number of active switches matching this context.<br>[`KillSwitchDecision::reason`](src/risk/kill_switch.rs#L675) — Primary decision reason.<br>[`KillSwitchDecision::blocking_switch_id`](src/risk/kill_switch.rs#L677) — First blocking switch id when known. |
| `struct` [`KillSwitchRegistry`](src/risk/kill_switch.rs#L719) | Bounded registry for scoped kill-switch state and cancellation progress. | [`KillSwitchRegistry::new`](src/risk/kill_switch.rs#L730) — Creates an uncertain registry with bounded active and result capacity.<br>[`KillSwitchRegistry::confirmed_empty`](src/risk/kill_switch.rs#L742) — Creates an authoritatively empty registry for a new session.<br>[`KillSwitchRegistry::confirm_state`](src/risk/kill_switch.rs#L749) — Marks restored registry state as authoritative.<br>[`KillSwitchRegistry::mark_state_uncertain`](src/risk/kill_switch.rs#L754) — Marks registry state uncertain so all new orders fail closed.<br>[`KillSwitchRegistry::certainty`](src/risk/kill_switch.rs#L759) — Returns current state certainty.<br>[`KillSwitchRegistry::active_switches`](src/risk/kill_switch.rs#L764) — Returns active switch entries in activation order.<br>[`KillSwitchRegistry::active_count`](src/risk/kill_switch.rs#L769) — Returns active switch count.<br>[`KillSwitchRegistry::activate`](src/risk/kill_switch.rs#L779) — Activates a switch and captures matching open orders without growing the caller-owned output beyond its configured bound.<br>[`KillSwitchRegistry::record_cancel_result`](src/risk/kill_switch.rs#L846) — Records one unique affected-order cancellation result.<br>[`KillSwitchRegistry::clear`](src/risk/kill_switch.rs#L897) — Clears one switch after required cancellations complete successfully, or after an explicit forced override.<br>[`KillSwitchRegistry::evaluate_new_order`](src/risk/kill_switch.rs#L927) — Evaluates all active switches against one prospective order.<br>[`KillSwitchRegistry::evaluate_request`](src/risk/kill_switch.rs#L982) — Builds a prospective-order context and evaluates all active switches. |
### [`src/risk/production_risk.rs`](src/risk/production_risk.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`PRODUCTION_RISK_POLICY_ID_CAPACITY`](src/risk/production_risk.rs#L20) | Maximum bytes stored in a production risk policy identifier. | No public members. |
| `const` [`RISK_INSTRUMENT_GROUP_ID_CAPACITY`](src/risk/production_risk.rs#L22) | Maximum bytes stored in an instrument-group identifier. | No public members. |
| `const` [`MAX_PRODUCTION_RISK_RATE_PER_SEC`](src/risk/production_risk.rs#L24) | Largest rate-window capacity accepted by one policy. | No public members. |
| `type` [`ProductionRiskPolicyId`](src/risk/production_risk.rs#L30) | Stable identifier for one risk policy. | No public members. |
| `type` [`RiskInstrumentGroupId`](src/risk/production_risk.rs#L32) | Host-defined instrument or product group identifier. | No public members. |
| `enum` [`ProductionRiskScope`](src/risk/production_risk.rs#L37) | Scope matched by a production risk policy. | [`ProductionRiskScope::Global`](src/risk/production_risk.rs#L39) — Every command evaluated by the engine.<br>[`ProductionRiskScope::Account`](src/risk/production_risk.rs#L41) — One trading account.<br>[`ProductionRiskScope::Strategy`](src/risk/production_risk.rs#L43) — One strategy.<br>[`ProductionRiskScope::Route`](src/risk/production_risk.rs#L45) — One execution route.<br>[`ProductionRiskScope::Symbol`](src/risk/production_risk.rs#L47) — One venue-native symbol.<br>[`ProductionRiskScope::Venue`](src/risk/production_risk.rs#L49) — One venue or exchange.<br>[`ProductionRiskScope::InstrumentGroup`](src/risk/production_risk.rs#L51) — One host-defined instrument group. |
| `struct` [`RiskTradingWindow`](src/risk/production_risk.rs#L59) | UTC nanosecond-of-day trading window. | [`RiskTradingWindow::new`](src/risk/production_risk.rs#L71) — Creates a validated UTC trading window.<br>[`RiskTradingWindow::start_ns_of_day`](src/risk/production_risk.rs#L85) — Returns the UTC start nanosecond of day.<br>[`RiskTradingWindow::end_ns_of_day`](src/risk/production_risk.rs#L90) — Returns the UTC end nanosecond of day.<br>[`RiskTradingWindow::contains`](src/risk/production_risk.rs#L95) — Returns true when timestampns falls inside the configured window. |
| `struct` [`ProductionRiskLimits`](src/risk/production_risk.rs#L114) | Limits and safety conditions attached to one scoped policy. | [`ProductionRiskLimits::max_order_qty`](src/risk/production_risk.rs#L116) — Maximum quantity per submit or amend.<br>[`ProductionRiskLimits::max_order_notional`](src/risk/production_risk.rs#L118) — Maximum normalized notional per submit or amend.<br>[`ProductionRiskLimits::max_position_abs`](src/risk/production_risk.rs#L120) — Maximum projected absolute position.<br>[`ProductionRiskLimits::max_gross_exposure`](src/risk/production_risk.rs#L122) — Maximum projected gross exposure.<br>[`ProductionRiskLimits::max_net_exposure_abs`](src/risk/production_risk.rs#L124) — Maximum projected absolute net exposure.<br>[`ProductionRiskLimits::max_open_orders`](src/risk/production_risk.rs#L126) — Maximum projected open-order count.<br>[`ProductionRiskLimits::max_order_rate_per_sec`](src/risk/production_risk.rs#L128) — Maximum submit/amend messages in a trailing one-second window.<br>[`ProductionRiskLimits::max_cancel_rate_per_sec`](src/risk/production_risk.rs#L130) — Maximum cancel messages in a trailing one-second window.<br>[`ProductionRiskLimits::price_collar_ticks`](src/risk/production_risk.rs#L132) — Maximum absolute limit-price distance from reference price.<br>[`ProductionRiskLimits::max_typical_qty_multiple_bps`](src/risk/production_risk.rs#L134) — Maximum quantity as basis points of typical quantity.<br>[`ProductionRiskLimits::restricted`](src/risk/production_risk.rs#L136) — Reject every new/amend command matching this policy.<br>[`ProductionRiskLimits::block_self_trade`](src/risk/production_risk.rs#L138) — Reject when the host self-trade hook reports a collision.<br>[`ProductionRiskLimits::trading_window`](src/risk/production_risk.rs#L140) — Optional UTC trading window.<br>[`ProductionRiskLimits::reduce_only`](src/risk/production_risk.rs#L142) — Permit only strict exposure-reducing commands.<br>[`ProductionRiskLimits::max_loss`](src/risk/production_risk.rs#L144) — Maximum absolute daily loss in normalized money units.<br>[`ProductionRiskLimits::max_daily_drawdown`](src/risk/production_risk.rs#L146) — Maximum decline from peak daily PnL.<br>[`ProductionRiskLimits::block_stale_market_data`](src/risk/production_risk.rs#L148) — Block new/amend commands on stale market data.<br>[`ProductionRiskLimits::block_degraded_adapter`](src/risk/production_risk.rs#L150) — Block new/amend commands on degraded adapter health.<br>[`ProductionRiskLimits::block_degraded_persistence`](src/risk/production_risk.rs#L152) — Block new/amend commands on degraded required persistence.<br>[`ProductionRiskLimits::block_unavailable_risk_state`](src/risk/production_risk.rs#L154) — Block new/amend commands when risk/ledger state is unavailable.<br>[`ProductionRiskLimits::conservative`](src/risk/production_risk.rs#L160) — Creates limits with numeric checks disabled and operational safety conditions enabled.<br>[`ProductionRiskLimits::permissive`](src/risk/production_risk.rs#L186) — Creates fully permissive limits for explicit simulation/test use. |
| `struct` [`ProductionRiskPolicy`](src/risk/production_risk.rs#L207) | One ordered scoped production risk policy. | [`ProductionRiskPolicy::policy_id`](src/risk/production_risk.rs#L209) — Stable policy identifier included in every matching decision.<br>[`ProductionRiskPolicy::scope`](src/risk/production_risk.rs#L211) — Scope matched by this policy.<br>[`ProductionRiskPolicy::priority`](src/risk/production_risk.rs#L213) — Lower values evaluate first and determine the primary rejection.<br>[`ProductionRiskPolicy::limits`](src/risk/production_risk.rs#L215) — Configured limits and safety controls.<br>[`ProductionRiskPolicy::new`](src/risk/production_risk.rs#L220) — Creates a policy from fixed-size identifiers and limits.<br>[`ProductionRiskPolicy::from_id`](src/risk/production_risk.rs#L239) — Creates a policy from an ASCII policy id. |
| `enum` [`ProductionRiskCommandKind`](src/risk/production_risk.rs#L257) | Command classification used by production risk evaluation. | [`ProductionRiskCommandKind::Submit`](src/risk/production_risk.rs#L259) — New order submission.<br>[`ProductionRiskCommandKind::Amend`](src/risk/production_risk.rs#L261) — Cancel/replace amendment.<br>[`ProductionRiskCommandKind::Cancel`](src/risk/production_risk.rs#L263) — Order cancellation. |
| `struct` [`ProductionRiskCommand`](src/risk/production_risk.rs#L269) | Canonical command view consumed by [ProductionRiskEngine]. | [`ProductionRiskCommand::kind`](src/risk/production_risk.rs#L271) — Command kind.<br>[`ProductionRiskCommand::client_order_id`](src/risk/production_risk.rs#L273) — Client order id.<br>[`ProductionRiskCommand::account_id`](src/risk/production_risk.rs#L275) — Trading account.<br>[`ProductionRiskCommand::route_id`](src/risk/production_risk.rs#L277) — Execution route.<br>[`ProductionRiskCommand::strategy_id`](src/risk/production_risk.rs#L279) — Strategy attribution.<br>[`ProductionRiskCommand::symbol`](src/risk/production_risk.rs#L281) — Venue-native symbol.<br>[`ProductionRiskCommand::instrument_group`](src/risk/production_risk.rs#L283) — Host-defined instrument group.<br>[`ProductionRiskCommand::side`](src/risk/production_risk.rs#L285) — Side for submit/amend; ignored for cancel.<br>[`ProductionRiskCommand::order_type`](src/risk/production_risk.rs#L287) — Order type for submit/amend; ignored for cancel.<br>[`ProductionRiskCommand::quantity`](src/risk/production_risk.rs#L289) — New quantity for submit/amend; zero for cancel.<br>[`ProductionRiskCommand::price`](src/risk/production_risk.rs#L291) — New limit/referenceable price; zero when not supplied.<br>[`ProductionRiskCommand::existing_quantity`](src/risk/production_risk.rs#L293) — Existing quantity replaced by an amend; zero otherwise.<br>[`ProductionRiskCommand::existing_price`](src/risk/production_risk.rs#L295) — Existing price replaced by an amend; zero otherwise.<br>[`ProductionRiskCommand::timestamp_ns`](src/risk/production_risk.rs#L297) — Caller-supplied receive timestamp in nanoseconds.<br>[`ProductionRiskCommand::submit`](src/risk/production_risk.rs#L302) — Creates a submit command view.<br>[`ProductionRiskCommand::amend`](src/risk/production_risk.rs#L324) — Creates an amend command view with existing-order metadata supplied by the OMS host.<br>[`ProductionRiskCommand::cancel`](src/risk/production_risk.rs#L352) — Creates a cancel command view. |
| `struct` [`ProductionRiskContext`](src/risk/production_risk.rs#L379) | Caller-supplied state used for production risk checks. | [`ProductionRiskContext::risk_state_available`](src/risk/production_risk.rs#L381) — True when position, exposure, PnL, and open-order state is authoritative.<br>[`ProductionRiskContext::duplicate_client_order_id`](src/risk/production_risk.rs#L383) — True when client order id already exists in the relevant lifecycle.<br>[`ProductionRiskContext::self_trade_risk`](src/risk/production_risk.rs#L385) — Result from the host self-trade prevention hook.<br>[`ProductionRiskContext::open_orders`](src/risk/production_risk.rs#L387) — Current open-order count for this scope.<br>[`ProductionRiskContext::current_position`](src/risk/production_risk.rs#L389) — Current signed position.<br>[`ProductionRiskContext::current_gross_exposure`](src/risk/production_risk.rs#L391) — Current gross exposure, including the existing order on amend.<br>[`ProductionRiskContext::current_net_exposure`](src/risk/production_risk.rs#L393) — Current signed net exposure, including the existing order on amend.<br>[`ProductionRiskContext::reference_price`](src/risk/production_risk.rs#L395) — Current market/reference price.<br>[`ProductionRiskContext::typical_order_qty`](src/risk/production_risk.rs#L397) — Typical order quantity used by fat-finger multiple checks.<br>[`ProductionRiskContext::daily_pnl`](src/risk/production_risk.rs#L399) — Current daily realized plus marked PnL.<br>[`ProductionRiskContext::peak_daily_pnl`](src/risk/production_risk.rs#L401) — Highest daily PnL observed before this decision.<br>[`ProductionRiskContext::market_data_stale`](src/risk/production_risk.rs#L403) — True when required market data is stale.<br>[`ProductionRiskContext::adapter_degraded`](src/risk/production_risk.rs#L405) — True when the selected execution adapter is degraded.<br>[`ProductionRiskContext::persistence_degraded`](src/risk/production_risk.rs#L407) — True when required command/event persistence is degraded.<br>[`ProductionRiskContext::available`](src/risk/production_risk.rs#L413) — Creates an available zero-exposure context for tests and explicit new sessions. |
| `enum` [`ProductionRiskReason`](src/risk/production_risk.rs#L437) | Detailed production risk decision reason. | [`ProductionRiskReason::Allowed`](src/risk/production_risk.rs#L439) — Every matching policy allowed the command.<br>[`ProductionRiskReason::NoMatchingPolicy`](src/risk/production_risk.rs#L441) — No policy matched, so the engine failed closed.<br>[`ProductionRiskReason::RiskStateUnavailable`](src/risk/production_risk.rs#L443) — Risk or ledger state is unavailable.<br>[`ProductionRiskReason::RestrictedScope`](src/risk/production_risk.rs#L445) — Policy marks the scope restricted.<br>[`ProductionRiskReason::OutsideTradingWindow`](src/risk/production_risk.rs#L447) — Command falls outside the configured trading window.<br>[`ProductionRiskReason::DuplicateClientOrderId`](src/risk/production_risk.rs#L449) — Client order id is duplicated.<br>[`ProductionRiskReason::SelfTradeRisk`](src/risk/production_risk.rs#L451) — Host self-trade hook found a collision.<br>[`ProductionRiskReason::MaxOrderQty`](src/risk/production_risk.rs#L453) — Order quantity exceeds the configured maximum.<br>[`ProductionRiskReason::MaxOrderNotional`](src/risk/production_risk.rs#L455) — Order notional exceeds the configured maximum.<br>[`ProductionRiskReason::MaxPosition`](src/risk/production_risk.rs#L457) — Projected absolute position exceeds the maximum.<br>[`ProductionRiskReason::MaxGrossExposure`](src/risk/production_risk.rs#L459) — Projected gross exposure exceeds the maximum.<br>[`ProductionRiskReason::MaxNetExposure`](src/risk/production_risk.rs#L461) — Projected absolute net exposure exceeds the maximum.<br>[`ProductionRiskReason::MaxOpenOrders`](src/risk/production_risk.rs#L463) — Projected open-order count exceeds the maximum.<br>[`ProductionRiskReason::MaxOrderRate`](src/risk/production_risk.rs#L465) — Submit/amend message rate exceeds the one-second limit.<br>[`ProductionRiskReason::MaxCancelRate`](src/risk/production_risk.rs#L467) — Cancel message rate exceeds the one-second limit.<br>[`ProductionRiskReason::PriceCollar`](src/risk/production_risk.rs#L469) — Price lies outside the configured collar.<br>[`ProductionRiskReason::FatFinger`](src/risk/production_risk.rs#L471) — Quantity exceeds the configured typical-size multiple.<br>[`ProductionRiskReason::ReduceOnly`](src/risk/production_risk.rs#L473) — Command does not strictly reduce exposure.<br>[`ProductionRiskReason::MaxLoss`](src/risk/production_risk.rs#L475) — Daily loss limit is reached.<br>[`ProductionRiskReason::MaxDailyDrawdown`](src/risk/production_risk.rs#L477) — Daily drawdown limit is reached.<br>[`ProductionRiskReason::MarketDataStale`](src/risk/production_risk.rs#L479) — Required market data is stale.<br>[`ProductionRiskReason::AdapterDegraded`](src/risk/production_risk.rs#L481) — Execution adapter is degraded.<br>[`ProductionRiskReason::PersistenceDegraded`](src/risk/production_risk.rs#L483) — Required persistence is degraded.<br>[`ProductionRiskReason::ReferencePriceUnavailable`](src/risk/production_risk.rs#L485) — Reference price is required but unavailable.<br>[`ProductionRiskReason::TimestampRegression`](src/risk/production_risk.rs#L487) — Rate-window timestamp regressed.<br>[`ProductionRiskReason::DecisionJournalUnavailable`](src/risk/production_risk.rs#L489) — Decision journal rejected or could not retain the decision. |
| `enum` [`ProductionRiskJournalStatus`](src/risk/production_risk.rs#L495) | Decision-journal state returned to the caller. | [`ProductionRiskJournalStatus::NotRequested`](src/risk/production_risk.rs#L497) — Caller used evaluation without a journal.<br>[`ProductionRiskJournalStatus::Recorded`](src/risk/production_risk.rs#L499) — Decision was accepted by the configured journal.<br>[`ProductionRiskJournalStatus::Failed`](src/risk/production_risk.rs#L501) — Journal failed and the returned decision was forced to reject. |
| `struct` [`ProductionRiskDecision`](src/risk/production_risk.rs#L507) | Explainable allocation-free production risk decision. | [`ProductionRiskDecision::allowed`](src/risk/production_risk.rs#L509) — True when every matching policy allowed the command.<br>[`ProductionRiskDecision::reason`](src/risk/production_risk.rs#L511) — Primary allow/reject reason.<br>[`ProductionRiskDecision::policy_id`](src/risk/production_risk.rs#L513) — Policy producing the primary rejection, or empty for engine-level failure.<br>[`ProductionRiskDecision::scope`](src/risk/production_risk.rs#L515) — Matching policy scope when available.<br>[`ProductionRiskDecision::command_kind`](src/risk/production_risk.rs#L517) — Command kind.<br>[`ProductionRiskDecision::client_order_id`](src/risk/production_risk.rs#L519) — Client order id.<br>[`ProductionRiskDecision::observed`](src/risk/production_risk.rs#L521) — Observed value associated with the primary reason.<br>[`ProductionRiskDecision::limit`](src/risk/production_risk.rs#L523) — Configured limit associated with the primary reason.<br>[`ProductionRiskDecision::timestamp_ns`](src/risk/production_risk.rs#L525) — Caller-supplied command timestamp.<br>[`ProductionRiskDecision::policy_version`](src/risk/production_risk.rs#L527) — Risk policy-set version.<br>[`ProductionRiskDecision::checked_policies`](src/risk/production_risk.rs#L529) — Number of matching policies evaluated.<br>[`ProductionRiskDecision::journal_status`](src/risk/production_risk.rs#L531) — Journal outcome for this decision. |
| `enum` [`ProductionRiskError`](src/risk/production_risk.rs#L592) | Configuration and capacity errors for production risk state. | [`ProductionRiskError::InvalidTradingWindow`](src/risk/production_risk.rs#L594) — Trading window value lies outside one UTC day.<br>[`ProductionRiskError::RateLimitTooLarge`](src/risk/production_risk.rs#L596) — Policy rate exceeds [`MAX_PRODUCTION_RISK_RATE_PER_SEC`](src/risk/production_risk.rs#L24).<br>[`ProductionRiskError::EmptyPolicyId`](src/risk/production_risk.rs#L598) — Policy identifier is empty and cannot distinguish audit decisions.<br>[`ProductionRiskError::InvalidLimit`](src/risk/production_risk.rs#L600) — One or more signed numeric limits are negative.<br>[`ProductionRiskError::PolicyCapacityExceeded`](src/risk/production_risk.rs#L602) — Policy capacity is exhausted.<br>[`ProductionRiskError::DuplicatePolicyId`](src/risk/production_risk.rs#L604) — Policy id already exists.<br>[`ProductionRiskError::PolicyNotFound`](src/risk/production_risk.rs#L606) — Requested policy id does not exist. |
| `enum` [`ProductionRiskJournalError`](src/risk/production_risk.rs#L627) | Bounded decision-journal error. | [`ProductionRiskJournalError::Full`](src/risk/production_risk.rs#L629) — Journal capacity is exhausted.<br>[`ProductionRiskJournalError::Unavailable`](src/risk/production_risk.rs#L631) — Journal is unavailable or degraded. |
| `trait` [`ProductionRiskDecisionJournal`](src/risk/production_risk.rs#L646) | Journal contract for explainable production risk decisions. | [`ProductionRiskDecisionJournal::record`](src/risk/production_risk.rs#L652) — Records one decision before an allowed command routes. |
| `struct` [`InMemoryProductionRiskJournal`](src/risk/production_risk.rs#L660) | Bounded in-memory decision journal for tests and low-latency handoff. | [`InMemoryProductionRiskJournal::with_capacity`](src/risk/production_risk.rs#L668) — Creates an available bounded journal.<br>[`InMemoryProductionRiskJournal::set_available`](src/risk/production_risk.rs#L677) — Marks the journal available or unavailable.<br>[`InMemoryProductionRiskJournal::decisions`](src/risk/production_risk.rs#L682) — Returns recorded decisions.<br>[`InMemoryProductionRiskJournal::clear`](src/risk/production_risk.rs#L687) — Clears retained decisions without releasing capacity. |
| `struct` [`ProductionRiskEngine`](src/risk/production_risk.rs#L777) | Ordered bounded engine for scoped production risk controls. | [`ProductionRiskEngine::with_capacity`](src/risk/production_risk.rs#L785) — Creates an empty fail-closed engine with bounded policy capacity.<br>[`ProductionRiskEngine::add_policy`](src/risk/production_risk.rs#L799) — Adds a validated policy in stable priority/id order.<br>[`ProductionRiskEngine::remove_policy`](src/risk/production_risk.rs#L828) — Removes a policy and its rate-window state.<br>[`ProductionRiskEngine::version`](src/risk/production_risk.rs#L842) — Returns policy-set version incremented by every add/remove operation.<br>[`ProductionRiskEngine::policy_count`](src/risk/production_risk.rs#L847) — Returns configured policy count.<br>[`ProductionRiskEngine::policies`](src/risk/production_risk.rs#L852) — Returns policies in deterministic evaluation order.<br>[`ProductionRiskEngine::evaluate`](src/risk/production_risk.rs#L857) — Evaluates a command and updates every matching rate window.<br>[`ProductionRiskEngine::evaluate_and_record`](src/risk/production_risk.rs#L889) — Evaluates and records a decision. |
### [`src/state/drop_copy.rs`](src/state/drop_copy.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`DROP_COPY_SOURCE_ID_CAPACITY`](src/state/drop_copy.rs#L18) | Maximum bytes stored in a drop-copy source identifier. | No public members. |
| `const` [`DROP_COPY_REPORT_ID_CAPACITY`](src/state/drop_copy.rs#L20) | Maximum bytes stored in a provider report identifier. | No public members. |
| `type` [`DropCopySourceId`](src/state/drop_copy.rs#L23) | Stable identifier for an independent drop-copy source or session. | No public members. |
| `type` [`DropCopyReportId`](src/state/drop_copy.rs#L25) | Provider-assigned identifier used to deduplicate drop-copy reports. | No public members. |
| `struct` [`DropCopyReport`](src/state/drop_copy.rs#L35) | Canonical report emitted by a drop-copy adapter. | [`DropCopyReport::new`](src/state/drop_copy.rs#L45) — Creates a canonical drop-copy report.<br>[`DropCopyReport::from_ids`](src/state/drop_copy.rs#L67) — Creates a report from ASCII source and report identifiers.<br>[`DropCopyReport::source_id`](src/state/drop_copy.rs#L84) — Returns the source/session identifier.<br>[`DropCopyReport::report_id`](src/state/drop_copy.rs#L89) — Returns the provider report identifier.<br>[`DropCopyReport::source_sequence`](src/state/drop_copy.rs#L94) — Returns the provider session or stream sequence.<br>[`DropCopyReport::received_ns`](src/state/drop_copy.rs#L99) — Returns the local drop-copy receive timestamp in nanoseconds.<br>[`DropCopyReport::event`](src/state/drop_copy.rs#L104) — Returns the canonical execution event. |
| `struct` [`DropCopyReportBuffer`](src/state/drop_copy.rs#L127) | Caller-owned bounded buffer used by drop-copy adapters. | [`DropCopyReportBuffer::with_capacity`](src/state/drop_copy.rs#L134) — Creates an empty report buffer with a hard maximum length.<br>[`DropCopyReportBuffer::push`](src/state/drop_copy.rs#L146) — Appends one report without growing beyond the configured capacity.<br>[`DropCopyReportBuffer::as_slice`](src/state/drop_copy.rs#L155) — Returns buffered reports.<br>[`DropCopyReportBuffer::clear`](src/state/drop_copy.rs#L160) — Clears reports without releasing allocated storage.<br>[`DropCopyReportBuffer::len`](src/state/drop_copy.rs#L165) — Returns the number of buffered reports.<br>[`DropCopyReportBuffer::is_empty`](src/state/drop_copy.rs#L170) — Returns true when no reports are buffered.<br>[`DropCopyReportBuffer::max_len`](src/state/drop_copy.rs#L175) — Returns the configured maximum report count.<br>[`DropCopyReportBuffer::remaining_capacity`](src/state/drop_copy.rs#L180) — Returns the number of reports that can be appended without overflow. |
| `enum` [`DropCopySourceState`](src/state/drop_copy.rs#L194) | Independent drop-copy transport/session state. | [`DropCopySourceState::Disconnected`](src/state/drop_copy.rs#L197) — Transport is disconnected.<br>[`DropCopySourceState::Connecting`](src/state/drop_copy.rs#L199) — Transport connection or protocol logon is in progress.<br>[`DropCopySourceState::Ready`](src/state/drop_copy.rs#L201) — Source is ready to emit reports.<br>[`DropCopySourceState::Degraded`](src/state/drop_copy.rs#L203) — Source is connected but degraded.<br>[`DropCopySourceState::Recovering`](src/state/drop_copy.rs#L205) — Source is recovering a sequence gap or replay.<br>[`DropCopySourceState::Stopped`](src/state/drop_copy.rs#L207) — Source was stopped intentionally. |
| `struct` [`DropCopySourceHealth`](src/state/drop_copy.rs#L213) | Health snapshot for one independent drop-copy source. | [`DropCopySourceHealth::new`](src/state/drop_copy.rs#L224) — Creates a disconnected source health snapshot.<br>[`DropCopySourceHealth::with_state`](src/state/drop_copy.rs#L236) — Sets lifecycle state and the monotonic transition sequence.<br>[`DropCopySourceHealth::with_report_progress`](src/state/drop_copy.rs#L243) — Sets report progress counters supplied by the adapter.<br>[`DropCopySourceHealth::with_last_error`](src/state/drop_copy.rs#L254) — Sets bounded diagnostic text, or clears it with an empty value.<br>[`DropCopySourceHealth::source_id`](src/state/drop_copy.rs#L260) — Returns the source identifier.<br>[`DropCopySourceHealth::state`](src/state/drop_copy.rs#L265) — Returns the current source state.<br>[`DropCopySourceHealth::health_sequence`](src/state/drop_copy.rs#L270) — Returns the monotonic health transition sequence.<br>[`DropCopySourceHealth::reports_received`](src/state/drop_copy.rs#L275) — Returns the number of reports received by the adapter.<br>[`DropCopySourceHealth::last_received_ns`](src/state/drop_copy.rs#L280) — Returns the latest local report-receive timestamp.<br>[`DropCopySourceHealth::last_error`](src/state/drop_copy.rs#L285) — Returns bounded diagnostic text, or an empty value when healthy.<br>[`DropCopySourceHealth::is_ready`](src/state/drop_copy.rs#L290) — Returns true when the source is ready to emit current reports. |
| `trait` [`DropCopyAdapter`](src/state/drop_copy.rs#L299) | Provider-neutral contract for an independent drop-copy session. | [`DropCopyAdapter::connect`](src/state/drop_copy.rs#L301) — Establishes transport and protocol/session state.<br>[`DropCopyAdapter::disconnect`](src/state/drop_copy.rs#L303) — Stops the independent source session.<br>[`DropCopyAdapter::poll`](src/state/drop_copy.rs#L305) — Drains currently available canonical reports.<br>[`DropCopyAdapter::health`](src/state/drop_copy.rs#L307) — Returns current source health. |
| `struct` [`InMemoryDropCopyAdapter`](src/state/drop_copy.rs#L330) | Deterministic bounded drop-copy source for tests, replay, and bridges. | [`InMemoryDropCopyAdapter::new`](src/state/drop_copy.rs#L338) — Creates an empty source with a bounded pending-report queue.<br>[`InMemoryDropCopyAdapter::enqueue`](src/state/drop_copy.rs#L351) — Queues a canonical report without exceeding the configured bound.<br>[`InMemoryDropCopyAdapter::pending_reports`](src/state/drop_copy.rs#L367) — Returns the number of queued reports awaiting a poll.<br>[`InMemoryDropCopyAdapter::mark_degraded`](src/state/drop_copy.rs#L372) — Transitions the source to a degraded state with bounded diagnostic text. |
| `enum` [`DropCopyLateReportPolicy`](src/state/drop_copy.rs#L419) | Policy for reports that regress source time or cumulative fill quantity. | [`DropCopyLateReportPolicy::AcceptAndFlag`](src/state/drop_copy.rs#L421) — Keep the report eligible for reconciliation and flag it as late.<br>[`DropCopyLateReportPolicy::AuditOnly`](src/state/drop_copy.rs#L424) — Retain the report for audit but do not treat it as current state.<br>[`DropCopyLateReportPolicy::Reject`](src/state/drop_copy.rs#L426) — Reject the report from downstream reconciliation. |
| `enum` [`DropCopyDisposition`](src/state/drop_copy.rs#L432) | Recommended handling after duplicate and late-report checks. | [`DropCopyDisposition::Current`](src/state/drop_copy.rs#L434) — Report is current and eligible for reconciliation.<br>[`DropCopyDisposition::Duplicate`](src/state/drop_copy.rs#L436) — Report duplicates a previously observed source identity.<br>[`DropCopyDisposition::LateAccepted`](src/state/drop_copy.rs#L438) — Late report remains eligible but carries explicit issue flags.<br>[`DropCopyDisposition::LateAuditOnly`](src/state/drop_copy.rs#L440) — Late report should be retained only as audit evidence.<br>[`DropCopyDisposition::LateRejected`](src/state/drop_copy.rs#L442) — Late report should not be used for reconciliation. |
| `enum` [`DropCopyCorrelation`](src/state/drop_copy.rs#L448) | Correlation result between drop-copy evidence and local OMS state. | [`DropCopyCorrelation::Matched`](src/state/drop_copy.rs#L450) — Report state agrees with the correlated local order.<br>[`DropCopyCorrelation::Mismatch`](src/state/drop_copy.rs#L452) — An order correlated but one or more state fields disagree.<br>[`DropCopyCorrelation::VenueOnly`](src/state/drop_copy.rs#L454) — No local order could be correlated by venue or client identifier.<br>[`DropCopyCorrelation::NotEvaluated`](src/state/drop_copy.rs#L456) — Duplicate reports are not reconciled again. |
| `struct` [`DropCopyIssueFlags`](src/state/drop_copy.rs#L462) | Allocation-free bitset describing drop-copy reconciliation issues. | [`DropCopyIssueFlags::NONE`](src/state/drop_copy.rs#L466) — No issues were observed.<br>[`DropCopyIssueFlags::MISSING_DUPLICATE_KEY`](src/state/drop_copy.rs#L468) — Neither report id nor source sequence was available for deduplication.<br>[`DropCopyIssueFlags::CLIENT_ORDER_ID_MISMATCH`](src/state/drop_copy.rs#L470) — Client-order identifiers disagree.<br>[`DropCopyIssueFlags::VENUE_ORDER_ID_MISMATCH`](src/state/drop_copy.rs#L472) — Venue-order identifiers disagree.<br>[`DropCopyIssueFlags::ACCOUNT_MISMATCH`](src/state/drop_copy.rs#L474) — Trading account differs.<br>[`DropCopyIssueFlags::ROUTE_MISMATCH`](src/state/drop_copy.rs#L476) — Route differs.<br>[`DropCopyIssueFlags::SYMBOL_MISMATCH`](src/state/drop_copy.rs#L478) — Venue or instrument symbol differs.<br>[`DropCopyIssueFlags::STATUS_MISMATCH`](src/state/drop_copy.rs#L480) — Order status differs.<br>[`DropCopyIssueFlags::CUMULATIVE_QTY_MISMATCH`](src/state/drop_copy.rs#L482) — Cumulative fill quantity differs.<br>[`DropCopyIssueFlags::LEAVES_QTY_MISMATCH`](src/state/drop_copy.rs#L484) — Remaining quantity differs.<br>[`DropCopyIssueFlags::AVERAGE_PRICE_MISMATCH`](src/state/drop_copy.rs#L486) — Average fill price differs.<br>[`DropCopyIssueFlags::INVALID_FILL_TOTAL`](src/state/drop_copy.rs#L488) — Trade cumulative and leaves quantities do not match local order size.<br>[`DropCopyIssueFlags::LATE_TIMESTAMP`](src/state/drop_copy.rs#L490) — Exchange timestamp regressed relative to this drop-copy order stream.<br>[`DropCopyIssueFlags::REGRESSIVE_FILL`](src/state/drop_copy.rs#L492) — Cumulative fill quantity regressed relative to prior drop-copy evidence.<br>[`DropCopyIssueFlags::TRACKING_CAPACITY_EXHAUSTED`](src/state/drop_copy.rs#L494) — Bounded progress tracking was full for a new order identity.<br>[`DropCopyIssueFlags::bits`](src/state/drop_copy.rs#L497) — Returns raw issue bits.<br>[`DropCopyIssueFlags::contains`](src/state/drop_copy.rs#L502) — Returns true when all bits in other are present.<br>[`DropCopyIssueFlags::is_empty`](src/state/drop_copy.rs#L507) — Returns true when no issue is present. |
| `struct` [`DropCopyObservation`](src/state/drop_copy.rs#L543) | Result of observing one canonical drop-copy report. | [`DropCopyObservation::disposition`](src/state/drop_copy.rs#L545) — Recommended handling for the report.<br>[`DropCopyObservation::correlation`](src/state/drop_copy.rs#L547) — Local-state correlation classification.<br>[`DropCopyObservation::issues`](src/state/drop_copy.rs#L549) — Detailed mismatch and operational issue flags.<br>[`DropCopyObservation::local_client_order_id`](src/state/drop_copy.rs#L551) — Correlated local client-order id, or empty for venue-only evidence.<br>[`DropCopyObservation::lag_ns`](src/state/drop_copy.rs#L553) — Receive-minus-exchange latency when both timestamps are usable.<br>[`DropCopyObservation::reconciliation_eligible`](src/state/drop_copy.rs#L558) — Returns true when the report is unique and current enough to reconcile.<br>[`DropCopyObservation::has_state_mismatch`](src/state/drop_copy.rs#L566) — Returns true when local and drop-copy order state disagree. |
| `struct` [`DropCopyMetricsSnapshot`](src/state/drop_copy.rs#L574) | Allocation-free drop-copy ingestion and reconciliation metrics. | [`DropCopyMetricsSnapshot::reports_received`](src/state/drop_copy.rs#L576) — All reports presented to the reconciler.<br>[`DropCopyMetricsSnapshot::unique_reports`](src/state/drop_copy.rs#L578) — Reports accepted as unique.<br>[`DropCopyMetricsSnapshot::duplicate_reports`](src/state/drop_copy.rs#L580) — Reports suppressed as duplicates.<br>[`DropCopyMetricsSnapshot::late_reports`](src/state/drop_copy.rs#L582) — Reports with late timestamp or regressive fill evidence.<br>[`DropCopyMetricsSnapshot::matched_reports`](src/state/drop_copy.rs#L584) — Reports whose local state matched.<br>[`DropCopyMetricsSnapshot::mismatched_reports`](src/state/drop_copy.rs#L586) — Reports whose local state differed.<br>[`DropCopyMetricsSnapshot::venue_only_reports`](src/state/drop_copy.rs#L588) — Reports with no correlated local order.<br>[`DropCopyMetricsSnapshot::fill_reports`](src/state/drop_copy.rs#L590) — Unique trade/fill reports observed.<br>[`DropCopyMetricsSnapshot::reports_without_duplicate_key`](src/state/drop_copy.rs#L592) — Reports that could not be deduplicated.<br>[`DropCopyMetricsSnapshot::tracking_capacity_exhaustions`](src/state/drop_copy.rs#L594) — New order identities omitted because progress capacity was full.<br>[`DropCopyMetricsSnapshot::current_lag_ns`](src/state/drop_copy.rs#L596) — Most recent receive-minus-exchange latency.<br>[`DropCopyMetricsSnapshot::max_lag_ns`](src/state/drop_copy.rs#L598) — Maximum receive-minus-exchange latency observed.<br>[`DropCopyMetricsSnapshot::last_received_ns`](src/state/drop_copy.rs#L600) — Latest caller-supplied local receive timestamp. |
| `struct` [`DropCopyReconciler`](src/state/drop_copy.rs#L677) | Bounded low-allocation drop-copy deduplicator and state reconciler. | [`DropCopyReconciler::new`](src/state/drop_copy.rs#L690) — Creates an empty reconciler with explicit bounded hot-path capacities.<br>[`DropCopyReconciler::replace_local_orders`](src/state/drop_copy.rs#L711) — Rebuilds local correlation indexes from an OMS state snapshot.<br>[`DropCopyReconciler::observe`](src/state/drop_copy.rs#L732) — Observes, deduplicates, correlates, and reconciles one report.<br>[`DropCopyReconciler::metrics`](src/state/drop_copy.rs#L817) — Returns allocation-free metrics for independent monitoring and SLOs.<br>[`DropCopyReconciler::reset_stream_history`](src/state/drop_copy.rs#L823) — Clears duplicate and progress history while preserving capacities and local correlation indexes. |
### [`src/state/idempotency.rs`](src/state/idempotency.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`IDEMPOTENCY_SCOPE_ID_CAPACITY`](src/state/idempotency.rs#L21) | Maximum bytes stored in an idempotency scope identifier. | No public members. |
| `const` [`ADAPTER_COMMAND_ID_CAPACITY`](src/state/idempotency.rs#L23) | Maximum bytes stored in an adapter command identifier. | No public members. |
| `const` [`EXECUTION_REPORT_SOURCE_ID_CAPACITY`](src/state/idempotency.rs#L25) | Maximum bytes stored in an execution-report source identifier. | No public members. |
| `type` [`IdempotencyScopeId`](src/state/idempotency.rs#L34) | Caller-defined tenant, strategy gateway, or session scope for request IDs. | No public members. |
| `type` [`AdapterCommandId`](src/state/idempotency.rs#L36) | Provider-specific identifier attached to an outbound command. | No public members. |
| `type` [`ExecutionReportSourceId`](src/state/idempotency.rs#L38) | Source/session identity used to scope execution-report identities. | No public members. |
| `struct` [`IdempotencyKey`](src/state/idempotency.rs#L42) | Scope plus caller request ID forming one idempotency key. | [`IdempotencyKey::scope_id`](src/state/idempotency.rs#L44) — Stable caller/session scope.<br>[`IdempotencyKey::request_id`](src/state/idempotency.rs#L46) — Stable request ID reused by retries of the same semantic command.<br>[`IdempotencyKey::new`](src/state/idempotency.rs#L56) — Creates a non-empty idempotency key. |
| `enum` [`IdempotentExecutionCommand`](src/state/idempotency.rs#L78) | Mutating execution command protected by an idempotency key. | [`IdempotentExecutionCommand::Submit`](src/state/idempotency.rs#L80) — Submit a new order.<br>[`IdempotentExecutionCommand::Cancel`](src/state/idempotency.rs#L82) — Cancel an existing order.<br>[`IdempotentExecutionCommand::Amend`](src/state/idempotency.rs#L84) — Amend or cancel-replace an existing order.<br>[`IdempotentExecutionCommand::kind`](src/state/idempotency.rs#L89) — Returns the existing execution command kind.<br>[`IdempotentExecutionCommand::client_order_id`](src/state/idempotency.rs#L98) — Returns the client order ID carried by this command.<br>[`IdempotentExecutionCommand::semantically_matches`](src/state/idempotency.rs#L111) — Compares command intent while ignoring transport timestamps. |
| `enum` [`IdempotencyState`](src/state/idempotency.rs#L155) | Durable lifecycle state for one idempotent command. | [`IdempotencyState::Reserved`](src/state/idempotency.rs#L157) — Key and semantic command are reserved but not yet journaled.<br>[`IdempotencyState::Journaled`](src/state/idempotency.rs#L159) — Command has crossed the host's durable journal boundary.<br>[`IdempotencyState::Sent`](src/state/idempotency.rs#L161) — Adapter send was attempted with a stable provider identifier.<br>[`IdempotencyState::Acknowledged`](src/state/idempotency.rs#L163) — Venue or authoritative downstream source acknowledged the command.<br>[`IdempotencyState::Rejected`](src/state/idempotency.rs#L165) — Risk, adapter, or venue rejected the command definitively.<br>[`IdempotencyState::FailedDefinitive`](src/state/idempotency.rs#L167) — Command failed definitively and must not be retried under this key.<br>[`IdempotencyState::RecoveryPending`](src/state/idempotency.rs#L169) — Outcome is uncertain and reconciliation is required before any retry.<br>[`IdempotencyState::is_terminal`](src/state/idempotency.rs#L174) — Returns whether this state is a definitive terminal outcome. |
| `enum` [`IdempotencyCompletion`](src/state/idempotency.rs#L186) | Definitive outcome supplied after local or venue processing. | [`IdempotencyCompletion::Acknowledged`](src/state/idempotency.rs#L188) — Command was accepted or completed authoritatively.<br>[`IdempotencyCompletion::Rejected`](src/state/idempotency.rs#L190) — Command was rejected authoritatively.<br>[`IdempotencyCompletion::FailedDefinitive`](src/state/idempotency.rs#L192) — Command failed without any possibility of later acceptance. |
| `struct` [`IdempotencyRecord`](src/state/idempotency.rs#L208) | Stored command correlation and retry state. | [`IdempotencyRecord::key`](src/state/idempotency.rs#L210) — Idempotency key.<br>[`IdempotencyRecord::command_id`](src/state/idempotency.rs#L212) — OMS command ID assigned to the original request.<br>[`IdempotencyRecord::command`](src/state/idempotency.rs#L214) — Original semantic command and canonical IDs.<br>[`IdempotencyRecord::state`](src/state/idempotency.rs#L216) — Current durable lifecycle state.<br>[`IdempotencyRecord::adapter_command_id`](src/state/idempotency.rs#L218) — Stable provider command ID, once assigned.<br>[`IdempotencyRecord::send_attempts`](src/state/idempotency.rs#L220) — Number of adapter send attempts using the same semantic command and IDs.<br>[`IdempotencyRecord::created_ns`](src/state/idempotency.rs#L222) — First reservation timestamp supplied by the host.<br>[`IdempotencyRecord::updated_ns`](src/state/idempotency.rs#L224) — Last mutation timestamp supplied by the host.<br>[`IdempotencyRecord::last_sequence`](src/state/idempotency.rs#L226) — Registry mutation sequence of the last state change. |
| `enum` [`IdempotencyDecision`](src/state/idempotency.rs#L232) | Result of reserving a command key. | [`IdempotencyDecision::Accepted`](src/state/idempotency.rs#L234) — A new key was reserved and the command may proceed to journaling.<br>[`IdempotencyDecision::Duplicate`](src/state/idempotency.rs#L236) — The same key and semantic parameters were observed previously.<br>[`IdempotencyDecision::record`](src/state/idempotency.rs#L241) — Returns the original record for either decision.<br>[`IdempotencyDecision::is_duplicate`](src/state/idempotency.rs#L248) — Returns true when no new command should be emitted. |
| `struct` [`IdempotencyMetrics`](src/state/idempotency.rs#L256) | Bounded idempotency registry metrics. | [`IdempotencyMetrics::accepted`](src/state/idempotency.rs#L258) — New command reservations.<br>[`IdempotencyMetrics::duplicates`](src/state/idempotency.rs#L260) — Matching retries suppressed and resolved from retained state.<br>[`IdempotencyMetrics::parameter_mismatches`](src/state/idempotency.rs#L262) — Same keys presented with different semantic parameters.<br>[`IdempotencyMetrics::command_id_collisions`](src/state/idempotency.rs#L264) — Reused command IDs associated with another key.<br>[`IdempotencyMetrics::client_order_id_collisions`](src/state/idempotency.rs#L266) — Reused client order IDs associated with another key.<br>[`IdempotencyMetrics::adapter_id_collisions`](src/state/idempotency.rs#L268) — Reused provider command IDs associated with another key.<br>[`IdempotencyMetrics::capacity_rejections`](src/state/idempotency.rs#L270) — New reservations refused at configured capacity.<br>[`IdempotencyMetrics::transitions`](src/state/idempotency.rs#L272) — Successful lifecycle transitions.<br>[`IdempotencyMetrics::recovery_pending`](src/state/idempotency.rs#L274) — Restored or explicitly marked uncertain commands awaiting reconciliation.<br>[`IdempotencyMetrics::retired`](src/state/idempotency.rs#L276) — Explicitly retired terminal records. |
| `enum` [`IdempotencyError`](src/state/idempotency.rs#L282) | Idempotency validation or lifecycle error. | [`IdempotencyError::MissingIdentity`](src/state/idempotency.rs#L284) — Required scope, request, command, or order identity is empty.<br>[`IdempotencyError::InvalidCommand`](src/state/idempotency.rs#L286) — Command payload is not valid for idempotent admission.<br>[`IdempotencyError::CapacityExceeded`](src/state/idempotency.rs#L288) — Registry capacity is exhausted; no key was forgotten or admitted.<br>[`IdempotencyError::ParameterMismatch`](src/state/idempotency.rs#L290) — The same key was reused with different semantic parameters.<br>[`IdempotencyError::CommandIdCollision`](src/state/idempotency.rs#L292) — A command ID is already associated with another idempotency key.<br>[`IdempotencyError::ClientOrderIdCollision`](src/state/idempotency.rs#L294) — A client order ID is already associated with another idempotency key.<br>[`IdempotencyError::AdapterIdCollision`](src/state/idempotency.rs#L296) — A provider command ID is already associated with another idempotency key.<br>[`IdempotencyError::NotFound`](src/state/idempotency.rs#L298) — The key is not retained by this registry.<br>[`IdempotencyError::SequenceRegression`](src/state/idempotency.rs#L300) — Mutation sequence is zero or not greater than the registry sequence.<br>[`IdempotencyError::TimestampRegression`](src/state/idempotency.rs#L302) — Mutation timestamp is earlier than the record's last timestamp.<br>[`IdempotencyError::InvalidTransition`](src/state/idempotency.rs#L304) — Requested lifecycle transition is invalid.<br>[`IdempotencyError::AdapterIdMismatch`](src/state/idempotency.rs#L306) — A retry changed the provider command identifier.<br>[`IdempotencyError::NotTerminal`](src/state/idempotency.rs#L308) — Only a definitive terminal record may be retired.<br>[`IdempotencyError::InvalidCheckpoint`](src/state/idempotency.rs#L310) — Recovery checkpoint failed schema, checksum, capacity, or invariant checks.<br>[`IdempotencyError::CheckpointBufferTooSmall`](src/state/idempotency.rs#L312) — Caller-provided checkpoint output buffer is too small. |
| `struct` [`IdempotencyCheckpoint`](src/state/idempotency.rs#L350) | Checksummed control-plane snapshot for recovery-safe command retries. | [`IdempotencyCheckpoint::schema_version`](src/state/idempotency.rs#L352) — Checkpoint schema version.<br>[`IdempotencyCheckpoint::last_sequence`](src/state/idempotency.rs#L354) — Highest applied registry mutation sequence.<br>[`IdempotencyCheckpoint::records`](src/state/idempotency.rs#L356) — Stable key-sorted records.<br>[`IdempotencyCheckpoint::checksum`](src/state/idempotency.rs#L358) — Deterministic checksum over schema, sequence, and records.<br>[`IdempotencyCheckpoint::SCHEMA_VERSION`](src/state/idempotency.rs#L363) — Current checkpoint schema version.<br>[`IdempotencyCheckpoint::encoded_len`](src/state/idempotency.rs#L366) — Returns the exact canonical binary encoding length.<br>[`IdempotencyCheckpoint::encode_into`](src/state/idempotency.rs#L388) — Encodes the checkpoint into a caller-owned buffer.<br>[`IdempotencyCheckpoint::decode`](src/state/idempotency.rs#L425) — Decodes and checksum-validates a canonical binary checkpoint. |
| `struct` [`IdempotencyRegistry`](src/state/idempotency.rs#L469) | Bounded, allocation-free-after-construction command idempotency registry. | [`IdempotencyRegistry::new`](src/state/idempotency.rs#L485) — Creates an empty registry with fixed record capacity.<br>[`IdempotencyRegistry::reserve`](src/state/idempotency.rs#L510) — Reserves a new command or returns the original record for a matching retry.<br>[`IdempotencyRegistry::mark_journaled`](src/state/idempotency.rs#L573) — Marks that the command crossed the host's durable journal boundary.<br>[`IdempotencyRegistry::mark_sent`](src/state/idempotency.rs#L594) — Marks an adapter send while preserving the first provider ID on retries.<br>[`IdempotencyRegistry::complete`](src/state/idempotency.rs#L646) — Records a definitive command outcome.<br>[`IdempotencyRegistry::mark_recovery_pending`](src/state/idempotency.rs#L677) — Marks an outcome uncertain and blocks blind retry pending reconciliation.<br>[`IdempotencyRegistry::retry_after_reconciliation`](src/state/idempotency.rs#L711) — Re-enables the exact original command after authoritative reconciliation.<br>[`IdempotencyRegistry::retire_terminal`](src/state/idempotency.rs#L734) — Explicitly retires a definitive record after the caller's retry horizon.<br>[`IdempotencyRegistry::get`](src/state/idempotency.rs#L760) — Returns a retained record without mutation.<br>[`IdempotencyRegistry::get_by_command_id`](src/state/idempotency.rs#L765) — Returns a retained record by original OMS command ID.<br>[`IdempotencyRegistry::capacity`](src/state/idempotency.rs#L773) — Returns configured record capacity.<br>[`IdempotencyRegistry::len`](src/state/idempotency.rs#L778) — Returns retained record count.<br>[`IdempotencyRegistry::is_empty`](src/state/idempotency.rs#L783) — Returns true when no command records are retained.<br>[`IdempotencyRegistry::last_sequence`](src/state/idempotency.rs#L788) — Returns the latest registry mutation sequence.<br>[`IdempotencyRegistry::metrics`](src/state/idempotency.rs#L793) — Returns cumulative registry metrics.<br>[`IdempotencyRegistry::checkpoint`](src/state/idempotency.rs#L801) — Captures a deterministic checksummed checkpoint.<br>[`IdempotencyRegistry::restore`](src/state/idempotency.rs#L820) — Restores a registry and marks every non-terminal command recovery-pending. |
| `struct` [`ExecutionReportKey`](src/state/idempotency.rs#L917) | Canonical execution-report identity scoped to one adapter/session source. | [`ExecutionReportKey::source_id`](src/state/idempotency.rs#L919) — Adapter, session, or drop-copy source identity.<br>[`ExecutionReportKey::execution_id`](src/state/idempotency.rs#L921) — Venue execution/report ID when present.<br>[`ExecutionReportKey::source_sequence`](src/state/idempotency.rs#L923) — Source sequence used only when no execution ID is available.<br>[`ExecutionReportKey::new`](src/state/idempotency.rs#L933) — Creates a report key, preferring the provider execution ID over sequence.<br>[`ExecutionReportKey::from_event`](src/state/idempotency.rs#L958) — Creates a key from a canonical execution event. |
| `enum` [`ExecutionReportDisposition`](src/state/idempotency.rs#L977) | Fresh/duplicate result from the report window. | [`ExecutionReportDisposition::Fresh`](src/state/idempotency.rs#L979) — Identity was not retained and is now admitted.<br>[`ExecutionReportDisposition::Duplicate`](src/state/idempotency.rs#L981) — Identity was already retained and must not be applied again. |
| `struct` [`ExecutionReportDedupMetrics`](src/state/idempotency.rs#L987) | Execution-report duplicate-window metrics. | [`ExecutionReportDedupMetrics::fresh`](src/state/idempotency.rs#L989) — Fresh report identities admitted.<br>[`ExecutionReportDedupMetrics::duplicates`](src/state/idempotency.rs#L991) — Duplicate report identities suppressed.<br>[`ExecutionReportDedupMetrics::evicted`](src/state/idempotency.rs#L993) — Oldest identities evicted as the configured window advanced. |
| `enum` [`ExecutionReportDedupError`](src/state/idempotency.rs#L999) | Execution-report duplicate-window error. | [`ExecutionReportDedupError::MissingIdentity`](src/state/idempotency.rs#L1001) — Source and report identity are insufficient.<br>[`ExecutionReportDedupError::InvalidCapacity`](src/state/idempotency.rs#L1003) — Duplicate window capacity must be positive.<br>[`ExecutionReportDedupError::InvalidCheckpoint`](src/state/idempotency.rs#L1005) — Recovery checkpoint failed schema/checksum/capacity/invariant checks.<br>[`ExecutionReportDedupError::CheckpointBufferTooSmall`](src/state/idempotency.rs#L1007) — Caller-provided checkpoint output buffer is too small. |
| `struct` [`ExecutionReportDedupCheckpoint`](src/state/idempotency.rs#L1034) | Checksummed oldest-to-newest duplicate-window checkpoint. | [`ExecutionReportDedupCheckpoint::schema_version`](src/state/idempotency.rs#L1036) — Checkpoint schema version.<br>[`ExecutionReportDedupCheckpoint::keys`](src/state/idempotency.rs#L1038) — Retained identities in eviction order.<br>[`ExecutionReportDedupCheckpoint::checksum`](src/state/idempotency.rs#L1040) — Deterministic checksum over schema and identities.<br>[`ExecutionReportDedupCheckpoint::SCHEMA_VERSION`](src/state/idempotency.rs#L1045) — Current checkpoint schema version.<br>[`ExecutionReportDedupCheckpoint::encoded_len`](src/state/idempotency.rs#L1048) — Returns the exact canonical binary encoding length.<br>[`ExecutionReportDedupCheckpoint::encode_into`](src/state/idempotency.rs#L1067) — Encodes the checkpoint into a caller-owned buffer without allocation.<br>[`ExecutionReportDedupCheckpoint::decode`](src/state/idempotency.rs#L1101) — Decodes and checksum-validates a canonical binary checkpoint. |
| `struct` [`ExecutionReportDeduplicator`](src/state/idempotency.rs#L1150) | Fixed-capacity FIFO duplicate window for normal, replay, and drop-copy events. | [`ExecutionReportDeduplicator::new`](src/state/idempotency.rs#L1163) — Creates an empty fixed-capacity duplicate window.<br>[`ExecutionReportDeduplicator::observe`](src/state/idempotency.rs#L1181) — Observes one report identity and suppresses exact retained duplicates.<br>[`ExecutionReportDeduplicator::contains`](src/state/idempotency.rs#L1205) — Returns true when the exact identity is retained.<br>[`ExecutionReportDeduplicator::capacity`](src/state/idempotency.rs#L1210) — Returns configured retention capacity.<br>[`ExecutionReportDeduplicator::len`](src/state/idempotency.rs#L1215) — Returns retained identity count.<br>[`ExecutionReportDeduplicator::is_empty`](src/state/idempotency.rs#L1220) — Returns true when no identities are retained.<br>[`ExecutionReportDeduplicator::metrics`](src/state/idempotency.rs#L1225) — Returns duplicate-window metrics.<br>[`ExecutionReportDeduplicator::checkpoint`](src/state/idempotency.rs#L1230) — Captures a deterministic checksummed checkpoint.<br>[`ExecutionReportDeduplicator::restore`](src/state/idempotency.rs#L1247) — Restores the exact oldest-to-newest duplicate horizon. |
### [`src/state/order_intent.rs`](src/state/order_intent.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`OMS_ORDER_TREE_ID_CAPACITY`](src/state/order_intent.rs#L18) | Maximum bytes stored in an OMS intent, parent, or child identifier. | No public members. |
| `type` [`OrderIntentId`](src/state/order_intent.rs#L21) | Stable strategy intent identifier. | No public members. |
| `type` [`OmsParentOrderId`](src/state/order_intent.rs#L23) | Stable OMS parent-order identifier. | No public members. |
| `type` [`OmsChildOrderId`](src/state/order_intent.rs#L25) | Stable OMS child-order identifier. | No public members. |
| `enum` [`OrderIntentState`](src/state/order_intent.rs#L31) | Parent intent lifecycle state. | [`OrderIntentState::Pending`](src/state/order_intent.rs#L33) — Validated but not yet activated.<br>[`OrderIntentState::Active`](src/state/order_intent.rs#L35) — May allocate and route child orders.<br>[`OrderIntentState::Paused`](src/state/order_intent.rs#L37) — Child release is paused while existing children remain managed.<br>[`OrderIntentState::PendingCancel`](src/state/order_intent.rs#L39) — Parent cancellation is waiting for every working child to terminate.<br>[`OrderIntentState::Completed`](src/state/order_intent.rs#L41) — Target quantity filled completely.<br>[`OrderIntentState::Cancelled`](src/state/order_intent.rs#L43) — Cancel tree completed before full fill.<br>[`OrderIntentState::Rejected`](src/state/order_intent.rs#L45) — Intent was rejected before activation.<br>[`OrderIntentState::Failed`](src/state/order_intent.rs#L47) — Lifecycle is uncertain and requires operator/recovery action.<br>[`OrderIntentState::Recovering`](src/state/order_intent.rs#L49) — Restored state awaits reconciliation before resume.<br>[`OrderIntentState::is_terminal`](src/state/order_intent.rs#L54) — Returns true when no further lifecycle mutation is expected. |
| `enum` [`OmsChildOrderState`](src/state/order_intent.rs#L66) | OMS-owned child lifecycle state. | [`OmsChildOrderState::Planned`](src/state/order_intent.rs#L68) — Allocated locally but not submitted.<br>[`OmsChildOrderState::Submitted`](src/state/order_intent.rs#L70) — Submitted to the execution engine.<br>[`OmsChildOrderState::Working`](src/state/order_intent.rs#L72) — Accepted by the venue.<br>[`OmsChildOrderState::PartiallyFilled`](src/state/order_intent.rs#L74) — Partially filled and still working.<br>[`OmsChildOrderState::Filled`](src/state/order_intent.rs#L76) — Fully filled.<br>[`OmsChildOrderState::PendingCancel`](src/state/order_intent.rs#L78) — Cancel request is pending.<br>[`OmsChildOrderState::Cancelled`](src/state/order_intent.rs#L80) — Cancelled with zero or partial fill.<br>[`OmsChildOrderState::Replaced`](src/state/order_intent.rs#L82) — Replacement superseded this child.<br>[`OmsChildOrderState::Rejected`](src/state/order_intent.rs#L84) — Venue or local risk rejected the child.<br>[`OmsChildOrderState::Expired`](src/state/order_intent.rs#L86) — Child expired.<br>[`OmsChildOrderState::Unknown`](src/state/order_intent.rs#L88) — State is uncertain after recovery/reconciliation.<br>[`OmsChildOrderState::is_terminal`](src/state/order_intent.rs#L93) — Returns true when the child no longer owns working leaves. |
| `struct` [`ExecutionInstruction`](src/state/order_intent.rs#L104) | Routing and venue-order instructions for one child. | [`ExecutionInstruction::route_id`](src/state/order_intent.rs#L106) — Execution route.<br>[`ExecutionInstruction::order_type`](src/state/order_intent.rs#L108) — Venue order type.<br>[`ExecutionInstruction::time_in_force`](src/state/order_intent.rs#L110) — Time in force.<br>[`ExecutionInstruction::limit_price`](src/state/order_intent.rs#L112) — Limit price, or zero when not applicable.<br>[`ExecutionInstruction::stop_price`](src/state/order_intent.rs#L114) — Stop price, or zero when not applicable.<br>[`ExecutionInstruction::display_qty`](src/state/order_intent.rs#L116) — Displayed quantity for synthetic/native reserve handling.<br>[`ExecutionInstruction::minimum_qty`](src/state/order_intent.rs#L118) — Minimum acceptable execution quantity.<br>[`ExecutionInstruction::post_only`](src/state/order_intent.rs#L120) — Do not permit the child to provide liquidity.<br>[`ExecutionInstruction::reduce_only`](src/state/order_intent.rs#L122) — Require the child to reduce existing exposure.<br>[`ExecutionInstruction::new`](src/state/order_intent.rs#L127) — Creates basic route/type/TIF/price instructions.<br>[`ExecutionInstruction::with_stop_price`](src/state/order_intent.rs#L147) — Sets stop price.<br>[`ExecutionInstruction::with_display_qty`](src/state/order_intent.rs#L153) — Sets displayed quantity.<br>[`ExecutionInstruction::with_minimum_qty`](src/state/order_intent.rs#L159) — Sets minimum execution quantity.<br>[`ExecutionInstruction::with_post_only`](src/state/order_intent.rs#L165) — Sets post-only behavior.<br>[`ExecutionInstruction::with_reduce_only`](src/state/order_intent.rs#L171) — Sets reduce-only behavior. |
| `struct` [`OrderIntent`](src/state/order_intent.rs#L180) | Immutable strategy intent and parent-level constraints. | [`OrderIntent::intent_id`](src/state/order_intent.rs#L182) — Strategy intent id.<br>[`OrderIntent::parent_id`](src/state/order_intent.rs#L184) — OMS parent id.<br>[`OrderIntent::account_id`](src/state/order_intent.rs#L186) — Account.<br>[`OrderIntent::strategy_id`](src/state/order_intent.rs#L188) — Strategy attribution.<br>[`OrderIntent::symbol`](src/state/order_intent.rs#L190) — Venue-native symbol.<br>[`OrderIntent::side`](src/state/order_intent.rs#L192) — Parent side.<br>[`OrderIntent::total_qty`](src/state/order_intent.rs#L194) — Parent target quantity.<br>[`OrderIntent::limit_price`](src/state/order_intent.rs#L196) — Parent price cap/floor; zero means host policy supplies it.<br>[`OrderIntent::max_child_qty`](src/state/order_intent.rs#L198) — Maximum quantity allocated to one child.<br>[`OrderIntent::max_open_children`](src/state/order_intent.rs#L200) — Maximum simultaneous non-terminal children.<br>[`OrderIntent::participation_target_bps`](src/state/order_intent.rs#L202) — Maximum participation target in basis points; zero disables the field.<br>[`OrderIntent::start_ns`](src/state/order_intent.rs#L204) — Earliest child release timestamp.<br>[`OrderIntent::end_ns`](src/state/order_intent.rs#L206) — Latest child release timestamp; zero means no lifecycle deadline.<br>[`OrderIntent::created_ns`](src/state/order_intent.rs#L208) — Intent creation timestamp.<br>[`OrderIntent::new`](src/state/order_intent.rs#L214) — Creates a constrained order intent. |
| `struct` [`OmsChildOrder`](src/state/order_intent.rs#L276) | OMS child order with replacement lineage and aggregate fill state. | [`OmsChildOrder::child_id`](src/state/order_intent.rs#L278) — Child id.<br>[`OmsChildOrder::parent_id`](src/state/order_intent.rs#L280) — Owning parent id.<br>[`OmsChildOrder::client_order_id`](src/state/order_intent.rs#L282) — Current client order id.<br>[`OmsChildOrder::replaces_child_id`](src/state/order_intent.rs#L284) — Child this order replaces, when any.<br>[`OmsChildOrder::replaced_by_child_id`](src/state/order_intent.rs#L286) — Child that superseded this order, when any.<br>[`OmsChildOrder::instruction`](src/state/order_intent.rs#L288) — Routing/order instructions.<br>[`OmsChildOrder::order_qty`](src/state/order_intent.rs#L290) — Allocated quantity.<br>[`OmsChildOrder::cumulative_qty`](src/state/order_intent.rs#L292) — Cumulative fill quantity.<br>[`OmsChildOrder::leaves_qty`](src/state/order_intent.rs#L294) — Remaining working quantity.<br>[`OmsChildOrder::fill_notional`](src/state/order_intent.rs#L296) — Exact cumulative fill notional.<br>[`OmsChildOrder::average_fill_price`](src/state/order_intent.rs#L298) — Derived average fill price.<br>[`OmsChildOrder::state`](src/state/order_intent.rs#L300) — Lifecycle state.<br>[`OmsChildOrder::last_sequence`](src/state/order_intent.rs#L302) — Last mutation sequence.<br>[`OmsChildOrder::updated_ns`](src/state/order_intent.rs#L304) — Last update timestamp. |
| `struct` [`OrderIntentSnapshot`](src/state/order_intent.rs#L310) | Read-only parent aggregate snapshot. | [`OrderIntentSnapshot::intent`](src/state/order_intent.rs#L312) — Immutable intent.<br>[`OrderIntentSnapshot::state`](src/state/order_intent.rs#L314) — Parent lifecycle state.<br>[`OrderIntentSnapshot::filled_qty`](src/state/order_intent.rs#L316) — Aggregate child-filled quantity.<br>[`OrderIntentSnapshot::leaves_qty`](src/state/order_intent.rs#L318) — Parent target leaves.<br>[`OrderIntentSnapshot::working_qty`](src/state/order_intent.rs#L320) — Quantity currently owned by working children.<br>[`OrderIntentSnapshot::allocatable_qty`](src/state/order_intent.rs#L322) — Quantity available for a new child.<br>[`OrderIntentSnapshot::fill_notional`](src/state/order_intent.rs#L324) — Exact aggregate child-fill notional.<br>[`OrderIntentSnapshot::average_fill_price`](src/state/order_intent.rs#L326) — Derived parent average fill price.<br>[`OrderIntentSnapshot::child_count`](src/state/order_intent.rs#L328) — Total child records.<br>[`OrderIntentSnapshot::open_child_count`](src/state/order_intent.rs#L330) — Non-terminal child count.<br>[`OrderIntentSnapshot::last_sequence`](src/state/order_intent.rs#L332) — Last mutation sequence.<br>[`OrderIntentSnapshot::updated_ns`](src/state/order_intent.rs#L334) — Last update timestamp. |
| `enum` [`OrderIntentError`](src/state/order_intent.rs#L340) | Parent/child lifecycle validation and capacity error. | [`OrderIntentError::MissingId`](src/state/order_intent.rs#L342) — Required intent, parent, child, or client id is empty.<br>[`OrderIntentError::InvalidQuantity`](src/state/order_intent.rs#L344) — Quantity is invalid or exceeds parent/child constraints.<br>[`OrderIntentError::InvalidOpenChildLimit`](src/state/order_intent.rs#L346) — Maximum open child count is zero.<br>[`OrderIntentError::InvalidParticipation`](src/state/order_intent.rs#L348) — Participation target exceeds 100 percent.<br>[`OrderIntentError::InvalidTimeWindow`](src/state/order_intent.rs#L350) — Start/end timestamps are invalid.<br>[`OrderIntentError::SequenceRegression`](src/state/order_intent.rs#L352) — Mutation sequence is zero or did not advance.<br>[`OrderIntentError::InvalidTransition`](src/state/order_intent.rs#L354) — Lifecycle transition is invalid from the current state.<br>[`OrderIntentError::DuplicateChild`](src/state/order_intent.rs#L356) — Child id or client order id already exists.<br>[`OrderIntentError::ChildNotFound`](src/state/order_intent.rs#L358) — Child id or client order id is unknown.<br>[`OrderIntentError::ChildCapacityExceeded`](src/state/order_intent.rs#L360) — Configured child-record capacity is exhausted.<br>[`OrderIntentError::OpenChildLimitExceeded`](src/state/order_intent.rs#L362) — Parent has reached its simultaneous open-child limit.<br>[`OrderIntentError::InvalidExecutionProgress`](src/state/order_intent.rs#L364) — Execution report cumulative quantity regressed or exceeded allocation.<br>[`OrderIntentError::CancelBufferFull`](src/state/order_intent.rs#L366) — Caller-owned cancel output is too small; no state changed.<br>[`OrderIntentError::InvalidSnapshot`](src/state/order_intent.rs#L368) — Recovery snapshot is inconsistent or exceeds capacity. |
| `struct` [`OmsChildCancelTarget`](src/state/order_intent.rs#L401) | Child cancellation target selected by parent cancel-tree processing. | [`OmsChildCancelTarget::child_id`](src/state/order_intent.rs#L403) — Child id.<br>[`OmsChildCancelTarget::client_order_id`](src/state/order_intent.rs#L405) — Current client order id.<br>[`OmsChildCancelTarget::route_id`](src/state/order_intent.rs#L407) — Route for cancel dispatch.<br>[`OmsChildCancelTarget::leaves_qty`](src/state/order_intent.rs#L409) — Remaining quantity at selection time. |
| `struct` [`OmsChildCancelBuffer`](src/state/order_intent.rs#L414) | Caller-owned bounded cancel-tree output. | [`OmsChildCancelBuffer::with_capacity`](src/state/order_intent.rs#L421) — Creates an empty bounded target buffer.<br>[`OmsChildCancelBuffer::clear`](src/state/order_intent.rs#L429) — Clears targets without releasing allocation.<br>[`OmsChildCancelBuffer::as_slice`](src/state/order_intent.rs#L434) — Returns selected targets. |
| `struct` [`OrderIntentRecoverySnapshot`](src/state/order_intent.rs#L442) | Recovery payload for one complete parent/child tree. | [`OrderIntentRecoverySnapshot::parent`](src/state/order_intent.rs#L444) — Parent aggregate state.<br>[`OrderIntentRecoverySnapshot::children`](src/state/order_intent.rs#L446) — Child rows sorted by child id. |
| `struct` [`OrderIntentLifecycle`](src/state/order_intent.rs#L451) | Bounded single-owner OMS parent/child lifecycle. | [`OrderIntentLifecycle::new`](src/state/order_intent.rs#L467) — Creates a pending lifecycle with pre-sized child indexes.<br>[`OrderIntentLifecycle::activate`](src/state/order_intent.rs#L488) — Activates a pending or reconciled recovering parent.<br>[`OrderIntentLifecycle::pause`](src/state/order_intent.rs#L502) — Pauses new child release while preserving existing child management.<br>[`OrderIntentLifecycle::resume`](src/state/order_intent.rs#L513) — Resumes child release after host risk/reconciliation approval.<br>[`OrderIntentLifecycle::reject`](src/state/order_intent.rs#L524) — Marks an unactivated intent rejected.<br>[`OrderIntentLifecycle::fail`](src/state/order_intent.rs#L535) — Marks uncertain lifecycle state failed and blocks further child release.<br>[`OrderIntentLifecycle::plan_child`](src/state/order_intent.rs#L550) — Public method `plan_child`.<br>[`OrderIntentLifecycle::replace_child`](src/state/order_intent.rs#L587) — Public method `replace_child`.<br>[`OrderIntentLifecycle::mark_submitted`](src/state/order_intent.rs#L640) — Marks a planned child submitted to the existing execution engine.<br>[`OrderIntentLifecycle::apply_execution_event`](src/state/order_intent.rs#L656) — Folds one canonical execution report into child and parent aggregates.<br>[`OrderIntentLifecycle::request_cancel_tree`](src/state/order_intent.rs#L750) — Selects every non-terminal child for cancellation atomically.<br>[`OrderIntentLifecycle::snapshot`](src/state/order_intent.rs#L821) — Returns parent aggregate state.<br>[`OrderIntentLifecycle::child`](src/state/order_intent.rs#L848) — Returns one child by id.<br>[`OrderIntentLifecycle::recovery_snapshot`](src/state/order_intent.rs#L853) — Captures a deterministic recovery snapshot.<br>[`OrderIntentLifecycle::restore`](src/state/order_intent.rs#L863) — Restores a tree in Recovering state for host reconciliation. |
### [`src/state/position_ledger.rs`](src/state/position_ledger.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`LEDGER_CURRENCY_CAPACITY`](src/state/position_ledger.rs#L22) | Maximum bytes stored in a settlement or reporting currency code. | No public members. |
| `const` [`LEDGER_ADJUSTMENT_ID_CAPACITY`](src/state/position_ledger.rs#L24) | Maximum bytes stored in a ledger adjustment identifier. | No public members. |
| `const` [`POSITION_LEDGER_CHECKPOINT_VERSION`](src/state/position_ledger.rs#L26) | Current binary position-ledger checkpoint schema. | No public members. |
| `type` [`LedgerCurrency`](src/state/position_ledger.rs#L34) | Settlement or reporting currency identifier, such as USD or USDT. | No public members. |
| `type` [`LedgerAdjustmentId`](src/state/position_ledger.rs#L36) | Stable identifier for a manual, corporate-action, or correction mutation. | No public members. |
| `struct` [`ProductionPositionKey`](src/state/position_ledger.rs#L41) | Position ownership and valuation key. | [`ProductionPositionKey::account_id`](src/state/position_ledger.rs#L43) — Trading account.<br>[`ProductionPositionKey::strategy_id`](src/state/position_ledger.rs#L45) — Strategy attribution.<br>[`ProductionPositionKey::symbol`](src/state/position_ledger.rs#L47) — Venue-native symbol.<br>[`ProductionPositionKey::currency`](src/state/position_ledger.rs#L49) — Settlement/reporting currency for all money fields.<br>[`ProductionPositionKey::new`](src/state/position_ledger.rs#L54) — Creates a position key. |
| `struct` [`LedgerExecutionIdentity`](src/state/position_ledger.rs#L72) | Provider/session-scoped execution identity used for fill deduplication. | [`LedgerExecutionIdentity::route_id`](src/state/position_ledger.rs#L74) — Execution route/session namespace.<br>[`LedgerExecutionIdentity::account_id`](src/state/position_ledger.rs#L76) — Trading account namespace.<br>[`LedgerExecutionIdentity::symbol`](src/state/position_ledger.rs#L78) — Venue-native symbol namespace.<br>[`LedgerExecutionIdentity::execution_id`](src/state/position_ledger.rs#L80) — Provider execution id.<br>[`LedgerExecutionIdentity::from_fill`](src/state/position_ledger.rs#L85) — Creates a scoped execution identity from a ledger fill. |
| `struct` [`LedgerScopedAdjustmentId`](src/state/position_ledger.rs#L98) | Position-scoped adjustment identity used for adjustment deduplication. | [`LedgerScopedAdjustmentId::key`](src/state/position_ledger.rs#L100) — Position key receiving the adjustment.<br>[`LedgerScopedAdjustmentId::adjustment_id`](src/state/position_ledger.rs#L102) — Host adjustment id. |
| `struct` [`LedgerFxRate`](src/state/position_ledger.rs#L107) | Positive rational conversion from local money units to base money units. | [`LedgerFxRate::new`](src/state/position_ledger.rs#L118) — Creates a positive rational FX rate.<br>[`LedgerFxRate::numerator`](src/state/position_ledger.rs#L129) — Returns the rate numerator.<br>[`LedgerFxRate::denominator`](src/state/position_ledger.rs#L134) — Returns the rate denominator.<br>[`LedgerFxRate::convert`](src/state/position_ledger.rs#L139) — Converts local money units to base money units with truncation toward zero. |
| `struct` [`LedgerFill`](src/state/position_ledger.rs#L147) | Validated canonical fill consumed by [ProductionPositionLedger]. | [`LedgerFill::sequence`](src/state/position_ledger.rs#L149) — Globally ordered host/WAL mutation sequence.<br>[`LedgerFill::execution_id`](src/state/position_ledger.rs#L151) — Venue execution id used for duplicate suppression.<br>[`LedgerFill::client_order_id`](src/state/position_ledger.rs#L153) — Current client order id.<br>[`LedgerFill::venue_order_id`](src/state/position_ledger.rs#L155) — Venue order id when known.<br>[`LedgerFill::route_id`](src/state/position_ledger.rs#L157) — Route producing the fill.<br>[`LedgerFill::key`](src/state/position_ledger.rs#L159) — Position key.<br>[`LedgerFill::side`](src/state/position_ledger.rs#L161) — Fill side.<br>[`LedgerFill::quantity`](src/state/position_ledger.rs#L163) — Positive last-fill quantity.<br>[`LedgerFill::price`](src/state/position_ledger.rs#L165) — Positive last-fill price in normalized ticks/money units.<br>[`LedgerFill::contract_multiplier`](src/state/position_ledger.rs#L167) — Positive contract multiplier; use 1 for spot/equity units.<br>[`LedgerFill::commission`](src/state/position_ledger.rs#L169) — Non-negative commission in the key currency.<br>[`LedgerFill::fees`](src/state/position_ledger.rs#L171) — Non-negative exchange, clearing, regulatory, and other fees.<br>[`LedgerFill::ts_exchange_ns`](src/state/position_ledger.rs#L173) — Exchange timestamp when available.<br>[`LedgerFill::ts_recv_ns`](src/state/position_ledger.rs#L175) — Local receive timestamp.<br>[`LedgerFill::from_execution_event`](src/state/position_ledger.rs#L186) — Maps a trade execution event into a ledger fill with host attribution. |
| `struct` [`LedgerFillAttribution`](src/state/position_ledger.rs#L248) | Fill attribution retained in the bounded recent-mutation window. | [`LedgerFillAttribution::sequence`](src/state/position_ledger.rs#L250) — Host/WAL sequence.<br>[`LedgerFillAttribution::execution_id`](src/state/position_ledger.rs#L252) — Venue execution identity.<br>[`LedgerFillAttribution::client_order_id`](src/state/position_ledger.rs#L254) — Current client order identity.<br>[`LedgerFillAttribution::venue_order_id`](src/state/position_ledger.rs#L256) — Venue order identity.<br>[`LedgerFillAttribution::route_id`](src/state/position_ledger.rs#L258) — Execution route.<br>[`LedgerFillAttribution::key`](src/state/position_ledger.rs#L260) — Position key.<br>[`LedgerFillAttribution::side`](src/state/position_ledger.rs#L262) — Fill side.<br>[`LedgerFillAttribution::quantity`](src/state/position_ledger.rs#L264) — Fill quantity.<br>[`LedgerFillAttribution::price`](src/state/position_ledger.rs#L266) — Fill price.<br>[`LedgerFillAttribution::realized_pnl_delta`](src/state/position_ledger.rs#L268) — Gross realized PnL produced by this fill.<br>[`LedgerFillAttribution::commission`](src/state/position_ledger.rs#L270) — Commission charged by this fill.<br>[`LedgerFillAttribution::fees`](src/state/position_ledger.rs#L272) — Other fees charged by this fill.<br>[`LedgerFillAttribution::ts_recv_ns`](src/state/position_ledger.rs#L274) — Local receive timestamp. |
| `enum` [`LedgerAdjustmentKind`](src/state/position_ledger.rs#L281) | Auditable non-fill mutation kind. | [`LedgerAdjustmentKind::OpeningBalance`](src/state/position_ledger.rs#L283) — Opening balance imported from an authoritative source.<br>[`LedgerAdjustmentKind::TradeCorrection`](src/state/position_ledger.rs#L285) — Broker/venue trade correction or bust effect.<br>[`LedgerAdjustmentKind::CorporateAction`](src/state/position_ledger.rs#L287) — Corporate action such as split, merger, or distribution.<br>[`LedgerAdjustmentKind::Manual`](src/state/position_ledger.rs#L289) — Explicitly authorized manual adjustment.<br>[`LedgerAdjustmentKind::Cash`](src/state/position_ledger.rs#L291) — Cash-only dividend, funding, interest, or settlement adjustment. |
| `struct` [`LedgerAdjustment`](src/state/position_ledger.rs#L297) | Explicit position/PnL adjustment supplied by an authorized host path. | [`LedgerAdjustment::sequence`](src/state/position_ledger.rs#L299) — Globally ordered host/WAL mutation sequence.<br>[`LedgerAdjustment::adjustment_id`](src/state/position_ledger.rs#L301) — Stable adjustment id used for duplicate suppression.<br>[`LedgerAdjustment::kind`](src/state/position_ledger.rs#L303) — Adjustment classification.<br>[`LedgerAdjustment::key`](src/state/position_ledger.rs#L305) — Position key.<br>[`LedgerAdjustment::quantity_delta`](src/state/position_ledger.rs#L307) — Signed quantity delta.<br>[`LedgerAdjustment::average_price_override`](src/state/position_ledger.rs#L309) — Optional positive average-price replacement after quantity adjustment.<br>[`LedgerAdjustment::realized_pnl_delta`](src/state/position_ledger.rs#L311) — Gross realized PnL delta.<br>[`LedgerAdjustment::commission_delta`](src/state/position_ledger.rs#L313) — Commission delta; negative values permit audited corrections.<br>[`LedgerAdjustment::fee_delta`](src/state/position_ledger.rs#L315) — Fee delta; negative values permit audited corrections.<br>[`LedgerAdjustment::cash_delta`](src/state/position_ledger.rs#L317) — Cash-balance delta in key currency.<br>[`LedgerAdjustment::contract_multiplier_override`](src/state/position_ledger.rs#L319) — Positive multiplier replacement, or zero to retain current value.<br>[`LedgerAdjustment::timestamp_ns`](src/state/position_ledger.rs#L321) — Host timestamp.<br>[`LedgerAdjustment::new`](src/state/position_ledger.rs#L326) — Creates a zero-delta adjustment for explicit builder configuration.<br>[`LedgerAdjustment::with_position`](src/state/position_ledger.rs#L350) — Sets signed quantity delta and optional resulting average price.<br>[`LedgerAdjustment::with_realized_pnl`](src/state/position_ledger.rs#L361) — Sets gross realized PnL delta.<br>[`LedgerAdjustment::with_costs`](src/state/position_ledger.rs#L367) — Sets commission and other-fee deltas.<br>[`LedgerAdjustment::with_cash`](src/state/position_ledger.rs#L374) — Sets cash-balance delta.<br>[`LedgerAdjustment::with_contract_multiplier`](src/state/position_ledger.rs#L380) — Sets a positive resulting contract multiplier. |
| `struct` [`LedgerMark`](src/state/position_ledger.rs#L389) | Position mark used for unrealized PnL. | [`LedgerMark::sequence`](src/state/position_ledger.rs#L391) — Globally ordered host/WAL mutation sequence.<br>[`LedgerMark::key`](src/state/position_ledger.rs#L393) — Position key.<br>[`LedgerMark::price`](src/state/position_ledger.rs#L395) — Positive mark price.<br>[`LedgerMark::timestamp_ns`](src/state/position_ledger.rs#L397) — Mark timestamp.<br>[`LedgerMark::new`](src/state/position_ledger.rs#L402) — Creates a mark-to-market mutation. |
| `struct` [`ProductionPosition`](src/state/position_ledger.rs#L420) | Authoritative local position/PnL state in one settlement currency. | [`ProductionPosition::net_qty`](src/state/position_ledger.rs#L422) — Net signed quantity.<br>[`ProductionPosition::buy_qty`](src/state/position_ledger.rs#L424) — Cumulative bought quantity.<br>[`ProductionPosition::sell_qty`](src/state/position_ledger.rs#L426) — Cumulative sold quantity.<br>[`ProductionPosition::average_price`](src/state/position_ledger.rs#L428) — Average cost of the open net position.<br>[`ProductionPosition::open_cost`](src/state/position_ledger.rs#L430) — Exact absolute normalized cost basis of the open position.<br>[`ProductionPosition::mark_price`](src/state/position_ledger.rs#L432) — Last mark price, or zero when unavailable.<br>[`ProductionPosition::contract_multiplier`](src/state/position_ledger.rs#L434) — Positive contract multiplier.<br>[`ProductionPosition::realized_pnl`](src/state/position_ledger.rs#L436) — Gross realized PnL before commission and fees.<br>[`ProductionPosition::unrealized_pnl`](src/state/position_ledger.rs#L438) — Mark-to-market unrealized PnL.<br>[`ProductionPosition::commissions`](src/state/position_ledger.rs#L440) — Cumulative commissions.<br>[`ProductionPosition::fees`](src/state/position_ledger.rs#L442) — Cumulative non-commission fees.<br>[`ProductionPosition::cash_balance`](src/state/position_ledger.rs#L444) — Cash adjustments such as dividends, funding, or interest.<br>[`ProductionPosition::gross_traded_notional`](src/state/position_ledger.rs#L446) — Cumulative gross traded notional.<br>[`ProductionPosition::last_sequence`](src/state/position_ledger.rs#L448) — Last applied global ledger sequence.<br>[`ProductionPosition::updated_ns`](src/state/position_ledger.rs#L450) — Last fill/adjustment/mark timestamp.<br>[`ProductionPosition::open_notional`](src/state/position_ledger.rs#L455) — Returns absolute open notional at average cost.<br>[`ProductionPosition::net_realized_pnl`](src/state/position_ledger.rs#L460) — Returns realized PnL net of commissions and fees, including cash adjustments.<br>[`ProductionPosition::total_pnl`](src/state/position_ledger.rs#L468) — Returns current total PnL in local currency.<br>[`ProductionPosition::total_pnl_in_base`](src/state/position_ledger.rs#L473) — Returns current total PnL converted through a caller-supplied FX rate. |
| `struct` [`ProductionPositionLedgerConfig`](src/state/position_ledger.rs#L481) | Bounded ledger sizing and duplicate-retention configuration. | [`ProductionPositionLedgerConfig::position_capacity`](src/state/position_ledger.rs#L483) — Maximum distinct position keys.<br>[`ProductionPositionLedgerConfig::mutation_identity_capacity`](src/state/position_ledger.rs#L485) — Maximum fill/adjustment identities retained for session deduplication.<br>[`ProductionPositionLedgerConfig::attribution_capacity`](src/state/position_ledger.rs#L487) — Number of recent fill attribution records retained for inspection.<br>[`ProductionPositionLedgerConfig::new`](src/state/position_ledger.rs#L492) — Creates explicit bounded ledger configuration. |
| `enum` [`LedgerApplyStatus`](src/state/position_ledger.rs#L520) | Result classification for one ledger mutation. | [`LedgerApplyStatus::Applied`](src/state/position_ledger.rs#L522) — Mutation changed authoritative state.<br>[`LedgerApplyStatus::Duplicate`](src/state/position_ledger.rs#L524) — Mutation id was already retained and state was not changed. |
| `struct` [`LedgerApplyResult`](src/state/position_ledger.rs#L530) | Explainable result of applying one fill or adjustment. | [`LedgerApplyResult::status`](src/state/position_ledger.rs#L532) — Apply/duplicate classification.<br>[`LedgerApplyResult::key`](src/state/position_ledger.rs#L534) — Position key.<br>[`LedgerApplyResult::sequence`](src/state/position_ledger.rs#L536) — Mutation sequence.<br>[`LedgerApplyResult::realized_pnl_delta`](src/state/position_ledger.rs#L538) — Gross realized PnL delta.<br>[`LedgerApplyResult::position`](src/state/position_ledger.rs#L540) — Position after the mutation, or unchanged position for a duplicate. |
| `enum` [`PositionLedgerError`](src/state/position_ledger.rs#L546) | Position-ledger validation, capacity, ordering, and persistence error. | [`PositionLedgerError::NotTradeEvent`](src/state/position_ledger.rs#L548) — Input execution event is not a trade.<br>[`PositionLedgerError::InvalidQuantity`](src/state/position_ledger.rs#L550) — Quantity is not positive where required.<br>[`PositionLedgerError::InvalidPrice`](src/state/position_ledger.rs#L552) — Price is not positive where required.<br>[`PositionLedgerError::InvalidContractMultiplier`](src/state/position_ledger.rs#L554) — Contract multiplier is not positive where required.<br>[`PositionLedgerError::InvalidCosts`](src/state/position_ledger.rs#L556) — Commission or fee input is invalid.<br>[`PositionLedgerError::MissingCurrency`](src/state/position_ledger.rs#L558) — Currency identifier is empty.<br>[`PositionLedgerError::MissingMutationId`](src/state/position_ledger.rs#L560) — Fill or adjustment id is empty.<br>[`PositionLedgerError::InvalidSequence`](src/state/position_ledger.rs#L562) — Mutation sequence is zero.<br>[`PositionLedgerError::SequenceRegression`](src/state/position_ledger.rs#L564) — Mutation sequence did not advance the authoritative ledger.<br>[`PositionLedgerError::PositionCapacityExceeded`](src/state/position_ledger.rs#L571) — Position-key capacity is exhausted.<br>[`PositionLedgerError::MutationIdentityCapacityExceeded`](src/state/position_ledger.rs#L573) — Mutation-identity capacity is exhausted; applying would lose idempotency.<br>[`PositionLedgerError::PositionNotFound`](src/state/position_ledger.rs#L575) — Requested position key does not exist.<br>[`PositionLedgerError::ContractMultiplierMismatch`](src/state/position_ledger.rs#L577) — Existing position uses a different contract multiplier.<br>[`PositionLedgerError::AdjustmentPriceRequired`](src/state/position_ledger.rs#L579) — Adjustment would cross through zero without an average-price override.<br>[`PositionLedgerError::NegativeAccumulatedCosts`](src/state/position_ledger.rs#L581) — Adjustment would make accumulated commission or fees negative.<br>[`PositionLedgerError::InvalidFxRate`](src/state/position_ledger.rs#L583) — FX numerator or denominator is not positive.<br>[`PositionLedgerError::InvalidCheckpoint`](src/state/position_ledger.rs#L585) — Checkpoint schema, checksum, or payload is invalid.<br>[`PositionLedgerError::CheckpointCapacityExceeded`](src/state/position_ledger.rs#L587) — Requested checkpoint does not match ledger capacity constraints.<br>[`PositionLedgerError::ReconciliationBufferFull`](src/state/position_ledger.rs#L589) — Caller-owned reconciliation output is full.<br>[`PositionLedgerError::Io`](src/state/position_ledger.rs#L591) — File-backed checkpoint I/O failed. |
| `struct` [`ProductionPositionLedger`](src/state/position_ledger.rs#L642) | Bounded authoritative average-cost position and PnL ledger. | [`ProductionPositionLedger::new`](src/state/position_ledger.rs#L653) — Creates an empty ledger with pre-sized bounded state.<br>[`ProductionPositionLedger::config`](src/state/position_ledger.rs#L665) — Returns ledger sizing configuration.<br>[`ProductionPositionLedger::last_sequence`](src/state/position_ledger.rs#L670) — Returns the last applied authoritative mutation sequence.<br>[`ProductionPositionLedger::position_count`](src/state/position_ledger.rs#L675) — Returns distinct position count.<br>[`ProductionPositionLedger::position`](src/state/position_ledger.rs#L680) — Returns one position snapshot.<br>[`ProductionPositionLedger::positions`](src/state/position_ledger.rs#L685) — Returns all positions in unspecified map order.<br>[`ProductionPositionLedger::recent_attributions`](src/state/position_ledger.rs#L692) — Returns retained recent fill attribution in oldest-to-newest order.<br>[`ProductionPositionLedger::apply_fill`](src/state/position_ledger.rs#L702) — Applies a validated fill using average-cost realization.<br>[`ProductionPositionLedger::apply_adjustment`](src/state/position_ledger.rs#L772) — Applies an authorized manual/corporate-action/correction mutation.<br>[`ProductionPositionLedger::apply_mark`](src/state/position_ledger.rs#L866) — Applies a mark and recomputes unrealized PnL.<br>[`ProductionPositionLedger::checkpoint`](src/state/position_ledger.rs#L1132) — Captures deterministic position, duplicate, and attribution state.<br>[`ProductionPositionLedger::restore`](src/state/position_ledger.rs#L1167) — Restores an authoritative ledger after validating the entire checkpoint. |
| `enum` [`LedgerCheckpointIdentity`](src/state/position_ledger.rs#L1045) | Persisted recent mutation identity used by checkpoint recovery. | [`LedgerCheckpointIdentity::Fill`](src/state/position_ledger.rs#L1047) — Route/account/symbol-scoped venue execution/fill id.<br>[`LedgerCheckpointIdentity::Adjustment`](src/state/position_ledger.rs#L1049) — Position-scoped manual/corporate-action/correction id. |
| `struct` [`LedgerCheckpointPosition`](src/state/position_ledger.rs#L1073) | Position row stored in a ledger checkpoint. | [`LedgerCheckpointPosition::key`](src/state/position_ledger.rs#L1075) — Position key.<br>[`LedgerCheckpointPosition::position`](src/state/position_ledger.rs#L1077) — Authoritative position state. |
| `struct` [`PositionLedgerCheckpoint`](src/state/position_ledger.rs#L1083) | Versioned, checksummed position-ledger checkpoint. | [`PositionLedgerCheckpoint::schema_version`](src/state/position_ledger.rs#L1085) — Binary schema version.<br>[`PositionLedgerCheckpoint::checkpoint_id`](src/state/position_ledger.rs#L1087) — Caller-assigned checkpoint id.<br>[`PositionLedgerCheckpoint::created_ns`](src/state/position_ledger.rs#L1089) — Checkpoint creation timestamp.<br>[`PositionLedgerCheckpoint::last_sequence`](src/state/position_ledger.rs#L1091) — Last fully applied global mutation sequence.<br>[`PositionLedgerCheckpoint::positions`](src/state/position_ledger.rs#L1093) — Deterministically ordered position rows.<br>[`PositionLedgerCheckpoint::mutation_identities`](src/state/position_ledger.rs#L1095) — Oldest-to-newest retained duplicate identities.<br>[`PositionLedgerCheckpoint::recent_attributions`](src/state/position_ledger.rs#L1097) — Oldest-to-newest retained fill attribution.<br>[`PositionLedgerCheckpoint::checksum`](src/state/position_ledger.rs#L1099) — FNV-1a checksum over the canonical payload.<br>[`PositionLedgerCheckpoint::refresh_checksum`](src/state/position_ledger.rs#L1104) — Recomputes and stores the checkpoint checksum.<br>[`PositionLedgerCheckpoint::validate`](src/state/position_ledger.rs#L1109) — Returns true when schema and checksum are valid.<br>[`PositionLedgerCheckpoint::encode`](src/state/position_ledger.rs#L1115) — Encodes the checkpoint into a deterministic binary payload.<br>[`PositionLedgerCheckpoint::decode`](src/state/position_ledger.rs#L1125) — Decodes and validates a deterministic binary checkpoint payload. |
| `struct` [`PositionLedgerCheckpointConfig`](src/state/position_ledger.rs#L1255) | File-backed checkpoint-store configuration. | [`PositionLedgerCheckpointConfig::new`](src/state/position_ledger.rs#L1264) — Creates conservative file-store configuration rooted at root.<br>[`PositionLedgerCheckpointConfig::with_sync_on_save`](src/state/position_ledger.rs#L1274) — Sets whether file and parent directory are synced before success.<br>[`PositionLedgerCheckpointConfig::with_max_retained`](src/state/position_ledger.rs#L1280) — Sets maximum retained checkpoints.<br>[`PositionLedgerCheckpointConfig::with_max_checkpoint_bytes`](src/state/position_ledger.rs#L1286) — Sets maximum accepted encoded checkpoint bytes.<br>[`PositionLedgerCheckpointConfig::root`](src/state/position_ledger.rs#L1292) — Returns checkpoint root.<br>[`PositionLedgerCheckpointConfig::sync_on_save`](src/state/position_ledger.rs#L1297) — Returns whether durable sync is enabled.<br>[`PositionLedgerCheckpointConfig::max_retained`](src/state/position_ledger.rs#L1302) — Returns retained checkpoint limit.<br>[`PositionLedgerCheckpointConfig::max_checkpoint_bytes`](src/state/position_ledger.rs#L1307) — Returns maximum encoded checkpoint bytes. |
| `struct` [`PositionLedgerCheckpointManifest`](src/state/position_ledger.rs#L1315) | Installed checkpoint file metadata. | [`PositionLedgerCheckpointManifest::checkpoint_id`](src/state/position_ledger.rs#L1317) — Checkpoint id.<br>[`PositionLedgerCheckpointManifest::last_sequence`](src/state/position_ledger.rs#L1319) — Last covered ledger sequence.<br>[`PositionLedgerCheckpointManifest::created_ns`](src/state/position_ledger.rs#L1321) — Checkpoint creation timestamp.<br>[`PositionLedgerCheckpointManifest::path`](src/state/position_ledger.rs#L1323) — Installed path.<br>[`PositionLedgerCheckpointManifest::bytes`](src/state/position_ledger.rs#L1325) — Encoded byte count.<br>[`PositionLedgerCheckpointManifest::checksum`](src/state/position_ledger.rs#L1327) — Payload checksum. |
| `trait` [`PositionLedgerCheckpointStore`](src/state/position_ledger.rs#L1331) | Replaceable checkpoint-store contract. | [`PositionLedgerCheckpointStore::save`](src/state/position_ledger.rs#L1333) — Saves one validated checkpoint.<br>[`PositionLedgerCheckpointStore::load_latest`](src/state/position_ledger.rs#L1339) — Loads the latest valid checkpoint.<br>[`PositionLedgerCheckpointStore::list`](src/state/position_ledger.rs#L1342) — Lists valid installed checkpoint manifests in id order.<br>[`PositionLedgerCheckpointStore::prune`](src/state/position_ledger.rs#L1345) — Prunes oldest checkpoints according to configured retention. |
| `struct` [`FilePositionLedgerCheckpointStore`](src/state/position_ledger.rs#L1350) | Atomic file-backed production position-ledger checkpoint store. | [`FilePositionLedgerCheckpointStore::open`](src/state/position_ledger.rs#L1360) — Opens or creates a checkpoint directory.<br>[`FilePositionLedgerCheckpointStore::config`](src/state/position_ledger.rs#L1366) — Returns store configuration. |
| `struct` [`ExternalPositionSnapshot`](src/state/position_ledger.rs#L1820) | Authoritative broker, clearing, venue, or drop-copy position snapshot. | [`ExternalPositionSnapshot::key`](src/state/position_ledger.rs#L1822) — Position key.<br>[`ExternalPositionSnapshot::net_qty`](src/state/position_ledger.rs#L1824) — Signed net quantity.<br>[`ExternalPositionSnapshot::average_price`](src/state/position_ledger.rs#L1826) — Average open price.<br>[`ExternalPositionSnapshot::contract_multiplier`](src/state/position_ledger.rs#L1828) — Positive contract multiplier.<br>[`ExternalPositionSnapshot::realized_pnl`](src/state/position_ledger.rs#L1830) — Gross realized PnL when supplied by the source.<br>[`ExternalPositionSnapshot::commissions`](src/state/position_ledger.rs#L1832) — Cumulative commissions when supplied by the source.<br>[`ExternalPositionSnapshot::fees`](src/state/position_ledger.rs#L1834) — Cumulative other fees when supplied by the source.<br>[`ExternalPositionSnapshot::as_of_ns`](src/state/position_ledger.rs#L1836) — Source as-of timestamp.<br>[`ExternalPositionSnapshot::new`](src/state/position_ledger.rs#L1841) — Creates an external position with zero reported PnL and costs.<br>[`ExternalPositionSnapshot::with_financials`](src/state/position_ledger.rs#L1861) — Sets externally reported realized PnL, commission, and other fees. |
| `struct` [`PositionReconciliationTolerance`](src/state/position_ledger.rs#L1877) | Absolute comparison tolerances for external position reconciliation. | [`PositionReconciliationTolerance::average_price`](src/state/position_ledger.rs#L1879) — Allowed average-price difference.<br>[`PositionReconciliationTolerance::realized_pnl`](src/state/position_ledger.rs#L1881) — Allowed realized-PnL difference.<br>[`PositionReconciliationTolerance::commissions`](src/state/position_ledger.rs#L1883) — Allowed commission difference.<br>[`PositionReconciliationTolerance::fees`](src/state/position_ledger.rs#L1885) — Allowed fee difference.<br>[`PositionReconciliationTolerance::new`](src/state/position_ledger.rs#L1890) — Creates explicit absolute comparison tolerances. |
| `struct` [`PositionReconciliationIssueFlags`](src/state/position_ledger.rs#L1907) | Compact reconciliation issue bitset. | [`PositionReconciliationIssueFlags::LOCAL_ONLY`](src/state/position_ledger.rs#L1911) — Local position has no external counterpart.<br>[`PositionReconciliationIssueFlags::EXTERNAL_ONLY`](src/state/position_ledger.rs#L1913) — External position has no local counterpart.<br>[`PositionReconciliationIssueFlags::NET_QUANTITY`](src/state/position_ledger.rs#L1915) — Signed net quantity differs.<br>[`PositionReconciliationIssueFlags::AVERAGE_PRICE`](src/state/position_ledger.rs#L1917) — Average open price differs beyond tolerance.<br>[`PositionReconciliationIssueFlags::CONTRACT_MULTIPLIER`](src/state/position_ledger.rs#L1919) — Contract multiplier differs.<br>[`PositionReconciliationIssueFlags::REALIZED_PNL`](src/state/position_ledger.rs#L1921) — Gross realized PnL differs beyond tolerance.<br>[`PositionReconciliationIssueFlags::COMMISSIONS`](src/state/position_ledger.rs#L1923) — Commission differs beyond tolerance.<br>[`PositionReconciliationIssueFlags::FEES`](src/state/position_ledger.rs#L1925) — Other fees differ beyond tolerance.<br>[`PositionReconciliationIssueFlags::DUPLICATE_EXTERNAL_KEY`](src/state/position_ledger.rs#L1927) — External input repeats a position key.<br>[`PositionReconciliationIssueFlags::empty`](src/state/position_ledger.rs#L1930) — Returns an empty issue set.<br>[`PositionReconciliationIssueFlags::bits`](src/state/position_ledger.rs#L1935) — Returns raw issue bits.<br>[`PositionReconciliationIssueFlags::is_empty`](src/state/position_ledger.rs#L1940) — Returns true when no issues are set.<br>[`PositionReconciliationIssueFlags::contains`](src/state/position_ledger.rs#L1945) — Returns true when every bit in other is present. |
| `struct` [`PositionReconciliationItem`](src/state/position_ledger.rs#L1957) | One local-to-external reconciliation comparison. | [`PositionReconciliationItem::key`](src/state/position_ledger.rs#L1959) — Compared key.<br>[`PositionReconciliationItem::local`](src/state/position_ledger.rs#L1961) — Local position when present.<br>[`PositionReconciliationItem::external`](src/state/position_ledger.rs#L1963) — External position when present.<br>[`PositionReconciliationItem::issues`](src/state/position_ledger.rs#L1965) — Compact issue classification. |
| `struct` [`PositionReconciliationBuffer`](src/state/position_ledger.rs#L1970) | Caller-owned bounded reconciliation output. | [`PositionReconciliationBuffer::with_capacity`](src/state/position_ledger.rs#L1977) — Creates an empty bounded output buffer.<br>[`PositionReconciliationBuffer::clear`](src/state/position_ledger.rs#L1985) — Clears rows without releasing allocation.<br>[`PositionReconciliationBuffer::as_slice`](src/state/position_ledger.rs#L1990) — Returns compared rows.<br>[`PositionReconciliationBuffer::capacity`](src/state/position_ledger.rs#L1995) — Returns configured maximum row count. |
| `struct` [`PositionReconciliationReport`](src/state/position_ledger.rs#L2011) | Aggregate position reconciliation result. | [`PositionReconciliationReport::compared`](src/state/position_ledger.rs#L2013) — Compared output rows, including explicit duplicate-source rows.<br>[`PositionReconciliationReport::matched`](src/state/position_ledger.rs#L2015) — Keys with no issue.<br>[`PositionReconciliationReport::mismatched`](src/state/position_ledger.rs#L2017) — Keys with one or more issues.<br>[`PositionReconciliationReport::local_only`](src/state/position_ledger.rs#L2019) — Local-only keys.<br>[`PositionReconciliationReport::external_only`](src/state/position_ledger.rs#L2021) — External-only keys.<br>[`PositionReconciliationReport::duplicate_external_keys`](src/state/position_ledger.rs#L2023) — Duplicate external input rows.<br>[`PositionReconciliationReport::external_as_of_ns`](src/state/position_ledger.rs#L2025) — Latest external as-of timestamp observed. |
| `function` [`reconcile_production_positions`](src/state/position_ledger.rs#L2038) | Reconciles local ledger state against external authoritative snapshots. | No public members. |
### [`src/state/reconciliation.rs`](src/state/reconciliation.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`OmsReconciliationSource`](src/state/reconciliation.rs#L24) | Evidence source participating in one OMS reconciliation cycle. | [`OmsReconciliationSource::LocalOms`](src/state/reconciliation.rs#L26) — Current single-owner OMS state.<br>[`OmsReconciliationSource::WalReplay`](src/state/reconciliation.rs#L28) — State reconstructed from ordered WAL replay.<br>[`OmsReconciliationSource::Checkpoint`](src/state/reconciliation.rs#L30) — State decoded from the selected checkpoint generation.<br>[`OmsReconciliationSource::AdapterRecovery`](src/state/reconciliation.rs#L32) — Broker/venue open-order recovery response.<br>[`OmsReconciliationSource::DropCopy`](src/state/reconciliation.rs#L34) — Independent drop-copy execution evidence.<br>[`OmsReconciliationSource::BrokerPositions`](src/state/reconciliation.rs#L36) — Broker, venue, or clearing position evidence.<br>[`OmsReconciliationSource::PositionLedger`](src/state/reconciliation.rs#L38) — Authoritative local production position ledger. |
| `struct` [`OmsReconciliationSourceSet`](src/state/reconciliation.rs#L59) | Compact required/observed source set. | [`OmsReconciliationSourceSet::empty`](src/state/reconciliation.rs#L63) — Returns an empty source set.<br>[`OmsReconciliationSourceSet::all`](src/state/reconciliation.rs#L68) — Returns a set containing every known source.<br>[`OmsReconciliationSourceSet::one`](src/state/reconciliation.rs#L73) — Returns a set containing source.<br>[`OmsReconciliationSourceSet::with`](src/state/reconciliation.rs#L78) — Adds source and returns the updated set.<br>[`OmsReconciliationSourceSet::contains`](src/state/reconciliation.rs#L84) — Returns whether source is present.<br>[`OmsReconciliationSourceSet::bits`](src/state/reconciliation.rs#L89) — Returns raw source bits. |
| `enum` [`OmsEvidenceStatus`](src/state/reconciliation.rs#L98) | Integrity/availability state supplied for one evidence source. | [`OmsEvidenceStatus::Valid`](src/state/reconciliation.rs#L100) — Source completed successfully and claims a complete snapshot.<br>[`OmsEvidenceStatus::Missing`](src/state/reconciliation.rs#L102) — Required source was unavailable.<br>[`OmsEvidenceStatus::Corrupt`](src/state/reconciliation.rs#L104) — Integrity or checksum validation failed.<br>[`OmsEvidenceStatus::Stale`](src/state/reconciliation.rs#L106) — Source is older than the configured recovery horizon.<br>[`OmsEvidenceStatus::Incomplete`](src/state/reconciliation.rs#L108) — Source returned only a partial snapshot. |
| `struct` [`OmsEvidenceWatermark`](src/state/reconciliation.rs#L114) | Source watermark and integrity evidence. | [`OmsEvidenceWatermark::source`](src/state/reconciliation.rs#L116) — Evidence source.<br>[`OmsEvidenceWatermark::status`](src/state/reconciliation.rs#L118) — Source-reported integrity status.<br>[`OmsEvidenceWatermark::sequence`](src/state/reconciliation.rs#L120) — Highest complete WAL/provider sequence represented, or zero if absent.<br>[`OmsEvidenceWatermark::as_of_ns`](src/state/reconciliation.rs#L122) — Source as-of timestamp, or zero if unavailable.<br>[`OmsEvidenceWatermark::order_count`](src/state/reconciliation.rs#L124) — Number of order rows represented.<br>[`OmsEvidenceWatermark::position_count`](src/state/reconciliation.rs#L126) — Number of position rows represented.<br>[`OmsEvidenceWatermark::new`](src/state/reconciliation.rs#L131) — Creates one source watermark. |
| `enum` [`OmsReconciliationIssue`](src/state/reconciliation.rs#L154) | Fine-grained generalized reconciliation classification. | [`OmsReconciliationIssue::Matched`](src/state/reconciliation.rs#L156) — Compared state matches.<br>[`OmsReconciliationIssue::VenueOnly`](src/state/reconciliation.rs#L158) — Observed source contains an order absent locally.<br>[`OmsReconciliationIssue::LocalOnly`](src/state/reconciliation.rs#L160) — Local state contains an order absent from the observed source.<br>[`OmsReconciliationIssue::StatusMismatch`](src/state/reconciliation.rs#L162) — Order lifecycle status differs.<br>[`OmsReconciliationIssue::QuantityMismatch`](src/state/reconciliation.rs#L164) — Order quantity/progress differs.<br>[`OmsReconciliationIssue::PriceMismatch`](src/state/reconciliation.rs#L166) — Order average price differs.<br>[`OmsReconciliationIssue::PositionMismatch`](src/state/reconciliation.rs#L168) — Position-ledger comparison reported any position issue.<br>[`OmsReconciliationIssue::SourceMissing`](src/state/reconciliation.rs#L170) — Required source is missing.<br>[`OmsReconciliationIssue::SourceCorrupt`](src/state/reconciliation.rs#L172) — Source failed integrity validation.<br>[`OmsReconciliationIssue::SourceStale`](src/state/reconciliation.rs#L174) — Source watermark is too old.<br>[`OmsReconciliationIssue::SourceIncomplete`](src/state/reconciliation.rs#L176) — Source is explicitly incomplete.<br>[`OmsReconciliationIssue::DuplicateEvidence`](src/state/reconciliation.rs#L178) — Input repeats a supposedly unique order/position identity.<br>[`OmsReconciliationIssue::Unknown`](src/state/reconciliation.rs#L180) — Compared state differs in identity/direction fields outside other classes. |
| `enum` [`OmsReconciliationAction`](src/state/reconciliation.rs#L193) | Host action selected for a generalized finding. | [`OmsReconciliationAction::Noop`](src/state/reconciliation.rs#L196) — No action is required.<br>[`OmsReconciliationAction::FailClosed`](src/state/reconciliation.rs#L198) — Keep submissions blocked until evidence is repaired.<br>[`OmsReconciliationAction::AcceptObservedTruth`](src/state/reconciliation.rs#L200) — Accept authoritative observed state and restate local state.<br>[`OmsReconciliationAction::CancelObservedOrder`](src/state/reconciliation.rs#L202) — Cancel an observed-only venue order before resume.<br>[`OmsReconciliationAction::RestateLocal`](src/state/reconciliation.rs#L204) — Restate local state from authoritative evidence.<br>[`OmsReconciliationAction::RequireOperatorApproval`](src/state/reconciliation.rs#L206) — Require explicit operator approval.<br>[`OmsReconciliationAction::blocks_submissions`](src/state/reconciliation.rs#L211) — Returns whether the action blocks new submissions. |
| `struct` [`OmsReconciliationPolicy`](src/state/reconciliation.rs#L218) | Complete issue-to-action policy. | [`OmsReconciliationPolicy::fail_closed`](src/state/reconciliation.rs#L224) — Creates a policy that fails closed for every discrepancy.<br>[`OmsReconciliationPolicy::require_operator_approval`](src/state/reconciliation.rs#L231) — Creates a policy requiring operator approval for every discrepancy.<br>[`OmsReconciliationPolicy::with_action`](src/state/reconciliation.rs#L241) — Sets the action for one issue.<br>[`OmsReconciliationPolicy::action_for`](src/state/reconciliation.rs#L253) — Returns the configured action for issue. |
| `struct` [`OmsReconciliationConfig`](src/state/reconciliation.rs#L267) | Reconciliation cycle bounds and required evidence policy. | [`OmsReconciliationConfig::required_sources`](src/state/reconciliation.rs#L269) — Sources that must report a watermark before finish.<br>[`OmsReconciliationConfig::max_sequence_lag`](src/state/reconciliation.rs#L271) — Maximum allowed lag behind the expected complete sequence; zero disables.<br>[`OmsReconciliationConfig::stale_after_ns`](src/state/reconciliation.rs#L273) — Maximum source age; zero disables timestamp staleness checks.<br>[`OmsReconciliationConfig::new`](src/state/reconciliation.rs#L278) — Creates a fail-closed source requirement.<br>[`OmsReconciliationConfig::with_max_sequence_lag`](src/state/reconciliation.rs#L287) — Sets maximum allowed source sequence lag.<br>[`OmsReconciliationConfig::with_stale_after_ns`](src/state/reconciliation.rs#L293) — Sets maximum allowed source age. |
| `enum` [`OmsReconciliationEntity`](src/state/reconciliation.rs#L302) | Entity represented by a reconciliation finding. | [`OmsReconciliationEntity::Source`](src/state/reconciliation.rs#L304) — Source-level integrity or availability finding.<br>[`OmsReconciliationEntity::Order`](src/state/reconciliation.rs#L306) — Order-level finding.<br>[`OmsReconciliationEntity::Position`](src/state/reconciliation.rs#L308) — Position-level finding. |
| `struct` [`OmsReconciliationFinding`](src/state/reconciliation.rs#L314) | One machine-readable generalized reconciliation finding. | [`OmsReconciliationFinding::source`](src/state/reconciliation.rs#L316) — Evidence source producing the comparison.<br>[`OmsReconciliationFinding::entity`](src/state/reconciliation.rs#L318) — Compared entity.<br>[`OmsReconciliationFinding::issue`](src/state/reconciliation.rs#L320) — Fine-grained issue.<br>[`OmsReconciliationFinding::action`](src/state/reconciliation.rs#L322) — Host action selected by policy.<br>[`OmsReconciliationFinding::local_order`](src/state/reconciliation.rs#L324) — Local order state when relevant.<br>[`OmsReconciliationFinding::observed_order`](src/state/reconciliation.rs#L326) — Observed order state when relevant.<br>[`OmsReconciliationFinding::position`](src/state/reconciliation.rs#L328) — Existing position-ledger comparison row when relevant. |
| `struct` [`OmsReconciliationBuffer`](src/state/reconciliation.rs#L333) | Caller-owned bounded generalized reconciliation output. | [`OmsReconciliationBuffer::with_capacity`](src/state/reconciliation.rs#L340) — Creates an empty fixed-capacity output.<br>[`OmsReconciliationBuffer::clear`](src/state/reconciliation.rs#L348) — Clears findings without releasing allocation.<br>[`OmsReconciliationBuffer::as_slice`](src/state/reconciliation.rs#L353) — Returns current findings.<br>[`OmsReconciliationBuffer::capacity`](src/state/reconciliation.rs#L358) — Returns configured maximum findings. |
| `struct` [`OmsReconciliationSummary`](src/state/reconciliation.rs#L374) | Aggregate result for one completed reconciliation cycle. | [`OmsReconciliationSummary::cycle_id`](src/state/reconciliation.rs#L376) — Cycle identifier supplied by the host.<br>[`OmsReconciliationSummary::expected_sequence`](src/state/reconciliation.rs#L378) — Expected complete WAL/provider sequence.<br>[`OmsReconciliationSummary::matched`](src/state/reconciliation.rs#L380) — Number of matching order/position rows.<br>[`OmsReconciliationSummary::mismatched`](src/state/reconciliation.rs#L382) — Number of discrepancy findings.<br>[`OmsReconciliationSummary::source_issues`](src/state/reconciliation.rs#L384) — Source-level discrepancies.<br>[`OmsReconciliationSummary::order_issues`](src/state/reconciliation.rs#L386) — Order-level discrepancies.<br>[`OmsReconciliationSummary::position_issues`](src/state/reconciliation.rs#L388) — Position-level discrepancies.<br>[`OmsReconciliationSummary::observed_sources`](src/state/reconciliation.rs#L390) — Observed sources.<br>[`OmsReconciliationSummary::submissions_enabled`](src/state/reconciliation.rs#L392) — Whether new submissions may resume.<br>[`OmsReconciliationSummary::operator_approval_required`](src/state/reconciliation.rs#L394) — Whether any finding requires operator approval.<br>[`OmsReconciliationSummary::observed_cancels_required`](src/state/reconciliation.rs#L396) — Whether any observed-only order must be cancelled.<br>[`OmsReconciliationSummary::local_restates_required`](src/state/reconciliation.rs#L398) — Whether local state must be restated. |
| `enum` [`OmsReconciliationError`](src/state/reconciliation.rs#L404) | Generalized reconciliation lifecycle/capacity error. | [`OmsReconciliationError::CycleNotStarted`](src/state/reconciliation.rs#L406) — No active cycle exists.<br>[`OmsReconciliationError::CycleAlreadyStarted`](src/state/reconciliation.rs#L408) — A cycle is already active.<br>[`OmsReconciliationError::InvalidCycle`](src/state/reconciliation.rs#L410) — Cycle or expected sequence is zero.<br>[`OmsReconciliationError::DuplicateSource`](src/state/reconciliation.rs#L412) — Source watermark was already supplied.<br>[`OmsReconciliationError::SourceUnavailable`](src/state/reconciliation.rs#L414) — Snapshot comparison was attempted before valid source evidence.<br>[`OmsReconciliationError::BufferFull`](src/state/reconciliation.rs#L416) — Caller-owned finding buffer is full. |
| `struct` [`OmsReconciliationCoordinator`](src/state/reconciliation.rs#L437) | Single-owner generalized reconciliation cycle coordinator. | [`OmsReconciliationCoordinator::new`](src/state/reconciliation.rs#L448) — Creates an idle coordinator.<br>[`OmsReconciliationCoordinator::begin_cycle`](src/state/reconciliation.rs#L477) — Begins a fresh cycle and clears out while retaining allocation.<br>[`OmsReconciliationCoordinator::observe_source`](src/state/reconciliation.rs#L509) — Records and validates one source watermark.<br>[`OmsReconciliationCoordinator::reconcile_orders`](src/state/reconciliation.rs#L564) — Compares local orders with one valid observed source snapshot.<br>[`OmsReconciliationCoordinator::observe_position_report`](src/state/reconciliation.rs#L658) — Adds an existing authoritative position-ledger reconciliation report.<br>[`OmsReconciliationCoordinator::finish`](src/state/reconciliation.rs#L705) — Finishes a cycle, emitting findings for every unobserved required source.<br>[`OmsReconciliationCoordinator::summary`](src/state/reconciliation.rs#L734) — Returns the in-progress summary without finishing the cycle. |

### Re-exported readiness API

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| [`readiness`](src/lib.rs#L84) | Re-exports scoped consumer-readiness contracts from `of_readiness`. | The readiness types are defined in [`of_readiness`](../of_readiness/README.md). |

### What the public execution items mean

The core execution traits define ownership boundaries. [`ExecutionAdapter`](src/engine/execution_contract.rs#L239)
translates canonical commands to a venue and returns canonical events;
[`ExecutionEngine`](src/engine/execution_engine.rs#L16) owns authoritative order state, while
[`ExecutionEventBuffer`](src/engine/execution_contract.rs#L60) provides bounded caller-visible event delivery.
[`ExecutionCapabilities`](src/engine/execution_contract.rs#L155) and [`ExecutionHealth`](src/engine/execution_contract.rs#L225) describe what a route can do and
whether it is safe to use; they are not claims that a provider is certified.

Order-intent and parent/child types represent strategy intent separately from
venue orders. Journals, WALs, checkpoints, and recovery plans record and
reconstruct state at explicit sequence boundaries. Idempotency and report
deduplication ensure retries or duplicate venue reports cannot double-apply a
transition. Reconciliation compares independent venue, drop-copy, local-order,
and position observations and returns an explicit policy action.

Risk, kill-switch, operator, and production-health types are fail-closed safety
boundaries. They can reject, pause, cancel, or require reconciliation, but they
must not silently rewrite an order's history. The concurrent engine accepts
commands from multiple producers through bounded channels while preserving one
deterministic state owner; it does not make state mutation concurrently unsafe.

## Layer Model

```mermaid
flowchart TD
  Strategy[Strategy / host language]
  Engine[ExecutionEngine<br/>or ConcurrentExecutionEngine]
  Route[RouteConfig / RouteKey]
  Risk[RiskLimits / RiskCheck]
  Journal[ExecutionJournal]
  State[OrderStateMachine]
  Adapter[ExecutionAdapter]
  Venue[Venue, broker, or simulator]

  Strategy --> Engine
  Engine --> Route
  Engine --> Risk
  Engine --> Journal
  Engine --> State
  Engine --> Adapter --> Venue
```

The synchronous [`ExecutionEngine`](src/engine/execution_engine.rs#L16) is the canonical state owner. The
[`ConcurrentExecutionEngine`](src/engine/execution_concurrent.rs#L328) is a wrapper that lets many producer threads
submit commands while one worker thread owns the synchronous engine.

[`ExecutionEngine::runbook_snapshot`](src/engine/execution_engine.rs#L102) returns a factual
[`ExecutionRunbookSnapshot`](src/engine/execution_contract.rs#L509) for dashboards and incident checklists. It now
includes global operator pause, route drain/degradation, and available-route
counts in addition to adapter, risk, order, and execution state.

[`ExecutionOperatorController`](src/operations/operator_control.rs#L908) executes authenticated, idempotent operational
commands with an audit intent written before any effect and a terminal outcome
written afterward. The host supplies [`ExecutionOperatorAuthorization`](src/operations/operator_control.rs#L132); the
crate does not authenticate users or infer roles. Built-in actions cover:

- pause/resume global submissions;
- drain/restore and degrade/restore one complete route key;
- cancel all or cancel by route, account, strategy, symbol, or order;
- recover provider open orders and inspect stale local orders;
- reconcile, export an audit bundle, rotate WAL, force checkpoint, and clear a
  kill switch through typed [`ExecutionOperatorServices`](src/operations/operator_control.rs#L666).

The controller preallocates a bounded receipt horizon and rejects command-id
regressions/collisions. Exact retries return the original receipt. If the
outcome audit write fails after an effect, new submissions are paused and no
later command runs until the same command repairs the missing record.

[`FileExecutionOperatorAudit`](src/operations/operator_control.rs#L570) is a single-writer append-only journal with
versioned, checksummed binary frames and contiguous sequence validation.
[`ExecutionOperatorController::restore`](src/operations/operator_control.rs#L944) reconstructs idempotency receipts from
complete intent/outcome pairs; an unpaired intent fails closed because restart
cannot prove whether its side effect occurred. Call `restore_engine_controls`
before strategy flow to reapply successful pause, drain, and degraded-route
state without replaying external side effects.

```rust
use of_execution::{
    simulated_engine_with_routes, ExecutionEventBuffer,
    ExecutionOperatorAction, ExecutionOperatorAuthorization,
    ExecutionOperatorCommand, ExecutionOperatorCommandId,
    ExecutionOperatorController, ExecutionOperatorPermission,
    ExecutionOperatorPermissions, ExecutionStuckOrderBuffer,
    InMemoryExecutionOperatorAudit, NoExternalExecutionOperatorServices,
    RouteConfig,
};
use of_execution_core::{
    AccountId, ExecutionSymbol, RiskLimits, RouteId,
};

let route = RouteConfig {
    route_id: RouteId::new("SIM")?,
    account_id: AccountId::new("ACCOUNT-A")?,
    symbol: ExecutionSymbol::new("XCME", "ESM6")?,
    enabled: true,
    risk_limits: RiskLimits { kill_switch: false, ..RiskLimits::default() },
};
let mut engine = simulated_engine_with_routes(vec![route]);
engine.start()?;
let mut controller = ExecutionOperatorController::with_capacity(64)?;
let mut audit = InMemoryExecutionOperatorAudit::with_capacity(128)?;
let mut services = NoExternalExecutionOperatorServices;
let authorization = ExecutionOperatorAuthorization::from_actor(
    "ops-user",
    ExecutionOperatorPermissions::none()
        .with(ExecutionOperatorPermission::PauseSubmissions),
)?;
let command = ExecutionOperatorCommand::from_reason(
    ExecutionOperatorCommandId::new(1)?,
    ExecutionOperatorAction::PauseSubmissions,
    1_000,
    "venue incident",
)?;
let mut events = ExecutionEventBuffer::with_capacity(64);
let mut stuck = ExecutionStuckOrderBuffer::with_capacity(64)?;
let receipt = controller.execute(
    &mut engine,
    &mut services,
    &mut audit,
    authorization,
    command,
    1_001,
    &mut events,
    &mut stuck,
)?;
assert!(receipt.outcome.is_success());
assert!(engine.runbook_snapshot().submissions_paused);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Operator cancellation bypasses ordinary strategy risk callbacks so emergency
cancel flow cannot be vetoed by a new-order policy. It still journals each
canonical cancel, uses the normal adapter/state-machine path, and returns
partial success/failure counters because external venue actions cannot be
transactionally rolled back.

[`ExecutionEngine::audit_bundle_manifest`](src/engine/execution_engine.rs#L181) returns an
[`ExecutionAuditBundleManifest`](src/engine/execution_contract.rs#L568) for incident export workflows. It combines the
runbook snapshot with journal command/event counts and execution metrics. Use
[`ExecutionEngine::audit_bundle_manifest_at`](src/engine/execution_engine.rs#L190) in deterministic replay tests when
the bundle timestamp must be fixed.

## Incident Audit Bundle Export

[`ExecutionAuditBundleExporter`](src/operations/audit_bundle.rs#L727) turns the engine manifest and deployment-owned
evidence into one bounded, independently verifiable directory. Export is a
control-plane operation: it streams regular files through one reusable buffer,
hashes them with SHA-256, writes a versioned JSON manifest and manifest digest,
verifies the staged directory, and atomically renames it into place. It never
runs implicitly from submit, cancel, amend, report, or market-data paths.

The default [`ExecutionAuditBundleProfile::ProductionIncident`](src/operations/audit_bundle.rs#L132) fails closed
unless at least one present artifact covers every class in
[`ExecutionAuditArtifactKind::PRODUCTION_REQUIRED`](src/operations/audit_bundle.rs#L64):

| Evidence class | Typical source |
| --- | --- |
| Execution WAL | Closed/rotated [`SegmentedWalExecutionJournal`](src/oms/oms_journal.rs#L610) segment range |
| Execution checkpoint | Latest checkpoint at or before the incident boundary |
| Recovery report | Recovery plan, result, and integrity/readiness decision |
| Reconciliation report | OMS/venue/drop-copy/position reconciliation cycle |
| Route config | Already-redacted route and capability snapshot |
| Risk config | Already-redacted limits, policy version, and kill-switch state |
| Adapter health | Health transitions, sequence, queue, and reconnect state |
| Execution metrics | SLI/SLO snapshot and bounded operational counters |
| Market-data WAL | Relevant normalized/raw capture range and integrity report |
| Strategy intent | Parent/child lineage, decisions, and intent records |
| Drop copy | Independent report range and reconciliation watermark |
| Build metadata | Crate/binary versions, commit, target, config schema, deployment id |

[`ExecutionAuditBundleProfile::Custom`](src/operations/audit_bundle.rs#L134) is explicit and requires only artifacts
whose [`ExecutionAuditArtifact::is_required`](src/operations/audit_bundle.rs#L275) flag is true. Use it for tests or
deployment-specific evidence, not to label an incomplete package as a
production incident bundle. Optional missing files remain visible in the
manifest; they are not silently omitted.

```rust,no_run
use std::path::{Path, PathBuf};
use of_execution::{
    ExecutionAuditArtifact, ExecutionAuditArtifactKind as Kind,
    ExecutionAuditBundleConfig, ExecutionAuditBundleExporter,
    ExecutionAuditBundleManifest, ExecutionAuditBundleRequest,
    ExecutionAuditTimeRange,
};

fn export_incident(
    engine_manifest: ExecutionAuditBundleManifest,
    evidence: &Path,
    destination: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    // Rotate/close WAL inputs, force a checkpoint, and finish one fresh
    // reconciliation cycle before constructing this source inventory.
    let files = [
        (Kind::ExecutionWal, "execution/wal.ofwal", "execution/wal.ofwal"),
        (Kind::ExecutionCheckpoint, "execution/latest.ofcp", "execution/latest.ofcp"),
        (Kind::RecoveryReport, "reports/recovery.json", "reports/recovery.json"),
        (Kind::ReconciliationReport, "reports/reconciliation.json", "reports/reconciliation.json"),
        (Kind::RouteConfig, "config/routes.redacted.json", "config/routes.redacted.json"),
        (Kind::RiskConfig, "config/risk.redacted.json", "config/risk.redacted.json"),
        (Kind::AdapterHealth, "health/adapters.json", "health/adapters.json"),
        (Kind::ExecutionMetrics, "metrics/execution.json", "metrics/execution.json"),
        (Kind::MarketDataWal, "market-data/range.ofmdwal", "market-data/range.ofmdwal"),
        (Kind::StrategyIntent, "strategy/intents.log", "strategy/intents.log"),
        (Kind::DropCopy, "drop-copy/reports.log", "drop-copy/reports.log"),
    ];

    let mut request = ExecutionAuditBundleRequest::new(
        "INC_2026_0042",
        1_785_000_000_000_000_000,
        ExecutionAuditTimeRange::new(
            1_784_999_900_000_000_000,
            1_785_000_000_000_000_000,
        ),
    )
    .with_execution_manifest(engine_manifest);
    for (kind, source, bundle_path) in files {
        request.push_artifact(
            ExecutionAuditArtifact::from_file(kind, evidence.join(source), bundle_path)
                .with_source_label(kind.as_str()),
        );
    }
    request.push_artifact(ExecutionAuditArtifact::from_bytes(
        Kind::BuildMetadata,
        format!("of_execution={}\n", env!("CARGO_PKG_VERSION")).into_bytes(),
        "metadata/build.txt",
    ));

    let exporter = ExecutionAuditBundleExporter::new(
        ExecutionAuditBundleConfig::new(destination),
    );
    let installed = exporter.export(&request)?;
    let verified = exporter.verify(installed.bundle_path())?;
    assert_eq!(verified.manifest_sha256(), installed.manifest_sha256());
    Ok(installed.bundle_path().to_path_buf())
}
```

Capacity is explicit: the policy bounds manifest entries, each payload,
aggregate payload bytes, encoded manifest bytes, and copy-buffer size. Export
rejects absolute/traversing/non-portable paths, reserved or case-colliding
names, source and bundle symlinks, non-regular files, existing destinations,
digest mismatches, and unlisted files. A failed export removes only its private
staging directory; it never overwrites a completed bundle.

The manifest records logical source labels but never source filesystem paths.
Provide already-redacted route/risk configs and place the destination root on
trusted storage. SHA-256 proves that bytes differ from the recorded package; an
unkeyed digest does not authenticate the collector. Encryption, detached
signature/attestation, identity, legal hold, retention, and chain-of-custody
transfer remain deployment responsibilities. Sign the returned manifest digest
or the immutable package with the organization's approved key service after
export, and keep that attestation outside or in a separately governed evidence
system.

## Adapter Contract

Implement [`ExecutionAdapter`](src/engine/execution_contract.rs#L239) to connect a venue, broker, simulator, REST API,
WebSocket API, FIX session, or native SDK.

Required methods:

- `connect()`
- `submit(req, out)`
- `cancel(req, out)`
- `amend(req, out)`
- `poll(out)`
- `recover_open_orders(out)`
- `capabilities()`
- `health()`

Adapters write canonical [`ExecutionEvent`](../of_execution_core/src/contracts/execution_core_orders.rs#L290) values into caller-owned
[`ExecutionEventBuffer`](src/engine/execution_contract.rs#L60) instances. They should not leak provider-specific
report structs past the adapter boundary.

## ExecutionEventBuffer

[`ExecutionEventBuffer`](src/engine/execution_contract.rs#L60) is a bounded event vector used by adapters and engine
calls.

Important behavior:

- `with_capacity(capacity)` allocates bounded storage.
- `push(event)` fails with [`ExecutionError::BufferFull`](src/engine/execution_contract.rs#L23) when full.
- `clear()` retains capacity for reuse.
- `as_slice()` and `as_mut_slice()` expose currently stored events.
- `drain_into(out)` moves events into another bounded buffer.
- `max_len()` returns configured capacity.

This buffer model matters for low latency and FFI. The caller controls memory
growth and the engine never silently drops order events.

## Route Configuration

[`RouteConfig`](src/engine/execution_contract.rs#L307) binds:

- `route_id`
- `account_id`
- `symbol`
- `enabled`
- `risk_limits`

The engine indexes routes by [`RouteKey`](src/engine/execution_contract.rs#L322):

```mermaid
flowchart LR
  RouteId[route_id]
  AccountId[account_id]
  Symbol[execution symbol]
  Key[RouteKey]

  RouteId --> Key
  AccountId --> Key
  Symbol --> Key
```

Open-order count and open notional are calculated only within the matched
route/account/symbol. This allows one engine to handle multiple symbols without
cross-symbol contamination.

Example:

- ES route: max one open order.
- NQ route: max one open order.
- A second ES order is rejected.
- A first NQ order is accepted.

## Synchronous Engine

[`ExecutionEngine<A, R, J>`](src/engine/execution_engine.rs#L16) owns:

- adapter `A`
- risk gate `R`
- journal `J`
- route table
- order-state machines
- open-order price cache
- metrics
- scratch event buffer

Lifecycle:

1. Build the engine with `ExecutionEngine::new(adapter, risk, journal, routes)`.
2. Call `start()`.
3. Call `submit`, `cancel`, `amend`, `poll`, or `recover_open_orders`.
4. Inspect `order_state`, `metrics`, `health`, `routes`, or `replay_journal`.

Submit path:

1. reject if the engine is not started,
2. validate the request shape,
3. find the configured route,
4. build route-scoped risk context,
5. check route risk limits,
6. check custom risk gate,
7. record the command in the journal,
8. create local pending state,
9. call the adapter,
10. apply returned events through the state machine,
11. record events in the journal,
12. copy events to the caller output buffer.

The adapter never receives a request that failed local validation or pre-trade
risk.

Cancel and amend paths verify the original client order id is known locally.
Amends also check replacement quantity/notional before routing.

## Simulated Execution

[`SimExecutionAdapter`](src/engine/execution_sim.rs#L17) is deterministic and intended for:

- integration tests,
- binding smoke tests,
- strategy validation,
- replay examples,
- examples that should not touch a live broker.

Helpers:

- [`simulated_engine`](src/engine/execution_sim.rs#L218) creates a single-route engine.
- [`simulated_engine_with_routes`](src/engine/execution_sim.rs#L230) creates a multi-route engine.

The multi-route helper uses route-scoped limits and [`AllowAllRiskGate`](src/engine/execution_contract.rs#L344),
because the engine already enforces each route's [`RiskLimits`](../of_execution_core/src/risk/execution_core_risk.rs#L81).

```rust
use of_execution::{simulated_engine_with_routes, ExecutionEventBuffer, RouteConfig};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty,
    OrderRequest, OrderSide, OrderType, RiskLimits, RouteId, StrategyId,
    TimeInForce,
};

let route = RouteConfig {
    route_id: RouteId::new("SIM")?,
    account_id: AccountId::new("ACC")?,
    symbol: ExecutionSymbol::new("SIM", "ES")?,
    enabled: true,
    risk_limits: RiskLimits {
        kill_switch: false,
        max_order_qty: 100,
        max_order_notional: 1_000_000,
        max_open_orders: 10,
        max_open_notional: 10_000_000,
        price_band_ticks: 0,
    },
};

let mut engine = simulated_engine_with_routes(vec![route]);
engine.start()?;

let req = OrderRequest {
    client_order_id: ClientOrderId::new("C1")?,
    account_id: AccountId::new("ACC")?,
    route_id: RouteId::new("SIM")?,
    strategy_id: StrategyId::new("STRAT")?,
    symbol: ExecutionSymbol::new("SIM", "ES")?,
    side: OrderSide::Buy,
    order_type: OrderType::Limit,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty::new(1)?,
    limit_price: OrderPrice::new(5000)?,
    stop_price: OrderPrice(0),
    ts_exchange_ns: 0,
    ts_recv_ns: 1,
};

let mut events = ExecutionEventBuffer::with_capacity(8);
engine.submit(req, &mut events)?;
assert!(!events.is_empty());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Deterministic Certification Venue

[`CertificationVenue`](src/operations/certification_venue.rs#L640) is the strict, script-driven counterpart to
[`SimExecutionAdapter`](src/engine/execution_sim.rs#L17). Use the convenience simulator when a test only needs
an immediate accept/fill. Use the certification venue when an adapter, OMS,
recovery path, or duplicate guard must prove behavior under an exact sequence
of acknowledgements, fills, rejects, races, replay, and session faults.

The built-in scenarios cover:

| Order flow | Session and delivery faults |
| --- | --- |
| accept, reject, partial fill, full fill | disconnect, reconnect, deterministic slow delivery |
| cancel ack/reject, replace ack/reject | duplicate reports, out-of-order reports, resend |
| fill-versus-cancel/replace race | sequence reset, malformed provider response |
| open-order recovery restatement | bounded history and transcript eviction evidence |

This mirrors the responsibilities of FIX `ExecutionReport(35=8)`, which is
used for order acknowledgement, changes, status, fills, and rejection. A
retransmitted FIX report carries duplicate/replay identity, while venue
certification suites test acknowledgement, partial/complete fills,
cancel/replace, rejects, and abnormal recovery. See the official
[FIX ExecutionReport definition](https://fiximate.fixtrading.org/en/FIX.Latest/msg9.html)
and the
[CME AutoCert+ order-entry manual](https://www.cmegroup.com/tools-information/webhelp/acp-ebs-oe/Content/ebsoeusermanual.pdf).

```mermaid
sequenceDiagram
    participant Test as Adapter / OMS test
    participant Venue as CertificationVenue
    participant History as Bounded report history
    participant OMS
    Test->>Venue: enqueue exact scenarios
    Test->>Venue: connect + submit/cancel/amend/poll/recover
    Venue->>History: assign sequence and retain canonical report
    alt normal or delayed report
        Venue-->>OMS: ExecutionEvent via caller-owned buffer
    else duplicate / resend / out-of-order
        History-->>OMS: preserved report identity in scripted order
    else malformed provider input
        Venue-->>Test: explicit adapter error + degraded health
    end
    Test->>Venue: snapshot / transcript / coverage
```

The venue reads no wall clock and uses no randomness. Construction reserves
the configured script, order, delayed-report, history, and transcript
collections. Command paths validate the full scripted action before consuming
it or emitting a report. Newly generated ids use fixed stack formatting;
normal report generation does not format JSON. Bounds are explicit:

- script and tracked-order exhaustion fail closed;
- output-buffer exhaustion returns [`ExecutionError::BufferFull`](src/engine/execution_contract.rs#L23);
- delayed-report exhaustion returns a typed adapter failure;
- report history and transcript are bounded rings with visible eviction counts;
- replay scenarios preserve original `CertificationReport::sequence()` values;
- invalid provider bytes never become a fabricated canonical event.

The script queue is operation-sensitive. `Accept`, `Reject`, `PartialFill`, and
`FullFill` are consumed by `submit`; cancel and replace outcomes are consumed
by their matching operation; `RecoveryRestatement` is consumed by
`recover_open_orders`; session/delivery controls are consumed one per `poll`.
`CancelReplaceRace` may be consumed by either cancel or amend. A mismatched
operation does not consume the scenario.

```rust
use of_execution::{
    CertificationScenario, CertificationVenue, ExecutionAdapter,
    ExecutionEventBuffer,
};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty,
    OrderRequest, OrderSide, OrderType, RouteId, StrategyId, TimeInForce,
};

let mut venue = CertificationVenue::default();
venue.enqueue_all([
    CertificationScenario::PartialFill {
        quantity: OrderQty(2),
        price: OrderPrice(5_250_00),
    },
    CertificationScenario::RecoveryRestatement,
])?;
venue.connect()?;

let request = OrderRequest {
    client_order_id: ClientOrderId::new("CERT-ORDER-1")?,
    account_id: AccountId::new("ACCOUNT-A")?,
    route_id: RouteId::new("CERT")?,
    strategy_id: StrategyId::new("TWAP-A")?,
    symbol: ExecutionSymbol::new("XCME", "ESM6")?,
    side: OrderSide::Buy,
    order_type: OrderType::Limit,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty(10),
    limit_price: OrderPrice(5_250_00),
    stop_price: OrderPrice(0),
    ts_exchange_ns: 100,
    ts_recv_ns: 101,
};

let mut reports = ExecutionEventBuffer::with_capacity(8);
venue.submit(&request, &mut reports)?;
assert_eq!(reports.len(), 2); // ack, then partial fill

reports.clear();
assert_eq!(venue.recover_open_orders(&mut reports)?, 1);
assert_eq!(reports.len(), 1);
assert_eq!(venue.snapshot().remaining_scenarios(), 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`CertificationCoverage::is_complete()` requires all 18 built-in scenario
kinds. `CertificationVenue::transcript()` records scenario, consuming command,
poll index, outcome, first report sequence, and report count. These are
deterministic test artifacts, not a claim of exchange certification. Real
production approval still requires the selected provider profile, credentials,
transport, and official venue test environment.

## Journaling

[`ExecutionJournal`](src/engine/execution_contract.rs#L400) records commands and events:

- `record_command`
- `record_submit`
- `record_cancel`
- `record_amend`
- `record_event`
- `replay`

The request-aware methods have default implementations that delegate to
`record_command`. Existing third-party journals therefore keep compiling and
retain their original behavior. Binary WAL journals override the methods to
persist complete typed request payloads for deterministic crash recovery.

[`InMemoryJournal`](src/engine/execution_contract.rs#L448) is useful for tests and embedded simulation.
[`FileExecutionJournal`](src/oms/oms_journal.rs#L16) is an append-only durable implementation in the OMS
helper surface. [`WalExecutionJournal`](src/oms/oms_journal.rs#L374) is an additive binary WAL-backed
implementation that uses [`of_execution_core`](../of_execution_core/README.md) WAL frames, sequence numbers,
checksums, and configurable sync policy.

Journal records use [`JournalRecord`](src/engine/execution_contract.rs#L385):

- `Command`
- `Event`

Command kinds use [`JournalCommandKind`](src/engine/execution_contract.rs#L374):

- `Submit`
- `Cancel`
- `Amend`

Production deployments can replace the journal with a WAL, mmap-backed writer,
database, or replicated log by implementing [`ExecutionJournal`](src/engine/execution_contract.rs#L400).

### Binary WAL journal

[`WalExecutionJournal`](src/oms/oms_journal.rs#L374) records the same [`JournalRecord`](src/engine/execution_contract.rs#L385) model as
[`FileExecutionJournal`](src/oms/oms_journal.rs#L16), but avoids text formatting on the journal path. It
owns WAL sequence assignment, validates existing bytes before accepting new
records, and replays into the existing journal output type. New engine writes
use versioned full-payload submit, cancel, and amend frames. Public replay still
projects those commands into the unchanged [`JournalRecord::Command`](src/engine/execution_contract.rs#L387) shape.
Readers remain backward compatible with legacy command-only payload version 1.

```rust
use of_execution::{ExecutionJournal, WalExecutionJournal, WalJournalConfig};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, FixedAscii, OrderPrice, OrderQty,
    OrderRequest, OrderSide, OrderType, RouteId, StrategyId, TimeInForce,
    VenueId, InstrumentId, WalSequence, WalSyncPolicy,
};

let path = std::env::temp_dir().join("orders.ofwal");
let mut journal = WalExecutionJournal::open(
    WalJournalConfig::new(&path).with_sync_policy(WalSyncPolicy::EveryNRecords(32)),
)?;

let request = OrderRequest {
    client_order_id: ClientOrderId::new("C1")?,
    account_id: AccountId::new("ACC")?,
    route_id: RouteId::new("SIM")?,
    strategy_id: StrategyId::new("TWAP")?,
    symbol: ExecutionSymbol {
        venue: VenueId::new("SIM")?,
        instrument: InstrumentId::new("ES")?,
    },
    side: OrderSide::Buy,
    order_type: OrderType::Limit,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty(10),
    limit_price: OrderPrice(5_000),
    stop_price: OrderPrice(0),
    ts_exchange_ns: 900,
    ts_recv_ns: 1_000,
};
journal.record_submit(&request)?;
journal.sync()?;

let report = journal.integrity_report()?;
assert!(report.valid);

let metrics = journal.metrics();
assert_eq!(metrics.records_written, 1);

let mut replayed = Vec::new();
let replay = journal.replay_from(WalSequence(1), &mut replayed)?;
assert_eq!(replay.records, replayed.len());
# let _ = std::fs::remove_file(path);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Supported sync policies come from `of_execution_core::WalSyncPolicy`:

- `Never`
- `EveryRecord`
- `EveryNRecords(n)`
- `EveryDurationNs(ns)`
- `Manual`
- `OnRiskBoundary`

[`WalJournalMetrics`](src/oms/oms_journal.rs#L144) records successful WAL frames/bytes, write latency, sync
latency, sync failures, write failures, segment rotations, and manifest writes.
The snapshot is copyable and allocation-free so hosts can export it out of band
to Prometheus, statsd, or tracing systems without formatting on the order path.

### Segmented WAL journal

[`SegmentedWalExecutionJournal`](src/oms/oms_journal.rs#L610) uses the same binary WAL frames and
[`ExecutionJournal`](src/engine/execution_contract.rs#L400) model as [`WalExecutionJournal`](src/oms/oms_journal.rs#L374), but stores records in an
ordered segment directory:

```text
execution-wal/
  manifest
  wal-000000000001.ofwal
  wal-000000000002.ofwal
```

The journal rotates before appending a normal command/event record when either
`WalSegmentConfig::max_segment_bytes()` or
`WalSegmentConfig::max_segment_records()` would be exceeded. Rotation appends a
`SegmentSeal` WAL frame to the old segment, opens the next segment file, and
updates the manifest. Seal frames consume WAL sequence numbers so checksum and
sequence validation remain continuous across files, but replay skips them and
returns only [`JournalRecord`](src/engine/execution_contract.rs#L385) values.

```rust
use of_execution::{
    ExecutionJournal, JournalCommandKind, SegmentedWalExecutionJournal,
    WalSegmentConfig,
};
use of_execution_core::{ClientOrderId, WalSequence, WalSyncPolicy};

let root = std::env::temp_dir().join(format!("execution-wal-{}", std::process::id()));
let _ = std::fs::remove_dir_all(&root);
let mut journal = SegmentedWalExecutionJournal::open(
    WalSegmentConfig::new(&root)
        .with_sync_policy(WalSyncPolicy::EveryNRecords(64))
        .with_max_segment_records(1_000_000)
        .with_max_segment_bytes(64 * 1024 * 1024),
)?;

journal.record_command(
    JournalCommandKind::Submit,
    ClientOrderId::new("C1")?,
    1_000,
)?;
journal.sync()?;

let manifest = journal.manifest();
assert!(manifest.active_segment().is_some());
assert_eq!(journal.metrics().records_written, 1);

let mut replayed = Vec::new();
let replay = journal.replay_from(WalSequence(1), &mut replayed)?;
assert_eq!(replay.records, replayed.len());
# let _ = std::fs::remove_dir_all(root);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Recovery does not trust the manifest as source of truth. Opening the journal
scans `wal-*.ofwal` files in segment-id order, validates checksums and
sequences across segment boundaries, reconstructs the manifest, and fails
closed on corrupt or non-contiguous data. The manifest is an operator inventory
and discovery aid.

Use `SegmentedWalExecutionJournal::inspect_root(root)` when an operator or
binding needs a read-only integrity report without creating a new active
segment. The report returns segment count, valid record/byte counts, optional
sequence range, checksum failures, sequence failures, and a `valid` flag. It is
intended for recovery drills, restart checks, and archival validation outside
the order-submission path.

Checkpoint marker records remain a separate additive feature so the
compatibility boundary stays narrow.

### Checkpoint store

[`FileExecutionCheckpointStore`](src/oms/oms_recovery.rs#L261) stores versioned OMS checkpoints outside the
hot order path. Checkpoints are written to a temporary file, flushed, optionally
synced, and atomically renamed into place. Each checkpoint carries a checksum
over its payload, and corrupt checkpoints are rejected on load.

The first checkpoint format captures:

- last fully applied WAL sequence;
- route configuration hash selected by the host;
- open order states;
- position snapshots;
- kill-switch state.

```rust
use of_execution::{
    CheckpointConfig, ExecutionCheckpoint, ExecutionCheckpointStore,
    FileExecutionCheckpointStore,
};
use of_execution_core::WalSequence;

let root = std::env::temp_dir().join(format!("orderflow-checkpoints-{}", std::process::id()));
let _ = std::fs::remove_dir_all(&root);
let mut store = FileExecutionCheckpointStore::open(
    CheckpointConfig::new(&root).with_sync_on_save(false),
)?;

let checkpoint = ExecutionCheckpoint::new(1, WalSequence(42), 1_000)
    .with_route_config_hash(7);

let manifest = store.save_checkpoint(&checkpoint)?;
assert_eq!(manifest.last_applied_sequence, WalSequence(42));

let latest = store.load_latest()?.expect("checkpoint");
assert_eq!(latest.checkpoint_id, 1);
assert!(store.validate_checkpoint(&latest)?);
# let _ = std::fs::remove_dir_all(root);
# Ok::<(), Box<dyn std::error::Error>>(())
```

[`CheckpointPolicy`](src/oms/oms_recovery.rs#L112) is metadata for hosts and future checkpoint schedulers. This
store does not start background writers or block the OMS worker automatically;
callers decide when to construct and save snapshots.

Use `FileExecutionCheckpointStore::inspect_root(root)` for read-only startup and
operator diagnostics. The report counts discovered, valid, and invalid
checkpoint files, totals checkpoint bytes, and identifies the latest valid
checkpoint id, covered WAL sequence, and creation timestamp. It does not create
the store directory, save checkpoints, prune files, or mutate the checkpoint
root.

### Recovery plan

[`RecoveryPlan`](src/oms/oms_recovery.rs#L444) describes a deterministic replay before recovery starts:

- first WAL sequence to replay;
- optional latest sequence expected by the caller;
- fail-closed corruption policy;
- venue reconciliation policy;
- whether strategy submissions remain disabled after recovery.

[`recover_latest_checkpoint_from_segmented_wal`](src/oms/oms_recovery.rs#L1210) loads the newest valid
checkpoint from an [`ExecutionCheckpointStore`](src/oms/oms_recovery.rs#L239), builds a plan from
`last_applied_sequence + 1`, replays the segmented WAL tail, and returns a
[`RecoveryResult`](src/oms/oms_recovery.rs#L602) with [`RecoveredOmsState`](src/oms/oms_recovery.rs#L531).

For operator tooling and language bindings, use
[`recover_latest_checkpoint_from_segmented_wal_roots`](src/oms/oms_recovery.rs#L1238). It opens existing WAL
and checkpoint roots read-only, optionally requires a checkpoint, and never
creates directories, opens append handles, calls a venue, or enables order
submission. [`recover_oms_state_from_segmented_wal_root`](src/oms/oms_recovery.rs#L1029) provides the same
read-only root handling when the caller already has a [`RecoveryPlan`](src/oms/oms_recovery.rs#L444).

```rust
use of_execution::{
    recover_latest_checkpoint_from_segmented_wal, CheckpointConfig,
    FileExecutionCheckpointStore, SegmentedWalExecutionJournal, WalSegmentConfig,
};
use of_execution_core::WalSyncPolicy;

let checkpoints = std::env::temp_dir().join(format!(
    "orderflow-checkpoints-recovery-{}",
    std::process::id()
));
let wal = std::env::temp_dir().join(format!("execution-wal-recovery-{}", std::process::id()));
let _ = std::fs::remove_dir_all(&checkpoints);
let _ = std::fs::remove_dir_all(&wal);

let store = FileExecutionCheckpointStore::open(
    CheckpointConfig::new(&checkpoints).with_sync_on_save(false),
)?;
let journal = SegmentedWalExecutionJournal::open(
    WalSegmentConfig::new(&wal).with_sync_policy(WalSyncPolicy::Never),
)?;

let result = recover_latest_checkpoint_from_segmented_wal(&store, &journal)?;
assert!(result.venue_reconciliation_required);
# let _ = std::fs::remove_dir_all(checkpoints);
# let _ = std::fs::remove_dir_all(wal);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Recovery reconstructs pending-new orders from full submit payloads before
applying later execution events. A durable cancel or amend with no subsequent
venue response restores the original order as `PendingCancel` or
`PendingReplace`, making the crash-boundary uncertainty explicit. Legacy
version-1 command records remain readable through the journal replay API, but
read-only state reconstruction fails closed if one is needed after the selected
checkpoint because it lacks the complete request. Production hosts should
checkpoint frequently and must reconcile recovered open orders against venue
truth before submissions resume.

`RecoveryResult::json_report()` emits a bounded schema-versioned operational
summary. It intentionally omits order, account, strategy, and venue identifiers
while reporting checkpoint selection, state counts, replay bounds, and the
submission/reconciliation gates. Treat it as startup evidence, not authority to
trade: `submissions_enabled` remains `false` and
`venue_reconciliation_required` remains `true`.

### Recovery readiness gate

[`evaluate_recovery_readiness`](src/oms/oms_recovery.rs#L872) combines the independent restart evidence into
one typed, fail-closed resume decision:

- segmented WAL integrity;
- checkpoint-store integrity;
- latest recovered WAL sequence;
- whether recovery still disables submissions;
- required venue reconciliation;
- reconciliation policy actions such as venue cancels, local restates, and
  operator approval.

The gate does not perform I/O, replay WAL bytes, mutate checkpoints, call
venues, or enable trading. It is a deterministic policy evaluator over reports
the host already produced during startup. That keeps the low-latency restart
path explicit and lets production hosts replace the policy without replacing
the WAL or checkpoint implementations.

```rust
use of_execution::{
    evaluate_reconciliation_policy, evaluate_recovery_readiness,
    recover_oms_state_from_records, CheckpointStoreIntegrityReport,
    ReconciliationPolicy, RecoveryPlan, RecoveryReadinessConfig,
    VenueReconciliationReport,
    RecoveryVenuePolicy, WalSegmentIntegrityReport,
};
use of_execution_core::WalSequence;

let recovery = recover_oms_state_from_records(
    RecoveryPlan::new(WalSequence(1))
        .with_venue_policy(RecoveryVenuePolicy::HostControlled)
        .with_submissions_disabled(false),
    None,
    &[],
)?;
let mut wal = WalSegmentIntegrityReport::default();
wal.valid = true;
wal.last_sequence = Some(WalSequence(10));
let mut checkpoints = CheckpointStoreIntegrityReport::default();
checkpoints.valid = true;
checkpoints.latest_checkpoint_id = Some(3);
checkpoints.latest_last_applied_sequence = Some(WalSequence(10));
let reconciliation_report = VenueReconciliationReport::default();
let reconciliation =
    evaluate_reconciliation_policy(&reconciliation_report, ReconciliationPolicy::default());

let decision = evaluate_recovery_readiness(
    &recovery,
    &wal,
    &checkpoints,
    Some(&reconciliation),
    RecoveryReadinessConfig::strict(),
);
assert!(decision.is_ready());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Concurrent Worker

[`ConcurrentExecutionEngine`](src/engine/execution_concurrent.rs#L328) gives concurrent producer access while preserving
single-owner order-state mutation.

```mermaid
flowchart LR
  A[Producer A]
  B[Producer B]
  C[Producer C]
  CQ[Bounded command queue]
  Worker[Worker owns<br/>ExecutionEngine]
  RQ[Bounded report queue]

  A --> CQ
  B --> CQ
  C --> CQ
  CQ --> Worker
  Worker --> RQ
```

Properties:

- many producer handles can enqueue commands,
- command queue capacity is explicit,
- report queue capacity is explicit,
- the worker owns adapter and order state,
- reports include command sequence, command kind, result, and events,
- no Tokio runtime is required,
- order-state transitions remain serial and deterministic.

Use [`ExecutionCommandSender`](src/engine/execution_concurrent.rs#L176) when producers should not own the worker handle.

Important methods:

- `ConcurrentExecutionEngine::spawn(engine, config)`
- `command_sender()`
- `send(command)`
- `try_send(command)`
- `recv_report()`
- `try_recv_report()`
- `recv_report_timeout(timeout)`
- `request_stop()`
- `join()`

The sender exposes convenience methods:

- `submit(req)`
- `try_submit(req)`
- `cancel(req)`
- `amend(req)`
- `poll()`
- `recover_open_orders()`
- `stop()`

[`ConcurrentExecutionError::Backpressure`](src/engine/execution_concurrent.rs#L139) means the bounded command or report
path is full. Callers should retry, pause strategy intent, alert, or trip a
circuit breaker instead of assuming the command was accepted.

## OMS Helper Surface

### Command correlation

[`CommandId`](src/oms/oms_foundation.rs#L17), [`RequestId`](src/oms/oms_foundation.rs#L23), [`CommandIdGenerator`](src/oms/oms_foundation.rs#L43), and
[`CommandCorrelation`](src/oms/oms_foundation.rs#L63) let hosts associate strategy intent, submitted commands,
and reports without relying only on venue ids.

### Idempotent command admission

[`IdempotencyRegistry`](src/state/idempotency.rs#L469) protects submit, cancel, and amend commands against
strategy retries, reconnect retries, and replay duplicates without changing
[`ExecutionEngine`](src/engine/execution_engine.rs#L16). A key is the pair `(scope_id, request_id)`. The scope keeps
identical request strings from independent gateways, tenants, or sessions from
colliding. [`CommandId`](src/oms/oms_foundation.rs#L17) and the retained client/provider IDs provide the rest
of the trace:

```mermaid
sequenceDiagram
    participant Strategy
    participant Guard as IdempotencyRegistry
    participant WAL as Durable OMS WAL
    participant Adapter
    participant Venue
    Strategy->>Guard: reserve(scope, request, command, parameters)
    alt first request
        Guard-->>Strategy: Accepted(original record)
        Strategy->>WAL: append command + correlation
        Strategy->>Guard: mark_journaled
        Strategy->>Adapter: send with stable provider ID
        Strategy->>Guard: mark_sent
        Adapter->>Venue: provider command
        Venue-->>Adapter: ack / reject
        Adapter-->>Guard: complete
    else matching retry
        Guard-->>Strategy: Duplicate(original state, do not send)
    else same key, different parameters
        Guard-->>Strategy: ParameterMismatch, fail closed
    end
```

The registry compares every semantic field but ignores request transport
timestamps. Therefore, a reconstructed retry may carry a later receive time,
while a changed quantity, price, route, account, symbol, side, order type,
time-in-force, original client ID, or venue ID is rejected. This follows the
common idempotent API rule that the same client token and same parameters return
the original outcome, while changed parameters fail validation. FIX profiles
still own their exact counterparty rules: FIX [`ClOrdID(11)`](https://fiximate.fixtrading.org/en/FIX.Latest/tag11.html) is expected to be
unique in its sender scope, and retransmission behavior must follow the
session/profile contract.

The registry also maintains bounded uniqueness indexes for [`CommandId`](src/oms/oms_foundation.rs#L17), current
client order ID, and [`AdapterCommandId`](src/state/idempotency.rs#L36). Two distinct retained requests cannot
share any of those identities. Matching retries always return the identities
owned by the original record.

This matches the
[AWS client-token guidance](https://docs.aws.amazon.com/ec2/latest/devguide/ec2-api-idempotency.html),
which returns the original result for a matching token/payload and rejects a
token reused with different parameters. Adapter profiles should also follow
the official FIX definition of
[`ClOrdID(11)`](https://fiximate.fixtrading.org/en/FIX.Latest/tag11.html) and
their counterparty's duplicate/replay rules; the generic registry does not
override venue certification requirements.

```rust
use of_execution::{
    AdapterCommandId, CommandId, IdempotencyCompletion, IdempotencyDecision,
    IdempotencyKey, IdempotencyRegistry, IdempotencyScopeId,
    IdempotentExecutionCommand, RequestId,
};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty,
    OrderRequest, OrderSide, OrderType, RouteId, StrategyId, TimeInForce,
};

let key = IdempotencyKey::new(
    IdempotencyScopeId::new("gateway-a")?,
    RequestId::new("strategy-request-42")?,
)?;
let request = OrderRequest {
    client_order_id: ClientOrderId::new("GW-A-000042")?,
    account_id: AccountId::new("ACCOUNT-A")?,
    route_id: RouteId::new("FIX-A")?,
    strategy_id: StrategyId::new("TWAP-A")?,
    symbol: ExecutionSymbol::new("XCME", "ESM6")?,
    side: OrderSide::Buy,
    order_type: OrderType::Limit,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty(2),
    limit_price: OrderPrice(5_250_00),
    stop_price: OrderPrice(0),
    ts_exchange_ns: 0,
    ts_recv_ns: 100,
};

let mut guard = IdempotencyRegistry::new(65_536)?;
let decision = guard.reserve(
    1,
    100,
    key,
    CommandId(42),
    IdempotentExecutionCommand::Submit(request),
)?;
assert!(matches!(decision, IdempotencyDecision::Accepted(_)));

// Only advance after the corresponding host operation succeeded.
// 1. Append the command and correlation to the durable OMS WAL.
guard.mark_journaled(2, 101, key)?;
// 2. Send through the adapter using this stable provider/FIX identity.
guard.mark_sent(3, 102, key, AdapterCommandId::new("GW-A-000042")?)?;
// 3. Fold the authoritative adapter/venue outcome.
guard.complete(4, 110, key, IdempotencyCompletion::Acknowledged)?;

// A retry returns the original record and must not call the adapter again.
let retry = guard.reserve(
    4,
    200,
    key,
    CommandId(99),
    IdempotentExecutionCommand::Submit(OrderRequest {
        ts_recv_ns: 200,
        ..request
    }),
)?;
assert!(retry.is_duplicate());
assert_eq!(retry.record().command_id, CommandId(42));
# Ok::<(), Box<dyn std::error::Error>>(())
```

State progression is strict and caller-sequenced:

```mermaid
stateDiagram-v2
    [*] --> Reserved
    Reserved --> Journaled: durable append succeeded
    Reserved --> Rejected: local/risk rejection
    Reserved --> FailedDefinitive: definitive local failure
    Journaled --> Sent: adapter send attempted
    Journaled --> RecoveryPending: outcome uncertain
    Sent --> Acknowledged: authoritative acceptance
    Sent --> Rejected: authoritative rejection
    Sent --> FailedDefinitive: definitive failure
    Sent --> RecoveryPending: disconnect / timeout / restart
    RecoveryPending --> Journaled: reconciled absent; retry exact command
    RecoveryPending --> Acknowledged: reconciled accepted
    RecoveryPending --> Rejected: reconciled rejected
```

Important operational rules:

- reserve before creating side effects;
- persist the command/key/correlation before `mark_journaled`;
- never call `mark_sent` until the adapter accepted ownership of the send;
- reuse the retained adapter ID after an authoritative absent-order result;
- never blindly resend a restored or uncertain command;
- checkpoint the registry with the same ordering authority as the OMS WAL;
- restore marks every non-terminal command `RecoveryPending`;
- retire terminal keys only after durable archival and the upstream retry
  horizon, because retirement deliberately removes duplicate protection;
- size capacity for the full active plus terminal retention horizon. The
  registry never evicts a command key implicitly and returns
  [`IdempotencyError::CapacityExceeded`](src/state/idempotency.rs#L288) instead.

[`IdempotencyCheckpoint`](src/state/idempotency.rs#L350) is schema-versioned, deterministically key-sorted,
and checksummed over complete records. `encoded_len` plus `encode_into` provide
a canonical allocation-free binary write into a caller-owned buffer;
[`IdempotencyCheckpoint::decode`](src/state/idempotency.rs#L425) validates magic, schema, lengths, enum values,
checksum, and trailing bytes before restore. Checkpoint creation and decode
allocate and belong on the control plane; admission, lookup, encoding, and state
transitions use caller/preallocated storage. Clocks, file writes, adapter sends,
and callbacks remain host-owned and outside the registry.

### Execution-report duplicate protection

[`ExecutionReportDeduplicator`](src/state/idempotency.rs#L1150) is a separate bounded FIFO identity window for
primary execution reports, replay, and drop copy. [`ExecutionReportKey`](src/state/idempotency.rs#L917) scopes
an execution ID to its source/session; when no execution ID exists it uses a
source sequence. If an execution ID exists, sequence changes during replay do
not defeat duplicate detection.

Call `observe` before applying an event to order state or the position ledger.
Apply only [`ExecutionReportDisposition::Fresh`](src/state/idempotency.rs#L979). The window preallocates its
set and FIFO. Unlike command keys, report identities use an explicit sliding
horizon and evict the oldest identity when full; monitor
[`ExecutionReportDedupMetrics::evicted`](src/state/idempotency.rs#L993) and size the horizon above the maximum
replay/resend window. [`ExecutionReportDedupCheckpoint`](src/state/idempotency.rs#L1034) preserves exact
oldest-to-newest eviction order across restart and exposes the same
`encoded_len`, `encode_into`, and `decode` persistence pattern.

The specialized [`DropCopyReconciler`](src/state/drop_copy.rs#L677) and [`ProductionPositionLedger`](src/state/position_ledger.rs#L642) retain
their own source-scoped duplicate controls. Use one clear deduplication owner
per ingestion path; do not count a report as independently accepted at several
layers.

### Event fanout

[`ExecutionEventFanout`](src/oms/oms_foundation.rs#L123) publishes execution events to bounded
[`ExecutionEventSubscriber`](src/oms/oms_foundation.rs#L93) queues.

Full subscriber queues drop deliveries and increment `dropped_events()`.
This is suitable for telemetry or UI subscribers that must not block the main
execution path.

### Lifecycle

[`ExecutionLifecycle`](src/oms/oms_foundation.rs#L220) tracks [`ExecutionAdapterState`](src/oms/oms_foundation.rs#L187) transitions and returns
[`ExecutionLifecycleSnapshot`](src/oms/oms_foundation.rs#L207) values. Use it to expose adapter state changes
such as disconnected, connecting, ready, recovering, degraded, and stopped.

### Durable journal

[`FileExecutionJournal::open(path, sync_on_write)`](src/oms/oms_journal.rs#L28) creates an append-only
journal. `sync_on_write = true` is safer but slower. `false` is faster but less
durable on sudden power loss.

### Reconciliation

[`reconcile_open_orders(local, venue)`](src/oms/oms_reconciliation.rs#L345) compares local open-order state against
venue open-order state and returns a [`ReconciliationReport`](src/oms/oms_reconciliation.rs#L43).

Actions:

- [`ReconciliationAction::Matched`](src/oms/oms_reconciliation.rs#L19)
- [`ReconciliationAction::VenueOnly`](src/oms/oms_reconciliation.rs#L21)
- [`ReconciliationAction::LocalOnly`](src/oms/oms_reconciliation.rs#L23)
- [`ReconciliationAction::RestateFromVenue`](src/oms/oms_reconciliation.rs#L25)

The function reports differences. It does not mutate state or cancel orders.

Use [`reconcile_open_orders_detailed`](src/oms/oms_reconciliation.rs#L268) when recovery or live monitoring needs a
more precise discrepancy type:

- [`ReconciliationIssueKind::Matched`](src/oms/oms_reconciliation.rs#L62)
- [`ReconciliationIssueKind::VenueOnly`](src/oms/oms_reconciliation.rs#L64)
- [`ReconciliationIssueKind::LocalOnly`](src/oms/oms_reconciliation.rs#L66)
- [`ReconciliationIssueKind::QuantityMismatch`](src/oms/oms_reconciliation.rs#L68)
- [`ReconciliationIssueKind::StatusMismatch`](src/oms/oms_reconciliation.rs#L70)
- [`ReconciliationIssueKind::PriceMismatch`](src/oms/oms_reconciliation.rs#L72)
- [`ReconciliationIssueKind::Unknown`](src/oms/oms_reconciliation.rs#L74)

[`ReconciliationPolicy`](src/oms/oms_reconciliation.rs#L142) maps those issues to host actions such as fail closed,
accept venue truth, cancel venue-only orders, restate venue-only orders, or
require operator approval. [`evaluate_reconciliation_policy`](src/oms/oms_reconciliation.rs#L309) returns a
[`ReconciliationPolicyDecision`](src/oms/oms_reconciliation.rs#L251) that keeps submissions disabled until required
host action completes.

[`ExecutionEngine::reconcile_open_orders_with`](src/engine/execution_engine.rs#L238) and
[`ExecutionEngine::evaluate_reconciliation`](src/engine/execution_engine.rs#L247) apply the same logic to the
engine's current local non-terminal orders and a venue open-order snapshot.

### Generalized reconciliation cycle

[`OmsReconciliationCoordinator`](src/state/reconciliation.rs#L437) combines the existing order, drop-copy,
checkpoint/WAL, and production-position reconciliation primitives under one
explicit recovery gate. It does not mutate OMS state or call providers. Hosts
first obtain authoritative snapshots, then supply one
[`OmsEvidenceWatermark`](src/state/reconciliation.rs#L114) per source and compare the relevant data.

```mermaid
flowchart LR
    Local[Local OMS] --> Cycle[OmsReconciliationCoordinator]
    WAL[WAL replay] --> Cycle
    Checkpoint[Checkpoint] --> Cycle
    Adapter[Adapter mass/open-order recovery] --> Cycle
    Drop[Independent drop copy] --> Cycle
    Broker[Broker/clearing positions] --> Cycle
    Ledger[ProductionPositionLedger] --> Cycle
    Cycle --> Findings[Bounded machine-readable findings]
    Findings --> Policy[Fail closed / venue truth / cancel / restate / approval]
    Policy --> Resume{Submissions enabled?}
```

Sources are [`OmsReconciliationSource::LocalOms`](src/state/reconciliation.rs#L26), `WalReplay`, `Checkpoint`,
`AdapterRecovery`, `DropCopy`, `BrokerPositions`, and [`PositionLedger`](src/oms/oms_safety.rs#L528).
[`OmsReconciliationSourceSet`](src/state/reconciliation.rs#L59) declares which are mandatory for a deployment.
Each watermark carries integrity status, complete sequence, as-of time, and
claimed order/position counts. The coordinator turns missing, corrupt, stale,
incomplete, sequence-lagged, or row-count-inconsistent evidence into findings.

Order comparison uses `(account, route, venue, symbol, client_order_id)` scope,
preserves deterministic input order, reports duplicate identities instead of
overwriting them, and classifies:

- `Matched`, `VenueOnly`, and `LocalOnly`;
- `StatusMismatch`, `QuantityMismatch`, and `PriceMismatch`;
- `Unknown` for direction or accepted/venue identity conflicts; and
- `DuplicateEvidence`.

Position comparison remains owned by [`reconcile_production_positions`](src/state/position_ledger.rs#L2038). Pass
its [`PositionReconciliationBuffer`](src/state/position_ledger.rs#L1970) to `observe_position_report`; all exact
position issue flags become `PositionMismatch`, while duplicate external keys
remain `DuplicateEvidence`.

```rust
use of_execution::{
    OmsEvidenceStatus, OmsEvidenceWatermark, OmsReconciliationBuffer,
    OmsReconciliationConfig, OmsReconciliationCoordinator,
    OmsReconciliationPolicy, OmsReconciliationSource,
    OmsReconciliationSourceSet,
};
# let local_orders: &[of_execution_core::OrderState] = &[];
# let venue_orders: &[of_execution_core::OrderState] = &[];

let required = OmsReconciliationSourceSet::one(OmsReconciliationSource::LocalOms)
    .with(OmsReconciliationSource::WalReplay)
    .with(OmsReconciliationSource::Checkpoint)
    .with(OmsReconciliationSource::AdapterRecovery);
let mut cycle = OmsReconciliationCoordinator::new(
    OmsReconciliationConfig::new(required)
        .with_max_sequence_lag(0)
        .with_stale_after_ns(5_000_000_000),
    OmsReconciliationPolicy::fail_closed(),
);
let mut findings = OmsReconciliationBuffer::with_capacity(10_000);
cycle.begin_cycle(7, 42_000, 10_000_000_000, &mut findings)?;
for source in [
    OmsReconciliationSource::LocalOms,
    OmsReconciliationSource::WalReplay,
    OmsReconciliationSource::Checkpoint,
    OmsReconciliationSource::AdapterRecovery,
] {
    cycle.observe_source(
        OmsEvidenceWatermark::new(
            source,
            OmsEvidenceStatus::Valid,
            42_000,
            9_999_000_000,
            local_orders.len() as u32,
            0,
        ),
        &mut findings,
    )?;
}
cycle.reconcile_orders(
    OmsReconciliationSource::AdapterRecovery,
    local_orders,
    venue_orders,
    &mut findings,
)?;
let summary = cycle.finish(&mut findings)?;
assert_eq!(summary.submissions_enabled, findings.as_slice().is_empty());
# Ok::<(), Box<dyn std::error::Error>>(())
```

[`OmsReconciliationPolicy`](src/state/reconciliation.rs#L218) defaults every discrepancy to `FailClosed` and can
map individual issues to `AcceptObservedTruth`, `CancelObservedOrder`,
`RestateLocal`, or `RequireOperatorApproval`. These actions describe required
host work; they never mutate state automatically. After action completion,
start a new cycle with fresh evidence before enabling submissions.

Reconciliation is a recovery/operations path, not an order hot path. Snapshot
comparison allocates temporary hash indexes, while findings use caller-owned
bounded storage. [`OmsReconciliationError::BufferFull`](src/state/reconciliation.rs#L416) is explicit and never
silently truncates evidence. Size output for the worst-case sum of source,
duplicate, order, and position discrepancies.

### Independent drop copy

[`DropCopyAdapter`](src/state/drop_copy.rs#L299) is deliberately separate from [`ExecutionAdapter`](src/engine/execution_contract.rs#L239). A
provider can therefore run order entry and independent execution evidence on
different transports, credentials, sessions, and recovery sequences without
changing existing execution adapter implementations.

```mermaid
flowchart LR
    Primary[Primary order-entry session] --> OMS[ExecutionEngine]
    Primary --> Venue[Venue matching engine]
    Venue --> PrimaryReports[Primary execution reports]
    PrimaryReports --> OMS
    Venue --> DropSession[Independent drop-copy session]
    DropSession --> Mapper[Provider mapping]
    Mapper --> Report[DropCopyReport]
    OMS --> Local[Local OrderState snapshot]
    Report --> Reconciler[DropCopyReconciler]
    Local --> Reconciler
    Reconciler --> Observation[DropCopyObservation]
    Reconciler --> Metrics[DropCopyMetricsSnapshot]
```

Provider adapters decode their wire message into an [`ExecutionEvent`](../of_execution_core/src/contracts/execution_core_orders.rs#L290) and
place it in [`DropCopyReport`](src/state/drop_copy.rs#L35). The envelope adds the independent source id,
provider report id, source sequence, and local receive timestamp needed for
deduplication and audit. Report identity is scoped by source. When a provider
does not expose a report id, a nonzero source sequence is the fallback key;
when neither exists, [`DropCopyIssueFlags::MISSING_DUPLICATE_KEY`](src/state/drop_copy.rs#L468) makes the
loss of protection explicit.

[`DropCopyReconciler`](src/state/drop_copy.rs#L677) correlates venue order id first, then current, previous,
or original client order id. It compares account, route, symbol, status,
cumulative quantity, leaves quantity, average price, and trade quantity
invariants. It reports differences as a compact [`DropCopyIssueFlags`](src/state/drop_copy.rs#L462) bitset
without mutating the engine. Venue-only evidence remains visible instead of
being silently inserted into local state.

```rust
use of_execution::{
    DropCopyLateReportPolicy, DropCopyReconciler, DropCopyReport,
};
use of_execution_core::OrderState;

fn inspect_drop_copy(report: &DropCopyReport, local_orders: &[OrderState]) {
    let mut reconciler = DropCopyReconciler::new(
        16_384, // retained report identities
        8_192,  // local/progress order identities
        DropCopyLateReportPolicy::AuditOnly,
    );
    reconciler.replace_local_orders(local_orders);

    let observation = reconciler.observe(report);
    if observation.reconciliation_eligible() && observation.has_state_mismatch() {
        // Keep submissions fail-closed and send the issue bitset to the
        // operator/reconciliation control plane.
    }
    let metrics = reconciler.metrics();
    assert_eq!(metrics.reports_received, 1);
}
```

Late handling is explicit. A lower exchange timestamp or cumulative fill than
previous independent evidence is classified as late. `AcceptAndFlag` keeps it
eligible, `AuditOnly` retains evidence without treating it as current, and
`Reject` excludes it from reconciliation. Duplicate reports are always marked
`Duplicate` and are not reconciled twice.

Capacity is part of the operational contract:

- [`DropCopyReportBuffer`](src/state/drop_copy.rs#L127) and [`InMemoryDropCopyAdapter`](src/state/drop_copy.rs#L330) never grow beyond
  their configured queue bounds;
- duplicate retention uses a fixed-capacity FIFO window;
- progress tracking does not grow on the report path after its configured
  capacity is reached;
- [`DropCopyIssueFlags::TRACKING_CAPACITY_EXHAUSTED`](src/state/drop_copy.rs#L494) and
  [`DropCopyMetricsSnapshot::tracking_capacity_exhaustions`](src/state/drop_copy.rs#L594) expose undersized
  deployments;
- caller-supplied timestamps keep clock reads outside the reconciliation path;
- JSON, logging, metric formatting, alerting, and policy actions stay in the
  host control plane.

Refreshing local orders is a control-plane operation and can allocate if the
new snapshot exceeds the initial capacity. Size the reconciler from expected
peak open-order cardinality, and alert on duplicate-window turnover,
`venue_only_reports`, `mismatched_reports`, `late_reports`, source state, and
drop-copy lag.

### Scoped kill switches

The existing [`RiskLimits::kill_switch`](../of_execution_core/src/risk/execution_core_risk.rs#L83) route flag remains valid. The additive
[`KillSwitchRegistry`](src/risk/kill_switch.rs#L719) handles production workflows that need several active,
independently auditable scopes at once:

- global;
- venue;
- route;
- account;
- strategy;
- symbol;
- order type; and
- adapter/session.

```mermaid
stateDiagram-v2
    [*] --> Uncertain
    Uncertain --> Confirmed: restore and confirm state
    Confirmed --> Active: activate switch
    Active --> Cancelling: CancelAll / CancelScope / HardStopAdapter
    Active --> Cleared: RejectNew / ReduceOnly / PauseStrategy clear
    Cancelling --> Cleared: all cancels succeeded
    Cancelling --> ForcedClear: explicit operator override
    Active --> Uncertain: recovery evidence lost
    Cancelling --> Uncertain: recovery evidence lost
    Cleared --> Confirmed
    ForcedClear --> Confirmed
```

[`KillSwitchRegistry::new`](src/risk/kill_switch.rs#L730) starts in
[`KillSwitchStateCertainty::Uncertain`](src/risk/kill_switch.rs#L185), and all new orders fail closed until
the host restores durable state and calls `confirm_state`. Use
[`KillSwitchRegistry::confirmed_empty`](src/risk/kill_switch.rs#L742) only when the host has authoritative
evidence that a new session has no active switches. Mark state uncertain again
whenever WAL, checkpoint, or operator-control recovery is incomplete.

Evaluate a request before normal route risk and before provider I/O:

```rust
use of_execution::{KillSwitchRegistry, KillSwitchSessionId};
use of_execution_core::OrderRequest;

fn can_submit(
    registry: &KillSwitchRegistry,
    request: &OrderRequest,
    signed_position: i64,
) -> bool {
    let session = KillSwitchSessionId::new("fix-order-entry-a").unwrap();
    registry
        .evaluate_request(request, signed_position, session)
        .allow_new_order
}
```

Modes have distinct operational meaning:

- `RejectNew` blocks matching submissions but keeps cancels available;
- `CancelAll` blocks every submission and selects every supplied open order,
  regardless of the scope value;
- `CancelScope` blocks and selects only matching orders;
- `ReduceOnly` permits an order only when side and quantity strictly reduce the
  supplied signed position without crossing through zero;
- `PauseStrategy` blocks matching strategy commands while preserving cancels;
- `HardStopAdapter` selects matching open orders, blocks submissions, marks
  cancel flow unavailable after shutdown, and tells the host to stop the
  adapter/session.

Activation accepts current open-order contexts and writes cancellation targets
to a caller-owned [`KillSwitchAffectedOrderBuffer`](src/risk/kill_switch.rs#L405). The returned
[`KillSwitchEvent`](src/risk/kill_switch.rs#L566) contains the full scope, mode, actor/system source, reason,
timestamp, WAL sequence, affected/captured counts, truncation status, cancel
counts, aggregate outcome, state certainty, and forced-clear status. Journal
the event and each later cancel-progress/clear event before exposing them to
operator tooling.

Cancellation targets and results are bounded and preallocated. A result is
accepted once, only for an order captured at activation. If target output or
internal result capacity is too small, the activation event remains visibly
truncated and cannot reach `AllSucceeded`; clearing then requires a deliberate
forced override. This prevents a partial cancellation list from being mistaken
for a clean kill.

The registry does not call adapters, write a WAL, authenticate operators, or
invent timestamps. Those actions belong to the host because venue APIs,
permissions, durability policies, and adapter shutdown mechanics differ. The
typed outputs make those actions explicit while the matching and decision path
stays allocation-free after construction.

Operational references:

- [CME Globex Kill Switch](https://www.cmegroup.com/tools-information/webhelp/globex-credit-controls/Content/Kill-Switch.html)
- [CFTC automated-trading risk-control discussion](https://www.cftc.gov/LawRegulation/FederalRegister/finalrules/2013-22185.html)

### Production risk engine

[`ProductionRiskEngine`](src/risk/production_risk.rs#L777) is an additive, scoped pre-trade policy engine for
deployments that need controls beyond [`RiskLimits`](../of_execution_core/src/risk/execution_core_risk.rs#L81) and
[`AdvancedRiskLimits`](src/oms/oms_safety.rs#L376). Existing engines, risk traits, request layouts, and
bindings are unchanged. A host opts in by evaluating a canonical
[`ProductionRiskCommand`](src/risk/production_risk.rs#L269) before submitting to [`ExecutionEngine`](src/engine/execution_engine.rs#L16).

Policies compose across global, account, strategy, route, symbol, venue, and
host-defined instrument-group scopes. They evaluate in stable `(priority,
policy_id)` order. Every matching policy is checked so its independent rate
window advances, while the first ordered rejection remains the primary
explanation. An empty policy set or a command matching no policy fails closed.

```mermaid
flowchart LR
  Command[Submit / amend / cancel] --> Context[Authoritative host context]
  Context --> Match[Match ordered scopes]
  Match --> Rates[Update bounded rate windows]
  Rates --> Controls[Operational, PnL, size,<br/>exposure, price, session checks]
  Controls --> Decision[Explainable decision]
  Decision --> Journal{Decision retained?}
  Journal -- No --> Reject[Fail closed]
  Journal -- Yes, allow --> OMS[ExecutionEngine]
  Journal -- Yes, reject --> Audit[Operator / audit path]
```

The limit model covers:

- order quantity and normalized notional;
- projected position, gross exposure, net exposure, and open-order count;
- independent trailing one-second submit/amend and cancel rates;
- reference-price collars and typical-quantity fat-finger limits;
- duplicate client ids, restricted scopes, and host self-trade checks;
- UTC day, overnight, and full-day trading windows;
- strict reduce-only behavior that cannot cross through flat;
- loss and peak-to-current daily drawdown limits; and
- fail-closed market-data, adapter, persistence, and risk-state health gates.

The host supplies [`ProductionRiskContext`](src/risk/production_risk.rs#L379) from its authoritative position,
PnL, market-data, duplicate-id, self-trade, and health stores. The default
context reports unavailable risk state. [`ProductionRiskLimits::conservative`](src/risk/production_risk.rs#L160)
enables operational blocks; [`ProductionRiskLimits::permissive`](src/risk/production_risk.rs#L186) is an
explicit simulation/test profile.

```rust
use of_execution::{
    InMemoryProductionRiskJournal, ProductionRiskCommand,
    ProductionRiskContext, ProductionRiskEngine, ProductionRiskLimits,
    ProductionRiskPolicy, ProductionRiskScope,
};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty,
    OrderRequest, OrderSide, OrderType, RouteId, StrategyId, TimeInForce,
};

let mut limits = ProductionRiskLimits::conservative();
limits.max_order_qty = 50;
limits.max_order_notional = 50_000_000;
limits.max_position_abs = 250;
limits.max_order_rate_per_sec = 1_000;
limits.price_collar_ticks = 20;

let mut risk = ProductionRiskEngine::with_capacity(16);
risk.add_policy(ProductionRiskPolicy::from_id(
    "global-default",
    ProductionRiskScope::Global,
    100,
    limits,
)?)?;

let request = OrderRequest {
    client_order_id: ClientOrderId::new("strategy-a-42")?,
    account_id: AccountId::new("account-a")?,
    route_id: RouteId::new("fix-a")?,
    strategy_id: StrategyId::new("strategy-a")?,
    symbol: ExecutionSymbol::new("XCME", "ESM6")?,
    side: OrderSide::Buy,
    order_type: OrderType::Limit,
    time_in_force: TimeInForce::Day,
    quantity: OrderQty(2),
    limit_price: OrderPrice(5_000),
    stop_price: OrderPrice(0),
    ts_exchange_ns: 0,
    ts_recv_ns: 1_000_000_000,
};
let group = of_execution::RiskInstrumentGroupId::new("equity-index")?;
let command = ProductionRiskCommand::submit(&request, group);
let mut context = ProductionRiskContext::available();
context.reference_price = OrderPrice(4_995);
let mut journal = InMemoryProductionRiskJournal::with_capacity(1_024);
let decision = risk.evaluate_and_record(command, context, &mut journal);
if decision.allowed {
    // Submit `request` through the existing ExecutionEngine.
} else {
    // Persist and expose decision.reason, policy_id, observed, and limit.
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

Construction reserves policy and rate-window storage. Evaluation uses
fixed-size identifiers, mutates only preallocated rate queues, performs no I/O,
and does not read clocks. The caller supplies timestamps and owns
synchronization; one worker should own one mutable risk engine.
[`ProductionRiskEngine::evaluate_and_record`](src/risk/production_risk.rs#L889) records before routing, and
journal failure converts even an allowed result to
[`ProductionRiskReason::DecisionJournalUnavailable`](src/risk/production_risk.rs#L489). Replace the bounded
in-memory journal with a durable implementation in production.

Policy installation rejects empty policy ids, negative signed limits, duplicate
ids, exhausted policy capacity, and rate limits above the documented maximum.
For amend evaluation, current gross and net context must include the order being
replaced; the engine subtracts that existing exposure before adding the
replacement.

Cancels intentionally bypass exposure, market-data, and PnL blocks so
operators can reduce risk during degradation, while their independent
cancel-rate and timestamp controls remain active. Amend context includes the
replaced quantity and price so projected position and exposure are computed
from the delta.

Regulatory design references include the
[SEC Market Access Rule](https://www.sec.gov/rules-regulations/2010/11/risk-management-controls-brokers-dealers-market-access)
and [FINRA market-access guidance](https://www.finra.org/rules-guidance/guidance/reports/2021-finras-examination-and-risk-monitoring-program/market-access-rule).

### Order intent and parent/child lifecycle

[`OrderIntentLifecycle`](src/state/order_intent.rs#L451) is the additive OMS-owned bridge between a strategy or
execution-algorithm decision and venue child orders. It does not alter the
existing single-order [`ExecutionEngine`](src/engine/execution_engine.rs#L16) API and does not make `of_execution`
depend on `of_execution_algos`. Algorithm planners translate their child plans
into [`ExecutionInstruction`](src/state/order_intent.rs#L104) plus quantity, then submit every resulting child
through the existing kill-switch, production-risk, journal, and execution
paths.

```mermaid
flowchart LR
  Strategy[Strategy decision] --> Intent[OrderIntent]
  Algo[Optional algo planner] --> Plan[Child plan]
  Intent --> Tree[OrderIntentLifecycle]
  Plan --> Tree
  Tree --> Child[OmsChildOrder]
  Child --> Controls[Kill switch + risk + WAL]
  Controls --> Engine[ExecutionEngine]
  Engine --> Report[Canonical ExecutionEvent]
  Report --> Tree
  Tree --> Aggregate[Parent fills / leaves / status]
```

[`OrderIntent`](src/state/order_intent.rs#L180) fixes the account, strategy, symbol, side, target quantity,
parent limit, child-size cap, simultaneous open-child cap, participation target,
and release window. [`ExecutionInstruction`](src/state/order_intent.rs#L104) carries route, order type, TIF,
limit/stop price, display/minimum quantity, post-only, and reduce-only intent.
The participation field is declared metadata: the host or algorithm computes
market volume and decides whether a proposed child is eligible. Every child
still receives normal OMS risk; this lifecycle never bypasses it.

```rust
use of_execution::{
    ExecutionInstruction, OmsChildOrderId, OrderIntent, OrderIntentId,
    OrderIntentLifecycle, OmsParentOrderId,
};
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionSymbol, OrderPrice, OrderQty, OrderSide,
    OrderType, RouteId, StrategyId, TimeInForce,
};

let intent = OrderIntent::new(
    OrderIntentId::new("intent-20260809-1")?,
    OmsParentOrderId::new("parent-20260809-1")?,
    AccountId::new("account-a")?,
    StrategyId::new("twap-a")?,
    ExecutionSymbol::new("XCME", "ESM6")?,
    OrderSide::Buy,
    OrderQty(100),
    OrderPrice(5_100),
    OrderQty(10),
    2,
    2_000,
    1_000_000,
    2_000_000,
    900_000,
)?;
let mut tree = OrderIntentLifecycle::new(intent, 128)?;
tree.activate(1, 950_000)?;
let instruction = ExecutionInstruction::new(
    RouteId::new("fix-order-entry-a")?,
    OrderType::Limit,
    TimeInForce::Day,
    OrderPrice(5_095),
);
let child = tree.plan_child(
    2,
    1_000_000,
    OmsChildOrderId::new("parent-1-child-1")?,
    ClientOrderId::new("twap-a-1")?,
    OrderQty(10),
    instruction,
)?;
assert_eq!(child.leaves_qty, OrderQty(10));
# Ok::<(), Box<dyn std::error::Error>>(())
```

The parent state machine supports pending, active, paused, pending-cancel,
completed, cancelled, rejected, failed, and recovering states. Child state
covers planned, submitted, working, partial/full fill, pending cancel,
cancelled, replaced, rejected, expired, and unknown. Mutation sequences are
strictly increasing and caller/WAL supplied; the lifecycle never reads a clock.

Child allocation enforces parent leaves, per-child quantity, total child-record
capacity, simultaneous open-child count, release window, display/minimum
quantity, route identity, order-type price requirements, and side-aware parent
limit. Child records are lifetime-bounded rather than recycled silently, so
undersized capacity fails explicitly.

[`OrderIntentLifecycle::apply_execution_event`](src/state/order_intent.rs#L656) accepts only a matching
account, symbol, route, and client id. A cumulative fill advance must be a
canonical trade whose `last_qty` exactly equals the advance. Parent and child
fill notionals, averages, working quantity, leaves, and completion state update
atomically. Regressing fills and parent overfills leave state unchanged.

[`OrderIntentLifecycle::replace_child`](src/state/order_intent.rs#L587) records old/new lineage and transfers
working allocation only after complete validation. Call it when replacement is
authoritatively accepted or ownership has otherwise transferred; pending venue
replace transport still belongs to [`ExecutionEngine::amend`](src/engine/execution_engine.rs#L385). Late fills on
replaced, cancelled, or expired children remain counted without reopening the
child. Other terminal-state reports fail closed.

Parent cancellation writes stable child-id-ordered targets into caller-owned
[`OmsChildCancelBuffer`](src/state/order_intent.rs#L414). Planned children cancel locally; submitted/working/
unknown children become pending-cancel and produce route/client targets. Output
capacity is checked before any mutation, and selection reuses preallocated
scratch storage. Failed parents retain emergency cancel access.

[`OrderIntentRecoverySnapshot`](src/state/order_intent.rs#L442) sorts child rows for deterministic persistence.
Restore independently validates ids, quantities, leaves, averages, fill
notional, child sequences, indexes, and recomputed parent aggregates. A
non-terminal tree always restores as `Recovering`; the host must reconcile OMS
and venue state before `activate` permits release. Terminal trees stay terminal.

FIX identifiers remain adapter concerns. Hosts may map the intent/parent id to
provider metadata such as `ListID` or a custom field, while every actual child
uses a unique `ClOrdID`. FIX documents `ClOrdID` uniqueness and `ListID` as an
association mechanism in the
[FIX Latest field reference](https://fiximate.fixtrading.org/en/FIX.Latest/fields_sorted_by_name.html).
FINRA also explicitly treats parent/child routing and automated cancellations
as algorithmic trading activity in
[Regulatory Notice 15-06](https://www.finra.org/rules-guidance/notices/15-06).

### Multi-account allocation

[`AllocationGroup`](src/oms/oms_allocation.rs#L83) defines optional post-trade allocation across account,
route, and strategy legs. [`allocate_block_fill`](src/oms/oms_allocation.rs#L163) supports deterministic
average-price block allocation with:

- [`AllocationMethod::Proportional`](src/oms/oms_allocation.rs#L20) using largest-remainder balancing, and
- [`AllocationMethod::Priority`](src/oms/oms_allocation.rs#L22) using priority and target quantities.

[`AllocationReport`](src/oms/oms_allocation.rs#L116) records the balanced allocated quantity, average price, and
per-leg [`AllocationFill`](src/oms/oms_allocation.rs#L100) values. [`reconcile_allocations`](src/oms/oms_allocation.rs#L323) compares expected
and actual fills with allocation-native mismatch classes such as missing actual
fills, unexpected actual fills, quantity mismatch, and price mismatch. These
helpers do not submit child orders or mutate OMS state; hosts decide when to
emit allocations to middle-office, FIX allocation, file export, or accounting
systems.

### Safety policies

[`DisconnectPolicy`](src/oms/oms_safety.rs#L17) describes route behavior during disconnects:

- `Hold`
- `RejectNew`
- `CancelOpenOrders`
- `Freeze`

[`RouteSafetyPolicy`](src/oms/oms_safety.rs#L30) combines disconnect policy, kill switch state, and whether
cancels are allowed while killed.

[`SafetyPolicy`](src/oms/oms_safety.rs#L166) provides a configurable fail-open/fail-closed matrix across
production conditions such as stale market data, degraded persistence, degraded
OMS WAL, checkpoint failure, adapter disconnect, drop-copy disconnect,
reconciliation mismatch, unavailable risk, position ledger mismatch, and route
health degradation.

`SafetyPolicy::fail_closed()` is the default. It rejects new submissions for
active conditions while preserving cancel flow. `SafetyPolicy::fail_open_degraded()`
must be selected explicitly and records every active allowance in
[`SafetyPolicyDecision::fail_open_count`](src/oms/oms_safety.rs#L288). [`evaluate_safety_policy`](src/oms/oms_safety.rs#L309) returns
whether submissions and cancels remain enabled, whether operator approval is
required, and whether the decision is degraded.

### Advanced risk

[`AdvancedRiskLimits`](src/oms/oms_safety.rs#L376) and [`AdvancedRiskGate`](src/oms/oms_safety.rs#L417) add helpers beyond
[`RiskLimits`](../of_execution_core/src/risk/execution_core_risk.rs#L81):

- message-rate limit,
- absolute position limit,
- gross notional limit,
- reduce-only mode,
- basic route limits.

### Position ledger

[`PositionLedger`](src/oms/oms_safety.rs#L528) folds trade execution events into [`Position`](src/oms/oms_safety.rs#L502) values keyed
by [`PositionKey`](src/oms/oms_safety.rs#L517). It tracks net quantity, buy quantity, sell quantity, gross
notional, and average price. It is an OMS-side exposure helper, not a complete
accounting system. Its API and historical behavior remain unchanged.

[`ProductionPositionLedger`](src/state/position_ledger.rs#L642) is the additive authoritative alternative for
pre-trade risk, recovery, and broker/clearing reconciliation. A position is
keyed by account, strategy, venue-native symbol, and settlement currency. It
tracks exact normalized open cost, derived average price, signed quantity,
buy/sell totals, gross realized and marked unrealized PnL, commissions, other
fees, cash adjustments, gross traded notional, contract multiplier, sequence,
and timestamp.

```mermaid
flowchart LR
  Event[Canonical trade ExecutionEvent] --> Fill[Validated LedgerFill]
  Fill --> Dedupe[Scoped identity + sequence gate]
  Dedupe --> Cost[Exact average-cost fold]
  Adjustment[Authorized adjustment] --> Dedupe
  Mark[Mark price] --> Cost
  Cost --> Position[ProductionPosition]
  Position --> Risk[ProductionRiskContext]
  Position --> Checkpoint[Versioned checkpoint]
  External[Broker / clearing positions] --> Reconcile[Bounded reconciliation]
  Position --> Reconcile
```

#### Fill and PnL flow

Use [`LedgerFill::from_execution_event`](src/state/position_ledger.rs#L186) only for canonical
[`ExecutionType::Trade`](../of_execution_core/src/contracts/execution_core_orders.rs#L165) events. The
host supplies strategy, side, settlement currency, contract multiplier,
commission, fees, and a globally monotonic mutation/WAL sequence.

```rust
use of_execution::{
    LedgerCurrency, LedgerFill, LedgerFxRate,
    ProductionPositionLedger, ProductionPositionLedgerConfig,
};
use of_execution_core::{ExecutionEvent, OrderSide, StrategyId};

fn apply_trade(
    ledger: &mut ProductionPositionLedger,
    event: &ExecutionEvent,
    sequence: u64,
) -> Result<i128, Box<dyn std::error::Error>> {
    let fill = LedgerFill::from_execution_event(
        event,
        sequence,
        StrategyId::new("strategy-a")?,
        OrderSide::Buy,
        LedgerCurrency::new("USD")?,
        50, // contract multiplier
        125, // commission in normalized USD units
        25, // clearing/exchange fees
    )?;
    let result = ledger.apply_fill(fill)?;
    Ok(result.realized_pnl_delta)
}

let config = ProductionPositionLedgerConfig::new(4_096, 1_000_000, 16_384);
let mut ledger = ProductionPositionLedger::new(config);
// `apply_trade(&mut ledger, &trade_event, wal_sequence)?`;
let usd_to_base = LedgerFxRate::new(1, 1)?;
assert_eq!(usd_to_base.convert(10), 10);
# let _ = &mut ledger;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Open cost is retained exactly as `i128`; `average_price` is derived and may be
truncated only for display. Closing fills allocate exact retained cost, so
fractional average-price remainder is not lost from eventual realized PnL.
Long, short, partial close, flat, and reversal paths use one deterministic
average-cost method. `net_realized_pnl` subtracts commissions and fees and adds
cash adjustments; `total_pnl` also adds unrealized PnL. [`LedgerFxRate`](src/state/position_ledger.rs#L107) uses a
positive rational instead of floating point for caller-selected base-currency
conversion.

Execution identity is scoped by route, account, symbol, and provider execution
id. Adjustment identity is scoped by position key. These identities are never
evicted during a ledger session: if configured identity capacity is exhausted,
the mutation fails closed instead of weakening deduplication. Diagnostic fill
attribution is separately bounded and may retain only the newest configured
records.

#### Adjustments and corporate actions

[`LedgerAdjustment`](src/state/position_ledger.rs#L297) represents opening balances, trade corrections,
corporate actions, manual changes, and cash effects. Builders make quantity,
resulting average price, PnL, cost, cash, and multiplier changes explicit.
The ledger does not authorize an adjustment: the host must authenticate the
operator/system source and journal the command before application. A zero-to-
open or cross-zero adjustment requires an average-price override, and failed
validation leaves state unchanged. Quantity adjustments change position and
cost basis but do not masquerade as executed `buy_qty` or `sell_qty` volume.

#### Checkpoint and recovery

[`PositionLedgerCheckpoint`](src/state/position_ledger.rs#L1083) contains sorted positions, the complete retained
deduplication set, recent attribution, last sequence, schema version, and
checksum. [`ProductionPositionLedger::restore`](src/state/position_ledger.rs#L1167) validates the complete payload
and configured capacities before returning state.

[`FilePositionLedgerCheckpointStore`](src/state/position_ledger.rs#L1350) writes a temporary file, optionally
syncs it, atomically renames it, optionally syncs the parent directory, and
prunes by checkpoint id. Existing ids are not overwritten. Corrupt,
unsupported, oversized, duplicate-key, inconsistent-cost, or sequence-invalid
checkpoints fail closed. Replay only ledger mutations after the checkpoint's
`last_sequence`.

#### External reconciliation

[`reconcile_production_positions`](src/state/position_ledger.rs#L2038) compares local state with broker, clearing,
venue, or independent drop-copy [`ExternalPositionSnapshot`](src/state/position_ledger.rs#L1820) rows. It reports
local-only, external-only, duplicate source keys, net quantity, average price,
multiplier, realized PnL, commission, and fee differences under explicit
absolute tolerances. The function never mutates the ledger and never silently
truncates its caller-owned [`PositionReconciliationBuffer`](src/state/position_ledger.rs#L1970).

This API follows the separation in the FIX position-maintenance model: trade
reports update local state, while independent position reports establish an
external reconciliation boundary. Useful references are the
[FIX Latest Position Report definition](https://fiximate.fixtrading.org/en/FIX.Latest/tag35.html)
and [IBKR realized/unrealized cost-basis guidance](https://guides.interactivebrokers.com/rg/reportguide/realized&unrealizedperformancesummary_default.htm).

All fill, mark, and adjustment operations are single-owner and perform no file
I/O, clock reads, serialization, logging, or callbacks. Pre-size position,
identity, and attribution capacities before starting the execution worker.
Checkpointing and reconciliation are control-plane operations and may allocate.

### Normalization

[`VenueOrderCapabilities`](src/oms/oms_telemetry.rs#L16) and [`normalize_order_type`](src/oms/oms_telemetry.rs#L63) validate canonical
order type and TIF choices against provider capabilities. Unsupported order
types and TIFs return structured [`RiskRejectReason`](../of_execution_core/src/risk/execution_core_risk.rs#L17) values from
[`of_execution_core`](../of_execution_core/README.md).

### Telemetry

[`ExecutionTelemetry`](src/oms/oms_telemetry.rs#L95) tracks counts and latency totals. It is intentionally
small so deployments can export metrics to Prometheus, statsd, OpenTelemetry,
or internal systems without making this crate depend on any one telemetry
stack.

For production service-level indicators, [`ExecutionSloCollector`](src/operations/execution_slo.rs#L605) adds a
fixed-memory, single-owner collector. Its observation path performs no heap
allocation, locking, clock reads, formatting, serialization, or exporter I/O.
It tracks:

- submit-to-send, send-to-ack, submit-to-ack, cancel-to-ack,
  replace-to-ack, fill, recovery, and drop-copy latency;
- submit, cancel, and replace reject rates in parts per million;
- current/maximum adapter, command, and event queue depth;
- current/maximum WAL sequence lag, durable-WAL age, checkpoint age, and
  reconciliation mismatch count; and
- route-health observations/transitions and operational sample count.

Latency populations use [`ExecutionLatencyHistogram`](src/operations/execution_slo.rs#L370), a 257-bucket
logarithmic histogram with four sub-buckets per power-of-two range. Exact
count, minimum, maximum, and integer mean accompany bounded p50, p95, and p99
bucket-upper-bound estimates. The collector retains no individual samples.

```rust
use of_execution::{
    ExecutionLatencyKind, ExecutionOperationalObservation, ExecutionQueueKind,
    ExecutionRouteHealth, ExecutionSloCollector, ExecutionSloTargets,
    ExecutionSubmitObservation, ExecutionSubmitOutcome,
};

let mut metrics = ExecutionSloCollector::new();
metrics.observe_submit(
    ExecutionSubmitObservation::new(1_000, 1_100, 1_500, ExecutionSubmitOutcome::Ack)
        .with_fill_ns(2_000),
)?;
metrics.observe_operational(
    ExecutionOperationalObservation::new(10_000)
        .with_queue_depths(2, 1, 0)
        .with_wal_progress(100, 100, Some(9_900))
        .with_checkpoint_ns(9_000)
        .with_reconciliation_mismatches(0)
        .with_route_health(ExecutionRouteHealth::Healthy)
        .with_drop_copy_lag_ns(50),
)?;

let snapshot = metrics.snapshot();
let report = snapshot.evaluate(
    ExecutionSloTargets::new()
        .with_latency_p99_ns(ExecutionLatencyKind::SubmitToAck, 1_000)
        .with_queue_depth(ExecutionQueueKind::Adapter, 16)
        .with_reject_rate_ppm(10_000)
        .with_healthy_route_required(true),
);
assert!(report.is_compliant());
# Ok::<(), of_execution::ExecutionMetricsError>(())
```

All timestamps in a latency observation must share one host-monotonic clock
domain. Do not subtract an exchange clock from a host clock directly; validate
and attribute it with [`ExecutionTimestampTrace`](src/oms/oms_telemetry.rs#L205) first. Build one collector
per stable route/account scope, snapshot it off the command path, and map the
typed values to a host exporter. This prevents unbounded route, symbol, client,
or order identifiers from becoming high-cardinality metric labels.

The design follows the separation between collection and export described by
the [OpenTelemetry Metrics SDK](https://opentelemetry.io/docs/specs/otel/metrics/sdk/),
the [Prometheus histogram guidance](https://prometheus.io/docs/practices/histograms/),
and [Google SRE SLO guidance](https://sre.google/workbook/implementing-slos/).

### Clock and timestamp discipline

[`ExecutionTimestampTrace`](src/oms/oms_telemetry.rs#L205) is an optional, host-owned timestamp envelope for
production execution workflows. It tracks:

- strategy decision time,
- OMS receive time,
- WAL append time,
- adapter send time,
- exchange/venue time,
- OMS report receive time,
- drop-copy receive time, and
- checkpoint time.

[`TimestampSource`](src/oms/oms_telemetry.rs#L136) and [`ExecutionTimestampSources`](src/oms/oms_telemetry.rs#L183) record where those values
came from, such as host software clocks, monotonic clocks, hardware clocks,
venues, journals, drop copy, or checkpoint stores. The trace can produce
[`ExecutionLatencyAttribution`](src/oms/oms_telemetry.rs#L369) without forcing the engine to read clocks on
every command.

[`TimestampDisciplineConfig`](src/oms/oms_telemetry.rs#L391) and [`TimestampDisciplineReport`](src/oms/oms_telemetry.rs#L443) validate known
internal timestamps for monotonic order and compare venue timestamps with OMS
report receive time for clock-skew checks. The helpers are additive and do not
change existing `repr(C)` request or event layouts.

### Sharding

[`ShardRouter`](src/oms/oms_routing.rs#L37) maps [`ShardKey`](src/oms/oms_routing.rs#L16) values to deterministic shard indexes.
Sharding should preserve order lifecycle ordering within a route/account/symbol
scope while allowing independent scopes to run on separate workers.

### Throttling

[`OrderThrottle`](src/oms/oms_routing.rs#L77) is a token-bucket style helper:

- `new(capacity, refill_per_sec)`
- `allow(now_ns)`
- `tokens()`

Use it before enqueueing commands when a venue or broker has strict message
limits.

### Replay simulation

[`ReplayDecision`](src/oms/oms_routing.rs#L126), [`ReplayResult`](src/oms/oms_routing.rs#L135), and [`replay_simulated_oms`](src/oms/oms_routing.rs#L143) support
deterministic strategy decision replay using the simulated adapter.

### Provider adapter SDK helpers

[`ProviderAdapterContext`](src/oms/oms_routing.rs#L173), [`ExecutionAdapterFactory`](src/oms/oms_routing.rs#L183), and
[`ProviderAdapterSdk`](src/oms/oms_routing.rs#L198) provide reusable scaffolding for adapter authors.

## Error Model

[`ExecutionError`](src/engine/execution_contract.rs#L19) variants:

- `Disconnected`
- `BufferFull`
- `RouteNotFound`
- `RiskRejected`
- `Core`
- `Adapter`
- `Journal`

[`ConcurrentExecutionError`](src/engine/execution_concurrent.rs#L137) variants:

- `Backpressure`
- `Disconnected`
- `Stopped`
- `WorkerPanic`
- `Execution`

Risk rejection is not an adapter failure. It is a structured local decision,
usually accompanied by a rejection event.

## Low-Latency Notes

- Use typed requests, not JSON, on the command path.
- Keep adapter output in caller-owned [`ExecutionEventBuffer`](src/engine/execution_contract.rs#L60) values.
- Prefer bounded queues for worker and fanout paths.
- Apply pre-trade risk before provider I/O.
- Keep one owner for order-state mutation.
- Do not call strategy code while holding adapter locks.
- Export metrics out of band rather than formatting strings on the hot path.

## When To Use Which API

Use [`ExecutionEngine`](src/engine/execution_engine.rs#L16) when:

- you are writing Rust,
- one owner thread already exists,
- deterministic synchronous control is desired,
- you are building tests, replay harnesses, or simulations.

Use [`ConcurrentExecutionEngine`](src/engine/execution_concurrent.rs#L328) when:

- many producer threads submit commands,
- explicit queue backpressure matters,
- one worker should own adapter and order state,
- you do not want to depend on Tokio.

Use the C/Python/Java concurrent bindings when:

- host-language code needs non-blocking command queueing,
- host code should poll command reports,
- native code should preserve deterministic state internally.

## What This Crate Does Not Do

This crate does not:

- implement a live provider transport,
- parse FIX/REST/WebSocket messages,
- provide financial advice,
- guarantee venue-side execution behavior,
- replace broker-side risk controls,
- make the dashboard secure for remote production access.

Use `of_execution_adapters` for reusable provider scaffolds, and implement
custom [`ExecutionAdapter`](src/engine/execution_contract.rs#L239) types for broker-specific behavior.

## Related References

- [`of_execution_core`](../of_execution_core/README.md) defines the canonical
  order, report, identifier, and state-machine contracts consumed here.
- [`of_execution_adapters`](../of_execution_adapters/README.md) documents the
  FIX transport adapter and venue extension boundary.
- [`of_fix`](../of_fix/README.md) documents FIX framing and session recovery.

## Source organization

[`src/lib.rs`](src/lib.rs) defines the public facade and re-exports the crate's
API. Each implementation file owns a focused part of execution; test files
included by the facade and OMS module are mapped separately.

| Area | Source and tests | Responsibility |
| --- | --- | --- |
| Public facade | [`src/lib.rs`](src/lib.rs) | Declares engine, OMS, operation, risk, safety, and state modules; re-exports public contracts and includes facade tests. |
| Engine | [`engine/execution_contract.rs`](src/engine/execution_contract.rs), [`engine/execution_engine.rs`](src/engine/execution_engine.rs), [`engine/execution_sim.rs`](src/engine/execution_sim.rs), [`engine/execution_concurrent.rs`](src/engine/execution_concurrent.rs) | Adapter and journal contracts, route configuration, synchronous order lifecycle, simulation, and the bounded single-worker wrapper. |
| OMS composition | [`oms/oms.rs`](src/oms/oms.rs) | Connects OMS submodules, shared internal helpers, and OMS-specific test inclusion. |
| OMS allocation and identity | [`oms/oms_allocation.rs`](src/oms/oms_allocation.rs), [`oms/oms_foundation.rs`](src/oms/oms_foundation.rs) | Block-fill allocation and shared identifiers, correlation, event fanout, and lifecycle contracts. |
| OMS journal and recovery | [`oms/oms_journal.rs`](src/oms/oms_journal.rs), [`oms/oms_recovery.rs`](src/oms/oms_recovery.rs) | Durable command/event journals, WAL framing and replay, checkpoint storage, state reconstruction, and recovery readiness. |
| OMS reconciliation and routing | [`oms/oms_reconciliation.rs`](src/oms/oms_reconciliation.rs), [`oms/oms_routing.rs`](src/oms/oms_routing.rs) | Order/report reconciliation, policy evaluation, canonical event mapping, and route-scoped command handling. |
| OMS safety and telemetry | [`oms/oms_safety.rs`](src/oms/oms_safety.rs), [`oms/oms_telemetry.rs`](src/oms/oms_telemetry.rs) | Disconnect/safety policies, order-type normalization, timestamp provenance, and latency attribution. |
| Incident operations | [`operations/audit_bundle.rs`](src/operations/audit_bundle.rs), [`operations/certification_venue.rs`](src/operations/certification_venue.rs), [`operations/execution_slo.rs`](src/operations/execution_slo.rs), [`operations/operator_control.rs`](src/operations/operator_control.rs) | Verifiable incident exports, deterministic venue certification, execution service-level evidence, and authorized operator actions. |
| Risk controls | [`risk/kill_switch.rs`](src/risk/kill_switch.rs), [`risk/production_risk.rs`](src/risk/production_risk.rs) | Scoped kill-switch state and cancellation decisions, plus journaled production-risk policy evaluation. |
| Readiness admission | [`safety/consumer_gate.rs`](src/safety/consumer_gate.rs) | Opt-in readiness checks before new orders and amendments. |
| Drop copy and idempotency | [`state/drop_copy.rs`](src/state/drop_copy.rs), [`state/idempotency.rs`](src/state/idempotency.rs) | Independent execution-report observation and duplicate-command/report protection. |
| Order and position state | [`state/order_intent.rs`](src/state/order_intent.rs), [`state/position_ledger.rs`](src/state/position_ledger.rs) | Parent/child order intent lifecycle and production position, fill, adjustment, checkpoint, and reconciliation state. |
| OMS reconciliation state | [`state/reconciliation.rs`](src/state/reconciliation.rs) | Evidence watermarks, bounded findings, policy decisions, and multi-source reconciliation cycles. |
| Facade tests | [`testing/execution_tests.rs`](src/testing/execution_tests.rs) | Tests for core execution contracts and flows; included from [`src/lib.rs`](src/lib.rs). |
| OMS tests | [`testing/oms_tests.rs`](src/testing/oms_tests.rs) | OMS behavior tests; included from [`oms/oms.rs`](src/oms/oms.rs). |
| Co-located tests | Modules marked with `#[cfg(test)]` in the source table above | Focused invariant and failure-path tests remain beside their owning state machine or subsystem. |

## Opt-in scoped consumer readiness

Use the re-exported [`readiness`](src/lib.rs#L84) contract ([`of_readiness`](../of_readiness/README.md)) to register immutable
source/partition/venue/instrument/profile scopes. Retain the trusted authority and
clone consumer handles into `configure_consumer_gate` before starting the engine.
The runtime closes scopes on start, stop, recovery, failure, bad event quality,
reset and unsubscribe; transport/global external-feed failures close all scopes.
Fresh metadata and a validated recovery barrier must be published after startup.
Legacy `mark_market_data_ready` and a permissive strategy quality gate cannot
open consumer admission.

The controller must read the actual pinned-profile metadata/recovery owners,
validate their generation, freshness, recovery anchor and permission decisions,
call `begin_recovery`, construct epoch-bound evidence, then prepare and publish.
Revoke before any metadata, permission, source or session replacement. Evidence
is a trusted-host attestation, not artifact authentication, venue entitlement or
an automatic network-recovery service. Use one shared scope for the market-data
engine and each execution route consuming that exact feed partition/instrument.

Read `of_runtime::Engine::readiness_signal_snapshot` and pass its stamp to execution's
`submit_with_readiness`/`amend_with_readiness`. Concurrent users pass it through
`command_sender().send_with_readiness` or `try_send_with_readiness`; the worker
rechecks readiness after queue residence. Missing, stale, foreign, expired or
forbidden evidence blocks before order journal, OMS, output or adapter mutation.
Readiness failures use the existing `SymbolDisabled` risk result; inspect
`last_readiness_rejection` for the typed cause on the synchronous engine. Risk
rejection counters advance. Cancels and reconciliation retain their contracts.

Reopening does not revive cached signals or queued stamps; evaluate a new trade.
The runtime's legacy signal getter returns `Blocked` for closed or unknown gated
symbols and explanations are unavailable for stale epochs. Analytics can continue
while signal callbacks are blocked. Admissions hold no lock over caller code or
I/O; operations already admitted may finish after revocation. The final consumer
must validate the copied stamp. Unwinding while admitted revokes the scope.
Ungated engines retain their existing behavior and APIs.

Legacy readiness snapshots and runtime state hashes retain their existing scope;
they do not replace current stamped consumer admission.
