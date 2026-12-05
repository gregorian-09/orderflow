# Analytics Accumulator

[`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22)
is the per-symbol mutable state machine in `of_core` that consumes normalized
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) values and
produces analytics snapshots. The runtime owns one accumulator per tracked
symbol. The accumulator does not ingest book updates, validate provider
sequences, or choose an instrument's price and quantity scale.

## Construction and state

The accumulator implements `Default` and has no public `new` constructor:

```rust
use of_core::AnalyticsAccumulator;

let mut analytics = AnalyticsAccumulator::default();
```

[`profile_level_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L61)
returns the number of distinct prices currently retained in the cumulative
volume profile. [`contains_profile_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L67)
checks whether a price already has a profile row. These read-only methods
support bounded-state admission; neither mutates the accumulator.

The accumulator retains at most [`MAX_SESSION_TRADES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/support/support.rs#L17)
(100,000) recent trade samples for rolling
interval queries and checkpoint retention. Session totals and the cumulative
profile are tracked separately. Once that sample limit is reached, the oldest
sample is removed; session count and turnover still include all accepted
trades.

## Applying a trade

[`on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L71) mutates
state in place and returns `()`. It updates last price, session OHLC/count and
timestamps, turnover, recent samples, volume profile, directional volumes,
delta, cumulative delta, POC, and value-area bounds. With the `tickbar` feature
enabled and an aggregator configured, it also forwards the trade to that
aggregator.

The method has no validation error result. It assumes the caller supplies
meaningful prices, nonnegative sizes, a correctly mapped side, and an event
ordering appropriate to the calculations. Validate inputs before applying
them. In particular, the `Side` variant comments and directional-volume
mapping currently disagree; see [Core Domain Values](core-domain-values.md).

## Reading snapshots

- [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L170)
  clones the primary [`AnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L112).
- [`derived_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L175)
  calculates total volume, trade count, integer VWAP, mean trade size, and
  imbalance in basis points. Empty volume produces zero for VWAP, mean size,
  and imbalance. Integer division truncates fractional values.
- [`session_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L202)
  clones the current session OHLC and time summary. Before a trade, its fields
  are zero-valued.
- [`interval_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L207)
  filters the retained recent samples against the last sample's exchange time
  minus `window_ns`. The cutoff is inclusive. The reported open and close
  follow retained insertion order, so chronological input is required for a
  time-ordered candle. With no retained trades it returns zero-valued fields
  and preserves the requested `window_ns`.

The rolling interval is bounded by the recent-sample retention limit, not by
the full session history. If the requested window extends beyond retained
history, the result contains only the samples still retained.

## Reset behavior

[`reset_session_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L149)
clears delta, directional session volume, session trade count/turnover, candle
state, and recent samples. It preserves cumulative delta, volume-profile
levels, last price, POC, and value-area bounds. The retained profile remains
cumulative across this reset.

[`reset_session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L160)
replaces the primary snapshot with its default and clears profile, count,
turnover, candle, and recent samples. Tickbar state is separate; use
[`reset_tickbar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L315)
when the optional aggregator must also be removed.

## Optional fixed-interval bars

Tickbar methods exist only with the `of_core/tickbar` Cargo feature, which is
disabled by default. Enable that feature in the dependency declaration to
compile these APIs.

[`with_tickbar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L260)
creates a default accumulator and tries to attach an aggregator for a positive
interval in nanoseconds. A nonpositive interval or an underlying builder error
silently leaves tickbar disabled; the current signature returns `Self`, not a
`Result`. Callers that require bars should verify availability through the
returned behavior before relying on it.

[`bar_series`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L276)
finalizes the current aggregator, converts bars to
[`CompletedBar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L192), and attempts
to create a fresh aggregator with the same interval. It returns `None` if no
aggregator exists or no bars completed. Calling it is a state transition: the
completed aggregation is consumed and collection continues from a new
aggregator. The API does not report a failure to rebuild that aggregator.

[`reset_tickbar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L315)
removes the tickbar aggregator and associated retention state; session
analytics remain intact.

## Checkpoint APIs

The accumulator also exposes checkpoint state types and methods through the
same module. Their schema, byte encoding, retention limits, validation errors,
and restore behavior have enough independent contracts to warrant a separate
page; see [Analytics Windows and Checkpoints](../concepts/analytics-windows-and-checkpoints.md)
for the current concepts overview.

## Example: apply a trade and query session values

```rust
use of_core::{AnalyticsAccumulator, Side, SymbolId, TradePrint};

let mut analytics = AnalyticsAccumulator::default();
let trade = TradePrint {
    symbol: SymbolId {
        venue: "CME".to_owned(),
        symbol: "ESM6".to_owned(),
    },
    price: 5_250_000,
    size: 2,
    aggressor_side: Side::Ask,
    sequence: 42,
    ts_exchange_ns: 1_800_000_000_000_000_000,
    ts_recv_ns: 1_800_000_000_000_010_000,
};

analytics.on_trade(&trade);

let current = analytics.snapshot();
let derived = analytics.derived_snapshot();
assert_eq!(current.last_price, 5_250_000);
assert_eq!(derived.trade_count, 1);
```

The example checks price and count only because directional volume depends on
the provider's aggressor-side mapping described above.

## Related references

- [Core Domain Values](core-domain-values.md)
- [Analytics windows and checkpoints](../concepts/analytics-windows-and-checkpoints.md)
- [Ingest a Trade and Read Analytics](../guides/ingest-a-trade-and-read-analytics.md)
- [Market-data processing path](../architecture/market-data-processing-path.md)
