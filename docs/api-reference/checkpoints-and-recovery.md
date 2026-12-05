# Market-Data Checkpoints and Recovery Plans

The persistence checkpoint store saves caller-owned opaque state with WAL,
provider, and normalized event sequence anchors. The recovery planner combines
checkpoint metadata and a WAL integrity report into host actions. This layer
validates and returns evidence; it does not deserialize application state,
replay it into [`of_core`](core-domain-values.md), or publish runtime
readiness. The runtime must stage reconstruction and decide when consumers can
resume.

## Configure and save checkpoints

Create [`MarketDataCheckpointConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L14)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L22). Automatic
retention is disabled by default; set it with
[`with_retain_last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L33),
where zero disables pruning. [`with_sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L39)
controls whether the temporary checkpoint file is `sync_data`'d before rename.
Read configuration through [`root()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L45),
[`retain_last()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L50), and
[`sync_on_save()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L55).

[`MarketDataCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L63)
contains [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L65),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L67),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L69),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L71),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L73),
[`provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L75),
[`event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L77),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L79),
[`payload_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L81),
and opaque [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L83).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L88)
and apply optional metadata using
[`with_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L110),
[`with_provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L116),
[`with_event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L122),
[`with_created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L128),
and [`with_payload_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L134).
An id of zero asks the store to assign the next id; a creation time of zero
asks it to use current Unix nanoseconds. The payload version is owned by the
application that encodes and decodes the payload.
The id uses the transparent newtype
[`MarketDataCheckpointId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L49);
it is allocated within the venue/symbol checkpoint namespace and is distinct
from the global [`MarketDataWalSequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L44).

Open [`FileMarketDataCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L197)
using [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L203),
inspect its configuration with
[`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L209), then save
with [`save_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L217).
Save writes a temporary file, optionally syncs it, then renames it into place.
An explicit id must be greater than all existing ids for that venue/symbol and
must not already exist. Retention runs after installation; if pruning fails,
the new checkpoint may already be present even though the call returns an
error. A returned [`MarketDataCheckpointManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L143)
contains the saved identity, anchors, creation time, payload version/size,
checksum, and path: [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L145),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L147),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L149),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L151),
[`wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L153),
[`provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L155),
[`event_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L157),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L159),
[`payload_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L161),
[`payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L163),
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L165), and
[`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L167).

## Load and validate

[`load_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L294)
loads one id; use [`load_checkpoint_bounded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L312)
to enforce a maximum payload allocation. The bounded loader requires a regular
file whose declared payload length exactly matches the file snapshot, rejects
trailing/truncated/growing/corrupt data, and returns no partial checkpoint.
[`load_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L329)
searches checkpoint ids newest first and returns the newest valid checkpoint,
optionally matching a [`MarketDataCheckpointKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L86).
It skips invalid files. [`list_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L350)
returns manifests ordered by id, while
[`validate_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L366)
returns a [`MarketDataCheckpointValidation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L173)
with [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L175),
[`manifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L177),
[`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L179),
and [`truncated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L181).
[`prune_old`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L377)
explicitly keeps the newest requested number by id; zero disables deletion.

```rust
use of_persist::{
    FileMarketDataCheckpointStore, MarketDataCheckpoint, MarketDataCheckpointConfig,
    MarketDataCheckpointKind, MarketDataWalSequence,
};

let root = std::env::temp_dir().join("orderflow-checkpoint-example");
let store = FileMarketDataCheckpointStore::open(
    MarketDataCheckpointConfig::new(&root)
        .with_retain_last(4)
        .with_sync_on_save(true),
)?;
let checkpoint = MarketDataCheckpoint::new(
    MarketDataCheckpointKind::BookAndAnalytics, "SIM", "ES",
    MarketDataWalSequence(500), b"application-owned state v1".to_vec(),
).with_provider_sequence(1200).with_event_sequence(500);
let manifest = store.save_checkpoint(&checkpoint)?;
let restored = store.load_checkpoint_bounded(
    "SIM", "ES", manifest.id, 1024 * 1024,
)?;
assert_eq!(restored.wal_sequence, MarketDataWalSequence(500));
# Ok::<(), of_persist::PersistError>(())
```

## Plan recovery

Recovery plans combine a selected checkpoint manifest and
[`MarketDataWalIntegrityReport`](normalized-market-data-wal.md) inside
[`MarketDataRecoveryInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L536).
Construct inputs with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L545);
fields [`checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L538)
and [`wal_integrity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L540)
are public. Choose [`MarketDataRecoveryPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L457):
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L472) is the
default and requires a checkpoint, rejects truncated tails and gaps, requests a
fresh snapshot for gaps, and disables trading unless clean. Use
[`replay_from_wal_start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L483)
when rebuilding without a checkpoint is acceptable. Builder methods
[`with_require_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L494),
[`with_allow_truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L500),
[`with_allow_sequence_gaps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L506),
[`with_request_snapshot_on_gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L512),
and [`with_disable_trading_until_clean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L518)
adjust policy decisions.

[`plan_market_data_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L585)
returns a [`MarketDataRecoveryPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L559)
with [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L561),
[`checkpoint_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L563),
[`replay_from_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L565),
[`replay_to_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L567),
[`requires_fresh_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L569),
[`trading_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L571), and
ordered [`actions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L573).
Ask [`is_impossible()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L578)
whether the plan contains an abort action.

The classifications in [`MarketDataRecoveryStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L416)
are [`CleanReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L419),
[`NoCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L421),
[`ReplayWithGaps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L423),
[`CorruptWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L425),
[`TruncatedWalTail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L427),
[`NeedsFreshSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L429),
and [`Impossible`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L431).
The non-exhaustive [`MarketDataRecoveryAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L437)
includes [`RestoreCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L439),
[`ReplayWalTail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L441),
[`RequestFreshSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L443),
[`MarkDegraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L445),
[`DisableTrading`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L447),
[`ResumeMarketData`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L449), and
[`AbortRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/checkpoint.rs#L451).

The planner is deterministic policy output, not a recovery executor. A host
must apply the listed operations, reconstruct domain state in isolation,
validate the replay barrier, and only then publish readiness. For bounded WAL
scans, use [bounded WAL replay](bounded-wal-replay.md); for complete native
runtime staging, see [runtime checkpoints and restore](runtime-native-checkpoints.md).
