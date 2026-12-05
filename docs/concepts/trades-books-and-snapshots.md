# Trades, Book Updates, and Book Snapshots

Orderflow distinguishes a trade that occurred from a mutation to a limit-order
book and from a materialized view of that book. These values answer different
questions and are not interchangeable.

## Trade print

[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) represents one
normalized trade observation. Its
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L95),
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L97),
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L99),
[`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L101),
[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L103),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L105), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L107) fields carry the
trade identity, values, side, and timestamps.
The adapter or host is responsible for mapping the
provider's message into these fields without losing the provider's meaning.

The core accumulator applies a trade to session analytics such as volume,
delta, price profile, and candle summaries. It does not validate a provider's
sequence continuity or build a book from the trade.

## Book update

[`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42) describes one
operation on one side and level of a book:

- [`BookUpdate.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L46),
  [`BookUpdate.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L50), and
  [`BookUpdate.size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L52) identify
  the level being changed.
- [`BookAction::Upsert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L35)
  inserts or replaces the level's price and size.
- [`BookAction::Delete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L37)
  removes a level.
- [`BookUpdate.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L48)
  identifies the level index from the top of book.
- [`BookUpdate.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L56)
  and its timestamps describe the update when the source provides them.

It is an incremental change. Correctly applying updates depends on the source's
ordering and snapshot rules. A stream of updates that begins mid-session may not
be enough to reconstruct the current book.

## Book snapshot

[`BookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L76) is a
materialized view containing bid and ask
[`BookLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L65) lists
for one symbol. Its [`bids`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L80),
[`asks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L82),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L84),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L86), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L88) fields describe
the current materialized view and last applied update. It lets a caller
inspect current runtime book state without replaying every update itself.
Snapshot completeness depends on the adapter/runtime's input and recovery
state; the existence of a snapshot value alone does not certify that all venue
levels or history are present.

## Runtime handling

The adapter hands normalized trades and book updates to the runtime as
[`RawEvent::Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L16)
and [`RawEvent::Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L14).
The runtime maintains per-symbol state:
trade events update analytics, while book events mutate the book used to create
snapshots. The runtime may also pass event quality information into signal
evaluation.

```mermaid
flowchart LR
    Trade["Trade record"] --> Accumulator["Analytics accumulator"] --> Analytics["Analytics snapshots"]
    Update["Book update"] --> State["Per-symbol book state"] --> Snapshot["Book snapshot"]
```

The two paths can be correlated by symbol and source context, but one does not
replace the other. A trade print does not update displayed depth, and a book
update does not itself record a trade or add traded volume.

## Side convention needs care

The current [`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24) comments
describe [`Side::Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26) as the
buy side and [`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28) as the
sell side, while [`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22)
maps [`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28) to buy volume
and [`Side::Bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L26) to sell volume. The
[`TradePrint.aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L101) field therefore
needs a precise provider mapping; do not infer its volume effect from the enum
name alone. This inconsistency should be reconciled in the API contract before
integrations rely on directional-volume semantics.
