# FIX Codec and Session Contracts

[`of_fix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/lib.rs#L1) provides a transport-independent,
low-allocation FIX tag-value codec, profile validation, session sequencing,
resend planning, and bounded transcript capture. Parsed values borrow their
input frame; the caller owns the frame and scratch buffers. Encoders write into
caller-owned buffers and calculate FIX `BodyLength(9)` and `CheckSum(10)`.
The crate does not own a socket, scheduler, credentials, or transmission loop.

## Standard tag and message constants

The standard tag catalog is defined by [`FixTag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L19). Each associated constant links to its exact declaration; the standard name and numeric tag are recorded beside it.

| Constant | FIX tag |
| --- | --- |
| [`BEGIN_STRING`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L23) | `BeginString(8)` |
| [`ACCOUNT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L25) | `Account(1)` |
| [`BODY_LENGTH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L27) | `BodyLength(9)` |
| [`BEGIN_SEQ_NO`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L29) | `BeginSeqNo(7)` |
| [`END_SEQ_NO`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L31) | `EndSeqNo(16)` |
| [`MSG_TYPE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L33) | `MsgType(35)` |
| [`MSG_SEQ_NUM`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L35) | `MsgSeqNum(34)` |
| [`NEW_SEQ_NO`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L37) | `NewSeqNo(36)` |
| [`POSS_DUP_FLAG`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L39) | `PossDupFlag(43)` |
| [`REF_SEQ_NUM`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L41) | `RefSeqNum(45)` |
| [`SENDER_COMP_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L43) | `SenderCompID(49)` |
| [`SENDING_TIME`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L45) | `SendingTime(52)` |
| [`TARGET_COMP_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L47) | `TargetCompID(56)` |
| [`CL_ORD_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L49) | `ClOrdID(11)` |
| [`ORIG_CL_ORD_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L51) | `OrigClOrdID(41)` |
| [`ORDER_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L53) | `OrderID(37)` |
| [`EXEC_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L55) | `ExecID(17)` |
| [`EXEC_TYPE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L57) | `ExecType(150)` |
| [`ORD_STATUS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L59) | `OrdStatus(39)` |
| [`SIDE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L63) | `Side(54)` |
| [`TRADING_SESSION_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L65) | `TradingSessionID(336)` |
| [`ENCODED_TEXT_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L67) | `EncodedTextLen(354)` |
| [`ORDER_QTY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L69) | `OrderQty(38)` |
| [`ORD_TYPE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L71) | `OrdType(40)` |
| [`TIME_IN_FORCE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L75) | `TimeInForce(59)` |
| [`STOP_PX`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L77) | `StopPx(99)` |
| [`LAST_QTY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L79) | `LastQty(32)` |
| [`LAST_PX`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L81) | `LastPx(31)` |
| [`CUM_QTY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L83) | `CumQty(14)` |
| [`LEAVES_QTY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L85) | `LeavesQty(151)` |
| [`AVG_PX`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L87) | `AvgPx(6)` |
| [`TRANSACT_TIME`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L89) | `TransactTime(60)` |
| [`TEXT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L91) | `Text(58)` |
| [`ENCRYPT_METHOD`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L93) | `EncryptMethod(98)` |
| [`TEST_REQ_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L95) | `TestReqID(112)` |
| [`ORIG_SENDING_TIME`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L97) | `OrigSendingTime(122)` |
| [`HEART_BT_INT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L99) | `HeartBtInt(108)` |
| [`GAP_FILL_FLAG`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L101) | `GapFillFlag(123)` |
| [`RESET_SEQ_NUM_FLAG`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L103) | `ResetSeqNumFlag(141)` |
| [`REF_TAG_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L105) | `RefTagID(371)` |
| [`REF_MSG_TYPE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L107) | `RefMsgType(372)` |
| [`SESSION_REJECT_REASON`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L109) | `SessionRejectReason(373)` |
| [`BUSINESS_REJECT_REF_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L111) | `BusinessRejectRefID(379)` |
| [`BUSINESS_REJECT_REASON`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L113) | `BusinessRejectReason(380)` |
| [`SECONDARY_CL_ORD_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L115) | `SecondaryClOrdID(526)` |
| [`MASS_CANCEL_REQUEST_TYPE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L117) | `MassCancelRequestType(530)` |
| [`MASS_STATUS_REQ_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L119) | `MassStatusReqID(584)` |
| [`MASS_STATUS_REQ_TYPE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L121) | `MassStatusReqType(585)` |
| [`TRADING_SESSION_SUB_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L123) | `TradingSessionSubID(625)` |
| [`ACCT_ID_SOURCE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L125) | `AcctIDSource(660)` |
| [`CHECK_SUM`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L127) | `CheckSum(10)` |

[`FixMsgType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L193) exposes standard session, order, and reject message identifiers as static bytes:
[`TEST_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L199) (`1`), [`RESEND_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L201) (`2`), [`REJECT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L203) (`3`), [`LOGOUT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L207) (`5`), [`ORDER_CANCEL_REJECT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L211) (`9`), [`LOGON`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L213) (`A`), [`NEW_ORDER_SINGLE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L215) (`D`), [`ORDER_CANCEL_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L217) (`F`), [`ORDER_CANCEL_REPLACE_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L219) (`G`), [`ORDER_STATUS_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L221) (`H`), [`BUSINESS_MESSAGE_REJECT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L223) (`j`), [`ORDER_MASS_CANCEL_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L225) (`q`), and [`ORDER_MASS_STATUS_REQUEST`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L227) (`AF`). They are identifiers for the codec/session contract, not evidence that a particular counterparty supports a message.

## Parse and inspect one frame
The stateless [`FixDecoder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L149) is a small facade over caller-owned scratch; [`parse`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L163) validates one complete frame and returns a borrowed view. [`FixMsgType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L193) represents FIX `MsgType(35)` as static bytes, so standard and profile-specific kinds can be compared without allocating.


Represent numeric tags with [`FixTag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L19).
[`FixFieldView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L481)
provides a borrowed tag/value pair; initialize caller scratch with
[`FixFieldView::empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L490).
[`parse_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L25) validates one
complete frame into that scratch and returns a borrowed
[`FixMessageView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L618).
The message view exposes its original [`raw`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L625)
frame and parsed [`fields`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L630).
Query tags with [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L635),
read the message type with [`msg_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L643)
or [`typed_msg_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L648),
and inspect session sequence/duplicate flags with
[`msg_seq_num`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L663),
[`poss_dup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L668), and
[`gap_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L673).
[`debug_render`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L696) is for
diagnostics; it allocates a `String` and should stay off a latency-critical path.

The parsing failure type is [`FixParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L77).
It distinguishes framing/checksum/length errors, malformed tags and values,
missing required envelope fields, and insufficient field scratch. A parse
failure does not produce a partial message view. Keep the input bytes alive as
long as any message or field view is used.

## Encode and validate profiles

[`encode_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L174) writes a generic
message to a reusable `Vec<u8>`. [`FixEncoder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L174)
holds that reusable buffer; construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L180)
or [`with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L185), then
call [`encode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L197) or
[`encode_typed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L243).
Inspect the encoded bytes through [`buffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L253),
reuse capacity with [`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L258),
or transfer ownership with [`into_buffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L263).
Encoding validates values before replacing the output frame; errors are
reported by [`FixEncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L143).

[`FixMessageRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L16) declares
required and disallowed tags for a message type. A borrowed
[`FixDictionary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L83) groups
those rules by [`FixVersion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L139);
[`rule_for`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L105) selects by
typed message ID and [`validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L122)
checks a parsed view. This is a deliberately small profile contract, not a full
venue dictionary: field types, conditional requirements, nested groups, and
counterparty extensions need explicit profile logic.

When a parser still has the original `MsgType(35)` bytes, use
[`rule_for_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L110) to select
a dictionary rule without first allocating a typed wrapper. On parsed session
messages, [`new_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L678)
reads `NewSeqNo(36)` as an optional integer; malformed or absent values produce
`None` and must be rejected by the message-specific handler.

For a flat repeating group, declare its count/delimiter/allowed tags with
[`FixRepeatingGroupDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L506)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L514),
then parse group boundaries with
[`FixMessageView::repeating_group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L712)
using caller-owned [`FixRepeatingGroupEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L544)
scratch. The returned [`FixRepeatingGroupView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L584)
and [`FixRepeatingGroup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L563)
borrow the same original frame. The paired
[`encode_message_with_repeating_group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L195)
and [`FixEncoder::encode_with_repeating_group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L218)
support a single flat group; nested groups are not inferred.

## Session sequence and action ownership

[`FixSequenceTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L239)
tracks next inbound and outbound sequence numbers. Create the initial state
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L253), or restore counters
with [`from_next`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L263). Observe
inbound sequence values through [`observe_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L307);
gaps, duplicates, and resets are represented as typed actions and errors rather
than being hidden as automatic network behavior. A [`FixSequenceSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L188)
captures the session identity and counters, while
[`FixOwnedSequenceSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L334) owns
the values for storage/restart workflows. Durable persistence is host-owned.

The tracker allocates the next outbound number with
[`assign_outbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L281), and
[`observe_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L292) extracts
sequence and duplicate flags from a parsed message before delegating to inbound
sequence handling. Apply a validated reset with
[`apply_sequence_reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L346);
restore trusted counters with [`set_next_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L361)
and [`set_next_outbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L366), or
reset both directions with [`reset_to_one`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L394).
`apply_sequence_reset` rejects zero or a decrease; the trusted setters are for
validated persisted recovery and clamp zero to the protocol's initial sequence.

[`FixSessionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L495) coordinates
logon/logout, heartbeats, TestRequest, session identity, sequence gaps,
ResendRequest, SequenceReset, duplicate handling, and timer transitions. It
consumes validated message views and emits
[`FixSessionAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L229) values for
the host to send, replay, gap-fill, reject, mark ready, or disconnect. Timer
progress is caller-driven with monotonic time. The engine does not transmit an
action or schedule a future timer on its own. The live integration and its
transport/profile contracts are detailed in
[FIX Execution Adapter](fix-execution-adapter.md).

## Resend retention and transcript evidence

[`FixResendStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L19) retains
bounded original outbound messages and plans replay versus gap-fill responses.
Configure its caps through [`FixResendStoreConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L653),
record original frames with [`record_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L78),
and plan a peer's requested range with
[`plan_resend_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L146).
Encoding replay uses [`encode_poss_dup_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L227)
to set `PossDupFlag(43)` and `OrigSendingTime(122)`; callers must preserve the
original application message and sequence.

[`FixTranscriptCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L336)
stores bounded metadata and optionally raw frames according to
[`FixTranscriptConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L89).
Its [`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L485) expose capture,
retention, eviction, and rolling-hash counts. A transcript is diagnostic and
certification evidence; its rolling hash is not a cryptographic signature and
does not establish venue certification.

[`clear_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L479)
releases retained transcript records and raw-byte accounting while preserving
cumulative capture/drop/eviction counters and the rolling hash. Use it to bound
memory across observation windows without misrepresenting cumulative evidence.

## Admin reject parsing and session message builders

Parse a validated Session Reject with
[`parse_session_reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L126) or a
BusinessMessageReject with
[`parse_business_message_reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L147).
Both return borrowed reject views; they validate the message type and required
fields but rely on the caller to have parsed the complete FIX frame first.

The reusable-buffer admin encoders are
[`encode_logon`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L293),
[`encode_heartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L318),
[`encode_test_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L345),
[`encode_resend_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L360),
[`encode_sequence_reset_gap_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L382),
and [`encode_logout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L402).
They write standard session headers and required admin fields, reject SOH
inside a value, and update the caller's output only after successful encoding.
The host assigns sequence numbers and sends resulting bytes.

For typed order/admin builders and reject views, see
[FIX typed order/admin messages](fix-message-contracts.md). The complete
session state/action contract is in
[FIX session state machine](fix-session-state-machine.md), and file-backed
sequence/resend behavior is in
[FIX sequence, resend, and transcript persistence](fix-persistence.md).

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`FixFieldView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L481)

| Field | Meaning |
| --- | --- |
| [`tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L483) | Numeric FIX tag. |
| [`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L485) | Borrowed field value bytes. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`FixGroupError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L17)

| Variant field | Meaning |
| --- | --- |
| [`ScratchTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L25) | Number of entries declared by the message. |
| [`ScratchTooSmall.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L27) | Number of boundaries supplied by the caller. |
| [`MissingDelimiter.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L32) | Zero-based entry index. |
| [`MissingDelimiter.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L34) | Expected delimiter tag. |
| [`UnexpectedField.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L39) | Field index in the parsed message. |
| [`UnexpectedField.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L41) | Unexpected tag. |

### [`FixParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L77)

| Variant field | Meaning |
| --- | --- |
| [`ScratchTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L89) | Required number of fields. |
| [`ScratchTooSmall.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L91) | Provided scratch capacity. |
| [`BodyLengthMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L98) | Length declared by tag `9`. |
| [`BodyLengthMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L100) | Length computed from raw frame bytes. |
| [`ChecksumMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L107) | Checksum declared by tag `10`. |
| [`ChecksumMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L109) | Checksum computed from raw frame bytes. |

### [`FixEncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L143)

| Variant field | Meaning |
| --- | --- |
| [`MissingRepeatingGroupDelimiter.group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L155) | Zero-based entry index. |
| [`MissingRepeatingGroupDelimiter.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L157) | Expected delimiter tag. |
| [`InvalidRepeatingGroupField.group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L162) | Zero-based entry index. |
| [`InvalidRepeatingGroupField.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L164) | Zero-based field index within the entry. |
| [`InvalidRepeatingGroupField.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L166) | Invalid tag. |
| [`RepeatedRepeatingGroupDelimiter.group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L171) | Zero-based entry index. |
| [`RepeatedRepeatingGroupDelimiter.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L173) | Zero-based field index within the entry. |
| [`RepeatedRepeatingGroupDelimiter.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L175) | Repeated delimiter tag. |

### [`FixProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L212)

| Variant field | Meaning |
| --- | --- |
| [`VersionMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L221) | Version expected by the dictionary. |
| [`VersionMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L223) | Version declared by the message. |
| [`MissingRequiredTag.msg_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L232) | Message type being validated. |
| [`MissingRequiredTag.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L234) | Required tag that was not present. |
| [`DisallowedTag.msg_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L239) | Message type being validated. |
| [`DisallowedTag.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L241) | Disallowed tag that was present. |

### [`FixTranscriptError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L138)

| Variant field | Meaning |
| --- | --- |
| [`MsgTypeTooLong.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L142) | Configured capacity in bytes. |
| [`MsgTypeTooLong.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L144) | Actual supplied byte length. |
