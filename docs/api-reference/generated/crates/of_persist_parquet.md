# `of_persist_parquet` Reference

> Generated from `crates/of_persist_parquet/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.2.0`<br>
**Description:** Verified Apache Parquet cold export for Orderflow market-data WALs<br>
**Source:** [`crates/of_persist_parquet/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_persist_parquet/src)<br>
**Generated Rustdoc:** [open `of_persist_parquet` Rustdoc](https://docs.rs/of_persist_parquet/0.2.0/of_persist_parquet/)

This page is the crate-level index. The source links and generated
Rustdoc are authoritative for exact signatures, conditional compilation,
multiline declarations, and implementation-specific detail.

## Features

- No crate-defined features.

## Local Dependencies

- [`of_core`](./of_core.md)
- [`of_persist`](./of_persist.md)

## Public Declaration Index

| Kind | Name | Summary | Source | Docs marker |
| --- | --- | --- | --- | --- |
| `type` | `MarketDataParquetResult` | Result type for verified Parquet export operations | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L16) | `present` |
| `enum` | `MarketDataParquetError` | Verified Parquet export failure | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L21) | `present` |
| `enum` | `MarketDataParquetCompression` | Compression used for a Parquet export | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:109`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L109) | `present` |
| `struct` | `MarketDataParquetExportConfig` | Configuration for [`MarketDataParquetWriter`] | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:121`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L121) | `present` |
| `fn` | `new` | Creates export configuration rooted at `root` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:131`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L131) | `present` |
| `fn` | `with_compression` | Sets Parquet column compression | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:142`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L142) | `present` |
| `fn` | `with_batch_rows` | Sets the maximum records materialized in one Arrow batch | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:148`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L148) | `present` |
| `fn` | `with_row_group_rows` | Sets the maximum rows per Parquet row group | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:154`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L154) | `present` |
| `fn` | `with_sync_on_write` | Sets whether the completed temporary file is synchronized before rename | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:160`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L160) | `present` |
| `fn` | `root` | Returns the cold-export root | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:166`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L166) | `present` |
| `fn` | `compression` | Returns configured compression | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:171`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L171) | `present` |
| `fn` | `batch_rows` | Returns the Arrow batch row bound | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:176`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L176) | `present` |
| `fn` | `row_group_rows` | Returns the Parquet row-group row bound | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:181`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L181) | `present` |
| `fn` | `sync_on_write` | Returns whether completed temporary files are synchronized | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:186`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L186) | `present` |
| `struct` | `MarketDataParquetPartitionKey` | Hive-style cold-export partition identity | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:193`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L193) | `present` |
| `fn` | `new` | Creates a partition key | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:206`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L206) | `present` |
| `struct` | `MarketDataParquetSourceMetadata` | Source provenance repeated in each exported row | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:223`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L223) | `present` |
| `fn` | `new` | Creates source provenance metadata | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:234`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L234) | `present` |
| `struct` | `MarketDataDerivedSnapshotRef` | Optional derived analytics snapshot joined to one WAL sequence | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:249`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L249) | `present` |
| `fn` | `new` | Creates one borrowed derived snapshot row | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:260`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L260) | `present` |
| `struct` | `VerifiedMarketDataParquetExport` | Proof produced only after a Parquet file passes full post-write verification | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:276`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L276) | `present` |
| `fn` | `retention_input` | Creates conservative retention input backed by this verified proof | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:299`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L299) | `present` |
| `struct` | `MarketDataParquetWriter` | Synchronous verified Parquet cold-export writer | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:15`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L15) | `present` |
| `fn` | `open` | Opens an export root after validating memory and row-group bounds | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L25) | `present` |
| `fn` | `config` | Returns export configuration | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:49`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L49) | `present` |
| `fn` | `schema` | Returns the stable Arrow schema written by this crate version | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:54`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L54) | `present` |
| `fn` | `export_records` | Exports caller-provided decoded WAL records and verifies the result | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:63`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L63) | `present` |
| `fn` | `export_wal` | Replays matching records from a single-file WAL and exports them | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:166`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L166) | `present` |
| `fn` | `export_segmented_wal` | Replays matching records from a segmented WAL and exports them | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:183`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L183) | `present` |
| `fn` | `verify_export` | Reopens and fully verifies a previously produced export proof | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:201`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L201) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `variant` | `MarketDataParquetError` | `Io` | `Io(io::Error)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L23) |
| `variant` | `MarketDataParquetError` | `Arrow` | `Arrow(arrow_schema::ArrowError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L25) |
| `variant` | `MarketDataParquetError` | `Parquet` | `Parquet(ParquetError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L27) |
| `variant` | `MarketDataParquetError` | `Persist` | `Persist(of_persist::PersistError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:29`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L29) |
| `variant` | `MarketDataParquetError` | `Normalized` | `Normalized(NormalizedMarketDataCodecError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L31) |
| `variant` | `MarketDataParquetError` | `InvalidConfig` | `InvalidConfig(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:33`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L33) |
| `variant` | `MarketDataParquetError` | `InvalidMetadata` | `InvalidMetadata(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:35`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L35) |
| `variant` | `MarketDataParquetError` | `InvalidDerivedSnapshots` | `InvalidDerivedSnapshots(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L37) |
| `variant` | `MarketDataParquetError` | `Verification` | `Verification(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L39) |
| `variant` | `MarketDataParquetCompression` | `Uncompressed` | `Uncompressed` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:111`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L111) |
| `variant` | `MarketDataParquetCompression` | `Snappy` | `Snappy` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:113`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L113) |
| `variant` | `MarketDataParquetCompression` | `Zstd` | `Zstd` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L116) |
| `field` | `MarketDataParquetPartitionKey` | `date` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:195`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L195) |
| `field` | `MarketDataParquetPartitionKey` | `venue` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:197`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L197) |
| `field` | `MarketDataParquetPartitionKey` | `symbol` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:199`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L199) |
| `field` | `MarketDataParquetPartitionKey` | `stream` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:201`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L201) |
| `field` | `MarketDataParquetSourceMetadata` | `source_id` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:225`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L225) |
| `field` | `MarketDataParquetSourceMetadata` | `adapter_id` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:227`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L227) |
| `field` | `MarketDataParquetSourceMetadata` | `session_id` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:229`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L229) |
| `field` | `MarketDataDerivedSnapshotRef` | `wal_sequence` | `: MarketDataWalSequence` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:251`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L251) |
| `field` | `MarketDataDerivedSnapshotRef` | `schema_id` | `: u32` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:253`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L253) |
| `field` | `MarketDataDerivedSnapshotRef` | `payload` | `: &'a [u8]` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:255`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L255) |
| `field` | `VerifiedMarketDataParquetExport` | `partition` | `: MarketDataColdExportPartition` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:278`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L278) |
| `field` | `VerifiedMarketDataParquetExport` | `partition_date` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:280`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L280) |
| `field` | `VerifiedMarketDataParquetExport` | `schema_version` | `: u16` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:282`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L282) |
| `field` | `VerifiedMarketDataParquetExport` | `sha256_hex` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:284`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L284) |
| `field` | `VerifiedMarketDataParquetExport` | `row_groups` | `: u64` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:286`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L286) |
| `field` | `VerifiedMarketDataParquetExport` | `quality_flagged_records` | `: u64` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:288`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L288) |
| `field` | `VerifiedMarketDataParquetExport` | `derived_snapshot_records` | `: u64` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:290`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L290) |
| `field` | `VerifiedMarketDataParquetExport` | `source` | `: MarketDataParquetSourceMetadata` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L292) |
| `field` | `VerifiedMarketDataParquetExport` | `verified` | `: bool` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:294`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L294) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
