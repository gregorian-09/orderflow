# Binary Decoding and Stream Framing

This page covers the allocation-free binary cursor and bounded length-prefixed
stream framer in `of_adapters`. They provide safe byte access and message
boundaries for protocol-specific decoders; they do not interpret venue fields,
message types, or sequence numbers.

## Byte order and cursor

[`BinaryByteOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L12)
selects [`BigEndian`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L14)
or [`LittleEndian`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L16)
for multi-byte integer reads. A protocol profile must supply the order for
each field; host CPU byte order is not inferred.

[`ByteCursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L78)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L85)
borrows one byte slice. Its [`position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L90)
is relative to the start of that slice, while
[`remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L95),
[`remaining_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L100),
and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L105)
describe the unread suffix. The cursor does not own or copy the input.

[`peek_u8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L110) reads
without advancing. [`read_u8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L122),
[`read_i8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L129),
[`read_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L134),
[`skip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L155),
[`read_array`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L160), and
the signed and unsigned integer readers advance only after the entire
requested value is available. The integer methods accept an explicit
[`BinaryByteOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L12).
[`read_u16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L168),
[`read_u32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L177),
[`read_u64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L186),
[`read_i16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L195),
[`read_i32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L204), and
[`read_i64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L213) decode
fixed-width values. [`read_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L134)
returns a borrowed slice; [`read_array`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L160)
copies into a fixed-size array.

On failure, [`BinaryDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L22)
distinguishes [`UnexpectedEof`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L24),
[`LengthOverflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L33),
and [`InvalidValue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L40).
The error offsets are byte positions within the cursor's input. The cursor
does not itself validate enum discriminants, reserved bits, or application
constraints; a protocol decoder should return `InvalidValue` when a decoded
field violates its accepted wire domain.

```rust
use of_adapters::{BinaryByteOrder, ByteCursor};

fn read_message(bytes: &[u8]) -> Result<(u16, &[u8]), of_adapters::BinaryDecodeError> {
    let mut cursor = ByteCursor::new(bytes);
    let message_kind = cursor.read_u16(BinaryByteOrder::BigEndian)?;
    let payload = cursor.read_bytes(cursor.remaining())?;
    Ok((message_kind, payload))
}
```

## Length-prefixed stream frames

[`LengthPrefixedFramer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L148)
handles a byte stream where a fixed-width integer prefix gives the payload
length. The prefix width is 1, 2, 4, or 8 bytes, and its byte order is
configured explicitly. Prefix length excludes the prefix itself.

[`LengthPrefixedFramer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L162)
borrows mutable caller-owned scratch storage and rejects empty storage, an
unsupported prefix width, or a maximum payload that cannot fit together with
its prefix. The scratch buffer is the hard total memory bound; the framer does
not allocate. A profile should configure `max_payload_len` from its protocol
limits, not from the maximum representable prefix value.

[`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L300) copies an
input chunk into scratch storage. It first compacts unread bytes, then either
accepts the entire chunk or returns
[`BufferFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L45)
without appending any of it. The caller should read in chunks sized for the
available capacity and consume complete frames before retrying. Empty input
returns zero.

[`next_frame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L320)
returns `None` when the prefix or its declared payload is incomplete. For a
complete frame it consumes the prefix and frame from the framer and returns a
[`LengthPrefixedFrame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L120)
whose [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L126) is
borrowed from scratch storage. Finish using that view before calling a
mutating framer method. [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L131)
and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L136)
describe the payload only.

The accessors [`prefix_width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L202),
[`max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L207),
[`buffered_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L212),
[`capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L217), and
[`has_complete_frame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L222)
let a host size reads and observe buffered state. [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L337)
discards all buffered bytes while retaining the framing configuration.

When input ends, call
[`validate_end_of_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L269).
It scans all currently buffered frames without consuming them. Empty input and
complete frames are valid; a partial prefix returns
[`TruncatedPrefix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L54),
and a partial payload returns
[`TruncatedPayload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L63).
Offsets are relative to the first currently unconsumed byte. This verifies
only frame boundaries: it cannot detect a wholly missing frame, validate a
payload, or establish a protocol session's clean shutdown.

[`FramingError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L15)
also distinguishes [`InvalidPrefixWidth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L17),
[`ZeroCapacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L22),
[`MaxFrameTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L24),
[`LengthOverflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L33), and
[`FrameTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L38).
These identify invalid configuration, a length not representable on the
target, or a declared payload over the configured maximum. A malformed or over-limit prefix is reported by
`has_complete_frame` as `false`; call `next_frame` to receive the specific
error. A failed `push` preserves buffered data, while `reset` intentionally
discards it.

### Incremental stream workflow

```rust
use of_adapters::{BinaryByteOrder, LengthPrefixedFramer};

fn consume_chunks(chunks: &[&[u8]]) -> Result<Vec<Vec<u8>>, Box<dyn std::error::Error>> {
    let mut scratch = [0_u8; 1024];
    let mut framer = LengthPrefixedFramer::new(
        &mut scratch,
        2,
        BinaryByteOrder::BigEndian,
        512,
    )?;
    let mut payloads = Vec::new();

    for chunk in chunks {
        framer.push(chunk)?;
        while let Some(frame) = framer.next_frame()? {
            payloads.push(frame.payload().to_vec());
        }
    }
    framer.validate_end_of_input()?;
    Ok(payloads)
}
```

The example copies payloads into a `Vec` because it returns them beyond the
framer's borrow. A production decoder can instead parse each borrowed payload
immediately and retain only domain values it needs.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`FramingError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L15)

| Variant field | Meaning |
| --- | --- |
| [`InvalidPrefixWidth.width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L19) | Requested prefix width in bytes. |
| [`MaxFrameTooLarge.max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L26) | Configured maximum payload length. |
| [`MaxFrameTooLarge.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L28) | Available scratch capacity. |
| [`MaxFrameTooLarge.prefix_width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L30) | Prefix width in bytes. |
| [`LengthOverflow.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L35) | Decoded wire length. |
| [`FrameTooLarge.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L40) | Payload length decoded from the wire. |
| [`FrameTooLarge.max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L42) | Configured maximum payload length. |
| [`BufferFull.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L47) | Number of bytes already buffered. |
| [`BufferFull.incoming`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L49) | Number of bytes the caller attempted to append. |
| [`BufferFull.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L51) | Total scratch capacity. |
| [`TruncatedPrefix.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L56) | Byte offset from the first currently buffered, unconsumed byte. |
| [`TruncatedPrefix.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L58) | Number of prefix bytes available at this offset. |
| [`TruncatedPrefix.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L60) | Configured prefix width in bytes. |
| [`TruncatedPayload.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L65) | Byte offset from the first currently buffered, unconsumed byte. |
| [`TruncatedPayload.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L67) | Number of payload bytes available, excluding the prefix. |
| [`TruncatedPayload.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs#L69) | Number of payload bytes declared by the prefix. |

### [`BinaryDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L22)

| Variant field | Meaning |
| --- | --- |
| [`UnexpectedEof.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L26) | Offset at which the read was attempted. |
| [`UnexpectedEof.needed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L28) | Number of bytes requested. |
| [`UnexpectedEof.remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L30) | Number of bytes still available. |
| [`LengthOverflow.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L35) | Offset at which the overflowing read was attempted. |
| [`LengthOverflow.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L37) | Requested byte count. |
| [`InvalidValue.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L42) | Offset of the invalid field. |
| [`InvalidValue.context`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L44) | Static description of the violated field rule. |

## See also

- [SBE message and group decoding](sbe-decoding.md)
- [Socket Transports](socket-transports.md)
- [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md)
- [Adapter Configuration and Discovery](adapter-configuration-and-discovery.md)
