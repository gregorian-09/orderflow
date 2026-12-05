# Liquidity Resiliency

The resiliency tracker records spread and displayed-depth observations and
identifies threshold-defined liquidity shocks and recoveries. It summarizes
what the caller feeds it; it does not schedule recovery, change quotes, or
attribute a shock to a cause.

The API types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Prices
and depth use host-defined integer scales; spread and threshold values use
basis points, and timestamps and recovery durations use nanoseconds.

## Samples and thresholds

[`ResiliencySample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L16)
contains [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L17),
[`spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L18),
[`bid_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L19), and
[`ask_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L20).
Construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L30);
timestamp must be nonzero and both depths nonnegative, or construction returns
[`AnalyticsError::InvalidResiliency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L28).
Accessors [`ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L48),
[`spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L53),
[`bid_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L58),
[`ask_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L63),
and [`total_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L68)
expose the observations. `total_depth()` adds both sides, so provide values
whose sum fits in `i64`.

[`ResiliencyConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L75)
defines a [`baseline_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L76),
[`baseline_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L77),
[`shock_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L78),
[`depth_floor_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L79),
[`recovery_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L80),
and [`recovery_depth_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L81).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L94).
Baseline depth must be positive, and the depth floor and recovery depth
thresholds must be at most 10,000 bps. Other threshold relationships are not
validated. In particular, the constructor does not ensure that recovery
thresholds represent a stricter condition than shock thresholds.

Threshold accessors are
[`baseline_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L116),
[`baseline_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L121),
[`shock_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L126),
[`depth_floor_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L131),
[`recovery_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L136),
and [`recovery_depth_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L141).
The internal depth thresholds are baseline depth multiplied by their respective
basis-point percentages and integer-truncated.

## Track shocks and recoveries

Create [`ResiliencyTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L223)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L239),
inspect its configuration with
[`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L256), and
pass samples to [`on_sample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L261).
Each call returns a new [`ResiliencySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L156).
The state machine uses inclusive comparisons:

- An inactive tracker starts a shock when spread is greater than or equal to
  `shock_spread_bps`, **or** total depth is less than or equal to the configured
  depth floor.
- An active shock recovers when spread is less than or equal to
  `recovery_spread_bps` **and** total depth is greater than or equal to the
  configured recovery-depth threshold.
- On shock start, the tracker records shock time and initializes maximum spread
  and minimum depth. While active, it updates these extrema. On recovery, it
  records recovery count, time, and duration.

The sample that starts a shock is not also tested for recovery. If a
configuration allows one sample to meet both sets of thresholds, recovery can
only occur on a later sample. Timestamps are not checked for monotonic order;
recovery duration uses saturating subtraction, so an earlier timestamp yields
zero duration rather than an error.

The snapshot fields are [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L157),
[`shock_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L158),
[`recovery_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L159),
[`active_shock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L160),
[`last_shock_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L161),
[`last_recovery_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L162),
[`last_recovery_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L163),
[`max_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L164),
[`min_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L165), and
[`score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L166).
Read them using the linked
[`samples()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L171),
[`shock_count()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L176),
[`recovery_count()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L181),
[`active_shock()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L186),
[`last_shock_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L191),
[`last_recovery_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L196),
[`last_recovery_time_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L201),
[`max_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L206),
[`min_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L211), and
[`score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L216)
methods. When no shock has been observed, the snapshot reports zero for minimum
depth and a score of 10,000 bps.

The score is a simple summary of completed recovery frequency and the latest
recovery duration: it is 10,000 before any shock, 5,000 during an active shock,
and otherwise the recovery rate minus a latency penalty capped at 5,000. The
recovery rate uses [`rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L378),
and the latency penalty subtracts one point per millisecond of the latest
recovery duration, up to 5,000. It is not a probability or calibrated
service-level measure. Call
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/resiliency.rs#L306) to clear
all counts, timestamps, extrema, and active state while retaining the
configuration.

## Example

The following sequence is exercised by
[`resiliency_tracker_measures_spread_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L761):

```rust
use of_analytics::{ResiliencyConfig, ResiliencySample, ResiliencyTracker};

let config = ResiliencyConfig::new(
    5,      // baseline spread, bps
    1_000,  // baseline total depth
    25,     // shock spread threshold, bps
    5_000,  // depth floor: 50% of baseline
    8,      // recovery spread threshold, bps
    9_000,  // recovery depth: 90% of baseline
)?;
let mut tracker = ResiliencyTracker::new(config);

let normal = tracker.on_sample(ResiliencySample::new(100, 5, 500, 500)?);
assert!(!normal.active_shock());
let shock = tracker.on_sample(ResiliencySample::new(200, 30, 400, 400)?);
assert!(shock.active_shock());
let recovered = tracker.on_sample(ResiliencySample::new(1_000_200, 7, 500, 500)?);
assert!(!recovered.active_shock());
assert_eq!(recovered.last_recovery_time_ns(), 1_000_000);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Related references

- [Liquidity depth and flow](liquidity-depth-and-flow.md) explains the book
  depth context that can feed resiliency observations.
- [Runtime analytics queries](runtime-analytics.md) documents the runtime's
  analytics snapshots and state queries.
