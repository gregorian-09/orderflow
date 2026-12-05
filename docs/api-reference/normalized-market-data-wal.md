# Normalized Market-Data WAL

[`MarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L14) stores
normalized market-data records in one append-only binary file. Each frame carries
a WAL sequence, provider and normalized event sequence, exchange and receive
timestamps, a record kind, payload bytes, a checksum, and a link to the previous
frame checksum. Use it when JSONL readability is less important than compact
framing and integrity-checked replay. The
[segmented WAL](segmented-market-data-wal.md) adds bounded segment rotation and
cross-file integrity chaining.

## Open and append

[`MarketDataWalConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L141)
sets a path with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L148).
Sync each append with
[`with_sync_on_write`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L156);
the default is `false`. Inspect the selected path with
[`path()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L162) and the sync
choice with [`sync_on_write()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L167).

[`MarketDataWal::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L28)
creates parent directories and the file if needed, scans all existing bytes,
and fails closed if integrity validation fails. Appends through
[`append_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L76) receive the
next [`MarketDataWalSequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L44)
from [`next_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L66).
`provider_sequence`, `event_sequence`, and both timestamps may be zero when
unknown; the payload is caller-defined bytes associated with the selected
[`MarketDataWalRecordKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L55).
The kind variants describe book/trade data and control records, including
[`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L57),
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L59),
[`GapMarker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L63),
[`SegmentSeal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L65),
[`QualityFlag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L69),
[`AdapterHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L71),
[`CheckpointMarker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L77), and
[`RawProviderMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L79).

The writer rejects sequence exhaustion before writing. Frame encoding rejects
payloads larger than the format's `u32` length. On `write_all` failure, the
underlying file may already contain a partial frame; a sync failure can happen
after the complete frame has been written. In either case treat the writer as
degraded and re-open only after inspection. Successful appends update
[`MarketDataWalMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L32),
available through [`metrics()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L71).
The counters [`records_written`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L34),
[`bytes_written`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L36),
[`sync_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L38),
[`write_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L40), and
[`sync_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L42) are
saturating process-lifetime counters for this writer instance; reopening starts
them from zero.

## Replay and inspect

[`replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L128) appends all decoded
records to the caller's existing vector. [`replay_filtered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L136)
applies a [`MarketDataWalReplayFilter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L236)
while scanning every record for integrity. Bounds are inclusive. Build a filter
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L263) and chain
[`with_sequence_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L280),
[`with_provider_sequence_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L291),
[`with_event_sequence_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L302),
[`with_exchange_time_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L313),
[`with_receive_time_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L324),
and [`with_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L335). Its
public fields expose these same ranges directly:
[`from_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L238),
[`to_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L240),
[`from_provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L242),
[`to_provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L244),
[`from_event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L246),
[`to_event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L248),
[`from_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L250),
[`to_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L252),
[`from_ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L254),
[`to_ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L256), and
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L258).

Each decoded [`MarketDataWalRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L175)
exposes [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L177),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L179),
[`provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L181),
[`event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L183),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L185),
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L187), and
[`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L189). Its constructor
[`MarketDataWalRecord::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L198)
is for constructing decoded/export values; it does not append or establish
checksum linkage.

Both replay methods return
[`MarketDataWalReplayResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L222):
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L224),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L226),
[`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L228), and
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L230). The
result counts records matching the filter, while `bytes` measures the scanned
WAL. Inspect without materializing payloads using
[`inspect_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L145), which
returns [`MarketDataWalIntegrityReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L12):
[`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L14),
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L16),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L18),
[`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L20),
[`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L22),
[`truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L24), and
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L26).

## Example

```rust
use of_persist::{
    MarketDataWal, MarketDataWalConfig, MarketDataWalRecordKind,
    MarketDataWalReplayFilter, MarketDataWalSequence,
};

let path = std::env::temp_dir().join("orderflow-example.ofmw");
let mut wal = MarketDataWal::open(
    MarketDataWalConfig::new(&path).with_sync_on_write(true),
)?;
let sequence = wal.append_record(
    MarketDataWalRecordKind::TradePrint,
    81, 7, 1_000, 1_003, b"application-defined trade payload",
)?;
let mut records = Vec::new();
let result = wal.replay_filtered(
    MarketDataWalReplayFilter::new().with_sequence_range(Some(sequence), Some(sequence)),
    &mut records,
)?;
assert_eq!(result.records, 1);
assert_eq!(records[0].sequence, MarketDataWalSequence(1));
# Ok::<(), of_persist::PersistError>(())
```

## Limits and related references

This API provides a single writer object, not cross-process file locking or an
authenticated chain. Coordinate writers to a given path. The reader detects
corruption and incomplete frames but does not recover or truncate them. For
bounded reads that cap scan bytes, selected records, and payload allocation,
see [bounded WAL replay and checkpoints](runtime-native-checkpoints.md). For
rotating storage and an atomic manifest, see
[segmented market-data WAL](segmented-market-data-wal.md). The
[JSONL store](rolling-jsonl-store.md) offers a simpler human-readable format.
