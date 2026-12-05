# Analytics Windows and Checkpoints

Analytics values depend on both the events observed and the lifetime of the
state that accumulated them. Orderflow exposes session summaries, rolling
interval summaries, and optional fixed-interval bars. A checkpoint captures
state for restoration; it is not itself an analytics window.

## Session state

[`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22)
applies each normalized
[`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93) to in-memory
session state. Its snapshots include directional volume and delta, last price,
volume profile summaries, derived totals, VWAP, trade count, and session
candle values.

[`AnalyticsAccumulator::reset_session()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L160)
clears the accumulator's session analytics. The narrower
[`AnalyticsAccumulator::reset_session_delta()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L149)
resets directional-session values while retaining
cumulative information and the price profile according to its contract. Choose
the reset that matches the business meaning of the next session; do not treat
the methods as synonyms.

## Rolling interval

[`AnalyticsAccumulator::interval_candle_snapshot(window_ns)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L207)
derives a view over recent trades using the latest trade's exchange timestamp
and the requested window width. It
reports OHLC-style values and interval totals for the retained trades in that
window. It is a query over accumulator history, not a separately scheduled
bar-publication service.

The accumulator retains bounded recent trade history. A requested interval
cannot include events that are no longer retained. Interpret
[`window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L207) in the
same nanosecond time domain as
[`TradePrint.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L105).

## Fixed-interval bars

Tickbar aggregation is optional and requires the
[`tickbar` feature](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/Cargo.toml#L25). It produces
completed fixed-interval bars from trades. It is distinct from the rolling
interval snapshot: one tracks completed fixed buckets; the other queries a
recent time window. Confirm feature availability and retention settings before
relying on bar state after a checkpoint or restart.

## Checkpoints

An [`AnalyticsAccumulatorState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L74)
captures native accumulator state such as
snapshot totals, profile levels, trade count, turnover, candle state, retained
recent trades, and optional tickbar information. It can be validated and used
to restore that accumulator under configured limits.

This core checkpoint does not contain the runtime's full book state, every
signal module, adapter connection, transport, host permission, or persistence
handle. Runtime checkpoints have a wider contract and their own
[`capture_runtime_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L92),
[`prepare_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L203),
and [`commit_runtime_restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/engine.rs#L517)
rules. Use the checkpoint type whose
scope matches the state that must be recovered.

## Choosing the right view

| Need | Use |
| --- | --- |
| Current session totals and last price | [`AnalyticsAccumulator::snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L170) / [`AnalyticsAccumulator::derived_snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L175) |
| Session open, high, low, close | [`AnalyticsAccumulator::session_candle_snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L202) |
| Recent time-window candle | [`AnalyticsAccumulator::interval_candle_snapshot(window_ns)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L207) |
| Completed fixed intervals | Optional tickbar API |
| Restore accumulator-owned state | [`AnalyticsAccumulatorState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/checkpoint/contracts.rs#L74) checkpoint APIs |
| Restore runtime-owned books and related native state | Runtime checkpoint APIs and recovery procedure |

Integer price and size scales remain host-defined. Checkpointing preserves the
values and state; it does not add instrument metadata or reinterpret units.
