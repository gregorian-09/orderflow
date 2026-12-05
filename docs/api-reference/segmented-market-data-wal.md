# Segmented Market-Data WAL

[`SegmentedMarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L204)
is the rotating normalized binary log for long-running market-data capture.
It keeps a global monotonically increasing WAL sequence and a checksum chain
across segment files. The manifest is rebuilt from scanned segment truth on
open; it accelerates operator inspection but is not trusted as the source of
integrity. This API is separate from provider-native
[raw capture](raw-provider-capture.md) and the
[single-file WAL](normalized-market-data-wal.md).

## Configure segment and sync limits

Create [`SegmentedMarketDataWalConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L50)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L60).
Defaults are a soft 256 MiB segment target, an 8 MiB maximum payload, sync on
segment seal, and syncing the atomic manifest before rename. Override those
through [`with_max_segment_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L71),
[`with_max_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L77),
[`with_sync_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L83),
and [`with_sync_manifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L89).
Read settings using [`root()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L95),
[`max_segment_bytes()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L100),
[`max_payload_bytes()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L105),
[`sync_policy()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L110),
and [`sync_manifest()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L115).

[`MarketDataWalSyncPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L36)
selects [`Never`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L38),
[`EveryRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L40),
[`EveryRecords(n)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L42),
or [`OnSegmentSeal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L45).
`Never` relies on the OS page cache until explicit
[`sync_data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L362).
`EveryRecords(0)` is rejected during `open` configuration validation.

## Open, append, and seal

[`SegmentedMarketDataWal::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L219)
validates the config, scans segment files in id order, checks global sequence
and checksum continuity, and fails closed for invalid roots before returning
an append-capable writer. An unsealed final segment is resumed; when the last
segment is sealed, a new active segment is created. Query its
[`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L280),
[`next_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L285),
[`manifest()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L290),
and [`metrics()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L295).

[`append_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L300)
accepts the record kind, provider/event sequence values, timestamps, and a
payload. It rejects a caller-supplied `SegmentSeal` kind, payloads above the
configured maximum, and exhausted sequence space. A record rotates before
append when the active segment would exceed its soft size target after
reserving a seal frame. A single record may exceed the target when the segment
is empty, but cannot exceed the payload cap. Seal explicitly using
[`seal_active_segment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L347);
sealing writes a marker, updates metadata and the manifest, and syncs data when
the policy is `OnSegmentSeal`.

The manifest exposes [`segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L147),
[`next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L149),
and [`previous_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L151).
Its [`MarketDataWalManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L145)
is rebuilt from verified segment contents. Segment ids are typed by
[`MarketDataWalSegmentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L31);
they are local ordering identifiers, not global event sequences.
Each [`MarketDataWalSegmentMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L123)
row contains [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L125),
[`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L127),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L129),
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L131),
[`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L133),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L135),
[`last_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L137),
and [`sealed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L139).
`records` includes the seal marker when present.

## Replay and inspect

[`replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L367)
reads every segment in global order. [`replay_filtered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L375)
applies the inclusive filters described by
[`MarketDataWalReplayFilter`](normalized-market-data-wal.md), while validating
every segment and cross-segment link. On an I/O or integrity failure, it
truncates newly appended entries from the caller's output vector, preserving
the vector's pre-call prefix. It returns the shared
[`MarketDataWalReplayResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L222).

Use [`inspect_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L422)
to inspect an existing root without creating or changing files. Its
[`MarketDataWalSegmentIntegrityReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L157)
contains [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L159),
[`segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L161),
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L163),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L165),
[`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L167),
[`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L169),
[`truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L171),
and [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L173).
Writer metrics contain nested [`wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L181),
[`rotations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L183),
[`seals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L185),
[`manifest_writes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L187),
and [`manifest_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L189).
The enclosing [`SegmentedMarketDataWalMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_segmented.rs#L179)
separates frame counters from rotation, seal, and manifest activity; a
successful record append alone does not prove that a manifest update was
durable.

## Example

```rust
use of_persist::{
    MarketDataWalRecordKind, MarketDataWalReplayFilter, SegmentedMarketDataWal,
    SegmentedMarketDataWalConfig,
};

let root = std::env::temp_dir().join("orderflow-segmented-wal-example");
let config = SegmentedMarketDataWalConfig::new(&root)
    .with_max_segment_bytes(1024 * 1024)
    .with_max_payload_bytes(64 * 1024);
let mut wal = SegmentedMarketDataWal::open(config)?;
let sequence = wal.append_record(
    MarketDataWalRecordKind::TradePrint, 4, 9, 100, 101, b"trade payload",
)?;
let mut records = Vec::new();
let result = wal.replay_filtered(
    MarketDataWalReplayFilter::new()
        .with_sequence_range(Some(sequence), Some(sequence)),
    &mut records,
)?;
assert_eq!(result.records, 1);
# Ok::<(), of_persist::PersistError>(())
```

This is a storage and integrity contract, not a lock service or authenticated
provider chain. Coordinate a single writer per root. Recovery readers should
obtain trusted segment anchors when scanning retained subsets; see
[bounded WAL replay and checkpoints](runtime-native-checkpoints.md).
