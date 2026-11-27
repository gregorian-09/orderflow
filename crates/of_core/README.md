# of_core

`of_core` defines the canonical data model and analytics primitives used across the Orderflow stack.
It is provider-agnostic and intentionally lightweight so every binding (C, Python, Java) can rely on
the same normalized semantics.

## What This Crate Contains

- Market identity: [`SymbolId`]
- Event model: [`TradePrint`], [`BookUpdate`], [`BookLevel`], [`BookSnapshot`], [`Side`], [`BookAction`]
- Quality flags: [`DataQualityFlags`]
- Runtime outputs: [`AnalyticsSnapshot`], [`DerivedAnalyticsSnapshot`], [`SessionCandleSnapshot`], [`IntervalCandleSnapshot`], [`SignalSnapshot`], [`SignalState`]
- Deterministic analytics engine: [`AnalyticsAccumulator`]
## New In 0.5.0

`0.5.0` keeps the established `of_core` analytics contracts stable while the
larger Orderflow release hardens execution, persistence, and signal operations
around them. Existing users of [`AnalyticsAccumulator`], [`AnalyticsSnapshot`],
[`BookSnapshot`], candle snapshots, quality flags, and tickbar aggregation do
not need to rename or rewrite code.

What changes for `of_core` users:

- `of_core` remains the canonical market-data and analytics schema for the
  project.
- execution types intentionally live in the new `of_execution_core` crate, so
  order-management concerns do not pollute the market-data accumulator.
- strategies can now combine `of_core` analytics with `of_execution` simulated
  order flow, but the integration is at the application layer.
- tickbar APIs remain optional behind the `tickbar` feature and are still
  additive.
- `DataQualityFlags` remain the bridge between market-data correctness and
  strategy/execution gating.

Version policy:

- established analytics crates publish as `0.5.0`;
- `of_execution_core` and `of_execution` are now `0.2.0`; algorithms begin at
  their first `0.1.0` publication and adapter companions use compatible
  `0.1.x` releases;
- this split is intentional because execution has a newer public trait surface
  while `of_core` continues its existing compatibility line.

## Public API Inventory

Public types:

- [`SymbolId`]
- [`Side`]
- [`BookAction`]
- [`BookUpdate`]
- [`BookLevel`]
- [`BookSnapshot`]
- [`TradePrint`]
- [`AnalyticsSnapshot`]
- [`DerivedAnalyticsSnapshot`]
- [`SessionCandleSnapshot`]
- [`IntervalCandleSnapshot`]
- [`SignalState`]
- [`SignalSnapshot`]
- [`DataQualityFlags`]
- [`CompletedBar`]
- [`AnalyticsAccumulator`]
- [`AnalyticsAccumulatorState`]
- [`AnalyticsStateLimits`]
- [`AnalyticsStateError`]

Public `DataQualityFlags` methods:

- `NONE`
- `STALE_FEED`
- `SEQUENCE_GAP`
- `CLOCK_SKEW`
- `DEPTH_TRUNCATED`
- `OUT_OF_ORDER`
- `ADAPTER_DEGRADED`
- [`DataQualityFlags::bits`]
- [`DataQualityFlags::from_bits_truncate`]
- [`DataQualityFlags::intersects`]

Public `AnalyticsAccumulator` methods:

- [`AnalyticsAccumulator::on_trade`]
- [`AnalyticsAccumulator::capture_state`]
- [`AnalyticsAccumulator::from_state`]
- [`AnalyticsAccumulator::try_on_trade_checkpointed`]
- [`AnalyticsAccumulator::enable_tickbar_state_retention`] (requires `tickbar` feature)
- [`AnalyticsAccumulator::reset_session_delta`]
- [`AnalyticsAccumulator::reset_session`]
- [`AnalyticsAccumulator::snapshot`]
- [`AnalyticsAccumulator::derived_snapshot`]
- [`AnalyticsAccumulator::session_candle_snapshot`]
- [`AnalyticsAccumulator::interval_candle_snapshot`]
- [`AnalyticsAccumulator::with_tickbar`] (requires `tickbar` feature)
- [`AnalyticsAccumulator::bar_series`] (requires `tickbar` feature)
- [`AnalyticsAccumulator::reset_tickbar`] (requires `tickbar` feature)

### What these public items mean

`SymbolId` is the stable `(venue, symbol)` identity used to keep events from
different instruments separate. `Side` means bid or ask and is used both for
book direction and trade aggressor direction; `BookAction` means whether a
book level is inserted/replaced or deleted. `BookUpdate` is one normalized
level mutation, `BookLevel` is one materialized level, and `BookSnapshot` is the
reconstructed book at a sequence boundary.

`TradePrint` is one normalized execution with integer price/size, sequence, and
exchange/receive timestamps. `AnalyticsSnapshot` is the stable session payload
for volume, delta, profile, and quality state. `DerivedAnalyticsSnapshot`
contains additive derived values, while the candle snapshots represent either
the full session or a caller-selected rolling interval. `SignalState` and
`SignalSnapshot` are output contracts; they do not place orders.

`DataQualityFlags` is a bitset of conditions that can make analytics unsafe to
interpret, such as stale data, sequence gaps, clock skew, truncated depth, or
out-of-order events. Consumers should propagate or gate on these flags rather
than treating a numerically valid snapshot as automatically trustworthy.

`AnalyticsAccumulator::on_trade` is the state-mutating hot-path operation. The
reset methods define session boundaries. Snapshot methods are read-only views;
they do not consume events or alter state. Tickbar methods are optional and
maintain completed fixed-interval bars separately from session analytics.

## Design Principles

- Deterministic arithmetic: prices and sizes are integer values, avoiding float drift in replay/backtests.
- Stable schema: types are designed for cross-language transport and long-lived storage.
- Minimal dependencies: this crate stays small so it can be embedded broadly.

## Type Semantics Reference

### Market identity and direction

- [`SymbolId`] is the canonical identity key used everywhere in the project.
  `venue` should be the normalized venue name and `symbol` should remain stable for the life of a stream.
- [`Side`] uses `Bid` and `Ask` for both book updates and trade aggressor direction.
- [`BookAction`] uses `Upsert` for insert-or-replace semantics and `Delete` for level removal.

### Book event types

- [`BookUpdate`] represents a single level mutation.
  `level` is the depth index from top of book.
  `price` and `size` are integer-normalized values.
  `sequence`, `ts_exchange_ns`, and `ts_recv_ns` preserve replay ordering and latency analysis.
- [`BookLevel`] is the materialized view of one price level after runtime consolidation.
- [`BookSnapshot`] is the full reconstructed book for one symbol at one point in time.
  `bids` and `asks` are level-ordered arrays.
  `last_sequence` is the sequence of the last applied update.
  `ts_exchange_ns` and `ts_recv_ns` are copied from that last applied update.

### Trade event types

- [`TradePrint`] represents one normalized trade.
  `price` and `size` are integer-normalized.
  `aggressor_side` is the trade direction used by the analytics engine.
  `sequence` may be zero when a source does not provide a venue sequence.

### Analytics and signal output types

- [`AnalyticsSnapshot`] is the base session analytics payload.
  It includes directional volume, delta, cumulative delta, POC, value area, and the active quality flags.
- [`DerivedAnalyticsSnapshot`] adds additive session totals that were intentionally kept out of the original analytics payload so older consumers would not break.
- [`SessionCandleSnapshot`] is a session-wide candle view derived from ingested trades.
- [`IntervalCandleSnapshot`] is a rolling-window candle view computed on demand from recent trades for a caller-supplied `window_ns`.
- [`SignalState`] is the stable directional state machine used across the runtime and bindings.
- [`SignalSnapshot`] packages state, confidence, reason text, and quality flags for downstream consumers.

## AnalyticsAccumulator Contract

[`AnalyticsAccumulator`] is session-oriented.

- [`AnalyticsAccumulator::on_trade`] mutates all session analytics state from one trade.
- [`AnalyticsAccumulator::reset_session_delta`] clears directional volume and delta state but keeps longer-lived session context that is not explicitly reset.
- [`AnalyticsAccumulator::reset_session`] clears the full session state, including candle and derived totals.
- [`AnalyticsAccumulator::snapshot`] returns the base analytics payload.
- [`AnalyticsAccumulator::derived_snapshot`] returns additive totals such as `vwap` and `average_trade_size`.
- [`AnalyticsAccumulator::session_candle_snapshot`] returns the session candle built from all trades seen since the last session reset.
- [`AnalyticsAccumulator::interval_candle_snapshot`] computes a rolling candle over the recent trade window without mutating session state.

Important behavior:

- No book data is required for `AnalyticsAccumulator`; it is trade-driven.
- All price and size arithmetic uses integer math at ingest time and converts only where a derived floating result is needed, such as `vwap`.
- `point_of_control` is volume-based, not quote-based.
- Value area fields are derived from traded-volume distribution, not full order-book depth.

## Quick Start

```rust
use of_core::{AnalyticsAccumulator, Side, SymbolId, TradePrint};

let symbol = SymbolId {
    venue: "CME".to_string(),
    symbol: "ESM6".to_string(),
};

let mut acc = AnalyticsAccumulator::default();
acc.on_trade(&TradePrint {
    symbol,
    price: 505_000,
    size: 10,
    aggressor_side: Side::Ask,
    sequence: 1,
    ts_exchange_ns: 1,
    ts_recv_ns: 2,
});

let snap = acc.snapshot();
assert_eq!(snap.buy_volume, 10);
assert_eq!(snap.delta, 10);
```

## Quality Flags

[`DataQualityFlags`] is a bitset used to express data-health issues such as stale feed, sequence gaps,
and out-of-order events. Signals and runtime gating can use these flags to block unsafe decisions.

```rust
use of_core::DataQualityFlags;

let q = DataQualityFlags::STALE_FEED | DataQualityFlags::SEQUENCE_GAP;
assert!(q.intersects(DataQualityFlags::STALE_FEED));
assert_eq!(q.bits() & DataQualityFlags::SEQUENCE_GAP.bits(), DataQualityFlags::SEQUENCE_GAP.bits());
```

## Analytics Model Notes

- `delta` tracks current session directional imbalance.
- `cumulative_delta` retains directional accumulation over time.
- `point_of_control` is computed as highest-volume price level.
- `value_area_low` / `value_area_high` approximate the high-volume range around POC.
- [`DerivedAnalyticsSnapshot`] adds session totals such as `total_volume`, `trade_count`, `vwap`,
  `average_trade_size`, and `imbalance_bps` without changing the original analytics payload.
- [`SessionCandleSnapshot`] adds a candle-style session view with `open`, `high`, `low`, `close`,
  `trade_count`, and first/last exchange timestamps.
- [`IntervalCandleSnapshot`] adds a parameterized rolling-window candle view with `window_ns`,
  `open`, `high`, `low`, `close`, `trade_count`, `total_volume`, `vwap`, and first/last exchange timestamps.

For full orchestration and adapter integration, see `of_runtime`.

## Book Snapshot Model

[`BookSnapshot`] materializes the latest known order book for one symbol:

- `bids`: bid-side levels ordered by `level`
- `asks`: ask-side levels ordered by `level`
- `last_sequence`: sequence number of the most recent applied book event
- `ts_exchange_ns` / `ts_recv_ns`: timestamps from the most recent applied book event

This snapshot model is used by the runtime and exposed through the FFI and bindings.

## Choosing the Right Snapshot Type

- Use [`AnalyticsSnapshot`] when you want the original compact analytics contract.
- Use [`DerivedAnalyticsSnapshot`] when you need totals such as `trade_count` or `vwap`.
- Use [`SessionCandleSnapshot`] when you want one candle for the entire active session.
- Use [`IntervalCandleSnapshot`] when you want a rolling lookback window.
- Use [`BookSnapshot`] when you need reconstructed depth instead of raw incremental updates.

## Real-World Use Cases

### 1. Offline research and replay analytics

Use [`AnalyticsAccumulator`] directly when you already have normalized trade
data and want deterministic session analytics without the full runtime.

Typical use cases:

- replaying one session from a CSV/JSONL converter
- validating a strategy hypothesis before wiring live adapters
- generating session summaries for dashboards or reports

### 2. Shared schema between components

Use `of_core` as the common contract when writing:

- custom adapters that emit normalized [`BookUpdate`] and [`TradePrint`]
- custom signal modules that consume [`AnalyticsSnapshot`]
- persistence or replay tools that must stay aligned with runtime semantics

### 3. Strategy prototyping before runtime integration

For early-stage ideas, it is often faster to work only with [`TradePrint`],
[`AnalyticsAccumulator`], and the output snapshot types before integrating with
`of_runtime`.

## Detailed Example: Build Session Analytics From Trades

```rust
use of_core::{AnalyticsAccumulator, Side, SymbolId, TradePrint};

fn main() {
    let symbol = SymbolId {
        venue: "CME".to_string(),
        symbol: "ESM6".to_string(),
    };

    let trades = vec![
        TradePrint {
            symbol: symbol.clone(),
            price: 505_000,
            size: 8,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1_000,
            ts_recv_ns: 1_100,
        },
        TradePrint {
            symbol: symbol.clone(),
            price: 505_025,
            size: 4,
            aggressor_side: Side::Ask,
            sequence: 2,
            ts_exchange_ns: 2_000,
            ts_recv_ns: 2_100,
        },
        TradePrint {
            symbol,
            price: 505_000,
            size: 6,
            aggressor_side: Side::Bid,
            sequence: 3,
            ts_exchange_ns: 3_000,
            ts_recv_ns: 3_100,
        },
    ];

    let mut acc = AnalyticsAccumulator::default();
    for trade in &trades {
        acc.on_trade(trade);
    }

    let analytics = acc.snapshot();
    let derived = acc.derived_snapshot();
    let session_candle = acc.session_candle_snapshot();
    let interval_candle = acc.interval_candle_snapshot(5_000);

    println!(
        "delta={} poc={} total_volume={} vwap={:.2}",
        analytics.delta,
        analytics.point_of_control,
        derived.total_volume,
        derived.vwap
    );
    println!(
        "session ohlc=({}, {}, {}, {}) trades={}",
        session_candle.open,
        session_candle.high,
        session_candle.low,
        session_candle.close,
        session_candle.trade_count
    );
    println!(
        "interval close={} interval_vwap={:.2}",
        interval_candle.close,
        interval_candle.vwap
    );
}
```

## Strategy-Prototyping Pattern

A common progression is:

1. use [`TradePrint`] and [`AnalyticsAccumulator`] to compute deterministic features
2. test threshold logic over [`AnalyticsSnapshot`] and [`DerivedAnalyticsSnapshot`]
3. once stable, move the logic into an `of_signals::SignalModule`
4. finally run it inside `of_runtime` for live or replay orchestration

## Source organization

`src/lib.rs` preserves the existing module hierarchy and public re-exports.
Related files are grouped by responsibility:

- `src/analytics/`: `accumulator`, `patterns`, `quality`, `specialized`, `statistics`, `tracking`.
- `src/domain/`: `domain`.
- `src/support/`: `support`.
- `src/testing/`: `tests`.

## Native accumulator state checkpoints

`AnalyticsAccumulator::capture_state` copies native analytics, the complete
price-volume profile, session turnover/candle counters and bounded rolling-trade
history. `AnalyticsAccumulatorState::to_bytes` writes deterministic schema-one
little-endian bytes. Decoding checks schema, framing, counts, sorted unique
profile prices, history/candle counts and immediate-query arithmetic before restoration.
Nonnegative volume and native candle/history invariants are required; invalid
legacy state is rejected without changing the original accumulator. State is opaque;
`AnalyticsAccumulator::from_state` builds an independent candidate, preserving
an existing accumulator on every returned error.

```rust
use of_core::{AnalyticsAccumulator, AnalyticsAccumulatorState, AnalyticsStateLimits};
let limits = AnalyticsStateLimits::new(1024, 4096)?;
let original = AnalyticsAccumulator::default();
let bytes = original.capture_state(limits)?.to_bytes()?;
let state = AnalyticsAccumulatorState::from_bytes(&bytes, limits)?;
let restored = AnalyticsAccumulator::from_state(&state, limits)?;
assert_eq!(original.derived_snapshot(), restored.derived_snapshot());
# Ok::<(), of_core::AnalyticsStateError>(())
```

With `tickbar`, enable `enable_tickbar_state_retention` before the aggregator
accepts ticks and ingest with `try_on_trade_checkpointed`. The opt-in journal
reserves its configured tick bound on the control plane. Guarded retention
failure precedes native mutation. Ordinary `on_trade` retains its existing
behavior; if it outgrows the journal, later capture explicitly fails rather than
saving a partial aggregator. Bar queries clear the consumed journal when they
replace the aggregator. Out-of-order ticks ignored by tickbar still update native
analytics, matching the existing ingestion contract.

Tickbar restoration replays accepted ticks, including completed and pending bars,
without draining the original. Empty leading windows are skipped by selecting a
whole-second offset that is also an exact interval multiple; this preserves the
original zero-anchored bar grid and supports epoch timestamps. Work is limited to
1,048,576 window advances after that offset as well as the configured tick count.
Timestamps/intervals outside the representable offset or replay work budget
return an error. Builds without tickbar can decode an active tickbar payload but
reject its restoration explicitly. Default ingestion creates no checkpoint
journal. Existing arithmetic/panic behavior of native ingestion remains unchanged.

This payload contains no authentication, checksum, runtime book state, signal
state or WAL anchor. Durable stores and runtime recovery must validate those
separately before consuming a candidate. Native state serialization is a
prerequisite for runtime restoration, not a complete runtime checkpoint workflow.

## Auxiliary analytics owner checkpoints

All 25 native auxiliary owners implement [`AnalyticsOwnerCheckpoint`] and the
existing [`StateCheckpoint`] byte interface. This covers spread/book/resiliency
tracking, classification, VPIN/Kyle/Amihud/CVD, patterns, volatility/noise/VAR,
impact/spread/duration/regime models, kinetic energy, dark/options/futures flow,
volatility signatures, agent classification, dark/lit correlation, institutional
flow and open interest. Accumulator state uses its separate existing contract.

Capture includes effective owner configuration, retained history and pending work
such as partial VPIN buckets, unfinished resiliency samples and classifier memory.
Typed restoration builds an independent candidate, validates its shape and budgets,
reserves configured vector windows, then replaces the receiver. Returned errors
leave both the receiver and shared [`AnalyticsOwnerStateBudget`] unchanged.
Restored configuration replaces the receiver's configuration; hosts must check
runtime configuration permissions separately. No transport, readiness, WAL or
persistence handles are saved.

Schema one starts with `OFOWNER\0`, little-endian `u16` version, `u16` owner kind
and `u32` body length. Explicit field lists in `analytics/owner_state` freeze each
body's order and types; changes to live fields require deliberate schema review.
Integers are little endian, `usize` uses checked `u64`, floating values retain
exact IEEE bits, collections have `u32` lengths, tags are validated and maps use
strictly sorted unique keys. Parsing rejects trailing data and unknown versions
or owner kinds. Framing alone does not validate the body: call typed restoration.

[`AnalyticsOwnerStateLimits`] bounds encoded bytes, aggregate decoded collection
rows and accounted heap/scratch bytes; window configuration shares the row cap.
Shared budgets cover multiple owners and conservatively include temporary decode
storage and vector growth, excluding allocator bookkeeping and caller input
frames. Defaults permit 16 MiB encoded, 1,048,576 rows and 64 MiB accounted heap.
`AnalyticsOwnerCheckpoint::same_owner_configuration` compares effective settings
without allocation or mutation, ignoring observations/history and comparing
floating parameters by bits. Immutable hosts can reject saved configuration drift;
the existing standalone restore still replaces configuration from saved state.
Allocation reservations are fallible. The byte trait uses these defaults; typed
methods allow explicit limits. Frames supply no checksum, authentication, runtime
identity, WAL anchor or readiness evidence.

Pattern state preserves map contents. For deterministic recording and replay,
use [`PatternDetector::try_on_trade_replay`],
[`PatternDetector::try_on_book_update_at`] and [`PatternDetector::snapshot_at`].
Book updates and snapshots use caller-supplied observation timestamps; floating
profile reductions use ascending price order. At capacity, maps evict their
smallest key (side then price for side-qualified keys), regardless of hash seed.
Guarded updates reject negative trade volume, native mutation overflow or storage
reservation failure before changing semantic state; reservations may grow private
capacity. Snapshot arithmetic keeps the native valid-state/book contract and does
not validate untrusted books. Exact floating-point results remain platform-bound.
Legacy methods retain wall-clock observations and arbitrary eviction, so callers
must choose the replay path consistently for both recording and continuation.
The state format and native struct fields remain unchanged.

Runtime checkpoint mode composes these owners with identity/configuration checks,
integrity/WAL validation and staged replay before readiness. It uses these explicit
pattern replay methods for both recording and continuation.
