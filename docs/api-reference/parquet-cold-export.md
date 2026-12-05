# Parquet Cold Export

[`of_persist_parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/lib.rs#L1) converts
validated normalized WAL records into bounded Arrow batches and Parquet files.
It is an opt-in maintenance/research path. Export methods are synchronous and
must not run on a market-data or execution hot path. This crate reads
`of_persist` records; it does not own the live WAL, change retention policy,
or reconstruct runtime state.

Fallible operations use [`MarketDataParquetResult<T>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L16),
an alias for `Result<T, MarketDataParquetError>`. The concrete error enum
distinguishes invalid input and export failures; callers should preserve the
error category for diagnostics and must not infer successful publication from
a partially completed write.

## Configure export

Create [`MarketDataParquetExportConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L121)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L131).
Defaults are Zstandard compression, 32,768 rows per Arrow batch, 131,072 rows
per Parquet row group, and syncing the completed temporary file before
publication. Configure with
[`with_compression`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L142),
[`with_batch_rows`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L148),
[`with_row_group_rows`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L154),
and [`with_sync_on_write`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L160).
Read options through [`root()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L166),
[`compression()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L171),
[`batch_rows()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L176),
[`row_group_rows()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L181),
and [`sync_on_write()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L186).
[`MarketDataParquetCompression`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L109)
offers [`Uncompressed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L111),
[`Snappy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L113),
and [`Zstd`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L116).

[`MarketDataParquetWriter::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L25)
requires positive batch and row-group sizes, and `batch_rows <= row_group_rows`.
The writer exposes its config and stable Arrow schema through
[`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L49)
and [`schema()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L54).

## Specify partition, source, and optional derived rows

[`MarketDataParquetPartitionKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L193)
groups rows by caller-selected [`date`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L195),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L197),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L199),
and [`stream`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L201).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L206).
The date must be ISO `YYYY-MM-DD`; the host chooses UTC/session-day policy.
Partition components are validated against traversal and filesystem hazards.

[`MarketDataParquetSourceMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L223)
records [`source_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L225),
[`adapter_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L227),
and [`session_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L229)
on every row; build it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L234).
These are provenance labels, not credentials or cryptographic identity proofs.

An optional [`MarketDataDerivedSnapshotRef`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L249)
joins caller-defined snapshot bytes to a WAL sequence. Its fields are
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L251),
[`schema_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L253),
and [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L255),
set by [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L260).
Snapshots must be strictly ordered and match exported sequence records; their
schema IDs and bytes are owned by the calling application.

## Export and verify

[`export_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L63)
exports already-decoded WAL records. [`export_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L166)
and [`export_segmented_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L183)
replay matching records from their source before export. All three validate
partition/source metadata, strictly decode normalized event records, build a
Hive-style `date=/venue=/symbol=/stream=` hierarchy, and refuse to overwrite
an existing final or temporary file. The selected WAL records are materialized
before writing; batch size bounds each Arrow batch, but does not cap total
memory used by the replay bridge. For very large exports, select and process
sealed sequence ranges in separate calls.

The writer emits schema version 1. It writes to a temporary path, closes the
Parquet writer, optionally syncs, publishes with a same-directory no-clobber
link, hashes the complete file, then reopens and verifies schema, rows,
sequence range, row groups, quality and derived counts, and checksum before
returning a [`VerifiedMarketDataParquetExport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L276).
If post-write verification fails, the new file is removed. The proof fields
are [`partition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L278),
[`partition_date`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L280),
[`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L282),
[`sha256_hex`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L284),
[`row_groups`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L286),
[`quality_flagged_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L288),
[`derived_snapshot_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L290),
[`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L292),
and [`verified`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L294).
Recheck a proof later using
[`verify_export`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L201).

Only this proof type exposes
[`retention_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L299),
which sets `cold_export_verified` for the market-data retention planner. A
verified local file does not by itself prove a remote copy exists or that hot
WAL data can be deleted safely; the host must verify its storage policy,
checkpoint dependencies, and incident-retention requirements.

## Example

```rust
use of_persist::{MarketDataWal, MarketDataWalConfig, MarketDataWalReplayFilter};
use of_persist_parquet::{
    MarketDataParquetExportConfig, MarketDataParquetPartitionKey,
    MarketDataParquetSourceMetadata, MarketDataParquetWriter,
};

let wal = MarketDataWal::open(MarketDataWalConfig::new("data/session.ofmw"))?;
let writer = MarketDataParquetWriter::open(
    MarketDataParquetExportConfig::new("data/cold")
        .with_batch_rows(16_384)
        .with_row_group_rows(65_536),
)?;
let key = MarketDataParquetPartitionKey::new(
    "2026-12-02", "CME", "ES", "market-data",
);
let source = MarketDataParquetSourceMetadata::new(
    "feed-a", "adapter-profile-v1", "session-20261202",
);
let proof = writer.export_wal(
    &key, &source, &wal, MarketDataWalReplayFilter::new(), &[],
)?;
assert!(proof.verified);
# Ok::<(), of_persist_parquet::MarketDataParquetError>(())
```

[`MarketDataParquetError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L21)
is non-exhaustive and distinguishes filesystem, Arrow, Parquet, persistence,
normalized payload, configuration, metadata, derived-snapshot, and verification
failures. Export is synchronous; schedule it on a maintenance worker. See
[normalized WAL replay](normalized-market-data-wal.md),
[normalized event decoding](normalized-event-codec.md), and
[retention decisions](market-data-retention-and-export.md).
