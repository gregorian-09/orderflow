# Market-Data Retention and Cold Export

This page covers cold partition export and the planner that decides whether a
hot WAL range should remain available. Export creates files and a manifest;
retention planning only produces a deterministic recommendation. The host owns
the actual scheduling, remote replication checks, checkpoint cleanup, and WAL
deletion.

## JSONL cold export

[`MarketDataJsonlExportConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L30)
selects an export root with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L37).
[`with_sync_on_write`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L45)
requests `sync_data` after writing each partition. Inspect the root and sync
choice with [`root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L51)
and [`sync_on_write`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L56).

[`FileMarketDataJsonlExportWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L176)::[`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L182)
creates the root directory. [`export_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L193)
writes already-decoded [`MarketDataWalRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L175)
values beneath `root/venue/symbol/`; the filename includes the stream and
selected sequence range. [`export_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L238)
first obtains matching records through WAL replay, then writes the resulting
partition. Export materializes replay records before file writing, so callers
should export bounded sequence ranges instead of unbounded histories.

Each [`MarketDataColdExportPartition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L64)
reports [`format`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L66),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L68),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L70),
[`stream`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L72),
[`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L74),
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L76),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L78), sequence and
exchange-time bounds, and an FNV-1a checksum. Construct externally generated
metadata with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L97)
and [`with_summary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L122).
[`MarketDataColdExportManifest::from_partitions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L159)
totals the partition record and byte counts; it does not independently verify
the files. [`MarketDataColdExportFormat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L13)
includes [`JsonLines`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L16),
[`Csv`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L18),
[`Parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L20),
[`Arrow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L22), and
[`Custom`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L24) labels. This writer emits JSONL;
the optional [`of_persist_parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/lib.rs#L1)
crate owns Parquet writing and produces a stronger verification proof.

## Plan hot-WAL retention

[`MarketDataRetentionPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L293)
is conservative by default through [`conservative`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L308):
age and byte pressure are disabled, verified cold export is required, incident
windows are preserved, and two checkpoints are retained. Its builders are
[`with_hot_retention_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L319),
[`with_max_hot_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L325),
[`with_require_verified_cold_export`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L331),
[`with_preserve_incident_windows`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L340),
and [`with_min_checkpoints_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L346).
Zero age/byte limits disable those triggers.

Describe one WAL range with [`MarketDataRetentionInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L361)
and [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L382). Its inputs
include sequence bounds, creation time, hot bytes, cold-export verification,
incident membership, dependent checkpoint sequence, and retained checkpoint
count. Use [`with_cold_export_verified`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L401),
[`with_incident_window`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L407),
[`with_dependent_checkpoint_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L413),
and [`with_retained_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L422)
to set those values. The range itself is not opened or inspected
by the planner; the caller must supply accurate metadata.

[`plan_market_data_retention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L445)
returns a [`MarketDataRetentionDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L431)
with [`actions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L433),
[`reasons`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L435),
[`may_delete_hot_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L437),
[`should_export_cold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L439),
and [`should_retain_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L441).
The evaluation order matters:

1. An enabled incident-window rule immediately preserves the hot range.
2. If neither age nor byte pressure is reached, retain it.
3. A dependent checkpoint retains the WAL range.
4. If required cold verification is missing, request export and retain the WAL.
5. Otherwise the planner may recommend deleting the hot range.

The planner recommends retaining checkpoints while the reported retained count
is less than or equal to the configured minimum; it does not inspect the host's
checkpoint catalog. A local
checksum or [`VerifiedMarketDataParquetExport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/contracts/parquet_types.rs#L276)
does not prove a remote archive is durable. The host should verify its storage
and replication policy before deletion.

The output uses [`MarketDataRetentionAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L255)
to distinguish retaining hot WAL, cold export, deletion, checkpoint retention,
and incident preservation. [`MarketDataRetentionReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L273)
records whether age/bytes, cold verification, checkpoint dependencies, or
incident membership caused that recommendation. These enums are non-exhaustive;
new policy outcomes may be introduced without changing the planner's
host-owned deletion boundary.

## Example

```rust
use of_persist::{
    plan_market_data_retention, MarketDataRetentionInput, MarketDataRetentionPolicy,
};

let policy = MarketDataRetentionPolicy::conservative()
    .with_hot_retention_ns(24 * 60 * 60 * 1_000_000_000);
let range = MarketDataRetentionInput::new(
    Some(of_persist::MarketDataWalSequence(100)),
    Some(of_persist::MarketDataWalSequence(199)),
    0,
    8_192,
)
    .with_cold_export_verified(true);
let decision = plan_market_data_retention(policy, 2 * 24 * 60 * 60 * 1_000_000_000, &range);
assert!(decision.may_delete_hot_wal);
```

The sequence values and timestamps above are illustrative; production callers
must source them from the WAL, checkpoint catalog, and clock policy they
actually use. See [Parquet cold export](parquet-cold-export.md),
[checkpoint recovery](checkpoints-and-recovery.md), and
[normalized WAL replay](normalized-market-data-wal.md).

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`MarketDataColdExportPartition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L64)

| Field | Meaning |
| --- | --- |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L80) | First WAL sequence exported. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L82) | Last WAL sequence exported. |
| [`first_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L84) | First exchange timestamp exported. |
| [`last_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L86) | Last exchange timestamp exported. |
| [`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L88) | Checksum over exported bytes. |

### [`MarketDataColdExportManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L146)

| Field | Meaning |
| --- | --- |
| [`format`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L148) | Export file format. |
| [`partitions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L150) | Exported partitions. |
| [`total_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L152) | Total records exported. |
| [`total_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L154) | Total bytes written. |

### [`MarketDataRetentionPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L293)

| Field | Meaning |
| --- | --- |
| [`hot_retention_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L295) | Hot WAL retention window in nanoseconds. Zero disables age pressure. |
| [`max_hot_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L297) | Maximum hot WAL bytes. Zero disables byte pressure. |
| [`require_verified_cold_export`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L299) | Require verified cold export before hot WAL deletion. |
| [`preserve_incident_windows`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L301) | Preserve incident windows regardless of age/size pressure. |
| [`min_checkpoints_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L303) | Minimum checkpoints to retain after their WAL dependencies are gone. |

### [`MarketDataRetentionInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L361)

| Field | Meaning |
| --- | --- |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L363) | First WAL sequence in the range. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L365) | Last WAL sequence in the range. |
| [`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L367) | Range creation timestamp in nanoseconds. |
| [`hot_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L369) | Bytes occupied by the hot WAL range. |
| [`cold_export_verified`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L371) | True when cold export for this range has been verified. |
| [`incident_window`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L373) | True when this range belongs to an incident window. |
| [`dependent_checkpoint_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L375) | Latest checkpoint sequence that depends on this WAL range. |
| [`retained_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L377) | Checkpoints currently retained for the stream. |
