# of_adapters

With `source-readiness`, `BinanceSnapshotAdapter::configure_readiness_scopes`
binds every active subscription to fixed consumer scopes. Symbol loss revokes
that scope at detection, before recovery scheduling; shared failure/reset/drop
revokes all bound scopes. No clock, callback or I/O runs during revocation.
New unbound subscriptions are rejected after binding. Default adapters retain
their existing behavior; fresh validated recovery/permission remains necessary
before reopening consumers.

`ItchMarketDataAdapter::configure_readiness_scopes` provides the same optional
fixed binding for Nasdaq. A detected application-channel gap affects every bound
instrument; revocation precedes retransmission, replay and transport cleanup.
Metadata updates close all bindings before publication. Contiguous nonmetadata
input preserves admission. Explicit close/reconnect, drop and classifier unwind
revoke consumers; a transport cancellation token is observed cooperatively on
the next poll. Source replay never grants native recovery or trading permission.

The Nasdaq canonical bridge optionally exposes `ItchRecoveryImage` and bounded
`ItchAcceptedPayload` evidence. Separate accepted baseline/final quote images and
the canonical baseline-prefix count let downstream recovery preserve available
post-snapshot trades. Accepted raw application payloads include metadata-only
messages with their original channel sequence, first receipt and recovery lane.
Owner/revision checks reject stale images, subscription reprojection and closed
sources. Evidence capture is explicitly enabled; default adapters allocate no
evidence payload or extra quote buffers. `recovery_identity` binds the actual
active wire locate/padded stock to canonical metadata checks. The opt-in
`of_runtime/nasdaq-recovery` driver owns this evidence and the metadata handoff.

The opt-in Binance snapshot service exposes immutable `BinanceRecoveryImage`
values for downstream atomic recovery. Each image binds the actual service owner,
symbol generation and accepted subscribed book projection; revalidation rejects
stale/foreign images, source gaps and lost readiness. This is book recovery
evidence, independently of trade-history recovery and metadata permission.

`of_adapters` defines the provider boundary between venue-specific feeds and the normalized Orderflow runtime.
It standardizes lifecycle, subscription, polling, and health reporting while keeping provider protocol details isolated.

## CME Security Definition decoding

The schema-13 option definition decoder exposes tag-309 underlying
`SecurityID` values and fixed-width tag-311 symbols. The spread decoder exposes
tag-602 leg IDs, tag-624 side, tag-623 ratio, and optional price/delta mantissas.
Both are borrowed allocation-free views, returned only after the full
definition and ordered repeating groups validate. Repo definitions can also
expose related repo IDs, symbols, optional GUIDs, and tailor-made broken-date
rows. Callers that need only the scalar definition can keep using the existing
decoders. Repo collateral details are not yet retained, and these views do not
infer option display format or VTT eligibility.

## Nasdaq canonical runtime bridge

`ItchMarketDataAdapter<C>` owns the Nasdaq recovery service and implements the
existing `MarketDataAdapter` trait. It validates explicit stock-locate/core-ID
mappings, checked price/quantity scales, and a host-resolved source-midnight UTC
epoch anchor. Displayed orders aggregate into depth-ranked quotes; tentative
order transitions and trades remain in application order. Late normalization
failure preserves caller output and accepted book/diagnostic state.

The default `ItchNoAggressor` records trades without inventing a core side.
Applications supply an explicit `ItchTradeClassifier` to emit TradePrint, with
classification provenance available alongside unclassified/non-printable
observations. Later snapshot-covered trade-history gaps fail closed by default;
quote-only recovery requires an explicit policy and reports the gap. Broken
trades require host analytics rebuild because RawEvent has no retraction form.
See the [canonical bridge runbook](https://github.com/gregorian-09/orderflow/blob/main/docs/ops/nasdaq-canonical-bridge.md).

```no_run
# #[cfg(feature = "nasdaq_itch")]
# fn example(service: of_adapters::ItchServiceConfig, source_midnight_epoch_ns: u64)
# -> Result<(), Box<dyn std::error::Error>> {
use of_adapters::{FixedPointScale, ItchMarketDataAdapter, ItchNoAggressor,
    ItchNormalizationConfig, ItchSymbolMapping, MarketDataAdapter, SubscribeReq};
use of_core::SymbolId;
let symbol = SymbolId { venue: "NASDAQ".into(), symbol: "AAPL".into() };
let mapping = ItchSymbolMapping::new(1, *b"AAPL    ", symbol.clone(),
    FixedPointScale::new(4)?, FixedPointScale::new(0)?)?;
let normalization = ItchNormalizationConfig::new(vec![mapping],
    source_midnight_epoch_ns, 10, 4096)?;
let mut adapter = ItchMarketDataAdapter::new(service, normalization, ItchNoAggressor)?;
adapter.connect()?;
adapter.subscribe(SubscribeReq { symbol, depth_levels: 10 })?;
let mut events = Vec::new();
adapter.poll(&mut events)?;
// Pass the adapter to of_runtime::Engine::new for the canonical runtime path.
# Ok(())
# }
```

## Nasdaq live and recovery service

With `nasdaq_itch`, `ItchRecoveryService` owns configured MoldUDP64 live and
retransmission sockets plus a SoupBinTCP GLIMPSE client. It buffers/reorders
bounded payloads, requests missing ranges, falls back to GLIMPSE, retries under
one original deadline, and atomically publishes complete snapshot/replay books.
Cancellation and terminal errors revoke readiness and release sockets. Explicit
restart retains the accepted minimum anchor and known stream high-water mark.
Enable `transport-tls` for verified GLIMPSE TLS. Call `poll()` regularly to drive
I/O, idle deadlines, and scheduled retries; connect attempts are synchronously
bounded. Book continuity does not establish metadata readiness or permission.
See the [service runbook](https://github.com/gregorian-09/orderflow/blob/main/docs/ops/nasdaq-recovery-service.md).

```no_run
# #[cfg(feature = "nasdaq_itch")]
# fn example() -> Result<(), Box<dyn std::error::Error>> {
use of_adapters::{ItchGlimpseEndpoint, ItchRecoveryService, ItchServiceConfig,
    ItchServiceLimits, transport::{DatagramConfig, TransportCancellation}};
let config = ItchServiceConfig::new(
    DatagramConfig::new("127.0.0.1:0".parse()?, 8192)?,
    "127.0.0.1:30001".parse()?,
    DatagramConfig::new("127.0.0.1:0".parse()?, 8192)?,
    "127.0.0.1:30002".parse()?,
    ItchGlimpseEndpoint::new("127.0.0.1:30003".parse()?, *b"SESSION001",
        b"reader", b"password", None)?,
    ItchServiceLimits::new(1024, 4096, 1_048_576)?,
)?;
let cancellation = TransportCancellation::default();
let mut service = ItchRecoveryService::connect(config, cancellation.clone())?;
let status = service.poll()?;
if let Some(book) = service.book() {
    println!("{} displayed orders through {:?}", book.len(), status.last_sequence);
}
cancellation.cancel();
service.close();
# Ok(())
# }
```

## Atomic Nasdaq snapshot replay

With `nasdaq_itch`, `ItchBufferedOrderBookRecovery::install_snapshot_replay`
validates a sealed GLIMPSE snapshot and the entire retained replay in a second
preallocated `ItchOrderBookRecovery`. Success swaps the complete live book into
the owner and releases its queue. A late sequence, capacity, or order error
preserves the destination book, readiness, sequence, and retained payloads.
Scratch must match the owner’s domain, order capacity, and message limit; its
contents are disposable and can be reused after failure. The method performs no
allocation or socket I/O. Session provenance, metadata, deadlines, cancellation,
and service orchestration remain the responsibility of the service owner.

## Source organization

Related implementations live under these umbrella directories in `src/`:

| Directory | Responsibility |
| --- | --- |
| `contracts/` | Adapter configuration, lifecycle contracts, discovery, factories, status, and normalization. |
| `protocols/` | Binary decoding, framing, datagrams, SoupBinTCP, MoldUDP64, and SBE. |
| `profiles/` | Wire profiles, discovery evidence, and profile conformance. |
| `recovery/` | Shared sequence tracking, recovery coordination, deadlines, and REST snapshot policy. |
| `capture/` | Capture containers, deterministic replay, timing, and recorded session events. |
| `websocket/` | Shared WebSocket transport, close handling, and connection policy. |
| `venues/` | Binance, CQG, and Rithmic adapters, plus CME and Nasdaq protocol families. |
| `sdk/` | Transport and venue composition contracts and orchestration. |
| `transport/` | Bounded TCP, TLS, UDP, multicast, and HTTP backends. |
| `testing/` | Shared crate-level adapter tests. |

`lib.rs` retains the existing module names, feature gates, and re-exports.
Filesystem grouping does not change public imports such as
`of_adapters::binance`, `of_adapters::itch`, or `of_adapters::transport`.

## Reusable binary streams

[`transport::StreamTransport`] provides bounded nonblocking TCP and verified TLS
independently of venue framing. Enable `transport-tls` for TLS; default features
remain unchanged. Passing a TLS configuration without that feature fails before
connecting, with no plaintext fallback. Existing internal WebSocket behavior and
legacy provider selection remain unchanged.

The host resolves a peer address and separately supplies the TLS server name.
System trust, hostname verification and TLS 1.2 minimum remain enabled. Additional
PEM roots and an optional PKCS#12 client identity are parsed before settings change;
debug/error formatting excludes identity bytes, passwords and plaintext.

```no_run
use of_adapters::transport::{
    StreamLimits, StreamSend, StreamTransport, TransportCancellation, TransportControl,
};
use std::time::Duration;

# fn example() -> Result<(), Box<dyn std::error::Error>> {
let cancellation = TransportCancellation::default();
let control = TransportControl::new(Duration::from_secs(2), cancellation.clone())?;
let limits = StreamLimits::new(8192, 8192)?;
let mut stream = StreamTransport::connect("127.0.0.1:9000".parse()?, limits, None, &control)?;
stream.begin_send(b"venue login bytes", &control)?;
loop {
    match stream.poll_send()? {
        StreamSend::Complete(_) => break,
        StreamSend::Pending => std::thread::sleep(Duration::from_millis(1)),
    }
}
stream.close();
# Ok(())
# }
```

Receive chunks and individual pending messages have positive configurable caps
up to 16 MiB each. Buffers are reserved before connecting; subsequent stream I/O
does not grow these buffers. `begin_send` copies bytes into stable owned storage,
so the caller may reuse its input while partial or blocked writes retain the exact
remaining bytes. Reads may run between polls. Receive callers supply space for the
configured chunk; small-buffer rejection happens before consuming socket data.
Pending, EOF and errors leave caller output unchanged. Read EOF preserves the
write direction for protocols that acknowledge a peer's half-close.

One absolute deadline and cancellation token may span connect, TLS handshake and
all I/O stages. An OS connect cannot be preempted: mid-connect cancellation is
observed when its bounded connect call returns. Admission errors preserve socket
and queue state. Cancellation, expiry or a fatal I/O error during an active send
makes the connection terminal and releases its socket. Confirmed plaintext write
counts do **not** establish remote delivery or rollback; the host must handle
ambiguous effects before retrying a request. Explicit close abandons the remaining
queue and reports its byte count; it does not promise a protocol logout or TLS
close-notify exchange. HTTP remains T02 follow-up work.

## Reusable UDP and multicast

[`transport::DatagramTransport`] owns a nonblocking UDP socket with a validated
[`transport::DatagramConfig`]. This backend uses safe `socket2` APIs for options
that must precede binding or are unavailable in `std`: address reuse, IPv6-only
sockets, outgoing multicast interfaces/hops, and Linux per-socket group delivery.
Existing provider/config APIs and default feature selection remain unchanged.

```no_run
use of_adapters::transport::{
    DatagramConfig, DatagramTransport, MulticastMembership,
    TransportCancellation, TransportControl,
};
use std::{net::Ipv4Addr, time::Duration};

# fn example() -> Result<(), Box<dyn std::error::Error>> {
let mut config = DatagramConfig::new("0.0.0.0:9000".parse()?, 8192)?;
config.add_membership(MulticastMembership::ipv4(
    "239.192.5.1".parse()?, Ipv4Addr::UNSPECIFIED,
)?)?;
let control = TransportControl::new(Duration::from_secs(2), TransportCancellation::default())?;
let mut backend = DatagramTransport::bind(&config, &control)?;
let mut output = vec![0; config.max_datagram()];
let outcome = backend.try_receive(&mut output, &control)?;
// Handle Data, Pending and consumed Oversized explicitly in the venue feed loop.
backend.close();
# let _ = outcome;
# Ok(())
# }
```

The positive payload limit is at most 65,507 bytes, the common IPv4/IPv6 ceiling
chosen by this backend. Application receive scratch is preallocated to that
configured limit plus one byte. Successful receives copy one complete datagram
and retain its OS source address; empty datagrams are valid data. Small caller
buffers, invalid destinations, over-limit sends and expired/cancelled controls
fail before socket I/O and preserve state. A consumed over-limit packet produces
`DatagramReceive::Oversized`, leaves caller output unchanged and reports a size
**lower bound**. On Windows, a Winsock truncation error loses source information
through `std`, so that outcome explicitly reports `source: None`. Pending and
error outcomes also preserve caller output; the next datagram remains separate.

Configuration admits at most 32 distinct receive group/interface pairs, rejects
family mismatches/duplicates and requires wildcard binds for multicast reception.
IPv6 memberships require a nonzero interface index; outgoing multicast chooses
an explicit configured index or a consistent destination scope. IPv6 sockets are
IPv6-only. IPv4 interface zero explicitly delegates routing/interface selection
to the OS. Reuse is opt-in and remains OS-specific; it does not enable reuse-port
load balancing. Linux multicast-all delivery is disabled so globally joined groups
cannot bypass this socket's memberships on shared ports. The bound port and
memberships select delivery; the host must still validate venue/channel identity
and source policy. UDP source addresses are not authenticated.

Bind publishes only after all options and joins succeed. Failures release the
candidate socket and prior memberships while preserving the supplied config;
already emitted join/leave network messages cannot be rolled back. Admission
cancellation/expiry preserves a bound backend; fatal I/O and unexpected short sends
release it and mark failure. Explicit close/drop releases all memberships without
hidden reconnects, background threads or retry queues. A successful send means
local OS acceptance, without delivery acknowledgement. UDP loss, duplication,
reordering, kernel buffer accounting and protocol recovery remain host concerns.

Native Linux evidence covers IPv4/IPv6 unicast (including zero and 65,507-byte
payloads), multicast loopback/shared-port group isolation, membership rollback,
IPv6 membership join, admission failure and terminal cleanup. IPv6 multicast
traffic and Windows/macOS behavior require their respective environment evidence.
See the [Rust UDP documentation](https://doc.rust-lang.org/std/net/struct.UdpSocket.html)
and [Winsock recvfrom contract](https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-recvfrom)
for the platform receive/truncation semantics used here. HTTP/HTTPS is the
remaining T02 backend; this change alone does not complete that package.

## Core API

- Trait: [`MarketDataAdapter`]
- Factory: [`create_adapter`]
- Events: [`RawEvent`] (`Book`, `Trade`)
- Config: [`AdapterConfig`], [`ProviderKind`], [`CredentialsRef`]
- Health: [`AdapterHealth`], [`AdapterOperationalStatus`],
  [`AdapterRuntimeMode`], [`AdapterConnectionState`]
- Binary foundation: [`ByteCursor`], [`BinaryByteOrder`],
  [`BinaryDecodeError`]
- SBE foundation: [`SbeMessageHeader`], [`SbeMessage`], [`SbeGroupLimits`],
  [`SbeRepeatingGroup`], [`SbeGroupEntry`], [`SbeRepeatingGroupIter`],
  [`SbeRepeatingGroupCursor`], [`SbeVariableData`],
  [`SbeVariableDataLength`], [`SbeVariableDataError`], [`SbeDecodeError`]
- Exact CME channel profile: [`CmeMdpChannel310BookProfile`],
  [`CmeMdpBookTemplate`], [`CmeMdpProfileError`]
- CME incremental MBP view: [`CmeMdpMbpNullValues`],
  [`CmeMdpMbpEntryLayout`], [`CmeMdpMbpIncrementalLayout`],
  [`CmeMdpMbpDecodeError`], [`CmeMdpMbpEntryError`],
  [`CmeMdpMbpEntry`], [`CmeMdpMbpIncremental`], [`CmeMdpMbpEntryIter`]
- CME MDP packet boundary: [`CmeMdpUdpPacket`], [`CmeMdpMessageIter`],
  [`CmeMdpArbitrator`], [`CmeMdpPacketObservation`],
  [`CmeMdpSequenceError`], [`CmeMdpDecodeError`], [`CmeMdpFeed`],
  [`CmeMdpChannelError`], [`CmeMdpAdmittedPacket`],
  [`CmeMdpChannelAdmission`], [`CmeMdpChannelSequencer`]
- CME instrument sequencing: [`CmeMdpInstrumentSequenceTable`],
  [`CmeMdpInstrumentSequenceObservation`],
  [`CmeMdpInstrumentSequenceError`]
- CME instrument definitions: [`CmeMdpInstrumentDefinition`],
  [`CmeMdpInstrumentDefinitionAction`], [`CmeMdpInstrumentDefinitionApply`],
  [`CmeMdpInstrumentDefinitionTable`],
  [`CmeMdpInstrumentDefinitionError`]
- CME identity and event time: [`CmeMdpEventTimestamps`],
  [`CmeMdpInstrumentDirectoryEntry`], [`CmeMdpInstrumentDirectoryError`],
  [`CmeMdpInstrumentDirectoryApply`], [`CmeMdpInstrumentDirectory`]
- CME aggregate book state: [`CmeMdpMbpBook`], [`CmeMdpMbpLevel`],
  [`CmeMdpMbpUpdate`], [`CmeMdpMbpUpdateAction`], [`CmeMdpMbpApply`],
  [`CmeMdpMbpBookError`]
- CME MBP recovery: [`CmeMdpMbpRecoveryCoordinator`],
  [`CmeMdpMbpRecoverySnapshot`], [`CmeMdpMbpRecoveryState`],
  [`CmeMdpMbpRecoveryDecision`], [`CmeMdpMbpRecoveryError`],
  [`CmeMdpMbpRecoverySessionError`],
  [`CmeMdpMbpRecoverySessionDecision`], [`CmeMdpMbpRecoverySession`]
- Framing: [`LengthPrefixedFramer`], [`LengthPrefixedFrame`],
  [`FramingError`]
- Optional SoupBinTCP profile: `SoupBinTcpFramer`, `SoupBinTcpPacket`,
  `SoupBinTcpSession`, `encode_soupbintcp_packet`
- Optional MoldUDP64 profile: `MoldUdp64Packet`, `MoldUdp64Receiver`,
  `MoldUdp64Request`, `encode_moldupd64_packet`
- Datagram input: [`DatagramBatch`], [`DatagramBatchLimits`],
  [`DatagramBatchError`]
- Message policy: [`MessagePolicy`], [`MessageLengthRule`],
  [`MessageDisposition`], [`UnknownMessagePolicy`]
- Normalization: [`TimestampUnit`], [`FixedPointScale`],
  [`parse_fixed_point`], [`format_fixed_point`]
- Recovery: [`RecoveryController`], [`RecoveryState`],
  [`RecoveryDecision`], [`RecoveryError`]
- Range-based snapshot recovery: [`UpdateRange`], [`RestSnapshotRecovery`],
  [`RestSnapshotRecoveryDecision`], [`RestSnapshotRecoveryError`]
- WebSocket policy: [`WebSocketPolicy`], [`WebSocketPolicyState`],
  [`WebSocketPolicyError`]
- Optional Nasdaq recovery composition: `ItchOrderBookRecovery`,
  `ItchOrderBookRecoveryDecision`, and `ItchOrderBookRecoveryError`
- Sequence foundation: [`SequenceDomain`], [`SequenceTracker`],
  [`SequenceObservation`]
- Discovery: [`AdapterDescriptor`], [`AdapterQualityLevel`],
  [`adapter_descriptors`], [`compiled_adapter_descriptors`],
  [`describe_adapter`], [`adapter_feature_enabled`]
- Protocol profiles: [`AdapterProfileDescriptor`], [`AdapterEvidence`],
  [`AdapterEvidenceKind`], [`adapter_profile_descriptors`],
  [`compiled_adapter_profile_descriptors`], [`describe_adapter_profile`]
- Exact wire-profile discovery: [`AdapterProtocolProfileDescriptor`],
  [`adapter_protocol_profile_descriptors`],
  [`compiled_adapter_protocol_profile_descriptors`],
  [`describe_adapter_protocol_profile`],
  [`AdapterProtocolProfileConformanceRequirement`],
  [`AdapterProtocolProfileConformanceReport`],
  [`adapter_protocol_profile_quality_requirements`],
  [`evaluate_adapter_protocol_profile_conformance`],
  [`adapter_protocol_profile_conformance_report`],
  [`AdapterReplayTranscript`],
  [`AdapterReplayTranscriptSummary`]
- Optional Nasdaq codec: `NasdaqItch5Codec`, `ItchMessage`, `decode_itch5`,
  `itch5_message_length`, `itch5_wire_message_length`
- Optional Nasdaq GLIMPSE codec: `NasdaqGlimpse5Codec`, `ItchGlimpseMessage`,
  `ItchGlimpseDecodeError`, `decode_glimpse5`
- Optional GLIMPSE order snapshot assembly: `ItchGlimpseOrderSnapshot`,
  `ItchGlimpseSnapshotError`
- Optional owned ITCH recovery storage: `ItchBufferedOrderBookRecovery`,
  `ItchBufferedRecoveryError`, `ItchBufferedReplayDecision`
- Host-owned monotonic recovery budgets: `RecoveryDeadline`, `RecoveryDeadlineError`
- Optional Nasdaq directory: `ItchStockLocateDirectory`, `ItchInstrument`,
  `ItchDirectoryError`
- Optional trading-action observations: `ItchTradingActionTable`,
  `ItchTradingActionObservation`, `ItchTradingActionUpdate`, `ItchTradingState`,
  `ItchTradingActionError`
- Optional Reg SHO observations: `ItchRegShoTable`, `ItchRegShoAction`,
  `ItchRegShoObservation`, `ItchRegShoUpdate`, `ItchRegShoError`
- Optional System Event observations: `ItchSystemEventTracker`,
  `ItchSystemEventObservation`, `ItchSystemEventKind`, `ItchSystemEventUpdate`,
  `ItchSystemEventError`
- Optional circuit-breaker observations: `ItchMwcbTracker`, `ItchMwcbLevel`,
  `ItchMwcbLevelsObservation`, `ItchMwcbStatusObservation`, `ItchMwcbUpdate`,
  `ItchMwcbError`
- Optional Nasdaq order state: `ItchOrderBook`, `ItchOrder`,
  `ItchOrderBookUpdate`, `ItchOrderBookTransition`, `ItchOrderBookError`,
  `ItchOrderBookSnapshot`, and `ItchOrderBookSnapshotError`
- Optional Nasdaq event projection: `ItchProjectedSymbol`,
  `ItchProjectedBookAction`, `ItchProjectedEvent`, `ItchProjectionError`,
  `ItchEventProjector`
- Optional composed Nasdaq profile: `NasdaqItchSoupBinTcpProfile`,
  `ItchSoupBinTcpEvent`, `ItchSoupBinTcpProfileError`,
  `on_server_packet_projected`
- Optional composed Nasdaq profile: `NasdaqItchMoldUdp64Profile`,
  `ItchMoldUdp64Event`, `ItchMoldUdp64MessageEvent`,
  `ItchMoldUdp64ProfileError`, `on_datagram_projected`, `on_packet_projected`

## Unreleased

The adapter foundation now includes a reusable range-aware recovery contract
for feeds that publish an authoritative REST or HTTP snapshot beside a
WebSocket incremental stream. [`RestSnapshotRecovery`] validates inclusive
update ranges, rejects a snapshot that is older than the first retained
incremental, distinguishes snapshot-covered updates from applicable overlap,
and keeps replay bounded without taking ownership of HTTP, TLS, credentials,
decoded payloads, or the order book. The existing Binance depth classifier
uses the same range semantics while retaining its public adapter behavior.

The contract intentionally does not add an HTTP client dependency. A venue
adapter or application supplies its own authenticated request implementation,
decodes the response, validates the venue's snapshot body, and passes only the
trusted `last_update_id` into the coordinator. This keeps certificates,
proxies, rate limits, endpoint-specific headers, and deployment policy under
the user's control.

The same transport-neutral approach applies to WebSocket control-plane
limits. [`WebSocketPolicy`] describes a maximum connection age, an application
control-message budget, and a provider stream ceiling. [`WebSocketPolicyState`]
tracks only timestamps and counters, so an adapter can enforce rotation and
subscription admission without a mutex, allocation, timer task, or async
runtime. The built-in Binance adapter uses a conservative Spot policy by
default and exposes additive `with_websocket_policy`,
`set_websocket_policy`, and `websocket_policy` methods for providers or
environments with different documented limits.

The CME MDP packet boundary is also additive. [`CmeMdpUdpPacket`] validates
the channel-local packet sequence and gateway sending timestamp, then exposes
the packet's canonical CME messages through [`CmeMdpWireMessageIter`]. The legacy
generic-prefix [`CmeMdpMessageIter`] remains available for compatibility.
[`CmeMdpArbitrator`] classifies redundant Feed A and Feed B packets as first,
contiguous, duplicate, gap, or recovery-pending without retaining packets or
allocating on the decision path. It does not open multicast or TCP sockets and
does not claim a CME market-data certification level.

The additive [`CmeMdpChannelSequencer`] composes that packet view and
arbitrator into one admission boundary. The host supplies the source as
[`CmeMdpFeed::A`] or [`CmeMdpFeed::B`] and either raw datagram bytes or a
validated [`CmeMdpUdpPacket`]. The sequencer returns a borrowed
[`CmeMdpChannelAdmission::First`] or `Applied` packet only when it is safe to
pass the packet to SBE and venue-profile decoders. Redundant packets are
classified as `Duplicate`; a missing range becomes `Gap`, and all later
packets remain `AwaitingRecovery` until the host proves a recovery boundary.
Malformed datagrams are rejected before sequence state changes. This closes a
common integration error where each feed is sequenced independently or a
packet is decoded before duplicate suppression.

The sequencer deliberately does not own multicast membership, a UDP socket,
receive buffers, or a replay connection. Those concerns have platform,
deployment, and latency-policy requirements that belong to the application
host. Keeping them outside the state machine allows a host to use a portable
`recv_from` loop, a Linux batch-receive path, or a specialized capture engine
while retaining exactly the same fail-closed channel semantics.

The additive [`CmeMdpInstrumentSequenceTable`] tracks tag 83 `RptSeq` per CME
`SecurityID` in caller-owned fixed storage. It keeps packet-level continuity
and instrument-level continuity separate, marks one instrument as awaiting
recovery after a gap, and exposes an explicit boundary reset. Its normal path
does not allocate, lock, or retain message payloads.

The additive [`CmeMdpInstrumentDefinitionTable`] stores the validated scalar
reference data needed to configure one CME instrument's book. It indexes
`SecurityID` in fixed caller-owned storage and retains `ApplID`,
`MarketSegmentID`, `MarketDepth`, `LastUpdateTime`, and raw
`MDSecurityTradingStatus`. It rejects stale updates and changed definitions
that share a timestamp, so a delayed replay cannot silently replace newer
reference data. Variable-length symbol text, SBE decoding, channel selection,
and the policy that interprets trading status remain in the venue profile.

The additive [`CmeMdpInstrumentDirectory`] composes that scalar definition
with a bounded, copied symbol representation. It is keyed by `SecurityID`,
trims fixed-width ASCII padding, retains the previous symbol when a modify
message omits tag 55, and applies the same tag 779 stale/ambiguous protections
before mutation. The two const-generic capacities make memory explicit: one
controls the number of instruments and the other controls bytes per symbol.
Lookups return copied fixed-storage entries, while `symbol()` borrows the
stored bytes without creating a `String`. The host can allocate a canonical
[`of_core::SymbolId`] only when it crosses into an owned event or subscription
boundary.

The additive [`CmeMdpEventTimestamps`] keeps three clock domains separate:
tag 60 `TransactTime`, the packet gateway sending timestamp, and the host's
receive timestamp. `gateway_latency_ns`, `ingress_latency_ns`, and
`end_to_end_latency_ns` use checked subtraction and return `None` when clock
ordering is invalid. This prevents a skewed system clock from becoming a
large wrapped latency value. [`CmeMdpMbpIncremental::event_timestamps`]
constructs this view directly from a decoded refresh and host-supplied packet
timestamps.

The additive [`CmeMdpMbpBook`] applies already-decoded CME Market by Price
updates to one instrument. Its compile-time storage capacity bounds memory,
while the runtime depth represents tag 264 `MarketDepth` from that instrument's
Security Definition. It validates the four documented `MDUpdateAction` values,
keeps bids descending and offers ascending, shifts levels for New/Delete, and
installs snapshots only after validating the complete candidate. It does not
decode SBE templates or infer whether a price level is an implied book; those
decisions remain in the exact CME profile.

The additive [`CmeMdpMbpRecoveryCoordinator`] supplies the recovery boundary
above that book. It compares a decoded Market Recovery Snapshot's tag 369
`LastMsgSeqNumProcessed` and tag 60 `TransactTime` with packet-arbitrated live
incrementals, classifies snapshot-covered versus replayable updates, and
exposes explicit snapshot-installed and replay-complete barriers. It stores
only scalar boundaries. The host retains the decoded snapshot, buffered
incrementals, and order book in separately bounded storage.

The additive [`CmeMdpMbpRecoverySession`] is the opt-in composition boundary
for a host that wants `of_adapters` to own one instrument's book readiness. It
composes a fixed-capacity [`CmeMdpMbpBook`] with the existing scalar recovery
coordinator. Live and replay updates are applied to a copied book candidate
before the sequence boundary advances; snapshots follow the same rule. A
malformed book update therefore cannot consume a packet or `RptSeq` boundary,
and a rejected snapshot cannot replace the current book. The session reports
`is_ready() == true` only in `Live`; the intermediate `Ready` state means the
snapshot is installed but retained incrementals still require replay.

The session does not retain incrementals or packet bytes. A caller must keep a
bounded replay queue and feed its entries through `observe_replay_incremental`.
This makes overload policy explicit while still preventing partial mutation
inside the state owner. `CmeMdpMbpRecoverySessionError` distinguishes book
validation from recovery-transition failures, and the additive session API
does not alter the existing coordinator, book, or adapter traits.

### CME conformance fault matrix

The adapter test suite keeps the pinned channel-310 assumptions separate from
generic unit tests. The cross-component matrix covers four operational
invariants:

- a supported template accepts a larger declared block when the required
  minimum fields remain present, while an unknown template is rejected before
  state mutation;
- a duplicate arriving from the other redundant feed is discarded;
- a packet gap enters fail-closed recovery and packets offered while recovery
  is pending are not admitted;
- a channel restart clears the previous sequence, gap, duplicate, and
  recovery evidence before accepting a new first packet.

These scenarios are deterministic and run without sockets, multicast
membership, external credentials, or licensed market data. They prove the
local state-machine invariants only; they do not constitute CME certification
or prove that a deployment's channel configuration, recovery endpoint, or
schema artifact is correct. The official CME AutoCert+ channel-reset tests
remain the venue-specific certification authority.

### Cross-profile conformance matrix

The test-only `profile_conformance_matrix` keeps shared evidence mechanics
centralized while preserving each venue's wire contract. The CME case builds a
little-endian MDP packet, admits it through the redundant-feed channel
sequencer, decodes its SBE header, and validates the channel-310 template
identity. The Nasdaq case builds a big-endian TotalView-ITCH Add Order payload,
decodes it through the borrowed ITCH codec, and verifies the fixed message
length, six-byte timestamp, order fields, and borrowed stock slice.

The Nasdaq case also records one input and one decoded output in an
`AdapterReplayTranscript`. The transcript proves that the fixture produced a
bounded, repeatable evidence summary; it does not retain the payload or claim
that the fixture came from a live licensed feed. The CME fault matrix has the
same bounded-transcript discipline for duplicate, loss, restart, and schema
scenarios. These tests intentionally do not share a parser or normalize one
venue's assumptions into the other: a green CME test cannot hide a Nasdaq
endianness or payload-lifetime regression, and a green Nasdaq test cannot prove
CME packet arbitration or SBE schema behavior.

Run the matrix with the full adapter feature set:

```bash
cargo test -p of_adapters --all-features
```

The matrix runs entirely in memory. Socket ownership, multicast membership,
TLS, credentials, licensed feed access, endpoint recovery, and venue
certification remain host responsibilities. The exact profile descriptors
therefore stay at `Experimental` until independent benchmark, certification,
and production-observation evidence is attached.

The shared SBE layer now provides [`SbeMessageHeader`] and [`SbeMessage`] for
borrowed eight-byte-header frames, an explicit two-byte size-prefix decoder,
[`SbeRepeatingGroup`] for bounded fixed-width group entries, and
[`SbeRepeatingGroupCursor`] for depth-first entries with nested groups or
variable tails. [`SbeVariableData`] decodes the SBE length member and borrows
the following octets under an explicit byte budget. These views validate
schema/template identity and block lengths without allocating. They deliberately
do not embed CME template identifiers, channel sequence rules, timestamp
semantics, instrument mappings, or recovery behavior: those belong to a
versioned venue profile that can cite its exact schema and transport evidence.

Use [`SbeRepeatingGroup`] when the schema guarantees that each entry is only a
fixed block and all entries are contiguous. Use [`SbeRepeatingGroupCursor`]
when an entry contains nested groups or variable data. The cursor requires the
decoder to finish each entry explicitly, so bytes belonging to a nested tail
cannot be mistaken for the fixed block of the next entry. This is a small
amount of deliberate control-plane code around a zero-allocation data-plane
view, and it makes malformed depth-first layouts fail closed.

Both group views also accept an explicit [`SbeGroupCountWidth`] through
`decode_with_count_width`: a `uint16` block length followed by a `uint8` or
`uint16` entry count. Select this from the exact schema's dimension composite;
never guess from payload bytes. Additional dimension fields need a separate
decoder. The fixed-entry method leaves the caller's cursor unchanged on error.
Existing `decode` methods retain their `uint16` count behavior, including the
legacy fixed-entry cursor position on failure. The CME MBP view exposes the
same explicit selection while retaining separate validation of following MBO
groups. These primitives do not authenticate a CME artifact or complete M12
match-event publication.

[`CmeMdpMatchEventPublisher`] now owns the grouped publication workflow. It
checks canonical datagram framing and schema identity/version 1/13, then uses
explicit [`CmeMdpMatchEventTemplate`] bindings from the exact deployment schema
to read event indicators. A statically dispatched host decoder validates each
whole message, including following groups and untracked rows, and routes tracked
MBP rows through [`CmeMdpMatchEventApplication`]. An entry failure poisons the
transaction even if the callback swallows the error. Unknown templates and live
recovery/reserved indicator bits fail closed. Control/reset messages must be
rejected until their own recovery workflow is supported.

Bindings may opt into first-message clock provenance with
`CmeMdpMatchEventTemplate::with_exchange_time_offset`. The configured
schema-derived root offset supplies exchange UTC time and the validated packet
header supplies gateway UTC time. Completed-event evidence keeps those values
separate from `started_ns`, which is monotonic host receive time used for event
deadlines. `on_packet_with_receive_time` additionally accepts host receive UTC
time in the same epoch as the CME timestamps. Consumers cannot accidentally
calculate latency across different clock domains.

Hosts that already hold an order-level baseline can opt into MBO tracking with
`new_with_mbo_baseline`. The schema-13 decoder resolves each non-null
`ReferenceID` to that message's MBP row, then applies its instrument, side and
price to the bounded order book. MBO snapshots are available through
`completed_event_mbo` and `published_mbo_books`; each instrument retains up to
128 orders in this publisher. MBO state uses the same packet/event transaction
as MBP state, so a malformed suffix revokes the packet's completed-event output
without changing either published baseline. Restarting an MBO-enabled publisher
requires a matching `restart_with_mbo_baseline`.

Template-46 `E`/`F` implied bid/offer rows use a separate two-level book inside
each `CmeMdpMbpRecoverySession`. Install a trusted implied snapshot before
marking the session live or completing recovery with `install_implied_snapshot`;
implied eligibility comes from the instrument's Security Definition. These rows
advance the same per-instrument `RptSeq` while leaving the outright book
untouched. An implied update without its baseline fails the packet closed.

Bit 2 ends quote messages, not the whole event. Only bit 7 completes an event.
Across packets, candidate books remain private. Within a packet, every complete
event snapshot is retained in order, but none is visible before the entire
packet validates. A later incomplete event never leaks into earlier snapshots.
Consumers must read the completed output before the next owner call. The last
published books remain available for diagnostics when readiness closes.

The owner preallocates input/output and book staging. Budgets cover packet and
event bytes, event messages/packets/rows, completed events per datagram and
instruments. A monotonic receive-time deadline starts with the first event
message; duplicates and heartbeats cannot extend it. Errors and decoder panics
close publication. Restart requires a new generation and trusted complete-event
books covering the entire anchor packet at or beyond every decoded UDP header,
including malformed-message packets. The anchor packet must end between events;
a mid-packet event would lose its later suffix. A known open anchor cannot be
reused. Supplying a packet anchor alone cannot establish an event boundary.
Recovery-service orchestration, authentic schema binding and normalized runtime
events remain M09/M11/M14 responsibilities. M12 still needs broader channel-310
outright/implied semantics and independent deployment-schema wire evidence.

The additive [`CmeMdpChannel310BookProfile`] binds the first CME profile to
the current official channel-310 contract: CME MDP Premium, CME Globex
Equity Futures including E-mini S&P 500 futures, core schema identifier 1,
schema version 13, and little-endian SBE. It recognizes only the documented
combined MBOFD/MBP template 46 and MBOFD-only template 47. It validates those
identifiers and the caller-supplied minimum root block length before a host
applies an update to [`CmeMdpMbpBook`], instrument sequencing, or recovery
state.

The minimum block length is deliberately supplied by the host from the exact
CME `templates.xml` selected for its environment. CME documents appended
schema extensions that can increase a root or group block while retaining a
template identifier; embedding an unverified length in this crate would make
schema drift look valid. The profile therefore checks the invariant minimum,
the message body's actual bound, and the exact schema version, while leaving
field offsets, signedness, repeating-group interpretation, and variable data
to the schema-aware decoder layer. Unknown templates fail closed instead of
being sent to the MBP state machine.

The additive [`CmeMdpMbpIncremental`] view is the next semantic boundary. It
decodes the MBP `MDEntries` group from template 46 after the host supplies the
field offsets from that exact schema artifact. The layout is deliberately
data-driven because CME can append fields and increase SBE root or group
block lengths while retaining a template identifier. The decoder validates
every required field range against the message's declared block lengths,
borrows the group entries, and exposes any bytes after the MBP group for the
separate linked MBOFD group.

Template 47 is rejected by this view because CME documents it as MBOFD-only;
silently treating order-level rows as aggregate price levels would corrupt the
book. The view also keeps null handling and signed quantity validation
explicit. Delete actions may omit quantity and order count because the
existing book level supplies them, while New, Change, and Overlay require
non-negative values before [`CmeMdpMbpEntry::into_update`] constructs the
atomic [`CmeMdpMbpUpdate`] contract.

## New In 0.5.0

`0.5.0` keeps the market-data [`MarketDataAdapter`] trait stable while adding
production conformance, operational status, Binance continuity, bounded queue,
raw-capture, replay-fixture, reconnect-jitter, and latency diagnostics.

What changes for adapter authors:

- market-data adapters remain responsible only for normalized book/trade
  events and health;
- order-entry adapters should target `of_execution::ExecutionAdapter`, not
  `MarketDataAdapter`;
- provider SDK authors can share venue configuration and symbol-normalization
  concepts across both adapter families without merging their traits;
- operational health, backpressure, and circuit-breaker fields introduced in
  the previous release remain visible through runtime metrics;
- adapter discovery now exposes static provider descriptors, feature gates,
  quality levels, and capability flags without constructing an adapter;
- active adapters can expose typed operational status without parsing
  provider-specific diagnostic strings, and configured endpoints are reduced
  to scheme plus authority before they enter diagnostics;
- the handbook now separates market-data provider authoring from execution
  adapter authoring so developers can build the right integration boundary.
- binary protocol authors can use the bounded [`ByteCursor`] and explicit
  [`BinaryByteOrder`] without allocating or copying variable-length payloads;
- sequence-aware profiles can use [`SequenceTracker`] to classify gaps,
  duplicates, and older packets without advancing state unsafely.
- stream-oriented profiles can use [`LengthPrefixedFramer`] with caller-owned
  scratch storage to reassemble fragmented frames without per-frame heap
  allocation.
  At transport or fixture EOF, `validate_end_of_input()` checks all buffered
  frames for a truncated prefix, truncated payload, or invalid length without
  consuming or modifying input. Complete packets may still be decoded afterward,
  and additional bytes may complete a truncated frame before retrying. The
  SoupBinTCP framer exposes the same check. This validates byte boundaries only;
  protocol payloads, session termination, and missing whole messages require
  their own validation. Existing incremental reads retain their behavior.
- packet-oriented profiles can use [`DatagramBatch`] to validate bounded
  packet count and byte budgets while retaining borrowed datagram payloads.
- binary profiles can use [`MessagePolicy`] to validate per-message payload
  bounds and make unknown-message handling an explicit reject, skip, or
  preserve decision.
- protocol profiles can use [`TimestampUnit`] and [`combine_timestamp_parts`]
  to convert wire timestamps to canonical nanoseconds without floating-point
  arithmetic or saturating overflow.
- price and quantity decoders can use [`FixedPointScale`],
  [`parse_fixed_point`], and [`format_fixed_point`] for exact, bounded ASCII
  conversion without temporary strings or implicit rounding.
- snapshot/incremental profiles can use [`RecoveryController`] to make the
  initial snapshot barrier, gap detection, bounded buffering, replay, and
  live-readiness transition explicit.
- REST/WebSocket profiles can use [`UpdateRange`] and
  [`RestSnapshotRecovery`] when one incremental carries a first and final
  update identifier. A snapshot is accepted only when it is not older than the
  first retained range; ranges already represented by that snapshot are
  returned as `Discarded`, overlapping ranges are applied through the shared
  sequence controller, and replay gaps remain fail-closed.
- Nasdaq order-book hosts can use `ItchOrderBookRecovery` to compose that
  barrier with the fixed-capacity order table. Sequence state commits only
  after a valid book transition, and snapshot installation validates both
  components before declaring the boundary ready.
- hosts can use [`AdapterProfileDescriptor`] to distinguish multiple wire
  profiles under one provider and inspect transport, message coverage,
  sequence scope, wire precision, recovery support, and evidence without
  constructing a network session.
- the opt-in `nasdaq_itch` feature provides a complete borrowed payload decoder
  for the pinned Nasdaq TotalView-ITCH 5.0 message set; it does not silently
  add a transport, order book, or recovery implementation.
- the same `nasdaq_itch` feature provides a preallocated stock-locate directory
  for decoded `R` Stock Directory messages. It replaces entries in place, keeps
  the day/session boundary explicit, and does not claim that a locate code is a
  permanent symbol identity.
- the same `nasdaq_itch` feature provides a fixed-capacity displayed-order
  state table. It applies `A`/`F` adds, cumulative `E`/`C` executions, `X`
  cancellations, `D` deletions, and `U` replacements without growing or
  allocating on the message path; unsupported administrative and trade
  messages are rejected rather than silently applied to book state.
- the same `nasdaq_itch` feature provides an allocation-free event projection
  boundary. `ItchOrderBook::apply_message_detailed` retains copied before and
  after order state, while `ItchEventProjector` emits explicit order, trade,
  cross-trade, broken-trade, directory, and control events through a callback.
  It preserves ITCH's wire-side meaning and does not guess aggressor side,
  price-level aggregation, or canonical `SymbolId` identity.
- the opt-in `soupbintcp` feature provides a bounded SoupBinTCP 3.0 envelope
  framer, fixed-width login codec, and synchronous session state machine. It
  owns no socket, credentials, reconnect timer, or higher-level message codec.
- the opt-in `moldupd64` feature provides a bounded MoldUDP64 1.00 datagram
  decoder, implicit message-sequence classifier, and re-request encoder. It
  owns no multicast socket, retransmission scheduler, or order-book state.
- the opt-in `nasdaq_itch` feature also provides a composed
  `NasdaqItchSoupBinTcpProfile`. It joins the existing SoupBinTCP session,
  borrowed ITCH decoder, stock-locate directory, and fixed displayed-order
  state without taking ownership of a socket, TLS stream, framer storage,
  credentials, or reconnect policy.
- the composed profile decodes a sequenced ITCH payload before advancing the
  SoupBinTCP application sequence. Malformed payloads therefore cannot consume
  a valid sequence boundary; semantic directory or order-state failures remain
  explicit errors that require controlled reset or discard by the host.
- both composed profiles add projected callback methods. They preserve the
  existing borrowed profile events while emitting copied `ItchProjectedEvent`
  values in accepted wire order, using detailed order transitions and a
  caller-supplied receive timestamp.
- the same `nasdaq_itch` feature provides a composed
  `NasdaqItchMoldUdp64Profile`. It pre-validates every variable-length ITCH
  message in a contiguous datagram before committing the MoldUDP64 sequence,
  then applies directory and order state through a caller callback without an
  intermediate event vector.
- MoldUDP64 gaps, duplicates, and overlapping packets are returned as typed
  packet events. Only contiguous data invokes the message callback; the host
  remains responsible for emitting `MoldUdp64Request` retransmissions and for
  deciding when recovery has made normalized state ready.

Version policy:

- `of_adapters` publishes as `0.5.0` with the established analytics/runtime
  family;
- `of_execution_adapters` publishes as `0.2.0` because its public execution
  adapter capability surface expanded alongside the `of_execution 0.2.0` and
  `of_execution_core 0.2.0` lines.

## Public API Inventory

Public types:

- [`SubscribeReq`]
- [`AdapterHealth`]
- [`AdapterOperationalStatus`]
- [`AdapterRuntimeMode`]
- [`AdapterConnectionState`]
- [`RawEvent`]
- [`AdapterError`]
- [`AdapterResult<T>`]
- [`ProviderKind`]
- [`AdapterQualityLevel`]
- [`AdapterDescriptor`]
- [`AdapterEvidenceKind`]
- [`AdapterEvidence`]
- [`AdapterProfileDescriptor`]
- `ItchMessageType`
- `ItchDecodeError`
- `ItchHeader`
- `ItchMessage`
- `NasdaqItch5Codec`
- `ItchGlimpseDecodeError`, `ItchGlimpseMessage`, `NasdaqGlimpse5Codec`
- `ItchGlimpseOrderSnapshot`, `ItchGlimpseSnapshotError`
- `ItchTradingActionTable`, `ItchTradingActionObservation`, `ItchTradingState`,
  `ItchTradingActionUpdate`, `ItchTradingActionError`
- `ItchRegShoTable`, `ItchRegShoAction`, `ItchRegShoObservation`,
  `ItchRegShoUpdate`, `ItchRegShoError`
- `ItchSystemEventTracker`, `ItchSystemEventObservation`, `ItchSystemEventKind`,
  `ItchSystemEventUpdate`, `ItchSystemEventError`
- `ItchMwcbTracker`, `ItchMwcbLevel`, `ItchMwcbLevelsObservation`,
  `ItchMwcbStatusObservation`, `ItchMwcbUpdate`, `ItchMwcbError`
- `ItchBufferedOrderBookRecovery`, `ItchBufferedRecoveryError`,
  `ItchBufferedReplayDecision`
- `RecoveryDeadline`, `RecoveryDeadlineError`
- `ItchSystemEvent`, `ItchStockDirectory`, `ItchStockTradingAction`
- `ItchRegShoRestriction`, `ItchMarketParticipantPosition`
- `ItchMwcbDeclineLevel`, `ItchMwcbStatus`
- `ItchIpoQuotingPeriodUpdate`, `ItchAddOrder`, `ItchAddOrderWithMpid`
- `ItchOrderExecuted`, `ItchOrderExecutedWithPrice`
- `ItchOrderCancel`, `ItchOrderDelete`, `ItchOrderReplace`
- `ItchTrade`, `ItchCrossTrade`, `ItchBrokenTrade`
- `ItchNoii`, `ItchRpii`
- `ItchInstrument`, `ItchDirectoryError`, `ItchStockLocateDirectory`
- `ItchOrderSide`, `ItchOrder`, `ItchOrderBookConfigError`
- `ItchOrderBookError`, `ItchOrderBookUpdate`, `ItchOrderBook`
- `ItchOrderBookTransition`
- `ItchOrderBookSnapshot`, `ItchOrderBookSnapshotError`
- `ItchOrderBookRecovery`, `ItchOrderBookRecoveryDecision`,
  `ItchOrderBookRecoveryError`
- `ItchProjectedSymbol`, `ItchProjectedBookAction`, `ItchProjectedEvent`
- `ItchProjectionError`, `ItchEventProjector`
- `ItchSoupBinTcpProfileError`, `ItchSoupBinTcpEvent`,
  `NasdaqItchSoupBinTcpProfile`
- `ItchMoldUdp64ProfileError`, `ItchMoldUdp64MessageEvent`,
  `ItchMoldUdp64Event`, `NasdaqItchMoldUdp64Profile`
- `SoupBinTcpPacketType`, `SoupBinTcpDecodeError`, `SoupBinTcpEncodeError`
- `SoupBinTcpPacket`, `SoupBinTcpFramer`, `SoupBinTcpLoginRequest`
- `SoupBinTcpLoginAccepted`, `SoupBinTcpLoginRejected`,
  `SoupBinTcpRejectReason`
- `SoupBinTcpSessionPhase`, `SoupBinTcpSessionEvent`,
  `SoupBinTcpSessionError`, `SoupBinTcpSession`
- `MoldUdp64PacketKind`, `MoldUdp64DecodeError`, `MoldUdp64EncodeError`
- `MoldUdp64Message`, `MoldUdp64MessageIter`, `MoldUdp64Packet`
- `MoldUdp64ReceiverState`, `MoldUdp64SequenceObservation`,
  `MoldUdp64ReceiverError`, `MoldUdp64Receiver`, `MoldUdp64Request`
- [`AdapterConfig`]
- [`CredentialsRef`]
- [`SbeDecodeError`]
- [`SbeMessageHeader`]
- [`SbeMessage`]
- [`SbeGroupLimits`]
- [`SbeRepeatingGroup`]
- [`SbeGroupEntry`]
- [`SbeRepeatingGroupIter`]
- [`SbeRepeatingGroupCursor`]
- [`SbeGroupCursorError`]
- [`SbeVariableDataLength`]
- [`SbeVariableDataError`]
- [`SbeVariableData`]
- [`CmeMdpBookTemplate`]
- [`CmeMdpProfileError`]
- [`CmeMdpChannel310BookProfile`]
- [`CmeMdpMbpNullValues`]
- [`CmeMdpMbpEntryLayout`]
- [`CmeMdpMbpIncrementalLayout`]
- [`CmeMdpMbpDecodeError`]
- [`CmeMdpMbpEntryError`]
- [`CmeMdpMbpEntry`]
- [`CmeMdpMbpIncremental`]
- [`CmeMdpMbpEntryIter`]
- [`CmeMdpDecodeError`]
- [`CmeMdpFeed`]
- [`CmeMdpChannelError`]
- [`CmeMdpAdmittedPacket`]
- [`CmeMdpChannelAdmission`]
- [`CmeMdpChannelSequencer`]
- [`CmeMdpUdpPacket`]
- [`CmeMdpMessageIter`]
- [`CmeMdpPacketObservation`]
- [`CmeMdpSequenceError`]
- [`CmeMdpArbitrator`]
- [`CmeMdpInstrumentSequenceError`]
- [`CmeMdpInstrumentSequenceObservation`]
- [`CmeMdpInstrumentSequenceTable`]
- [`CmeMdpInstrumentDefinitionAction`]
- [`CmeMdpInstrumentDefinition`]
- [`CmeMdpInstrumentDefinitionApply`]
- [`CmeMdpInstrumentDefinitionError`]
- [`CmeMdpInstrumentDefinitionTable`]
- [`CmeMdpEventTimestamps`]
- [`CmeMdpInstrumentDirectoryEntry`]
- [`CmeMdpInstrumentDirectoryError`]
- [`CmeMdpInstrumentDirectoryApply`]
- [`CmeMdpInstrumentDirectory`]
- [`CmeMdpMbpSide`]
- [`CmeMdpMbpUpdateAction`]
- [`CmeMdpMbpLevel`]
- [`CmeMdpMbpUpdate`]
- [`CmeMdpMbpApply`]
- [`CmeMdpMbpBookError`]
- [`CmeMdpMbpBook`]
- [`CmeMdpMbpRecoveryState`]
- [`CmeMdpMbpRecoveryOperation`]
- [`CmeMdpMbpRecoveryError`]
- [`CmeMdpMbpRecoverySnapshot`]
- [`CmeMdpMbpRecoveryDecision`]
- [`CmeMdpMbpRecoveryCoordinator`]
- [`CmeMdpMbpRecoverySessionError`]
- [`CmeMdpMbpRecoverySessionDecision`]
- [`CmeMdpMbpRecoverySession`]
- [`TimestampUnit`]
- [`TimestampConversionError`]
- [`FixedPointScale`]
- [`FixedPointError`]
- [`RecoveryController`]
- [`RecoveryState`]
- [`RecoveryOperation`]
- [`RecoveryDecision`]
- [`RecoveryError`]
- [`UpdateRange`]
- [`UpdateRangeError`]
- [`RestSnapshotRecovery`]
- [`RestSnapshotRecoveryDecision`]
- [`RestSnapshotRecoveryError`]
- [`WebSocketPolicy`]
- [`WebSocketPolicyError`]
- [`WebSocketPolicyState`]
- [`MockAdapter`]

Public functions and methods:

- [`create_adapter`]
- [`adapter_descriptors`]
- [`compiled_adapter_descriptors`]
- [`describe_adapter`]
- [`adapter_feature_enabled`]
- [`adapter_profile_descriptors`]
- [`compiled_adapter_profile_descriptors`]
- [`describe_adapter_profile`]
- `decode_itch5`
- `itch5_message_length`
- `itch5_wire_message_length`, `ItchMessageType::wire_length`
- `ItchTradingState::from_byte`, `as_byte`, `is_trading`
- `ItchTradingActionObservation::header`, `sequence`, `stock`, `state`, `reserved`, `reason`
- `ItchTradingActionTable::new`, `capacity`, `len`, `is_empty`, `get`,
  `observe_payload`, `observe`, `reset`
- `ItchRegShoAction::from_byte`, `as_byte`
- `ItchRegShoObservation::header`, `sequence`, `stock`, `action`
- `ItchRegShoTable::new`, `capacity`, `len`, `is_empty`, `get`,
  `observe_payload`, `observe_message`, `observe`, `reset`
- `ItchSystemEventKind::from_byte`, `as_byte`
- `ItchSystemEventObservation::header`, `sequence`, `kind`
- `ItchSystemEventTracker::new`, `last`, `observe_payload`, `observe`, `reset`
- `ItchMwcbLevel::from_byte`, `as_byte`
- `ItchMwcbLevelsObservation::header`, `sequence`, `prices`
- `ItchMwcbStatusObservation::header`, `sequence`, `level`
- `ItchMwcbTracker::new`, `levels`, `status`, `last_sequence`,
  `observe_payload`, `observe_message`, `reset`
- `decode_glimpse5`
- `ItchGlimpseOrderSnapshot::new`, `capacity`, `len`, `is_empty`,
  `snapshot_sequence`, `push_payload`, `install_into`, `reset`
- `ItchBufferedOrderBookRecovery::new`, `recovery`, `retained_messages`,
  `retained_bytes`, `max_retained_messages`, `max_retained_bytes`, `front`,
  `mark_live`, `observe_payload`, `request_snapshot`, `install_snapshot`,
  `replay_next`, `complete_replay`, `reset`
- `ItchBufferedOrderBookRecovery::check_recovery_deadline`
- `RecoveryDeadline::new`, `started_at`, `timeout`, `check`
- `ItchInstrument::stock`, `ItchInstrument::symbol`,
  `ItchInstrument::issue_sub_type`
- `ItchStockLocateDirectory::new`, `capacity`, `len`, `is_empty`, `get`,
  `contains`, `iter`, `apply`, `apply_message`, `remove`, `reset`
- `ItchOrderSide::from_byte`, `ItchOrderSide::as_byte`
- `ItchOrder::side`, `ItchOrder::symbol`, `ItchOrder::attribution`
- `ItchOrderBook::new`, `capacity`, `len`, `is_empty`, `get`, `contains`,
  `iter`, `apply_message`, `apply_message_detailed`, `install_snapshot`,
  `remove`, `reset`
- `ItchOrderBookSnapshot::new`, `capacity`, `len`, `is_empty`, `iter`,
  `push_order`, `push_message`, `install_into`, `reset`
- `ItchOrderBookRecovery::new`, `state`, `domain`, `last_sequence`,
  `next_expected`, `max_buffered_incrementals`, `buffered_incrementals`,
  `recovery`, `order_book`, `mark_live`, `request_snapshot`,
  `install_snapshot`, `observe_message`, `discard_replayed`, `complete_replay`, `reset`
- `ItchOrderBookRecoveryDecision::is_applied`
- `ItchProjectedSymbol::symbol`
- `ItchEventProjector::new`, `project_message`
- `NasdaqItchSoupBinTcpProfile::new`, `session`, `directory`, `order_book`,
  `begin_login`, `on_server_packet`, `on_server_packet_projected`,
  `install_order_book_snapshot`, `reset_market_state`, `disconnect`
- `NasdaqItchMoldUdp64Profile::new`, `for_session`, `receiver`, `directory`,
  `order_book`, `on_datagram`, `on_datagram_projected`, `on_packet`,
  `on_packet_projected`, `install_order_book_snapshot`, `reset_market_state`,
  `reset_session`
- `ItchMoldUdp64Event::observation`, `is_data`, `requires_recovery`
- [`UpdateRange::new`], `first`, `last`, `contains`
- [`RestSnapshotRecovery::new`], `state`, `domain`, `last_sequence`,
  `next_expected`, `max_buffered_incrementals`, `buffered_incrementals`,
  `first_buffered_update_id`, `start_live`, `mark_live`, `request_snapshot`,
  `observe_incremental`, `observe_live_range`, `install_snapshot`,
  `complete_replay`, `reset`
- [`RestSnapshotRecoveryDecision::is_applied`], `range`
- [`WebSocketPolicy::new`], `binance_spot`, `max_connection_age`,
  `max_control_messages_per_second`, `max_streams`
- [`WebSocketPolicyState::new`], `policy`, `set_policy`, `connected`,
  `disconnected`, `connection_age`, `rotation_due`, `active_streams`,
  `admit_control`, `reserve_streams`, `release_streams`
- [`SbeMessageHeader::new`], `decode`, `decode_from`, `block_length`,
  `template_id`, `schema_id`, `version`, `validate`
- [`SbeMessage::decode`, `decode_sized`, `header`, `body`, `fixed_body`,
  `extension_body`]
- [`SbeGroupLimits::new`], `max_entries`, `max_total_bytes`
- [`SbeRepeatingGroup::decode`], `block_length`, `len`, `is_empty`, `entries`
- [`SbeGroupEntry::index`], `bytes`
- [`SbeGroupEntry::cursor`]
- [`SbeRepeatingGroupCursor::decode`], `block_length`, `remaining_entries`,
  `is_complete`, `remaining_bytes`, `next_fixed`, `entry_tail_cursor`,
  `finish_entry`, `into_cursor`
- [`SbeVariableDataLength::encoded_len`], `read`
- [`SbeVariableData::decode`], `length_encoding`, `len`, `is_empty`, `bytes`
- [`CmeMdpBookTemplate::from_template_id`], `template_id`
- [`CmeMdpChannel310BookProfile::new`], `channel_id`, `schema_id`,
  `schema_version`, `byte_order`, `template`, `validate_header`,
  `validate_message`
- [`CmeMdpMbpNullValues::new`]
- [`CmeMdpMbpEntryLayout::new`], `with_null_values`, `block_length_min`,
  `null_values`
- [`CmeMdpMbpIncrementalLayout::new`], `root_block_length_min`, `entry`
- [`CmeMdpMbpIncremental::decode`], `template`, `transact_time_ns`,
  `match_event_indicator`, `len`, `is_empty`, `entries`, `event_timestamps`,
  `trailing_bytes`
- [`CmeMdpMbpEntry::into_update`]
- [`CmeMdpUdpPacket::decode`], `sequence`, `sending_time_ns`, `message_bytes`,
  `messages`, `wire_messages`
- [`CmeMdpMessageIter::remaining_bytes`], `is_empty`, `next`
- [`CmeMdpAdmittedPacket::source`], `sequence`, `sending_time_ns`,
  `message_bytes`, `messages`, `wire_messages`, `packet`
- [`CmeMdpChannelAdmission::packet`], `is_admitted`, `source`
- [`CmeMdpChannelSequencer::new`], `admit_bytes`, `admit_packet`,
  `admit_wire_bytes`, `admit_wire_packet`,
  `reset_after_recovery`, `reset`, `next_sequence`, `last_sequence`,
  `recovery_required`, `gap_count`, `duplicate_count`
- [`CmeMdpArbitrator::new`], `observe_packet`, `observe_sequence`,
  `reset_after_recovery`, `reset`, `next_sequence`, `last_sequence`,
  `recovery_required`, `gap_count`, `duplicate_count`
- [`CmeMdpInstrumentSequenceTable::new`], `capacity`, `len`, `is_empty`,
  `observe`, `reset_after_recovery`, `last_sequence`, `recovery_required`,
  `remove`, `reset`
- [`CmeMdpInstrumentDefinitionAction::from_wire`], `wire_value`
- [`CmeMdpInstrumentDefinition::new`]
- [`CmeMdpInstrumentDefinitionTable::new`], `capacity`, `len`, `is_empty`,
  `get`, `contains`, `iter`, `apply`, `remove`, `reset`
- [`CmeMdpEventTimestamps::new`], `gateway_latency_ns`, `ingress_latency_ns`,
  `end_to_end_latency_ns`, `is_ordered`
- [`CmeMdpInstrumentDirectoryEntry::new`], `definition`, `security_id`,
  `symbol`, `symbol_capacity`, `last_update_time_ns`
- [`CmeMdpInstrumentDirectory::new`], `capacity`, `symbol_capacity`, `len`,
  `is_empty`, `get`, `iter`, `apply`, `remove`, `reset`
- [`CmeMdpMbpUpdateAction::from_wire`], `wire_value`
- [`CmeMdpMbpLevel::new`]
- [`CmeMdpMbpUpdate::new`]
- [`CmeMdpMbpBook::new`], `security_id`, `depth`, `bids`, `offers`, `bid`,
  `offer`, `best_bid`, `best_offer`, `is_empty`, `apply`, `install_snapshot`,
  `reset`
- [`CmeMdpMbpRecoverySnapshot::new`], `security_id`,
  `last_msg_seq_num_processed`, `rpt_seq`, `transact_time_ns`
- [`CmeMdpMbpRecoveryCoordinator::new`], `security_id`, `state`,
  `last_packet_sequence`, `last_channel_sequence`, `last_rpt_seq`, `last_transact_time_ns`, `snapshot`,
  `mark_live`, `mark_recovery_required`, `observe_incremental`,
  `observe_channel_progress`, `observe_replay_incremental`, `observe_snapshot`,
  `complete_snapshot_installation`, `complete_recovery`, `reset`
- [`CmeMdpMbpRecoverySession::new`], `security_id`, `depth`, `state`,
  `is_ready`, `book`, `recovery`, `mark_live`, `mark_recovery_required`,
  `observe_incremental`, `observe_channel_progress`, `observe_replay_incremental`, `observe_snapshot`,
  `complete_snapshot_installation`, `complete_recovery`, `reset`
- [`CmeMdpMbpRecoverySessionDecision::is_applied`], `book_apply`,
  `recovery_decision`
- `encode_soupbintcp_packet`
- `encode_moldupd64_packet`
- `encode_moldupd64_control`
- [`redact_adapter_endpoint`]
- [`combine_timestamp_parts`]
- [`parse_fixed_point`]
- [`format_fixed_point`]
- [`MockAdapter::push_event`]

[`MarketDataAdapter`] trait methods:

- `connect()`
- `subscribe(SubscribeReq)`
- `unsubscribe(SymbolId)`
- `poll(&mut Vec<RawEvent>)`
- `health() -> AdapterHealth`
- `operational_status() -> AdapterOperationalStatus`

### What these public items mean

`MarketDataAdapter` is the provider boundary. `connect` establishes the
provider session, `subscribe` requests a canonical symbol/depth, `poll` moves
already-received normalized events into the caller-owned output vector, and
`health` reports the compatibility health view. `operational_status` is the
additive structured control-plane view for queue, freshness, reconnect,
sequence, capture, and endpoint diagnostics.

`RawEvent` is the only event vocabulary the runtime consumes: a normalized book
mutation or trade print. `SubscribeReq` carries the canonical subscription
request. `AdapterConfig`, `ProviderKind`, and `CredentialsRef` describe how an
adapter is selected and configured; credentials are references, not secret
values. `AdapterError` and `AdapterResult` distinguish connection, parameter,
sequence, provider, and queue failures without requiring string parsing.

`AdapterDescriptor`, `AdapterQualityLevel`, and the discovery functions describe
what is compiled and what is actually supported before an adapter is created.
`MockAdapter` is deterministic test/replay infrastructure, not a live-provider
implementation. Factory and discovery calls are control-plane operations;
event normalization and `poll` are the latency-sensitive path and must remain
bounded, allocation-aware, and explicit about loss or reordering.

## Shared Binary Foundation

Binary venue protocols are not safe to parse by indexing a slice and assuming
that a complete message arrived. TCP can split one message across reads, UDP
can deliver a truncated or duplicated datagram, and schema-driven formats can
extend a message while preserving its older prefix. The shared binary
foundation gives codec authors two small building blocks without choosing a
transport or a venue profile.

[`ByteCursor`] borrows one frame and tracks an offset. It checks every read
before advancing, returns borrowed slices for variable-length payloads, and
never allocates. A failed read leaves the offset unchanged, so a caller can
classify `UnexpectedEof` as an incomplete frame and retry after collecting more
bytes. [`BinaryByteOrder`] is passed explicitly to each multi-byte read; the
decoder therefore cannot accidentally inherit the host machine's native byte
order.

```rust
use of_adapters::{BinaryByteOrder, ByteCursor};

let frame = [0x00, 0x2a, 0x03, 0x00, b'E', b'S', b'M'];
let mut cursor = ByteCursor::new(&frame);
let sequence = cursor.read_u16(BinaryByteOrder::BigEndian)?;
let symbol_len = cursor.read_u16(BinaryByteOrder::LittleEndian)? as usize;
let symbol = cursor.read_bytes(symbol_len)?;

assert_eq!(sequence, 42);
assert_eq!(symbol, b"ESM");
# Ok::<(), Box<dyn std::error::Error>>(())
```

The cursor is intentionally a primitive, not a protocol decoder. It does not
interpret message types, silently clamp lengths, skip unknown fields, or
normalize provider semantics. A profile must make those decisions explicitly
after it has checked the frame boundary. `BinaryDecodeError::UnexpectedEof`
means that more bytes may be needed; `LengthOverflow` means the requested
range cannot be represented; `InvalidValue` is for a complete field whose
value violates a profile rule.

### SBE wire foundation

FIX Simple Binary Encoding (SBE) is schema-driven rather than self-describing.
The wire header identifies a fixed root block length, template, schema, and
schema version; the schema supplied by the venue tells the decoder what those
identifiers mean. [`SbeMessageHeader`] exposes those four values without
guessing a venue. [`SbeMessage`] then borrows the body after the eight-byte
header, with `fixed_body()` checking that the header-declared root block fits
before a profile reads fields from it. `extension_body()` returns the bytes
after that known root block so a decoder can handle a newer schema version
without reading beyond the message boundary.

Some transports place a two-byte message-size prefix before each SBE message.
`SbeMessage::decode_sized` consumes exactly that declared payload and returns a
borrowed remainder for the next message. Prefix byte order and message byte
order are separate arguments because they are transport/schema decisions, not
universal properties of SBE. A truncated prefix is reported as an error and
never produces a partial message view.

Repeating groups begin with SBE dimensions containing an entry block length and
entry count. [`SbeGroupLimits`] makes both the count and aggregate entry bytes
explicit before [`SbeRepeatingGroup::decode`] borrows the entries. The iterator
returns [`SbeGroupEntry`] values with a stable zero-based index and borrowed
bytes. No entry vector is allocated, and a malformed or over-budget group does
not advance the cursor past the dimension header. A generated or handwritten
venue decoder remains responsible for interpreting each entry's fields and
for decoding nested groups or variable data according to its schema.

```rust
use of_adapters::{
    BinaryByteOrder, SbeGroupLimits, SbeMessage, SbeRepeatingGroup,
};

let frame = [
    // SBE header: block length 2, template 7, schema 9, version 1.
    2, 0, 7, 0, 9, 0, 1, 0,
    // Root block.
    10, 11,
    // Group dimensions: entry block length 2, two entries.
    2, 0, 2, 0, 20, 21, 22, 23,
];
let message = SbeMessage::decode(&frame, BinaryByteOrder::LittleEndian)?;
message
    .header()
    .validate(9, 7, 2)?;
let mut body = of_adapters::ByteCursor::new(message.extension_body()?);
let group = SbeRepeatingGroup::decode(
    &mut body,
    BinaryByteOrder::LittleEndian,
    SbeGroupLimits::new(8, 64)?,
)?;
assert_eq!(group.entries().nth(1).map(|entry| entry.bytes()), Some(&[22, 23][..]));
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Nested groups and variable-length fields

SBE places the fixed block of each group entry before that entry's nested
groups and variable-data fields. Consequently, an outer group cannot always
be represented as one contiguous `count * block_length` slice: entry zero may
have a different tail length from entry one. [`SbeRepeatingGroupCursor`]
models that layout directly. It opens one fixed block, gives the profile a
borrowed cursor over its tail, and requires an explicit `finish_entry` call
with the number of tail bytes consumed.

The explicit commit is a correctness boundary. It prevents a decoder from
silently interpreting an unconsumed nested group or variable field as the
fixed block of the next entry. It also makes resource accounting visible:
the outer group limits the count and fixed-block budget, while each nested
group or variable field receives its own [`SbeGroupLimits`] or byte budget.

[`SbeVariableData`] implements the SBE variable-data rule: a `uint8` or
`uint16` length member immediately precedes the raw octets. The length width
and byte order are supplied by the schema profile. The decoder rejects a
payload above the caller's maximum before borrowing it, accepts an explicitly
empty field, and leaves the cursor after the length prefix when the payload is
over budget or truncated.

```rust
use of_adapters::{
    BinaryByteOrder, SbeGroupLimits, SbeRepeatingGroupCursor,
    SbeVariableData, SbeVariableDataLength,
};

// Group dimensions: fixed block length = 1, entry count = 2.
// Entry 0: fixed byte 7, then a uint8 length-prefixed "A".
// Entry 1: fixed byte 8, then an empty uint16 length-prefixed field.
let bytes = [1, 0, 2, 0, 7, 1, b'A', 8, 0, 0, 99];
let mut group = SbeRepeatingGroupCursor::decode(
    &bytes,
    BinaryByteOrder::LittleEndian,
    SbeGroupLimits::new(4, 16)?,
)?;

let first = group.next_fixed()?.expect("first entry");
assert_eq!(first.bytes(), &[7]);
let mut first_tail = group.entry_tail_cursor()?;
let first_data = SbeVariableData::decode(
    &mut first_tail,
    BinaryByteOrder::LittleEndian,
    SbeVariableDataLength::U8,
    1,
)?;
assert_eq!(first_data.bytes(), b"A");
group.finish_entry(first_tail.position())?;

let second = group.next_fixed()?.expect("second entry");
assert_eq!(second.bytes(), &[8]);
let mut second_tail = group.entry_tail_cursor()?;
let second_data = SbeVariableData::decode(
    &mut second_tail,
    BinaryByteOrder::LittleEndian,
    SbeVariableDataLength::U16,
    0,
)?;
assert!(second_data.is_empty());
group.finish_entry(second_tail.position())?;

assert_eq!(group.into_cursor()?.remaining_bytes(), &[99]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The cursor does not allocate an entry collection, infer a length width, or
interpret raw bytes as text. A schema-generated or handwritten profile owns
those choices. `SbeGroupEntry::cursor()` is available for decoding fields in a
fixed entry block; `entry_tail_cursor()` is the correct boundary for nested
groups and variable data that follow that block.

This foundation is intentionally not a CME adapter. CME MDP 3.0 profiles must
still bind a documented core schema version, template set, channel and
instrument identifiers, packet and instrument sequence domains, dual-feed
deduplication, incremental refresh semantics, and recovery service. Keeping
those rules above the shared wire layer allows the same bounded SBE machinery
to support other SBE venues without falsely treating their schemas as
interchangeable.

## CME MDP 3.0 Packet And Arbitration Boundary

CME MDP 3.0 puts a technical packet header in front of one or more SBE
messages. The UDP header contains a channel-local packet sequence (`uInt32`)
and a gateway UTC sending timestamp (`uInt64` nanoseconds since the Unix
epoch). Each embedded message is preceded by its message size and then carries
the ordinary SBE header. The packet sequence, rather than an individual SBE
message sequence, is the recovery boundary.

[`CmeMdpUdpPacket::decode`] reads that 12-byte little-endian technical header
and borrows the remaining packet bytes. It performs no socket I/O, packet
copying, message allocation, or venue-template interpretation. `wire_messages()`
returns [`CmeMdpWireMessageIter`], using CME's total-message `MsgSize` convention.
The existing `messages()` / [`CmeMdpMessageIter`] retain their generic-prefix
convention through [`SbeMessage::decode_sized`] for compatibility. If one embedded
message is malformed, the iterator returns one typed error and then stops;
later bytes are not guessed as independent valid events.

The official CME client-systems guidance recommends consuming both
Incremental Feed A and Feed B. The same packet can arrive first on either
feed, so the host must arbitrate by packet sequence and discard a sequence
already applied. [`CmeMdpArbitrator`] is that allocation-free boundary:

| Observation | Host action |
| --- | --- |
| `First` | Establish the initial channel boundary, then apply the packet |
| `Applied` | Apply the packet's SBE messages in packet order |
| `Duplicate` | Discard the redundant packet from the other feed |
| `Gap` | Stop applying live packets and begin the configured recovery procedure |
| `AwaitingRecovery` | Keep the channel fail-closed until recovery installs a boundary |

The arbitrator does not retain the missing packet range or queue out-of-order
packets. This is deliberate: a packet queue would require a memory budget and
would still not prove that the reconstructed book is valid. A host must choose
the appropriate CME recovery service, such as bounded TCP historical replay or
market recovery, and call `reset_after_recovery(last_sequence)` only after it
has validated that service's complete boundary. Packets offered after a gap
are never silently applied, including a late packet whose sequence equals the
old expected value.

```mermaid
flowchart LR
    A[UDP Feed A packet] --> Arb[CmeMdpArbitrator]
    B[UDP Feed B packet] --> Arb
    Arb -->|First or Applied| Decode[CmeMdpUdpPacket::wire_messages]
    Arb -->|Duplicate| Drop[Discard duplicate]
    Arb -->|Gap| Recover[Host-owned TCP or market recovery]
    Arb -->|AwaitingRecovery| Hold[Do not mutate books]
    Recover --> Boundary[Validate last recovered packet]
    Boundary --> Reset[reset_after_recovery]
    Reset --> Decode
    Decode --> Profile[Versioned CME SBE template profile]
    Profile --> Ready[Book readiness barrier]
```

The channel-310 implementation now composes the packet boundary with an exact
schema/template profile, bounded MBP book state, instrument-level sequencing,
and an atomic per-instrument snapshot/replay readiness session. It remains a
host-integrated profile, not a complete CME feed handler: this crate does not
join multicast, tune firewalls/NICs, load CME's environment-specific
configuration, issue TCP replay or market-recovery requests, or implement the
full channel-reset workflow. The optional `CmeMdpBufferedRecovery` owns bounded
retention/application separately from service orchestration. Local conformance and
benchmark results are not AutoCert+ or production evidence. See the
[channel-310 operations runbook](../../docs/ops/cme-mdp3-channel310.md) for the
deployment contract, recovery barriers, and certification boundary.

## CME Instrument-Level Sequence Boundary

CME uses two different sequence scopes. The UDP packet sequence tells the host
whether the channel's packets arrived contiguously. The `RptSeq` carried by a
market-data entry tells the host whether updates for one instrument arrived
contiguously. Packet continuity does not prove instrument continuity: one
packet can contain updates for many instruments, and a message for one
instrument can be missing even while surrounding packet numbers are present.

[`CmeMdpInstrumentSequenceTable`] makes the second scope explicit. It is a
const-generic, caller-owned open-address table. Each slot stores only a
`SecurityID`, its last accepted `RptSeq`, and a recovery flag. The table never
copies SBE entries and has no dependency on a generated schema or order-book
representation. The capacity is part of the type so a deployment must choose
and review its instrument budget rather than allowing an unbounded map to grow
on a feed.

| Observation | Meaning | Book-state action |
| --- | --- | --- |
| `First` | First `RptSeq` seen for an instrument/session | Establish the instrument boundary, then apply the entry |
| `Applied` | `RptSeq` is exactly the next value | Apply the entry |
| `Duplicate` | `RptSeq` is equal to or below the last accepted value | Discard the entry as stale or redundant |
| `Gap` | `RptSeq` skips one or more values | Stop this instrument and begin recovery |
| `AwaitingRecovery` | A gap was already detected | Do not apply later entries until the boundary is reset |

`reset_after_recovery(security_id, last_sequence)` installs a trusted boundary
after the host validates the selected CME recovery service. It does not claim
that a snapshot is complete, because completeness depends on the profile's
snapshot iteration, event timestamp, instrument definitions, and recovery
message semantics. `remove` supports explicit instrument/session lifecycle;
`reset` clears all slots without reallocating.

```rust
use of_adapters::{
    CmeMdpInstrumentSequenceObservation, CmeMdpInstrumentSequenceTable,
};

let mut sequences = CmeMdpInstrumentSequenceTable::<1024>::new()?;
assert!(matches!(
    sequences.observe(12345, 10)?,
    CmeMdpInstrumentSequenceObservation::First { .. }
));
assert!(matches!(
    sequences.observe(12345, 11)?,
    CmeMdpInstrumentSequenceObservation::Applied { .. }
));
assert!(matches!(
    sequences.observe(12345, 13)?,
    CmeMdpInstrumentSequenceObservation::Gap { missing: 1, .. }
));
assert!(sequences.recovery_required(12345));
sequences.reset_after_recovery(12345, 13);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The table is a sequencing boundary, not an MDP book. A CME profile must still
decode the exact template fields, validate `SecurityID`, apply the correct
`MDUpdateAction` and `MDEntryType` semantics, handle event completion flags,
and keep channel readiness separate from instrument readiness. That separation
is what prevents a packet-level duplicate filter from silently masking an
instrument-level hole.

## CME Instrument Definition State

[`CmeMdpInstrumentDefinitionTable`] is the reference-data boundary that sits
between a decoded CME Security Definition message and the MBP book. A
Security Definition identifies the instrument and its channel context; it is
not optional metadata. The profile needs its `MarketDepth` tag 264 to size the
active book, its `SecurityID` tag 48 to bind updates, and its `LastUpdateTime`
tag 779 to reject delayed reference-data changes.

The table stores only fixed-width scalar values. `CmeMdpInstrumentDefinition`
contains `ApplID` tag 1180, `MarketSegmentID` tag 1300, `MarketDepth` tag 264,
`LastUpdateTime` tag 779, and raw `MDSecurityTradingStatus` tag 1682 in
addition to `SecurityID`. It does not store the variable-length symbol or
security-group fields from an SBE message. A profile should keep those fields
in its own bounded mapping and must not assume that a symbol string is a
permanent identity across trade dates.

`CmeMdpInstrumentDefinitionAction::Initial` is used for an instrument replay
or snapshot. `Modify` and `Delete` correspond to CME `SecurityUpdateAction`
bytes `M` and `D`. `apply` validates the definition before mutating the open-
addressed table. A strictly older tag 779 update returns `StaleUpdate`. A
different definition with the same timestamp returns `AmbiguousUpdate` because
the feed does not provide a deterministic ordering for those two values. An
identical same-timestamp value is an idempotent `Duplicate`.

```mermaid
flowchart LR
    Wire[Decoded CME Security Definition] --> Validate[Validate exact profile fields]
    Validate --> Definition[CmeMdpInstrumentDefinition]
    Definition --> Table[CmeMdpInstrumentDefinitionTable]
    Action{Initial / Modify / Delete} --> Table
    Table -->|Inserted or Updated| BookConfig[Configure MBP depth and identity]
    Table -->|Duplicate| Ignore[Keep existing definition]
    Table -->|Stale or Ambiguous| Reject[Fail closed]
    Table -->|Deleted| Retire[Retire instrument state]
```

```rust
use of_adapters::{
    CmeMdpInstrumentDefinition, CmeMdpInstrumentDefinitionAction,
    CmeMdpInstrumentDefinitionApply, CmeMdpInstrumentDefinitionTable,
};

let mut definitions = CmeMdpInstrumentDefinitionTable::<1024>::new()?;
let definition = CmeMdpInstrumentDefinition::new(
    12345, // SecurityID 48
    7,     // ApplID 1180
    2,     // MarketSegmentID 1300
    10,    // MarketDepth 264
    1_700_000_000_000_000_000, // LastUpdateTime 779
    17,    // MDSecurityTradingStatus 1682: profile-defined value
)?;
assert_eq!(
    definitions.apply(CmeMdpInstrumentDefinitionAction::Initial, definition)?,
    CmeMdpInstrumentDefinitionApply::Inserted
);
assert_eq!(definitions.get(12345).map(|value| value.market_depth), Some(10));
# Ok::<(), Box<dyn std::error::Error>>(())
```

This table does not select a CME channel, download `config.xml`, decode the
SBE `MDInstrumentDefinitionFuture` or option templates, or declare an
instrument tradable. Those are exact profile and deployment responsibilities.
The table provides the reusable, bounded state primitive that lets those
profiles make the book configuration explicit without adding a hash map or
allocation to the feed path.

### Exact Decimal9 display-price conversion

The schema-13 definition decoder exposes the tag 969 minimum increment and
tag 9787 display factor as exact Decimal9 mantissas. For instruments whose
profile establishes non-fractional decimal display, use
`CmeMdpDecimalPriceScale` to apply the display factor into the integer scale
used by `BookUpdate`. It checks the full integer arithmetic, preserves negative
prices, rejects precision loss instead of rounding, and preserves a missing
minimum increment as `None`.

```rust
use of_adapters::{CmeMdpDecimalPriceScale, CmeMdpPriceDisplayFormat};

let cents = CmeMdpDecimalPriceScale::for_display_format(
    2,
    CmeMdpPriceDisplayFormat::NonFractional,
)?;
let display_price = cents.normalize_globex_price(
    113_700_000_000_000, // Globex price 113700 at exponent -9
    10_000_000,           // DisplayFactor 0.01 at exponent -9
)?;
assert_eq!(display_price, 113_700); // 1137.00 in cents
assert_eq!(
    cents.normalize_globex_tick(Some(25_000_000_000), 10_000_000)?,
    Some(25)
);
# Ok::<(), Box<dyn std::error::Error>>(())
```

This helper deliberately does not decide which products may use the decimal
display factor. CME documents that fractional products require tags 37702,
37703 and 9800 and must not use tag 9787; suggested display formatting is also
unavailable for variable-tick-table instruments. The caller must establish
eligibility from the selected profile before choosing this scale. Option
strike prices can also require the underlying future's display factor, which
this helper does not infer. The additive
`decode_cme_mdp_instrument_definition_with_price_display` entry point reports
the schema's tag 872 fractional eligibility bit as `Fractional`,
`NonFractional`, or `Unknown`; use `for_display_format` to reject fractional
and unknown formats before scaling. `NonFractional` does not establish VTT
eligibility. For options, `decode_cme_mdp_option_definition_with_tick_rule`
preserves tag 6350 as `NotVttEligible`, `Standard`, or `Variable { code }`.
`CmeMdpVariableTickTable::from_code` supplies the currently published tables
(codes 1–4 and 10–18), and `tick_mantissa_for_price` applies their exact
inclusive/exclusive bands to Decimal9 Globex prices. Use
`normalize_tick_for_price` to apply the selected display factor and integer
output scale after choosing a band. An unsupported or future code returns an
error; it never falls back to tag 969. CME can update this published table, so
review the source before changing supported codes. The additive
`decode_cme_mdp_option_definition_with_pricing_and_underlyings` decoder
preserves tag 202 as an optional Decimal9 strike mantissa and returns the
underlying ID rows. `normalize_cme_mdp_option_strike` enforces a single
underlying and exact SecurityID match, then applies that future definition's
tag-9787 factor. See
[CME Globex pricing guidance](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457225869/MDP+3.0+-+CME+Globex+Pricing), the [CME options Security Definition specification](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457575167/MDP+3.0+-+Market+Data+Security+Definition+-+Options), and the [CME futures Security Definition specification](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457327569/MDP+3.0+-+Market+Data+Security+Definition+-+Futures).

`normalize_cme_mdp_futures_book_entry` projects one decoded outright futures
row to the existing `RawEvent::Book` type. It requires the row, directory entry,
and current futures definition to share a SecurityID, rejects implied rows and
fractional/unknown display formats, and applies exact Decimal9 display scaling.
The caller supplies exchange and receive timestamps in the runtime's expected
UTC nanosecond domain. `append_cme_mdp_futures_book_snapshot_delta` compares two
ready snapshots for the same instrument and appends only changed levels as
upsert/delete events. It stages and validates the complete delta before changing
the caller's output, so a later invalid level or allocation failure cannot leak a
prefix. Packet acquisition and whole-channel runtime composition remain separate
integration work.

## CME Market by Price state

CME aggregate Market by Price (MBP) represents each instrument as a bounded
table of bid and offer price levels. The exchange documents bids in descending
price order and offers in ascending price order. The number of levels is not a
universal channel constant: the profile must read tag 264 `MarketDepth` from
the instrument's Security Definition and construct a book with that depth.
`CmeMdpMbpBook::<CAPACITY>` makes the memory budget explicit while allowing
each instrument to use a different depth up to that capacity.

The book consumes a [`CmeMdpMbpUpdate`] after the exact SBE template has been
decoded. `CmeMdpMbpUpdateAction::from_wire` maps CME tag 279 values `0`, `1`,
`2`, and `5` to New, Change, Delete, and Overlay. New inserts a price at its
one-based level and shifts worse levels down, dropping an over-capacity tail.
Change replaces aggregate quantity and order count at an existing price.
Delete removes the level and shifts worse levels up. Overlay replaces the
level in place without shifting. All actions validate instrument identity,
level bounds, existing prices, duplicate prices, and side-specific ordering
before mutation.

```mermaid
flowchart LR
    Definition[Security Definition tag 264] --> Config[CmeMdpMbpBook depth]
    Entry[SBE MBP entry] --> Decode[Exact profile decoder]
    Decode --> Update[CmeMdpMbpUpdate]
    Update --> Validate[Identity level price and ordering checks]
    Validate -->|New| ShiftIn[Shift levels down]
    Validate -->|Change| Replace[Replace quantity and count]
    Validate -->|Delete| ShiftOut[Remove and shift levels up]
    Validate -->|Overlay| InPlace[Replace at level]
    ShiftIn --> State[Bounded bid/offer state]
    Replace --> State
    ShiftOut --> State
    InPlace --> State
    State --> Snapshot[Book snapshot or normalized events]
```

`install_snapshot` validates both candidate slices before clearing or writing
the current book, so an invalid recovery snapshot cannot partially erase a
trusted book. The method expects bids best-to-worst and offers worst-to-best;
it does not sort the input because sorting would hide a profile or recovery
bug and add unpredictable work. `bids`, `offers`, `bid`, `offer`,
`best_bid`, and `best_offer` are read-only accessors over caller-configured
fixed storage. The book does not retain SBE bytes, allocate on updates, track
`RptSeq`, merge implied prices, or claim that a snapshot is ready for trading.

```rust
use of_adapters::{
    CmeMdpMbpBook, CmeMdpMbpLevel, CmeMdpMbpSide, CmeMdpMbpUpdate,
    CmeMdpMbpUpdateAction,
};

let mut book = CmeMdpMbpBook::<10>::new(12345, 5)?;
book.install_snapshot(
    &[CmeMdpMbpLevel::new(100, 20, 2)],
    &[CmeMdpMbpLevel::new(101, 15, 1)],
)?;
book.apply(CmeMdpMbpUpdate::new(
    12345,
    CmeMdpMbpSide::Bid,
    CmeMdpMbpUpdateAction::New,
    1,
    CmeMdpMbpLevel::new(1001, 5, 1),
))?;
assert_eq!(book.best_bid().map(|level| level.price), Some(1001));
# Ok::<(), Box<dyn std::error::Error>>(())
```

This is the MBP state boundary, not the complete CME profile. A profile still
has to decode the selected MDP Core schema and template, classify `MDEntryType`
including implied books where supported, admit `RptSeq` through
`CmeMdpInstrumentSequenceTable`, coordinate packet and snapshot sequence
boundaries, and withhold a ready signal until its recovery policy is complete.
For instruments with implied functionality, the direct MBP and implied books
must remain separate until the profile's consolidation policy merges them;
combining them inside this generic book would silently apply venue-specific
semantics to every caller.

## CME MBP Snapshot And Incremental Recovery

[`CmeMdpMbpRecoveryCoordinator`] is the boundary between CME packet recovery
and the state owners that actually decode and install a market-recovery
snapshot. It is deliberately smaller than an adapter. The packet arbitrator
decides whether a UDP packet is a first, contiguous, duplicate, or gap event;
the instrument sequence table decides whether tag 83 `RptSeq` is contiguous;
the MBP book validates and mutates price levels; this coordinator decides when
those pieces describe one trustworthy recovery cycle.

The snapshot boundary contains the instrument's tag 48 `SecurityID`, tag 369
`LastMsgSeqNumProcessed`, tag 83 `RptSeq`, and tag 60 `TransactTime`.
[`CmeMdpRecoverySnapshotMessage`] decodes the pinned channel-310 schema-13
template 52 and exposes the boundary plus borrowed entries. Its entry iterator
preserves statistics rows; `into_book_level` selects validated bid/offer rows
as aggregate levels. The caller still owns conversion into the configured book
depth and supplies those levels to the atomic snapshot/replay owner. The decoder
does not retain message bytes or allocate.

### Recovery states and barriers

`observe_channel_progress(packet_sequence)` records an already-admitted channel
packet without inventing an update for a quiet instrument. It changes neither
the book, instrument `RptSeq`, event timestamp nor readiness. The coordinator's
`last_channel_sequence()` tracks this boundary separately from
`last_packet_sequence()`. Snapshot availability and replay completion use the
channel boundary; same-packet timestamp checks still use actual instrument
evidence. Thus packets for other instruments can advance a recovery snapshot's
tag 369 boundary without supplying fictitious tag 60 values. Regression rejects
without mutation; equal progress is idempotent. The caller still owns packet
validation/arbitration and must finish replay through the latest channel boundary.

The state is intentionally explicit:

| State | Meaning | Permitted host behavior |
| --- | --- | --- |
| `AwaitingLiveBoundary` | No initial packet/instrument boundary exists | Call `mark_live` after the profile establishes one |
| `Live` | Incrementals may be applied to the verified book | Call `observe_incremental` for admitted live updates |
| `RecoveryRequired` | A packet, `RptSeq`, book, or timestamp invariant failed | Stop book mutation and obtain an authoritative snapshot |
| `Synchronizing` | A snapshot is pending or has been accepted | Keep live arrivals outside the book and complete the snapshot step |
| `Ready` | Snapshot installation succeeded; retained replay is pending | Call `observe_replay_incremental`, then `complete_recovery` |
| `Failed` | Reserved fail-closed state for an unrecoverable profile transition | Reset the instrument/session explicitly |

`mark_recovery_required` is idempotent while recovery is already in progress.
`observe_incremental` never stores an update. In `RecoveryRequired` or
`Synchronizing`, the caller must retain the complete decoded update in its own
fixed-capacity queue if it is newer than the snapshot boundary. A packet below
tag 369 is already represented by the snapshot and is returned as `Discarded`.
At the equal boundary, tag 60 must match; a timestamp conflict rejects the
cycle instead of guessing which stream is authoritative.

`observe_replay_incremental` is separate from live admission because replay
normally starts below the latest live packet number observed while waiting for
the snapshot. It discards updates covered by tag 369 and returns newer updates
as `Applied`, allowing the host to apply them to the newly installed book. The
coordinator still does not mutate the book. Only `complete_snapshot_installation`
and `complete_recovery` advance readiness after the host has completed the
corresponding atomic operation.

```mermaid
stateDiagram-v2
    [*] --> AwaitingLiveBoundary
    AwaitingLiveBoundary --> Live: mark_live
    Live --> Live: observe_incremental / Applied
    Live --> RecoveryRequired: gap or book invariant
    RecoveryRequired --> Synchronizing: observe_snapshot
    Synchronizing --> Synchronizing: snapshot pending
    Synchronizing --> Ready: complete_snapshot_installation
    Ready --> Ready: observe_replay_incremental
    Ready --> RecoveryRequired: timestamp conflict
    Ready --> Live: complete_recovery
    RecoveryRequired --> AwaitingLiveBoundary: reset
    Synchronizing --> AwaitingLiveBoundary: reset
    Ready --> AwaitingLiveBoundary: reset
```

### Complete host-side composition

The following example shows the intended ownership boundaries. A real host
would place its packet queue and decoded snapshot storage in a fixed-capacity
session object. The example uses scalar calls only so it is clear that the
coordinator is not a transport, queue, or book implementation.

```rust
use of_adapters::{
    CmeMdpMbpRecoveryCoordinator, CmeMdpMbpRecoveryDecision,
    CmeMdpMbpRecoverySnapshot,
};

let mut recovery = CmeMdpMbpRecoveryCoordinator::new(12345);
recovery.mark_live(10_000, 700, 1_000_000)?;

// Packet arbitration and the instrument RptSeq table have already admitted
// this live update. The host applies its decoded MBP mutation after Applied.
assert!(matches!(
    recovery.observe_incremental(10_001, 701, 1_000_001)?,
    CmeMdpMbpRecoveryDecision::Applied { .. }
));

// A gap was detected by an outer packet or instrument sequence boundary.
recovery.mark_recovery_required()?;

// The host owns and validates the decoded snapshot payload, then offers only
// its scalar boundary to the coordinator.
let snapshot = CmeMdpMbpRecoverySnapshot::new(12345, 10_001, 701, 1_000_001);
assert!(matches!(
    recovery.observe_snapshot(snapshot)?,
    CmeMdpMbpRecoveryDecision::SnapshotAccepted { .. }
));

// The host now atomically installs the snapshot into CmeMdpMbpBook.
recovery.complete_snapshot_installation()?;

// Retained packets are replayed by the host. Packet 10_001 is covered by the
// snapshot; packet 10_002 is the first post-snapshot update to apply.
assert!(matches!(
    recovery.observe_replay_incremental(10_001, 701, 1_000_001)?,
    CmeMdpMbpRecoveryDecision::Discarded { .. }
));
assert!(matches!(
    recovery.observe_replay_incremental(10_002, 702, 1_000_002)?,
    CmeMdpMbpRecoveryDecision::Applied { .. }
));
recovery.complete_recovery(10_002, 702, 1_000_002)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The coordinator follows CME's documented recovery relationship between the
snapshot's last processed packet and the live incremental stream. It does not
choose between recovery services, implement TCP historical replay, join a
multicast group, or claim an instrument is tradable. Those decisions belong to
the host's channel profile and operational policy. See CME's [MDP 3.0 market
recovery guidance](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457672425/MDP%2B3.0%2B%2BMBP%2Band%2BMBOFD%2BMarket%2BRecovery)
for the venue-specific tag 369, timestamp, instrument-definition, and
per-instrument recovery rules that must be bound by that profile.

## Nasdaq TotalView-ITCH 5.0 Payload Codec

The optional `nasdaq_itch` feature provides `NasdaqItch5Codec`, a borrowed
decoder for the complete Nasdaq TotalView-ITCH 5.0 payload message set. Enable
it explicitly:

```toml
[dependencies]
of_adapters = { version = "0.5", features = ["nasdaq_itch"] }
```

The codec is pinned to the official [Nasdaq TotalView-ITCH 5.0
specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf).
The specification defines a sequence of variable-length binary messages,
big-endian integer fields, ASCII fields padded with spaces, nanoseconds since
midnight timestamps, and fixed-point prices. `decode_itch5` checks the first
message byte, validates the payload length, reads all numeric values in
network byte order, and returns borrowed slices for symbols, MPIDs, reasons,
and attribution fields.

Stock Trading Action (`H`) has a canonical 25-byte payload in the pinned
specification: its four-byte reason occupies offsets 21 through 24. The codec
also accepts the historical 26-byte form and ignores its final extra byte for
compatibility. `ItchMessageType::wire_length` and `itch5_wire_message_length`
report the canonical length; the existing `expected_length` and
`itch5_message_length` keep returning 26 for `H`. All other supported types have
identical canonical and legacy lengths. A host requiring canonical-only input
should compare the framed payload length with the new wire-length helper before
decoding. The decoder does not interpret trading-state flags or establish
whether a security is safe to trade.

The module intentionally ends at the payload boundary:

```mermaid
flowchart LR
    Bytes[Complete ITCH payload] --> Codec[NasdaqItch5Codec]
    Codec --> View[Borrowed ItchMessage view]
    View --> Session[SoupBinTCP or MoldUDP64 session]
    Session --> Sequence[Sequence and recovery policy]
    Sequence --> Book[Venue book and symbol mapping]
    Book --> Events[Normalized BookUpdate or TradePrint]
```

A successful decode does not prove that the message arrived in sequence, that
the stock-locate code is mapped for the current trading day, or that a local
book is synchronized. SoupBinTCP and MoldUDP64 delivery, packet/application
sequence tracking, GLIMPSE or retransmission recovery, stock-directory
management, order-level state, and canonical event emission are separate
layers. Keeping those layers separate prevents a valid payload from being
mistaken for a ready market-data feed.

### Nasdaq GLIMPSE 5.0 snapshot payloads

The optional GLIMPSE codec is enabled by the same `nasdaq_itch` feature. Nasdaq
documents GLIMPSE as a point-to-point SoupBinTCP complement to TotalView-ITCH:
the snapshot stream uses the regular ITCH message layouts and ends with a
`G` Snapshot message. The `G` payload is one byte of message type followed by
20 ASCII decimal digits. Those digits identify the last TotalView-ITCH
sequence represented when the snapshot was taken; they are not a new live
sequence to apply as an incremental.

`decode_glimpse5` recognizes `G` and delegates every other message to
`decode_itch5`. It returns `ItchGlimpseMessage::Itch` for borrowed regular
messages and `ItchGlimpseMessage::SnapshotEnd { sequence }` for the terminal
marker. The decoder does not allocate, request a snapshot, log in, or own a
socket. A caller can therefore use it with the existing `SoupBinTcpFramer`, a
replay file, or a certification fixture while retaining its own credentials and
TLS policy.

```rust,ignore
use of_adapters::{decode_glimpse5, ItchGlimpseMessage, ItchOrderBookSnapshot};

fn consume_glimpse_payload(
    snapshot: &mut ItchOrderBookSnapshot,
    payload: &[u8],
) -> Result<Option<u64>, Box<dyn std::error::Error>> {
    match decode_glimpse5(payload)? {
        ItchGlimpseMessage::Itch(message) => {
            // Directory and administrative messages are routed to their own
            // state machines. The order snapshot retains only A/F messages.
            if matches!(
                message,
                of_adapters::ItchMessage::AddOrder(_)
                    | of_adapters::ItchMessage::AddOrderWithMpid(_)
            ) {
                snapshot.push_message(&message)?;
            }
            Ok(None)
        }
        ItchGlimpseMessage::SnapshotEnd { sequence } => Ok(Some(sequence)),
    }
}
```

The host must reject any snapshot that never produces `SnapshotEnd`, verify
that its directory and order entries belong to the same provider snapshot,
install the completed [`ItchOrderBookSnapshot`] atomically, and pass the
reported sequence to [`RecoveryController`] before replaying retained
incrementals. The codec intentionally does not silently apply non-order
messages to the order table or declare the feed live. Those decisions require
the venue's complete recovery procedure and remain auditable at the host
composition boundary.

For the displayed-order portion, [`ItchGlimpseOrderSnapshot`] composes the
existing decoder, bounded order collector, and [`ItchOrderBookRecovery`].
`push_payload` accepts complete `A`/`F` payloads and a terminal `G`. Directory
and administrative payloads must be routed to their separate owners first;
the collector rejects all other ITCH types. Orders are copied into storage
reserved at construction, so receive buffers can be reused immediately.

`install_into` rejects candidates lacking a valid `G`. Once sealed, additional
payloads, including another terminal marker, are rejected until `reset`.
Installation atomically replaces the destination's order book and sequence
boundary, leaving it `Replaying`. Apply or discard every retained incremental
before completing replay. Failed admission or installation preserves existing
state; a rejected payload does not automatically poison the candidate, so the
host must reset/restart captures its recovery policy considers invalid.

This is a Rust-only order-collection helper, not a GLIMPSE connection or a
complete snapshot service. Directory consistency, session provenance,
transport continuity, bounded live buffering, and publication remain host
responsibilities. See `tests/itch_glimpse_snapshot.rs` for fragmented SoupBinTCP
input, attributed orders, post-gap installation, overlap discard, and replay.

### Message coverage

`ItchMessageType` maps the 20 message identifiers documented by ITCH 5.0:

| Type | Rust variant | Meaning | Exact bytes |
| --- | --- | --- | ---: |
| `S` | `SystemEvent` | Feed and market lifecycle event | 12 |
| `R` | `StockDirectory` | Instrument and listing metadata | 39 |
| `H` | `StockTradingAction` | Halt, pause, quotation, or trading state | 25 (legacy 26 accepted) |
| `Y` | `RegShoRestriction` | Regulation SHO restriction status | 20 |
| `L` | `MarketParticipantPosition` | MPID status and market-maker attributes | 26 |
| `V` | `MwcbDeclineLevel` | Market-wide circuit-breaker levels | 35 |
| `W` | `MwcbStatus` | Market-wide circuit-breaker breach | 12 |
| `K` | `IpoQuotingPeriodUpdate` | IPO quotation release timing and price | 28 |
| `A` | `AddOrder` | Displayable order without attribution | 36 |
| `F` | `AddOrderWithMpid` | Displayable order with MPID attribution | 40 |
| `E` | `OrderExecuted` | Execution at the displayed price | 31 |
| `C` | `OrderExecutedWithPrice` | Execution with printable flag and price | 36 |
| `X` | `OrderCancel` | Partial displayed-quantity cancellation | 23 |
| `D` | `OrderDelete` | Full displayed-order deletion | 19 |
| `U` | `OrderReplace` | Cancel-replace with a new order reference | 35 |
| `P` | `Trade` | Non-cross trade print | 44 |
| `Q` | `CrossTrade` | Opening, closing, IPO, or halted cross | 40 |
| `B` | `BrokenTrade` | Previously published execution break | 19 |
| `I` | `Noii` | Net order imbalance indicator | 50 |
| `N` | `Rpii` | Retail price improvement indication | 20 |

The decoder returns raw one-byte code fields for venue-defined flags. This is
intentional: the payload codec validates structure and ASCII representation,
while the venue profile decides whether a code is known, actionable, reserved,
or safe to ignore. That allows a caller to preserve a newly introduced code in
capture/replay without silently assigning it an incorrect meaning.

### Decoding a message

```rust,ignore
// Requires the `nasdaq_itch` Cargo feature.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use of_adapters::{decode_itch5, ItchMessage};

    let mut frame = vec![0_u8; 36];
    frame[0] = b'A';
    frame[1..5].copy_from_slice(&[0, 7, 0, 8]);
    frame[5..11].copy_from_slice(&[0, 0, 0, 1, 2, 3]);
    frame[11..19].copy_from_slice(&42_u64.to_be_bytes());
    frame[19] = b'B';
    frame[20..24].copy_from_slice(&100_u32.to_be_bytes());
    frame[24..32].copy_from_slice(b"AAPL    ");
    frame[32..36].copy_from_slice(&1_234_500_u32.to_be_bytes());

    let message = decode_itch5(&frame)?;
    let ItchMessage::AddOrder(add) = message else {
        unreachable!("message type was set to A");
    };
    assert_eq!(add.order_reference_number, 42);
    assert_eq!(add.stock, b"AAPL    ");
    assert_eq!(add.price, 1_234_500);
    Ok(())
}
```

`ItchHeader::timestamp_ns` is the provider's nanoseconds-since-midnight value;
it is not a Unix timestamp and must be combined with a trading-date policy by
the session/profile layer. Prices are returned as unsigned wire integers. A
price field documented as `Price (4)` therefore represents `raw / 10_000`, but
the codec does not convert it to floating point or select a global tick size.
The caller can use the shared fixed-point primitives after it has selected the
instrument's normalization policy.

`ItchDecodeError::InvalidLength` rejects unsupported sizes; its `expected`
field retains the legacy length, including 26 for `H`. Only the canonical
25-byte and legacy 26-byte `H` forms are accepted. A stream framer
should establish one complete payload before calling the codec; a truncated
stream unit is a framing/incomplete-input event, not an unknown ITCH message.
`ItchDecodeError::UnknownMessageType` allows the session to apply the profile's
unknown-message policy. `NonAscii` rejects malformed alpha fields without
allocating a replacement string.

`itch5_wire_message_length` is useful when a higher-level batch parser has already
read the type byte and needs to validate a bounded message slice. It returns
`None` for an unknown type and never guesses a length. `ItchMessage::header`
and `ItchMessage::message_type` expose common metadata without reparsing the
borrowed payload.

### Day-scoped trading-action observations

`ItchTradingActionTable` retains the latest accepted `H` observation per nonzero
stock locate. It allocates 65,536 slots at construction; updates and reset do
not allocate. `observe_payload` uses the existing codec, including canonical
and legacy `H` lengths. `observe` accepts an already-decoded trading action,
validating fixed-width fields even if a caller modified the borrowed view.
Owned observations preserve the symbol, reason, reserved byte, common header,
and host-supplied feed sequence after receive-buffer reuse.

The [pinned specification, section 4.2.2](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
defines the `H`, `P`, `Q`, and `T` trading-state codes. Other bytes remain
`Unknown(raw)` and never report trading. An unseen locate returns `None`.
`is_trading()` reports only an observed `T`; it does not combine feed freshness,
book recovery, market-wide controls, risk checks, or order-entry permission.

Ordering uses the supplied application sequence per locate, not exchange
timestamps. An identical repeated sequence returns `Duplicate`. Stale or
conflicting repeats and symbol changes at an existing locate return errors
without changing any accepted observation. Larger sequence gaps are allowed
because unrelated feed messages may interleave; global continuity remains a
transport/recovery responsibility. Reset on day/session changes before reusing
locates, and rebuild metadata after a discontinuity as required by host policy.

The observer does not roll back a transport/profile already advanced by the
host, change its order book, or manage readiness. The host decides how an
observation error affects publication and recovery. Existing profile control
events are unchanged. See `tests/itch_trading_action_state.rs` for fragmented
SoupBinTCP admission, state transitions, unknown bytes, atomic rejections, and
day/sequence boundary coverage.

### Day-scoped Reg SHO observations

`ItchRegShoTable` retains the latest accepted `Y` observation per nonzero locate,
with an owned symbol, header, host-supplied application sequence, and typed
action. Construction allocates 65,536 slots; admission and reset allocate
nothing. `observe_payload` decodes a complete payload, `observe_message` accepts
an admitted profile event's decoded variant, and `observe` accepts a borrowed
record while validating its header and eight-byte ASCII stock field.

The [pinned specification, section 4.2.3](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
defines ASCII `0` as no price test, `1` as an intraday restriction, and `2` as
a continuing restriction. Other bytes remain `Unknown(raw)`; an unseen locate
is `None`. Neither case implies a permission decision. These observations are
separate from the directory's short-sale threshold indicator.

Ordering is per locate by application sequence, allowing interleaved messages
and exchange timestamp regression. Exact repeats are idempotent. Stale or
conflicting sequences, symbol changes, and malformed fields return typed errors
without changing any entry or the populated count. Reset before a new day or
session reuses locates. Hosts own feed continuity, directory agreement,
freshness, metadata recovery, and trading permission; observer errors do not
roll back an external profile's session. See `tests/itch_reg_sho.rs` for raw-code,
rejection/reset, buffer-reuse, and fragmented SoupBinTCP integration evidence.

### Session-wide System Event observations

`ItchSystemEventTracker` keeps one copied observation for an admitted `S`
application message. The [pinned specification, section 4.1](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
defines the six daily event codes and requires stock locate zero. Known codes
are typed; other raw bytes remain `Unknown(raw)` and replace the previous
observation without inventing a phase. An unseen session returns `None`.
Construction, observation, and reset allocate no memory.

Supply application sequences from one admitted feed domain. Ordering uses
those sequences, not exchange timestamps. Exact sequence/header/code repeats
are idempotent; stale or conflicting repeats, wrong message types, and nonzero
locates return errors without changing accepted evidence. The tracker allows
late joins and gaps containing unrelated messages. It does not validate a
complete daily phase progression or prove transport continuity.

Start/end events are observations, not automatic resets or readiness gates.
A restarted sequence requires explicit `reset`; even an `O` marker cannot
bypass sequence ordering. Hosts still coordinate book and trading-action-table
reset, freshness, metadata recovery, and publication. A System Event `C` does
not itself clear the profile's displayed orders or end its transport session.
See `tests/itch_system_event.rs` for owned observations, all raw code values,
atomic rejection, sequence boundaries, and MoldUDP64 integration.

### Market-wide circuit-breaker observations

`ItchMwcbTracker` copies decline-level (`V`) and breach-status (`W`) observations
without allocation. The [pinned specification, section 4.2.5](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
defines zero stock locates, eight implied decimal places for the three prices,
and ASCII `1`/`2`/`3` breach codes. Other raw codes remain `Unknown(raw)`; binary
bytes 1/2/3 are not silently interpreted as the ASCII codes. Raw prices are
preserved without economic validation, sorting, or floating-point conversion.

Both message kinds share one admitted application sequence domain. Exact
repeats of the latest sequence are idempotent. Older observations and repeated
sequences with different fields or kinds are rejected without mutation. Each
kind retains its own sequence and header: status may arrive before levels on
a late join, and newer levels do not clear an earlier breach observation or
prove which threshold set applied to it. Missing values are `None`, not inferred
unbreached states. Exchange timestamps do not determine admission ordering.

The tracker does not manage transport continuity, freshness, book state,
security trading actions, recovery, or permissions. Reset explicitly for a new
day/session/recovery generation. Hosts decide how metadata completeness and
observation errors affect publication. See `tests/itch_mwcb_state.rs` for
sequence/provenance invariants, atomic errors, and fragmented SoupBinTCP input.

### Day-scoped stock-locate directory

Nasdaq ITCH order messages identify an instrument with a two-byte
`stock_locate` value. That value is assigned for the feed's trading day; it is
not a durable symbol id and must not be carried into the next session without
rebuilding the mapping. The `R` Stock Directory message supplies the security
symbol and the instrument metadata needed to interpret later messages.

`ItchStockLocateDirectory` makes this boundary explicit. Its constructor
allocates a table with one slot for every possible `u16` locate value. Calling
`apply` copies one decoded `ItchStockDirectory` record into its locate slot.
Updating an already populated slot replaces the copied record and does not
grow a map or allocate on the hot path. `get` and `contains` are direct indexed
lookups; `iter` is intended for diagnostics, readiness reporting, and
snapshots, not for every decoded message. `reset` clears the day/session state
while retaining the table allocation.

The directory deliberately copies the fixed-width metadata fields. The
borrowed `ItchMessage` view is valid only while its input frame is alive,
whereas a session directory must outlive individual packet buffers. The
`ItchInstrument::stock` accessor returns the original eight-byte field,
including right-padding; `symbol` returns a borrowed view with trailing ASCII
spaces removed and still performs no allocation. This lets a profile choose
its own symbol validation or interning policy rather than forcing a string
allocation into the decoder.

`apply_message` accepts only `ItchMessage::StockDirectory` and returns a typed
`ItchDirectoryError` for every other message variant. A zero locate is rejected
because it is reserved for messages that do not identify a stock. Duplicate
directory messages are not treated as an error: the later record is the
current authoritative value for that day, which is useful when replaying a
feed that republishes metadata.

Both update paths check that `stock` contains eight bytes and `issue_sub_type`
contains two before changing the table. Modified decoded views or custom
decoders with wrong-length fields return `ItchDirectoryError::InvalidFieldLength`.
Every rejected update preserves all entries and the populated count. Valid
updates copy the fields without allocation and retain same-locate replacement
behavior; field contents remain subject to the host's validation policy.

```rust,ignore
use of_adapters::{ItchInstrument, ItchStockLocateDirectory};
use of_adapters::itch::decode_itch5;

fn accept_directory_frame(
    directory: &mut ItchStockLocateDirectory,
    payload: &[u8],
) -> Result<Option<ItchInstrument>, Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    directory.apply_message(&message)?;

    // The decoded view borrows `payload`; the copied directory entry does not.
    let locate = message.header().stock_locate;
    Ok(directory.get(locate).copied())
}

fn begin_next_trading_day(directory: &mut ItchStockLocateDirectory) {
    directory.reset();
}
```

The directory is intentionally not a complete Nasdaq venue adapter. It does
not emit `BookUpdate` or `TradePrint`, convert an ITCH symbol into `SymbolId`,
maintain order references, or decide whether a session is ready after a
snapshot. A production profile composes it with SoupBinTCP or MoldUDP64
delivery, sequence/recovery policy, an order-level state machine, and an
explicit canonical-symbol registry. This separation keeps the directory
reusable for replay and certification tooling and prevents a metadata update
from being mistaken for a market-data event.

### Fixed-capacity displayed-order state

The ITCH payload decoder produces typed messages, but decoding alone does not
reconstruct a displayed book. `ItchOrderBook` is the next stateful layer: it
owns the current state of each displayed order identified by its day-unique
order reference. It uses an open-addressed table with caller-selected,
power-of-two capacity. The table is allocated once by `new`; probing,
replacement, execution, cancellation, deletion, lookup, and reset do not
allocate or use a general-purpose map.

The capacity is a deliberate operational limit. Select it from the venue's
maximum expected live displayed-order count with headroom for a burst. When no
slot is available, `CapacityExceeded` is returned and the previous state is
left unchanged. A profile must treat that as a readiness failure or trigger a
controlled rebuild; silently evicting an order would make every subsequent
book result unverifiable.

The lifecycle rules follow the official Nasdaq specification:

| ITCH message | State transition | Result |
| --- | --- | --- |
| `A` / `F` | Insert a new displayed order. | `Added` with copied symbol, side, price, quantity, locate, and optional MPID. |
| `E` | Reduce displayed quantity at the original price. | `Executed` with match number and remaining quantity. |
| `C` | Reduce displayed quantity at an execution price. | `Executed` preserving execution price and printable flag. |
| `X` | Reduce displayed quantity because of a partial cancel. | `Canceled` with remaining quantity. |
| `D` | Remove all remaining displayed quantity. | `Deleted` with the final order state. |
| `U` | Retire the old reference and install the new reference. | `Replaced`, retaining side, symbol, and attribution. |

Execution and cancellation quantities are cumulative only through the state
transition: the table subtracts each accepted message from the current
quantity, rejects zero or excessive reductions, and removes the order exactly
when the remaining quantity reaches zero. A locate mismatch is also rejected,
so a malformed cross-symbol update cannot mutate an order that happens to
share a reference value in a corrupted input stream. Adds reject zero locate,
zero quantity, invalid side bytes, duplicate references, and malformed public
field widths.

```rust,ignore
use of_adapters::itch::{decode_itch5, ItchMessage};
use of_adapters::{ItchOrderBook, ItchOrderBookUpdate};

fn apply_itch_frame(
    book: &mut ItchOrderBook,
    payload: &[u8],
) -> Result<ItchOrderBookUpdate, Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    Ok(book.apply_message(&message)?)
}

fn inspect_order(book: &ItchOrderBook, reference: u64) {
    if let Some(order) = book.get(reference) {
        println!(
            "{} {:?} {} @ {}",
            order.order_reference_number,
            order.side(),
            order.shares,
            order.price
        );
    }
}
```

`ItchOrder` copies the fixed-width fields because a decoded message borrows a
transport buffer. Its `shares` field always means current displayed shares;
the original add quantity is intentionally not retained as a second mutable
truth. `symbol()` trims only right-padding spaces, and `attribution()` returns
an MPID only for `F` orders. `ItchOrderBookUpdate` carries the exact accepted
transition so a higher layer can update price-level aggregates, execution
statistics, audit records, or a replay checksum without rereading the table.

`P` non-cross trades, `Q` cross trades, `B` broken trades, directory messages,
and administrative messages are rejected by `apply_message`. Nasdaq documents
that non-cross trade messages do not change the displayed book and broken
trades are final execution-history corrections rather than order restoration.
Those messages belong in a separate execution/trade ledger. Keeping that
ledger separate avoids the dangerous assumption that every trade print can be
applied as a displayed-order mutation.

The order table is still not a complete venue adapter. It does not aggregate
price levels, maintain FIFO queues after a replace, join a locate to a
canonical `SymbolId`, infer trade aggressor side, or declare snapshot
readiness. Compose it with the directory, transport sequence tracker, bounded
recovery controller, and a venue-specific event projection before emitting
normalized Orderflow events.

### Bounded snapshot assembly and installation

Recovery needs a safe boundary between a provider snapshot and the incremental
stream. `ItchOrderBookSnapshot` is the reusable assembly layer for that
boundary. It accepts copied `A` and `F` add-order messages, or already-owned
`ItchOrder` values, up to a capacity selected by the caller. It rejects
executions, cancels, deletes, replacements, trades, and administrative messages
because those messages describe changes from a previous state; applying them
while assembling a snapshot would make the result depend on an unknown book.

The builder validates stock locate, side, quantity, duplicate references, and
capacity before retaining an entry. `install_into` then asks
`ItchOrderBook::install_snapshot` to validate the complete slice again against
the destination and replace the table only after the full input is known to be
valid. A rejected snapshot therefore leaves the current book available for
diagnostics or an alternative recovery action. Installation changes only
displayed-order state; it does not update the stock-locate directory, transport
sequence, session phase, or [`RecoveryController`].

```rust,ignore
use of_adapters::itch::{decode_itch5, ItchMessage};
use of_adapters::{ItchOrderBook, ItchOrderBookSnapshot};

fn install_snapshot(
    book: &mut ItchOrderBook,
    payloads: &[&[u8]],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut snapshot = ItchOrderBookSnapshot::new(book.capacity())?;
    for payload in payloads {
        let message = decode_itch5(payload)?;
        snapshot.push_message(&message)?;
    }

    // The caller must verify the provider snapshot end marker and its
    // sequence boundary before replacing the displayed book.
    snapshot.install_into(book)?;
    Ok(())
}
```

The snapshot builder reserves its configured capacity at construction, so a
caller can account for recovery memory before reading a provider response. The
builder's duplicate check is deliberately a control-plane validation step; it
does not run on the live incremental path. The order table itself retains its
preallocated open-addressed storage and performs no feed-path allocation after
construction.

Nasdaq GLIMPSE uses a terminal snapshot message to report the TotalView-ITCH
sequence represented by the snapshot. The generic builder does not decode or
request GLIMPSE, because snapshot transport and credentials are venue policy.
After consuming a provider snapshot, a host should verify its terminal marker,
install the orders, install the reported sequence into its recovery controller,
and replay only the retained contiguous incrementals before declaring the book
live. Treating these steps as separate contracts keeps the same builder useful
for retransmission services, REST snapshots, replay fixtures, and custom venue
adapters.

## Nasdaq ITCH Event Projection

The order table and the normalized Orderflow core intentionally speak different
languages. Nasdaq TotalView-ITCH describes individual displayed orders and
wire-level trade records. `of_core::RawEvent::Book`, by contrast, is a
price-level update using an owned `SymbolId`, and `TradePrint` has semantics
that can require a chosen aggressor-side policy. Treating those types as
interchangeable would make the adapter appear convenient while silently losing
information or inventing information that the feed does not contain.

The `nasdaq_itch` projection layer provides the safe intermediate contract:

1. `ItchOrderBook::apply_message_detailed` applies the same validated
   lifecycle transition as `apply_message` and returns copied `before` and
   `after` order records.
2. `ItchEventProjector` resolves the day-scoped stock locate through
   `ItchStockLocateDirectory`.
3. The projector emits one or two copied `ItchProjectedEvent` values through a
   caller callback. The callback can update a bounded price-level accumulator,
   write an audit record, feed a strategy-specific symbol registry, or apply a
   deliberate conversion into core events.
4. No event vector, symbol string, or intermediate heap object is created by
   the projector. The event values are fixed-width and `Copy`.

```mermaid
flowchart LR
    Payload[Borrowed decoded ITCH message] --> State[ItchOrderBook]
    State --> Transition[Before and after order transition]
    Directory[Day scoped locate directory] --> Projector[ItchEventProjector]
    Transition --> Projector
    Payload --> Projector
    Projector --> Callback[Caller callback]
    Callback --> Levels[Explicit price level policy]
    Callback --> Audit[Audit or replay record]
    Callback --> Core[Optional owned core event conversion]
```

### What `ItchOrderBookTransition` means

`ItchOrderBookTransition` is an immutable evidence record for one accepted
order message. `update` is the existing compact classification. `before` is
the copied order state observed before mutation, and `after` is the copied
state that remains after mutation. A terminal execution, cancellation, or
delete has `before: Some(order)` and `after: None`. A partial reduction has
both values. A replace has the old reference in `before` and the new reference
in `after`. An add has `before: None` and `after: Some(order)`.

This shape matters because a terminal delete removes the order from the table.
A caller that only reads the table after applying the message cannot discover
the deleted order's price or side and therefore cannot decrement the correct
price level. The detailed transition keeps that evidence available without
retaining a second mutable order record or allocating an event object.

```rust,ignore
use of_adapters::itch::decode_itch5;
use of_adapters::{ItchOrderBook, ItchOrderBookTransition};

fn apply_lifecycle_message(
    book: &mut ItchOrderBook,
    payload: &[u8],
) -> Result<ItchOrderBookTransition, Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    Ok(book.apply_message_detailed(&message)?)
}
```

The ordinary `apply_message` API remains unchanged. Use it when the compact
`ItchOrderBookUpdate` is sufficient. Use `apply_message_detailed` when a
downstream consumer must explain a mutation after the table has changed.

### What `ItchProjectedEvent` means

`ItchProjectedEvent` is an owned, fixed-width description of the message's
meaning at the ITCH boundary. It is not a replacement for `RawEvent`; it is a
loss-conscious venue event vocabulary that can be consumed before a caller
chooses its own symbol, price-level, and trade classification policies.

| Variant | Source | Meaning | State effect |
| --- | --- | --- | --- |
| `Book` with `Upsert` | `A`, `F`, partial `E`, `C`, or `X` | One displayed order at its current wire price and quantity | Add or replace one order-level contribution. |
| `Book` with `Delete` | Terminal `E`, `C`, `X`, `D`, or first half of `U` | One previously displayed order is no longer present | Remove one order-level contribution. |
| `Book` with `Upsert` after `U` | Second half of `U` | The replacement reference is now displayed | Add the replacement order contribution. |
| `Trade` | `P` | A non-cross execution with the feed's `B` or `S` indicator | Trade history only; it does not mutate the displayed table. |
| `CrossTrade` | `Q` | A cross print with its cross type and match number | Cross history only; it does not mutate the displayed table. |
| `BrokenTrade` | `B` | A final correction identifying a previously published match | Consumers retract history according to their policy; no book restoration occurs. |
| `Directory` | `R` | The copied instrument record after directory application | Refreshes metadata for the locate. |
| `Control` | Administrative messages | A valid message with no direct book/trade projection | Preserve for supervision, audit, or a specialized handler. |

`ItchProjectedSymbol::symbol()` returns the right-padding-trimmed byte slice
from the copied eight-byte symbol. It does not allocate a Rust `String`,
perform Unicode normalization, or claim that the display symbol is a globally
unique identity. A caller that needs `SymbolId` must own the mapping policy and
must define what happens when an instrument is renamed, reused, delisted, or
absent from the directory.

The `Trade.side` field deliberately means the ITCH buy/sell indicator. It does
not mean aggressor side. A venue adapter or strategy may derive aggressor side
using order-book context, but that derivation is a separate policy and must not
be hidden inside a codec-level projection.

### Complete projection example

The following example shows the intended sequence for an application profile.
The transport profile has already validated sequencing and decoded the
message. Directory messages are applied to the directory; order lifecycle
messages are applied to the book with detailed evidence; all valid messages
are then projected through a caller-owned callback.

```rust,ignore
use of_adapters::itch::{decode_itch5, ItchMessage};
use of_adapters::{
    ItchEventProjector, ItchOrderBook, ItchProjectedBookAction,
    ItchProjectedEvent, ItchStockLocateDirectory,
};

fn handle_itch_message(
    book: &mut ItchOrderBook,
    directory: &mut ItchStockLocateDirectory,
    payload: &[u8],
    sequence: u64,
    receive_time_ns: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    if let ItchMessage::StockDirectory(directory_message) = &message {
        directory.apply(directory_message)?;
    }

    let transition = match message {
        ItchMessage::AddOrder(_)
        | ItchMessage::AddOrderWithMpid(_)
        | ItchMessage::OrderExecuted(_)
        | ItchMessage::OrderExecutedWithPrice(_)
        | ItchMessage::OrderCancel(_)
        | ItchMessage::OrderDelete(_)
        | ItchMessage::OrderReplace(_) => Some(book.apply_message_detailed(&message)?),
        _ => None,
    };

    ItchEventProjector::new().project_message(
        &message,
        transition.as_ref(),
        directory,
        sequence,
        receive_time_ns,
        |event| match event {
            ItchProjectedEvent::Book {
                symbol,
                action: ItchProjectedBookAction::Upsert,
                price,
                size,
                ..
            } => update_price_level(symbol.symbol(), price, size),
            ItchProjectedEvent::Book {
                symbol,
                action: ItchProjectedBookAction::Delete,
                price,
                ..
            } => remove_order_contribution(symbol.symbol(), price),
            ItchProjectedEvent::Trade { .. }
            | ItchProjectedEvent::CrossTrade { .. }
            | ItchProjectedEvent::BrokenTrade { .. }
            | ItchProjectedEvent::Directory { .. }
            | ItchProjectedEvent::Control { .. } => record_non_book_event(event),
        },
    )?;
    Ok(())
}

# fn update_price_level(_symbol: &[u8], _price: i64, _size: i64) {}
# fn remove_order_contribution(_symbol: &[u8], _price: i64) {}
# fn record_non_book_event(_event: ItchProjectedEvent) {}
```

The example uses an `Option<ItchOrderBookTransition>` because the projector
requires evidence for order messages and does not need it for trade or control
messages. In a hot loop, construct one `ItchEventProjector` outside the loop;
it is zero-sized, so construction itself has no state or allocation cost. The
caller should also keep its price-level aggregate bounded and preallocated.

### Failure and readiness rules

`ItchProjectionError::MissingInstrument` means that a stock-locate-dependent
message arrived without an accepted directory mapping. This is a readiness
failure, not a reason to invent a symbol from the payload. The host should
stop normalized output and recover a coherent directory or snapshot according
to its venue policy.

`MissingOrderTransition` means that an order lifecycle message was passed to
the projector without the result of `apply_message_detailed`. The projector
does not inspect or mutate the order table itself, which keeps ownership and
failure ordering explicit.

`InvalidSide` protects the event contract if a caller constructs an `ItchOrder`
manually or if future venue extensions carry an unsupported side byte. The
payload decoder remains responsible for message-shape validation; the
projector remains responsible for semantic conversion at its boundary.

This layer therefore provides a reusable, low-latency projection point without
pretending that every exchange's wire model is already the same as Orderflow's
normalized model. A Nasdaq adapter can add a canonical-symbol registry and a
price-level policy later while preserving this exact wire evidence for replay,
certification, and audit.

## Composed Nasdaq ITCH over SoupBinTCP Profile

`NasdaqItchSoupBinTcpProfile` is the first composed venue profile in this
feature family. It connects the existing protocol layers at the point where a
real Nasdaq TotalView-ITCH stream needs them together:

1. `SoupBinTcpFramer` reassembles TCP bytes into borrowed SoupBinTCP packets.
2. `SoupBinTcpSession` validates the login lifecycle and assigns the implicit
   application sequence to each accepted `S` packet.
3. `decode_itch5` validates the complete higher-level payload and returns a
   borrowed typed `ItchMessage`.
4. `ItchStockLocateDirectory` maintains day-scoped `R` instrument metadata.
5. `ItchOrderBook` applies displayed-order lifecycle messages without growing
   or allocating on the message path.

The profile deliberately stops before I/O. It does not open a TCP socket,
perform TLS handshakes, store credentials, schedule reconnects, own framer
storage, or decide how a host maps an ITCH symbol to `SymbolId`. Those are
deployment and application policies. Keeping them outside the profile means
the same state machine can consume a live socket, a captured byte stream, a
deterministic replay fixture, or a certification harness.

```mermaid
flowchart LR
    Bytes[Caller-owned TCP or replay bytes] --> Framer[SoupBinTcpFramer]
    Framer --> Packet[Borrowed SoupBinTCP packet]
    Packet --> Profile[NasdaqItchSoupBinTcpProfile]
    Profile --> Session[SoupBinTCP session and sequence]
    Profile --> Codec[Borrowed ITCH 5 decoder]
    Codec --> Directory[Stock-locate directory]
    Codec --> Orders[Displayed-order state]
    Profile --> Event[Typed profile event]
    Event --> Projection[Venue event projection]
    Projection --> Core[Normalized Orderflow events]
```

### Construction and ownership

`NasdaqItchSoupBinTcpProfile::new(order_capacity)` allocates the fixed
stock-locate directory and the configured displayed-order table once. The
`order_capacity` value must satisfy the same power-of-two and minimum-capacity
rules as `ItchOrderBook::new`. A profile sized too small for the venue's live
displayed-order population returns `CapacityExceeded`; it never evicts an
unrelated order to keep going.

The profile exposes read-only `session()`, `directory()`, and `order_book()`
views. These accessors make supervision, diagnostics, and downstream
projection possible without exposing mutable internals. Mutable state changes
are intentionally concentrated in `begin_login`, `on_server_packet`,
`install_order_book_snapshot`, `reset_market_state`, and `disconnect`, which
makes the lifecycle auditable in code review and in a replay test. Snapshot
installation replaces displayed orders only; the host still coordinates the
provider sequence boundary and any retained incremental replay.

The profile owns state, not resources. The caller owns:

| Resource or policy | Why the caller owns it |
| --- | --- |
| TCP socket or replay reader | Different applications use different I/O runtimes and file sources. |
| TLS configuration and certificate validation | Credentials and trust policy are deployment-specific. |
| SoupBinTCP framer scratch storage | The caller chooses memory placement, size, and pooling strategy. |
| Login credential material | The profile must not retain or log secrets. |
| Reconnect and backoff policy | Operators may require venue-specific limits and circuit breakers. |
| Symbol registry and normalized event projection | ITCH stock names are not automatically `SymbolId` values. |
| Snapshot/recovery orchestration | A live feed may require a separate snapshot source or controlled restart. |

### Lifecycle methods

`begin_login()` records that the host has sent a login request. It does not
encode or transmit credentials. The host can use
`SoupBinTcpLoginRequest::encode` with its own caller-provided output buffer,
then call `begin_login()` only after the request has been accepted by the
transport layer.

`on_server_packet(packet)` accepts one borrowed packet returned by
`SoupBinTcpFramer::next_packet`. The result is an `ItchSoupBinTcpEvent`:

| Event | Meaning and host action |
| --- | --- |
| `Debug` | Diagnostic bytes were received. Record or ignore them according to the host logging policy. |
| `LoginAccepted` | The session is active and `next_sequence` is the sequence expected for the next `S` packet. Start normal application processing. |
| `LoginRejected` | The server rejected login. Inspect the typed reason, close the connection, and apply operator-approved retry policy. |
| `SequencedMessage` | One complete ITCH message was validated and assigned a sequence. Inspect `message`, `directory_updated`, and `order_update`. |
| `ServerHeartbeat` | Liveness packet with no application data. Refresh transport liveness only. |
| `EndOfSession` | The server ended the session. The profile clears day-specific directory and displayed-order state. |

The `SequencedMessage` event borrows the framer's packet storage. Consume or
copy the information required by a downstream projection before mutating the
framer or reusing its scratch buffer. The profile event itself is `Copy`, but
the underlying message and byte fields remain borrowed views, so copying the
event does not copy the wire payload.

The `directory_updated` flag is true only for an accepted `R` Stock Directory
message. The `order_update` field is `Some` for accepted `A`, `F`, `E`, `C`,
`X`, `D`, and `U` transitions. It is `None` for valid messages that do not
mutate displayed-order state, including trades and administrative messages.
The original typed `message` is always available, so a venue projection can
maintain a trade or execution-history ledger without pretending that every
trade is an order-book operation.

### Sequence safety and failure handling

For a sequenced packet, the profile decodes ITCH before passing the packet to
the SoupBinTCP session. A truncated or unknown ITCH message therefore returns
`ItchSoupBinTcpProfileError::ItchDecode` while the session's next sequence is
unchanged. The host can discard the malformed packet, close the connection,
and request a fresh session without having silently skipped a sequence.

After the payload is decoded, directory and order-book application can still
fail. Those errors are represented by `Directory` and `OrderBook` variants.
The SoupBinTCP session has already admitted the packet at that point, so the
profile cannot roll back the protocol sequence or partially applied state.
Treat these errors as a readiness failure: stop normalized emission, retain
the error for audit, and reset or discard the profile according to the venue's
recovery procedure. Continuing as if the message was accepted would make the
displayed book unverifiable.

### Direct projected callback

`on_server_packet_projected(packet, ts_recv_ns, callback)` is the additive
convenience path for hosts that want wire-semantic events directly from the
composed profile. It follows the same session admission and decode ordering as
`on_server_packet`, but applies order messages with
`ItchOrderBook::apply_message_detailed` and invokes `ItchEventProjector` with
the resulting transition. The existing `on_server_packet` method and
`ItchSoupBinTcpEvent` shape remain unchanged.

The callback receives copied `ItchProjectedEvent` values. It is not invoked for
login responses, debug packets, heartbeats, rejected packets, or end markers.
For an accepted ITCH message it runs after the profile has admitted the
message and applied the relevant directory or order transition. The receive
timestamp is an argument rather than an internal clock read, which keeps
replay deterministic and makes latency measurement a host policy.

The projected method checks that an order, trade, or cross message has a
directory mapping before session admission. A missing mapping returns
`ItchSoupBinTcpProfileError::Projection` and does not consume the SoupBinTCP
sequence. Projection errors are deliberately typed so a host can stop
normalized output and invoke its snapshot or reconnect policy rather than
silently dropping an event.

```rust,ignore
use of_adapters::{
    ItchProjectedEvent, ItchSoupBinTcpEvent, NasdaqItchSoupBinTcpProfile,
};

fn handle_packet(
    profile: &mut NasdaqItchSoupBinTcpProfile,
    packet: of_adapters::SoupBinTcpPacket<'_>,
    receive_time_ns: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let result = profile.on_server_packet_projected(
        packet,
        receive_time_ns,
        |event| match event {
            ItchProjectedEvent::Book { .. } => update_order_level(event),
            ItchProjectedEvent::Trade { .. }
            | ItchProjectedEvent::CrossTrade { .. }
            | ItchProjectedEvent::BrokenTrade { .. }
            | ItchProjectedEvent::Directory { .. }
            | ItchProjectedEvent::Control { .. } => record_event(event),
        },
    )?;
    if matches!(result, ItchSoupBinTcpEvent::EndOfSession) {
        mark_feed_closed();
    }
    Ok(())
}

# fn update_order_level(_event: ItchProjectedEvent) {}
# fn record_event(_event: ItchProjectedEvent) {}
# fn mark_feed_closed() {}
```

`reset_market_state()` retains the connected SoupBinTCP session while clearing
the directory and displayed-order table. Use it only when a higher-level
snapshot or venue recovery procedure will repopulate state. `disconnect()`
returns the session to `Disconnected` and clears both day-specific state
stores, which is the appropriate boundary for a new login or trading day.

### Complete host-side composition

The following example shows the intended ownership and call order. It uses a
caller-owned framer and does not assume a particular socket library. A real
host supplies the bytes from its bounded read loop, validates TLS before the
profile is used, and sends a login request using its own credential policy.

```rust,ignore
use of_adapters::soupbintcp::SoupBinTcpFramer;
use of_adapters::{ItchSoupBinTcpEvent, NasdaqItchSoupBinTcpProfile};

fn consume_server_bytes(
    profile: &mut NasdaqItchSoupBinTcpProfile,
    framer: &mut SoupBinTcpFramer<'_>,
    bytes: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    framer.push(bytes)?;

    while let Some(packet) = framer.next_packet()? {
        let event = profile.on_server_packet(packet)?;
        match event {
            ItchSoupBinTcpEvent::LoginAccepted { next_sequence, .. } => {
                println!("ITCH session active at sequence {next_sequence}");
            }
            ItchSoupBinTcpEvent::SequencedMessage {
                sequence,
                message,
                directory_updated,
                order_update,
            } => {
                if directory_updated {
                    // Update the host's canonical-symbol registry from the
                    // profile directory before emitting normalized events.
                }
                if let Some(update) = order_update {
                    // Project the accepted displayed-order transition into
                    // the application's price-level or audit model.
                    let _ = update;
                }
                println!("accepted ITCH {:?} at {sequence}", message.message_type());
            }
            ItchSoupBinTcpEvent::Debug { payload } => {
                eprintln!("SoupBinTCP debug: {payload:?}");
            }
            ItchSoupBinTcpEvent::LoginRejected { reason } => {
                eprintln!("ITCH login rejected: {reason:?}");
            }
            ItchSoupBinTcpEvent::ServerHeartbeat => {}
            ItchSoupBinTcpEvent::EndOfSession => {
                eprintln!("ITCH session ended; market state was cleared");
            }
        }
        // `event` borrows the framer storage. It must be fully consumed before
        // the next call to `next_packet` or `push`.
    }

    Ok(())
}

fn build_profile() -> Result<NasdaqItchSoupBinTcpProfile, Box<dyn std::error::Error>> {
    let mut profile = NasdaqItchSoupBinTcpProfile::new(1 << 20)?;
    profile.begin_login()?;
    Ok(profile)
}
```

The example intentionally does not convert a decoded ITCH message directly
into a `BookUpdate`. A production adapter must first decide how to map the
day-scoped stock name and price scale to the Orderflow domain, how to handle
trade and broken-trade history, and how to declare readiness after recovery.
Those decisions belong in a separate venue projection so this profile remains
usable for raw replay, certification, and applications that need order-level
state rather than normalized depth events.

## Canonical Timestamp and Fixed-Point Normalization

Protocol specifications frequently encode the same concepts with different
wire representations. Nasdaq TotalView-ITCH 5.0 represents timestamps as
nanoseconds since midnight and prices as integer fields with an associated
decimal precision. FIX timestamp precision can be negotiated beyond the
traditional millisecond form. A profile must preserve the exact wire value
while converting it to Orderflow's existing `u64` nanosecond timestamps and
`i64` integer price/size values.

[`TimestampUnit`] provides checked conversions for whole seconds,
milliseconds, microseconds, and nanoseconds. `to_nanoseconds` multiplies with
overflow checking. `from_nanoseconds` requires exact divisibility and returns
`TimestampConversionError::PrecisionLoss` instead of silently truncating a
subunit timestamp. `combine_timestamp_parts` handles feeds that split a
timestamp into whole seconds plus a nanosecond fraction, rejecting a fraction
greater than one second and rejecting `u64` overflow.

These helpers do not read a clock, apply a timezone, interpret a trading date,
or convert between calendar epochs. A venue profile remains responsible for
the epoch or session date. This narrow contract matters for replay: the same
wire value always produces the same canonical value regardless of host clock
or locale.

```rust
use of_adapters::{
    combine_timestamp_parts, TimestampUnit,
};

let event_timestamp = TimestampUnit::Milliseconds.to_nanoseconds(1_700_000_000_123)?;
assert_eq!(event_timestamp, 1_700_000_000_123_000_000);

let itch_timestamp = combine_timestamp_parts(34_200, 125_000_000)?;
assert_eq!(itch_timestamp, 34_200_125_000_000);
# Ok::<(), Box<dyn std::error::Error>>(())
```

[`FixedPointScale`] expresses a decimal precision from zero through 18 places.
[`parse_fixed_point`] accepts an ASCII decimal byte slice and returns the
exact scaled integer. It permits an optional sign, a decimal point, and fewer
fractional digits than the configured precision; missing digits are padded
with zero. Extra fractional digits are accepted only when they are trailing
zeroes, so a wire field can carry a wider exact representation without
introducing rounding. It rejects exponent notation, whitespace, invalid
characters, multiple decimal points, non-zero excess fractional digits, and
values outside `i64`. It never rounds and never allocates. This is appropriate for prices and
quantities where a rounded value can move an order across a tick or quantity
boundary.

[`format_fixed_point`] performs the inverse operation into caller-owned
storage. It writes exactly the configured number of fractional digits and
returns the byte length without writing a terminator. A short output buffer
returns `FixedPointError::BufferTooSmall` with the exact required length.

```rust
use of_adapters::{format_fixed_point, parse_fixed_point, FixedPointScale};

let scale = FixedPointScale::new(4)?;
let price = parse_fixed_point(b"65000.5000", scale)?;
assert_eq!(price, 650_005_000);

let mut wire_value = [0_u8; 16];
let length = format_fixed_point(price, scale, &mut wire_value)?;
assert_eq!(&wire_value[..length], b"65000.5000");
# Ok::<(), Box<dyn std::error::Error>>(())
```

The built-in Binance profile uses these helpers for its configured price and
quantity precisions, so malformed or overflowing decimal input is rejected by
the same strict parser available to custom profiles. The shared functions are
transport-neutral and can also be used by ITCH, SBE, REST, or WebSocket
decoders. See the [Nasdaq TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
and the [FIX timestamp type definitions](https://www.fixtrading.org/online-specification/introduction/)
for the wire-format distinctions that profiles must preserve.

## Explicit Sequence Domains

Market-data feeds do not all sequence the same thing. A sequence may belong to
a UDP packet, a decoded application message, a channel, a partition, or one
instrument. [`SequenceDomain`] records that distinction so a profile does not
pretend that every provider has one global counter.

[`SequenceTracker`] accepts only the first value and the next contiguous value.
It does not advance on a gap, duplicate, or older out-of-order value. This is
important for order-book correctness: a caller can stop applying incrementals,
recover the missing range, and retry the boundary value after the recovery
barrier. `SequenceObservation::Gap` and `Exhausted` require recovery; a
duplicate can normally be dropped; an older out-of-order value must be handled
according to the venue's duplicate/reordering policy.

```rust
use of_adapters::{SequenceDomain, SequenceObservation, SequenceTracker};

let mut tracker = SequenceTracker::new(SequenceDomain::Channel);
assert!(matches!(
    tracker.observe(100),
    SequenceObservation::First { received: 100 }
));
assert!(matches!(
    tracker.observe(101),
    SequenceObservation::Next { received: 101 }
));
assert!(matches!(
    tracker.observe(103),
    SequenceObservation::Gap {
        expected: 102,
        received: 103
    }
));
assert_eq!(tracker.last(), Some(101));
```

These types are deliberately independent of `MarketDataAdapter`, sockets,
Tokio, JSON, and persistence. They can be used by a synchronous poll adapter,
an externally managed async transport, a replay tool, or a future ITCH/SBE
profile. They do not make a gap safe by themselves; the profile still owns the
venue-specific retransmission, snapshot, or fail-closed recovery action.

## Snapshot and Incremental Recovery

Many order-book feeds do not become trustworthy merely because a socket is
connected. The consumer first needs an authoritative snapshot, then a
contiguous sequence of incremental updates that starts immediately after the
snapshot boundary. A missing packet, a reconnect without a fresh book, or an
incremental received before the snapshot can otherwise produce a book that
looks valid while representing a state the venue never published.

[`RecoveryController`] provides the control-plane state machine for this
barrier. It is intentionally separate from transport and payload storage. The
controller records the sequence domain, the last accepted sequence, the
number of incrementals awaiting replay, and a configured maximum. The adapter
or runtime retains the associated decoded messages in its own bounded storage.
This keeps the shared primitive allocation-free and lets each venue choose the
right payload representation, such as a fixed slot array, an arena owned by a
session, or a replay file offset.

The states have operational meaning:

| State | Meaning | Accepted work |
| --- | --- | --- |
| `AwaitingSnapshot` | No trusted book boundary is installed. | Buffer incrementals or install a verified snapshot. |
| `Live` | The last accepted sequence is a contiguous book boundary. | Apply contiguous updates; classify duplicates, older values, and gaps. |
| `GapDetected` | An update skipped the next expected sequence. | Request a snapshot and retain bounded input. |
| `Replaying` | A snapshot is installed and retained incrementals are being reapplied. | Apply only contiguous replay input, then complete replay. |
| `Failed` | The configured buffer was exceeded or the sequence domain exhausted. | Reset explicitly before accepting new input. |

The normal flow is `AwaitingSnapshot -> Replaying -> Live`. A live gap moves
to `GapDetected`; the adapter requests a snapshot, transitions to
`AwaitingSnapshot`, installs the verified snapshot, replays retained
incrementals, and calls `complete_replay` only when the retained count reaches
zero. A full buffer fails closed. It does not silently discard the oldest
update, because doing that would make the resulting book unknowable.

```rust
use of_adapters::{
    RecoveryController, RecoveryDecision, RecoveryState, SequenceDomain,
    SequenceObservation,
};

let mut recovery = RecoveryController::new(SequenceDomain::Channel, 1024)?;

// Messages received before the first snapshot are retained by the caller.
let first = recovery.observe_incremental(101)?;
assert!(matches!(
    first,
    RecoveryDecision::Buffered {
        sequence: 101,
        buffered: 1
    }
));

// The venue's snapshot says that sequence 100 is already represented.
recovery.install_snapshot(100)?;
assert_eq!(recovery.state(), RecoveryState::Replaying);

// The caller now decodes and replays its retained message for sequence 101.
assert!(matches!(
    recovery.observe_incremental(101)?,
    RecoveryDecision::Applied(SequenceObservation::Next { received: 101 })
));
recovery.complete_replay()?;
assert_eq!(recovery.state(), RecoveryState::Live);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`observe_incremental` never stores the payload and never advances past a gap,
duplicate, older value, or exhausted sequence. `Buffered` and `Gap` decisions
tell the caller which sequence must be retained. While `Replaying`, a
contiguous observation decrements the controller's pending count; therefore
the caller must feed retained messages in sequence and must not call
`complete_replay` while any retained message remains. `Duplicate` and
`OutOfOrder` are reported without triggering a snapshot by default because
they do not prove that a sequence range is missing. A venue profile may still
escalate them according to its own contract.

`mark_live` is an explicit escape hatch for feeds whose initial stream is
already an authoritative boundary and does not provide a separate snapshot.
It must not be used to bypass a detected gap. `reset` returns a failed or
completed controller to the initial snapshot barrier. All transitions return a
typed [`RecoveryError`] when the caller attempts an operation that is unsafe
for the current state, making accidental readiness promotion visible in tests
and operational logs.

### Atomic ITCH order-book recovery composition

[`ItchOrderBookRecovery`] is the convenience composition layer for a host that
needs one Nasdaq displayed-order book and one sequence-recovery boundary to
move together. It owns the existing [`RecoveryController`] and
[`ItchOrderBook`], but it does not replace either contract. The controller
still owns readiness and sequence classification; the order table still owns
validation and order-lifecycle state. The coordinator only defines when those
two pieces are allowed to commit together.

This is important because sequence admission alone is not proof that a book
transition succeeded. A syntactically valid `X`, `D`, or `U` message may still
refer to a missing order, use a mismatched stock locate, exceed the displayed
quantity, or conflict with an active replacement reference. If the sequence
cursor advanced before that validation completed, the caller could no longer
replay the rejected update at the same boundary. `observe_message` therefore
uses a copied recovery controller as a candidate: it admits the sequence,
attempts the order-book transition, and stores the candidate only after the
transition succeeds. A book error leaves the cursor and book unchanged.

Valid ITCH messages that do not change displayed-order state, such as `P`, `Q`,
`B`, directory, and administrative messages, are still part of the feed's
sequence domain. They return `Applied { transition: None }`, so the sequence
advances without incorrectly mutating the displayed-order table. Book-changing
messages return `Applied { transition: Some(...) }` with the copied
before/after evidence from [`ItchOrderBook::apply_message_detailed`]. Duplicate,
out-of-order, gap, and buffered results are returned without applying the
message, and the caller remains responsible for retaining payloads associated
with `Buffered` and `Gap` decisions.

Snapshot installation follows the same atomic boundary. The coordinator first
checks that the recovery state permits a snapshot at `last_sequence`, then asks
the order table to validate the complete order slice before replacing its
contents. If either check fails, the prior recovery state and prior book remain
available. The caller must verify the provider's snapshot completeness and
terminal marker, such as GLIMPSE's `G` boundary, before calling this method.
The coordinator does not request GLIMPSE, open SoupBinTCP or MoldUDP64
transports, store credentials, retain a replay queue, or choose a TLS policy.
Those responsibilities stay with the adapter host so users can supply their
own session, certificate, snapshot service, and bounded payload storage.

A snapshot may already cover some retained incrementals. During replay, call
`discard_replayed(sequence)` for each retained entry at or below the accepted
boundary instead of applying its book action again. The same rule accounts for
duplicate entries after an earlier replay update was applied. Each successful
discard reduces the pending count by one without changing the book, sequence,
or readiness state. Entries newer than the boundary must still be decoded and
applied through `observe_message`; an attempted discard returns
`UncoveredReplaySequence` and leaves all state unchanged. `complete_replay`
still gates readiness until every retained entry is applied or discarded.

The host must release exactly one not-yet-accounted retained entry after each
successful discard. The coordinator checks coverage and count; it does not own
payloads or verify their identity. See `tests/itch_replay_discard.rs` for startup
and post-gap snapshot overlap, replay duplicates, invalid transitions, and
maximum-sequence boundary tests. This helper does not add a recovery queue,
snapshot service, or live-feed certification.

### Owned bounded ITCH recovery payloads

[`ItchBufferedOrderBookRecovery`] pairs one coordinator with preallocated
message descriptors and a packed payload byte buffer. It copies raw ITCH
messages and sequence numbers only when admission requires `Buffered` or `Gap`.
Count and payload-byte budgets are independent; byte limits exclude descriptor
and order-table memory. Live accepted, duplicate, and older messages do not
consume recovery storage. Receive buffers may be reused after admission.

Install a sealed `ItchGlimpseOrderSnapshot`, then call `replay_next` until it
returns `None`. Covered entries are discarded; newer entries must be exactly
contiguous before reaching the book. A successful application or discard
releases exactly one entry and decrements its pending count. Decode, book,
snapshot, and replay-gap errors leave the queue and accepted state unchanged.
Failed fronts remain available through `front()` for diagnosis. Input admission
is paused during replay; drain before reading additional transport data.

Count or byte overflow preserves existing payloads, book, sequence, and pending
count but deliberately changes readiness to `Failed`. Stop that capture and
reset before retrying with a fresh snapshot/stream generation. Reset clears both
book and queue while keeping allocations. Successful drains also reclaim the
reservations for the next recovery cycle. Call `complete_replay` explicitly to
open readiness after all retained entries are accounted for.

The wrapper exposes only an immutable coordinator reference, preventing a host
from accidentally advancing pending counts independently of owned payloads.
It does not sort packets, repair missing messages, manage credentials or
transport, schedule deadline checks, or certify snapshot provenance. See
`tests/itch_buffered_recovery.rs` for the gap-to-live workflow, duplicate handling,
independent capacity failures, replay retry, and reset/reuse scenarios.

### Recovery deadlines

`RecoveryDeadline` is an immutable monotonic start plus a positive duration
budget. Hosts supply `Instant` samples explicitly; checks do not sleep,
allocate, or extend the budget on traffic, snapshots, or replay progress.
Expiry includes the exact duration boundary. A sample before the start is a
typed clock error, and even `Duration::MAX` needs no absolute end-time addition.

For owned ITCH recovery, call `check_recovery_deadline(&deadline, now)` during
`AwaitingSnapshot`, `GapDetected`, and `Replaying`. Expiry preserves the book,
sequence, payload queue, and pending count but closes readiness as `Failed`.
Invalid clock samples leave all state unchanged. Checks in `Live` do nothing;
checks in `Failed` return `RecoveryAlreadyFailed` and cannot restart recovery.
Reset after failure and use a fresh deadline for the new attempt. A later gap
after successful recovery also needs its own new deadline.

This is explicit enforcement, with no timer task or automatic checks inside
admission or replay. Use one unchanged deadline throughout an attempt, check
regularly even while idle, and check immediately before `complete_replay`.
Otherwise a stalled host loop cannot detect expiry or prevent late completion.
Host transport cancellation, retry budgets, and publication policy remain
separate. See `tests/recovery_deadline.rs` for injected-time coverage without
sleeps and for timeout diagnostics across snapshot collection and replay.

```rust,ignore
use of_adapters::itch::{
    ItchAddOrder, ItchHeader, ItchMessage, ItchMessageType,
};
use of_adapters::{
    ItchOrderBookRecovery, ItchOrderBookRecoveryDecision, RecoveryState,
    SequenceDomain,
};

fn apply_recovered_itch_message(
    recovery: &mut ItchOrderBookRecovery,
    sequence: u64,
    message: &ItchMessage<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    match recovery.observe_message(sequence, message)? {
        ItchOrderBookRecoveryDecision::Applied { transition, .. } => {
            if let Some(transition) = transition {
                // Feed `transition` to a price-level projector or audit sink.
                let _ = transition;
            }
        }
        ItchOrderBookRecoveryDecision::Buffered { sequence, buffered }
        | ItchOrderBookRecoveryDecision::Gap {
            received: sequence,
            buffered,
            ..
        } => {
            // Retain the payload in a caller-owned bounded queue. The
            // coordinator intentionally stores only the count and boundary.
            let _ = (sequence, buffered);
        }
        ItchOrderBookRecoveryDecision::Duplicate { .. }
        | ItchOrderBookRecoveryDecision::OutOfOrder { .. }
        | ItchOrderBookRecoveryDecision::Exhausted { .. } => {}
    }
    Ok(())
}

fn recover_one_book() -> Result<(), Box<dyn std::error::Error>> {
    let mut recovery = ItchOrderBookRecovery::new(SequenceDomain::Channel, 1 << 16, 4096)?;

    // A provider-specific snapshot reader validates its terminal marker and
    // converts complete A/F records into owned ItchOrder values.
    recovery.install_snapshot(10_000, &[])?;
    assert_eq!(recovery.state(), RecoveryState::Replaying);

    let message = ItchMessage::AddOrder(ItchAddOrder {
        header: ItchHeader {
            message_type: ItchMessageType::AddOrder,
            stock_locate: 1,
            tracking_number: 7,
            timestamp_ns: 123,
        },
        order_reference_number: 42,
        buy_sell_indicator: b'B',
        shares: 100,
        stock: b"AAPL    ",
        price: 100_000,
    });
    apply_recovered_itch_message(&mut recovery, 10_001, &message)?;
    recovery.complete_replay()?;
    assert_eq!(recovery.state(), RecoveryState::Live);
    Ok(())
}
```

The live message path performs no allocation in the coordinator. The copied
controller is a small value, the order table is preallocated, and the returned
transition contains fixed-width copied fields. Snapshot assembly may allocate
in its explicitly bounded [`ItchOrderBookSnapshot`] builder, but the caller
can account for that control-plane memory separately from live processing.
This design is suitable for synchronous polling, an externally managed async
transport, deterministic replay, or a custom venue adapter without forcing a
Tokio dependency into `of_adapters`.

## Incremental Length-Prefixed Framing

[`LengthPrefixedFramer`] handles a common stream boundary without pretending
that all binary protocols have the same message layout. It expects a fixed
1-, 2-, 4-, or 8-byte integer prefix whose value is the payload length. The
byte order is explicit and the maximum payload length is required at
construction time. A profile that counts total frame bytes, uses a sentinel,
or has a more complex session envelope should implement that rule separately
or translate it into a bounded payload before invoking this framer.

The framer borrows a caller-owned scratch slice. `push` copies an input chunk
into available capacity and either accepts the complete chunk or returns
`FramingError::BufferFull` without changing the buffer. `next_frame` returns
`None` when the prefix or payload is incomplete, and returns a
[`LengthPrefixedFrame`] when a complete payload is present. The payload remains
borrowed from scratch storage, so the caller must finish decoding it before
calling `push`, `reset`, or another mutating method. The framer does not
allocate per frame and never silently truncates input.

```rust
use of_adapters::{BinaryByteOrder, LengthPrefixedFramer};

let mut scratch = [0_u8; 32];
let mut framer = LengthPrefixedFramer::new(
    &mut scratch,
    2,
    BinaryByteOrder::BigEndian,
    30,
)?;

framer.push(&[0, 3, b'E'])?;
assert!(framer.next_frame()?.is_none());
framer.push(b"SM")?;
let frame = framer.next_frame()?.expect("complete frame");
assert_eq!(frame.payload(), b"ESM");
# Ok::<(), Box<dyn std::error::Error>>(())
```

The error contract is intentionally fail-closed:

| Error | Meaning | Recommended action |
| --- | --- | --- |
| `InvalidPrefixWidth` | The protocol configuration is unsupported | Reject configuration before connecting |
| `ZeroCapacity` | No scratch storage was supplied | Allocate a bounded buffer or fail startup |
| `MaxFrameTooLarge` | The configured limit cannot fit in scratch storage | Increase bounded capacity or reduce the profile limit |
| `LengthOverflow` | The wire length cannot fit in `usize` | Reject the frame and mark the source malformed |
| `FrameTooLarge` | The complete prefix exceeds the profile limit | Reject the frame and recover according to the venue policy |
| `BufferFull` | A caller chunk would exceed bounded storage | Process a frame, use smaller reads, or reset the session |

`LengthPrefixedFrame` exposes only `payload()`, `len()`, and `is_empty()`.
It does not retain a copy of the prefix, infer a message type, or parse fields.
That keeps framing reusable for SoupBinTCP-like envelopes, provider sessions,
and future binary profiles while leaving codec and session policy explicit.

## SoupBinTCP 3.0 Profile

The optional `soupbintcp` feature implements the envelope and session rules
from the official [SoupBinTCP Version 3.00 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/soupbintcp.pdf).
SoupBinTCP is a point-to-point protocol over TCP. It is not an ITCH codec and
it is not a socket client: its job is to turn an arbitrarily fragmented TCP
byte stream into bounded logical packets and to expose the login, heartbeat,
session-end, and implicit sequence semantics to a host transport.

Enable it explicitly in the consumer's `Cargo.toml`:

```toml
of_adapters = { version = "0.5", features = ["soupbintcp"] }
```

The `nasdaq_itch` feature enables both `soupbintcp` and `moldupd64` as
dependencies, but the modules remain independently usable. A host that
already owns another higher-level codec can select only `soupbintcp`.

```mermaid
flowchart LR
    Read[TCP read chunks] --> Framer[SoupBinTcpFramer]
    Framer --> Packet[Borrowed SoupBinTcpPacket]
    Packet --> Session[SoupBinTcpSession]
    Session --> Message[Sequenced higher-level payload]
    Message --> Itch[Nasdaq ITCH 5 codec]
    Itch --> Normalize[Venue mapping and normalization]
```

The wire layout is deliberately small:

| Bytes | Meaning |
| ---: | --- |
| 2 | Big-endian length of the packet type plus payload |
| 1 | Packet type byte |
| variable | Opaque higher-level payload |

The two-byte field counts the type byte. Consequently, a zero-length
higher-level payload still has a wire body length of one, while a body length
of zero is malformed because it contains no packet type. The specification
does not define a maximum payload, but the implementation requires the host
to choose a maximum before connecting. The bound prevents a peer from turning
one encoded length into an unbounded allocation and makes the required TCP
scratch memory part of deployment configuration.

### `SoupBinTcpPacketType`

`SoupBinTcpPacketType` maps the standard one-byte packet identifiers. The
`Unknown(u8)` variant preserves an extension or future packet type instead of
silently dropping it. The `is_server_packet` and `is_client_packet` methods
describe the normal direction only; generic encoding remains available for
test harnesses and protocol gateways that need to construct either direction.

| Variant | Wire byte | Meaning |
| --- | --- | --- |
| `Debug` | `+` | Human-readable diagnostic text; application code may ignore it |
| `LoginAccepted` | `A` | Server accepted credentials and selected a session |
| `LoginRejected` | `J` | Server rejected credentials or requested session |
| `SequencedData` | `S` | One higher-level message in the server stream |
| `ServerHeartbeat` | `H` | Server liveness packet with no payload |
| `EndOfSession` | `Z` | Current server session is complete |
| `LoginRequest` | `L` | Client credentials and sequence request |
| `UnsequencedData` | `U` | Client higher-level message without delivery guarantee |
| `ClientHeartbeat` | `R` | Client liveness packet with no payload |
| `LogoutRequest` | `O` | Client request to close the connection |
| `Unknown(byte)` | any other byte | Extension retained for explicit policy handling |

### `SoupBinTcpFramer<'a>` and `SoupBinTcpPacket<'a>`

`SoupBinTcpFramer` wraps the shared big-endian length-prefix machinery with
SoupBinTCP's type-byte rule. It borrows caller-owned scratch storage. `push`
copies one complete bounded read chunk into that storage; `next_packet` returns
`None` for an incomplete prefix or payload and a `SoupBinTcpPacket` for one
complete logical packet. No per-packet heap allocation occurs. A caller must
finish using the packet before calling another mutating framer method because
the payload is borrowed from scratch storage.

| Method | Meaning |
| --- | --- |
| `SoupBinTcpFramer::new(storage, max_payload_len)` | Validates bounded scratch and wire limits |
| `max_payload_len()` | Returns the configured higher-level payload bound |
| `buffered_len()` | Returns bytes retained across TCP reads |
| `push(input)` | Accepts an entire bounded read chunk or returns a typed error |
| `next_packet()` | Returns one borrowed logical packet or `None` when incomplete |
| `reset()` | Discards buffered bytes without changing the bound |
| `SoupBinTcpPacket::packet_type()` | Returns the decoded packet type |
| `SoupBinTcpPacket::payload()` | Returns opaque higher-level bytes |
| `SoupBinTcpPacket::payload_len()` | Returns the payload byte count |

Malformed empty bodies return `SoupBinTcpDecodeError::EmptyPacket`. Oversized
wire lengths return the shared `FramingError::FrameTooLarge` through the
SoupBinTCP error wrapper. Unknown packet types remain decodable so a host can
choose whether to reject, preserve, or ignore them after collecting bounded
evidence.

```rust,ignore
// Requires the `soupbintcp` Cargo feature.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use of_adapters::{SoupBinTcpFramer, SoupBinTcpPacketType};

    let mut scratch = [0_u8; 4096];
    let mut framer = SoupBinTcpFramer::new(&mut scratch, 4093)?;
    let tcp_read = [0, 5, b'S', b'I', b'T', b'C', b'H'];
    framer.push(&tcp_read)?;
    let packet = framer.next_packet()?.expect("complete SoupBinTCP packet");
    assert_eq!(packet.packet_type(), SoupBinTcpPacketType::SequencedData);
    assert_eq!(packet.payload(), b"ITCH");
    Ok(())
}
```

### Login request and server responses

`SoupBinTcpLoginRequest` validates caller-owned username, password, and
requested-session bytes as ASCII and rejects fields that exceed their fixed
widths. `encode_into` writes the exact 49-byte packet required by the
specification: six username bytes, ten password bytes, ten requested-session
bytes, and a twenty-byte left-padded ASCII sequence. It pads short fields with
spaces and never stores or logs the password. A host should keep the original
credential buffers under its own secret-management policy.

`SoupBinTcpPacket::login_accepted` validates the ten-byte session field and
the twenty-byte decimal next-sequence field. `login_rejected` maps the
standard `A` unauthorized and `S` session-unavailable codes while preserving
unknown venue codes through `SoupBinTcpRejectReason::Unknown`. Typed parsing
does not trim or reinterpret session bytes; the fixed-width value remains
available for capture and diagnostics exactly as received.

```rust,ignore
// Requires the `soupbintcp` Cargo feature.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use of_adapters::SoupBinTcpLoginRequest;

    let request = SoupBinTcpLoginRequest::new(b"alice", b"secret", b"", 1)?;
    let mut wire = [0_u8; 49];
    let written = request.encode_into(&mut wire)?;
    assert_eq!(written, wire.len());
    assert_eq!(&wire[..3], &[0, 47, b'L']);
    Ok(())
}
```

### `SoupBinTcpSession`

`SoupBinTcpSession` is a synchronous control-plane state machine. It does not
open a socket or decide when to reconnect. The host calls `begin_login` after
writing a login request, then supplies server packets to `on_server_packet`.
The state machine accepts login response packets only while awaiting login,
accepts sequenced data and server heartbeats only while active, and transitions
to `Ended` when the server sends its end marker. Debug packets are surfaced in
all phases because they are useful for diagnostics and are explicitly
non-semantic in SoupBinTCP.

After a successful login, the server does not put a sequence number in each
`S` packet. The login-accepted packet supplies the first sequence, and the
session assigns that number to the first sequenced payload, incrementing once
per packet. A sequence counter exhaustion error is fail-closed; the session
never wraps to zero. A host can persist the last emitted sequence and request
the next value after a reconnect, while the reconnect policy and recovery
source remain outside this module.

| Phase | Accepted server packets | Result |
| --- | --- | --- |
| `Disconnected` | Debug only | Diagnostic event; login response is rejected |
| `AwaitingLogin` | Login accepted/rejected, debug | Enters `Active` or `Rejected` |
| `Active` | Sequenced data, server heartbeat, end marker, debug | Emits data/liveness or enters `Ended` |
| `Rejected` | Debug only | Caller may begin a new login |
| `Ended` | Debug only | Caller may begin a new login for the next session |

`SoupBinTcpSessionError` distinguishes invalid phase transitions, unexpected
packet direction, malformed typed payloads, invalid sequence starts, and
sequence exhaustion. This prevents a transport reconnect or a server marker
from being mistaken for a valid order-book boundary.

The session does not implement GLIMPSE, retransmission, or order-book replay.
Those are feed-specific recovery operations and must be composed with
`RecoveryController` and the selected ITCH/MoldUDP64 profile. It also does
not expose credentials through a binding or accept a certificate: TLS and
secret ownership remain responsibilities of the host transport.

## MoldUDP64 1.00 Profile

The optional `moldupd64` feature implements the packet envelope and
retransmission request format from the official [MoldUDP64 Protocol
Specification V 1.00](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/moldudp64.pdf).
MoldUDP64 is a one-transmitter-to-many-listeners protocol over UDP multicast
with optional unicast re-request servers. It is not a reliable socket
abstraction: packets can be duplicated, lost, reordered, or received from a
different session. The module exposes those facts explicitly to the caller.

Enable it explicitly with `of_adapters = { version = "0.5", features =
["moldupd64"] }`. The `nasdaq_itch` feature enables it transitively. A host
that already has a different higher-level binary codec can select only
`moldupd64` and keep the same packet and recovery boundaries.

```mermaid
flowchart LR
    Datagram[UDP or multicast datagram] --> Decode[MoldUdp64Packet decode]
    Decode --> Observe[MoldUdp64Receiver observe]
    Observe -->|contiguous| Blocks[Borrowed message blocks]
    Observe -->|gap| Request[MoldUdp64Request]
    Request --> Recovery[Host retransmission policy]
    Blocks --> Itch[Nasdaq ITCH 5 codec]
```

### Downstream packet layout

Every downstream datagram begins with a fixed 20-byte header:

| Offset | Length | Meaning |
| ---: | ---: | --- |
| 0 | 10 | ASCII session identifier |
| 10 | 8 | Big-endian sequence of the first message |
| 18 | 2 | Big-endian message count |
| 20 | variable | Message blocks, unless this is a control packet |

For a data packet, each message block contains a two-byte big-endian message
length followed by exactly that many message bytes. The block length excludes
its own two-byte field, and zero-length higher-level messages are valid. A
packet's sequence number belongs to its first message; later messages receive
implicit sequence numbers by incrementing one per block.

The message count `0` is a heartbeat and `0xFFFF` is an end-of-session marker.
Both control packets advertise the next expected sequence in the header and
must contain no bytes after the header. All other counts represent data
messages. The decoder validates every declared block and rejects truncation,
trailing bytes, oversized messages, malformed sessions, and sequence-range
overflow before returning a packet view.

### `MoldUdp64Packet<'a>` and message iteration

`MoldUdp64Packet::decode(datagram, max_message_len)` borrows one complete UDP
datagram and applies a caller-selected per-message bound. It does not copy the
session or message bytes. The returned packet exposes its category, first
sequence, count, last sequence, and next sequence. `messages()` yields
`MoldUdp64Message` views in wire order, assigning each message its implicit
sequence.

| Item | Meaning |
| --- | --- |
| `session()` | Ten-byte session identifier from the datagram |
| `first_sequence()` | Sequence assigned to the first message or control marker |
| `message_count()` | Data count, heartbeat zero, or end marker `0xFFFF` |
| `kind()` | `Data`, `Heartbeat`, or `EndOfSession` |
| `last_sequence()` | Final data sequence, or `None` for control packets |
| `next_sequence()` | First sequence required after data, or advertised control sequence |
| `messages()` | Allocation-free exact-size iterator over data blocks |

The packet is fully validated before `messages()` can be called. The iterator
therefore does not return a per-message error and does not need to re-check
network bounds on the hot path. It still borrows the original datagram, so a
receiver must process every message before reusing its UDP buffer.

### `MoldUdp64Receiver`

`MoldUdp64Receiver` is the sequence and session admission boundary. It can
learn the session from the first packet with `new`, or pin an expected
ten-byte ASCII session using `for_session`. `observe_packet` classifies a
validated packet but does not apply its higher-level messages. The caller
must only mutate a book after receiving a contiguous observation and should
iterate the corresponding packet afterward.

| Observation | Meaning | Receiver mutation |
| --- | --- | --- |
| `FirstData` | First data packet establishes the stream boundary | Stores next sequence after the packet and enters `Live` |
| `NextData` | Packet starts exactly at the expected sequence | Advances by its full message count |
| `Heartbeat` | Control packet advertises the current expected sequence | Does not advance the sequence |
| `EndOfSession` | End marker is exactly at the expected boundary | Enters `Ended` without advancing |
| `Gap` | Packet starts after the expected sequence | Enters `GapDetected` and preserves the boundary |
| `Duplicate` | Packet ends before the expected sequence | Leaves the boundary unchanged |
| `OutOfOrder` | Packet overlaps or otherwise precedes the boundary | Leaves the boundary unchanged |

The first packet may be a heartbeat or end marker because MoldUDP64 control
packets advertise the next expected sequence. A heartbeat does not prove that
any data messages have been received; the host should use receiver state and
book-readiness policy separately. A gap never advances state, so a re-request
response can be decoded and passed to `observe_packet` again after the missing
range has been received.

`MoldUdp64ReceiverError::SessionMismatch` prevents a stale packet from a
previous trading session from entering the current book. `AfterEndOfSession`
prevents a late packet from mutating a stream already declared complete. The
receiver does not send a request or decide how many messages to ask for; that
belongs to the re-request encoder and host recovery policy.

### Re-request and encoding helpers

`MoldUdp64Request` represents a non-empty retransmission request. Its encoded
20-byte layout reuses the session, first sequence, and message-count header.
It rejects a zero request and the reserved end-of-session count. The caller
decides how to split a large missing range because the re-request server may
return only the messages that fit in one response packet.

`encode_moldupd64_packet` builds a downstream data packet from borrowed
message slices, while `encode_moldupd64_control` builds a heartbeat or end
marker. These helpers are useful for deterministic simulators, replay
transcripts, conformance fixtures, and re-request test servers. They do not
imply that the library owns a multicast transmitter.

MoldUDP64 does not supply book semantics, symbol mapping, snapshot recovery,
or message meaning. A production Nasdaq profile still needs an ITCH message
codec, stock-directory mapping, order-level state, gap/re-request orchestration,
and a readiness barrier. This module supplies the transport protocol facts
that those layers can test independently.

## Composed Nasdaq ITCH over MoldUDP64 Profile

`NasdaqItchMoldUdp64Profile` composes the MoldUDP64 1.00 transport boundary
with the pinned TotalView-ITCH 5.0 decoder, stock-locate directory, and bounded
displayed-order table. It is intended for feeds where a UDP or multicast
datagram contains one or more ITCH messages. The profile validates the entire
datagram and all application messages before committing its sequence boundary.

```mermaid
flowchart LR
    Datagram[Caller-owned UDP datagram] --> Packet[MoldUdp64Packet]
    Packet --> Candidate[Cloned sequence candidate]
    Candidate --> Validate[Decode every ITCH block]
    Validate --> Commit[Commit contiguous receiver state]
    Commit --> Directory[Stock-locate directory]
    Commit --> Book[Displayed-order state]
    Commit --> Callback[Borrowed message callback]
    Gap[Gap or duplicate] --> Recovery[MoldUdp64Request and host recovery]
```

The profile owns state, not the network:

| Caller-owned concern | Reason |
| --- | --- |
| Multicast or UDP sockets | Interface binding, multicast membership, source filtering, and receive batching are deployment policy. |
| Datagram storage | The host chooses packet-buffer pooling, NUMA placement, and capacity. |
| Re-request socket and scheduler | The venue may provide UDP or TCP request servers and application-specific retry limits. |
| Credentials and certificates | MoldUDP64 itself does not define authentication or TLS. |
| Symbol-to-`SymbolId` registry | ITCH stock names are fixed-width venue identifiers, not universal Orderflow identities. |
| Snapshot and readiness barrier | Receiving a contiguous stream does not prove that the book began from an authoritative snapshot. |

### `ItchMoldUdp64ProfileError`

The error retains the layer that failed:

| Variant | Meaning | Required host behavior |
| --- | --- | --- |
| `Datagram` | The 20-byte header, block lengths, message bound, or sequence range is malformed | Discard the datagram and record a bounded protocol error. |
| `Receiver` | Session mismatch, packet after end, or MoldUDP64 receiver failure | Stop applying the stream and follow session/reconnect policy. |
| `ItchDecode` | One variable-length block is not a complete known ITCH 5.0 message | Do not commit the candidate receiver sequence or apply any message from that datagram. |
| `Directory` | A valid ITCH `R` message violates directory rules | Stop normalized emission and recover the profile as an untrusted state. |
| `OrderBook` | A valid order lifecycle message cannot be applied or capacity is exhausted | Stop normalized emission and rebuild or discard the profile. |
| `Configuration` | The requested fixed order-table capacity is invalid | Reject startup before accepting datagrams. |
| `Projection` | The direct projected callback cannot resolve a symbol or transition | Stop normalized emission and recover the directory or displayed state. |

Errors are `Copy` and contain no owned diagnostic text. A low-latency host can
count each variant and attach feed/channel context outside the packet path.

### `ItchMoldUdp64MessageEvent<'a>`

The message callback receives this borrowed event once for each accepted data
message, in the same order as the MoldUDP64 blocks:

| Field | Meaning |
| --- | --- |
| `sequence` | The first packet sequence plus the block's zero-based position. |
| `message` | Borrowed typed ITCH view. It remains valid only while the datagram buffer is retained. |
| `directory_updated` | True only when an `R` Stock Directory update was applied. |
| `order_update` | Accepted `A`, `F`, `E`, `C`, `X`, `D`, or `U` transition; `None` for valid non-book messages. |

`P` non-cross trades, `Q` cross trades, `B` broken trades, and administrative
messages still arrive through `message` but do not mutate `order_book`. A host
can therefore append them to an execution-history ledger without incorrectly
restoring or removing displayed orders.

### `ItchMoldUdp64Event`

The packet-level result distinguishes stream continuity from application
content:

| Variant | Meaning |
| --- | --- |
| `Data` | A first or contiguous data packet was admitted and every message was applied. |
| `Heartbeat` | A control packet advertised the next sequence without application data. |
| `EndOfSession` | The trusted end marker was admitted and market state was cleared. |
| `Gap` | The packet starts after the next required sequence; issue a bounded re-request. |
| `Duplicate` | The complete packet is older than the required boundary; ignore it. |
| `OutOfOrder` | The packet overlaps or otherwise precedes the required boundary; do not apply it. |

`observation()` returns the original `MoldUdp64SequenceObservation` for code
that needs exact expected/received values. `is_data()` identifies a packet
whose callback ran. `requires_recovery()` is true only for a detected gap; a
duplicate or overlap is not itself evidence of a missing range.

### `NasdaqItchMoldUdp64Profile`

The profile contains a `MoldUdp64Receiver`, the fixed 65,536-entry stock-locate
directory, and an `ItchOrderBook` allocated with the caller's capacity.

| Method | Meaning |
| --- | --- |
| `new(order_capacity)` | Creates an unpinned profile that learns its session from the first packet. |
| `for_session(session, order_capacity)` | Creates a profile that rejects packets from any other ten-byte ASCII session. |
| `receiver()` | Returns read-only session, state, and next-sequence information. |
| `directory()` | Returns the current day/session stock-locate mapping. |
| `order_book()` | Returns current copied displayed-order state. |
| `on_datagram(datagram, max_message_len, callback)` | Validates one complete datagram and forwards to `on_packet`. |
| `on_packet(packet, callback)` | Applies an already-decoded packet without copying its bytes. |
| `on_datagram_projected(datagram, max_message_len, ts_recv_ns, callback)` | Validates a datagram and emits copied `ItchProjectedEvent` values for contiguous data. |
| `on_packet_projected(packet, ts_recv_ns, callback)` | Applies an already-decoded packet and emits copied projected events in block order. |
| `reset_market_state()` | Clears directory and order state while retaining sequence state. |
| `reset_session()` | Clears all state and returns to session discovery. |

The callback is generic and statically dispatched. That lets the compiler inline
simple projection code and avoids an `Arc`, boxed closure, virtual dispatch, or
temporary `Vec` on the packet path. A callback must not retain the borrowed
message after the receive buffer is reused. If a consumer needs cross-thread
ownership, it should copy only the normalized fields or an explicitly bounded
audit record at that boundary.

### Direct projected callbacks

The existing `on_datagram` and `on_packet` methods expose borrowed
`ItchMoldUdp64MessageEvent` values for hosts that want the raw typed ITCH view.
The additive `on_datagram_projected` and `on_packet_projected` methods are for
hosts that want the next layer already composed. They apply the same candidate
sequence validation, directory updates, and detailed order transitions, then
invoke a callback with copied `ItchProjectedEvent` values in exact block order.

Only a first or contiguous `Data` packet can invoke the projected callback.
Heartbeats, end markers, gaps, duplicates, and out-of-order packets return
their normal packet-level event and invoke no projected callback. The callback
therefore has a simple invariant: every event it receives belongs to a packet
that passed MoldUDP64 continuity validation.

The callback is given `ts_recv_ns` by the host. Use the timestamp captured at
the receive boundary if measuring feed latency, or a deterministic fixture
timestamp when replaying. The profile does not call a clock, allocate a
temporary event vector, or take ownership of the datagram.

```rust,ignore
use of_adapters::{
    ItchMoldUdp64Event, ItchProjectedEvent, NasdaqItchMoldUdp64Profile,
};

fn consume_datagram(
    profile: &mut NasdaqItchMoldUdp64Profile,
    datagram: &[u8],
    receive_time_ns: u64,
) -> Result<ItchMoldUdp64Event, Box<dyn std::error::Error>> {
    profile.on_datagram_projected(datagram, 4096, receive_time_ns, |event| {
        match event {
            ItchProjectedEvent::Book { .. } => update_order_level(event),
            ItchProjectedEvent::Trade { .. }
            | ItchProjectedEvent::CrossTrade { .. }
            | ItchProjectedEvent::BrokenTrade { .. }
            | ItchProjectedEvent::Directory { .. }
            | ItchProjectedEvent::Control { .. } => record_event(event),
        }
    })
}

# fn update_order_level(_event: ItchProjectedEvent) {}
# fn record_event(_event: ItchProjectedEvent) {}
```

### Candidate sequence commit

MoldUDP64 packets can aggregate many variable-length application messages. A
naive implementation would call `observe_packet` first and then discover that
the second ITCH block is malformed, leaving the receiver sequence advanced for
a packet that was never safely applied. This profile avoids that failure mode:

1. Decode the MoldUDP64 envelope and validate every block length.
2. Clone the fixed-size receiver and classify the packet on the candidate.
3. If the packet is contiguous data, decode every ITCH block without mutating
   the live directory or order table.
4. Commit the candidate receiver only after all ITCH payloads pass.
5. Apply each decoded message in wire order and invoke the callback.

The candidate prevents malformed application data from consuming a sequence
boundary. A directory or order-book failure can still occur after protocol
admission because semantic state cannot be rolled back cheaply without
duplicating the entire book. Such a failure is intentionally fail-closed: stop
normalized output, retain the error, and reset or discard the profile according
to the venue's snapshot/recovery procedure.

### Complete host-side composition

The host owns the UDP receive loop and re-request policy. The following example
shows the profile boundary without selecting a socket library:

```rust,ignore
use of_adapters::{
    ItchMoldUdp64Event, ItchMoldUdp64MessageEvent, NasdaqItchMoldUdp64Profile,
};

fn apply_datagram(
    profile: &mut NasdaqItchMoldUdp64Profile,
    datagram: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let event = profile.on_datagram(datagram, 4096, |message: ItchMoldUdp64MessageEvent<'_>| {
        if message.directory_updated {
            // Resolve the updated locate in the host's canonical symbol registry.
        }
        if let Some(update) = message.order_update {
            // Project displayed-order state into the host's depth/audit model.
            let _ = update;
        }
        // Trade and broken-trade messages can be written to a separate ledger.
        let _ = message.message;
    })?;

    if event.requires_recovery() {
        // Read expected and received from event.observation(), split a bounded
        // MoldUdp64Request range, and wait for recovery packets before live use.
    }
    if matches!(event, ItchMoldUdp64Event::EndOfSession { .. }) {
        // A new session requires an explicit reset and a new readiness barrier.
    }
    Ok(())
}

fn build_profile() -> Result<NasdaqItchMoldUdp64Profile, Box<dyn std::error::Error>> {
    Ok(NasdaqItchMoldUdp64Profile::for_session(b"SESSION   ", 1 << 20)?)
}
```

This profile emits typed ITCH message events rather than pretending that every
ITCH message is already a normalized `BookUpdate` or `TradePrint`. Symbol
mapping, price scale, trade classification, snapshot readiness, and recovery
audit are intentionally visible host decisions. The profile supplies the
protocol-correct, bounded, low-latency foundation those decisions require.

## Bounded Datagram Input

UDP and multicast profiles often receive several datagrams in one read cycle.
[`DatagramBatch`] is the admission boundary for that batch. It borrows the
caller-owned slice of datagram payloads, validates a maximum packet count, a
maximum size for each packet, and a maximum aggregate byte count, then exposes
the original order through `get` and `iter`. It stores no packet copies and
performs no heap allocation.

The limits are explicit through [`DatagramBatchLimits`]. Zero limits are
rejected because they make a disabled feed indistinguishable from a missing
configuration. An empty batch is valid when the limits are non-zero; a
non-blocking receive loop can therefore pass an empty result through the same
codec path without a special allocation or sentinel.

```rust
use of_adapters::{DatagramBatch, DatagramBatchLimits};

let first = [0x01, 0x02];
let second = [0x03, 0x04, 0x05];
let datagrams = [&first[..], &second[..]];
let limits = DatagramBatchLimits::new(64, 1500, 64 * 1024)?;
let batch = DatagramBatch::new(&datagrams, limits)?;

assert_eq!(batch.len(), 2);
assert_eq!(batch.total_bytes(), 5);
assert_eq!(batch.get(1), Some(&second[..]));
# Ok::<(), Box<dyn std::error::Error>>(())
```

`DatagramBatchError` distinguishes count overflow, per-packet overflow,
aggregate-size overflow, and arithmetic overflow while summing lengths. The
batch does not deduplicate, reorder, sequence-check, decode, or recover
datagrams. Those are deliberately separate responsibilities: UDP does not
guarantee ordered delivery or duplicate protection, and each venue protocol
defines its own packet sequence domain and recovery service. A profile should
pass each packet to [`SequenceTracker`] before mutating a book and should
discard or recover according to the resulting [`SequenceObservation`].

## Message-Length and Unknown-Message Policy

Binary feeds evolve. A profile must reject truncated known messages, reject
known messages that exceed their declared bound, and make a deliberate choice
when a newer venue version introduces an identifier the current build does not
recognize. [`MessagePolicy`] provides that decision without allocating or
copying the borrowed payload.

Each [`MessageLengthRule`] binds one numeric identifier to inclusive minimum
and maximum payload lengths. `MessagePolicy::new` rejects inverted bounds and
duplicate identifiers before a session starts. `classify` then returns a
[`MessageDisposition`]: `Known` when the rule matches and the length is valid,
`UnknownSkipped` when [`UnknownMessagePolicy::Skip`] was selected, or
`UnknownPreserved` when [`UnknownMessagePolicy::Preserve`] was selected. The
fail-closed [`UnknownMessagePolicy::Reject`] option returns
`MessagePolicyError::UnknownMessage`.

```rust
use of_adapters::{
    MessageDisposition, MessageLengthRule, MessagePolicy, UnknownMessagePolicy,
};

let rules = [MessageLengthRule::new(7, 2, 8)?];
let policy = MessagePolicy::new(&rules, UnknownMessagePolicy::Preserve)?;
let payload = [0x01, 0x02, 0x03];

match policy.classify(7, &payload)? {
    MessageDisposition::Known(message) => {
        assert_eq!(message.id(), 7);
        assert_eq!(message.payload(), &payload);
    }
    _ => unreachable!("registered message should be known"),
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

The policy is intentionally separate from framing. Framing proves that the
enclosing byte range is complete and bounded; the profile decodes its message
identifier; the policy validates the payload and handles extensions. A
preserved unknown message remains opaque and borrowed, so a capture or replay
tool can retain evidence without pretending to understand new semantics. A
skipped message is explicitly absent from normalization, and a rejected
message gives the session/recovery layer a chance to fail closed.

## Typed Operational Status

[`AdapterHealth`] remains the small compatibility surface for connected,
degraded, error, and provider diagnostic text. [`AdapterOperationalStatus`] is
the additive structured control-plane snapshot for code that must inspect
adapter state without parsing `protocol_info`.

The snapshot reports:

| Group | Fields |
| --- | --- |
| Lifecycle | `mode`, `connection_state`, `reconnect_attempt`, `stale` |
| Identity | `endpoint_redacted`, `app_name` |
| Subscriptions | `subscription_count`, sorted `subscribed_symbols` |
| Backpressure | `queue_depth`, optional `queue_capacity`, `dropped_events` |
| Integrity | `gap_count` |
| Raw capture | `raw_capture_enabled`, `raw_capture_depth`, `raw_capture_capacity` |
| Freshness | optional `last_message_age_ms`, `last_market_data_age_ms` |

`MarketDataAdapter::operational_status()` has a default implementation that
returns unknown/default values. Existing third-party adapter implementations
therefore continue to compile unchanged. Implementations should override it
when they can provide authoritative state.

Status construction is intentionally off the event hot path. The built-in
adapters sort cloned symbol identifiers and allocate redacted strings only when
the method is queried; `poll()` and event normalization retain their existing
cost model.

[`redact_adapter_endpoint`] accepts URI-like endpoints and returns only the
lowercase scheme and authority. It removes user information, path, query, and
fragment components because access tokens, listen keys, and private stream ids
can appear in any of them. Malformed values produce `None`; credentials are
never returned as a fallback.

```rust
use of_adapters::{
    redact_adapter_endpoint, AdapterConnectionState, AdapterRuntimeMode,
    MarketDataAdapter, MockAdapter,
};

assert_eq!(
    redact_adapter_endpoint("wss://user:secret@feed.example/ws?token=private"),
    Some("wss://feed.example".to_string())
);

let adapter = MockAdapter::default();
let status = adapter.operational_status();
assert_eq!(status.mode, AdapterRuntimeMode::Mock);
assert_eq!(status.connection_state, AdapterConnectionState::Disconnected);
```

## Provider Strategy

The crate is built around a feature-gated provider model:

- Always available: `Mock` provider
- Optional: `Rithmic`, `CQG`, `Binance` (enable via Cargo features)
- `binance`, `rithmic`, and `cqg` enable the shared synchronous WebSocket
  client and native TLS dependencies; the default feature set remains empty.
  Each provider retains its own authentication, session, payload, and
  normalization behavior above that transport boundary.
- Optional protocol codec: `nasdaq_itch` (payload decoding only; enable via
  Cargo feature)

This keeps the default build deterministic while allowing production adapters where needed.

## Adapter Discovery

Adapter discovery is a static, allocation-light control-plane API. It lets
hosts, dashboards, and bindings answer "what can this binary do?" before trying
to create or connect a provider.

Discovery APIs:

- [`adapter_descriptors`] returns every known provider descriptor.
- [`compiled_adapter_descriptors`] returns only providers available in this
  binary.
- [`describe_adapter`] returns one descriptor for a [`ProviderKind`].
- [`adapter_feature_enabled`] returns whether a provider can be constructed in
  this build.
- [`adapter_quality_requirements`] returns the SDK conformance requirements for
  a target quality level.
- [`evaluate_adapter_conformance`] checks one descriptor against a target
  quality level.
- [`adapter_conformance_report`] checks a known provider against a target
  quality level.

Descriptor fields include:

- stable `provider_id`;
- human-readable display name;
- required Cargo feature, if any;
- compiled/enabled state;
- [`AdapterQualityLevel`];
- trade/book/level-2/reconnect/gap-recovery/backpressure/raw-capture/
  fixture-replay/stale-detection/latency-metrics/polling capability flags;
- optional certification and production-observed evidence references;
- operator-facing notes.

Quality levels are intentionally conservative. A descriptor advertises current
engineering maturity, not venue certification or capital-readiness.

```rust
use of_adapters::{
    adapter_conformance_report, adapter_descriptors, adapter_feature_enabled,
    AdapterQualityLevel, ProviderKind,
};

for descriptor in adapter_descriptors() {
    println!(
        "{} compiled={} quality={}",
        descriptor.provider_id,
        descriptor.compiled,
        descriptor.quality.id()
    );
}

assert!(adapter_feature_enabled(ProviderKind::Mock));

let report = adapter_conformance_report(
    ProviderKind::Binance,
    AdapterQualityLevel::ProductionCandidate,
);

if !report.passed() {
    for failure in report.failures {
        eprintln!("{}: {}", failure.requirement.id(), failure.message);
    }
}
```

The production adoption ladder is:

| Level | Meaning |
| --- | --- |
| `Experimental` | Early implementation with no conformance claim |
| `Simulation` | Deterministic local adapter for tests, demos, and replay |
| `Scaffold` | Build-time integration scaffold, not live-production complete |
| `SimulatedCertified` | Passed deterministic simulator/conformance scenarios |
| `Functional` | Live-capable adapter that still requires operator validation |
| `PaperTrading` | Exercised against a broker or exchange paper/sandbox environment |
| `ProductionCandidate` | Has the recovery, runbook, backpressure, and metrics surface expected before live evaluation |
| `Certified` | Passed provider certification for a documented profile |
| `ProductionObserved` | Has documented production-observed behavior for a specific profile |

The conformance report is deliberately fail-closed. `Certified` requires
certification evidence, and `ProductionObserved` requires both certification and
production evidence. The built-in provider descriptors currently do not claim
either level.

## Protocol Profile Registry

`AdapterDescriptor` answers a provider-level question: which provider adapters
are known to this crate, what broad capabilities do they advertise, and what
quality level do they claim? That is not enough when one provider has several
wire contracts. A provider can expose a binary market-data feed, a JSON
WebSocket stream, a recovery channel, and a paper-trading endpoint at the same
time. Those profiles can differ in message identifiers, transport behavior,
sequence scope, timestamp units, decimal precision, and recovery guarantees.

`AdapterProfileDescriptor` is the additive registry for those rules of
engagement. It is static metadata intended for startup screens, configuration
validation, diagnostics, generated documentation, certification tooling, and
binding control planes. It does not open a socket, read credentials, make a
network request, or change the hot path used by `poll()`.

The distinction is deliberate:

```mermaid
flowchart LR
    Provider[Provider-level AdapterDescriptor] --> Profiles[One or more protocol profiles]
    Profiles --> Transport[Transport and session contract]
    Profiles --> Messages[Supported message identifiers]
    Profiles --> Sequence[Sequence and recovery contract]
    Profiles --> Normalize[Wire timestamp and decimal normalization]
    Profiles --> Evidence[Evidence and explicit limitations]
```

### Profile fields

| Field | Meaning | Why it matters |
| --- | --- | --- |
| `profile_id` | Stable profile identifier | Configuration and diagnostics can refer to an exact profile rather than an ambiguous provider name. |
| `provider` and `provider_id` | Provider identity | The profile can be joined to the existing provider discovery and factory APIs. |
| `feature` and `compiled` | Build feature and availability | A host can show known profiles separately from profiles available in this binary. |
| `protocol` and `transport` | Wire encoding and session stack | Operators can verify that the selected endpoint matches the implementation. |
| `specification_version` | Contract or specification revision | Protocol revisions can change message layouts and semantics even when the provider name is unchanged. |
| `quality` | Conservative implementation maturity | A profile does not appear production-ready merely because it is listed. |
| `supported_message_types` | Message identifiers currently understood | Hosts can reject an incompatible configuration before opening a session. |
| `unknown_message_policy` | Reject, skip, or preserve behavior | Forward-compatible messages must not be silently mistaken for supported semantics. |
| `sequence_domain` | Scope of sequence numbers | A channel, instrument, or session sequence must not be compared as if it had another scope. |
| `wire_timestamp_unit` | Source timestamp unit before canonical conversion | The profile identifies the exact integer conversion expected by the decoder. |
| `wire_price_decimal_places` and `wire_size_decimal_places` | Source decimal precision | Fixed-point normalization can be checked against the venue contract without floating-point assumptions. |
| `supports_snapshot_recovery` | Adapter can invoke a documented snapshot/retransmission path | Gap detection alone is not advertised as recovery. |
| `supports_replay` | Profile-specific deterministic replay exists | Incident reproduction and certification tests can be tied to the same profile. |
| `evidence` | Non-secret references supporting claims | Reviewers can trace a capability to a specification, fixture, conformance result, benchmark, or observation. |
| `limitations` | Explicit known boundaries | Hosts and operators see what the descriptor does not promise. |

`wire_*` fields describe the provider representation, not the normalized
Orderflow representation. A `None` value means that the profile is already
using normalized values, the provider does not define a fixed decimal scale, or
the current implementation has not established the value. It is safer to leave
an unknown scale unset than to invent a conversion factor.

### Evidence is not certification

`AdapterEvidence` deliberately stores references and short summaries rather
than credentials, tokens, captured private messages, or claims that cannot be
verified. `AdapterEvidenceKind` distinguishes the type of support:

- `Specification` points to the provider or standards-body wire contract.
- `FixtureReplay` points to deterministic raw fixtures or parser replay tests.
- `Conformance` points to a certification or conformance result.
- `Benchmark` points to measured throughput, latency, or allocation evidence.
- `ProductionObservation` points to an operator-owned record of observed
  behavior for a specific deployment and profile.

An empty evidence list is meaningful. It means the repository has not attached
an evidence artifact for that claim; it does not mean the venue has no
specification. The descriptor's `quality` and `limitations` remain the source
of the conservative readiness message.

### Querying profiles

Use `adapter_profile_descriptors()` when a UI or tool needs the complete
registry, including profiles that are known but feature-disabled. Use
`compiled_adapter_profile_descriptors()` when presenting choices that this
binary can actually construct. Use `describe_adapter_profile()` when a config
file names one profile and the host needs deterministic validation before
factory creation.

```rust
use of_adapters::{describe_adapter_profile, AdapterEvidenceKind};

let profile = describe_adapter_profile("binance-json-websocket-market")
    .expect("profile id is stable and known");

assert!(profile.compiled == cfg!(feature = "binance"));
assert!(profile.supports_message_type("depthUpdate"));
assert_eq!(profile.wire_price_decimal_places, Some(6));
assert!(profile.has_evidence(AdapterEvidenceKind::FixtureReplay));
assert!(!profile.supports_snapshot_recovery);
```

The lookup is a control-plane operation and returns an owned descriptor clone
so callers can retain it independently of the static registry. The registry
does not grant credentials or bypass provider entitlements. A venue integration
still needs its own endpoint, authentication, symbol mapping, session rules,
recovery implementation, and operator validation.

### Profile authoring rules

When adding a profile, keep the descriptor next to the adapter registry and
make each claim traceable:

1. Pin the exact wire specification or internal contract revision.
2. List only message identifiers that the current decoder validates and maps.
3. State the unknown-message policy implemented by the codec.
4. Identify sequence scope and source timestamp/decimal units, or leave them
   unset when the contract does not establish them.
5. Set `supports_snapshot_recovery` only when the adapter can execute the
   recovery path, not merely because gap detection exists.
6. Add fixture, conformance, benchmark, or production evidence as it becomes
   available; never use the field to store secrets.
7. Add a test for stable identity, feature compilation, message coverage, and
   every capability claim that could affect startup behavior.

The registry currently includes conservative profiles for the normalized mock
adapter, the Rithmic JSON bridge scaffold, the CQG WebAPI protobuf adapter, and
the Binance JSON WebSocket market stream. It does not claim to cover every API
or endpoint offered by those providers. For example, the Binance profile
records millisecond timestamps and fixed decimal metadata for the implemented
market stream, but its current `supports_snapshot_recovery` value is `false`
because the adapter detects continuity gaps while snapshot acquisition remains
a host/provider integration responsibility.

### Exact wire-profile registry

The legacy [`AdapterProfileDescriptor`] uses [`ProviderKind`] because it is
joined to the existing factory registry. Adding Nasdaq or CME variants to that
enum would break downstream exhaustive matches, so exact protocol profiles use
the additive [`AdapterProtocolProfileDescriptor`] registry instead. It uses a
stable string `provider_id` and can represent multiple transports for one
venue without changing any existing factory or ABI type.

The current exact profiles are:

| Profile | Provider | Transport | Feature | Quality |
| --- | --- | --- | --- | --- |
| `nasdaq-totalview-itch5-soupbintcp` | `nasdaq` | SoupBinTCP 3.0 over TCP/TLS | `nasdaq_itch` | `Experimental` |
| `nasdaq-totalview-itch5-moldupd64` | `nasdaq` | MoldUDP64 1.00 over UDP/multicast | `nasdaq_itch` | `Experimental` |
| `cme-mdp3-channel310-mbp-template46` | `cme` | MDP 3.0 UDP/multicast Feed A/B | always compiled | `Experimental` |

Use [`adapter_protocol_profile_descriptors`] for the complete registry,
[`compiled_adapter_protocol_profile_descriptors`] for profiles available in
the current binary, and [`describe_adapter_protocol_profile`] for a stable-id
lookup. These functions are control-plane operations and do not open sockets,
load credentials, or run in `poll()`.

```rust
use of_adapters::describe_adapter_protocol_profile;

let profile = describe_adapter_protocol_profile("cme-mdp3-channel310-mbp-template46")
    .expect("stable profile id");
assert_eq!(profile.provider_id, "cme");
assert_eq!(profile.sequence_domain, Some(of_adapters::SequenceDomain::Packet));
assert!(profile.supports_message_type("46"));
assert!(!profile.supports_message_type("47"));
assert!(!profile.supports_snapshot_recovery);
```

The descriptors deliberately remain conservative. The Nasdaq entries
describe the borrowed ITCH and transport/session state machines but do not
claim to own sockets, credentials, reconnect scheduling, or licensed feed
access. The CME entry is pinned to channel 310, core schema 1/version 13, and
MBP template 46; it does not claim every CME channel, MBO template, recovery
endpoint, or certification scenario. A host must inspect `limitations` and
obtain venue-specific evidence before raising maturity.

### Profile evidence gates

[`AdapterProtocolProfileConformanceReport`] is a metadata audit for a selected
target maturity. It checks that the profile is compiled and that the descriptor
contains the required categories of evidence. It is deliberately separate
from the runtime parser and never claims that a local test is a provider
certification result.

The requirements become stricter as maturity rises:

| Target | Required evidence |
| --- | --- |
| `Experimental` or `Scaffold` | Advertised target quality, compiled profile, and pinned specification |
| `Simulation` | Above plus deterministic fixture/replay evidence |
| `SimulatedCertified`, `Functional`, or `PaperTrading` | Above plus conformance evidence |
| `ProductionCandidate` or `Certified` | Above plus benchmark/allocation evidence |
| `ProductionObserved` | Above plus an operator-owned production observation |

`adapter_protocol_profile_conformance_report()` returns `None` for an unknown
profile instead of silently selecting a default. A report can pass the static
gate while the venue still requires credentials, entitlements, certification,
network validation, or a deployment-specific runbook. Those obligations stay
visible in the profile's `limitations` and evidence references.

### Bounded replay transcripts

[`AdapterReplayTranscript`] is a small control-plane evidence recorder for
profile tests, fixture replays, and certification preparation. It hashes
caller-owned input payloads and deterministic output fields as they pass
through a profile. It does not retain raw packets, decode messages, or assert
that a venue's semantics are correct. Its fixed capacity bounds the number of
observations; exceeding it returns [`AdapterReplayTranscriptError`] without
changing the existing summary.

The recorder is deliberately not a cryptographic evidence store. Its FNV-1a
fingerprints make repeated local runs comparable. A certification artifact
should persist the summary alongside a cryptographic hash, fixture identity,
toolchain, and venue evidence managed by the host.

```rust
use of_adapters::AdapterReplayTranscript;

let mut transcript = AdapterReplayTranscript::<16>::new(
    "cme-mdp3-channel310-mbp-template46",
    "channel-duplicate-gap-restart",
);
transcript.record_input(100, b"caller-owned-packet")?;
transcript.record_output(100, 46, b"normalized-fields")?;
let summary = transcript.summary();
assert_eq!(summary.input_records, 1);
assert_eq!(summary.output_records, 1);
# Ok::<(), of_adapters::AdapterReplayTranscriptError>(())
```

For protocol work, the profile should be reviewed together with the exact venue
specification. Nasdaq TotalView-ITCH, for example, defines its own binary
message and transport contracts; FIX Orchestra similarly models machine-
readable rules of engagement for FIX implementations. These external contracts
are evidence inputs for a future venue profile, not assumptions that the
generic registry can infer.

Current provider notes:

- `Rithmic`:
  - mock mode emits deterministic book and trade events for end-to-end testing
  - live `ws://` / `wss://` mode now performs websocket reachability validation before reporting connected
  - live mode tracks heartbeat/message activity, schedules reconnect with backoff, and replays subscriptions after reconnect
  - live mode accepts normalized JSON `book` / `trade` / `heartbeat` payloads from bridge processes
  - health metadata includes mode, endpoint, app name, uptime, reconnect attempt, subscription count, and activity ages
- `CQG`:
  - reconnect/resubscribe and sequencing logic are implemented
  - binary protobuf messages use the shared standards-compliant WebSocket transport
  - subscription commands that encounter transport backpressure remain queued
    per symbol and are retried on later polls; request IDs become in-flight only
    after transport admission succeeds
- `Binance`:
  - live websocket transport parses trade and depth events
  - depth updates track Binance `U`/`u`/`pu` continuity per symbol
  - duplicate depth updates are dropped before normalization
  - update-id gaps mark the adapter degraded and schedule rebuild/reconnect handling
  - direct `BinanceAdapter` users can opt into a bounded pending event queue via
    `with_max_queue_depth(...)` or `set_max_queue_depth(...)`; the default
    depth of `0` preserves the historical unbounded queue behavior
  - when the bounded queue is full, the candidate normalized event is shed,
    `dropped_events` and `backpressure_events` increase, and health is marked
    degraded rather than allowing unbounded memory growth
  - direct `BinanceAdapter` users can opt into bounded raw inbound message
    capture via `with_raw_capture_capacity(...)` or
    `set_raw_capture_capacity(...)`; the default capacity of `0` keeps capture
    disabled and avoids raw-message cloning on the normal path
  - raw capture keeps the newest provider messages, drops the oldest captured
    message when full, and exposes capture depth/capacity/drop counters in
    health metadata
  - `replay_raw_messages(...)` replays captured or fixture Binance JSON through
    the same parser/normalizer used by live ingestion and appends newly produced
    normalized events to a caller-owned buffer
  - live mode schedules reconnect with capped exponential backoff plus
    deterministic jitter on disconnect or market-data timeout
  - reconnect replays active subscriptions automatically
  - health metadata includes reconnect attempt, subscription count, message/data
    ages, parse errors, normalized event count, duplicate depth updates, gap
    count, snapshot rebuild count, dropped/backpressure events, per-symbol last
    update ids, queue depth, max queue depth, parse latency samples/avg/max,
    normalization latency samples/avg/max, and a redacted endpoint with URL
    userinfo/query/fragment removed

### Opt-in Binance Spot depth reconciliation

With `binance` enabled, `binance::BinanceAdapter` exposes:

- `configure_depth_reconciliation(level_capacity, payload_capacity, event_capacity)`
- `install_depth_snapshot(symbol, payload, ts_recv_ns)`
- `reconcile_depth_message(payload, ts_recv_ns)`
- `depth_reconciliation_ready(symbol)` and `reconciled_depth_snapshot(symbol)`
- `binance::BinanceDepthError`, a typed non-exhaustive rejection enum

Configure before connecting. This mode stores bids and asks by price and uses
the [Binance Spot local-book update procedure](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md#how-to-manage-a-local-order-book-correctly).
Supply a REST depth response for each subscribed symbol, then feed contiguous
raw or combined `depthUpdate` messages. Live input and `replay_raw_messages`
route through the same reconciler. Sparse changes preserve untouched prices;
zero quantities remove a price, and changed ranks or obsolete trailing ranks
become ordinary `BookUpdate` upserts/deletes. Hidden retained prices can move
into the published subscription depth. Unsubscribe queues all published-rank
deletions atomically; if they cannot fit, the subscription remains active.
Resubscribe invalidates readiness and the next snapshot reconciles the old
published ranks, including depth reductions.

Limits cover retained prices per side, JSON bytes before decoding, pending
normalized events, and the existing WebSocket stream/subscription budget.
Each delta permits at most twice the retained-price capacity in changes per
side. Overflow rejects the entire candidate; levels are not silently pruned.
JSON decoding and candidate book preparation allocate within these limits.
Duplicate prices within a payload, crossed/locked candidate books, malformed
fields, gaps and insufficient event capacity preserve accepted book contents,
sequence and already queued events. Stream rejection invalidates readiness
until a fresh snapshot; snapshot rejection preserves prior readiness as well.
Atomic publication here means whole-batch queue admission. The existing
`RawEvent` contract carries individual level mutations rather than transaction
markers; consumers still own their processing/publication barrier and readiness
policy.

Prices retain the existing six decimal places, quantities three; nonzero excess
precision is rejected. Only millisecond Spot endpoints are supported in this
mode (`timeUnit` overrides are rejected). REST snapshots have no exchange
timestamp, so their projected events use zero and the supplied receive time.
A snapshot alone is not synchronized: readiness requires a subsequent bridging
delta, and disconnect, rotation, timeout or resubscribe invalidate it. The copied
snapshot accessor remains available for diagnostics after failure.

The host still owns REST fetching, pre-snapshot buffering and replay scheduling;
this mode does not implement the complete bootstrap/recovery service. Snapshot
coverage is finite, so unchanged prices outside the supplied snapshot remain
unknown. Check local readiness separately from connectivity, freshness and
trading permission. Existing adapter behavior is preserved unless configured;
in reconciled mock mode, supplied messages replace synthetic events.
See `tests/binance_depth.rs` for independent price-map/consumer comparisons,
atomic rejection and lifecycle evidence, and the injected live-poll test in
`binance.rs` for transport-to-projection routing.

## Trait Contract

[`MarketDataAdapter`] is intentionally small, but each method has a specific contract:

- `connect()` establishes transport/session state and should be idempotent where practical.
- `subscribe(SubscribeReq)` starts or updates delivery for one symbol and depth.
- `unsubscribe(SymbolId)` stops delivery for that symbol.
- `poll(&mut Vec<RawEvent>)` appends zero or more normalized events into the caller-owned buffer and returns the number appended.
- `health()` returns the latest transport/supervision state without mutating adapter state.
- `operational_status()` returns a typed point-in-time diagnostic snapshot and
  must not mutate adapter state or perform network I/O.

Normalization rules:

- adapters emit only [`RawEvent::Book`] and [`RawEvent::Trade`]
- provider-native protocol details stay inside the adapter implementation
- all emitted symbols, sequences, timestamps, and sides should already be normalized for runtime consumption

## AdapterConfig Reference

- `provider`: selects `Mock`, `Rithmic`, `Cqg`, or `Binance`.
- `credentials`: optional env-var references for providers that need authenticated bootstrap.
- `endpoint`: websocket or provider endpoint URI for live adapters.
- `app_name`: optional client or bridge identifier used in health metadata where supported.

[`CredentialsRef`] contains env-var names, not secret values:

- `key_id_env`: env var that stores the provider user/key id
- `secret_env`: env var that stores the secret/password/token

### TLS and Client Certificates

Binance, Rithmic, and CQG use the optional synchronous `tungstenite` WebSocket
client with the platform's native TLS implementation. CQG retains its
protobuf messages and login/session protocol; only its byte-stream WebSocket
transport is shared. TLS configuration is loaded when a connection is
established, never while polling or normalizing market data. System trust
roots are used by default; a provider-scoped `*_TLS_CA_FILE` uses only that
PEM trust bundle for the selected provider. Server certificate and hostname
verification remain enabled. Venue deployments may configure mutual TLS
through the existing environment variables:

| Variable | Meaning |
| --- | --- |
| `ORDERFLOW_TLS_CA_FILE` | PEM file containing the trusted CA bundle used for server verification |
| `ORDERFLOW_TLS_CLIENT_CERT_FILE` | PEM client certificate for mTLS |
| `ORDERFLOW_TLS_CLIENT_CHAIN_FILE` | Optional PEM intermediate chain sent with the client certificate |
| `ORDERFLOW_TLS_CLIENT_KEY_FILE` | PEM private key matching the client certificate |
| `ORDERFLOW_TLS_CLIENT_KEY_PASSWORD_ENV` | Name of an environment variable containing the private-key password |

Provider-specific variables take precedence over generic variables. Replace
`TLS` with `BINANCE_TLS`, `CQG_TLS`, or `RITHMIC_TLS` in the variable name, for
example `ORDERFLOW_CQG_TLS_CA_FILE`. This allows one process to connect to
multiple venues with different trust roots or client identities.

The configured paths must be readable regular files. The certificate and key
must be supplied as a pair; when present, the optional chain is appended in
PEM order. All three providers normalize the client private key through the
OpenSSL command-line tool at connection setup so PKCS#1, SEC1, PKCS#8, and
password-protected PEM inputs can be loaded by the platform TLS implementation.
The OpenSSL executable must be installed and available on `PATH` when using
client certificates. A password is passed as an
environment-variable reference (`-passin env:NAME`), not as its value. The
temporary normalized key buffer is overwritten after handoff to the TLS
identity constructor; this is best-effort memory hygiene, not a guarantee that
all copies of key material are erased. The TLS implementation retains the
identity for the connection. Do not disable hostname verification or use a
broad CA bundle as a substitute for the venue's documented trust chain.

### Shared WebSocket Transport Bounds

All three live providers use one standards-compliant WebSocket implementation
rather than handwritten handshake and frame code. It validates the server
upgrade response, emits masked client frames, processes fragmented messages
and protocol control frames, and rejects inbound frames or messages larger
than 1 MiB. Pathless Binance/Rithmic endpoints retain their existing `/ws`
request path, while pathless CQG endpoints use `/`; explicit paths and queries
are preserved. Transport
input is held in a 16-message bounded queue; outbound messages use a
64-message bounded queue and are limited to 1 MiB before enqueue. The queued
payloads therefore have a theoretical combined ceiling of approximately
80 MiB per connection (16 inbound plus 64 outbound maximum-size messages),
excluding one message being processed by a worker and socket/protocol buffers.
This preserves the existing Binance and Rithmic outbound message limit while
applying the same finite bound to CQG's binary messages. If the inbound queue
fills, the transport disconnects instead of continuing after silently losing a
feed message. If the outbound queue fills or a message exceeds its byte limit,
the low-level send operation returns an error without waiting for queue
capacity. Binance and Rithmic retain their existing adapter error handling.
CQG retains one pending subscription command per desired symbol, drains at most
16 commands per poll, and registers request correlation only after a frame is
accepted by the transport. The staged CQG command queue is coalesced per
desired symbol rather than bounded by a separate fixed global capacity. A full
transport queue leaves the command pending for a later poll and marks health
degraded until the session recovers. Reconnect rebuilds commands from the
active subscription set.
These internal limits do not change public
`MarketDataAdapter`, `BinanceAdapter`, `RithmicAdapter`, `CqgAdapter`,
`AdapterConfig`, or binding APIs.

The client is synchronous and feature-gated; it does not add Tokio to
`of_adapters`, `of_runtime`, or bindings. It owns dedicated read/write workers
for each live connection, while JSON decoding for Binance/Rithmic and
protobuf/session processing for CQG remain in their existing adapter paths.
The read and write workers serialize access to Tungstenite's protocol state;
reads have a 10 ms timeout, and a queued writer takes priority before the
reader begins another socket read. Sending returns after bounded queue
admission, not after a venue acknowledgment. A writer can still wait for an
already-running read to time out, so this implementation does not claim
sub-millisecond control-message latency.
This implementation is a transport correctness boundary, not a claim of
low-latency venue certification. CQG live network access remains opt-in via
`OF_ENABLE_LIVE_WS=1`; without it, the existing deterministic simulated path
is used.

Example mTLS setup:

```bash
export ORDERFLOW_CQG_TLS_CA_FILE=/run/secrets/cqg-ca.pem
export ORDERFLOW_CQG_TLS_CLIENT_CERT_FILE=/run/secrets/cqg-client.pem
export ORDERFLOW_CQG_TLS_CLIENT_CHAIN_FILE=/run/secrets/cqg-chain.pem
export ORDERFLOW_CQG_TLS_CLIENT_KEY_FILE=/run/secrets/cqg-client-key.pem
export ORDERFLOW_CQG_TLS_CLIENT_KEY_PASSWORD_ENV=CQG_TLS_KEY_PASSWORD
export CQG_TLS_KEY_PASSWORD='provided-by-your-secret-manager'
```

These settings are transport settings, not FIX credentials. They configure the
live WebSocket transports in `of_adapters` without changing existing
`AdapterConfig` struct literals or public method signatures. A separate FIX
transport owner can apply the same certificate policy when it constructs its
own socket; `of_fix` does not implicitly read these adapter variables.

## Health Semantics

[`AdapterHealth`] is the bridge between provider supervision and runtime quality decisions.

- `connected = true` means the transport/session is considered up
- `degraded = true` means the adapter is reconnecting, stale, or otherwise unhealthy enough for runtime quality gating
- `last_error` is the latest human-readable adapter failure if known
- `protocol_info` is provider-specific diagnostic text intended for logging and dashboards

## Factory Behavior

[`create_adapter`] is feature-gated.

- `ProviderKind::Mock` is always available.
- live providers require their Cargo feature to be enabled.
- requesting a provider without its feature returns [`AdapterError::FeatureDisabled`].
- missing endpoint or credential references return [`AdapterError::NotConfigured`].

## Choosing an Adapter

- Use [`MockAdapter`] for deterministic tests, replay, and CI.
- Use `Rithmic` or `CQG` when an authenticated futures feed is needed.
- Use `Binance` when a public crypto depth/trade feed is sufficient.
- Keep provider-specific auth, transport, and reconnect tuning out of runtime code and inside the adapter layer.

## Create an Adapter

```rust
use of_adapters::{create_adapter, AdapterConfig, ProviderKind};

let cfg = AdapterConfig {
    provider: ProviderKind::Mock,
    ..Default::default()
};

let mut adapter = create_adapter(&cfg).expect("adapter");
adapter.connect().expect("connect");
assert!(adapter.health().connected);
```

## Mock Adapter for Tests and Replays

[`MockAdapter`] is useful for deterministic tests and simulation pipelines:

```rust
use of_adapters::{MarketDataAdapter, MockAdapter, RawEvent, SubscribeReq};
use of_core::{Side, SymbolId, TradePrint};

let symbol = SymbolId {
    venue: "SIM".to_string(),
    symbol: "TEST".to_string(),
};

let mut adapter = MockAdapter::default();
adapter.connect().expect("connect");
adapter.subscribe(SubscribeReq {
    symbol: symbol.clone(),
    depth_levels: 10,
}).expect("subscribe");

adapter.push_event(RawEvent::Trade(TradePrint {
    symbol,
    price: 100,
    size: 1,
    aggressor_side: Side::Ask,
    sequence: 1,
    ts_exchange_ns: 1,
    ts_recv_ns: 2,
}));

let mut out = Vec::new();
let n = adapter.poll(&mut out).expect("poll");
assert_eq!(n, 1);
assert_eq!(out.len(), 1);
```

## Error Handling

All adapter operations return [`AdapterResult<T>`] with [`AdapterError`], covering:

- disconnected state
- missing configuration
- provider feature not enabled at build time
- provider-specific operational errors

## Subscription Semantics

- [`SubscribeReq::depth_levels`] is advisory and provider-dependent; mock and depth-aware providers use it directly.
- repeated subscribe calls for the same symbol should be treated as update-or-refresh, not as a duplicate stream request.
- unsubscribe should remove future delivery for that symbol, but does not retroactively clear already-polled events from the caller buffer.

## Real-World Use Cases

### 1. Bridge a proprietary broker or exchange feed

If you already have SDK access for a venue that Orderflow does not support,
implement [`MarketDataAdapter`] and normalize that SDK’s messages into
[`RawEvent`].

### 2. Simulate live behavior in tests

Use [`MockAdapter`] to feed deterministic `BookUpdate` and `TradePrint` events
into `of_runtime` without network dependencies.

### 3. Build a gateway process

Run your provider-specific adapter in one process and expose normalized output
to downstream strategy or runtime layers. This keeps transport complexity out
of the strategy code.

## How To Create Your Own Adapter

The minimum implementation steps are:

1. define a struct that owns connection state, subscriptions, and any pending event queue
2. implement [`MarketDataAdapter`] for that struct
3. normalize provider payloads into [`RawEvent::Book`] and [`RawEvent::Trade`]
4. expose meaningful health through [`AdapterHealth`]
5. add factory/config wiring if you want the adapter selectable via [`create_adapter`]

Important design rules:

- keep emitted prices and sizes integer-normalized
- preserve provider sequence numbers whenever available
- preserve both exchange and local receive timestamps
- keep reconnect/backoff logic in the adapter, not in strategy code
- emit only normalized events from the public surface

## Detailed Example: Custom Adapter Skeleton

```rust
use of_adapters::{
    AdapterHealth, AdapterResult, MarketDataAdapter, RawEvent, SubscribeReq,
};
use of_core::{BookAction, BookUpdate, Side, SymbolId, TradePrint};

#[derive(Default)]
struct DemoAdapter {
    connected: bool,
    subscribed: Vec<SymbolId>,
    queue: Vec<RawEvent>,
}

impl DemoAdapter {
    fn on_trade_message(&mut self, symbol: &SymbolId, price: i64, size: i64, side: Side, seq: u64) {
        self.queue.push(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price,
            size,
            aggressor_side: side,
            sequence: seq,
            ts_exchange_ns: 10,
            ts_recv_ns: 20,
        }));
    }

    fn on_book_message(&mut self, symbol: &SymbolId, level: u16, price: i64, size: i64, seq: u64) {
        self.queue.push(RawEvent::Book(BookUpdate {
            symbol: symbol.clone(),
            side: Side::Bid,
            level,
            price,
            size,
            action: BookAction::Upsert,
            sequence: seq,
            ts_exchange_ns: 10,
            ts_recv_ns: 20,
        }));
    }
}

impl MarketDataAdapter for DemoAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        self.connected = true;
        Ok(())
    }

    fn subscribe(&mut self, req: SubscribeReq) -> AdapterResult<()> {
        self.subscribed.push(req.symbol);
        Ok(())
    }

    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        self.subscribed.retain(|s| s != &symbol);
        Ok(())
    }

    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        let n = self.queue.len();
        out.extend(self.queue.drain(..));
        Ok(n)
    }

    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: self.connected,
            degraded: false,
            last_error: None,
            protocol_info: Some(format!("subs={}", self.subscribed.len())),
        }
    }
}
```

## Datagram fixture replay

`DatagramFixtureReplay` feeds caller-owned raw datagrams into a reusable receive
buffer in fixture order, without sockets, timing, allocation, or payload decoding.
Construct a `DatagramBatch` first to enforce packet-count, per-packet byte, and
total-byte budgets. `next_into` returns the delivered length, distinguishes empty
packets from end of input, and preserves both cursor and destination on a buffer
size error. Retry with a larger buffer to receive the same complete packet.

`rewind` restarts the fixture cursor; reset downstream profile state separately
for an independent replay. Malformed packets, duplicates, and gaps are delivered
unchanged so the production decoder and admission boundary decide their outcome.
This Rust-only helper does not load capture files, replay stream chunks or
WebSocket messages, simulate arrival times, or establish certification readiness.
See the public type's runnable example and `tests/datagram_fixture_replay.rs` for
the CME duplicate, malformed-input, gap, and recovery-pending workflow.

## Timed datagram fixture replay

`TimedDatagramFixtureReplay` schedules the same bounded caller-owned datagrams
using a borrowed slice of nondecreasing `Duration` offsets. Supply elapsed time
from a host-owned replay origin to `poll_into`; it returns
`TimedDatagramReplayDecision::Waiting`, `Delivered`, or `EndOfInput`. Equal
offsets represent bursts: repeat with the same elapsed sample to deliver each
due packet in fixture order. Late polls preserve each packet's scheduled offset
and never skip or reorder data. Empty datagrams remain real deliveries.

The host controls clock sampling and wakeups. Construction, polling, cloning
and `rewind` allocate nothing and perform no I/O or sleeping. Existing
`DatagramBatch` count/byte budgets still apply. `next_offset` supports scheduling
and `last_elapsed` exposes the last successful poll's clock anchor.

`TimedDatagramReplayError` reports mismatched schedule lengths, reversed
schedule offsets, clock regression, or an undersized receive buffer. Rejected
polls preserve the entire destination, packet cursor and clock anchor; a failed
late delivery can therefore be retried at an earlier elapsed sample valid
against the prior successful anchor. Successful waits and EOF record the clock
sample. EOF is stable for nondecreasing samples. `rewind` resets both cursor and
clock anchor; reset downstream channel/book state separately for a fresh run.
Clones keep independent cursor/clock state over the same immutable fixtures.

This Rust-only timing slice does not load capture files, interpret timestamps
from file formats, replay stream/WebSocket chunks, or establish certification
readiness. See the public type's runnable example and
`tests/timed_datagram_replay.rs` for punctual/late CME fault replay, burst/empty
packets, atomic failures, rewind and maximum-duration boundaries.

## Datagram capture files

`DatagramCapture` loads the versioned Orderflow datagram fixture container with
`open(path, limits)` or `read_from(reader, limits)`. `write_datagram_capture`
encodes a bounded `DatagramBatch` and its nondecreasing `Duration` offsets.
`DATAGRAM_CAPTURE_MAGIC` and `DATAGRAM_CAPTURE_VERSION` identify version 1:

| Part | Layout |
| --- | --- |
| File header (16 bytes) | Eight bytes `OFDGCAP\0`, little-endian `u32` version 1, little-endian `u32` record count |
| Record header (16 bytes) | Little-endian `u64` elapsed seconds, `u32` nanoseconds, `u32` payload length |
| Record body | Exactly the declared number of unchanged packet bytes |

Empty packets and empty captures are valid. Nanoseconds must be below one
billion and offsets must not decrease; equal offsets preserve bursts. Unknown
versions, incomplete headers/bodies, and bytes after the declared records are
rejected. Count, per-packet and aggregate payload limits use the existing
`DatagramBatchLimits` contract. Payloads grow in read chunks instead of reserving
a claimed payload length before bytes arrive. Budgets cover logical payload
bytes and record counts; allocation overhead and fixed I/O scratch are additional.

The loaded object owns its packet storage and validated offsets. Borrow its
packets with `datagrams()`, collect references into caller-owned storage, and
construct `DatagramBatch` and `TimedDatagramFixtureReplay` using `limits()` and
`offsets()`. The public type's executable example demonstrates the complete
encode/load/timed-replay path. File parsing and allocation occur before replay;
the existing borrowed replay path remains allocation-free.

Loading returns only a fully validated capture. On failure, source reads are
not rolled back. Writer validation finishes before output begins; an I/O error
can still leave a written prefix. Hosts own buffering, deadlines, flush/sync and
atomic-file publication. The loader expects a finite container and checks EOF,
so an open live stream may block. Elapsed offsets are supplied by the recorder;
wall-clock origins, channel/feed provenance, and broader stream/WebSocket
capture workflows remain host-owned. See `tests/datagram_capture.rs` for golden
format bytes, hostile/truncated input, short/failing I/O, ownership, and native
file-to-CME replay evidence. The filesystem case runs natively; eight in-memory
cases also run under Miri.

## Byte-stream fixture replay

`StreamFixtureReplay` replays borrowed byte-stream chunks through a reusable
receive buffer without allocating or performing I/O. Construct a `DatagramBatch`
first to apply the shared count, per-chunk size and total-byte budgets; this
cursor interprets each entry as an arbitrary recorded stream chunk.

Each call delivers at most one chunk or its next fitting prefix. Smaller receive
buffers split chunks without losing bytes, and adjacent chunks are never
coalesced. `Some(0)` consumes a recorded empty chunk; only `None` denotes EOF.
An empty receive buffer fails on nonempty input without advancing the cursor.
Delivered prefixes leave the rest of the receive buffer untouched.

`remaining_chunks()` includes partially consumed and empty chunks;
`remaining_bytes()` counts undelivered bytes. Cloning copies the current position
independently; `rewind()` restarts only the replay cursor. Hosts retain ownership
of downstream framing/session state and must validate framing completeness at
EOF. Host-timed delivery is available through `TimedStreamFixtureReplay` below;
stream and typed WebSocket capture files are described below.
See `tests/stream_replay.rs` for every-split SoupBinTCP reassembly, truncated EOF
and repair, empty chunks, retry guarantees and independent cursor state.

## Host-timed byte-stream replay

`TimedStreamFixtureReplay` composes the stream cursor with one nondecreasing
`Duration` offset per recorded chunk. The host supplies elapsed samples relative
to its replay origin. Polling returns `Waiting`, `Delivered`, or `EndOfInput`
without sleeping, performing I/O, or allocating. Equal offsets allow bursts;
late chunks retain their recorded offsets and are delivered in fixture order.

Partial reads retain the current chunk's offset until its final byte is consumed.
Repeat polls at the same elapsed sample to drain due prefixes and bursts. Each
poll touches at most one chunk, including recorded empty chunks, and leaves the
receive buffer's unused tail unchanged. Empty buffers can wait, consume empty
chunks or observe EOF; a due nonempty chunk requires a nonempty buffer.

Clock regressions and buffer errors preserve the entire destination, byte cursor
and previous successful clock sample. Successful waits and EOF advance only the
clock anchor. `rewind()` clears that anchor and restarts all chunks without
resetting downstream state. Clones independently retain byte position and clock.
The full `Duration` range is supported without timestamp arithmetic. Remaining
chunk/byte counts and the next offset expose backlog independently of due times.
See `tests/timed_stream_replay.rs` for retry guarantees, boundary times and
punctual/late SoupBinTCP reassembly with partial and empty chunks. Hosts still
own replay clocks and downstream EOF/session validation.

## Stream capture files

`StreamCapture::open(path, limits)` and `read_from(reader, limits)` load owned
chunks and arrival offsets for `TimedStreamFixtureReplay`. `write_stream_capture`
writes validated borrowed chunks and schedules without allocating. Stream and
datagram containers share a bounded record codec but use distinct signatures;
each loader rejects the other transport's format.

Version 1 begins with `OFSTCAP\0`, little-endian `u32` version and record count.
Each record stores little-endian `u64` elapsed seconds, `u32` nanoseconds, `u32`
chunk length and the unchanged chunk bytes. Offsets must be nondecreasing and
nanoseconds below one billion. Empty chunks, equal-offset bursts, maximum
`Duration` offsets and empty captures are valid; unknown versions and trailing
bytes are rejected. Chunks may split or coalesce protocol frames.

`DatagramBatchLimits` supplies count, per-chunk and aggregate payload budgets.
Metadata is reserved only after count validation; payloads grow after bounded
successful reads rather than immediately reserving a declared hostile length.
`StreamCaptureError::Container` exposes typed format/I/O errors through
`CaptureContainerError`; shared limit errors retain the datagram batch names.
The loader returns only complete validated data, independently owned from input.

Writer validation leaves output untouched. I/O failures can leave a written
prefix, and failed reads do not roll back consumed bytes. Hosts own deadlines,
buffering, flush/sync and atomic-file publication. The finite-container EOF check
may block on an open live stream. The format records delivery chunks and elapsed
offsets, without direction, connection identity, wall-clock origin or WebSocket
envelopes. Hosts keep that context separately and validate downstream framing.
See `tests/stream_capture.rs` for literal format bytes, rejection boundaries,
ownership, writer failure guarantees and native file-to-timed-SoupBinTCP replay.

## Timed WebSocket message replay

`TimedWebSocketFixtureReplay` replays complete data and control messages through
a caller-owned receive buffer. Supply a budget-validated `DatagramBatch`, one
`WebSocketFixtureMessageKind` tag and one nondecreasing `Duration` offset per
payload. Shared batch limits apply to message count, per-message bytes and total
payload bytes. Construction validates tag counts and text UTF-8 before schedule
validation. Binary payloads stay opaque; malformed JSON is preserved as text for
parser fault tests.

The existing datagram scheduler supplies whole-message copying, bursts and late
delivery. Polling returns `Waiting`, `Delivered { length, kind, offset }`, or
`EndOfInput`; empty text and binary messages remain deliveries. An undersized
buffer never receives a partial message. Clock and buffer errors preserve the
entire destination, cursor and prior successful clock sample. Successful waits
and EOF update only the clock anchor. Full `Duration` offsets are supported.
Clones retain independent position/time, and `rewind()` permits a fresh origin.
Construction and replay allocate nothing and perform no I/O or sleeping.

These fixtures represent complete messages after transport reassembly. They do
not encode wire-frame fragmentation/masking or transport disconnect/reconnect
events or capture files. Hosts dispatch by tag and own downstream parser state;
delivery cannot be rolled back after a parser error. Scheduled arrival offsets
are metadata and do not rewrite payload exchange timestamps or parser receive
time policy. Binance's `replay_raw_messages` keeps its receive timestamps at zero;
fixtures need explicit exchange timestamps for fully deterministic event output.
See `tests/websocket_replay.rs` for Unicode/binary/empty messages, prevalidation,
retry guarantees and punctual/late Binance event and parse-error equivalence.

## WebSocket message capture files

`WebSocketCapture::open(path, limits)` and `read_from(reader, limits)` load owned
complete text/binary messages, validated types and arrival offsets.
`write_websocket_capture` writes a bounded payload batch, type tags and schedule
without allocating. Collect `payloads()` references into a `DatagramBatch`, then
pass it with `kinds()` and `offsets()` to `TimedWebSocketFixtureReplay`.

Version 1 begins with `OFWSCAP\0`, little-endian `u32` version and record count.
Each record stores little-endian `u64` elapsed seconds, `u32` nanoseconds, `u32`
payload length, one kind byte (`1` text, `2` binary), then unchanged payload
bytes. Payload length excludes the kind byte. Unknown types/versions and trailing
bytes are rejected; text must be UTF-8, while binary stays opaque. Equal offsets,
empty messages, empty captures and the full `Duration` range are supported.
Datagram, stream and WebSocket loaders reject each other's signatures.

Shared `DatagramBatchLimits` bound message count, per-message bytes and total
payload bytes. Container checks precede type/text validation; only a complete
validated capture is returned. Tags and other metadata consume additional
count-bounded storage, with allocator overhead beyond logical payload budgets.
Type/text/schedule/format-width writer validation happens before any output.
I/O errors can leave a written prefix; consumed input is not rolled back.
Hosts own deadlines, buffering, flush/sync and atomic publication. The finite
container EOF check may block on an open live stream.

This format records complete application messages after transport reassembly.
Direction, connection identity, wall-clock origins and transport disconnect/reconnect events
remain outside this format. Payload syntax and exchange
timestamps are unchanged; hosts dispatch by kind and apply downstream parser
policy. See `tests/websocket_capture.rs` for literal bytes, unknown/invalid input,
truncation, every writer failure boundary and native file-to-timed-Binance replay.

## WebSocket Ping/Pong capture and replay

`WebSocketFixtureMessageKind::Ping` and `Pong` retain complete opaque control
payloads through the existing capture and timed replay APIs. Version-1 capture
tags are `3` for Ping and `4` for Pong; existing text/binary records retain their
bytes and tags. Unknown tags still fail closed. Older readers reject new tags.

Payloads may be empty or contain arbitrary bytes, up to the 125-byte control
limit in [RFC 6455 §5.5](https://www.rfc-editor.org/rfc/rfc6455.html#section-5.5).
The shared fixture validator checks that limit before creating a replay or
calling a writer, and before publishing a loaded capture. Data messages retain
their configured byte budgets independently of the control limit.

Replay preserves unsolicited Pong, repeated Ping and interleaved data/control
messages in fixture order. It generates no responses, filters no controls and
performs no heartbeat/session policy. The host dispatches by kind and owns
response correlation and connection state. Clock/buffer errors preserve cursor,
destination and clock anchor for controls just as for data. See
`tests/websocket_control.rs` for literal tags, empty/maximum/oversized payloads,
mixed fault replay and rejected-file/writer guarantees. Close payloads are
described below; transport connection events remain separate work.

## WebSocket Close capture and replay

`WebSocketFixtureMessageKind::Close` uses capture tag `5`. Its payload is either
empty or a two-byte network-order status followed by a UTF-8 reason, within the
125-byte total control limit. `WebSocketFixtureClose::decode` returns a borrowed
view with `code()` and `reason()`, without allocating or modifying input.
Empty payloads return no code and an empty reason. A one-byte payload is invalid.

The decoder follows the payload structure in
[RFC 6455 §5.5.1](https://www.rfc-editor.org/rfc/rfc6455.html#section-5.5.1).
Its supported codes are `1000..=1003`, `1007..=1014` and `3000..=4999`, covering
assigned standard codes and application/private ranges in the
[IANA registry](https://www.iana.org/assignments/websocket#close-code-number).
Reserved sentinel values and unassigned standard/extension codes are rejected;
this decoder does not infer negotiated extensions or endpoint-role policy.

The same decoder validates Close payloads before replay construction, before
writer output and before loaded capture publication. Invalid size, code and
reason errors remain typed and retain the message index through replay errors.
Close payloads are preserved unchanged. A Close delivery does not establish a
completed handshake, close a socket, generate a response or end replay: later
fixture records remain available for host fault tests. Only exhaustion returns
`EndOfInput`. Hosts own session and transport shutdown policy. See
`tests/websocket_control.rs` for byte-order/code/UTF-8 boundaries, borrowed views,
literal capture tags, retry guarantees and post-Close record preservation.

## Timed WebSocket session-event replay

`TimedWebSocketSessionReplay` combines existing data/control messages with
`WebSocketSessionEventKind::{Connected, Disconnected, ConnectFailed}` observations.
Supply a bounded `DatagramBatch`, event kinds and nondecreasing elapsed offsets.
`Connected` requires an empty payload. Disconnection and failed-connect payloads
are optional UTF-8 diagnostics under the same per-event/aggregate byte budgets.
Message payloads reuse the existing text, binary, Ping/Pong and Close validators.

Polling returns `WebSocketSessionReplayDecision::{Waiting, Delivered, EndOfInput}`.
Complete payloads and kinds are preserved, including empty markers, duplicate
observations and messages recorded outside a connected interval. A disconnection
or Close message does not end replay. No lifecycle order is enforced or repaired;
the host dispatches observations and owns connection/heartbeat/retry/parser policy.
Failed-connect events do not imply an earlier established connection.

The existing whole-record scheduler supplies bursts, late delivery and the full
`Duration` range without allocation, I/O or sleeping. Clock/buffer errors preserve
the entire destination, event position and previous clock anchor. Successful
waits and EOF update only the clock sample. Cloning retains independent position
and time; rewind restarts only the trace and its clock origin. No connection ID,
direction or wall-clock mapping is inferred. See `tests/websocket_session_replay.rs`
for validation/retry boundaries and punctual/late reconnect traces dispatched to
the real `WebSocketPolicyState`. Session-event capture files are described below.

## WebSocket session-event capture files

`WebSocketSessionCapture::open(path, limits)` and `read_from(reader, limits)`
load owned message/lifecycle payloads, kinds and elapsed offsets.
`write_websocket_session_capture` validates all inputs before allocation-free
output. Collect `payloads()` references into a bounded `DatagramBatch`, then
pass it with `kinds()` and `offsets()` to `TimedWebSocketSessionReplay`.

Version 1 uses the distinct `OFWSEVT\0` signature and the existing tagged record
layout: little-endian `u32` version/count, then records with `u64` seconds, `u32`
nanoseconds, `u32` payload length, one kind byte and unchanged payload. All
container integers are little-endian. Message tags `1..=5` retain their existing
mapping; `16` means Connected, `17` Disconnected and `18` ConnectFailed. Payload
length excludes the tag. Message-only and session loaders reject each other's
signatures. Unknown versions/tags, trailing bytes and invalid event payloads fail
before publication; only complete validated captures are returned.

Shared count/per-event/total payload budgets bound loading, including diagnostics;
count-bounded metadata and allocator overhead are additional. Writer validation
leaves output untouched; I/O failures may leave a prefix. Failed reads do not
rewind input. Hosts own deadlines, buffering, flush/sync and atomic publication;
the finite-container EOF check may block on a live stream. Reopen from the origin
after a failed load. Rewind resets a replay cursor and clock, while the host must
independently reset downstream policy when restarting a trace.

See `tests/websocket_session_capture.rs` for literal lifecycle and message tags,
ownership, every truncated prefix, reopening valid input, repeated replay,
identity/validation/budget failures and native file-to-punctual/late reconnect
policy evidence. Session traces remain single host-defined event sequences;
connection identity, direction, wall-clock mapping and live recording hooks are
external context. Capture/replay does not implement transport or retry policy.

## Coordinated Nasdaq metadata

With `nasdaq_itch`, `ItchMetadataState` composes Stock Directory, Trading Action,
Reg SHO, System Event and MWCB observations under one explicit generation.
Construction preallocates locate/provenance tables; admission and copied queries
allocate nothing. Generation IDs strictly increase. Rebuild resets all metadata,
receive-time evidence and barriers together, retaining the existing standalone
codec/table APIs. The coordinator accepts both canonical 25-byte and compatible
legacy 26-byte `H` payloads through the existing decoder.

```rust
# #[cfg(feature = "nasdaq_itch")]
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use of_adapters::{ItchMetadataComponent, ItchMetadataGeneration, ItchMetadataOrigin,
    ItchMetadataPolicy, ItchMetadataState, ItchMetadataUnknownPolicy};
let policy = ItchMetadataPolicy::new(
    &[ItchMetadataComponent::TradingAction, ItchMetadataComponent::SystemEvent],
    None, ItchMetadataUnknownPolicy::BlockObserved);
let mut metadata = ItchMetadataState::new(policy);
metadata.begin_generation(ItchMetadataGeneration::new(
    1, *b"SESSION001", 1, ItchMetadataOrigin::Live)?, 0)?;
// Feed every sequenced application payload through admit_payload, including
// nonmetadata messages, then check snapshot/ready_barrier for each locate.
assert!(metadata.ready_barrier(1, 0).is_err());
# Ok(())
# }
# #[cfg(not(feature = "nasdaq_itch"))]
# fn main() {}
```

Directory is always required. `ItchMetadataPolicy::default()` requires all six
components; hosts explicitly select optional controls, particularly MWCB status
which may be absent. A missing status never becomes a synthetic no-breach value.
Unknown required control bytes always block readiness. Optional unknowns follow
`BlockObserved` or `AllowOptional`. Raw directory attributes/control codes remain
available; this policy interprets unknown states only in `H`/`Y`/`S`/`W` enums.

Optional maximum age applies to each required observation's original host receive
time, inclusively at the limit. Static metadata need not be retransmitted
periodically: choose TTLs for the actual source/recovery contract. Duplicates and
unrelated messages never refresh metadata evidence. Copied snapshots preserve
common generation/session/origin, per-component sequence/time and the exact
policy used. Exchange timestamps since midnight are retained as raw observations.

For retained/retransmitted payloads, `admit_observed_payload` separates original
receipt time from the monotonic host admission clock. Original receipts can be
out of application order; neither replay nor duplicates refresh metadata age.
The existing `admit_payload` keeps its single-clock behavior. Ready snapshots
expose `freshness_deadline_ns`, the earliest representable exclusive expiry of
required evidence, and barriers expose their actual `metadata_revision` sequence.
Combine that expiry with host permission deadlines and revalidate the owner-bound
barrier; absence of a finite expiry does not grant readiness or permission.

Gaps, conflicting repeats, intraday directory remaps, sequence exhaustion, late
start-of-messages and end-of-messages close the generation until explicit rebuild.
Host-observed disconnects can call `invalidate()`. Malformed/stale/time-regressing
input returns an error without mutation; callers can then invalidate and recover.
Exact immediate duplicates are idempotent. Input after invalidation cannot reopen
readiness. See the [Nasdaq specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification.pdf)
for the source lifecycle and day-scoped locate rules.

`ready_barrier` proves metadata requirements for one locate, owner and generation.
Consumers call `validate_barrier` immediately before handoff and inspect its
policy against their own requirements. New metadata conservatively obsoletes all
older barriers; unrelated payloads advance continuity without obsoleting them.
Validation rechecks freshness and invalidation. Known halts, restrictions and
breaches remain observed facts even when metadata is complete: this barrier
asserts neither trading permission nor normalized-book readiness. Live service
recovery, normalization and runtime/OMS consumer enforcement are separate owners.

## Owned CME packet recovery

`CmeMdpBufferedRecovery` owns one channel/generation, a fixed registered set of
`CmeMdpMbpRecoverySession` books and bounded complete-packet bytes/descriptors.
`CmeMdpRetentionLimits` independently bounds retained packet count, retained
bytes, accepted datagram length and instrument count. Construction reserves all
owner storage. Candidate copying scales with configured book count/depth; host
decoders control their own work and must use the selected schema's limits.

Canonical CME `MsgSize` includes the two-byte size field itself, as specified by
[CME's SBE Message Header](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457325932).
Use `CmeMdpUdpPacket::wire_messages`, `CmeMdpAdmittedPacket::wire_messages` and
`CmeMdpChannelSequencer::admit_wire_bytes` / `admit_wire_packet`. These validate
every frame/fixed root before admission. Existing `messages()` iterators retain
their legacy generic-prefix convention (size excludes the prefix); existing
admission methods retain lazy-message semantics. No ambiguous auto-detection is
performed. The new owned recovery boundary always uses canonical wire framing.

```rust
use of_adapters::{CmeMdpBufferedRecovery, CmeMdpMbpRecoverySession,
    CmeMdpRetentionLimits};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut initial = CmeMdpMbpRecoverySession::<10>::new(12345, 10)?;
// Supply a genuinely trusted book/boundary in a live host; this example is empty.
initial.mark_live(100, 40, 1_000)?;
let mut owner = CmeMdpBufferedRecovery::new(310, 1, 100, &[initial],
    CmeMdpRetentionLimits::new(1024, 4 * 1024 * 1024, 64 * 1024, 16)?)?;
owner.begin_recovery()?;
assert_eq!(owner.retained_packets(), 0);
# Ok(())
# }
```

`on_packet_with` receives an exact-profile decoder callback. Iterate canonical
messages, validate the deployed schema/layout with the existing MBP decoder,
and submit every applicable row to `CmeMdpPacketApplication::observe_entry`.
`contains_instrument` supports explicit filtering to the registered book scope.
Returning `Ok(())` asserts complete application acceptance; propagate decoder
errors. Checked-entry errors poison the transaction even if accidentally ignored.
Callbacks are statically dispatched and must be deterministic/idempotent without
external publication: recovery invokes them for capture validation and replay.

Live packets apply to candidate books first. A channel/instrument gap retains
the entire offending packet and closes every registered book, rolling back any
other candidate rows in that packet. Capture accepts sorted out-of-order backfill.
Exact retained copies merge A/B source evidence without consuming another slot;
differing complete bytes, including gateway timestamps, fail closed. Count/byte
overflow preserves prior retained packets and returns an explicit `Failed`
outcome. No failed generation implicitly returns to live.

Prepare decoded snapshots through `prepare_snapshot`, then pass exactly one
owner/generation-bound plan per registered instrument to `recover_with_snapshots`.
The owner stages capture boundaries, validates each snapshot, proves continuous
packet coverage above the minimum snapshot anchor and applies only newer
per-instrument updates. Quiet books use admitted channel progress without fake
`RptSeq`/event-time updates. Equality-time checks use the last instrument row at
a packet boundary, so earlier rows in that same covered packet are not falsely
reapplied or rejected. Required instrument `RptSeq` gaps remain closed.

Only complete accepted replay publishes all books/channel and clears retained
storage. Any decode/book/time/sequence rejection, including a late replay failure,
leaves all published books and retained bytes available for retry. Pending
snapshots publish nothing. External callback effects cannot be rolled back.
`reset_from_live` is an explicit new-generation replacement using trusted live
books; only successful reset discards retained data and invalidates old plans.
This component owns retention/application, while sockets, recovery scheduling,
wire-snapshot ingestion and normalized runtime events remain separate contracts.

## Bounded HTTP snapshot fetching

`transport::HttpTransport` executes one owned HTTP/1.0/1.1 request against an
explicitly resolved peer. HTTPS uses `HttpEndpoint::https` and the existing
`transport-tls` opt-in; the TLS verification name also determines the HTTP Host.
Certificate and hostname verification remain enabled, with optional explicit
roots/client identity supplied through `TransportTlsConfig`.

```rust
use of_adapters::transport::{HttpEndpoint, HttpLimits, HttpMethod, HttpRequest,
    HttpTransport, TransportCancellation, TransportControl};
use std::time::Duration;
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let endpoint = HttpEndpoint::http("127.0.0.1:8080".parse()?, "localhost", 8080)?;
let mut request = HttpRequest::new(HttpMethod::Get, "/snapshot?symbol=ABC")?;
request.add_header("Accept", b"application/json")?;
let limits = HttpLimits::new(16 * 1024, 128, 1024 * 1024, 2 * 1024 * 1024)?;
let control = TransportControl::new(Duration::from_secs(5),
    TransportCancellation::default())?;
// Execute when the host has started its snapshot service:
// let response = HttpTransport.execute(&endpoint, &request, limits, &control)?;
// assert_eq!(response.status(), 200);
# let _ = (endpoint, request, limits, control, HttpTransport);
# Ok(())
# }
```

The same absolute deadline/cancellation covers connection, verified TLS handshake,
request writes and response parsing. Counts bound aggregate metadata (interim
heads, final headers, chunk extensions and trailers), fields, request/response
content and incoming HTTP plaintext. At most eight interim responses are accepted.
Wire lookahead consumes at most one byte beyond its cap to distinguish EOF from
excess input. Status codes, including redirects and errors, are returned as data.
Only complete bounded responses are published; rejected request mutations preserve
prior content. Confirmed-write counters do not establish remote rollback or safe
retry. Debug/errors redact targets, origins, fields, credentials and content.

Framing follows [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html) and
[HTTP semantics](https://www.rfc-editor.org/rfc/rfc9110.html): strict CRLF,
validated length (identical duplicate decimal values permitted), chunk extensions
and separate validated trailers, interim responses and HEAD/204/304 semantics.
Conflicting length/transfer framing, prohibited trailers and unsupported codings
fail closed. Plain HTTP also accepts close-delimited bodies. HTTPS content must
have Content-Length or chunked framing, because portable native TLS does not
expose proof of authenticated EOF; close-delimited HTTPS is rejected even after
a clean shutdown. Bodyless HTTPS responses do not require content framing.

Requests use origin-form targets, controlled Host/length/connection/encoding
fields and owned bounded content. The executor requests identity content encoding
and does not decompress, follow redirects, retry, pool, upgrade protocols, inspect
proxy environment variables or resolve DNS. Each outcome releases its connection.
Hosts own endpoint authorization, credential selection, status/schema validation
and recovery scheduling; venue-specific snapshot integration remains separate.

## Binance REST bootstrap and automatic depth recovery

With the `binance` feature, `binance::BinanceSnapshotAdapter` composes the existing
WebSocket adapter, bounded HTTP transport and price-keyed reconciler into the same
`MarketDataAdapter` runtime contract. Existing provider factories and the standalone
supplied-snapshot API retain their behavior. The service is selected explicitly by
Rust hosts; it is not a new legacy provider enum variant or C configuration schema.
The constructor's rustdoc example assembles local gateways without network I/O.

Supply a resolved `HttpEndpoint`, existing WebSocket `AdapterConfig` and validated
`BinanceSnapshotPolicy`. HTTPS requires explicit `transport-tls` and verified
Host/certificate identity; missing backend support is rejected before connecting.
REST paths are fixed to `/api/v3/depth`; canonical Binance symbol identifiers are
percent-encoded as UTF-8. Subscription identity uses the exchange's exact symbol
spelling/case. Controls/quotes/backslashes are rejected before WebSocket command
construction. Requested depth must fit both the retained level cap and REST limit.
The configured REST limit supports 1..=7500, subject to retained capacity; its default
is min(level capacity,1000). Choose retained capacity with room for subsequently
observed prices; exceeding it fails the symbol closed instead of silently pruning
known levels. Retained depth remains a bounded view: quantities outside
the initial snapshot limit are unknown until the exchange updates those prices.

The service first captures stream ranges, then starts one owned HTTP worker while
polling continues to retain increments. Snapshots behind the first captured `U`
are retried within attempt/deadline budgets. A valid snapshot without a bridging
increment stays private. Complete replay publishes only the final rank projection.
Live input also stages candidates across each bounded poll batch, so a late gap
cannot commit an un-emitted prefix or lose downstream rank changes. Gaps close only
the affected book's readiness and automatically start a fresh capture/fetch/replay
generation; other ready books may continue. Subscriptions, reconnects and explicit
cancellation revoke obsolete HTTP generations. No stale response can revive them.

REST behavior follows [Binance's depth endpoint and IP limits](https://github.com/binance/binance-spot-api-docs/blob/master/rest-api.md)
and [local-book reconciliation procedure](https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md#how-to-manage-a-local-order-book-correctly).
HTTP error/status retries are bounded. Numeric `Retry-After` applies to the entire
REST scheduler, including other symbols and WebSocket reconnects; IP-wide backoff
is never bypassed by switching symbols. Missing, ambiguous, nonnumeric or over-budget
backoff directives block further REST scheduling instead of guessing an earlier
retry. Already-ready WebSocket books may continue. Hosts coordinate this owner's
REST budget with other processes sharing the IP; no exchange certification is inferred.

Policy independently bounds input messages per poll, JSON bytes, queued events,
active symbols, retained message count and aggregate retained raw/snapshot bytes.
One bounded HTTP response and one bounded inbound batch are transient additions;
JSON decoding and candidate books allocate within input/level/symbol bounds. Request
timeouts cap individual HTTP calls; generation deadlines cover quiet streams,
retries and replay, with checks before publication. A malformed/unready symbol
publishes no new book. Global connection/budget/worker errors leave caller output
and accepted book contents unchanged; diagnostic readiness closes. Trades retain
the underlying adapter behavior and are independent of depth recovery readiness.

Poll regularly to advance scheduling. `snapshot_status`, `depth_ready`,
`depth_snapshot`, `retained_messages`, `retained_bytes` and `rest_blocked` expose
progress without raw payloads. Accepted books remain diagnostic during recovery;
check readiness before using them as live data. Errors preserve their underlying
HTTP/TLS cause even after attempts are exhausted. Failed symbols stay closed for their generation; an explicit resubscription or a
fresh WebSocket generation can restart them. A terminal owner requires reconstruction. `cancel` and Drop cancel
and join the single worker; an OS connect may take its remaining configured request
timeout before observing cancellation. No detached retry tasks remain.

## Atomic Binance snapshot replay

In opt-in reconciled mode, `BinanceAdapter::install_depth_snapshot_with_replay`
validates a supplied REST snapshot and borrowed `BinanceDepthReplayMessage` input
in receive order, then publishes only one final price-rank projection. Every
newer range must bridge the next required ID; covered messages are still fully
validated. At least one bridging increment is required. A valid snapshot without
one returns `false` and publishes nothing, allowing a retry with more input.

Late replay/queue failures preserve the previously accepted book, readiness,
sequence and pending events. Payloads retain original receive timestamps. Count
and aggregate JSON caps bound each transaction (8192 messages and 64 MiB, also
subject to per-payload configured limits). The existing separate snapshot/install
API keeps its behavior. This primitive also serves the opt-in snapshot service above; standalone callers
continue to own their supplied payload retention and scheduling.
The method's rustdoc example runs without external network access.

## Composable venue SDK

`of_adapters::sdk::AdapterBuilder` combines an open transport and an
`AdapterProcessor` into `ComposedAdapter`, which implements the existing
`MarketDataAdapter` contract and can be passed directly to `of_runtime::Engine`.
`StreamTransport` (TCP or verified TLS) and `DatagramTransport` (unicast/multicast)
implement `AdapterTransport`; custom deterministic or host transports can implement
that extension trait. Opening, endpoint resolution and any subsequent replacement
are explicit host operations. Legacy provider enums and factory calls stay valid.

A processor owns its venue's framer, codec, session/profile and recovery composition.
It receives borrowed stream chunks or complete datagrams with source provenance,
and idle ticks when no input is available. It stages commands through
`AdapterCommands` and normalized output through `AdapterEvents`. Both sinks enforce
preallocated count/byte budgets; ignored sink errors still reject the operation.
The SDK bounds subscriptions and identifiers, filters unsubscribed/late events and
book levels beyond requested depth, and uses static dispatch and sorted subscription
lookup. Caller output is reserved before input consumption. Schema, source/channel
validation, scaling, sequence/recovery readiness and plugin-private storage/work
bounds belong to the selected processor.

The SDK holds two processor snapshots. Clone must create independent logical state;
`clone_from` should reuse bounded storage. Callbacks must avoid external side effects
and perform network commands only through the staged sink. Only accepted callback,
effect checks and completed command writes publish state/subscriptions/events.
Preflight failures preserve active state; admitted errors close I/O while preserving
last published state and caller event contents. Input consumption and earlier remote
writes cannot be undone. A new session generation requires explicit reconstruction.
Panics are not caught, and plugin allocations/side effects cannot be made transactional
by the SDK. Diagnostics redact transport, processor and effect payloads.

The legacy trait methods use a validated per-operation timeout. Typed `*_with`
methods accept a shared absolute `TransportControl`, allowing host cancellation and
a deadline spanning multiple operations. Health and operational status expose SDK
lifecycle, truthful host-selected mode, subscriptions and bounded publication capacity.

A [synthetic venue processor](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/support/sdk_venue.rs)
composes the existing length-prefix framer, a checked fixed-layout codec, explicit
symbol/side mapping and sequence policy. The same processor is tested over TCP,
verified TLS and UDP, including malformed/sequence-gap rollback and delayed input
after unsubscribe. A runtime integration test traces real TCP input into analytics.
The fixture is a local schema, not an exchange-certified adapter. The builder's
rustdoc example shows typed assembly without requiring network access in doctests.

## Adapter Authoring Checklist

- normalize every provider event into `BookUpdate` or `TradePrint`
- treat `poll()` as the public emission point
- make `health()` useful for operators, not just for tests
- decide how reconnect/backoff affects `degraded`
- ensure unsubscribe removes future delivery for the symbol
