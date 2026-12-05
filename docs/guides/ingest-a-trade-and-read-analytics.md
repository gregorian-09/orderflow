# Ingest a Trade and Read Analytics

Use the core accumulator when your application already owns its feed, event
loop, and lifecycle. It accepts normalized trades and maintains in-memory
session analytics without opening a connection or writing to storage.

In a Rust project, add `of_core` using the package version for the Orderflow
release you are integrating. Crates can have independent version lines, so
select versions from that release's package matrix rather than copying a
workspace version into every dependency. The example uses
[`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15),
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93),
[`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24), and
[`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22).
The input is applied through
[`AnalyticsAccumulator::on_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L71);
then [`AnalyticsAccumulator::snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L170)
and [`AnalyticsAccumulator::derived_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L175)
return the current values.

```rust
use of_core::{AnalyticsAccumulator, Side, SymbolId, TradePrint};

fn main() {
    let symbol = SymbolId {
        venue: "SIM".to_owned(),
        symbol: "ES".to_owned(),
    };
    let mut analytics = AnalyticsAccumulator::default();

    let trade = TradePrint {
        symbol,
        price: 5_000,
        size: 2,
        aggressor_side: Side::Ask,
        sequence: 1,
        ts_exchange_ns: 1_000_000_000,
        ts_recv_ns: 1_000_000_010,
    };
    analytics.on_trade(&trade);

    let snapshot = analytics.snapshot();
    let derived = analytics.derived_snapshot();
    println!(
        "trades={} volume={} last_price={}",
        derived.trade_count,
        derived.total_volume,
        snapshot.last_price,
    );
}
```

Expected output:

```text
trades=1 volume=2 last_price=5000
```

The trade's [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L97),
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L99),
[`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L101),
[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L103),
[`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L105), and
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L107) fields are
declared on [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93). Price and size
are integer values whose scale comes from your instrument convention; the
example does not assign them a currency or decimal scale. Timestamps are
nanoseconds, and the sequence is only an example value, not evidence of source
continuity.

The accumulator currently maps [`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28)
to buy volume and positive delta, while the short [`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24)
comments describe Ask as the sell side. Verify this
mapping against your provider before using directional analytics; the mismatch
is documented in [Trades, Book Updates, and Book Snapshots](../concepts/trades-books-and-snapshots.md).

Use the runtime instead when you want Orderflow to poll an adapter, maintain
per-symbol book state, and orchestrate signals. Continue to [Evaluate a Signal](evaluate-a-signal.md)
or [Add a Market-Data Adapter](add-a-market-data-adapter.md).
