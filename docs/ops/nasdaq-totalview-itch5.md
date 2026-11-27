# Nasdaq TotalView-ITCH 5.0 Operations

This runbook describes the operational boundary around Orderflow's experimental
Nasdaq TotalView-ITCH 5.0 and MoldUDP64 1.00 profile. It is written for the
application that owns sockets, feed entitlements, source selection, buffers,
recovery orchestration, symbol mapping, and publication of book state. It is
not a turnkey Nasdaq feed handler, a live-connectivity guarantee, or evidence
of Nasdaq certification.

The adapter crate supplies bounded protocol and state components: an ITCH 5.0
payload decoder, SoupBinTCP framing/session primitives, MoldUDP64 packet and
sequence primitives, a composed ITCH-over-MoldUDP64 profile, stock-locate
directory state, bounded displayed-order state, GLIMPSE payload decoding, and
transport-neutral snapshot/recovery components. It does not open sockets,
join multicast groups, log in to a service, schedule heartbeats, transmit
re-requests, receive a GLIMPSE snapshot, persist raw packets, or certify a
deployment. Those responsibilities remain with the host. The exact public
contracts are documented in the [adapter API reference](../handbook/05b-of-adapters-reference.md).

## Contents

1. [Scope and maturity](#scope-and-maturity)
2. [Protocol layers](#protocol-layers)
3. [Implemented boundary](#implemented-boundary)
4. [Before connecting](#before-connecting)
5. [Capacity and host architecture](#capacity-and-host-architecture)
6. [Startup and readiness](#startup-and-readiness)
7. [MoldUDP64 receive and gap recovery](#moldudp64-receive-and-gap-recovery)
8. [Snapshot recovery with GLIMPSE](#snapshot-recovery-with-glimpse)
9. [SoupBinTCP session handling](#soupbintcp-session-handling)
10. [Order book and symbol semantics](#order-book-and-symbol-semantics)
11. [Time, observability, and evidence](#time-observability-and-evidence)
12. [Failure handling](#failure-handling)
13. [Validation procedure](#validation-procedure)
14. [Go-live review](#go-live-review)
15. [Official references](#official-references)

## Scope and Maturity

The profile identifies one protocol combination, not all Nasdaq products:

| Property | Pinned profile |
| --- | --- |
| Market-data application payload | Nasdaq TotalView-ITCH 5.0 |
| Datagram delivery contract | MoldUDP64 1.00 |
| Byte order | Protocol-defined big-endian fields |
| Instrument lookup | ITCH Stock Directory stock-locate code, scoped to the active feed day/session |
| Book state | Bounded displayed-order state, not an unrestricted venue-wide order database |
| Maturity | Experimental; local codec tests do not establish a supported production deployment |

Nasdaq also documents SoupBinTCP and compressed SoupBinTCP delivery, plus
separate products and related market feeds. A supported ITCH message layout
does not make every transport, Nasdaq market, BX/PSX feed, Nasdaq Texas feed,
historical file, or future product variation compatible. Select the exact
market-data product and delivery protocol your organization is entitled to
consume, then verify its current specification and configuration artifacts.

The profile is a synchronous state owner. Its packet decoder and state updates
do not require Tokio, a background thread, a mutex, or a callback allocation.
A host may place socket I/O on its own threads or async runtime, but it should
hand each channel's datagrams to one ordered admission owner. Parallel socket
readers must not race to mutate one sequence tracker or one order book.

## Protocol Layers

The word “ITCH feed” is often used for both message payload and a deployed
delivery service. Keep these layers separate when configuring and diagnosing
the host:

```mermaid
flowchart LR
    A[Nasdaq market-data product] --> B[Transport session or datagrams]
    B --> C[Sequenced delivery and loss detection]
    C --> D[ITCH 5.0 application messages]
    D --> E[Stock-locate directory]
    D --> F[Displayed-order state]
    E --> G[Host instrument registry]
    F --> H[Host book projection and publication]
    C --> I[Host recovery coordinator]
    I --> J[MoldUDP64 re-request or GLIMPSE snapshot]
```

### TotalView-ITCH

ITCH is the application message format. It describes events such as stock
directory entries, add/execute/cancel/delete/replace order messages, trades,
cross trades, and system events. It is not a TCP or UDP API. The codec returns
borrowed views into caller-owned input bytes; the host must retain the buffer
until all borrowed messages have been consumed. Copy only the fields needed at
an ownership boundary such as a queue, persistent record, or cross-thread
handoff.

### MoldUDP64

MoldUDP64 carries length-delimited application messages in datagrams and
provides a session identifier plus an implicit sequence range. A data packet
can contain multiple message blocks. Sequence continuity is over application
messages, not merely the count of received UDP datagrams. Heartbeat and
end-of-session packets have their own sequence meaning. The host owns UDP
socket setup, multicast membership, redundant-feed handling, packet retention,
re-request transmission, and timeout policy.

### SoupBinTCP

SoupBinTCP is a separate point-to-point session protocol used to carry sequenced
messages over a TCP byte stream. Its framing and session state are not
MoldUDP64. A TCP host must handle partial reads, reconnect/login state,
heartbeats, server/client packet direction, and the session/next-sequence
continuation rules. Credentials, TLS configuration, sockets, reconnect timing,
and delivery scheduling remain host responsibilities.

### GLIMPSE

GLIMPSE provides a snapshot-oriented stream that uses ITCH message layouts and
a terminal `G` message. That marker gives the TotalView sequence represented
by the snapshot. The snapshot is useful only when the host coordinates it with
live incrementals and does not publish a book assembled across an unproven
boundary. The repository decodes GLIMPSE payloads; it does not connect to the
service, collect a complete network snapshot, or automatically switch the live
feed to the sequence following the snapshot marker.

## Implemented Boundary

| Concern | Provided by `of_adapters` | Still owned by the host/operator |
| --- | --- | --- |
| ITCH payload | Bounded borrowed decoder for the pinned 5.0 layouts | Verify the currently authorized specification and test any announced layout change |
| MoldUDP64 | Datagram parsing, bounded message views, session/sequence classification, request encoding | UDP/multicast I/O, redundant channel arbitration policy, re-request send/receive, request pacing and packet retention |
| SoupBinTCP | Length framing, packet classification, login request construction, session state | TCP/TLS connection, secret loading, writes, read loop, reconnect policy, heartbeat scheduler and session supervision |
| Directory | Preallocated stock-locate state updated by valid `R` messages | Day/session lifecycle, canonical symbol mapping, market/venue identity, reference-data validation |
| Coordinated metadata | `ItchMetadataState` resets directory/H/Y/S/V/W state together, retains generation/sequence/receive provenance, evaluates required/optional/unknown/age policies and issues checked per-locate barriers | Supply every sequenced payload and explicit generation/source identity; choose policy, invalidate on external discontinuity and drive recovery; enforce separate book/trading permissions |
| Order state | Fixed-capacity add/execute/cancel/delete/replace state and copied transition evidence | Capacity selection, price-level aggregation, publication, persistence, and readiness policy |
| GLIMPSE | Borrowed ITCH-or-snapshot-end payload decoding and sequence value parsing | Snapshot connection, full collection, sequence-boundary coordination, buffering live incrementals, atomic publication |
| Recovery | Reusable sequence/book decision primitives and snapshot installation checks | Recovery requests, bounded holding queues, retries, deadlines, failover, operator alerts, and recapture/rebuild policy |
| Observability | Read-only state and per-call results exposed by protocol types | Metrics, logs, traces, alerts, dashboards, kernel/NIC drop data, and operational evidence |
| Certification | Deterministic local tests and benchmark fixtures | Nasdaq access, entitlement, market-data agreements, test-environment validation, and any required certification |

The composed MoldUDP64 profile validates the full packet framing and ITCH
payloads before committing the candidate transport sequence. It then applies
directory and order-state messages in order. A later semantic failure (for
example, an invalid order transition or a full order table) can happen after
sequence admission and after earlier messages in the same packet have changed
state. Treat such an error as a profile readiness failure: stop normalized
output, discard or fully reset the affected profile, and recover from a trusted
snapshot/boundary. Do not blindly retry the same datagram against partially
mutated state or assume that an admitted packet was a transactionally atomic
book update.

## Before Connecting

### Obtain authoritative product and network settings

Use Nasdaq's current [TotalView-ITCH specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification.pdf),
[feed IP/configuration page](https://www.nasdaqtrader.com/Trader.aspx?id=FeedMIPs),
and the specification for the transport actually selected. For MoldUDP64,
consult the [MoldUDP64 1.00 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/moldudp64.pdf).
For SoupBinTCP, use the [SoupBinTCP specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/soupbintcp.pdf).
For snapshots, use the current [GLIMPSE 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQGlimpseSpecification_5.0.pdf).

The Nasdaq feed IP page is live operational data, not a static source-code
constant. Do not copy multicast groups, source filters, ports, retransmission
addresses, interface names, or redundant-path assignments from this document,
an old capture, or a sample program. Download the current environment-specific
configuration through your entitled Nasdaq service channel and record its
revision and retrieval date.

Before connecting, record and review:

- the exact Nasdaq product, market, feed and transport selected;
- environment (test or production), entitlement owner and data-use approval;
- current application and transport specification versions, retrieval dates,
  and SHA-256 hashes of locally retained artifacts where licensing permits;
- each feed's multicast group, port, source address/filter, interface and
  retransmission destination from the current Nasdaq configuration;
- session identifier rules and the host policy for new sessions and day
  transitions;
- maximum datagram size, receive-buffer sizing, expected message rate, and
  maximum bounded recovery retention;
- order-book and directory capacities, memory budget, and overflow behavior;
- symbol registry version and mapping from Nasdaq issue identity to the
  application's canonical `SymbolId`;
- test evidence, operational owner, escalation contacts, and rollback plan.

Keep passwords, private keys, certificates, entitlement files, and licensed
market-data captures out of Git, logs, benchmark bundles, support tickets, and
public CI artifacts. Load secrets from the deployment's approved secret store
and restrict filesystem and process access.

### Re-check effective notices

Specifications describe message layouts; technical notices describe changes
and effective dates. Check both before deployment and during release review.
For example, Nasdaq's 2026 notice added IPO Flag value `Z` to Stock Directory
messages and a later alert set the enhanced non-IPO behavior effective date to
May 18, 2026. Consumers should preserve and interpret the raw flag according
to current Nasdaq guidance, not reject an unfamiliar value or infer order
eligibility from it. The decoder's raw-byte representation is intentionally
more forward-compatible than a closed enum.

Nasdaq also announced product lifecycle changes in 2026, including planned
retirement of Level 2 and TotalView Aggregated products subject to regulatory
review. That does not make this ITCH profile a replacement for every related
product. Check current notices for the product you actually consume, because
product naming, scope and dates can change independently of the ITCH wire
layout.

## Capacity and Host Architecture

### One ordered owner per stream

The receiver and book are mutable state machines. Use one deterministic owner
per feed session/channel. That owner should serialize the following operations
in the exact admission order:

1. accept a complete datagram from the host socket layer;
2. select its source path and classify redundant copies;
3. call the MoldUDP64 profile or receiver once;
4. emit/project accepted events in message sequence order;
5. enqueue bounded downstream work or update the host book projection;
6. publish readiness only after the host recovery barrier is satisfied.

If socket I/O uses multiple threads, attach a monotonically ordered ingress
ticket before handing packets to workers, or funnel the packets into a single
bounded channel. Do not let concurrent tasks call `on_datagram` on one profile
without ordering. A lock around the method may prevent memory unsafety but
does not restore the provider's sequence order if lock acquisition is
reordered.

### Explicit memory budgets

`NasdaqItchMoldUdp64Profile` allocates its fixed-capacity order table at
construction. Its regular packet path avoids an intermediate event vector,
but allocation-free profile processing does not imply that the surrounding
application is allocation-free. The host can still allocate in socket queues,
event projection, logging, metrics, persistence, JSON formatting, or consumer
queues.

Choose capacities from an explicit memory budget:

| Buffer/state | Bound to configure | Overflow policy |
| --- | --- | --- |
| Kernel socket receive queue | OS-specific byte budget | Observe kernel drops; close readiness after sequence loss |
| Host datagram ring/queue | Number and maximum size of packets | Never silently overwrite; mark feed unavailable and recover |
| ITCH order table | Maximum simultaneous active orders per profile/partition | Treat capacity error as state invalidation; increase only after memory review |
| Stock-locate directory | Supported directory slots and lifecycle | Reject invalid/unavailable mapping; do not alias a different issue |
| Snapshot builder | Maximum snapshot orders | Fail before install; discard incomplete candidate |
| Live-during-snapshot queue | Packet count and bytes | On overflow, abandon candidate and restart recovery from a new trusted boundary |
| Downstream event queue | Event count/bytes and consumer lag | Apply an explicit reject, backpressure, or readiness-close policy |

Measure actual structure sizes on supported targets. A fixed-capacity order map
has predictable allocation count, but the configured capacity still controls
resident memory and cache pressure. Avoid selecting a capacity from a single
quiet-market capture.

## Startup and Readiness

### Coordinated metadata boundary

Opt into `ItchMetadataState` for one ordered application stream. Install a
validated `ItchMetadataGeneration` with a strictly increasing ID, host-reported
session/origin and expected first sequence. Feed every supported application
payload into `admit_payload`, including nonmetadata records. The owner composes
the existing directory, Trading Action, Reg SHO, System Event and MWCB trackers;
its generation reset clears all of them and their receive-time evidence together.

Choose `ItchMetadataPolicy` explicitly. Directory is always required; the
conservative default requires every component, including a reported MWCB status.
Optional missing controls stay absent, and unknown raw controls remain visible.
Age limits apply independently to required observations' last accepted receive
times; choose them for actual static metadata/recovery behavior. Duplicates and
unrelated feed activity never refresh evidence. Query snapshots carry the policy,
common generation/session/origin and individual application sequence/receive time.

For sequenced replay, use `admit_observed_payload(sequence, observed_ns,
admitted_ns, payload)`. `observed_ns` preserves the original first transport
receipt; it may regress in application order when a missing earlier message
arrives later through retransmission. `admitted_ns` is the nondecreasing host
processing clock and cannot precede that observation. Both clocks share one host
epoch; no exchange-time conversion is inferred. A retained observation may predate
the generation's admission-clock anchor. Future observations, regressing admission
and malformed/stale input return errors without changing metadata or barriers.
The existing `admit_payload` method retains its single-clock validation and behavior.

`snapshot(...).freshness_deadline_ns()` returns the first representable stale
nanosecond of ready required observations. It preserves inclusive age semantics:
receipt 100 with maximum age 30 remains fresh through 130 and expires at 131.
Optional controls do not impose receive-age expiry. Overflow never wraps; `None`
also covers disabled age limits or unavailable readiness, so check readiness
separately and combine the finite result with independent host permission limits.
`metadata_revision()` on a ready barrier returns the actual latest metadata
application sequence; unrelated data does not advance that revision.

`ready_barrier(locate, now)` only succeeds when the chosen metadata requirements
are met. Consumers must inspect that policy and call `validate_barrier` before
handoff. Tokens bind the owner, generation, locate and current metadata revision;
new metadata conservatively obsoletes all existing tokens, and validation rechecks
freshness. Known halts, restrictions and breaches remain observed facts even when
metadata is complete: this token is not trading permission or book-ready evidence.

Gaps, conflicting immediate repeats, intraday directory remaps, exhausted sequence
domains, late Start of Messages and End of Messages close admission/readiness
until explicit rebuild. `invalidate()` handles host-observed discontinuity.
Invalidation outcomes preserve inspectable historical records; malformed, stale
or receive-clock-regressing input returns an error without any state mutation.
Hosts choose when such errors require invalidation and recovery. Network service
orchestration and normalized book/trade publication remain separate boundaries.

### Full book readiness

Readiness is an application-level promise that a book represents a complete,
ordered state at a known sequence boundary. It is not synonymous with “socket
connected”, “first packet received”, “session accepted”, or “snapshot marker
parsed”. Keep readiness false until all required protocol and host checks pass.

```mermaid
stateDiagram-v2
    [*] --> Configured
    Configured --> Receiving: entitlement and network configuration validated
    Receiving --> Recovering: first session or sequence gap
    Recovering --> Live: trusted snapshot plus contiguous replay
    Live --> Recovering: gap, queue overflow, semantic failure, or reset
    Receiving --> Unavailable: malformed input or session mismatch
    Recovering --> Unavailable: recovery deadline or capacity failure
    Live --> Unavailable: end of session or integrity failure
    Unavailable --> Configured: operator reset with new reviewed configuration
```

Recommended startup sequence:

1. Validate the selected product, deployment configuration revision, current
   session/day, capacities, symbol map and secret references before opening
   the data path.
2. Allocate reusable datagram storage, bounded ingress/recovery queues,
   snapshot staging capacity, and profile state before the market becomes
   active. Avoid first-use allocation in the receive loop where practical.
3. Start the socket receiver and collect both redundant paths when the
   subscribed product provides them. Record source identity and local receive
   timestamp with each packet.
4. Establish the expected MoldUDP64 session. Pin a known ten-byte session with
   `NasdaqItchMoldUdp64Profile::for_session` when the host has an authoritative
   value; otherwise, `new` learns from its first valid packet. Session learning
   is not authentication and must not replace product/session validation by
   the host.
5. Treat sequence initialization as an explicit policy. Starting at an
   arbitrary first observed sequence proves only continuity from that point;
   it does not prove that the book is complete. Obtain a valid snapshot or an
   authoritative start boundary before advertising a complete book.
6. Populate the current session's Stock Directory as the feed delivers valid
   `R` messages. Resolve stock-locate codes through a separate canonical
   instrument registry; never assume a locate code is a permanent symbol ID.
7. Process accepted feed events while readiness remains closed. Complete the
   host's snapshot/incremental reconciliation and any required sequence
   recovery.
8. Publish the book and enable consumers only when all recovery and freshness
   conditions hold. Include the source feed, session, last applied sequence,
   and readiness generation with that publication.

At a new feed day or session, explicitly reset or replace day-scoped directory
and book state and validate the new session identifier. `R` stock-locate
values are dynamically assigned; never persist a prior day's locate mapping
as if it were a stable instrument key. A MoldUDP64 end-of-session packet
clears the composed profile's directory and order book. The receiver itself
enters an ended state; the host must construct/reset the appropriate new
session state and must not continue feeding later packets into the ended
receiver.

## MoldUDP64 Receive and Gap Recovery

### Admission results

Decode and sequence-admit complete datagrams before any message changes
application state. The composed `NasdaqItchMoldUdp64Profile` accepts only
contiguous data packets for ITCH application. Duplicate, overlapping,
out-of-order, gap, heartbeat, and end-of-session packets do not invoke the
market-message callback as if they were ordinary data.

| Observation | Interpretation | Host action |
| --- | --- | --- |
| `FirstData` | First accepted data range for a receiver without a prior sequence | Keep readiness closed until completeness is independently established |
| `NextData` | Packet begins at the next expected message sequence | Apply in message order, subject to application validation |
| `Duplicate` | Entire sequence range is already behind the receiver | Discard without applying messages again; record redundant-path evidence |
| `OutOfOrder` | Packet is older/overlapping but not a fully duplicate range | Do not apply; retain only if the documented recovery algorithm requires it |
| `Gap` | Packet starts after the next expected application sequence | Close readiness; retain the received packet in bounded host-owned storage; request the missing message range |
| `Heartbeat` | Control packet confirms liveness at its sequence boundary | Update transport liveness without inventing a market event |
| `EndOfSession` | Provider ended this session | Close readiness and rotate the session state; do not accept later data on the ended receiver |
| Decode/session error | Malformed datagram or unexpected session | Reject, alert, and keep affected state unavailable pending operator/recovery policy |

MoldUDP64 continuity applies to message sequence numbers. When one datagram
contains several blocks, the next expected sequence advances by the number of
messages, not one per packet. The profile's `Gap` observation identifies the
expected and received sequence values; it does not hand the host a retained
copy of the datagram. If the application intends to retry that received packet
after recovery, it must retain its bytes before calling the profile, using a
bounded buffer whose overflow policy closes readiness.

### Re-request path

`MoldUdp64Request` validates and encodes a request into caller-provided
storage. It does not transmit that request or communicate with a retransmission
service. A host recovery coordinator must:

1. compute the missing inclusive message range from the observed gap and the
   current expected sequence;
2. bound request count and split ranges according to the current Nasdaq
   service's rules;
3. send through the configured retransmission endpoint and receive the reply;
4. validate session and requested sequence coverage for every returned packet;
5. feed recovered data through the same ordered ITCH admission boundary, not
   directly into the book as trusted application events;
6. replay any retained live packets in sequence order, suppressing duplicates;
7. reopen readiness only after transport continuity and application book state
   are both established.

Do not fabricate a sequence number to jump over missing data. If the provider
cannot return the requested range, the response is incomplete, the request
deadline expires, or host storage overflows, abandon incremental repair and
start the selected full-snapshot recovery. A network response being received
does not itself repair the state; verify the complete range and resulting book
boundary.

When redundant multicast paths are available, compare them at the
application-sequence level and suppress the second copy before mutating the
book. Track path provenance so operators can distinguish one-path packet loss
from a common-mode gap. Do not use a simple “whichever task acquires a mutex
first” policy as deterministic feed arbitration.

## Snapshot Recovery with GLIMPSE

The GLIMPSE `G` end message reports the last TotalView sequence represented
by that snapshot. If the marker reports sequence `S`, live recovery must begin
at the protocol-defined next sequence and prove continuity from that boundary.
The exact handoff procedure must match the currently applicable Nasdaq
GLIMPSE and TotalView specifications and the provider's service behavior.

The repository's snapshot builder accepts only ITCH add-order `A` and
add-order-with-MPID `F` messages. It validates duplicate order references,
side, share count, stock-locate and capacity, then allows validated orders to
be installed into a bounded order table. Installation replaces order-book
state atomically after validation, but it does not change the MoldUDP64
receiver sequence, directory state, or external recovery-controller state.
The host must coordinate all of those domains itself.

For the `ItchOrderBookRecovery` composition, `ItchGlimpseOrderSnapshot` can
collect the bounded `A`/`F` order subset and require a valid `G` before
installing the book and sequence boundary together. Route other snapshot
metadata separately before passing order payloads to this collector. It leaves
the destination in `Replaying`; retained entries must still be applied or
accounted for with `discard_replayed(sequence)` before `complete_replay`.
The collector rejects input after sealing until reset. Admission errors preserve
the candidate rather than poisoning it; the host must discard/reset candidates
invalidated by its capture policy. This helper does not coordinate directory
state, MoldUDP64 receiver state, or application publication.

Hosts using that sequence/book composition may choose
`ItchBufferedOrderBookRecovery` to own bounded incremental payload storage and
pending counts together. Configure independent message and payload-byte limits;
admit complete raw ITCH messages through `observe_payload`, install a sealed
GLIMPSE snapshot, drain `replay_next`, then explicitly complete replay. Drain
before admitting further input while `Replaying`. A failed replay preserves
the front entry for diagnosis rather than skipping it. Count/byte overflow
preserves prior data but sets readiness to `Failed`; reset both book and capture
before a new recovery generation. This is an optional owned recovery boundary,
not storage inside the MoldUDP64 profile or a multicast recovery service.

To bound an attempt's duration, create one `RecoveryDeadline` at the start of
snapshot/gap recovery and pass it unchanged to `check_recovery_deadline` in the
host loop, including idle polls and immediately before `complete_replay`.
The fixed budget includes snapshot collection and replay; progress does not
extend it. Expiry closes readiness while retaining book and payload diagnostics.
Reset after failure and create a fresh deadline for the next attempt. Live
checks are no-ops, and failed-state checks cannot reopen readiness. These are
explicit checks, not a timer thread, socket timeout, or transport cancellation.

Recommended recovery orchestration:

1. Close readiness and choose a recovery generation. Prevent consumers from
   reading either the damaged live book or a partially assembled candidate.
2. Start a GLIMPSE snapshot session using current provider configuration.
   Buffer live TotalView incrementals separately from the candidate snapshot,
   with hard packet and byte limits.
3. Decode snapshot payloads, populate an isolated `ItchOrderBookSnapshot`,
   and apply directory/reference-data handling under the host's explicit
   policy. Do not interleave these records directly into the damaged live
   state.
4. Validate the GLIMPSE end marker and parse its complete 20-digit sequence.
   A malformed marker, interrupted snapshot, unsupported message, duplicate
   order, invalid order, or capacity error invalidates the candidate.
5. Verify that the snapshot state and the live feed start point describe a
   compatible sequence boundary. Apply only the incrementals required after
   the snapshot sequence, in order, using the same profile/book semantics.
6. If a gap appears during replay, return to recovery; do not publish the
   candidate as complete. If the bounded live queue overflows, discard the
   candidate and begin again from a fresh boundary.
7. Commit or swap the fully validated candidate under the host's publication
   boundary, advance a readiness generation, and expose its sequence and
   source provenance.

The API's `install_order_book_snapshot` helper intentionally changes only the
displayed-order table. It does not validate a `G` marker, set the next live
sequence, load the day-specific directory, reconcile buffered incrementals,
or atomically publish the application-level book plus its metadata. Do not
call it as a substitute for a complete GLIMPSE recovery coordinator.

## SoupBinTCP Session Handling

SoupBinTCP is useful where the subscribed Nasdaq service offers a sequenced
TCP delivery path. It is not a socket implementation in this crate. A host
using it must combine the framer/session primitives with a bounded TCP read
loop and the exact current Nasdaq session rules.

The TCP read side must accept arbitrary chunk boundaries: a length prefix or
packet body can be split across reads, and one read can contain multiple
complete packets. Preserve the framer's caller-owned storage until each
borrowed packet has been processed. Bound both the maximum accepted payload
and the amount of unread buffered input. A malformed or oversized frame closes
the feed readiness; do not scan forward through an unknown byte offset and
pretend the stream remains synchronized.

The host owns credential loading, TLS setup (if required by its service),
login writes, accepted/rejected login handling, heartbeat scheduling, server
heartbeat monitoring, disconnect detection, reconnect deadlines, and
re-subscription policy. On reconnect, use the session and next expected
sequence rules from the provider and protocol specification. Do not reuse a
sequence from a different session or day. A successful TCP reconnect is not
proof that the application book has been repaired; replay missed messages or
perform snapshot recovery before reopening readiness.

Never log login packets or raw credentials. Redact account/session material
that the provider classifies as sensitive. Keep TLS certificate validation
enabled according to the approved trust configuration; installing a custom
certificate must not silently disable peer verification.

## Order Book and Symbol Semantics

### Checked directory admission

`ItchStockLocateDirectory::apply` and `apply_message` validate the eight-byte
stock and two-byte issue subtype before committing an update. Wrong-length
borrowed fields return `ItchDirectoryError::InvalidFieldLength`, preserving
all mappings and the populated count, including on replacement. Valid updates
still copy their fields and replace the previous record at the same locate.
This shape check does not establish metadata freshness or recovery readiness;
the host retains responsibility for field-content and session policy.

### Trading-action wire length

The pinned [2015-03-06 ITCH specification, section 4.2.2](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf)
defines `H` payloads as 25 bytes. The decoder accepts that canonical form and
retains the historical 26-byte form, ignoring its final extra byte. Use
`itch5_wire_message_length` or `ItchMessageType::wire_length` for canonical
length validation; legacy length helpers and error diagnostics still report
26 for `H`. Hosts requiring canonical-only input must check framed length
before decoding. The composed profiles continue projecting these messages as
control events. A separate observation table is available without introducing
an automatic trading gate.

### Trading-action observations

Hosts may route an admitted decoded `H` message to `ItchTradingActionTable`
with its application sequence. The table copies fields and orders observations
per locate, preserving unknown state bytes and rejecting stale/conflicting
updates or unexpected symbol changes without mutation. `T` is one observed
state, not a readiness or permission decision. Combine metadata completeness,
transport continuity, book recovery, and market-wide policy separately.

An unseen locate remains `None`. Sequence gaps across observations may reflect
interleaved feed messages and are not diagnosed by this table. Reset at day or
session boundaries and rebuild observations after discontinuities according to
host recovery policy. Profiles do not automatically own or reset this table,
and a rejected observation does not roll back a session already advanced.

### Stock-locate directory

ITCH order messages identify securities using a compact stock-locate value.
The Stock Directory message (`R`) associates that value with a symbol and
related metadata for the active feed context. Treat the locate as a
session/day-scoped feed key, not a durable instrument identifier. A host
registry should resolve a validated directory record to a canonical
`SymbolId` plus market identity and retain the directory generation used for
every emitted event.

Do not convert unknown directory data into a guessed symbol. Preserve
unrecognized raw fields where needed for forward compatibility, flag the
instrument unresolved, and prevent unsafe normalized publication until the
mapping is reviewed. Nasdaq's 2026 `Z` IPO-flag addition demonstrates why a
consumer should not close an enum over values that may be extended by a future
notice.

### Reg SHO price-test observations

Route admitted `Y` events to `ItchRegShoTable::observe_message` using the feed's
application sequence. The table copies symbol/header/action evidence per
nonzero locate, interpreting ASCII `0`/`1`/`2` under pinned specification
section 4.2.3 and retaining other bytes as unknowns. Unseen locates remain
explicitly missing. This is separate from the directory threshold indicator.

Exact repeats are idempotent; stale/conflicting sequences, symbol changes,
and malformed typed fields preserve entries and count. Gaps may contain
unrelated messages and are not continuity evidence. Reset at day/session
boundaries and rebuild metadata after discontinuities as required by host
policy. Profiles do not automatically reset this table or roll back session
admission on observation failure. Combine freshness, directory agreement,
book recovery, and other controls before making permission decisions.

### System Event observations

`ItchSystemEventTracker` retains the latest admitted `S` observation under the
pinned specification's section 4.1. It requires locate zero, preserves unknown
event bytes, and validates sequence ordering without mutating accepted evidence
on error. Supply the application's feed sequence rather than a separate count
of System Event messages. Intervening non-System-Event messages may create gaps
between observations.

The observer permits late joins; it does not certify a full daily event history
or infer trading permissions. Start/end markers do not reset books, security
trading actions, or readiness. Explicitly reset the tracker when changing
session/recovery generations. In particular, the `C` application event is not
a MoldUDP64 end-of-session control packet or a SoupBinTCP transport close.

### Market-wide circuit-breaker observations

`ItchMwcbTracker` retains admitted `V` decline-level and `W` breach-status
messages under pinned specification section 4.2.5. Both require locate zero.
Raw prices retain eight implied decimal places; known breach codes are ASCII
digits and other bytes remain explicit unknowns. This observer does not derive
prices or infer whether trading is allowed.

Supply sequences from one admitted feed domain across both message kinds.
Each observation retains its own sequence/header. A later threshold update
does not clear a prior breach status or establish which thresholds applied to
it. Missing levels/status remain `None`. Reset both for an explicit new
generation, and coordinate freshness and metadata recovery with the host's
book and security-status publication policy. Existing profile control events
and displayed-order state remain separate.

### Displayed orders are not the whole market

The bounded ITCH table tracks the supported displayed order lifecycle by
order-reference number. It can validate and apply supported add, execution,
cancel, delete, and replace events and return copied before/after order
evidence. A host still needs to aggregate orders into price levels, define
crossed/locked-book handling, integrate trades and cross events, account for
unsupported message types, and map prices into its canonical fixed-point
units. Do not label this internal table a complete venue book unless the host
has independently established message coverage, market scope and recovery
correctness.

An order table capacity error, missing referenced order, invalid quantity
reduction, duplicate active order reference, invalid stock locate, or invalid
side is not a cosmetic warning. It means the host and profile may no longer
agree on current market state. Stop downstream book publication and recover.

## Time, Observability, and Evidence

Keep at least three time domains separate:

| Time | Meaning | Use |
| --- | --- | --- |
| Exchange timestamp | Timestamp encoded by an ITCH message where present | Exchange-event chronology, subject to the exact message semantics |
| Receive timestamp | Host timestamp captured at the socket boundary | Feed arrival and host-observed latency; pass explicitly to projection APIs |
| Monotonic clock | Local monotonic timer | Durations, queue age, request timeout, processing latency |

Do not derive host latency by subtracting timestamps from unrelated clock
domains without clock synchronization and a documented uncertainty model. Keep
wall-clock conversion out of the hot path where possible; capture a monotonic
timestamp alongside each packet and convert/report outside the critical
section.

Monitor and alert on:

- last datagram and last accepted message age per source path;
- MoldUDP64 session identifier, expected sequence, received range, duplicates,
  gaps, overlaps and end-of-session transitions;
- A/B path skew, one-path-only gaps, kernel/NIC drops, socket overflow, and
  re-request counts, range sizes, response latency and unavailable ranges;
- queue depth/bytes, oldest queued packet age, snapshot staging usage, and
  overflow count;
- unknown message types, invalid lengths, malformed packets, profile errors,
  order-table capacity, directory coverage and unresolved symbol count;
- active order count, configured capacity, processing time, publication lag,
  event throughput and p50/p95/p99/max latency;
- time from startup/recovery request to trusted `Live` readiness;
- current configuration/specification hashes and profile maturity.

Use a bounded metrics/logging side channel. Do not serialize every packet or
block on a network logger inside the receive loop. For incident reconstruction,
capture raw bytes only when permitted by the applicable market-data license;
otherwise retain sequence metadata, hashes, counters, and a deterministic
sanitized fixture. Redact credentials and endpoints from diagnostic bundles.

For local performance evidence, the `perf_harness` has a `nasdaq-itch` mode.
The harness measures deterministic synthetic protocol/profile work; it does
not exercise a Nasdaq network path, kernel multicast behavior, live symbol
distribution, entitlement, or venue-certified performance. Its optional
allocation mode counts Rust global-allocator requests in a separate replay
pass, not every platform allocation or the timed pass. See the [performance
runbook](performance.md) before comparing results.

## Failure Handling

| Failure | Immediate response | Restore readiness only after |
| --- | --- | --- |
| Datagram decode/length error | Reject the datagram and record source/session context | A trusted, continuous sequence/book state is established; repeated malformed input may require disabling the source |
| Session mismatch | Stop applying packets to that receiver | The configured session and host state are deliberately rotated or reinitialized |
| Sequence gap | Close readiness and retain the packet only within a bounded queue | Missing messages are verified and replayed, or a complete snapshot recovery finishes |
| Duplicate from redundant path | Do not apply it twice; update duplicate/path metrics | No readiness transition is needed if the primary accepted stream remains continuous |
| Re-request unavailable or expired | Stop incremental repair | A new trusted snapshot and continuous post-snapshot replay complete |
| Snapshot queue overflow | Discard the candidate snapshot and keep readiness closed | Recovery restarts from a new snapshot boundary |
| GLIMPSE end marker malformed or absent | Reject the candidate snapshot | A complete marker and matching live sequence handoff are verified |
| Unsupported/unknown ITCH application message | Apply only if the exact profile explicitly defines safe skip semantics; otherwise close readiness | Profile policy is reviewed against the current Nasdaq specification and tested |
| Directory lookup absent or stale | Suppress normalized symbol publication | Current-session directory and canonical mapping are validated |
| Order transition/capacity failure | Stop output; do not retry as a harmless packet decode failure | State is discarded/rebuilt from a trusted snapshot or explicitly validated boundary |
| End of session/day transition | Close readiness and rotate state | New-session identity, directory, sequence and book recovery are complete |
| Host/downstream backpressure | Apply declared bounded overload policy; never drop silently while claiming live state | Consumer catches up without a lost-event boundary, or the feed is recovered |

For all failures, retain enough non-secret context to answer: which product,
which session, which sequence, which source path, which profile/spec revision,
which readiness generation, and which recovery decision. A single “adapter
connected” boolean is insufficient for diagnosing a sequence-sensitive feed.

## Validation Procedure

Run deterministic local checks before deployment and after changing protocol
code, specification pins, compiler settings, or host integration:

```bash
cargo test -p of_adapters
cargo clippy -p of_adapters --all-targets --all-features -- -D warnings
cargo run --release -p perf_harness -- nasdaq-itch --events=200000 \
  --bundle=/tmp/nasdaq-itch-profile.json
cargo run --release -p perf_harness --features allocation-metrics -- \
  nasdaq-itch --events=200000 --allocations \
  --bundle=/tmp/nasdaq-itch-allocations.json
```

The allocation-metrics example is opt-in and private to the benchmark
executable. Review its documented caveats before treating counts as a
deployment guarantee. Keep licensed production captures out of ordinary CI;
use synthetic fixtures or approved, sanitized test data with recorded hashes.

Host-level tests should additionally cover:

1. partial and coalesced TCP reads for SoupBinTCP framing;
2. MoldUDP64 packets with multiple blocks and correct message-sequence range;
3. redundant A/B copies, reordered arrival, duplicate, overlap, gap and
   end-of-session behavior;
4. re-request success, partial response, timeout and retry exhaustion;
5. snapshot-to-live handoff at the `G` sequence boundary, including a gap that
   occurs while the snapshot is being assembled;
6. queue overflow and recovery restart without publishing a partial book;
7. new-day stock-locate reuse and unknown IPO flag preservation;
8. invalid order transition, table exhaustion and directory mismatch;
9. host restart at each readiness state, including recovery in progress;
10. latency and allocation measurements under burst load on the actual target
    hardware, with the compiler, CPU, kernel, affinity, fixture and configuration
    recorded.

Local profile tests are conformance evidence for the implemented subset. They
are not live-feed integration tests and do not replace testing with the
authorized Nasdaq test environment, production-like network topology, and
applicable venue/service procedures.

## Go-Live Review

Before enabling production consumers, obtain explicit answers for each item:

- Is the product and market scope exact, authorized, and still available?
- Were the current ITCH, delivery, GLIMPSE and network configuration artifacts
  reviewed and pinned by revision/hash?
- Are both redundant paths (where offered) observed and monitored, with a
  deterministic single sequence owner?
- Are UDP loss, re-request, session rotation, TCP reconnect, snapshot recovery,
  and queue overflow exercised in host integration tests?
- Is readiness fail-closed at startup, sequence gap, partial recovery,
  semantic application failure, and day/session change?
- Are directory generations, canonical instrument IDs, raw flag values,
  timestamps, and event provenance preserved?
- Are fixed table and queue capacities sized from production-like peak load,
  with measured resident memory and a tested overflow response?
- Are observability and operator procedures able to identify the affected
  product, path, session, sequence, recovery boundary and readiness generation?
- Are credentials and certificates handled through approved secret/TLS
  configuration without disabling peer validation or leaking values?
- Has the deployment completed all applicable Nasdaq access, test and
  certification requirements, and is the evidence retained by its owner?
- Is rollback defined so consumers can be disabled without presenting stale
  books as live?

An unanswered item means the system is not ready to claim a complete live
Nasdaq book. Keep the feed in test, shadow, or unavailable state until the
responsible owner records a validated answer.

## Official References

Use the official source document for the selected product and revisit live
configuration and notice pages before each deployment change:

- [Nasdaq TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification.pdf)
- [Nasdaq U.S. Equity feed IP addresses and configuration](https://www.nasdaqtrader.com/Trader.aspx?id=FeedMIPs)
- [MoldUDP64 Protocol Specification 1.00](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/moldudp64.pdf)
- [SoupBinTCP Protocol Specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/soupbintcp.pdf)
- [Nasdaq GLIMPSE 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQGlimpseSpecification_5.0.pdf)
- [Data Technical News 2026-1: IPO Flag value `Z`](https://www.nasdaqtrader.com/TraderNews.aspx?id=DTN2026-1)
- [Equity Trader Alert 2026-26: effective date for enhanced non-IPO new-issue functionality](https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-26)
- [Data Technical News 2026-14: depth-product lifecycle announcement](https://www.nasdaqtrader.com/TraderNews.aspx?id=DTN2026-14)

For Orderflow's exact types, error behavior, borrowed-buffer lifetimes and
current omissions, see the [adapter API reference](../handbook/05b-of-adapters-reference.md)
and the [generated `of_adapters` crate reference](../reference/crates/of_adapters.md).
