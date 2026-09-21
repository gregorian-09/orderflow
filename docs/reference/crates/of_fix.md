# `of_fix` Reference

> Generated from `crates/of_fix/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.1.0`<br>
**Description:** Low-allocation FIX tag-value codec primitives for Orderflow execution adapters<br>
**Source:** [`crates/of_fix/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_fix/src)<br>
**Generated Rustdoc:** [open `of_fix` Rustdoc](https://docs.rs/of_fix/0.1.0/of_fix/)

This page is the crate-level index. The source links and generated
Rustdoc are authoritative for exact signatures, conditional compilation,
multiline declarations, and implementation-specific detail.

## Features

- No crate-defined features.

## Local Dependencies

- No local workspace dependencies.

## Public Declaration Index

| Kind | Name | Summary | Source | Docs marker |
| --- | --- | --- | --- | --- |
| `fn` | `parse_message` | Parses and validates a FIX tag-value message into `scratch` | [`crates/of_fix/src/codec.rs:13`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L13) | `present` |
| `fn` | `parse_session_reject` | Parses a validated Session Reject `<3>` message into a borrowed view | [`crates/of_fix/src/codec.rs:114`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L114) | `present` |
| `fn` | `parse_business_message_reject` | Parses a validated BusinessMessageReject `<j>` message into a borrowed view | [`crates/of_fix/src/codec.rs:135`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L135) | `present` |
| `fn` | `encode_message` | Encodes a FIX tag-value message into `out` | [`crates/of_fix/src/codec.rs:162`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L162) | `present` |
| `fn` | `encode_message_with_repeating_group` | Encodes a FIX message with one flat repeating group appended to `fields` | [`crates/of_fix/src/codec.rs:183`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L183) | `present` |
| `fn` | `encode_poss_dup_replay` | Encodes a retained source message as a possible-duplicate resend | [`crates/of_fix/src/codec.rs:215`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L215) | `present` |
| `fn` | `encode_logon` | Encodes a Logon `<A>` admin message | [`crates/of_fix/src/codec.rs:281`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L281) | `present` |
| `fn` | `encode_heartbeat` | Encodes a Heartbeat `<0>` admin message | [`crates/of_fix/src/codec.rs:306`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L306) | `present` |
| `fn` | `encode_test_request` | Encodes a TestRequest `<1>` admin message | [`crates/of_fix/src/codec.rs:333`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L333) | `present` |
| `fn` | `encode_resend_request` | Encodes a ResendRequest `<2>` admin message | [`crates/of_fix/src/codec.rs:348`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L348) | `present` |
| `fn` | `encode_sequence_reset_gap_fill` | Encodes a SequenceReset `<4>` gap-fill admin message | [`crates/of_fix/src/codec.rs:370`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L370) | `present` |
| `fn` | `encode_logout` | Encodes a Logout `<5>` admin message | [`crates/of_fix/src/codec.rs:390`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L390) | `present` |
| `fn` | `encode_new_order_single` | Encodes a NewOrderSingle `<D>` application message | [`crates/of_fix/src/codec.rs:420`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L420) | `present` |
| `fn` | `encode_order_cancel_request` | Encodes an OrderCancelRequest `<F>` application message | [`crates/of_fix/src/codec.rs:479`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L479) | `present` |
| `fn` | `encode_order_cancel_replace_request` | Encodes an OrderCancelReplaceRequest `<G>` application message | [`crates/of_fix/src/codec.rs:521`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L521) | `present` |
| `fn` | `encode_order_status_request` | Encodes an OrderStatusRequest `<H>` application message | [`crates/of_fix/src/codec.rs:581`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L581) | `present` |
| `fn` | `encode_order_mass_cancel_request` | Encodes an OrderMassCancelRequest `<q>` application message | [`crates/of_fix/src/codec.rs:610`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L610) | `present` |
| `fn` | `encode_order_mass_status_request` | Encodes an OrderMassStatusRequest `<AF>` application message | [`crates/of_fix/src/codec.rs:669`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L669) | `present` |
| `fn` | `checksum` | Computes a FIX modulo-256 checksum | [`crates/of_fix/src/codec.rs:873`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L873) | `present` |
| `fn` | `debug_render` | Renders a FIX frame with `\|` in place of SOH | [`crates/of_fix/src/codec.rs:1304`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec.rs#L1304) | `present` |
| `enum` | `FixGroupError` | Errors returned while interpreting a flat FIX repeating group | [`crates/of_fix/src/errors.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L6) | `present` |
| `enum` | `FixParseError` | FIX parse and validation errors | [`crates/of_fix/src/errors.rs:66`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L66) | `present` |
| `enum` | `FixEncodeError` | FIX encode errors | [`crates/of_fix/src/errors.rs:132`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L132) | `present` |
| `enum` | `FixProfileError` | FIX dictionary/profile validation errors | [`crates/of_fix/src/errors.rs:201`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L201) | `present` |
| `enum` | `FixRejectParseError` | FIX reject-message parse errors | [`crates/of_fix/src/errors.rs:262`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L262) | `present` |
| `struct` | `FixSessionRejectView` | Borrowed Session Reject `<3>` view | [`crates/of_fix/src/errors.rs:285`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L285) | `present` |
| `fn` | `ref_seq_num` | Returns `RefSeqNum(45)` | [`crates/of_fix/src/errors.rs:295`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L295) | `present` |
| `fn` | `ref_tag_id` | Returns `RefTagID(371)` when present | [`crates/of_fix/src/errors.rs:300`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L300) | `present` |
| `fn` | `ref_msg_type` | Returns `RefMsgType(372)` when present | [`crates/of_fix/src/errors.rs:305`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L305) | `present` |
| `fn` | `session_reject_reason` | Returns `SessionRejectReason(373)` when present | [`crates/of_fix/src/errors.rs:310`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L310) | `present` |
| `fn` | `text` | Returns `Text(58)` when present | [`crates/of_fix/src/errors.rs:315`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L315) | `present` |
| `struct` | `FixBusinessMessageRejectView` | Borrowed BusinessMessageReject `<j>` view | [`crates/of_fix/src/errors.rs:322`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L322) | `present` |
| `fn` | `ref_seq_num` | Returns `RefSeqNum(45)` when present | [`crates/of_fix/src/errors.rs:332`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L332) | `present` |
| `fn` | `ref_msg_type` | Returns required `RefMsgType(372)` | [`crates/of_fix/src/errors.rs:337`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L337) | `present` |
| `fn` | `business_reject_ref_id` | Returns `BusinessRejectRefID(379)` when present | [`crates/of_fix/src/errors.rs:342`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L342) | `present` |
| `fn` | `business_reject_reason` | Returns required `BusinessRejectReason(380)` | [`crates/of_fix/src/errors.rs:347`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L347) | `present` |
| `fn` | `text` | Returns `Text(58)` when present | [`crates/of_fix/src/errors.rs:352`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L352) | `present` |
| `const` | `SOH` | FIX field delimiter byte | [`crates/of_fix/src/foundation.rs:4`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L4) | `present` |
| `struct` | `FixTag` | Numeric FIX tag identifier | [`crates/of_fix/src/foundation.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L8) | `present` |
| `const` | `BEGIN_STRING` | `BeginString(8)` | [`crates/of_fix/src/foundation.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L12) | `present` |
| `const` | `ACCOUNT` | `Account(1)` | [`crates/of_fix/src/foundation.rs:14`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L14) | `present` |
| `const` | `BODY_LENGTH` | `BodyLength(9)` | [`crates/of_fix/src/foundation.rs:16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L16) | `present` |
| `const` | `BEGIN_SEQ_NO` | `BeginSeqNo(7)` | [`crates/of_fix/src/foundation.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L18) | `present` |
| `const` | `END_SEQ_NO` | `EndSeqNo(16)` | [`crates/of_fix/src/foundation.rs:20`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L20) | `present` |
| `const` | `MSG_TYPE` | `MsgType(35)` | [`crates/of_fix/src/foundation.rs:22`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L22) | `present` |
| `const` | `MSG_SEQ_NUM` | `MsgSeqNum(34)` | [`crates/of_fix/src/foundation.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L24) | `present` |
| `const` | `NEW_SEQ_NO` | `NewSeqNo(36)` | [`crates/of_fix/src/foundation.rs:26`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L26) | `present` |
| `const` | `POSS_DUP_FLAG` | `PossDupFlag(43)` | [`crates/of_fix/src/foundation.rs:28`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L28) | `present` |
| `const` | `REF_SEQ_NUM` | `RefSeqNum(45)` | [`crates/of_fix/src/foundation.rs:30`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L30) | `present` |
| `const` | `SENDER_COMP_ID` | `SenderCompID(49)` | [`crates/of_fix/src/foundation.rs:32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L32) | `present` |
| `const` | `SENDING_TIME` | `SendingTime(52)` | [`crates/of_fix/src/foundation.rs:34`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L34) | `present` |
| `const` | `TARGET_COMP_ID` | `TargetCompID(56)` | [`crates/of_fix/src/foundation.rs:36`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L36) | `present` |
| `const` | `CL_ORD_ID` | `ClOrdID(11)` | [`crates/of_fix/src/foundation.rs:38`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L38) | `present` |
| `const` | `ORIG_CL_ORD_ID` | `OrigClOrdID(41)` | [`crates/of_fix/src/foundation.rs:40`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L40) | `present` |
| `const` | `ORDER_ID` | `OrderID(37)` | [`crates/of_fix/src/foundation.rs:42`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L42) | `present` |
| `const` | `EXEC_ID` | `ExecID(17)` | [`crates/of_fix/src/foundation.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L44) | `present` |
| `const` | `EXEC_TYPE` | `ExecType(150)` | [`crates/of_fix/src/foundation.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L46) | `present` |
| `const` | `ORD_STATUS` | `OrdStatus(39)` | [`crates/of_fix/src/foundation.rs:48`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L48) | `present` |
| `const` | `SYMBOL` | `Symbol(55)` | [`crates/of_fix/src/foundation.rs:50`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L50) | `present` |
| `const` | `SIDE` | `Side(54)` | [`crates/of_fix/src/foundation.rs:52`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L52) | `present` |
| `const` | `TRADING_SESSION_ID` | `TradingSessionID(336)` | [`crates/of_fix/src/foundation.rs:54`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L54) | `present` |
| `const` | `ENCODED_TEXT_LEN` | `EncodedTextLen(354)` | [`crates/of_fix/src/foundation.rs:56`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L56) | `present` |
| `const` | `ORDER_QTY` | `OrderQty(38)` | [`crates/of_fix/src/foundation.rs:58`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L58) | `present` |
| `const` | `ORD_TYPE` | `OrdType(40)` | [`crates/of_fix/src/foundation.rs:60`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L60) | `present` |
| `const` | `PRICE` | `Price(44)` | [`crates/of_fix/src/foundation.rs:62`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L62) | `present` |
| `const` | `TIME_IN_FORCE` | `TimeInForce(59)` | [`crates/of_fix/src/foundation.rs:64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L64) | `present` |
| `const` | `STOP_PX` | `StopPx(99)` | [`crates/of_fix/src/foundation.rs:66`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L66) | `present` |
| `const` | `LAST_QTY` | `LastQty(32)` | [`crates/of_fix/src/foundation.rs:68`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L68) | `present` |
| `const` | `LAST_PX` | `LastPx(31)` | [`crates/of_fix/src/foundation.rs:70`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L70) | `present` |
| `const` | `CUM_QTY` | `CumQty(14)` | [`crates/of_fix/src/foundation.rs:72`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L72) | `present` |
| `const` | `LEAVES_QTY` | `LeavesQty(151)` | [`crates/of_fix/src/foundation.rs:74`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L74) | `present` |
| `const` | `AVG_PX` | `AvgPx(6)` | [`crates/of_fix/src/foundation.rs:76`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L76) | `present` |
| `const` | `TRANSACT_TIME` | `TransactTime(60)` | [`crates/of_fix/src/foundation.rs:78`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L78) | `present` |
| `const` | `TEXT` | `Text(58)` | [`crates/of_fix/src/foundation.rs:80`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L80) | `present` |
| `const` | `ENCRYPT_METHOD` | `EncryptMethod(98)` | [`crates/of_fix/src/foundation.rs:82`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L82) | `present` |
| `const` | `TEST_REQ_ID` | `TestReqID(112)` | [`crates/of_fix/src/foundation.rs:84`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L84) | `present` |
| `const` | `ORIG_SENDING_TIME` | `OrigSendingTime(122)` | [`crates/of_fix/src/foundation.rs:86`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L86) | `present` |
| `const` | `HEART_BT_INT` | `HeartBtInt(108)` | [`crates/of_fix/src/foundation.rs:88`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L88) | `present` |
| `const` | `GAP_FILL_FLAG` | `GapFillFlag(123)` | [`crates/of_fix/src/foundation.rs:90`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L90) | `present` |
| `const` | `RESET_SEQ_NUM_FLAG` | `ResetSeqNumFlag(141)` | [`crates/of_fix/src/foundation.rs:92`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L92) | `present` |
| `const` | `REF_TAG_ID` | `RefTagID(371)` | [`crates/of_fix/src/foundation.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L94) | `present` |
| `const` | `REF_MSG_TYPE` | `RefMsgType(372)` | [`crates/of_fix/src/foundation.rs:96`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L96) | `present` |
| `const` | `SESSION_REJECT_REASON` | `SessionRejectReason(373)` | [`crates/of_fix/src/foundation.rs:98`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L98) | `present` |
| `const` | `BUSINESS_REJECT_REF_ID` | `BusinessRejectRefID(379)` | [`crates/of_fix/src/foundation.rs:100`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L100) | `present` |
| `const` | `BUSINESS_REJECT_REASON` | `BusinessRejectReason(380)` | [`crates/of_fix/src/foundation.rs:102`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L102) | `present` |
| `const` | `SECONDARY_CL_ORD_ID` | `SecondaryClOrdID(526)` | [`crates/of_fix/src/foundation.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L104) | `present` |
| `const` | `MASS_CANCEL_REQUEST_TYPE` | `MassCancelRequestType(530)` | [`crates/of_fix/src/foundation.rs:106`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L106) | `present` |
| `const` | `MASS_STATUS_REQ_ID` | `MassStatusReqID(584)` | [`crates/of_fix/src/foundation.rs:108`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L108) | `present` |
| `const` | `MASS_STATUS_REQ_TYPE` | `MassStatusReqType(585)` | [`crates/of_fix/src/foundation.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L110) | `present` |
| `const` | `TRADING_SESSION_SUB_ID` | `TradingSessionSubID(625)` | [`crates/of_fix/src/foundation.rs:112`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L112) | `present` |
| `const` | `ACCT_ID_SOURCE` | `AcctIDSource(660)` | [`crates/of_fix/src/foundation.rs:114`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L114) | `present` |
| `const` | `CHECK_SUM` | `CheckSum(10)` | [`crates/of_fix/src/foundation.rs:116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L116) | `present` |
| `enum` | `FixVersion` | Known FIX begin-string versions | [`crates/of_fix/src/foundation.rs:128`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L128) | `present` |
| `fn` | `as_bytes` | Returns the wire begin-string bytes | [`crates/of_fix/src/foundation.rs:145`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L145) | `present` |
| `fn` | `from_bytes` | Parses a known begin-string version | [`crates/of_fix/src/foundation.rs:157`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L157) | `present` |
| `struct` | `FixMsgType` | FIX `MsgType(35)` identifier | [`crates/of_fix/src/foundation.rs:182`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L182) | `present` |
| `const` | `HEARTBEAT` | `Heartbeat(0)` | [`crates/of_fix/src/foundation.rs:186`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L186) | `present` |
| `const` | `TEST_REQUEST` | `TestRequest(1)` | [`crates/of_fix/src/foundation.rs:188`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L188) | `present` |
| `const` | `RESEND_REQUEST` | `ResendRequest(2)` | [`crates/of_fix/src/foundation.rs:190`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L190) | `present` |
| `const` | `REJECT` | `Reject(3)` | [`crates/of_fix/src/foundation.rs:192`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L192) | `present` |
| `const` | `SEQUENCE_RESET` | `SequenceReset(4)` | [`crates/of_fix/src/foundation.rs:194`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L194) | `present` |
| `const` | `LOGOUT` | `Logout(5)` | [`crates/of_fix/src/foundation.rs:196`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L196) | `present` |
| `const` | `EXECUTION_REPORT` | `ExecutionReport(8)` | [`crates/of_fix/src/foundation.rs:198`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L198) | `present` |
| `const` | `ORDER_CANCEL_REJECT` | `OrderCancelReject(9)` | [`crates/of_fix/src/foundation.rs:200`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L200) | `present` |
| `const` | `LOGON` | `Logon(A)` | [`crates/of_fix/src/foundation.rs:202`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L202) | `present` |
| `const` | `NEW_ORDER_SINGLE` | `NewOrderSingle(D)` | [`crates/of_fix/src/foundation.rs:204`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L204) | `present` |
| `const` | `ORDER_CANCEL_REQUEST` | `OrderCancelRequest(F)` | [`crates/of_fix/src/foundation.rs:206`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L206) | `present` |
| `const` | `ORDER_CANCEL_REPLACE_REQUEST` | `OrderCancelReplaceRequest(G)` | [`crates/of_fix/src/foundation.rs:208`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L208) | `present` |
| `const` | `ORDER_STATUS_REQUEST` | `OrderStatusRequest(H)` | [`crates/of_fix/src/foundation.rs:210`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L210) | `present` |
| `const` | `BUSINESS_MESSAGE_REJECT` | `BusinessMessageReject(j)` | [`crates/of_fix/src/foundation.rs:212`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L212) | `present` |
| `const` | `ORDER_MASS_CANCEL_REQUEST` | `OrderMassCancelRequest(q)` | [`crates/of_fix/src/foundation.rs:214`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L214) | `present` |
| `const` | `ORDER_MASS_STATUS_REQUEST` | `OrderMassStatusRequest(AF)` | [`crates/of_fix/src/foundation.rs:216`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L216) | `present` |
| `fn` | `from_static` | Creates a message type from a static byte slice | [`crates/of_fix/src/foundation.rs:222`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L222) | `present` |
| `fn` | `from_bytes` | Parses a known message type | [`crates/of_fix/src/foundation.rs:227`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L227) | `present` |
| `fn` | `as_bytes` | Returns the wire message-type bytes | [`crates/of_fix/src/foundation.rs:250`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L250) | `present` |
| `fn` | `name` | Returns a human-readable message type name for diagnostics | [`crates/of_fix/src/foundation.rs:255`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L255) | `present` |
| `enum` | `FixOrderSide` | Common FIX `Side(54)` values for order-entry builders | [`crates/of_fix/src/foundation.rs:287`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L287) | `present` |
| `fn` | `as_bytes` | Returns the wire value | [`crates/of_fix/src/foundation.rs:298`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L298) | `present` |
| `fn` | `from_bytes` | Parses a common side value | [`crates/of_fix/src/foundation.rs:307`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L307) | `present` |
| `enum` | `FixOrdType` | Common FIX `OrdType(40)` values for order-entry builders | [`crates/of_fix/src/foundation.rs:320`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L320) | `present` |
| `fn` | `as_bytes` | Returns the wire value | [`crates/of_fix/src/foundation.rs:333`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L333) | `present` |
| `fn` | `from_bytes` | Parses a common order type | [`crates/of_fix/src/foundation.rs:343`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L343) | `present` |
| `enum` | `FixTimeInForce` | Common FIX `TimeInForce(59)` values for order-entry builders | [`crates/of_fix/src/foundation.rs:357`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L357) | `present` |
| `fn` | `as_bytes` | Returns the wire value | [`crates/of_fix/src/foundation.rs:372`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L372) | `present` |
| `fn` | `from_bytes` | Parses a common time-in-force value | [`crates/of_fix/src/foundation.rs:383`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L383) | `present` |
| `enum` | `FixMassCancelRequestType` | Common FIX `MassCancelRequestType(530)` values | [`crates/of_fix/src/foundation.rs:398`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L398) | `present` |
| `fn` | `as_bytes` | Returns the wire value | [`crates/of_fix/src/foundation.rs:417`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L417) | `present` |
| `enum` | `FixMassStatusReqType` | Common FIX `MassStatusReqType(585)` values | [`crates/of_fix/src/foundation.rs:433`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L433) | `present` |
| `fn` | `as_bytes` | Returns the wire value | [`crates/of_fix/src/foundation.rs:454`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L454) | `present` |
| `struct` | `FixFieldView` | Borrowed FIX tag-value field | [`crates/of_fix/src/foundation.rs:470`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L470) | `present` |
| `fn` | `empty` | Creates an empty field placeholder for scratch buffers | [`crates/of_fix/src/foundation.rs:479`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L479) | `present` |
| `struct` | `FixRepeatingGroupDefinition` | Describes one flat FIX repeating group | [`crates/of_fix/src/foundation.rs:495`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L495) | `present` |
| `fn` | `new` | Creates a flat repeating-group definition | [`crates/of_fix/src/foundation.rs:503`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L503) | `present` |
| `fn` | `count_tag` | Returns the group count tag | [`crates/of_fix/src/foundation.rs:512`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L512) | `present` |
| `fn` | `delimiter_tag` | Returns the first-field delimiter tag | [`crates/of_fix/src/foundation.rs:517`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L517) | `present` |
| `fn` | `field_tags` | Returns all tags allowed inside each group entry | [`crates/of_fix/src/foundation.rs:522`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L522) | `present` |
| `struct` | `FixRepeatingGroupEntry` | Caller-owned boundary storage for one parsed repeating-group entry | [`crates/of_fix/src/foundation.rs:533`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L533) | `present` |
| `fn` | `empty` | Creates an empty boundary slot for caller-provided scratch storage | [`crates/of_fix/src/foundation.rs:540`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L540) | `present` |
| `fn` | `field_range` | Returns the field range occupied by this entry in the parsed message | [`crates/of_fix/src/foundation.rs:545`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L545) | `present` |
| `struct` | `FixRepeatingGroup` | Borrowed fields for one repeating-group entry | [`crates/of_fix/src/foundation.rs:552`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L552) | `present` |
| `fn` | `fields` | Returns the entry fields in wire order | [`crates/of_fix/src/foundation.rs:558`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L558) | `present` |
| `fn` | `get` | Returns the first value for `tag` in this entry | [`crates/of_fix/src/foundation.rs:563`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L563) | `present` |
| `struct` | `FixRepeatingGroupView` | Borrowed view over the entries of one flat repeating group | [`crates/of_fix/src/foundation.rs:573`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L573) | `present` |
| `fn` | `len` | Returns the number of parsed group entries | [`crates/of_fix/src/foundation.rs:580`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L580) | `present` |
| `fn` | `is_empty` | Returns true when no entries were declared | [`crates/of_fix/src/foundation.rs:585`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L585) | `present` |
| `fn` | `get` | Returns one entry by zero-based index | [`crates/of_fix/src/foundation.rs:590`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L590) | `present` |
| `fn` | `iter` | Iterates over entries in wire order without allocating | [`crates/of_fix/src/foundation.rs:598`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L598) | `present` |
| `struct` | `FixMessageView` | Borrowed view over a validated FIX message | [`crates/of_fix/src/foundation.rs:607`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L607) | `present` |
| `fn` | `raw` | Returns the raw FIX frame bytes | [`crates/of_fix/src/foundation.rs:614`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L614) | `present` |
| `fn` | `fields` | Returns parsed fields in wire order | [`crates/of_fix/src/foundation.rs:619`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L619) | `present` |
| `fn` | `get` | Returns the first field value for `tag` | [`crates/of_fix/src/foundation.rs:624`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L624) | `present` |
| `fn` | `msg_type` | Returns `MsgType(35)` | [`crates/of_fix/src/foundation.rs:632`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L632) | `present` |
| `fn` | `typed_msg_type` | Returns `MsgType(35)` as a known typed message kind when recognized | [`crates/of_fix/src/foundation.rs:637`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L637) | `present` |
| `fn` | `begin_string` | Returns `BeginString(8)` | [`crates/of_fix/src/foundation.rs:642`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L642) | `present` |
| `fn` | `version` | Returns `BeginString(8)` as a known FIX version when recognized | [`crates/of_fix/src/foundation.rs:647`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L647) | `present` |
| `fn` | `msg_seq_num` | Returns `MsgSeqNum(34)` parsed as `u64` | [`crates/of_fix/src/foundation.rs:652`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L652) | `present` |
| `fn` | `poss_dup` | Returns true when `PossDupFlag(43)` is `Y` | [`crates/of_fix/src/foundation.rs:657`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L657) | `present` |
| `fn` | `gap_fill` | Returns true when `GapFillFlag(123)` is `Y` | [`crates/of_fix/src/foundation.rs:662`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L662) | `present` |
| `fn` | `new_seq_no` | Returns `NewSeqNo(36)` parsed as `u64` | [`crates/of_fix/src/foundation.rs:667`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L667) | `present` |
| `fn` | `begin_seq_no` | Returns `BeginSeqNo(7)` parsed as `u64` | [`crates/of_fix/src/foundation.rs:672`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L672) | `present` |
| `fn` | `end_seq_no` | Returns `EndSeqNo(16)` parsed as `u64` | [`crates/of_fix/src/foundation.rs:677`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L677) | `present` |
| `fn` | `debug_render` | Renders a debug string with `\|` separators instead of SOH | [`crates/of_fix/src/foundation.rs:685`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L685) | `present` |
| `fn` | `repeating_group` | Parses one flat repeating group using caller-provided boundary scratch | [`crates/of_fix/src/foundation.rs:701`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L701) | `present` |
| `struct` | `FixMessageRule` | Validation rule for one FIX message type | [`crates/of_fix/src/profile.rs:5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L5) | `present` |
| `fn` | `new` | Creates a validation rule for a message type | [`crates/of_fix/src/profile.rs:13`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L13) | `present` |
| `fn` | `msg_type` | Returns the message type this rule validates | [`crates/of_fix/src/profile.rs:26`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L26) | `present` |
| `fn` | `required_tags` | Returns tags required by this rule | [`crates/of_fix/src/profile.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L31) | `present` |
| `fn` | `disallowed_tags` | Returns tags disallowed by this rule | [`crates/of_fix/src/profile.rs:36`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L36) | `present` |
| `fn` | `validate` | Validates a parsed message against this rule | [`crates/of_fix/src/profile.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L46) | `present` |
| `struct` | `FixDictionary` | Static FIX dictionary/profile used for message-level validation | [`crates/of_fix/src/profile.rs:72`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L72) | `present` |
| `fn` | `new` | Creates a dictionary for `version` and static message rules | [`crates/of_fix/src/profile.rs:79`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L79) | `present` |
| `fn` | `version` | Returns the FIX version this dictionary accepts | [`crates/of_fix/src/profile.rs:84`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L84) | `present` |
| `fn` | `rules` | Returns all message rules | [`crates/of_fix/src/profile.rs:89`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L89) | `present` |
| `fn` | `rule_for` | Finds a rule by typed message type | [`crates/of_fix/src/profile.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L94) | `present` |
| `fn` | `rule_for_bytes` | Finds a rule by raw `MsgType(35)` bytes | [`crates/of_fix/src/profile.rs:99`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L99) | `present` |
| `fn` | `validate` | Validates a parsed message against the dictionary | [`crates/of_fix/src/profile.rs:111`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L111) | `present` |
| `struct` | `FixDecoder` | Stateless FIX decoder facade | [`crates/of_fix/src/profile.rs:138`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L138) | `present` |
| `fn` | `new` | Creates a decoder facade | [`crates/of_fix/src/profile.rs:142`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L142) | `present` |
| `fn` | `parse` | Parses and validates a FIX message into caller-provided scratch | [`crates/of_fix/src/profile.rs:152`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L152) | `present` |
| `struct` | `FixEncoder` | Reusable FIX encoder with an owned output buffer | [`crates/of_fix/src/profile.rs:163`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L163) | `present` |
| `fn` | `new` | Creates an encoder with an empty buffer | [`crates/of_fix/src/profile.rs:169`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L169) | `present` |
| `fn` | `with_capacity` | Creates an encoder with preallocated buffer capacity | [`crates/of_fix/src/profile.rs:174`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L174) | `present` |
| `fn` | `encode` | Encodes into the reusable internal buffer and returns the encoded frame | [`crates/of_fix/src/profile.rs:186`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L186) | `present` |
| `fn` | `encode_with_repeating_group` | Encodes a message with one flat repeating group appended to `fields` | [`crates/of_fix/src/profile.rs:207`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L207) | `present` |
| `fn` | `encode_typed` | Encodes a typed version and message type into the reusable buffer | [`crates/of_fix/src/profile.rs:232`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L232) | `present` |
| `fn` | `buffer` | Returns the current encoded buffer | [`crates/of_fix/src/profile.rs:242`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L242) | `present` |
| `fn` | `clear` | Clears the internal buffer without releasing capacity | [`crates/of_fix/src/profile.rs:247`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L247) | `present` |
| `fn` | `into_buffer` | Consumes the encoder and returns the owned buffer | [`crates/of_fix/src/profile.rs:252`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L252) | `present` |
| `struct` | `FixSessionHeader` | Borrowed standard FIX session header fields used by admin builders | [`crates/of_fix/src/profile.rs:259`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L259) | `present` |
| `fn` | `new` | Creates a standard session header | [`crates/of_fix/src/profile.rs:268`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L268) | `present` |
| `fn` | `sender_comp_id` | Returns `SenderCompID(49)` | [`crates/of_fix/src/profile.rs:283`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L283) | `present` |
| `fn` | `target_comp_id` | Returns `TargetCompID(56)` | [`crates/of_fix/src/profile.rs:288`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L288) | `present` |
| `fn` | `msg_seq_num` | Returns `MsgSeqNum(34)` | [`crates/of_fix/src/profile.rs:293`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L293) | `present` |
| `fn` | `sending_time` | Returns `SendingTime(52)` | [`crates/of_fix/src/profile.rs:298`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L298) | `present` |
| `struct` | `FixNewOrderSingle` | Borrowed NewOrderSingle `<D>` request fields | [`crates/of_fix/src/profile.rs:305`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L305) | `present` |
| `fn` | `new` | Creates a NewOrderSingle request | [`crates/of_fix/src/profile.rs:320`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L320) | `present` |
| `fn` | `with_account` | Adds `Account(1)` | [`crates/of_fix/src/profile.rs:343`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L343) | `present` |
| `fn` | `with_price` | Adds `Price(44)` | [`crates/of_fix/src/profile.rs:349`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L349) | `present` |
| `fn` | `with_stop_px` | Adds `StopPx(99)` | [`crates/of_fix/src/profile.rs:355`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L355) | `present` |
| `fn` | `with_time_in_force` | Adds `TimeInForce(59)` | [`crates/of_fix/src/profile.rs:361`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L361) | `present` |
| `struct` | `FixOrderCancelRequest` | Borrowed OrderCancelRequest `<F>` request fields | [`crates/of_fix/src/profile.rs:369`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L369) | `present` |
| `fn` | `new` | Creates an OrderCancelRequest | [`crates/of_fix/src/profile.rs:380`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L380) | `present` |
| `fn` | `with_account` | Adds `Account(1)` | [`crates/of_fix/src/profile.rs:398`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L398) | `present` |
| `struct` | `FixOrderCancelReplaceRequest` | Borrowed OrderCancelReplaceRequest `<G>` request fields | [`crates/of_fix/src/profile.rs:406`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L406) | `present` |
| `fn` | `new` | Creates an OrderCancelReplaceRequest | [`crates/of_fix/src/profile.rs:422`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L422) | `present` |
| `fn` | `with_account` | Adds `Account(1)` | [`crates/of_fix/src/profile.rs:447`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L447) | `present` |
| `fn` | `with_price` | Adds `Price(44)` | [`crates/of_fix/src/profile.rs:453`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L453) | `present` |
| `fn` | `with_stop_px` | Adds `StopPx(99)` | [`crates/of_fix/src/profile.rs:459`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L459) | `present` |
| `fn` | `with_time_in_force` | Adds `TimeInForce(59)` | [`crates/of_fix/src/profile.rs:465`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L465) | `present` |
| `struct` | `FixOrderStatusRequest` | Borrowed OrderStatusRequest `<H>` request fields | [`crates/of_fix/src/profile.rs:473`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L473) | `present` |
| `fn` | `new` | Creates an OrderStatusRequest | [`crates/of_fix/src/profile.rs:480`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L480) | `present` |
| `fn` | `with_order_id` | Adds `OrderID(37)` when known | [`crates/of_fix/src/profile.rs:488`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L488) | `present` |
| `struct` | `FixOrderMassCancelRequest` | Borrowed OrderMassCancelRequest `<q>` request fields | [`crates/of_fix/src/profile.rs:496`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L496) | `present` |
| `fn` | `new` | Creates an OrderMassCancelRequest | [`crates/of_fix/src/profile.rs:510`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L510) | `present` |
| `fn` | `with_secondary_cl_ord_id` | Adds `SecondaryClOrdID(526)` | [`crates/of_fix/src/profile.rs:529`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L529) | `present` |
| `fn` | `with_trading_session_id` | Adds `TradingSessionID(336)` | [`crates/of_fix/src/profile.rs:535`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L535) | `present` |
| `fn` | `with_trading_session_sub_id` | Adds `TradingSessionSubID(625)` | [`crates/of_fix/src/profile.rs:541`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L541) | `present` |
| `fn` | `with_symbol` | Adds `Symbol(55)` | [`crates/of_fix/src/profile.rs:547`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L547) | `present` |
| `fn` | `with_side` | Adds `Side(54)` | [`crates/of_fix/src/profile.rs:553`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L553) | `present` |
| `fn` | `with_text` | Adds `Text(58)` | [`crates/of_fix/src/profile.rs:559`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L559) | `present` |
| `struct` | `FixOrderMassStatusRequest` | Borrowed OrderMassStatusRequest `<AF>` request fields | [`crates/of_fix/src/profile.rs:567`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L567) | `present` |
| `fn` | `new` | Creates an OrderMassStatusRequest | [`crates/of_fix/src/profile.rs:580`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L580) | `present` |
| `fn` | `with_account` | Adds `Account(1)` | [`crates/of_fix/src/profile.rs:597`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L597) | `present` |
| `fn` | `with_acct_id_source` | Adds `AcctIDSource(660)` | [`crates/of_fix/src/profile.rs:603`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L603) | `present` |
| `fn` | `with_trading_session_id` | Adds `TradingSessionID(336)` | [`crates/of_fix/src/profile.rs:609`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L609) | `present` |
| `fn` | `with_trading_session_sub_id` | Adds `TradingSessionSubID(625)` | [`crates/of_fix/src/profile.rs:615`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L615) | `present` |
| `fn` | `with_symbol` | Adds `Symbol(55)` | [`crates/of_fix/src/profile.rs:621`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L621) | `present` |
| `fn` | `with_side` | Adds `Side(54)` | [`crates/of_fix/src/profile.rs:627`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/profile.rs#L627) | `present` |
| `struct` | `FixResendStore` | Bounded in-memory FIX resend store | [`crates/of_fix/src/resend.rs:9`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L9) | `present` |
| `fn` | `new` | Creates an empty resend store | [`crates/of_fix/src/resend.rs:28`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L28) | `present` |
| `fn` | `config` | Returns the configured retention bounds | [`crates/of_fix/src/resend.rs:42`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L42) | `present` |
| `fn` | `messages` | Returns retained messages in sequence order | [`crates/of_fix/src/resend.rs:47`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L47) | `present` |
| `fn` | `get` | Returns a retained message by outbound sequence number | [`crates/of_fix/src/resend.rs:52`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L52) | `present` |
| `fn` | `record_sent` | Records a sent outbound frame | [`crates/of_fix/src/resend.rs:68`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L68) | `present` |
| `fn` | `plan_resend_range` | Plans replay and gap-fill actions for an inclusive resend range | [`crates/of_fix/src/resend.rs:136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L136) | `present` |
| `fn` | `metrics` | Returns resend-store metrics | [`crates/of_fix/src/resend.rs:205`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L205) | `present` |
| `struct` | `FixSequenceTracker` | Deterministic inbound/outbound FIX sequence tracker | [`crates/of_fix/src/resend.rs:229`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L229) | `present` |
| `fn` | `new` | Creates a tracker with both inbound and outbound sequence numbers set to `1` | [`crates/of_fix/src/resend.rs:243`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L243) | `present` |
| `fn` | `from_next` | Creates a tracker from persisted next inbound and outbound values | [`crates/of_fix/src/resend.rs:253`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L253) | `present` |
| `fn` | `next_inbound` | Returns the next inbound sequence number expected from the counterparty | [`crates/of_fix/src/resend.rs:261`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L261) | `present` |
| `fn` | `next_outbound` | Returns the next outbound sequence number to assign | [`crates/of_fix/src/resend.rs:266`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L266) | `present` |
| `fn` | `assign_outbound` | Assigns and advances the next outbound sequence number | [`crates/of_fix/src/resend.rs:271`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L271) | `present` |
| `fn` | `observe_message` | Observes an inbound message and returns the sequence action | [`crates/of_fix/src/resend.rs:282`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L282) | `present` |
| `fn` | `observe_inbound` | Observes an inbound sequence number | [`crates/of_fix/src/resend.rs:297`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L297) | `present` |
| `fn` | `apply_sequence_reset` | Applies `NewSeqNo(36)` as the next expected inbound sequence number | [`crates/of_fix/src/resend.rs:336`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L336) | `present` |
| `fn` | `set_next_inbound` | Sets the next inbound sequence number from trusted persisted state | [`crates/of_fix/src/resend.rs:351`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L351) | `present` |
| `fn` | `set_next_outbound` | Sets the next outbound sequence number from trusted persisted state | [`crates/of_fix/src/resend.rs:356`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L356) | `present` |
| `fn` | `snapshot` | Creates a persistable snapshot for this tracker | [`crates/of_fix/src/resend.rs:365`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L365) | `present` |
| `fn` | `from_snapshot` | Restores tracker counters from a sequence snapshot | [`crates/of_fix/src/resend.rs:379`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L379) | `present` |
| `fn` | `reset_to_one` | Resets both inbound and outbound counters to `1` | [`crates/of_fix/src/resend.rs:384`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/resend.rs#L384) | `present` |
| `enum` | `FixSessionState` | FIX session lifecycle state | [`crates/of_fix/src/sequence.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L6) | `present` |
| `struct` | `FixResendRange` | Resend range requested after an inbound sequence gap | [`crates/of_fix/src/sequence.rs:30`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L30) | `present` |
| `enum` | `FixSequenceAction` | Result of observing an inbound sequence number | [`crates/of_fix/src/sequence.rs:40`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L40) | `present` |
| `enum` | `FixSequenceError` | FIX sequence tracking errors | [`crates/of_fix/src/sequence.rs:77`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L77) | `present` |
| `struct` | `FixSessionId` | Borrowed FIX session identity | [`crates/of_fix/src/sequence.rs:111`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L111) | `present` |
| `fn` | `new` | Creates a session id without a qualifier | [`crates/of_fix/src/sequence.rs:124`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L124) | `present` |
| `fn` | `with_qualifier` | Creates a session id with an optional qualifier | [`crates/of_fix/src/sequence.rs:137`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L137) | `present` |
| `fn` | `version` | Returns the FIX version | [`crates/of_fix/src/sequence.rs:155`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L155) | `present` |
| `fn` | `sender_comp_id` | Returns `SenderCompID(49)` | [`crates/of_fix/src/sequence.rs:160`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L160) | `present` |
| `fn` | `target_comp_id` | Returns `TargetCompID(56)` | [`crates/of_fix/src/sequence.rs:165`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L165) | `present` |
| `fn` | `qualifier` | Returns the optional session qualifier bytes | [`crates/of_fix/src/sequence.rs:170`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L170) | `present` |
| `struct` | `FixSequenceSnapshot` | Borrowed persistable sequence-state snapshot | [`crates/of_fix/src/sequence.rs:177`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L177) | `present` |
| `fn` | `new` | Creates a sequence snapshot | [`crates/of_fix/src/sequence.rs:190`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L190) | `present` |
| `fn` | `session_id` | Returns the session id | [`crates/of_fix/src/sequence.rs:206`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L206) | `present` |
| `fn` | `next_inbound` | Returns the next inbound sequence number | [`crates/of_fix/src/sequence.rs:211`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L211) | `present` |
| `fn` | `next_outbound` | Returns the next outbound sequence number | [`crates/of_fix/src/sequence.rs:216`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L216) | `present` |
| `fn` | `trading_day` | Returns the trading day or session date bytes | [`crates/of_fix/src/sequence.rs:221`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L221) | `present` |
| `struct` | `FixOwnedSessionId` | Owned FIX session identity loaded from durable storage | [`crates/of_fix/src/sequence.rs:229`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L229) | `present` |
| `fn` | `new` | Creates an owned session id | [`crates/of_fix/src/sequence.rs:242`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L242) | `present` |
| `fn` | `with_qualifier` | Creates an owned session id with a qualifier | [`crates/of_fix/src/sequence.rs:255`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L255) | `present` |
| `fn` | `from_borrowed` | Creates an owned id from a borrowed session id | [`crates/of_fix/src/sequence.rs:276`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L276) | `present` |
| `fn` | `as_borrowed` | Returns a borrowed session id view | [`crates/of_fix/src/sequence.rs:290`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L290) | `present` |
| `fn` | `version` | Returns the FIX version | [`crates/of_fix/src/sequence.rs:300`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L300) | `present` |
| `fn` | `sender_comp_id` | Returns `SenderCompID(49)` | [`crates/of_fix/src/sequence.rs:305`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L305) | `present` |
| `fn` | `target_comp_id` | Returns `TargetCompID(56)` | [`crates/of_fix/src/sequence.rs:310`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L310) | `present` |
| `fn` | `qualifier` | Returns the optional session qualifier | [`crates/of_fix/src/sequence.rs:315`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L315) | `present` |
| `struct` | `FixOwnedSequenceSnapshot` | Owned persistable sequence-state snapshot loaded from storage | [`crates/of_fix/src/sequence.rs:323`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L323) | `present` |
| `fn` | `new` | Creates an owned sequence snapshot | [`crates/of_fix/src/sequence.rs:337`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L337) | `present` |
| `fn` | `from_borrowed` | Creates an owned snapshot from a borrowed sequence snapshot | [`crates/of_fix/src/sequence.rs:357`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L357) | `present` |
| `fn` | `as_borrowed` | Returns a borrowed snapshot view | [`crates/of_fix/src/sequence.rs:374`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L374) | `present` |
| `fn` | `session_id` | Returns the owned session id | [`crates/of_fix/src/sequence.rs:384`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L384) | `present` |
| `fn` | `next_inbound` | Returns the next inbound sequence number | [`crates/of_fix/src/sequence.rs:389`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L389) | `present` |
| `fn` | `next_outbound` | Returns the next outbound sequence number | [`crates/of_fix/src/sequence.rs:394`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L394) | `present` |
| `fn` | `trading_day` | Returns the trading day bytes | [`crates/of_fix/src/sequence.rs:399`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L399) | `present` |
| `fn` | `checksum` | Returns the stored snapshot checksum | [`crates/of_fix/src/sequence.rs:404`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L404) | `present` |
| `fn` | `validate_checksum` | Returns true when the stored checksum matches the snapshot payload | [`crates/of_fix/src/sequence.rs:409`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L409) | `present` |
| `struct` | `FixSequenceStoreConfig` | File-backed FIX sequence snapshot store configuration | [`crates/of_fix/src/sequence.rs:417`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L417) | `present` |
| `fn` | `new` | Creates a sequence store config rooted at `root` | [`crates/of_fix/src/sequence.rs:424`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L424) | `present` |
| `fn` | `with_sync_on_save` | Sets whether snapshot files are synced before atomic rename | [`crates/of_fix/src/sequence.rs:432`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L432) | `present` |
| `fn` | `root` | Returns the sequence snapshot root directory | [`crates/of_fix/src/sequence.rs:438`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L438) | `present` |
| `fn` | `sync_on_save` | Returns whether save operations sync snapshot bytes | [`crates/of_fix/src/sequence.rs:443`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L443) | `present` |
| `struct` | `FixSequenceSnapshotManifest` | Metadata for an installed FIX sequence snapshot | [`crates/of_fix/src/sequence.rs:451`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L451) | `present` |
| `enum` | `FixSequenceStoreError` | Error returned by FIX sequence snapshot persistence | [`crates/of_fix/src/sequence.rs:467`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L467) | `present` |
| `trait` | `FixSequenceSnapshotStore` | FIX sequence snapshot persistence contract | [`crates/of_fix/src/sequence.rs:520`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L520) | `present` |
| `struct` | `FileFixSequenceSnapshotStore` | Atomic file-backed FIX sequence snapshot store | [`crates/of_fix/src/sequence.rs:542`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L542) | `present` |
| `fn` | `open` | Opens or creates a file-backed sequence snapshot store | [`crates/of_fix/src/sequence.rs:552`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L552) | `present` |
| `fn` | `config` | Returns the store configuration | [`crates/of_fix/src/sequence.rs:558`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L558) | `present` |
| `fn` | `snapshot_path` | Returns the latest snapshot path | [`crates/of_fix/src/sequence.rs:563`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L563) | `present` |
| `enum` | `FixSentMessageKind` | Classification for outbound messages retained for resend handling | [`crates/of_fix/src/sequence.rs:623`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L623) | `present` |
| `fn` | `replayable` | Returns whether this message kind is replayable by default | [`crates/of_fix/src/sequence.rs:635`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L635) | `present` |
| `struct` | `FixResendStoreConfig` | Bounded resend-store configuration | [`crates/of_fix/src/sequence.rs:642`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L642) | `present` |
| `fn` | `new` | Creates a bounded resend-store configuration | [`crates/of_fix/src/sequence.rs:652`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L652) | `present` |
| `fn` | `max_messages` | Returns the maximum retained message count | [`crates/of_fix/src/sequence.rs:660`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L660) | `present` |
| `fn` | `max_bytes` | Returns the maximum retained raw-byte count | [`crates/of_fix/src/sequence.rs:665`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L665) | `present` |
| `enum` | `FixResendStoreError` | Resend-store append errors | [`crates/of_fix/src/sequence.rs:682`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L682) | `present` |
| `struct` | `FixDurableResendStoreConfig` | File-backed durable resend-message store configuration | [`crates/of_fix/src/sequence.rs:715`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L715) | `present` |
| `fn` | `new` | Creates a durable resend-store config for `path` | [`crates/of_fix/src/sequence.rs:722`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L722) | `present` |
| `fn` | `with_sync_on_record` | Sets whether each appended resend record is synced before returning | [`crates/of_fix/src/sequence.rs:730`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L730) | `present` |
| `fn` | `path` | Returns the durable resend log path | [`crates/of_fix/src/sequence.rs:736`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L736) | `present` |
| `fn` | `sync_on_record` | Returns whether append operations sync record bytes | [`crates/of_fix/src/sequence.rs:741`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L741) | `present` |
| `struct` | `FixDurableResendAppend` | Metadata for one durable resend append | [`crates/of_fix/src/sequence.rs:749`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L749) | `present` |
| `struct` | `FixDurableResendReplayReport` | Summary produced by replaying durable resend frames | [`crates/of_fix/src/sequence.rs:765`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L765) | `present` |
| `enum` | `FixDurableResendStoreError` | Error returned by durable FIX resend-message persistence | [`crates/of_fix/src/sequence.rs:785`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L785) | `present` |
| `trait` | `FixDurableResendMessageStore` | Durable resend-message persistence contract | [`crates/of_fix/src/sequence.rs:871`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L871) | `present` |
| `struct` | `FileFixDurableResendStore` | Append-only file-backed durable FIX resend-message store | [`crates/of_fix/src/sequence.rs:898`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L898) | `present` |
| `fn` | `open` | Opens or creates an append-only durable resend-message store | [`crates/of_fix/src/sequence.rs:917`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L917) | `present` |
| `fn` | `config` | Returns the durable resend-store configuration | [`crates/of_fix/src/sequence.rs:944`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L944) | `present` |
| `fn` | `inspect_path` | Inspects a durable resend log without opening it for append | [`crates/of_fix/src/sequence.rs:954`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L954) | `present` |
| `struct` | `FixStoredMessage` | Retained outbound FIX frame | [`crates/of_fix/src/sequence.rs:1031`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1031) | `present` |
| `fn` | `seq_no` | Returns the outbound `MsgSeqNum(34)` | [`crates/of_fix/src/sequence.rs:1039`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1039) | `present` |
| `fn` | `kind` | Returns the retained message kind | [`crates/of_fix/src/sequence.rs:1044`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1044) | `present` |
| `fn` | `raw` | Returns the retained raw FIX frame | [`crates/of_fix/src/sequence.rs:1049`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1049) | `present` |
| `fn` | `replayable` | Returns whether the message is replayable by default | [`crates/of_fix/src/sequence.rs:1054`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1054) | `present` |
| `struct` | `FixResendRetention` | Result of recording a sent message into a resend store | [`crates/of_fix/src/sequence.rs:1061`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1061) | `present` |
| `fn` | `retained` | Returns whether the message was retained | [`crates/of_fix/src/sequence.rs:1069`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1069) | `present` |
| `fn` | `evicted_messages` | Returns messages evicted to satisfy configured bounds | [`crates/of_fix/src/sequence.rs:1074`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1074) | `present` |
| `fn` | `evicted_bytes` | Returns bytes evicted to satisfy configured bounds | [`crates/of_fix/src/sequence.rs:1079`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1079) | `present` |
| `struct` | `FixResendStoreMetrics` | Snapshot of resend-store counters and retained range | [`crates/of_fix/src/sequence.rs:1086`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1086) | `present` |
| `fn` | `retained_messages` | Returns the number of retained messages | [`crates/of_fix/src/sequence.rs:1099`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1099) | `present` |
| `fn` | `retained_bytes` | Returns the number of retained raw bytes | [`crates/of_fix/src/sequence.rs:1104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1104) | `present` |
| `fn` | `dropped_messages` | Returns messages dropped because retention was disabled or the frame exceeded the byte budget | [`crates/of_fix/src/sequence.rs:1110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1110) | `present` |
| `fn` | `dropped_bytes` | Returns bytes dropped because retention was disabled or the frame exceeded the byte budget | [`crates/of_fix/src/sequence.rs:1116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1116) | `present` |
| `fn` | `evicted_messages` | Returns messages evicted by bounded retention | [`crates/of_fix/src/sequence.rs:1121`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1121) | `present` |
| `fn` | `evicted_bytes` | Returns bytes evicted by bounded retention | [`crates/of_fix/src/sequence.rs:1126`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1126) | `present` |
| `fn` | `oldest_seq_no` | Returns the oldest retained outbound sequence number | [`crates/of_fix/src/sequence.rs:1131`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1131) | `present` |
| `fn` | `newest_seq_no` | Returns the newest observed outbound sequence number | [`crates/of_fix/src/sequence.rs:1136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1136) | `present` |
| `enum` | `FixResendAction` | One planned response for an outbound resend request | [`crates/of_fix/src/sequence.rs:1144`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1144) | `present` |
| `struct` | `FixResendPlanSummary` | Summary produced while planning a resend response | [`crates/of_fix/src/sequence.rs:1163`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1163) | `present` |
| `fn` | `replay_messages` | Returns replay actions produced by the planner | [`crates/of_fix/src/sequence.rs:1171`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1171) | `present` |
| `fn` | `gap_fill_messages` | Returns gap-fill actions produced by the planner | [`crates/of_fix/src/sequence.rs:1176`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1176) | `present` |
| `fn` | `gap_fill_sequences` | Returns total skipped sequence numbers covered by gap fills | [`crates/of_fix/src/sequence.rs:1181`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L1181) | `present` |
| `struct` | `FixSessionEngineConfig` | Configuration for a deterministic FIX session engine | [`crates/of_fix/src/session.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L24) | `present` |
| `fn` | `new` | Creates a session configuration from the negotiated heartbeat interval | [`crates/of_fix/src/session.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L46) | `present` |
| `fn` | `with_timeouts` | Overrides liveness and logout durations in nanoseconds | [`crates/of_fix/src/session.rs:78`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L78) | `present` |
| `fn` | `with_reset_seq_num_on_logon` | Configures whether the next connection sends `ResetSeqNumFlag(141)=Y` | [`crates/of_fix/src/session.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L104) | `present` |
| `fn` | `with_comp_id_validation` | Configures strict sender/target component-id validation | [`crates/of_fix/src/session.rs:113`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L113) | `present` |
| `fn` | `heartbeat_interval_secs` | Returns the negotiated `HeartBtInt(108)` value in seconds | [`crates/of_fix/src/session.rs:119`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L119) | `present` |
| `fn` | `heartbeat_interval_ns` | Returns the outbound-heartbeat idle duration in nanoseconds | [`crates/of_fix/src/session.rs:124`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L124) | `present` |
| `fn` | `test_request_after_ns` | Returns the inbound-idle duration before a TestRequest is sent | [`crates/of_fix/src/session.rs:129`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L129) | `present` |
| `fn` | `disconnect_after_test_request_ns` | Returns the unanswered-TestRequest duration before disconnect is requested | [`crates/of_fix/src/session.rs:135`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L135) | `present` |
| `fn` | `logout_timeout_ns` | Returns the Logout response timeout in nanoseconds | [`crates/of_fix/src/session.rs:140`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L140) | `present` |
| `fn` | `reset_seq_num_on_logon` | Returns whether Logon requests a bilateral sequence reset | [`crates/of_fix/src/session.rs:145`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L145) | `present` |
| `fn` | `validate_comp_ids` | Returns whether inbound component identifiers are validated | [`crates/of_fix/src/session.rs:150`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L150) | `present` |
| `enum` | `FixSessionConfigError` | Invalid FIX session-engine configuration | [`crates/of_fix/src/session.rs:158`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L158) | `present` |
| `enum` | `FixSessionSendKind` | Administrative message kind emitted into the caller-owned output buffer | [`crates/of_fix/src/session.rs:192`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L192) | `present` |
| `enum` | `FixSessionDisconnectReason` | Reason the session asks its host to close the transport | [`crates/of_fix/src/session.rs:208`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L208) | `present` |
| `enum` | `FixSessionAction` | Deterministic action produced by a FIX session-engine call | [`crates/of_fix/src/session.rs:224`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L224) | `present` |
| `struct` | `FixSessionMetrics` | Allocation-free FIX session counters and timing snapshot | [`crates/of_fix/src/session.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L292) | `present` |
| `enum` | `FixSessionError` | FIX session protocol and state-machine errors | [`crates/of_fix/src/session.rs:342`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L342) | `present` |
| `struct` | `FixSessionEngine` | Single-owner deterministic FIX session state machine | [`crates/of_fix/src/session.rs:490`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L490) | `present` |
| `fn` | `new` | Creates a disconnected session with sequence numbers starting at one | [`crates/of_fix/src/session.rs:506`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L506) | `present` |
| `fn` | `with_sequences` | Creates a disconnected session from restored sequence counters | [`crates/of_fix/src/session.rs:511`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L511) | `present` |
| `fn` | `config` | Returns immutable session configuration | [`crates/of_fix/src/session.rs:532`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L532) | `present` |
| `fn` | `session_id` | Returns the owned session identity | [`crates/of_fix/src/session.rs:537`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L537) | `present` |
| `fn` | `state` | Returns current lifecycle state | [`crates/of_fix/src/session.rs:542`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L542) | `present` |
| `fn` | `sequences` | Returns current sequence counters | [`crates/of_fix/src/session.rs:547`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L547) | `present` |
| `fn` | `metrics` | Returns an allocation-free metrics snapshot | [`crates/of_fix/src/session.rs:552`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L552) | `present` |
| `fn` | `on_transport_connecting` | Marks the beginning of a transport connection attempt | [`crates/of_fix/src/session.rs:562`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L562) | `present` |
| `fn` | `on_transport_connected` | Encodes Logon after the transport has connected | [`crates/of_fix/src/session.rs:585`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L585) | `present` |
| `fn` | `on_transport_disconnected` | Records that the transport closed | [`crates/of_fix/src/session.rs:637`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L637) | `present` |
| `fn` | `stop` | Stops the session without emitting Logout | [`crates/of_fix/src/session.rs:653`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L653) | `present` |
| `fn` | `request_logout` | Encodes a graceful Logout request | [`crates/of_fix/src/session.rs:667`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L667) | `present` |
| `fn` | `on_timer` | Runs deterministic heartbeat, TestRequest, and Logout timers | [`crates/of_fix/src/session.rs:717`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L717) | `present` |
| `fn` | `on_inbound` | Processes one already-decoded inbound FIX frame | [`crates/of_fix/src/session.rs:800`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L800) | `present` |
| `fn` | `assign_application_sequence` | Assigns the next outbound application sequence number | [`crates/of_fix/src/session.rs:900`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L900) | `present` |
| `fn` | `record_replay_sent` | Records transmission of a possible-duplicate replay frame | [`crates/of_fix/src/session.rs:921`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L921) | `present` |
| `enum` | `FixTranscriptDirection` | Direction of a captured FIX transcript frame | [`crates/of_fix/src/transcript.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L6) | `present` |
| `struct` | `FixTranscriptMsgType` | Fixed-size transcript message-type copy | [`crates/of_fix/src/transcript.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L24) | `present` |
| `fn` | `empty` | Creates an empty message-type marker | [`crates/of_fix/src/transcript.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L31) | `present` |
| `fn` | `new` | Creates a transcript message type from wire bytes | [`crates/of_fix/src/transcript.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L44) | `present` |
| `fn` | `as_bytes` | Returns the copied message-type bytes | [`crates/of_fix/src/transcript.rs:60`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L60) | `present` |
| `fn` | `is_empty` | Returns true when no message type was available | [`crates/of_fix/src/transcript.rs:65`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L65) | `present` |
| `struct` | `FixTranscriptConfig` | Bounded transcript capture configuration | [`crates/of_fix/src/transcript.rs:78`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L78) | `present` |
| `fn` | `new` | Creates a transcript capture configuration | [`crates/of_fix/src/transcript.rs:90`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L90) | `present` |
| `fn` | `max_records` | Returns the maximum retained record count | [`crates/of_fix/src/transcript.rs:99`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L99) | `present` |
| `fn` | `max_raw_bytes` | Returns the maximum retained raw byte count | [`crates/of_fix/src/transcript.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L104) | `present` |
| `fn` | `retain_raw` | Returns whether raw FIX frames are retained when they fit | [`crates/of_fix/src/transcript.rs:109`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L109) | `present` |
| `enum` | `FixTranscriptError` | Transcript capture errors | [`crates/of_fix/src/transcript.rs:127`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L127) | `present` |
| `struct` | `FixTranscriptRecord` | Retained transcript frame metadata and optional raw bytes | [`crates/of_fix/src/transcript.rs:152`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L152) | `present` |
| `fn` | `ordinal` | Returns the one-based capture ordinal | [`crates/of_fix/src/transcript.rs:167`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L167) | `present` |
| `fn` | `timestamp_ns` | Returns the caller-provided capture timestamp in nanoseconds | [`crates/of_fix/src/transcript.rs:172`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L172) | `present` |
| `fn` | `direction` | Returns the capture direction | [`crates/of_fix/src/transcript.rs:177`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L177) | `present` |
| `fn` | `seq_no` | Returns `MsgSeqNum(34)` when known | [`crates/of_fix/src/transcript.rs:182`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L182) | `present` |
| `fn` | `msg_type` | Returns the copied `MsgType(35)` bytes when known | [`crates/of_fix/src/transcript.rs:187`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L187) | `present` |
| `fn` | `raw_len` | Returns the original raw frame length | [`crates/of_fix/src/transcript.rs:192`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L192) | `present` |
| `fn` | `raw_checksum` | Returns the FIX modulo-256 checksum over the raw frame bytes | [`crates/of_fix/src/transcript.rs:197`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L197) | `present` |
| `fn` | `raw_hash` | Returns the FNV-1a hash over the raw frame bytes | [`crates/of_fix/src/transcript.rs:202`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L202) | `present` |
| `fn` | `raw_retained` | Returns whether raw frame bytes were retained | [`crates/of_fix/src/transcript.rs:207`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L207) | `present` |
| `fn` | `raw` | Returns retained raw frame bytes, or an empty slice when raw retention was disabled, oversized, or evicted with the record | [`crates/of_fix/src/transcript.rs:213`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L213) | `present` |
| `struct` | `FixTranscriptRetention` | Result of recording a transcript frame | [`crates/of_fix/src/transcript.rs:220`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L220) | `present` |
| `fn` | `retained` | Returns whether the transcript record metadata was retained | [`crates/of_fix/src/transcript.rs:229`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L229) | `present` |
| `fn` | `raw_retained` | Returns whether raw frame bytes were retained | [`crates/of_fix/src/transcript.rs:234`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L234) | `present` |
| `fn` | `evicted_records` | Returns records evicted to satisfy configured bounds | [`crates/of_fix/src/transcript.rs:239`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L239) | `present` |
| `fn` | `evicted_raw_bytes` | Returns retained raw bytes evicted to satisfy configured bounds | [`crates/of_fix/src/transcript.rs:244`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L244) | `present` |
| `struct` | `FixTranscriptMetrics` | Snapshot of transcript capture counters | [`crates/of_fix/src/transcript.rs:251`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L251) | `present` |
| `fn` | `captured_records` | Returns the total number of frames observed by the capture | [`crates/of_fix/src/transcript.rs:266`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L266) | `present` |
| `fn` | `retained_records` | Returns the number of retained transcript records | [`crates/of_fix/src/transcript.rs:271`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L271) | `present` |
| `fn` | `retained_raw_bytes` | Returns retained raw frame bytes | [`crates/of_fix/src/transcript.rs:276`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L276) | `present` |
| `fn` | `dropped_records` | Returns records dropped because record retention was disabled | [`crates/of_fix/src/transcript.rs:281`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L281) | `present` |
| `fn` | `dropped_raw_bytes` | Returns raw bytes not retained because raw retention was disabled, oversized, or record retention was disabled | [`crates/of_fix/src/transcript.rs:287`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L287) | `present` |
| `fn` | `evicted_records` | Returns records evicted by bounded retention | [`crates/of_fix/src/transcript.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L292) | `present` |
| `fn` | `evicted_raw_bytes` | Returns raw bytes evicted by bounded retention | [`crates/of_fix/src/transcript.rs:297`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L297) | `present` |
| `fn` | `oldest_ordinal` | Returns the oldest retained transcript ordinal | [`crates/of_fix/src/transcript.rs:302`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L302) | `present` |
| `fn` | `newest_ordinal` | Returns the newest captured transcript ordinal | [`crates/of_fix/src/transcript.rs:307`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L307) | `present` |
| `fn` | `rolling_hash` | Returns the deterministic rolling hash over captured metadata and raw bytes | [`crates/of_fix/src/transcript.rs:313`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L313) | `present` |
| `struct` | `FixTranscriptCapture` | Bounded in-memory FIX transcript capture | [`crates/of_fix/src/transcript.rs:325`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L325) | `present` |
| `fn` | `new` | Creates an empty transcript capture | [`crates/of_fix/src/transcript.rs:345`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L345) | `present` |
| `fn` | `config` | Returns the configured capture bounds | [`crates/of_fix/src/transcript.rs:360`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L360) | `present` |
| `fn` | `records` | Returns retained transcript records in capture order | [`crates/of_fix/src/transcript.rs:365`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L365) | `present` |
| `fn` | `record_message` | Records a parsed validated FIX message | [`crates/of_fix/src/transcript.rs:375`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L375) | `present` |
| `fn` | `record_frame` | Records a raw FIX frame with caller-provided sequence and message type metadata | [`crates/of_fix/src/transcript.rs:397`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L397) | `present` |
| `fn` | `clear_retained` | Clears retained records and byte counters without resetting cumulative capture/drop/eviction counters or the rolling hash | [`crates/of_fix/src/transcript.rs:468`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L468) | `present` |
| `fn` | `metrics` | Returns transcript capture metrics | [`crates/of_fix/src/transcript.rs:474`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L474) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `variant` | `FixGroupError` | `MissingCountTag` | `MissingCountTag(FixTag)` | [`crates/of_fix/src/errors.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L8) |
| `variant` | `FixGroupError` | `InvalidCount` | `InvalidCount(FixTag)` | [`crates/of_fix/src/errors.rs:10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L10) |
| `variant` | `FixParseError` | `Empty` | `Empty` | [`crates/of_fix/src/errors.rs:68`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L68) |
| `variant` | `FixParseError` | `MalformedField` | `MalformedField` | [`crates/of_fix/src/errors.rs:70`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L70) |
| `variant` | `FixParseError` | `InvalidTag` | `InvalidTag` | [`crates/of_fix/src/errors.rs:72`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L72) |
| `variant` | `FixParseError` | `MissingRequiredTag` | `MissingRequiredTag(FixTag)` | [`crates/of_fix/src/errors.rs:74`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L74) |
| `variant` | `FixParseError` | `InvalidBodyLength` | `InvalidBodyLength` | [`crates/of_fix/src/errors.rs:83`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L83) |
| `variant` | `FixParseError` | `InvalidChecksum` | `InvalidChecksum` | [`crates/of_fix/src/errors.rs:92`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L92) |
| `variant` | `FixEncodeError` | `ValueContainsSoh` | `ValueContainsSoh(FixTag)` | [`crates/of_fix/src/errors.rs:134`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L134) |
| `variant` | `FixEncodeError` | `ReservedTag` | `ReservedTag(FixTag)` | [`crates/of_fix/src/errors.rs:136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L136) |
| `variant` | `FixEncodeError` | `MissingRequiredTag` | `MissingRequiredTag(FixTag)` | [`crates/of_fix/src/errors.rs:138`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L138) |
| `variant` | `FixEncodeError` | `DuplicateRepeatingGroupCountTag` | `DuplicateRepeatingGroupCountTag(FixTag)` | [`crates/of_fix/src/errors.rs:140`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L140) |
| `variant` | `FixProfileError` | `MissingBeginString` | `MissingBeginString` | [`crates/of_fix/src/errors.rs:203`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L203) |
| `variant` | `FixProfileError` | `UnsupportedVersion` | `UnsupportedVersion` | [`crates/of_fix/src/errors.rs:206`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L206) |
| `variant` | `FixProfileError` | `MissingMsgType` | `MissingMsgType` | [`crates/of_fix/src/errors.rs:215`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L215) |
| `variant` | `FixProfileError` | `UnsupportedMsgType` | `UnsupportedMsgType` | [`crates/of_fix/src/errors.rs:217`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L217) |
| `variant` | `FixRejectParseError` | `InvalidMsgType` | `InvalidMsgType` | [`crates/of_fix/src/errors.rs:264`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L264) |
| `variant` | `FixRejectParseError` | `MissingTag` | `MissingTag(FixTag)` | [`crates/of_fix/src/errors.rs:266`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L266) |
| `variant` | `FixRejectParseError` | `InvalidNumber` | `InvalidNumber(FixTag)` | [`crates/of_fix/src/errors.rs:268`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/errors.rs#L268) |
| `const` | `-` | `SOH` | `: u8 = 0x01` | [`crates/of_fix/src/foundation.rs:4`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L4) |
| `const` | `-` | `BEGIN_STRING` | `: Self = Self(8)` | [`crates/of_fix/src/foundation.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L12) |
| `const` | `-` | `ACCOUNT` | `: Self = Self(1)` | [`crates/of_fix/src/foundation.rs:14`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L14) |
| `const` | `-` | `BODY_LENGTH` | `: Self = Self(9)` | [`crates/of_fix/src/foundation.rs:16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L16) |
| `const` | `-` | `BEGIN_SEQ_NO` | `: Self = Self(7)` | [`crates/of_fix/src/foundation.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L18) |
| `const` | `-` | `END_SEQ_NO` | `: Self = Self(16)` | [`crates/of_fix/src/foundation.rs:20`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L20) |
| `const` | `-` | `MSG_TYPE` | `: Self = Self(35)` | [`crates/of_fix/src/foundation.rs:22`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L22) |
| `const` | `-` | `MSG_SEQ_NUM` | `: Self = Self(34)` | [`crates/of_fix/src/foundation.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L24) |
| `const` | `-` | `NEW_SEQ_NO` | `: Self = Self(36)` | [`crates/of_fix/src/foundation.rs:26`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L26) |
| `const` | `-` | `POSS_DUP_FLAG` | `: Self = Self(43)` | [`crates/of_fix/src/foundation.rs:28`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L28) |
| `const` | `-` | `REF_SEQ_NUM` | `: Self = Self(45)` | [`crates/of_fix/src/foundation.rs:30`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L30) |
| `const` | `-` | `SENDER_COMP_ID` | `: Self = Self(49)` | [`crates/of_fix/src/foundation.rs:32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L32) |
| `const` | `-` | `SENDING_TIME` | `: Self = Self(52)` | [`crates/of_fix/src/foundation.rs:34`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L34) |
| `const` | `-` | `TARGET_COMP_ID` | `: Self = Self(56)` | [`crates/of_fix/src/foundation.rs:36`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L36) |
| `const` | `-` | `CL_ORD_ID` | `: Self = Self(11)` | [`crates/of_fix/src/foundation.rs:38`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L38) |
| `const` | `-` | `ORIG_CL_ORD_ID` | `: Self = Self(41)` | [`crates/of_fix/src/foundation.rs:40`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L40) |
| `const` | `-` | `ORDER_ID` | `: Self = Self(37)` | [`crates/of_fix/src/foundation.rs:42`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L42) |
| `const` | `-` | `EXEC_ID` | `: Self = Self(17)` | [`crates/of_fix/src/foundation.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L44) |
| `const` | `-` | `EXEC_TYPE` | `: Self = Self(150)` | [`crates/of_fix/src/foundation.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L46) |
| `const` | `-` | `ORD_STATUS` | `: Self = Self(39)` | [`crates/of_fix/src/foundation.rs:48`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L48) |
| `const` | `-` | `SYMBOL` | `: Self = Self(55)` | [`crates/of_fix/src/foundation.rs:50`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L50) |
| `const` | `-` | `SIDE` | `: Self = Self(54)` | [`crates/of_fix/src/foundation.rs:52`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L52) |
| `const` | `-` | `TRADING_SESSION_ID` | `: Self = Self(336)` | [`crates/of_fix/src/foundation.rs:54`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L54) |
| `const` | `-` | `ENCODED_TEXT_LEN` | `: Self = Self(354)` | [`crates/of_fix/src/foundation.rs:56`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L56) |
| `const` | `-` | `ORDER_QTY` | `: Self = Self(38)` | [`crates/of_fix/src/foundation.rs:58`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L58) |
| `const` | `-` | `ORD_TYPE` | `: Self = Self(40)` | [`crates/of_fix/src/foundation.rs:60`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L60) |
| `const` | `-` | `PRICE` | `: Self = Self(44)` | [`crates/of_fix/src/foundation.rs:62`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L62) |
| `const` | `-` | `TIME_IN_FORCE` | `: Self = Self(59)` | [`crates/of_fix/src/foundation.rs:64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L64) |
| `const` | `-` | `STOP_PX` | `: Self = Self(99)` | [`crates/of_fix/src/foundation.rs:66`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L66) |
| `const` | `-` | `LAST_QTY` | `: Self = Self(32)` | [`crates/of_fix/src/foundation.rs:68`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L68) |
| `const` | `-` | `LAST_PX` | `: Self = Self(31)` | [`crates/of_fix/src/foundation.rs:70`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L70) |
| `const` | `-` | `CUM_QTY` | `: Self = Self(14)` | [`crates/of_fix/src/foundation.rs:72`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L72) |
| `const` | `-` | `LEAVES_QTY` | `: Self = Self(151)` | [`crates/of_fix/src/foundation.rs:74`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L74) |
| `const` | `-` | `AVG_PX` | `: Self = Self(6)` | [`crates/of_fix/src/foundation.rs:76`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L76) |
| `const` | `-` | `TRANSACT_TIME` | `: Self = Self(60)` | [`crates/of_fix/src/foundation.rs:78`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L78) |
| `const` | `-` | `TEXT` | `: Self = Self(58)` | [`crates/of_fix/src/foundation.rs:80`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L80) |
| `const` | `-` | `ENCRYPT_METHOD` | `: Self = Self(98)` | [`crates/of_fix/src/foundation.rs:82`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L82) |
| `const` | `-` | `TEST_REQ_ID` | `: Self = Self(112)` | [`crates/of_fix/src/foundation.rs:84`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L84) |
| `const` | `-` | `ORIG_SENDING_TIME` | `: Self = Self(122)` | [`crates/of_fix/src/foundation.rs:86`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L86) |
| `const` | `-` | `HEART_BT_INT` | `: Self = Self(108)` | [`crates/of_fix/src/foundation.rs:88`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L88) |
| `const` | `-` | `GAP_FILL_FLAG` | `: Self = Self(123)` | [`crates/of_fix/src/foundation.rs:90`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L90) |
| `const` | `-` | `RESET_SEQ_NUM_FLAG` | `: Self = Self(141)` | [`crates/of_fix/src/foundation.rs:92`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L92) |
| `const` | `-` | `REF_TAG_ID` | `: Self = Self(371)` | [`crates/of_fix/src/foundation.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L94) |
| `const` | `-` | `REF_MSG_TYPE` | `: Self = Self(372)` | [`crates/of_fix/src/foundation.rs:96`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L96) |
| `const` | `-` | `SESSION_REJECT_REASON` | `: Self = Self(373)` | [`crates/of_fix/src/foundation.rs:98`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L98) |
| `const` | `-` | `BUSINESS_REJECT_REF_ID` | `: Self = Self(379)` | [`crates/of_fix/src/foundation.rs:100`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L100) |
| `const` | `-` | `BUSINESS_REJECT_REASON` | `: Self = Self(380)` | [`crates/of_fix/src/foundation.rs:102`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L102) |
| `const` | `-` | `SECONDARY_CL_ORD_ID` | `: Self = Self(526)` | [`crates/of_fix/src/foundation.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L104) |
| `const` | `-` | `MASS_CANCEL_REQUEST_TYPE` | `: Self = Self(530)` | [`crates/of_fix/src/foundation.rs:106`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L106) |
| `const` | `-` | `MASS_STATUS_REQ_ID` | `: Self = Self(584)` | [`crates/of_fix/src/foundation.rs:108`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L108) |
| `const` | `-` | `MASS_STATUS_REQ_TYPE` | `: Self = Self(585)` | [`crates/of_fix/src/foundation.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L110) |
| `const` | `-` | `TRADING_SESSION_SUB_ID` | `: Self = Self(625)` | [`crates/of_fix/src/foundation.rs:112`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L112) |
| `const` | `-` | `ACCT_ID_SOURCE` | `: Self = Self(660)` | [`crates/of_fix/src/foundation.rs:114`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L114) |
| `const` | `-` | `CHECK_SUM` | `: Self = Self(10)` | [`crates/of_fix/src/foundation.rs:116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L116) |
| `variant` | `FixVersion` | `Fix40` | `Fix40` | [`crates/of_fix/src/foundation.rs:130`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L130) |
| `variant` | `FixVersion` | `Fix41` | `Fix41` | [`crates/of_fix/src/foundation.rs:132`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L132) |
| `variant` | `FixVersion` | `Fix42` | `Fix42` | [`crates/of_fix/src/foundation.rs:134`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L134) |
| `variant` | `FixVersion` | `Fix43` | `Fix43` | [`crates/of_fix/src/foundation.rs:136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L136) |
| `variant` | `FixVersion` | `Fix44` | `Fix44` | [`crates/of_fix/src/foundation.rs:138`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L138) |
| `variant` | `FixVersion` | `FixT11` | `FixT11` | [`crates/of_fix/src/foundation.rs:140`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L140) |
| `const` | `-` | `HEARTBEAT` | `: Self = Self(b"0")` | [`crates/of_fix/src/foundation.rs:186`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L186) |
| `const` | `-` | `TEST_REQUEST` | `: Self = Self(b"1")` | [`crates/of_fix/src/foundation.rs:188`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L188) |
| `const` | `-` | `RESEND_REQUEST` | `: Self = Self(b"2")` | [`crates/of_fix/src/foundation.rs:190`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L190) |
| `const` | `-` | `REJECT` | `: Self = Self(b"3")` | [`crates/of_fix/src/foundation.rs:192`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L192) |
| `const` | `-` | `SEQUENCE_RESET` | `: Self = Self(b"4")` | [`crates/of_fix/src/foundation.rs:194`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L194) |
| `const` | `-` | `LOGOUT` | `: Self = Self(b"5")` | [`crates/of_fix/src/foundation.rs:196`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L196) |
| `const` | `-` | `EXECUTION_REPORT` | `: Self = Self(b"8")` | [`crates/of_fix/src/foundation.rs:198`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L198) |
| `const` | `-` | `ORDER_CANCEL_REJECT` | `: Self = Self(b"9")` | [`crates/of_fix/src/foundation.rs:200`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L200) |
| `const` | `-` | `LOGON` | `: Self = Self(b"A")` | [`crates/of_fix/src/foundation.rs:202`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L202) |
| `const` | `-` | `NEW_ORDER_SINGLE` | `: Self = Self(b"D")` | [`crates/of_fix/src/foundation.rs:204`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L204) |
| `const` | `-` | `ORDER_CANCEL_REQUEST` | `: Self = Self(b"F")` | [`crates/of_fix/src/foundation.rs:206`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L206) |
| `const` | `-` | `ORDER_CANCEL_REPLACE_REQUEST` | `: Self = Self(b"G")` | [`crates/of_fix/src/foundation.rs:208`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L208) |
| `const` | `-` | `ORDER_STATUS_REQUEST` | `: Self = Self(b"H")` | [`crates/of_fix/src/foundation.rs:210`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L210) |
| `const` | `-` | `BUSINESS_MESSAGE_REJECT` | `: Self = Self(b"j")` | [`crates/of_fix/src/foundation.rs:212`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L212) |
| `const` | `-` | `ORDER_MASS_CANCEL_REQUEST` | `: Self = Self(b"q")` | [`crates/of_fix/src/foundation.rs:214`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L214) |
| `const` | `-` | `ORDER_MASS_STATUS_REQUEST` | `: Self = Self(b"AF")` | [`crates/of_fix/src/foundation.rs:216`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L216) |
| `variant` | `FixOrderSide` | `Buy` | `Buy` | [`crates/of_fix/src/foundation.rs:289`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L289) |
| `variant` | `FixOrderSide` | `Sell` | `Sell` | [`crates/of_fix/src/foundation.rs:291`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L291) |
| `variant` | `FixOrderSide` | `SellShort` | `SellShort` | [`crates/of_fix/src/foundation.rs:293`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L293) |
| `variant` | `FixOrdType` | `Market` | `Market` | [`crates/of_fix/src/foundation.rs:322`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L322) |
| `variant` | `FixOrdType` | `Limit` | `Limit` | [`crates/of_fix/src/foundation.rs:324`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L324) |
| `variant` | `FixOrdType` | `Stop` | `Stop` | [`crates/of_fix/src/foundation.rs:326`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L326) |
| `variant` | `FixOrdType` | `StopLimit` | `StopLimit` | [`crates/of_fix/src/foundation.rs:328`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L328) |
| `variant` | `FixTimeInForce` | `Day` | `Day` | [`crates/of_fix/src/foundation.rs:359`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L359) |
| `variant` | `FixTimeInForce` | `GoodTillCancel` | `GoodTillCancel` | [`crates/of_fix/src/foundation.rs:361`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L361) |
| `variant` | `FixTimeInForce` | `ImmediateOrCancel` | `ImmediateOrCancel` | [`crates/of_fix/src/foundation.rs:363`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L363) |
| `variant` | `FixTimeInForce` | `FillOrKill` | `FillOrKill` | [`crates/of_fix/src/foundation.rs:365`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L365) |
| `variant` | `FixTimeInForce` | `GoodTillDate` | `GoodTillDate` | [`crates/of_fix/src/foundation.rs:367`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L367) |
| `variant` | `FixMassCancelRequestType` | `Security` | `Security` | [`crates/of_fix/src/foundation.rs:400`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L400) |
| `variant` | `FixMassCancelRequestType` | `UnderlyingSecurity` | `UnderlyingSecurity` | [`crates/of_fix/src/foundation.rs:402`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L402) |
| `variant` | `FixMassCancelRequestType` | `Product` | `Product` | [`crates/of_fix/src/foundation.rs:404`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L404) |
| `variant` | `FixMassCancelRequestType` | `CfiCode` | `CfiCode` | [`crates/of_fix/src/foundation.rs:406`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L406) |
| `variant` | `FixMassCancelRequestType` | `SecurityType` | `SecurityType` | [`crates/of_fix/src/foundation.rs:408`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L408) |
| `variant` | `FixMassCancelRequestType` | `TradingSession` | `TradingSession` | [`crates/of_fix/src/foundation.rs:410`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L410) |
| `variant` | `FixMassCancelRequestType` | `AllOrders` | `AllOrders` | [`crates/of_fix/src/foundation.rs:412`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L412) |
| `variant` | `FixMassStatusReqType` | `Security` | `Security` | [`crates/of_fix/src/foundation.rs:435`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L435) |
| `variant` | `FixMassStatusReqType` | `UnderlyingSecurity` | `UnderlyingSecurity` | [`crates/of_fix/src/foundation.rs:437`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L437) |
| `variant` | `FixMassStatusReqType` | `Product` | `Product` | [`crates/of_fix/src/foundation.rs:439`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L439) |
| `variant` | `FixMassStatusReqType` | `CfiCode` | `CfiCode` | [`crates/of_fix/src/foundation.rs:441`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L441) |
| `variant` | `FixMassStatusReqType` | `SecurityType` | `SecurityType` | [`crates/of_fix/src/foundation.rs:443`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L443) |
| `variant` | `FixMassStatusReqType` | `TradingSession` | `TradingSession` | [`crates/of_fix/src/foundation.rs:445`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L445) |
| `variant` | `FixMassStatusReqType` | `AllOrders` | `AllOrders` | [`crates/of_fix/src/foundation.rs:447`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L447) |
| `variant` | `FixMassStatusReqType` | `PartyId` | `PartyId` | [`crates/of_fix/src/foundation.rs:449`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L449) |
| `field` | `FixFieldView` | `tag` | `: FixTag` | [`crates/of_fix/src/foundation.rs:472`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L472) |
| `field` | `FixFieldView` | `value` | `: &'a [u8]` | [`crates/of_fix/src/foundation.rs:474`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/foundation.rs#L474) |
| `variant` | `FixSessionState` | `Disconnected` | `Disconnected` | [`crates/of_fix/src/sequence.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L8) |
| `variant` | `FixSessionState` | `Connecting` | `Connecting` | [`crates/of_fix/src/sequence.rs:10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L10) |
| `variant` | `FixSessionState` | `LogonSent` | `LogonSent` | [`crates/of_fix/src/sequence.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L12) |
| `variant` | `FixSessionState` | `Ready` | `Ready` | [`crates/of_fix/src/sequence.rs:14`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L14) |
| `variant` | `FixSessionState` | `ResendRequested` | `ResendRequested` | [`crates/of_fix/src/sequence.rs:17`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L17) |
| `variant` | `FixSessionState` | `Recovering` | `Recovering` | [`crates/of_fix/src/sequence.rs:19`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L19) |
| `variant` | `FixSessionState` | `LogoutSent` | `LogoutSent` | [`crates/of_fix/src/sequence.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L21) |
| `variant` | `FixSessionState` | `Stopped` | `Stopped` | [`crates/of_fix/src/sequence.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L23) |
| `variant` | `FixSessionState` | `Degraded` | `Degraded` | [`crates/of_fix/src/sequence.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L25) |
| `field` | `FixResendRange` | `begin_seq_no` | `: u64` | [`crates/of_fix/src/sequence.rs:32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L32) |
| `field` | `FixResendRange` | `end_seq_no` | `: u64` | [`crates/of_fix/src/sequence.rs:34`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L34) |
| `variant` | `FixSequenceError` | `MissingMsgSeqNum` | `MissingMsgSeqNum` | [`crates/of_fix/src/sequence.rs:79`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L79) |
| `variant` | `FixSequenceError` | `ZeroSeqNo` | `ZeroSeqNo` | [`crates/of_fix/src/sequence.rs:81`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L81) |
| `field` | `FixSequenceSnapshotManifest` | `path` | `: PathBuf` | [`crates/of_fix/src/sequence.rs:453`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L453) |
| `field` | `FixSequenceSnapshotManifest` | `bytes` | `: u64` | [`crates/of_fix/src/sequence.rs:455`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L455) |
| `field` | `FixSequenceSnapshotManifest` | `checksum` | `: u64` | [`crates/of_fix/src/sequence.rs:457`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L457) |
| `field` | `FixSequenceSnapshotManifest` | `next_inbound` | `: u64` | [`crates/of_fix/src/sequence.rs:459`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L459) |
| `field` | `FixSequenceSnapshotManifest` | `next_outbound` | `: u64` | [`crates/of_fix/src/sequence.rs:461`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L461) |
| `variant` | `FixSequenceStoreError` | `Io` | `Io(String)` | [`crates/of_fix/src/sequence.rs:469`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L469) |
| `variant` | `FixSequenceStoreError` | `Encode` | `Encode(FixEncodeError)` | [`crates/of_fix/src/sequence.rs:471`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L471) |
| `variant` | `FixSequenceStoreError` | `InvalidMagic` | `InvalidMagic` | [`crates/of_fix/src/sequence.rs:473`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L473) |
| `variant` | `FixSequenceStoreError` | `UnsupportedVersion` | `UnsupportedVersion(u16)` | [`crates/of_fix/src/sequence.rs:475`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L475) |
| `variant` | `FixSequenceStoreError` | `Truncated` | `Truncated` | [`crates/of_fix/src/sequence.rs:477`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L477) |
| `variant` | `FixSequenceStoreError` | `InvalidVersion` | `InvalidVersion` | [`crates/of_fix/src/sequence.rs:479`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L479) |
| `variant` | `FixSequenceStoreError` | `FieldTooLarge` | `FieldTooLarge` | [`crates/of_fix/src/sequence.rs:481`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L481) |
| `variant` | `FixSentMessageKind` | `Application` | `Application` | [`crates/of_fix/src/sequence.rs:625`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L625) |
| `variant` | `FixSentMessageKind` | `Administrative` | `Administrative` | [`crates/of_fix/src/sequence.rs:627`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L627) |
| `variant` | `FixSentMessageKind` | `Reject` | `Reject` | [`crates/of_fix/src/sequence.rs:630`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L630) |
| `variant` | `FixResendStoreError` | `ZeroSeqNo` | `ZeroSeqNo` | [`crates/of_fix/src/sequence.rs:684`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L684) |
| `field` | `FixDurableResendAppend` | `seq_no` | `: u64` | [`crates/of_fix/src/sequence.rs:751`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L751) |
| `field` | `FixDurableResendAppend` | `kind` | `: FixSentMessageKind` | [`crates/of_fix/src/sequence.rs:753`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L753) |
| `field` | `FixDurableResendAppend` | `offset` | `: u64` | [`crates/of_fix/src/sequence.rs:755`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L755) |
| `field` | `FixDurableResendAppend` | `bytes` | `: u64` | [`crates/of_fix/src/sequence.rs:757`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L757) |
| `field` | `FixDurableResendAppend` | `checksum` | `: u64` | [`crates/of_fix/src/sequence.rs:759`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L759) |
| `field` | `FixDurableResendReplayReport` | `records` | `: u64` | [`crates/of_fix/src/sequence.rs:767`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L767) |
| `field` | `FixDurableResendReplayReport` | `bytes` | `: u64` | [`crates/of_fix/src/sequence.rs:769`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L769) |
| `field` | `FixDurableResendReplayReport` | `first_seq_no` | `: Option<u64>` | [`crates/of_fix/src/sequence.rs:771`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L771) |
| `field` | `FixDurableResendReplayReport` | `last_seq_no` | `: Option<u64>` | [`crates/of_fix/src/sequence.rs:773`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L773) |
| `field` | `FixDurableResendReplayReport` | `checksum` | `: u64` | [`crates/of_fix/src/sequence.rs:775`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L775) |
| `field` | `FixDurableResendReplayReport` | `retained_messages` | `: u64` | [`crates/of_fix/src/sequence.rs:777`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L777) |
| `field` | `FixDurableResendReplayReport` | `dropped_messages` | `: u64` | [`crates/of_fix/src/sequence.rs:779`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L779) |
| `variant` | `FixDurableResendStoreError` | `Io` | `Io(String)` | [`crates/of_fix/src/sequence.rs:787`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L787) |
| `variant` | `FixDurableResendStoreError` | `ResendStore` | `ResendStore(FixResendStoreError)` | [`crates/of_fix/src/sequence.rs:789`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L789) |
| `variant` | `FixDurableResendStoreError` | `InvalidMagic` | `InvalidMagic` | [`crates/of_fix/src/sequence.rs:791`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L791) |
| `variant` | `FixDurableResendStoreError` | `UnsupportedVersion` | `UnsupportedVersion(u16)` | [`crates/of_fix/src/sequence.rs:793`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L793) |
| `variant` | `FixDurableResendStoreError` | `Truncated` | `Truncated` | [`crates/of_fix/src/sequence.rs:795`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L795) |
| `variant` | `FixDurableResendStoreError` | `InvalidKind` | `InvalidKind(u8)` | [`crates/of_fix/src/sequence.rs:797`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L797) |
| `variant` | `FixDurableResendStoreError` | `FrameTooLarge` | `FrameTooLarge` | [`crates/of_fix/src/sequence.rs:799`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/sequence.rs#L799) |
| `variant` | `FixSessionConfigError` | `ZeroHeartbeatInterval` | `ZeroHeartbeatInterval` | [`crates/of_fix/src/session.rs:160`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L160) |
| `variant` | `FixSessionConfigError` | `ZeroTestRequestTimeout` | `ZeroTestRequestTimeout` | [`crates/of_fix/src/session.rs:162`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L162) |
| `variant` | `FixSessionConfigError` | `ZeroDisconnectTimeout` | `ZeroDisconnectTimeout` | [`crates/of_fix/src/session.rs:164`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L164) |
| `variant` | `FixSessionConfigError` | `ZeroLogoutTimeout` | `ZeroLogoutTimeout` | [`crates/of_fix/src/session.rs:166`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L166) |
| `variant` | `FixSessionConfigError` | `DurationOverflow` | `DurationOverflow` | [`crates/of_fix/src/session.rs:168`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L168) |
| `variant` | `FixSessionSendKind` | `Logon` | `Logon` | [`crates/of_fix/src/session.rs:194`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L194) |
| `variant` | `FixSessionSendKind` | `Heartbeat` | `Heartbeat` | [`crates/of_fix/src/session.rs:196`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L196) |
| `variant` | `FixSessionSendKind` | `TestRequest` | `TestRequest` | [`crates/of_fix/src/session.rs:198`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L198) |
| `variant` | `FixSessionSendKind` | `ResendRequest` | `ResendRequest` | [`crates/of_fix/src/session.rs:200`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L200) |
| `variant` | `FixSessionSendKind` | `Logout` | `Logout` | [`crates/of_fix/src/session.rs:202`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L202) |
| `variant` | `FixSessionDisconnectReason` | `HeartbeatTimeout` | `HeartbeatTimeout` | [`crates/of_fix/src/session.rs:210`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L210) |
| `variant` | `FixSessionDisconnectReason` | `LogoutTimeout` | `LogoutTimeout` | [`crates/of_fix/src/session.rs:212`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L212) |
| `variant` | `FixSessionDisconnectReason` | `PeerLogout` | `PeerLogout` | [`crates/of_fix/src/session.rs:214`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L214) |
| `variant` | `FixSessionAction` | `None` | `None` | [`crates/of_fix/src/session.rs:226`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L226) |
| `field` | `FixSessionMetrics` | `connections` | `: u64` | [`crates/of_fix/src/session.rs:294`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L294) |
| `field` | `FixSessionMetrics` | `disconnects` | `: u64` | [`crates/of_fix/src/session.rs:296`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L296) |
| `field` | `FixSessionMetrics` | `inbound_messages` | `: u64` | [`crates/of_fix/src/session.rs:298`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L298) |
| `field` | `FixSessionMetrics` | `outbound_messages` | `: u64` | [`crates/of_fix/src/session.rs:300`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L300) |
| `field` | `FixSessionMetrics` | `inbound_application_messages` | `: u64` | [`crates/of_fix/src/session.rs:302`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L302) |
| `field` | `FixSessionMetrics` | `outbound_application_messages` | `: u64` | [`crates/of_fix/src/session.rs:304`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L304) |
| `field` | `FixSessionMetrics` | `sequence_gaps` | `: u64` | [`crates/of_fix/src/session.rs:306`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L306) |
| `field` | `FixSessionMetrics` | `duplicate_messages` | `: u64` | [`crates/of_fix/src/session.rs:308`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L308) |
| `field` | `FixSessionMetrics` | `sequence_too_low` | `: u64` | [`crates/of_fix/src/session.rs:310`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L310) |
| `field` | `FixSessionMetrics` | `resend_requests_sent` | `: u64` | [`crates/of_fix/src/session.rs:312`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L312) |
| `field` | `FixSessionMetrics` | `resend_requests_received` | `: u64` | [`crates/of_fix/src/session.rs:314`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L314) |
| `field` | `FixSessionMetrics` | `heartbeats_sent` | `: u64` | [`crates/of_fix/src/session.rs:316`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L316) |
| `field` | `FixSessionMetrics` | `heartbeats_received` | `: u64` | [`crates/of_fix/src/session.rs:318`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L318) |
| `field` | `FixSessionMetrics` | `test_requests_sent` | `: u64` | [`crates/of_fix/src/session.rs:320`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L320) |
| `field` | `FixSessionMetrics` | `test_requests_received` | `: u64` | [`crates/of_fix/src/session.rs:322`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L322) |
| `field` | `FixSessionMetrics` | `logons_sent` | `: u64` | [`crates/of_fix/src/session.rs:324`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L324) |
| `field` | `FixSessionMetrics` | `logons_received` | `: u64` | [`crates/of_fix/src/session.rs:326`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L326) |
| `field` | `FixSessionMetrics` | `logouts_sent` | `: u64` | [`crates/of_fix/src/session.rs:328`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L328) |
| `field` | `FixSessionMetrics` | `logouts_received` | `: u64` | [`crates/of_fix/src/session.rs:330`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L330) |
| `field` | `FixSessionMetrics` | `timeout_disconnects` | `: u64` | [`crates/of_fix/src/session.rs:332`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L332) |
| `field` | `FixSessionMetrics` | `last_inbound_ns` | `: Option<u64>` | [`crates/of_fix/src/session.rs:334`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L334) |
| `field` | `FixSessionMetrics` | `last_outbound_ns` | `: Option<u64>` | [`crates/of_fix/src/session.rs:336`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L336) |
| `variant` | `FixSessionError` | `MissingTag` | `MissingTag(FixTag)` | [`crates/of_fix/src/session.rs:358`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L358) |
| `variant` | `FixSessionError` | `MalformedNumericTag` | `MalformedNumericTag(FixTag)` | [`crates/of_fix/src/session.rs:360`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L360) |
| `variant` | `FixSessionError` | `VersionMismatch` | `VersionMismatch` | [`crates/of_fix/src/session.rs:362`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L362) |
| `variant` | `FixSessionError` | `SenderCompIdMismatch` | `SenderCompIdMismatch` | [`crates/of_fix/src/session.rs:364`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L364) |
| `variant` | `FixSessionError` | `TargetCompIdMismatch` | `TargetCompIdMismatch` | [`crates/of_fix/src/session.rs:366`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L366) |
| `variant` | `FixSessionError` | `UnexpectedResetSeqNumFlag` | `UnexpectedResetSeqNumFlag` | [`crates/of_fix/src/session.rs:375`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L375) |
| `variant` | `FixSessionError` | `TestRequestIdMismatch` | `TestRequestIdMismatch` | [`crates/of_fix/src/session.rs:391`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L391) |
| `variant` | `FixSessionError` | `UnexpectedApplicationMessage` | `UnexpectedApplicationMessage` | [`crates/of_fix/src/session.rs:393`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L393) |
| `variant` | `FixSessionError` | `Encode` | `Encode(FixEncodeError)` | [`crates/of_fix/src/session.rs:395`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L395) |
| `variant` | `FixSessionError` | `Sequence` | `Sequence(FixSequenceError)` | [`crates/of_fix/src/session.rs:397`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session.rs#L397) |
| `variant` | `FixTranscriptDirection` | `Inbound` | `Inbound` | [`crates/of_fix/src/transcript.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L8) |
| `variant` | `FixTranscriptDirection` | `Outbound` | `Outbound` | [`crates/of_fix/src/transcript.rs:10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/transcript.rs#L10) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
