# Nasdaq canonical runtime bridge

`ItchMarketDataAdapter<C>` implements the unchanged `MarketDataAdapter` trait
and owns `ItchRecoveryService`. Enable `of_adapters/nasdaq_itch` and pass the
adapter to the existing generic `Engine::new`. `of_runtime/nasdaq-itch` forwards
the adapter feature for runtime builds and the native composition journey.
The legacy provider enum, JSON factory configuration, and C/binding APIs are
unchanged. Verified optional GLIMPSE TLS remains `of_adapters/transport-tls`.

## Optional source-level consumer revocation

With `of_adapters/source-readiness`, call `configure_readiness_scopes` once with
the complete current subscription set and canonical instrument scopes sharing
one source. Validation/reservation failure preserves admission; successful
installation revokes all bound consumers. Subsequent unbound subscriptions are
rejected. Subscription changes revoke the affected instrument.

The first observed application-channel hole revokes every bound instrument
before reading further recovery input, requesting retransmission or invoking the
replay classifier. Even if later packets fill that hole in the same poll, old
consumer stamps remain invalid. Contiguous nonmetadata input preserves admission.
System, directory, trading-action, Reg SHO and MWCB messages revoke all bindings
before metadata publication. A complete source book cannot attest that the old
metadata or native analytics are still suitable for consumers.

Wire/service errors revoke before transport cleanup. Explicit close/reconnect,
drop and classifier panic unwind revoke admission as well. Classifier panics
still propagate; external classifier side effects cannot be rolled back.
Cancellation tokens remain cooperative and are observed on the next poll.
Revocation uses only existing atomic readiness operations, with no clock, user
callback or I/O. The binding helper is shared with Binance; no default feature,
transport callback API or permission-publication path is added. Source readiness
and replay never reopen consumer admission. The opt-in
[owned Nasdaq coordinator](nasdaq-runtime-recovery.md) composes these bindings
with native coverage, actual metadata and independent host permission.

## Optional accepted recovery evidence

Call `enable_recovery_evidence(payload_capacity)` once to reserve evidence for
1 through 65,536 accepted application messages per batch. This opt-in allocates
two fixed payload buffers and independent baseline quote buffers; default
adapters retain their previous quote/payload allocation behavior. Subsequent
subscriptions reserve the additional quote storage before activating new depth.
If capture is enabled after a source is already live, idle projection can publish
the accepted book without inventing trades or application messages.

`recovery_image(symbol)` returns an immutable `ItchRecoveryImage` only while the
service's accepted generation/channel boundary and canonical projection agree.
It contains exact batch provenance, complete subscribed quotes before replay,
complete quotes afterward, and the **batch-wide** canonical baseline prefix
length. After seeding the full baseline, skip that prefix before replaying the
remaining canonical events; it includes baseline rows for every subscription.
Empty images keep their real channel boundaries. Quote-image exchange timestamps
are zero because per-level times are unavailable; replay events retain actual
message times. These are complete channel anchors, including messages that caused
no quote change, rather than invented per-symbol counters.

`accepted_payloads()` exposes only the last atomically accepted message batch.
Each fixed-size `ItchAcceptedPayload` retains its original provider sequence,
first receipt timestamp, retransmission flag and exact supported payload bytes.
This includes metadata-only and unclassified trade messages that produced no
canonical event. Snapshot-only history before the baseline is not fabricated.
Feed retained payloads to `ItchMetadataState::admit_observed_payload` with their
original `received_ns()` and a separate monotonic host admission sample. Reordered
first receipts remain original freshness evidence; current replay time must not
replace them. Ready metadata exposes an exclusive required-evidence age deadline
for combination with independent host permission limits.
The pinned decoder's largest supported payload is 50 bytes. The payload bound
is independent of the normalized event bound; either can close a candidate.

`validates_recovery_image` checks actual adapter ownership and a nonwrapping
publication revision, not only copied session/generation numbers. New accepted
batches, subscription changes and closed/unready sources obsolete old images.
Keep exclusive adapter ownership through downstream validation/publication.
Failed source staging, payload overflow or a late invalid message preserves the
previous accepted payloads and quote projections and publishes no successful
prefix. Those previous payloads remain diagnostics after a source error; they
are not fresh readiness evidence. Revisions fail closed at exhaustion.

This evidence does not authenticate a pinned profile, infer aggressor policy,
establish metadata completeness or grant trading permission. The opt-in
[owned coordinator](nasdaq-runtime-recovery.md) combines accepted source payloads
with native/metadata owners and publishes fresh scoped consumer barriers.
Continuous replay and explicitly allowed
book-only history gaps must remain distinct recovery contracts.

## Identity, time, and integer units

Each `ItchSymbolMapping` explicitly binds a day-scoped nonzero locate and
right-padded eight-byte stock to a canonical `SymbolId`. Duplicate locates,
wire stocks, and canonical identities are rejected during configuration. Wire
stock bytes are checked whenever present and against snapshot/displayed-order
state. A conflicting directory or order cannot silently remap an instrument.
Unknown locates fail closed by default. `ItchUnmappedPolicy::Ignore` explicitly
excludes unconfigured instruments without weakening configured-stock checks.

`ItchNormalizationConfig` takes the UTC epoch nanoseconds corresponding to the
source session's midnight. The host resolves the session date and timezone;
this anchor need not equal UTC midnight. The wire offset does not contain that
calendar context. The adapter checks the offset's nominal day range and epoch
addition. It never treats a day-relative field as an epoch timestamp. See the
[Nasdaq TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf),
section 3, for the underlying integer price and day-relative timestamp fields.
No date inference, timezone database, wall-clock-to-session guessing, or implicit
session rollover is performed.

Price scales declare the core's desired decimal integer units relative to the
four-decimal wire price; quantity scales declare integer units relative to whole
shares. Conversion uses integer arithmetic, rejects inexact downscaling, and
rejects i64 overflow. Aggregated quantities use checked sums. No floating point,
rounding, truncation, or saturation can change accepted market values.

`poll_at(out, received_ns)` injects a host receipt epoch sample. Regressing
samples reject before transport consumption. The trait's `poll()` samples the
system epoch clock. Retained messages keep their first delivery timestamp and
live/retransmission provenance across reordering and exact duplicate replies.
Snapshot-baseline quotes use exchange time zero because GLIMPSE's accepted
book does not provide a per-level exchange timestamp. Later order mutations
use their checked source timestamp. Batch provenance identifies the accepted
session, generation, snapshot baseline, channel boundary, and publication time.

## Quotes and trade ordering

The normalizer builds a private price-level view of the snapshot baseline,
then processes each accepted order transition in original application order.
Orders at equal price aggregate; bids sort descending and asks ascending.
Requested depth limits visible ranks while deeper levels remain available for
promotion after cancellation, execution, deletion, or replacement. Changing
price at a rank replaces that rank; disappearing tail ranks emit explicit
zero-size deletes. Idle subscription/depth changes reproject the accepted book
without requiring new wire traffic. Unsubscribe clears previously visible ranks.

E/C executions first emit their quote changes, then any permitted trade at the
same application sequence. Subsequent messages do not change the book seen by
an earlier trade in the batch. Snapshot/replay publication and caller output
share a two-phase boundary: the service's baseline and tentative transitions
are observed privately, complete canonical validation/output reservation follows,
and only then do both owners publish. A late failure exposes no successful
prefix, preserves existing caller output contents, and leaves the accepted
service anchor and canonical diagnostics unchanged. Output capacity reservation
and consumed socket bytes are not rollback guarantees.

## Explicit classification and supported trade semantics

`TradePrint` requires a concrete core `Side`. Neither the P buy/sell indicator
nor an E/C resting-order side is automatically reinterpreted as that value.
The default `ItchNoAggressor` records printable observations without emitting
TradePrint. To enable trades, supply an `ItchTradeClassifier` that returns a
justified `ItchAggressorClassification`, including a nonzero application
provenance identifier. `None` declines publication. Classifier external effects
or interior mutation cannot be rolled back by library staging; deterministic,
read-only decisions are recommended.

Evidence/observations preserve E/C/P/Q kind, locate, match number, available
source order reference, P indicator or resting E/C side, cross-type code,
normalized price/quantity, sequence, exchange/receipt times, and retransmission
origin. Classifications preserve the supplied core Side unchanged. Core's
existing downstream Side conventions are also unchanged.

E uses the accepted resting-order price. C uses its explicit execution price;
non-printable C still updates quotes but does not invoke classification or emit
a trade. P and Q can emit only with explicit classification. The bridge does
not fabricate a cross side or silently saturate large cross quantities.
Broken trades fail closed: RawEvent has no trade-retraction contract. The host
must rebuild affected analytics rather than reconnect and pretend an already
counted broken execution has been reversed. Cross/printability provenance is
available through `trade_observations()` even though the legacy TradePrint
layout cannot carry those extra fields. Observations describe the last accepted
batch; consumers should use the batch session/generation/boundary to identify it.

A cold snapshot establishes a quote baseline, not historical trades. A later
snapshot that covers previously unrepresented sequences fails by default under
`ItchSnapshotTradePolicy::RejectGap`. `AllowBookRecovery` explicitly permits
quote recovery and reports `ItchTradeHistory::SnapshotGap`; no covered trades
are invented. Retransmission that bridges every missing message reports
continuous trade history. Readable provenance does not itself enforce signal
or execution permission; that separate contract remains R17.

## Bounds, failure, and verification

Configuration limits visible ranks, canonical events, and trade observations.
Aggregate scratch is bounded by the owned service's order capacity. Per-symbol
visible/staged rank storage reserves on subscription; later staging reuses it.
Core RawEvent/SymbolId ownership still requires owned symbol strings. Admission,
scaling, capacity, unsupported-correction, cancellation, or service errors close
readiness. The original error remains available on repeated failed polls.
Explicit reconnect uses a fresh service generation and cancellation token.
The prior accepted anchor still governs trade-history policy; a new connection
cannot silently reclassify a recovery gap as cold bootstrap.
A staged batch rejected by a late deadline/cancellation cannot reappear while
that new generation waits for GLIMPSE. Healthy repeated connect calls are
idempotent so an adapter can be connected before transfer to Engine.

The [adapter journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_runtime_bridge.rs)
exercise aggregate ranks, hidden promotion, execution/trade ordering, default
classification refusal, non-printable and cross handling, scaling/clock errors,
identity conflicts, two symbols, replay provenance, subscription projection,
trade-history policy, and cancellation after consumer staging. An independent
price-map model checks 120 generated lifecycles; numeric boundary/model tests
run under Miri. The [runtime composition journey](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/composition/nasdaq_composition.rs)
uses native TCP/UDP to verify materialized books, trade volume/delta, and signal
state through the unchanged Engine contract. Sanitizers cover native adapter
and runtime journeys. This is component integration evidence, not external
venue certification or a production-readiness claim.
