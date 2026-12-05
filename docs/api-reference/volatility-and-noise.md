# Volatility and Noise

`of_analytics` provides four volatility views: a rolling window of sampled
prices, estimators from one OHLC candle, a signature-plot point from borrowed
returns, and fixed intraday seasonality buckets. They are deterministic
summaries of caller-supplied inputs. They do not choose sampling intervals,
adjust for feed quality, or prescribe a risk response.

The types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L47). Price
values use host-defined integer scales. Returns and volatility values are in
basis points; timestamps and sampling intervals use nanoseconds.

## Rolling sampled-price volatility

[`VolatilityTracker<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L66)
stores up to `N` recent returns, with a default capacity of 64. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L79) constructor
rejects zero capacity with
[`AnalyticsError::InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20).
Call [`on_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L96)
for each positive sampled price. The first call establishes the prior price
but adds no return; each later call adds the signed simple return
`(price - previous_price) / previous_price`, scaled by 10,000 and integer
truncated. Once the ring is full, new returns replace the oldest returns.
Invalid prices return an error without updating state.

[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L115)
returns [`VolatilitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L17),
whose fields are [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L18),
[`last_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L19),
[`realized_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L20),
[`mean_abs_return_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L21),
[`bipower_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L22),
[`jump_variation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L23),
and [`noise_ratio_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L24).
The corresponding accessors are
[`samples()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L27),
[`last_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L34),
[`realized_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L39),
[`mean_abs_return_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L44),
[`bipower_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L49),
[`jump_variation_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L54),
and [`noise_ratio_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L59).

Realized volatility is the integer square root of mean squared returns.
Mean absolute return is the arithmetic mean of absolute returns. Bipower
variation uses adjacent absolute returns and a fixed 1.5708 scale factor;
`jump_variation_bps` is realized volatility minus that estimate, floored at
zero. `noise_ratio_bps` counts sign changes between nonzero returns and divides
by `samples - 1`; zero returns are skipped when finding sign changes. With no
return samples, metrics are zero and `last_price` is the most recently
accepted price (or zero before any price).

An extreme simple return that does not fit `i32` is stored as zero by the
current conversion. Keep input scales and price jumps within the representable
return range when relying on the rolling result.

```rust
use of_analytics::VolatilityTracker;

let mut tracker = VolatilityTracker::<4>::new()?;
for price in [100_000, 101_000, 100_000, 101_000] {
    tracker.on_price(price)?;
}
let volatility = tracker.snapshot();
assert_eq!(volatility.samples(), 3);
assert_eq!(volatility.last_price(), 101_000);
assert!(volatility.realized_vol_bps() > 0);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## OHLC estimators

[`OhlcVolatilityInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L188)
contains [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L189),
[`high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L190),
[`low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L191),
[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L192), and an
optional [`previous_close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L193).
Construct the input with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L203).
All supplied prices must be positive; low must not exceed high; and open and
close must lie between low and high. A supplied previous close must also be
positive. Invalid input returns `AnalyticsError::InvalidTrade`. Read the
fields using [`open()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L237),
[`high()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L242),
[`low()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L247),
[`close()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L252), and
[`previous_close()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L257).

[`OhlcVolatilityEstimator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L301)::[`estimate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L305)
returns an [`OhlcVolatilitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L264)
with [`close_to_close_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L265),
[`parkinson_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L266),
[`garman_klass_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L267),
[`rogers_satchell_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L268),
and [`jump_gap_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L269).
Read them through
[`close_to_close_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L272),
[`parkinson_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L279),
[`garman_klass_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L284),
[`rogers_satchell_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L289),
and [`jump_gap_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L294).

The estimator uses integer simple-return approximations:

- Close-to-close uses the absolute close return versus previous close when
  supplied; otherwise it uses the absolute close return versus open.
- Parkinson uses the high/low absolute return multiplied by the fixed 0.6006
  coefficient.
- Garman-Klass uses the square root of the nonnegative fixed-point estimate
  `0.5 * high_low² - 0.3863 * open_close²`.
- Rogers-Satchell uses the square root of the nonnegative sum of high/open times
  high/close returns and low/open times low/close returns.
- Jump gap is the signed open return versus previous close, or zero when no
  previous close is supplied.

These are simplified integer estimators rather than log-return calculations.
They truncate intermediate division and use saturating operations in the
variance calculations.

```rust
use of_analytics::{OhlcVolatilityEstimator, OhlcVolatilityInput};

let candle = OhlcVolatilityInput::new(
    100_000,       // open
    102_000,       // high
    99_000,        // low
    101_000,       // close
    Some(99_500),  // previous close
)?;
let estimate = OhlcVolatilityEstimator::estimate(candle);
assert_eq!(estimate.close_to_close_vol_bps(), 150);
assert_eq!(estimate.jump_gap_bps(), 50);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Volatility signature points

[`VolatilitySignatureEstimator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L375)
computes one signature-plot point from a borrowed return slice. Its
[`estimate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L384)
requires a nonzero [`sampling_interval_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L345)
and a nonempty slice of [`returns_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L386);
otherwise it returns `AnalyticsError::InvalidTrade`. The result is a
[`VolatilitySignatureSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L344)
with [`sampling_interval_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L345),
[`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L346),
[`realized_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L347),
and [`noise_ratio_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L348),
exposed through
[`sampling_interval_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L351),
[`samples()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L358),
[`realized_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L363),
and [`noise_ratio_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L368).

This estimator uses the same root-mean-square return and nonzero sign-flip
ratio as the rolling tracker, but takes already-computed returns and does not
retain state. The interval is metadata supplied by the caller; the estimator
does not validate that each return actually spans that interval.

## Intraday seasonality buckets

[`VolatilitySeasonalityTracker<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L440)
uses a fixed number of bucket indices `N`, defaulting to 96. Construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L454); zero capacity
returns `AnalyticsError::InvalidTrade`. `jump_threshold_bps` is stored as the
jump cutoff and is not otherwise validated, so zero counts every return,
including zero, as a jump.

Call [`on_return`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L472)
with a bucket index in `0..N` and a signed return. Out-of-range indices return
`AnalyticsError::InvalidTrade` without updating a bucket. Each bucket
accumulates squared absolute returns, absolute returns, sample count, and the
count of returns whose absolute value meets the jump threshold. The tracker
does not map timestamps to buckets; the application supplies the bucket index.

[`snapshot(bucket)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L492)
returns a [`VolatilitySeasonalitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L403)
with [`bucket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L404),
[`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L405),
[`realized_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L406),
[`mean_abs_return_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L407),
and [`jump_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L408).
Accessors are [`bucket()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L411),
[`samples()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L418),
[`realized_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L423),
[`mean_abs_return_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L428),
and [`jump_count()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L433).
Call [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/volatility.rs#L517) to
clear all bucket accumulators while retaining the jump threshold.

## Related references

- [Toxicity and VPIN](toxicity-and-vpin.md) explains how caller-supplied
  volatility-independent flow and markout inputs feed toxicity analysis.
- [Market and execution quality](market-and-execution-quality.md) documents
  quote-relative spread and fill-quality metrics.
- [Runtime analytics queries](runtime-analytics.md) describes access to
  runtime-owned volatility snapshots.
