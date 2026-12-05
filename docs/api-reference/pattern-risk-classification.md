# Pattern-Risk Classification

[`PatternRiskClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L231)
turns quote-event counts, trade activity, depth imbalance, price movement, and
execution-versus-depth context into bounded risk indicators. Names such as
spoofing or stop run identify indicator categories; the classifier does not
establish intent, infer hidden liquidity, or make an execution decision.

The API types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Price and
quantity values use host-defined units. Fields whose names end in `bps` are
basis-point-scaled inputs or scores; observation windows use nanoseconds.

## Provide liquidity context

[`PatternRiskLiquidity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L17)
contains [`executed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L18)
and [`displayed_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L19).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L28) constructor
requires both quantities to be nonnegative and otherwise returns
[`AnalyticsError::InvalidPattern`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L32).
Read values using [`executed_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L39)
and [`displayed_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L44).

## Build a bounded observation

[`PatternRiskInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L51)
contains [`quote_adds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L52),
[`quote_cancels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L53),
[`trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L54),
[`depth_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L55),
[`price_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L56),
[`liquidity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L57), and
[`window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L58).
Construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L68);
the window must be nonzero. The constructor does not constrain event counts or
the signed imbalance and price-move values. Accessors are
[`quote_adds()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L92),
[`quote_cancels()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L97),
[`trades()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L102),
[`depth_imbalance_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L107),
[`price_move_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L112),
[`executed_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L117),
[`displayed_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L122),
[`liquidity()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L127), and
[`window_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L132).

The classifier currently uses the counts and liquidity values directly; the
window is retained as input context but does not rescale any score. Normalize
counts to comparable windows before comparing observations from different
durations.

## Configure and classify

[`PatternRiskConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L139)
contains thresholds for [`high_order_to_trade_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L140),
[`high_cancel_ratio_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L141),
[`high_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L142),
[`high_price_move_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L143),
and [`high_quote_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L144).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L154) validates that
cancel ratio and imbalance thresholds are at most 10,000 bps. It does not
require the other thresholds to be positive. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L174)
uses thresholds 50,000, 8,000, 7,000, 25, and 1,000 respectively.

Create [`PatternRiskClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L231)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L237) or
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L285), then call
[`classify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L242). The
classifier derives five category scores:

- Spoofing/layering is the mean of normalized quote events per trade, cancel
  share of all quote events, and absolute depth imbalance.
- Quote stuffing is quote-event count divided by the configured event
  threshold.
- Stop-run risk is the mean of absolute price move versus threshold and
  executed quantity versus displayed depth.
- Absorption is the mean of execution-to-depth ratio and the inverse of the
  normalized absolute price-move score.
- Momentum ignition is the mean of normalized absolute price move and
  quote-events-per-trade scores.

Each ratio score is capped at 10,000 bps. A zero threshold yields zero for that
ratio score. Quote events are the saturating sum of additions and cancellations;
the quote-events-per-trade ratio uses at least one trade to avoid division by
zero. [`overall_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L194)
is the maximum of the five category scores, not their mean.

[`PatternRiskSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L188)
stores [`spoofing_layering_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L189),
[`quote_stuffing_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L190),
[`stop_run_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L191),
[`absorption_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L192),
[`momentum_ignition_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L193),
and [`overall_risk_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L194).
Read them through
[`spoofing_layering_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L197),
[`quote_stuffing_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L204),
[`stop_run_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L209),
[`absorption_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L214),
[`momentum_ignition_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L219),
and [`overall_risk_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/patterns.rs#L224).

## Example

This example corresponds to
[`pattern_risk_flags_layering_and_quote_stuffing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L910):

```rust
use of_analytics::{PatternRiskClassifier, PatternRiskInput, PatternRiskLiquidity};

let liquidity = PatternRiskLiquidity::new(10, 1_000)?;
let input = PatternRiskInput::new(
    800,       // quote additions
    900,       // quote cancellations
    10,        // trades
    8_000,     // signed depth imbalance
    5,         // signed price move
    liquidity,
    1_000_000, // observation window, ns
)?;
let result = PatternRiskClassifier::default().classify(input);

assert!(result.spoofing_layering_risk_bps() > 5_000);
assert_eq!(result.quote_stuffing_risk_bps(), 10_000);
assert_eq!(result.overall_risk_bps(), result.quote_stuffing_risk_bps());
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related references

These are heuristic risk indicators derived from aggregate counts and values.
They cannot prove spoofing, layering, stop runs, or intent. The input does not
contain event sequence, order identity, or per-level history. Use detailed
pattern measurements for additional book and execution context; see
[detailed pattern analysis](detailed-pattern-analysis.md).
