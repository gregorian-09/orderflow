# Runtime Analytics and Signal Queries

The query methods on [`Engine<A, S>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47)
read per-symbol accumulators and trackers. They expose data updated by adapter
polling or external ingestion; they do not fetch market data, validate a
provider sequence, or establish the runtime's readiness barrier.

```mermaid
flowchart LR
    E[Normalized trade or book event] --> U[Update per-symbol accumulators and trackers]
    U --> Q[Engine query methods]
    Q --> A[Owned snapshots, scalar values, or Option]
    U --> S[Signal module]
    S --> SS[SignalSnapshot and explanation queries]
```

## Trades and candles

[`analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L768)
returns `Option<AnalyticsSnapshot>` from the symbol's
[`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22).
[`AnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L112)
contains the accumulator's current trade totals and base derived metrics.
[`derived_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L776)
returns [`DerivedAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L133)
when the symbol has an accumulator. Session and rolling-window summaries are
available through [`session_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L787)
and [`interval_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L795),
returning [`SessionCandleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L148)
and [`IntervalCandleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L167)
respectively. `window_ns` is a nanosecond duration. These four methods return
`None` until the runtime has created state for the symbol. They return owned
snapshots; reading them does not advance the accumulator.

With the optional `tickbar` feature, [`set_tickbar_interval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L809)
sets the aggregation interval in nanoseconds for newly created accumulators;
existing accumulators are unchanged. [`tickbar_interval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L816)
reads that configured value. [`bar_series`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L822)
returns completed [`CompletedBar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L192)
values when available. Reading a series finalizes the current bars, starts a
new aggregation interval, and clears retained tick history for that completed
series. It returns `None` when there are no completed bars. These three methods
are absent when the `tickbar` feature is not enabled at compile time.

## Book state and execution-cost queries

[`book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L831)
returns an optional materialized [`BookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L76).
[`book_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L839)
returns an optional [`BookAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L213)
with spread, depth, imbalance, and microprice calculations.
[`mid_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L870)
returns `None` when a two-sided price is unavailable.

[`weighted_average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L850)
walks the current book for signed `qty`: positive quantity consumes asks and
negative quantity consumes bids. It returns `None` if no book exists or the
requested liquidity is insufficient. The source API calls this quantity
shares; the underlying price and size scales are host-defined, so callers must
use the same scale as the incoming [`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42).
[`depth_slope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L861)
returns average volume decay across the requested number of levels, with
positive values indicating decreasing liquidity. It returns `0.0` when there
is no book or fewer than two usable levels.

The spread tracker exposes basis-point scalars:
[`effective_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L878)
reads the latest trade's effective spread;
[`half_spread_cost_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L887)
averages the half-spread cost across the last `window` trades; and
[`realised_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L896)
reads the realized spread for the trade `hold_ticks` trades ago. Each returns
zero when its tracker or applicable observation is absent. Zero therefore
means either a measured zero or no available value; consult feed readiness and
event history when distinguishing those cases.

## Book activity and liquidity response

[`book_event_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L905)
returns a [`BookEventAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L273)
over `window_ns` nanoseconds. It reports bid/ask arrival and cancel rates,
change intensity, and event volumes. With no tracker it returns the default
snapshot; a zero-length window produces zero change intensity.

[`resiliency_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L939)
returns [`ResiliencySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L446)
with the latest recovery-time and depth-elasticity measurements.
[`vpin_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L951)
returns [`VpinSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L650),
and [`cvd_enhancement_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L978)
returns [`CvdEnhancementSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L1021).
[`kyle_lambda_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L960)
returns [`KyleLambdaSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L798),
and [`amihud_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L969)
returns [`AmihudSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L924).
Each returns its type's default when its tracker has not been created. A
default snapshot is not evidence of a measured zero-impact or zero-risk market.

## Volatility, market structure, and context

The following queries return owned snapshots and use the snapshot type's
`Default` value when the symbol has no corresponding tracker. Check whether
enough source events have arrived before interpreting default-valued fields as
measurements.

| Runtime query | Snapshot contract |
| --- | --- |
| [`volatility_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1023) | [`VolatilitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L19) |
| [`noise_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1032) | [`NoiseSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L98) |
| [`hasbrouck_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1041) | [`HasbrouckSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L173) |
| [`almgren_chriss_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1050) | [`AlmgrenChrissSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L271) |
| [`spread_decomp_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1059) | [`SpreadDecompositionSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L342) |
| [`acd_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1068) | [`ACDSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L422) |
| [`regime_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1077) | [`RegimeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L526) |
| [`kinetic_energy_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1086) | [`KineticEnergySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L19) |
| [`pattern_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L987) | [`PatternSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L23) |

[`lob_features`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1167)
computes a [`LOBFeatureSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L460)
from the current book and caller-supplied trade-imbalance, cancel-rate, and
arrival-rate values. Without a book it returns the default feature snapshot.
[`pattern_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L987)
uses the current book when available and an empty book otherwise; it returns a
default snapshot when no pattern detector exists.

Context-specific tracker queries also return defaults until their corresponding
per-symbol tracker exists:
[`dark_pool_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1095)
returns [`DarkPoolSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L89),
[`options_flow_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1104)
returns [`OptionsFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L176),
[`futures_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1113)
returns [`FuturesSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L264),
[`vol_signature_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1122)
returns [`VolatilitySignatureSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L303),
[`agent_type_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1131)
returns [`AgentTypeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L376),
[`dark_lit_correlation_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1140)
returns [`DarkLitCorrelationSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L601),
[`institutional_flow_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1149)
returns [`InstitutionalFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L678),
and [`oi_analysis_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1158)
returns [`OIAnalysisSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L762).
The domain-specific inputs and estimator assumptions belong to their tracker
contracts.

## Classification and signals

[`last_classification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1184)
returns an optional [`ClassificationVote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L464)
consensus from the symbol's trade classifier. It returns `None` when there is
no classifier for that symbol.

[`signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1192)
returns the latest [`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28).
Without configured consumer gates, it returns the latest stored signal or
`None`. With consumer gates configured, it returns `Some` containing the
readiness-stamped signal when admission succeeds, or a blocked signal if the
readiness check fails. The stamped value is
[`ReadinessSignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs#L14),
which carries the signal and its admission stamp; the query returns only its
signal field.

[`signal_explanation_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1204)
returns the latest cached explanation as JSON. It returns `None` if no
explanation is available, including when configured consumer gates reject the
readiness check. This is a diagnostic path, separate from the signal snapshot
used on the runtime's hot path.

## See also

- [Market-Data Domain Values](core-domain-values.md)
- [Analytics Accumulator](analytics-accumulator.md)
- [Runtime Engine and Market-Data Ingestion](runtime-engine.md)
- [Analytics Windows and Checkpoints](../concepts/analytics-windows-and-checkpoints.md)
