# Market and Execution Quality

`of_analytics` provides two related but separate calculations. Market-quality
analytics compare one trade to a retained quote and optional later midpoint.
Execution-quality analytics compare one fill to caller-supplied decision,
arrival, and book benchmarks. Both return measurements; neither selects
benchmarks, validates venue identity, routes an order, or determines that a
fill is operationally acceptable.

All prices and quantities are integer values in host-defined units. The API
does not know a symbol's tick size or decimal scale. Timestamps are nanoseconds
and must share a clock domain for freshness comparisons to be meaningful.

## Build quote and trade contexts

[`QuoteContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L16)
contains a best [`bid_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L17),
[`ask_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L18),
their [`bid_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L19)
and [`ask_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L20),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L21).
Create it with [`QuoteContext::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L31).
The constructor requires positive prices with bid strictly below ask,
nonnegative quantities, and a nonzero timestamp; invalid inputs return
[`AnalyticsError::InvalidQuote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L18).
Zero displayed quantity is allowed.

Use [`bid_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L57),
[`ask_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L62),
[`bid_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L67),
[`ask_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L72),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L77)
to read its values. [`midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L82)
uses integer arithmetic, so an odd spread rounds down toward the bid;
[`quoted_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L87)
is ask minus bid.

[`TradeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L94)
holds [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L95),
positive [`qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L96),
the supplied [`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L97),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L98).
[`TradeContext::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L108)
rejects nonpositive price or quantity and a zero timestamp with
[`AnalyticsError::InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20).
Read values through [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L126),
[`qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L131),
[`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L136),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L141).
The side is [`Side::Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26) or
[`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28); the caller must
use the same side convention as the feed's trade classification.

## Measure a trade against the latest quote

[`MarketQualityTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L193)
stores only the most recently supplied quote. Construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L200), passing
[`max_quote_age_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L194),
then replace its quote with
[`on_quote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L213).
[`last_quote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L218)
returns a copy of the current quote context for diagnostics; it is `None`
until the first quote is supplied.
The freshness interval is inclusive: a quote is fresh when the measured age is
equal to the configured maximum and stale only when it is greater. The tracker
does not retain quote history or match quotes and trades by symbol; the host
must keep each tracker scoped to one instrument and supply aligned events.

[`evaluate_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L227)
requires a stored quote. If none exists, it returns
[`AnalyticsError::MissingQuote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L42).
Pass an optional future midpoint when it becomes available. The result is a
[`MarketQualitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L148):

| Measurement | Accessor and contract |
| --- | --- |
| Quoted spread in integer price units | [`quoted_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L159) |
| Quoted spread relative to midpoint in bps | [`quoted_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L164) |
| Effective spread in bps | [`effective_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L169); twice the side-adjusted distance between trade and quote midpoint |
| Realized spread in bps | [`realized_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L175); calculated from the supplied future midpoint, or zero when absent |
| Price improvement in bps | [`price_improvement_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L180); side-adjusted difference from the same-side quote touch |
| Quote freshness | [`stale_quote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L186); true when trade-minus-quote age exceeds the maximum |

Each bps value uses integer division by its reference price (midpoint or
benchmark) and truncates toward zero in [`price_to_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L362).
The tracker uses saturating timestamp subtraction; if a trade timestamp is
earlier than the quote timestamp, the calculated age is zero. A supplied
`future_midpoint` is used directly and is not validated by
[`evaluate_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L227),
so the host should only pass a valid midpoint from the intended outcome
horizon.

```rust
use of_analytics::{MarketQualityTracker, QuoteContext, TradeContext};
use of_core::Side;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut tracker = MarketQualityTracker::new(1_000_000);
    tracker.on_quote(QuoteContext::new(499_975, 500_025, 100, 120, 1_000)?);

    let trade = TradeContext::new(500_050, 10, Side::Ask, 1_500)?;
    let quality = tracker.evaluate_trade(trade, Some(500_075))?;

    assert_eq!(quality.quoted_spread(), 50);
    assert!(quality.effective_spread_bps() > 0);
    assert!(!quality.stale_quote());
    Ok(())
}
```

## Measure execution quality against benchmarks

[`ExecutionBenchmark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L270)
supplies an [`arrival_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L271),
[`decision_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L272),
strictly ordered [`best_bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L273)
and [`best_ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L274),
and optional [`future_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L275).
Create it with [`ExecutionBenchmark::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L285).
All required prices and any supplied future midpoint must be positive, and the
book must be unlocked (`best_bid < best_ask`); otherwise it returns
[`AnalyticsError::InvalidExecution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L40).
Read the values through [`arrival_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L315),
[`decision_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L320),
[`best_bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L325),
[`best_ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L330),
and [`future_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L335).

[`ExecutionQualityAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L385)::[`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L389)
combines a [`TradeContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L94)
with these benchmarks and returns an
[`ExecutionQualitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L342).
The returned [`implementation_shortfall_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L353)
is the same signed measure as
[`decision_slippage_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L363).
[`arrival_slippage_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L358)
uses the arrival midpoint. If no future midpoint is supplied,
[`adverse_selection_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L368)
is zero. [`trade_through`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L373)
is true only when the trade price is strictly beyond the same-side touch.

[`fill_quality_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L378)
starts at 10,000 and subtracts the positive portions of arrival slippage,
decision slippage, and adverse selection, capped at zero. It therefore remains
within 0..=10,000; favorable negative components do not raise the score above
10,000. The score is a deterministic summary of these inputs, not a calibrated
probability or a universal venue-quality rating.

```rust
use of_analytics::{ExecutionBenchmark, ExecutionQualityAnalyzer, TradeContext};
use of_core::Side;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fill = TradeContext::new(101_000, 10, Side::Ask, 1)?;
    let benchmark = ExecutionBenchmark::new(
        100_000,
        100_500,
        99_950,
        100_050,
        Some(100_750),
    )?;
    let quality = ExecutionQualityAnalyzer::evaluate(fill, benchmark);

    assert_eq!(quality.implementation_shortfall_bps(), quality.decision_slippage_bps());
    assert!(quality.trade_through());
    Ok(())
}
```

## Related implementation examples

The crate tests exercise spread/improvement, stale-quote detection, and buy/sell
benchmark scenarios in
[`market_quality_computes_spreads_and_improvement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L18),
[`market_quality_flags_stale_quote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L37),
[`execution_quality_scores_buy_fill_against_benchmarks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L52),
and [`execution_quality_scores_sell_price_improvement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L68).
These are implementation examples and regression cases; they do not establish
that the caller's chosen benchmark, side convention, or time horizon is
appropriate for a particular venue.

## See also

- [Analytics feature schemas and vectors](analytics-feature-schemas.md) —
  stable IDs, units, quality labels, and missing-value handling.
- [Signal replay validation](signal-replay-validation.md) — evaluate signal
  direction against a later markout horizon.
- [`of_analytics` public entry point](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L1)
  — feature profiles and crate boundaries.
