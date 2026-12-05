# Core market trackers and state checkpoints

`of_core` contains bounded market-event trackers and a separate native
accumulator checkpoint format. These components expose measurements and
state snapshots; they do not decide how a strategy or order consumer acts on
them. Numeric scale, event filtering, and the meaning of a market session
remain host decisions unless a contract below explicitly defines them.

## Quality flags and deterministic pattern time

[`DataQualityFlags::from_bits_truncate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L67)
constructs a flag value while preserving the supplied raw bits, including
unknown bits;
[`intersects`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L72)
checks whether two sets share any flag. Known conditions include
[`CLOCK_SKEW`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L53) and
[`DEPTH_TRUNCATED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L55), in
addition to stale, sequence-gap, out-of-order, and degraded-feed flags.
Consumers can preserve unknown quality bits while still applying known gates.

Pattern replay uses explicit observation time. The timestamped
[`try_on_trade_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns/replay.rs#L39)
and [`try_on_book_update_at`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns/replay.rs#L95)
methods reject invalid input before advancing detector state. Query with
[`snapshot_at`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns/replay.rs#L160)
when replay must use a deterministic caller-supplied time instead of wall
clock. The simpler [`on_book_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L319)
path updates the basic pattern detector from side, price, and size.

## Flow and trade classification

[`BookEventTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L114)
retains a bounded history of book changes. Add observations with
[`on_book_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L144), then
query [`event_count_in_window`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L164),
[`arrival_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L188),
[`cancel_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L214),
and [`event_volume_in_window`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L240).
Each query accepts a nanosecond horizon and returns bid/ask values. Results
reflect only retained events; a window longer than retained history is
therefore a truncated sample, not a full-session statistic.

[`TradeClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L478)
combines tick, quote, and Lee-Ready votes. Choose default or explicit weights
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L516) and
[`with_weights`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L525).
[`tick_rule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L537),
[`quote_rule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L555),
and [`lee_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L566)
expose the individual estimators. [`classify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L590)
combines applicable evidence, and [`last_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L636)
returns the latest per-rule votes. These are trade-side estimates, not
exchange-provided aggressor truth.

[`VpinTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L684)
forms volume buckets and rolling imbalance from caller-classified buy/sell
volume. [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L701) sets
bucket volume and retained bucket count;
[`with_toxicity_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L713)
sets the threshold used by its alert state. The source records input volumes;
classification accuracy remains dependent on upstream trade-side estimation.

## Specialized and statistical estimates

[`VolatilityEstimator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L43)
retains up to `max_bars` OHLC observations. Create it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L50), append via
[`on_bar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L57), and obtain a
[`VolatilitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L19)
with [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L61).
Fewer than two bars produce the default snapshot; estimators use floating
point return formulas and inherit the caller's price scaling.

[`AlmgrenChriss`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L289)
retains price-change/signed-volume samples through
[`on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L305) and
returns [`AlmgrenChrissSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L271)
with [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L315).
The simplified estimate returns zero until ten samples are available.
[`SpreadDecomposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L366)
retains effective/realized/quoted spread samples using
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L375) and
[`on_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L384), then
computes [`SpreadDecompositionSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L342)
through [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L398).
Its formulas are proxies with the model assumptions documented in the source;
they are not calibrated execution-cost guarantees.

[`VolatilitySignature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L324)
retains returns via [`on_return`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L338)
and creates a fixed ten-point
[`VolatilitySignatureSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L303)
using [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L342).
The result includes valid [`points`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L305),
[`point_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L307), and
[`optimal_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L309).
[`compute_lob_features`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L519)
derives spread, depth imbalance, microprice, depth slope, and flow features
from a [`BookSnapshot`](core-domain-values.md) plus caller-supplied trade
imbalance, cancellation rate, and arrival rate.

[`SpreadTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L22)
records bounded trade/midpoint pairs with
[`on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L50).
[`last_effective_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L64)
returns the latest effective spread,
[`average_half_spread_cost_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L72)
averages a requested suffix of retained trades, and
[`realised_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L89)
compares a selected earlier trade with the latest midpoint. Insufficient
history returns zero, so check
[`sample_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L102) before
interpreting zero as a measured spread.

[`ResiliencyTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L319)
records book depth before a trade through
[`on_trade_pre`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L354), then
accepts its post-trade and later recovery observations through
[`on_trade_post`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L369).
[`latest_recovery_time_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L387)
estimates time to regain 95% of pre-trade depth, and
[`latest_depth_elasticity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L419)
divides pre-trade depth by that estimate. These are heuristic projections
from the latest sample, not a fitted recovery curve; absent or zero elapsed
time returns `None` when a metric cannot be calculated.

Other specialized trackers accept event families through
[`on_book_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L54),
[`on_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L126),
[`on_imbalance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L635),
[`on_tick`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L948), and
[`on_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L568).
Their estimates and unit conventions are described in the corresponding
[pattern and risk](pattern-risk-classification.md),
[derivatives diagnostics](derivatives-diagnostics.md), and
[volatility and noise](volatility-and-noise.md) references.

## Capture and restore native accumulator state

[`AnalyticsStateLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L45)
sets maximum retained profile levels and tickbar ticks using
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L55).
[`AnalyticsAccumulatorState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L74)
is the owned captured value, with validation errors represented by
[`AnalyticsStateError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L17).
Capture from a live accumulator using
[`capture_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/mod.rs#L37)
and reconstruct independently with
[`from_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/mod.rs#L101).
The source accumulator is not partially mutated by restore failure.

If tickbar history must be retained, explicitly reserve it with
[`enable_tickbar_state_retention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/mod.rs#L171)
before applying trades. [`try_on_trade_checkpointed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/mod.rs#L203)
checks retention limits before mutation; a capacity or allocation error
leaves the accumulator unchanged. Encode the state with
[`AnalyticsAccumulatorState::to_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/wire.rs#L181)
and decode with [`from_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/wire.rs#L248),
supplying explicit limits. These bytes are a versioned native analytics
checkpoint; persistence and atomic publication are host responsibilities.

[`AnalyticsOwnerStateBudget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L77)
shares accounting across decoded native owners.
[`used_items`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L92)
and [`used_heap_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L96)
report admitted rows and accounted decoded storage.
[`try_charge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L108)
rejects growth before exceeding the configured reservation. It does not
measure allocator overhead or process RSS.

[`AnalyticsAccumulatorState::retained_row_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L102)
counts profile, recent-trade, and optional tickbar rows; a trade present in
multiple histories contributes once per retained row.
[`has_tickbar_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L108)
indicates whether restore reconstructs a tickbar owner. The checkpoint format
version is [`ANALYTICS_STATE_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L12),
and the shared owner accounting version is
[`ANALYTICS_OWNER_STATE_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L11).

## See also

- [Core analytics state](core-analytics-state.md) — tracker/state ownership
  and reset boundaries.
- [Analytics accumulator](analytics-accumulator.md) — trade aggregation and
  snapshots.
- [Runtime native checkpoints](runtime-native-checkpoints.md) — complete
  runtime state and WAL recovery.
