# Bounded Market-Data WAL Writer

[`BoundedMarketDataWalWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L701)
owns a [`SegmentedMarketDataWal`](segmented-market-data-wal.md) on one
background thread and gives callers nonblocking admission handles. It is for
producer paths that must bound queued record count and payload bytes without
performing filesystem I/O inline. A queue acceptance means the worker accepted
the record; it does not mean the record is durable. Use flush barriers when a
known sync boundary is required.

## Set queue bounds

[`BoundedMarketDataWriterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L99)
defaults to 4,096 queued records and 64 MiB of queued payload bytes. Construct
it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L117)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L105),
then set limits with
[`with_queue_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L122),
[`with_max_queued_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L128),
and optionally [`with_thread_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L134).
Read them through [`queue_capacity()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L140),
[`max_queued_payload_bytes()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L145),
and [`thread_name()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L150).
Zero capacity is invalid at writer start. The WAL configuration separately
sets the maximum per-record encoded payload size.

## Submit records

Start the worker with
[`BoundedMarketDataWalWriter::start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L712),
which opens and validates the segmented WAL before spawning the worker. Get a
cloneable [`MarketDataWalProducer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L484)
using [`producer()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L738).
Submit an owned [`MarketDataWalRecordInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L27)
through [`try_append_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L497),
or copy a borrowed payload with [`try_append_copy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L573).
The writer facade exposes these as
[`try_append_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L743)
and [`try_append_copy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L751).
Owned inputs are created through
[`MarketDataWalRecordInput::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L38);
its getters expose [`kind()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L57),
[`provider_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L62),
[`event_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L67),
[`ts_exchange_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L72),
[`ts_recv_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L77),
[`payload()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L82),
[`payload_len()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L87),
and [`into_payload()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L92).

Use [`try_append_normalized_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L597)
for a typed canonical book/trade input. The worker encodes it into reusable
scratch storage; caller-side admission checks representability and reserves
queue capacity. The typed input is defined by
[`NormalizedMarketDataRecordInput`](normalized-event-codec.md), with encoding
and decoding behavior described in that reference.

On rejection, [`MarketDataWriterTryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L158)
returns the original input through
[`into_input()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L173).
Its cases are [`Full`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L160),
[`BytesFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L162),
[`PayloadTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L164),
[`ReservedRecordKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L166),
and [`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L168).
The normalized admission variant
[`NormalizedMarketDataWriterTryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L202)
also has [`InvalidInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L210);
recover its event with [`into_input()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L222)
and inspect a codec error with
[`codec_error()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L233).
Because rejected inputs are returned, callers can explicitly retry, route to
another store, or release their buffer without losing ownership.

## Flush, observe, and stop

[`flush`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L782)
waits for earlier submissions and syncs the active segment. It is a blocking
control-plane operation. [`shutdown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L799)
stops new submissions, waits for concurrent submissions already in progress,
drains the queue, syncs, and joins the worker. Both can return
[`MarketDataWriterControlError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L266):
[`WorkerStopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L268),
[`Persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L270),
or [`WorkerPanicked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L272).

Inspect a lock-free snapshot through
[`metrics()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L787)
and the last persistence failure through
[`last_error()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L792).
[`BoundedMarketDataWriterMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L292)
reports accepted/written records and bytes, event-time lag, queue depth and
high-water marks, rejections, abandoned work, persistence failures, flushes,
last-written and last-synced sequences, degraded/stopped state, and worker
panics. The exact fields are linked here: [`accepted_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L294),
[`accepted_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L296),
[`written_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L298),
[`written_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L300),
[`latest_accepted_ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L302),
[`latest_written_ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L304),
[`event_time_lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L306),
[`abandoned_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L308),
[`abandoned_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L310),
[`queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L312),
[`queue_high_watermark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L314),
[`queued_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L316),
[`queued_payload_high_watermark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L318),
[`full_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L320),
[`bytes_full_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L322),
[`payload_too_large_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L324),
[`reserved_kind_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L326),
[`invalid_normalized_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L328),
[`stopped_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L330),
[`write_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L332),
[`sync_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L334),
[`flushes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L336),
[`last_written_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L338),
[`last_synced_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L340),
[`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L342),
[`stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L344), and
[`worker_panics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L346).

## Example

```rust
use of_persist::{
    BoundedMarketDataWalWriter, BoundedMarketDataWriterConfig,
    MarketDataWalRecordInput, MarketDataWalRecordKind, SegmentedMarketDataWalConfig,
};

let root = std::env::temp_dir().join("orderflow-bounded-wal-example");
let writer = BoundedMarketDataWalWriter::start(
    SegmentedMarketDataWalConfig::new(root),
    BoundedMarketDataWriterConfig::new()
        .with_queue_capacity(256)
        .with_max_queued_payload_bytes(2 * 1024 * 1024),
)?;
let producer = writer.producer();
let input = MarketDataWalRecordInput::new(
    MarketDataWalRecordKind::TradePrint, 10, 20, 1_000, 1_001,
    b"encoded trade payload".to_vec(),
);
if let Err(error) = producer.try_append_owned(input) {
    eprintln!("capture admission failed: {error}");
    let returned_input = error.into_input();
    drop(returned_input);
}
writer.flush()?;
let metrics = writer.shutdown()?;
assert!(!metrics.degraded);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The writer exposes queue and filesystem outcomes, but it does not decide
whether trading should continue when persistence degrades. Connect
[`MarketDataPersistenceHealth`](runtime-persistence.md) to host safety policy,
and choose explicitly whether to halt, mark degraded, or fall back. Producer
methods are the bounded ingress; flush, shutdown, and filesystem recovery
belong on control-plane threads.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`NormalizedMarketDataWriterTryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L202)

| Variant field | Meaning |
| --- | --- |
| [`InvalidInput.input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L212) | Rejected canonical event. |
| [`InvalidInput.error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L214) | Codec validation failure. |
