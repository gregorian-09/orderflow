# Raw Provider Capture

Raw capture stores provider-native bytes before protocol decoding or
normalization. [`BoundedRawCaptureWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L543)
puts each record in the segmented market-data WAL, adding a versioned envelope
for source identity, timestamp provenance, representation flags, and provider
payload. It is useful when operators need to reproduce decoder behavior from
the exact captured message. It does not implement a transport, normalize
messages, redact automatically, encrypt, decompress, or guarantee provider
session semantics.

## Describe the captured message

[`RawCaptureMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L98)
is constructed with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L119)
from host-assigned provider, adapter-instance, and connection identifiers.
Optional correlation identifiers are added with
[`with_subscription_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L133),
[`with_venue_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L139),
and [`with_instrument_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L145).
Timestamp provenance is set with
[`with_timestamp_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L151);
[`RawCaptureTimestampSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L26)
distinguishes [`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L29),
[`Userspace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L31),
[`KernelSoftware`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L33),
and [`Hardware`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L35).

[`RawCaptureFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L53)
records representation facts. Its
[`COMPRESSED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L57),
[`ENCRYPTED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L59),
[`REDACTED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L61), and
[`TRUNCATED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L63)
constants are caller assertions about how bytes were handled. Add flags using
[`union`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L90), create
and inspect values with [`empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L66),
[`from_bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L71),
[`bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L80), and
[`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L85), or
store them on metadata through
[`with_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L160).
Unknown flag bits are rejected.

The metadata fields are [`provider_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L100),
[`adapter_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L102),
[`connection_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L104),
[`subscription_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L106),
[`venue_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L108),
[`instrument_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L110),
[`timestamp_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L112),
and [`flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L114).
Zero means an optional numeric identifier is unavailable; identifiers are
host-managed dictionary values, not strings embedded in each message.

## Encode and preserve ownership

[`prepare_raw_capture_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L259)
clears a reusable vector and writes the 56-byte version 1 envelope header.
Append provider bytes to that buffer, then transfer it to
[`RawCaptureRecordInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L289)::[`from_encoded_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L318)
to validate and take ownership without copying the payload. To encode from a
borrowed payload, use
[`encode_raw_capture_payload_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L278).
[`RawCaptureRecordInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L289)::[`copy_from_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L296)
is simpler but copies the supplied provider bytes into a new envelope
allocation.

When pre-encoded input is invalid,
[`RawCaptureInputError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L220)
retains the original encoded vector. Inspect the cause with
[`error()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L227),
borrow the bytes with [`encoded_payload()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L232),
or recover both with [`into_parts()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L237).
[`RawCaptureDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L169)
distinguishes wrong WAL kind, truncated header, invalid magic, unsupported
version, invalid header length, unknown timestamp-source discriminant,
unknown flag bits, and nonzero reserved bytes.

The input exposes decoded header information through
[`metadata()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L363),
[`provider_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L368),
[`ts_exchange_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L373),
[`ts_recv_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L378),
[`provider_payload()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L383),
[`encoded_len()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L388),
and [`into_encoded_payload()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L393).
The envelope's WAL `event_sequence` is zero because the raw message has not
yet been normalized.

## Enqueue and drain

Start [`BoundedRawCaptureWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L543)
with segmented WAL and queue configs using
[`start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L553). Clone a
nonblocking [`RawCaptureProducer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L496)
with [`producer()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L563).
Submit owned records with
[`try_capture_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L502)
or copy borrowed bytes with
[`try_capture_copy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L513).
The writer itself also offers
[`try_capture_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L570).

Admission is immediate and bounded. A failed enqueue returns
[`RawCaptureTryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L439)
containing the original input, including for
[`Full`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L441),
[`BytesFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L443),
[`PayloadTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L445),
and [`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L447).
Use [`into_input()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L452)
to retry, route elsewhere, or return the payload to a pool. Never silently
discard a rejected input if capture completeness is required.

Read counters and the last persistence error through
[`metrics()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L531)
and [`last_error()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L536)
on a producer, or the corresponding writer methods at
[`metrics()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L585)
and [`last_error()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L590).
Call blocking [`flush()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L580)
from control-plane code to wait for earlier records and sync the active
segment. [`shutdown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L595)
stops admission, drains, syncs, and joins the writer. These barriers must not
run on the adapter's feed hot path.

## Replay

Segment replay returns generic
[`MarketDataWalRecord`](normalized-market-data-wal.md) values. Convert one to
[`RawCaptureRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L401)
with `TryFrom`; wrong record kinds or malformed envelopes return a decode error.
The decoded record fields are [`capture_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L403),
[`metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L405),
[`provider_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L407),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L409),
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L411),
and [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L413).

```rust
use of_persist::{
    BoundedMarketDataWriterConfig, BoundedRawCaptureWriter, RawCaptureFlags,
    RawCaptureMetadata, RawCaptureTimestampSource, SegmentedMarketDataWalConfig,
};

let root = std::env::temp_dir().join("orderflow-raw-capture-example");
let writer = BoundedRawCaptureWriter::start(
    SegmentedMarketDataWalConfig::new(&root),
    BoundedMarketDataWriterConfig::new(),
)?;
let metadata = RawCaptureMetadata::new(1, 7, 42)
    .with_timestamp_source(RawCaptureTimestampSource::Userspace)
    .with_flags(RawCaptureFlags::REDACTED);
let producer = writer.producer();
producer.try_capture_copy(metadata, 9, 1_000, 1_002, b"provider frame")?;
writer.flush()?;
let metrics = writer.shutdown()?;
assert!(metrics.written_records > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The example marks data redacted only because its input asserts that it is; the
library does not redact or encrypt for the caller. Store key management,
retention, privacy review, completeness policy, and replay decoder selection
remain host responsibilities. See the
[segmented WAL](segmented-market-data-wal.md) and
[persistence health and backpressure](runtime-persistence.md).
