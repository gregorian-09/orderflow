# Market Impact and Pre-Trade Estimation

`of_analytics` exposes two related but independent tools for market impact:
[observed impact tracking](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L16)
accumulates midpoint movement and executed flow, while
[pre-trade estimation](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L274)
calculates a deterministic estimate from caller-supplied calibration. These
calculators do not choose routes, estimate calibration from market data, or
submit orders. Their outputs are measurements and model results; the host must
decide how to use them.

The types are re-exported from the [`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50).
All prices, quantities, and notional values use host-defined integer scales.
Use a consistent scale across samples and calibration inputs; basis-point
fields are explicitly scaled by 10,000, and ppm fields by 1,000,000.

## Observed impact

### Construct a sample

[`ImpactSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L16)
contains a starting midpoint, ending midpoint, signed executed quantity, and
positive traded notional. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L33) constructor
rejects non-positive midpoints, a zero signed quantity, or non-positive
notional with
[`AnalyticsError::InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20).
Positive quantity means buyer-initiated flow and negative quantity means
seller-initiated flow. The sample's
[`start_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L51),
[`end_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L56), and
[`signed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L61)
accessors return the original host-scaled values without normalization.
[`signed_price_change`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L71)
aligns midpoint movement with that flow: an upward move after positive flow is
positive, and a downward move after negative flow is positive.

```rust
use of_analytics::{ImpactSample, ImpactTracker};

let sample = ImpactSample::new(
    500_000,       // start midpoint, in the host's price units
    501_000,       // end midpoint, in the same units
    100,           // positive quantity: buyer-initiated flow
    50_000_000,    // positive notional, in consistent host-defined units
)?;

let mut tracker = ImpactTracker::new();
tracker.on_sample(sample);
let observed = tracker.snapshot();
assert_eq!(observed.samples(), 1);
# Ok::<(), of_analytics::AnalyticsError>(())
```

### Accumulate samples

[`ImpactTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L126)
is a copyable, allocation-free cumulative accumulator. Create it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L137) or
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L192), add each
sample with [`on_sample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L149),
and read an immutable [`ImpactSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L82)
with [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L167).
There is no time window or reset method: a tracker summarizes every sample
passed to it, so create a new tracker when a new measurement interval is
required.

The snapshot reports sample count, net signed volume, gross absolute volume,
and flow-aligned signed price change through
[`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L93),
[`signed_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L98),
[`absolute_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L103),
and [`signed_price_change`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L108).
[`kyle_lambda_ppm`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L114)
is cumulative signed price change divided by cumulative signed volume, scaled
by 1,000,000; it is zero when net signed volume is zero.
[`amihud_illiquidity_ppm`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L119)
is derived from the accumulated absolute midpoint returns and notional, and is
zero when cumulative notional is non-positive. Intermediate totals use
saturating arithmetic. Because these ratios combine host-scaled prices,
quantities, and notional, compare values only when their input scales and
sampling conventions match.

One input edge deserves care: the constructor accepts `i64::MIN` as a negative
quantity, but accumulation takes its absolute value. Avoid that quantity until
the contract rejects or safely handles it; otherwise absolute-volume behavior
can differ between checked and optimized builds.

### Snapshot interpretation

The tracker does not retain individual samples, timestamps, or provenance.
It cannot produce per-venue, per-symbol, or rolling-window breakdowns unless
the caller maintains separate trackers for those scopes. A zero result for
either ratio can mean its denominator is zero or non-positive; it does not
mean that observed impact was necessarily absent.

## Pre-trade impact estimate

### Supply calibration and order inputs

[`ImpactCalibration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L200)
contains expected daily volume, volatility in basis points, square-root,
temporary, and permanent impact coefficients in basis points, and an impact
decay half-life in nanoseconds. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L220) constructor
only validates that daily volume is positive. It does not validate that the
other calibration values are statistically sound or suitable for the
instrument, venue, or time period. The values can be read using
[`daily_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L242),
[`volatility_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L247),
[`square_root_coefficient_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L252),
[`temporary_impact_coefficient_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L257),
[`permanent_impact_coefficient_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L262),
and [`decay_half_life_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L267).

[`ExpectedImpactInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L274)
combines that calibration with a
[`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24), proposed order
quantity, expected volume over the execution interval, arrival midpoint, and
nonzero execution horizon. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L290) constructor
rejects non-positive quantity, interval volume, or midpoint, and a zero
horizon, returning
[`AnalyticsError::InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20).
Accessors expose these values via
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L316),
[`order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L321),
[`expected_interval_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L326),
[`arrival_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L331),
[`horizon_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L336), and
[`calibration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L341).

### Calculate the estimate

[`ExpectedImpactEstimator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L409)::[`estimate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L413)
is a deterministic calculation. It returns an
[`ExpectedImpactSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L348)
with interval and daily participation, square-root impact, temporary and
permanent impact, instantaneous impact, remaining decay, total impact, and
expected signed midpoint move. Each output is available from
[`participation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L362),
[`daily_participation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L367),
[`square_root_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L372),
[`temporary_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L377),
[`permanent_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L382),
[`instantaneous_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L387),
[`decay_remaining_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L392),
[`expected_total_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L397),
and [`expected_signed_price_move`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L402).

The implementation applies these steps:

1. Interval participation is `order_qty / expected_interval_volume`, capped at
   10,000 bps. Daily participation is `order_qty / daily_volume`, also capped.
2. The square-root component uses volatility, the configured square-root
   coefficient, and the integer square root of daily participation.
3. Temporary and permanent components multiply interval participation by their
   respective coefficients.
4. Remaining temporary impact is scaled by `half_life / (half_life + horizon)`.
   Despite the name, this is a rational decay approximation, not an exponential
   half-life curve. A zero half-life yields zero remaining temporary impact.
5. Total impact adds square-root impact, permanent impact, and decayed temporary
   impact. Instantaneous impact reports the full temporary plus permanent
   components before decay.
6. The total basis points are converted to a host-unit price delta using the
   arrival midpoint. The [`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28)
   variant produces a positive signed move; [`Side::Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26)
   produces a negative move.

The calculations use integer arithmetic and truncate fractional divisions.
Participation is capped at 100% by the shared
[`ratio_bps_i64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L115)
helper; the estimate is therefore not an extrapolation beyond full
participation. Calibration quality, instrument normalization, and empirical
validation remain the caller's responsibility.

### Example

This example uses the same calibration and inputs covered by the source test,
so its expected values can be compared directly with
[`expected_impact_estimator_combines_calibrated_components`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L253).

```rust
use of_analytics::{
    ExpectedImpactInput, ExpectedImpactEstimator, ImpactCalibration,
};
use of_core::Side;

let calibration = ImpactCalibration::new(
    1_000_000, // daily volume
    200,       // volatility in bps
    10_000,    // square-root coefficient in bps
    500,       // temporary coefficient in bps
    250,       // permanent coefficient in bps
    1_000_000_000, // decay half-life in ns
)?;
let input = ExpectedImpactInput::new(
    Side::Ask,
    1_000,          // order quantity
    10_000,         // expected interval volume
    100_000,        // arrival midpoint
    1_000_000_000,  // execution horizon in ns
    calibration,
)?;

let estimate = ExpectedImpactEstimator::estimate(input);
assert_eq!(estimate.participation_bps(), 1_000);
assert_eq!(estimate.expected_total_impact_bps(), 56);
assert_eq!(estimate.expected_signed_price_move(), 560);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Related references

- [Liquidity depth and flow](liquidity-depth-and-flow.md) describes book-side
  liquidity metrics that can complement impact measurements.
- [Market and execution quality](market-and-execution-quality.md) covers
  quote-relative spreads, slippage, and adverse-selection measurements.
- [Runtime analytics queries](runtime-analytics.md) documents the runtime's
  query surface for analytics snapshots.
- [Child-order impact attribution](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L464)
  is a separate calculator that evaluates realized child-order measurements.
