# Queue-Based Execution Decisions

[`QueueDecisionAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L564)
compares a passive execution estimate with simplified aggressive and
cancel/replace costs. It returns preference flags and component scores for the
host to interpret. It does not submit, cancel, or replace an order; it does not
know venue rules, actual fees, or future market outcomes.

This page builds on [queue position and fill estimates](queue-position-and-fill-estimates.md).
The API types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Rates and
price/economic inputs are expressed in basis points; queue quantities use the
host's quantity units.

## Decision thresholds

[`QueueDecisionConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L355)
stores [`min_fill_probability_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L356),
[`min_top_level_survival_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L357),
and [`max_wait_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L358).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L368);
probability thresholds must be at most 10,000 and maximum wait must be
nonzero, or construction returns
[`AnalyticsError::InvalidQueue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L30).
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L402) uses
5,000 bps for both minimum thresholds and a one-second maximum wait. Read
values through [`min_fill_probability_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L387),
[`min_top_level_survival_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L392),
and [`max_wait_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L397).

## Supply current economics

[`QueueDecisionInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L414)
combines a [`QueueFillSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L183)
with [`spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L416),
[`price_improvement_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L417),
[`maker_rebate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L418),
[`taker_fee_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L419),
[`adverse_selection_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L420),
[`urgency_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L421),
[`replace_price_improvement_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L422),
and [`replace_queue_loss_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L423).
The [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L434)
constructor validates only that urgency is at most 10,000 bps and replacement
queue loss is nonnegative. It does not check whether fees, spread, rebates, or
improvement values reflect a venue's actual schedule. Accessors are
[`snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L462),
[`spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L467),
[`price_improvement_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L472),
[`maker_rebate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L477),
[`taker_fee_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L482),
[`adverse_selection_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L487),
[`urgency_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L492),
[`replace_price_improvement_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L497),
and [`replace_queue_loss_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L502).

## Evaluate and interpret

Construct an analyzer with
[`QueueDecisionAnalyzer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L570)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L627), inspect
its configuration with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L575),
and call [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L580).
Evaluation is deterministic and does not mutate the analyzer or input.

[`QueueDecisionSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L509)
stores [`passive_edge_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L510),
[`aggressive_cost_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L511),
[`expected_wait_penalty_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L512),
[`queue_priority_loss_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L513),
[`cancel_replace_cost_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L514),
[`maker_taker_decision_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L515),
[`prefer_passive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L516), and
[`prefer_replace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L517).
Use the accessors
[`passive_edge_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L520),
[`aggressive_cost_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L527),
[`expected_wait_penalty_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L532),
[`queue_priority_loss_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L537),
[`cancel_replace_cost_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L542),
[`maker_taker_decision_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L547),
[`prefer_passive()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L552), and
[`prefer_replace()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L557).

The current implementation computes:

1. Wait penalty from expected time to fill, configured maximum wait, and
   urgency. A zero urgency gives zero penalty; an unknown/unbounded wait is
   treated as the maximum ratio. See
   [`wait_penalty_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L471).
2. Passive edge as spread plus passive price improvement plus maker rebate,
   less adverse selection and wait penalty.
3. Aggressive cost as taker fee plus half the spread, using integer division.
4. Replacement priority loss as replacement queue loss divided by the current
   total queue, capped at 10,000 bps. Replacement cost adds that loss and wait
   penalty, then subtracts replacement price improvement. See
   [`queue_priority_loss_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L490).
5. Decision score centered at 5,000 bps. Passive edge less aggressive cost is
   combined with half-weighted fill-probability and survival deviations from
   5,000, then half-weighted urgency; the result is clamped to 0..10,000. See
   [`maker_taker_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L500).

`prefer_passive` is true only when the score is at least 5,000 and both queue
fill and top-level survival meet configured minimum thresholds.
`prefer_replace` is true when replacement cost is negative and replacement
price improvement is positive. These booleans are independent; the API does not
select a single action among passive, aggressive, and replace.

## Example

This example follows the passing source case
[`queue_decision_prefers_passive_when_queue_is_healthy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L835):

```rust
use of_analytics::{
    QueueDecisionAnalyzer, QueueDecisionConfig, QueueDecisionInput,
    QueueFillConfig, QueueFillTracker, QueuePositionEstimate,
};

let fill_config = QueueFillConfig::new(5_000, 100, 1_000_000_000)?;
let estimate = QueuePositionEstimate::new(10, 10, 100, 1)?;
let queue = QueueFillTracker::new(fill_config, estimate).snapshot();
let config = QueueDecisionConfig::new(5_000, 5_000, 10_000_000_000)?;
let analyzer = QueueDecisionAnalyzer::new(config);
let input = QueueDecisionInput::new(queue, 10, 5, 1, 2, 1, 1_000, 0, 0)?;

let decision = analyzer.evaluate(input);
assert!(decision.prefer_passive());
assert!(!decision.prefer_replace());
assert_eq!(decision.aggressive_cost_bps(), 7);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related references

This score is a hand-built heuristic, not an expected-utility model or a
probability that the passive action will outperform. The caller supplies every
economic assumption and should validate units and market conventions before
comparing results. The analyzer returns preferences only; the execution host
must apply risk checks, venue rules, and order-state validation before acting.

- [Queue position and fill estimates](queue-position-and-fill-estimates.md)
  explains how the input queue snapshot is formed.
- [`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs#L1) owns execution-side
  submission, cancellation, and order state; this analytics package only
  returns a recommendation snapshot.
