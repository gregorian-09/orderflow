# Core Domain Values

`of_core` defines provider-neutral market identities, normalized event values,
and snapshot data shared by adapters, runtime, persistence, and analytics.
These types carry values and source context; they do not infer instrument
scales, validate venue sequence continuity, or decode provider messages.

## Symbols and sides

[`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15) identifies a
market-data instrument with a venue string and venue-specific symbol string.
The public [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L17) and
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L19) fields participate
in equality and hashing. Supply canonical values consistently: the type does
not normalize case, aliases, contract months, or separators.

[`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24) has two variants:
[`Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26) and
[`Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28). The enum's comments
describe quote sides as bid/buy and ask/sell. In contrast,
[`AnalyticsAccumulator::on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L71)
currently counts `Ask` aggressor volume as buy volume and `Bid` as sell volume.
Adapters must follow the actual venue convention carefully; this inconsistency
in the current contract requires resolution before relying on directional
volume across providers.

## Trades

[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) represents one
normalized trade. Its fields are public:

| Field | Contract |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L95) | Market-data identity for this print. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L97) | Signed 64-bit integer in a host/provider-defined price scale. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L99) | Signed 64-bit integer in a host/provider-defined quantity scale. The type itself does not enforce positivity. |
| [`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L101) | Side assigned by the source mapping; analytics currently interprets `Ask` as buy volume and `Bid` as sell volume. |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L103) | Source sequence when available; it is not a timestamp. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L105) | Exchange event timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L107) | Local receive timestamp in nanoseconds. |

The type is a data contract, not a validator. Provider adapters or host
ingestion code must normalize the values, preserve their meaning, and apply
sequence and quality policy before downstream analytics use them. Integer
prices and quantities have no universal decimal scale; see
[Symbols, Prices, Quantities, and Time](../concepts/symbols-prices-quantities-time.md).

## Book updates and snapshots

[`BookAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L33) describes the
operation: [`Upsert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L35) inserts
or replaces a level and [`Delete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L37)
removes one. [`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42)
is one incremental update with these fields:

| Field | Contract |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L44) | Instrument whose book is changing. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L46) | Bid or ask book side. |
| [`level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L48) | Level index from the top of book, as defined by the source mapping. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L50) | Integer price in the integration's scale. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L52) | Integer quantity in the integration's scale. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L54) | Upsert or delete behavior. |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L56) | Venue/source sequence when available. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L58) | Source event timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L60) | Local receive timestamp in nanoseconds. |

[`BookLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L65) holds a
materialized level's [`level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L67),
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L69), and
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L71).
[`BookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L76) groups a
symbol's bid and ask vectors with last-update metadata:
[`bids`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L80) and
[`asks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L82) are ordered by level;
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L84),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L86), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L88) describe the
last applied update. Constructing a snapshot value does not certify that the
venue book is complete or synchronized.

## Analytics snapshots

[`AnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L112) is the
accumulator's primary session output:

| Field | Meaning |
| --- | --- |
| [`delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L114) | Current session buy volume minus sell volume, according to the current side mapping. |
| [`cumulative_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L116) | Running directional volume total; `reset_session_delta` preserves it. |
| [`buy_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L118) / [`sell_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L120) | Directional volumes assigned from `aggressor_side`. |
| [`last_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L122) | Price from the most recently applied trade. |
| [`point_of_control`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L124) | Profile price with the greatest accumulated volume. Ties select the higher price. |
| [`value_area_low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L126) / [`value_area_high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L128) | Bounds of the accumulator's 70% volume area, expanded outward from the point of control. |

[`DerivedAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L133)
adds [`total_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L135),
[`trade_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L137),
integer [`vwap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L139),
[`average_trade_size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L141), and
[`imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L143).
[`SessionCandleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L148)
contains [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L150),
[`high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L152),
[`low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L154),
[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L156),
[`trade_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L158), and the
first/last exchange timestamps
([`first_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L160),
[`last_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L162)).
[`IntervalCandleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L167)
contains [`window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L169),
rolling-window [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L171),
[`high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L173),
[`low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L175),
[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L177),
[`trade_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L179),
[`total_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L181),
[`vwap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L183), and the first/last
exchange timestamps
([`first_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L185),
[`last_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L187)).
Their exact computation and empty-window behavior are documented with
[`AnalyticsAccumulator`](analytics-accumulator.md).

[`CompletedBar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L192) is the
output shape for optional fixed-interval tickbars. It carries a start
[`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L194), OHLC fields,
[`volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L204),
[`tick_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L206), and
[`vwap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L208). Its
[`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L196),
[`high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L198),
[`low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L200), and
[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L202) are prices in the
same integer scale as the input trades. It is only produced
when the `of_core/tickbar` feature is enabled.

[`BookAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L213)
contains [`best_bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L215),
[`best_ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L217),
[`quoted_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L219),
[`relative_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L221),
[`microprice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L223),
[`bid_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L225),
[`ask_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L227), and
[`depth_imbalance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L230). See
[`compute_book_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L238)
for its calculation rules. It takes the first bid/ask vector entries as best
prices, uses the inside sizes for microprice, sums all supplied sizes for
depth, and expresses relative spread and depth imbalance in integer basis
points. A missing side yields zero for calculations requiring both sides.

## Book utility functions

| Function | Behavior and edge cases |
| --- | --- |
| [`compute_book_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L238) | Computes best bid/ask, quoted spread, relative spread, microprice, depth, and imbalance. Relative spread is `(ask - bid) * 10_000 / mid`; microprice weights bid price by ask size and ask price by bid size; depth imbalance is `(bid depth - ask depth) * 10_000 / total depth`. Missing sides produce zero for metrics requiring both sides; empty depth produces zero imbalance. |
| [`compute_weighted_average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L302) | Positive `qty` walks asks (buy); negative `qty` walks bids (sell). Returns `None` for zero quantity or insufficient displayed size. The result is integer division in the input price scale; levels are consumed in vector order. |
| [`compute_depth_slope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L348) | Uses up to `levels` paired levels and averages bid/ask volume decay. Returns `0.0` with fewer than two paired levels. |
| [`compute_mid_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L379) | Averages the first bid and ask; returns `None` if either side is empty. |
| [`compute_effective_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L389) | Computes twice the absolute trade-to-mid difference in basis points. A zero mid returns zero; callers should supply a positive mid. |
| [`compute_realised_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L401) | Subtracts signed favorable mid movement from effective spread and floors the result at zero. |

These helpers operate on the supplied snapshot; they do not verify that levels
are sorted, sizes are positive, prices share a scale, or the snapshot is fresh.
Validate those conditions at the provider/runtime boundary when they matter to
the result.

## Constructing a normalized trade

This example constructs the public value only. The host supplies the scale,
timestamps, sequence, and provider-specific side mapping:

```rust
use of_core::{Side, SymbolId, TradePrint};

let trade = TradePrint {
    symbol: SymbolId {
        venue: "CME".to_owned(),
        symbol: "ESM6".to_owned(),
    },
    price: 5_250_000, // Example host-defined integer price units.
    size: 2,
    aggressor_side: Side::Ask, // Check the current directional mapping below.
    sequence: 42,
    ts_exchange_ns: 1_800_000_000_000_000_000,
    ts_recv_ns: 1_800_000_000_000_010_000,
};

assert_eq!(trade.sequence, 42);
```

## Related references

- [Trades, Book Updates, and Book Snapshots](../concepts/trades-books-and-snapshots.md)
- [Symbols, Prices, Quantities, and Time](../concepts/symbols-prices-quantities-time.md)
- [Market-data processing path](../architecture/market-data-processing-path.md)
- [Analytics accumulator API](analytics-accumulator.md)

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`BookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L76)

| Field | Meaning |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L78) | Snapshot symbol identity. |
