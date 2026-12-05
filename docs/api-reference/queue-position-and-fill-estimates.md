# Queue Position and Fill Estimates

The `of_analytics` queue model updates a caller-maintained estimate of a
passive order's place in the displayed queue. It calculates simple horizon fill
and depletion indicators from configured assumptions. It does not observe
venue-private priority, infer hidden orders, or guarantee execution.

The public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Quantities
use the host's integer quantity scale, and timestamps and horizons use
nanoseconds.

## Start from a queue estimate

[`QueuePositionEstimate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L29)
stores [`qty_ahead`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L30),
[`own_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L31),
[`total_queue_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L32),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L33). Create it
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L43); quantity
ahead must be nonnegative, own quantity positive, total queue at least quantity
ahead, and timestamp nonzero. Invalid input returns
[`AnalyticsError::InvalidQueue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L30).
Accessors of the same names link to the
[`qty_ahead()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L61),
[`own_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L66),
[`total_queue_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L71),
and [`ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L76)
implementations.

The constructor does not enforce `total_queue_qty >= qty_ahead + own_qty`.
Treat the initial estimate as application input and ensure its components come
from a consistent book and order snapshot.

## Configure the estimate

[`QueueFillConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L83)
contains [`cancel_ahead_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L84),
[`expected_depletion_per_sec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L85),
and [`horizon_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L86).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L96) constructor
requires cancellation allocation from 0 through 10,000 bps, a nonnegative
expected depletion rate, and a nonzero horizon. The values can be read from
[`cancel_ahead_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L112),
[`expected_depletion_per_sec()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L117),
and [`horizon_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L122).

The depletion rate is a caller-provided constant assumption. It is not learned
from the queue updates passed to the tracker.

## Apply queue updates

[`QueueUpdateKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L18)
classifies an update as [`Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L20),
[`Cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L22), or
[`Amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L24). The enum is
`#[non_exhaustive]`, so downstream Rust matches should include a fallback arm.

[`QueueFillUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L129)
stores [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L130),
[`qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L131),
[`total_queue_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L132),
and [`ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L133). Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L143) constructor
rejects negative update quantity, negative total queue, or a zero timestamp.
The fields are exposed through
[`kind()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L161),
[`qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L166),
[`total_queue_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L171),
and [`ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L176).

Create a [`QueueFillTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L244)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L255), passing a
configuration and starting estimate. Apply each event in order with
[`on_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L272); it mutates
the tracker and returns the resulting snapshot. The tracker does not validate
that event timestamps are monotonic. It records each accepted update's
timestamp as the latest timestamp, even if it is earlier than the previous one.

Update effects are specific to their kind:

- A `Trade` consumes estimated quantity ahead first, then reduces the local
  remaining quantity by any trade amount left over.
- A `Cancel` reduces quantity ahead by `qty * cancel_ahead_bps / 10_000`, using
  integer truncation. This is an assumed share of displayed cancels that were
  ahead of the local order.
- An `Amend` sets quantity ahead and `queue_loss_after_amend` to the update's
  `total_queue_qty`. This represents lost priority as a simple reset estimate;
  it is not a venue-specific amend rule.

All three paths then replace the tracked total queue and update timestamp with
those from the event. The implementation does not reconcile the new total
against quantity ahead plus own remaining quantity.

## Read a snapshot

[`QueueFillSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L183)
contains [`qty_ahead`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L184),
[`own_qty_remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L185),
[`total_queue_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L186),
[`fill_probability_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L187),
[`expected_time_to_fill_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L188),
[`queue_loss_after_amend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L189),
[`maker_taker_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L190),
[`top_level_survival_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L191),
and [`last_update_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L192).
Read them through the correspondingly named accessors:
[`qty_ahead()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L195),
[`own_qty_remaining()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L202),
[`total_queue_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L207),
[`fill_probability_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L212),
[`expected_time_to_fill_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L217),
[`queue_loss_after_amend()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L222),
[`maker_taker_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L227),
[`top_level_survival_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L232),
and [`last_update_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/liquidity/queue.rs#L237).

The fill probability uses expected depletion over the configured horizon,
divided by quantity ahead plus own remaining quantity, and capped at 10,000
bps. It is a ratio-based heuristic, not a calibrated probability distribution.
The expected time to fill divides needed quantity by configured depletion
rate; a zero rate returns `u64::MAX`, while no needed quantity returns zero.
`maker_taker_score_bps` currently equals `fill_probability_bps` exactly; it is
not a separately estimated maker-versus-taker comparison. Top-level survival
is calculated from the proportion of the current total queue estimated ahead
of the local order; zero or negative total queue returns zero.

## Example

The following flow is covered by
[`queue_fill_tracker_updates_on_trade_and_cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L801):

```rust
use of_analytics::{
    QueueFillConfig, QueueFillTracker, QueueFillUpdate, QueuePositionEstimate,
    QueueUpdateKind,
};

let config = QueueFillConfig::new(5_000, 100, 1_000_000_000)?;
let estimate = QueuePositionEstimate::new(100, 50, 200, 1)?;
let mut tracker = QueueFillTracker::new(config, estimate);

let after_trade = tracker.on_update(QueueFillUpdate::new(
    QueueUpdateKind::Trade, 40, 160, 2,
)?);
assert_eq!(after_trade.qty_ahead(), 60);
assert_eq!(after_trade.own_qty_remaining(), 50);
assert_eq!(after_trade.expected_time_to_fill_ns(), 1_100_000_000);

let after_cancel = tracker.on_update(QueueFillUpdate::new(
    QueueUpdateKind::Cancel, 20, 140, 3,
)?);
assert_eq!(after_cancel.qty_ahead(), 50);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Related reference

- [Queue-based execution decisions](queue-based-execution-decisions.md)
  documents the separate analyzer that consumes a queue snapshot and market
  conditions to recommend passive or aggressive behavior.
