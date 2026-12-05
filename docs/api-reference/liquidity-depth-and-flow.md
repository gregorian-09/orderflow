# Liquidity Depth and Flow

The depth and flow APIs answer different questions about displayed liquidity.
[`LiquidityDepthAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/depth.rs#L15)
measures a supplied book snapshot: how much size is visible, how it is
distributed across levels, and how much of a target quantity can be swept.
[`LiquidityFlowTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L319)
accumulates supplied add, removal, and traded-quantity events to summarize
pressure, replenishment, and depletion. Neither API owns the source book or
decides whether to place an order.

Input prices and quantities are integer host-defined units. The calculations
do not know tick size, symbol identity, venue, or whether events from different
books were mixed; keep each calculation scoped to one consistent instrument
and feed.

## Analyze a book snapshot

Pass borrowed [`BookLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L65)
slices for bids and asks. Each level has an index
([`level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L67)), integer
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L69), and nonnegative
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L71). The analyzer checks
that both slices are nonempty, every supplied price is positive, every size is
nonnegative, the configured level count is nonzero, and `target_qty` is not
negative. Failure returns
[`AnalyticsError::InvalidDepth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L22).
The input checks do not verify price ordering or consecutive level indices.

Construct [`LiquidityDepthAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/depth.rs#L15)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/depth.rs#L21), which stores
the number of levels to include in depth-shape measures. A zero level count is
rejected when [`analyze`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/depth.rs#L37)
is called. If the count exceeds either slice length, the common per-level
summaries use the available minimum number of levels. All supplied levels are
still validated. Sweepable quantity is calculated over the full supplied side
slice, even when it contains more levels than the configured depth count.

[`analyze`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/depth.rs#L37) returns a
[`LiquidityDepthSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L16)
with these measurements:

| Snapshot method | Meaning |
| --- | --- |
| [`levels_used`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L35) | Number of leading levels used per side for depth shape calculations. |
| [`top_bid_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L40), [`top_ask_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L45) | Size at the first supplied bid and ask levels. |
| [`bid_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L50), [`ask_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L55) | Saturating sum of size across the configured leading levels. |
| [`proportional_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L60) | `(bid_depth - ask_depth) / total_depth`, scaled to basis points; positive means more bid size. |
| [`depth_slope_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L65), [`depth_convexity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L70) | Simple level-size slope and second-difference curvature proxies. |
| [`book_pressure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L75) | Distance-weighted bid-minus-ask size pressure; nearer levels receive larger weights. |
| [`sweepable_buy_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L81), [`sweepable_sell_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L87) | Ask-side quantity available to a buy and bid-side quantity available to a sell, capped at the target quantity. |
| [`buy_sweepability_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L92), [`sell_sweepability_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L97) | Fraction of target quantity available on that side, capped at 10,000 bps. |
| [`sweepability_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L102) | The lower of buy- and sell-side sweepability. |

A zero `target_qty` is valid and produces 10,000 bps sweepability on both
sides. Integer division truncates fractional basis points. When a shape
measure lacks enough levels (slope requires at least two; convexity at least
three), its helper returns zero. The slope proxy compares the combined outer
and top sizes relative to top size in
[`depth_slope_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L44).
Convexity is the second difference between top, middle, and outer combined
sizes relative to middle size in
[`depth_convexity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L57).
Distance-weighted pressure uses a descending integer weight per level in
[`book_pressure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L79).
Summations use saturating arithmetic.

```rust
use of_analytics::LiquidityDepthAnalyzer;
use of_core::BookLevel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bids = [
        BookLevel { level: 0, price: 499_975, size: 100 },
        BookLevel { level: 1, price: 499_950, size: 80 },
    ];
    let asks = [
        BookLevel { level: 0, price: 500_025, size: 120 },
        BookLevel { level: 1, price: 500_050, size: 90 },
    ];

    let depth = LiquidityDepthAnalyzer::new(2).analyze(&bids, &asks, 150)?;
    assert_eq!(depth.bid_depth(), 180);
    assert_eq!(depth.ask_depth(), 210);
    assert_eq!(depth.sweepable_buy_qty(), 150);
    assert!(depth.proportional_imbalance_bps() < 0);
    Ok(())
}
```

The slices are borrowed only for the calculation. The analyzer does not copy,
retain, sort, or modify them.

## Record liquidity flow

[`LiquidityFlowEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L109)
represents one book-side observation with a
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L110),
[`added_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L111),
[`removed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L112),
[`traded_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L113),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L114).
Create one with [`LiquidityFlowEvent::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L124).
All quantities must be nonnegative, the timestamp must be nonzero, and at
least one quantity must be nonzero. Invalid events return
[`InvalidDepth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L22).
Read event values through [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L152),
[`added_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L157),
[`removed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L162),
[`traded_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L167),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L172).

[`LiquidityFlowConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L179)
has a [`window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L180),
[`drought_replenishment_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L181),
and [`drought_min_depletion_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L182).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L197) rejects a
zero window, a threshold above 10,000 bps, or a negative minimum depletion.
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L228) uses a
one-second window, 2,500 bps replenishment threshold, and minimum depletion
quantity of one. Access configured values with [`window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L213),
[`drought_replenishment_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L218),
and [`drought_min_depletion_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L223).

Construct [`LiquidityFlowTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L319)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L334) or
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L444), record
events using [`on_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L355),
and read a [`LiquidityFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L240)
using [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L376).
The tracker is allocation-free and accumulates until
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L422).
Despite the `window_ns` name, it does not evict old events: the window caps the
elapsed-time denominator used for rates, while quantity totals include every
event since the last reset.

The snapshot reports event count
([`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L257)),
[`elapsed_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L262),
bid/ask additions, depletion, and traded totals, plus
[`order_flow_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L297),
[`replenishment_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L302),
[`depletion_rate_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L307),
and [`liquidity_drought`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L312).
The imbalance numerator treats bid additions, ask removals, and ask trades as
upward pressure; ask additions, bid removals, and bid trades are downward
pressure. The score is their signed difference divided by total pressure, in
basis points. Replenishment sums additions on both sides. Depletion sums
removals and traded quantities on both sides. Drought is true when depletion
meets the minimum and replenishment is strictly below the configured fraction
of depletion. Access the accumulated side totals through
[`bid_added_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L267),
[`ask_added_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L272),
[`bid_depleted_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L277),
[`ask_depleted_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L282),
[`bid_traded_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L287), and
[`ask_traded_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/liquidity.rs#L292).

The first event establishes the starting timestamp. Later timestamps update
the maximum observed time, so out-of-order events are accepted and do not move
the end timestamp backward. Elapsed time is the nonnegative observed span
capped at the configured window; if the span is zero (including an empty
tracker or one event), the configured window is used. Quantity and event
accumulations saturate rather than failing on overflow.

```rust
use of_analytics::{LiquidityFlowConfig, LiquidityFlowEvent, LiquidityFlowTracker};
use of_core::Side;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LiquidityFlowConfig::new(1_000_000_000, 2_500, 100)?;
    let mut flow = LiquidityFlowTracker::new(config);
    flow.on_event(LiquidityFlowEvent::new(Side::Bid, 100, 0, 0, 1)?);
    flow.on_event(LiquidityFlowEvent::new(Side::Ask, 0, 600, 50, 500_000_001)?);

    let snapshot = flow.snapshot();
    assert_eq!(snapshot.bid_added_qty(), 100);
    assert!(snapshot.liquidity_drought());
    flow.reset();
    assert_eq!(flow.snapshot().events(), 0);
    Ok(())
}
```

## Implementation tests

The crate's focused tests cover borrowed depth calculations,
shape/pressure/sweepability, invalid levels, and flow imbalance/rates/drought:
[`liquidity_depth_uses_borrowed_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L83),
[`liquidity_depth_reports_shape_pressure_and_partial_sweepability`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L125),
[`liquidity_depth_rejects_invalid_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L174),
and [`liquidity_flow_tracks_imbalance_rates_and_drought`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L193).

## See also

- [Market and execution quality](market-and-execution-quality.md) — quote
  freshness, spreads, slippage, and fill-quality measures.
- [Analytics feature schemas and vectors](analytics-feature-schemas.md) —
  stable feature identities and per-value quality.
