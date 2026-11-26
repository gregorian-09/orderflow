# `of_persist_parquet` Reference

> Generated from `crates/of_persist_parquet/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.1.0`<br>
**Description:** Verified Apache Parquet cold export for Orderflow market-data WALs<br>
**Source:** [`crates/of_persist_parquet/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_persist_parquet/src)<br>
**Generated Rustdoc:** [open `of_persist_parquet` Rustdoc](https://docs.rs/of_persist_parquet/0.1.0/of_persist_parquet/)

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
| `type` | `MarketDataParquetResult` | Result type for verified Parquet export operations | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:4`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L4) | `present` |
| `enum` | `MarketDataParquetError` | Verified Parquet export failure | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:9`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L9) | `present` |
| `enum` | `MarketDataParquetCompression` | Compression used for a Parquet export | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:97`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L97) | `present` |
| `struct` | `MarketDataParquetExportConfig` | Configuration for [`MarketDataParquetWriter`] | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:109`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L109) | `present` |
| `fn` | `new` | Creates export configuration rooted at `root` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:119`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L119) | `present` |
| `fn` | `with_compression` | Sets Parquet column compression | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:130`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L130) | `present` |
| `fn` | `with_batch_rows` | Sets the maximum records materialized in one Arrow batch | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L136) | `present` |
| `fn` | `with_row_group_rows` | Sets the maximum rows per Parquet row group | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:142`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L142) | `present` |
| `fn` | `with_sync_on_write` | Sets whether the completed temporary file is synchronized before rename | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:148`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L148) | `present` |
| `fn` | `root` | Returns the cold-export root | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:154`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L154) | `present` |
| `fn` | `compression` | Returns configured compression | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:159`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L159) | `present` |
| `fn` | `batch_rows` | Returns the Arrow batch row bound | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:164`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L164) | `present` |
| `fn` | `row_group_rows` | Returns the Parquet row-group row bound | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:169`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L169) | `present` |
| `fn` | `sync_on_write` | Returns whether completed temporary files are synchronized | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:174`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L174) | `present` |
| `struct` | `MarketDataParquetPartitionKey` | Hive-style cold-export partition identity | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:181`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L181) | `present` |
| `fn` | `new` | Creates a partition key | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:194`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L194) | `present` |
| `struct` | `MarketDataParquetSourceMetadata` | Source provenance repeated in each exported row | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:211`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L211) | `present` |
| `fn` | `new` | Creates source provenance metadata | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:222`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L222) | `present` |
| `struct` | `MarketDataDerivedSnapshotRef` | Optional derived analytics snapshot joined to one WAL sequence | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:237`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L237) | `present` |
| `fn` | `new` | Creates one borrowed derived snapshot row | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:248`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L248) | `present` |
| `struct` | `VerifiedMarketDataParquetExport` | Proof produced only after a Parquet file passes full post-write verification | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:264`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L264) | `present` |
| `fn` | `retention_input` | Creates conservative retention input backed by this verified proof | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:287`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L287) | `present` |
| `struct` | `MarketDataParquetWriter` | Synchronous verified Parquet cold-export writer | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L5) | `present` |
| `fn` | `open` | Opens an export root after validating memory and row-group bounds | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:15`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L15) | `present` |
| `fn` | `config` | Returns export configuration | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L39) | `present` |
| `fn` | `schema` | Returns the stable Arrow schema written by this crate version | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L44) | `present` |
| `fn` | `export_records` | Exports caller-provided decoded WAL records and verifies the result | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:53`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L53) | `present` |
| `fn` | `export_wal` | Replays matching records from a single-file WAL and exports them | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:156`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L156) | `present` |
| `fn` | `export_segmented_wal` | Replays matching records from a segmented WAL and exports them | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:173`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L173) | `present` |
| `fn` | `verify_export` | Reopens and fully verifies a previously produced export proof | [`crates/of_persist_parquet/src/storage/parquet_writer.rs:191`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L191) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `variant` | `MarketDataParquetError` | `Io` | `Io(io::Error)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:11`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L11) |
| `variant` | `MarketDataParquetError` | `Arrow` | `Arrow(arrow_schema::ArrowError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:13`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L13) |
| `variant` | `MarketDataParquetError` | `Parquet` | `Parquet(ParquetError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:15`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L15) |
| `variant` | `MarketDataParquetError` | `Persist` | `Persist(of_persist::PersistError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:17`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L17) |
| `variant` | `MarketDataParquetError` | `Normalized` | `Normalized(NormalizedMarketDataCodecError)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:19`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L19) |
| `variant` | `MarketDataParquetError` | `InvalidConfig` | `InvalidConfig(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L21) |
| `variant` | `MarketDataParquetError` | `InvalidMetadata` | `InvalidMetadata(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L23) |
| `variant` | `MarketDataParquetError` | `InvalidDerivedSnapshots` | `InvalidDerivedSnapshots(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L25) |
| `variant` | `MarketDataParquetError` | `Verification` | `Verification(String)` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L27) |
| `variant` | `MarketDataParquetCompression` | `Uncompressed` | `Uncompressed` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:99`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L99) |
| `variant` | `MarketDataParquetCompression` | `Snappy` | `Snappy` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:101`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L101) |
| `variant` | `MarketDataParquetCompression` | `Zstd` | `Zstd` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L104) |
| `field` | `MarketDataParquetPartitionKey` | `date` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:183`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L183) |
| `field` | `MarketDataParquetPartitionKey` | `venue` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:185`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L185) |
| `field` | `MarketDataParquetPartitionKey` | `symbol` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:187`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L187) |
| `field` | `MarketDataParquetPartitionKey` | `stream` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:189`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L189) |
| `field` | `MarketDataParquetSourceMetadata` | `source_id` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:213`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L213) |
| `field` | `MarketDataParquetSourceMetadata` | `adapter_id` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:215`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L215) |
| `field` | `MarketDataParquetSourceMetadata` | `session_id` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:217`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L217) |
| `field` | `MarketDataDerivedSnapshotRef` | `wal_sequence` | `: MarketDataWalSequence` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:239`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L239) |
| `field` | `MarketDataDerivedSnapshotRef` | `schema_id` | `: u32` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:241`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L241) |
| `field` | `MarketDataDerivedSnapshotRef` | `payload` | `: &'a [u8]` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:243`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L243) |
| `field` | `VerifiedMarketDataParquetExport` | `partition` | `: MarketDataColdExportPartition` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:266`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L266) |
| `field` | `VerifiedMarketDataParquetExport` | `partition_date` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:268`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L268) |
| `field` | `VerifiedMarketDataParquetExport` | `schema_version` | `: u16` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:270`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L270) |
| `field` | `VerifiedMarketDataParquetExport` | `sha256_hex` | `: String` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:272`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L272) |
| `field` | `VerifiedMarketDataParquetExport` | `row_groups` | `: u64` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:274`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L274) |
| `field` | `VerifiedMarketDataParquetExport` | `quality_flagged_records` | `: u64` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:276`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L276) |
| `field` | `VerifiedMarketDataParquetExport` | `derived_snapshot_records` | `: u64` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:278`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L278) |
| `field` | `VerifiedMarketDataParquetExport` | `source` | `: MarketDataParquetSourceMetadata` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:280`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L280) |
| `field` | `VerifiedMarketDataParquetExport` | `verified` | `: bool` | [`crates/of_persist_parquet/src/contracts/parquet_types.rs:282`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L282) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
