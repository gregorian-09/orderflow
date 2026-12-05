# Detailed Pattern Analysis

[`PatternDetailAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L523)
turns caller-assembled price-level and price-movement measurements into
iceberg, accumulation/distribution, stacked-imbalance, absorption, and
failed-breakout indicators. These are pattern proxies. The analyzer does not
inspect raw order events, infer participant intent, or confirm that hidden
orders exist.

The public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Depth
and executed quantity use host-defined units; values ending in `bps` use basis
points.

## Configure thresholds

[`PatternDetailConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L293)
contains [`iceberg_fill_multiple_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L294),
[`stacked_imbalance_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L295),
[`absorption_move_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L296),
and [`failed_breakout_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L297).
Create it using [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L307).
Only the stacked-imbalance threshold is validated, and it must not exceed
10,000 bps. The [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L345)
thresholds are 20,000, 7,000, 10, and 20 bps. Read values with
[`iceberg_fill_multiple_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L325),
[`stacked_imbalance_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L330),
[`absorption_move_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L335),
and [`failed_breakout_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L340).
The other thresholds may be zero; a zero threshold produces a zero ratio score
for that component.

## Supply observations

[`PatternDetailInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L358)
contains [`repeated_fills_at_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L359),
[`replenishments_at_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L360),
[`executed_at_level_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L361),
[`displayed_at_level_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L362),
[`stacked_imbalance_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L363),
[`stacked_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L364),
[`absorbed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L365),
[`absorption_price_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L366),
[`breakout_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L367),
[`reversal_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L368),
and [`signed_accumulation_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L369).
Construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L381).
Executed, displayed, and absorbed quantities must be nonnegative; stacked
imbalance must be at most 10,000 bps. The other movement and level-count values
are not range-checked. Accessors link to
[`repeated_fills_at_level()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L417),
[`replenishments_at_level()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L422),
[`executed_at_level_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L427),
[`displayed_at_level_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L432),
[`stacked_imbalance_levels()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L437),
[`stacked_imbalance_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L442),
[`absorbed_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L447),
[`absorption_price_move_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L452),
[`breakout_move_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L457),
[`reversal_move_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L462),
and [`signed_accumulation_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L467).

## Evaluate indicators

Create the analyzer with
[`PatternDetailAnalyzer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L529)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L601), inspect
thresholds with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L534),
and call [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L539).
The calculation is stateless. It uses these component rules:

- Iceberg risk is the integer mean of executed/displayed quantity relative to
  the configured fill multiple, repeated fills relative to five, and
  replenishments relative to three. A zero displayed quantity is treated as
  one for division.
- Hidden accumulation equals iceberg risk for positive signed accumulation;
  hidden distribution equals iceberg risk for negative signed accumulation.
  Both are zero when the signed quantity is zero or has the opposite sign.
- Stacked-imbalance risk is the mean of level count relative to three and
  imbalance relative to its configured threshold.
- Absorption strength is the mean of absorbed/displayed quantity and the
  inverse of normalized absorption price-move score. Zero displayed quantity
  is treated as one.
- Failed-breakout risk is the mean of breakout and reversal move scores against
  the same configured threshold.

Ratio scores cap at 10,000 bps and integer means truncate remainders.
[`PatternDetailSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L474)
stores [`iceberg_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L475),
[`hidden_accumulation_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L476),
[`hidden_distribution_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L477),
[`stacked_imbalance_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L478),
[`absorption_strength_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L479),
[`failed_breakout_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L480),
and [`overall_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L481).
The [`iceberg_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L484),
[`hidden_accumulation_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L491),
[`hidden_distribution_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L496),
[`stacked_imbalance_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L501),
[`absorption_strength_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L506),
[`failed_breakout_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L511),
and [`overall_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L516)
methods expose them. Overall risk is the maximum component, not a combined
average.

## Example

This example matches the source test
[`pattern_detail_analyzer_detects_iceberg_and_failed_breakout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L966):

```rust
use of_analytics::{PatternDetailAnalyzer, PatternDetailInput};

let input = PatternDetailInput::new(
    8,      // repeated fills at level
    4,      // replenishments at level
    1_000,  // executed quantity at level
    100,    // displayed quantity at level
    4,      // stacked imbalance levels
    8_000,  // stacked imbalance score
    500,    // absorbed quantity
    2,      // price move while absorbing
    30,     // breakout move
    35,     // reversal move
    1_000,  // positive accumulation quantity
)?;
let result = PatternDetailAnalyzer::default().evaluate(input);

assert!(result.iceberg_risk_bps() > 0);
assert!(result.hidden_accumulation_bps() > 0);
assert_eq!(result.hidden_distribution_bps(), 0);
assert_eq!(result.stacked_imbalance_risk_bps(), 10_000);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related reference

The analyzer calculates scores from pre-aggregated evidence; callers decide
how to identify levels, count repeated fills, define accumulation windows, and
measure breakouts. It cannot establish that an iceberg or hidden participant
exists. For broader event-count and price-movement risk scores, see
[pattern-risk classification](pattern-risk-classification.md).
