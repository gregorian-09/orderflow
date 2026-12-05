# FIX typed order and admin messages

The FIX typed builders package common message fields without taking ownership
of the caller's byte strings. They help construct NewOrderSingle, cancel,
replace, status, mass-cancel, and mass-status messages, while the codec handles
wire framing. The builders do not decide venue-specific required fields, price
scales, or whether the counterparty accepts a message profile.

## Session header and order requests

[`FixSessionHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L270)
contains borrowed sender/target component IDs, outbound sequence number, and
SendingTime. Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L279)
and read its fields through [`sender_comp_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L294),
[`target_comp_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L299),
[`msg_seq_num`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L304), and
[`sending_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L309). All
borrowed input must remain valid while the builder or encoded operation uses
it.

[`FixNewOrderSingle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L316)
creates a D message with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L331)
from client order ID, symbol, side, transaction-time bytes, quantity bytes,
and order type. Optional account, price, stop price, and time-in-force are
added through [`with_account`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L354),
[`with_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L360),
[`with_stop_px`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L366), and
[`with_time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L372).
Numeric values are provided as FIX decimal bytes; this layer does not parse
them into a host scale or enforce instrument tick rules.

[`FixOrderCancelRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L380)
builds F with original/current client IDs, symbol, side, and transaction time
using [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L391), with
optional [`with_account`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L409).
[`FixOrderCancelReplaceRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L417)
builds G with replacement quantity and order type; its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L433) constructor and
account/price/stop/TIF builders at lines 458–476 expose the optional fields.
These are request messages; they do not mutate OMS child state until the host
processes a correlated response.

[`FixOrderStatusRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L484)
starts with client order ID through
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L491) and can include
venue [`order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L499).
[`FixOrderMassCancelRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L507)
uses [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L521) with client
ID, cancel scope, and transaction time. Optional scope selectors are
[`with_secondary_cl_ord_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L540),
[`with_trading_session_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L546),
[`with_trading_session_sub_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L552),
[`with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L558),
[`with_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L564), and
[`with_text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L570).
[`FixOrderMassStatusRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L578)
starts with request ID and status scope using
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L591); optional account,
account source, trading session/subsession, symbol, and side are set with the
builders at lines 608–638. Mass-operation scope is consequential: the host
must construct selectors from an authorized and reviewed request.

The side wire values are modeled by
[`FixOrderSide`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L298),
order types by [`FixOrdType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L331),
and time-in-force by [`FixTimeInForce`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L368).
Their [`as_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L309),
[`from_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L318), and
corresponding methods on each type convert supported wire codes without
allocating. Mass-cancel and mass-status scope enums are
[`FixMassCancelRequestType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L409)
and [`FixMassStatusReqType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/foundation.rs#L444).

## Encode typed requests

Each builder has a corresponding encoder in
[`codec.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs):
[`encode_new_order_single`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L432),
[`encode_order_cancel_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L491),
[`encode_order_cancel_replace_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L533),
[`encode_order_status_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L593),
[`encode_order_mass_cancel_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L622),
and [`encode_order_mass_status_request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/codec/codec.rs#L681).
Each receives a [`FixSessionHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/profile.rs#L270)
and caller-owned output buffer. Encoding validates structural wire constraints
and writes a complete frame with calculated BodyLength and CheckSum. The host
must assign sequence/time consistently with its session state and persist or
transmit the returned bytes before advancing to the next mutating session
operation.

```rust
use of_fix::{
    encode_new_order_single, FixNewOrderSingle, FixOrderSide,
    FixOrdType, FixSessionHeader, FixTimeInForce, FixVersion,
};

let header = FixSessionHeader::new(b"CLIENT", b"BROKER", 12, b"20261203-10:00:00.000");
let order = FixNewOrderSingle::new(
    b"order-12", b"ESM7", FixOrderSide::Buy, b"20261203-10:00:00.000",
    b"2", FixOrdType::Limit,
).with_price(b"5000.25").with_time_in_force(FixTimeInForce::Day);
let mut frame = Vec::new();
encode_new_order_single(&mut frame, FixVersion::Fix44, header, order)?;
assert!(frame.starts_with(b"8=FIX.4.4\x01"));
# Ok::<(), of_fix::FixEncodeError>(())
```

The codec appends into the caller's vector. Reuse its capacity where practical;
copy or transfer ownership before later mutation if the frame must be retained
for resend.

## Reject views and errors

[`FixSessionRejectView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L296)
and [`FixBusinessMessageRejectView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L333)
are borrowed views over parsed reject messages. The session view exposes
[`ref_seq_num`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L306),
[`ref_tag_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L311),
[`ref_msg_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L316),
[`session_reject_reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L321),
and [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L326). The business
view exposes [`ref_seq_num`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L343),
[`ref_msg_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L348),
[`business_reject_ref_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L353),
[`business_reject_reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L358),
and [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L363). Their contents
borrow the source frame and should be interpreted with the active venue profile.

For parser, encoder, profile, and reject-conversion failures, see
[`FixParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L77),
[`FixEncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L143),
[`FixProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L212),
[`FixRejectParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L273),
and [`FixGroupError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L17).
The broad codec/session workflow and borrowed frame lifetime are in
[FIX Codec and Session Contracts](fix-codec-and-session.md).
