# Cross-Asset Lead/Lag Tracking

[`CrossAssetTracker<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L190)
maintains a fixed window of paired leader/follower price returns and reports
correlation-style, beta-style, divergence, and basis-pressure measurements.
The caller supplies paired observations and defines which instrument is leader
and which is follower. The tracker does not subscribe to instruments, align
timestamps, select a lag, or infer the relationship from raw feeds.

Public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Prices
use host-defined integer units; return and pressure metrics use basis points;
sample timestamps use nanoseconds.

## Pair samples and thresholds

[`CrossAssetSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L16)
contains [`leader_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L17),
[`follower_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L18),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L19).
Create one with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L29);
both prices and the timestamp must be positive/nonzero, or it returns
[`AnalyticsError::InvalidCrossAsset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L36).
The [`leader_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L45),
[`follower_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L50),
and [`ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L55)
accessors expose these values. [`spread()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L60)
returns leader price minus follower price in the original price units.

[`CrossAssetConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L67)
stores [`divergence_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L68),
[`basis_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L69),
and [`correlation_breakdown_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L70).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L80)
constructor only requires correlation threshold at most 10,000. The
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L111)
thresholds are 50 bps for pair divergence, 25 bps for basis pressure, and
2,000 bps for absolute correlation breakdown. Accessors are
[`divergence_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L96),
[`basis_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L101),
and [`correlation_breakdown_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L106).

## Record paired observations

Create [`CrossAssetTracker<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L190)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L207),
passing a configuration. The default capacity is 64 paired returns; zero
capacity returns `AnalyticsError::InvalidCrossAsset`. Inspect the configuration
with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L224).
Each [`on_sample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L229)
call computes signed simple returns from the previous sample's prices, stores
them in a fixed ring, updates the latest divergence and basis, then returns a
snapshot. The first sample sets the initial prices and basis but contributes no
return sample. The tracker does not enforce increasing timestamps; each new
sample replaces the prior price baseline regardless of timestamp order.

The snapshot reports paired return count, last timestamp, correlation and
beta, latest divergence and basis, three flags, and a lead/lag score. Its fields
are [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L124),
[`last_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L125),
[`correlation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L126),
[`beta_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L127),
[`pair_divergence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L128),
[`basis_pressure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L129),
[`pair_divergence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L130),
[`basis_pressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L131),
[`correlation_breakdown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L132),
and [`lead_lag_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L133).
Use [`samples()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L136),
[`last_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L143),
[`correlation_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L148),
[`beta_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L153),
[`pair_divergence_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L158),
[`basis_pressure_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L163),
[`pair_divergence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L168),
[`basis_pressure()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L173),
[`correlation_breakdown()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L178),
and [`lead_lag_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L183)
to read them.

The correlation implementation is an uncentered normalized return dot product
(cosine-style similarity), not a mean-centered Pearson coefficient. Beta is
the uncentered follower-on-leader return ratio `sum(leader * follower) /
sum(leader²)`, scaled by 10,000. Correlation is zero until at least two return
samples exist or if either series has zero squared return. Beta is zero when
leader squared-return sum is zero. The score named `lead_lag_score_bps` is the
absolute correlation magnitude; the implementation does not search for a
nonzero lag.

Pair divergence is latest follower return minus leader return. Basis pressure
is latest leader-minus-follower price difference divided by follower price.
Each flag compares the absolute corresponding value with its configured
threshold. Correlation breakdown is only evaluated after at least two return
samples and is true when absolute correlation is below its threshold. Call
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/cross_asset.rs#L277) to clear
the ring and latest measurements while retaining configuration.

## Example

This sequence is covered by
[`cross_asset_tracker_computes_correlation_beta_and_basis`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1096):

```rust
use of_analytics::{CrossAssetSample, CrossAssetTracker};

let mut tracker = CrossAssetTracker::<4>::new(Default::default())?;
tracker.on_sample(CrossAssetSample::new(100_000, 200_000, 1)?);
tracker.on_sample(CrossAssetSample::new(101_000, 202_000, 2)?);
tracker.on_sample(CrossAssetSample::new(102_000, 204_000, 3)?);

let pair = tracker.snapshot();
assert_eq!(pair.samples(), 2);
assert!(pair.correlation_bps() > 9_000);
assert!(pair.beta_bps() > 9_000);
assert!(pair.basis_pressure_bps() < 0);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related references

The model assumes both instruments have comparable, stable price scales and
that each sample pair is appropriately synchronized. Its correlation and beta
are uncentered, its lead/lag score is not a lag estimate, and its divergence is
the latest paired return difference rather than a cumulative spread. For
timestamp-skew-aware, cross-venue and component checks, see
[cross-asset diagnostics](cross-asset-diagnostics.md).
