# Bounded WAL Replay

[`read_market_data_wal_bounded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L127)
reads a regular, immutable normalized WAL file into a bounded snapshot. It
checksums every frame, including records excluded by the filter, and returns no
partial result on I/O, framing, sequence, anchor, or budget failure. Use this
API when replay must have explicit scan and allocation limits. It does not
create files, repair tails, lock a live writer, or reconstruct runtime state.

## Define a trusted start and budgets

[`MarketDataWalReadAnchor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L15)
describes the expected next WAL sequence and previous frame checksum. Use
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L24) for a
retained segment whose anchor came from a validated manifest. Sequence zero is
invalid. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L42)
is the file-root anchor `(sequence 1, checksum 0)`. Read its components through
[`next_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L34)
and [`previous_checksum()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L38).
Do not infer an anchor from an untrusted first record; that would discard
continuity with the preceding segment.

[`MarketDataWalReadLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L56)
requires three budgets via
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L67):
`scan_bytes` must be 1 through 256 MiB, `records` can be at most 1,048,576,
and `payload_bytes` cannot exceed `scan_bytes`. Zero selected records and zero
copied payload bytes are valid limits. The scan budget includes all bytes read;
record and payload budgets limit selected records materialized in memory.

## Select and read records

Pass the file path, trusted anchor, shared inclusive
[`MarketDataWalReplayFilter`](normalized-market-data-wal.md), and limits to
[`read_market_data_wal_bounded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L127).
It snapshots the file metadata length, rejects files beyond the byte limit,
reads exactly that snapshot, and performs a one-byte growth probe. Every
header, record kind, sequence, previous checksum, payload bound, and checksum
must validate. Payload allocation happens only after frame lengths and filters
are checked.

The result is [`BoundedMarketDataWalRead`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L85).
Borrow decoded records using
[`records()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L93),
transfer their vector with
[`into_records()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L97),
read the verified next segment anchor with
[`next_anchor()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L101),
and inspect total scan work through
[`scanned_bytes()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L105)
and [`scanned_records()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs#L109).
Scanned counts include unmatched frames; returned records include only matches.

If the source can change while reading, coordinate with the writer and use an
immutable durable snapshot or a flush/read barrier. The metadata snapshot plus
growth probe detects growth during the read, but cannot make an arbitrary
concurrently rewritten file coherent.

## Example

```rust
use of_persist::{
    read_market_data_wal_bounded, MarketDataWalReadAnchor, MarketDataWalReadLimits,
    MarketDataWalReplayFilter,
};

let read = read_market_data_wal_bounded(
    "capture.ofmw",
    MarketDataWalReadAnchor::default(),
    MarketDataWalReplayFilter::new(),
    MarketDataWalReadLimits::new(8 * 1024 * 1024, 100_000, 4 * 1024 * 1024)?,
)?;
for record in read.records() {
    println!("WAL sequence {}: {:?}", record.sequence.0, record.kind);
}
# Ok::<(), of_persist::PersistError>(())
```

The example assumes the file is a stable root WAL whose first sequence/checksum
anchor is the default. A retained segment must use its trusted manifest anchor.
The returned records are validated persistence evidence; decode canonical event
payloads with the [normalized event codec](normalized-event-codec.md), then let
[`of_runtime`](runtime-native-checkpoints.md) stage domain reconstruction and
readiness publication.
