# `of_execution_core`

[![Crates.io](https://img.shields.io/crates/v/of_execution_core.svg)](https://crates.io/crates/of_execution_core)
[![Docs.rs](https://docs.rs/of_execution_core/badge.svg)](https://docs.rs/of_execution_core)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

`of_execution_core` is the canonical execution-domain model for Orderflow.
It contains the low-level types used by the order-management and execution
layers: fixed-size identifiers, typed order requests, execution reports,
order-state transitions, and pre-trade risk contracts.

This crate is intentionally small. It has no broker SDKs, no sockets, no worker
threads, no JSON payloads, and no dependency on the market-data analytics
runtime. Higher-level crates build on it:

- `of_execution` adds routes, adapters, journals, simulated execution,
  concurrency, and OMS helpers.
- `of_execution_adapters` adds optional provider adapter scaffolds.
- `of_ffi_c`, Python, and Java expose execution APIs through additive handles
  and classes.

## What's New in 0.2.1

Version `0.2.1` refreshes this package reference for the coordinated Orderflow
`0.6.1` maintenance release. It contains no Rust API or behavior changes.

## What's New in 0.2.0

`of_execution_core 0.1.0` was published with Orderflow `0.4.0`. Version
`0.2.0` added the reusable execution WAL frame layer while preserving
the existing identifier, request, report, state-machine, and risk APIs.

Version `0.2.0` was published with Orderflow `0.6.0`. See the
[release notes](../../RELEASE_NOTES.md) for the coordinated package matrix.

The new WAL surface provides bounded headers, record-kind classification,
sequence and segment identifiers, explicit sync policy, borrowed record views,
replay cursors, checksum validation, and integrity reports. It is a storage
primitive for higher-level journals; it does not open files, spawn workers, or
own an OMS.

Compatibility expectations:

- all public APIs are intended to be additive where possible;
- provider adapters should pin compatible `0.2.x` versions of this crate while
  the execution trait family matures;
- analytics crates do not depend on this crate;
- bindings expose these concepts through additive execution handles/classes,
  not by changing existing analytics types.

## Design Goals

- Keep hot-path order data as typed structs, not dynamic maps.
- Use fixed-size ASCII identifiers instead of heap-owned strings.
- Use integer-normalized prices and quantities.
- Preserve deterministic, auditable state transitions.
- Keep provider-specific behavior outside the core schema.
- Make pre-trade risk decisions structured and testable.
- Keep the model suitable for Rust, C ABI, Python, and Java integration.

## Public API Reference

This index links every public type and module-level item to its declaration, and each public field, enum variant, method, or associated constant to its exact declaration or implementation. Descriptions summarize the source documentation.

### [`src/contracts/execution_core_foundation.rs`](src/contracts/execution_core_foundation.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `const` [`EXECUTION_TEXT_CAP`](src/contracts/execution_core_foundation.rs#L16) | Maximum bytes reserved for a fixed-width execution identifier. | No public members. |
| `const` [`EXECUTION_WAL_MAGIC`](src/contracts/execution_core_foundation.rs#L18) | Magic value written at the start of every execution WAL frame. | No public members. |
| `const` [`EXECUTION_WAL_VERSION`](src/contracts/execution_core_foundation.rs#L20) | Binary execution WAL frame version. | No public members. |
| `const` [`EXECUTION_WAL_HEADER_LEN`](src/contracts/execution_core_foundation.rs#L22) | Encoded execution WAL header length in bytes. | No public members. |
| `const` [`EXECUTION_WAL_MAX_PAYLOAD_LEN`](src/contracts/execution_core_foundation.rs#L24) | Maximum payload bytes accepted by the execution WAL frame helpers. | No public members. |
| `struct` [`FixedAscii`](src/contracts/execution_core_foundation.rs#L29) | Fixed-size ASCII field used for low-allocation identifiers. | [`FixedAscii::empty`](src/contracts/execution_core_foundation.rs#L36) — Creates an empty fixed ASCII value.<br>[`FixedAscii::new`](src/contracts/execution_core_foundation.rs#L50) — Creates a fixed ASCII value from value.<br>[`FixedAscii::as_str`](src/contracts/execution_core_foundation.rs#L70) — Returns the identifier as a string slice.<br>[`FixedAscii::capacity`](src/contracts/execution_core_foundation.rs#L76) — Returns the fixed field capacity in bytes.<br>[`FixedAscii::is_empty`](src/contracts/execution_core_foundation.rs#L81) — Returns true when the identifier is empty. |
| `type` [`ClientOrderId`](src/contracts/execution_core_foundation.rs#L119) | Client-assigned order identifier. | No public members. |
| `type` [`VenueOrderId`](src/contracts/execution_core_foundation.rs#L121) | Venue-assigned order identifier. | No public members. |
| `type` [`ExecutionId`](src/contracts/execution_core_foundation.rs#L123) | Venue execution/fill identifier. | No public members. |
| `type` [`AccountId`](src/contracts/execution_core_foundation.rs#L125) | Trading account identifier. | No public members. |
| `type` [`RouteId`](src/contracts/execution_core_foundation.rs#L127) | Execution route identifier. | No public members. |
| `type` [`StrategyId`](src/contracts/execution_core_foundation.rs#L129) | Strategy identifier used for attribution. | No public members. |
| `type` [`VenueId`](src/contracts/execution_core_foundation.rs#L131) | Venue identifier used by execution routing. | No public members. |
| `type` [`InstrumentId`](src/contracts/execution_core_foundation.rs#L133) | Instrument identifier in venue/native format. | No public members. |
| `type` [`ExecutionText`](src/contracts/execution_core_foundation.rs#L135) | Bounded diagnostic text. | No public members. |
| `enum` [`ExecutionCoreError`](src/contracts/execution_core_foundation.rs#L139) | Execution-core error. | [`ExecutionCoreError::IdentifierTooLong`](src/contracts/execution_core_foundation.rs#L141) — Fixed-size identifier capacity was exceeded.<br>[`ExecutionCoreError::NonAsciiIdentifier`](src/contracts/execution_core_foundation.rs#L148) — Identifier contained a non-ASCII byte.<br>[`ExecutionCoreError::InvalidQuantity`](src/contracts/execution_core_foundation.rs#L150) — Order quantity must be positive for the requested operation.<br>[`ExecutionCoreError::InvalidPrice`](src/contracts/execution_core_foundation.rs#L152) — Price must be positive for price-bearing orders.<br>[`ExecutionCoreError::InvalidTransition`](src/contracts/execution_core_foundation.rs#L154) — State transition is not valid for the current order state. |
| `enum` [`WalChecksumField`](src/contracts/execution_core_foundation.rs#L176) | Execution WAL record checksum category. | [`WalChecksumField::Header`](src/contracts/execution_core_foundation.rs#L178) — Header checksum mismatch.<br>[`WalChecksumField::Payload`](src/contracts/execution_core_foundation.rs#L180) — Payload checksum mismatch. |
| `enum` [`ExecutionWalError`](src/contracts/execution_core_foundation.rs#L186) | Error returned by execution WAL frame helpers. | [`ExecutionWalError::BufferTooSmall`](src/contracts/execution_core_foundation.rs#L188) — Output buffer was too small.<br>[`ExecutionWalError::PayloadTooLarge`](src/contracts/execution_core_foundation.rs#L195) — Payload exceeds the WAL frame encoding limit.<br>[`ExecutionWalError::InvalidMagic`](src/contracts/execution_core_foundation.rs#L202) — Frame magic did not match [`EXECUTION_WAL_MAGIC`](src/contracts/execution_core_foundation.rs#L18).<br>[`ExecutionWalError::UnsupportedVersion`](src/contracts/execution_core_foundation.rs#L207) — Frame version is not supported by this crate.<br>[`ExecutionWalError::InvalidHeaderLength`](src/contracts/execution_core_foundation.rs#L214) — Encoded header length is not supported.<br>[`ExecutionWalError::UnknownRecordKind`](src/contracts/execution_core_foundation.rs#L221) — Record kind discriminant is unknown.<br>[`ExecutionWalError::ChecksumMismatch`](src/contracts/execution_core_foundation.rs#L226) — Header or payload checksum did not match.<br>[`ExecutionWalError::TruncatedFrame`](src/contracts/execution_core_foundation.rs#L235) — Frame ended before the declared record length.<br>[`ExecutionWalError::SequenceRegression`](src/contracts/execution_core_foundation.rs#L242) — WAL sequence moved backward or repeated during strict replay.<br>[`ExecutionWalError::SequenceGap`](src/contracts/execution_core_foundation.rs#L249) — WAL sequence skipped a value during strict replay. |
| `struct` [`WalSequence`](src/contracts/execution_core_foundation.rs#L311) | Monotonic execution WAL sequence number. | [`WalSequence::0`](src/contracts/execution_core_foundation.rs#L311) — Public tuple field 0.<br>[`WalSequence::next`](src/contracts/execution_core_foundation.rs#L315) — Returns the next sequence using saturating arithmetic. |
| `struct` [`WalSegmentId`](src/contracts/execution_core_foundation.rs#L323) | Execution WAL segment identifier. | [`WalSegmentId::0`](src/contracts/execution_core_foundation.rs#L323) — Public tuple field 0. |
| `enum` [`WalRecordKind`](src/contracts/execution_core_foundation.rs#L329) | Execution WAL record kind. | [`WalRecordKind::CommandSubmit`](src/contracts/execution_core_foundation.rs#L331) — New-order command payload.<br>[`WalRecordKind::CommandCancel`](src/contracts/execution_core_foundation.rs#L333) — Cancel command payload.<br>[`WalRecordKind::CommandAmend`](src/contracts/execution_core_foundation.rs#L335) — Amend/cancel-replace command payload.<br>[`WalRecordKind::ExecutionEvent`](src/contracts/execution_core_foundation.rs#L337) — Venue or local execution-event payload.<br>[`WalRecordKind::RiskReject`](src/contracts/execution_core_foundation.rs#L339) — Local risk rejection payload.<br>[`WalRecordKind::RecoveryEvent`](src/contracts/execution_core_foundation.rs#L341) — Recovery or venue-restatement payload.<br>[`WalRecordKind::CheckpointMarker`](src/contracts/execution_core_foundation.rs#L343) — Marker tying the WAL to a durable checkpoint.<br>[`WalRecordKind::SegmentSeal`](src/contracts/execution_core_foundation.rs#L345) — Marker sealing a segment.<br>[`WalRecordKind::Heartbeat`](src/contracts/execution_core_foundation.rs#L347) — Liveness record with no state transition. |
### [`src/contracts/execution_core_orders.rs`](src/contracts/execution_core_orders.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`ExecutionSymbol`](src/contracts/execution_core_orders.rs#L17) | Execution symbol in venue-native format. | [`ExecutionSymbol::venue`](src/contracts/execution_core_orders.rs#L19) — Venue/exchange identifier.<br>[`ExecutionSymbol::instrument`](src/contracts/execution_core_orders.rs#L21) — Venue-native instrument symbol.<br>[`ExecutionSymbol::new`](src/contracts/execution_core_orders.rs#L30) — Creates a symbol from ASCII venue and instrument identifiers. |
| `struct` [`OrderQty`](src/contracts/execution_core_orders.rs#L41) | Integer-normalized order quantity. | [`OrderQty::0`](src/contracts/execution_core_orders.rs#L41) — Public tuple field 0.<br>[`OrderQty::new`](src/contracts/execution_core_orders.rs#L49) — Creates a positive order quantity. |
| `struct` [`OrderPrice`](src/contracts/execution_core_orders.rs#L60) | Integer-normalized order price. | [`OrderPrice::0`](src/contracts/execution_core_orders.rs#L60) — Public tuple field 0.<br>[`OrderPrice::new`](src/contracts/execution_core_orders.rs#L68) — Creates a positive order price. |
| `enum` [`OrderSide`](src/contracts/execution_core_orders.rs#L79) | Buy/sell order side. | [`OrderSide::Buy`](src/contracts/execution_core_orders.rs#L81) — Buy order.<br>[`OrderSide::Sell`](src/contracts/execution_core_orders.rs#L83) — Sell order. |
| `enum` [`OrderType`](src/contracts/execution_core_orders.rs#L89) | Supported canonical order types. | [`OrderType::Market`](src/contracts/execution_core_orders.rs#L91) — Market order.<br>[`OrderType::Limit`](src/contracts/execution_core_orders.rs#L93) — Limit order.<br>[`OrderType::Stop`](src/contracts/execution_core_orders.rs#L95) — Stop order.<br>[`OrderType::StopLimit`](src/contracts/execution_core_orders.rs#L97) — Stop-limit order. |
| `enum` [`TimeInForce`](src/contracts/execution_core_orders.rs#L103) | Time-in-force policy. | [`TimeInForce::Day`](src/contracts/execution_core_orders.rs#L105) — Day order.<br>[`TimeInForce::Gtc`](src/contracts/execution_core_orders.rs#L107) — Good-till-cancelled order.<br>[`TimeInForce::Ioc`](src/contracts/execution_core_orders.rs#L109) — Immediate-or-cancel order.<br>[`TimeInForce::Fok`](src/contracts/execution_core_orders.rs#L111) — Fill-or-kill order.<br>[`TimeInForce::Gtd`](src/contracts/execution_core_orders.rs#L113) — Good-till-date order. |
| `enum` [`OrderStatus`](src/contracts/execution_core_orders.rs#L119) | FIX-style canonical order status. | [`OrderStatus::PendingNew`](src/contracts/execution_core_orders.rs#L121) — Local request is pending submission/acknowledgement.<br>[`OrderStatus::New`](src/contracts/execution_core_orders.rs#L123) — Venue accepted the live order.<br>[`OrderStatus::PartiallyFilled`](src/contracts/execution_core_orders.rs#L125) — Order has at least one fill and remaining leaves quantity.<br>[`OrderStatus::Filled`](src/contracts/execution_core_orders.rs#L127) — Order is fully filled.<br>[`OrderStatus::PendingCancel`](src/contracts/execution_core_orders.rs#L129) — Cancel request is pending.<br>[`OrderStatus::Cancelled`](src/contracts/execution_core_orders.rs#L131) — Order is cancelled.<br>[`OrderStatus::PendingReplace`](src/contracts/execution_core_orders.rs#L133) — Cancel/replace request is pending.<br>[`OrderStatus::Replaced`](src/contracts/execution_core_orders.rs#L135) — Order was replaced.<br>[`OrderStatus::Rejected`](src/contracts/execution_core_orders.rs#L137) — Order was rejected.<br>[`OrderStatus::Expired`](src/contracts/execution_core_orders.rs#L139) — Order expired.<br>[`OrderStatus::Suspended`](src/contracts/execution_core_orders.rs#L141) — Order is suspended.<br>[`OrderStatus::Unknown`](src/contracts/execution_core_orders.rs#L143) — Order state could not be reconciled.<br>[`OrderStatus::is_terminal`](src/contracts/execution_core_orders.rs#L148) — Returns true when no further venue activity is expected. |
| `enum` [`ExecutionType`](src/contracts/execution_core_orders.rs#L159) | Canonical execution report purpose. | [`ExecutionType::Ack`](src/contracts/execution_core_orders.rs#L161) — Order accepted.<br>[`ExecutionType::Reject`](src/contracts/execution_core_orders.rs#L163) — Order rejected.<br>[`ExecutionType::Trade`](src/contracts/execution_core_orders.rs#L165) — Trade/fill report.<br>[`ExecutionType::CancelPending`](src/contracts/execution_core_orders.rs#L167) — Cancel request accepted or pending.<br>[`ExecutionType::CancelAck`](src/contracts/execution_core_orders.rs#L169) — Cancel completed.<br>[`ExecutionType::CancelReject`](src/contracts/execution_core_orders.rs#L171) — Cancel request rejected.<br>[`ExecutionType::ReplacePending`](src/contracts/execution_core_orders.rs#L173) — Replace request accepted or pending.<br>[`ExecutionType::ReplaceAck`](src/contracts/execution_core_orders.rs#L175) — Replace completed.<br>[`ExecutionType::ReplaceReject`](src/contracts/execution_core_orders.rs#L177) — Replace request rejected.<br>[`ExecutionType::Expire`](src/contracts/execution_core_orders.rs#L179) — Order expired.<br>[`ExecutionType::Status`](src/contracts/execution_core_orders.rs#L181) — Status-only report.<br>[`ExecutionType::Restated`](src/contracts/execution_core_orders.rs#L183) — Recovered or restated state.<br>[`ExecutionType::AdapterDegraded`](src/contracts/execution_core_orders.rs#L185) — Adapter degradation report. |
| `struct` [`OrderRequest`](src/contracts/execution_core_orders.rs#L191) | New order request. | [`OrderRequest::client_order_id`](src/contracts/execution_core_orders.rs#L193) — Client order id.<br>[`OrderRequest::account_id`](src/contracts/execution_core_orders.rs#L195) — Trading account.<br>[`OrderRequest::route_id`](src/contracts/execution_core_orders.rs#L197) — Execution route.<br>[`OrderRequest::strategy_id`](src/contracts/execution_core_orders.rs#L199) — Strategy attribution id.<br>[`OrderRequest::symbol`](src/contracts/execution_core_orders.rs#L201) — Target symbol.<br>[`OrderRequest::side`](src/contracts/execution_core_orders.rs#L203) — Order side.<br>[`OrderRequest::order_type`](src/contracts/execution_core_orders.rs#L205) — Order type.<br>[`OrderRequest::time_in_force`](src/contracts/execution_core_orders.rs#L207) — Time-in-force.<br>[`OrderRequest::quantity`](src/contracts/execution_core_orders.rs#L209) — Requested quantity.<br>[`OrderRequest::limit_price`](src/contracts/execution_core_orders.rs#L211) — Limit price, or zero for orders without limit price.<br>[`OrderRequest::stop_price`](src/contracts/execution_core_orders.rs#L213) — Stop price, or zero for orders without stop price.<br>[`OrderRequest::ts_exchange_ns`](src/contracts/execution_core_orders.rs#L215) — Exchange/session timestamp in nanoseconds when known.<br>[`OrderRequest::ts_recv_ns`](src/contracts/execution_core_orders.rs#L217) — Local receive/create timestamp in nanoseconds.<br>[`OrderRequest::validate`](src/contracts/execution_core_orders.rs#L227) — Validates basic order shape. |
| `struct` [`CancelRequest`](src/contracts/execution_core_orders.rs#L246) | Cancel request. | [`CancelRequest::client_order_id`](src/contracts/execution_core_orders.rs#L248) — New client id for the cancel request.<br>[`CancelRequest::orig_client_order_id`](src/contracts/execution_core_orders.rs#L250) — Last accepted client order id being cancelled.<br>[`CancelRequest::venue_order_id`](src/contracts/execution_core_orders.rs#L252) — Venue order id when known.<br>[`CancelRequest::account_id`](src/contracts/execution_core_orders.rs#L254) — Trading account.<br>[`CancelRequest::route_id`](src/contracts/execution_core_orders.rs#L256) — Execution route.<br>[`CancelRequest::symbol`](src/contracts/execution_core_orders.rs#L258) — Target symbol.<br>[`CancelRequest::ts_recv_ns`](src/contracts/execution_core_orders.rs#L260) — Local request timestamp in nanoseconds. |
| `struct` [`AmendRequest`](src/contracts/execution_core_orders.rs#L266) | Amend/cancel-replace request. | [`AmendRequest::client_order_id`](src/contracts/execution_core_orders.rs#L268) — New client id for the replacement request.<br>[`AmendRequest::orig_client_order_id`](src/contracts/execution_core_orders.rs#L270) — Last accepted client order id being replaced.<br>[`AmendRequest::venue_order_id`](src/contracts/execution_core_orders.rs#L272) — Venue order id when known.<br>[`AmendRequest::account_id`](src/contracts/execution_core_orders.rs#L274) — Trading account.<br>[`AmendRequest::route_id`](src/contracts/execution_core_orders.rs#L276) — Execution route.<br>[`AmendRequest::symbol`](src/contracts/execution_core_orders.rs#L278) — Target symbol.<br>[`AmendRequest::quantity`](src/contracts/execution_core_orders.rs#L280) — Replacement quantity.<br>[`AmendRequest::limit_price`](src/contracts/execution_core_orders.rs#L282) — Replacement limit price.<br>[`AmendRequest::ts_recv_ns`](src/contracts/execution_core_orders.rs#L284) — Local request timestamp in nanoseconds. |
| `struct` [`ExecutionEvent`](src/contracts/execution_core_orders.rs#L290) | Canonical execution event. | [`ExecutionEvent::exec_type`](src/contracts/execution_core_orders.rs#L292) — Execution report type.<br>[`ExecutionEvent::order_status`](src/contracts/execution_core_orders.rs#L294) — Current order status after applying the event.<br>[`ExecutionEvent::client_order_id`](src/contracts/execution_core_orders.rs#L296) — Current client order id.<br>[`ExecutionEvent::orig_client_order_id`](src/contracts/execution_core_orders.rs#L298) — Original client order id for cancel/replace flows.<br>[`ExecutionEvent::venue_order_id`](src/contracts/execution_core_orders.rs#L300) — Venue order id.<br>[`ExecutionEvent::execution_id`](src/contracts/execution_core_orders.rs#L302) — Execution/fill id.<br>[`ExecutionEvent::account_id`](src/contracts/execution_core_orders.rs#L304) — Account id.<br>[`ExecutionEvent::route_id`](src/contracts/execution_core_orders.rs#L306) — Route id.<br>[`ExecutionEvent::symbol`](src/contracts/execution_core_orders.rs#L308) — Symbol.<br>[`ExecutionEvent::last_qty`](src/contracts/execution_core_orders.rs#L310) — Last fill quantity.<br>[`ExecutionEvent::last_price`](src/contracts/execution_core_orders.rs#L312) — Last fill price.<br>[`ExecutionEvent::cumulative_qty`](src/contracts/execution_core_orders.rs#L314) — Cumulative filled quantity.<br>[`ExecutionEvent::leaves_qty`](src/contracts/execution_core_orders.rs#L316) — Remaining quantity.<br>[`ExecutionEvent::average_price`](src/contracts/execution_core_orders.rs#L318) — Average fill price.<br>[`ExecutionEvent::ts_exchange_ns`](src/contracts/execution_core_orders.rs#L320) — Exchange/session timestamp in nanoseconds.<br>[`ExecutionEvent::ts_recv_ns`](src/contracts/execution_core_orders.rs#L322) — Local receive timestamp in nanoseconds.<br>[`ExecutionEvent::reason`](src/contracts/execution_core_orders.rs#L324) — Structured rejection/degradation reason.<br>[`ExecutionEvent::text`](src/contracts/execution_core_orders.rs#L326) — Bounded diagnostic text.<br>[`ExecutionEvent::accepted`](src/contracts/execution_core_orders.rs#L331) — Creates an accepted event from a new order request.<br>[`ExecutionEvent::rejected`](src/contracts/execution_core_orders.rs#L355) — Creates a structured local rejection event from a request. |
| `struct` [`OrderState`](src/contracts/execution_core_orders.rs#L382) | Current order state. | [`OrderState::client_order_id`](src/contracts/execution_core_orders.rs#L384) — Current client order id.<br>[`OrderState::last_accepted_client_order_id`](src/contracts/execution_core_orders.rs#L386) — Last accepted client order id.<br>[`OrderState::venue_order_id`](src/contracts/execution_core_orders.rs#L388) — Venue order id.<br>[`OrderState::account_id`](src/contracts/execution_core_orders.rs#L390) — Account id.<br>[`OrderState::route_id`](src/contracts/execution_core_orders.rs#L392) — Route id.<br>[`OrderState::symbol`](src/contracts/execution_core_orders.rs#L394) — Symbol.<br>[`OrderState::side`](src/contracts/execution_core_orders.rs#L396) — Side.<br>[`OrderState::status`](src/contracts/execution_core_orders.rs#L398) — Current order status.<br>[`OrderState::order_qty`](src/contracts/execution_core_orders.rs#L400) — Original order quantity.<br>[`OrderState::cumulative_qty`](src/contracts/execution_core_orders.rs#L402) — Cumulative filled quantity.<br>[`OrderState::leaves_qty`](src/contracts/execution_core_orders.rs#L404) — Remaining quantity.<br>[`OrderState::average_price`](src/contracts/execution_core_orders.rs#L406) — Average fill price.<br>[`OrderState::updated_ns`](src/contracts/execution_core_orders.rs#L408) — Last state update timestamp in nanoseconds.<br>[`OrderState::pending_new`](src/contracts/execution_core_orders.rs#L413) — Creates local pending-new state from a request. |
| `struct` [`OrderStateMachine`](src/contracts/execution_core_orders.rs#L434) | Deterministic order state machine. | [`OrderStateMachine::new`](src/contracts/execution_core_orders.rs#L440) — Creates a state machine from an order request.<br>[`OrderStateMachine::state`](src/contracts/execution_core_orders.rs#L447) — Returns the current order state.<br>[`OrderStateMachine::apply`](src/contracts/execution_core_orders.rs#L457) — Applies an execution event. |
### [`src/journal/execution_core_wal.rs`](src/journal/execution_core_wal.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`WalSyncPolicy`](src/journal/execution_core_wal.rs#L21) | Execution WAL durability policy. | [`WalSyncPolicy::Never`](src/journal/execution_core_wal.rs#L23) — Never call durable sync from the WAL writer.<br>[`WalSyncPolicy::EveryRecord`](src/journal/execution_core_wal.rs#L25) — Sync after every record.<br>[`WalSyncPolicy::EveryNRecords`](src/journal/execution_core_wal.rs#L27) — Sync after every configured number of records.<br>[`WalSyncPolicy::EveryDurationNs`](src/journal/execution_core_wal.rs#L29) — Sync after the configured elapsed nanoseconds budget.<br>[`WalSyncPolicy::Manual`](src/journal/execution_core_wal.rs#L31) — Caller performs explicit sync operations.<br>[`WalSyncPolicy::OnRiskBoundary`](src/journal/execution_core_wal.rs#L33) — Sync at risk-sensitive boundaries such as accepted orders and fills. |
| `struct` [`WalRecordHeader`](src/journal/execution_core_wal.rs#L39) | Fixed-size execution WAL record header. | [`WalRecordHeader::version`](src/journal/execution_core_wal.rs#L41) — WAL frame version.<br>[`WalRecordHeader::kind`](src/journal/execution_core_wal.rs#L43) — Record kind.<br>[`WalRecordHeader::flags`](src/journal/execution_core_wal.rs#L45) — Writer-defined flags.<br>[`WalRecordHeader::payload_len`](src/journal/execution_core_wal.rs#L47) — Payload length in bytes.<br>[`WalRecordHeader::sequence`](src/journal/execution_core_wal.rs#L49) — Monotonic WAL sequence.<br>[`WalRecordHeader::timestamp_ns`](src/journal/execution_core_wal.rs#L51) — Event or write timestamp in nanoseconds.<br>[`WalRecordHeader::route_hash`](src/journal/execution_core_wal.rs#L53) — Optional route hash for sharding and diagnostics.<br>[`WalRecordHeader::account_hash`](src/journal/execution_core_wal.rs#L55) — Optional account hash for sharding and diagnostics.<br>[`WalRecordHeader::symbol_hash`](src/journal/execution_core_wal.rs#L57) — Optional symbol hash for sharding and diagnostics.<br>[`WalRecordHeader::previous_checksum`](src/journal/execution_core_wal.rs#L59) — Previous record checksum or sequence link.<br>[`WalRecordHeader::payload_checksum`](src/journal/execution_core_wal.rs#L61) — Payload checksum.<br>[`WalRecordHeader::header_checksum`](src/journal/execution_core_wal.rs#L63) — Header checksum.<br>[`WalRecordHeader::new`](src/journal/execution_core_wal.rs#L73) — Creates a header for payload.<br>[`WalRecordHeader::with_flags`](src/journal/execution_core_wal.rs#L104) — Sets writer-defined flags and refreshes the header checksum.<br>[`WalRecordHeader::with_hashes`](src/journal/execution_core_wal.rs#L111) — Sets route/account/symbol hashes and refreshes the header checksum.<br>[`WalRecordHeader::with_previous_checksum`](src/journal/execution_core_wal.rs#L120) — Sets the previous checksum link and refreshes the header checksum.<br>[`WalRecordHeader::frame_len`](src/journal/execution_core_wal.rs#L127) — Returns total encoded frame length for this header. |
| `struct` [`WalRecordView`](src/journal/execution_core_wal.rs#L167) | Borrowed execution WAL record. | [`WalRecordView::header`](src/journal/execution_core_wal.rs#L169) — Decoded WAL header.<br>[`WalRecordView::payload`](src/journal/execution_core_wal.rs#L171) — Borrowed payload bytes.<br>[`WalRecordView::new`](src/journal/execution_core_wal.rs#L181) — Creates a borrowed WAL record and computes its checksums.<br>[`WalRecordView::from_header`](src/journal/execution_core_wal.rs#L199) — Creates a borrowed WAL record from an existing header and payload.<br>[`WalRecordView::encoded_len`](src/journal/execution_core_wal.rs#L214) — Returns total encoded frame length.<br>[`WalRecordView::encode_into`](src/journal/execution_core_wal.rs#L224) — Encodes this record into out.<br>[`WalRecordView::append_to`](src/journal/execution_core_wal.rs#L238) — Appends this record to out.<br>[`WalRecordView::decode`](src/journal/execution_core_wal.rs#L251) — Decodes one record from the beginning of bytes. |
| `struct` [`WalReplayCursor`](src/journal/execution_core_wal.rs#L276) | Sequential borrowed replay cursor for execution WAL bytes. | [`WalReplayCursor::new`](src/journal/execution_core_wal.rs#L285) — Creates a cursor over encoded WAL bytes.<br>[`WalReplayCursor::with_strict_sequence`](src/journal/execution_core_wal.rs#L295) — Enables or disables contiguous sequence validation.<br>[`WalReplayCursor::offset`](src/journal/execution_core_wal.rs#L301) — Returns the current byte offset.<br>[`WalReplayCursor::remaining`](src/journal/execution_core_wal.rs#L306) — Returns the number of unread bytes.<br>[`WalReplayCursor::next_record`](src/journal/execution_core_wal.rs#L317) — Decodes the next record. |
| `struct` [`WalIntegrityReport`](src/journal/execution_core_wal.rs#L364) | Integrity summary for encoded execution WAL bytes. | [`WalIntegrityReport::records`](src/journal/execution_core_wal.rs#L366) — Number of valid records decoded before the first fatal frame error.<br>[`WalIntegrityReport::bytes`](src/journal/execution_core_wal.rs#L368) — Number of bytes consumed by valid records.<br>[`WalIntegrityReport::first_sequence`](src/journal/execution_core_wal.rs#L370) — First decoded WAL sequence.<br>[`WalIntegrityReport::last_sequence`](src/journal/execution_core_wal.rs#L372) — Last decoded WAL sequence.<br>[`WalIntegrityReport::checksum_failures`](src/journal/execution_core_wal.rs#L374) — Number of checksum mismatches encountered.<br>[`WalIntegrityReport::sequence_failures`](src/journal/execution_core_wal.rs#L376) — Number of strict sequence gaps or regressions encountered.<br>[`WalIntegrityReport::truncated_tail`](src/journal/execution_core_wal.rs#L378) — True when the input ended with a partial frame.<br>[`WalIntegrityReport::valid`](src/journal/execution_core_wal.rs#L380) — True when all provided bytes decoded cleanly.<br>[`WalIntegrityReport::inspect`](src/journal/execution_core_wal.rs#L385) — Inspects encoded WAL bytes and returns a non-panicking integrity report. |
| `function` [`execution_wal_checksum`](src/journal/execution_core_wal.rs#L430) | Returns the deterministic non-cryptographic checksum used by WAL frames. | No public members. |
### [`src/risk/execution_core_risk.rs`](src/risk/execution_core_risk.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`RiskRejectReason`](src/risk/execution_core_risk.rs#L17) | Structured risk rejection reason. | [`RiskRejectReason::None`](src/risk/execution_core_risk.rs#L19) — No rejection.<br>[`RiskRejectReason::KillSwitch`](src/risk/execution_core_risk.rs#L21) — Kill switch is active.<br>[`RiskRejectReason::AccountDisabled`](src/risk/execution_core_risk.rs#L23) — Account is not enabled.<br>[`RiskRejectReason::RouteDisabled`](src/risk/execution_core_risk.rs#L25) — Route is not enabled.<br>[`RiskRejectReason::SymbolDisabled`](src/risk/execution_core_risk.rs#L27) — Symbol is not enabled.<br>[`RiskRejectReason::MaxOrderQty`](src/risk/execution_core_risk.rs#L29) — Quantity exceeds configured max.<br>[`RiskRejectReason::MaxOrderNotional`](src/risk/execution_core_risk.rs#L31) — Notional exceeds configured max.<br>[`RiskRejectReason::MaxOpenOrders`](src/risk/execution_core_risk.rs#L33) — Open order count exceeds configured max.<br>[`RiskRejectReason::MaxOpenNotional`](src/risk/execution_core_risk.rs#L35) — Open notional exceeds configured max.<br>[`RiskRejectReason::PriceBand`](src/risk/execution_core_risk.rs#L37) — Price is outside configured band.<br>[`RiskRejectReason::DuplicateClientOrderId`](src/risk/execution_core_risk.rs#L39) — Client order id is already in use.<br>[`RiskRejectReason::UnsupportedOrderType`](src/risk/execution_core_risk.rs#L41) — Order type is unsupported on the route.<br>[`RiskRejectReason::UnsupportedTimeInForce`](src/risk/execution_core_risk.rs#L43) — Time-in-force is unsupported on the route. |
| `struct` [`RiskDecision`](src/risk/execution_core_risk.rs#L49) | Risk decision. | [`RiskDecision::allowed`](src/risk/execution_core_risk.rs#L51) — True when the request is allowed to route.<br>[`RiskDecision::reason`](src/risk/execution_core_risk.rs#L53) — Structured reject reason.<br>[`RiskDecision::text`](src/risk/execution_core_risk.rs#L55) — Bounded diagnostic text.<br>[`RiskDecision::allow`](src/risk/execution_core_risk.rs#L60) — Creates an allow decision.<br>[`RiskDecision::reject`](src/risk/execution_core_risk.rs#L69) — Creates a reject decision. |
| `struct` [`RiskLimits`](src/risk/execution_core_risk.rs#L81) | Static risk limits for one route/account scope. | [`RiskLimits::kill_switch`](src/risk/execution_core_risk.rs#L83) — Kill switch flag.<br>[`RiskLimits::max_order_qty`](src/risk/execution_core_risk.rs#L85) — Maximum quantity per order.<br>[`RiskLimits::max_order_notional`](src/risk/execution_core_risk.rs#L87) — Maximum notional per order.<br>[`RiskLimits::max_open_orders`](src/risk/execution_core_risk.rs#L89) — Maximum open orders.<br>[`RiskLimits::max_open_notional`](src/risk/execution_core_risk.rs#L91) — Maximum open notional.<br>[`RiskLimits::price_band_ticks`](src/risk/execution_core_risk.rs#L93) — Allowed absolute distance from reference price. |
| `struct` [`RiskContext`](src/risk/execution_core_risk.rs#L112) | Runtime risk context supplied by the execution engine. | [`RiskContext::open_orders`](src/risk/execution_core_risk.rs#L114) — Current open order count for the account/route scope.<br>[`RiskContext::open_notional`](src/risk/execution_core_risk.rs#L116) — Current open notional for the account/route scope.<br>[`RiskContext::reference_price`](src/risk/execution_core_risk.rs#L118) — Reference price used for price-band checks.<br>[`RiskContext::duplicate_client_order_id`](src/risk/execution_core_risk.rs#L120) — True when the client order id is already known.<br>[`RiskContext::account_enabled`](src/risk/execution_core_risk.rs#L122) — True when account is enabled.<br>[`RiskContext::route_enabled`](src/risk/execution_core_risk.rs#L124) — True when route is enabled.<br>[`RiskContext::symbol_enabled`](src/risk/execution_core_risk.rs#L126) — True when symbol is enabled.<br>[`RiskContext::order_type_supported`](src/risk/execution_core_risk.rs#L128) — True when order type is supported.<br>[`RiskContext::tif_supported`](src/risk/execution_core_risk.rs#L130) — True when time-in-force is supported. |
| `trait` [`RiskCheck`](src/risk/execution_core_risk.rs#L150) | Pre-trade risk-check contract. | [`RiskCheck::check_new`](src/risk/execution_core_risk.rs#L152) — Checks a new order request.<br>[`RiskCheck::check_amend`](src/risk/execution_core_risk.rs#L154) — Checks an amend request.<br>[`RiskCheck::check_cancel`](src/risk/execution_core_risk.rs#L156) — Checks a cancel request. |
| `struct` [`BasicRiskGate`](src/risk/execution_core_risk.rs#L161) | Deterministic pre-trade risk gate. | [`BasicRiskGate::new`](src/risk/execution_core_risk.rs#L167) — Creates a risk gate from static limits. |

### What the public execution items mean

The fixed-size identifier aliases give client, venue, execution, account,
route, strategy, venue, and instrument identities a bounded representation.
[`FixedAscii<N>`](src/contracts/execution_core_foundation.rs#L29) enforces the capacity and ASCII contract; the aliases document
which identity owns each value. [`ExecutionSymbol`](src/contracts/execution_core_orders.rs#L17) combines venue and instrument
identity without importing market-data runtime state.

[`OrderQty`](src/contracts/execution_core_orders.rs#L41) and [`OrderPrice`](src/contracts/execution_core_orders.rs#L60) validate integer-normalized quantities and prices.
[`OrderSide`](src/contracts/execution_core_orders.rs#L79), [`OrderType`](src/contracts/execution_core_orders.rs#L89), [`TimeInForce`](src/contracts/execution_core_orders.rs#L103), [`OrderStatus`](src/contracts/execution_core_orders.rs#L119), and [`ExecutionType`](src/contracts/execution_core_orders.rs#L159)
describe classification and lifecycle values, not provider-specific strings.
[`OrderRequest`](src/contracts/execution_core_orders.rs#L191), [`CancelRequest`](src/contracts/execution_core_orders.rs#L246), and [`AmendRequest`](src/contracts/execution_core_orders.rs#L266) are commands; an
[`ExecutionEvent`](src/contracts/execution_core_orders.rs#L290) is a canonical observation or report. [`OrderStateMachine`](src/contracts/execution_core_orders.rs#L434)
applies events to an order state and rejects invalid transitions so callers do
not infer lifecycle from a single acknowledgement.

[`RiskLimits`](src/risk/execution_core_risk.rs#L81), [`RiskContext`](src/risk/execution_core_risk.rs#L112), [`RiskCheck`](src/risk/execution_core_risk.rs#L150), [`RiskDecision`](src/risk/execution_core_risk.rs#L49), and
[`BasicRiskGate`](src/risk/execution_core_risk.rs#L161) form a typed pre-submit decision boundary. They are deliberately
separate from routing and transport. The WAL types describe bounded binary
frames, sequence/checksum validation, replay cursors, and integrity reports;
they provide persistence primitives but do not open files, submit orders, or
own an OMS.

## Identifier Model

Execution identifiers use [`FixedAscii<N>`](src/contracts/execution_core_foundation.rs#L29). A fixed ASCII value stores a length
and an inline byte array. This avoids heap allocation in ordinary command and
report structs, keeps FFI boundaries predictable, and prevents accidental
Unicode normalization differences between host languages.

| Alias | Capacity | Purpose |
| --- | ---: | --- |
| [`ClientOrderId`](src/contracts/execution_core_foundation.rs#L119) | 40 | Strategy/client-assigned order id |
| [`VenueOrderId`](src/contracts/execution_core_foundation.rs#L121) | 48 | Venue-assigned order id |
| [`ExecutionId`](src/contracts/execution_core_foundation.rs#L123) | 48 | Venue fill/report id |
| [`AccountId`](src/contracts/execution_core_foundation.rs#L125) | 32 | Trading account |
| [`RouteId`](src/contracts/execution_core_foundation.rs#L127) | 32 | Execution route |
| [`StrategyId`](src/contracts/execution_core_foundation.rs#L129) | 32 | Strategy attribution |
| [`VenueId`](src/contracts/execution_core_foundation.rs#L131) | 16 | Venue/exchange id |
| [`InstrumentId`](src/contracts/execution_core_foundation.rs#L133) | 32 | Venue-native instrument id |
| [`ExecutionText`](src/contracts/execution_core_foundation.rs#L135) | 128 | Bounded diagnostic text |

Identifier rules:

- Empty identifiers are allowed where a venue value is not known yet.
- Non-ASCII input returns [`ExecutionCoreError::NonAsciiIdentifier`](src/contracts/execution_core_foundation.rs#L148).
- Over-capacity input returns [`ExecutionCoreError::IdentifierTooLong`](src/contracts/execution_core_foundation.rs#L141).
- Equality, hashing, `Debug`, and `Display` use the validated string content.

Example:

```rust
use of_execution_core::{ClientOrderId, ExecutionCoreError};

let id = ClientOrderId::new("STRAT-0001")?;
assert_eq!(id.as_str(), "STRAT-0001");
assert_eq!(id.capacity(), 40);
assert!(!id.is_empty());

let too_long = "X".repeat(41);
assert!(matches!(
    ClientOrderId::new(&too_long),
    Err(ExecutionCoreError::IdentifierTooLong { .. })
));
# Ok::<(), ExecutionCoreError>(())
```

## Symbols, Quantity, And Price

[`ExecutionSymbol`](src/contracts/execution_core_orders.rs#L17) is the venue-native execution symbol:

- `venue`: venue or exchange identifier
- `instrument`: venue-native instrument id

[`OrderQty`](src/contracts/execution_core_orders.rs#L41) and [`OrderPrice`](src/contracts/execution_core_orders.rs#L60) are integer-normalized wrappers. Use symbol
metadata outside this crate to convert user-facing decimals into the integer
representation expected by a provider.

[`OrderQty::new`](src/contracts/execution_core_orders.rs#L49) rejects zero and negative values. [`OrderPrice::new`](src/contracts/execution_core_orders.rs#L68) rejects
zero and negative values. Some request fields still use `OrderPrice(0)` as a
sentinel when a price is not applicable, for example a market order limit
price.

```rust
use of_execution_core::{ExecutionSymbol, OrderPrice, OrderQty};

let symbol = ExecutionSymbol::new("CME", "ESM6")?;
let qty = OrderQty::new(10)?;
let price = OrderPrice::new(505_000)?;

assert_eq!(symbol.instrument.as_str(), "ESM6");
assert_eq!(qty.0, 10);
assert_eq!(price.0, 505_000);
# Ok::<(), of_execution_core::ExecutionCoreError>(())
```

## Order Classification

[`OrderSide`](src/contracts/execution_core_orders.rs#L79) variants:

- `Buy`
- `Sell`

[`OrderType`](src/contracts/execution_core_orders.rs#L89) variants:

- `Market`
- `Limit`
- `Stop`
- `StopLimit`

[`TimeInForce`](src/contracts/execution_core_orders.rs#L103) variants:

- `Day`
- `Gtc`
- `Ioc`
- `Fok`
- `Gtd`

These are canonical values. Provider adapters can translate them to native
protocol values or reject unsupported combinations through capabilities/risk.

## Request Types

### [`OrderRequest`](src/contracts/execution_core_orders.rs#L191)

[`OrderRequest`](src/contracts/execution_core_orders.rs#L191) is the canonical new-order command.

Fields:

- `client_order_id`: client-assigned id for the new order
- `account_id`: trading account
- `route_id`: execution route
- `strategy_id`: strategy attribution
- `symbol`: target venue/instrument
- `side`: buy/sell
- `order_type`: canonical type
- `time_in_force`: canonical TIF
- `quantity`: requested quantity
- `limit_price`: limit price, or zero when not applicable
- `stop_price`: stop trigger price, or zero when not applicable
- `ts_exchange_ns`: exchange/session timestamp when known
- `ts_recv_ns`: local creation/receive timestamp

[`OrderRequest::validate`](src/contracts/execution_core_orders.rs#L227) checks:

- quantity must be positive
- limit orders require positive `limit_price`
- stop orders require positive `stop_price`
- stop-limit orders require both positive `limit_price` and `stop_price`

### [`CancelRequest`](src/contracts/execution_core_orders.rs#L246)

[`CancelRequest`](src/contracts/execution_core_orders.rs#L246) carries:

- `client_order_id`: client id for the cancel request itself
- `orig_client_order_id`: client id of the order being cancelled
- `account_id`
- `route_id`
- `symbol`
- `ts_exchange_ns`
- `ts_recv_ns`

This mirrors FIX-style cancel semantics where the cancel command may need a new
client id separate from the original order id.

### [`AmendRequest`](src/contracts/execution_core_orders.rs#L266)

[`AmendRequest`](src/contracts/execution_core_orders.rs#L266) is the canonical cancel/replace command. It carries a new
client id, the original client id, replacement quantity, replacement limit
price, and timestamps. The higher-level engine checks that the original order
is locally known before routing the request.

## Execution Reports

[`ExecutionType`](src/contracts/execution_core_orders.rs#L159) explains why an execution event exists:

- `Ack`
- `Reject`
- `Trade`
- `CancelPending`
- `CancelAck`
- `CancelReject`
- `ReplacePending`
- `ReplaceAck`
- `ReplaceReject`
- `Expired`
- `Status`
- `Restated`
- `Degraded`

[`OrderStatus`](src/contracts/execution_core_orders.rs#L119) explains the state after the event is applied. Terminal states
are detected with `OrderStatus::is_terminal()`.

[`ExecutionEvent`](src/contracts/execution_core_orders.rs#L290) is the canonical report shape. It includes:

- current and original client order ids
- venue order id
- execution id
- account, route, and symbol
- execution type and resulting order status
- last fill quantity/price
- cumulative quantity
- leaves quantity
- average price
- exchange and receive timestamps
- structured rejection reason
- bounded diagnostic text

Constructors:

- `ExecutionEvent::accepted(&OrderRequest, VenueOrderId)`
- `ExecutionEvent::rejected(&OrderRequest, RiskRejectReason, ExecutionText)`

Provider adapters can construct events directly, but these helpers keep common
local ack/reject reports consistent.

## Order State Machine

[`OrderStateMachine`](src/contracts/execution_core_orders.rs#L434) owns one [`OrderState`](src/contracts/execution_core_orders.rs#L382) and applies [`ExecutionEvent`](src/contracts/execution_core_orders.rs#L290)
values. Illegal transitions return [`ExecutionCoreError::InvalidTransition`](src/contracts/execution_core_foundation.rs#L154).

Typical lifecycle:

1. `OrderStateMachine::new(&request)` starts at `PendingNew`.
2. [`ExecutionType::Ack`](src/contracts/execution_core_orders.rs#L161) moves to `New`.
3. [`ExecutionType::Trade`](src/contracts/execution_core_orders.rs#L165) moves to `PartiallyFilled` or `Filled`.
4. [`ExecutionType::CancelAck`](src/contracts/execution_core_orders.rs#L169) moves to `Cancelled`.
5. [`ExecutionType::ReplaceAck`](src/contracts/execution_core_orders.rs#L175) moves to `Replaced` and updates the active
   client order id.
6. [`ExecutionType::Restated`](src/contracts/execution_core_orders.rs#L183) updates local state from recovery reports.

The state machine is deliberately strict. It accepts status-style reports after
terminal states, but rejects ordinary lifecycle transitions that would mutate a
terminal order.

```rust
use of_execution_core::{
    AccountId, ClientOrderId, ExecutionEvent, ExecutionSymbol, OrderPrice,
    OrderQty, OrderRequest, OrderSide, OrderStateMachine, OrderType, RouteId,
    StrategyId, TimeInForce, VenueOrderId,
};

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

let mut state = OrderStateMachine::new(&req);
let ack = ExecutionEvent::accepted(&req, VenueOrderId::new("V1")?);
state.apply(&ack)?;
assert_eq!(state.state().client_order_id, req.client_order_id);
# Ok::<(), of_execution_core::ExecutionCoreError>(())
```

## Risk Model

[`RiskLimits`](src/risk/execution_core_risk.rs#L81) is the basic per-route/account/symbol risk configuration:

- `kill_switch`
- `max_order_qty`
- `max_order_notional`
- `max_open_orders`
- `max_open_notional`
- `price_band_ticks`

Zero disables numeric checks. `RiskLimits::default()` enables the kill switch,
so callers must explicitly disable it for test or live routes that should
accept orders.

[`RiskContext`](src/risk/execution_core_risk.rs#L112) is supplied by higher-level engines. It includes runtime facts:

- open order count
- open notional
- reference price
- duplicate client order id flag
- whether the account, route, and symbol are enabled
- whether the order type and TIF are supported

[`RiskCheck`](src/risk/execution_core_risk.rs#L150) is the extension trait:

- `check_new`
- `check_amend`
- `check_cancel`

[`BasicRiskGate`](src/risk/execution_core_risk.rs#L161) implements deterministic checks for the basic limit set.

```rust
use of_execution_core::{BasicRiskGate, RiskCheck, RiskLimits};

let gate = BasicRiskGate::new(RiskLimits {
    kill_switch: false,
    max_order_qty: 100,
    max_order_notional: 1_000_000,
    max_open_orders: 5,
    max_open_notional: 5_000_000,
    price_band_ticks: 0,
});

// Higher-level engines build RiskContext and call the gate before routing.
let _ = gate;
```

## Execution WAL Frame Primitives

The crate includes low-level binary WAL frame helpers for production OMS
persistence work. These are primitives, not yet a full file-backed journal.
They let a higher-level journal encode deterministic records without JSON in
the hot path, validate checksums, and replay borrowed payload slices without
allocating decoded record bodies.

Frame properties:

- fixed 80-byte little-endian header;
- stable magic/version fields;
- explicit [`WalRecordKind`](src/contracts/execution_core_foundation.rs#L329) discriminants;
- monotonic [`WalSequence`](src/contracts/execution_core_foundation.rs#L311) values;
- route/account/symbol hash slots for sharding and diagnostics;
- payload checksum and header checksum;
- strict replay cursor that detects sequence gaps and regressions;
- non-panicking [`WalIntegrityReport`](src/journal/execution_core_wal.rs#L364) for startup scans and diagnostics.

Record kinds cover the OMS events planned for the durable WAL:

| Kind | Purpose |
| --- | --- |
| [`WalRecordKind::CommandSubmit`](src/contracts/execution_core_foundation.rs#L331) | New-order command payload |
| [`WalRecordKind::CommandCancel`](src/contracts/execution_core_foundation.rs#L333) | Cancel command payload |
| [`WalRecordKind::CommandAmend`](src/contracts/execution_core_foundation.rs#L335) | Amend/cancel-replace command payload |
| [`WalRecordKind::ExecutionEvent`](src/contracts/execution_core_foundation.rs#L337) | Venue or local execution event |
| [`WalRecordKind::RiskReject`](src/contracts/execution_core_foundation.rs#L339) | Local risk rejection |
| [`WalRecordKind::RecoveryEvent`](src/contracts/execution_core_foundation.rs#L341) | Recovery or venue restatement |
| [`WalRecordKind::CheckpointMarker`](src/contracts/execution_core_foundation.rs#L343) | Durable checkpoint boundary |
| [`WalRecordKind::SegmentSeal`](src/contracts/execution_core_foundation.rs#L345) | Segment close marker |
| [`WalRecordKind::Heartbeat`](src/contracts/execution_core_foundation.rs#L347) | Liveness record with no state transition |

Example:

```rust
use of_execution_core::{
    WalIntegrityReport, WalRecordKind, WalRecordView, WalReplayCursor,
    WalSequence,
};

let record = WalRecordView::new(
    WalRecordKind::CommandSubmit,
    WalSequence(1),
    1_000,
    b"private-binary-command-payload",
)?;

let mut bytes = Vec::new();
record.append_to(&mut bytes);

let report = WalIntegrityReport::inspect(&bytes, true);
assert!(report.valid);
assert_eq!(report.records, 1);

let mut cursor = WalReplayCursor::new(&bytes);
let decoded = cursor.next_record()?.expect("record");
assert_eq!(decoded.header.sequence, WalSequence(1));
assert_eq!(decoded.payload, b"private-binary-command-payload");
# Ok::<(), of_execution_core::ExecutionWalError>(())
```

The checksum is deterministic and non-cryptographic. It is intended to catch
torn frames and accidental corruption. Deployments that require tamper evidence
should add authentication or signing above this frame layer.

## Low-Latency Notes

- Requests and reports are fixed-layout structs.
- Identifiers are inline fixed-size ASCII fields.
- Numeric fields are integers.
- Validation is explicit and local.
- The crate does not allocate for ordinary order/request/event structs.
- Provider strings and protocol-specific payloads should be translated at the
  adapter boundary before entering this model.

## What This Crate Does Not Do

This crate does not:

- connect to brokers or exchanges
- own order routes
- run worker threads
- expose a C ABI directly
- persist journals
- reconcile venue open orders
- enforce provider rate limits
- parse FIX/REST/WebSocket messages

Use `of_execution` for routing, adapter calls, simulated execution,
journaling, recovery, and OMS helpers.

## Related References

- [`of_execution`](../of_execution/README.md) shows how these contracts are
  consumed by routing, journals, recovery, and the execution engine.
- [`of_execution_adapters`](../of_execution_adapters/README.md) describes how
  venue reports map into canonical execution events.

## Source organization

[`src/lib.rs`](src/lib.rs) preserves the crate-root public re-exports. Contracts,
risk decisions, persistence frames, and tests have separate owners:

| Area | Source and tests | Responsibility |
| --- | --- | --- |
| Public facade | [`src/lib.rs`](src/lib.rs) | Re-exports the domain, order, risk, and WAL APIs; includes crate unit tests. |
| Identity and request foundation | [`contracts/execution_core_foundation.rs`](src/contracts/execution_core_foundation.rs) | Fixed-capacity ASCII identifiers, normalized symbols, prices, quantities, and order classification types. |
| Orders and lifecycle | [`contracts/execution_core_orders.rs`](src/contracts/execution_core_orders.rs) | Submit/cancel/amend requests, execution reports, canonical order state, and transition validation. |
| Risk contracts | [`risk/execution_core_risk.rs`](src/risk/execution_core_risk.rs) | Risk limits, context, rejection reasons, decisions, and the basic risk gate. |
| WAL contracts | [`journal/execution_core_wal.rs`](src/journal/execution_core_wal.rs) | Bounded record headers/views, sequence and segment metadata, checksum verification, replay cursors, and integrity reports. |
| Unit tests | [`testing/execution_core_tests.rs`](src/testing/execution_core_tests.rs) | Focused tests for identifiers, requests, state transitions, risk checks, and WAL validation; included from [`src/lib.rs`](src/lib.rs). |
