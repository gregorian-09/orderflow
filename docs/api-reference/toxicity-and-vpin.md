# Toxicity and VPIN

This API exposes two separate calculations. [`VpinTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L47)
keeps a fixed-capacity ring of completed buy/sell volume-imbalance buckets.
[`ToxicityAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L351)
combines one trade's side-aware markout, same-side quote fade, a supplied VPIN
value, and a supplied trade-intensity score. These values are analytical
proxies; they do not establish venue aggressor truth or trigger risk controls.

The types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Prices
and quantities use the host's integer scales. Basis-point values use 10,000 as
100%; timestamps are in nanoseconds.

## Fixed-capacity VPIN-style buckets

[`VpinTracker<N>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L45)
uses a compile-time capacity `N`, defaulting to 32 completed buckets. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L63) constructor
requires positive bucket volume and nonzero capacity; invalid values return
[`AnalyticsError::InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20).
The configured [`bucket_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L48)
is readable through [`bucket_volume()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L119).

Pass trades using [`on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L78).
It reads the [`TradeContext::aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L136)
and [`qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L131):
`Side::Ask` contributes to the implementation's buy volume, and `Side::Bid`
contributes to its sell volume. When their combined open volume reaches the
configured bucket size, the tracker records the absolute difference between
buy and sell volume, advances the ring, and clears the open bucket. It closes
at most one bucket per trade and discards volume above the bucket threshold
rather than carrying it into another bucket. Large trades therefore do not
split into multiple volume buckets.

[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L93) returns a
[`VpinSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L16) with
[`bucket_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L17),
[`current_bucket_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L18),
[`vpin_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L19), and
[`toxicity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L20), read by
[`bucket_count()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L23),
[`current_bucket_volume()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L30),
[`vpin_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L35), and
[`toxicity_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L40).
The current open bucket is not included in VPIN. Both completed-bucket outputs
are equal in this implementation. After `N` buckets, only the most recent `N`
bucket imbalances remain in the ring.

The tracker does not expose reset or event-history methods. Start a new tracker
for a fresh window. Ensure the sum of accumulated buy and sell quantity fits in
`i64`; component counters saturate, but the
[`current_bucket_volume()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L124)
getter adds the two counters directly.

## Per-observation toxicity analysis

[`ToxicityConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L140)
contains thresholds for [`markout_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L141),
[`quote_fade_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L142),
[`vpin_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L143),
and [`intensity_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L144).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L154) requires every
threshold to be from 1 through 10,000 bps. The
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L200)
thresholds are 10, 2,500, 7,000, and 7,000 bps respectively. Accessors are
[`markout_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L180),
[`quote_fade_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L185),
[`vpin_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L190),
and [`intensity_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L195).

[`ToxicityInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L213)
contains a [`trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L214),
[`future_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L215),
pre-trade [`pre_bid_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L216)
and [`pre_ask_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L217),
post-trade [`post_bid_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L218)
and [`post_ask_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L219),
[`vpin_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L220), and
[`trade_intensity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L221).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L233)
constructor requires a positive future midpoint, nonnegative quote quantities,
and supplied VPIN and intensity values no greater than 10,000. It does not
require these values to come from the same timestamp or source. Read the input
through [`trade()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L266),
[`future_midpoint()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L271),
[`pre_bid_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L276),
[`pre_ask_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L281),
[`post_bid_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L286),
[`post_ask_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L291),
[`vpin_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L296), and
[`trade_intensity_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L301).
The nested [`TradeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L94)
validates its own positive price and quantity and nonzero timestamp.

Create [`ToxicityAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L351)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L357), or use
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L415), then call
[`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L367). The
analyzer is immutable and evaluates one input at a time. Its
[`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L362) returns the
threshold set.

[`ToxicitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L308)
contains [`post_trade_markout_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L309),
[`adverse_selection_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L310),
[`quote_fade_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L311),
[`informed_flow_proxy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L312),
[`toxic_flow_burst`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L313),
and [`toxicity_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L314).
Read these values using
[`post_trade_markout_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L319),
[`adverse_selection_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L324),
[`quote_fade_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L329),
[`informed_flow_proxy_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L334),
[`toxic_flow_burst()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L339),
and [`toxicity_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/toxicity.rs#L344).

The evaluation rules are:

1. The side-aware post-trade markout compares trade price with the supplied
   future midpoint. The sign convention follows
   [`side_aware_price_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L162):
   Ask uses future midpoint minus trade price; Bid uses trade price minus
   future midpoint.
2. Quote fade compares pre- and post-trade quantity on the trade's same side.
   It is `(pre_qty - post_qty) / pre_qty` in bps; a zero pre-trade quantity
   yields zero, and increased depth can yield a negative result.
3. The adverse-selection score, quote-fade score, VPIN score, and intensity
   score each divide their nonnegative input by the corresponding configured
   threshold and cap at 10,000. The informed-flow proxy is the integer average
   of these four scores.
4. `toxic_flow_burst` requires markout at or above threshold **and** at least
   one of VPIN, quote fade, or intensity at or above its threshold.
5. The aggregate toxicity score is the larger of the informed-flow proxy and
   adverse-selection score.

The domain [`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24) comments
describe Bid as bid/buy and Ask as ask/sell, while the score direction is
defined by the exact formulas above. Confirm provider aggressor-side mapping
before treating positive markout or VPIN labels as buy/sell truth.

## Example

This copyable example follows
[`toxicity_analyzer_detects_adverse_burst_and_quote_fade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L336):

```rust
use of_analytics::{
    TradeContext, ToxicityAnalyzer, ToxicityConfig, ToxicityInput,
};
use of_core::Side;

let config = ToxicityConfig::new(20, 3_000, 7_000, 6_000)?;
let analyzer = ToxicityAnalyzer::new(config);
let trade = TradeContext::new(100_000, 10, Side::Ask, 1)?;
let input = ToxicityInput::new(
    trade,
    100_500, // future midpoint
    1_000,   // pre-trade bid depth
    1_000,   // pre-trade ask depth
    1_000,   // post-trade bid depth
    500,     // post-trade ask depth
    8_000,   // VPIN in bps
    7_000,   // trade intensity in bps
)?;

let result = analyzer.evaluate(input);
assert_eq!(result.post_trade_markout_bps(), 50);
assert_eq!(result.quote_fade_bps(), 5_000);
assert!(result.toxic_flow_burst());
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related references

VPIN depends on caller classification, bucket sizing, and fixed capacity. The
toxicity analyzer consumes supplied VPIN and intensity rather than connecting
to a tracker, so the application owns synchronization and sample alignment.
Neither API should be interpreted as an exchange-certified measure or used as
an automatic trading decision without separate validation.

- [Market and execution quality](market-and-execution-quality.md) documents
  quote and fill measurements used by related quality analyses.
- [Volatility and noise](volatility-and-noise.md) documents the separate
  rolling price-return estimator.
