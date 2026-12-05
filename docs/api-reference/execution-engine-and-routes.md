# Execution Engine and Routes

[`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16)
coordinates one [`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239),
one pre-trade [`RiskCheck`](execution-risk-contracts.md), one
[`ExecutionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L400),
and a fixed route set. It is a synchronous host component: the caller drives
polling, persistence choice, readiness scope registration, and shutdown.

Fallible engine contracts use [`ExecutionResult<T>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L15),
the result alias whose error is [`ExecutionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L19).
[`AllowAllRiskGate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L344)
is a pass-through risk hook that allows all new, amend, and cancel checks. Use
it only when route-level limits and host controls are intentionally the entire
risk policy; it is not a production risk service.

## Configure routes and capabilities

Each [`RouteConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L307)
identifies [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L309),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L311),
and [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L313),
with an [`enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L315)
flag and route-scoped [`risk_limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L317).
The lookup identity is [`RouteKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L322),
created by [`RouteKey::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L333).
Route matching requires all three key components to match.

For host-side work partitioning,
[`ShardKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L16)
copies the [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L18),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L20), and
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L22) identity from a
route. [`ShardRouter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L37)
uses [`shard_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L39)
and [`shard_for`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L49) to
produce a stable index for that key; a zero shard count returns index zero.
This is deterministic queue partitioning, not venue selection or order
admission. [`OrderThrottle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L77)
is a local token bucket created by
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L86). Its
[`allow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L96) method uses the
caller-provided monotonic nanosecond timestamp, and [`tokens`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L106)
reports current capacity; the host must decide what to do when admission is
denied.

Convenience factories can implement
[`ExecutionAdapterFactory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L183)
using [`ProviderAdapterContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L173),
which supplies adapter [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L175),
[`routes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L177), and
[`lifecycle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L179).
[`ProviderAdapterSdk`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L198)
provides [`simulated_capabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L201)
for adapter tests and [`validate_routes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L210)
to reject empty route sets. These helpers do not create a transport, establish
credentials, or certify a venue adapter.

The adapter reports [`ExecutionCapabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L155):
[`latency_class`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L157),
[`market`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L159),
[`limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L161),
[`stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L163),
[`stop_limit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L165),
the five [`tif_*`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L167)
flags through [`tif_gtd`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L175),
[`amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L177), and
[`native_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L179).
[`supports_order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L202)
and [`supports_tif`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L212)
map a requested enum to those flags. Capabilities are declarations by the
adapter and must reflect tested venue behavior; they are not runtime proofs.
The non-exhaustive [`LatencyClass`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L140)
classifies adapters as [`NativeFix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L142),
[`NativeBinary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L144),
[`StreamingWebSocket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L146),
[`RestConvenience`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L148),
or [`Simulated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L150).
It is descriptive metadata and makes no latency guarantee.

Queue-level correlation uses [`RequestId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L23),
a fixed-capacity ASCII identifier created by
[`RequestId::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L31)
and read with [`as_str`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L36).
[`CommandIdGenerator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L43)
allocates monotonic [`CommandId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L17)
values; initialize it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L49)
and obtain an id with [`next`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L56).
[`CommandCorrelation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L63)
combines [`command_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L65),
[`request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L67),
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L69),
and [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L71) in one
copyable command envelope built with
[`CommandCorrelation::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L76).
It preserves identity across queue and report
boundaries; it does not itself enforce deduplication.

An [`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239)
implements [`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L241),
[`submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L243),
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L246),
[`amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L252),
[`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L254),
[`recover_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L256),
[`capabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L258),
and [`health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L260).
Adapter operations append normalized events to a caller-owned
[`ExecutionEventBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L60).
Create that bounded buffer with
[`with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L67);
[`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L79)
returns `BufferFull` when its configured maximum is reached. Inspect it through
[`as_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L93),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L117),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L122),
and [`max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L127).
The default capacity is 64.

Adapters and supervisors can publish lifecycle events through
[`ExecutionEventFanout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L123).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L130) sets a bounded
per-subscriber queue; [`subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L141)
creates an [`ExecutionEventSubscriber`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L93).
[`publish`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L149) and
[`publish_buffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L166)
never wait for a slow consumer: full subscriber queues drop that delivery and
increment [`dropped_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L174);
disconnected subscribers are removed. Check active consumers with
[`subscriber_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L179).
Consumers choose blocking [`recv`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L103)
or non-blocking [`try_recv`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L110).

The lifecycle state machine is represented by
[`ExecutionAdapterState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L187):
[`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L190),
[`Connecting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L192),
[`LogonPending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L194),
[`Ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L196),
[`Recovering`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L198),
[`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L200), and
[`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L202). A
[`ExecutionLifecycleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L207)
contains [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L209),
monotonic [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L211),
[`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L213), and
optional [`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L215).
[`ExecutionLifecycle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L220)
starts disconnected; [`transition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L231)
increments the sequence and records the caller-supplied timestamp/error, while
[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_foundation.rs#L245) returns
a cloned value. The tracker records state only; it does not connect a transport
or prove venue logon.

## Start and submit

Construct with [`ExecutionEngine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L38),
then call [`start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L62).
`start` connects the adapter and only marks the engine started after successful
connection. Query [`started()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L69),
[`metrics()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L74),
and [`health()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L79).
The configured journal is available through
[`journal()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L88)
and [`journal_mut()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L97);
these accessors are for control-plane inspection/maintenance, not blocking I/O
on submission threads.

[`submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L267)
requires a started engine, validates the
[`OrderRequest`](execution-order-contracts.md), finds the exact route, acquires
configured order-readiness admission when present, applies operator controls,
then checks route limits and the configured risk checker. On a risk rejection,
it records a rejection event and appends it to the caller's output before
returning `RiskRejected`. On acceptance, it records the submit intent,
initializes local order state and attribution, calls the adapter, and applies
the adapter's events to engine state, journal, and output.

Successful local submission is not venue acknowledgement. If a journal record
succeeds but adapter submission or output event application then fails, side
effects and journal state can already exist. Treat adapter/journal failures as
reconciliation work; do not blindly retry a new client id. The in-memory
mutation and adapter may have advanced even though the method returned an
error.

## Cancel, amend, poll, and recover

[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L353)
checks the engine is started, the original order is known, the route exists,
and cancel risk passes; it records the request before adapter dispatch. It does
not require a readiness stamp in this method, so hosts must preserve the
ability to reduce exposure during a readiness interruption while applying
their own operator/venue policies.

[`amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L385)
checks positive quantity, known original order, route, readiness admission,
route capability and risk; it journals and records a pending replacement
price before dispatch. A failure after that boundary may leave an intent for
reconciliation. [`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L441)
drains adapter events and applies them to current order state and the output
buffer. [`recover_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L451)
asks the adapter for venue state and processes returned reports; the host still
decides the reconciliation policy and readiness transition.

Inspect one order with [`order_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L224),
all nonterminal orders with [`open_order_states`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L229),
and configured routes with [`routes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L262).
Compare local and venue snapshots using
[`reconcile_open_orders_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L238)
or [`evaluate_reconciliation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L247).
Replay journal records through
[`replay_journal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L257).

## Journal boundary

[`ExecutionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L400)
must implement [`record_command`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L402),
[`record_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L441),
and [`replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L443).
The additive [`record_submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L413),
[`record_cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L423),
and [`record_amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L433)
hooks default to the command-only contract, preserving existing implementors;
durable journals should override them to persist request payloads needed for
recovery. [`JournalRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L385)
contains [`Command`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L387)
or [`Event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L396)
records. [`InMemoryJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L448)
is suitable for tests and embedded use; it is not durable storage.
Command records classify work with
[`JournalCommandKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L374):
[`Submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L376),
[`Cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L378), or
[`Amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L380).

The simple [`FileExecutionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L16)
uses append-only text records; create it with
[`FileExecutionJournal::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L28)
and inspect its path with [`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L44).
Its optional sync-on-write mode syncs each appended line, but this format does
not provide the framed checksums and bounded recovery inspection of the binary
WAL journal.

For framed persistence, [`WalJournalConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L96)
is created by [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L103),
then [`with_sync_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L111)
selects a [`WalSyncPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/journal/execution_core_wal.rs#L21).
[`WalExecutionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L374)
opens validated existing bytes with [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L415)
or [`open_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L442), assigns
sequences, chains checksums, and exposes explicit [`sync`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L472),
[`integrity_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L490),
and [`replay_from`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L507)
operations. [`WalReplayResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L130)
summarizes replay progress; [`WalJournalMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L144)
reports write/sync counts and latency aggregates.

Use [`WalSegmentConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L210)
and [`SegmentedWalExecutionJournal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L610)
when rotation is required. Configure the root with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L219), sync behavior
with [`with_sync_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L229),
and rotation thresholds with
[`with_max_segment_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L235)
and [`with_max_segment_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L241).
Open it using [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L634)
or [`open_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L691); the
journal validates cross-segment sequence and checksum links before appending.
Its [`WalSegmentManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L319)
orders the public [`segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L321)
metadata and provides [`active_segment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L326),
[`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L331),
and [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L338)
queries. The journal also exposes [`sync`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L741),
[`integrity_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L800),
and [`replay_from`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L842).
Segmented storage is still local persistence; replication, backup, retention,
and checkpoint scheduling remain host responsibilities.

[`WalJournalMetrics::average_write_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L173)
and [`average_sync_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L182)
derive mean successful-operation latencies from the journal's cumulative totals.
[`SegmentedWalExecutionJournal::rotate_segment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L766)
seals and syncs a nonempty active segment before opening the next one; the seal
consumes a sequence and is skipped during normal replay. Rotation can fail if
sealing, manifest publication, or new-file creation fails, so inspect the
returned journal error and manifest before retrying.

[`ExecutionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L19)
distinguishes [`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L21),
[`BufferFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L23),
[`RouteNotFound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L25),
[`RiskRejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L27),
[`Core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L29),
[`Adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L31),
and [`Journal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L33)
failures. The
[`ExecutionRunbookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L509)
and [`ExecutionAuditBundleManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L568)
provide bounded host-oriented summaries. The manifest records route/order and
journal counts, metrics, whether submissions are enabled, and whether an
operator should inspect evidence. Obtain a timestamped value using
[`audit_bundle_manifest_at`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L190).
These summaries do not independently certify venue or system health.

## Deterministic simulated execution adapter

[`SimExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L17)
implements the execution adapter for local examples and tests without contacting
a venue. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L27)
starts disconnected, with a bounded event queue and deterministic generated IDs.
[`with_partial_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L43)
enables the adapter's predictable partial-fill path. Its
[`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L95),
[`submit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L101),
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L119), and
remaining [`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239)
operations support exercising the engine lifecycle. The adapter's generated
acknowledgements and fills are synthetic; they do not model venue queue priority,
latency, liquidity, rejection policy, or real fill guarantees. Do not use its
outcomes as evidence of provider behavior or production certification.

The convenience constructors [`simulated_engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L218)
and [`simulated_engine_with_routes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_sim.rs#L230)
build local engine configurations. For route-selection tests, the latter takes
explicit route configuration. Both remain simulation helpers rather than
production connection factories.

[`ExecutionEventBuffer::as_mut_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L98)
allows in-place event edits before the slice is consumed. Use
[`drain_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L107)
to move buffered events into another bounded buffer. It drains incrementally;
if the destination fills, the call returns `BufferFull` after earlier events
have moved, so this helper does not provide an all-or-nothing transfer. Check
destination capacity first when preserving the entire source batch is required.

[`ExecutionEngine::runbook_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L102)
returns a read-only operational summary of adapter health, route availability,
kill-switch counts, and journal state. It allocates a snapshot and does not
perform a recovery or operator action. For deterministic offline OMS behavior,
[`replay_simulated_oms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L143)
executes supplied [`ReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L126)
values against the default simulator and in-memory journal; it is a local
replay helper, not evidence of venue fills or production routing.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`WalJournalMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L144)

| Field | Meaning |
| --- | --- |
| [`records_written`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L146) | Number of WAL frames written successfully. |
| [`bytes_written`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L148) | Number of encoded WAL bytes written successfully. |
| [`sync_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L150) | Number of durable sync operations completed successfully. |
| [`manifest_writes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L154) | Number of manifest writes completed successfully. |
| [`write_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L156) | Number of WAL frame write failures. |
| [`sync_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L158) | Number of sync failures. |
| [`segment_rotations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L152) | Number of segment rotations completed successfully. |
| [`manifest_write_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L160) | Number of manifest write failures. |
| [`total_write_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L162) | Cumulative write latency in nanoseconds. |
| [`max_write_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L164) | Maximum observed write latency in nanoseconds. |
| [`total_sync_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L166) | Cumulative sync latency in nanoseconds. |
| [`max_sync_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L168) | Maximum observed sync latency in nanoseconds. |

### [`ExecutionCapabilities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L155)

| Field | Meaning |
| --- | --- |
| [`tif_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L167) | Day TIF is supported. |
| [`tif_gtc`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L169) | GTC TIF is supported. |
| [`tif_ioc`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L171) | IOC TIF is supported. |
| [`tif_fok`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L173) | FOK TIF is supported. |

### [`ExecutionRunbookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L509)

| Field | Meaning |
| --- | --- |
| [`started`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L511) | True when the engine has started its adapter. |
| [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L513) | True when the adapter reports connected. |
| [`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L515) | True when the adapter reports degraded. |
| [`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L517) | Latest adapter health sequence. |
| [`open_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L527) | Locally known non-terminal order count. |
| [`submitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L531) | Submitted orders accepted by the local engine. |
| [`cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L533) | Cancel commands accepted by the local engine. |
| [`amended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L535) | Amend commands accepted by the local engine. |
| [`events_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L537) | Execution events applied to state machines. |
| [`risk_rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L539) | Risk rejection count. |
| [`adapter_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L541) | Adapter error count. |
| [`recovered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L543) | Recovery event count. |
| [`operator_attention_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L555) | True when an operator should inspect the route or adapter state. |
| [`route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L519) | Configured route count. |
| [`enabled_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L521) | Enabled route count. |
| [`disabled_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L523) | Disabled route count. |
| [`kill_switch_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L525) | Enabled route count with route-level kill switch active. |
| [`terminal_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L529) | Locally known terminal order count. |
| [`submissions_paused`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L545) | True when an operator has paused all new submissions. |
| [`draining_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L547) | Number of configured routes currently draining. |
| [`degraded_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L549) | Number of configured routes marked degraded by operator control. |
| [`available_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L551) | Enabled routes currently eligible for new submissions. |
| [`new_submissions_blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L553) | True when new submissions are blocked for all configured routes. |

### [`ExecutionAuditBundleManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L568)

| Field | Meaning |
| --- | --- |
| [`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L570) | Manifest schema version. |
| [`runbook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L574) | Operator runbook snapshot captured with the manifest. |
| [`open_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L580) | Locally known non-terminal order count. |
| [`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L590) | Execution metrics captured with the manifest. |
| [`submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L592) | True when the engine can accept at least one new-order route. |
| [`operator_attention_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L594) | True when an operator should inspect the bundle before resuming flow. |
| [`generated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L572) | Manifest creation timestamp in Unix nanoseconds. |
| [`route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L576) | Configured route count. |
| [`enabled_route_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L578) | Enabled route count. |
| [`terminal_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L582) | Locally known terminal order count. |
| [`journal_record_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L584) | Journal records visible through the configured journal. |
| [`journal_command_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L586) | Journal command records visible through the configured journal. |
| [`journal_event_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L588) | Journal execution-event records visible through the configured journal. |

### [`ReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L126)

| Field | Meaning |
| --- | --- |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L128) | Decision timestamp. |
| [`command`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L130) | Command to execute. |

### [`ReplayResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L135)

| Field | Meaning |
| --- | --- |
| [`reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L137) | Command reports in replay order. |
| [`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_routing.rs#L139) | Final execution metrics. |

### [`WalReplayResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L130)

| Field | Meaning |
| --- | --- |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L132) | Number of records replayed into the output vector. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L134) | Number of encoded bytes consumed by replay. |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L136) | First replayed sequence. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L138) | Last replayed sequence. |

### [`WalSegmentMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L270)

| Field | Meaning |
| --- | --- |
| [`segment_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L272) | Segment identifier. |
| [`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L274) | Segment file path. |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L276) | First WAL sequence observed in the segment. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L278) | Last WAL sequence observed in the segment. |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L280) | Number of WAL frames in the segment. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L282) | Number of encoded bytes in the segment. |
| [`sealed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L284) | True when the segment ends with a segment-seal marker. |
| [`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L286) | Segment creation timestamp in nanoseconds. |
| [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L288) | Last metadata update timestamp in nanoseconds. |

### [`WalSegmentIntegrityReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L349)

| Field | Meaning |
| --- | --- |
| [`segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L351) | Number of segment files inspected. |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L353) | Number of valid WAL frames decoded. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L355) | Number of encoded bytes consumed. |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L357) | First decoded WAL sequence. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L359) | Last decoded WAL sequence. |
| [`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L361) | Number of checksum-link failures. |
| [`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L363) | Number of sequence gaps or regressions. |
| [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_journal.rs#L365) | True when all inspected segments decoded cleanly. |

### [`ExecutionHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L225)

| Field | Meaning |
| --- | --- |
| [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L227) | True when transport/session is connected. |
| [`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L229) | True when transport/session is degraded. |
| [`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L231) | Monotonic health sequence. |
| [`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L233) | Last error text. |
| [`protocol_info`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L235) | Protocol/session diagnostics. |

### [`RouteKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L322)

| Field | Meaning |
| --- | --- |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L324) | Route id. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L326) | Trading account. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L328) | Venue-native execution symbol. |

### [`ExecutionMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L489)

| Field | Meaning |
| --- | --- |
| [`submitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L491) | Submitted orders accepted by local engine. |
| [`cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L493) | Cancel commands accepted by local engine. |
| [`amended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L495) | Amend commands accepted by local engine. |
| [`events_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L497) | Events applied to state machines. |
| [`risk_rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L499) | Risk rejections. |
| [`adapter_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L501) | Adapter errors. |
| [`recovered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L503) | Recovery events applied. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`JournalRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L385)

| Variant field | Meaning |
| --- | --- |
| [`Command.kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L389) | Command kind. |
| [`Command.client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L391) | Client order id. |
| [`Command.ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L393) | Nanosecond timestamp. |

## See also

- [Execution order contracts](execution-order-contracts.md) — requests,
  reports, and state transitions.
- [Execution risk contracts](execution-risk-contracts.md) — route limits and
  injected account/position context.
- [Concurrent execution commands](concurrent-execution.md) — bounded command
  worker and report channel.
- [Execution algorithms](execution-algorithms.md) — planners create child
  requests; the host submits them through this engine.
