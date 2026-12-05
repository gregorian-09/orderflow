# SBE Message and Group Decoding

The `of_adapters` SBE helpers decode bounded, borrowed structures from Simple
Binary Encoding frames. They establish header, fixed-block, repeating-group,
and variable-data boundaries. A venue schema still defines template identity,
field offsets and types, null values, enumerations, semantic constraints, and
whether a particular version is supported.

## Message header and frame

[`SBE_MESSAGE_HEADER_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L14)
is eight bytes. [`SbeMessageHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L176)
reads four unsigned 16-bit values in schema-selected byte order:
[`block_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L217),
[`template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L222),
[`schema_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L227), and
[`version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L232). Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L188) constructor
represents already-decoded metadata;
[`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L198) and
[`decode_from`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L204) decode
wire bytes. The accessor methods return each value without changing it.

[`validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L237) checks the
schema ID, template ID, and a caller-supplied minimum known root block length.
It does not reject a newer `version` or enforce an exact block length. This
lets a schema decoder accept a longer fixed block when it knows how to ignore
or process appended fields, but the caller must decide whether that version is
compatible.

[`SbeMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L267) is a view
over exactly one complete unprefixed SBE message. Its
[`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L274) requires the
eight-byte header and borrows the remainder as body. For transports that
prefix each message with a 16-bit size,
[`decode_sized`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L287)
consumes one prefix and one message, then returns trailing packet bytes
separately. The size counts bytes after the prefix, including the SBE header;
prefix byte order and SBE message byte order are separate arguments.

[`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L315) returns the
decoded header and [`body`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L320)
returns every byte after it. [`fixed_body`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L325)
validates and returns the first `block_length` bytes. The remainder is
available through [`extension_body`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L337),
which is where the first group or variable data may begin according to the
schema. A body shorter than the declared root block fails with
[`BlockLengthExceedsBody`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L73).

## Repeating groups

[`SBE_GROUP_DIMENSION_HEADER_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L17)
is four bytes for the common `uint16 blockLength` plus `uint16 numInGroup`
dimension. [`SbeGroupCountWidth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L27)
also supports [`U8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L29) or
[`U16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L31) when the schema's
`dimensionType` specifies that count width.
The helpers support only those dimensions: `blockLength` is always 16-bit,
and schemas adding other dimension fields need a schema-specific decoder.

[`SbeGroupLimits::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L353)
requires nonzero maximum entry count and aggregate entry bytes. These are
resource limits, independent of the wire field widths. A decoded group is
rejected before entry access if either configured budget is exceeded or the
count-times-block-length calculation overflows.

[`SbeRepeatingGroup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L429)::[`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L437)
reads the standard two-byte count dimension. When the schema uses another
supported count width, use
[`decode_with_count_width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L474).
That method decodes through a temporary cursor, so an error leaves the
caller's cursor unchanged. On success, both variants borrow the validated
fixed-width entry bytes and advance the cursor beyond the entries.
[`block_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L493),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L498),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L503), and
[`entries`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L508) describe and
iterate that bounded view.

Each [`SbeGroupEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L520)
exposes its zero-based [`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L531),
borrowed fixed [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L536),
and a bounded [`cursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L546).
An entry's fixed bytes may be followed by nested groups or variable data in
depth-first schema order. The basic `SbeRepeatingGroup` treats entries as
fixed-size blocks; use
[`SbeRepeatingGroupCursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L88)
when entries have such tails. Its
[`next_fixed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L163),
[`entry_tail_cursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L176),
[`finish_entry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L184),
and [`into_cursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L203)
operations make the caller explicitly finish each variable tail before moving
to the next entry.

For groups with depth-first nested data, construct a
[`SbeRepeatingGroupCursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L88)
with [`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L102) or
[`decode_with_count_width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L120).
The cursor validates dimensions and aggregate fixed-entry budgets up front,
but validates each entry and its tail as the schema decoder traverses it.
[`next_fixed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L163)
opens one fixed entry. Parse any nested groups or variable fields from
[`entry_tail_cursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L176),
then call [`finish_entry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L184)
with the exact number of tail bytes consumed before opening another row.
[`remaining_entries`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L144)
and [`is_complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L149)
describe traversal state. [`into_cursor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L203)
returns the trailing message cursor only after every row has been completed.

Misordered calls return
[`SbeGroupCursorError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L20):
[`EntryAlreadyOpen`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L25),
[`EntryNotOpen`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L27),
[`TailExceedsFrame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L29),
or [`Incomplete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L36).
The cursor does not parse an entry schema on its own. The caller must consume
each nested group and variable field in schema order and commit its full byte
length; a wrong tail length changes which bytes the next entry reads.

For a fixed-width group, [`SbeRepeatingGroupIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L553)
is the exact-size iterator returned by
[`SbeRepeatingGroup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L429)::[`entries`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L508).
Each yielded [`SbeGroupEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L520)
is a borrowed fixed block. Use the cursor form only when entry tails make the
next fixed block's offset depend on prior schema decoding.

## Variable-length data

[`SbeVariableDataLength`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L16)
selects [`U8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L18)
or [`U16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L20) for
the encoded length field. `U16` uses the caller-selected byte order.
[`SbeVariableData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L85)::[`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L97)
reads the length and returns a borrowed payload, subject to a caller-provided
maximum length. If the declared value exceeds that maximum, the cursor remains
immediately after the length field and no payload is exposed. The caller may
continue only if protocol-specific recovery logic can establish the next
valid boundary. Truncated length or payload is reported through
[`SbeVariableDataError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L48).
On success, [`length_encoding`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L118),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L123),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L128),
and [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L133)
describe the borrowed field.

## Error handling

[`SbeDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L37)
wraps [`Binary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L39)
[`BinaryDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs#L22)
and reports [`DeclaredLengthTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L41),
[`DeclaredLengthExceedsFrame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L48),
[`HeaderMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L55),
[`BlockLengthBelowMinimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L66),
[`BlockLengthExceedsBody`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L73),
[`GroupLimitExceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L80),
[`GroupLengthOverflow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L91),
and [`ZeroGroupLimit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L98).
These cover truncated or overrun frames, header mismatch, invalid fixed block
lengths, group budget violations, and arithmetic overflow. The enum is
non-exhaustive, so callers should retain a fallback match arm. These errors
describe wire shape and configured bounds; they do not certify that a decoded
message is valid for a venue or safe to apply to a book.

## Copyable message workflow

This example validates the header and extracts a known fixed block. The
`schema_id`, `template_id`, and minimum length below are placeholders that
must come from the actual schema profile.

```rust
use of_adapters::{BinaryByteOrder, SbeMessage};

fn read_fixed_message(bytes: &[u8]) -> Result<&[u8], Box<dyn std::error::Error>> {
    let message = SbeMessage::decode(bytes, BinaryByteOrder::LittleEndian)?;
    message.header().validate(1, 7, 12)?;
    Ok(message.fixed_body()?)
}
```

The helper borrows `bytes`; the returned fixed block cannot outlive that input.
After decoding, the schema-specific layer must interpret its fields and walk
any groups or variable data in the order defined by that schema.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`SbeDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L37)

| Variant field | Meaning |
| --- | --- |
| [`DeclaredLengthTooSmall.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L43) | Length declared by the transport prefix. |
| [`DeclaredLengthTooSmall.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L45) | Minimum number of bytes required for an SBE message. |
| [`DeclaredLengthExceedsFrame.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L50) | Length declared by the transport prefix. |
| [`DeclaredLengthExceedsFrame.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L52) | Bytes available after the prefix. |
| [`BlockLengthBelowMinimum.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L68) | Header-declared fixed block length. |
| [`BlockLengthBelowMinimum.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L70) | Minimum fixed block length required by the profile. |
| [`BlockLengthExceedsBody.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L75) | Header-declared fixed block length. |
| [`BlockLengthExceedsBody.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L77) | Bytes available in the message body. |
| [`GroupLimitExceeded.count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L82) | Number of entries declared by the group. |
| [`GroupLimitExceeded.block_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L84) | Bytes in each entry. |
| [`GroupLimitExceeded.max_total_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L88) | Maximum permitted aggregate entry bytes. |
| [`GroupLengthOverflow.count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L93) | Number of entries declared by the group. |
| [`GroupLengthOverflow.block_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L95) | Bytes in each entry. |
| [`ZeroGroupLimit.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L100) | Name of the invalid limit. |
| [`HeaderMismatch.expected_schema_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L57) | Expected schema identifier. |
| [`HeaderMismatch.actual_schema_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L59) | Received schema identifier. |
| [`HeaderMismatch.expected_template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L61) | Expected template identifier. |
| [`HeaderMismatch.actual_template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L63) | Received template identifier. |
| [`GroupLimitExceeded.max_entries`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L86) | Maximum permitted entries. |

### [`SbeVariableDataError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L48)

| Variant field | Meaning |
| --- | --- |
| [`LengthLimitExceeded.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L54) | Length declared by the wire prefix. |
| [`LengthLimitExceeded.max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs#L56) | Maximum payload bytes permitted by the caller. |

### [`SbeGroupCursorError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L20)

| Variant field | Meaning |
| --- | --- |
| [`TailExceedsFrame.requested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L31) | Bytes the caller attempted to consume. |
| [`TailExceedsFrame.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L33) | Bytes available after the fixed block. |
| [`Incomplete.remaining_entries`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs#L38) | Number of fixed entries that still need to be traversed. |

## See also

- [Binary decoding and stream framing](binary-framing.md)
- [CME market-data protocols](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L1)
- [CME wire decoding](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L1)
- [Market-data adapter contract](market-data-adapter-contract.md)
