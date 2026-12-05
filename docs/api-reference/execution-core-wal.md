# Execution Core WAL Frames

[`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs#L1) defines a
small binary record contract for execution journals. It encodes and validates
one ordered event at a time; OMS state transitions, durable file rotation, and
recovery policy belong to higher layers. Use this API when implementing a WAL
writer or replay bridge that must agree on frame bytes and integrity checks.

## Frame identity and header

The format is identified by
[`EXECUTION_WAL_MAGIC`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L18),
[`EXECUTION_WAL_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L20),
and [`EXECUTION_WAL_HEADER_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L22).
The maximum payload is
[`EXECUTION_WAL_MAX_PAYLOAD_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L24).
Segmented writers identify a segment with [`WalSegmentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L323); the identifier is metadata for a segment boundary and does not itself rotate or persist a file.
The header carries a [`WalRecordKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L329)
and monotonically ordered [`WalSequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L311)
alongside payload length, timestamp, optional routing hashes, a previous-record
checksum link, and both checksums. Record kinds distinguish
[`CommandSubmit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L331),
[`CommandCancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L333),
[`CommandAmend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L335),
[`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L337),
[`RiskReject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L339),
[`RecoveryEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L341),
[`CheckpointMarker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L343),
and [`SegmentSeal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L345).

The fixed-capacity event-text field is sized by [`EXECUTION_TEXT_CAP`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L16). Text exceeding that capacity cannot be represented by the corresponding execution record contract; callers should apply an explicit truncation or rejection policy before encoding.

Writers that own durability timing can use
[`WalSyncPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L21):
[`Never`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L23),
[`EveryRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L25),
[`EveryNRecords`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L27),
[`EveryDurationNs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L29),
[`Manual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L31),
or [`OnRiskBoundary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L33).
This type expresses policy only; the codec itself never opens a file or calls
`sync_data`.

[`WalRecordHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L39)
exposes [`version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L41),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L43),
[`flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L45),
[`payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L47),
[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L49),
[`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L51),
[`route_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L53),
[`account_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L55),
[`symbol_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L57),
[`previous_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L59),
[`payload_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L61),
and [`header_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L63).
Construct a valid initial header with
[`WalRecordHeader::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L73).
It rejects payloads above the format bound. Builder methods
[`with_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L104),
[`with_hashes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L111),
and [`with_previous_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L120)
refresh the header checksum whenever covered header data changes.

## Borrowed record encoding and decoding

[`WalRecordView<'a>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L167)
borrows payload bytes and stores a copied header. Its
[`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L169)
identifies the record; [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L171)
remains borrowed from caller storage. Build with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L181)
or validate existing header/payload pairs with
[`from_header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L199).
[`encoded_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L214)
returns header plus payload length.

[`encode_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L224)
writes one complete frame into caller-provided bytes and returns the bytes
written. If the destination is too short, it returns
[`ExecutionWalError::BufferTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L188)
without writing a partial frame. [`append_to`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L238)
extends a `Vec<u8>`. [`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L251)
validates one frame and returns the borrowed record plus consumed byte count;
the caller can use that count to continue at the next frame.

## Sequential replay

[`WalReplayCursor<'a>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L276)
borrows the complete encoded input. [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L285)
starts at byte offset zero and enables contiguous-sequence validation by
default. [`with_strict_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L295)
can disable that check for formats where gaps are expected;
[`offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L301)
and [`remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L306)
expose cursor progress. [`next_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L317)
returns `Ok(None)` at end of input. In strict mode, repeated/backward values
return [`SequenceRegression`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L242)
and skipped values return
[`SequenceGap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L249).
The iterator implementation yields each decoded record or error once; after a
decode error it moves the cursor to end, so callers should not retry the same
cursor on unchanged bytes.

[`execution_wal_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L430)
is the canonical checksum helper used for execution-WAL record verification.
Consumers should use the record encoder/decoder and replay cursor for ordinary
processing; the helper exists for deterministic validation and tooling and does
not provide cryptographic authenticity.

## Error interpretation

[`ExecutionWalError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L186)
is non-exhaustive. It distinguishes output capacity and payload limits, bad
magic/version/header length, unknown record kind, header or payload checksum
mismatch, truncation, and strict-sequence regression/gap. A
[`ChecksumMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L226)
identifies the failing [`WalChecksumField`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L176)
as [`Header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L178)
or [`Payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L180).
Treat any frame error as invalid input; the codec does not repair bytes or
advance durable journal state.

```rust
use of_execution_core::{WalRecordKind, WalRecordView, WalReplayCursor, WalSequence};

let record = WalRecordView::new(
    WalRecordKind::OrderSubmitted,
    WalSequence(1),
    42,
    b"order payload",
)?;
let mut bytes = vec![0; record.encoded_len()];
record.encode_into(&mut bytes)?;

let mut replay = WalReplayCursor::new(&bytes);
let decoded = replay.next_record()?.expect("one encoded record");
assert_eq!(decoded.payload, b"order payload");
# Ok::<(), of_execution_core::ExecutionWalError>(())
```

For file-backed journal policies, segment rotation, checkpoints, and OMS
recovery, see [execution engine and routes](execution-engine-and-routes.md),
[execution operations](execution-operations.md), and
[execution persistence](execution-ledger-and-drop-copy.md).

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`WalIntegrityReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L364)

| Field | Meaning |
| --- | --- |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L366) | Number of valid records decoded before the first fatal frame error. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L368) | Number of bytes consumed by valid records. |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L370) | First decoded WAL sequence. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L372) | Last decoded WAL sequence. |
| [`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L374) | Number of checksum mismatches encountered. |
| [`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L376) | Number of strict sequence gaps or regressions encountered. |
| [`truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L378) | True when the input ended with a partial frame. |
| [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L380) | True when all provided bytes decoded cleanly. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`ExecutionCoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L139)

| Variant field | Meaning |
| --- | --- |
| [`IdentifierTooLong.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L143) | Configured capacity in bytes. |
| [`IdentifierTooLong.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L145) | Actual input length in bytes. |

### [`ExecutionWalError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L186)

| Variant field | Meaning |
| --- | --- |
| [`BufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L190) | Required byte count. |
| [`BufferTooSmall.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L192) | Provided byte count. |
| [`PayloadTooLarge.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L197) | Maximum supported payload bytes. |
| [`PayloadTooLarge.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L199) | Actual payload bytes. |
| [`InvalidMagic.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L204) | Magic value found in the frame. |
| [`UnsupportedVersion.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L209) | Expected version. |
| [`UnsupportedVersion.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L211) | Actual version. |
| [`InvalidHeaderLength.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L216) | Expected header length. |
| [`InvalidHeaderLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L218) | Actual header length. |
| [`UnknownRecordKind.raw`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L223) | Raw record-kind value. |
| [`ChecksumMismatch.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L228) | Field that failed validation. |
| [`ChecksumMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L230) | Checksum stored in the frame. |
| [`ChecksumMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L232) | Checksum calculated from bytes. |
| [`TruncatedFrame.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L237) | Required bytes to decode the frame. |
| [`TruncatedFrame.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L239) | Available bytes. |
| [`SequenceRegression.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L244) | Previous accepted sequence. |
| [`SequenceRegression.next`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L246) | Next decoded sequence. |
| [`SequenceGap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L251) | Expected sequence. |
| [`SequenceGap.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L253) | Actual decoded sequence. |
