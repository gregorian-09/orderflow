# Cross-Asset Diagnostics

[`CrossAssetDiagnosticAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L558)
adds timestamp synchronization, cross-venue divergence, and component
imbalance checks against [`CrossAssetSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L123), whose paired-sample workflow is described in [Cross-asset lead/lag tracking](cross-asset-lead-lag.md). It
reports diagnostic values only; it does not realign samples, repair a feed, or
change the underlying relationship tracker.

Public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Event
timestamps and skew use nanoseconds. Correlation, divergence, imbalance, and
quality thresholds use basis points.

## Configure diagnostic thresholds

[`CrossAssetDiagnosticConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L346)
contains [`min_latency_adjusted_correlation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L347),
[`aggregate_divergence_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L348),
[`cross_venue_divergence_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L349),
[`component_imbalance_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L350),
[`max_sample_skew_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L351),
and [`min_sync_quality_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L352).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L362).
All basis-point thresholds must be at most 10,000 and maximum sample skew
must be nonzero. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L420)
uses 2,000 minimum correlation, 250 aggregate divergence, 25 cross-venue
divergence, 1,000 component imbalance, 1,000,000 ns maximum skew, and 5,000
minimum synchronization quality. Read settings with
[`min_latency_adjusted_correlation_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L390),
[`aggregate_divergence_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L395),
[`cross_venue_divergence_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L400),
[`component_imbalance_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L405),
[`max_sample_skew_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L410),
and [`min_sync_quality_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L415).

## Provide synchronized evidence

[`CrossAssetDiagnosticInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L435)
contains [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L436),
[`leader_event_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L437),
[`follower_event_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L438),
[`cross_venue_divergence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L439),
and [`component_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L440).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L450)
constructor requires nonzero leader and follower event timestamps; signed
divergence inputs are otherwise passed through without range validation.
Accessors are [`snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L470),
[`leader_event_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L475),
[`follower_event_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L480),
[`cross_venue_divergence_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L485),
and [`component_imbalance_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L490).

## Evaluate synchronization and degradation

Create the analyzer with
[`CrossAssetDiagnosticAnalyzer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L564)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L610), read
configuration with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L569),
and call [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L574).
Evaluation calculates absolute sample skew, derives synchronization quality
from that skew relative to the maximum, and scales the base correlation by the
synchronization score. Zero skew produces 10,000 bps quality; skew at or above
the maximum produces zero.

The aggregate divergence score is the mean of the absolute, individually
capped values for pair divergence and basis pressure from the base snapshot,
plus caller-supplied cross-venue divergence and component imbalance. The
cross-venue and component flags compare the corresponding capped absolute
values to their thresholds. The relationship is degraded if any of these holds:

- the base snapshot already flags correlation breakdown;
- absolute latency-adjusted correlation is below its configured minimum;
- aggregate divergence is at or above its threshold; or
- synchronization quality is below its minimum.

[`CrossAssetDiagnosticSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L497)
contains [`sample_skew_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L498),
[`synchronization_quality_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L499),
[`latency_adjusted_correlation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L500),
[`cross_venue_divergence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L501),
[`component_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L502),
[`aggregate_divergence_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L503),
[`cross_venue_divergence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L504),
[`component_imbalance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L505),
and [`relationship_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L506).
Read them through [`sample_skew_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L509),
[`synchronization_quality_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L516),
[`latency_adjusted_correlation_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L521),
[`cross_venue_divergence_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L526),
[`component_imbalance_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L531),
[`aggregate_divergence_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L536),
[`cross_venue_divergence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L541),
[`component_imbalance()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L546),
and [`relationship_degraded()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L551).

## Example

This example follows
[`cross_asset_diagnostics_score_synchronized_relationship`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1140):

```rust
use of_analytics::{
    CrossAssetDiagnosticAnalyzer, CrossAssetDiagnosticInput, CrossAssetSample,
    CrossAssetTracker,
};

let mut tracker = CrossAssetTracker::<4>::new(Default::default())?;
tracker.on_sample(CrossAssetSample::new(100_000, 100_100, 1)?);
tracker.on_sample(CrossAssetSample::new(101_000, 101_100, 2)?);
tracker.on_sample(CrossAssetSample::new(102_000, 102_100, 3)?);
let input = CrossAssetDiagnosticInput::new(tracker.snapshot(), 1_000_000, 1_100_000, 5, 100)?;
let diagnostic = CrossAssetDiagnosticAnalyzer::default().evaluate(input);

assert_eq!(diagnostic.sample_skew_ns(), 100_000);
assert!(diagnostic.synchronization_quality_bps() > 8_000);
assert!(!diagnostic.relationship_degraded());
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related reference

This analyzer trusts the caller's timestamp semantics and supplied
cross-venue/component metrics. It adjusts the correlation value but does not
resample or retime the paired price data. For the underlying rolling pair
measurements, see [cross-asset lead/lag tracking](cross-asset-lead-lag.md).
