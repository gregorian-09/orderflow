# Symbols, Prices, Quantities, and Time

Market events need a stable instrument identity and numeric values whose units
the application understands. Orderflow carries these values through its
contracts; it does not infer an instrument's tick size, decimal scale, lot
size, or currency from an integer.

## Symbol identity

The market-data [`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15)
consists of a venue string and an instrument symbol
string:

```rust
use of_core::SymbolId;

let symbol = SymbolId {
    venue: "CME".to_owned(),
    symbol: "ESM6".to_owned(),
};
```

The venue and symbol strings must follow the convention used by the selected
adapter or host. Two names that look similar are not necessarily the same
instrument; canonicalization and mapping belong to the integration that knows
the venue's directory and contract rules. The identifier's
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L17) and
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L19) fields are the
components used for that mapping.

Execution uses a separate
[`ExecutionSymbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L17)
containing typed venue and
instrument identifiers. Do not assume a market-data
[`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15) can be passed
directly as an execution symbol without an explicit mapping.

## Prices and quantities

[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) stores signed
64-bit [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L97) and
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L99) values.
[`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42) has its own
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L50) and
[`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L52) fields. Their
interpretation depends on the source profile and host's instrument metadata.

Execution has distinct [`OrderPrice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L60)
and [`OrderQty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L41)
wrapper types around integer
values. Their constructors reject non-positive values, but the wrappers still
do not define tick size, currency, decimal places, or contract multiplier.
Convert between market-data and execution values only through an explicit
instrument-scale policy.

For example, if a host represents one price point as 10,000 integer units,
that scale must be documented and applied by the host or instrument profile.
The value `100` alone does not tell a reader whether it means 100 points, 0.01
currency units, or 100 ticks.

## Timestamps

Market-data trade and book types carry separate exchange and receive
timestamps, expressed in nanoseconds:

- [`TradePrint.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L105)
  is the source-reported event time.
- [`TradePrint.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L107)
  is the local receive time supplied by the adapter or host.

The values are useful for event ordering and latency calculations only when the
source clock and local clock semantics are understood. They may use different
clock origins and may have different accuracy. Do not subtract them as a valid
latency measurement unless the clocks and scales are compatible.

Market-data sequence fields identify source ordering where available. For
example, [`TradePrint.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L103)
and [`BookUpdate.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L56)
are not timestamps and must not be used as a substitute for event time.

## Before integrating a provider

Write down, per instrument or profile:

- canonical venue and instrument identifiers;
- price scale and tick size;
- quantity scale and contract or lot meaning;
- timestamp source, unit, and clock origin;
- sequence scope, reset behavior, and whether gaps are detectable.

Those rules determine how wire values become correct normalized events. See
the [market-data event contracts](trades-books-and-snapshots.md) and the
provider-specific adapter reference for the chosen source.
