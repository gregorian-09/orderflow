# `of_persist_parquet`

[![Crates.io](https://img.shields.io/crates/v/of_persist_parquet.svg)](https://crates.io/crates/of_persist_parquet)
[![Docs.rs](https://docs.rs/of_persist_parquet/badge.svg)](https://docs.rs/of_persist_parquet)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

[`of_persist_parquet`](Cargo.toml#L2) is the opt-in columnar cold-storage companion to
[`of_persist`](../of_persist/README.md). It exports validated normalized
market-data WAL records to Apache Parquet without adding Arrow, compression,
or hashing dependencies to the hot persistence crate. See the
[0.6.0 release notes](../../RELEASE_NOTES.md) for the coordinated release
scope and candidate package version.

The crate is intentionally a control-plane and research path. Do not call an
export method from an adapter polling or execution hot thread.

## Guarantees

- Hive-style `date/venue/symbol/stream` partition directories.
- Stable schema version `1` with sequence, timestamp, quality, source, payload,
  and optional derived-snapshot columns.
- Configurable bounded record-batch and row-group sizes.
- Snappy, Zstandard, or uncompressed output.
- Temporary-file write followed by atomic, no-clobber same-directory hard-link
  publication.
- Optional file synchronization before publication.
- Full post-write reopen, schema, row-count, sequence-range, and SHA-256
  verification before a retention proof is returned.
- Quality flags are decoded from versioned normalized `OFNE` records; malformed
  normalized payloads fail export instead of being silently downgraded.
- Existing `of_persist` JSONL, WAL, checkpoint, and retention APIs are unchanged.

## Public API Meaning

[`MarketDataParquetExportConfig`](src/contracts/parquet_types.rs#L121) controls a bounded control-plane export,
including compression, batch size, row-group size, synchronization, and
publication behavior. [`MarketDataParquetPartitionKey`](src/contracts/parquet_types.rs#L193) identifies the dataset
partition; the writer validates its date, venue, symbol, and stream components
before creating an export.
[`MarketDataParquetSourceMetadata`](src/contracts/parquet_types.rs#L223) records provenance so a cold file can be
audited without guessing which adapter or session produced it.

[`MarketDataParquetWriter`](src/storage/parquet_writer.rs#L15) consumes selected normalized records from
[`of_persist`](../of_persist/README.md); it does not own a live WAL or alter the hot persistence API.
[`VerifiedMarketDataParquetExport`](src/contracts/parquet_types.rs#L276) is returned only after reopen, schema,
sequence, row-count, and checksum verification. Its retention input is the
proof-bearing handoff that allows a host to consider deleting dependent hot
data. Compression and Parquet operations are synchronous and must run on a
maintenance worker, never on a feed or execution hot thread.

## Release Scope

The `0.2.0` candidate updates this companion for the `of_persist 0.6.0` record
model. It adds filtered replay from segmented WALs alongside the single-file
path, supports quality flags and optional derived analytics rows, and returns
verification evidence for downstream retention decisions. The Parquet schema
remains version `1`; this is a crate release update, not a schema migration.
See the [release notes](../../RELEASE_NOTES.md) for the coordinated package
matrix.

## Quick Start

```rust
fn export_daily_partition() -> Result<(), Box<dyn std::error::Error>> {
    use of_persist::{MarketDataWal, MarketDataWalConfig, MarketDataWalReplayFilter};
    use of_persist_parquet::{
        MarketDataParquetCompression, MarketDataParquetExportConfig,
        MarketDataParquetPartitionKey, MarketDataParquetSourceMetadata,
        MarketDataParquetWriter,
    };

    let wal = MarketDataWal::open(MarketDataWalConfig::new("data/normalized.ofmw"))?;
    let writer = MarketDataParquetWriter::open(
        MarketDataParquetExportConfig::new("data/cold")
            .with_compression(MarketDataParquetCompression::Zstd)
            .with_batch_rows(32_768)
            .with_row_group_rows(131_072),
    )?;
    let key = MarketDataParquetPartitionKey::new(
        "2026-08-12", "CME", "ESM6", "market-data",
    );
    let source = MarketDataParquetSourceMetadata::new(
        "cqg-primary", "cqg-webapi", "session-20260812",
    );
    let proof = writer.export_wal(
        &key,
        &source,
        &wal,
        MarketDataWalReplayFilter::new(),
        &[],
    )?;
    assert!(proof.verified);
    let retention = proof.retention_input(0, 256 * 1024 * 1024);
    assert!(retention.cold_export_verified);
    Ok(())
}
```

The WAL must already exist and contain valid normalized records. The host
selects the partition date from its UTC or exchange-session calendar; the
exporter does not infer trading sessions. The returned proof can be persisted
alongside the WAL manifest for later retention review.

## Exporting A Selected Record Set

Use [`MarketDataParquetWriter::export_records`](src/storage/parquet_writer.rs#L63)
when the application already owns an ordered, validated record slice. Derived
snapshots are optional; when present, their WAL sequences must be strictly
increasing and match records being exported. The payload and schema id belong
to the application and are stored as opaque bytes.

```rust
fn export_selected_records(
    writer: &of_persist_parquet::MarketDataParquetWriter,
    key: &of_persist_parquet::MarketDataParquetPartitionKey,
    source: &of_persist_parquet::MarketDataParquetSourceMetadata,
    records: &[of_persist::MarketDataWalRecord],
) -> Result<(), Box<dyn std::error::Error>> {
    use of_persist::MarketDataWalSequence;
    use of_persist_parquet::MarketDataDerivedSnapshotRef;

    // Use a real event sequence and your application's versioned encoding here.
    let snapshots = [MarketDataDerivedSnapshotRef::new(
        MarketDataWalSequence(42),
        3,
        b"application-defined analytics snapshot",
    )];
    let proof = writer.export_records(key, source, records, &snapshots)?;
    println!("{} {}", proof.sha256_hex, proof.partition.path.display());
    Ok(())
}
```

Sequence `42` is illustrative. Production code must choose a sequence present
in `records` and use a versioned encoding for its snapshot payload. An absent,
unordered, duplicate, or out-of-range snapshot causes
[`MarketDataParquetError::InvalidDerivedSnapshots`](src/contracts/parquet_types.rs#L37)
and prevents publication.

## Partition And Schema Contract

The caller supplies an ISO `YYYY-MM-DD` partition date. This avoids making UTC
session-boundary assumptions inside the library. Components reject empty
values, path separators, traversal markers, control characters, and reserved
temporary suffixes.

Schema version `1` contains:

| Column | Arrow type | Meaning |
|---|---|---|
| `schema_version` | `UInt16` | Export schema version |
| `partition_date` | `Utf8` | Caller-selected UTC/session date |
| `venue`, `symbol`, `stream` | `Utf8` | Partition identity |
| `source_id`, `adapter_id`, `session_id` | `Utf8` | Capture provenance |
| `record_kind`, `record_kind_name` | `UInt16`, `Utf8` | Stable WAL kind |
| `wal_sequence` | `UInt64` | Global persisted sequence |
| `provider_sequence`, `event_sequence` | `UInt64` | Source/canonical sequences |
| `ts_exchange_ns`, `ts_recv_ns` | `UInt64` | Exchange and receive times |
| `quality_flags` | `UInt32` | Effective live quality flags |
| `payload` | `Binary` | Original decoded WAL payload |
| `payload_checksum` | `UInt32` | Per-payload FNV-1a checksum |
| `derived_schema_id` | nullable `UInt32` | Optional derived snapshot schema |
| `derived_payload` | nullable `Binary` | Optional derived snapshot bytes |

Derived snapshots must be strictly ordered by WAL sequence and are joined in a
single linear pass. Callers choose their serialization and schema id; this
crate does not couple cold export to one analytics snapshot version.

## Verification And Retention

[`MarketDataParquetWriter::export_records`](src/storage/parquet_writer.rs#L63),
[`MarketDataParquetWriter::export_wal`](src/storage/parquet_writer.rs#L166), and
[`MarketDataParquetWriter::export_segmented_wal`](src/storage/parquet_writer.rs#L183)
return [`VerifiedMarketDataParquetExport`](src/contracts/parquet_types.rs#L276)
only after reopening the final file and
validating the exact schema, row count, first/last sequence, Parquet metadata,
and SHA-256 digest. [`MarketDataParquetWriter::verify_export`](src/storage/parquet_writer.rs#L201)
can revalidate a proof later.

[`VerifiedMarketDataParquetExport::retention_input`](src/contracts/parquet_types.rs#L299)
creates an [`of_persist::MarketDataRetentionInput`](../of_persist/src/storage/retention.rs#L361)
with `cold_export_verified = true`.
Only a verified proof has this method, preventing an unverified manifest from
accidentally authorizing hot-WAL deletion.

```rust
fn consider_hot_wal_retention(
    proof: &of_persist_parquet::VerifiedMarketDataParquetExport,
    policy: of_persist::MarketDataRetentionPolicy,
    now_ns: u64,
    hot_bytes: u64,
) -> of_persist::MarketDataRetentionDecision {
    let evidence = proof.retention_input(now_ns, hot_bytes);
    of_persist::plan_market_data_retention(policy, now_ns, &evidence)
}
```

The planner returns a host decision; it does not delete WAL data. Preserve the
proof and independently verify any copied object-store artifact before
removing its source data.

## Operational Rules

- Keep writer options consistent across files in one dataset.
- Choose batch and row-group bounds from measured memory and query workloads.
- Publish files to object storage only after local verification succeeds.
- Reverify the object-store checksum before deleting dependent hot WAL.
- Keep incident windows and checkpoint dependencies under the conservative
  `of_persist` retention planner.
- Treat source/session identifiers as operational metadata, not credentials.
- Export is synchronous by design; schedule it on a dedicated maintenance
  worker or external compactor.
- Replay bridges materialize the selected WAL range before encoding. Rotate and
  export sealed, sequence-bounded segments so memory remains operationally
  bounded for large histories.
- A failed post-write verification removes the newly published local file. A
  verified file is never overwritten by a later export of the same range.

## Compatibility

The `0.2.0` candidate depends on [`of_persist 0.6.0`](../of_persist/README.md)
and does not modify its record model. Applications adopt the columnar path by
adding this crate explicitly; existing APIs, serialized JSONL files, native ABI,
Python binding, and Java binding remain valid.

## Public API Reference

Public types, fields, variants, and methods link directly to their declarations
in the crate source. [`src/lib.rs`](src/lib.rs#L60) re-exports the contract and
writer modules.

### Contracts

| Public item | Meaning and linked members |
| --- | --- |
| [`MarketDataParquetResult<T>`](src/contracts/parquet_types.rs#L16) | Result alias for [`MarketDataParquetError`](src/contracts/parquet_types.rs#L21). |
| [`MarketDataParquetError`](src/contracts/parquet_types.rs#L21) | Non-exhaustive error enum: [`Io`](src/contracts/parquet_types.rs#L23), [`Arrow`](src/contracts/parquet_types.rs#L25), [`Parquet`](src/contracts/parquet_types.rs#L27), [`Persist`](src/contracts/parquet_types.rs#L29), [`Normalized`](src/contracts/parquet_types.rs#L31), [`InvalidConfig`](src/contracts/parquet_types.rs#L33), [`InvalidMetadata`](src/contracts/parquet_types.rs#L35), [`InvalidDerivedSnapshots`](src/contracts/parquet_types.rs#L37), and [`Verification`](src/contracts/parquet_types.rs#L39). The first five wrap lower-level errors; the others identify rejected configuration, metadata, snapshot ordering/range, or proof verification. |
| [`MarketDataParquetCompression`](src/contracts/parquet_types.rs#L109) | [`Uncompressed`](src/contracts/parquet_types.rs#L111), [`Snappy`](src/contracts/parquet_types.rs#L113), or [`Zstd`](src/contracts/parquet_types.rs#L116); Zstandard is the default. |
| [`MarketDataParquetExportConfig`](src/contracts/parquet_types.rs#L121) | Builders: [`new`](src/contracts/parquet_types.rs#L131), [`with_compression`](src/contracts/parquet_types.rs#L142), [`with_batch_rows`](src/contracts/parquet_types.rs#L148), [`with_row_group_rows`](src/contracts/parquet_types.rs#L154), [`with_sync_on_write`](src/contracts/parquet_types.rs#L160). Accessors: [`root`](src/contracts/parquet_types.rs#L166), [`compression`](src/contracts/parquet_types.rs#L171), [`batch_rows`](src/contracts/parquet_types.rs#L176), [`row_group_rows`](src/contracts/parquet_types.rs#L181), and [`sync_on_write`](src/contracts/parquet_types.rs#L186). Defaults are 32,768 rows per Arrow batch, 131,072 per Parquet row group, Zstandard compression, and synchronization enabled. |
| [`MarketDataParquetPartitionKey`](src/contracts/parquet_types.rs#L193) | Partition fields [`date`](src/contracts/parquet_types.rs#L195), [`venue`](src/contracts/parquet_types.rs#L197), [`symbol`](src/contracts/parquet_types.rs#L199), and [`stream`](src/contracts/parquet_types.rs#L201); construct with [`new`](src/contracts/parquet_types.rs#L206). The host supplies the `YYYY-MM-DD` date policy. |
| [`MarketDataParquetSourceMetadata`](src/contracts/parquet_types.rs#L223) | Provenance fields [`source_id`](src/contracts/parquet_types.rs#L225), [`adapter_id`](src/contracts/parquet_types.rs#L227), and [`session_id`](src/contracts/parquet_types.rs#L229); construct with [`new`](src/contracts/parquet_types.rs#L234). These are metadata identifiers, not credential storage. |
| [`MarketDataDerivedSnapshotRef<'a>`](src/contracts/parquet_types.rs#L249) | Associates [`wal_sequence`](src/contracts/parquet_types.rs#L251), [`schema_id`](src/contracts/parquet_types.rs#L253), and borrowed [`payload`](src/contracts/parquet_types.rs#L255); construct with [`new`](src/contracts/parquet_types.rs#L260). |
| [`VerifiedMarketDataParquetExport`](src/contracts/parquet_types.rs#L276) | Proof fields [`partition`](src/contracts/parquet_types.rs#L278), [`partition_date`](src/contracts/parquet_types.rs#L280), [`schema_version`](src/contracts/parquet_types.rs#L282), [`sha256_hex`](src/contracts/parquet_types.rs#L284), [`row_groups`](src/contracts/parquet_types.rs#L286), [`quality_flagged_records`](src/contracts/parquet_types.rs#L288), [`derived_snapshot_records`](src/contracts/parquet_types.rs#L290), [`source`](src/contracts/parquet_types.rs#L292), and [`verified`](src/contracts/parquet_types.rs#L294); retention handoff: [`retention_input`](src/contracts/parquet_types.rs#L299). |

### Writer operations

| Method | Contract |
| --- | --- |
| [`MarketDataParquetWriter::open`](src/storage/parquet_writer.rs#L25) | Validates that row bounds are positive and the batch bound does not exceed the row-group bound, then creates the configured root. |
| [`MarketDataParquetWriter::config`](src/storage/parquet_writer.rs#L49) and [`schema`](src/storage/parquet_writer.rs#L54) | Return the effective configuration and stable Arrow schema. |
| [`MarketDataParquetWriter::export_records`](src/storage/parquet_writer.rs#L63) | Exports an already selected ordered slice and optional derived snapshots. |
| [`MarketDataParquetWriter::export_wal`](src/storage/parquet_writer.rs#L166) | Replays a single-file WAL using [`MarketDataWalReplayFilter`](../of_persist/src/storage/common.rs#L236), then exports the selected records. |
| [`MarketDataParquetWriter::export_segmented_wal`](src/storage/parquet_writer.rs#L183) | Applies the same filtered export path to a segmented WAL. |
| [`MarketDataParquetWriter::verify_export`](src/storage/parquet_writer.rs#L201) | Reopens the artifact and checks its digest, schema, row groups, count, sequence range, source metadata, and derived/quality counts against the proof. |

## Source organization

[`src/lib.rs`](src/lib.rs) defines the crate facade, public re-exports, schema
constants, and test inclusion point.

| Area | Source and Tests | Responsibility |
| --- | --- | --- |
| Public facade and schema | [`src/lib.rs`](src/lib.rs#L1) | Re-exports public contract and writer types, defines schema/batch defaults, and includes the crate test module. |
| Export contracts | [`src/contracts/parquet_types.rs`](src/contracts/parquet_types.rs#L1) | Defines the public error/result, compression, configuration, partition, provenance, derived-snapshot, and verified-proof types. |
| Parquet writer | [`src/storage/parquet_writer.rs`](src/storage/parquet_writer.rs#L1) | Selects/replays records, builds bounded Arrow batches, writes Parquet, publishes without clobbering, and verifies the finished artifact. |
| Schema, validation, and row conversion | [`src/storage/parquet_helpers.rs`](src/storage/parquet_helpers.rs#L1) | Owns the stable schema, input validation, compression mapping, Arrow batch construction, and payload checksums. |
| Temporary artifact lifecycle | [`src/storage/parquet_temp.rs`](src/storage/parquet_temp.rs#L1) | Guards temporary files and atomically publishes or cleans them up on failure. |
| Export tests | [`src/testing/parquet_tests.rs`](src/testing/parquet_tests.rs#L1) | Exercises export round trips, schema/provenance, retention proof, corruption detection, invalid-input handling, and single/segmented WAL replay paths. Tests are included from the facade; there is no separate `tests/` directory. |
