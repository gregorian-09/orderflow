# FIX session state machine

[`FixSessionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L495) is a
deterministic FIX session-control model. The host owns the socket, durable
sequence/resend storage, scheduling, and actual transmission. Each call accepts
the host's monotonic time and returns an action; when the engine emits bytes,
the host must persist and transmit those bytes before making the next
sequence-mutating call.

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Connecting: on_transport_connecting
    Connecting --> LogonSent: connected / emit Logon
    LogonSent --> Ready: accepted peer Logon
    Ready --> ResendRequested: inbound gap / emit ResendRequest
    ResendRequested --> Recovering: recovery frames arrive
    Recovering --> Ready: sequence horizon restored
    Ready --> LogoutSent: request_logout
    LogoutSent --> Disconnected: peer Logout or host closes transport
    Ready --> Degraded: sequence/liveness failure
    Degraded --> Disconnected: host closes transport
    Connecting --> Disconnected: transport failure
```

The diagram summarizes state changes, not transport behavior. A host can
inspect all states through [`FixSessionState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L17):
[`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L19),
[`Connecting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L21),
[`LogonSent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L23),
[`Ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L25),
[`ResendRequested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L28),
[`Recovering`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L30),
[`LogoutSent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L32),
[`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L34), and
[`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L36).

## Configure and construct

[`FixSessionEngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L29)
starts from the peer-negotiated heartbeat interval using
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L51). Defaults send a
TestRequest after 1.5 heartbeat intervals without inbound traffic and request
disconnect one heartbeat interval after an unanswered TestRequest; Logout
uses one heartbeat interval. Override the three positive timeouts with
[`with_timeouts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L83). The units
are nanoseconds except the negotiated heartbeat accessor
[`heartbeat_interval_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L124).
The other duration accessors are
[`heartbeat_interval_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L129),
[`test_request_after_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L134),
[`disconnect_after_test_request_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L140),
and [`logout_timeout_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L145).

[`with_reset_seq_num_on_logon`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L109)
enables `ResetSeqNumFlag(141)` and resets both counters immediately before
Logon sequence assignment. Only enable it for an explicit bilateral reset
agreement. [`with_comp_id_validation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L118)
controls strict sender/target comparison and is enabled by default. Invalid
or zero timeout configuration returns
[`FixSessionConfigError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L163).

Construct the engine with [`FixSessionEngine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L511)
or provide restored counters using
[`with_sequences`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L516). Query
[`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L537),
[`session_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L542),
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L547),
[`sequences`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L552), and
[`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L557) without changing
state.

## Drive transport and timers

Administrative frames returned to the caller are categorized by [`FixSessionSendKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L197): [`Logon`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L199), [`Heartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L201), [`TestRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L203), [`ResendRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L205), or [`Logout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L207). This kind identifies the session-generated frame; it does not imply that the host successfully transmitted or durably journaled it.


[`on_transport_connecting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L567)
accepts only disconnected/stopped lifecycle states. After the host reports a
successful socket connection, call
[`on_transport_connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L590)
with monotonic time, caller-formatted SendingTime, and a reusable output
buffer. It encodes Logon and returns
[`FixSessionAction::Send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L233)
with [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L235) and
[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L237). Send that exact
frame before another mutating session call. On transport closure, call
[`on_transport_disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L642);
sequence numbers are not rewound. [`stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L658)
is an immediate local stop without Logout; use
[`request_logout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L672) when a
graceful protocol close is required.

The host calls [`on_timer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L722)
with a monotonic timestamp. It may emit Heartbeat or TestRequest bytes, return
no action, or request host transport closure through
[`FixSessionAction::Disconnect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L288)
with a [`FixSessionDisconnectReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L213):
[`HeartbeatTimeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L215),
[`LogoutTimeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L217), or
[`PeerLogout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L219). The engine
never sleeps or closes the transport itself.

## Process inbound flow and application sequencing

The sequence observer returns [`FixSequenceAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L51): [`Accept`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L54) admits the expected message; [`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L60) identifies an old possible-duplicate; [`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L68) includes a [`FixResendRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L41) with inclusive [`begin_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L43) and [`end_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L45); and [`TooLow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L77) identifies an old message without the duplicate marker. The non-exhaustive [`FixSequenceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L88) reports missing/zero sequence numbers or a decreasing reset. These outcomes describe sequence policy; the host decides whether to dispatch an application message, request resend, or escalate a protocol violation.


Pass a previously decoded borrowed frame to
[`on_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L805). It validates
session identity and inbound sequence before dispatching administrative
messages. A gap returns
[`FixSessionAction::GapDetected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L257)
with [`received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L259), missing
[`range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L261), and outbound
[`request_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L263); the
host must hold or redeliver the trigger after recovering the missing range.
The engine does not buffer out-of-order application frames. A possible
duplicate returns [`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L250)
with [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L252) and
[`expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L254). Accepted
application messages return
[`Application`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L245); accepted
Logon returns [`Ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L240).
Peer resend, reset, and other admin messages return
[`PeerResendRequested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L266),
[`SequenceReset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L274), or
[`Administrative`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L281).

Before encoding an outbound application order, validate its domain and route
constraints, then call
[`assign_application_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L905).
This is allowed only in `Ready`; once assigned, the sequence is never rolled
back after encode or send failure. Retain and transmit the resulting frame
under the host's journal/resend transaction. A possible-duplicate replay keeps
its original sequence; call
[`record_replay_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L926)
without advancing the outbound sequence counter.

## Health counters and errors

[`FixSessionMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L297)
reports transport connects/disconnects, inbound/outbound totals, application
message counts, gaps, duplicate/too-low sequence observations, resend counts,
heartbeat/TestRequest/Logon/Logout counts, timeout disconnects, and latest
inbound/outbound times. All fields are declared individually at lines 299–343;
they are counters/diagnostics, not proof of remote durable receipt.
[`FixSessionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L347)
distinguishes invalid state, time regression, malformed/mismatched identity,
sequence errors, missing tags, and encoding failures. A sequence assigned
before a later encode/send failure remains consumed; the host must resolve the
result through resend/recovery policy rather than reuse it.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`FixSessionMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L297)

| Field | Meaning |
| --- | --- |
| [`connections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L299) | Transport connections that reached Logon emission. |
| [`disconnects`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L301) | Transport disconnect notifications. |
| [`sequence_gaps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L311) | Inbound sequence gaps. |
| [`inbound_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L303) | Accepted inbound frames, including administrative frames. |
| [`outbound_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L305) | Newly sequenced outbound frames. |
| [`inbound_application_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L307) | Accepted inbound application frames. |
| [`outbound_application_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L309) | Assigned outbound application frames. |
| [`duplicate_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L313) | Possible-duplicate inbound frames. |
| [`sequence_too_low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L315) | Unflagged inbound sequence regressions. |
| [`resend_requests_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L317) | ResendRequests sent after inbound gaps. |
| [`resend_requests_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L319) | ResendRequests accepted from the peer. |
| [`heartbeats_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L321) | Heartbeats sent, including TestRequest responses. |
| [`heartbeats_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L323) | Heartbeats accepted from the peer. |
| [`test_requests_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L325) | TestRequests sent by the liveness timer. |
| [`test_requests_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L327) | TestRequests accepted from the peer. |
| [`logons_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L329) | Logon messages sent. |
| [`logons_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L331) | Logon messages accepted. |
| [`logouts_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L333) | Logout messages sent. |
| [`logouts_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L335) | Logout messages accepted. |
| [`timeout_disconnects`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L337) | Liveness or Logout timeout disconnect requests. |
| [`last_inbound_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L339) | Latest accepted/observed inbound timestamp. |
| [`last_outbound_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L341) | Latest newly sequenced outbound timestamp. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`FixSessionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L347)

| Variant field | Meaning |
| --- | --- |
| [`InvalidState.operation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L351) | Attempted operation name. |
| [`InvalidState.state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L353) | Current state. |
| [`HeartbeatIntervalMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L375) | Locally configured interval in seconds. |
| [`HeartbeatIntervalMismatch.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L377) | Peer-provided interval in seconds. |
| [`SequenceTooLow.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L384) | Current expected inbound sequence. |
| [`SequenceTooLow.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L386) | Received sequence. |
| [`InvalidResendRange.begin_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L391) | Requested beginning sequence. |
| [`InvalidResendRange.end_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L393) | Requested ending sequence. |
| [`TimestampRegression.previous_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L358) | Latest timestamp previously observed. |
| [`TimestampRegression.observed_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L360) | Regressing timestamp. |

### [`FixSessionAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L229)

| Variant field | Meaning |
| --- | --- |
| [`Ready.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L242) | Inbound Logon sequence number. |
| [`Application.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L247) | Accepted inbound sequence number. |
| [`PeerResendRequested.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L268) | Inbound ResendRequest sequence number. |
| [`PeerResendRequested.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L271) | Requested outbound sequence range. `end_seq_no == 0` means current end of retained history. |
| [`SequenceReset.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L276) | Inbound SequenceReset message sequence number. |
| [`SequenceReset.next_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L278) | New next inbound sequence number. |
| [`Administrative.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L283) | Accepted inbound sequence number. |
| [`Administrative.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L285) | Known administrative message kind. |
| [`Disconnect.reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L290) | Protocol reason for the disconnect request. |

## See also

- [FIX codec and session contracts](fix-codec-and-session.md) — parsing,
  encoding, profile checks, and resend storage.
- [FIX typed order/admin messages](fix-message-contracts.md) — builders and
  message-specific encoders.
- [FIX durable sequence and resend storage](fix-persistence.md) — snapshots,
  append records, retention, and replay integrity.
