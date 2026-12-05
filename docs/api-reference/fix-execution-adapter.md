# FIX Execution Adapter

[`of_execution_adapters::fix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/lib.rs#L12)
contains a synchronous FIX execution adapter assembled from four host supplied
parts: a frame transport, a time source, a venue application profile, and an
outbound journal. It handles bounded FIX session progress, sequence recovery,
replay planning, normalized report emission, and a bounded working-order map.
It does not create a socket, scheduler, clock, or background worker. The host
owns those services and drives the adapter through the execution engine.

## Supply the transport and time source

Implement [`FixFrameTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L66)
with an associated error type that implements `Error + Send + Sync + 'static`.
[`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L71) and
[`disconnect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L80) control
the physical channel; [`send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L74)
writes exactly one complete FIX frame; and
[`poll_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L77) is
non-blocking and writes one complete frame into the supplied buffer. The
transport must preserve framing and return [`FixTransportPoll::Idle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L50),
[`Frame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L52), or
[`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L57).
Frame lengths larger than the configured adapter buffer are rejected by the
adapter. A transport implementation is responsible for TLS, authentication,
socket timeouts, and partial network reads before it reports a complete frame.

Implement [`FixTimeSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L125)
to write a valid FIX `SendingTime(52)` value and return a
[`FixTimeSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L85).
Its [`sample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L131)
method writes into the caller-provided byte buffer.
The sample carries a monotonic nanosecond clock for session deadlines and a
UTC nanosecond clock for normalized receive timing. The returned timestamp
length must be within the output buffer and identify the initialized prefix.
The adapter does not read the system clock itself.

## Define venue application behavior

[`FixExecutionProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L278)
owns venue-specific application behavior through its associated error type,
[`version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L283),
[`capabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L286),
[`encode_submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L289),
[`encode_cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L298),
[`encode_amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L308),
[`map_application`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L321),
and [`encode_open_order_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L331).
The profile should advertise only counterparty-certified order types, time in
force values, amend support, and identifier behavior. Returning `Ok(None)` from
[`map_application`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L321)
means a valid application message intentionally produced no OMS event.

[`StandardFixExecutionProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L393)
provides standard NewOrderSingle, cancel/replace, execution-report, and
OrderMassStatus mappings for supported FIX 4.2/4.4 profiles. Construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L402), using the
request and report scales supplied by
[`FixRequestEncodeConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L164)
and [`FixReportParseConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L118).
The request/report configurations use checked integer scales; the venue and
host must agree on the canonical `OrderPrice` and `OrderQty` units. Use
[`with_capabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L429)
to narrow the default capability set after certification; do not treat the
standard defaults as proof that a counterparty supports every advertised
feature.

## Configure bounded operation

Create [`FixSessionConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L16)
through [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L33)
with begin string, sender and target IDs, and heartbeat seconds. Then create
[`FixLiveAdapterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L596)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L615). Defaults
bound complete frames to 64 KiB, receive work to 64 frames per poll, held gaps
to 128 frames, tracked working orders to 16,384, and resend planning to bounded
sequence/action limits. The config builders
[`with_session_engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L634)
and [`with_resend_store`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L640)
replace liveness policy and in-memory resend retention. Capacity builders
[`with_max_frame_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L650),
[`with_max_frames_per_poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L657),
[`with_max_pending_gap_frames`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L667),
[`with_max_working_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L677),
[`with_max_resend_sequences`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L687),
and [`with_max_resend_actions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L697)
reject zero capacities. Invalid session/version settings are reported by
[`FixLiveAdapterConfigError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L565).

[`FixOutboundJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L140)
records newly sequenced original frames before transport transmission.
[`NoopFixOutboundJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L155)
does no durable I/O and is suitable for tests, not crash recovery.
[`DurableFixOutboundJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L184)
adapts an `of_fix` durable resend store. The journal's success result must mean
the original frame met its configured durability contract; replay and gap-fill
frames are not recorded as new originals.

The durable journal exposes a borrowed [`store`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L195),
mutable [`store_mut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L200),
and consuming [`into_inner`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L205)
accessor so the host can inspect or recover its underlying store. A mutable store
must not be changed while its journal state is being used for an active resend
transaction.

## Construct and drive the adapter

[`FixTransportExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L806)
is generic over transport, clock, profile, and journal. Use
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L849) for sequence
counters beginning at one,
[`with_sequences`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L867)
for restored sequence counters, or
[`with_journal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L894)
to inject a journal. The fully restored constructor,
[`with_journal_and_resend_store`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L922),
accepts both the sequence tracker and bounded resend state. Perform durable
recovery and validation before constructing/opening the transport; this
constructor does not read persistence itself. The profile version must match
the configured begin string.

The [`ExecutionAdapter` implementation](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1637)
connects the transport through [`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1644),
starts FIX session negotiation, and emits session actions through the caller's
transport. Orders are accepted only after
[`ensure_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1149)
session readiness. [`submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1680),
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1722), and
[`amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1743) validate
request support and working-order state, encode into reusable buffers, journal
the original frame, and send it. [`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1778)
handles at most the configured frames per call, processes gap-held messages,
advances session timers, and writes normalized events into the bounded
[`ExecutionEventBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L60).
[`recover_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1836)
requests the profile's recovery workflow once; if the profile returns false,
the adapter reports that host-specific recovery is required. Recovery reports
must still be reconciled by the execution host.

The adapter exposes [`transport_mut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1003)
and [`profile_mut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1013)
for host-controlled transport/profile access, and [`sequence_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1033)
for a recoverable sequence view. [`restore_working_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1056)
reinstates the adapter's bounded original-order context; restore it only from
validated host state before admitting requests. After a protocol-level recovery,
[`acknowledge_protocol_degradation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L1091)
clears the local degraded marker. Calling it is an explicit host assertion that
the protocol issue has been resolved; it does not validate sequence continuity
or reconcile live venue orders.

Observe bounded counters through [`FixLiveAdapterMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L740):
[`frames_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L742),
[`bytes_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L744),
[`frames_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L746),
[`bytes_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L748),
[`events_emitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L750),
[`inbound_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L752),
[`send_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L754),
[`gap_frames_held`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L756),
[`gap_frame_duplicates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L758),
[`gap_frames_discarded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L760),
[`replay_frames_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L762),
[`gap_fill_frames_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L764),
[`resend_requests_rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L766),
[`recovery_requests_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L768),
[`session_rejects`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L770),
[`business_rejects`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L772),
[`last_exchange_to_receive_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L774),
[`max_exchange_to_receive_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L776),
and [`exchange_clock_skew_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L778).
Read them with
[`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L988),
[`session_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L978),
and [`session_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L983).
These are diagnostics; a connected session is not venue certification, and an
in-memory resend store is not durable recovery evidence.

For the underlying framing, sequencing, resend store, and session actions, see
[FIX codec and session contracts](fix-codec-and-session.md). For canonical
order mapping and journal/reconciliation ownership, see
[execution engine and routes](execution-engine-and-routes.md).

## Additional adapter and FIX model contracts

[`FixExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_shell.rs#L13)
is the deliberately incomplete lifecycle shell. [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_shell.rs#L21)
stores a [`FixSessionConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L16),
which can be read with [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_shell.rs#L30).
Its `connect` returns an explicit “transport is not configured” error; use
[`FixTransportExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L806)
for a working host-supplied transport integration.

[`FixWorkingOrderContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L228)
retains the original [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L252),
[`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L257),
[`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L262), and
[`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L267) needed to
encode cancel/replace requests. Construct it with
[`FixWorkingOrderContext::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L237);
the context is application state and must be restored consistently with the
working-order map after restart. The no-op journal's uninhabited error is
[`InfallibleFixJournalError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L172),
so a successful call cannot return an error value. Standard profile failures are
[`StandardFixProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L344):
[`Request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L346) wraps request
encoding, [`Report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L348)
wraps report parsing, and [`Encode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L350)
wraps generic FIX frame encoding.

The normalized report enums [`FixExecType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L378),
[`FixOrdStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L402),
and [`FixCancelRejectResponseTo`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L434)
represent the counterparty's `ExecType(150)`, `OrdStatus(39)`, and cancel-reject
response-target fields, respectively. They are inputs to application mapping,
not raw FIX message parsers; the profile and report parser validate frame fields
before creating these values.

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`FixStopAmendEncodeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L256)

| Field | Meaning |
| --- | --- |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L258) | Side of the original order. |
| [`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L260) | Replacement FIX order type. Must be stop or stop-limit. |
| [`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L262) | Replacement time-in-force. |
| [`transact_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L266) | FIX wire-format `TransactTime(60)` bytes. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`FixScriptedTransportError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1132)

| Variant field | Meaning |
| --- | --- |
| [`ReceiveBufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1144) | Required frame bytes. |
| [`ReceiveBufferTooSmall.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/certification.rs#L1146) | Supplied destination bytes. |

### [`FixReportParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L330)

| Variant field | Meaning |
| --- | --- |
| [`InvalidAscii.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L344) | Source FIX tag. |
| [`InvalidAscii.source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/fix_model.rs#L346) | Underlying execution-core validation error. |

### [`FixTransportPoll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L48)

| Variant field | Meaning |
| --- | --- |
| [`Frame.len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L54) | Number of initialized bytes in the receive buffer. |
