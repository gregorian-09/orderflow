# Store and Replay Market Data

Use [`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21)
when you want a simple file-backed JSONL history that is easy to inspect and
read back by venue and symbol. It stores normalized domain events; it does not
preserve the provider's original wire payload.

In a Rust project, add `of_core` and `of_persist` using the package versions for
the Orderflow release you are integrating. Crates can have independent version
lines; use that release's package matrix when writing `Cargo.toml`. The example
appends one
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93), then reads back
the trades for that venue and instrument.

```rust
use of_core::{Side, SymbolId, TradePrint};
use of_persist::RollingStore;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let store = RollingStore::new("./orderflow-data")?;
    let trade = TradePrint {
        symbol: SymbolId {
            venue: "SIM".to_owned(),
            symbol: "ES".to_owned(),
        },
        price: 5_000,
        size: 2,
        aggressor_side: Side::Ask,
        sequence: 1,
        ts_exchange_ns: 1_000_000_000,
        ts_recv_ns: 1_000_000_010,
    };

    store.append_trade(&trade)?;
    let stored_trades = store.read_trades("SIM", "ES")?;
    println!("stored trades={}", stored_trades.len());
    Ok(())
}
```

[`RollingStore::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L77)
opens or creates the selected root. Each
[`RollingStore::append_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L113)
appends one normalized trade record, and
[`RollingStore::read_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L156)
reads records for the requested venue and symbol. Re-running the snippet adds
another row; choose a new directory or apply your retention policy when that is
not desired.

## When to use a WAL

For higher-volume ordered capture, use the normalized
[`MarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L14) or bounded
writer APIs instead. [`MarketDataWal::open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L28),
[`MarketDataWal::append_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L76), and
[`MarketDataWal::replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L128) have explicit
record, sequence, bounds, and durability contracts; consult their configuration
before choosing sync and recovery behavior.

Reading persisted records does not by itself reconstruct runtime books, signal
state, or readiness. The host/runtime selects the recovery baseline, replays
the required events, validates state, and publishes fresh admission evidence.
See [Persistence, Replay, and Evidence](../concepts/persistence-replay-and-evidence.md)
for those boundaries.
