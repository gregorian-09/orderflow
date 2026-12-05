# Venue Route Quality

[`VenueRouteQualityAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L520)
combines a lifecycle summary with caller-supplied venue liquidity, toxicity,
fill quality, and baseline health. It returns a score and a degradation flag.
It does not select a venue, move orders, or certify route performance.

This page builds on [venue route tracking](venue-route-tracking.md). Public
types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L62). Score
inputs are in basis points; latency limits use nanoseconds.

## Configure thresholds

[`VenueRouteQualityConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L299)
stores [`target_fill_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L300),
[`max_reject_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L301),
[`max_cancel_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L302),
[`max_quote_to_fill_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L303),
[`max_market_data_to_order_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L304),
[`degradation_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L305),
and [`drift_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L306).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L316).
Basis-point thresholds cannot exceed 10,000; target fill rate and both latency
limits must be nonzero. The [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L383)
values are 7,500 target fill, 1,000 max rejects, 5,000 max cancels, one
millisecond for both latency limits, 5,000 degradation threshold, and 2,000
drift threshold. Accessors are
[`target_fill_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L348),
[`max_reject_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L353),
[`max_cancel_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L358),
[`max_quote_to_fill_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L363),
[`max_market_data_to_order_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L368),
[`degradation_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L373),
and [`drift_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L378).

## Assemble quality inputs

[`VenueRouteQualityInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L399)
contains a [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L400),
[`venue_liquidity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L401),
[`venue_toxicity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L402),
[`venue_fill_quality_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L403),
and [`baseline_route_health_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L404).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L414) constructor
requires each score to be at most 10,000 bps, or returns
[`AnalyticsError::InvalidRoute`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L34).
Accessors are [`snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L438),
[`venue_liquidity_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L443),
[`venue_toxicity_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L448),
[`venue_fill_quality_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L453),
and [`baseline_route_health_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L458).

## Evaluate quality and drift

Create the analyzer with
[`VenueRouteQualityAnalyzer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L526)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L574), inspect
thresholds with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L531),
and call [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L536).
The analyzer calculates:

- Latency score as the mean of quote-to-fill and market-data-to-order quality.
  Each component is 10,000 for zero latency; otherwise it falls as latency
  approaches its configured maximum and bottoms at zero at or above that limit.
  The average latencies in the route snapshot are used. With no samples, those
  averages are zero and therefore score as perfect latency.
- Reliability as fill rate relative to target, less half the reject-rate
  penalty and one quarter of the cancel-rate penalty. A zero configured max
  reject or cancel rate makes any nonzero rate a full penalty.
- Route quality as the integer mean of venue liquidity, inverse venue toxicity,
  venue fill quality, latency, reliability, and the route tracker's own health.
- Route drift as baseline route health minus current route health, floored at
  zero. Improvement over baseline reports zero drift.

The latency component uses
[`latency_quality_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L515),
and reliability uses
[`route_reliability_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L538).
The result [`VenueRouteQualitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L465)
stores [`venue_liquidity_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L466),
[`venue_toxicity_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L467),
[`venue_fill_quality_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L468),
[`latency_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L469),
[`reliability_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L470),
[`route_quality_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L471),
[`route_drift_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L472), and
[`route_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L473).
Read them with [`venue_liquidity_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L476),
[`venue_toxicity_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L483),
[`venue_fill_quality_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L488),
[`latency_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L493),
[`reliability_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L498),
[`route_quality_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L503),
[`route_drift_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L508),
and [`route_degraded()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L513).

The route is degraded when quality is below the configured threshold **or**
drift meets or exceeds its threshold. This flag is a deterministic threshold
result, not a risk-control action.

## Example

This sample route and quality evaluation is covered by
[`venue_route_quality_scores_healthy_route`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1037):

```rust
use of_analytics::{
    VenueRouteEvent, VenueRouteEventKind, VenueRouteQualityAnalyzer,
    VenueRouteQualityInput, VenueRouteTracker,
};

let mut tracker = VenueRouteTracker::new();
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Sent, 100, 0, 100_000)?);
tracker.on_event(VenueRouteEvent::new(
    VenueRouteEventKind::Fill, 100, 100_000, 100_000,
)?);
let input = VenueRouteQualityInput::new(tracker.snapshot(), 9_000, 500, 9_500, 9_500)?;
let quality = VenueRouteQualityAnalyzer::default().evaluate(input);

assert!(quality.route_quality_score_bps() > 8_000);
assert_eq!(quality.route_drift_bps(), 0);
assert!(!quality.route_degraded());
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related references

The analyzer trusts the supplied scores and route snapshot. It does not align
their observation windows, derive a baseline, or reject missing route samples.
Applications should handle the zero-latency/no-sample case explicitly and
provide consistent venue data before using the score operationally.

- [Venue route tracking](venue-route-tracking.md) explains how the lifecycle
  snapshot and its latency averages are formed.
- [Market and execution quality](market-and-execution-quality.md) documents
  a separate fill-quality input family.
