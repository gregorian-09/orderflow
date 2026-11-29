# CME MDP 3.0 Channel 310 Operations

This runbook describes how to evaluate and operate the repository's narrow
CME MDP 3.0 channel-310 MBP profile. It is a deployment guide for an adapter
host, not a turnkey CME feed handler, a connectivity guarantee, or a venue
certification record.

The code currently provides bounded packet and SBE views, Feed A/B packet
sequencing, a pinned channel profile, instrument sequence tracking, a bounded
MBP book, a per-instrument snapshot/replay readiness state machine, and an
optional bounded packet-retention/multi-instrument replay owner. It also closes
all registered books on a decoded channel reset and requires a newer complete
baseline before reopening. It does not open sockets, join multicast, load CME
configuration artifacts, or request provider recovery. See the [adapter API
reference](../handbook/05b-of-adapters-reference.md)
for type-level contracts and this page for the operational composition.

## Support Boundary

| Area | Repository behavior | Host or operator responsibility |
| --- | --- | --- |
| Profile identity | Channel 310, core SBE schema ID 1, schema version 13, little-endian encoding | Confirm the current environment's exact CME schema and channel configuration before deployment |
| Book messages | Validates supported channel-profile headers and bounded MBP data | Decode the exact deployed templates and map every required field using current CME artifacts |
| Feed A/B sequencing | Allocation-free channel admission, duplicate suppression, and fail-closed gap detection | Receive both feeds, provide source identity, monitor network loss, and select recovery |
| Instrument sequence | Tracks per-instrument `RptSeq` within fixed capacity | Configure capacity, instrument mapping, lifecycle, and recovery for every active instrument |
| MBP state | Bounded price-level book with atomic validation and snapshot/replay state | Acquire valid snapshots, select registered instrument scope and prove replay boundaries |
| Owned retention | Preallocated raw packets with A/B provenance, bounded backfill and atomic multi-instrument snapshot/replay | Select budgets, trusted baseline, exact-profile decoder, snapshots and recovery service; publish only after aggregate acceptance |
| Channel reset | Schema-13 template 4 closes all books for an affected application and starts a fail-closed generation handoff | Obtain current CME recovery data, preserve daily statistics per current guidance, and supply a complete baseline beyond the reset packet |
| Certification | Local deterministic conformance and benchmark evidence | Complete applicable CME testing and retain the provider-issued evidence |

The profile is `Experimental`. Passing local tests or the performance harness
does not change that maturity and does not establish that a host is permitted,
entitled, connected, or certified to consume CME data.

### Profile compatibility gate

`CmeMdpChannel310BookProfile` is deliberately pinned to channel 310, schema ID
1, and schema version 13. It recognizes the documented MBP template 46
boundary; template 47 is MBO-only and is not an MBP decode path. The caller
supplies the minimum fixed root block length from the exact `templates.xml`
used for that environment. The validator accepts an appended root block only
when the schema identity remains supported and the message contains the full
declared block.

Do not change the minimum block length to make an unknown schema appear
compatible. If CME's current artifacts identify another channel, schema
version, template, or incompatible root layout, keep the profile disabled and
add an explicit, tested profile update. Unknown wire layouts must fail closed.

### Channel reset workflow

`CmeMdpBufferedRecovery::on_channel_reset_packet` accepts one canonical datagram
containing core schema 1, version 13, template 4. The decoder validates the root
and bounded repeating-group layout; the owner uses the borrowed `ApplID` list
to select its configured application. A matching reset closes aggregate
readiness, empties every registered MBP book, discards retained packets from the
old epoch, and records the reset packet sequence. A reset for another
application advances normal channel sequencing without changing these books.
Duplicate reset packets are ignored. The SBE schema encodes the update action
and empty-book entry type as constants, so each group entry carries only
`ApplID`.

The host obtains and validates current CME recovery data, then supplies fresh
sessions through `reset_from_live`. The owner requires a newer generation, a
channel boundary strictly beyond the reset packet, and exactly the same
registered instrument set. Validation failure leaves the empty books and closed
gate in place. `on_packet_with` ignores packets at or before the reset boundary
and retains later packets for the selected bounded recovery path. Daily
statistics are not owned by this MBP state and are not cleared here. CME's
[reset procedure](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457326922/MDP+3.0+-+Channel+Reset)
requires affected book state to be emptied and recovered before normal
publication. CME's [August 2026 notice](https://www.cmegroup.com/notices/electronic-trading/2026/08/20260810.html)
also says to retain the last received daily statistics during this recovery.
The host owns connectivity, recovery-service choice, and validation of actual
venue data; local tests use synthetic wire messages and do not provide CME
certification evidence.

## Before Connecting

### Obtain authoritative environment artifacts

The SBE group APIs support an explicit `SbeGroupCountWidth` (`U8` or `U16`)
for a two-field dimension composite with a `uint16` block length. This follows
the [FIX SBE standard's group-count encodings](https://www.fixtrading.org/wp-content/uploads/download-manager-files/Simple_Binary_Encoding_V1.0_with_Errata_November_2020.pdf).
`CmeMdpMbpIncremental::decode_with_count_width` accepts this selection alongside
the exact root/entry layout. The legacy `decode` retains its `U16` contract.
Neither method infers the deployed dimension type, validates an artifact hash,
or validates following MBO group bytes. A deployment must bind those separately.
Local count-width fixtures are synthetic, not captured CME conformance evidence.

### Group complete match events before publication

`CmeMdpMatchEventPublisher` owns multi-instrument event candidates separately
from the published baseline. The owner checks canonical framing and schema
identity/version 1/13. Configure one `CmeMdpMatchEventTemplate` per supported
template using the exact artifact's minimum root and MatchEventIndicator offset.
Mark only validated administrative messages outside events; reject unsupported
reset/recovery semantics. Unknown templates close readiness rather than being
skipped. A complete statically dispatched semantic decoder must validate all
fields, rows, nested/following groups and tails before returning success.

CME defines bit 2 as the last customer quote message and bit 7 as the end of
the whole event in its [MBP/MBOFD message specification](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457227795).
The owner therefore publishes only on bit 7. The
[CME decoding example](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457638169)
also documents a one-byte group count, but its illustrated schema is version 9;
it must not be substituted for the required deployment version-13 artifact.

Call `on_packet_with` with the Feed A/B identity, datagram and monotonic receive
time. Route each tracked row through the supplied checked application. Consume
all `completed_event` snapshots before the next owner call. Multiple complete
events retain separate snapshots in event order; an open next event stays private.
Any later packet error revokes all completed prefixes of that packet. Failed
rows cannot be hidden by swallowing their errors in the decoder. A callback must
not publish or mutate external state because those effects cannot be rolled back.

Set finite input/event/output budgets and call `check_deadline` during idle
periods. The original event deadline is not extended by duplicate/heartbeat
traffic. Errors, callback panics and external `invalidate` close the gate while
preserving the published books. Reopen only through a strictly newer generation
and trusted complete-event baseline covering every decoded UDP packet header,
even when its embedded message was malformed. The baseline must represent every
message in its anchor packet, with no unfinished suffix. A completed event in
the middle of a packet is not a restart baseline; a known open anchor is rejected.
Weekly/reset sequence changes
require the separate reset/recovery workflow; older redundant packets cannot
establish a new session. Only the latest duplicate's bytes are compared.

The current workflow fixture uses explicit synthetic offsets and marker IDs;
it proves local publication/failure guarantees, not deployment schema identity,
production support for all channel templates, or certification. M12's exact-
schema semantic decoder is installed alongside M11/M14. M11 and M12 are counted
Complete for the implementation objective under the explicit blocked-fixture
exception; their independent schema-13 wire evidence remains unavailable and
unverified. No CME certification claim follows from this package closure.

For each CME environment in use, obtain the current MDP development and
connectivity materials through the authorized CME Client Systems resources.
The current [Configuration and Connectivity Details](https://www.cmegroup.com/solutions/market-access/globex/globex-resources.html)
page is CME's entry point for network configuration; CME notices direct clients
to the updated MDP `config.xml` when channel connectivity changes. Do not copy
multicast addresses, ports, source ranges, channel assignments, recovery
endpoints, or packet-rate assumptions from old examples or this repository.

Record and review, without credentials or private key material:

- environment name and retrieval date;
- CME channel and market-data group assigned to each instrument;
- schema/template artifact version and cryptographic hashes;
- `config.xml` revision and cryptographic hash;
- multicast Feed A and Feed B destinations, source filters, and ports from that
  exact artifact;
- applicable market-recovery and TCP-replay service configuration;
- client system, CME entity, test/certification status, and owner;
- any relevant CME notices and effective dates.

Treat this record as deployment input. Revalidate it when CME publishes a
channel, network, schema, product, recovery, or reset notice. The current CME
connectivity page is updated over time, so the artifact retrieved for a
particular environment, not a copied address in source code, is authoritative.

### Network and process readiness

Before starting the market-data state machine, verify the deployment-specific
items below with the network and operations teams:

1. Both Feed A and Feed B are reachable from the intended interfaces and
   allowed by the actual firewall and routing policy.
2. Multicast membership, interface selection, source filtering, MTU, socket
   receive capacity, and NIC settings match current CME configuration.
3. Kernel or NIC receive-drop counters are available to monitoring. A healthy
   application sequence counter cannot explain a packet that the host never
   delivered to user space.
4. The process has a bounded receive path and a bounded recovery-pending queue.
   Define the overflow behavior before launch: overflow invalidates readiness
   and triggers a fresh recovery; it must never silently discard data while
   continuing to publish a book as current.
5. The process has adequate memory for the configured active instruments,
   fixed-capacity book depth, receive buffers, and recovery queue at peak load.
6. Host clocks, timezone, and timestamp interpretation are monitored. CME
   gateway timestamps are UTC values; local wall-clock time is not a sequence
   boundary.
7. Secrets, CME credentials, private certificates, and environment files are
   held outside the repository and excluded from logs and benchmark bundles.

Do not treat successful socket creation or receipt of one datagram as proof
that the channel, instrument definition, schema, and book are all ready.

## Startup Procedure

### 1. Freeze the deployment inputs

Select the exact instrument set, channel, schema artifacts, book depth,
receive-buffer budgets, recovery strategy, and environment. Preserve their
hashes in the deployment record. Reject startup if the configured instrument
does not resolve to the expected `SecurityID`, channel, or security definition.

For a version-13 channel-310 profile, verify the schema ID, schema version,
template ID, and minimum block length before allowing a message to mutate
sequence or book state. Use the schema files supplied for the environment;
never infer minimum lengths from packet captures alone.

### 2. Create state with readiness closed

Construct one channel sequencer for the channel and one bounded instrument
sequence/book recovery owner per active `SecurityID`. Keep the channel
sequencer under one deterministic owner in the receive path where possible;
the profile types do not require Tokio, a mutex, or heap allocation to perform
sequence admission. If the host uses multiple receive threads, serialize the
channel admission decision before applying any packet messages.

The book consumer must start in a not-ready state. Loading a security
definition, seeing a first packet, or receiving a snapshot fragment alone does
not establish a complete live book.

### 3. Join both incremental feeds and arbitrate

Pass each datagram with its local Feed A or Feed B identity to
`CmeMdpChannelSequencer::admit_wire_bytes`. CME's client systems guidance describes
both redundant incremental feeds as inputs to arbitration. The channel packet
sequence is shared across the redundant paths.

| Admission result | Required action |
| --- | --- |
| `First` | Establish the first observed packet boundary and process only after the profile and initialization policy permit it |
| `Applied` | Decode the admitted packet's borrowed messages in packet order |
| `Duplicate` | Discard the packet without applying any contained message twice |
| `Gap` | Immediately close readiness for every book whose state could be affected by that channel packet; stop applying subsequent incrementals and start the selected recovery procedure |
| `AwaitingRecovery` | Discard or retain only under the host's documented bounded recovery policy; do not apply to live state |
| Decode/profile error | Record the failure and keep the affected state unavailable until the cause is resolved and a trusted boundary is restored |

A datagram may contain messages for more than one instrument. A channel packet
gap therefore does not identify a single damaged instrument. Unless the host
can prove a narrower impact from the exact protocol state, fail closed for all
books on channel 310 and rebuild/reconcile them together.

### 4. Validate before applying

For every admitted packet:

1. Iterate canonical `wire_messages()` without copying the packet buffer. CME
   `MsgSize` includes its own two bytes. Legacy `messages()` preserves the older
   generic-prefix convention and must not be substituted for the canonical API.
2. Validate the header against the pinned profile and the minimum root block
   length from the exact schema artifact.
3. Reject unknown or unsupported template layouts; do not skip an unknown
   template and then claim book readiness.
4. Resolve the message's `SecurityID` through the active, current instrument
   definition state.
5. Validate instrument `RptSeq` independently of the channel packet sequence.
6. Apply an MBP update only if its sequence and book mutation both validate.
   `CmeMdpMbpRecoverySession` makes the candidate book mutation and recovery
   transition atomic for one instrument.
7. Publish readiness only after the recovery state reaches `Live` and all
   channel-level and instrument-level barriers are satisfied.

Channel packet sequence and instrument `RptSeq` are separate sequence domains.
A contiguous channel does not prove that each instrument's updates are
contiguous, and a valid instrument sequence does not repair a missing channel
packet containing another instrument's update.

## Gap Recovery

CME distinguishes small packet replay from state recovery. Its current client
systems documentation describes TCP historical replay as a small-scale
recovery service, limited to a 24-hour history and at most 2,000 packets per
request, and says it is not a performance-based recovery option. The same
documentation recommends market recovery with natural refresh for MBP UDP-only
systems and says clients must certify market-recovery functionality. These
limits and recommendations can change; confirm the current CME service
documentation and your entitlement before selecting a procedure.

The repository does not send a TCP replay request, subscribe to market
recovery or implement CME's natural-refresh protocol. The host supplies those
services. `CmeMdpRecoverySnapshotMessage::decode` accepts the pinned
channel-310 core schema-1/version-13/template-52 snapshot and exposes tag 369,
tag 48, tag 83, tag 60, tag 911 and borrowed group entries. The decoder follows
CME's [full recovery template](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457736274/MDP+3.0+-+Market+Data+Snapshot+-+Full+Recovery).
`copy_book_levels` validates bid/offer row fields, contiguous levels, price
order and both caller capacities before writing either output buffer; other
statistics remain available in the entry iterator. Pass the result to
`CmeMdpBufferedRecovery::prepare_wire_snapshot`, then commit the complete set
through `recover_with_snapshots`. That owner retains packets and atomically
publishes only after every registered instrument and packet boundary validates.

The host checks a fixed `RecoveryDeadline` while its selected service is active.
If an attempt expires or reconnects, keep readiness closed and install a trusted
new generation with `reset_from_live`; do not reuse snapshots or packet bytes
from the old attempt. Endpoint selection, socket lifetime, retry scheduling and
provider credentials remain host-owned. CME recommends using the Market
Recovery feed for recovery only and stopping its consumption after required
state is acquired; see the [MBP/MBOFD recovery procedure](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457672425/MDP+3.0+-+MBP+and+MBOFD+Market+Recovery).

### Bounded owned packet recovery

Construct the owner for one channel/generation with trusted live MBP sessions
and positive packet/count/byte/instrument budgets. Feed canonical datagrams and
an exact-profile decoder to `on_packet_with`. The decoder must process every
applicable row through the candidate transaction; `contains_instrument` supports
explicit filtering to the configured book scope. Do not publish externally from
callbacks or assume exactly-once invocation.

A channel or instrument gap retains the whole offending packet and closes every
registered book. Capture preserves complete bytes, first/observed A/B evidence and
bounded sorted backfill. Exact copies merge source evidence. Conflicting copies,
including different gateway timestamps, or retention overflow close the generation
without dropping prior data. Failed generations need explicit trusted reset.

Prepare one owner/generation-bound snapshot per registered instrument, then call
`recover_with_snapshots`. Capture validation records independent channel and
instrument evidence, including the last instrument timestamp at each snapshot
boundary. Replay requires continuous packets above the minimum snapshot anchor
and contiguous newer instrument updates. Quiet instruments advance through channel
progress without fabricated rows. Only complete accepted replay publishes all
books/channel and releases storage. Errors and pending snapshots preserve all
retained bytes and prior published books for retry. External callback effects
cannot be rolled back. `reset_from_live` discards capture only after successful
validation of a newer generation and trusted baseline.

### Recovery sequence

1. On a channel gap, mark all potentially affected books unavailable and stop
   applying live incrementals to them.
2. Record the last proven channel packet sequence, the missing range, feed
   provenance, affected instruments, book/readiness states, receive-drop
   counters, and recovery queue occupancy.
3. Choose the recovery service using current CME guidance, gap size, elapsed
   time, available entitlements, and the deployment's certified behavior. Do
   not assume TCP replay is appropriate for a large or stale gap.
4. Retain arriving live datagrams only in the configured bounded queue while
   recovery proceeds. `CmeMdpChannelSequencer` deliberately returns no packet
   payload for `AwaitingRecovery`, so the host must route packets into this
   queue before submitting them to the sequencer, or defer sequencer admission
   until recovery is ready. The queue must own the datagram bytes; it must not
   keep references into a receive buffer that the socket loop will reuse. Keep
   the feed identity with each datagram so recovery replay preserves
   diagnostics and A/B duplicate arbitration. If the queue fills, invalidate
   the pending attempt and restart with a full state recovery; never drop an
   arbitrary prefix and continue.
5. For each instrument, validate the recovery snapshot identity and fields,
   including `SecurityID`, `LastMsgSeqNumProcessed`, `RptSeq`, and
   `TransactTime`, against the selected CME profile and recovery response.
6. Install the complete snapshot, replay the retained/recovered updates in the
   provider-defined order, and verify the packet and `RptSeq` boundaries.
7. Reconcile every instrument on the affected channel. A single instrument
   reaching `Ready` does not release the channel-wide readiness barrier.
8. Call `reset_after_recovery` on the channel sequencer only after the host has
   established the exact recovered packet boundary. Complete each instrument
   recovery only after its snapshot/replay boundary is proven.
9. Drain queued live packets in sequence order through the sequencer after
   installing the proven recovery boundary. Packets at or before the recovered
   boundary are stale/duplicates; packets after it must be contiguous. If
   another gap, invalid message, queue overflow, or boundary mismatch occurs,
   remain fail-closed and restart recovery.
10. Publish the books as live only when every required instrument and the
    shared channel sequencer agree on a continuous boundary.

For quiet instruments, `CmeMdpMbpRecoveryCoordinator::observe_channel_progress`
and the session facade record a packet boundary already admitted by the channel
owner without changing instrument `RptSeq`, event time, book or readiness.
Snapshot availability and replay completion use `last_channel_sequence`, while
same-packet time comparisons retain the actual instrument observation boundary.
Do not fabricate an incremental update merely to advance a quiet instrument.
New channel progress during replay requires completion through the newer boundary;
the method itself neither verifies transport continuity nor reopens readiness.

```mermaid
stateDiagram-v2
    [*] --> NotReady
    NotReady --> Live: schema/config validated and initial state proven
    Live --> ChannelGap: packet missing from both feeds
    Live --> InstrumentGap: RptSeq discontinuity
    Live --> ResetControl: CME channel-reset indication
    ChannelGap --> Recovering: close readiness and select CME recovery service
    InstrumentGap --> Recovering: close that instrument; widen scope if impact is unknown
    ResetControl --> Recovering: reset owner closes books; host obtains recovery data
    Recovering --> ReadyToReplay: complete snapshot boundary validated
    ReadyToReplay --> Live: replay/queue drained and all boundaries agree
    Recovering --> NotReady: overflow, schema mismatch, or unprovable boundary
    ReadyToReplay --> NotReady: new gap or failed validation
```

### Channel reset is a separate recovery boundary

A CME channel reset is not equivalent to an ordinary packet gap. CME's Channel
Reset guide describes an incremental-refresh control indication using
`MDEntryType=J` and `ApplID`; the guide explains that the channel's book state
must be synchronized through recovery. The repository decodes this indication
and its bounded reset owner closes publication and invalidates all registered
MBP books for the target application. The host still selects and runs the
current CME recovery service before supplying the validated replacement baseline.

The Channel Reset guide and later notices have differed on daily-statistic
handling as CME market recovery behavior evolves. CME's August 2026 notice says
that, for the described MBP/MBOFD recovery enhancement, clients should **not**
reset the last received daily statistics merely because a channel reset was
sent; daily statistics are available in the recovery feed for instruments
with working orders or trades during the current session. Follow the latest
notice, the affected-channel/timeline list, and current CME instructions for
the deployed environment rather than copying an older reset recipe.

An observed reset indication must use `on_channel_reset_packet`; route it through
ordinary incrementals only after a complete newer baseline has been accepted.
The adapter-level transition is covered locally, but provider certification and
production packet evidence remain external evidence requirements.

## Monitoring and Incident Response

The library exposes deterministic state boundaries; the host should export
operational measurements with labels for environment, channel, feed, and
instrument. These are host-side monitoring requirements, not metrics already
exported by `of_adapters`.

| Signal | Operational use |
| --- | --- |
| Last channel sequence and age of last packet, per feed | Detect silence, lag, and failover asymmetry |
| Packet gaps, duplicates, out-of-order arrivals, and winning feed | Distinguish ordinary A/B duplication from loss on both paths |
| NIC/kernel receive drops and socket queue utilization | Identify loss before application-level parsing |
| SBE header/template/schema errors | Detect stale schema artifacts or unexpected wire changes |
| `RptSeq` gaps and duplicate counts, per instrument | Detect instrument-level continuity loss independently of channel sequence |
| Book readiness state and age, per instrument | Prevent consumers from treating recovering/stale books as live |
| Recovery request range, duration, queue depth, and overflow count | Show whether the selected recovery can catch up within its memory budget |
| Snapshot boundary, replay-through sequence, and final channel sequence | Preserve evidence for readiness decisions and incident reconstruction |
| CPU utilization, process RSS, packet-processing latency percentiles | Correlate host saturation with packet loss and recovery instability |

Do not alert only on adapter connectivity. A connected socket can still feed a
book that is stale, sequence-gapped, schema-incompatible, or awaiting recovery.

### Response: packet gap or sequence stall

1. Remove affected books from strategy and downstream consumer eligibility.
2. Preserve the process logs, sequence counters, both feed health states,
   receive-drop counters, queue utilization, and deployment artifact hashes.
3. Determine whether the packet arrived on the other feed before starting an
   external recovery request. The sequencer's `Duplicate` outcome represents
   the expected redundant copy; `Gap` means the shared channel boundary is
   missing.
4. If the recovery queue can no longer hold the live stream, abandon incremental
   catch-up and perform a full state rebuild under the provider's current
   procedure.
5. Escalate repeated gaps, asymmetric feed loss, or recovery non-completion to
   network/provider operations. Do not clear recovery state to restore a green
   health indicator.

### Response: schema or template mismatch

1. Keep the profile and books unavailable; do not loosen validation in place.
2. Capture the non-secret configuration revision, CME schema/template hashes,
   channel, template ID, schema ID/version, and message length.
3. Check current CME notices and environment artifact downloads for an
   announced schema, channel, or template change.
4. Add or update an explicitly named profile with fixtures and conformance
   coverage, then qualify it before switching production configuration.

### Response: channel reset indication

1. Pass the reset datagram to `on_channel_reset_packet` for the configured owner.
2. Keep the aggregate gate closed; the owner empties MBP books and discards old
   epoch packet retention for a matching reset.
3. Preserve the last daily-statistic values and follow the newest applicable
   CME notice and Channel Reset guide; do not blindly zero statistics.
4. Rebuild/reconcile with the CME-prescribed service, validate all packet and
   instrument boundaries for every registered instrument, then call
   `reset_from_live` with a strictly newer generation and boundary beyond the
   reset packet.

## CME Certification and Evidence

The local suite tests repository invariants. It does not access CME's
certification environment, validate production multicast, prove entitlement,
or certify a client system. CME's [AutoCert+ MDP 3.0 guide](https://www.cmegroup.com/tools-information/webhelp/autocert-mdp3/Content/GettingStarted.html)
describes selecting the company profile, Futures & Options market, Market Data
purpose, test system, MDP 3.0 test suite, and product identifier; it then
requires the applicable interview, test cases, and post-certification steps.
Access and applicable test requirements are controlled by CME and the
customer's account.

Before making a certification or production-readiness claim, retain at least:

- exact application binary/source revision and build configuration;
- CME environment, channel, instrument set, and configuration/schema hashes;
- completed applicable AutoCert+ cases and provider-issued status;
- dual-feed arbitration, packet-loss, duplicate, and recovery results;
- channel-reset and daily-statistics recovery results where applicable;
- benchmark bundle plus separate host/network measurements on the deployment
  hardware;
- observed receive drops, latency distribution, peak queue utilization, and
  recovery time under representative load;
- explicit limitations, unresolved incidents, test date, and reviewer.

Repository evidence must continue to label this profile `Experimental` until
independent venue certification and production-observed evidence support a
higher maturity. A local pass is valuable engineering evidence, but it is not
substitutable for provider evidence.

## Local Validation

Run the repository checks from the project root:

```bash
cargo test -p of_adapters
cargo run --release -p perf_harness -- cme-profile --events=200000 \
  --bundle=/tmp/cme-channel310-profile.json
bash tools/check_docs.sh
```

The profile benchmark measures the borrowed packet-admission and SBE/profile
validation path. It excludes CME connectivity, NIC/kernel receive behavior,
market-data recovery, book updates, licensed data, and certification. Keep its
JSON bundle separate from the host/network evidence listed above.

## Official References

- [CME Configuration and Connectivity Details](https://www.cmegroup.com/solutions/market-access/globex/globex-resources.html) provides the current entry point to environment-specific network configuration.
- [CME MDP 3.0 Dissemination](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457222936/) describes feed A/B arbitration, market recovery, instrument definitions, and TCP replay.
- [CME MDP 3.0 Recovery Services](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457325847) describes available recovery service categories and recovery state expectations.
- [CME MDP 3.0 TCP Recovery](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457574209/MDP%2B3.0%2B-%2BTCP%2BRecovery) describes request flow and current documented small-recovery limits.
- [CME MDP 3.0 Channel Reset](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457326922/MDP%2B3.0%2B-%2BChannel%2BReset) describes reset control messages and recovery behavior; reconcile it with later notices.
- [CME Globex Notice, August 17, 2026](https://www.cmegroup.com/notices/electronic-trading/2026/08/20260817.html) describes the 2026 MBP/MBOFD recovery change to daily-statistic handling.
- [CME AutoCert+ MDP 3.0](https://www.cmegroup.com/tools-information/webhelp/autocert-mdp3/Content/GettingStarted.html) describes the certification test-suite workflow.
- [Orderflow adapter API reference](../handbook/05b-of-adapters-reference.md) documents packet admission, profile validation, instrument sequencing, MBP state, and recovery-session API contracts.
- [Orderflow performance harness](performance.md) explains what the local CME profile benchmark does and does not measure.
