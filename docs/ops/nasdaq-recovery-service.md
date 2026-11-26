# Nasdaq live and recovery service

`ItchRecoveryService` owns the explicitly configured combination of one
MoldUDP64 1.00 live channel, its UDP retransmission peer, and a SoupBinTCP 3.0
GLIMPSE connection carrying the supported ITCH 5.0 displayed-order snapshot.
Enable `nasdaq_itch`; add `transport-tls` to use verified GLIMPSE TLS.

## Configuration and ownership

Construct `ItchServiceLimits` with a power-of-two displayed-order capacity and
independent retained-message and payload-byte caps. `set_timing` controls work
per lane per poll, the whole recovery timeout, connection-attempt timeout, and
retry spacing. `set_attempts` caps transmitted UDP requests and GLIMPSE attempts.
Zero/invalid budgets are rejected before settings change. Defaults are 32 work
units per lane, ten seconds per recovery, two seconds per GLIMPSE attempt,
100 ms retry spacing, three UDP requests, and three GLIMPSE attempts.

`ItchServiceConfig` requires separate live/recovery `DatagramConfig` values,
the exact authorized UDP source/peer addresses, and an `ItchGlimpseEndpoint`.
The endpoint validates a ten-byte explicit session, login fields, resolved
address, and optional `TransportTlsConfig`. The same session must appear in
MoldUDP64 packets and GLIMPSE login acceptance. No DNS, source auto-discovery,
implicit session rollover, certificate-verification bypass, or plaintext TLS
fallback exists. Address/session matching is not cryptographic authentication;
authorize the deployment network and service endpoints independently.

Connect allocates bounded storage and binds both UDP sockets. Failed binding
releases candidate sockets and multicast memberships. The returned service is
not live: its first polls open GLIMPSE and retain incoming live messages.
`live_address()` and `recovery_address()` expose OS-selected ports when binding
port zero in local deployments or tests.

## Drive the lifecycle

Call `poll()` regularly, including while idle. It bounds each live UDP,
retransmission UDP, and GLIMPSE frame lane independently so one busy lane cannot
prevent another from making progress. A synchronous connect/TLS attempt may
block until its configured attempt deadline. OS connection establishment cannot
be preempted; cancellation is checked after its bounded completion. There are
no background threads or hidden retry loops.

Bootstrap validates SoupBinTCP login identity, assembles complete GLIMPSE order
payloads, and seals the snapshot at its terminal `G` application boundary.
Live payloads arriving during this process remain in preallocated storage.
Retained messages have sorted sequence descriptors over append-only payload
bytes. An exact retained duplicate is idempotent. A conflicting retained copy,
malformed packet, or whole-packet capacity violation fails closed. Packet
validation and budgeting finish before any payload in that packet is retained.

A later live gap first uses the last accepted book as a retransmission anchor.
Requests carry the explicit session and first missing sequence; each range is
bounded to at most 65,534 messages. Only configured-peer data within a currently
requested range is admitted on the recovery socket. Unsolicited replies do not
advance live watermarks. Live heartbeats also advertise missing sequence ranges,
so detecting a gap does not require a later data message.

Missing responses are retried at the configured spacing. Exhausting the UDP
request budget falls back to a fresh GLIMPSE snapshot. GLIMPSE disconnects,
truncated EOFs, and attempt expiry close that connection and retry under the
same original recovery deadline. A new attempt never extends the generation
budget. Idle polls enforce both deadlines and request scheduling. A mismatched
session, exhausted snapshot sequence, or snapshot older than the accepted anchor
never grants readiness.

Snapshot and complete retained replay stage in private fixed-capacity order
state. Only a validated complete candidate swaps into the accepted owner. Late
book/sequence failures preserve the previously accepted book; no successful
replay prefix is exposed through `book()`. Consumed socket bytes and valid
packets retained earlier in a failing poll are diagnostic I/O effects, not
rollback guarantees. Errors revoke readiness and release all owned sockets.

## Cancellation, restart, and readiness

The shared `TransportCancellation` immediately suppresses `book()` access when
cancelled. The next poll returns cancellation and releases sockets. Explicit
`close()` also releases transports and revokes readiness. Terminal errors require
an explicit `restart()` with a fresh cancellation token or a new service.

Restart closes old sockets before rebinding fixed local ports. Bind failure
leaves the service closed; it cannot silently restore the old network session.
Successful restart creates a new monotonic generation, discards old payload and
framing storage contents, and requires GLIMPSE again. It preserves the prior
accepted minimum anchor and observed high-water mark for the same configured
session. The fresh snapshot must cover those boundaries, or retransmission must
bridge them, before readiness reopens. A different session requires a new
explicit configuration/service rather than treating a sequence reset as valid.

`book()` returns a borrowed accepted displayed-order book only while continuity
is live and cancellation has not been requested. `status()` reports the
application sequence, known target, retained occupancy, and current request and
connection-attempt counts. It does not imply directory/admin metadata readiness,
canonical runtime symbols, trade aggressor classification, or permission to
trade. Those remain N13/N15/R17 contracts. The legacy adapter factory and wire
profile APIs are unchanged.

## Memory and verification

Memory includes three order tables, one snapshot-order list, two capture queues,
one unique-message queue, bounded UDP receive scratch, and GLIMPSE framing/read
buffers. Limits apply per owner/queue; total process and kernel socket memory
are separate. Connection attempts allocate bounded scratch. Payload admission
and replay do not grow their preallocated storage. Retention is not an eviction
cache: overflow closes readiness and preserves accepted state for diagnosis.

The native [service journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_recovery_service.rs)
use real local TCP/UDP/TLS endpoints for bootstrap, request bytes, reordered
responses, GLIMPSE fallback/retry, fragmentation/truncation, heartbeat gaps,
source/session filtering, late failures, overload, fixed deadlines, cancellation,
socket release, explicit restart, and TLS hostname verification. Independent
pending-buffer tests cover ordering, duplicates/conflicts, packet-wide rollback,
and bounded range arithmetic. Atomic snapshot/replay tests cover late failure
rollback and scratch reuse. External venue access and live certification are
separate E08/X01/X02 evidence.

The [canonical runtime bridge](nasdaq-canonical-bridge.md) now implements N15
through a private prepublication observer. The default service-only API retains
its existing book-continuity contract. Canonical conversion can reject a staged
candidate before the owned service publishes it; no extra public callback or
transport ownership API is required.
