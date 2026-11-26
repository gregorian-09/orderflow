# `of_adapters` Reference

`of_adapters` is the normalized provider boundary. It hides provider-specific
transport and protocol details behind a small polling interface that emits only
normalized `BookUpdate` and `TradePrint` events.

## Public API Map

| Item | Kind | Purpose |
| --- | --- | --- |
| `SubscribeReq` | struct | Subscription request forwarded to an adapter |
| `AdapterHealth` | struct | Adapter transport/supervision health snapshot |
| `AdapterOperationalStatus` | struct | Typed active-adapter operational snapshot |
| `AdapterRuntimeMode` | enum | Mock/live/replay/bridge transport mode |
| `AdapterConnectionState` | enum | Provider connection/session state |
| `RawEvent` | enum | Normalized output stream from adapters |
| `AdapterError` | enum | Adapter-layer failure contract |
| `AdapterResult<T>` | type alias | `Result<T, AdapterError>` |
| `MarketDataAdapter` | trait | Common provider interface |
| `ProviderKind` | enum | Adapter factory selector |
| `AdapterQualityLevel` | enum | Conservative provider maturity label |
| `AdapterDescriptor` | struct | Static provider capability descriptor |
| `AdapterEvidenceKind` | enum | Kind of artifact supporting a profile claim |
| `AdapterEvidence` | struct | Non-secret evidence reference and summary |
| `AdapterProfileDescriptor` | struct | Static rules-of-engagement descriptor for one provider profile |
| `AdapterProtocolProfileDescriptor` | struct | Exact wire and transport profile identified without changing legacy provider enums |
| `AdapterProtocolProfileConformanceRequirement` | enum | Evidence category required by an exact-profile maturity audit |
| `AdapterProtocolProfileConformanceReport` | struct | Fail-closed metadata audit result for one exact wire profile |
| `AdapterReplayTranscript` | struct | Fixed-capacity recorder for deterministic profile replay evidence |
| `AdapterReplayTranscriptSummary` | struct | Copyable counters and fingerprints from one replay transcript |
| `AdapterReplayTranscriptError` | enum | Capacity failure returned by the transcript recorder |
| `ItchMessageType` | enum | Known Nasdaq TotalView-ITCH 5.0 message identifier |
| `ItchDecodeError` | enum | Fail-closed ITCH payload validation error |
| `ItchHeader` | struct | Common ITCH message type, locate, tracking, and timestamp fields |
| `ItchMessage` | enum | Borrowed typed view of one ITCH payload message |
| `NasdaqItch5Codec` | struct | Stateless decoder for the pinned ITCH 5.0 payload contract |
| `ItchGlimpseDecodeError` | enum | Fail-closed GLIMPSE snapshot payload validation error |
| `ItchGlimpseMessage` | enum | Borrowed ITCH message or terminal snapshot boundary |
| `NasdaqGlimpse5Codec` | struct | Stateless decoder for GLIMPSE 5.0 payloads |
| `ItchInstrument` | struct | Copied day-scoped instrument metadata keyed by stock-locate |
| `ItchDirectoryError` | enum | Invalid locate or non-directory update failure |
| `ItchStockLocateDirectory` | struct | Preallocated day/session stock-locate mapping |
| `ItchOrderSide` | enum | Typed Nasdaq buy or sell indicator |
| `ItchOrder` | struct | Copied current displayed-order state |
| `ItchOrderBookConfigError` | enum | Invalid fixed order-table capacity |
| `ItchOrderBookError` | enum | Fail-closed order-state transition error |
| `ItchOrderBookUpdate` | enum | Accepted add, execution, cancel, delete, or replace transition |
| `ItchOrderBookTransition` | struct | Copied before-and-after evidence for one accepted order transition |
| `ItchOrderBookSnapshotError` | enum | Bounded snapshot validation and installation failure |
| `ItchOrderBookSnapshot` | struct | Preallocated collection of copied snapshot add orders |
| `ItchOrderBook` | struct | Fixed-capacity displayed-order state table |
| `ItchProjectedSymbol` | struct | Copied day-scoped symbol key resolved from an ITCH locate |
| `ItchProjectedBookAction` | enum | Upsert or delete action for one displayed order |
| `ItchProjectedEvent` | enum | Owned wire-semantic event emitted from a decoded ITCH message |
| `ItchProjectionError` | enum | Missing directory, transition evidence, or valid-side failure |
| `ItchEventProjector` | struct | Stateless callback projector for ITCH order, trade, and control events |
| `ItchSoupBinTcpProfileError` | enum | Composed SoupBinTCP, ITCH, directory, order-state, or projection failure |
| `ItchSoupBinTcpEvent` | enum | Borrowed event emitted by the composed Nasdaq profile |
| `NasdaqItchSoupBinTcpProfile` | struct | Bounded ITCH-over-SoupBinTCP session and market-state composition |
| `ItchMoldUdp64ProfileError` | enum | Composed MoldUDP64, ITCH, directory, order-state, or projection failure |
| `ItchMoldUdp64MessageEvent` | struct | Borrowed typed ITCH message and applied state transition |
| `ItchMoldUdp64Event` | enum | Packet-level MoldUDP64 continuity and lifecycle result |
| `NasdaqItchMoldUdp64Profile` | struct | Bounded ITCH-over-MoldUDP64 session and market-state composition |
| `SoupBinTcpPacketType` | enum | SoupBinTCP 3.0 packet identifier, including unknown extensions |
| `SoupBinTcpDecodeError` | enum | Fail-closed framing and typed-packet validation error |
| `SoupBinTcpEncodeError` | enum | Bounded output, field-width, and ASCII encoding error |
| `SoupBinTcpPacket` | struct | Borrowed SoupBinTCP packet type and opaque payload |
| `SoupBinTcpFramer` | struct | Caller-buffered incremental SoupBinTCP stream framer |
| `SoupBinTcpLoginRequest` | struct | Borrowed fixed-width login request encoder |
| `SoupBinTcpLoginAccepted` | struct | Borrowed validated login-accepted fields |
| `SoupBinTcpLoginRejected` | struct | Typed login-rejection reason |
| `SoupBinTcpRejectReason` | enum | Standard or preserved venue login rejection code |
| `SoupBinTcpSessionPhase` | enum | Synchronous SoupBinTCP session lifecycle phase |
| `SoupBinTcpSessionEvent` | enum | Borrowed event emitted by the session state machine |
| `SoupBinTcpSessionError` | enum | Invalid session transition or implicit-sequence failure |
| `SoupBinTcpSession` | struct | Allocation-free login and server-packet state machine |
| `MoldUdp64PacketKind` | enum | MoldUDP64 data, heartbeat, or end marker category |
| `MoldUdp64DecodeError` | enum | Fail-closed datagram header and message-block error |
| `MoldUdp64EncodeError` | enum | Bounded downstream or re-request encoding error |
| `MoldUdp64Message` | struct | Borrowed higher-level message with implicit sequence |
| `MoldUdp64MessageIter` | struct | Exact-size iterator over validated message blocks |
| `MoldUdp64Packet` | struct | Fully validated borrowed MoldUDP64 datagram |
| `MoldUdp64ReceiverState` | enum | Session and recovery state for one MoldUDP64 stream |
| `MoldUdp64SequenceObservation` | enum | Packet continuity, gap, duplicate, or control result |
| `MoldUdp64ReceiverError` | enum | Session mismatch or post-end receiver failure |
| `MoldUdp64Receiver` | struct | Allocation-free MoldUDP64 session/sequence classifier |
| `MoldUdp64Request` | struct | Borrowed retransmission request encoder |
| `AdapterConformanceRequirement` | enum | SDK checklist requirement |
| `AdapterConformanceFailure` | struct | Failed requirement detail |
| `AdapterConformanceReport` | struct | Provider quality-gate result |
| `AdapterConfig` | struct | Adapter factory configuration |
| `CredentialsRef` | struct | Environment-variable references for secrets |
| `BinaryByteOrder` | enum | Explicit byte order for binary fields |
| `BinaryDecodeError` | enum | Bounded binary read failure |
| `ByteCursor` | struct | Borrowed allocation-free binary frame cursor |
| `SbeDecodeError` | enum | Fail-closed SBE frame, header, and group error |
| `SbeMessageHeader` | struct | Standard SBE template/schema header |
| `SbeMessage` | struct | Borrowed complete SBE message frame |
| `SbeGroupLimits` | struct | Repeating-group count and byte budgets |
| `SbeRepeatingGroup` | struct | Borrowed bounded fixed-width group entries |
| `SbeGroupEntry` | struct | Indexed borrowed repeating-group entry |
| `SbeRepeatingGroupIter` | struct | Exact-size group entry iterator |
| `SbeGroupCursorError` | enum | Nested-group traversal and entry-tail error |
| `SbeRepeatingGroupCursor` | struct | Depth-first borrowed group cursor |
| `SbeVariableDataLength` | enum | SBE variable-data length-member width |
| `SbeVariableDataError` | enum | Variable-data budget or frame-boundary error |
| `SbeVariableData` | struct | Borrowed length-prefixed variable-data field |
| `CmeMdpBookTemplate` | enum | Supported channel-310 MBP/MBOFD template kind |
| `CmeMdpProfileError` | enum | Exact CME profile identity and block validation error |
| `CmeMdpChannel310BookProfile` | struct | Stateless channel-310 schema and template validator |
| `CmeMdpMbpNullValues` | struct | CME nullable price and signed-quantity sentinels |
| `CmeMdpMbpEntryLayout` | struct | Schema-derived MBP group field offsets |
| `CmeMdpMbpIncrementalLayout` | struct | Schema-derived root and MBP group layout |
| `CmeMdpMbpDecodeError` | enum | Fail-closed schema-layout or template error |
| `CmeMdpMbpEntryError` | enum | Invalid MBP row scalar or wire value |
| `CmeMdpMbpEntry` | struct | Borrowed decoded CME MBP row |
| `CmeMdpMbpIncremental` | struct | Borrowed template-46 MBP refresh view |
| `CmeMdpMbpEntryIter` | struct | Allocation-free decoded MBP row iterator |
| `CmeMdpDecodeError` | enum | Fail-closed CME MDP packet or SBE message error |
| `CmeMdpUdpPacket` | struct | Borrowed CME MDP UDP technical header and payload |
| `CmeMdpMessageIter` | struct | Lazy iterator over size-prefixed SBE messages |
| `CmeMdpPacketObservation` | enum | Redundant-feed sequence classification |
| `CmeMdpSequenceError` | enum | Exhausted CME packet sequence failure |
| `CmeMdpArbitrator` | struct | Allocation-free Feed A/B packet arbitration |
| `CmeMdpFeed` | enum | Redundant Feed A or Feed B provenance |
| `CmeMdpChannelError` | enum | Datagram or channel-sequence admission failure |
| `CmeMdpAdmittedPacket` | struct | Borrowed first or contiguous packet |
| `CmeMdpChannelAdmission` | enum | Packet admission or recovery classification |
| `CmeMdpChannelSequencer` | struct | Transport-neutral channel admission state |
| `CmeMdpInstrumentSequenceError` | enum | Instrument sequence table capacity error |
| `CmeMdpInstrumentSequenceObservation` | enum | Per-instrument `RptSeq` classification |
| `CmeMdpInstrumentSequenceTable` | struct | Fixed-capacity instrument sequence state |
| `CmeMdpInstrumentDefinitionAction` | enum | Initial, modify, or delete definition action |
| `CmeMdpInstrumentDefinition` | struct | Validated scalar CME instrument reference data |
| `CmeMdpInstrumentDefinitionApply` | enum | Definition table mutation outcome |
| `CmeMdpInstrumentDefinitionError` | enum | Stale, ambiguous, missing, or capacity failure |
| `CmeMdpInstrumentDefinitionTable` | struct | Fixed-capacity `SecurityID` reference-data table |
| `CmeMdpEventTimestamps` | struct | Exchange, gateway, and host receive clock record |
| `CmeMdpInstrumentDirectoryEntry` | struct | Scalar definition joined to copied symbol bytes |
| `CmeMdpInstrumentDirectoryError` | enum | Symbol, capacity, or timestamp mapping failure |
| `CmeMdpInstrumentDirectoryApply` | enum | Identity directory mutation outcome |
| `CmeMdpInstrumentDirectory` | struct | Fixed-capacity `SecurityID` to symbol directory |
| `CmeMdpMbpSide` | enum | Aggregate bid or offer side |
| `CmeMdpMbpUpdateAction` | enum | CME MBP New/Change/Delete/Overlay action |
| `CmeMdpMbpLevel` | struct | Aggregate price, quantity, and order count |
| `CmeMdpMbpUpdate` | struct | Decoded one-instrument MBP level update |
| `CmeMdpMbpApply` | enum | Result of applying one MBP update |
| `CmeMdpMbpBookError` | enum | Fail-closed MBP validation error |
| `CmeMdpMbpBook` | struct | Fixed-capacity per-instrument MBP state |
| `CmeMdpMbpRecoveryState` | enum | CME MBP recovery/readiness state |
| `CmeMdpMbpRecoveryOperation` | enum | Operation named by an invalid recovery transition |
| `CmeMdpMbpRecoveryError` | enum | Fail-closed recovery coordination error |
| `CmeMdpMbpRecoverySnapshot` | struct | Decoded tag 369, tag 83, and tag 60 snapshot boundary |
| `CmeMdpMbpRecoveryDecision` | enum | Snapshot and incremental reconciliation result |
| `CmeMdpMbpRecoveryCoordinator` | struct | Allocation-free one-instrument recovery boundary |
| `CmeMdpMbpRecoverySessionError` | enum | Composed book or recovery failure |
| `CmeMdpMbpRecoverySessionDecision` | enum | Atomic book/recovery processing result |
| `CmeMdpMbpRecoverySession` | struct | Fixed-capacity book readiness composition |
| `TimestampUnit` | enum | Wire timestamp unit convertible to canonical nanoseconds |
| `TimestampConversionError` | enum | Checked timestamp overflow, precision, or component failure |
| `FixedPointScale` | struct | Validated decimal precision and integer multiplier |
| `FixedPointError` | enum | Strict fixed-point parsing or bounded formatting failure |
| `SequenceDomain` | enum | Scope of a provider sequence number |
| `SequenceObservation` | enum | Classification of an observed sequence value |
| `SequenceTracker` | struct | Allocation-free contiguous-sequence tracker |
| `FramingError` | enum | Bounded length-prefix configuration or input failure |
| `LengthPrefixedFrame` | struct | Borrowed complete payload returned by a framer |
| `LengthPrefixedFramer` | struct | Caller-buffered incremental length-prefix framer |
| `DatagramBatchConfigError` | enum | Invalid zero-valued datagram budget |
| `DatagramBatchError` | enum | Datagram count or byte-budget violation |
| `DatagramBatchLimits` | struct | Count, per-packet, and aggregate byte limits |
| `DatagramBatch` | struct | Borrowed budget-validated datagram batch |
| `UnknownMessagePolicy` | enum | Reject, skip, or preserve behavior for unknown IDs |
| `MessageLengthRule` | struct | Inclusive payload bounds for one message ID |
| `MessagePolicyError` | enum | Invalid rule, length, or unknown-message failure |
| `MessageView` | struct | Borrowed decoded message identifier and payload |
| `MessageDisposition` | enum | Known, skipped, or preserved message result |
| `MessagePolicy` | struct | Borrowed allocation-free message classifier |
| `RecoveryState` | enum | Snapshot, live, gap, replay, or failed readiness state |
| `RecoveryOperation` | enum | Operation named when a recovery transition is invalid |
| `RecoveryError` | enum | Bounded recovery configuration, transition, and replay failures |
| `RecoveryDecision` | enum | Result of admitting one incremental sequence value |
| `RecoveryController` | struct | Allocation-free snapshot/incremental recovery state machine |
| `ItchOrderBookRecoveryError` | enum | Atomic ITCH recovery configuration, snapshot, and transition failure |
| `ItchOrderBookRecoveryDecision` | enum | Sequence admission and optional displayed-order transition result |
| `ItchOrderBookRecovery` | struct | Transport-neutral composition of ITCH order state and recovery boundaries |
| `MockAdapter` | struct | Deterministic in-memory adapter |
| `create_adapter` | fn | Provider factory |
| `adapter_descriptors` | fn | Returns all known provider descriptors |
| `compiled_adapter_descriptors` | fn | Returns descriptors enabled in this build |
| `describe_adapter` | fn | Returns descriptor for one provider |
| `adapter_feature_enabled` | fn | Returns whether provider can be constructed |
| `adapter_quality_requirements` | fn | Returns target quality checklist |
| `evaluate_adapter_conformance` | fn | Checks one descriptor against a target level |
| `adapter_conformance_report` | fn | Checks one known provider against a target level |
| `adapter_profile_descriptors` | fn | Returns all known protocol profiles |
| `compiled_adapter_profile_descriptors` | fn | Returns profiles enabled in this build |
| `describe_adapter_profile` | fn | Finds one profile by stable profile id |
| `adapter_protocol_profile_descriptors` | fn | Returns all exact wire profiles |
| `compiled_adapter_protocol_profile_descriptors` | fn | Returns exact wire profiles enabled in this build |
| `describe_adapter_protocol_profile` | fn | Finds an exact wire profile by stable profile id |
| `adapter_protocol_profile_quality_requirements` | fn | Returns evidence requirements for a target profile maturity |
| `evaluate_adapter_protocol_profile_conformance` | fn | Audits one exact profile descriptor without network I/O |
| `adapter_protocol_profile_conformance_report` | fn | Audits a known exact profile by stable profile id |
| `decode_itch5` | fn | Decodes one complete ITCH 5.0 payload without allocation |
| `itch5_message_length` | fn | Returns the exact length for a known ITCH type byte |
| `encode_soupbintcp_packet` | fn | Writes one bounded SoupBinTCP envelope into caller storage |
| `encode_moldupd64_packet` | fn | Writes one bounded downstream data datagram |
| `encode_moldupd64_control` | fn | Writes a heartbeat or end-of-session datagram |
| `redact_adapter_endpoint` | fn | Removes credential-bearing endpoint components |

## Core Types

### `SubscribeReq`

| Field | Type | Meaning |
| --- | --- | --- |
| `symbol` | `SymbolId` | Target symbol |
| `depth_levels` | `u16` | Requested book depth |

`depth_levels` is advisory. Some providers honor it directly, while simpler
providers may provide a fixed depth.

### `AdapterHealth`

| Field | Type | Meaning |
| --- | --- | --- |
| `connected` | `bool` | Transport/session is currently up |
| `degraded` | `bool` | Feed is reconnecting, stale, or otherwise unhealthy |
| `last_error` | `Option<String>` | Latest human-readable failure, if known |
| `protocol_info` | `Option<String>` | Provider-specific diagnostic text |

### `AdapterOperationalStatus`

This additive snapshot provides machine-readable operational state without
requiring a host to parse `protocol_info`.

| Field | Type | Meaning |
| --- | --- | --- |
| `mode` | `AdapterRuntimeMode` | `Mock`, `Live`, `Replay`, `Bridge`, or `Unknown` |
| `connection_state` | `AdapterConnectionState` | Disconnected, connecting, streaming, reconnecting, backoff, replay, or unknown |
| `endpoint_redacted` | `Option<String>` | Scheme and authority only |
| `app_name` | `Option<String>` | Non-secret provider client/application name |
| `reconnect_attempt` | `u32` | Current consecutive reconnect attempt |
| `subscription_count` | `usize` | Number of unique active symbols |
| `subscribed_symbols` | `Vec<SymbolId>` | Deterministically sorted unique symbols |
| `queue_depth` | `usize` | Provider events waiting for polling |
| `queue_capacity` | `Option<usize>` | Explicit queue bound when known |
| `dropped_events` | `u64` | Events discarded by bounded buffering |
| `gap_count` | `u64` | Detected provider sequence gaps |
| `stale` | `bool` | Adapter freshness policy currently failed |
| `raw_capture_enabled` | `bool` | Bounded provider-message capture is active |
| `raw_capture_depth` | `usize` | Retained raw message count |
| `raw_capture_capacity` | `usize` | Raw capture bound |
| `last_message_age_ms` | `Option<u64>` | Age of last provider message |
| `last_market_data_age_ms` | `Option<u64>` | Age of last normalized market event |

The trait default returns unknown/default values, preserving source
compatibility for existing adapter implementations. Built-in adapters override
the method. Snapshot creation may allocate and sort symbols, but only when
queried; it does not add work to `poll()`.

`redact_adapter_endpoint()` removes user information, path, query, and fragment
components. Hosts must not reconstruct or log the original endpoint from
configuration because providers may place credentials or private stream ids in
those components.

### `RawEvent`

| Variant | Payload | Meaning |
| --- | --- | --- |
| `Book` | `BookUpdate` | Incremental order-book mutation |
| `Trade` | `TradePrint` | Trade print |

Adapters do not emit provider-native payloads across the public boundary.

### `AdapterError`

| Variant | Meaning |
| --- | --- |
| `Disconnected` | Operation requires a connected adapter |
| `NotConfigured(&'static str)` | Required config value is missing |
| `FeatureDisabled(&'static str)` | Provider feature not compiled in |
| `Other(String)` | Provider-specific or unexpected failure |

### `ProviderKind`

| Variant | Meaning |
| --- | --- |
| `Mock` | Deterministic in-memory adapter |
| `Rithmic` | Rithmic provider |
| `Cqg` | CQG provider |
| `Binance` | Binance provider |

### `AdapterQualityLevel`

| Variant | Meaning |
| --- | --- |
| `Experimental` | Early implementation with no conformance claim |
| `Simulation` | Local deterministic adapter for tests, demos, and replay |
| `Scaffold` | Build-time integration scaffold, not live-production complete |
| `SimulatedCertified` | Passed deterministic simulator/conformance scenarios |
| `Functional` | Live-capable adapter that still requires operator validation |
| `PaperTrading` | Exercised against a provider paper/sandbox environment |
| `ProductionCandidate` | Candidate for production use with runbook, recovery, and metrics |
| `Certified` | Passed provider certification for a documented profile |
| `ProductionObserved` | Has documented production-observed behavior for a profile |

Quality levels are descriptive and conservative. They are not a claim that an
adapter is certified for a venue or suitable for live capital without user
validation.

## Binary Foundation

### `BinaryByteOrder`

`BinaryByteOrder` makes endianness an explicit decoder input. `BigEndian` reads
the most-significant byte first; `LittleEndian` reads the least-significant
byte first. A codec should select the order from its protocol/profile contract,
not from the host architecture.

### `BinaryDecodeError`

`BinaryDecodeError` distinguishes three safe failure classes:

| Variant | Meaning |
| --- | --- |
| `UnexpectedEof` | The borrowed frame does not contain enough bytes for the requested read; the cursor remains at the failed read offset |
| `LengthOverflow` | Adding the requested length to the cursor offset overflowed `usize` |
| `InvalidValue` | The bytes were present, but a profile rule rejected their decoded value |

The first two variants are structural errors. A streaming framer may treat
`UnexpectedEof` as an incomplete frame and wait for more input; it should not
interpret it as a malformed complete message. `InvalidValue` is available to
profile decoders after they apply venue-specific validation.

### `ByteCursor<'a>`

`ByteCursor` borrows a single frame and advances through it with checked reads.
It never allocates and it returns borrowed slices from `read_bytes`. The
following methods are the complete primitive surface:

| Method | Meaning |
| --- | --- |
| `new(bytes)` | Creates a cursor at offset zero |
| `position()` | Returns the current offset |
| `remaining()` | Returns unread byte count |
| `is_empty()` | Reports whether the frame is fully consumed |
| `peek_u8()` | Reads the next byte without advancing |
| `read_u8()` / `read_i8()` | Reads one-byte integer values |
| `read_bytes(length)` | Returns a borrowed range and advances by `length` |
| `skip(length)` | Validates and advances by `length` without copying |
| `read_array::<N>()` | Reads exactly `N` bytes into a fixed array |
| `read_u16`, `read_u32`, `read_u64` | Reads unsigned integers in an explicit byte order |
| `read_i16`, `read_i32`, `read_i64` | Reads signed integers in an explicit byte order |

Every failed operation leaves the cursor unchanged. That invariant lets a
stream decoder retry an incomplete frame and lets a profile report the exact
offset of a malformed field. `ByteCursor` does not decide message boundaries;
the framing layer must supply one bounded frame at a time.

```rust
use of_adapters::{BinaryByteOrder, ByteCursor};

let bytes = [0x12, 0x34, 0x05, b'H', b'E', b'L', b'L', b'O'];
let mut cursor = ByteCursor::new(&bytes);
assert_eq!(cursor.read_u16(BinaryByteOrder::BigEndian)?, 0x1234);
let length = cursor.read_u8()? as usize;
assert_eq!(cursor.read_bytes(length)?, b"HELLO");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## SBE Wire Foundation

### Why SBE is a separate boundary

FIX Simple Binary Encoding is a schema-driven binary representation. The wire
header identifies a fixed block length, template identifier, schema
identifier, and schema version, but it does not tell a decoder what a template
means. That meaning comes from the exact schema published by a venue. A valid
SBE frame is therefore not automatically a valid CME, Eurex, or other venue
message; the profile must bind the header to its own evidence and semantic
rules.

`of_adapters` exposes the common wire mechanics without adding a generated
schema dependency or a venue-specific interpretation. This keeps the hot path
borrowed and predictable, and it lets a profile choose its transport framing,
byte order, schema version policy, numeric types, sequence scope, and recovery
behavior explicitly.

### `SbeMessageHeader`

`SbeMessageHeader` represents the standard eight-byte SBE message header. Its
four unsigned 16-bit values are:

| Accessor | Meaning |
| --- | --- |
| `block_length()` | Number of bytes in the known fixed root block |
| `template_id()` | Schema template selected for this message |
| `schema_id()` | Schema family or identifier |
| `version()` | Schema version carried by the sender |

`decode` reads the header from a borrowed byte slice. `decode_from` reads it
from an existing [`ByteCursor`], allowing a profile to combine the header with
its own framing fields. Both methods require an explicit
[`BinaryByteOrder`]. `validate` compares the schema and template identifiers
and checks that the sender's fixed block is at least as large as the profile's
known minimum. It does not reject a newer version by itself: a profile may
accept a newer version when its known fields remain within the declared block
or may fail closed when its schema policy requires an exact version.

### `SbeMessage<'a>`

`SbeMessage` is a borrowed view over one complete SBE frame. `decode` expects
the caller or transport framer to provide exactly one frame and never copies
the body. `fixed_body` checks that the header's block length is available
before returning the known root bytes. `extension_body` returns the remaining
bytes, which may contain repeating groups, variable data, or fields appended by
a newer schema version.

Some providers put a two-byte size prefix in front of each SBE message. The
`decode_sized` method reads that prefix, consumes exactly the declared payload,
and returns both the message and any trailing bytes. Prefix byte order and
message byte order are separate parameters because that choice belongs to the
transport/profile contract. A declared size larger than the supplied frame is
reported before a partial message is returned.

```mermaid
flowchart LR
    Datagram[Provider frame] --> Prefix{Optional size prefix}
    Prefix -->|present| Sized[SbeMessage::decode_sized]
    Prefix -->|absent| Plain[SbeMessage::decode]
    Sized --> Header[SbeMessageHeader]
    Plain --> Header
    Header --> Fixed[Known fixed block]
    Header --> Extensions[Groups and variable data]
    Fixed --> Profile[Venue schema decoder]
    Extensions --> Profile
```

### `SbeRepeatingGroup<'a>` and limits

An SBE repeating group begins with dimensions: the fixed byte length of one
entry and the number of entries. [`SbeGroupLimits`] requires a maximum entry
count and aggregate entry-byte budget before decoding. This is a resource
boundary, not a semantic schema validator. The profile still has to interpret
the fields in each entry and handle nested groups or variable data according
to its schema.

`SbeRepeatingGroup::decode` validates the dimensions, checks multiplication
for overflow, checks both budgets, and then borrows the exact entry payload.
If a limit or payload-length check fails, the cursor remains immediately after
the four-byte dimension header. That makes the failure deterministic and
prevents a malformed count from advancing into unrelated bytes. The returned
`SbeRepeatingGroupIter` is exact-size and allocation-free. Each
[`SbeGroupEntry`] exposes a stable zero-based `index()` and a borrowed `bytes()`
slice for a generated or handwritten entry decoder.

The layer intentionally does not create `Vec` values for groups, guess field
layouts, or silently discard entries. An application that needs owned domain
objects can copy only the fields it has decided to retain after profile
validation.

```rust
use of_adapters::{
    BinaryByteOrder, ByteCursor, SbeGroupLimits, SbeMessage, SbeRepeatingGroup,
};

let frame = [
    2, 0, 7, 0, 9, 0, 1, 0, // SBE header
    10, 11, // fixed root block
    2, 0, 2, 0, 20, 21, 22, 23, // two 2-byte entries
];
let message = SbeMessage::decode(&frame, BinaryByteOrder::LittleEndian)?;
message.header().validate(9, 7, 2)?;
let mut body = ByteCursor::new(message.extension_body()?);
let group = SbeRepeatingGroup::decode(
    &mut body,
    BinaryByteOrder::LittleEndian,
    SbeGroupLimits::new(8, 64)?,
)?;
assert_eq!(group.entries().nth(1).unwrap().bytes(), &[22, 23]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

### `SbeRepeatingGroupCursor<'a>` for nested groups

The contiguous [`SbeRepeatingGroup`] view is correct when every entry consists
only of its fixed block. SBE also permits each entry to contain nested groups
and variable-data fields after that block. Those fields are encoded
depth-first, so the next entry starts only after the current entry's tail has
been consumed. An outer group cannot safely be modeled as one
`count * block_length` slice in that case.

[`SbeRepeatingGroupCursor`] is the explicit traversal API for this layout. It
owns a copied borrowed cursor and exposes the following state machine:

| Operation | Effect |
| --- | --- |
| `decode` | Reads dimensions and applies count/fixed-byte budgets |
| `next_fixed` | Opens the next entry and returns only its fixed block |
| `entry_tail_cursor` | Returns a cursor over nested groups and variable data for the open entry |
| `finish_entry` | Consumes the number of tail bytes parsed and closes the entry |
| `into_cursor` | Returns bytes after the complete group, only after every entry is finished |

Calling `next_fixed` twice without `finish_entry` returns
`EntryAlreadyOpen`. Calling `into_cursor` before the group is complete returns
`Incomplete`. A tail length beyond the remaining frame is rejected without
advancing the cursor. These states make it impossible for a caller to skip a
malformed nested tail and continue decoding the next entry as if the layout
were flat.

### `SbeVariableData<'a>`

`SbeVariableData` represents an SBE variable-data field as a borrowed byte
slice. [`SbeVariableDataLength`] identifies the schema's length member width:
`U8` reads one octet, while `U16` reads two octets using the requested
[`BinaryByteOrder`]. The length is measured in octets, not characters. Text
encoding is intentionally outside this wire primitive, so a venue profile may
validate ASCII, UTF-8, or opaque binary data separately.

`SbeVariableData::decode` takes an explicit maximum payload size. It reads the
length first, rejects an over-budget value before borrowing any payload, and
then checks the frame boundary. A zero length is a valid empty field; a zero
budget therefore means that only an empty field is accepted. On an error, the
cursor remains immediately after the length member, which lets a streaming
decoder classify the failure without partially consuming the field.

```rust
use of_adapters::{
    BinaryByteOrder, SbeGroupLimits, SbeRepeatingGroupCursor,
    SbeVariableData, SbeVariableDataLength,
};

let bytes = [
    1, 0, 2, 0, // group block length = 1, entry count = 2
    7, 1, b'A', // entry 0 fixed block plus uint8 variable data
    8, 0, 0,    // entry 1 fixed block plus empty uint16 variable data
    99,         // bytes after the group
];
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

This API is still only a wire boundary. It does not decide whether a variable
field is a symbol, text, JSON, or opaque binary; it does not infer nested group
schemas; and it does not allocate an owned representation. Those decisions
belong to the exact venue profile and its schema evidence.

This shared layer is not a CME MDP implementation. A CME profile must still
pin its official schema and template versions, message-size framing, channel
and instrument identifiers, packet and instrument sequence domains, dual-feed
deduplication, incremental refresh semantics, timestamps, and snapshot
recovery. Those rules belong in a separate versioned profile so one venue's
assumptions cannot leak into another venue's SBE decoder.

## CME MDP Channel 310 Book Profile

`CmeMdpChannel310BookProfile` is the first exact CME venue-profile boundary in
`of_adapters`. It is intentionally narrower than a generic `CmeMdpAdapter`:
it represents the documented CME MDP Premium channel 310 for CME Globex Equity
Futures, including E-mini S&P 500 futures. The profile pins the following
wire contract:

| Profile value | Meaning |
| --- | --- |
| `channel_id()` = `310` | CME channel selected for the product family |
| `schema_id()` = `1` | Core Globex SBE schema identifier |
| `schema_version()` = `13` | Schema version documented by the channel guide |
| `byte_order()` = `LittleEndian` | SBE and CME MDP wire byte order |
| template `46` | Combined MBOFD and MBP incremental book message |
| template `47` | MBOFD-only incremental book message |

The channel guide is a routing and product-scope document, not a replacement
for CME's deployment `config.xml` or `templates.xml`. It can change as CME
adds channels or updates schemas. The profile therefore validates the
versioned identity at runtime and does not open sockets, join multicast, load
credentials, or claim that every template on channel 310 is a book message.

### Why the minimum block length is an argument

The SBE header's `block_length` describes the fixed root block. CME documents
that appended schema extensions can increase this value while retaining a
template identifier and changing the schema version. The exact minimum known
length must consequently come from the `templates.xml` installed for the
operator's selected environment. Passing that value to `validate_header` and
`validate_message` makes the schema artifact an explicit deployment input,
rather than hiding a potentially stale number in a binary.

The validator performs these checks in order:

1. reject a zero minimum because it provides no structural protection;
2. reject a schema identifier other than `1`;
3. reject a schema version other than `13`;
4. reject template identifiers other than `46` and `47`;
5. reject a header block shorter than the supplied schema minimum; and
6. reject a message whose body ends before its declared fixed block.

No book, sequence, definition, or recovery state is mutated by a failed
validation. This ordering is important on the hot path: malformed or stale
wire data is stopped at the borrowed message boundary before it can create a
false `RptSeq` transition or corrupt an MBP book.

```mermaid
flowchart LR
    Bytes[Borrowed SBE message] --> Header[SbeMessageHeader]
    Header --> Identity{Schema ID 1 and version 13?}
    Identity -->|No| Reject[Fail closed]
    Identity -->|Yes| Template{Template 46 or 47?}
    Template -->|No| Reject
    Template -->|Yes| Block{Block length >= schema minimum?}
    Block -->|No| Reject
    Block -->|Yes| Body{Declared block fits body?}
    Body -->|No| Reject
    Body -->|Yes| Decode[Profile-aware field decoder]
    Decode --> State[Sequence, book, and recovery state]
```

The profile API is additive and allocation-free:

```rust
use of_adapters::{
    BinaryByteOrder, CmeMdpBookTemplate, CmeMdpChannel310BookProfile,
    SbeMessage,
};

let profile = CmeMdpChannel310BookProfile::new();
assert_eq!(profile.channel_id(), 310);
assert_eq!(profile.byte_order(), BinaryByteOrder::LittleEndian);

let frame = [
    4, 0, 46, 0, 1, 0, 13, 0, // block, template, schema, version
    1, 2, 3, 4,
];
let message = SbeMessage::decode(&frame, profile.byte_order())?;
assert_eq!(
    profile.validate_message(message, 4)?,
    CmeMdpBookTemplate::MboMbpCombined
);
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Schema-layout-driven template-46 MBP decoding

`CmeMdpChannel310BookProfile` validates identity, but identity alone is not a
decoder. CME's official message-schema guidance allows appended extensions to
increase the root or repeating-group block length without changing a template
identifier. A production decoder must therefore take field offsets from the
exact `templates.xml` installed for the deployment and validate them against
the lengths carried by each message.

[`CmeMdpMbpIncrementalLayout`] represents that deployment input. Its root
layout identifies the offsets of tag 60 `TransactTime` and tag 5799
`MatchEventIndicator`; its [`CmeMdpMbpEntryLayout`] identifies the fixed
offsets of tag 270 `MDEntryPx`, tag 271 `MDEntrySize`, tag 48 `SecurityID`,
tag 83 `RptSeq`, tag 346 `NumberOfOrders`, tag 1023 `MDPriceLevel`, tag 279
`MDUpdateAction`, and tag 269 `MDEntryType`. The layout does not copy or own
the XML schema. The caller can generate it from the schema artifact or keep a
reviewed constant beside a pinned venue profile.

The decoder accepts only template 46, which CME documents as the combined MBP
and MBOFD incremental template. It rejects template 47 because that template
is MBOFD-only and its rows cannot be interpreted as aggregate price levels.
After validating the root and group bounds, [`CmeMdpMbpIncremental::entries`]
returns borrowed [`CmeMdpMbpEntry`] values. The bytes after the MBP group are
returned by `trailing_bytes()` so a profile can decode the linked MBOFD group
with its own schema contract. No MBO bytes are guessed or discarded.

[`CmeMdpMbpEntry::into_update`] is the handoff to [`CmeMdpMbpBook`]. It keeps
the wire representation separate from state mutation: nullable signed values
remain `Option`s until the action is known, negative quantities are rejected,
and a delete may use zero placeholders because the existing level is retained
by the book's delete operation. A failed field conversion cannot partially
mutate book state.

```rust
use of_adapters::{
    CmeMdpChannel310BookProfile, CmeMdpMbpEntryLayout,
    CmeMdpMbpIncremental, CmeMdpMbpIncrementalLayout, SbeGroupLimits,
    SbeMessage,
};

// These offsets are illustrative schema-derived values. In a live profile,
// generate or review them against the exact CME templates.xml in use.
let entry_layout = CmeMdpMbpEntryLayout::new(
    32, // minimum group-entry block length
    0,  // MDEntryPx: PRICENULL9
    8,  // MDEntrySize: Int32NULL
    12, // SecurityID: Int32
    16, // RptSeq: UInt32
    20, // NumberOfOrders: Int32NULL
    24, // MDPriceLevel: UInt8
    25, // MDUpdateAction
    26, // MDEntryType
);
let layout = CmeMdpMbpIncrementalLayout::new(16, 0, 8, entry_layout);
let profile = CmeMdpChannel310BookProfile::new();
let frame = [
    16, 0, 46, 0, 1, 0, 13, 0, // SBE header
    0, 0, 0, 0, 0, 0, 0, 0, // TransactTime
    0, 0, 0, 0, 0, 0, 0, 0, // MatchEventIndicator and root padding
    32, 0, 0, 0, // empty MBP group: block length, count
];
let message = SbeMessage::decode(frame, profile.byte_order())?;
let refresh = CmeMdpMbpIncremental::decode(
    message,
    profile,
    layout,
    SbeGroupLimits::new(64, 64 * 32)?,
)?;

for entry in refresh.entries() {
    let update = entry?.into_update()?;
    // Pass `update` to the caller-owned CmeMdpMbpBook after RptSeq admission.
    let _ = update;
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

This design is intentionally schema-aware without making the shared adapter
crate a schema generator. It preserves the low-latency boundary: field reads
borrow the packet, all budgets are explicit, no JSON or filesystem work occurs
in the decoder, and the host decides how template extensions and the linked
MBOFD group are handled.

`CmeMdpProfileError::UnsupportedTemplate` is deliberately not an extension
point that silently forwards unknown messages. A host that needs security
definitions, statistics, trades, or another CME product must add a separately
documented template contract and tests from the exact schema artifact. This
keeps the current book state safe and makes capability claims auditable.

The pinned values are based on CME's [MDP 3.0 channel guide](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457323048),
the [MDP 3.0 message-schema guidance](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457225459/MDP-30---Message-Schema),
and the [incremental-refresh MBP/MBOFD template guidance](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457095907).
The channel guide remains the authoritative source for current channel scope;
the operator must obtain the matching schema and connectivity configuration
from CME before enabling a live feed.

## CME MDP 3.0 Packet And Arbitration Boundary

### Packet structure

CME MDP 3.0 places a technical header before the SBE messages in each packet.
For the UDP feeds, the header contains a channel-local `uInt32` packet
sequence and a `uInt64` UTC sending timestamp in nanoseconds since the Unix
epoch. The packet can contain one or more messages, and each message carries a
two-byte size prefix before its SBE header. CME sequences packets, not the
individual messages inside them, for recovery purposes.

[`CmeMdpUdpPacket`] is the borrowed boundary for that structure. `decode`
reads the fixed 12-byte little-endian technical header and retains a slice of
the remaining bytes. It does not join a multicast group, copy the datagram,
decode a CME template, or mutate a book. `sequence()` identifies the packet's
channel position; `sending_time_ns()` preserves the gateway timestamp for
latency attribution; `message_bytes()` exposes the unparsed message region.

`messages()` returns [`CmeMdpMessageIter`]. The iterator calls the shared
[`SbeMessage::decode_sized`] boundary for each embedded message and yields
borrowed SBE views. A malformed size prefix or SBE header yields one typed
error, then the iterator stops. The stop is important: treating bytes after a
malformed message as independent messages could create events that never
existed on the wire.

### Feed A and Feed B arbitration

CME sends redundant Incremental Feed A and Feed B packets with the same
channel sequence space. Either feed can arrive first. [`CmeMdpArbitrator`]
therefore receives both feeds before the host applies a packet to a book:

| Observation | Meaning | Required host action |
| --- | --- | --- |
| `First` | No live boundary exists yet | Establish the boundary and apply the packet |
| `Applied` | The exact next packet arrived | Decode and apply every message in packet order |
| `Duplicate` | A sequence already represented by either feed arrived again | Discard without decoding into book state |
| `Gap` | The next expected packet was missed on both feeds | Stop live application and start recovery |
| `AwaitingRecovery` | Recovery has not installed a new boundary | Keep the book fail-closed; do not apply the packet |

The arbitrator stores only sequence counters and diagnostics. It does not
retain missing datagrams, perform TCP replay, fetch a market snapshot, or
buffer late packets. This keeps the arbitration decision O(1), allocation-free,
and suitable for a hot packet path. The host chooses and validates the
appropriate recovery service, then calls
`reset_after_recovery(last_sequence)` only after the recovered boundary is
known to be complete. `reset` is reserved for a new channel/session boundary.

```mermaid
flowchart LR
    A[Feed A UDP packet] --> Arb[CmeMdpArbitrator]
    B[Feed B UDP packet] --> Arb
    Arb -->|First or Applied| Msg[CmeMdpMessageIter]
    Arb -->|Duplicate| Ignore[Discard packet]
    Arb -->|Gap| Recovery[Host-owned recovery service]
    Arb -->|AwaitingRecovery| Closed[No book mutation]
    Recovery --> Boundary[Validate recovered last packet]
    Boundary --> Reset[reset_after_recovery]
    Reset --> Msg
    Msg --> Templates[Exact CME schema/template profile]
    Templates --> Readiness[Book readiness barrier]
```

The repository now adds the narrow
[`CmeMdpChannel310BookProfile`](#cme-mdp-channel-310-book-profile) for channel 310,
core schema 1/version 13, plus bounded MBP state, instrument-level `RptSeq`,
and an atomic per-instrument snapshot/replay readiness session. These are
deterministic profile components, not a production venue claim. They still do
not join multicast, read environment-specific CME configuration, request TCP
or market recovery, retain recovery packets, or complete the channel-reset
workflow or AutoCert+ certification. CME support is deliberately explicit
about channel, template, schema, and recovery boundaries; it is not a generic
`CmeMdpAdapter` promise. The operational startup and recovery procedure is in
the [CME channel-310 runbook](../ops/cme-mdp3-channel310.md).

### Channel admission facade

[`CmeMdpChannelSequencer`] is the intended composition boundary for a host
that receives both redundant feeds. It accepts the source identity separately
from the packet because the CME technical packet header carries the channel
sequence, not the local socket or multicast-interface provenance. The host can
therefore use one sequencer for both sockets and preserve which source won the
race for diagnostics and latency analysis.

`admit_bytes` performs the smallest safe sequence of operations: it validates
the 12-byte CME technical header and embedded packet boundary, then offers the
packet sequence to the shared arbitrator. A malformed datagram cannot create a
first sequence boundary. For a valid packet, `First` and `Applied` carry a
[`CmeMdpAdmittedPacket`] whose message bytes still borrow the receive buffer.
The caller can immediately call `messages()` and then pass each SBE message to
the exact channel/template profile without an intermediate packet allocation.

The other outcomes are intentionally not packet-carrying values. `Duplicate`
means another redundant source already supplied that sequence and the packet
must be discarded. `Gap` means the expected packet was absent from both
redundant sources and the host must begin its selected recovery procedure.
`AwaitingRecovery` means the host has not yet proved the new boundary; even a
late packet with the expected number is not applied because accepting it would
mix pre-recovery and post-recovery state. After snapshot installation and any
required replay, the host calls `reset_after_recovery` with the last proven
packet sequence.

```mermaid
sequenceDiagram
    participant A as Feed A socket
    participant B as Feed B socket
    participant S as CmeMdpChannelSequencer
    participant P as Profile/book state
    participant R as Recovery service

    A->>S: admit_bytes(Feed::A, datagram 100)
    S-->>P: First(AdmittedPacket 100)
    B->>S: admit_bytes(Feed::B, datagram 100)
    S-->>B: Duplicate(discard)
    A->>S: admit_bytes(Feed::A, datagram 102)
    S-->>R: Gap(expected 101)
    B->>S: admit_bytes(Feed::B, datagram 101)
    S-->>B: AwaitingRecovery(discard)
    R->>S: reset_after_recovery(102)
    A->>S: admit_bytes(Feed::A, datagram 103)
    S-->>P: Applied(AdmittedPacket 103)
```

The facade is intentionally transport-neutral. A host may join multicast
groups with its own socket implementation, use a kernel-bypass receiver, or
replay captured datagrams from disk. None of those choices changes sequence
admission, duplicate suppression, or recovery gating. Conversely, the facade
does not claim to perform multicast membership, socket tuning, packet capture,
TCP replay, or market-recovery requests; those are deployment services that
must be tested and certified separately.

### Instrument-level `RptSeq` tracking

CME MDP has two independent sequence scopes. The packet sequence belongs to a
channel and tells the host whether packets from Incremental Feed A and Feed B
arrived contiguously. Tag 83 `RptSeq` belongs to an instrument entry and tells
the host whether updates for that `SecurityID` arrived contiguously. A packet
can contain messages for multiple instruments, so a channel-contiguous packet
stream is not sufficient evidence that every instrument book is contiguous.

[`CmeMdpInstrumentSequenceTable`] is the fixed-capacity state boundary for the
instrument scope. `CmeMdpInstrumentSequenceTable::<N>::new()` allocates no
heap storage and requires `N > 0`. Each slot retains only the integer
`SecurityID`, the last accepted `RptSeq`, and a recovery flag. Open addressing
keeps lookup deterministic and bounded by the configured capacity. The table
does not retain SBE payloads, decode templates, or construct a book.

| Observation | Meaning | Correct state action |
| --- | --- | --- |
| `First` | First sequence for this instrument/session | Establish the instrument boundary, then apply the entry |
| `Applied` | Sequence is exactly last plus one | Apply the entry |
| `Duplicate` | Sequence is equal to or older than the last accepted value | Discard as stale or redundant |
| `Gap` | One or more `RptSeq` values are missing | Mark only this instrument as needing recovery |
| `AwaitingRecovery` | A gap was previously detected | Do not apply later entries for this instrument |

After a host validates the full recovery procedure, `reset_after_recovery`
installs the last trusted `RptSeq` for that `SecurityID`. It does not itself
decide that a CME snapshot is complete. The selected profile must validate its
snapshot iteration, event boundaries, instrument definitions, timestamps, and
book semantics before calling the reset. `remove` supports explicit
instrument/session lifecycle, while `reset` clears all slots without changing
the table's capacity.

```mermaid
flowchart LR
    Packet[CME packet accepted] --> Entries[SBE incremental entries]
    Entries --> Security[SecurityID and RptSeq]
    Security --> Table[CmeMdpInstrumentSequenceTable]
    Table -->|First or Applied| Book[Profile book transition]
    Table -->|Duplicate| Drop[Discard entry]
    Table -->|Gap| Recover[Instrument recovery]
    Table -->|AwaitingRecovery| Hold[Hold instrument updates]
    Recover --> Boundary[Validate recovery boundary]
    Boundary --> Reset[reset_after_recovery]
    Reset --> Book
```

This table complements, rather than replaces, [`CmeMdpArbitrator`]. The
arbitrator decides whether a channel packet may be considered once; this table
decides whether one instrument entry inside that packet may advance. A future
CME profile must require both boundaries before reporting a reconstructed book
as ready.

### Aggregate Market by Price state

[`CmeMdpMbpBook`] is the bounded state owner for one CME aggregate Market by
Price instrument. CME documents MBP as summarized quantity and order count at
each price level. Bids are ordered from highest to lowest price and offers
from lowest to highest price. The book depth comes from the instrument's
Security Definition tag 264, so two instruments on the same channel may have
different depths. The const generic is only the storage ceiling; the `depth`
passed to `new` is the instrument-specific active limit.

The module accepts decoded values rather than raw SBE bytes. This boundary is
important: `CmeMdpMbpBook` cannot safely interpret a template it does not know,
and an SBE field layout must be selected by the exact CME schema/template
profile first. Once a profile has decoded tag 48 `SecurityID`, tag 269
`MDEntryType`, tag 270 `MDEntryPx`, tag 271 `MDEntrySize`, tag 279
`MDUpdateAction`, tag 346 `NumberOfOrders`, and tag 1023 `MDPriceLevel`, it can
construct a `CmeMdpMbpUpdate` and pass it to `apply`.

| Type | Meaning | Why it exists |
| --- | --- | --- |
| `CmeMdpMbpSide` | Bid or offer aggregate book | Prevents a caller from silently applying offer ordering to bids |
| `CmeMdpMbpUpdateAction` | CME wire action 0, 1, 2, or 5 | Keeps wire conversion explicit and testable |
| `CmeMdpMbpLevel` | Price, quantity, and order count | Represents one normalized aggregate row without SBE lifetime coupling |
| `CmeMdpMbpUpdate` | Instrument, side, action, level, and value | Carries the minimum decoded input needed for atomic mutation |
| `CmeMdpMbpApply` | Insert/change/delete/overlay outcome | Lets a profile audit state transitions without parsing book memory |
| `CmeMdpMbpBookError` | Identity, bounds, ordering, or snapshot failure | Makes malformed state fail closed rather than silently repair itself |
| `CmeMdpMbpBook` | Fixed bid/offer arrays for one instrument | Bounds memory and keeps updates allocation-free |

The action semantics are deliberately explicit:

- `New` inserts a new price at the supplied one-based level and shifts levels
  at that position toward the tail. If the configured depth is full, the
  final level is evicted and returned in `CmeMdpMbpApply::Inserted`.
- `Change` updates the quantity and order count of an existing level. The
  supplied price must match the stored price because a price move is not a
  quantity change.
- `Delete` removes the existing level and shifts later levels toward the best
  price. The supplied price must identify the level being removed.
- `Overlay` replaces the existing level at its position without shifting
  neighbors. The profile should use this only when the selected CME template
  and product semantics define the action that way.

Every action validates the `SecurityID`, one-based level range, existing-level
requirements, duplicate prices, and side-specific price ordering before any
array element changes. A failed operation therefore leaves the previous book
unchanged. A `New` operation cannot create a hole, and a `CmeMdpMbpBook` never
sorts or truncates caller input implicitly.

```mermaid
flowchart TD
    Definition[Security Definition tag 264] --> Book[CmeMdpMbpBook depth]
    Incremental[Decoded 35=X entry] --> Update[CmeMdpMbpUpdate]
    Update --> Identity[Validate SecurityID and level]
    Identity --> Action{MDUpdateAction}
    Action -->|0 New| Insert[Shift worse levels and insert]
    Action -->|1 Change| Change[Replace quantity and count]
    Action -->|2 Delete| Delete[Remove and shift better levels]
    Action -->|5 Overlay| Overlay[Replace in place]
    Insert --> State[Fixed bid/offer arrays]
    Change --> State
    Delete --> State
    Overlay --> State
    State --> Snapshot[Book or canonical event]
```

`install_snapshot` is the recovery boundary for the book contents. It first
validates the complete bid and offer slices, including capacity and strict
ordering, and only then clears and installs them. The method does not accept
an incomplete or out-of-order snapshot as a “best effort” state. Snapshot
sequence, `RptSeq`, `LastMsgSeqNumProcessed` tag 369, event timestamps, and
instrument-definition freshness remain outside the book and must be verified
by the recovery coordinator.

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

The book is intentionally not an implied-book consolidator, an MBO order
store, or a complete CME adapter. CME documents that implied and multiple-depth
books should be maintained separately and merged only by a profile that knows
the product's eligibility and update rules. Keeping those state machines
separate avoids applying implied-book semantics to ordinary MBP instruments.

## CME Instrument Definition State

`CmeMdpInstrumentDefinitionTable` is the reference-data boundary between a
decoded CME Security Definition message and the MBP state owner. A
Security Definition identifies the instrument and gives the profile the
`MarketDepth` tag 264 needed to configure its active book. It also carries
channel and lifecycle facts that must be checked before a profile treats an
incremental update as applicable.

### Definition fields

`CmeMdpInstrumentDefinition` intentionally contains only fixed-width scalar
fields. The exact SBE template decoder creates it after validating the message:

| Field | CME tag | Meaning |
| --- | ---: | --- |
| `security_id` | 48 | Instrument identity within the profile's `SecurityIDSource` scope |
| `appl_id` | 1180 | Channel/application identifier from the definition |
| `market_segment_id` | 1300 | Market segment containing the instrument |
| `market_depth` | 264 | Number of MBP levels advertised for this instrument |
| `last_update_time_ns` | 779 | UTC reference-data update time in nanoseconds |
| `trading_status` | 1682 | Raw `MDSecurityTradingStatus`, interpreted by the profile |

The table does not store variable-length symbol, security-group, asset, or
product text. Those fields have profile-specific widths and identity rules;
the host should keep them in a separate bounded mapping and should not assume
that a symbol string is permanent across trade dates. A book's compile-time
storage ceiling is also separate from `market_depth`: the definition says how
many levels the instrument publishes, while `CmeMdpMbpBook::<CAPACITY>` says
how much memory the host is willing to reserve. The profile must reject a
definition whose advertised depth exceeds that book capacity before
constructing book state.

### Definition actions and ordering

`CmeMdpInstrumentDefinitionAction::Initial` represents a replay or snapshot
definition. `Modify` and `Delete` map to CME `SecurityUpdateAction` bytes `M`
and `D`. `from_wire` returns `None` for all other bytes so a profile cannot
silently treat an unknown action as a modification. `wire_value` returns no
byte for `Initial` because replay definitions have no incremental action.

`CmeMdpInstrumentDefinitionTable` uses fixed-capacity open addressing keyed by
`security_id`. The normal lookup and update path performs no allocation or
locking. An update is validated before the slot changes:

| Condition | Result | State effect |
| --- | --- | --- |
| Initial definition has no existing key | `Inserted` | New definition is stored |
| Same definition and same tag 779 | `Duplicate` | Existing definition remains |
| Different definition with newer tag 779 | `Updated` | Previous value is returned for audit |
| Different definition with the same tag 779 | `AmbiguousUpdate` | No mutation; host must resolve the profile conflict |
| Any definition with older tag 779 | `StaleUpdate` | No mutation |
| Modify/Delete with no key | `MissingDefinition` | No mutation |
| New key with no free slot | `CapacityExceeded` | No mutation |

Delete accepts a timestamp at or after the stored timestamp, removes the
definition, and returns the removed value. `remove` is a local lifecycle
operation for session resets or explicit instrument retirement and does not
pretend to be an exchange update.

```mermaid
flowchart LR
    Wire[Decoded Security Definition] --> Validate[Exact profile validation]
    Validate --> Value[CmeMdpInstrumentDefinition]
    Value --> Table[CmeMdpInstrumentDefinitionTable]
    Action{Initial / Modify / Delete} --> Table
    Table -->|Inserted or Updated| Configure[Configure symbol and MBP state]
    Table -->|Duplicate| Keep[Keep current definition]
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
    17,    // MDSecurityTradingStatus 1682
)?;
assert_eq!(
    definitions.apply(CmeMdpInstrumentDefinitionAction::Initial, definition)?,
    CmeMdpInstrumentDefinitionApply::Inserted
);
assert_eq!(definitions.get(12345).map(|value| value.market_depth), Some(10));
# Ok::<(), Box<dyn std::error::Error>>(())
```

This is a reusable reference-data state primitive, not a complete CME
Security Definition profile. It does not select a channel, download
`config.xml`, decode the `MDInstrumentDefinitionFuture` or option templates,
or decide that an instrument is tradable. Those decisions depend on the exact
channel, schema version, product family, and deployment policy selected by the
host.

## CME Instrument Identity And Event Time

### Why the mapping is separate

CME book rows identify an instrument with `SecurityID` tag 48. That integer is
the correct hot-path key, but it is not a user-facing symbol and it is not
globally stable across every channel, product, or trade-date lifecycle. A
venue adapter therefore needs two related but distinct records: a fixed-width
reference definition for routing and book configuration, and a bounded symbol
mapping for canonical events, logs, and subscriptions.

[`CmeMdpInstrumentDirectory`] provides the second boundary without changing
the existing [`CmeMdpInstrumentDefinitionTable`]. Each entry stores a copied
`CmeMdpInstrumentDefinition` plus symbol bytes in a const-generic array. The
copy is deliberate: retaining a borrowed tag 55 field from a UDP receive
buffer would make the buffer lifetime escape into the directory. The lookup
path returns a small copied entry, and `symbol()` borrows only from that entry.
The host can convert the bytes to its owned `SymbolId` exactly once when it
creates a normalized `BookUpdate` or `TradePrint`.

The directory trims leading and trailing ASCII spaces from fixed-width symbol
fields and rejects empty, over-capacity, and non-printable bytes. It does not
guess Unicode normalization, contract aliases, expiry formatting, or
cross-channel identity. Those are product-profile policies and should be
tested against the exact Security Definition schema and channel configuration.

### Definition updates and atomicity

The directory intentionally does not introduce a second action enum. It
reuses [`CmeMdpInstrumentDefinitionAction`] so the reference table
and identity table cannot disagree about the meaning of `Initial`, `Modify`,
and `Delete`.

| Input | Symbol argument | Behavior |
| --- | --- | --- |
| `Initial` | Required | Insert a new mapping or compare a repeated identity |
| `Modify` | Optional | Replace definition and symbol, or retain symbol when tag 55 is absent |
| `Delete` | Ignored | Validate timestamp, remove the mapping, and return the previous entry |

The timestamp check happens before slot mutation. An older tag 779 update is
`StaleUpdate`; different content at the same tag 779 value is
`AmbiguousUpdate`; an identical definition and symbol is `Duplicate`. Hash
table removal rehashes the bounded collision cluster so later lookups remain
correct. There is no heap allocation, lock, or unbounded search on the normal
path, although the configured table capacity determines the worst-case probe
bound.

```mermaid
flowchart LR
    Definition[Decoded Security Definition] --> Scalar[CmeMdpInstrumentDefinition]
    Symbol[Tag 55 symbol bytes] --> Trim[Trim fixed-width ASCII padding]
    Scalar --> Directory[CmeMdpInstrumentDirectory]
    Trim --> Directory
    Directory --> Lookup[SecurityID lookup]
    Lookup --> Owned[Host-owned canonical SymbolId]
    Directory -->|Stale or ambiguous| Reject[No mutation]
```

```rust
use of_adapters::{
    CmeMdpInstrumentDefinition, CmeMdpInstrumentDefinitionAction,
    CmeMdpInstrumentDirectory, CmeMdpInstrumentDirectoryApply,
};

let definition = CmeMdpInstrumentDefinition::new(
    12345, // SecurityID 48
    7,     // ApplID 1180
    2,     // MarketSegmentID 1300
    10,    // MarketDepth 264
    1_700_000_000_000_000_000, // LastUpdateTime 779
    17,    // MDSecurityTradingStatus 1682
)?;
let mut directory = CmeMdpInstrumentDirectory::<1024, 32>::new()?;
assert_eq!(
    directory.apply(
        CmeMdpInstrumentDefinitionAction::Initial,
        definition,
        Some(b" ES  "),
    )?,
    CmeMdpInstrumentDirectoryApply::Inserted
);
let entry = directory.get(12345).expect("definition was inserted");
assert_eq!(entry.symbol(), b"ES");
assert_eq!(entry.definition().market_depth, 10);
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Event-time domains and clock quality

An order-flow event can carry at least three useful times. `TransactTime`
describes when the exchange event was generated or matched according to the
venue message. The UDP technical-header sending time describes when the CME
gateway placed the packet on the feed. The host receive time describes when
the local process observed the datagram. They answer different questions and
must not be collapsed into one timestamp:

| Field | Source | Use |
| --- | --- | --- |
| `exchange_time_ns` | Tag 60 `TransactTime` | Market-event ordering and replay |
| `gateway_time_ns` | CME UDP technical header | Feed-path latency attribution |
| `receive_time_ns` | Host ingress clock | Local processing and end-to-end latency |

[`CmeMdpEventTimestamps`] preserves all three values and calculates derived
latencies only with checked subtraction. If a host clock is behind the
gateway, `ingress_latency_ns()` returns `None`; the raw timestamps remain
available for a clock-skew monitor. This is safer than clamping the result to
zero or allowing unsigned subtraction to wrap.

[`CmeMdpMbpIncremental::event_timestamps`] connects the decoded tag 60 field
to packet and host times without copying the refresh. A receive loop can use
it as follows:

```rust
use of_adapters::{
    CmeMdpChannel310BookProfile, CmeMdpEventTimestamps, CmeMdpMbpEntryLayout,
    CmeMdpMbpIncremental, CmeMdpMbpIncrementalLayout, SbeGroupLimits, SbeMessage,
};

// Layout values must come from the exact CME templates.xml selected by the host.
let entry_layout = CmeMdpMbpEntryLayout::new(32, 0, 8, 12, 16, 20, 24, 25, 26);
let layout = CmeMdpMbpIncrementalLayout::new(16, 0, 8, entry_layout);
let frame = [
    16, 0, 46, 0, 1, 0, 13, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    32, 0, 0, 0,
];
let message = SbeMessage::decode(frame, CmeMdpChannel310BookProfile::new().byte_order())?;
let refresh = CmeMdpMbpIncremental::decode(
    message,
    CmeMdpChannel310BookProfile::new(),
    layout,
    SbeGroupLimits::new(64, 64 * 32)?,
)?;
let times: CmeMdpEventTimestamps = refresh.event_timestamps(
    1_700_000_000_000_000_100, // packet sending time
    1_700_000_000_000_000_140, // host receive time
);
assert!(times.is_ordered());
# Ok::<(), Box<dyn std::error::Error>>(())
```

This mapping does not decide whether a product is tradable, whether a
SecurityID may be reused after deletion, or whether a timestamp should gate a
book update. The exact venue profile owns those policies. The reusable layer
only supplies bounded identity storage and lossless clock-domain evidence.

## CME MBP Snapshot And Incremental Recovery

`CmeMdpMbpRecoveryCoordinator` is the boundary between CME packet recovery and
the state owners that decode and install a market-recovery snapshot. It is not
another book, queue, socket, or SBE template decoder. The packet arbitrator
decides whether a UDP packet is first, contiguous, duplicate, or a gap. The
instrument sequence table decides whether tag 83 `RptSeq` is contiguous. The
MBP book validates and mutates price levels. This coordinator decides when
those independent checks describe one trustworthy recovery cycle.

The coordinator is intentionally scalar and allocation-free. It retains the
instrument identifier, the most recent packet sequence, the most recent
instrument sequence, the most recent transaction timestamp, and one accepted
snapshot boundary. It never retains decoded SBE bytes, price levels, or live
incremental payloads. The host must own those objects in separately bounded
storage and must perform the actual book installation and replay.

### Snapshot boundary fields

`CmeMdpMbpRecoverySnapshot` is the profile-decoded boundary offered to the
coordinator after the exact CME schema and template have been validated:

| Method | FIX/CME field | Meaning |
| --- | --- | --- |
| `security_id()` | tag 48 `SecurityID` | Instrument identity owned by this coordinator |
| `last_msg_seq_num_processed()` | tag 369 `LastMsgSeqNumProcessed` | Last incremental packet represented by the snapshot |
| `rpt_seq()` | tag 83 `RptSeq` | Instrument update sequence represented by the snapshot |
| `transact_time_ns()` | tag 60 `TransactTime` | Snapshot event time in canonical UTC nanoseconds |

The coordinator does not infer these values from arbitrary fields. A venue
profile must map the selected Market Recovery Snapshot template to this type,
validate the message's instrument and timestamp semantics, and install the
decoded levels into `CmeMdpMbpBook` only after the coordinator accepts the
boundary. CME's recovery guidance also requires the host to consider
instrument definitions and to process the complete snapshot; the coordinator
therefore cannot by itself declare a book ready.

### State model and transition contract

| State | Meaning | Allowed host action |
| --- | --- | --- |
| `AwaitingLiveBoundary` | No initial live packet/instrument boundary exists | Call `mark_live` after establishing one |
| `Live` | Incrementals may be applied to the verified book | Call `observe_incremental` for admitted live updates |
| `RecoveryRequired` | A packet, `RptSeq`, book, or timestamp invariant failed | Stop book mutation and obtain an authoritative snapshot |
| `Synchronizing` | A snapshot is pending or has been accepted | Keep live arrivals out of the book and complete snapshot installation |
| `Ready` | Snapshot installation succeeded; retained replay remains | Call `observe_replay_incremental`, then `complete_recovery` |
| `Failed` | Reserved fail-closed state for an unrecoverable transition | Reset the instrument/session explicitly |

`mark_recovery_required` is idempotent while recovery is already in progress.
`observe_incremental` rejects older packet numbers before mutating scalar
state. In `RecoveryRequired` or `Synchronizing`, a newer update is returned as
`Buffered`; the caller must put its complete decoded update into its own
fixed-capacity queue. A packet below snapshot tag 369 is returned as
`Discarded` because the snapshot already represents it. At the equal packet
boundary, tag 60 must match. A timestamp conflict returns
`SnapshotNeedsNextCycle`, clears the accepted snapshot, and leaves the
coordinator fail-closed rather than choosing one source silently.

`observe_replay_incremental` is deliberately separate from live admission.
While waiting for a snapshot, the live stream can advance beyond the snapshot
boundary. Consequently a replay queue can legitimately contain packet numbers
older than the latest live number seen by the coordinator. Replay discards
snapshot-covered updates and returns newer updates as `Applied`. The host
applies each returned update to the newly installed book and calls
`complete_recovery` only after replay has reached the required packet boundary.

```mermaid
stateDiagram-v2
    [*] --> AwaitingLiveBoundary
    AwaitingLiveBoundary --> Live: mark_live
    Live --> Live: observe_incremental / Applied
    Live --> RecoveryRequired: packet or instrument gap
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

The following example shows the ownership and ordering contract. A production
host would wrap the coordinator, fixed-capacity packet queue, decoded snapshot
storage, and `CmeMdpMbpBook` in one instrument session object. The example
keeps the payload out of the coordinator so the allocation and memory budget
remain visible.

```rust
use of_adapters::{
    CmeMdpMbpRecoveryCoordinator, CmeMdpMbpRecoveryDecision,
    CmeMdpMbpRecoverySnapshot,
};

let mut recovery = CmeMdpMbpRecoveryCoordinator::new(12345);
recovery.mark_live(10_000, 700, 1_000_000)?;

assert!(matches!(
    recovery.observe_incremental(10_001, 701, 1_000_001)?,
    CmeMdpMbpRecoveryDecision::Applied { .. }
));

// A packet or instrument sequence boundary detected a gap.
recovery.mark_recovery_required()?;

// The host decoded and validated the exact Market Recovery Snapshot template.
let snapshot = CmeMdpMbpRecoverySnapshot::new(12345, 10_001, 701, 1_000_001);
assert!(matches!(
    recovery.observe_snapshot(snapshot)?,
    CmeMdpMbpRecoveryDecision::SnapshotAccepted { .. }
));

// Atomically install the decoded levels into CmeMdpMbpBook before continuing.
recovery.complete_snapshot_installation()?;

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

The coordinator follows the relationship between the snapshot's last
processed packet and the live incremental stream, but it does not choose a
recovery service or claim that an instrument is tradable. It does not join a
multicast group, implement TCP historical replay, perform credential or
certificate handling, or replace channel-specific certification logic. Those
responsibilities remain in the selected CME channel profile and operational
host. See CME's [MDP 3.0 MBP/MBOFD market recovery
guidance](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457672425/MDP%2B3.0%2B%2BMBP%2Band%2BMBOFD%2BMarket%2BRecovery)
for the venue-specific rules around tag 369, timestamps, instrument
definitions, snapshot processing, and per-instrument recovery.

### Atomic book-owner composition

[`CmeMdpMbpRecoverySession`] is the higher-level option when the host wants
the adapter library to enforce the relationship between recovery readiness and
book mutation. It owns a [`CmeMdpMbpBook`] and a
[`CmeMdpMbpRecoveryCoordinator`] for one `SecurityID`, but it deliberately
does not own the packet receive buffer or the bounded queue of incrementals.
Those payload lifetimes and overload policies remain visible to the host.

The session uses a copy-then-commit sequence for every state-changing path:

1. Validate the update or complete snapshot against a copied book.
2. Offer the scalar sequence/timestamp boundary to the coordinator.
3. Commit the copied book only when the coordinator accepts the same boundary.

If step 1 fails, the coordinator is not advanced. If step 2 fails or returns a
discarded/pending boundary, the candidate book is dropped. This makes the
invariant explicit: a sequence cannot be acknowledged by the recovery state
owner unless the corresponding book state is also valid.

The session's readiness contract is intentionally strict:

| Session state | `is_ready()` | Meaning |
| --- | --- | --- |
| `AwaitingLiveBoundary` | `false` | No initial live boundary exists |
| `Live` | `true` | Live updates may mutate the book |
| `RecoveryRequired` | `false` | The previous book is stale or unsafe |
| `Synchronizing` | `false` | Snapshot acceptance or installation is incomplete |
| `Ready` | `false` | Snapshot is installed; replay remains |
| `Failed` | `false` | Explicit reset is required |

`observe_incremental` applies only in `Live`; while recovery is pending it
returns a boundary decision and leaves the book untouched. After
`complete_snapshot_installation`, `observe_replay_incremental` applies only
updates newer than the accepted snapshot boundary. Snapshot-covered updates
are discarded, and `complete_recovery` is the sole transition back to live
readiness.

```mermaid
flowchart TD
    Input[Admitted incremental or decoded snapshot] --> Candidate[Validate copied MBP book]
    Candidate -->|Invalid| Reject[Return Book error; keep recovery boundary]
    Candidate -->|Valid| Boundary[Offer sequence and timestamp boundary]
    Boundary -->|Gap / pending / discarded| Hold[Return decision; drop candidate]
    Boundary -->|Accepted| Commit[Commit book and recovery state together]
    Commit --> Ready{Recovery state}
    Ready -->|Live| Consumers[Book consumers may read current state]
    Ready -->|Ready| Replay[Replay bounded retained incrementals]
    Replay --> Complete[complete_recovery]
    Complete --> Consumers
```

```rust
use of_adapters::{
    CmeMdpMbpLevel, CmeMdpMbpRecoverySession,
    CmeMdpMbpRecoverySessionDecision, CmeMdpMbpSide, CmeMdpMbpUpdate,
    CmeMdpMbpUpdateAction, CmeMdpMbpRecoverySnapshot,
};

let mut session = CmeMdpMbpRecoverySession::<10>::new(7, 2)?;
session.mark_live(100, 20, 1_000)?;
let live_update = CmeMdpMbpUpdate::new(
    7,
    CmeMdpMbpSide::Bid,
    CmeMdpMbpUpdateAction::New,
    1,
    CmeMdpMbpLevel::new(100, 10, 1),
);
assert!(matches!(
    session.observe_incremental(101, 21, 1_001, live_update)?,
    CmeMdpMbpRecoverySessionDecision::Applied { .. }
));

session.mark_recovery_required()?;
// The host retains this complete update in its bounded replay queue.
let retained = CmeMdpMbpUpdate::new(
    7,
    CmeMdpMbpSide::Bid,
    CmeMdpMbpUpdateAction::New,
    1,
    CmeMdpMbpLevel::new(101, 11, 1),
);
assert!(!session
    .observe_incremental(102, 22, 1_002, retained)?
    .is_applied());

let snapshot = CmeMdpMbpRecoverySnapshot::new(7, 101, 21, 1_001);
session.observe_snapshot(
    snapshot,
    &[CmeMdpMbpLevel::new(99, 8, 1)],
    &[],
)?;
session.complete_snapshot_installation()?;
assert!(!session.is_ready());

assert!(session
    .observe_replay_incremental(102, 22, 1_002, retained)?
    .is_applied());
session.complete_recovery(102, 22, 1_002)?;
assert!(session.is_ready());
# Ok::<(), Box<dyn std::error::Error>>(())
```

This composition is still not a complete recovery service. The host must
request the correct CME snapshot, preserve bounded retained payloads, decode
the exact channel-specific templates, coordinate instrument definitions, and
choose what to do when the queue overflows. The session ensures that whatever
policy the host chooses cannot silently expose a partially recovered book.

### CME conformance fault matrix

The pinned CME profile has a cross-component test matrix in
`crates/of_adapters/src/venues/cme/cme_conformance.rs`. The matrix is intentionally
small, deterministic, and independent from sockets or licensed market data.
It exercises the public profile boundaries as a consumer would use them:

| Scenario | Required invariant | Safe outcome |
| --- | --- | --- |
| Schema growth | A supported template may append fields without changing the required prefix | A larger declared block is accepted after the minimum block-length check; the decoder never reads beyond the supplied body |
| Unknown template | A template outside the exact channel profile is not treated as a known book message | The profile returns `UnsupportedTemplate` before book or sequence state can change |
| Redundant duplicate | Feed A and Feed B share one channel sequence domain | The first copy is admitted and a later copy is classified as `Duplicate`, regardless of feed source |
| Packet loss | A packet sequence can jump forward on both feeds | The channel reports `Gap`, enters recovery, and rejects subsequent packets as `AwaitingRecovery` |
| Channel restart | A new channel lifecycle must not inherit stale sequence evidence | `reset()` clears the sequence boundary, counters, and recovery gate; the next packet is a new `First` boundary |

The schema-growth case is deliberately bounded. It does not mean that every
future schema is compatible: the exact schema version, template identifier,
minimum fixed block length, group layout, field offsets, and body bounds still
must be validated by the selected profile. An appended extension that changes
the meaning or position of a required field is incompatible and must be
rejected by the profile-specific decoder.

The matrix also distinguishes local conformance evidence from venue
certification. Passing these tests proves that the implementation's local
state transitions are fail-closed. It does not prove network configuration,
recovery service entitlement, production channel selection, or CME
certification. CME's [AutoCert+ MDP 3.0 channel-reset test](https://www.cmegroup.com/tools-information/webhelp/autocert-mdp3/Content/ChannelReset.html)
is the authoritative venue test for that operational behavior, and CME's
[market-recovery guidance](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457323048)
must be applied to the exact channel and product.

## Nasdaq TotalView-ITCH 5.0 Payload Codec

The optional Cargo feature `nasdaq_itch` exposes a concrete payload codec for
the pinned Nasdaq TotalView-ITCH 5.0 specification:

```toml
[dependencies]
of_adapters = { version = "0.5", features = ["nasdaq_itch"] }
```

The official [Nasdaq TotalView-ITCH 5.0
specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
defines variable-length binary payload messages. Integer fields are
big-endian, alpha fields are ASCII and right-padded with spaces, timestamps are
nanoseconds since midnight, and price fields carry an implied decimal
precision. The implementation preserves those representations as integers and
borrowed byte slices.

The module is intentionally a payload boundary, not a complete feed handler:

```mermaid
flowchart LR
    Payload[Complete ITCH payload] --> Codec[NasdaqItch5Codec]
    Codec --> View[Borrowed ItchMessage]
    View --> Delivery[SoupBinTCP or MoldUDP64]
    Delivery --> Recovery[Sequence and recovery]
    Recovery --> Semantics[Stock locate and order state]
    Semantics --> Normalized[BookUpdate or TradePrint]
```

A decoded message can still be unusable for book reconstruction if its
delivery sequence has a gap, its stock-locate code is not present in the
current day's directory, or the local snapshot barrier has not completed.
Those concerns belong to delivery, recovery, and venue-profile layers. The
codec does not open sockets, maintain an order map, request GLIMPSE data, or
emit normalized runtime events.

### `ItchMessageType`

`ItchMessageType` maps each known ITCH 5.0 message byte to a typed Rust
variant. `from_byte` returns `None` for an unknown identifier, `as_byte` returns
the wire byte, and `expected_length` returns the exact complete-message length.
The known message set is:

| Byte | Variant | Meaning | Length |
| --- | --- | --- | ---: |
| `S` | `SystemEvent` | Feed and market lifecycle event | 12 |
| `R` | `StockDirectory` | Instrument and listing metadata | 39 |
| `H` | `StockTradingAction` | Trading state change | 26 |
| `Y` | `RegShoRestriction` | Regulation SHO status | 20 |
| `L` | `MarketParticipantPosition` | MPID and market-maker state | 26 |
| `V` | `MwcbDeclineLevel` | Circuit-breaker decline levels | 35 |
| `W` | `MwcbStatus` | Circuit-breaker breach | 12 |
| `K` | `IpoQuotingPeriodUpdate` | IPO quotation release update | 28 |
| `A` | `AddOrder` | Unattributed displayable order | 36 |
| `F` | `AddOrderWithMpid` | MPID-attributed displayable order | 40 |
| `E` | `OrderExecuted` | Execution at displayed price | 31 |
| `C` | `OrderExecutedWithPrice` | Execution with explicit price | 36 |
| `X` | `OrderCancel` | Partial displayed-quantity cancel | 23 |
| `D` | `OrderDelete` | Full order deletion | 19 |
| `U` | `OrderReplace` | Cancel-replace | 35 |
| `P` | `Trade` | Non-cross trade | 44 |
| `Q` | `CrossTrade` | Cross transaction | 40 |
| `B` | `BrokenTrade` | Broken previous execution | 19 |
| `I` | `Noii` | Net order imbalance indicator | 50 |
| `N` | `Rpii` | Retail price-improvement indicator | 20 |

`expected_length` is a contract check, not a framing operation. A caller must
first obtain a complete message from SoupBinTCP, MoldUDP64, or a replay fixture.
If the supplied slice is shorter or longer than the exact value, decoding
returns `ItchDecodeError::InvalidLength` and does not attempt field recovery.

### `ItchDecodeError`

`ItchDecodeError` is fail-closed and allocation-free:

| Variant | Meaning |
| --- | --- |
| `Binary` | The shared cursor could not read a complete field |
| `UnknownMessageType` | The first byte is not documented by the pinned profile |
| `InvalidLength` | Known message length does not exactly match the frame |
| `NonAscii` | A fixed-width alpha field contains a non-ASCII byte |

An incomplete TCP stream unit should normally be reported by the framing layer
as incomplete input and retried after more bytes arrive. It should not be
converted into an unknown message or partially applied to an order book.

### `ItchHeader`

`ItchHeader` is embedded in every typed message and contains the fields shared
by the ITCH layouts:

| Field | Meaning |
| --- | --- |
| `message_type` | Typed message identifier |
| `stock_locate` | Day-specific two-byte locate code, or zero for non-stock messages |
| `tracking_number` | Nasdaq internal tracking number |
| `timestamp_ns` | Nanoseconds since midnight in the feed's exchange clock domain |

`timestamp_ns` is not a Unix timestamp. A session/profile layer must combine it
with a trading-date policy before writing a canonical event timestamp. The
stock-locate value is also day-scoped; it must be joined with the current
Stock Directory messages rather than treated as a stable symbol identifier.

### Typed message structs

Each `Itch*` message struct contains the common `header` plus the fields in its
corresponding official layout. Alpha fields are borrowed `&[u8]` slices, so the
decoder does not allocate or create temporary strings.

| Type | Important fields and meaning |
| --- | --- |
| `ItchSystemEvent` | `event_code` identifies start/end-of-feed and market-hour transitions. |
| `ItchStockDirectory` | `stock`, market/status codes, round-lot data, issue classification, IPO/LULD/ETP flags, and leverage metadata. |
| `ItchStockTradingAction` | `stock`, `trading_state`, reserved byte, and four-byte `reason`. |
| `ItchRegShoRestriction` | `stock` and the restriction action code. |
| `ItchMarketParticipantPosition` | `mpid`, `stock`, primary-market-maker, market-maker-mode, and participant-state codes. |
| `ItchMwcbDeclineLevel` | Three integer prices with eight implied decimal places. |
| `ItchMwcbStatus` | The breached circuit-breaker level. |
| `ItchIpoQuotingPeriodUpdate` | `stock`, release time in seconds since midnight, qualifier, and four-decimal IPO price. |
| `ItchAddOrder` | Order reference, side, shares, `stock`, and four-decimal display price. |
| `ItchAddOrderWithMpid` | Add-order fields plus four-byte `attribution`. |
| `ItchOrderExecuted` | Order reference, executed shares, and match number. |
| `ItchOrderExecutedWithPrice` | Execution fields plus printable flag and four-decimal execution price. |
| `ItchOrderCancel` | Order reference and canceled shares. |
| `ItchOrderDelete` | Order reference for a full deletion. |
| `ItchOrderReplace` | Original/new references, new shares, and four-decimal price. |
| `ItchTrade` | Order reference, side, shares, `stock`, four-decimal price, and match number. |
| `ItchCrossTrade` | Shares, `stock`, four-decimal cross price, match number, and cross type. |
| `ItchBrokenTrade` | Match number of the execution that was broken. |
| `ItchNoii` | Paired/imbalance shares, direction, `stock`, far/near/current prices, cross type, and variation bucket. |
| `ItchRpii` | `stock` and retail-interest flag. |

Code fields remain raw bytes instead of being prematurely converted to enums.
The payload codec validates structure and ASCII, while a versioned venue
profile decides whether a flag is known, reserved, actionable, or an extension.
This preserves forward-compatible capture and lets certification tooling reject
unsupported semantics explicitly.

### `ItchMessage` and `NasdaqItch5Codec`

`ItchMessage<'a>` is the borrowed enum returned by the decoder. Its `header()`
method returns common metadata and `message_type()` returns the variant's
identifier without reparsing. `NasdaqItch5Codec` is a stateless zero-sized
wrapper with `new()` and `decode()` methods; it exists for composition APIs
that prefer a codec value over a free function.

```rust
#[cfg(feature = "nasdaq_itch")]
{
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
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

`decode_itch5` and `NasdaqItch5Codec::decode` have the same behavior. Both
borrow the input for the lifetime of the returned message and perform no
filesystem, network, JSON, or floating-point work. `itch5_message_length` is a
constant-time lookup for a type byte and returns `None` rather than guessing an
unknown message's size.

### `ItchGlimpseMessage` and `NasdaqGlimpse5Codec`

Nasdaq GLIMPSE 5.0 is the point-to-point snapshot complement to TotalView-ITCH.
The regular snapshot messages use the same ITCH layouts, while the terminal
`G` message contains one type byte followed by a 20-byte ASCII decimal
sequence. That sequence is the last TotalView-ITCH sequence represented by the
snapshot at the provider's snapshot boundary.

`decode_glimpse5` recognizes this one additional message and delegates every
other payload to `decode_itch5`. `ItchGlimpseMessage::Itch` therefore preserves
the same borrowed lifetime and typed message semantics as the regular codec.
`ItchGlimpseMessage::SnapshotEnd { sequence }` carries the parsed boundary.
`is_snapshot_end`, `snapshot_sequence`, and `as_itch` are constant-time helpers
for dispatch code. `NasdaqGlimpse5Codec` is a zero-sized wrapper with the same
behavior for callers that inject codecs into a composition object.

The decoder rejects a short or long `G`, non-digit sequence bytes, and decimal
overflow. It performs no allocation, does not request the snapshot, and does
not authenticate a SoupBinTCP connection. The caller still owns the framer,
credentials, TLS policy, snapshot completeness check, directory handling, and
order-book installation.

```rust,ignore
use of_adapters::{decode_glimpse5, ItchGlimpseMessage};

fn observe_snapshot_payload(payload: &[u8]) -> Result<Option<u64>, Box<dyn std::error::Error>> {
    match decode_glimpse5(payload)? {
        ItchGlimpseMessage::Itch(message) => {
            // Route A/F messages to ItchOrderBookSnapshot and R messages to
            // ItchStockLocateDirectory. Other valid messages belong to their
            // own ledger or control-plane policy.
            let _ = message.message_type();
            Ok(None)
        }
        ItchGlimpseMessage::SnapshotEnd { sequence } => Ok(Some(sequence)),
    }
}
```

The `G` sequence is not itself the next live sequence. A host should verify
that the snapshot ended, install its copied orders atomically, call
`RecoveryController::install_snapshot(sequence)`, and replay retained
incrementals starting at the following sequence. This ordering is explicit so
the decoder cannot accidentally declare a partial snapshot ready.

### `ItchStockLocateDirectory` and `ItchInstrument`

Nasdaq TotalView-ITCH uses a two-byte stock-locate field in order and trade
messages. It is a feed-session/trading-day address, not a permanent security
identifier. The `R` Stock Directory message is the metadata authority that
associates that address with an eight-byte symbol and the listing, status,
round-lot, IPO, LULD, and ETP fields needed by a venue profile. A consumer
must rebuild this association when the feed starts a new directory day.

`ItchInstrument` is the owned copy of one decoded Stock Directory record. It
copies the fixed-width fields because a decoded `ItchMessage` borrows a packet
buffer that may be reused as soon as the message has been dispatched. The
public fields retain the wire representation: code fields remain bytes,
`stock` remains eight bytes including right-padding, and numeric fields remain
the exact unsigned values published by ITCH. `stock()` and
`issue_sub_type()` expose the original fixed-width fields. `symbol()` returns
a borrowed slice with trailing ASCII spaces removed, without allocating or
silently applying case conversion, symbol aliases, or a global interning
policy.

`ItchStockLocateDirectory` owns one fixed table with 65,536 slots, covering
the complete `u16` locate domain. The table is allocated once by `new` or
`default`; `apply` replaces a slot in place, so an already-running session
does not allocate as directory messages arrive. `get` and `contains` are
constant-time indexed lookups. `iter` scans the bounded table and is intended
for diagnostics, readiness checks, and snapshots. `remove` supports explicit
profile cleanup, while `reset` clears all entries and retains the allocation
for the next session.

The update contract is deliberately narrow:

| Operation | Behavior | Why it matters |
| --- | --- | --- |
| `apply(directory)` | Copies one `R` record into its locate slot. | The directory outlives the borrowed packet. |
| `apply_message(message)` | Accepts only `StockDirectory`; rejects other message types. | Metadata and market-data messages cannot be mixed accidentally. |
| Locate `0` | Returns `InvalidStockLocate`. | Zero is used by ITCH messages without a stock identity. |
| Existing locate | Replaces the current record and leaves `len()` unchanged. | Replay and feed refreshes remain deterministic. |
| `reset()` | Clears mappings without releasing the table. | A new day cannot inherit stale locate meanings. |

```rust,ignore
use of_adapters::{ItchInstrument, ItchStockLocateDirectory};
use of_adapters::itch::decode_itch5;

fn apply_stock_directory(
    directory: &mut ItchStockLocateDirectory,
    payload: &[u8],
) -> Result<Option<ItchInstrument>, Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    directory.apply_message(&message)?;

    let locate = message.header().stock_locate;
    Ok(directory.get(locate).copied())
}

fn start_new_directory_day(directory: &mut ItchStockLocateDirectory) {
    directory.reset();
}
```

This feature stops at metadata ownership. It does not turn `stock` into a
canonical `SymbolId`, emit `BookUpdate` or `TradePrint`, maintain ITCH order
references, or declare the book synchronized. A full venue profile composes
the directory with the selected SoupBinTCP or MoldUDP64 delivery, sequence
and recovery controls, order-level state, and a separately configured symbol
registry. Keeping those responsibilities separate makes the directory useful
for live sessions, deterministic replay, and certification fixtures without
adding hidden allocation or semantic guesses to the payload decoder.

### `ItchOrderBook` and displayed-order state

The payload codec provides a borrowed message view and the directory provides
the day-specific locate metadata. Neither one reconstructs the displayed
order book. `ItchOrderBook` is the bounded state layer that owns one copied
record per active Nasdaq displayed order, indexed by its day-unique order
reference number.

The implementation uses a power-of-two open-addressed table. `new(capacity)`
allocates the table once and rejects zero or non-power-of-two capacities. The
caller chooses the capacity from the venue's expected maximum live order
count with burst headroom. Every subsequent lookup and transition uses
bounded linear probing. There is no `HashMap` growth, per-message allocation,
or hidden eviction on the feed path. `CapacityExceeded` is an explicit error;
it is never converted into removal of an unrelated order.

`ItchOrder` is an owned copy of the fields needed to continue tracking an
order after the transport buffer is reused. Its `shares` field is the current
displayed quantity. Its `stock` and `attribution` fields preserve the exact
fixed-width wire values, while `symbol()` removes only trailing ASCII spaces
and `attribution()` reports whether the original add used MPID attribution.
`ItchOrderSide` converts the raw `B`/`S` field to a typed value without
changing the stored wire byte.

The state transitions are:

| Message | Transition | Validation |
| --- | --- | --- |
| `A` / `F` | Insert an order with its initial displayed quantity. | Locate must be nonzero, side must be `B` or `S`, quantity must be nonzero, references must be unique, and fixed fields must have their documented widths. |
| `E` | Subtract executed shares at the displayed price. | The order must exist, the locate must match, and the reduction cannot exceed current shares. |
| `C` | Subtract executed shares and preserve execution price/printability. | The same order, locate, and quantity checks apply. |
| `X` | Subtract canceled shares. | Zero and excessive reductions are rejected. |
| `D` | Remove all remaining shares. | The order and locate must match. |
| `U` | Replace the old reference with a new reference and new quantity/price. | The old order must exist, the new reference must be unused, and the transition is atomic. |

When an execution or cancellation reaches zero, the order is removed and the
returned `ItchOrderBookUpdate` reports zero remaining shares. When a replace is
accepted, side, symbol, locate, and MPID attribution are retained from the
old order because Nasdaq does not include those fields in the replace message.
If the new reference is already active, the old order remains untouched.

```rust,ignore
use of_adapters::itch::decode_itch5;
use of_adapters::{ItchOrderBook, ItchOrderBookUpdate};

fn apply_frame(
    book: &mut ItchOrderBook,
    payload: &[u8],
) -> Result<ItchOrderBookUpdate, Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    Ok(book.apply_message(&message)?)
}

fn inspect(book: &ItchOrderBook, reference: u64) {
    if let Some(order) = book.get(reference) {
        println!(
            "order={} side={:?} shares={} price={}",
            order.order_reference_number,
            order.side(),
            order.shares,
            order.price
        );
    }
}
```

`apply_message` accepts only `A`, `F`, `E`, `C`, `X`, `D`, and `U`. It returns
`UnsupportedMessageType` for directory, administrative, trade, cross-trade,
and broken-trade messages. This is intentional. Nasdaq documents that `P`
non-cross trades do not alter the displayed book and that `B` broken trades
are final execution-history corrections, not instructions to restore an order.
Those messages belong in a separate trade or execution ledger; applying them
to this table would create a false displayed state.

The order table does not aggregate price levels, infer aggressor side, join a
locate to a canonical `SymbolId`, maintain a venue snapshot barrier, or emit
normalized `BookUpdate` events. A production Nasdaq profile composes it with
the stock-locate directory, SoupBinTCP or MoldUDP64 delivery, sequence and
recovery controls, and a separately tested event projection. The explicit
separation keeps hot-path ownership bounded and makes a malformed transition
observable instead of silently degrading book correctness.

### `ItchOrderBookSnapshot` and atomic recovery installation

`ItchOrderBookSnapshot` is the bounded control-plane collection used to turn a
provider's complete displayed-order response into an installable state. It
accepts only ITCH `A` and `F` add-order messages because those messages describe
the orders present in a snapshot. Executions, cancels, deletes, replacements,
trades, directory updates, and administrative messages are rejected rather
than interpreted relative to an unknown pre-snapshot state.

The builder reserves its caller-selected capacity at construction. Each
`push_order` or `push_message` validates nonzero stock locate, `B`/`S` side,
nonzero displayed shares, unique order references, and the capacity bound. The
builder owns copied fixed-width records, so the transport buffer may be reused
after a message is pushed. `reset` clears the entries while retaining its
reserved capacity for a subsequent recovery attempt.

`ItchOrderBook::install_snapshot` accepts a borrowed slice of already validated
or manually constructed orders and validates the complete slice again against
the destination capacity. Only after all entries pass does it clear and refill
the open-addressed table. A duplicate, invalid order, or capacity failure
therefore leaves the previous displayed state intact. Installation preserves
the order table's fixed allocation for later incremental processing; the
builder's bounded collection is the only recovery-side allocation.

```rust,ignore
use of_adapters::itch::decode_itch5;
use of_adapters::{ItchOrderBook, ItchOrderBookSnapshot};

fn install_verified_snapshot(
    book: &mut ItchOrderBook,
    add_messages: &[&[u8]],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut snapshot = ItchOrderBookSnapshot::new(book.capacity())?;
    for payload in add_messages {
        let message = decode_itch5(payload)?;
        snapshot.push_message(&message)?;
    }

    // Verify the provider's snapshot-end marker and sequence boundary before
    // this call. The generic collection does not own a venue transport.
    snapshot.install_into(book)?;
    Ok(())
}
```

The profile convenience methods
`NasdaqItchSoupBinTcpProfile::install_order_book_snapshot` and
`NasdaqItchMoldUdp64Profile::install_order_book_snapshot` delegate to the same
atomic order-table operation. They do not update session phase, packet
sequence, directory contents, or `RecoveryController`. That separation is
intentional: Nasdaq GLIMPSE reports the TotalView-ITCH sequence represented by
its snapshot, but the generic profile must not invent how a host requests
GLIMPSE, authenticates, receives, or validates that provider-specific stream.
The host installs the verified order set, installs the provider sequence into
its recovery controller, replays retained contiguous incrementals, and only
then marks the book live.

### ITCH transitions and wire-semantic event projection

The compact `ItchOrderBookUpdate` is sufficient when a caller only needs to
know which lifecycle operation was accepted. It is not sufficient for every
downstream consumer: a terminal delete removes the order from the table, so a
price-level accumulator needs the deleted order's old side and price in order
to subtract the correct contribution. `ItchOrderBook::apply_message_detailed`
adds that evidence without changing `apply_message` or the existing update
enum.

`ItchOrderBookTransition` contains three fields:

| Field | Meaning |
| --- | --- |
| `update` | The same accepted compact transition returned by `apply_message`. |
| `before` | A copied order record immediately before the mutation, if one existed. |
| `after` | A copied order record immediately after the mutation, if one remains active. |

The combinations are deterministic. An add is `None` to `Some`; a partial
execution or cancellation is `Some` to `Some`; a terminal execution,
cancellation, or delete is `Some` to `None`; and a replace is the old order in
`before` and the new reference in `after`. The method uses the same validation
and mutation path as `apply_message` and does not allocate on the message
path.

The transition is then consumed by `ItchEventProjector`. This projector is an
additive boundary between the venue model and `of_core`. It deliberately does
not manufacture `RawEvent::Book` or `TradePrint` values because ITCH order
messages are order-level, while `RawEvent::Book` is price-level, and an ITCH
trade's `B` or `S` indicator is not automatically a proven aggressor side.

```mermaid
flowchart LR
    Message[Decoded borrowed ITCH message] --> Book[ItchOrderBook]
    Book --> Evidence[ItchOrderBookTransition]
    Directory[ItchStockLocateDirectory] --> Projector[ItchEventProjector]
    Message --> Projector
    Evidence --> Projector
    Projector --> Callback[Caller callback with copied event]
    Callback --> Aggregate[Explicit price level policy]
    Callback --> History[Trade or audit history]
    Callback --> Normalize[Optional canonical core conversion]
```

`ItchProjectedEvent` is `Copy` and contains fixed-width fields. It is safe to
forward from a borrowed decode callback to a bounded queue or a preallocated
aggregator without first allocating a `String` or a heap-backed event list.
Its variants preserve the source classification:

| Variant | Source messages | Contract |
| --- | --- | --- |
| `Book` with `Upsert` | `A`, `F`, partial `E`, `C`, `X`, and replacement `U` target | One displayed order is present at its current wire price and quantity. |
| `Book` with `Delete` | Terminal reductions, `D`, and replacement `U` source | One displayed order is no longer present. |
| `Trade` | `P` | Non-cross execution; `side` is the feed indicator, not inferred aggressor side. |
| `CrossTrade` | `Q` | Cross print with price, quantity, cross type, and match number. |
| `BrokenTrade` | `B` | Execution-history correction; it does not restore book state. |
| `Directory` | `R` | Copied directory record after the caller applies it. |
| `Control` | Other valid administrative messages | Preserve message identity and timing for a specialized consumer. |

`ItchProjectedSymbol` copies the eight-byte symbol and stock-locate value from
the day-scoped directory. Its `symbol()` method returns a borrowed slice with
right-padding spaces removed. It does not convert the value to `SymbolId`,
perform Unicode normalization, or assume that a display symbol is a permanent
global identity. A host must own that mapping policy and the behavior for
missing, changed, or reused listings.

```rust,ignore
use of_adapters::itch::{decode_itch5, ItchMessage};
use of_adapters::{
    ItchEventProjector, ItchOrderBook, ItchProjectedEvent,
    ItchStockLocateDirectory,
};

fn handle_message(
    book: &mut ItchOrderBook,
    directory: &mut ItchStockLocateDirectory,
    payload: &[u8],
    sequence: u64,
    receive_time_ns: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let message = decode_itch5(payload)?;
    if let ItchMessage::StockDirectory(record) = &message {
        directory.apply(record)?;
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
            ItchProjectedEvent::Book { .. } => update_order_level(event),
            ItchProjectedEvent::Trade { .. }
            | ItchProjectedEvent::CrossTrade { .. }
            | ItchProjectedEvent::BrokenTrade { .. }
            | ItchProjectedEvent::Directory { .. }
            | ItchProjectedEvent::Control { .. } => record_history(event),
        },
    )?;
    Ok(())
}

# fn update_order_level(_event: ItchProjectedEvent) {}
# fn record_history(_event: ItchProjectedEvent) {}
```

The projector returns `MissingInstrument` when a stock-locate-dependent
message arrives before the directory mapping. It returns
`MissingOrderTransition` when an order lifecycle message is supplied without
the detailed book result, and `InvalidSide` if a manually supplied or future
wire-side value is not `B` or `S`. These are readiness and contract errors;
the host must not fabricate a symbol, discard the event silently, or continue
normalized output with an unverifiable book.

## Composed Nasdaq ITCH over SoupBinTCP Profile

`NasdaqItchSoupBinTcpProfile` composes the protocol and state components above
into one bounded application profile for Nasdaq TotalView-ITCH carried inside
SoupBinTCP. It connects transport-envelope handling, session sequencing,
payload decoding, instrument metadata, and displayed-order state while keeping
network resources and deployment policy outside the library.

```mermaid
flowchart LR
    Bytes[Caller-owned TCP or replay bytes] --> Framer[SoupBinTcpFramer]
    Framer --> Packet[Borrowed SoupBinTCP packet]
    Packet --> Profile[NasdaqItchSoupBinTcpProfile]
    Profile --> Session[Session and implicit sequence]
    Profile --> Codec[Borrowed ITCH 5 decoder]
    Codec --> Directory[Stock-locate directory]
    Codec --> Orders[Displayed-order table]
    Profile --> Event[Typed profile event]
    Event --> Projection[Venue-specific projection]
    Projection --> Core[Normalized Orderflow events]
```

The processing boundary is deliberately explicit:

1. The caller feeds TCP or replay bytes into its own `SoupBinTcpFramer`.
2. The caller passes each borrowed `SoupBinTcpPacket` to
   `on_server_packet`.
3. The profile validates the SoupBinTCP session transition and, for a
   sequenced `S` packet, decodes ITCH before advancing the application
   sequence.
4. A valid `R` Stock Directory message is applied to the day-scoped
   directory.
5. A valid displayed-order message is applied to the fixed-capacity order
   table.
6. A typed `ItchSoupBinTcpEvent` is returned for projection, audit, replay,
   or supervision.

The profile does not open a socket, configure TLS, retain credentials, own
framer storage, schedule reconnects, or convert Nasdaq symbols to `SymbolId`.
These concerns vary by deployment and remain with the host. The same profile
can therefore serve a synchronous TCP loop, a replay reader, a certification
harness, or an externally managed asynchronous transport without forcing an
executor into the adapter crate.

### `ItchSoupBinTcpProfileError`

This error preserves the failure layer rather than flattening protocol faults
into text:

| Variant | Meaning | Host response |
| --- | --- | --- |
| `Session` | SoupBinTCP packet, login, lifecycle, or sequence failure | Stop or reconnect the session according to host policy. |
| `ItchDecode` | The complete application payload is not valid ITCH 5.0 | Do not advance the application sequence; close or discard the malformed stream. |
| `Directory` | A Stock Directory update violates bounded directory rules | Treat market state as untrusted and perform controlled recovery. |
| `OrderBook` | A displayed-order transition is inconsistent or capacity is exhausted | Stop normalized emission and rebuild or discard the profile. |

The error is `Copy` and contains no owned diagnostic string. A low-latency
host can count variants and attach connection or symbol context outside the
decoder without allocating on this error path.

### `ItchSoupBinTcpEvent<'a>`

The profile returns a borrowed event so the decoded payload stays in caller
storage:

| Variant | Meaning |
| --- | --- |
| `Debug { payload }` | SoupBinTCP diagnostic bytes. The host may log or ignore them. |
| `LoginAccepted { session, next_sequence }` | Login succeeded; `next_sequence` is the first expected `S` sequence. |
| `LoginRejected { reason }` | Login failed with a typed standard or unknown reason. |
| `SequencedMessage { sequence, message, directory_updated, order_update }` | One decoded ITCH message and the bounded state transitions it caused. |
| `ServerHeartbeat` | Server liveness packet with no application data. |
| `EndOfSession` | The server ended the session and day-specific market state was cleared. |

For `SequencedMessage`, `directory_updated` is true only for an accepted `R`
message. `order_update` is present for accepted `A`, `F`, `E`, `C`, `X`, `D`,
and `U` transitions. It is `None` for valid messages that do not mutate
displayed-order state, including `P`, `Q`, `B`, and administrative messages.
The original typed `message` remains available for a separate trade or
execution-history ledger.

The lifetime `'a` is tied to the framer's scratch storage. Consume or copy the
event before calling another mutating framer method or reusing that storage.
Copying the event copies slice references, not the wire bytes.

`on_server_packet_projected(packet, ts_recv_ns, callback)` is an additive
convenience path for hosts that want the event projector composed into the
SoupBinTCP profile. It retains the existing `on_server_packet` method and
`ItchSoupBinTcpEvent` shape. For an accepted ITCH payload it applies detailed
order evidence and invokes the callback with copied `ItchProjectedEvent`
values. The callback is not invoked for login responses, debug packets,
heartbeats, rejected packets, or end markers.

The receive timestamp is supplied by the host. This keeps replay deterministic
and avoids hiding a clock read inside the profile's hot path. Before session
admission, the projected path checks that order, trade, and cross messages have
a directory mapping. A missing mapping returns the typed `Projection` error
without consuming the SoupBinTCP sequence.

```rust,ignore
use of_adapters::{
    ItchProjectedEvent, ItchSoupBinTcpEvent, NasdaqItchSoupBinTcpProfile,
};

fn handle_packet(
    profile: &mut NasdaqItchSoupBinTcpProfile,
    packet: of_adapters::SoupBinTcpPacket<'_>,
    receive_time_ns: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let event = profile.on_server_packet_projected(packet, receive_time_ns, |event| {
        match event {
            ItchProjectedEvent::Book { .. } => update_book(event),
            ItchProjectedEvent::Trade { .. }
            | ItchProjectedEvent::CrossTrade { .. }
            | ItchProjectedEvent::BrokenTrade { .. }
            | ItchProjectedEvent::Directory { .. }
            | ItchProjectedEvent::Control { .. } => record_event(event),
        }
    })?;
    if matches!(event, ItchSoupBinTcpEvent::EndOfSession) {
        mark_feed_closed();
    }
    Ok(())
}

# fn update_book(_event: ItchProjectedEvent) {}
# fn record_event(_event: ItchProjectedEvent) {}
# fn mark_feed_closed() {}
```

### `NasdaqItchSoupBinTcpProfile`

The profile owns three bounded components:

| Component | Responsibility | Allocation behavior |
| --- | --- | --- |
| `SoupBinTcpSession` | Login phase, session identifier, and implicit application sequence | Fixed-size state only. |
| `ItchStockLocateDirectory` | Day/session mapping from `u16` locate to copied instrument metadata | Allocated once for all 65,536 locate values. |
| `ItchOrderBook` | Current displayed order by day-unique reference number | Allocated once using caller-selected power-of-two capacity. |

| Method | Meaning |
| --- | --- |
| `new(order_capacity)` | Constructs empty bounded state without network I/O. The capacity follows `ItchOrderBook::new` rules. |
| `session()` | Returns the read-only SoupBinTCP session view. |
| `directory()` | Returns the read-only day-scoped stock-locate directory. |
| `order_book()` | Returns the read-only displayed-order state. |
| `begin_login()` | Records that the host sent a login request; it does not encode or transmit credentials. |
| `on_server_packet(packet)` | Validates and applies one borrowed server packet, returning an event or layered error. |
| `on_server_packet_projected(packet, ts_recv_ns, callback)` | Applies one packet and emits copied `ItchProjectedEvent` values in accepted message order. |
| `install_order_book_snapshot(orders)` | Atomically replaces displayed-order state after the host verifies its provider snapshot boundary; leaves session, sequence, and directory state unchanged. |
| `reset_market_state()` | Clears directory and order state while retaining session phase; use with an explicit snapshot/recovery procedure. |
| `disconnect()` | Returns the session to `Disconnected` and clears all day-specific state. |

Construction fails when the order capacity is invalid. During normal operation
the profile performs no per-message heap allocation. A capacity failure is a
correctness failure, not a reason to evict an unknown order.

### Sequence and recovery behavior

For a sequenced packet, the profile calls the ITCH decoder before passing the
packet to `SoupBinTcpSession`. A truncated payload, unknown message identifier,
or wrong fixed length returns `ItchSoupBinTcpProfileError::ItchDecode` while
`next_sequence()` remains unchanged. This ordering prevents malformed
application data from silently consuming a valid sequence boundary.

Directory and order-book application occurs after decode and after the session
has admitted the packet. If either state layer fails, the profile cannot roll
back the session sequence or an earlier state mutation. The host must stop
normalized output and use a controlled reset, snapshot, or reconnect procedure
rather than continuing with an unverifiable book.

`EndOfSession` clears the directory and order book because their identities are
day/session scoped. `reset_market_state` keeps the session alive for a host
that has an independent snapshot barrier; `disconnect` clears protocol and
market state for a new login.

### Complete host-side composition

The example shows the intended ownership boundary. A real host supplies
bounded read chunks, performs TLS and credential handling, and sends the login
request using its own transport policy.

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
                    // Resolve the locate in the host's canonical-symbol registry.
                }
                if let Some(update) = order_update {
                    // Project the accepted transition into price-level or audit state.
                    let _ = update;
                }
                println!("accepted {:?} at {sequence}", message.message_type());
            }
            ItchSoupBinTcpEvent::Debug { payload } => eprintln!("debug: {payload:?}"),
            ItchSoupBinTcpEvent::LoginRejected { reason } => {
                eprintln!("login rejected: {reason:?}");
            }
            ItchSoupBinTcpEvent::ServerHeartbeat => {}
            ItchSoupBinTcpEvent::EndOfSession => {
                eprintln!("session ended; market state was cleared");
            }
        }
        // The borrowed event is consumed before the next framer mutation.
    }
    Ok(())
}

fn build_profile() -> Result<NasdaqItchSoupBinTcpProfile, Box<dyn std::error::Error>> {
    let mut profile = NasdaqItchSoupBinTcpProfile::new(1 << 20)?;
    profile.begin_login()?;
    Ok(profile)
}
```

The profile intentionally does not emit `BookUpdate` directly. A production
host still needs an explicit symbol registry, price-scale policy, trade
ledger, and recovery barrier before it can claim normalized market-data
readiness.

## Canonical Timestamp and Fixed-Point Normalization

### Why protocol conversion needs a shared boundary
## Canonical Timestamp and Fixed-Point Normalization

### Why protocol conversion needs a shared boundary

Wire protocols encode time and numeric values according to their own
bandwidth, venue, and historical constraints. Nasdaq TotalView-ITCH 5.0 uses
nanoseconds since midnight for timestamps and integer price fields accompanied
by a decimal precision. FIX uses textual timestamp types whose normal
precision is milliseconds but may be extended by bilateral agreement. A
provider adapter must preserve these distinctions at the wire boundary and
then produce the stable Orderflow representation: non-negative nanoseconds
for timestamps and integer-normalized values for prices and sizes.

The normalization module is deliberately independent of the runtime, core
analytics, transport, and clock. It performs checked arithmetic and parsing;
the venue profile supplies context such as the trading date, epoch, symbol
tick size, or the scale specified by the venue. This keeps replay deterministic
and prevents a host locale or floating-point rounding mode from changing a
normalized event.

### `TimestampUnit`

`TimestampUnit` identifies the unit of a non-negative integer timestamp:
`Seconds`, `Milliseconds`, `Microseconds`, or `Nanoseconds`. Its
`nanoseconds_multiplier` method returns the exact multiplier used by the
conversion. The type does not represent a calendar timestamp and does not
encode a timezone or epoch.

`to_nanoseconds(value)` performs checked multiplication and returns the
canonical `u64` value. It returns `TimestampConversionError::Overflow` when
the input cannot fit. `from_nanoseconds(nanoseconds)` performs an exact
division and returns `PrecisionLoss` when the value contains subunits that
would be discarded. The latter behavior is intentional: a conversion helper
must not silently turn a nanosecond event into an earlier millisecond event.

```rust
use of_adapters::{TimestampConversionError, TimestampUnit};

assert_eq!(
    TimestampUnit::Milliseconds.to_nanoseconds(1_700_000_000_123)?,
    1_700_000_000_123_000_000
);
assert_eq!(
    TimestampUnit::Milliseconds.from_nanoseconds(1),
    Err(TimestampConversionError::PrecisionLoss {
        unit: TimestampUnit::Milliseconds
    })
);
# Ok::<(), Box<dyn std::error::Error>>(())
```

### `TimestampConversionError`

`TimestampConversionError` distinguishes three conditions:

| Variant | Definition | Correct response |
| --- | --- | --- |
| `Overflow` | Multiplication or addition cannot fit in `u64` nanoseconds. | Reject the event or mark the feed malformed according to the profile. |
| `PrecisionLoss { unit }` | A canonical timestamp is not exactly representable in the requested coarser unit. | Do not truncate; retain nanoseconds or reject the conversion. |
| `InvalidSubsecond { nanoseconds }` | A seconds-plus-fraction input has a fraction greater than or equal to one second. | Reject the malformed timestamp. |

### `combine_timestamp_parts`

`combine_timestamp_parts(seconds, subsecond_nanoseconds)` is for protocols
that split a timestamp into a whole-second field and a nanosecond fraction. It
checks that the fraction is in `[0, 1_000_000_000)` and checks both the
seconds multiplication and final addition. The result is directly suitable
for the existing `ts_exchange_ns` and `ts_recv_ns` fields.

```rust
use of_adapters::combine_timestamp_parts;

let timestamp = combine_timestamp_parts(34_200, 125_000_000)?;
assert_eq!(timestamp, 34_200_125_000_000);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The helper does not add a date. If a venue publishes seconds since midnight,
the profile must associate the value with the correct trading date before
converting it to an epoch timestamp. If the normalized model is intentionally
session-relative, the profile can retain the returned nanoseconds as a
session-relative value. That decision belongs to the profile, not to this
arithmetic primitive.

### `FixedPointScale`

`FixedPointScale` is a validated decimal precision. `new(decimal_places)`
accepts zero through 18 places and computes the corresponding integer factor
without floating-point operations. `decimal_places()` returns the precision;
`factor()` returns `10^decimal_places`.

The 18-place limit is deliberate. It keeps the factor within `u64` while
leaving the normalized result bounded by `i64`, which is the representation
used by `of_core` for prices and sizes. Profiles should select the precision
defined by the provider message, not the display precision chosen by a UI.

### `FixedPointError`

`FixedPointError` covers both input parsing and output formatting:

| Variant | Definition |
| --- | --- |
| `InvalidScale { decimal_places }` | More than 18 decimal places were requested. |
| `Empty` | No input bytes were supplied. |
| `NoDigits` | The input contained only a sign or decimal point. |
| `InvalidCharacter { offset }` | The input contains whitespace, exponent notation, or another unsupported byte. |
| `MultipleDecimalPoints { offset }` | A second decimal point was encountered. |
| `TooManyFractionalDigits { offset, max }` | The wire value has non-zero fractional digits beyond the profile scale. Trailing zeroes are accepted. |
| `Overflow` | The exact scaled value cannot fit in `i64`. |
| `BufferTooSmall { required }` | The caller's formatting buffer cannot hold the exact output. |

The parser rejects instead of rounding. For example, a scale of four accepts
`65000.5` and returns the exact integer `650005000`; it also accepts a wider
wire representation such as `65000.5000` because the extra digits are zero.
It rejects `65000.50001` because that value would require rounding. A profile
that has a documented rounding rule must perform that rule explicitly before
calling the helper and record the policy in its
capability/evidence documentation.

### `parse_fixed_point`

`parse_fixed_point(input, scale)` accepts an ASCII byte slice with an optional
leading `+` or `-`, an optional decimal point, and decimal digits. Missing
fractional digits are padded with zero. The returned `i64` is the exact value
multiplied by `scale.factor()`. The function does not allocate, create a
temporary string, accept exponent notation, or use a floating-point parser.

```rust
use of_adapters::{parse_fixed_point, FixedPointScale};

let scale = FixedPointScale::new(4)?;
assert_eq!(parse_fixed_point(b"-0.5", scale)?, -5_000);
assert_eq!(parse_fixed_point(b"7", scale)?, 70_000);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The caller should pass the borrowed field slice directly from a codec view.
If the codec exposes a `&str`, calling `.as_bytes()` is still allocation-free.
The `of_adapters` Binance profile uses this same parser for its configured
price and quantity precision, so malformed or overflowing decimals follow the
same strict contract as custom profiles.

### `format_fixed_point`

`format_fixed_point(value, scale, output)` is the bounded inverse of the
parser. It writes exactly `scale.decimal_places()` fractional digits into the
caller-owned output slice and returns the number of bytes written. It writes
no terminator and returns `BufferTooSmall { required }` before mutating the
output when capacity is insufficient. This makes it suitable for a protocol
encoder that already owns a scratch buffer.

```rust
use of_adapters::{format_fixed_point, FixedPointScale};

let scale = FixedPointScale::new(4)?;
let mut output = [0_u8; 16];
let length = format_fixed_point(-5_000, scale, &mut output)?;
assert_eq!(&output[..length], b"-0.5000");
# Ok::<(), Box<dyn std::error::Error>>(())
```

These helpers preserve the existing public data model. They add reusable
conversion tools for adapter authors; they do not change `BookUpdate`,
`TradePrint`, any `#[repr(C)]` layout, or any binding signature. See the
[Nasdaq TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
and [FIX timestamp definitions](https://www.fixtrading.org/online-specification/introduction/)
when deciding which source unit and precision a venue profile must declare.

## Sequence Foundation

### `SequenceDomain`

`SequenceDomain` documents what a provider sequence counts. `Packet` is useful
for UDP or multicast datagrams, `Message` for application messages, `Channel`
for a provider channel, `Partition` for a shard, and `Instrument` for a
per-symbol stream. The enum is descriptive metadata; it does not change the
sequence arithmetic.

### `SequenceObservation`

`SequenceObservation` is the result of passing one value to a
`SequenceTracker`:

| Variant | Meaning | Tracker advances? |
| --- | --- | --- |
| `First` | First accepted value in an empty domain | Yes |
| `Next` | Exactly the next contiguous value | Yes |
| `Duplicate` | Exactly the last accepted value | No |
| `Gap` | A value greater than the next expected value | No |
| `OutOfOrder` | An older value that is not the exact duplicate | No |
| `Exhausted` | The last accepted value was `u64::MAX` | No |

`is_contiguous()` is the safe admission test for normal incremental mutation.
`requires_recovery()` identifies a gap or sequence exhaustion. Duplicate and
out-of-order policy remains profile-specific because some venues provide
redundant feeds while others require an immediate snapshot.

### `SequenceTracker`

`SequenceTracker` stores one optional last-accepted value and one
`SequenceDomain`. It has no heap allocation and no locking. `new` creates an
empty domain, `with_last` restores a known boundary, `last` reads the accepted
boundary, `next_expected` returns the next representable contiguous value,
`reset` clears the boundary, and `observe` classifies and conditionally accepts
one value.

The tracker intentionally does not advance after `Gap`, `Duplicate`, or
`OutOfOrder`. This prevents a decoder from silently making an incomplete book
look continuous. The recovery layer should repair or replace the affected
state, then call `reset` or observe the correct post-recovery boundary according
to the venue profile.

```rust
use of_adapters::{SequenceDomain, SequenceObservation, SequenceTracker};

let mut tracker = SequenceTracker::new(SequenceDomain::Partition);
assert!(tracker.observe(7).is_contiguous());
assert!(tracker.observe(8).is_contiguous());
let observation = tracker.observe(10);
assert!(matches!(observation, SequenceObservation::Gap { .. }));
assert!(observation.requires_recovery());
assert_eq!(tracker.last(), Some(8));
```

The cursor and sequence tracker are protocol-neutral. They do not establish
sockets, perform retries, recover snapshots, or emit normalized events. A
venue profile remains responsible for applying the provider's exact framing,
sequence scope, duplicate policy, recovery service, and readiness barrier.

## Snapshot and Incremental Recovery

### Why recovery is a separate contract

A connected transport is not equivalent to a valid order book. A venue may
send a snapshot on one channel and updates on another, may require a replay
request after a packet gap, or may provide a refresh endpoint after a
reconnect. Until a consumer has an authoritative snapshot and has applied all
required incrementals in order, it must not expose the book as live to
analytics, execution logic, or downstream users.

`RecoveryController` supplies that readiness barrier without coupling
`of_adapters` to a socket library, a particular snapshot API, or a particular
payload type. It owns only a [`SequenceTracker`], the current recovery state,
and a bounded count of payloads that the adapter says it has retained. The
adapter owns the actual payload bytes or decoded updates. This division keeps
the controller deterministic and allocation-free while allowing venue
profiles to use fixed-size rings, packet references, or provider-native replay
handles.

### `RecoveryState`

`RecoveryState` tells a runtime whether a channel is allowed to mutate a
canonical book and what recovery action is required.

| Variant | Definition and operational rule |
| --- | --- |
| `AwaitingSnapshot` | No trusted snapshot boundary exists. Incrementals may be counted as buffered, but they cannot be applied to a canonical book. |
| `Live` | The current sequence boundary is contiguous and new valid incrementals may be applied. |
| `GapDetected` | An incremental was higher than the next expected value. The adapter must obtain a snapshot or a venue-supported retransmission before resuming normal application. |
| `Replaying` | A verified snapshot was installed and buffered incrementals are being applied from that boundary. |
| `Failed` | A bounded safety limit or sequence-domain exhaustion made continuation unsafe. The caller must explicitly call `reset` before beginning a new recovery cycle. |

### `RecoveryOperation`

`RecoveryOperation` identifies the operation included in
`RecoveryError::InvalidTransition`. It is useful for metrics and diagnostics:
`MarkLive`, `RequestSnapshot`, `InstallSnapshot`, `CompleteReplay`,
`ObserveIncremental`, and `BufferIncremental`. The enum does not execute a
transition itself; it describes which caller action was rejected.

### `RecoveryError`

`RecoveryError` makes unsafe recovery behavior explicit:

| Variant | Meaning |
| --- | --- |
| `ZeroBufferCapacity` | Construction was requested with no room for retained incrementals. |
| `InvalidTransition { state, operation }` | The requested operation is not valid in the current state. |
| `BufferFull { capacity }` | Retaining another incremental would exceed the configured bound; the controller moves to `Failed`. |
| `ReplayPending { buffered }` | `complete_replay` was called before all caller-retained updates were reapplied. |

The controller does not silently drop an update when a bound is reached. A
caller can record the typed error, stop publishing the book, and choose a
venue-specific recovery policy. This fail-closed behavior is especially
important for multicast or lossy transports where an apparently current book
can otherwise conceal a missing update range.

### `RecoveryDecision`

`RecoveryDecision` is the result of `RecoveryController::observe_incremental`.
It separates an update that can be applied from one that must be retained or
investigated.

| Variant | Meaning |
| --- | --- |
| `Applied(SequenceObservation)` | The value was the first or next contiguous sequence and the controller advanced its boundary. |
| `Buffered { sequence, buffered }` | The channel is waiting for a snapshot; the caller must retain the payload and the reported count is the new pending total. |
| `Gap { expected, received, buffered }` | The received value exposed a missing range. The controller enters `GapDetected` and counts the received payload as retained. |
| `Duplicate { last }` | The value repeats the accepted boundary and does not advance state. |
| `OutOfOrder { last, received }` | The value is older than the accepted boundary and does not advance state. |
| `Exhausted { last, received }` | The sequence domain reached `u64::MAX`; the controller enters `Failed`. |

The `Buffered` and `Gap` variants do not contain the payload because the
shared primitive must not allocate or assume whether a message is raw bytes,
a decoded book update, or an offset into a replay store. The caller should
retain exactly one payload for each successful buffered decision.

### `RecoveryController`

`RecoveryController` is created for one [`SequenceDomain`] and a positive
maximum number of retained incrementals:

```rust
use of_adapters::{RecoveryController, RecoveryState, SequenceDomain};

let mut recovery = RecoveryController::new(SequenceDomain::Channel, 1024)?;
assert_eq!(recovery.state(), RecoveryState::AwaitingSnapshot);
assert_eq!(recovery.domain(), SequenceDomain::Channel);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Its read-only methods expose `state`, `domain`, `last_sequence`,
`next_expected`, `max_buffered_incrementals`, and `buffered_incrementals`.
These methods are `const` and do not allocate, so a poll loop can inspect
readiness without creating a diagnostic snapshot.

The transition methods are deliberately narrow:

| Method | Use |
| --- | --- |
| `mark_live(last_sequence)` | Set an authoritative initial boundary for feeds without a separate snapshot. |
| `request_snapshot()` | Move `GapDetected` to `AwaitingSnapshot` before requesting provider recovery. Calling it while already awaiting a snapshot is idempotent. |
| `install_snapshot(last_sequence)` | Install a verified boundary and enter `Replaying`. The value must be the final sequence represented by the snapshot. |
| `observe_incremental(sequence)` | Classify and, when safe, accept one sequence value. The caller handles the corresponding payload. |
| `complete_replay()` | Move `Replaying` to `Live` only when the pending retained count is zero. |
| `reset()` | Clear the boundary and pending count and return to `AwaitingSnapshot`. |

The expected snapshot flow is:

```mermaid
stateDiagram-v2
    [*] --> AwaitingSnapshot
    AwaitingSnapshot --> AwaitingSnapshot: buffer incremental
    AwaitingSnapshot --> Replaying: install verified snapshot
    Replaying --> Replaying: apply contiguous retained incremental
    Replaying --> Live: complete replay with zero pending
    Live --> Live: apply contiguous incremental
    Live --> GapDetected: observe sequence gap
    GapDetected --> AwaitingSnapshot: request snapshot
    GapDetected --> Failed: bounded retention exhausted
    AwaitingSnapshot --> Failed: bounded retention exhausted
    Live --> Failed: sequence domain exhausted
    Failed --> AwaitingSnapshot: reset
```

```rust
use of_adapters::{
    RecoveryController, RecoveryDecision, RecoveryState, SequenceDomain,
    SequenceObservation,
};

let mut recovery = RecoveryController::new(SequenceDomain::Channel, 256)?;

// The transport delivered an update before its snapshot. Retain its payload
// in the adapter's bounded store when the decision says it was admitted.
assert!(matches!(
    recovery.observe_incremental(501)?,
    RecoveryDecision::Buffered {
        sequence: 501,
        buffered: 1
    }
));

// Snapshot sequence 500 is now authoritative.
recovery.install_snapshot(500)?;
assert_eq!(recovery.state(), RecoveryState::Replaying);

// Decode the retained payload and pass its sequence back in replay order.
assert!(matches!(
    recovery.observe_incremental(501)?,
    RecoveryDecision::Applied(SequenceObservation::Next { received: 501 })
));
recovery.complete_replay()?;
assert_eq!(recovery.state(), RecoveryState::Live);
# Ok::<(), Box<dyn std::error::Error>>(())
```

During `Replaying`, every contiguous observation decrements the controller's
pending count. Therefore a venue adapter should separate buffered replay from
new live input, preserve order in its bounded storage, and call
`complete_replay` only after all retained payloads have been consumed. A
duplicate or older sequence is reported but does not move the state to
recovery; a gap does move to `GapDetected`, because the missing range proves
that the current canonical state cannot be trusted without repair. `mark_live`
exists for feeds whose first trusted boundary is supplied by the transport
itself, and must not be used to hide a gap.

### Range-based REST snapshot recovery

Some WebSocket venues do not publish one scalar sequence number per message.
Instead, an update carries an inclusive range: the first identifier commonly
appears as `U` and the final identifier as `u`. The range means that the update
represents every provider sequence from its first identifier through its final
identifier, even when the payload contains only the net book changes needed by
the venue's protocol. Treating the final identifier as a scalar without
checking the first identifier can incorrectly accept a gap hidden inside a
multi-sequence update.

[`UpdateRange`] is the value object used to preserve both boundaries. It
rejects a reversed range at construction, exposes constant-time accessors, and
does not copy the provider payload. A range is metadata; the caller still owns
the decoded bids, asks, trades, or other application data associated with it.

[`RestSnapshotRecovery`] composes this range metadata with the existing
[`RecoveryController`]. It is designed for the common workflow in which a
stream is opened first, updates are retained while an HTTP snapshot is
requested, and the snapshot's final update identifier is then used to
reconcile the retained stream. The coordinator owns only a sequence tracker,
the first retained identifier, and a bounded retained-count barrier. It does
not own an HTTP client, URL, API key, certificate, proxy, JSON parser, or order
book. This separation is intentional: every venue can supply its own
authentication and transport policy without forcing an HTTP dependency or
secret-handling convention into the low-latency adapter crate.

The state machine has two related entry points:

| Method | Intended feed contract | Initial behavior |
| --- | --- | --- |
| `observe_incremental(range)` | A REST or other authoritative snapshot is required | Retains a bounded count before the snapshot; reconciles replay after installation |
| `observe_live_range(range)` | The first delivered range is explicitly authoritative | Starts live at the first range, then applies overlap or contiguous ranges |

The snapshot-backed sequence is deliberately strict:

1. Open the provider stream and retain each decoded incremental payload in
   caller-owned bounded storage. Call `observe_incremental` with only its
   range metadata.
2. Request and authenticate the REST snapshot using the host's HTTP client.
   Validate the response body, symbol identity, depth limits, numeric fields,
   and any venue-specific checksum before changing the canonical book.
3. Compare the snapshot's final update identifier with the first retained
   stream range. If the snapshot identifier is lower than that range's first
   identifier, return `SnapshotBehindFirstUpdate` and fetch a newer snapshot.
   This prevents a stale response from being declared a valid starting point.
4. Install the validated snapshot into the book owned by the host, then call
   `install_snapshot(last_update_id)` on the coordinator. The coordinator
   enters `Replaying` and retains the snapshot boundary.
5. Feed retained updates back in their original arrival order. A range whose
   final identifier is already represented by the snapshot returns `Discarded`
   and must not mutate the book. A range overlapping the next expected
   identifier returns `Applied` when its first identifier proves continuity.
6. Call `complete_replay` only after every retained payload has been applied or
   explicitly discarded. The state then becomes `Live`.
7. Continue using `observe_incremental` for live updates. A range whose first
   identifier is after the next expected identifier returns `Gap`; the host
   must stop book mutation, request a new snapshot, and retain subsequent
   input within the configured bound.

The central invariant is that the coordinator never advances the canonical
sequence across an unproven boundary. A range such as `101..=105` can advance
the boundary from `100` to `105` because its first identifier includes the
next expected `101`. A range such as `103..=105` cannot advance that same
boundary because identifiers `101` and `102` are unaccounted for. The first
case is an overlapping or contiguous update; the second is a gap and requires
recovery.

```mermaid
stateDiagram-v2
    [*] --> AwaitingSnapshot
    AwaitingSnapshot --> AwaitingSnapshot: observe_incremental / Buffered
    AwaitingSnapshot --> AwaitingSnapshot: stale snapshot / refetch
    AwaitingSnapshot --> Replaying: install verified snapshot
    Replaying --> Replaying: represented range / Discarded
    Replaying --> Replaying: contiguous or overlapping range / Applied
    Replaying --> [*]: replay gap / discard candidate
    Replaying --> Live: complete_replay
    Live --> Live: contiguous or overlapping range / Applied
    Live --> GapDetected: missing range / Gap
    GapDetected --> AwaitingSnapshot: request_snapshot
    AwaitingSnapshot --> Failed: bounded buffer exhausted
    Live --> Failed: bounded buffer exhausted
```

The following example leaves HTTP and book mutation in the host while making
the ordering contract explicit. The stream payloads are represented by
comments because `of_adapters` intentionally does not prescribe a JSON or
REST client.

```rust,ignore
use std::error::Error;

use of_adapters::{
    RecoveryState, RestSnapshotRecovery, RestSnapshotRecoveryDecision,
    SequenceDomain, UpdateRange,
};

fn reconcile_book() -> Result<(), Box<dyn Error>> {
    let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Instrument, 1024)?;

    // The host stores decoded payloads in bounded storage. The coordinator
    // stores only the count and first identifier.
    recovery.observe_incremental(UpdateRange::new(100, 100)?)?;
    recovery.observe_incremental(UpdateRange::new(101, 103)?)?;

    // The host fetched and validated a REST body whose lastUpdateId is 101,
    // then installed that body atomically into its own book.
    recovery.install_snapshot(101)?;
    assert_eq!(recovery.state(), RecoveryState::Replaying);

    // The first retained update is already represented by the snapshot.
    assert!(matches!(
        recovery.observe_incremental(UpdateRange::new(100, 100)?)?,
        RestSnapshotRecoveryDecision::Discarded { .. }
    ));

    // This update overlaps the snapshot boundary and includes the next id.
    assert!(matches!(
        recovery.observe_incremental(UpdateRange::new(101, 103)?)?,
        RestSnapshotRecoveryDecision::Applied { .. }
    ));
    recovery.complete_replay()?;
    assert_eq!(recovery.state(), RecoveryState::Live);
    Ok(())
}
```

For Binance-style streams this follows the provider's documented local-book
procedure: buffer stream events, fetch a depth snapshot, refetch when its
`lastUpdateId` is before the first buffered `U`, discard events whose `u` is
already represented, and require the first applied event to cover
`lastUpdateId + 1` between its `U` and `u`. The official procedure is described
in the [Binance WebSocket streams documentation](https://developers.binance.com/en/docs/binance-spot-api-docs/web-socket-streams).
The built-in Binance convenience adapter currently remains a WebSocket parser
and continuity monitor; it does not silently perform an HTTP request or claim
that user credentials, certificates, rate limits, and snapshot installation
are configured. Applications that need that full path can use this reusable
coordinator with their own REST client today.

`RestSnapshotRecoveryDecision` is intentionally richer than a boolean.
`Buffered` means the payload must remain available, `Applied` permits book
mutation, `Discarded` prevents duplicate mutation during replay, `Duplicate`
and `OutOfOrder` describe non-advancing live input, `Gap` requires recovery,
and `Exhausted` means the sequence domain can no longer be advanced safely.
`RestSnapshotRecoveryError` distinguishes a stale snapshot and replay gap from
the underlying bounded-controller errors, so an operator can choose refetch,
reset, or fail-closed behavior without parsing diagnostic strings.

### WebSocket lifetime and control-plane policy

WebSocket framing is not the same thing as a market-data session contract. RFC
6455 defines how frames move over a connection, but each provider still
defines how many streams a connection may carry, how often control messages may
be sent, when a connection must be rotated, and which ping/pong traffic counts
toward a limit. A generic adapter that only checks whether the TCP socket is
open can therefore appear healthy while it is approaching a provider-enforced
disconnect or ban.

[`WebSocketPolicy`] records the three limits that can be enforced without
knowing a provider's message schema:

| Limit | Meaning | Enforcement point |
| --- | --- | --- |
| `max_connection_age` | Planned rotation threshold before a provider's hard connection lifetime | Poll boundary and control admission |
| `max_control_messages_per_second` | Application subscribe/unsubscribe budget in a one-second window | Before a control frame is sent |
| `max_streams` | Maximum provider streams on one connection | Before a subscription is admitted |

[`WebSocketPolicyState`] is the allocation-free runtime counter. The host
passes an [`Instant`] at each decision, which makes the behavior deterministic
in unit tests and avoids an internal timer thread. `connected` resets the
connection age, rate window, and active stream count. `disconnected` clears
session accounting. `rotation_due` is a read-only check; `admit_control`,
`reserve_streams`, and `release_streams` are the mutating admission operations.
They return typed [`WebSocketPolicyError`] values and never sleep. The caller
must schedule a reconnect or retry after the returned interval.

The built-in Binance convenience adapter initializes
`WebSocketPolicy::binance_spot()`. The default rotates ten minutes before the
documented 24-hour connection lifetime, permits four application control
messages per second to leave headroom below the documented five incoming
messages per second, and caps a connection at 1,024 streams. These values are
conservative Spot-market defaults, not universal Binance values: Binance
products and endpoints can publish different limits. The [Binance general
information documentation](https://developers.binance.com/en/docs/products/spot/rest-api)
and the applicable product-specific stream documentation remain authoritative.
Users can replace the policy with the additive
`BinanceAdapter::with_websocket_policy` or `set_websocket_policy` methods when
their venue, account tier, or deployment topology requires another contract.

The policy is deliberately applied only to control-plane actions. It does not
throttle normalized market-data events, introduce a lock into `poll`, or
perform network I/O. The socket worker continues to answer protocol ping
frames, while the adapter decides when a connection should be rotated and when
application subscription commands may be emitted. This division keeps the
hot path synchronous and lets an application use the same policy with a
different transport implementation.

### Shared live WebSocket transport

The `binance`, `rithmic`, and `cqg` Cargo features share a synchronous
`tungstenite`-based client. The dependency is optional and is activated only
when one of those provider features is enabled; the default `of_adapters`
build does not compile it. The client validates the RFC 6455 upgrade response
and delegates frame parsing, client masking, fragmentation, UTF-8 validation,
and ping/close handling to that implementation. It emits masked client frames
as required by RFC 6455. This avoids maintaining a second WebSocket protocol
engine inside the adapter crate. Pathless Binance and Rithmic endpoints use
`/ws`, matching the existing default; pathless CQG endpoints use `/`, matching
CQG's existing default. Explicit paths and queries are preserved for all three.

Incoming WebSocket frames and complete messages are each limited to 1 MiB.
The reader-to-adapter queue holds at most 16 messages, and the adapter-to-
writer control queue holds at most 64 messages, with each outgoing message
limited to 1 MiB before enqueue. The queued payloads therefore have a
theoretical combined ceiling of approximately 80 MiB per connection (16
inbound plus 64 outbound maximum-size messages), excluding one message being
processed by a worker and socket/protocol buffers. This preserves the existing
Binance and Rithmic outbound message limit and applies the same finite bound to
CQG binary messages. These are transport queue bounds, separate
from `BinanceAdapter::with_max_queue_depth`, which bounds already-normalized
`RawEvent` values. If the transport input queue fills, the
socket is marked disconnected and the provider adapter's existing reconnect
and gap/recovery behavior takes over. The implementation does not silently
drop an inbound WebSocket message while continuing to report the session as
connected. If the outbound control queue is full or a control message exceeds
1 MiB, the sending adapter call returns an error immediately rather than
blocking on capacity.

The read and write workers share one protocol-state owner behind a mutex.
Socket reads use a 10 ms timeout, and the reader yields to a queued writer
before starting another read. A writer may still wait for the current read to
time out; sending acknowledges bounded queue admission, not a venue-level
acknowledgment. Do not interpret this synchronous worker transport as a
sub-millisecond control-plane guarantee. Shutdown marks the connection closed
and shuts down the underlying TCP socket before joining workers, interrupting
an outstanding read or write where the platform supports it. This lock and
timeout are control/transport coordination details; market-data decoding
remains in the existing poll path.
The client does not require Tokio and does not change any provider, runtime,
binding, or C ABI signatures. Queue sizes are internal defaults rather than
per-connection public options in this release.

For `wss://`, Binance, Rithmic, and CQG use the shared synchronous Tungstenite
transport with the platform native TLS provider. System trust roots are used
by default; when a PEM CA file is supplied, that bundle becomes the trust set
for that provider. Server certificate and hostname verification remain
enabled. CQG carries binary protobuf messages over this transport while
retaining its own authentication, session, and message-mapping code. TLS
variables are read when a connection is established. Provider-specific values
take precedence over the generic `ORDERFLOW_TLS_*` form:

| Generic environment variable | Provider-specific form | Purpose |
| --- | --- | --- |
| `ORDERFLOW_TLS_CA_FILE` | `ORDERFLOW_{BINANCE|RITHMIC|CQG}_TLS_CA_FILE` | PEM CA bundle for server verification |
| `ORDERFLOW_TLS_CLIENT_CERT_FILE` | `ORDERFLOW_{BINANCE|RITHMIC|CQG}_TLS_CLIENT_CERT_FILE` | PEM client certificate for mTLS |
| `ORDERFLOW_TLS_CLIENT_CHAIN_FILE` | `ORDERFLOW_{BINANCE|RITHMIC|CQG}_TLS_CLIENT_CHAIN_FILE` | Optional PEM intermediate chain |
| `ORDERFLOW_TLS_CLIENT_KEY_FILE` | `ORDERFLOW_{BINANCE|RITHMIC|CQG}_TLS_CLIENT_KEY_FILE` | Matching client private key |
| `ORDERFLOW_TLS_CLIENT_KEY_PASSWORD_ENV` | `ORDERFLOW_{BINANCE|RITHMIC|CQG}_TLS_CLIENT_KEY_PASSWORD_ENV` | Name of the environment variable holding the key password |

Client certificate and key must be configured together. All three providers
use the OpenSSL command-line utility to normalize supported PEM key formats
when constructing a client identity; it must be installed and available on
`PATH` when mTLS is enabled. The password value is read from the named
environment variable and is not placed in process arguments. A temporary
normalized key buffer is overwritten after handoff, which is best-effort and
does not guarantee erasure of every copy in process memory. The TLS library
retains the identity for the connection. Configure secret paths and values
through the deployment's secret manager, and do not disable certificate or
hostname verification. CQG's live WebSocket connection remains opt-in through
`OF_ENABLE_LIVE_WS=1`; otherwise its deterministic simulated transport is
used.

CQG subscription and unsubscription control messages are staged by symbol
before they enter the transport's bounded output queue. The adapter attempts
at most 16 staged commands during one poll and never blocks waiting for the
WebSocket worker. If the transport reports queue pressure, the current command
remains pending, health becomes degraded, and a later poll retries it. The
adapter adds symbol-resolution or subscription-ack correlation only after
transport admission succeeds; a rejected enqueue therefore cannot leave a
request ID waiting for a response the venue never received. On reconnect,
session-specific commands are discarded and active subscriptions are rebuilt
in stable venue/symbol order. The configured in-flight request limit bounds
requests already awaiting CQG responses. This control-plane queue is separate
from the normalized market-event queue and retains one staged command per
desired symbol; its capacity therefore scales with the application's desired
subscription set instead of a separate fixed global limit. It does not promise
sub-millisecond send-to-venue acknowledgment.

```rust,ignore
use std::time::{Duration, Instant};

use of_adapters::{WebSocketPolicy, WebSocketPolicyState};

let policy = WebSocketPolicy::new(Duration::from_secs(60 * 60), 4, 1024)?;
let connected_at = Instant::now();
let mut state = WebSocketPolicyState::new(policy);
state.connected(connected_at);

// The adapter performs this admission before sending one subscription frame.
state.reserve_streams(connected_at, 2)?;
assert_eq!(state.active_streams(), 2);

// Poll loops rotate without sleeping or allocating when the age is due.
if state.rotation_due(connected_at + Duration::from_secs(60 * 60)) {
    state.disconnected();
    // Schedule reconnect in the owner and replay subscriptions on the new
    // session, subject to the same control and stream limits.
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

The policy is not a certification claim. A profile author must still document
the exact provider product, endpoint, connection lifetime, control-message
definition, stream count, ping/pong behavior, and rate-limit source used to
choose defaults. When a venue's limits cannot be proven, the adapter should
require a caller-supplied policy or report the profile as incomplete rather
than inventing a permissive default. REST request weights and HTTP `429` or
`418` responses are separate concerns and belong to the host's HTTP client;
the WebSocket state machine does not pretend to enforce those HTTP limits.

### `ItchOrderBookRecovery`

`ItchOrderBookRecovery` is the composed control and state boundary for a
single Nasdaq displayed-order book. It owns one `RecoveryController` and one
fixed-capacity `ItchOrderBook`; it does not own a socket, TLS stream,
credential, snapshot endpoint, or payload queue. That division lets a host use
its existing SoupBinTCP, MoldUDP64, replay, or custom transport while getting
one explicit rule for sequence and book mutation.

The coordinator matters because accepting a sequence number and applying an
order transition are separate validations. A message may be correctly framed
and contiguous but still be semantically invalid: an execution can reference
an unknown order, a cancellation can exceed displayed shares, or a replace can
reuse an active reference. `observe_message` admits the sequence into a copied
controller, applies the message to the order book, and commits the copied
controller only after the book operation succeeds. An `ItchOrderBookError`
therefore leaves the last accepted sequence unchanged. This is the central
atomicity guarantee of the composition layer.

The public result has an intentional distinction between valid messages that
change displayed state and valid messages that only belong to the sequenced
feed:

| Result | Book behavior | Sequence behavior | Host responsibility |
| --- | --- | --- | --- |
| `Applied { transition: Some(_) }` | A/F/E/C/X/D/U was validated and applied. | Boundary advances. | Project the copied transition if price levels, audit, or analytics need it. |
| `Applied { transition: None }` | A valid ITCH message such as P/Q/B, directory, or administrative data did not change this order table. | Boundary advances. | Route the message to its trade, directory, or control-plane state machine. |
| `Buffered { .. }` | Message is not applied. | Pending count increases. | Retain the payload in bounded caller-owned storage. |
| `Gap { .. }` | Message is not applied. | Controller enters `GapDetected`; pending count increases. | Request provider recovery and retain the message. |
| `Duplicate` or `OutOfOrder` | Message is not applied. | Boundary is unchanged. | Apply venue-specific duplicate and late-message policy. |
| `Exhausted` | Message is not applied. | Controller enters `Failed`. | Stop publication and explicitly reset after policy review. |

`ItchOrderBookRecoveryDecision::is_applied` is a small convenience predicate
for poll loops that need to count accepted feed messages without matching the
full decision. The decision remains `#[non_exhaustive]`, so callers should use
wildcard handling when matching it across crate versions.

Snapshot installation is also ordered deliberately. The coordinator first
checks the recovery transition for `last_sequence`, then validates the entire
order slice through `ItchOrderBook::install_snapshot`, and only then stores the
new recovery controller. An invalid snapshot leaves the old book and old
recovery state intact. The host must verify the provider's snapshot-end marker
and completeness before calling it; for Nasdaq GLIMPSE, the terminal `G`
message supplies the TotalView-ITCH sequence represented by the snapshot.

```rust,ignore
use of_adapters::itch::{
    ItchAddOrder, ItchHeader, ItchMessage, ItchMessageType,
};
use of_adapters::{
    ItchOrderBookRecovery, ItchOrderBookRecoveryDecision, RecoveryState,
    SequenceDomain,
};

fn consume_itch(
    recovery: &mut ItchOrderBookRecovery,
    sequence: u64,
    message: &ItchMessage<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let decision = recovery.observe_message(sequence, message)?;
    match decision {
        ItchOrderBookRecoveryDecision::Applied { transition, .. } => {
            if let Some(transition) = transition {
                // Send copied before/after state to a price-level projector.
                let _ = transition;
            }
        }
        ItchOrderBookRecoveryDecision::Buffered { sequence, buffered }
        | ItchOrderBookRecoveryDecision::Gap {
            received: sequence,
            buffered,
            ..
        } => {
            // Store the decoded/raw payload in the host's bounded replay queue.
            let _ = (sequence, buffered);
        }
        ItchOrderBookRecoveryDecision::Duplicate { .. }
        | ItchOrderBookRecoveryDecision::OutOfOrder { .. }
        | ItchOrderBookRecoveryDecision::Exhausted { .. } => {}
    }
    Ok(())
}

fn recover() -> Result<(), Box<dyn std::error::Error>> {
    let mut recovery = ItchOrderBookRecovery::new(
        SequenceDomain::Channel,
        1 << 16,
        4096,
    )?;

    // A provider-specific reader has verified the complete snapshot and its
    // terminal boundary before supplying owned orders here.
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
    consume_itch(&mut recovery, 10_001, &message)?;
    recovery.complete_replay()?;
    assert_eq!(recovery.state(), RecoveryState::Live);
    Ok(())
}
```

`ItchOrderBookRecoveryError` preserves the source of failure through typed
variants for order-table configuration, recovery transitions, snapshot
validation, and incremental order-book errors. A recovery buffer overflow
preserves the controller's `Failed` state so the host can expose the safety
event and require an explicit reset. A book transition error does the opposite:
the candidate sequence controller is discarded, preserving the previous
boundary so the caller can diagnose or replace the bad input without silently
skipping it.

The coordinator's live path performs no allocation or locking. The recovery
controller is copied as a small value, the order table is preallocated, and
the detailed transition contains fixed-width copied fields. Snapshot builders
may allocate in their explicitly bounded control-plane storage, but that cost
is visible and separate from the incremental path. The type therefore works
with synchronous polling, an externally managed asynchronous transport,
deterministic replay, and custom venue adapters without adding a Tokio
dependency to `of_adapters`.

## Incremental Framing

### `LengthPrefixedFramer<'a>`

`LengthPrefixedFramer` reconstructs payloads from a stream whose next frame is
encoded as a fixed-width integer payload length followed by that many bytes.
It supports 1-, 2-, 4-, and 8-byte prefixes in either `BinaryByteOrder`. The
caller supplies scratch storage and a maximum payload length at construction.
The maximum is checked against the scratch capacity before the framer exists,
so a peer cannot force an unbounded allocation through a wire length.

| Method | Meaning |
| --- | --- |
| `new(storage, prefix_width, byte_order, max_payload_len)` | Validates framing configuration and borrows caller-owned scratch |
| `prefix_width()` | Returns the configured prefix size |
| `max_payload_len()` | Returns the configured payload limit |
| `buffered_len()` | Returns bytes retained across input chunks |
| `capacity()` | Returns scratch capacity |
| `has_complete_frame()` | Checks whether the next prefix and payload are already buffered |
| `push(input)` | Copies an entire bounded input chunk or returns `BufferFull` without mutation |
| `next_frame()` | Returns a complete borrowed frame or `None` for incomplete input |
| `reset()` | Discards buffered bytes while retaining configuration |

`push` may compact bytes that were already returned by `next_frame`; it does
not allocate. `next_frame` advances the read boundary only after the complete
prefix and payload are present. An incomplete frame is therefore retained for
the next `push`, while a malformed length returns a typed error without
silently truncating the stream.

The prefix counts payload bytes, not prefix-plus-payload bytes. This distinction
must be checked against the venue specification before using the type. A
protocol with total-length prefixes, sentinel framing, nested envelopes, or
session headers should keep that interpretation in its own framing layer.

### `LengthPrefixedFrame<'a>`

`LengthPrefixedFrame` is a short-lived borrowed view returned by
`LengthPrefixedFramer::next_frame`. `payload()` returns the bytes after the
prefix, `len()` returns the payload length, and `is_empty()` identifies a valid
zero-length payload. The view is `Copy` because it contains only a slice; it
does not own or extend the framer's scratch storage. Decode the view before
calling another mutating framer method.

### `FramingError`

`FramingError` keeps configuration, wire, and capacity failures distinct:

| Variant | Meaning |
| --- | --- |
| `InvalidPrefixWidth` | Prefix width is not 1, 2, 4, or 8 bytes |
| `ZeroCapacity` | Caller supplied an empty scratch slice |
| `MaxFrameTooLarge` | Prefix plus configured maximum cannot fit in scratch |
| `LengthOverflow` | Decoded wire length cannot fit in target `usize` |
| `FrameTooLarge` | Decoded payload exceeds configured maximum |
| `BufferFull` | An input chunk cannot fit after bounded compaction |

`next_frame()` does not return an error for an incomplete network read. It
returns `Ok(None)` so TCP/WebSocket owners can read more bytes. A complete but
unsafe length is an error and should normally close or recover the session
according to the provider profile. The framer does not perform I/O, retries,
message decoding, or recovery decisions.

```rust
use of_adapters::{BinaryByteOrder, LengthPrefixedFramer};

let mut storage = [0_u8; 16];
let mut framer = LengthPrefixedFramer::new(
    &mut storage,
    2,
    BinaryByteOrder::LittleEndian,
    14,
)?;
framer.push(&[2, 0, b'O', b'K'])?;
let frame = framer.next_frame()?.expect("complete payload");
assert_eq!(frame.payload(), b"OK");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## SoupBinTCP 3.0 Profile

The optional `soupbintcp` feature implements the bounded envelope and
synchronous session semantics documented by the official [SoupBinTCP Version
3.00 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/soupbintcp.pdf).
It is deliberately a protocol component rather than a socket adapter. The
host owns TCP I/O, TLS configuration, credentials, reconnect timing, and the
higher-level message codec. That boundary lets the same implementation serve
Nasdaq ITCH, a replay file, a test transport, or a custom venue protocol.

Enable the profile explicitly with
`of_adapters = { version = "0.5", features = ["soupbintcp"] }`. The
`nasdaq_itch` feature enables it transitively, but the modules remain separate
so a host can compose SoupBinTCP with another higher-level codec.

```mermaid
flowchart LR
    Read[TCP read chunks] --> Framer[SoupBinTcpFramer]
    Framer --> Packet[Borrowed packet view]
    Packet --> Session[SoupBinTcpSession]
    Session --> Payload[Sequenced higher-level payload]
    Payload --> Codec[ITCH or venue codec]
    Codec --> Recovery[Sequence and recovery policy]
```

### Wire contract

Every SoupBinTCP logical packet has a two-byte big-endian length, a one-byte
packet type, and a variable payload. The length counts the type byte plus the
payload, not the two-byte length field. TCP segmentation and coalescing are
not protocol boundaries: one read can contain half a packet, several packets,
or a packet plus the start of the next packet.

| Wire range | Meaning |
| ---: | --- |
| `0..2` | Big-endian body length |
| `2` | Packet type byte |
| `3..2 + body length` | Opaque higher-level payload |

The official protocol does not impose a maximum payload, but an application
must impose one to make memory use and malformed-peer behavior bounded. The
implementation rejects a configured limit above `u16::MAX - 1`, because one
body byte is always consumed by the packet type. A body length of zero is
malformed: it cannot contain the required packet type.

### `SoupBinTcpPacketType`

`SoupBinTcpPacketType` converts one wire byte into a stable name. `Unknown(u8)`
is intentional forward-compatibility behavior. It preserves an extension for
the host's explicit unknown-message policy instead of pretending that every
future packet is invalid or silently discarding it.

| Variant | Byte | Direction and meaning |
| --- | --- | --- |
| `Debug` | `+` | Either side; diagnostic text |
| `LoginAccepted` | `A` | Server; successful login response |
| `LoginRejected` | `J` | Server; failed login response |
| `SequencedData` | `S` | Server; one sequenced application message |
| `ServerHeartbeat` | `H` | Server; liveness with no payload |
| `EndOfSession` | `Z` | Server; no more messages in this session |
| `LoginRequest` | `L` | Client; fixed-width credentials and sequence request |
| `UnsequencedData` | `U` | Client; best-effort application message |
| `ClientHeartbeat` | `R` | Client; liveness with no payload |
| `LogoutRequest` | `O` | Client; request to close the connection |
| `Unknown(byte)` | other | Extension or future packet identifier |

`as_byte` is the inverse of `from_byte`. `is_server_packet` and
`is_client_packet` describe normal protocol direction, but do not prevent the
generic encoder from writing a packet. Gateways and deterministic tests may
need to construct either side of a transcript.

### `SoupBinTcpFramer<'a>`

`SoupBinTcpFramer` is the TCP boundary. It borrows a caller-owned scratch
slice, delegates the two-byte big-endian length handling to
`LengthPrefixedFramer`, and removes the type byte from the returned
`SoupBinTcpPacket`. `push` is all-or-nothing for each input chunk. If a caller
passes a read larger than the available bounded capacity, the framer returns a
capacity error without partially mutating the buffered stream.

| Method | Meaning |
| --- | --- |
| `new(storage, max_payload_len)` | Validates scratch capacity and payload bound |
| `max_payload_len()` | Returns the higher-level payload limit |
| `buffered_len()` | Returns bytes retained across reads |
| `push(input)` | Copies one bounded TCP read into scratch storage |
| `next_packet()` | Returns a complete borrowed packet or `None` if incomplete |
| `reset()` | Clears buffered bytes while retaining configuration |

`SoupBinTcpPacket` is a short-lived borrowed view. `packet_type` identifies
the envelope, `payload` returns the original higher-level bytes, and
`payload_len` avoids a second slice lookup for metrics. A packet must be
decoded before another mutating framer method is called because the returned
payload points into the framer's scratch storage.

```rust,ignore
// Requires the `soupbintcp` Cargo feature.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use of_adapters::{SoupBinTcpFramer, SoupBinTcpPacketType};

    let mut scratch = [0_u8; 4096];
    let mut framer = SoupBinTcpFramer::new(&mut scratch, 4093)?;
    framer.push(&[0, 5, b'S', b'I', b'T', b'C', b'H'])?;
    let packet = framer.next_packet()?.expect("complete logical packet");
    assert_eq!(packet.packet_type(), SoupBinTcpPacketType::SequencedData);
    assert_eq!(packet.payload(), b"ITCH");
    Ok(())
}
```

`SoupBinTcpDecodeError` keeps empty bodies, malformed fixed fields, invalid
ASCII, invalid decimal sequences, bounded framing failures, and unexpected
typed decoders distinct. A complete packet with an unknown type is not
malformed by itself; it remains an `Unknown(u8)` packet until the selected
profile chooses reject, preserve, or ignore behavior.

### Login field codecs

`SoupBinTcpLoginRequest<'a>` is a borrowed request builder. `new` validates
ASCII and fixed-width limits without retaining a password in session state.
`encode_into` writes a 49-byte packet containing the type, six-byte username,
ten-byte password, ten-byte requested session, and twenty-byte ASCII sequence.
Short text fields are right-padded with spaces. The sequence is left-padded
with spaces, matching the specification. The caller owns and protects the
credential buffers.

`SoupBinTcpPacket::login_accepted` checks a ten-byte ASCII session and a
twenty-byte left-padded decimal next-sequence field. It returns a borrowed
`SoupBinTcpLoginAccepted` view. `login_rejected` requires one reason byte and
maps `A` to unauthorized and `S` to unavailable; any other code is preserved
as `Unknown(u8)` so a venue-specific reason is not lost.

### `SoupBinTcpSession`

`SoupBinTcpSession` is the control-plane state machine for one client login.
It is synchronous and allocation-free. The host calls `begin_login` after it
writes a login request, then passes server packets to `on_server_packet`.
The session never opens a socket, sends a heartbeat, retries a connection, or
performs recovery I/O; those responsibilities belong to the transport and
supervisor that already own the runtime lifecycle.

| Phase | Valid non-debug server packets | State transition or event |
| --- | --- | --- |
| `Disconnected` | none | A login response is rejected |
| `AwaitingLogin` | `A`, `J` | `Active` or `Rejected` |
| `Active` | `S`, `H`, `Z` | Sequenced event, heartbeat, or `Ended` |
| `Rejected` | none | Caller may start a new login |
| `Ended` | none | Caller may start a new login for the next session |

Debug packets are surfaced in every phase because the specification permits
them at any time and marks them as non-semantic diagnostic text. A successful
login supplies the first sequenced message number. Since an `S` packet has no
wire sequence field, the state machine assigns that number to the first
payload and increments once per packet. It rejects a zero starting sequence
and fails closed instead of wrapping after `u64::MAX`.

`SoupBinTcpSessionEvent::SequencedData` carries both the locally assigned
sequence and the borrowed higher-level bytes. The caller should pass that
sequence to its profile-specific sequence/recovery boundary before mutating a
canonical book. `EndOfSession` is a session lifecycle event, not proof that a
book is synchronized; a recovery policy must still determine the next trusted
boundary.

`SoupBinTcpSessionError` distinguishes invalid lifecycle operations,
unexpected packet direction, malformed login fields, invalid sequence starts,
and sequence exhaustion. This prevents a server heartbeat, reconnect, or end
marker from being misinterpreted as a valid market-data message.

The module intentionally does not implement GLIMPSE, Soup re-request, MoldUDP
recovery, order-level state, stock-locate mapping, or canonical event
emission. Those are separate venue-profile behaviors and should be tested
against their own official specifications and recovery fixtures.

## MoldUDP64 1.00 Profile

The optional `moldupd64` feature implements the packet and re-request
contracts documented by the official [MoldUDP64 Protocol Specification V
1.00](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/moldudp64.pdf).
It is a protocol codec and sequence boundary, not a multicast socket client.
The host owns socket membership, interface selection, receive buffers, source
filtering, retransmission scheduling, and the higher-level venue codec.

```mermaid
flowchart LR
    Datagram[UDP or multicast datagram] --> Decode[MoldUdp64Packet decode]
    Decode --> Observe[MoldUdp64Receiver observe]
    Observe -->|contiguous| Blocks[Borrowed message blocks]
    Observe -->|gap| Request[MoldUdp64Request]
    Request --> Recovery[Host retransmission policy]
    Blocks --> Codec[ITCH or venue codec]
```

### Wire layout and message blocks

The downstream packet header is exactly 20 bytes:

| Offset | Length | Field | Meaning |
| ---: | ---: | --- | --- |
| `0` | `10` | Session | ASCII identifier for the logical stream |
| `10` | `8` | Sequence number | First message sequence in this packet |
| `18` | `2` | Message count | Number of message blocks or control marker |
| `20` | variable | Message blocks | Repeated length-prefixed higher-level data |

All MoldUDP64 protocol integers are big-endian. A data message block begins
with a two-byte length that excludes the length field itself, followed by that
many message bytes. Zero-length message data is valid. The sequence number
belongs to the first block; later blocks are implicitly numbered by increasing
the sequence once per block.

The message count `0` is a heartbeat and `0xFFFF` is an end-of-session marker.
Both control packets contain no message blocks and advertise the next expected
sequence in the header. Any other count is a data packet. The decoder checks
the complete block sequence before returning a packet, so a caller cannot
partially apply a malformed datagram.

### `MoldUdp64Packet<'a>`

`MoldUdp64Packet::decode(datagram, max_message_len)` borrows one complete UDP
datagram and validates its session, count, block lengths, payload bound, and
sequence range. The `max_message_len` argument is a host safety limit; it does
not change the wire format. The packet stores slices into the datagram and
does not allocate.

| Method | Meaning |
| --- | --- |
| `decode(datagram, max_message_len)` | Validates and borrows one datagram |
| `session()` | Returns the ten-byte session identifier |
| `first_sequence()` | Returns the first message or control sequence |
| `message_count()` | Returns data count, heartbeat zero, or end marker |
| `kind()` | Returns `Data`, `Heartbeat`, or `EndOfSession` |
| `last_sequence()` | Returns the final data sequence, if present |
| `next_sequence()` | Returns the sequence expected after data or advertised by control |
| `messages()` | Returns an exact-size iterator over data blocks |

`MoldUdp64Message<'a>` exposes `sequence`, `payload`, `len`, and `is_empty`.
`MoldUdp64MessageIter` has already been protected by packet validation, so its
`Item` is a message rather than a fallible result. The iterator remains
borrowed: the datagram receive buffer cannot be reused until iteration and
higher-level decoding have completed.

### `MoldUdp64Receiver`

`MoldUdp64Receiver` separates datagram validity from stream continuity. A
decoded packet can be structurally valid and still be unsafe to apply because
it belongs to a different session or starts after a missing sequence. `new`
learns the session from the first packet; `for_session` pins a known ten-byte
ASCII identifier before any packet is admitted.

`observe_packet` never applies the packet's higher-level messages. It classifies
the full packet range, updates the next expected sequence only for contiguous
data, and leaves the boundary unchanged for gaps, duplicates, and out-of-order
packets. The caller should iterate and decode a packet only after its
observation is acceptable for the current recovery state.

| Observation | Meaning | State effect |
| --- | --- | --- |
| `FirstData` | First data packet establishes a boundary | Stores the sequence after all blocks and enters `Live` |
| `NextData` | First sequence equals the expected value | Advances by the packet's message count |
| `Heartbeat` | Advertised sequence equals the expected value | Keeps the boundary unchanged |
| `EndOfSession` | End marker is at the trusted boundary | Enters `Ended` |
| `Gap` | Received sequence is greater than expected | Enters `GapDetected` and preserves expected |
| `Duplicate` | Entire packet is older than expected | Leaves state unchanged |
| `OutOfOrder` | Packet overlaps or precedes expected | Leaves state unchanged |

The receiver may establish its session on a heartbeat because the protocol
uses heartbeats to advertise the next sequence during quiet periods. That
does not establish that a book snapshot has been applied; book readiness is a
separate recovery concern. An end marker is accepted only at the current
boundary. A packet after a trusted end marker returns `AfterEndOfSession`.

### `MoldUdp64Request` and encoding helpers

`MoldUdp64Request::new(session, sequence, message_count)` validates a non-empty
request that is not the reserved end marker. `encode_into` writes the exact
20-byte request format. The host recovery policy decides how to split a large
gap because a re-request server may return only the complete messages that fit
within one UDP response.

`encode_moldupd64_packet` writes a downstream data datagram from borrowed
message slices. `encode_moldupd64_control` writes a heartbeat or end marker.
These helpers support simulator fixtures, replay transcripts, conformance
tests, and local re-request servers; they do not open or own a network socket.

MoldUDP64 does not define the meaning of message data, instrument identity,
book mutation, or snapshot recovery. A complete Nasdaq TotalView profile must
compose this layer with the pinned ITCH codec, stock-directory mapping,
order-level state, retransmission orchestration, and an explicit readiness
barrier. Keeping those contracts separate is what permits the same bounded
datagram machinery to serve other Nasdaq products without claiming that their
higher-level messages are interchangeable.

## Composed Nasdaq ITCH over MoldUDP64 Profile

`NasdaqItchMoldUdp64Profile` composes the MoldUDP64 1.00 transport boundary
with the pinned TotalView-ITCH 5.0 decoder, stock-locate directory, and bounded
displayed-order table. It is intended for feeds where one UDP or multicast
datagram contains one or more ITCH messages.

```mermaid
flowchart LR
    Datagram[Caller-owned UDP datagram] --> Packet[MoldUdp64Packet]
    Packet --> Candidate[Fixed-size receiver candidate]
    Candidate --> Validate[Decode every ITCH block]
    Validate --> Commit[Commit contiguous sequence]
    Commit --> Directory[Stock-locate directory]
    Commit --> Book[Displayed-order state]
    Commit --> Callback[Borrowed message callback]
    Gap[Gap or duplicate] --> Recovery[MoldUdp64Request and host recovery]
```

The host owns multicast membership, UDP sockets, packet buffers, source
filtering, retransmission scheduling, and readiness policy. The profile owns
only protocol and market state. This keeps it usable with a live multicast
receiver, a unicast re-request stream, a replay file, or a certification
harness without selecting a networking runtime.

### `ItchMoldUdp64ProfileError`

The error retains the layer that failed:

| Variant | Meaning | Host response |
| --- | --- | --- |
| `Datagram` | The 20-byte header, block lengths, message bound, or sequence range is malformed | Discard the datagram and record a bounded protocol error. |
| `Receiver` | Session mismatch, packet after end, or receiver lifecycle failure | Stop applying the stream and follow session/reconnect policy. |
| `ItchDecode` | One variable-length block is not a complete known ITCH 5.0 message | Do not commit the candidate sequence or apply any block from the datagram. |
| `Directory` | A valid ITCH `R` message violates directory rules | Stop normalized emission and recover untrusted state. |
| `OrderBook` | A valid order transition cannot be applied or capacity is exhausted | Stop normalized emission and rebuild or discard state. |
| `Configuration` | The requested fixed order-table capacity is invalid | Reject startup before accepting datagrams. |
| `Projection` | The projected callback cannot resolve a symbol or transition | Stop normalized emission and recover directory or displayed state. |

Every variant is `Copy` and carries no owned diagnostic string, allowing a host
to count errors and attach channel context outside the low-latency decoder.

### `ItchMoldUdp64MessageEvent<'a>`

The message callback receives one borrowed event for each accepted data block,
in wire order:

| Field | Meaning |
| --- | --- |
| `sequence` | First packet sequence plus the block's zero-based position. |
| `message` | Borrowed typed ITCH view, valid while the datagram buffer is retained. |
| `directory_updated` | True only when an `R` Stock Directory update was applied. |
| `order_update` | Accepted `A`, `F`, `E`, `C`, `X`, `D`, or `U` transition; `None` for valid non-book messages. |

`P`, `Q`, and `B` messages remain visible through `message` but do not mutate
the displayed-order table. This lets a host write execution history without
using a trade print as an order-book deletion or restoration instruction.

### `ItchMoldUdp64Event`

The packet result separates continuity from application content:

| Variant | Meaning |
| --- | --- |
| `Data` | A first or contiguous data packet was admitted and every block was applied. |
| `Heartbeat` | A control packet advertised the next sequence without application data. |
| `EndOfSession` | The trusted end marker was admitted and market state was cleared. |
| `Gap` | The packet starts after the required sequence; issue a bounded re-request. |
| `Duplicate` | The packet is entirely older than the required boundary; ignore it. |
| `OutOfOrder` | The packet overlaps or precedes the required boundary; do not apply it. |

`observation()` returns the exact underlying `MoldUdp64SequenceObservation`,
including expected and received values. `is_data()` identifies a packet whose
callback ran. `requires_recovery()` is true only for `Gap`; duplicate and
overlap are not themselves proof of a missing range.

### `NasdaqItchMoldUdp64Profile`

The profile contains a `MoldUdp64Receiver`, the fixed stock-locate directory,
and an `ItchOrderBook` allocated with the caller's capacity.

| Method | Meaning |
| --- | --- |
| `new(order_capacity)` | Creates an unpinned profile that learns its session from the first packet. |
| `for_session(session, order_capacity)` | Pins the profile to one ten-byte ASCII session. |
| `receiver()` | Returns read-only state, session, and next-sequence information. |
| `directory()` | Returns the current day/session stock-locate mapping. |
| `order_book()` | Returns current copied displayed-order state. |
| `on_datagram(datagram, max_message_len, callback)` | Validates one complete datagram and applies it. |
| `on_packet(packet, callback)` | Applies an already-decoded packet without copying bytes. |
| `on_datagram_projected(datagram, max_message_len, ts_recv_ns, callback)` | Validates a datagram and emits copied projected events for contiguous data. |
| `on_packet_projected(packet, ts_recv_ns, callback)` | Applies an already-decoded packet and emits projected events in block order. |
| `install_order_book_snapshot(orders)` | Atomically replaces displayed-order state after the host verifies its provider snapshot boundary; leaves receiver sequence and directory state unchanged. |
| `reset_market_state()` | Clears directory and order state while retaining sequence state. |
| `reset_session()` | Clears all state and returns to session discovery. |

The callback is generic and statically dispatched. It avoids a boxed closure,
virtual dispatch, or temporary event vector on the packet path. A callback must
not retain the borrowed event after the receive buffer is reused. A consumer
that needs cross-thread ownership should copy only normalized fields or a
bounded audit record at that explicit boundary.

The projected methods compose the detailed order transition with
`ItchEventProjector` while preserving the existing borrowed callback API. A
projected callback runs only for a first or contiguous `Data` packet. It is
not invoked for heartbeats, end markers, gaps, duplicates, or out-of-order
packets. Every event received by the callback therefore belongs to a packet
that passed MoldUDP64 continuity validation.

`ts_recv_ns` is supplied by the host. A live receiver can pass its receive
timestamp, while a replay harness can pass a deterministic fixture value. The
profile does not read a clock, allocate an event vector, or take ownership of
the datagram. The callback receives copied fixed-width `ItchProjectedEvent`
values, so it can forward them to a bounded aggregator or audit sink.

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
            ItchProjectedEvent::Book { .. } => update_book(event),
            ItchProjectedEvent::Trade { .. }
            | ItchProjectedEvent::CrossTrade { .. }
            | ItchProjectedEvent::BrokenTrade { .. }
            | ItchProjectedEvent::Directory { .. }
            | ItchProjectedEvent::Control { .. } => record_event(event),
        }
    })
}

# fn update_book(_event: ItchProjectedEvent) {}
# fn record_event(_event: ItchProjectedEvent) {}
```

### Candidate sequence commit

A MoldUDP64 datagram can aggregate multiple variable-length application
messages. Advancing the receiver before validating all ITCH blocks would make
a malformed later block consume a sequence range and could leave the order
book partially updated. The profile uses this sequence:

1. Decode the MoldUDP64 envelope and validate every block length.
2. Clone the fixed-size receiver and classify the packet on the candidate.
3. For contiguous data, decode every ITCH block without mutating market state.
4. Commit the candidate receiver only after every ITCH payload passes.
5. Apply messages in wire order and invoke the callback for each one.

This guarantees that malformed application data does not consume a sequence
boundary. A directory or order-book error can still happen after protocol
admission because semantic state is not cheaply transactional. That error is
fail-closed: stop normalized output, retain the diagnostic, and reset or
discard the profile according to the venue's recovery and snapshot procedure.

### Complete host-side composition

The host owns the UDP receive loop and re-request policy. This example shows
the profile boundary without selecting a socket library:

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
            // Resolve the locate in the host's canonical symbol registry.
        }
        if let Some(update) = message.order_update {
            // Project displayed-order state into depth or audit state.
            let _ = update;
        }
        // Trade and broken-trade messages can enter a separate ledger.
        let _ = message.message;
    })?;

    if event.requires_recovery() {
        // Read expected and received from event.observation(), split a bounded
        // MoldUdp64Request range, and wait for recovery packets before live use.
    }
    if matches!(event, ItchMoldUdp64Event::EndOfSession { .. }) {
        // A new session requires reset and a new readiness barrier.
    }
    Ok(())
}

fn build_profile() -> Result<NasdaqItchMoldUdp64Profile, Box<dyn std::error::Error>> {
    Ok(NasdaqItchMoldUdp64Profile::for_session(b"SESSION   ", 1 << 20)?)
}
```

The profile emits typed ITCH events rather than pretending that each message is
already a normalized `BookUpdate` or `TradePrint`. Symbol mapping, price scale,
trade classification, snapshot readiness, and recovery audit remain explicit
host decisions; the profile supplies the protocol-correct bounded foundation.

## Datagram Batches

### `DatagramBatchLimits`

`DatagramBatchLimits` is the explicit admission budget for one packet receive
cycle. `new(max_datagrams, max_datagram_len, max_total_bytes)` rejects zero
values and returns a reusable configuration. The accessor methods report each
limit. The configuration does not select a UDP socket buffer size and does not
claim that a provider's MTU is safe; the profile or transport owner must choose
values appropriate for its deployment.

### `DatagramBatch<'batch, 'data>`

`DatagramBatch` borrows an outer slice of datagram payload references and
validates all three limits before making the batch available to a codec. It
does not copy or reorder payloads.

| Method | Meaning |
| --- | --- |
| `new(datagrams, limits)` | Validates count, per-datagram length, and aggregate bytes |
| `len()` | Returns validated datagram count |
| `is_empty()` | Reports whether the batch contains no datagrams |
| `total_bytes()` | Returns validated aggregate payload bytes |
| `limits()` | Returns the limits used during validation |
| `get(index)` | Returns one borrowed datagram by zero-based index |
| `iter()` | Iterates borrowed datagrams in input order |

An empty datagram batch is valid if the limits are non-zero. This lets a
non-blocking receiver represent “no packets available” without allocating a
special object. A batch that violates a limit is rejected before a profile can
decode or mutate state.

```rust
use of_adapters::{DatagramBatch, DatagramBatchLimits};

let packet_a = [0x01, 0x02];
let packet_b = [0x03, 0x04, 0x05];
let packets = [&packet_a[..], &packet_b[..]];
let limits = DatagramBatchLimits::new(64, 1500, 64 * 1024)?;
let batch = DatagramBatch::new(&packets, limits)?;
assert_eq!(batch.len(), 2);
assert_eq!(batch.total_bytes(), 5);
assert_eq!(batch.get(0), Some(&packet_a[..]));
# Ok::<(), Box<dyn std::error::Error>>(())
```

### `DatagramBatchConfigError`

`DatagramBatchConfigError::ZeroLimit` identifies a zero-valued limit by static
field name. A zero count, zero packet length, or zero aggregate budget is
rejected at configuration time rather than treated as an accidental drop-all
policy.

### `DatagramBatchError`

| Variant | Meaning |
| --- | --- |
| `TooManyDatagrams` | The batch count exceeds `max_datagrams` |
| `DatagramTooLarge` | One indexed packet exceeds `max_datagram_len` |
| `TotalBytesOverflow` | Summing packet lengths overflows `usize` |
| `TotalBytesTooLarge` | Aggregate bytes exceed `max_total_bytes` |

`DatagramBatch` is intentionally not a reliability abstraction. It does not
deduplicate or reorder packets, assign sequence numbers, decode protocol
headers, request retransmission, or install a snapshot. UDP's delivery model
does not provide ordered or duplicate-protected delivery, so a packet-oriented
profile must apply `SequenceTracker` and its own recovery state machine before
mutating canonical book state. The batch is only the bounded, zero-copy input
contract that makes those later decisions explicit.

## Message Policy

### `UnknownMessagePolicy`

`UnknownMessagePolicy` controls what happens when a decoded numeric message ID
has no `MessageLengthRule`:

| Variant | Meaning |
| --- | --- |
| `Reject` | Return `MessagePolicyError::UnknownMessage` so the session can fail closed or recover |
| `Skip` | Discard the bounded message after framing validation |
| `Preserve` | Return an opaque borrowed `MessageView` for capture, replay, or diagnostics |

The default is not implicit because the correct choice depends on the venue.
An order-book profile should generally reject unknown messages until its
forward-compatibility behavior is proven; a capture/replay profile may prefer
preserve; a profile with documented ignorable extensions may choose skip.

### `MessageLengthRule`

`MessageLengthRule::new(id, min_payload_len, max_payload_len)` creates one
inclusive payload bound. It rejects inverted bounds before the policy is
installed. The `id`, `min_payload_len`, and `max_payload_len` accessors expose
the validated rule without exposing mutable configuration.

### `MessagePolicy<'a>`

`MessagePolicy` borrows a rule slice and an unknown-message policy. `new`
rejects duplicate IDs, making classification deterministic. `rule_count` and
`unknown_policy` describe the configured table. `classify(id, payload)` checks
the matching rule, rejects short or overlong known payloads, and applies the
unknown policy when no rule exists. The lookup is bounded and allocation-free;
large schema owners may maintain a separate indexed table and still use these
rules as the validation contract.

### `MessageView<'a>`

`MessageView` is an opaque borrowed pair of a numeric message ID and payload.
`id()` returns the identifier, `payload()` returns the original bytes, `len()`
returns their length, and `is_empty()` reports an empty payload. The view owns
nothing and is valid only while the enclosing frame or datagram storage remains
valid.

### `MessageDisposition<'a>`

| Variant | Meaning |
| --- | --- |
| `Known(MessageView)` | A registered rule accepted the payload length |
| `UnknownSkipped { id }` | An unknown message was explicitly discarded |
| `UnknownPreserved(MessageView)` | An unknown message was retained as an opaque view |

`view()` returns a view for `Known` and `UnknownPreserved`, and `None` for a
skipped message. `is_known()` distinguishes a registered message from a
preserved extension.

### `MessagePolicyError`

| Variant | Meaning |
| --- | --- |
| `InvalidRule` | Minimum payload length is greater than maximum |
| `DuplicateRule` | A policy table repeats a message identifier |
| `PayloadTooShort` | A known message is shorter than its minimum |
| `PayloadTooLong` | A known message exceeds its maximum |
| `UnknownMessage` | Unknown ID encountered under `Reject` |

Message policy operates after a framing layer has established a complete
bounded range. It does not parse message fields, infer endianness, sequence
packets, normalize events, or recover a book. Those responsibilities remain
with the venue profile and its codec/session layers.

```rust
use of_adapters::{MessageLengthRule, MessagePolicy, UnknownMessagePolicy};

let rules = [MessageLengthRule::new(7, 2, 8)?];
let policy = MessagePolicy::new(&rules, UnknownMessagePolicy::Reject)?;
assert_eq!(policy.rule_count(), 1);
assert!(policy.classify(7, &[1, 2, 3]).is_ok());
# Ok::<(), Box<dyn std::error::Error>>(())
```

### `AdapterDescriptor`

| Field | Meaning |
| --- | --- |
| `provider` | `ProviderKind` used by `AdapterConfig` |
| `provider_id` | Stable lowercase id used in JSON and diagnostics |
| `display_name` | Human-readable provider name |
| `feature` | Required Cargo feature, or `None` for always-available providers |
| `compiled` | Whether this binary has the provider feature enabled |
| `quality` | `AdapterQualityLevel` |
| `supports_live` | Can connect to a live provider endpoint |
| `supports_replay` | Suitable for deterministic local/replay flows |
| `supports_trades` | Emits normalized trade events |
| `supports_order_book` | Emits normalized book/depth events |
| `supports_level2` | Supports level-2 depth updates |
| `supports_reconnect` | Has reconnect behavior |
| `supports_gap_recovery` | Has gap detection or recovery semantics |
| `supports_backpressure` | Exposes bounded backpressure behavior or counters |
| `supports_raw_capture` | Can capture raw provider messages |
| `supports_fixture_replay` | Can replay provider-specific raw fixtures |
| `supports_stale_detection` | Has stale-feed detection |
| `supports_latency_metrics` | Reports parser or normalization latency metrics |
| `supports_polling` | Driven through the runtime poll contract |
| `certification_evidence` | Optional public/operator-verifiable certification reference |
| `production_evidence` | Optional public/operator-verifiable production reference |
| `notes` | Operator-facing maturity or usage note |

### Adapter Conformance

The SDK conformance helpers are startup/control-plane APIs. They let a host,
dashboard, or certification script ask whether an adapter descriptor satisfies a
target quality level without constructing the adapter or opening a socket.

```rust
use of_adapters::{
    adapter_conformance_report, AdapterConformanceRequirement,
    AdapterQualityLevel, ProviderKind,
};

let report = adapter_conformance_report(
    ProviderKind::Binance,
    AdapterQualityLevel::Certified,
);

assert!(!report.passed());
assert!(report.failures.iter().any(|failure| {
    failure.requirement == AdapterConformanceRequirement::CertificationEvidence
}));
```

`ProductionCandidate`, `Certified`, and `ProductionObserved` intentionally have
strict requirements for reconnect handling, gap recovery, backpressure, stale
detection, latency metrics, raw capture, fixture replay, and evidence fields.
This prevents scaffold adapters from being presented as capital-ready merely
because they compile.

## Protocol Profile Registry

Provider discovery and protocol-profile discovery answer different questions.
[`AdapterDescriptor`] describes a provider-level adapter and its broad maturity.
[`AdapterProfileDescriptor`] describes one concrete rules-of-engagement profile
under that provider. This distinction is required because a single venue can
offer several market-data protocols, transports, schema revisions, recovery
channels, and endpoint classes. A provider name alone is not sufficient to
select or validate a wire contract.

The profile registry is static control-plane metadata. Reading it does not
construct an adapter, open a socket, resolve credentials, or perform network
I/O. Hosts can use it before factory creation to populate a terminal's profile
selector, validate configuration, explain why a profile is unavailable, or
link a certification record to the exact protocol being tested.

```mermaid
flowchart LR
    Provider[Provider descriptor] --> Profile[Concrete profile]
    Profile --> Wire[Protocol and transport]
    Profile --> Messages[Message coverage and unknown policy]
    Profile --> Ordering[Sequence domain and recovery]
    Profile --> Conversion[Timestamp and fixed-point metadata]
    Profile --> Evidence[Evidence and limitations]
```

### `AdapterEvidenceKind`

`AdapterEvidenceKind` classifies the artifact behind a profile claim:

| Variant | Meaning |
| --- | --- |
| `Specification` | Provider or standards-body document defining the wire contract |
| `FixtureReplay` | Deterministic fixture or replay test exercising the profile |
| `Conformance` | Provider certification or conformance result |
| `Benchmark` | Measured throughput, latency, or allocation result |
| `ProductionObservation` | Operator-owned record of behavior in a named deployment |

The enum is `#[non_exhaustive]` so future evidence classes can be added without
making downstream matches source-breaking. Evidence kind is descriptive; it
does not itself authenticate the referenced artifact.

### `AdapterEvidence`

`AdapterEvidence` is a small, static, non-secret reference attached to a
profile. Its fields are:

| Field | Meaning |
| --- | --- |
| `kind` | Evidence category |
| `reference` | URL, document identifier, test path, benchmark name, or artifact path |
| `summary` | Short statement of what the reference supports |

Do not put API keys, certificates, private captures, passwords, or access tokens
in an evidence reference. Private evidence should be represented by an
operator-controlled document identifier or internal artifact name whose access
control remains outside the crate.

### `AdapterProfileDescriptor`

`AdapterProfileDescriptor` is the complete static description of one protocol
profile. It is intentionally separate from the existing provider descriptor so
adding a second wire contract does not overload provider-level fields or alter
the existing discovery API.

| Field | Meaning |
| --- | --- |
| `profile_id` | Stable identifier used by configuration and diagnostics |
| `provider` | `ProviderKind` owning the profile |
| `provider_id` | Stable provider id shared with `AdapterDescriptor` |
| `display_name` | Human-readable profile name |
| `feature` | Cargo feature required to compile the profile, or `None` |
| `compiled` | Whether the current binary includes the required feature |
| `protocol` | Encoding or message protocol implemented by the profile |
| `transport` | Transport and session stack expected by the profile |
| `specification_version` | Exact provider, standards, or internal contract revision |
| `quality` | Conservative `AdapterQualityLevel` for this profile |
| `supported_message_types` | Message identifiers the current decoder understands |
| `unknown_message_policy` | Whether an unrecognized message is rejected, skipped, or preserved |
| `sequence_domain` | Scope of wire sequence values, when defined |
| `wire_timestamp_unit` | Source timestamp unit before canonical nanosecond conversion |
| `wire_price_decimal_places` | Source price precision, when fixed and known |
| `wire_size_decimal_places` | Source quantity precision, when fixed and known |
| `supports_snapshot_recovery` | Whether this adapter can invoke snapshot/retransmission recovery |
| `supports_replay` | Whether deterministic profile-specific replay is available |
| `evidence` | Static non-secret evidence references |
| `limitations` | Explicit boundaries that operators must consider |

The `wire_` prefix is important. These fields describe the provider's
representation before it becomes an owned normalized `BookUpdate` or
`TradePrint`. A `None` value is not an invitation to guess. It means the value
is already normalized, not fixed by the wire contract, or not established by
the implementation.

`supports_snapshot_recovery` is deliberately narrower than gap detection. A
profile may detect a missing sequence and mark itself degraded without having
the authority or implementation needed to request a snapshot. Such a profile
must report `false` and describe the host/provider recovery responsibility in
`limitations`.

### Registry functions

#### `adapter_profile_descriptors()`

Returns every known profile, including profiles whose Cargo feature is disabled
in the current build. This is useful for documentation, capability matrices,
configuration editors, and diagnostics that need to explain why a profile is
unavailable.

#### `compiled_adapter_profile_descriptors()`

Returns owned descriptors for profiles whose required feature is enabled in the
current build. It is the appropriate list for a runtime or binding that intends
to offer only constructible profiles. The allocation occurs on the control
plane; it is not part of event polling.

#### `describe_adapter_profile(profile_id)`

Finds a profile by its stable identifier and returns an owned descriptor clone.
The clone lets a caller retain the result without borrowing the static registry.
An unknown id returns `None`; it is not interpreted as a default provider or
profile.

```rust
use of_adapters::{describe_adapter_profile, AdapterEvidenceKind};

let profile = describe_adapter_profile("binance-json-websocket-market")
    .expect("profile is present in the registry");

assert!(profile.supports_message_type("depthUpdate"));
assert_eq!(profile.wire_timestamp_unit,
           Some(of_adapters::TimestampUnit::Milliseconds));
assert!(profile.has_evidence(AdapterEvidenceKind::FixtureReplay));
assert!(!profile.supports_snapshot_recovery);
```

### `AdapterProfileDescriptor` methods

| Method | Meaning |
| --- | --- |
| `supports_message_type(message_type)` | Checks exact membership in the profile's declared message identifiers |
| `has_evidence(kind)` | Checks whether at least one evidence item has the requested category |
| `evidence_count()` | Returns the number of attached evidence references |
| `meets_quality(target)` | Compares the profile's conservative quality rank with a requested target |

These methods perform deterministic metadata queries. They do not parse a
message, validate credentials, or prove that a remote venue is reachable.

### Built-in profile policy

The built-in registry currently exposes profiles for the normalized mock
adapter, the Rithmic JSON bridge, the CQG WebAPI protobuf integration, and the
Binance JSON WebSocket market stream. The registry does not imply that every
API, endpoint, symbol type, or venue service is supported.

The Binance profile, for example, records millisecond timestamps, fixed decimal
metadata for the implemented stream, and fixture replay evidence. Its current
snapshot-recovery flag is `false`: the adapter detects `U`/`u`/`pu` continuity
problems, but the host still owns the snapshot acquisition and rebuild path.
That distinction prevents a recovery alarm from being mistaken for a completed
book-recovery implementation.

When adding a profile, maintain the following evidence chain:

1. Pin the exact specification or provider contract revision.
2. List only message types that the decoder validates and maps.
3. Record the implemented unknown-message behavior.
4. Identify sequence scope and source conversion units, or leave them unset.
5. Advertise recovery only when the adapter can execute it.
6. Add deterministic fixtures and tests for each capability claim.
7. State unsupported endpoints, certification gaps, and host responsibilities.

External specifications are inputs to profile authoring, not replacements for
tests. Nasdaq TotalView-ITCH defines binary message and transport rules for its
specific feed, while FIX Orchestra models machine-readable rules of engagement
for FIX implementations. A future profile should pin the exact revision and
transport variant it implements rather than claiming generic ITCH or FIX
support.

## Exact Wire-Profile Registry

The legacy `AdapterProfileDescriptor` joins a profile to `ProviderKind`, which
is also used by the existing adapter factory. Adding Nasdaq or CME variants to
that enum would be source-breaking for downstream code that matches it
exhaustively. `AdapterProtocolProfileDescriptor` is the additive registry for
exact protocol and transport combinations. It identifies the venue with a
stable string `provider_id`, so one venue can have multiple independent wire
profiles without changing the legacy provider API.

The registry currently describes these exact targets:

| Profile ID | Provider | Protocol and transport | Feature | Quality |
| --- | --- | --- | --- | --- |
| `nasdaq-totalview-itch5-soupbintcp` | `nasdaq` | TotalView-ITCH 5.0 over SoupBinTCP 3.0/TCP/TLS | `nasdaq_itch` | `Experimental` |
| `nasdaq-totalview-itch5-moldupd64` | `nasdaq` | TotalView-ITCH 5.0 over MoldUDP64 1.00/UDP multicast | `nasdaq_itch` | `Experimental` |
| `cme-mdp3-channel310-mbp-template46` | `cme` | MDP 3.0 SBE channel 310 over redundant Feed A/B | always compiled | `Experimental` |

`adapter_protocol_profile_descriptors()` returns all three descriptors,
including feature-disabled Nasdaq profiles. The compiled variant returns only
profiles whose feature is present. `describe_adapter_protocol_profile()` uses
the exact stable ID and returns `None` for unknown IDs. None of these functions
opens a socket or reads credentials.

The descriptor is intentionally conservative. The Nasdaq entries describe the
borrowed codec, session, datagram, order-state, and recovery composition, but
the host still owns sockets, credentials, reconnect scheduling, licensed feed
access, and snapshot acquisition. The CME entry is limited to channel 310,
core schema 1/version 13, and MBP template 46. It does not claim every CME
channel, MBO template, recovery endpoint, or venue certification scenario.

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

Use `limitations` and the attached `evidence` before enabling a profile in a
production configuration. Local conformance tests demonstrate deterministic
state-machine behavior; they are not a substitute for venue certification or
operator validation of endpoints and entitlements.

### Profile evidence gates

`AdapterProtocolProfileConformanceReport` is a control-plane audit, not a
connection test. It answers a narrow question: does the exact profile
descriptor carry the evidence categories required for the maturity level that
an operator is asking it to claim?

| Target maturity | Required categories |
| --- | --- |
| `Experimental`, `Scaffold` | Advertised target quality, compiled profile, and specification evidence |
| `Simulation` | Above plus fixture/replay evidence |
| `SimulatedCertified`, `Functional`, `PaperTrading` | Above plus conformance evidence |
| `ProductionCandidate`, `Certified` | Above plus benchmark/allocation evidence |
| `ProductionObserved` | Above plus an operator production observation |

The report explicitly checks that the advertised quality is not below the
requested target. A profile can therefore be listed and usable at
`Experimental` while a request for `ProductionCandidate` returns failures. This
is intentional: the
registry must make incomplete evidence visible instead of upgrading the
profile because its code compiles.

```rust
use of_adapters::{
    adapter_protocol_profile_conformance_report, AdapterQualityLevel,
};

let report = adapter_protocol_profile_conformance_report(
    "cme-mdp3-channel310-mbp-template46",
    AdapterQualityLevel::ProductionCandidate,
)
.expect("the exact profile id is known");

assert!(!report.passed());
assert!(report.failures.iter().any(|failure| {
    failure.requirement.id() == "benchmark_evidence"
}));
```

The audit does not inspect a remote endpoint, verify certificates, replay
licensed data, measure latency, or contact a certification system. Its
`ConformanceEvidence` category is only as trustworthy as the non-secret
reference attached to the descriptor. For CME, the repository's local fault
matrix is evidence of fail-closed state transitions, while the official
[AutoCert+ MDP 3.0 test suite](https://www.cmegroup.com/tools-information/webhelp/autocert-mdp3/Content/GettingStarted.html)
remains the authority for venue certification and recovery scenarios.

### Bounded replay transcripts

`AdapterReplayTranscript<CAPACITY>` records deterministic evidence without
becoming a packet store. The caller submits each input payload while it is
valid, then records the accepted output fields or rejection code. The recorder
folds those values into domain-separated FNV-1a fingerprints and retains only
counters and integers. This makes it suitable for a fixture test or a replay
harness that must compare two runs without allocating or copying a full raw
capture on the hot path.

`CAPACITY` is the total number of input, output, and rejection observations.
It is a correctness bound: when it is exhausted, the next call returns
`AdapterReplayTranscriptError::CapacityExceeded` and leaves the summary
unchanged. Hosts should select the bound from the fixture or scenario contract
and treat exhaustion as a failed evidence run, not as permission to discard
observations.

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

The fingerprints are intentionally non-cryptographic. A production evidence
bundle should store the summary together with a cryptographic hash of the
fixture, the exact profile identifier, compiler/toolchain information, and the
provider's certification result. The transcript cannot open sockets, fetch
licensed data, or prove that a remote feed follows the specification.

### Cross-profile validation matrix

The repository's exact-profile tests use one shared evidence pattern without
pretending that protocol implementations are interchangeable. The CME case
constructs a little-endian MDP packet, passes it through redundant-feed packet
admission, decodes the size-prefixed SBE message, and checks channel 310,
schema 1/version 13, and template 46. The Nasdaq case constructs a
big-endian TotalView-ITCH 5.0 Add Order payload, decodes it with the borrowed
ITCH codec, and checks the fixed message length, six-byte timestamp, order
reference, stock bytes, price, and payload lifetime.

The Nasdaq test records its input and decoded output in a bounded
`AdapterReplayTranscript`. The CME conformance matrix records equivalent
bounded observations for duplicate, loss, restart, and schema outcomes. This
shared evidence mechanism gives reviewers repeatable counters and fingerprints
without retaining raw payloads, allocating in the record path, or introducing
an async runtime. It is deliberately not a cryptographic attestation and it
does not replace a venue's certification process.

The matrix keeps the protocol-specific assertions independent. Nasdaq uses
big-endian fixed-length ITCH payloads and its own sequence/recovery composition;
CME uses little-endian SBE messages inside redundant packet-sequenced feeds.
The tests therefore cannot pass by accidentally applying one venue's byte
order, framing, or sequence rules to the other. They execute entirely in
memory and do not open sockets, use credentials, join multicast, contact a
recovery endpoint, or prove entitlement to a licensed feed.

```mermaid
flowchart LR
    Fixtures[Deterministic in-memory fixtures]
    Fixtures --> Nasdaq[Nasdaq ITCH matrix]
    Fixtures --> Cme[CME MDP matrix]
    Nasdaq --> NasdaqChecks[Big-endian payload, borrowed fields, transcript]
    Cme --> CmeChecks[Little-endian packet, SBE identity, packet sequence]
    NasdaqChecks --> Evidence[Bounded local evidence]
    CmeChecks --> Evidence
    Evidence --> Boundary[Still requires benchmark, certification, and production evidence]
```

## Configuration Types

### `AdapterConfig`

| Field | Type | Meaning |
| --- | --- | --- |
| `provider` | `ProviderKind` | Factory selector |
| `credentials` | `Option<CredentialsRef>` | Env-var references for auth |
| `endpoint` | `Option<String>` | Provider endpoint URI |
| `app_name` | `Option<String>` | Optional client/bridge identifier |

### `CredentialsRef`

| Field | Type | Meaning |
| --- | --- | --- |
| `key_id_env` | `String` | Env var containing key id or username |
| `secret_env` | `String` | Env var containing secret/password/token |

These fields hold environment variable names, not raw secret values.

## `MarketDataAdapter` Trait Contract

| Method | Returns | Meaning |
| --- | --- | --- |
| `connect()` | `AdapterResult<()>` | Establishes provider session/transport |
| `subscribe(req)` | `AdapterResult<()>` | Starts or refreshes symbol delivery |
| `unsubscribe(symbol)` | `AdapterResult<()>` | Stops symbol delivery |
| `poll(out)` | `AdapterResult<usize>` | Appends ready events into caller-owned buffer |
| `health()` | `AdapterHealth` | Returns current supervision snapshot |
| `operational_status()` | `AdapterOperationalStatus` | Returns typed control-plane status |

### Behavioral Rules

- `poll(out)` appends into `out`; callers should clear the buffer themselves if
  they do not want accumulated results.
- `connect()` should be safe to call only at startup or controlled reconnect
  points; runtime code treats connection as adapter-owned.
- `subscribe()` should behave as update-or-refresh for repeated calls on the
  same symbol.
- `health()` must not mutate adapter state.
- `operational_status()` must not mutate state or perform provider I/O.

## Factory Function

### `create_adapter(&AdapterConfig)`

Returns a boxed adapter for the selected provider.

Factory behavior:

- `ProviderKind::Mock` is always available.
- `Rithmic`, `Cqg`, and `Binance` require their Cargo features.
- If a feature is not enabled, `FeatureDisabled` is returned.
- If required settings such as endpoint or credentials are missing, the factory
  returns `NotConfigured`.

## Discovery Functions

Use discovery before constructing adapters in dashboards, CLIs, bindings, or
plugin hosts:

| Function | Meaning |
| --- | --- |
| `adapter_descriptors()` | Lists all known providers, including feature-disabled providers |
| `compiled_adapter_descriptors()` | Lists providers compiled into the current binary |
| `describe_adapter(provider)` | Returns one descriptor |
| `adapter_feature_enabled(provider)` | Checks whether `create_adapter` can attempt that provider |

Discovery functions do not open sockets, validate credentials, create adapters,
or mutate runtime state.

## `MockAdapter`

`MockAdapter` is the deterministic adapter used in tests, replay flows, and
offline examples.

### Public method

| Method | Returns | Meaning |
| --- | --- | --- |
| `push_event(event)` | `()` | Queues a normalized event for later `poll()` |

## Provider Notes

### Rithmic

- Supports deterministic mock mode for testing.
- Live mode supervises websocket/bridge activity.
- Reconnect backoff, subscription replay, and health metadata are exposed
  through `AdapterHealth`.

### CQG

- Supports reconnect/resubscribe and sequencing-aware polling behavior.

### Binance

- Parses public trade and depth events.
- Tracks depth update-id continuity per symbol using Binance `U`, `u`, and
  `pu` fields.
- Drops duplicate depth updates before normalization.
- Marks the adapter degraded and schedules rebuild/reconnect handling on depth
  gaps.
- Supports an opt-in bounded pending event queue on direct `BinanceAdapter`
  instances with `with_max_queue_depth(...)` or `set_max_queue_depth(...)`.
  The default value `0` is unbounded for compatibility.
- Sheds the candidate normalized event when the configured queue bound is full,
  increments dropped/backpressure counters, and marks health degraded.
- Supports opt-in bounded raw inbound message capture on direct
  `BinanceAdapter` instances with `with_raw_capture_capacity(...)` or
  `set_raw_capture_capacity(...)`; the default capacity `0` disables capture.
- Drops oldest captured raw messages when capture capacity is full and reports
  raw capture depth, capacity, and drop counters in health metadata.
- Replays raw Binance JSON fixtures through the same parser and normalizer with
  `replay_raw_messages(...)`, using deterministic local receive timestamps for
  repeatable fixture tests.
- Supervises live activity timeout and reconnects with capped exponential
  backoff plus deterministic jitter.
- Applies the default conservative `WebSocketPolicy::binance_spot()` to live
  sessions: planned connection rotation, bounded application control-message
  admission, and the documented maximum stream count are enforced without
  sleeping in `poll`.
- Direct `BinanceAdapter` users can replace that policy with
  `with_websocket_policy(...)` or `set_websocket_policy(...)`; the policy
  remains transport-neutral and does not fetch REST snapshots.
- Exposes Binance health metadata for messages received, normalized events,
  parse errors, dropped events, backpressure events, duplicate depth updates,
  gap count, snapshot rebuild count, queue depth, and max queue depth.
- Also exposes connection age, policy connection-age limit, control-message
  rate, active stream count, and policy stream limit in the additive protocol
  metadata string.
- Reports parse latency and normalization latency as aggregate sample,
  average-nanosecond, and max-nanosecond health fields.
- Reports per-symbol last depth update ids and redacts endpoint userinfo,
  query strings, and fragments before health metadata is emitted.

## Choosing `of_adapters`

- Use this crate when adding a new provider or testing runtime behavior with a
  custom adapter implementation.
- Use `MockAdapter` when you need deterministic integration tests.
- Use `of_runtime` when you want orchestration, health, persistence, and
  snapshot production on top of adapters.

### Configured Nasdaq recovery service

`ItchRecoveryService` composes MoldUDP64 live/recovery sockets with a configured
SoupBinTCP GLIMPSE connection. `ItchServiceConfig`, `ItchServiceLimits`, and
`ItchGlimpseEndpoint` define bounded ownership and explicit session identity.
`poll()` drives transport work, retransmission, snapshot fallback/retries, idle
deadlines, cancellation, and atomic complete-book publication. `book()` exposes
only accepted live continuity; metadata and execution permission remain separate.
See [Nasdaq live and recovery service](../ops/nasdaq-recovery-service.md) for
configuration, memory bounds, failure guarantees, restart constraints, and
native TCP/UDP/TLS verification evidence.

### Nasdaq canonical runtime bridge

`ItchMarketDataAdapter<C>` composes the owned recovery service with explicit
`ItchNormalizationConfig` and `ItchSymbolMapping` values. It aggregates displayed
orders into price ranks and emits canonical events in application order. Explicit
`ItchTradeClassifier` decisions carry nonzero provenance IDs; the default
`ItchNoAggressor` records observations without guessing a core side. Checked
scales and host-resolved source-midnight epochs prevent implicit unit/date
assumptions. Normalization failure rejects the tentative service publication
and caller output together. [Canonical bridge operations](../ops/nasdaq-canonical-bridge.md)
documents snapshot/trade-history policies, unsupported retractions, and runtime
composition evidence. Metadata/execution permission remains a separate contract.
