# `of_persist`

[![Crates.io](https://img.shields.io/crates/v/of_persist.svg)](https://crates.io/crates/of_persist)
[![Docs.rs](https://docs.rs/of_persist/badge.svg)](https://docs.rs/of_persist)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

## Bounded recovery reads

[`read_market_data_wal_bounded`](src/recovery/bounded_replay.rs#L127) reads regular immutable WAL snapshots with explicit
scan-byte, selected-record and copied-payload budgets. It verifies every frame,
checksum, sequence and previous-checksum link, including records outside the
selection. [`MarketDataWalReadAnchor`](src/recovery/bounded_replay.rs#L15) must originate from a trusted manifest;
returned anchors chain ordered retained segments without guessing their root.
Missing paths are never created. Coordinate writers before reading: this API
detects truncation/growth but does not lock or authenticate files.

[`FileMarketDataCheckpointStore::load_checkpoint_bounded`](src/recovery/checkpoint.rs#L312) checks payload limits and
exact file length before reservation. Both checkpoint loaders reject trailing or
truncated data and checksum mismatches. The bounded normalized decoder also caps
venue/symbol components before string allocation. These readers return validated
data; runtime-domain reconstruction and readiness publication belong to
`of_runtime`.

`of_persist` provides append-only persistence for normalized orderflow events.
The stable [`RollingStore`](src/storage/rolling.rs#L21) API writes human-readable JSONL for replay,
auditability, and post-trade research workflows. Additive single-file and
segmented WAL APIs provide binary normalized capture, while
[`BoundedMarketDataWalWriter`](src/market_data/market_data_writer.rs#L701) moves filesystem work to one bounded,
single-owner worker for latency-sensitive producers. Additive raw-capture types
store provider-native evidence before normalization without coupling this crate
to any exchange or transport implementation.

## Main Types

- [`RollingStore`](src/storage/rolling.rs#L21) - append-only store for [`BookUpdate`](../of_core/src/domain/domain.rs#L42) and `trades` streams.
- [`StoredBookEvent`](src/storage/rolling.rs#L28) / [`StoredTradeEvent`](src/storage/rolling.rs#L45) - typed readback records parsed from existing JSONL files.
- [`StoredEvent`](src/storage/rolling.rs#L58) - merged replay-oriented enum for interleaved symbol reads.
- [`RetentionPolicy`](src/storage/rolling.rs#L12) - bounded retention by total bytes and/or max file age.
- [`MarketDataWal`](src/recovery/wal.rs#L14) - single-file binary WAL for normalized market-data frames.
- [`MarketDataWalConfig`](src/storage/common.rs#L141) - WAL path and sync policy configuration.
- [`MarketDataWalRecordKind`](src/storage/common.rs#L55) - fixed record kind vocabulary.
- [`MarketDataWalRecord`](src/storage/common.rs#L175) - decoded WAL replay record.
- [`MarketDataWalSequence`](src/storage/common.rs#L44) - monotonic writer sequence.
- [`MarketDataWalReplayResult`](src/storage/common.rs#L222) - replay summary.
- [`MarketDataWalReplayFilter`](src/storage/common.rs#L236) - deterministic WAL replay selector.
- [`MarketDataWalIntegrityReport`](src/storage/policy.rs#L12) - checksum and sequence validation summary.
- [`MarketDataWalMetrics`](src/storage/policy.rs#L32) - append/sync counters.
- [`SegmentedMarketDataWal`](src/market_data/market_data_segmented.rs#L204) - checksum-linked rotated WAL directory.
- [`SegmentedMarketDataWalConfig`](src/market_data/market_data_segmented.rs#L50) - segment size, payload limit, and sync policy.
- [`MarketDataWalSyncPolicy`](src/market_data/market_data_segmented.rs#L36) - explicit record/seal sync cadence.
- [`MarketDataWalManifest`](src/market_data/market_data_segmented.rs#L145) - manifest rebuilt from validated segment truth.
- [`MarketDataWalSegmentIntegrityReport`](src/market_data/market_data_segmented.rs#L157) - aggregate segment/link validation.
- [`BoundedMarketDataWalWriter`](src/market_data/market_data_writer.rs#L701) - single-owner background segmented WAL writer.
- [`BoundedRawCaptureWriter`](src/market_data/raw_capture.rs#L543) - bounded provider-native evidence writer.
- [`RawCaptureProducer`](src/market_data/raw_capture.rs#L496) - cloneable nonblocking raw-capture producer.
- [`RawCaptureRecordInput`](src/market_data/raw_capture.rs#L289) / [`RawCaptureRecord`](src/market_data/raw_capture.rs#L401) - owned input and decoded replay record.
- [`RawCaptureMetadata`](src/market_data/raw_capture.rs#L98) - compact provider, session, venue, and instrument identity.
- [`RawCaptureTimestampSource`](src/market_data/raw_capture.rs#L26) / [`RawCaptureFlags`](src/market_data/raw_capture.rs#L53) - timestamp provenance and payload handling metadata.
- [`MarketDataWalProducer`](src/market_data/market_data_writer.rs#L484) - cloneable nonblocking producer handle.
- [`MarketDataWalRecordInput`](src/market_data/market_data_writer.rs#L27) - owned queue input with reusable payload storage.
- [`NormalizedMarketDataRecordInput`](src/market_data/normalized_codec.rs#L23) - owned canonical book/trade input with quality flags.
- [`NormalizedMarketDataCodecError`](src/market_data/normalized_codec.rs#L178) - fail-closed normalized payload codec error.
- [`BoundedMarketDataWriterConfig`](src/market_data/market_data_writer.rs#L99) - record and payload-byte queue limits.
- [`BoundedMarketDataWriterMetrics`](src/market_data/market_data_writer.rs#L292) - queue, write, sync, and failure counters.
- [`MarketDataWriterTryError`](src/market_data/market_data_writer.rs#L158) - ownership-preserving admission error.
- [`MarketDataWriterControlError`](src/market_data/market_data_writer.rs#L266) - flush/shutdown barrier error.
- [`MarketDataCheckpointId`](src/storage/common.rs#L49) - monotonic checkpoint identifier.
- [`MarketDataCheckpointKind`](src/storage/common.rs#L86) - checkpoint payload category.
- [`MarketDataCheckpointConfig`](src/recovery/checkpoint.rs#L14) - checkpoint root, retention, and sync policy.
- [`MarketDataCheckpoint`](src/recovery/checkpoint.rs#L63) - opaque checkpoint payload with sequence anchors.
- [`MarketDataCheckpointManifest`](src/recovery/checkpoint.rs#L143) - checkpoint metadata without payload bytes.
- [`MarketDataCheckpointValidation`](src/recovery/checkpoint.rs#L173) - checkpoint integrity report.
- [`FileMarketDataCheckpointStore`](src/recovery/checkpoint.rs#L197) - file-backed checkpoint store.
- [`MarketDataRecoveryStatus`](src/recovery/checkpoint.rs#L416) - recovery classification.
- [`MarketDataRecoveryAction`](src/recovery/checkpoint.rs#L437) - host action selected by recovery planning.
- [`MarketDataRecoveryPolicy`](src/recovery/checkpoint.rs#L457) - fail-closed or replay-from-start recovery policy.
- [`MarketDataRecoveryInput`](src/recovery/checkpoint.rs#L536) - checkpoint and WAL integrity inputs.
- [`MarketDataRecoveryPlan`](src/recovery/checkpoint.rs#L559) - deterministic recovery decision.
- [`MarketDataColdExportFormat`](src/storage/retention.rs#L13) - cold research export format vocabulary.
- [`MarketDataJsonlExportConfig`](src/storage/retention.rs#L30) - JSONL export root and sync policy.
- [`MarketDataColdExportPartition`](src/storage/retention.rs#L64) - one exported partition summary.
- [`MarketDataColdExportManifest`](src/storage/retention.rs#L146) - total export manifest.
- [`FileMarketDataJsonlExportWriter`](src/storage/retention.rs#L176) - dependency-free JSONL cold-export writer.
- [`MarketDataRetentionAction`](src/storage/retention.rs#L255) - retention/tiering host action.
- [`MarketDataRetentionReason`](src/storage/retention.rs#L273) - reason attached to retention decisions.
- [`MarketDataRetentionPolicy`](src/storage/retention.rs#L293) - hot WAL and cold export retention policy.
- [`MarketDataRetentionInput`](src/storage/retention.rs#L361) - WAL range retention inputs.
- [`MarketDataRetentionDecision`](src/storage/retention.rs#L431) - deterministic retention/tiering decision.
- [`MarketDataPersistenceMode`](src/storage/policy.rs#L48) - production writer mode vocabulary.
- [`MarketDataPersistenceFailureAction`](src/storage/policy.rs#L63) - host action when persistence degrades.
- [`MarketDataPersistencePolicy`](src/storage/policy.rs#L80) - configured persistence mode and failure action.
- [`MarketDataPersistenceHealth`](src/storage/policy.rs#L141) - health, lag, drop, and error snapshot.
- [`MarketDataRecordCriticality`](src/storage/policy.rs#L221) - relative record importance under pressure.
- [`MarketDataBackpressureDropPolicy`](src/storage/policy.rs#L236) - bounded writer drop strategy.
- [`MarketDataBackpressureReason`](src/storage/policy.rs#L253) - active pressure reason.
- [`MarketDataBackpressureAction`](src/storage/policy.rs#L272) - selected action for one candidate record.
- [`MarketDataBackpressurePolicy`](src/storage/policy.rs#L297) - queue/lag/byte pressure thresholds.
- [`MarketDataBackpressureDecision`](src/storage/policy.rs#L380) - evaluated action and flags.
- [`PersistError`](src/storage/common.rs#L11) / [`PersistResult<T>`](src/storage/common.rs#L39) - persistence error contract.

## What's New in the 0.6.0 Candidate

The candidate adds bounded, read-only recovery reads for immutable WAL
snapshots and checkpoint files. Callers set scan-byte, selected-record, and
copied-payload limits; every WAL frame and sequence/checksum link is verified,
including records outside the selection. These readers return validated
storage evidence. Domain reconstruction and readiness publication remain
runtime responsibilities.

See [`read_market_data_wal_bounded`](src/recovery/bounded_replay.rs#L127) and
[`FileMarketDataCheckpointStore::load_checkpoint_bounded`](src/recovery/checkpoint.rs#L312)
for their contracts.

### What the public persistence items mean

[`RollingStore`](src/storage/rolling.rs#L21) is the compatibility JSONL store: it appends book/trade records,
discovers streams, and reads merged or sequence-bounded history. [`MarketDataWal`](src/recovery/wal.rs#L14)
is the simpler single-file binary normalized WAL. [`SegmentedMarketDataWal`](src/market_data/market_data_segmented.rs#L204)
adds rotation, manifests, linked integrity, and bounded segment recovery for
long-running production capture.

[`MarketDataWalRecordInput`](src/market_data/market_data_writer.rs#L27) and normalized/raw input types describe owned data
admitted to persistence. Producer handles and bounded writers separate a
nonblocking producer call from the single owner that performs file I/O.
[`MarketDataWriterTryError`](src/market_data/market_data_writer.rs#L158), backpressure policies, criticality, and metrics make
queue-full, byte-limit, drop, and writer-failure outcomes explicit instead of
silently losing evidence.

Checkpoint, recovery, retention, and cold-export types are control-plane
contracts. A checkpoint records a known application boundary; a recovery plan
decides whether to restore, replay, quarantine, or require an operator;
retention decides when hot data may be removed; export manifests describe data
moved to a colder format. None of these maintenance operations should run on a
feed or execution hot thread. [`PersistError`](src/storage/common.rs#L11) identifies failures that callers
must handle, retry, quarantine, or surface as degraded health.

## Persistence Features Introduced in 0.5.0

`0.5.0` keeps the existing market-data persistence API stable and adds the
production normalized/raw WAL, bounded writer, checkpoint, recovery, cold
export, and retention layers described below. `of_persist`
continues to store normalized book/trade event streams; execution command and
report journaling belongs to `of_execution`.

What changes for persistence users:

- market-data replay remains deterministic and sequence-bounded;
- strategy validation examples now pair market-data replay with simulated OMS
  execution so analytics and order decisions can be reviewed together;
- JSONL schema metadata remains backward-compatible for existing persisted
  streams;
- execution journals are intentionally separate from market-data stores so
  audit, retention, and recovery policies can differ;
- binary normalized market-data WAL helpers are available as additive building
  blocks for production capture without replacing JSONL workflows;
- checksum-linked segmented WAL rotation preserves one global record sequence
  and checksum chain across files, writes explicit seal records, and rebuilds
  atomic manifests from segment truth on every open;
- a bounded background writer supports cloneable nonblocking producers,
  independently limits queued records and payload bytes, and returns ownership
  of rejected buffers instead of blocking or silently dropping them;
- canonical book/trade inputs carry quality bits into a versioned fixed binary
  envelope and are encoded with reusable scratch storage on the WAL worker;
- writer metrics expose event-time backlog from the highest accepted and
  written receive timestamps without reading a wall clock on admission;
- provider-native raw capture adds a versioned fixed envelope, explicit receive-
  timestamp provenance, compression/encryption/redaction/truncation flags,
  zero-copy admission for pre-encoded pooled buffers, ownership-preserving
  validation/rejection, and checksum-linked segmented replay;
- reusable frame scratch storage removes the previous per-append frame
  allocation from single-file and segmented WAL writers after capacity is warm;
- production persistence policy and health helpers let hosts tie writer
  degradation into execution safety policy;
- market-data backpressure helpers make slow-consumer and bounded-writer
  behavior explicit without silently dropping records;
- market-data checkpoint helpers persist opaque book, analytics, signal,
  sequence, or runtime state with WAL sequence anchors so recovery can replay
  from the latest valid checkpoint instead of the whole session;
- recovery planner helpers classify checkpoint/WAL restore states into clean,
  degraded, snapshot-gated, or fail-closed plans without forcing runtime
  integration;
- WAL replay filters select records by WAL sequence, provider sequence,
  normalized event sequence, exchange/receive timestamp, and record kind while
  preserving existing unfiltered replay behavior;
- JSONL cold-export helpers write decoded WAL records into partition files with
  raw payload hex, sequence/timestamp metadata, checksums, and export manifests;
- the separate `of_persist_parquet 0.1.0` companion adds verified bounded
  columnar export without adding Arrow/Parquet dependencies to this hot crate;
- retention planner helpers decide when to retain hot WAL, export cold data, or
  delete hot ranges while preserving incident windows and checkpoint
  dependencies;
- production deployments should keep market-data replay files and execution
  command/event journals correlated by strategy id, session id, and timestamp.

Version policy:

- `of_persist` is part of the coordinated `0.6.0` candidate;
- `of_execution` retains its independent `0.2.1` candidate version.

See the [release notes](../../RELEASE_NOTES.md) for the candidate package
matrix and status.

## Public API Reference

Each public type and module-level item links to its declaration; public fields, variants, methods, and associated constants link to their exact source lines. Descriptions summarize the source documentation.

### [`src/market_data/market_data_segmented.rs`](src/market_data/market_data_segmented.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`MarketDataWalSegmentId`](src/market_data/market_data_segmented.rs#L31) | Monotonic market-data WAL segment identifier. | [`MarketDataWalSegmentId::0`](src/market_data/market_data_segmented.rs#L31) — Public tuple field 0. |
| `enum` [`MarketDataWalSyncPolicy`](src/market_data/market_data_segmented.rs#L36) | Sync cadence for segmented normalized market-data persistence. | [`MarketDataWalSyncPolicy::Never`](src/market_data/market_data_segmented.rs#L38) — Rely on the operating-system page cache until an explicit sync.<br>[`MarketDataWalSyncPolicy::EveryRecord`](src/market_data/market_data_segmented.rs#L40) — Call `sync_data` after every appended frame.<br>[`MarketDataWalSyncPolicy::EveryRecords`](src/market_data/market_data_segmented.rs#L42) — Call `sync_data` after every configured number of appended frames.<br>[`MarketDataWalSyncPolicy::OnSegmentSeal`](src/market_data/market_data_segmented.rs#L45) — Call `sync_data` when a segment is sealed. |
| `struct` [`SegmentedMarketDataWalConfig`](src/market_data/market_data_segmented.rs#L50) | Configuration for [`SegmentedMarketDataWal`](src/market_data/market_data_segmented.rs#L204). | [`SegmentedMarketDataWalConfig::new`](src/market_data/market_data_segmented.rs#L60) — Creates a segmented WAL configuration rooted at root.<br>[`SegmentedMarketDataWalConfig::with_max_segment_bytes`](src/market_data/market_data_segmented.rs#L71) — Sets the soft segment byte target.<br>[`SegmentedMarketDataWalConfig::with_max_payload_bytes`](src/market_data/market_data_segmented.rs#L77) — Sets the maximum accepted payload bytes for one record.<br>[`SegmentedMarketDataWalConfig::with_sync_policy`](src/market_data/market_data_segmented.rs#L83) — Sets data sync cadence.<br>[`SegmentedMarketDataWalConfig::with_sync_manifest`](src/market_data/market_data_segmented.rs#L89) — Sets whether atomic manifest snapshots sync before rename.<br>[`SegmentedMarketDataWalConfig::root`](src/market_data/market_data_segmented.rs#L95) — Returns the segment root.<br>[`SegmentedMarketDataWalConfig::max_segment_bytes`](src/market_data/market_data_segmented.rs#L100) — Returns the soft segment byte target.<br>[`SegmentedMarketDataWalConfig::max_payload_bytes`](src/market_data/market_data_segmented.rs#L105) — Returns the maximum payload size.<br>[`SegmentedMarketDataWalConfig::sync_policy`](src/market_data/market_data_segmented.rs#L110) — Returns data sync cadence.<br>[`SegmentedMarketDataWalConfig::sync_manifest`](src/market_data/market_data_segmented.rs#L115) — Returns whether manifest snapshots sync before rename. |
| `struct` [`MarketDataWalSegmentMetadata`](src/market_data/market_data_segmented.rs#L123) | One validated segment inventory row. | [`MarketDataWalSegmentMetadata::id`](src/market_data/market_data_segmented.rs#L125) — Segment id.<br>[`MarketDataWalSegmentMetadata::path`](src/market_data/market_data_segmented.rs#L127) — Segment path.<br>[`MarketDataWalSegmentMetadata::bytes`](src/market_data/market_data_segmented.rs#L129) — Stored bytes.<br>[`MarketDataWalSegmentMetadata::records`](src/market_data/market_data_segmented.rs#L131) — Stored record count, including a seal record.<br>[`MarketDataWalSegmentMetadata::first_sequence`](src/market_data/market_data_segmented.rs#L133) — First global WAL sequence in the segment.<br>[`MarketDataWalSegmentMetadata::last_sequence`](src/market_data/market_data_segmented.rs#L135) — Last global WAL sequence in the segment.<br>[`MarketDataWalSegmentMetadata::last_checksum`](src/market_data/market_data_segmented.rs#L137) — Checksum of the final frame, or inherited checksum for an empty segment.<br>[`MarketDataWalSegmentMetadata::sealed`](src/market_data/market_data_segmented.rs#L139) — Whether the final frame is SegmentSeal. |
| `struct` [`MarketDataWalManifest`](src/market_data/market_data_segmented.rs#L145) | Rebuilt manifest for a segmented market-data WAL. | [`MarketDataWalManifest::segments`](src/market_data/market_data_segmented.rs#L147) — Ordered segment inventory.<br>[`MarketDataWalManifest::next_sequence`](src/market_data/market_data_segmented.rs#L149) — Next global WAL sequence.<br>[`MarketDataWalManifest::previous_checksum`](src/market_data/market_data_segmented.rs#L151) — Checksum that the next frame must link to. |
| `struct` [`MarketDataWalSegmentIntegrityReport`](src/market_data/market_data_segmented.rs#L157) | Aggregate fail-closed integrity report for a segment root. | [`MarketDataWalSegmentIntegrityReport::valid`](src/market_data/market_data_segmented.rs#L159) — True when every discovered segment and cross-segment link is valid.<br>[`MarketDataWalSegmentIntegrityReport::segments`](src/market_data/market_data_segmented.rs#L161) — Ordered validated segment inventory.<br>[`MarketDataWalSegmentIntegrityReport::records`](src/market_data/market_data_segmented.rs#L163) — Aggregate records.<br>[`MarketDataWalSegmentIntegrityReport::bytes`](src/market_data/market_data_segmented.rs#L165) — Aggregate bytes.<br>[`MarketDataWalSegmentIntegrityReport::checksum_failures`](src/market_data/market_data_segmented.rs#L167) — Checksum/header failures.<br>[`MarketDataWalSegmentIntegrityReport::sequence_failures`](src/market_data/market_data_segmented.rs#L169) — Sequence continuity failures.<br>[`MarketDataWalSegmentIntegrityReport::truncated_tail`](src/market_data/market_data_segmented.rs#L171) — Whether a segment has a truncated tail.<br>[`MarketDataWalSegmentIntegrityReport::last_sequence`](src/market_data/market_data_segmented.rs#L173) — Last valid global sequence. |
| `struct` [`SegmentedMarketDataWalMetrics`](src/market_data/market_data_segmented.rs#L179) | Segmented writer counters. | [`SegmentedMarketDataWalMetrics::wal`](src/market_data/market_data_segmented.rs#L181) — Aggregate frame metrics.<br>[`SegmentedMarketDataWalMetrics::rotations`](src/market_data/market_data_segmented.rs#L183) — Segment rotations.<br>[`SegmentedMarketDataWalMetrics::seals`](src/market_data/market_data_segmented.rs#L185) — Explicit seal frames written.<br>[`SegmentedMarketDataWalMetrics::manifest_writes`](src/market_data/market_data_segmented.rs#L187) — Atomic manifest snapshots installed.<br>[`SegmentedMarketDataWalMetrics::manifest_failures`](src/market_data/market_data_segmented.rs#L189) — Manifest write/sync/rename failures. |
| `struct` [`SegmentedMarketDataWal`](src/market_data/market_data_segmented.rs#L204) | Checksum-linked segmented binary WAL for normalized market-data events. | [`SegmentedMarketDataWal::open`](src/market_data/market_data_segmented.rs#L219) — Opens or creates a segmented normalized market-data WAL.<br>[`SegmentedMarketDataWal::config`](src/market_data/market_data_segmented.rs#L280) — Returns configuration.<br>[`SegmentedMarketDataWal::next_sequence`](src/market_data/market_data_segmented.rs#L285) — Returns the next global sequence.<br>[`SegmentedMarketDataWal::manifest`](src/market_data/market_data_segmented.rs#L290) — Returns a rebuilt in-memory manifest snapshot.<br>[`SegmentedMarketDataWal::metrics`](src/market_data/market_data_segmented.rs#L295) — Returns counters.<br>[`SegmentedMarketDataWal::append_record`](src/market_data/market_data_segmented.rs#L300) — Appends one normalized record, rotating and sealing as needed.<br>[`SegmentedMarketDataWal::seal_active_segment`](src/market_data/market_data_segmented.rs#L347) — Writes an explicit seal frame and atomically refreshes the manifest.<br>[`SegmentedMarketDataWal::sync_data`](src/market_data/market_data_segmented.rs#L362) — Flushes userspace buffers and calls `sync_data` on the active segment.<br>[`SegmentedMarketDataWal::replay`](src/market_data/market_data_segmented.rs#L367) — Replays every segment in global sequence order.<br>[`SegmentedMarketDataWal::replay_filtered`](src/market_data/market_data_segmented.rs#L375) — Replays matching records while validating every segment and link.<br>[`SegmentedMarketDataWal::inspect_root`](src/market_data/market_data_segmented.rs#L422) — Inspects an existing segment root without creating or changing files. |
### [`src/market_data/market_data_writer.rs`](src/market_data/market_data_writer.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`MarketDataWalRecordInput`](src/market_data/market_data_writer.rs#L27) | Owned normalized record accepted by a bounded market-data WAL producer. | [`MarketDataWalRecordInput::new`](src/market_data/market_data_writer.rs#L38) — Creates one owned record input.<br>[`MarketDataWalRecordInput::kind`](src/market_data/market_data_writer.rs#L57) — Returns record kind.<br>[`MarketDataWalRecordInput::provider_sequence`](src/market_data/market_data_writer.rs#L62) — Returns provider sequence.<br>[`MarketDataWalRecordInput::event_sequence`](src/market_data/market_data_writer.rs#L67) — Returns normalized event sequence.<br>[`MarketDataWalRecordInput::ts_exchange_ns`](src/market_data/market_data_writer.rs#L72) — Returns exchange timestamp in nanoseconds.<br>[`MarketDataWalRecordInput::ts_recv_ns`](src/market_data/market_data_writer.rs#L77) — Returns receive timestamp in nanoseconds.<br>[`MarketDataWalRecordInput::payload`](src/market_data/market_data_writer.rs#L82) — Returns encoded payload bytes.<br>[`MarketDataWalRecordInput::payload_len`](src/market_data/market_data_writer.rs#L87) — Returns encoded payload length.<br>[`MarketDataWalRecordInput::into_payload`](src/market_data/market_data_writer.rs#L92) — Consumes the input and returns its payload allocation. |
| `struct` [`BoundedMarketDataWriterConfig`](src/market_data/market_data_writer.rs#L99) | Configuration for [`BoundedMarketDataWalWriter`](src/market_data/market_data_writer.rs#L701). | [`BoundedMarketDataWriterConfig::new`](src/market_data/market_data_writer.rs#L117) — Creates the default bounded writer configuration.<br>[`BoundedMarketDataWriterConfig::with_queue_capacity`](src/market_data/market_data_writer.rs#L122) — Sets maximum queued record count.<br>[`BoundedMarketDataWriterConfig::with_max_queued_payload_bytes`](src/market_data/market_data_writer.rs#L128) — Sets maximum aggregate payload bytes waiting in the queue.<br>[`BoundedMarketDataWriterConfig::with_thread_name`](src/market_data/market_data_writer.rs#L134) — Sets the background thread name.<br>[`BoundedMarketDataWriterConfig::queue_capacity`](src/market_data/market_data_writer.rs#L140) — Returns maximum queued record count.<br>[`BoundedMarketDataWriterConfig::max_queued_payload_bytes`](src/market_data/market_data_writer.rs#L145) — Returns maximum aggregate queued payload bytes.<br>[`BoundedMarketDataWriterConfig::thread_name`](src/market_data/market_data_writer.rs#L150) — Returns background thread name. |
| `enum` [`MarketDataWriterTryError`](src/market_data/market_data_writer.rs#L158) | Nonblocking append failure that returns ownership of the rejected record. | [`MarketDataWriterTryError::Full`](src/market_data/market_data_writer.rs#L160) — Record-count capacity is exhausted.<br>[`MarketDataWriterTryError::BytesFull`](src/market_data/market_data_writer.rs#L162) — Aggregate queued payload-byte capacity is exhausted.<br>[`MarketDataWriterTryError::PayloadTooLarge`](src/market_data/market_data_writer.rs#L164) — Payload exceeds the WAL record limit.<br>[`MarketDataWriterTryError::ReservedRecordKind`](src/market_data/market_data_writer.rs#L166) — Segment seals are controlled by the WAL rotation lifecycle.<br>[`MarketDataWriterTryError::Stopped`](src/market_data/market_data_writer.rs#L168) — Writer no longer accepts records.<br>[`MarketDataWriterTryError::into_input`](src/market_data/market_data_writer.rs#L173) — Returns the rejected input for retry, alternate persistence, or reuse. |
| `enum` [`NormalizedMarketDataWriterTryError`](src/market_data/market_data_writer.rs#L202) | Nonblocking typed-event admission failure that returns the canonical event. | [`NormalizedMarketDataWriterTryError::Full`](src/market_data/market_data_writer.rs#L204) — Record-count capacity is exhausted.<br>[`NormalizedMarketDataWriterTryError::BytesFull`](src/market_data/market_data_writer.rs#L206) — Aggregate queued payload-byte capacity is exhausted.<br>[`NormalizedMarketDataWriterTryError::PayloadTooLarge`](src/market_data/market_data_writer.rs#L208) — Encoded event exceeds the WAL record limit.<br>[`NormalizedMarketDataWriterTryError::InvalidInput`](src/market_data/market_data_writer.rs#L210) — Event cannot be represented by the normalized payload codec.<br>[`NormalizedMarketDataWriterTryError::Stopped`](src/market_data/market_data_writer.rs#L217) — Writer no longer accepts records.<br>[`NormalizedMarketDataWriterTryError::into_input`](src/market_data/market_data_writer.rs#L222) — Returns the rejected canonical input.<br>[`NormalizedMarketDataWriterTryError::codec_error`](src/market_data/market_data_writer.rs#L233) — Returns the codec cause for an invalid input. |
| `enum` [`MarketDataWriterControlError`](src/market_data/market_data_writer.rs#L266) | Control-plane failure from a flush or shutdown barrier. | [`MarketDataWriterControlError::WorkerStopped`](src/market_data/market_data_writer.rs#L268) — Worker has stopped or disconnected.<br>[`MarketDataWriterControlError::Persistence`](src/market_data/market_data_writer.rs#L270) — WAL append or sync failed.<br>[`MarketDataWriterControlError::WorkerPanicked`](src/market_data/market_data_writer.rs#L272) — Worker thread panicked outside its guarded loop. |
| `struct` [`BoundedMarketDataWriterMetrics`](src/market_data/market_data_writer.rs#L292) | Lock-free metrics snapshot for the bounded writer. | [`BoundedMarketDataWriterMetrics::accepted_records`](src/market_data/market_data_writer.rs#L294) — Inputs accepted by the bounded queue.<br>[`BoundedMarketDataWriterMetrics::accepted_payload_bytes`](src/market_data/market_data_writer.rs#L296) — Accepted payload bytes.<br>[`BoundedMarketDataWriterMetrics::written_records`](src/market_data/market_data_writer.rs#L298) — Records successfully appended.<br>[`BoundedMarketDataWriterMetrics::written_payload_bytes`](src/market_data/market_data_writer.rs#L300) — Successfully appended payload bytes.<br>[`BoundedMarketDataWriterMetrics::latest_accepted_ts_recv_ns`](src/market_data/market_data_writer.rs#L302) — Highest local receive timestamp accepted by the queue.<br>[`BoundedMarketDataWriterMetrics::latest_written_ts_recv_ns`](src/market_data/market_data_writer.rs#L304) — Highest local receive timestamp successfully appended.<br>[`BoundedMarketDataWriterMetrics::event_time_lag_ns`](src/market_data/market_data_writer.rs#L306) — Event-time backlog between accepted and written receive timestamps.<br>[`BoundedMarketDataWriterMetrics::abandoned_records`](src/market_data/market_data_writer.rs#L308) — Inputs abandoned after a worker failure.<br>[`BoundedMarketDataWriterMetrics::abandoned_payload_bytes`](src/market_data/market_data_writer.rs#L310) — Payload bytes abandoned after a worker failure.<br>[`BoundedMarketDataWriterMetrics::queue_depth`](src/market_data/market_data_writer.rs#L312) — Current queued record count, excluding the record being written.<br>[`BoundedMarketDataWriterMetrics::queue_high_watermark`](src/market_data/market_data_writer.rs#L314) — Highest observed queued record count.<br>[`BoundedMarketDataWriterMetrics::queued_payload_bytes`](src/market_data/market_data_writer.rs#L316) — Current queued payload bytes, excluding the record being written.<br>[`BoundedMarketDataWriterMetrics::queued_payload_high_watermark`](src/market_data/market_data_writer.rs#L318) — Highest observed queued payload bytes.<br>[`BoundedMarketDataWriterMetrics::full_rejections`](src/market_data/market_data_writer.rs#L320) — Record-capacity rejections.<br>[`BoundedMarketDataWriterMetrics::bytes_full_rejections`](src/market_data/market_data_writer.rs#L322) — Payload-byte-capacity rejections.<br>[`BoundedMarketDataWriterMetrics::payload_too_large_rejections`](src/market_data/market_data_writer.rs#L324) — Per-record payload-limit rejections.<br>[`BoundedMarketDataWriterMetrics::reserved_kind_rejections`](src/market_data/market_data_writer.rs#L326) — Writer-reserved record-kind rejections.<br>[`BoundedMarketDataWriterMetrics::invalid_normalized_rejections`](src/market_data/market_data_writer.rs#L328) — Canonical events rejected because their identifiers are not encodable.<br>[`BoundedMarketDataWriterMetrics::stopped_rejections`](src/market_data/market_data_writer.rs#L330) — Rejections after stop or failure.<br>[`BoundedMarketDataWriterMetrics::write_failures`](src/market_data/market_data_writer.rs#L332) — WAL append failures.<br>[`BoundedMarketDataWriterMetrics::sync_failures`](src/market_data/market_data_writer.rs#L334) — WAL sync failures.<br>[`BoundedMarketDataWriterMetrics::flushes`](src/market_data/market_data_writer.rs#L336) — Successful explicit flush or shutdown sync barriers.<br>[`BoundedMarketDataWriterMetrics::last_written_sequence`](src/market_data/market_data_writer.rs#L338) — Most recent appended global WAL sequence.<br>[`BoundedMarketDataWriterMetrics::last_synced_sequence`](src/market_data/market_data_writer.rs#L340) — Most recent sequence covered by a known sync barrier.<br>[`BoundedMarketDataWriterMetrics::degraded`](src/market_data/market_data_writer.rs#L342) — Whether persistence has failed.<br>[`BoundedMarketDataWriterMetrics::stopped`](src/market_data/market_data_writer.rs#L344) — Whether the worker no longer accepts work.<br>[`BoundedMarketDataWriterMetrics::worker_panics`](src/market_data/market_data_writer.rs#L346) — Guarded worker panics. |
| `struct` [`MarketDataWalProducer`](src/market_data/market_data_writer.rs#L484) | Cloneable nonblocking producer for a bounded market-data WAL writer. | [`MarketDataWalProducer::try_append_owned`](src/market_data/market_data_writer.rs#L497) — Attempts to enqueue an owned record without blocking.<br>[`MarketDataWalProducer::try_append_copy`](src/market_data/market_data_writer.rs#L573) — Copies and attempts to enqueue one record without blocking.<br>[`MarketDataWalProducer::try_append_normalized_owned`](src/market_data/market_data_writer.rs#L597) — Attempts to enqueue an owned canonical book/trade event without encoding or waiting on the caller thread.<br>[`MarketDataWalProducer::metrics`](src/market_data/market_data_writer.rs#L679) — Returns a lock-free writer metrics snapshot.<br>[`MarketDataWalProducer::last_error`](src/market_data/market_data_writer.rs#L684) — Returns the latest persistence failure text, if any.<br>[`MarketDataWalProducer::queue_capacity`](src/market_data/market_data_writer.rs#L689) — Returns configured record queue capacity.<br>[`MarketDataWalProducer::max_queued_payload_bytes`](src/market_data/market_data_writer.rs#L694) — Returns configured queued payload-byte capacity. |
| `struct` [`BoundedMarketDataWalWriter`](src/market_data/market_data_writer.rs#L701) | Single-owner segmented WAL worker with bounded nonblocking producers. | [`BoundedMarketDataWalWriter::start`](src/market_data/market_data_writer.rs#L712) — Opens the segmented WAL and starts its background writer.<br>[`BoundedMarketDataWalWriter::producer`](src/market_data/market_data_writer.rs#L738) — Returns a cloneable nonblocking producer handle.<br>[`BoundedMarketDataWalWriter::try_append_owned`](src/market_data/market_data_writer.rs#L743) — Attempts to enqueue an owned record without blocking.<br>[`BoundedMarketDataWalWriter::try_append_copy`](src/market_data/market_data_writer.rs#L751) — Copies and attempts to enqueue one record without blocking.<br>[`BoundedMarketDataWalWriter::try_append_normalized_owned`](src/market_data/market_data_writer.rs#L771) — Attempts to enqueue an owned canonical event for worker-side encoding.<br>[`BoundedMarketDataWalWriter::flush`](src/market_data/market_data_writer.rs#L782) — Waits for all earlier records and synchronizes the active segment.<br>[`BoundedMarketDataWalWriter::metrics`](src/market_data/market_data_writer.rs#L787) — Returns a lock-free writer metrics snapshot.<br>[`BoundedMarketDataWalWriter::last_error`](src/market_data/market_data_writer.rs#L792) — Returns the latest persistence failure text, if any.<br>[`BoundedMarketDataWalWriter::shutdown`](src/market_data/market_data_writer.rs#L799) — Stops admission, drains earlier submissions, syncs, and joins the worker. |
### [`src/market_data/normalized_codec.rs`](src/market_data/normalized_codec.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`NormalizedMarketDataRecordInput`](src/market_data/normalized_codec.rs#L23) | Owned canonical event accepted by normalized persistence writers. | [`NormalizedMarketDataRecordInput::Book`](src/market_data/normalized_codec.rs#L25) — Canonical level-2 book update.<br>[`NormalizedMarketDataRecordInput::Trade`](src/market_data/normalized_codec.rs#L32) — Canonical trade print.<br>[`NormalizedMarketDataRecordInput::book`](src/market_data/normalized_codec.rs#L42) — Creates an input from a canonical book update.<br>[`NormalizedMarketDataRecordInput::book_with_quality`](src/market_data/normalized_codec.rs#L47) — Creates a book input with the live data-quality flags.<br>[`NormalizedMarketDataRecordInput::trade`](src/market_data/normalized_codec.rs#L55) — Creates an input from a canonical trade print.<br>[`NormalizedMarketDataRecordInput::trade_with_quality`](src/market_data/normalized_codec.rs#L60) — Creates a trade input with the live data-quality flags.<br>[`NormalizedMarketDataRecordInput::record_kind`](src/market_data/normalized_codec.rs#L68) — Returns the enclosing WAL record kind.<br>[`NormalizedMarketDataRecordInput::sequence`](src/market_data/normalized_codec.rs#L76) — Returns provider/event sequence carried by the canonical event.<br>[`NormalizedMarketDataRecordInput::ts_exchange_ns`](src/market_data/normalized_codec.rs#L84) — Returns exchange timestamp in nanoseconds.<br>[`NormalizedMarketDataRecordInput::ts_recv_ns`](src/market_data/normalized_codec.rs#L92) — Returns local receive timestamp in nanoseconds.<br>[`NormalizedMarketDataRecordInput::quality_flags_bits`](src/market_data/normalized_codec.rs#L100) — Returns live data-quality flag bits persisted with the event.<br>[`NormalizedMarketDataRecordInput::encoded_len`](src/market_data/normalized_codec.rs#L115) — Returns exact encoded payload length.<br>[`NormalizedMarketDataRecordInput::encode_into`](src/market_data/normalized_codec.rs#L125) — Encodes into reusable caller-owned storage.<br>[`NormalizedMarketDataRecordInput::symbol`](src/market_data/normalized_codec.rs#L167) — Returns the canonical event symbol. |
| `enum` [`NormalizedMarketDataCodecError`](src/market_data/normalized_codec.rs#L178) | Fail-closed normalized event codec error. | [`NormalizedMarketDataCodecError::VenueTooLong`](src/market_data/normalized_codec.rs#L180) — Venue identifier exceeds the format or explicitly requested byte bound.<br>[`NormalizedMarketDataCodecError::SymbolTooLong`](src/market_data/normalized_codec.rs#L182) — Symbol identifier exceeds the format or explicitly requested byte bound.<br>[`NormalizedMarketDataCodecError::TruncatedHeader`](src/market_data/normalized_codec.rs#L184) — Payload is shorter than the fixed version-1 header.<br>[`NormalizedMarketDataCodecError::InvalidMagic`](src/market_data/normalized_codec.rs#L186) — Payload magic is not a normalized Orderflow event.<br>[`NormalizedMarketDataCodecError::UnsupportedVersion`](src/market_data/normalized_codec.rs#L188) — Payload version is unsupported.<br>[`NormalizedMarketDataCodecError::NonzeroReservedByte`](src/market_data/normalized_codec.rs#L190) — Reserved header byte is nonzero.<br>[`NormalizedMarketDataCodecError::KindMismatch`](src/market_data/normalized_codec.rs#L192) — Payload kind disagrees with the enclosing WAL record kind.<br>[`NormalizedMarketDataCodecError::InvalidSide`](src/market_data/normalized_codec.rs#L194) — Encoded side discriminant is invalid.<br>[`NormalizedMarketDataCodecError::InvalidAction`](src/market_data/normalized_codec.rs#L196) — Encoded book-action discriminant is invalid.<br>[`NormalizedMarketDataCodecError::InvalidLength`](src/market_data/normalized_codec.rs#L198) — Encoded payload length disagrees with identifier lengths.<br>[`NormalizedMarketDataCodecError::InvalidUtf8`](src/market_data/normalized_codec.rs#L200) — Venue or symbol bytes are not valid UTF-8. |
| `function` [`decode_normalized_market_data_record`](src/market_data/normalized_codec.rs#L240) | Decodes one canonical event from a validated WAL frame. | No public members. |
| `function` [`decode_normalized_market_data_record_bounded`](src/market_data/normalized_codec.rs#L253) | Decodes a normalized event with an explicit byte bound per symbol component. | No public members. |
### [`src/market_data/raw_capture.rs`](src/market_data/raw_capture.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`RawCaptureTimestampSource`](src/market_data/raw_capture.rs#L26) | Source of the receive timestamp attached to a raw provider message. | [`RawCaptureTimestampSource::Unknown`](src/market_data/raw_capture.rs#L29) — Timestamp provenance is unavailable or provider-specific.<br>[`RawCaptureTimestampSource::Userspace`](src/market_data/raw_capture.rs#L31) — Timestamp was sampled by the userspace adapter.<br>[`RawCaptureTimestampSource::KernelSoftware`](src/market_data/raw_capture.rs#L33) — Timestamp was generated in the kernel receive path.<br>[`RawCaptureTimestampSource::Hardware`](src/market_data/raw_capture.rs#L35) — Timestamp was generated by supported network hardware. |
| `struct` [`RawCaptureFlags`](src/market_data/raw_capture.rs#L53) | Stable flags describing the provider-native payload representation. | [`RawCaptureFlags::COMPRESSED`](src/market_data/raw_capture.rs#L57) — Payload bytes are compressed with a stream-configured codec.<br>[`RawCaptureFlags::ENCRYPTED`](src/market_data/raw_capture.rs#L59) — Payload bytes are encrypted with a stream-configured key.<br>[`RawCaptureFlags::REDACTED`](src/market_data/raw_capture.rs#L61) — Sensitive fields were redacted before capture.<br>[`RawCaptureFlags::TRUNCATED`](src/market_data/raw_capture.rs#L63) — Provider message was intentionally truncated before capture.<br>[`RawCaptureFlags::empty`](src/market_data/raw_capture.rs#L66) — Creates an empty flag set.<br>[`RawCaptureFlags::from_bits`](src/market_data/raw_capture.rs#L71) — Creates a flag set from raw bits, rejecting unknown bits.<br>[`RawCaptureFlags::bits`](src/market_data/raw_capture.rs#L80) — Returns raw flag bits.<br>[`RawCaptureFlags::contains`](src/market_data/raw_capture.rs#L85) — Returns whether every flag in other is set.<br>[`RawCaptureFlags::union`](src/market_data/raw_capture.rs#L90) — Returns the union of two flag sets. |
| `struct` [`RawCaptureMetadata`](src/market_data/raw_capture.rs#L98) | Fixed provider/session identity stored ahead of each native payload. | [`RawCaptureMetadata::provider_id`](src/market_data/raw_capture.rs#L100) — Stable provider identifier selected by the host.<br>[`RawCaptureMetadata::adapter_id`](src/market_data/raw_capture.rs#L102) — Stable adapter-instance identifier selected by the host.<br>[`RawCaptureMetadata::connection_id`](src/market_data/raw_capture.rs#L104) — Connection or provider-session identifier.<br>[`RawCaptureMetadata::subscription_id`](src/market_data/raw_capture.rs#L106) — Subscription identifier, or zero when unavailable.<br>[`RawCaptureMetadata::venue_id`](src/market_data/raw_capture.rs#L108) — Stable venue identifier, or zero when unavailable.<br>[`RawCaptureMetadata::instrument_id`](src/market_data/raw_capture.rs#L110) — Stable provider-native instrument identifier, or zero when unavailable.<br>[`RawCaptureMetadata::timestamp_source`](src/market_data/raw_capture.rs#L112) — Provenance of the outer WAL receive timestamp.<br>[`RawCaptureMetadata::flags`](src/market_data/raw_capture.rs#L114) — Payload representation and handling flags.<br>[`RawCaptureMetadata::new`](src/market_data/raw_capture.rs#L119) — Creates source metadata with optional correlation fields unset.<br>[`RawCaptureMetadata::with_subscription_id`](src/market_data/raw_capture.rs#L133) — Sets the provider subscription identifier.<br>[`RawCaptureMetadata::with_venue_id`](src/market_data/raw_capture.rs#L139) — Sets the host venue dictionary identifier.<br>[`RawCaptureMetadata::with_instrument_id`](src/market_data/raw_capture.rs#L145) — Sets the provider-native instrument dictionary identifier.<br>[`RawCaptureMetadata::with_timestamp_source`](src/market_data/raw_capture.rs#L151) — Sets receive-timestamp provenance.<br>[`RawCaptureMetadata::with_flags`](src/market_data/raw_capture.rs#L160) — Sets payload representation and handling flags. |
| `enum` [`RawCaptureDecodeError`](src/market_data/raw_capture.rs#L169) | Error returned while validating or decoding a raw-capture envelope. | [`RawCaptureDecodeError::WrongRecordKind`](src/market_data/raw_capture.rs#L171) — WAL record is not a provider-native raw message.<br>[`RawCaptureDecodeError::TruncatedHeader`](src/market_data/raw_capture.rs#L173) — Envelope is shorter than its fixed header.<br>[`RawCaptureDecodeError::InvalidMagic`](src/market_data/raw_capture.rs#L175) — Envelope magic does not identify Orderflow raw capture.<br>[`RawCaptureDecodeError::UnsupportedVersion`](src/market_data/raw_capture.rs#L177) — Envelope schema version is unsupported.<br>[`RawCaptureDecodeError::InvalidHeaderLength`](src/market_data/raw_capture.rs#L179) — Encoded header length is invalid.<br>[`RawCaptureDecodeError::InvalidTimestampSource`](src/market_data/raw_capture.rs#L181) — Timestamp source discriminant is unknown.<br>[`RawCaptureDecodeError::InvalidFlags`](src/market_data/raw_capture.rs#L183) — Payload flags contain unknown bits.<br>[`RawCaptureDecodeError::NonzeroReservedBytes`](src/market_data/raw_capture.rs#L185) — Reserved header bytes are nonzero. |
| `struct` [`RawCaptureInputError`](src/market_data/raw_capture.rs#L220) | Invalid pre-encoded capture input with its allocation preserved. | [`RawCaptureInputError::error`](src/market_data/raw_capture.rs#L227) — Returns the envelope validation failure.<br>[`RawCaptureInputError::encoded_payload`](src/market_data/raw_capture.rs#L232) — Returns the rejected encoded allocation.<br>[`RawCaptureInputError::into_parts`](src/market_data/raw_capture.rs#L237) — Consumes the error and returns its cause and reusable allocation. |
| `function` [`prepare_raw_capture_payload`](src/market_data/raw_capture.rs#L259) | Appends a fixed raw-capture envelope header to a caller-owned buffer. | No public members. |
| `function` [`encode_raw_capture_payload_into`](src/market_data/raw_capture.rs#L278) | Encodes one raw-capture envelope into reusable caller-owned storage. | No public members. |
| `struct` [`RawCaptureRecordInput`](src/market_data/raw_capture.rs#L289) | Owned provider-native record accepted by a bounded raw-capture producer. | [`RawCaptureRecordInput::copy_from_slice`](src/market_data/raw_capture.rs#L296) — Copies provider bytes into a versioned capture envelope.<br>[`RawCaptureRecordInput::from_encoded_payload`](src/market_data/raw_capture.rs#L318) — Consumes a pre-encoded envelope without copying its provider payload.<br>[`RawCaptureRecordInput::metadata`](src/market_data/raw_capture.rs#L363) — Returns capture metadata.<br>[`RawCaptureRecordInput::provider_sequence`](src/market_data/raw_capture.rs#L368) — Returns provider-native sequence, or zero when unavailable.<br>[`RawCaptureRecordInput::ts_exchange_ns`](src/market_data/raw_capture.rs#L373) — Returns exchange timestamp in nanoseconds, or zero when unavailable.<br>[`RawCaptureRecordInput::ts_recv_ns`](src/market_data/raw_capture.rs#L378) — Returns receive timestamp in nanoseconds.<br>[`RawCaptureRecordInput::provider_payload`](src/market_data/raw_capture.rs#L383) — Returns provider-native payload bytes without the capture envelope.<br>[`RawCaptureRecordInput::encoded_len`](src/market_data/raw_capture.rs#L388) — Returns encoded envelope bytes counted against writer queue limits.<br>[`RawCaptureRecordInput::into_encoded_payload`](src/market_data/raw_capture.rs#L393) — Consumes the record and returns its reusable encoded allocation. |
| `struct` [`RawCaptureRecord`](src/market_data/raw_capture.rs#L401) | Decoded provider-native capture record returned by replay tooling. | [`RawCaptureRecord::capture_sequence`](src/market_data/raw_capture.rs#L403) — Globally ordered capture sequence assigned by the WAL.<br>[`RawCaptureRecord::metadata`](src/market_data/raw_capture.rs#L405) — Provider/session identity and payload flags.<br>[`RawCaptureRecord::provider_sequence`](src/market_data/raw_capture.rs#L407) — Provider-native sequence, or zero when unavailable.<br>[`RawCaptureRecord::ts_exchange_ns`](src/market_data/raw_capture.rs#L409) — Exchange timestamp in nanoseconds, or zero when unavailable.<br>[`RawCaptureRecord::ts_recv_ns`](src/market_data/raw_capture.rs#L411) — Local receive timestamp in nanoseconds.<br>[`RawCaptureRecord::payload`](src/market_data/raw_capture.rs#L413) — Provider-native message bytes. |
| `enum` [`RawCaptureTryError`](src/market_data/raw_capture.rs#L439) | Nonblocking raw-capture rejection that returns the original record. | [`RawCaptureTryError::Full`](src/market_data/raw_capture.rs#L441) — Record-count queue capacity is exhausted.<br>[`RawCaptureTryError::BytesFull`](src/market_data/raw_capture.rs#L443) — Aggregate queued-byte capacity is exhausted.<br>[`RawCaptureTryError::PayloadTooLarge`](src/market_data/raw_capture.rs#L445) — Encoded capture exceeds the configured WAL payload limit.<br>[`RawCaptureTryError::Stopped`](src/market_data/raw_capture.rs#L447) — Capture writer no longer accepts records.<br>[`RawCaptureTryError::into_input`](src/market_data/raw_capture.rs#L452) — Returns the rejected input for retry, alternate storage, or pooling. |
| `struct` [`RawCaptureProducer`](src/market_data/raw_capture.rs#L496) | Cloneable nonblocking producer for provider-native capture. | [`RawCaptureProducer::try_capture_owned`](src/market_data/raw_capture.rs#L502) — Attempts to enqueue an owned capture without waiting for queue space.<br>[`RawCaptureProducer::try_capture_copy`](src/market_data/raw_capture.rs#L513) — Copies and attempts to enqueue provider-native bytes.<br>[`RawCaptureProducer::metrics`](src/market_data/raw_capture.rs#L531) — Returns lock-free queue, write, sync, and failure metrics.<br>[`RawCaptureProducer::last_error`](src/market_data/raw_capture.rs#L536) — Returns the latest persistence failure text, if any. |
| `struct` [`BoundedRawCaptureWriter`](src/market_data/raw_capture.rs#L543) | Bounded provider-native capture writer backed by a segmented WAL. | [`BoundedRawCaptureWriter::start`](src/market_data/raw_capture.rs#L553) — Opens a capture root and starts its single-owner writer thread.<br>[`BoundedRawCaptureWriter::producer`](src/market_data/raw_capture.rs#L563) — Returns a cloneable nonblocking capture producer.<br>[`BoundedRawCaptureWriter::try_capture_owned`](src/market_data/raw_capture.rs#L570) — Attempts to enqueue an owned capture without waiting for queue space.<br>[`BoundedRawCaptureWriter::flush`](src/market_data/raw_capture.rs#L580) — Waits for earlier captures and synchronizes the active segment.<br>[`BoundedRawCaptureWriter::metrics`](src/market_data/raw_capture.rs#L585) — Returns lock-free queue, write, sync, and failure metrics.<br>[`BoundedRawCaptureWriter::last_error`](src/market_data/raw_capture.rs#L590) — Returns the latest persistence failure text, if any.<br>[`BoundedRawCaptureWriter::shutdown`](src/market_data/raw_capture.rs#L595) — Stops admission, drains captures, syncs, and joins the writer thread. |
### [`src/recovery/bounded_replay.rs`](src/recovery/bounded_replay.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`MarketDataWalReadAnchor`](src/recovery/bounded_replay.rs#L15) | Trusted starting point for a WAL file or retained segment. | [`MarketDataWalReadAnchor::new`](src/recovery/bounded_replay.rs#L24) — Creates a trusted nonzero next sequence and preceding frame checksum.<br>[`MarketDataWalReadAnchor::next_sequence`](src/recovery/bounded_replay.rs#L34) — Returns the next frame sequence required by this anchor.<br>[`MarketDataWalReadAnchor::previous_checksum`](src/recovery/bounded_replay.rs#L38) — Returns the preceding checksum required by this anchor. |
| `struct` [`MarketDataWalReadLimits`](src/recovery/bounded_replay.rs#L56) | Validated file-snapshot and materialization limits. | [`MarketDataWalReadLimits::new`](src/recovery/bounded_replay.rs#L67) — Validates scan bytes, matched record count and total copied payload bytes. |
| `struct` [`BoundedMarketDataWalRead`](src/recovery/bounded_replay.rs#L85) | A fully validated WAL snapshot and its bounded selected records. | [`BoundedMarketDataWalRead::records`](src/recovery/bounded_replay.rs#L93) — Borrows selected records in verified global sequence order.<br>[`BoundedMarketDataWalRead::into_records`](src/recovery/bounded_replay.rs#L97) — Transfers selected records without cloning payloads.<br>[`BoundedMarketDataWalRead::next_anchor`](src/recovery/bounded_replay.rs#L101) — Returns the verified anchor for the next segment.<br>[`BoundedMarketDataWalRead::scanned_bytes`](src/recovery/bounded_replay.rs#L105) — Returns bytes scanned, including unmatched frames.<br>[`BoundedMarketDataWalRead::scanned_records`](src/recovery/bounded_replay.rs#L109) — Returns frames scanned, including unmatched frames. |
| `function` [`read_market_data_wal_bounded`](src/recovery/bounded_replay.rs#L127) | Reads a regular WAL file without creating it or opening it for append. | No public members. |
### [`src/recovery/checkpoint.rs`](src/recovery/checkpoint.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`MarketDataCheckpointConfig`](src/recovery/checkpoint.rs#L14) | Configuration for [`FileMarketDataCheckpointStore`](src/recovery/checkpoint.rs#L197). | [`MarketDataCheckpointConfig::new`](src/recovery/checkpoint.rs#L22) — Creates checkpoint config rooted at root.<br>[`MarketDataCheckpointConfig::with_retain_last`](src/recovery/checkpoint.rs#L33) — Sets how many recent checkpoints to retain per venue/symbol.<br>[`MarketDataCheckpointConfig::with_sync_on_save`](src/recovery/checkpoint.rs#L39) — Sets whether each saved checkpoint calls `sync_data`.<br>[`MarketDataCheckpointConfig::root`](src/recovery/checkpoint.rs#L45) — Returns the configured checkpoint root.<br>[`MarketDataCheckpointConfig::retain_last`](src/recovery/checkpoint.rs#L50) — Returns the number of recent checkpoints retained per venue/symbol.<br>[`MarketDataCheckpointConfig::sync_on_save`](src/recovery/checkpoint.rs#L55) — Returns whether saved checkpoint files are synced before rename. |
| `struct` [`MarketDataCheckpoint`](src/recovery/checkpoint.rs#L63) | Opaque market-data checkpoint payload and sequence anchors. | [`MarketDataCheckpoint::id`](src/recovery/checkpoint.rs#L65) — Checkpoint identifier.<br>[`MarketDataCheckpoint::kind`](src/recovery/checkpoint.rs#L67) — Checkpoint payload category.<br>[`MarketDataCheckpoint::venue`](src/recovery/checkpoint.rs#L69) — Venue name associated with the checkpoint.<br>[`MarketDataCheckpoint::symbol`](src/recovery/checkpoint.rs#L71) — Symbol name associated with the checkpoint.<br>[`MarketDataCheckpoint::wal_sequence`](src/recovery/checkpoint.rs#L73) — Last applied market-data WAL sequence.<br>[`MarketDataCheckpoint::provider_sequence`](src/recovery/checkpoint.rs#L75) — Last applied provider-native sequence when known.<br>[`MarketDataCheckpoint::event_sequence`](src/recovery/checkpoint.rs#L77) — Last applied normalized event sequence when known.<br>[`MarketDataCheckpoint::created_ns`](src/recovery/checkpoint.rs#L79) — Checkpoint creation timestamp in nanoseconds since Unix epoch.<br>[`MarketDataCheckpoint::payload_version`](src/recovery/checkpoint.rs#L81) — User payload schema/version tag.<br>[`MarketDataCheckpoint::payload`](src/recovery/checkpoint.rs#L83) — Opaque encoded checkpoint payload.<br>[`MarketDataCheckpoint::new`](src/recovery/checkpoint.rs#L88) — Creates an opaque checkpoint payload with sequence anchor.<br>[`MarketDataCheckpoint::with_id`](src/recovery/checkpoint.rs#L110) — Sets checkpoint id.<br>[`MarketDataCheckpoint::with_provider_sequence`](src/recovery/checkpoint.rs#L116) — Sets provider-native sequence anchor.<br>[`MarketDataCheckpoint::with_event_sequence`](src/recovery/checkpoint.rs#L122) — Sets normalized event sequence anchor.<br>[`MarketDataCheckpoint::with_created_ns`](src/recovery/checkpoint.rs#L128) — Sets creation timestamp in nanoseconds since Unix epoch.<br>[`MarketDataCheckpoint::with_payload_version`](src/recovery/checkpoint.rs#L134) — Sets opaque payload version. |
| `struct` [`MarketDataCheckpointManifest`](src/recovery/checkpoint.rs#L143) | Metadata for a persisted market-data checkpoint. | [`MarketDataCheckpointManifest::id`](src/recovery/checkpoint.rs#L145) — Checkpoint identifier.<br>[`MarketDataCheckpointManifest::kind`](src/recovery/checkpoint.rs#L147) — Checkpoint payload category.<br>[`MarketDataCheckpointManifest::venue`](src/recovery/checkpoint.rs#L149) — Venue name associated with the checkpoint.<br>[`MarketDataCheckpointManifest::symbol`](src/recovery/checkpoint.rs#L151) — Symbol name associated with the checkpoint.<br>[`MarketDataCheckpointManifest::wal_sequence`](src/recovery/checkpoint.rs#L153) — Last applied market-data WAL sequence.<br>[`MarketDataCheckpointManifest::provider_sequence`](src/recovery/checkpoint.rs#L155) — Last applied provider-native sequence when known.<br>[`MarketDataCheckpointManifest::event_sequence`](src/recovery/checkpoint.rs#L157) — Last applied normalized event sequence when known.<br>[`MarketDataCheckpointManifest::created_ns`](src/recovery/checkpoint.rs#L159) — Checkpoint creation timestamp in nanoseconds since Unix epoch.<br>[`MarketDataCheckpointManifest::payload_version`](src/recovery/checkpoint.rs#L161) — User payload schema/version tag.<br>[`MarketDataCheckpointManifest::payload_bytes`](src/recovery/checkpoint.rs#L163) — Opaque payload byte length.<br>[`MarketDataCheckpointManifest::checksum`](src/recovery/checkpoint.rs#L165) — Checksum over checkpoint header and payload.<br>[`MarketDataCheckpointManifest::path`](src/recovery/checkpoint.rs#L167) — Checkpoint file path. |
| `struct` [`MarketDataCheckpointValidation`](src/recovery/checkpoint.rs#L173) | Integrity report for one persisted market-data checkpoint. | [`MarketDataCheckpointValidation::valid`](src/recovery/checkpoint.rs#L175) — True when header, version, checksum, and payload length validate.<br>[`MarketDataCheckpointValidation::manifest`](src/recovery/checkpoint.rs#L177) — Manifest decoded from the checkpoint header when available.<br>[`MarketDataCheckpointValidation::checksum_failures`](src/recovery/checkpoint.rs#L179) — Number of checksum failures.<br>[`MarketDataCheckpointValidation::truncated`](src/recovery/checkpoint.rs#L181) — True when the checkpoint file ends before the declared payload length. |
| `struct` [`FileMarketDataCheckpointStore`](src/recovery/checkpoint.rs#L197) | File-backed store for opaque market-data checkpoints. | [`FileMarketDataCheckpointStore::open`](src/recovery/checkpoint.rs#L203) — Opens or creates a checkpoint store root.<br>[`FileMarketDataCheckpointStore::config`](src/recovery/checkpoint.rs#L209) — Returns the checkpoint store configuration.<br>[`FileMarketDataCheckpointStore::save_checkpoint`](src/recovery/checkpoint.rs#L217) — Saves a checkpoint and returns its manifest.<br>[`FileMarketDataCheckpointStore::load_checkpoint`](src/recovery/checkpoint.rs#L294) — Loads a checkpoint by id.<br>[`FileMarketDataCheckpointStore::load_checkpoint_bounded`](src/recovery/checkpoint.rs#L312) — Loads a checkpoint under an explicit payload allocation bound.<br>[`FileMarketDataCheckpointStore::load_latest`](src/recovery/checkpoint.rs#L329) — Loads the latest valid checkpoint, optionally filtered by kind.<br>[`FileMarketDataCheckpointStore::list_checkpoints`](src/recovery/checkpoint.rs#L350) — Lists checkpoint manifests for one venue/symbol ordered by id.<br>[`FileMarketDataCheckpointStore::validate_checkpoint`](src/recovery/checkpoint.rs#L366) — Validates one checkpoint file.<br>[`FileMarketDataCheckpointStore::prune_old`](src/recovery/checkpoint.rs#L377) — Prunes old checkpoints, keeping the newest retainlast by id. |
| `enum` [`MarketDataRecoveryStatus`](src/recovery/checkpoint.rs#L416) | Recovery status for market-data checkpoint plus WAL restore planning. | [`MarketDataRecoveryStatus::CleanReplay`](src/recovery/checkpoint.rs#L419) — WAL and checkpoint inputs permit deterministic recovery.<br>[`MarketDataRecoveryStatus::NoCheckpoint`](src/recovery/checkpoint.rs#L421) — No checkpoint is available.<br>[`MarketDataRecoveryStatus::ReplayWithGaps`](src/recovery/checkpoint.rs#L423) — WAL contains sequence gaps after the selected checkpoint.<br>[`MarketDataRecoveryStatus::CorruptWal`](src/recovery/checkpoint.rs#L425) — WAL contains checksum, magic, version, or checksum-link failures.<br>[`MarketDataRecoveryStatus::TruncatedWalTail`](src/recovery/checkpoint.rs#L427) — WAL ends with an incomplete frame.<br>[`MarketDataRecoveryStatus::NeedsFreshSnapshot`](src/recovery/checkpoint.rs#L429) — Host must request a fresh provider snapshot before strategy submission.<br>[`MarketDataRecoveryStatus::Impossible`](src/recovery/checkpoint.rs#L431) — Recovery policy cannot safely restore this stream. |
| `enum` [`MarketDataRecoveryAction`](src/recovery/checkpoint.rs#L437) | Host action selected by market-data recovery planning. | [`MarketDataRecoveryAction::RestoreCheckpoint`](src/recovery/checkpoint.rs#L439) — Restore the selected checkpoint payload.<br>[`MarketDataRecoveryAction::ReplayWalTail`](src/recovery/checkpoint.rs#L441) — Replay WAL records after the checkpoint sequence.<br>[`MarketDataRecoveryAction::RequestFreshSnapshot`](src/recovery/checkpoint.rs#L443) — Request a fresh provider book snapshot before live processing resumes.<br>[`MarketDataRecoveryAction::MarkDegraded`](src/recovery/checkpoint.rs#L445) — Mark the recovered stream degraded.<br>[`MarketDataRecoveryAction::DisableTrading`](src/recovery/checkpoint.rs#L447) — Keep strategy order submission disabled.<br>[`MarketDataRecoveryAction::ResumeMarketData`](src/recovery/checkpoint.rs#L449) — Resume market-data processing.<br>[`MarketDataRecoveryAction::AbortRecovery`](src/recovery/checkpoint.rs#L451) — Abort recovery for this stream. |
| `struct` [`MarketDataRecoveryPolicy`](src/recovery/checkpoint.rs#L457) | Policy for deterministic market-data checkpoint/WAL recovery. | [`MarketDataRecoveryPolicy::require_checkpoint`](src/recovery/checkpoint.rs#L459) — Require a checkpoint before replaying WAL records.<br>[`MarketDataRecoveryPolicy::allow_truncated_tail`](src/recovery/checkpoint.rs#L461) — Allow recovery from a WAL that ends with a truncated tail.<br>[`MarketDataRecoveryPolicy::allow_sequence_gaps`](src/recovery/checkpoint.rs#L463) — Allow recovery when WAL sequence gaps are detected.<br>[`MarketDataRecoveryPolicy::request_snapshot_on_gap`](src/recovery/checkpoint.rs#L465) — Request a fresh provider snapshot when gaps are detected.<br>[`MarketDataRecoveryPolicy::disable_trading_until_clean`](src/recovery/checkpoint.rs#L467) — Disable trading unless recovery is fully clean.<br>[`MarketDataRecoveryPolicy::fail_closed`](src/recovery/checkpoint.rs#L472) — Creates a fail-closed recovery policy.<br>[`MarketDataRecoveryPolicy::replay_from_wal_start`](src/recovery/checkpoint.rs#L483) — Creates a policy that can rebuild from WAL without a checkpoint.<br>[`MarketDataRecoveryPolicy::with_require_checkpoint`](src/recovery/checkpoint.rs#L494) — Sets whether checkpoints are required.<br>[`MarketDataRecoveryPolicy::with_allow_truncated_tail`](src/recovery/checkpoint.rs#L500) — Sets whether truncated WAL tails are recoverable.<br>[`MarketDataRecoveryPolicy::with_allow_sequence_gaps`](src/recovery/checkpoint.rs#L506) — Sets whether WAL sequence gaps are recoverable.<br>[`MarketDataRecoveryPolicy::with_request_snapshot_on_gap`](src/recovery/checkpoint.rs#L512) — Sets whether gaps should request a fresh provider snapshot.<br>[`MarketDataRecoveryPolicy::with_disable_trading_until_clean`](src/recovery/checkpoint.rs#L518) — Sets whether strategy submission remains disabled unless replay is clean. |
| `struct` [`MarketDataRecoveryInput`](src/recovery/checkpoint.rs#L536) | Inputs for market-data recovery planning. | [`MarketDataRecoveryInput::checkpoint`](src/recovery/checkpoint.rs#L538) — Selected checkpoint manifest, when one is available.<br>[`MarketDataRecoveryInput::wal_integrity`](src/recovery/checkpoint.rs#L540) — WAL integrity report from [`MarketDataWal::inspect_path`](src/recovery/wal.rs#L145).<br>[`MarketDataRecoveryInput::new`](src/recovery/checkpoint.rs#L545) — Creates recovery input from checkpoint metadata and WAL integrity. |
| `struct` [`MarketDataRecoveryPlan`](src/recovery/checkpoint.rs#L559) | Deterministic recovery plan for one venue/symbol stream. | [`MarketDataRecoveryPlan::status`](src/recovery/checkpoint.rs#L561) — Overall recovery classification.<br>[`MarketDataRecoveryPlan::checkpoint_sequence`](src/recovery/checkpoint.rs#L563) — Checkpoint sequence used as replay anchor.<br>[`MarketDataRecoveryPlan::replay_from_sequence`](src/recovery/checkpoint.rs#L565) — First WAL sequence the host should replay.<br>[`MarketDataRecoveryPlan::replay_to_sequence`](src/recovery/checkpoint.rs#L567) — Last WAL sequence known from integrity inspection.<br>[`MarketDataRecoveryPlan::requires_fresh_snapshot`](src/recovery/checkpoint.rs#L569) — True when provider snapshot reconciliation is required.<br>[`MarketDataRecoveryPlan::trading_enabled`](src/recovery/checkpoint.rs#L571) — True when strategy order submission can resume under this plan.<br>[`MarketDataRecoveryPlan::actions`](src/recovery/checkpoint.rs#L573) — Ordered host actions.<br>[`MarketDataRecoveryPlan::is_impossible`](src/recovery/checkpoint.rs#L578) — Returns true when recovery cannot safely continue. |
| `function` [`plan_market_data_recovery`](src/recovery/checkpoint.rs#L585) | Builds a deterministic recovery plan from checkpoint and WAL integrity. | No public members. |
### [`src/recovery/wal.rs`](src/recovery/wal.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`MarketDataWal`](src/recovery/wal.rs#L14) | Single-file binary WAL for normalized market-data events. | [`MarketDataWal::open`](src/recovery/wal.rs#L28) — Opens or creates a market-data WAL.<br>[`MarketDataWal::path`](src/recovery/wal.rs#L61) — Returns WAL path.<br>[`MarketDataWal::next_sequence`](src/recovery/wal.rs#L66) — Returns next sequence that will be assigned.<br>[`MarketDataWal::metrics`](src/recovery/wal.rs#L71) — Returns metrics.<br>[`MarketDataWal::append_record`](src/recovery/wal.rs#L76) — Appends one encoded WAL record and returns its assigned sequence.<br>[`MarketDataWal::replay`](src/recovery/wal.rs#L128) — Replays all records into out.<br>[`MarketDataWal::replay_filtered`](src/recovery/wal.rs#L136) — Replays records matching filter into out.<br>[`MarketDataWal::inspect_path`](src/recovery/wal.rs#L145) — Inspects a WAL path for integrity without materializing payloads. |
### [`src/storage/common.rs`](src/storage/common.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`PersistError`](src/storage/common.rs#L11) | Persistence-layer errors. | [`PersistError::Io`](src/storage/common.rs#L13) — Filesystem I/O failure. |
| `type` [`PersistResult`](src/storage/common.rs#L39) | Result type alias used by persistence APIs. | No public members. |
| `struct` [`MarketDataWalSequence`](src/storage/common.rs#L44) | Monotonic normalized market-data WAL sequence. | [`MarketDataWalSequence::0`](src/storage/common.rs#L44) — Public tuple field 0. |
| `struct` [`MarketDataCheckpointId`](src/storage/common.rs#L49) | Monotonic market-data checkpoint identifier. | [`MarketDataCheckpointId::0`](src/storage/common.rs#L49) — Public tuple field 0. |
| `enum` [`MarketDataWalRecordKind`](src/storage/common.rs#L55) | Normalized market-data WAL record kind. | [`MarketDataWalRecordKind::BookUpdate`](src/storage/common.rs#L57) — Normalized book update payload.<br>[`MarketDataWalRecordKind::TradePrint`](src/storage/common.rs#L59) — Normalized trade print payload.<br>[`MarketDataWalRecordKind::Heartbeat`](src/storage/common.rs#L61) — Writer heartbeat payload.<br>[`MarketDataWalRecordKind::GapMarker`](src/storage/common.rs#L63) — Sequence gap marker payload.<br>[`MarketDataWalRecordKind::SegmentSeal`](src/storage/common.rs#L65) — Segment seal marker payload.<br>[`MarketDataWalRecordKind::BookSnapshotMarker`](src/storage/common.rs#L67) — Materialized order-book snapshot marker payload.<br>[`MarketDataWalRecordKind::QualityFlag`](src/storage/common.rs#L69) — Data-quality flag transition payload.<br>[`MarketDataWalRecordKind::AdapterHealth`](src/storage/common.rs#L71) — Adapter health transition payload.<br>[`MarketDataWalRecordKind::SubscriptionState`](src/storage/common.rs#L73) — Subscription lifecycle transition payload.<br>[`MarketDataWalRecordKind::OutOfOrderMarker`](src/storage/common.rs#L75) — Explicit out-of-order event marker payload.<br>[`MarketDataWalRecordKind::CheckpointMarker`](src/storage/common.rs#L77) — Checkpoint boundary marker payload.<br>[`MarketDataWalRecordKind::RawProviderMessage`](src/storage/common.rs#L79) — Provider-native message captured before normalization. |
| `enum` [`MarketDataCheckpointKind`](src/storage/common.rs#L86) | Opaque market-data checkpoint payload category. | [`MarketDataCheckpointKind::Book`](src/storage/common.rs#L88) — Materialized order-book state.<br>[`MarketDataCheckpointKind::Analytics`](src/storage/common.rs#L90) — Analytics accumulator state.<br>[`MarketDataCheckpointKind::BookAndAnalytics`](src/storage/common.rs#L92) — Combined book and analytics state.<br>[`MarketDataCheckpointKind::SignalState`](src/storage/common.rs#L94) — Deterministic signal state.<br>[`MarketDataCheckpointKind::SequenceState`](src/storage/common.rs#L96) — Provider and normalized sequence cache state.<br>[`MarketDataCheckpointKind::RuntimeState`](src/storage/common.rs#L98) — Runtime subscription, quality, and metric baseline state.<br>[`MarketDataCheckpointKind::Custom`](src/storage/common.rs#L100) — User-defined checkpoint payload. |
| `struct` [`MarketDataWalConfig`](src/storage/common.rs#L141) | Configuration for [`MarketDataWal`](src/recovery/wal.rs#L14). | [`MarketDataWalConfig::new`](src/storage/common.rs#L148) — Creates WAL config for path.<br>[`MarketDataWalConfig::with_sync_on_write`](src/storage/common.rs#L156) — Sets whether every append calls `sync_data`.<br>[`MarketDataWalConfig::path`](src/storage/common.rs#L162) — Returns the WAL path.<br>[`MarketDataWalConfig::sync_on_write`](src/storage/common.rs#L167) — Returns whether every append syncs data. |
| `struct` [`MarketDataWalRecord`](src/storage/common.rs#L175) | One decoded normalized market-data WAL record. | [`MarketDataWalRecord::sequence`](src/storage/common.rs#L177) — WAL sequence assigned by the writer.<br>[`MarketDataWalRecord::kind`](src/storage/common.rs#L179) — Record kind.<br>[`MarketDataWalRecord::provider_sequence`](src/storage/common.rs#L181) — Provider-native sequence when known.<br>[`MarketDataWalRecord::event_sequence`](src/storage/common.rs#L183) — Normalized book/trade event sequence when known.<br>[`MarketDataWalRecord::ts_exchange_ns`](src/storage/common.rs#L185) — Exchange timestamp in nanoseconds when known.<br>[`MarketDataWalRecord::ts_recv_ns`](src/storage/common.rs#L187) — Local receive timestamp in nanoseconds when known.<br>[`MarketDataWalRecord::payload`](src/storage/common.rs#L189) — Raw encoded payload bytes.<br>[`MarketDataWalRecord::new`](src/storage/common.rs#L198) — Creates a decoded/replay record value. |
| `struct` [`MarketDataWalReplayResult`](src/storage/common.rs#L222) | Replay summary for normalized market-data WAL reads. | [`MarketDataWalReplayResult::records`](src/storage/common.rs#L224) — Number of records replayed.<br>[`MarketDataWalReplayResult::bytes`](src/storage/common.rs#L226) — Number of bytes consumed.<br>[`MarketDataWalReplayResult::first_sequence`](src/storage/common.rs#L228) — First replayed sequence.<br>[`MarketDataWalReplayResult::last_sequence`](src/storage/common.rs#L230) — Last replayed sequence. |
| `struct` [`MarketDataWalReplayFilter`](src/storage/common.rs#L236) | Filter for deterministic market-data WAL replay. | [`MarketDataWalReplayFilter::from_sequence`](src/storage/common.rs#L238) — Inclusive lower WAL sequence bound.<br>[`MarketDataWalReplayFilter::to_sequence`](src/storage/common.rs#L240) — Inclusive upper WAL sequence bound.<br>[`MarketDataWalReplayFilter::from_provider_sequence`](src/storage/common.rs#L242) — Inclusive lower provider sequence bound.<br>[`MarketDataWalReplayFilter::to_provider_sequence`](src/storage/common.rs#L244) — Inclusive upper provider sequence bound.<br>[`MarketDataWalReplayFilter::from_event_sequence`](src/storage/common.rs#L246) — Inclusive lower normalized event sequence bound.<br>[`MarketDataWalReplayFilter::to_event_sequence`](src/storage/common.rs#L248) — Inclusive upper normalized event sequence bound.<br>[`MarketDataWalReplayFilter::from_ts_exchange_ns`](src/storage/common.rs#L250) — Inclusive lower exchange timestamp bound.<br>[`MarketDataWalReplayFilter::to_ts_exchange_ns`](src/storage/common.rs#L252) — Inclusive upper exchange timestamp bound.<br>[`MarketDataWalReplayFilter::from_ts_recv_ns`](src/storage/common.rs#L254) — Inclusive lower receive timestamp bound.<br>[`MarketDataWalReplayFilter::to_ts_recv_ns`](src/storage/common.rs#L256) — Inclusive upper receive timestamp bound.<br>[`MarketDataWalReplayFilter::kind`](src/storage/common.rs#L258) — Optional record kind filter.<br>[`MarketDataWalReplayFilter::new`](src/storage/common.rs#L263) — Creates an empty filter that matches every record.<br>[`MarketDataWalReplayFilter::with_sequence_range`](src/storage/common.rs#L280) — Sets an inclusive WAL sequence range.<br>[`MarketDataWalReplayFilter::with_provider_sequence_range`](src/storage/common.rs#L291) — Sets an inclusive provider sequence range.<br>[`MarketDataWalReplayFilter::with_event_sequence_range`](src/storage/common.rs#L302) — Sets an inclusive normalized event sequence range.<br>[`MarketDataWalReplayFilter::with_exchange_time_range`](src/storage/common.rs#L313) — Sets an inclusive exchange timestamp range.<br>[`MarketDataWalReplayFilter::with_receive_time_range`](src/storage/common.rs#L324) — Sets an inclusive receive timestamp range.<br>[`MarketDataWalReplayFilter::with_kind`](src/storage/common.rs#L335) — Sets an exact record kind filter. |
### [`src/storage/policy.rs`](src/storage/policy.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`MarketDataWalIntegrityReport`](src/storage/policy.rs#L12) | Integrity report for a normalized market-data WAL file. | [`MarketDataWalIntegrityReport::valid`](src/storage/policy.rs#L14) — True when all complete records validate.<br>[`MarketDataWalIntegrityReport::records`](src/storage/policy.rs#L16) — Complete records inspected.<br>[`MarketDataWalIntegrityReport::bytes`](src/storage/policy.rs#L18) — Bytes consumed by complete records.<br>[`MarketDataWalIntegrityReport::checksum_failures`](src/storage/policy.rs#L20) — Number of checksum failures.<br>[`MarketDataWalIntegrityReport::sequence_failures`](src/storage/policy.rs#L22) — Number of sequence continuity failures.<br>[`MarketDataWalIntegrityReport::truncated_tail`](src/storage/policy.rs#L24) — True when the file ends in an incomplete frame.<br>[`MarketDataWalIntegrityReport::last_sequence`](src/storage/policy.rs#L26) — Last valid sequence. |
| `struct` [`MarketDataWalMetrics`](src/storage/policy.rs#L32) | Low-latency market-data WAL metrics. | [`MarketDataWalMetrics::records_written`](src/storage/policy.rs#L34) — Number of records written successfully.<br>[`MarketDataWalMetrics::bytes_written`](src/storage/policy.rs#L36) — Number of bytes written successfully.<br>[`MarketDataWalMetrics::sync_count`](src/storage/policy.rs#L38) — Number of successful sync operations.<br>[`MarketDataWalMetrics::write_failures`](src/storage/policy.rs#L40) — Number of append failures.<br>[`MarketDataWalMetrics::sync_failures`](src/storage/policy.rs#L42) — Number of sync failures. |
| `enum` [`MarketDataPersistenceMode`](src/storage/policy.rs#L48) | Production market-data persistence writer mode. | [`MarketDataPersistenceMode::Disabled`](src/storage/policy.rs#L51) — Production market-data persistence is disabled.<br>[`MarketDataPersistenceMode::InlineStrict`](src/storage/policy.rs#L53) — Writes occur on the caller path and errors are returned immediately.<br>[`MarketDataPersistenceMode::BoundedAsync`](src/storage/policy.rs#L55) — Writes are expected to be queued to a bounded single-writer worker.<br>[`MarketDataPersistenceMode::BestEffort`](src/storage/policy.rs#L57) — Writes may be dropped according to policy, with every drop counted. |
| `enum` [`MarketDataPersistenceFailureAction`](src/storage/policy.rs#L63) | Host action when production market-data persistence is degraded. | [`MarketDataPersistenceFailureAction::MarkDegraded`](src/storage/policy.rs#L66) — Continue processing and mark persistence degraded.<br>[`MarketDataPersistenceFailureAction::StopMarketData`](src/storage/policy.rs#L68) — Stop market-data processing.<br>[`MarketDataPersistenceFailureAction::StopTrading`](src/storage/policy.rs#L70) — Stop trading while allowing market-data processing to continue.<br>[`MarketDataPersistenceFailureAction::FailProcess`](src/storage/policy.rs#L72) — Fail the process.<br>[`MarketDataPersistenceFailureAction::MemoryOnly`](src/storage/policy.rs#L74) — Switch to memory-only retention. |
| `struct` [`MarketDataPersistencePolicy`](src/storage/policy.rs#L80) | Production market-data persistence policy. | [`MarketDataPersistencePolicy::mode`](src/storage/policy.rs#L82) — Writer mode.<br>[`MarketDataPersistencePolicy::max_queue_depth`](src/storage/policy.rs#L84) — Bounded queue depth for async writer modes.<br>[`MarketDataPersistencePolicy::failure_action`](src/storage/policy.rs#L86) — Failure action selected by the host.<br>[`MarketDataPersistencePolicy::disabled`](src/storage/policy.rs#L91) — Creates a disabled persistence policy.<br>[`MarketDataPersistencePolicy::inline_strict`](src/storage/policy.rs#L100) — Creates an inline strict persistence policy.<br>[`MarketDataPersistencePolicy::bounded_async`](src/storage/policy.rs#L109) — Creates a bounded async persistence policy.<br>[`MarketDataPersistencePolicy::with_failure_action`](src/storage/policy.rs#L118) — Sets the failure action.<br>[`MarketDataPersistencePolicy::enabled`](src/storage/policy.rs#L127) — Returns true when production persistence is enabled. |
| `struct` [`MarketDataPersistenceHealth`](src/storage/policy.rs#L141) | Production market-data persistence health snapshot. | [`MarketDataPersistenceHealth::mode`](src/storage/policy.rs#L143) — Configured persistence mode.<br>[`MarketDataPersistenceHealth::enabled`](src/storage/policy.rs#L145) — True when production persistence is enabled.<br>[`MarketDataPersistenceHealth::degraded`](src/storage/policy.rs#L147) — True when the persistence path is degraded.<br>[`MarketDataPersistenceHealth::queue_depth`](src/storage/policy.rs#L149) — Current writer queue depth.<br>[`MarketDataPersistenceHealth::records_lag`](src/storage/policy.rs#L151) — Writer lag measured in records.<br>[`MarketDataPersistenceHealth::lag_ns`](src/storage/policy.rs#L153) — Writer lag measured in nanoseconds.<br>[`MarketDataPersistenceHealth::bytes_pending`](src/storage/policy.rs#L155) — Bytes waiting to be persisted.<br>[`MarketDataPersistenceHealth::dropped_records`](src/storage/policy.rs#L157) — Number of dropped records.<br>[`MarketDataPersistenceHealth::write_failures`](src/storage/policy.rs#L159) — Number of WAL write failures.<br>[`MarketDataPersistenceHealth::sync_failures`](src/storage/policy.rs#L161) — Number of WAL sync failures.<br>[`MarketDataPersistenceHealth::last_error`](src/storage/policy.rs#L163) — Last persistence error text.<br>[`MarketDataPersistenceHealth::from_wal_metrics`](src/storage/policy.rs#L168) — Creates a health snapshot from policy and WAL metrics.<br>[`MarketDataPersistenceHealth::with_lag`](src/storage/policy.rs#L184) — Sets queue and lag fields.<br>[`MarketDataPersistenceHealth::with_dropped_records`](src/storage/policy.rs#L199) — Sets drop count and marks the path degraded when records were dropped.<br>[`MarketDataPersistenceHealth::with_error`](src/storage/policy.rs#L206) — Sets the last error and marks the path degraded.<br>[`MarketDataPersistenceHealth::is_healthy`](src/storage/policy.rs#L213) — Returns true when the configured persistence path is enabled and not degraded. |
| `enum` [`MarketDataRecordCriticality`](src/storage/policy.rs#L221) | Relative importance of a market-data persistence record under backpressure. | [`MarketDataRecordCriticality::Low`](src/storage/policy.rs#L223) — Low-priority diagnostic or redundant depth record.<br>[`MarketDataRecordCriticality::Normal`](src/storage/policy.rs#L226) — Normal market-data record.<br>[`MarketDataRecordCriticality::High`](src/storage/policy.rs#L228) — High-priority state transition or quality marker.<br>[`MarketDataRecordCriticality::Critical`](src/storage/policy.rs#L230) — Critical record that should not be dropped by policy helpers. |
| `enum` [`MarketDataBackpressureDropPolicy`](src/storage/policy.rs#L236) | Backpressure drop policy for bounded market-data persistence writers. | [`MarketDataBackpressureDropPolicy::RejectNew`](src/storage/policy.rs#L239) — Reject new persistence records when limits are exceeded.<br>[`MarketDataBackpressureDropPolicy::DropNewest`](src/storage/policy.rs#L241) — Drop the candidate record.<br>[`MarketDataBackpressureDropPolicy::DropOldest`](src/storage/policy.rs#L243) — Ask the host queue to drop its oldest queued record.<br>[`MarketDataBackpressureDropPolicy::DropLowestPriority`](src/storage/policy.rs#L245) — Ask the host queue to drop a queued low-priority record.<br>[`MarketDataBackpressureDropPolicy::PreserveTrades`](src/storage/policy.rs#L247) — Preserve trade records and drop lower-priority non-trade records first. |
| `enum` [`MarketDataBackpressureReason`](src/storage/policy.rs#L253) | Backpressure condition that triggered a decision. | [`MarketDataBackpressureReason::None`](src/storage/policy.rs#L256) — No backpressure condition is active.<br>[`MarketDataBackpressureReason::QueueDepth`](src/storage/policy.rs#L258) — Writer queue depth reached or exceeded the configured bound.<br>[`MarketDataBackpressureReason::RecordsLag`](src/storage/policy.rs#L260) — Writer record lag reached or exceeded the configured bound.<br>[`MarketDataBackpressureReason::TimeLag`](src/storage/policy.rs#L262) — Writer lag in nanoseconds reached or exceeded the configured bound.<br>[`MarketDataBackpressureReason::BytesPending`](src/storage/policy.rs#L264) — Pending bytes reached or exceeded the configured bound.<br>[`MarketDataBackpressureReason::Degraded`](src/storage/policy.rs#L266) — Persistence path is already degraded. |
| `enum` [`MarketDataBackpressureAction`](src/storage/policy.rs#L272) | Backpressure action for one candidate persistence record. | [`MarketDataBackpressureAction::Accept`](src/storage/policy.rs#L275) — Accept the candidate record.<br>[`MarketDataBackpressureAction::Reject`](src/storage/policy.rs#L277) — Reject the candidate record without selecting a queued record to drop.<br>[`MarketDataBackpressureAction::DropCurrent`](src/storage/policy.rs#L279) — Drop the candidate record.<br>[`MarketDataBackpressureAction::DropQueuedOldest`](src/storage/policy.rs#L281) — Ask the host queue to drop its oldest queued record before accepting.<br>[`MarketDataBackpressureAction::DropQueuedLowestPriority`](src/storage/policy.rs#L283) — Ask the host queue to drop a queued low-priority record before accepting.<br>[`MarketDataBackpressureAction::StopMarketData`](src/storage/policy.rs#L285) — Stop market-data processing.<br>[`MarketDataBackpressureAction::StopTrading`](src/storage/policy.rs#L287) — Stop trading while allowing market-data processing to continue.<br>[`MarketDataBackpressureAction::FailProcess`](src/storage/policy.rs#L289) — Fail the process.<br>[`MarketDataBackpressureAction::MemoryOnly`](src/storage/policy.rs#L291) — Switch the host to memory-only retention. |
| `struct` [`MarketDataBackpressurePolicy`](src/storage/policy.rs#L297) | Bounded writer backpressure policy. | [`MarketDataBackpressurePolicy::max_queue_depth`](src/storage/policy.rs#L299) — Maximum writer queue depth.<br>[`MarketDataBackpressurePolicy::max_records_lag`](src/storage/policy.rs#L301) — Maximum writer lag in records.<br>[`MarketDataBackpressurePolicy::max_lag_ns`](src/storage/policy.rs#L303) — Maximum writer lag in nanoseconds.<br>[`MarketDataBackpressurePolicy::max_bytes_pending`](src/storage/policy.rs#L305) — Maximum pending bytes.<br>[`MarketDataBackpressurePolicy::drop_policy`](src/storage/policy.rs#L307) — Drop policy used when a limit is exceeded.<br>[`MarketDataBackpressurePolicy::protected_criticality`](src/storage/policy.rs#L309) — Minimum criticality that cannot be dropped by policy helpers.<br>[`MarketDataBackpressurePolicy::failure_action`](src/storage/policy.rs#L311) — Failure action used when the persistence path is already degraded.<br>[`MarketDataBackpressurePolicy::reject_new`](src/storage/policy.rs#L316) — Creates a reject-new policy with queue-depth bound.<br>[`MarketDataBackpressurePolicy::with_max_records_lag`](src/storage/policy.rs#L329) — Sets record lag bound.<br>[`MarketDataBackpressurePolicy::with_max_lag_ns`](src/storage/policy.rs#L335) — Sets nanosecond lag bound.<br>[`MarketDataBackpressurePolicy::with_max_bytes_pending`](src/storage/policy.rs#L341) — Sets pending-byte bound.<br>[`MarketDataBackpressurePolicy::with_drop_policy`](src/storage/policy.rs#L347) — Sets drop policy.<br>[`MarketDataBackpressurePolicy::with_protected_criticality`](src/storage/policy.rs#L353) — Sets minimum protected criticality.<br>[`MarketDataBackpressurePolicy::with_failure_action`](src/storage/policy.rs#L362) — Sets failure action for degraded persistence. |
| `struct` [`MarketDataBackpressureDecision`](src/storage/policy.rs#L380) | Backpressure decision for one candidate market-data persistence record. | [`MarketDataBackpressureDecision::action`](src/storage/policy.rs#L382) — Selected action.<br>[`MarketDataBackpressureDecision::reason`](src/storage/policy.rs#L384) — Triggering reason.<br>[`MarketDataBackpressureDecision::backpressured`](src/storage/policy.rs#L386) — True when any backpressure condition was active.<br>[`MarketDataBackpressureDecision::accepts_current`](src/storage/policy.rs#L388) — True when the selected action allows the candidate to be persisted.<br>[`MarketDataBackpressureDecision::drops_record`](src/storage/policy.rs#L390) — True when the selected action drops a record.<br>[`MarketDataBackpressureDecision::preserves_trade`](src/storage/policy.rs#L392) — True when the selected action preserves trade records over lower-priority records.<br>[`MarketDataBackpressureDecision::is_stop`](src/storage/policy.rs#L397) — Returns true when the decision is a hard stop instead of a drop/reject. |
### [`src/storage/retention.rs`](src/storage/retention.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `enum` [`MarketDataColdExportFormat`](src/storage/retention.rs#L13) | Cold export file format. | [`MarketDataColdExportFormat::JsonLines`](src/storage/retention.rs#L16) — Newline-delimited JSON.<br>[`MarketDataColdExportFormat::Csv`](src/storage/retention.rs#L18) — Comma-separated values.<br>[`MarketDataColdExportFormat::Parquet`](src/storage/retention.rs#L20) — Apache Parquet.<br>[`MarketDataColdExportFormat::Arrow`](src/storage/retention.rs#L22) — Apache Arrow/Feather.<br>[`MarketDataColdExportFormat::Custom`](src/storage/retention.rs#L24) — User-defined export format. |
| `struct` [`MarketDataJsonlExportConfig`](src/storage/retention.rs#L30) | Configuration for [`FileMarketDataJsonlExportWriter`](src/storage/retention.rs#L176). | [`MarketDataJsonlExportConfig::new`](src/storage/retention.rs#L37) — Creates JSONL export config rooted at root.<br>[`MarketDataJsonlExportConfig::with_sync_on_write`](src/storage/retention.rs#L45) — Sets whether exported files call `sync_data`.<br>[`MarketDataJsonlExportConfig::root`](src/storage/retention.rs#L51) — Returns the configured export root.<br>[`MarketDataJsonlExportConfig::sync_on_write`](src/storage/retention.rs#L56) — Returns whether exported files call `sync_data`. |
| `struct` [`MarketDataColdExportPartition`](src/storage/retention.rs#L64) | Metadata for one cold-export partition. | [`MarketDataColdExportPartition::format`](src/storage/retention.rs#L66) — Export file format.<br>[`MarketDataColdExportPartition::venue`](src/storage/retention.rs#L68) — Venue name.<br>[`MarketDataColdExportPartition::symbol`](src/storage/retention.rs#L70) — Symbol name.<br>[`MarketDataColdExportPartition::stream`](src/storage/retention.rs#L72) — Stream name.<br>[`MarketDataColdExportPartition::path`](src/storage/retention.rs#L74) — Export file path.<br>[`MarketDataColdExportPartition::records`](src/storage/retention.rs#L76) — Number of records exported.<br>[`MarketDataColdExportPartition::bytes`](src/storage/retention.rs#L78) — Number of bytes written.<br>[`MarketDataColdExportPartition::first_sequence`](src/storage/retention.rs#L80) — First WAL sequence exported.<br>[`MarketDataColdExportPartition::last_sequence`](src/storage/retention.rs#L82) — Last WAL sequence exported.<br>[`MarketDataColdExportPartition::first_ts_exchange_ns`](src/storage/retention.rs#L84) — First exchange timestamp exported.<br>[`MarketDataColdExportPartition::last_ts_exchange_ns`](src/storage/retention.rs#L86) — Last exchange timestamp exported.<br>[`MarketDataColdExportPartition::checksum`](src/storage/retention.rs#L88) — Checksum over exported bytes.<br>[`MarketDataColdExportPartition::new`](src/storage/retention.rs#L97) — Creates empty metadata for one externally implemented cold partition.<br>[`MarketDataColdExportPartition::with_summary`](src/storage/retention.rs#L122) — Sets record, byte, range, timestamp, and checksum summary fields. |
| `struct` [`MarketDataColdExportManifest`](src/storage/retention.rs#L146) | Manifest for a cold-export operation. | [`MarketDataColdExportManifest::format`](src/storage/retention.rs#L148) — Export file format.<br>[`MarketDataColdExportManifest::partitions`](src/storage/retention.rs#L150) — Exported partitions.<br>[`MarketDataColdExportManifest::total_records`](src/storage/retention.rs#L152) — Total records exported.<br>[`MarketDataColdExportManifest::total_bytes`](src/storage/retention.rs#L154) — Total bytes written.<br>[`MarketDataColdExportManifest::from_partitions`](src/storage/retention.rs#L159) — Creates a manifest from exported partitions. |
| `struct` [`FileMarketDataJsonlExportWriter`](src/storage/retention.rs#L176) | File-backed JSONL cold-export writer for decoded market-data WAL records. | [`FileMarketDataJsonlExportWriter::open`](src/storage/retention.rs#L182) — Opens or creates a JSONL export writer root.<br>[`FileMarketDataJsonlExportWriter::config`](src/storage/retention.rs#L188) — Returns the export writer configuration.<br>[`FileMarketDataJsonlExportWriter::export_records`](src/storage/retention.rs#L193) — Exports decoded records into one JSONL partition.<br>[`FileMarketDataJsonlExportWriter::export_wal`](src/storage/retention.rs#L238) — Replays matching WAL records and exports them into one JSONL partition. |
| `enum` [`MarketDataRetentionAction`](src/storage/retention.rs#L255) | Retention/tiering action selected for market-data persistence. | [`MarketDataRetentionAction::RetainHotWal`](src/storage/retention.rs#L257) — Keep the hot WAL segment.<br>[`MarketDataRetentionAction::ExportCold`](src/storage/retention.rs#L259) — Export the WAL range to cold storage.<br>[`MarketDataRetentionAction::DeleteHotWal`](src/storage/retention.rs#L261) — Delete the hot WAL range.<br>[`MarketDataRetentionAction::RetainCheckpoint`](src/storage/retention.rs#L263) — Keep checkpoints that depend on the WAL range.<br>[`MarketDataRetentionAction::DeleteCheckpoint`](src/storage/retention.rs#L265) — Delete checkpoints that no longer depend on retained WAL.<br>[`MarketDataRetentionAction::PreserveIncidentWindow`](src/storage/retention.rs#L267) — Preserve records because they are part of an incident window. |
| `enum` [`MarketDataRetentionReason`](src/storage/retention.rs#L273) | Reason attached to a retention/tiering decision. | [`MarketDataRetentionReason::WithinHotWindow`](src/storage/retention.rs#L275) — WAL is still within the hot retention window.<br>[`MarketDataRetentionReason::AgeExceeded`](src/storage/retention.rs#L277) — WAL age exceeds the hot retention window.<br>[`MarketDataRetentionReason::BytesExceeded`](src/storage/retention.rs#L279) — Hot bytes exceed the configured byte budget.<br>[`MarketDataRetentionReason::MissingVerifiedColdExport`](src/storage/retention.rs#L281) — Cold export has not been verified.<br>[`MarketDataRetentionReason::VerifiedColdExport`](src/storage/retention.rs#L283) — Cold export has been verified.<br>[`MarketDataRetentionReason::CheckpointDependsOnWal`](src/storage/retention.rs#L285) — A checkpoint still depends on this WAL range.<br>[`MarketDataRetentionReason::IncidentWindow`](src/storage/retention.rs#L287) — Records are inside an incident preservation window. |
| `struct` [`MarketDataRetentionPolicy`](src/storage/retention.rs#L293) | Market-data retention and tiering policy. | [`MarketDataRetentionPolicy::hot_retention_ns`](src/storage/retention.rs#L295) — Hot WAL retention window in nanoseconds.<br>[`MarketDataRetentionPolicy::max_hot_bytes`](src/storage/retention.rs#L297) — Maximum hot WAL bytes.<br>[`MarketDataRetentionPolicy::require_verified_cold_export`](src/storage/retention.rs#L299) — Require verified cold export before hot WAL deletion.<br>[`MarketDataRetentionPolicy::preserve_incident_windows`](src/storage/retention.rs#L301) — Preserve incident windows regardless of age/size pressure.<br>[`MarketDataRetentionPolicy::min_checkpoints_retained`](src/storage/retention.rs#L303) — Minimum checkpoints to retain after their WAL dependencies are gone.<br>[`MarketDataRetentionPolicy::conservative`](src/storage/retention.rs#L308) — Creates a conservative policy that never deletes without verified export.<br>[`MarketDataRetentionPolicy::with_hot_retention_ns`](src/storage/retention.rs#L319) — Sets hot WAL retention window in nanoseconds.<br>[`MarketDataRetentionPolicy::with_max_hot_bytes`](src/storage/retention.rs#L325) — Sets maximum hot WAL bytes.<br>[`MarketDataRetentionPolicy::with_require_verified_cold_export`](src/storage/retention.rs#L331) — Sets whether cold export verification is required before deletion.<br>[`MarketDataRetentionPolicy::with_preserve_incident_windows`](src/storage/retention.rs#L340) — Sets whether incident windows are preserved.<br>[`MarketDataRetentionPolicy::with_min_checkpoints_retained`](src/storage/retention.rs#L346) — Sets minimum checkpoints retained after WAL dependencies are gone. |
| `struct` [`MarketDataRetentionInput`](src/storage/retention.rs#L361) | Inputs for retention/tiering planning over one WAL range. | [`MarketDataRetentionInput::first_sequence`](src/storage/retention.rs#L363) — First WAL sequence in the range.<br>[`MarketDataRetentionInput::last_sequence`](src/storage/retention.rs#L365) — Last WAL sequence in the range.<br>[`MarketDataRetentionInput::created_ns`](src/storage/retention.rs#L367) — Range creation timestamp in nanoseconds.<br>[`MarketDataRetentionInput::hot_bytes`](src/storage/retention.rs#L369) — Bytes occupied by the hot WAL range.<br>[`MarketDataRetentionInput::cold_export_verified`](src/storage/retention.rs#L371) — True when cold export for this range has been verified.<br>[`MarketDataRetentionInput::incident_window`](src/storage/retention.rs#L373) — True when this range belongs to an incident window.<br>[`MarketDataRetentionInput::dependent_checkpoint_sequence`](src/storage/retention.rs#L375) — Latest checkpoint sequence that depends on this WAL range.<br>[`MarketDataRetentionInput::retained_checkpoints`](src/storage/retention.rs#L377) — Checkpoints currently retained for the stream.<br>[`MarketDataRetentionInput::new`](src/storage/retention.rs#L382) — Creates retention input for one WAL sequence range.<br>[`MarketDataRetentionInput::with_cold_export_verified`](src/storage/retention.rs#L401) — Sets cold export verification state.<br>[`MarketDataRetentionInput::with_incident_window`](src/storage/retention.rs#L407) — Sets incident-window state.<br>[`MarketDataRetentionInput::with_dependent_checkpoint_sequence`](src/storage/retention.rs#L413) — Sets latest dependent checkpoint sequence.<br>[`MarketDataRetentionInput::with_retained_checkpoints`](src/storage/retention.rs#L422) — Sets retained checkpoint count for the stream. |
| `struct` [`MarketDataRetentionDecision`](src/storage/retention.rs#L431) | Retention/tiering decision for one WAL range. | [`MarketDataRetentionDecision::actions`](src/storage/retention.rs#L433) — Selected actions.<br>[`MarketDataRetentionDecision::reasons`](src/storage/retention.rs#L435) — Reasons for selected actions.<br>[`MarketDataRetentionDecision::may_delete_hot_wal`](src/storage/retention.rs#L437) — True when hot WAL can be deleted.<br>[`MarketDataRetentionDecision::should_export_cold`](src/storage/retention.rs#L439) — True when cold export should run before deletion.<br>[`MarketDataRetentionDecision::should_retain_checkpoints`](src/storage/retention.rs#L441) — True when checkpoints should be retained. |
| `function` [`plan_market_data_retention`](src/storage/retention.rs#L445) | Builds a deterministic retention/tiering decision for one WAL range. | No public members. |
| `function` [`evaluate_market_data_backpressure`](src/storage/retention.rs#L924) | Evaluates backpressure policy for one candidate persistence record. | No public members. |
### [`src/storage/rolling.rs`](src/storage/rolling.rs)

| Public item | Purpose | Public members and behavior |
| --- | --- | --- |
| `struct` [`RetentionPolicy`](src/storage/rolling.rs#L12) | Retention policy used by [`RollingStore`](src/storage/rolling.rs#L21). | [`RetentionPolicy::max_total_bytes`](src/storage/rolling.rs#L14) — Maximum bytes to keep under store root (0 disables size pruning).<br>[`RetentionPolicy::max_age_secs`](src/storage/rolling.rs#L16) — Maximum file age in seconds (0 disables age pruning). |
| `struct` [`RollingStore`](src/storage/rolling.rs#L21) | JSONL rolling store for book/trade stream persistence. | [`RollingStore::new`](src/storage/rolling.rs#L77) — Creates a store rooted at root, creating directories as needed.<br>[`RollingStore::with_retention`](src/storage/rolling.rs#L86) — Sets optional retention policy used after each append.<br>[`RollingStore::append_book`](src/storage/rolling.rs#L92) — Appends a single book event as JSON line.<br>[`RollingStore::append_trade`](src/storage/rolling.rs#L113) — Appends a single trade event as JSON line.<br>[`RollingStore::read_books`](src/storage/rolling.rs#L134) — Reads persisted book events for the given venue and symbol.<br>[`RollingStore::read_books_in_range`](src/storage/rolling.rs#L142) — Reads persisted book events filtered by an inclusive sequence range.<br>[`RollingStore::read_trades`](src/storage/rolling.rs#L156) — Reads persisted trade events for the given venue and symbol.<br>[`RollingStore::read_trades_in_range`](src/storage/rolling.rs#L164) — Reads persisted trade events filtered by an inclusive sequence range.<br>[`RollingStore::read_events`](src/storage/rolling.rs#L180) — Reads and merges persisted book and trade events for the given venue and symbol.<br>[`RollingStore::read_events_in_range`](src/storage/rolling.rs#L202) — Reads merged persisted events filtered by an inclusive sequence range.<br>[`RollingStore::list_venues`](src/storage/rolling.rs#L216) — Lists venue directories currently present under the store root.<br>[`RollingStore::list_symbols`](src/storage/rolling.rs#L229) — Lists symbol directories for a given venue currently present under the store root.<br>[`RollingStore::list_streams`](src/storage/rolling.rs#L246) — Lists stream files currently present for a given venue and symbol. |
| `struct` [`StoredBookEvent`](src/storage/rolling.rs#L28) | Parsed book event read back from persisted JSONL storage. | [`StoredBookEvent::sequence`](src/storage/rolling.rs#L30) — Event sequence number.<br>[`StoredBookEvent::side`](src/storage/rolling.rs#L32) — Book side for the level update.<br>[`StoredBookEvent::level`](src/storage/rolling.rs#L34) — Price level index carried by the persisted update.<br>[`StoredBookEvent::price`](src/storage/rolling.rs#L36) — Price for the persisted update.<br>[`StoredBookEvent::size`](src/storage/rolling.rs#L38) — Size for the persisted update.<br>[`StoredBookEvent::action`](src/storage/rolling.rs#L40) — Book action recorded for the update. |
| `struct` [`StoredTradeEvent`](src/storage/rolling.rs#L45) | Parsed trade event read back from persisted JSONL storage. | [`StoredTradeEvent::sequence`](src/storage/rolling.rs#L47) — Event sequence number.<br>[`StoredTradeEvent::price`](src/storage/rolling.rs#L49) — Trade price.<br>[`StoredTradeEvent::size`](src/storage/rolling.rs#L51) — Trade size.<br>[`StoredTradeEvent::aggressor_side`](src/storage/rolling.rs#L53) — Aggressor side stored for the trade. |
| `enum` [`StoredEvent`](src/storage/rolling.rs#L58) | Merged persisted event used for replay-oriented symbol reads. | [`StoredEvent::Book`](src/storage/rolling.rs#L60) — Materialized book update record.<br>[`StoredEvent::Trade`](src/storage/rolling.rs#L62) — Materialized trade record.<br>[`StoredEvent::sequence`](src/storage/rolling.rs#L67) — Returns the persisted sequence number used for replay ordering. |

## Storage Layout

Events are written to:

`<root>/<venue>/<symbol>/(book|trades).jsonl`

This makes stream files easy to map into replay and analytics pipelines.

## Record Schema Reference

Persisted JSONL records are additive and versioned with `"schema": 1`.
Newly-written records include event timestamps (`ts_exchange_ns`,
`ts_recv_ns`) alongside sequence and payload fields. The typed readback API
continues to accept legacy records that do not contain schema or timestamp
fields.

[`StoredBookEvent`](src/storage/rolling.rs#L28) contains:

- `side`, `level`, `price`, `size`, `action`
- `sequence`

[`StoredTradeEvent`](src/storage/rolling.rs#L45) contains:

- `price`, `size`, `aggressor_side`
- `sequence`

[`StoredEvent`](src/storage/rolling.rs#L58) is the merged replay enum:

- `StoredEvent::Book(StoredBookEvent)`
- `StoredEvent::Trade(StoredTradeEvent)`

[`StoredEvent::sequence`](src/storage/rolling.rs#L67) returns the merged event sequence regardless of variant.

## Readback API

[`RollingStore`](src/storage/rolling.rs#L21) now supports additive typed readback over the same files it already writes:

- `list_venues()` enumerates discovered venue directories
- `list_symbols(venue)` enumerates discovered symbols for one venue
- `list_streams(venue, symbol)` enumerates discovered JSONL streams for one symbol
- `read_books(venue, symbol)` reads `book.jsonl` into [`StoredBookEvent`](src/storage/rolling.rs#L28) values
- `read_books_in_range(venue, symbol, from_sequence, to_sequence)` applies inclusive sequence filtering to book reads
- `read_trades(venue, symbol)` reads `trades.jsonl` into [`StoredTradeEvent`](src/storage/rolling.rs#L45) values
- `read_trades_in_range(venue, symbol, from_sequence, to_sequence)` applies inclusive sequence filtering to trade reads
- `read_events(venue, symbol)` merges both streams into [`StoredEvent`](src/storage/rolling.rs#L58) values ordered by sequence
- `read_events_in_range(venue, symbol, from_sequence, to_sequence)` applies inclusive sequence filtering to merged reads
- missing streams return an empty vector
- malformed lines return [`PersistError::Io`](src/storage/common.rs#L13) with `InvalidData`

## Ordering and Range Semantics

- append methods always write one JSON object per line
- `read_books*` and `read_trades*` preserve file order
- `read_events*` merges book and trade streams by ascending sequence
- `*_in_range` methods use inclusive `from_sequence` / `to_sequence` bounds
- `None` for a bound means it is open-ended on that side
- missing `book.jsonl` or `trades.jsonl` files are treated as empty streams, not hard errors

## RollingStore Contract

- [`RollingStore::new`](src/storage/rolling.rs#L77) creates the persistence root if needed.
- [`RollingStore::with_retention`](src/storage/rolling.rs#L86) returns an updated store handle with retention settings attached.
- [`RollingStore::append_book`](src/storage/rolling.rs#L92) and [`RollingStore::append_trade`](src/storage/rolling.rs#L113) write normalized events, not provider-native payloads.
- Discovery APIs operate on directory/file presence and do not require a separate index.
- Readback APIs parse the same JSONL files the writer produces, so replay stays aligned with persisted runtime output.

## MarketDataWal Contract

[`MarketDataWal`](src/recovery/wal.rs#L14) is an additive binary WAL foundation for normalized
market-data capture. It does not replace [`RollingStore`](src/storage/rolling.rs#L21); JSONL remains the
compatibility, dashboard, and research-friendly format.

The WAL uses fixed-size headers with:

- magic and version,
- record kind,
- WAL sequence,
- provider and normalized event sequences,
- exchange and receive timestamps,
- payload length,
- checksum, and
- previous-record checksum link.

[`MarketDataWal::open`](src/recovery/wal.rs#L28) validates existing bytes before appending. Corrupt
records, broken checksum links, invalid record kinds, and truncated tails fail
closed through [`PersistError::Io`](src/storage/common.rs#L13) with `InvalidData`. [`MarketDataWal::replay`](src/recovery/wal.rs#L128)
materializes decoded [`MarketDataWalRecord`](src/storage/common.rs#L175) values, and
[`MarketDataWal::inspect_path`](src/recovery/wal.rs#L145) validates a file without returning payloads.
[`MarketDataWal::replay_filtered`](src/recovery/wal.rs#L136) scans in the same deterministic order and
only materializes records matching [`MarketDataWalReplayFilter`](src/storage/common.rs#L236).

Sync policy is intentionally small in this first foundation:

- `sync_on_write = false`: append to the OS page cache;
- `sync_on_write = true`: call [`sync_data`](src/market_data/market_data_segmented.rs#L362) after each append.

The single-file type remains unchanged for existing callers. New deployments
that need rotation and asynchronous file ownership can select the additive
segmented and bounded-writer APIs below. Raw provider capture and optional
columnar export remain separate layers because their payload and dependency
contracts differ from normalized WAL persistence.

## Segmented WAL Contract

[`SegmentedMarketDataWal`](src/market_data/market_data_segmented.rs#L204) stores files as:

`<root>/segment-<20-digit-id>.ofmw`

and installs an atomic recovery manifest at:

`<root>/manifest.ofmm`

The manifest is an accelerator, not the authority. Every open scans segment
files in id order and validates:

- ids begin at `1` and remain contiguous;
- every non-final segment ends with an explicit `SegmentSeal` frame;
- WAL sequences remain globally contiguous across files;
- each first frame links to the previous segment's final checksum;
- frame checksum, payload length, kind, and version are valid;
- only the final segment may be unsealed or empty.

Corruption fails closed before an append handle is returned. Filtered replay
still validates every frame and rolls back records added to the caller's output
if any segment or link fails. Existing single-file frame version and record
discriminants remain unchanged.

Rotation uses a soft byte target: a single valid record may exceed the target,
but records never split across segments. The writer reserves room for a seal
when deciding whether to rotate a non-empty segment. `SegmentSeal` is
writer-reserved; callers seal through
[`SegmentedMarketDataWal::seal_active_segment`](src/market_data/market_data_segmented.rs#L347).

### Sync policies

- [`MarketDataWalSyncPolicy::Never`](src/market_data/market_data_segmented.rs#L38) leaves durability to an explicit
  [`SegmentedMarketDataWal::sync_data`](src/market_data/market_data_segmented.rs#L362) barrier.
- [`MarketDataWalSyncPolicy::EveryRecord`](src/market_data/market_data_segmented.rs#L40) calls [`sync_data`](src/market_data/market_data_segmented.rs#L362) after every frame.
- [`MarketDataWalSyncPolicy::EveryRecords`](src/market_data/market_data_segmented.rs#L42) syncs after the configured frame
  count.
- [`MarketDataWalSyncPolicy::OnSegmentSeal`](src/market_data/market_data_segmented.rs#L45) syncs when a segment is sealed and
  is the default.

An append returning successfully means the frame reached the file/page-cache
write path. It does not mean stable-storage durability unless the selected sync
policy performed a sync or the caller completed an explicit sync barrier.

## Bounded Writer Contract

```mermaid
flowchart LR
  P1[Market-data producer] -->|try_append_owned| Q[Bounded FIFO queue]
  P2[Additional producer] -->|try_append_owned| Q
  Q --> W[Single WAL owner thread]
  W --> S[SegmentedMarketDataWal]
  S --> F[Page cache / filesystem]
  C[Control plane] -->|flush / shutdown| Q
```

[`BoundedMarketDataWalWriter`](src/market_data/market_data_writer.rs#L701) opens one [`SegmentedMarketDataWal`](src/market_data/market_data_segmented.rs#L204) and moves it
to one background thread. Cloneable [`MarketDataWalProducer`](src/market_data/market_data_writer.rs#L484) handles call
[`MarketDataWalProducer::try_append_owned`](src/market_data/market_data_writer.rs#L497) without waiting for queue space or
performing filesystem I/O. The bounded standard-library FIFO preserves the
order in which accepted commands reach its receiver; simultaneous producers
must not infer a venue-global ordering beyond that accepted queue order.

Two independent limits bound memory:

- record count through [`BoundedMarketDataWriterConfig::with_queue_capacity`](src/market_data/market_data_writer.rs#L122);
- aggregate queued payload bytes through
  [`BoundedMarketDataWriterConfig::with_max_queued_payload_bytes`](src/market_data/market_data_writer.rs#L128).

The record-count bound also bounds command overhead. The payload-byte bound
covers queued payload buffers, not the one record currently being written.
`try_append_owned` consumes a [`MarketDataWalRecordInput`](src/market_data/market_data_writer.rs#L27), and every rejection
variant exposes [`MarketDataWriterTryError::into_input`](src/market_data/market_data_writer.rs#L173) so callers can retry,
route to alternate storage, or return the `Vec<u8>` to a pool. No pressure path
silently discards an input.

[`MarketDataWalProducer::try_append_copy`](src/market_data/market_data_writer.rs#L573) is a convenience API and allocates a
payload copy. Use owned, preallocated buffers on latency-sensitive paths.
[`MarketDataWalProducer::try_append_normalized_owned`](src/market_data/market_data_writer.rs#L597) transfers a canonical
[`BookUpdate`](../of_core/src/domain/domain.rs#L42) or
[`TradePrint`](../of_core/src/domain/domain.rs#L93) to
the worker. The producer computes only encoded length and queue accounting;
the worker writes the versioned `OFNE` envelope into reusable scratch storage.
[`decode_normalized_market_data_record`](src/market_data/normalized_codec.rs#L240) restores the event and persisted
quality bits for deterministic live-versus-replay behavior. Queue or codec
failure returns the canonical event through
[`NormalizedMarketDataWriterTryError::into_input`](src/market_data/market_data_writer.rs#L222).
[`BoundedMarketDataWalWriter::flush`](src/market_data/market_data_writer.rs#L782) and
[`BoundedMarketDataWalWriter::shutdown`](src/market_data/market_data_writer.rs#L799) are intentionally blocking control-
plane barriers. `shutdown` fences new submissions, waits for submissions
already entering the nonblocking call, drains earlier accepted records, syncs,
and joins the worker.

Metrics distinguish:

- accepted records and payload bytes;
- queued depth/bytes and high-water marks;
- written records and last written sequence;
- highest accepted/written receive timestamps and event-time backlog;
- last sequence covered by a known sync barrier;
- full, byte-full, oversized, reserved-kind, and stopped rejections;
- write/sync failures, abandoned queued records, degraded state, and stop state.

On an append or sync failure, the worker stops admission, records diagnostic
text, marks itself degraded, accounts for queued records it cannot write, and
disconnects producers. Hosts should map this state through their configured
[`MarketDataPersistenceFailureAction`](src/storage/policy.rs#L63) instead of continuing silently.

## Provider-Native Raw Capture

Raw capture is an evidence stream before normalization. It supports forensic
replay, adapter regression tests, provider certification, and proof of which
bytes an adapter observed. It does not replace the normalized WAL: keep raw and
normalized roots separate and correlate them by provider sequence and time.

[`RawCaptureMetadata`](src/market_data/raw_capture.rs#L98) stores compact numeric identities instead of allocating
provider, venue, or symbol strings per message. The host owns the dictionaries
that map those ids to deployment metadata. The enclosing WAL frame supplies
the global capture sequence, provider sequence, exchange and receive
timestamps, payload checksum, and previous-checksum link. The fixed `OFRC`
envelope supplies provider, adapter, connection, subscription, venue,
instrument, timestamp-source, and payload-handling metadata.

[`RawCaptureTimestampSource`](src/market_data/raw_capture.rs#L26) distinguishes userspace, kernel-software, and
hardware receive timestamps. Preserve provenance with the numeric value; do
not compare hardware-clock and system-clock timestamps until the host applies
its clock-correlation policy.

[`prepare_raw_capture_payload`](src/market_data/raw_capture.rs#L259) clears a reusable `Vec<u8>` and writes only the
fixed envelope. A transport can append provider bytes and construct
[`RawCaptureRecordInput::from_encoded_payload`](src/market_data/raw_capture.rs#L318) without another payload copy.
[`RawCaptureRecordInput::copy_from_slice`](src/market_data/raw_capture.rs#L296) is the convenient one-copy path.
Malformed envelopes return [`RawCaptureInputError`](src/market_data/raw_capture.rs#L220) with the allocation; queue
rejections return [`RawCaptureTryError`](src/market_data/raw_capture.rs#L439) with the complete record.

[`BoundedRawCaptureWriter`](src/market_data/raw_capture.rs#L543) delegates queue bounds, sync policy, failure
fencing, and lock-free metrics to the single-owner segmented writer. Capture
has no silent drop policy: callers handle `Full`, `BytesFull`,
`PayloadTooLarge`, and `Stopped` explicitly.

Security remains host policy. Never capture credentials, access tokens,
private keys, or unredacted authentication messages. Set
[`RawCaptureFlags::REDACTED`](src/market_data/raw_capture.rs#L61) only after redaction succeeds. Compression and
encryption codecs and key management are deliberately outside this crate; the
flags describe bytes but do not transform them.

## WAL Replay Filters

[`MarketDataWalReplayFilter`](src/storage/common.rs#L236) lets replay tools narrow a WAL scan without
changing the append format or the existing unfiltered [`MarketDataWal::replay`](src/recovery/wal.rs#L128)
API.

Filters are inclusive and can be combined:

- WAL sequence range;
- provider-native sequence range;
- normalized event sequence range;
- exchange timestamp range;
- receive timestamp range;
- exact [`MarketDataWalRecordKind`](src/storage/common.rs#L55).

The scanner still validates every complete frame in order and reports bytes
consumed from the scan. Only matching records are pushed into the caller-owned
output vector, which avoids retaining unrelated payloads during sequence- or
time-bounded recovery and research workflows.

## Cold JSONL Export

[`FileMarketDataJsonlExportWriter`](src/storage/retention.rs#L176) provides the first cold research export path
without adding Arrow or Parquet dependencies to the hot persistence crate. It
exports decoded [`MarketDataWalRecord`](src/storage/common.rs#L175) values to partition files under:

`<root>/<venue>/<symbol>/<stream>-<first-seq>-<last-seq>.jsonl`

Each JSONL row includes:

- schema version,
- venue, symbol, and stream,
- record kind,
- WAL, provider, and normalized event sequences,
- exchange and receive timestamps,
- raw payload bytes as lowercase hex.

[`FileMarketDataJsonlExportWriter::export_records`](src/storage/retention.rs#L193) writes records already held
by the caller. [`FileMarketDataJsonlExportWriter::export_wal`](src/storage/retention.rs#L238) combines
[`MarketDataWal::replay_filtered`](src/recovery/wal.rs#L136) with JSONL export for sequence/time/kind
bounded cold-store jobs.

[`MarketDataColdExportPartition`](src/storage/retention.rs#L64) records file path, format, record count,
bytes written, first/last WAL sequence, first/last exchange timestamp, and a
checksum over exported bytes. [`MarketDataColdExportManifest::from_partitions`](src/storage/retention.rs#L159)
combines one or more partition summaries for batch jobs.

[`MarketDataColdExportFormat`](src/storage/retention.rs#L13) includes JSONL, CSV, Parquet, Arrow, and custom
variants so future exporters can share manifest semantics. This crate currently
ships the dependency-free JSONL writer only.

## Retention And Tiering Planner

[`plan_market_data_retention`](src/storage/retention.rs#L445) is a pure retention policy helper for one WAL
range. It does not delete files or run a background worker. Hosts pass in the
range age, byte size, cold-export verification state, incident-window state, and
checkpoint dependency state; the planner returns explicit actions and reasons.

[`MarketDataRetentionPolicy::conservative`](src/storage/retention.rs#L308) defaults to:

- require verified cold export before hot WAL deletion;
- preserve incident windows;
- keep at least two checkpoints after WAL dependencies are gone;
- no age or byte pressure until configured by the host.

The planner keeps hot WAL when:

- the range is still inside the hot retention window;
- the range is inside an incident window;
- a checkpoint still depends on that WAL range;
- cold export is required but not verified.

It permits hot WAL deletion only when age or byte pressure is active, no
checkpoint depends on the range, and cold export policy is satisfied.

## Market-Data Checkpoints

[`FileMarketDataCheckpointStore`](src/recovery/checkpoint.rs#L197) persists opaque checkpoint payloads beside the
market-data WAL. The crate does not dictate the payload codec. A host may store
a serialized order book, analytics accumulator, signal state, sequence cache,
runtime subscription baseline, or a custom binary blob.

Each checkpoint records:

- checkpoint id and kind,
- venue and symbol through its store path,
- last applied [`MarketDataWalSequence`](src/storage/common.rs#L44),
- provider and normalized event sequence anchors when known,
- creation timestamp,
- payload version,
- payload byte length, and
- checksum over the binary frame.

The layout is:

`<root>/<venue>/<symbol>/checkpoints/<checkpoint-id>.ofmc`

[`save_checkpoint`](src/recovery/checkpoint.rs#L217) writes a temporary file and renames it into place. A zero id
lets the store assign the next id for the venue/symbol. Explicit ids must be
greater than all existing ids for that venue/symbol, and an existing id fails
with `AlreadyExists` instead of overwriting evidence. [`load_latest`](src/recovery/checkpoint.rs#L329) walks
backward by id and returns the newest valid checkpoint, optionally filtered by
[`MarketDataCheckpointKind`](src/storage/common.rs#L86).

Retention is explicit:

- `with_retain_last(0)` disables automatic pruning;
- `with_retain_last(n)` keeps the newest `n` checkpoint files after each save;
- [`prune_old`](src/recovery/checkpoint.rs#L377) can be called manually by operators or runtime maintenance code.

Recovery-oriented hosts should load the latest valid checkpoint, restore the
opaque payload into their domain state, then replay WAL records with sequence
greater than `checkpoint.wal_sequence`.

## Market-Data Recovery Planner

[`plan_market_data_recovery`](src/recovery/checkpoint.rs#L585) is a pure policy helper for production restore
flows. It combines an optional checkpoint manifest with a
[`MarketDataWalIntegrityReport`](src/storage/policy.rs#L12) and returns a [`MarketDataRecoveryPlan`](src/recovery/checkpoint.rs#L559) with
explicit host actions.

The planner distinguishes:

- clean replay from checkpoint;
- clean replay from WAL start when policy permits it;
- missing checkpoint under fail-closed policy;
- checksum or header corruption;
- truncated WAL tail;
- sequence-gap replay;
- sequence-gap replay requiring a fresh provider snapshot.

[`MarketDataRecoveryPolicy::fail_closed`](src/recovery/checkpoint.rs#L472) is the conservative default: require a
checkpoint, reject truncated tails, reject sequence gaps, request snapshots for
gaps when gaps are explicitly allowed, and keep trading disabled unless replay is
clean. [`MarketDataRecoveryPolicy::replay_from_wal_start`](src/recovery/checkpoint.rs#L483) lets research or
bootstrap tools recover from sequence `1` when no checkpoint exists.

The planner does not open files, spawn workers, mutate runtime state, or replay
payloads. Hosts should use it after checkpoint lookup and WAL inspection, then
execute the returned actions in order:

- restore checkpoint payload when present;
- replay WAL tail from `replay_from_sequence` to `replay_to_sequence`;
- request fresh provider snapshot when `requires_fresh_snapshot` is true;
- keep trading disabled when `trading_enabled` is false;
- abort when `MarketDataRecoveryPlan::is_impossible()` is true.

## Production Persistence Policy And Health

[`MarketDataPersistencePolicy`](src/storage/policy.rs#L80) gives hosts an explicit vocabulary for
production market-data persistence modes:

- [`MarketDataPersistenceMode::Disabled`](src/storage/policy.rs#L51)
- [`MarketDataPersistenceMode::InlineStrict`](src/storage/policy.rs#L53)
- [`MarketDataPersistenceMode::BoundedAsync`](src/storage/policy.rs#L55)
- [`MarketDataPersistenceMode::BestEffort`](src/storage/policy.rs#L57)

[`MarketDataPersistenceFailureAction`](src/storage/policy.rs#L63) records what the host should do when the
path degrades: mark degraded, stop market data, stop trading, fail the process,
or switch to memory-only retention. The policy does not start a worker or change
[`MarketDataWal`](src/recovery/wal.rs#L14) behavior; it is stable configuration metadata for runtimes,
dashboards, and safety-policy integration.

[`MarketDataPersistenceHealth`](src/storage/policy.rs#L141) reports whether persistence is enabled,
degraded, lagging, dropping records, or surfacing write/sync errors. Hosts can
derive it from [`MarketDataWalMetrics`](src/storage/policy.rs#L32) with
[`MarketDataPersistenceHealth::from_wal_metrics`](src/storage/policy.rs#L168) and then attach queue-depth,
lag, pending bytes, drops, or last-error metadata from their writer.

## Backpressure Policy

[`MarketDataBackpressurePolicy`](src/storage/policy.rs#L297) evaluates writer queue depth, record lag,
nanosecond lag, pending bytes, and degraded persistence state for one candidate
record. It returns a [`MarketDataBackpressureDecision`](src/storage/policy.rs#L380) with a single action:
accept, reject, drop the current record, ask the host queue to drop an older or
lower-priority record, stop market data, stop trading, fail the process, or
switch to memory-only retention.

The helper is deterministic and allocation-free. Hosts still own the actual
queue, circuit breaker, adapter disconnect, and alerting behavior.

Useful policies:

- [`MarketDataBackpressureDropPolicy::RejectNew`](src/storage/policy.rs#L239) for strict capture paths,
- [`MarketDataBackpressureDropPolicy::DropNewest`](src/storage/policy.rs#L241) for best-effort diagnostics,
- [`MarketDataBackpressureDropPolicy::DropOldest`](src/storage/policy.rs#L243) for bounded rolling queues,
- [`MarketDataBackpressureDropPolicy::DropLowestPriority`](src/storage/policy.rs#L245) for priority queues,
- [`MarketDataBackpressureDropPolicy::PreserveTrades`](src/storage/policy.rs#L247) when trades should be
  retained before ordinary depth updates.

## Quick Example

```rust
use of_core::{Side, SymbolId, TradePrint};
use of_persist::RollingStore;

let store = RollingStore::new("data").expect("store");

store.append_trade(&TradePrint {
    symbol: SymbolId {
        venue: "CME".to_string(),
        symbol: "ESM6".to_string(),
    },
    price: 505_000,
    size: 2,
    aggressor_side: Side::Ask,
    sequence: 1,
    ts_exchange_ns: 1,
    ts_recv_ns: 2,
}).expect("append");
```

## Readback Example

```rust
use of_persist::RollingStore;

let store = RollingStore::new("data").expect("store");
let venues = store.list_venues().expect("list venues");
let symbols = store.list_symbols("CME").expect("list symbols");
let streams = store.list_streams("CME", "ESM6").expect("list streams");
let trades = store
    .read_trades_in_range("CME", "ESM6", Some(10), Some(100))
    .expect("read trades");

println!("venues={venues:?} symbols={symbols:?} streams={streams:?}");
for trade in trades {
    println!("seq={} price={} size={}", trade.sequence, trade.price, trade.size);
}
```

## Binary WAL Example

```rust,no_run
use of_persist::{MarketDataWal, MarketDataWalConfig, MarketDataWalRecordKind};

let path = "data/CME/ESM6/normalized.wal";
let mut wal = MarketDataWal::open(
    MarketDataWalConfig::new(path).with_sync_on_write(false),
)?;

let sequence = wal.append_record(
    MarketDataWalRecordKind::TradePrint,
    42,
    1001,
    1_700_000_000,
    1_700_000_050,
    b"encoded-normalized-trade",
)?;

let mut records = Vec::new();
let replay = wal.replay(&mut records)?;
println!("sequence={sequence:?} replayed={}", replay.records);
# Ok::<(), of_persist::PersistError>(())
```

## Segmented WAL Example

```rust,no_run
use of_persist::{
    MarketDataWalRecordKind, MarketDataWalSyncPolicy, SegmentedMarketDataWal,
    SegmentedMarketDataWalConfig,
};

let config = SegmentedMarketDataWalConfig::new("data/CME/ESM6/normalized-wal")
    .with_max_segment_bytes(256 * 1024 * 1024)
    .with_max_payload_bytes(1024 * 1024)
    .with_sync_policy(MarketDataWalSyncPolicy::OnSegmentSeal);
let mut wal = SegmentedMarketDataWal::open(config)?;

wal.append_record(
    MarketDataWalRecordKind::TradePrint,
    42,
    1001,
    1_700_000_000,
    1_700_000_050,
    b"encoded-normalized-trade",
)?;
wal.sync_data()?;

let report = SegmentedMarketDataWal::inspect_root("data/CME/ESM6/normalized-wal")?;
assert!(report.valid);
# Ok::<(), of_persist::PersistError>(())
```

## Bounded Writer Example

```rust,no_run
use of_persist::{
    BoundedMarketDataWalWriter, BoundedMarketDataWriterConfig,
    MarketDataWalRecordInput, MarketDataWalRecordKind, SegmentedMarketDataWalConfig,
};

let wal = SegmentedMarketDataWalConfig::new("data/CME/ESM6/normalized-wal")
    .with_max_payload_bytes(1024 * 1024);
let writer = BoundedMarketDataWalWriter::start(
    wal,
    BoundedMarketDataWriterConfig::new()
        .with_queue_capacity(8_192)
        .with_max_queued_payload_bytes(64 * 1024 * 1024),
)?;
let producer = writer.producer();

let input = MarketDataWalRecordInput::new(
    MarketDataWalRecordKind::TradePrint,
    42,
    1001,
    1_700_000_000,
    1_700_000_050,
    Vec::from(&b"encoded-normalized-trade"[..]),
);
if let Err(rejected) = producer.try_append_owned(input) {
    let input = rejected.into_input();
    eprintln!("persistence pressure; retained {} payload bytes", input.payload_len());
}

// Control-plane only: drains accepted records, synchronizes, and joins.
let metrics = writer.shutdown().expect("writer shutdown");
assert!(metrics.stopped);
# Ok::<(), of_persist::PersistError>(())
```

## Raw Capture Example

```rust,no_run
use of_persist::{
    prepare_raw_capture_payload, BoundedMarketDataWriterConfig,
    BoundedRawCaptureWriter, RawCaptureFlags, RawCaptureMetadata,
    RawCaptureRecordInput, RawCaptureTimestampSource,
    SegmentedMarketDataWalConfig,
};

let writer = BoundedRawCaptureWriter::start(
    SegmentedMarketDataWalConfig::new("data/binance/raw-wal")
        .with_max_payload_bytes(2 * 1024 * 1024),
    BoundedMarketDataWriterConfig::new()
        .with_queue_capacity(16_384)
        .with_max_queued_payload_bytes(128 * 1024 * 1024),
)?;
let producer = writer.producer();
let metadata = RawCaptureMetadata::new(1, 7, 42)
    .with_subscription_id(9)
    .with_venue_id(100)
    .with_instrument_id(200)
    .with_timestamp_source(RawCaptureTimestampSource::KernelSoftware)
    .with_flags(RawCaptureFlags::REDACTED);

// Reuse this allocation. A transport can append after the fixed header.
let mut encoded = Vec::with_capacity(64 * 1024);
prepare_raw_capture_payload(metadata, &mut encoded);
encoded.extend_from_slice(br#"{"stream":"btcusdt@trade"}"#);
let input = RawCaptureRecordInput::from_encoded_payload(
    101,
    1_800_000_000,
    1_800_000_050,
    encoded,
).expect("capture envelope built by this process");

if let Err(rejected) = producer.try_capture_owned(input) {
    let encoded = rejected.into_input().into_encoded_payload();
    // Route explicitly or return `encoded` to the caller's buffer pool.
    drop(encoded);
}

writer.shutdown().expect("capture shutdown");
# Ok::<(), of_persist::PersistError>(())
```

## Replay Read Example

```rust
use of_persist::{RollingStore, StoredEvent};

let store = RollingStore::new("data").expect("store");
let events = store.read_events("CME", "ESM6").expect("read events");

for event in events {
    match event {
        StoredEvent::Book(book) => println!("book seq={} px={}", book.sequence, book.price),
        StoredEvent::Trade(trade) => println!("trade seq={} px={}", trade.sequence, trade.price),
    }
}
```

## Retention Example

```rust,no_run
use of_persist::{RetentionPolicy, RollingStore};

let store = RollingStore::new("data")?
    .with_retention(Some(RetentionPolicy {
        max_total_bytes: 2 * 1024 * 1024 * 1024,
        max_age_secs: 7 * 24 * 60 * 60,
    }));

let _ = store;
# Ok::<(), of_persist::PersistError>(())
```

## Retention Behavior

- `max_age_secs > 0`: files older than threshold are pruned.
- `max_total_bytes > 0`: oldest files are pruned until under limit.
- `0` means that limit is disabled.

## Error Semantics

- [`PersistError::Io`](src/storage/common.rs#L13) wraps filesystem and parse failures.
- directory creation happens eagerly on store creation, so path permission issues surface early.
- retention pruning is best-effort within normal append flows; it is not a separate daemon or background compactor.

## Real-World Use Cases

### 1. Incident review after a bad fill or missed signal

Read back the exact normalized book/trade stream that the runtime saw and
reconstruct the session around the problematic sequence range.

### 2. Research dataset generation

Persist normalized data during live or simulated sessions, then read back only
the venue/symbol windows needed for offline analysis.

### 3. Deterministic replay

Use [`read_events(...)`](src/storage/rolling.rs#L180) or [`read_events_in_range(...)`](src/storage/rolling.rs#L202) to feed ordered events
back into test or replay tooling.

## Detailed Example: Investigate A Sequence Window

```rust
use of_persist::{RollingStore, StoredEvent};

fn main() {
    let store = RollingStore::new("data").expect("store");
    let events = store
        .read_events_in_range("CME", "ESM6", Some(10_000), Some(10_150))
        .expect("events");

    for event in events {
        match event {
            StoredEvent::Book(book) => {
                println!(
                    "BOOK seq={} level={} px={} size={}",
                    book.sequence, book.level, book.price, book.size
                );
            }
            StoredEvent::Trade(trade) => {
                println!(
                    "TRADE seq={} px={} size={}",
                    trade.sequence, trade.price, trade.size
                );
            }
        }
    }
}
```

## Detailed Example: Discovery-First Replay Preparation

```rust
use of_persist::RollingStore;

fn main() {
    let store = RollingStore::new("data").expect("store");

    for venue in store.list_venues().expect("venues") {
        println!("venue={venue}");
        for symbol in store.list_symbols(&venue).expect("symbols") {
            let streams = store.list_streams(&venue, &symbol).expect("streams");
            println!("  symbol={symbol} streams={streams:?}");
        }
    }
}
```

## Source organization

[`src/lib.rs`](src/lib.rs) declares the crate facade, re-exports the public
surface, and includes the shared test module. Tests are colocated with
`market_data_segmented`, `market_data_writer`, `normalized_codec`, and
`raw_capture`; the broader persistence and recovery tests live under
[`src/testing/tests.rs`](src/testing/tests.rs).

| Area | Source and Tests | Responsibility |
| --- | --- | --- |
| Crate facade | [`src/lib.rs`](src/lib.rs); shared cases in [`src/testing/tests.rs`](src/testing/tests.rs) | Re-exports persistence contracts and implementations and includes the centralized JSONL, WAL, checkpoint, recovery, retention, export, policy, and backpressure tests. |
| Shared persistence contracts | [`src/storage/common.rs`](src/storage/common.rs); [`WAL append/replay tests`](src/testing/tests.rs#L376), [`replay filter tests`](src/testing/tests.rs#L460) | Defines common errors/results, WAL record and sequence types, record kinds, replay filters, and shared read/write metadata. |
| JSONL rolling store | [`src/storage/rolling.rs`](src/storage/rolling.rs); [`JSONL readback tests`](src/testing/tests.rs#L90), [`merged sequence-order test`](src/testing/tests.rs#L245), [`stream discovery tests`](src/testing/tests.rs#L303) | Appends human-readable book/trade streams, discovers stored venue/symbol streams, applies retention, and reads merged or range-bounded history. |
| Retention and hot/cold export | [`src/storage/retention.rs`](src/storage/retention.rs), [`src/storage/policy.rs`](src/storage/policy.rs); [`retention planner tests`](src/testing/tests.rs#L588), [`cold-export tests`](src/testing/tests.rs#L508), [`persistence policy tests`](src/testing/tests.rs#L1045), [`backpressure tests`](src/testing/tests.rs#L1087) | Defines deterministic retention/export decisions, persistence mode and failure policy, and bounded-writer pressure actions. |
| Single-file normalized WAL | [`src/recovery/wal.rs`](src/recovery/wal.rs); [`WAL append/replay tests`](src/testing/tests.rs#L376), [`corruption detection test`](src/testing/tests.rs#L726) | Appends, validates, reopens, inspects, filters, and replays binary normalized market-data frames. |
| Segmented normalized WAL | [`src/market_data/market_data_segmented.rs`](src/market_data/market_data_segmented.rs); inline [`rotation and checksum-chain tests`](src/market_data/market_data_segmented.rs#L811), [`manifest rebuild test`](src/market_data/market_data_segmented.rs#L926) | Rotates bounded segments under a global sequence/checksum chain, seals segments, and rebuilds atomic manifests from validated segment contents. |
| Normalized event codec | [`src/market_data/normalized_codec.rs`](src/market_data/normalized_codec.rs); inline [`book round-trip test`](src/market_data/normalized_codec.rs#L408), [`trade round-trip test`](src/market_data/normalized_codec.rs#L450), [`corruption test`](src/market_data/normalized_codec.rs#L491) | Encodes canonical book/trade values and quality flags into a versioned bounded binary envelope and rejects malformed or mismatched payloads. |
| Bounded WAL writer | [`src/market_data/market_data_writer.rs`](src/market_data/market_data_writer.rs); inline [`FIFO/flush test`](src/market_data/market_data_writer.rs#L1201), [`queue-bound tests`](src/market_data/market_data_writer.rs#L1247), [`normalized event writer test`](src/market_data/market_data_writer.rs#L1446) | Separates nonblocking producers from one file-owning worker with record and payload-byte queue bounds, flush/shutdown barriers, and ownership-preserving errors. |
| Provider-native raw capture | [`src/market_data/raw_capture.rs`](src/market_data/raw_capture.rs); inline [`envelope round-trip test`](src/market_data/raw_capture.rs#L684), [`bounded writer replay test`](src/market_data/raw_capture.rs#L713), [`rejection ownership test`](src/market_data/raw_capture.rs#L749) | Stores provider-native evidence with source metadata and bounded replay while preserving rejected input allocations for retry or alternate handling. |
| Checkpoints and recovery planning | [`src/recovery/checkpoint.rs`](src/recovery/checkpoint.rs); [`checkpoint store tests`](src/testing/tests.rs#L745), [`recovery planner tests`](src/testing/tests.rs#L922) | Persists opaque state snapshots with sequence anchors, validates checkpoint integrity, and classifies deterministic restore/replay/snapshot/fail-closed actions. |
| Bounded immutable WAL reads | [`src/recovery/bounded_replay.rs`](src/recovery/bounded_replay.rs); no focused test is currently present in [`src/testing/tests.rs`](src/testing/tests.rs) | Reads immutable regular-file WAL snapshots under scan, selected-record, and copied-payload limits while validating the complete checksum and sequence chain. |
| Shared persistence test suite | [`src/testing/tests.rs`](src/testing/tests.rs) | Tests compatibility JSONL behavior and centralized WAL, export, retention, checkpoint, recovery, persistence policy, and backpressure contracts. |
