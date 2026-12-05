# Rolling JSONL Store

[`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21) appends
normalized [`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42) and
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) events as human-readable
JSON Lines partitioned by venue, symbol, and stream. It is useful for local
capture, simple replay, audit inspection, and research workflows. The separate
WAL APIs provide checksummed binary framing, sequence integrity, and bounded
recovery reads when those guarantees are needed.

## Create and write

[`RollingStore::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L77)
creates the root directory. Attach optional
[`RetentionPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L12) with
[`with_retention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L86):
[`max_total_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L14) limits
aggregate files below the root and [`max_age_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L16)
removes files at or older than that age. A zero limit disables its pruning
dimension. Retention is evaluated after each append, so it is not a background
retention service.

Append domain values using
[`append_book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L92) and
[`append_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L113). Files
are stored at `<root>/<venue>/<symbol>/book.jsonl` and
`<root>/<venue>/<symbol>/trades.jsonl`. Each row carries schema version 1,
sequence, domain values, and exchange/receive timestamps. The readback records
expose the sequence and primary event data, but do not expose timestamps.

## Read and enumerate

[`read_books`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L134) and
[`read_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L156) decode one
stream. A missing stream returns an empty vector. Their range forms
[`read_books_in_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L142)
and [`read_trades_in_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L164)
apply optional inclusive sequence bounds. Use
[`read_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L180) to merge
the two kinds; [`StoredEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L58)
wraps [`Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L60) and
[`Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L62) variants, and
[`sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L67) returns
their shared sequence. Equal-sequence book records sort before trade records.
[`read_events_in_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L202)
combines merge and inclusive filtering.

Discover persisted directories through
[`list_venues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L216),
[`list_symbols`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L229), and
[`list_streams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L246). Results
are sorted; missing venue or symbol directories produce empty lists.

The public readback fields are direct: [`StoredBookEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L28)::[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L30),
[`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L32),
[`level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L34),
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L36),
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L38), and
[`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L40); and
[`StoredTradeEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L45)::[`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L47),
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L49),
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L51), and
[`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L53).

## Example

This example writes one trade and reads it back through the merged replay
interface. Use a unique writable directory for each independent workflow.

```rust
use of_core::{Side, SymbolId, TradePrint};
use of_persist::RollingStore;

let root = std::env::temp_dir().join("orderflow-jsonl-example");
let store = RollingStore::new(&root)?;
let trade = TradePrint {
    symbol: SymbolId { venue: "SIM".into(), symbol: "ES".into() },
    price: 5_000_000,
    size: 2,
    aggressor_side: Side::Bid,
    sequence: 7,
    ts_exchange_ns: 100,
    ts_recv_ns: 101,
};
store.append_trade(&trade)?;
let events = store.read_events("SIM", "ES")?;
assert_eq!(events.len(), 1);
assert_eq!(events[0].sequence(), 7);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Failure and durability behavior

Operations return [`PersistResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L39)
with [`PersistError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L11),
which currently wraps filesystem I/O errors. Appending writes a row and newline
to an append-opened file, then runs retention. Therefore an append can already
be present even when a later retention operation returns an error; callers
should not blindly retry as if the record were guaranteed absent. The JSONL
store does not expose per-append fsync configuration, checksums, or crash-tail
repair. Choose the [normalized WAL](runtime-persistence.md) and its bounded
reader when validated integrity and explicit durability policy are required.

The on-disk path uses venue and symbol components from the input domain value.
Treat those identifiers as trusted path components or validate them at the
application boundary. The store is a local persistence utility, not a
multi-process locking or authenticated storage service.
