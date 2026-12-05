# MoldUDP64 and SoupBinTCP

`of_adapters` provides optional, borrowed codecs for two Nasdaq market-data
transport envelopes. [`moldupd64` module](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L135)
decodes bounded UDP datagrams, their implicit message sequences, and
re-request packets. [`soupbintcp` module](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L163)
frames a TCP byte stream, parses login and data envelopes, and tracks a small
client-session state machine. Neither module opens sockets, chooses TLS,
reconnects, retries, or applies the higher-level payload to a market-data
book.

## Feature selection

The standalone [`moldupd64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L26) and
[`soupbintcp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L25) Cargo features expose
[`of_adapters::moldupd64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L135) and
[`of_adapters::soupbintcp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L163),
respectively. The [`nasdaq_itch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L27)
feature enables both as well as the Nasdaq ITCH payload and adapter code.
Choose only the envelope feature when composing it with a different payload
codec.

## MoldUDP64 datagrams

The module identifies its supported profile through
[`MOLDUDP64_SPECIFICATION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L12).
The fixed [`MOLDUDP64_HEADER_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L15)
header contains a ten-byte ASCII session, an eight-byte big-endian first
sequence, and a two-byte big-endian message count. Each data message then has
a two-byte big-endian payload length followed by its payload. The sequence
numbers are implicit: the first block uses the header sequence and each
following block increments it by one.

The count values [`MOLDUDP64_HEARTBEAT_COUNT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L21)
and [`MOLDUDP64_END_OF_SESSION_COUNT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L24)
are reserved for control packets. A data packet must contain between one and
[`MOLDUDP64_MAX_DATA_MESSAGE_COUNT`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L27)
messages. [`MoldUdp64PacketKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L32)
classifies [`Data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L34),
[`Heartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L36), and
[`EndOfSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L38).
Heartbeat and end markers carry the next sequence and may not contain trailing
payload bytes.

### Decode one datagram

[`MoldUdp64Packet::decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L284)
takes one complete datagram and a caller-selected maximum message length. It
validates the full header, ASCII session, message block boundaries, message
size limits, absence of trailing bytes, and representability of the complete
sequence range before returning a borrowed packet. It does not decode the
message payload. A malformed datagram returns
[`MoldUdp64DecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L44),
including [`HeaderTooShort`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L46),
[`NonAscii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L51),
[`TruncatedMessageBlock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L58),
[`MessageTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L67),
[`ControlPacketHasPayload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L76),
[`TrailingBytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L83),
and [`SequenceOverflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L88).
Their fields identify the block index and declared/available length or the
invalid session byte offset, where applicable.

The packet accessors are
[`session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L369),
[`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L374),
[`message_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L379),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L384),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L389),
[`next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L397),
and [`messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L408),
which returns a [`MoldUdp64MessageIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L231).
`last_sequence` is `None` for control packets. For data packets,
`next_sequence` is one greater than the final message sequence; for heartbeat
and end markers, it is the sequence from the header.

Each [`MoldUdp64Message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L203)
exposes its assigned [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L210)
and borrowed [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L215),
along with [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L220)
and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L225).
The packet has already validated every block, so iteration cannot later find a
truncated block. Control packets yield no data messages.

### Track session and sequence continuity

[`MoldUdp64Receiver`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L560)
classifies decoded packets but deliberately does not apply their messages.
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L575)
learns the ten-byte ASCII session from the first observed packet;
[`for_session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L585)
pins it in advance. Its [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L603),
[`session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L608), and
[`next_expected_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L617)
accessors report receiver state. The states are represented by
[`MoldUdp64ReceiverState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L424):
[`AwaitingSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L426),
[`Live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L428),
[`GapDetected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L430),
and [`Ended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L432).

[`observe_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L626)
returns a [`MoldUdp64SequenceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L438):
[`FirstData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L440),
[`NextData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L447),
[`Heartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L454),
[`EndOfSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L459),
[`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L464),
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L471), or
[`OutOfOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L478).
`FirstData` establishes the sequence boundary when no prior next-sequence
boundary exists; a preceding heartbeat can establish that boundary first.
Neither observation proves that a snapshot has been installed. A contiguous data packet
advances the next expected sequence to the end of that packet plus one.
Heartbeats advertise a boundary; gaps set `GapDetected` and do not advance
the expected sequence. Entirely old data packets classify as duplicates,
while overlapping or partially old ranges classify as out of order. A packet
from another session or any packet after `Ended` returns
[`MoldUdp64ReceiverError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L507),
which distinguishes [`Decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L509),
[`SessionMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L511),
[`InvalidSessionLength`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L518),
[`InvalidSessionNonAscii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L523),
and [`AfterEndOfSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L530).

[`is_contiguous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L488)
is true for first/next data, heartbeat, and end-of-session observations.
[`requires_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L499)
is true only for `Gap`. The adapter decides whether and how to re-request the
missing sequence range. The receiver does not buffer datagrams or decide when
recovered packets may be applied.

### Encode downstream and re-request packets

[`MoldUdp64Request`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L719)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L727)
validates a borrowed ten-byte ASCII session and a nonzero, non-reserved
message count. Its [`session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L746),
[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L751), and
[`message_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L756)
accessors expose request parameters;
[`encode_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L761)
writes the fixed 20-byte request header to caller-provided storage.

[`encode_moldupd64_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L767)
encodes one or more borrowed messages into caller storage. It validates the
session, count, sequence range, each 16-bit message length, and total
capacity before writing. On success it returns the written byte count. On an
error, validation occurs before output mutation. Message blocks cannot exceed
65,535 bytes.
[`encode_moldupd64_control`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L821)
encodes a heartbeat or end-of-session marker at the provided next sequence;
passing `Data` is rejected because control packets contain no data blocks.
[`MoldUdp64EncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L133)
distinguishes [`InvalidSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L135),
[`NonAscii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L140),
[`InvalidMessageCount`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L147),
[`MessageTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L152),
[`BufferTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L159),
and [`SequenceOverflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L166).
Fields report the invalid session length or byte offset, message index and
length, output capacity requirement, or unrepresentable sequence range.

## SoupBinTCP stream and session

The module implements the envelope labeled by
[`SOUPBINTCP_3_SPECIFICATION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L14).
Each packet has a two-byte big-endian length followed by one packet-type byte
and payload. The length counts the type byte and payload, not the two-byte
prefix. [`SOUPBINTCP_LENGTH_PREFIX_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L17),
[`SOUPBINTCP_MAX_PAYLOAD_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L20),
and the fixed username, password, session, and sequence widths are declared
by [`SOUPBINTCP_USERNAME_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L23),
[`SOUPBINTCP_PASSWORD_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L26),
[`SOUPBINTCP_SESSION_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L29),
and [`SOUPBINTCP_SEQUENCE_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L32).

[`SoupBinTcpPacketType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L37)
maps the known packet bytes through
[`from_byte`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L64)
and [`as_byte`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L81).
It represents [`Debug`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L39),
[`LoginAccepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L41),
[`LoginRejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L43),
[`SequencedData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L45),
[`ServerHeartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L47),
[`EndOfSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L49),
[`LoginRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L51),
[`UnsequencedData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L53),
[`ClientHeartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L55),
[`LogoutRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L57),
and unknown bytes as
[`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L59).
[`is_server_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L98)
and [`is_client_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L111)
classify the protocol's usual sender; `Debug` is allowed from either side.

### Frame and inspect packets

[`SoupBinTcpFramer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L375)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L386)
borrows caller scratch storage and accepts a maximum higher-level payload
limit no greater than the wire maximum. It includes the packet type in the
wire body budget. [`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L437)
accepts a complete TCP read chunk or returns a framing error;
[`next_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L442)
returns a borrowed packet when a complete frame is buffered.
[`max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L411)
and [`buffered_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L432)
report configured and buffered sizes.
[`validate_end_of_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L427)
checks only that buffered bytes end on a packet boundary;
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L457)
discards buffered input. Neither operation identifies whether a session ended
cleanly; only a parsed server end marker does that.

Each [`SoupBinTcpPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L295)
exposes [`packet_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L302),
opaque borrowed [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L307),
and [`payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L312).
Typed accessors validate the requested packet type:
[`login_accepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L317)
parses the fixed-width ASCII session and 20-character decimal next sequence;
[`login_rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L337)
returns one reason byte;
[`sequenced_data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L352)
and [`unsequenced_data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L358)
return the opaque application message. These methods do not parse ITCH or
validate a sequenced message's application semantics.

[`encode_soupbintcp_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L463)
encodes a generic packet after checking payload and output bounds. The caller
supplies the packet type and payload bytes; use the typed login builder for a
login request. [`SoupBinTcpDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L144)
includes [`Framing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L146),
[`EmptyPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L148),
[`UnexpectedPacketType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L150),
[`InvalidPayloadLength`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L157),
[`NonAscii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L166),
and [`InvalidSequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L175).
[`SoupBinTcpEncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L226)
includes [`BufferTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L228),
[`PayloadTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L235),
[`FieldTooLong`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L242),
and [`NonAscii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L251).
These distinguish malformed/framing input from invalid or undersized output.

### Login request and response contracts

[`SoupBinTcpLoginRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L496)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L509)
validates ASCII and maximum field widths for a username, password, requested
session, and sequence. Short fields are right-padded with spaces when
[`encode_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L551)
writes the fixed-width request. The request borrows the credential slices and
does not retain or erase them; treat caller buffers and encoded output as
sensitive. Its [`username`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L531),
[`password`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L536),
[`requested_session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L541),
and [`requested_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L546)
accessors return the original values, before wire padding.

A successful [`SoupBinTcpLoginAccepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L576)
returns the server's untrimmed borrowed [`session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L583)
and first [`next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L588).
A [`SoupBinTcpLoginRejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L618)
contains a [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L624):
[`NotAuthorized`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L598),
[`SessionNotAvailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L600),
or [`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L602).
[`SoupBinTcpRejectReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L596)::[`from_byte`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L607)
maps wire codes `A` and `S` to the known reasons and preserves other codes as
`Unknown`.
Unknown reason bytes remain available as data so callers can report
provider-specific responses without treating them as a known reason.

### Client session state machine

[`SoupBinTcpSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L741)
tracks phases from
[`SoupBinTcpSessionPhase`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L631):
[`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L633),
[`AwaitingLogin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L635),
[`Active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L637),
[`Rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L639), and
[`Ended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L641).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L755)
starts disconnected. The caller sends the encoded request and then calls
[`begin_login`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L779)
to mark that a server response is expected. This method accepts disconnected,
rejected, or ended phases; it rejects duplicate login while awaiting or active.
It clears the sequence counter, but the stored session bytes are replaced
only by a later accepted login or cleared by
[`disconnect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L795).

[`on_server_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L802)
returns a [`SoupBinTcpSessionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L646):
[`Debug`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L648),
[`LoginAccepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L653),
[`LoginRejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L660),
[`SequencedData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L665),
[`ServerHeartbeat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L672),
or [`EndOfSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L674).
Debug packets are surfaced in every phase. While awaiting login, an accepted login
requires a nonzero starting sequence and moves to `Active`; a rejected login
moves to `Rejected`. While active, each sequenced data packet receives the
current local sequence and advances it by one. The codec does not inspect
sequence numbers in the payload or detect packet loss beyond the ordered TCP
stream. If the local sequence reaches `u64::MAX`, that packet is emitted and
the next sequence becomes absent; a further sequenced packet returns
`SequenceExhausted`. An empty server heartbeat emits an event without
changing the counter. An empty end marker moves to `Ended` and clears the
counter.

Client-originated packet types received from the server, server packets in
the wrong phase, and malformed heartbeat/end payloads return
[`SoupBinTcpSessionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L680)
includes [`Decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L682),
[`InvalidTransition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L684),
[`UnexpectedPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L691),
[`InvalidSequenceStart`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L698),
and [`SequenceExhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L703).
This is a session helper, not a reconnect policy or socket owner. The host
must close or reuse transports and decide the retry/login sequence.

## Minimal host workflow

```rust
use of_adapters::soupbintcp::{
    SoupBinTcpFramer, SoupBinTcpSession, SoupBinTcpSessionEvent,
};

fn process_server_bytes(
    framer: &mut SoupBinTcpFramer<'_>,
    session: &mut SoupBinTcpSession,
    bytes: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    framer.push(bytes)?;
    while let Some(packet) = framer.next_packet()? {
        match session.on_server_packet(packet)? {
            SoupBinTcpSessionEvent::SequencedData { sequence, payload } => {
                // Decode payload with the selected venue codec before applying it.
                let _ = (sequence, payload);
            }
            event => {
                let _ = event;
            }
        }
    }
    Ok(())
}
```

Construct the framer with storage sized for the largest permitted packet, call
`begin_login` after sending a login request, and do not mark a connection
usable for application data until the session emits `LoginAccepted`. On
connection close, validate buffered framing if the stream ended normally and
call `disconnect` when the host discards the session.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`MoldUdp64DecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L44)

| Variant field | Meaning |
| --- | --- |
| [`HeaderTooShort.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L48) | Bytes supplied by the caller. |
| [`NonAscii.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L53) | Offset within the session field. |
| [`NonAscii.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L55) | Invalid byte value. |
| [`TruncatedMessageBlock.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L60) | Zero-based block index. |
| [`TruncatedMessageBlock.remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L64) | Bytes remaining after the block length field. |
| [`MessageTooLarge.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L69) | Zero-based block index. |
| [`MessageTooLarge.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L71) | Length declared by the block. |
| [`ControlPacketHasPayload.kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L78) | Packet category that was decoded. |
| [`ControlPacketHasPayload.trailing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L80) | Unexpected trailing byte count. |
| [`TrailingBytes.trailing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L85) | Number of bytes not covered by the declared blocks. |
| [`TruncatedMessageBlock.declared_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L62) | Length declared by the block. |
| [`MessageTooLarge.max_message_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L73) | Configured maximum message length. |

### [`MoldUdp64EncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L133)

| Variant field | Meaning |
| --- | --- |
| [`InvalidSession.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L137) | Supplied session length. |
| [`NonAscii.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L142) | Offset within the session field. |
| [`NonAscii.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L144) | Invalid byte value. |
| [`InvalidMessageCount.count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L149) | Supplied message count. |
| [`MessageTooLarge.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L154) | Zero-based block index. |
| [`MessageTooLarge.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L156) | Supplied message length. |
| [`BufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L161) | Required output length. |
| [`BufferTooSmall.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L163) | Available output capacity. |

### [`MoldUdp64SequenceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L438)

| Variant field | Meaning |
| --- | --- |
| [`FirstData.first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L442) | First sequence in the packet. |
| [`FirstData.message_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L444) | Number of data messages in the packet. |
| [`NextData.first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L449) | First sequence in the packet. |
| [`NextData.message_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L451) | Number of data messages in the packet. |
| [`Heartbeat.next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L456) | Sequence advertised by the heartbeat. |
| [`EndOfSession.next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L461) | Sequence advertised by the end marker. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L466) | First sequence required for continuity. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L468) | First sequence received. |
| [`Duplicate.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L473) | Next sequence still required. |
| [`Duplicate.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L475) | First sequence received. |
| [`OutOfOrder.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L480) | Next sequence still required. |
| [`OutOfOrder.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L482) | First sequence received. |

### [`MoldUdp64ReceiverError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L507)

| Variant field | Meaning |
| --- | --- |
| [`SessionMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L513) | Established or configured session. |
| [`SessionMismatch.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L515) | Session present in the packet. |
| [`InvalidSessionLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L520) | Supplied session length. |
| [`InvalidSessionNonAscii.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L525) | Offset within the supplied session. |
| [`InvalidSessionNonAscii.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L527) | Invalid byte value. |

### [`SoupBinTcpDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L144)

| Variant field | Meaning |
| --- | --- |
| [`UnexpectedPacketType.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L152) | Packet type required by the typed decoder. |
| [`UnexpectedPacketType.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L154) | Packet type present on the wire. |
| [`InvalidPayloadLength.packet_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L159) | Packet whose payload was checked. |
| [`InvalidPayloadLength.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L161) | Required payload length, when fixed by the protocol. |
| [`InvalidPayloadLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L163) | Actual payload length. |
| [`NonAscii.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L168) | Field containing the invalid byte. |
| [`NonAscii.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L170) | Offset within that field. |
| [`NonAscii.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L172) | Invalid byte value. |
| [`InvalidSequence.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L177) | Offset within the sequence field. |
| [`InvalidSequence.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L179) | Invalid byte value. |

### [`SoupBinTcpEncodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L226)

| Variant field | Meaning |
| --- | --- |
| [`BufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L230) | Required output length in bytes. |
| [`BufferTooSmall.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L232) | Available output capacity in bytes. |
| [`PayloadTooLarge.payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L237) | Supplied payload length. |
| [`PayloadTooLarge.max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L239) | Largest representable payload length. |
| [`FieldTooLong.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L244) | Field name. |
| [`FieldTooLong.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L246) | Supplied field length. |
| [`FieldTooLong.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L248) | Fixed field width. |
| [`NonAscii.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L253) | Field name. |
| [`NonAscii.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L255) | Offset within the field. |
| [`NonAscii.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L257) | Invalid byte value. |

### [`SoupBinTcpSessionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L646)

| Variant field | Meaning |
| --- | --- |
| [`Debug.payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L650) | Borrowed diagnostic payload. |
| [`LoginAccepted.session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L655) | Session identifier from the server. |
| [`LoginAccepted.next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L657) | First sequenced message number from the server. |
| [`LoginRejected.reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L662) | Typed server rejection reason. |
| [`SequencedData.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L667) | Sequence number assigned from the login-accepted boundary. |
| [`SequencedData.payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L669) | Borrowed higher-level message bytes. |

### [`SoupBinTcpSessionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L680)

| Variant field | Meaning |
| --- | --- |
| [`InvalidTransition.phase`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L686) | Current session phase. |
| [`InvalidTransition.operation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L688) | Operation that was attempted. |
| [`UnexpectedPacket.phase`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L693) | Current session phase. |
| [`UnexpectedPacket.packet_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L695) | Received packet type. |
| [`InvalidSequenceStart.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs#L700) | Sequence number reported by the server. |

## See also

- [Binary Decoding and Stream Framing](binary-framing.md)
- [Sequence Tracking and Snapshot Recovery](sequence-and-snapshot-recovery.md)
- [Nasdaq ITCH payload codec](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L1)
- [Socket Transports](socket-transports.md)
