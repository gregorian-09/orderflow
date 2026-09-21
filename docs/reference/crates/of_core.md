# `of_core` Reference

> Generated from `crates/of_core/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.5.0`<br>
**Description:** Core domain models and analytics primitives for the Orderflow engine<br>
**Source:** [`crates/of_core/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_core/src)<br>
**Generated Rustdoc:** [open `of_core` Rustdoc](https://docs.rs/of_core/0.5.0/of_core/)

This page is the crate-level index. The source links and generated
Rustdoc are authoritative for exact signatures, conditional compilation,
multiline declarations, and implementation-specific detail.

## Features

- `default`: empty feature
- `tickbar`: `dep:tickbar`

## Local Dependencies

- No local workspace dependencies.

## Public Declaration Index

| Kind | Name | Summary | Source | Docs marker |
| --- | --- | --- | --- | --- |
| `struct` | `AnalyticsAccumulator` | In-memory accumulator that updates analytics state from normalized trades | [`crates/of_core/src/accumulator.rs:5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L5) | `present` |
| `fn` | `on_trade` | Applies a trade print to analytics and recomputes profile levels | [`crates/of_core/src/accumulator.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L39) | `present` |
| `fn` | `reset_session_delta` | Resets session delta and directional volume, keeps cumulative profile | [`crates/of_core/src/accumulator.rs:89`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L89) | `present` |
| `fn` | `reset_session` | Resets all session analytics and volume-profile state | [`crates/of_core/src/accumulator.rs:100`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L100) | `present` |
| `fn` | `snapshot` | Returns a copy of current analytics state | [`crates/of_core/src/accumulator.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L110) | `present` |
| `fn` | `derived_snapshot` | Returns additive derived analytics for the current session accumulator state | [`crates/of_core/src/accumulator.rs:115`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L115) | `present` |
| `fn` | `session_candle_snapshot` | Returns candle-style session summary for the current analytics session | [`crates/of_core/src/accumulator.rs:142`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L142) | `present` |
| `fn` | `interval_candle_snapshot` | Returns candle-style summary for trades observed inside a rolling interval | [`crates/of_core/src/accumulator.rs:147`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L147) | `present` |
| `fn` | `with_tickbar` | Creates an accumulator with a tickbar aggregator at the given interval | [`crates/of_core/src/accumulator.rs:200`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L200) | `present` |
| `fn` | `bar_series` | Returns completed bars from the tickbar aggregator and resets for continued collection | [`crates/of_core/src/accumulator.rs:216`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L216) | `present` |
| `fn` | `reset_tickbar` | Removes the tickbar aggregator, freeing associated state | [`crates/of_core/src/accumulator.rs:249`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/accumulator.rs#L249) | `present` |
| `struct` | `SymbolId` | Canonical market symbol identifier used across venues | [`crates/of_core/src/domain.rs:5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L5) | `present` |
| `enum` | `Side` | Trade or book side | [`crates/of_core/src/domain.rs:14`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L14) | `present` |
| `enum` | `BookAction` | Book mutation kind | [`crates/of_core/src/domain.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L23) | `present` |
| `struct` | `BookUpdate` | Level-2 order book update | [`crates/of_core/src/domain.rs:32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L32) | `present` |
| `struct` | `BookLevel` | One normalized price level in a materialized book snapshot | [`crates/of_core/src/domain.rs:55`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L55) | `present` |
| `struct` | `BookSnapshot` | Materialized order-book snapshot for a symbol | [`crates/of_core/src/domain.rs:66`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L66) | `present` |
| `struct` | `TradePrint` | Last-trade print/tick | [`crates/of_core/src/domain.rs:83`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L83) | `present` |
| `struct` | `AnalyticsSnapshot` | Aggregated analytics for a symbol/session | [`crates/of_core/src/domain.rs:102`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L102) | `present` |
| `struct` | `DerivedAnalyticsSnapshot` | Additive derived analytics computed from the current session accumulator state | [`crates/of_core/src/domain.rs:123`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L123) | `present` |
| `struct` | `SessionCandleSnapshot` | Session candle-style summary derived from the current analytics session | [`crates/of_core/src/domain.rs:138`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L138) | `present` |
| `struct` | `IntervalCandleSnapshot` | Rolling interval candle-style summary derived from recent session trades | [`crates/of_core/src/domain.rs:157`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L157) | `present` |
| `struct` | `CompletedBar` | A completed fixed-interval OHLCV bar | [`crates/of_core/src/domain.rs:182`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L182) | `present` |
| `struct` | `BookAnalyticsSnapshot` | Snapshot of book-derived analytics computed from an order book snapshot | [`crates/of_core/src/domain.rs:203`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L203) | `present` |
| `fn` | `compute_book_analytics` | Computes book-derived analytics from a materialized order book snapshot | [`crates/of_core/src/domain.rs:228`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L228) | `present` |
| `fn` | `compute_weighted_average_price` | Computes the weighted average price for an order of `qty` shares walking the book | [`crates/of_core/src/domain.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L292) | `present` |
| `fn` | `compute_depth_slope` | Computes the depth slope — average volume decay per level away from the top of book | [`crates/of_core/src/domain.rs:338`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L338) | `present` |
| `fn` | `compute_mid_price` | Returns the mid price from a book snapshot, or `None` if either side is empty | [`crates/of_core/src/domain.rs:369`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L369) | `present` |
| `fn` | `compute_effective_spread_bps` | Computes effective spread in basis points for a single trade | [`crates/of_core/src/domain.rs:379`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L379) | `present` |
| `fn` | `compute_realised_spread_bps` | Computes realised spread in basis points | [`crates/of_core/src/domain.rs:391`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L391) | `present` |
| `struct` | `PatternSnapshot` | All detected practitioner patterns in one snapshot | [`crates/of_core/src/patterns.rs:7`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L7) | `present` |
| `struct` | `PatternDetector` | Detects practitioner orderflow patterns from book and trade data | [`crates/of_core/src/patterns.rs:107`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L107) | `present` |
| `fn` | `new` | Creates an empty pattern detector | [`crates/of_core/src/patterns.rs:168`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L168) | `present` |
| `fn` | `on_trade` | Feeds a trade into the detector | [`crates/of_core/src/patterns.rs:205`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L205) | `present` |
| `fn` | `on_book_update` | Feeds a book update for DOM/liquidity pattern detection | [`crates/of_core/src/patterns.rs:290`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L290) | `present` |
| `fn` | `snapshot` | Computes the current pattern snapshot | [`crates/of_core/src/patterns.rs:412`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L412) | `present` |
| `fn` | `reset` | Clears all detector state and rolling pattern history | [`crates/of_core/src/patterns.rs:786`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L786) | `present` |
| `enum` | `SignalState` | Output state emitted by signal modules | [`crates/of_core/src/quality.rs:5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L5) | `present` |
| `struct` | `SignalSnapshot` | Snapshot of a signal module evaluation | [`crates/of_core/src/quality.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L18) | `present` |
| `struct` | `DataQualityFlags` | Bitset wrapper for feed-quality flags | [`crates/of_core/src/quality.rs:33`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L33) | `present` |
| `const` | `NONE` | No quality issues detected | [`crates/of_core/src/quality.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L37) | `present` |
| `const` | `STALE_FEED` | Feed is stale beyond policy threshold | [`crates/of_core/src/quality.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L39) | `present` |
| `const` | `SEQUENCE_GAP` | A sequence number gap was detected | [`crates/of_core/src/quality.rs:41`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L41) | `present` |
| `const` | `CLOCK_SKEW` | Clock skew detected between source and consumer | [`crates/of_core/src/quality.rs:43`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L43) | `present` |
| `const` | `DEPTH_TRUNCATED` | Book depth was truncated | [`crates/of_core/src/quality.rs:45`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L45) | `present` |
| `const` | `OUT_OF_ORDER` | Event arrived out-of-order | [`crates/of_core/src/quality.rs:47`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L47) | `present` |
| `const` | `ADAPTER_DEGRADED` | Adapter/external feed is degraded or reconnecting | [`crates/of_core/src/quality.rs:49`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L49) | `present` |
| `fn` | `bits` | Returns raw bit representation | [`crates/of_core/src/quality.rs:52`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L52) | `present` |
| `fn` | `from_bits_truncate` | Builds flags from raw bits, preserving unknown bits | [`crates/of_core/src/quality.rs:57`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L57) | `present` |
| `fn` | `intersects` | Returns true when any flag in `other` is set in `self` | [`crates/of_core/src/quality.rs:62`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L62) | `present` |
| `struct` | `KineticEnergySnapshot` | Kinetic energy of order book activity | [`crates/of_core/src/specialized.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L6) | `present` |
| `struct` | `KineticEnergyTracker` | Tracks book changes to compute kinetic energy analogues | [`crates/of_core/src/specialized.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L27) | `present` |
| `fn` | `new` | Creates a kinetic-energy tracker retaining up to `max_len` observations | [`crates/of_core/src/specialized.rs:34`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L34) | `present` |
| `fn` | `on_book_event` | Feeds a book update with relative level and velocity (size change) | [`crates/of_core/src/specialized.rs:41`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L41) | `present` |
| `fn` | `snapshot` | Returns current kinetic-energy metrics | [`crates/of_core/src/specialized.rs:51`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L51) | `present` |
| `struct` | `DarkPoolSnapshot` | Dark pool analytics snapshot | [`crates/of_core/src/specialized.rs:76`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L76) | `present` |
| `struct` | `DarkPoolTracker` | Tracks dark pool volume alongside lit volume | [`crates/of_core/src/specialized.rs:97`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L97) | `present` |
| `fn` | `new` | Creates a dark-pool tracker retaining up to `max_days` observations | [`crates/of_core/src/specialized.rs:105`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L105) | `present` |
| `fn` | `on_day` | Records daily dark and lit volume | [`crates/of_core/src/specialized.rs:113`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L113) | `present` |
| `fn` | `snapshot` | Returns current dark-pool analytics | [`crates/of_core/src/specialized.rs:123`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L123) | `present` |
| `struct` | `OptionsFlowSnapshot` | Options flow snapshot | [`crates/of_core/src/specialized.rs:163`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L163) | `present` |
| `struct` | `OptionsFlowTracker` | Tracks options trade flow | [`crates/of_core/src/specialized.rs:187`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L187) | `present` |
| `fn` | `new` | Creates an options-flow tracker retaining up to `max_len` trades | [`crates/of_core/src/specialized.rs:201`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L201) | `present` |
| `fn` | `on_trade` | Records an options trade observation | [`crates/of_core/src/specialized.rs:208`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L208) | `present` |
| `fn` | `snapshot` | Returns current options-flow metrics | [`crates/of_core/src/specialized.rs:220`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L220) | `present` |
| `struct` | `FuturesSnapshot` | Futures analytics snapshot | [`crates/of_core/src/specialized.rs:251`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L251) | `present` |
| `struct` | `VolatilitySignaturePoint` | Volatility signature result at a specific lag | [`crates/of_core/src/specialized.rs:280`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L280) | `present` |
| `struct` | `VolatilitySignatureSnapshot` | Volatility signature plot: RV at multiple lags | [`crates/of_core/src/specialized.rs:290`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L290) | `present` |
| `struct` | `VolatilitySignature` | Computes volatility signature from return series | [`crates/of_core/src/specialized.rs:311`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L311) | `present` |
| `fn` | `new` | Creates a volatility-signature tracker retaining up to `max_len` returns | [`crates/of_core/src/specialized.rs:318`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L318) | `present` |
| `fn` | `on_return` | Records a return sample | [`crates/of_core/src/specialized.rs:325`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L325) | `present` |
| `fn` | `snapshot` | Returns the current volatility-signature snapshot | [`crates/of_core/src/specialized.rs:329`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L329) | `present` |
| `struct` | `AgentTypeSnapshot` | Agent-type identification snapshot | [`crates/of_core/src/specialized.rs:363`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L363) | `present` |
| `struct` | `AgentTypeDetector` | Infers agent types from trade and book patterns | [`crates/of_core/src/specialized.rs:387`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L387) | `present` |
| `fn` | `new` | Creates an agent-type detector retaining up to `max_len` observations | [`crates/of_core/src/specialized.rs:396`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L396) | `present` |
| `fn` | `on_event` | Records trade size and book-event rates for agent inference | [`crates/of_core/src/specialized.rs:405`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L405) | `present` |
| `fn` | `snapshot` | Returns current agent-type metrics | [`crates/of_core/src/specialized.rs:420`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L420) | `present` |
| `struct` | `LOBFeatureSnapshot` | 40+ hand-crafted LOB features for ML models | [`crates/of_core/src/specialized.rs:447`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L447) | `present` |
| `fn` | `compute_lob_features` | Computes LOB features from book snapshot and trade flow | [`crates/of_core/src/specialized.rs:506`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L506) | `present` |
| `struct` | `DarkLitCorrelationSnapshot` | Snapshot of dark-lit imbalance correlation | [`crates/of_core/src/specialized.rs:588`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L588) | `present` |
| `struct` | `DarkLitCorrelator` | Tracks rolling dark-lit imbalance correlation | [`crates/of_core/src/specialized.rs:606`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L606) | `present` |
| `fn` | `new` | Creates a correlator retaining up to `max_len` imbalance pairs | [`crates/of_core/src/specialized.rs:614`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L614) | `present` |
| `fn` | `on_imbalance` | Records one dark and lit imbalance pair | [`crates/of_core/src/specialized.rs:622`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L622) | `present` |
| `fn` | `snapshot` | Returns current dark-lit correlation metrics | [`crates/of_core/src/specialized.rs:632`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L632) | `present` |
| `struct` | `InstitutionalFlowSnapshot` | Snapshot of institutional-flow classification | [`crates/of_core/src/specialized.rs:665`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L665) | `present` |
| `struct` | `InstitutionalFlowTracker` | Tracks large trades for institutional-flow classification | [`crates/of_core/src/specialized.rs:683`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L683) | `present` |
| `fn` | `new` | Creates a tracker retaining up to `max_len` large trades | [`crates/of_core/src/specialized.rs:691`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L691) | `present` |
| `fn` | `on_trade` | Records one large trade and its inferred side | [`crates/of_core/src/specialized.rs:699`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L699) | `present` |
| `fn` | `snapshot` | Returns current institutional-flow metrics | [`crates/of_core/src/specialized.rs:711`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L711) | `present` |
| `struct` | `OIAnalysisSnapshot` | Snapshot of open-interest analysis | [`crates/of_core/src/specialized.rs:749`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L749) | `present` |
| `struct` | `OIAnalyzer` | Tracks open interest and price for divergence analysis | [`crates/of_core/src/specialized.rs:770`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L770) | `present` |
| `fn` | `new` | Creates an analyzer retaining up to `max_len` observations | [`crates/of_core/src/specialized.rs:778`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L778) | `present` |
| `fn` | `on_update` | Records one open-interest and price observation | [`crates/of_core/src/specialized.rs:786`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L786) | `present` |
| `fn` | `snapshot` | Returns current open-interest analysis metrics | [`crates/of_core/src/specialized.rs:798`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L798) | `present` |
| `struct` | `FXSnapshot` | Snapshot of FX-specific flow analytics | [`crates/of_core/src/specialized.rs:827`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L827) | `present` |
| `struct` | `FixedIncomeSnapshot` | Snapshot of fixed-income flow analytics | [`crates/of_core/src/specialized.rs:843`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L843) | `present` |
| `struct` | `CryptoSnapshot` | Snapshot of crypto-market flow analytics | [`crates/of_core/src/specialized.rs:862`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L862) | `present` |
| `struct` | `AlertRule` | Configurable real-time alert switches | [`crates/of_core/src/specialized.rs:888`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L888) | `present` |
| `trait` | `StateCheckpoint` | Trait for state serialization | [`crates/of_core/src/specialized.rs:906`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L906) | `present` |
| `struct` | `FuturesTracker` | Tracker for futures contract roll and basis | [`crates/of_core/src/specialized.rs:915`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L915) | `present` |
| `fn` | `new` | Creates a futures tracker retaining up to `max_len` ticks | [`crates/of_core/src/specialized.rs:925`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L925) | `present` |
| `fn` | `on_tick` | Records front/deferred prices and settlement volume context | [`crates/of_core/src/specialized.rs:935`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L935) | `present` |
| `fn` | `snapshot` | Returns current futures roll and basis metrics | [`crates/of_core/src/specialized.rs:957`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L957) | `present` |
| `struct` | `AnalyticsConfig` | Configurable analytics thresholds and buffer sizes | [`crates/of_core/src/specialized.rs:987`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L987) | `present` |
| `struct` | `VolatilitySnapshot` | Realised volatility estimators: Classic, Parkinson, Garman-Klass, Yang-Zhang | [`crates/of_core/src/statistics.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L6) | `present` |
| `struct` | `VolatilityEstimator` | Tracks OHLC prices per bar for volatility estimation | [`crates/of_core/src/statistics.rs:30`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L30) | `present` |
| `fn` | `new` | Creates an estimator retaining up to `max_bars` OHLC bars | [`crates/of_core/src/statistics.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L37) | `present` |
| `fn` | `on_bar` | Records one OHLC bar for volatility estimation | [`crates/of_core/src/statistics.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L44) | `present` |
| `fn` | `snapshot` | Returns current realised-volatility estimates | [`crates/of_core/src/statistics.rs:48`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L48) | `present` |
| `struct` | `NoiseSnapshot` | Microstructure noise estimate and signal-to-noise ratio | [`crates/of_core/src/statistics.rs:85`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L85) | `present` |
| `struct` | `MicrostructureNoise` | Tracks price returns for noise estimation | [`crates/of_core/src/statistics.rs:103`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L103) | `present` |
| `fn` | `new` | Creates a noise estimator retaining up to `max_len` returns | [`crates/of_core/src/statistics.rs:111`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L111) | `present` |
| `fn` | `on_trade` | Records a trade price for return/noise estimation | [`crates/of_core/src/statistics.rs:119`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L119) | `present` |
| `fn` | `snapshot` | Returns the current microstructure-noise snapshot | [`crates/of_core/src/statistics.rs:128`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L128) | `present` |
| `struct` | `HasbrouckSnapshot` | Hasbrouck bivariate VAR(1) for price impact decomposition | [`crates/of_core/src/statistics.rs:160`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L160) | `present` |
| `struct` | `HasbrouckVAR` | Tracks returns and signed volume for Hasbrouck VAR | [`crates/of_core/src/statistics.rs:181`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L181) | `present` |
| `fn` | `new` | Creates a VAR estimator retaining up to `max_len` samples | [`crates/of_core/src/statistics.rs:189`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L189) | `present` |
| `fn` | `on_trade` | Records one return and signed-volume sample | [`crates/of_core/src/statistics.rs:197`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L197) | `present` |
| `fn` | `snapshot` | Returns current Hasbrouck impact estimates | [`crates/of_core/src/statistics.rs:207`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L207) | `present` |
| `struct` | `AlmgrenChrissSnapshot` | Almgren-Chriss market impact model | [`crates/of_core/src/statistics.rs:258`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L258) | `present` |
| `struct` | `AlmgrenChriss` | Tracks volume and price changes for impact estimation | [`crates/of_core/src/statistics.rs:276`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L276) | `present` |
| `fn` | `new` | Creates an impact estimator retaining up to `max_len` samples | [`crates/of_core/src/statistics.rs:284`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L284) | `present` |
| `fn` | `on_trade` | Records one price-change and signed-volume sample | [`crates/of_core/src/statistics.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L292) | `present` |
| `fn` | `snapshot` | Returns current Almgren-Chriss impact estimates | [`crates/of_core/src/statistics.rs:302`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L302) | `present` |
| `struct` | `SpreadDecompositionSnapshot` | Huang-Stoll spread decomposition | [`crates/of_core/src/statistics.rs:329`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L329) | `present` |
| `struct` | `SpreadDecomposition` | Tracks spreads for Huang-Stoll decomposition | [`crates/of_core/src/statistics.rs:353`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L353) | `present` |
| `fn` | `new` | Creates a spread decomposition tracker retaining up to `max_len` samples | [`crates/of_core/src/statistics.rs:362`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L362) | `present` |
| `fn` | `on_spread` | Records effective, realised, and quoted spread observations | [`crates/of_core/src/statistics.rs:371`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L371) | `present` |
| `fn` | `snapshot` | Returns current spread decomposition metrics | [`crates/of_core/src/statistics.rs:385`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L385) | `present` |
| `struct` | `ACDSnapshot` | ACD(1,1) model for trade duration | [`crates/of_core/src/statistics.rs:409`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L409) | `present` |
| `struct` | `ACDModel` | Tracks trade durations and estimates ACD(1,1) | [`crates/of_core/src/statistics.rs:433`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L433) | `present` |
| `fn` | `new` | Creates an ACD estimator retaining up to `max_len` durations | [`crates/of_core/src/statistics.rs:440`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L440) | `present` |
| `fn` | `on_trade` | Records a trade timestamp and previous trade timestamp | [`crates/of_core/src/statistics.rs:447`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L447) | `present` |
| `fn` | `snapshot` | Returns current ACD model estimates | [`crates/of_core/src/statistics.rs:454`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L454) | `present` |
| `enum` | `Regime` | Market regime classification | [`crates/of_core/src/statistics.rs:499`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L499) | `present` |
| `struct` | `RegimeSnapshot` | Snapshot of market-regime classification metrics | [`crates/of_core/src/statistics.rs:513`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L513) | `present` |
| `struct` | `RegimeDetector` | Classifies market regime from spread, volatility, and VPIN | [`crates/of_core/src/statistics.rs:537`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L537) | `present` |
| `fn` | `new` | Creates a regime detector retaining up to `max_len` samples | [`crates/of_core/src/statistics.rs:546`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L546) | `present` |
| `fn` | `on_metrics` | Records spread, volatility, and VPIN metrics | [`crates/of_core/src/statistics.rs:555`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L555) | `present` |
| `fn` | `snapshot` | Returns the current regime classification | [`crates/of_core/src/statistics.rs:569`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L569) | `present` |
| `struct` | `SpreadTracker` | Tracks effective and realised spread for recent trades | [`crates/of_core/src/tracking.rs:9`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L9) | `present` |
| `struct` | `SpreadSample` | One recorded trade for spread tracking | [`crates/of_core/src/tracking.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L18) | `present` |
| `fn` | `new` | Creates a new tracker that retains up to `max_samples` recent trades | [`crates/of_core/src/tracking.rs:29`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L29) | `present` |
| `fn` | `on_trade` | Records a trade with the prevailing mid price | [`crates/of_core/src/tracking.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L37) | `present` |
| `fn` | `last_effective_spread_bps` | Returns the effective spread in bps for the most recent trade | [`crates/of_core/src/tracking.rs:51`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L51) | `present` |
| `fn` | `average_half_spread_cost_bps` | Returns the average half-spread cost (`effective_spread / 2`) over the last `window` trades | [`crates/of_core/src/tracking.rs:59`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L59) | `present` |
| `fn` | `realised_spread_bps` | Returns the realised spread in bps for the trade `hold_ticks` ago | [`crates/of_core/src/tracking.rs:76`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L76) | `present` |
| `fn` | `sample_count` | Returns the number of samples currently tracked | [`crates/of_core/src/tracking.rs:89`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L89) | `present` |
| `fn` | `reset` | Clears all samples | [`crates/of_core/src/tracking.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L94) | `present` |
| `struct` | `BookEventTracker` | Tracks order-book update events for rate and size-distribution analytics | [`crates/of_core/src/tracking.rs:101`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L101) | `present` |
| `struct` | `BookEventSample` | A single book update event for analytics | [`crates/of_core/src/tracking.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L110) | `present` |
| `fn` | `new` | Creates a new tracker retaining up to `max_events` recent events | [`crates/of_core/src/tracking.rs:123`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L123) | `present` |
| `fn` | `on_book_update` | Records a book update event | [`crates/of_core/src/tracking.rs:131`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L131) | `present` |
| `fn` | `event_count_in_window` | Returns the number of events in the time window `window_ns` (nanoseconds) per side | [`crates/of_core/src/tracking.rs:151`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L151) | `present` |
| `fn` | `arrival_rate_per_sec` | Returns the per-side arrival (upsert) rate per second over `window_ns` | [`crates/of_core/src/tracking.rs:175`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L175) | `present` |
| `fn` | `cancel_rate_per_sec` | Returns the per-side cancel (delete) rate per second over `window_ns` | [`crates/of_core/src/tracking.rs:201`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L201) | `present` |
| `fn` | `event_volume_in_window` | Returns the total volume of order-book events per side in `window_ns` | [`crates/of_core/src/tracking.rs:227`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L227) | `present` |
| `fn` | `event_count` | Returns the number of events recorded | [`crates/of_core/src/tracking.rs:247`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L247) | `present` |
| `fn` | `reset` | Clears all events | [`crates/of_core/src/tracking.rs:252`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L252) | `present` |
| `struct` | `BookEventAnalyticsSnapshot` | A snapshot of book-event analytics | [`crates/of_core/src/tracking.rs:260`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L260) | `present` |
| `fn` | `is_empty` | Returns true if all fields are zero (no data) | [`crates/of_core/src/tracking.rs:279`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L279) | `present` |
| `struct` | `ResiliencyTracker` | Tracks book depth before and after trades for resiliency metrics | [`crates/of_core/src/tracking.rs:306`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L306) | `present` |
| `struct` | `ResiliencySample` | Book depth around a single trade | [`crates/of_core/src/tracking.rs:315`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L315) | `present` |
| `fn` | `new` | Creates a new tracker with a maximum sample count | [`crates/of_core/src/tracking.rs:332`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L332) | `present` |
| `fn` | `on_trade_pre` | Records book depth before a trade is applied | [`crates/of_core/src/tracking.rs:341`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L341) | `present` |
| `fn` | `on_trade_post` | Records book depth after a trade and sets the post-trade depth | [`crates/of_core/src/tracking.rs:356`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L356) | `present` |
| `fn` | `latest_recovery_time_ms` | Returns estimated recovery time in milliseconds for the most recent trade | [`crates/of_core/src/tracking.rs:374`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L374) | `present` |
| `fn` | `latest_depth_elasticity` | Returns depth elasticity: `pre_trade_depth / recovery_time_ms` | [`crates/of_core/src/tracking.rs:406`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L406) | `present` |
| `fn` | `sample_count` | Returns the number of samples tracked | [`crates/of_core/src/tracking.rs:420`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L420) | `present` |
| `fn` | `reset` | Clears all samples | [`crates/of_core/src/tracking.rs:425`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L425) | `present` |
| `struct` | `ResiliencySnapshot` | A snapshot of book resiliency metrics for the most recent trade | [`crates/of_core/src/tracking.rs:433`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L433) | `present` |
| `enum` | `ClassificationVote` | Result of a single trade classification method | [`crates/of_core/src/tracking.rs:451`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L451) | `present` |
| `struct` | `TradeClassifier` | Classifies trades using multiple methods: tick rule, quote rule, Lee-Ready, and consensus | [`crates/of_core/src/tracking.rs:465`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L465) | `present` |
| `struct` | `ClassifierWeights` | Weights for the consensus voting classifier | [`crates/of_core/src/tracking.rs:476`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L476) | `present` |
| `fn` | `new` | Creates a new classifier with default weights | [`crates/of_core/src/tracking.rs:503`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L503) | `present` |
| `fn` | `with_weights` | Creates a classifier with custom weights | [`crates/of_core/src/tracking.rs:512`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L512) | `present` |
| `fn` | `tick_rule` | Classifies a trade by tick rule based on price vs last price | [`crates/of_core/src/tracking.rs:524`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L524) | `present` |
| `fn` | `quote_rule` | Classifies a trade by quote rule (compare to bid/ask) | [`crates/of_core/src/tracking.rs:542`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L542) | `present` |
| `fn` | `lee_ready` | Classifies using Lee-Ready: quote rule at bid/ask, tick rule at mid | [`crates/of_core/src/tracking.rs:553`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L553) | `present` |
| `fn` | `classify` | Returns the consensus classification by weighted majority vote across all methods | [`crates/of_core/src/tracking.rs:577`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L577) | `present` |
| `fn` | `last_votes` | Returns the last votes for debug/diagnostics | [`crates/of_core/src/tracking.rs:623`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L623) | `present` |
| `fn` | `reset` | Resets the classifier state | [`crates/of_core/src/tracking.rs:628`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L628) | `present` |
| `struct` | `VpinSnapshot` | A single VPIN snapshot | [`crates/of_core/src/tracking.rs:637`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L637) | `present` |
| `struct` | `VpinTracker` | Tracks Volume-Synchronized Probability of Informed Trading (VPIN) | [`crates/of_core/src/tracking.rs:671`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L671) | `present` |
| `fn` | `new` | Creates a new VPIN tracker with specified bucket volume and rolling window size | [`crates/of_core/src/tracking.rs:688`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L688) | `present` |
| `fn` | `with_toxicity_threshold` | Sets the toxicity threshold (z-score) | [`crates/of_core/src/tracking.rs:700`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L700) | `present` |
| `fn` | `on_trade` | Feeds classified volumes into the VPIN tracker | [`crates/of_core/src/tracking.rs:709`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L709) | `present` |
| `fn` | `snapshot` | Returns the current VPIN snapshot | [`crates/of_core/src/tracking.rs:732`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L732) | `present` |
| `fn` | `reset` | Resets all state | [`crates/of_core/src/tracking.rs:764`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L764) | `present` |
| `struct` | `KyleLambdaTracker` | Tracks Kyle's Lambda: `ΔP = α + λ * signed_volume + ε` over a rolling window | [`crates/of_core/src/tracking.rs:775`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L775) | `present` |
| `struct` | `KyleLambdaSnapshot` | Snapshot of Kyle's Lambda estimation | [`crates/of_core/src/tracking.rs:785`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L785) | `present` |
| `fn` | `new` | Creates a tracker that retains up to `window` samples | [`crates/of_core/src/tracking.rs:809`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L809) | `present` |
| `fn` | `on_trade` | Records a trade: signed volume (positive = buy) and price change | [`crates/of_core/src/tracking.rs:817`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L817) | `present` |
| `fn` | `snapshot` | Computes λ via OLS: `λ = cov(x,y) / var(x)`, α = mean(y) - λ * mean(x) | [`crates/of_core/src/tracking.rs:827`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L827) | `present` |
| `fn` | `reset` | Clears all recorded samples | [`crates/of_core/src/tracking.rs:888`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L888) | `present` |
| `struct` | `AmihudTracker` | Tracks Amihud Illiquidity: `\|return\| / dollar_volume` per bar | [`crates/of_core/src/tracking.rs:895`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L895) | `present` |
| `struct` | `AmihudSnapshot` | Snapshot of Amihud illiquidity | [`crates/of_core/src/tracking.rs:911`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L911) | `present` |
| `fn` | `new` | Creates a tracker with a rolling `window` of bars | [`crates/of_core/src/tracking.rs:932`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L932) | `present` |
| `fn` | `on_bar` | Records a bar: close price, dollar volume, previous close | [`crates/of_core/src/tracking.rs:940`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L940) | `present` |
| `fn` | `snapshot` | Returns the current Amihud illiquidity snapshot | [`crates/of_core/src/tracking.rs:958`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L958) | `present` |
| `fn` | `reset` | Clears all recorded bars | [`crates/of_core/src/tracking.rs:987`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L987) | `present` |
| `struct` | `CvdEnhancements` | Tracks CVD (Cumulative Volume Delta) enhancements: ratio, z-score, divergence | [`crates/of_core/src/tracking.rs:994`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L994) | `present` |
| `struct` | `CvdEnhancementSnapshot` | Snapshot of CVD enhancement metrics | [`crates/of_core/src/tracking.rs:1008`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1008) | `present` |
| `fn` | `new` | Creates a CVD enhancement tracker with the given rolling `window` | [`crates/of_core/src/tracking.rs:1029`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1029) | `present` |
| `fn` | `on_bar` | Records a bar's worth of delta, volume, and close price | [`crates/of_core/src/tracking.rs:1039`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1039) | `present` |
| `fn` | `snapshot` | Returns current CVD enhancement metrics | [`crates/of_core/src/tracking.rs:1054`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1054) | `present` |
| `fn` | `reset` | Clears all rolling CVD, volume, and price samples | [`crates/of_core/src/tracking.rs:1100`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1100) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `field` | `SymbolId` | `venue` | `: String` | [`crates/of_core/src/domain.rs:7`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L7) |
| `field` | `SymbolId` | `symbol` | `: String` | [`crates/of_core/src/domain.rs:9`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L9) |
| `variant` | `Side` | `Bid` | `Bid` | [`crates/of_core/src/domain.rs:16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L16) |
| `variant` | `Side` | `Ask` | `Ask` | [`crates/of_core/src/domain.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L18) |
| `variant` | `BookAction` | `Upsert` | `Upsert` | [`crates/of_core/src/domain.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L25) |
| `variant` | `BookAction` | `Delete` | `Delete` | [`crates/of_core/src/domain.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L27) |
| `field` | `BookUpdate` | `symbol` | `: SymbolId` | [`crates/of_core/src/domain.rs:34`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L34) |
| `field` | `BookUpdate` | `side` | `: Side` | [`crates/of_core/src/domain.rs:36`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L36) |
| `field` | `BookUpdate` | `level` | `: u16` | [`crates/of_core/src/domain.rs:38`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L38) |
| `field` | `BookUpdate` | `price` | `: i64` | [`crates/of_core/src/domain.rs:40`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L40) |
| `field` | `BookUpdate` | `size` | `: i64` | [`crates/of_core/src/domain.rs:42`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L42) |
| `field` | `BookUpdate` | `action` | `: BookAction` | [`crates/of_core/src/domain.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L44) |
| `field` | `BookUpdate` | `sequence` | `: u64` | [`crates/of_core/src/domain.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L46) |
| `field` | `BookUpdate` | `ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:48`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L48) |
| `field` | `BookUpdate` | `ts_recv_ns` | `: u64` | [`crates/of_core/src/domain.rs:50`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L50) |
| `field` | `BookLevel` | `level` | `: u16` | [`crates/of_core/src/domain.rs:57`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L57) |
| `field` | `BookLevel` | `price` | `: i64` | [`crates/of_core/src/domain.rs:59`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L59) |
| `field` | `BookLevel` | `size` | `: i64` | [`crates/of_core/src/domain.rs:61`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L61) |
| `field` | `BookSnapshot` | `symbol` | `: SymbolId` | [`crates/of_core/src/domain.rs:68`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L68) |
| `field` | `BookSnapshot` | `bids` | `: Vec<BookLevel>` | [`crates/of_core/src/domain.rs:70`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L70) |
| `field` | `BookSnapshot` | `asks` | `: Vec<BookLevel>` | [`crates/of_core/src/domain.rs:72`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L72) |
| `field` | `BookSnapshot` | `last_sequence` | `: u64` | [`crates/of_core/src/domain.rs:74`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L74) |
| `field` | `BookSnapshot` | `ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:76`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L76) |
| `field` | `BookSnapshot` | `ts_recv_ns` | `: u64` | [`crates/of_core/src/domain.rs:78`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L78) |
| `field` | `TradePrint` | `symbol` | `: SymbolId` | [`crates/of_core/src/domain.rs:85`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L85) |
| `field` | `TradePrint` | `price` | `: i64` | [`crates/of_core/src/domain.rs:87`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L87) |
| `field` | `TradePrint` | `size` | `: i64` | [`crates/of_core/src/domain.rs:89`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L89) |
| `field` | `TradePrint` | `aggressor_side` | `: Side` | [`crates/of_core/src/domain.rs:91`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L91) |
| `field` | `TradePrint` | `sequence` | `: u64` | [`crates/of_core/src/domain.rs:93`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L93) |
| `field` | `TradePrint` | `ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:95`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L95) |
| `field` | `TradePrint` | `ts_recv_ns` | `: u64` | [`crates/of_core/src/domain.rs:97`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L97) |
| `field` | `AnalyticsSnapshot` | `delta` | `: i64` | [`crates/of_core/src/domain.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L104) |
| `field` | `AnalyticsSnapshot` | `cumulative_delta` | `: i64` | [`crates/of_core/src/domain.rs:106`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L106) |
| `field` | `AnalyticsSnapshot` | `buy_volume` | `: i64` | [`crates/of_core/src/domain.rs:108`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L108) |
| `field` | `AnalyticsSnapshot` | `sell_volume` | `: i64` | [`crates/of_core/src/domain.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L110) |
| `field` | `AnalyticsSnapshot` | `last_price` | `: i64` | [`crates/of_core/src/domain.rs:112`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L112) |
| `field` | `AnalyticsSnapshot` | `point_of_control` | `: i64` | [`crates/of_core/src/domain.rs:114`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L114) |
| `field` | `AnalyticsSnapshot` | `value_area_low` | `: i64` | [`crates/of_core/src/domain.rs:116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L116) |
| `field` | `AnalyticsSnapshot` | `value_area_high` | `: i64` | [`crates/of_core/src/domain.rs:118`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L118) |
| `field` | `DerivedAnalyticsSnapshot` | `total_volume` | `: i64` | [`crates/of_core/src/domain.rs:125`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L125) |
| `field` | `DerivedAnalyticsSnapshot` | `trade_count` | `: u64` | [`crates/of_core/src/domain.rs:127`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L127) |
| `field` | `DerivedAnalyticsSnapshot` | `vwap` | `: i64` | [`crates/of_core/src/domain.rs:129`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L129) |
| `field` | `DerivedAnalyticsSnapshot` | `average_trade_size` | `: i64` | [`crates/of_core/src/domain.rs:131`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L131) |
| `field` | `DerivedAnalyticsSnapshot` | `imbalance_bps` | `: i64` | [`crates/of_core/src/domain.rs:133`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L133) |
| `field` | `SessionCandleSnapshot` | `open` | `: i64` | [`crates/of_core/src/domain.rs:140`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L140) |
| `field` | `SessionCandleSnapshot` | `high` | `: i64` | [`crates/of_core/src/domain.rs:142`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L142) |
| `field` | `SessionCandleSnapshot` | `low` | `: i64` | [`crates/of_core/src/domain.rs:144`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L144) |
| `field` | `SessionCandleSnapshot` | `close` | `: i64` | [`crates/of_core/src/domain.rs:146`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L146) |
| `field` | `SessionCandleSnapshot` | `trade_count` | `: u64` | [`crates/of_core/src/domain.rs:148`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L148) |
| `field` | `SessionCandleSnapshot` | `first_ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:150`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L150) |
| `field` | `SessionCandleSnapshot` | `last_ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:152`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L152) |
| `field` | `IntervalCandleSnapshot` | `window_ns` | `: u64` | [`crates/of_core/src/domain.rs:159`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L159) |
| `field` | `IntervalCandleSnapshot` | `open` | `: i64` | [`crates/of_core/src/domain.rs:161`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L161) |
| `field` | `IntervalCandleSnapshot` | `high` | `: i64` | [`crates/of_core/src/domain.rs:163`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L163) |
| `field` | `IntervalCandleSnapshot` | `low` | `: i64` | [`crates/of_core/src/domain.rs:165`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L165) |
| `field` | `IntervalCandleSnapshot` | `close` | `: i64` | [`crates/of_core/src/domain.rs:167`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L167) |
| `field` | `IntervalCandleSnapshot` | `trade_count` | `: u64` | [`crates/of_core/src/domain.rs:169`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L169) |
| `field` | `IntervalCandleSnapshot` | `total_volume` | `: i64` | [`crates/of_core/src/domain.rs:171`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L171) |
| `field` | `IntervalCandleSnapshot` | `vwap` | `: i64` | [`crates/of_core/src/domain.rs:173`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L173) |
| `field` | `IntervalCandleSnapshot` | `first_ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:175`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L175) |
| `field` | `IntervalCandleSnapshot` | `last_ts_exchange_ns` | `: u64` | [`crates/of_core/src/domain.rs:177`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L177) |
| `field` | `CompletedBar` | `timestamp_ns` | `: i64` | [`crates/of_core/src/domain.rs:184`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L184) |
| `field` | `CompletedBar` | `open` | `: i64` | [`crates/of_core/src/domain.rs:186`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L186) |
| `field` | `CompletedBar` | `high` | `: i64` | [`crates/of_core/src/domain.rs:188`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L188) |
| `field` | `CompletedBar` | `low` | `: i64` | [`crates/of_core/src/domain.rs:190`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L190) |
| `field` | `CompletedBar` | `close` | `: i64` | [`crates/of_core/src/domain.rs:192`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L192) |
| `field` | `CompletedBar` | `volume` | `: i64` | [`crates/of_core/src/domain.rs:194`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L194) |
| `field` | `CompletedBar` | `tick_count` | `: u64` | [`crates/of_core/src/domain.rs:196`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L196) |
| `field` | `CompletedBar` | `vwap` | `: i64` | [`crates/of_core/src/domain.rs:198`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L198) |
| `field` | `BookAnalyticsSnapshot` | `best_bid` | `: i64` | [`crates/of_core/src/domain.rs:205`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L205) |
| `field` | `BookAnalyticsSnapshot` | `best_ask` | `: i64` | [`crates/of_core/src/domain.rs:207`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L207) |
| `field` | `BookAnalyticsSnapshot` | `quoted_spread` | `: i64` | [`crates/of_core/src/domain.rs:209`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L209) |
| `field` | `BookAnalyticsSnapshot` | `relative_spread_bps` | `: i64` | [`crates/of_core/src/domain.rs:211`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L211) |
| `field` | `BookAnalyticsSnapshot` | `microprice` | `: i64` | [`crates/of_core/src/domain.rs:213`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L213) |
| `field` | `BookAnalyticsSnapshot` | `bid_depth` | `: i64` | [`crates/of_core/src/domain.rs:215`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L215) |
| `field` | `BookAnalyticsSnapshot` | `ask_depth` | `: i64` | [`crates/of_core/src/domain.rs:217`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L217) |
| `field` | `BookAnalyticsSnapshot` | `depth_imbalance_bps` | `: i64` | [`crates/of_core/src/domain.rs:220`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain.rs#L220) |
| `field` | `PatternSnapshot` | `imbalance_detected` | `: bool` | [`crates/of_core/src/patterns.rs:9`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L9) |
| `field` | `PatternSnapshot` | `stacked_imbalance_detected` | `: bool` | [`crates/of_core/src/patterns.rs:11`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L11) |
| `field` | `PatternSnapshot` | `absorption_detected` | `: bool` | [`crates/of_core/src/patterns.rs:13`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L13) |
| `field` | `PatternSnapshot` | `exhaustion_detected` | `: bool` | [`crates/of_core/src/patterns.rs:15`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L15) |
| `field` | `PatternSnapshot` | `initiation_detected` | `: bool` | [`crates/of_core/src/patterns.rs:17`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L17) |
| `field` | `PatternSnapshot` | `tailing_detected` | `: bool` | [`crates/of_core/src/patterns.rs:19`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L19) |
| `field` | `PatternSnapshot` | `iceberg_detected` | `: bool` | [`crates/of_core/src/patterns.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L21) |
| `field` | `PatternSnapshot` | `spoofing_detected` | `: bool` | [`crates/of_core/src/patterns.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L23) |
| `field` | `PatternSnapshot` | `flip_detected` | `: bool` | [`crates/of_core/src/patterns.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L25) |
| `field` | `PatternSnapshot` | `liquidity_gap_detected` | `: bool` | [`crates/of_core/src/patterns.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L27) |
| `field` | `PatternSnapshot` | `stop_hunt_detected` | `: bool` | [`crates/of_core/src/patterns.rs:29`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L29) |
| `field` | `PatternSnapshot` | `hidden_accumulation` | `: bool` | [`crates/of_core/src/patterns.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L31) |
| `field` | `PatternSnapshot` | `hidden_distribution` | `: bool` | [`crates/of_core/src/patterns.rs:33`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L33) |
| `field` | `PatternSnapshot` | `trapped_traders_detected` | `: bool` | [`crates/of_core/src/patterns.rs:35`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L35) |
| `field` | `PatternSnapshot` | `delta_clock_ns` | `: u64` | [`crates/of_core/src/patterns.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L37) |
| `field` | `PatternSnapshot` | `trend_day` | `: bool` | [`crates/of_core/src/patterns.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L39) |
| `field` | `PatternSnapshot` | `range_day` | `: bool` | [`crates/of_core/src/patterns.rs:41`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L41) |
| `field` | `PatternSnapshot` | `reversal_day` | `: bool` | [`crates/of_core/src/patterns.rs:43`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L43) |
| `field` | `PatternSnapshot` | `session_type_score` | `: f64` | [`crates/of_core/src/patterns.rs:45`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L45) |
| `field` | `PatternSnapshot` | `volume_entropy` | `: f64` | [`crates/of_core/src/patterns.rs:48`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L48) |
| `field` | `PatternSnapshot` | `volume_skew` | `: f64` | [`crates/of_core/src/patterns.rs:50`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L50) |
| `field` | `PatternSnapshot` | `initial_balance_high` | `: i64` | [`crates/of_core/src/patterns.rs:52`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L52) |
| `field` | `PatternSnapshot` | `initial_balance_low` | `: i64` | [`crates/of_core/src/patterns.rs:54`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L54) |
| `field` | `PatternSnapshot` | `hvn_count` | `: u32` | [`crates/of_core/src/patterns.rs:56`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L56) |
| `field` | `PatternSnapshot` | `lvn_count` | `: u32` | [`crates/of_core/src/patterns.rs:58`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L58) |
| `field` | `PatternSnapshot` | `vwap_per_bin_json` | `: [u8; 512]` | [`crates/of_core/src/patterns.rs:60`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L60) |
| `field` | `PatternSnapshot` | `composite_hvn` | `: u32` | [`crates/of_core/src/patterns.rs:62`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L62) |
| `field` | `PatternSnapshot` | `composite_lvn` | `: u32` | [`crates/of_core/src/patterns.rs:64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/patterns.rs#L64) |
| `variant` | `SignalState` | `Neutral` | `Neutral` | [`crates/of_core/src/quality.rs:7`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L7) |
| `variant` | `SignalState` | `LongBias` | `LongBias` | [`crates/of_core/src/quality.rs:9`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L9) |
| `variant` | `SignalState` | `ShortBias` | `ShortBias` | [`crates/of_core/src/quality.rs:11`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L11) |
| `variant` | `SignalState` | `Blocked` | `Blocked` | [`crates/of_core/src/quality.rs:13`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L13) |
| `field` | `SignalSnapshot` | `module_id` | `: &'static str` | [`crates/of_core/src/quality.rs:20`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L20) |
| `field` | `SignalSnapshot` | `state` | `: SignalState` | [`crates/of_core/src/quality.rs:22`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L22) |
| `field` | `SignalSnapshot` | `confidence_bps` | `: u16` | [`crates/of_core/src/quality.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L24) |
| `field` | `SignalSnapshot` | `quality_flags` | `: u32` | [`crates/of_core/src/quality.rs:26`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L26) |
| `field` | `SignalSnapshot` | `reason` | `: String` | [`crates/of_core/src/quality.rs:28`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L28) |
| `const` | `-` | `NONE` | `: Self = Self(0)` | [`crates/of_core/src/quality.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L37) |
| `const` | `-` | `STALE_FEED` | `: Self = Self(1 << 0)` | [`crates/of_core/src/quality.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L39) |
| `const` | `-` | `SEQUENCE_GAP` | `: Self = Self(1 << 1)` | [`crates/of_core/src/quality.rs:41`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L41) |
| `const` | `-` | `CLOCK_SKEW` | `: Self = Self(1 << 2)` | [`crates/of_core/src/quality.rs:43`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L43) |
| `const` | `-` | `DEPTH_TRUNCATED` | `: Self = Self(1 << 3)` | [`crates/of_core/src/quality.rs:45`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L45) |
| `const` | `-` | `OUT_OF_ORDER` | `: Self = Self(1 << 4)` | [`crates/of_core/src/quality.rs:47`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L47) |
| `const` | `-` | `ADAPTER_DEGRADED` | `: Self = Self(1 << 5)` | [`crates/of_core/src/quality.rs:49`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/quality.rs#L49) |
| `field` | `KineticEnergySnapshot` | `kinetic_energy` | `: f64` | [`crates/of_core/src/specialized.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L8) |
| `field` | `KineticEnergySnapshot` | `order_flow_momentum` | `: f64` | [`crates/of_core/src/specialized.rs:10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L10) |
| `field` | `KineticEnergySnapshot` | `energy_change` | `: f64` | [`crates/of_core/src/specialized.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L12) |
| `field` | `DarkPoolSnapshot` | `dark_volume_pct` | `: f64` | [`crates/of_core/src/specialized.rs:78`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L78) |
| `field` | `DarkPoolSnapshot` | `dark_zscore` | `: f64` | [`crates/of_core/src/specialized.rs:80`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L80) |
| `field` | `DarkPoolSnapshot` | `dark_lit_divergence` | `: bool` | [`crates/of_core/src/specialized.rs:82`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L82) |
| `field` | `OptionsFlowSnapshot` | `sweep_detected` | `: bool` | [`crates/of_core/src/specialized.rs:165`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L165) |
| `field` | `OptionsFlowSnapshot` | `put_call_ratio` | `: f64` | [`crates/of_core/src/specialized.rs:167`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L167) |
| `field` | `OptionsFlowSnapshot` | `delta_notional` | `: f64` | [`crates/of_core/src/specialized.rs:169`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L169) |
| `field` | `OptionsFlowSnapshot` | `gamma_positioning` | `: f64` | [`crates/of_core/src/specialized.rs:171`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L171) |
| `field` | `FuturesSnapshot` | `basis_bps` | `: f64` | [`crates/of_core/src/specialized.rs:253`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L253) |
| `field` | `FuturesSnapshot` | `calendar_spread` | `: f64` | [`crates/of_core/src/specialized.rs:255`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L255) |
| `field` | `FuturesSnapshot` | `settlement_pressure` | `: f64` | [`crates/of_core/src/specialized.rs:257`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L257) |
| `field` | `FuturesSnapshot` | `roll_progress` | `: f64` | [`crates/of_core/src/specialized.rs:259`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L259) |
| `field` | `VolatilitySignaturePoint` | `lag` | `: u32` | [`crates/of_core/src/specialized.rs:282`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L282) |
| `field` | `VolatilitySignaturePoint` | `rv` | `: f64` | [`crates/of_core/src/specialized.rs:284`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L284) |
| `field` | `VolatilitySignatureSnapshot` | `points` | `: [VolatilitySignaturePoint; 10]` | [`crates/of_core/src/specialized.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L292) |
| `field` | `VolatilitySignatureSnapshot` | `point_count` | `: u32` | [`crates/of_core/src/specialized.rs:294`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L294) |
| `field` | `VolatilitySignatureSnapshot` | `optimal_lag` | `: u32` | [`crates/of_core/src/specialized.rs:296`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L296) |
| `field` | `AgentTypeSnapshot` | `irp` | `: f64` | [`crates/of_core/src/specialized.rs:365`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L365) |
| `field` | `AgentTypeSnapshot` | `ipin` | `: f64` | [`crates/of_core/src/specialized.rs:367`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L367) |
| `field` | `AgentTypeSnapshot` | `ivpin` | `: f64` | [`crates/of_core/src/specialized.rs:369`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L369) |
| `field` | `AgentTypeSnapshot` | `hft_reflexivity` | `: f64` | [`crates/of_core/src/specialized.rs:371`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L371) |
| `field` | `LOBFeatureSnapshot` | `spread_bps` | `: f64` | [`crates/of_core/src/specialized.rs:449`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L449) |
| `field` | `LOBFeatureSnapshot` | `depth_imbalance` | `: f64` | [`crates/of_core/src/specialized.rs:451`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L451) |
| `field` | `LOBFeatureSnapshot` | `microprice` | `: f64` | [`crates/of_core/src/specialized.rs:453`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L453) |
| `field` | `LOBFeatureSnapshot` | `depth_slope` | `: f64` | [`crates/of_core/src/specialized.rs:455`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L455) |
| `field` | `LOBFeatureSnapshot` | `order_intensity` | `: f64` | [`crates/of_core/src/specialized.rs:457`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L457) |
| `field` | `LOBFeatureSnapshot` | `price_pressure_1` | `: f64` | [`crates/of_core/src/specialized.rs:459`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L459) |
| `field` | `LOBFeatureSnapshot` | `price_pressure_5` | `: f64` | [`crates/of_core/src/specialized.rs:461`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L461) |
| `field` | `LOBFeatureSnapshot` | `price_pressure_10` | `: f64` | [`crates/of_core/src/specialized.rs:463`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L463) |
| `field` | `LOBFeatureSnapshot` | `bid_ask_ratio_1` | `: f64` | [`crates/of_core/src/specialized.rs:465`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L465) |
| `field` | `LOBFeatureSnapshot` | `bid_ask_ratio_5` | `: f64` | [`crates/of_core/src/specialized.rs:467`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L467) |
| `field` | `LOBFeatureSnapshot` | `bid_ask_ratio_10` | `: f64` | [`crates/of_core/src/specialized.rs:469`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L469) |
| `field` | `LOBFeatureSnapshot` | `weighted_spread` | `: f64` | [`crates/of_core/src/specialized.rs:471`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L471) |
| `field` | `LOBFeatureSnapshot` | `volume_concentration` | `: f64` | [`crates/of_core/src/specialized.rs:473`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L473) |
| `field` | `LOBFeatureSnapshot` | `cancel_intensity` | `: f64` | [`crates/of_core/src/specialized.rs:475`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L475) |
| `field` | `LOBFeatureSnapshot` | `arrival_intensity` | `: f64` | [`crates/of_core/src/specialized.rs:477`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L477) |
| `field` | `LOBFeatureSnapshot` | `trade_flow_imbalance` | `: f64` | [`crates/of_core/src/specialized.rs:479`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L479) |
| `field` | `DarkLitCorrelationSnapshot` | `correlation` | `: f64` | [`crates/of_core/src/specialized.rs:590`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L590) |
| `field` | `DarkLitCorrelationSnapshot` | `siphon_active` | `: bool` | [`crates/of_core/src/specialized.rs:592`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L592) |
| `field` | `InstitutionalFlowSnapshot` | `institutional_buy_ratio` | `: f64` | [`crates/of_core/src/specialized.rs:667`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L667) |
| `field` | `InstitutionalFlowSnapshot` | `crowding_score` | `: f64` | [`crates/of_core/src/specialized.rs:669`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L669) |
| `field` | `OIAnalysisSnapshot` | `oi_divergence` | `: bool` | [`crates/of_core/src/specialized.rs:751`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L751) |
| `field` | `OIAnalysisSnapshot` | `oi_build_rate` | `: f64` | [`crates/of_core/src/specialized.rs:753`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L753) |
| `field` | `OIAnalysisSnapshot` | `max_pain_distance_bps` | `: f64` | [`crates/of_core/src/specialized.rs:755`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L755) |
| `field` | `FXSnapshot` | `cross_currency_correlation` | `: f64` | [`crates/of_core/src/specialized.rs:829`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L829) |
| `field` | `FixedIncomeSnapshot` | `yield_curve_positioning` | `: f64` | [`crates/of_core/src/specialized.rs:845`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L845) |
| `field` | `FixedIncomeSnapshot` | `duration_weighted_flow` | `: f64` | [`crates/of_core/src/specialized.rs:847`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L847) |
| `field` | `CryptoSnapshot` | `exchange_flow_balance` | `: f64` | [`crates/of_core/src/specialized.rs:864`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L864) |
| `field` | `CryptoSnapshot` | `funding_rate_basis` | `: f64` | [`crates/of_core/src/specialized.rs:866`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L866) |
| `field` | `CryptoSnapshot` | `wash_trading_score` | `: f64` | [`crates/of_core/src/specialized.rs:868`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L868) |
| `field` | `AlertRule` | `absorption_alert` | `: bool` | [`crates/of_core/src/specialized.rs:890`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L890) |
| `field` | `AlertRule` | `delta_divergence_alert` | `: bool` | [`crates/of_core/src/specialized.rs:892`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L892) |
| `field` | `AlertRule` | `stacked_imbalance_alert` | `: bool` | [`crates/of_core/src/specialized.rs:894`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L894) |
| `field` | `AlertRule` | `iceberg_alert` | `: bool` | [`crates/of_core/src/specialized.rs:896`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L896) |
| `field` | `AlertRule` | `vpin_toxic_alert` | `: bool` | [`crates/of_core/src/specialized.rs:898`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L898) |
| `field` | `AnalyticsConfig` | `vpin_volume_bucket` | `: i64` | [`crates/of_core/src/specialized.rs:989`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L989) |
| `field` | `AnalyticsConfig` | `vpin_max_buckets` | `: u32` | [`crates/of_core/src/specialized.rs:991`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L991) |
| `field` | `AnalyticsConfig` | `kyle_lambda_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:993`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L993) |
| `field` | `AnalyticsConfig` | `cvd_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:995`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L995) |
| `field` | `AnalyticsConfig` | `vol_estimator_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:997`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L997) |
| `field` | `AnalyticsConfig` | `noise_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:999`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L999) |
| `field` | `AnalyticsConfig` | `hasbrouck_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1001`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1001) |
| `field` | `AnalyticsConfig` | `almgren_chriss_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1003`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1003) |
| `field` | `AnalyticsConfig` | `acd_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1005`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1005) |
| `field` | `AnalyticsConfig` | `vol_signature_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1007`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1007) |
| `field` | `AnalyticsConfig` | `agent_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1009`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1009) |
| `field` | `AnalyticsConfig` | `agent_min_samples` | `: u32` | [`crates/of_core/src/specialized.rs:1011`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1011) |
| `field` | `AnalyticsConfig` | `agent_small_trade_threshold` | `: f64` | [`crates/of_core/src/specialized.rs:1013`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1013) |
| `field` | `AnalyticsConfig` | `institutional_trade_threshold` | `: i64` | [`crates/of_core/src/specialized.rs:1015`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1015) |
| `field` | `AnalyticsConfig` | `institutional_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1017`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1017) |
| `field` | `AnalyticsConfig` | `resiliency_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1019`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1019) |
| `field` | `AnalyticsConfig` | `spread_decomp_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1021`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1021) |
| `field` | `AnalyticsConfig` | `regime_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1023`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1023) |
| `field` | `AnalyticsConfig` | `cancel_arrival_window_ns` | `: u64` | [`crates/of_core/src/specialized.rs:1025`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1025) |
| `field` | `AnalyticsConfig` | `event_tracker_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1027`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1027) |
| `field` | `AnalyticsConfig` | `spread_tracker_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1029`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1029) |
| `field` | `AnalyticsConfig` | `default_max_len` | `: u32` | [`crates/of_core/src/specialized.rs:1031`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/specialized.rs#L1031) |
| `field` | `VolatilitySnapshot` | `classic_rv` | `: f64` | [`crates/of_core/src/statistics.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L8) |
| `field` | `VolatilitySnapshot` | `parkinson` | `: f64` | [`crates/of_core/src/statistics.rs:10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L10) |
| `field` | `VolatilitySnapshot` | `garman_klass` | `: f64` | [`crates/of_core/src/statistics.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L12) |
| `field` | `VolatilitySnapshot` | `yang_zhang` | `: f64` | [`crates/of_core/src/statistics.rs:14`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L14) |
| `field` | `NoiseSnapshot` | `noise_variance` | `: f64` | [`crates/of_core/src/statistics.rs:87`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L87) |
| `field` | `NoiseSnapshot` | `signal_to_noise` | `: f64` | [`crates/of_core/src/statistics.rs:89`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L89) |
| `field` | `HasbrouckSnapshot` | `permanent_impact` | `: f64` | [`crates/of_core/src/statistics.rs:162`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L162) |
| `field` | `HasbrouckSnapshot` | `temporary_impact` | `: f64` | [`crates/of_core/src/statistics.rs:164`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L164) |
| `field` | `HasbrouckSnapshot` | `information_share` | `: f64` | [`crates/of_core/src/statistics.rs:166`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L166) |
| `field` | `AlmgrenChrissSnapshot` | `permanent_impact_coef` | `: f64` | [`crates/of_core/src/statistics.rs:260`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L260) |
| `field` | `AlmgrenChrissSnapshot` | `temporary_impact_coef` | `: f64` | [`crates/of_core/src/statistics.rs:262`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L262) |
| `field` | `SpreadDecompositionSnapshot` | `adverse_selection` | `: f64` | [`crates/of_core/src/statistics.rs:331`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L331) |
| `field` | `SpreadDecompositionSnapshot` | `order_processing_cost` | `: f64` | [`crates/of_core/src/statistics.rs:333`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L333) |
| `field` | `SpreadDecompositionSnapshot` | `inventory_component` | `: f64` | [`crates/of_core/src/statistics.rs:335`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L335) |
| `field` | `SpreadDecompositionSnapshot` | `pin` | `: f64` | [`crates/of_core/src/statistics.rs:337`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L337) |
| `field` | `ACDSnapshot` | `mean_duration_ns` | `: f64` | [`crates/of_core/src/statistics.rs:411`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L411) |
| `field` | `ACDSnapshot` | `intensity` | `: f64` | [`crates/of_core/src/statistics.rs:413`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L413) |
| `field` | `ACDSnapshot` | `alpha` | `: f64` | [`crates/of_core/src/statistics.rs:415`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L415) |
| `field` | `ACDSnapshot` | `beta` | `: f64` | [`crates/of_core/src/statistics.rs:417`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L417) |
| `variant` | `Regime` | `Normal` | `Normal = 0` | [`crates/of_core/src/statistics.rs:501`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L501) |
| `variant` | `Regime` | `Stressed` | `Stressed = 1` | [`crates/of_core/src/statistics.rs:503`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L503) |
| `variant` | `Regime` | `FlashCrash` | `FlashCrash = 2` | [`crates/of_core/src/statistics.rs:505`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L505) |
| `variant` | `Regime` | `Quiet` | `Quiet = 3` | [`crates/of_core/src/statistics.rs:507`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L507) |
| `field` | `RegimeSnapshot` | `regime` | `: u32` | [`crates/of_core/src/statistics.rs:515`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L515) |
| `field` | `RegimeSnapshot` | `spread_z` | `: f64` | [`crates/of_core/src/statistics.rs:517`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L517) |
| `field` | `RegimeSnapshot` | `vol_z` | `: f64` | [`crates/of_core/src/statistics.rs:519`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L519) |
| `field` | `RegimeSnapshot` | `vpin_z` | `: f64` | [`crates/of_core/src/statistics.rs:521`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/statistics.rs#L521) |
| `field` | `SpreadSample` | `trade_price` | `: i64` | [`crates/of_core/src/tracking.rs:20`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L20) |
| `field` | `SpreadSample` | `mid_price` | `: i64` | [`crates/of_core/src/tracking.rs:22`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L22) |
| `field` | `SpreadSample` | `ts_exchange_ns` | `: u64` | [`crates/of_core/src/tracking.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L24) |
| `field` | `BookEventSample` | `side` | `: Side` | [`crates/of_core/src/tracking.rs:112`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L112) |
| `field` | `BookEventSample` | `action` | `: BookAction` | [`crates/of_core/src/tracking.rs:114`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L114) |
| `field` | `BookEventSample` | `size` | `: i64` | [`crates/of_core/src/tracking.rs:116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L116) |
| `field` | `BookEventSample` | `ts_exchange_ns` | `: u64` | [`crates/of_core/src/tracking.rs:118`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L118) |
| `field` | `BookEventAnalyticsSnapshot` | `bid_arrival_rate` | `: f64` | [`crates/of_core/src/tracking.rs:262`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L262) |
| `field` | `BookEventAnalyticsSnapshot` | `ask_arrival_rate` | `: f64` | [`crates/of_core/src/tracking.rs:264`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L264) |
| `field` | `BookEventAnalyticsSnapshot` | `bid_cancel_rate` | `: f64` | [`crates/of_core/src/tracking.rs:266`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L266) |
| `field` | `BookEventAnalyticsSnapshot` | `ask_cancel_rate` | `: f64` | [`crates/of_core/src/tracking.rs:268`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L268) |
| `field` | `BookEventAnalyticsSnapshot` | `change_intensity` | `: f64` | [`crates/of_core/src/tracking.rs:270`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L270) |
| `field` | `BookEventAnalyticsSnapshot` | `bid_event_volume` | `: i64` | [`crates/of_core/src/tracking.rs:272`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L272) |
| `field` | `BookEventAnalyticsSnapshot` | `ask_event_volume` | `: i64` | [`crates/of_core/src/tracking.rs:274`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L274) |
| `field` | `ResiliencySample` | `pre_bid_depth` | `: i64` | [`crates/of_core/src/tracking.rs:317`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L317) |
| `field` | `ResiliencySample` | `pre_ask_depth` | `: i64` | [`crates/of_core/src/tracking.rs:319`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L319) |
| `field` | `ResiliencySample` | `post_ts` | `: u64` | [`crates/of_core/src/tracking.rs:321`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L321) |
| `field` | `ResiliencySample` | `post_bid_depth` | `: i64` | [`crates/of_core/src/tracking.rs:323`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L323) |
| `field` | `ResiliencySample` | `post_ask_depth` | `: i64` | [`crates/of_core/src/tracking.rs:325`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L325) |
| `field` | `ResiliencySample` | `recovery_ts` | `: u64` | [`crates/of_core/src/tracking.rs:327`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L327) |
| `field` | `ResiliencySnapshot` | `recovery_time_ms` | `: f64` | [`crates/of_core/src/tracking.rs:435`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L435) |
| `field` | `ResiliencySnapshot` | `depth_elasticity` | `: f64` | [`crates/of_core/src/tracking.rs:437`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L437) |
| `variant` | `ClassificationVote` | `Buy` | `Buy` | [`crates/of_core/src/tracking.rs:453`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L453) |
| `variant` | `ClassificationVote` | `Sell` | `Sell` | [`crates/of_core/src/tracking.rs:455`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L455) |
| `variant` | `ClassificationVote` | `Neutral` | `Neutral` | [`crates/of_core/src/tracking.rs:457`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L457) |
| `field` | `ClassifierWeights` | `tick_weight` | `: f64` | [`crates/of_core/src/tracking.rs:478`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L478) |
| `field` | `ClassifierWeights` | `quote_weight` | `: f64` | [`crates/of_core/src/tracking.rs:480`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L480) |
| `field` | `ClassifierWeights` | `lee_ready_weight` | `: f64` | [`crates/of_core/src/tracking.rs:482`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L482) |
| `field` | `VpinSnapshot` | `vpin` | `: f64` | [`crates/of_core/src/tracking.rs:639`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L639) |
| `field` | `VpinSnapshot` | `vpin_zscore` | `: f64` | [`crates/of_core/src/tracking.rs:641`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L641) |
| `field` | `VpinSnapshot` | `vpin_mean` | `: f64` | [`crates/of_core/src/tracking.rs:643`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L643) |
| `field` | `VpinSnapshot` | `vpin_std` | `: f64` | [`crates/of_core/src/tracking.rs:645`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L645) |
| `field` | `VpinSnapshot` | `is_toxic` | `: bool` | [`crates/of_core/src/tracking.rs:647`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L647) |
| `field` | `VpinSnapshot` | `bucket_count` | `: u64` | [`crates/of_core/src/tracking.rs:649`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L649) |
| `field` | `KyleLambdaSnapshot` | `lambda_bps` | `: f64` | [`crates/of_core/src/tracking.rs:787`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L787) |
| `field` | `KyleLambdaSnapshot` | `r_squared` | `: f64` | [`crates/of_core/src/tracking.rs:789`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L789) |
| `field` | `KyleLambdaSnapshot` | `average_lambda_bps` | `: f64` | [`crates/of_core/src/tracking.rs:791`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L791) |
| `field` | `KyleLambdaSnapshot` | `sample_count` | `: u32` | [`crates/of_core/src/tracking.rs:793`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L793) |
| `field` | `AmihudSnapshot` | `amihud_ratio` | `: f64` | [`crates/of_core/src/tracking.rs:913`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L913) |
| `field` | `AmihudSnapshot` | `average_illiquidity` | `: f64` | [`crates/of_core/src/tracking.rs:915`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L915) |
| `field` | `AmihudSnapshot` | `bar_count` | `: u32` | [`crates/of_core/src/tracking.rs:917`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L917) |
| `field` | `CvdEnhancementSnapshot` | `delta_ratio` | `: f64` | [`crates/of_core/src/tracking.rs:1010`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1010) |
| `field` | `CvdEnhancementSnapshot` | `delta_zscore` | `: f64` | [`crates/of_core/src/tracking.rs:1012`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1012) |
| `field` | `CvdEnhancementSnapshot` | `divergence_detected` | `: bool` | [`crates/of_core/src/tracking.rs:1014`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/tracking.rs#L1014) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
