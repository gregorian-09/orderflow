# Nasdaq canonical runtime bridge

`ItchMarketDataAdapter<C>` implements the unchanged `MarketDataAdapter` trait
and owns `ItchRecoveryService`. Enable `of_adapters/nasdaq_itch` and pass the
adapter to the existing generic `Engine::new`. `of_runtime/nasdaq-itch` forwards
the adapter feature for runtime builds and the native composition journey.
The legacy provider enum, JSON factory configuration, and C/binding APIs are
unchanged. Verified optional GLIMPSE TLS remains `of_adapters/transport-tls`.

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
