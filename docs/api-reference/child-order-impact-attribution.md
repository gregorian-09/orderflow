# Child-Order Impact Attribution

[`ChildOrderImpactAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L600)
compares a child fill and the observed midpoint path with the parent order's
size. It returns one deterministic attribution snapshot. It does not aggregate
multiple child orders, infer event timestamps, estimate venue behavior, or
choose an execution schedule. Callers provide the marks and decide how to
aggregate results across children.

The analyzer and its data types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Price
values use the host's integer price scale. Reported basis-point values are
relative to the arrival midpoint and use integer arithmetic.

## Inputs

[`ChildOrderImpactContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L466)
contains [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L467),
[`parent_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L468),
[`child_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L469),
[`arrival_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L470),
[`child_fill_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L471),
[`post_child_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L472),
and [`final_midpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L473).
The values are available through [`side()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L514),
[`parent_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L519),
[`child_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L524),
[`arrival_midpoint()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L529),
[`child_fill_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L534),
[`post_child_midpoint()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L539),
and [`final_midpoint()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L544).
The constructor
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L483) rejects a
non-positive parent or child quantity, a child larger than its parent, or any
non-positive price. It returns
[`AnalyticsError::InvalidTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L20)
for these inputs. There is no timestamp or duration field; the caller defines
the observation horizon through the supplied post-child and final marks.

The analyzer's signed-price convention follows its implementation: for
[`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28) it calculates
observed price minus reference price; for
[`Side::Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26) it calculates
reference price minus observed price. The domain enum comments describe Bid as
the bid/buy side and Ask as the ask/sell side, so confirm that your feed's side
mapping agrees with this analyzer convention before interpreting the sign.

## Evaluation and outputs

Call [`ChildOrderImpactAnalyzer::evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L604)
with a validated context. It returns a
[`ChildOrderImpactSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L551)
contains [`child_participation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L552),
[`child_slippage_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L553),
[`instantaneous_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L554),
[`permanent_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L555),
[`temporary_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L556),
[`impact_decay_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L557),
and [`attributed_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L558).
Read them with [`child_participation_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L561),
[`child_slippage_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L568),
[`instantaneous_impact_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L573),
[`permanent_impact_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L578),
[`temporary_impact_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L583),
[`impact_decay_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L588),
and [`attributed_impact_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L593).

The implementation computes each field as follows:

- [`child_participation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L552)
  is child quantity divided by parent quantity, capped at 10,000 bps. The
  constructor already ensures the child does not exceed the parent. The ratio
  uses [`ratio_bps_i64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L115).
- [`child_slippage_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L553)
  is the side-adjusted move from arrival midpoint to child
  fill price. It is positive when price moves upward for `Side::Ask` or
  downward for `Side::Bid`; the side-mapping caveat above applies.
- [`instantaneous_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L554)
  is the side-adjusted move from arrival midpoint to
  the post-child midpoint.
- [`permanent_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L555)
  is the side-adjusted move from arrival midpoint to the
  final midpoint.
- [`temporary_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L556)
  is child slippage minus permanent impact.
- [`impact_decay_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L557)
  is instantaneous impact minus permanent impact.
- [`attributed_impact_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/impact.rs#L558)
  is child slippage multiplied by child participation.

The side adjustment comes from
[`side_aware_price_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L162):
it computes observed minus reference for `Side::Ask`, and reference minus
observed for `Side::Bid`, then normalizes by the reference price using
[`price_to_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L362).
Calculated values can be negative. Differences between components are signed
and should not be clamped when interpreting the returned snapshot.

## Example

This example uses the inputs covered by the source test
[`child_order_impact_attribution_is_side_aware`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L280).
The timestamps are deliberately absent: the chosen marks define the observation
points.

```rust
use of_analytics::{ChildOrderImpactAnalyzer, ChildOrderImpactContext};
use of_core::Side;

let context = ChildOrderImpactContext::new(
    Side::Ask,
    1_000,   // parent quantity
    100,     // this child quantity
    100_000, // arrival midpoint
    100_500, // child fill price
    100_800, // midpoint immediately after this child
    100_200, // midpoint at the caller's final mark
)?;
let impact = ChildOrderImpactAnalyzer::evaluate(context);

assert_eq!(impact.child_participation_bps(), 1_000);
assert_eq!(impact.child_slippage_bps(), 50);
assert_eq!(impact.instantaneous_impact_bps(), 80);
assert_eq!(impact.permanent_impact_bps(), 20);
assert_eq!(impact.temporary_impact_bps(), 30);
assert_eq!(impact.impact_decay_bps(), 60);
assert_eq!(impact.attributed_impact_bps(), 5);
# Ok::<(), of_analytics::AnalyticsError>(())
```

For a sell-side example, use [`Side::Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26)
and prices below the arrival midpoint. The source test verifies that a move
from `100_000` to a `99_500` fill produces positive 50 bps of side-adjusted
slippage.

## Limits and related APIs

Each call describes one child in isolation. It does not know whether other
children overlap in time, whether marks are synchronized, or whether the final
mark is an appropriate benchmark. The caller must use a consistent price scale,
choose comparable observation horizons, and avoid double-counting parent
impact when combining child snapshots.

- [Market impact and pre-trade estimation](market-impact-and-estimation.md)
  documents cumulative observed impact and calibrated pre-trade estimates.
- [Market and execution quality](market-and-execution-quality.md) documents
  benchmark-relative fill quality and adverse selection.
