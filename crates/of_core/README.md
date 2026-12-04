# of_core

`of_core` defines the canonical data model and analytics primitives used across the Orderflow stack.
It is provider-agnostic and intentionally lightweight so every binding (C, Python, Java) can rely on
the same normalized semantics.

## What This Crate Contains

- Market identity: [`SymbolId`](src/domain/domain.rs#L15)
- Event model: [`TradePrint`](src/domain/domain.rs#L93), [`BookUpdate`](src/domain/domain.rs#L42), [`BookLevel`](src/domain/domain.rs#L65), [`BookSnapshot`](src/domain/domain.rs#L76), [`Side`](src/domain/domain.rs#L24), [`BookAction`](src/domain/domain.rs#L33)
- Quality flags: [`DataQualityFlags`](src/analytics/quality.rs#L43)
- Runtime outputs: [`AnalyticsSnapshot`](src/domain/domain.rs#L112), [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133), [`SessionCandleSnapshot`](src/domain/domain.rs#L148), [`IntervalCandleSnapshot`](src/domain/domain.rs#L167), [`SignalSnapshot`](src/analytics/quality.rs#L28), [`SignalState`](src/analytics/quality.rs#L15)
- Deterministic analytics engine: [`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22)

## What's New in 0.6.0

The 0.6.0 candidate keeps the established domain and session analytics
contracts additive while adding bounded state and deterministic replay
boundaries:

- Native accumulator state can be captured and validated through
  [`AnalyticsAccumulator::capture_state`](src/analytics/checkpoint/mod.rs#L37) and restored into an independent
  candidate with [`AnalyticsAccumulator::from_state`](src/analytics/checkpoint/mod.rs#L101).
- Auxiliary trackers and models implement
  [`AnalyticsOwnerCheckpoint`](src/analytics/owner_state/mod.rs#L194), with explicit owner identity, schema framing,
  collection and heap budgets, and transactional restoration.
- Pattern analytics add opt-in replay methods that accept caller-supplied
  observation times and reject invalid updates before semantic state changes.
- Book snapshots expose reusable spread, microprice, depth, and imbalance
  calculations through [`BookAnalyticsSnapshot`](src/domain/domain.rs#L213) and the linked book-analysis
  functions.
- Fixed-interval bars remain optional through the [`tickbar` feature](Cargo.toml#L25); the
  original session accumulator and quality-flag contracts remain available
  without it.

Execution and order-management contracts remain in the execution crates; the
host combines those with core market data and analytics at the application
boundary. See the [0.6.0 release notes](../../RELEASE_NOTES.md) for release
scope and compatibility details.

## Public API Reference

The tables map the crate’s public types, enum variants, fields, methods, constants, and free functions to their exact declarations or implementations. Public fields and enum variants link to their individual source lines; method links open the implementation. The description column summarizes each type’s role.

### Market identity, events, and book analytics

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`SymbolId`](src/domain/domain.rs#L15) | Canonical market symbol identifier used across venues. | <strong>Fields:</strong> [`SymbolId::venue`](src/domain/domain.rs#L17) — Venue/exchange identifier, e.g. CME or BINANCE.<br>[`SymbolId::symbol`](src/domain/domain.rs#L19) — Instrument symbol in venue format. |
| [`Side`](src/domain/domain.rs#L24) | Trade or book side. | [`Side::Bid`](src/domain/domain.rs#L26) — Bid/buy side.<br>[`Side::Ask`](src/domain/domain.rs#L28) — Ask/sell side. |
| [`BookAction`](src/domain/domain.rs#L33) | Book mutation kind. | [`BookAction::Upsert`](src/domain/domain.rs#L35) — Insert or update a price level.<br>[`BookAction::Delete`](src/domain/domain.rs#L37) — Remove a price level. |
| [`BookUpdate`](src/domain/domain.rs#L42) | Level-2 order book update. | <strong>Fields:</strong> [`BookUpdate::symbol`](src/domain/domain.rs#L44) — Symbol that produced the update.<br>[`BookUpdate::side`](src/domain/domain.rs#L46) — Side being mutated.<br>[`BookUpdate::level`](src/domain/domain.rs#L48) — Level index from top of book.<br>[`BookUpdate::price`](src/domain/domain.rs#L50) — Price in integer ticks or price units.<br>[`BookUpdate::size`](src/domain/domain.rs#L52) — Quantity/size at level.<br>[`BookUpdate::action`](src/domain/domain.rs#L54) — Mutation operation.<br>[`BookUpdate::sequence`](src/domain/domain.rs#L56) — Venue sequence number when available.<br>[`BookUpdate::ts_exchange_ns`](src/domain/domain.rs#L58) — Exchange timestamp in nanoseconds.<br>[`BookUpdate::ts_recv_ns`](src/domain/domain.rs#L60) — Local receive timestamp in nanoseconds. |
| [`BookLevel`](src/domain/domain.rs#L65) | One normalized price level in a materialized book snapshot. | <strong>Fields:</strong> [`BookLevel::level`](src/domain/domain.rs#L67) — Level index from top of book.<br>[`BookLevel::price`](src/domain/domain.rs#L69) — Level price in integer ticks or price units.<br>[`BookLevel::size`](src/domain/domain.rs#L71) — Aggregated size at this level. |
| [`BookSnapshot`](src/domain/domain.rs#L76) | Materialized order-book snapshot for a symbol. | <strong>Fields:</strong> [`BookSnapshot::symbol`](src/domain/domain.rs#L78) — Snapshot symbol identity.<br>[`BookSnapshot::bids`](src/domain/domain.rs#L80) — Bid-side levels ordered by level.<br>[`BookSnapshot::asks`](src/domain/domain.rs#L82) — Ask-side levels ordered by level.<br>[`BookSnapshot::last_sequence`](src/domain/domain.rs#L84) — Sequence number from the last applied book event.<br>[`BookSnapshot::ts_exchange_ns`](src/domain/domain.rs#L86) — Exchange timestamp from the last applied book event.<br>[`BookSnapshot::ts_recv_ns`](src/domain/domain.rs#L88) — Local receive timestamp from the last applied book event. |
| [`TradePrint`](src/domain/domain.rs#L93) | Last-trade print/tick. | <strong>Fields:</strong> [`TradePrint::symbol`](src/domain/domain.rs#L95) — Symbol that traded.<br>[`TradePrint::price`](src/domain/domain.rs#L97) — Trade price.<br>[`TradePrint::size`](src/domain/domain.rs#L99) — Trade size.<br>[`TradePrint::aggressor_side`](src/domain/domain.rs#L101) — Aggressor side for the print.<br>[`TradePrint::sequence`](src/domain/domain.rs#L103) — Venue sequence number when available.<br>[`TradePrint::ts_exchange_ns`](src/domain/domain.rs#L105) — Exchange timestamp in nanoseconds.<br>[`TradePrint::ts_recv_ns`](src/domain/domain.rs#L107) — Local receive timestamp in nanoseconds. |
| [`AnalyticsSnapshot`](src/domain/domain.rs#L112) | Aggregated analytics for a symbol/session. | <strong>Fields:</strong> [`AnalyticsSnapshot::delta`](src/domain/domain.rs#L114) — Session delta (buy minus sell).<br>[`AnalyticsSnapshot::cumulative_delta`](src/domain/domain.rs#L116) — Cumulative delta across session.<br>[`AnalyticsSnapshot::buy_volume`](src/domain/domain.rs#L118) — Total buy-side volume.<br>[`AnalyticsSnapshot::sell_volume`](src/domain/domain.rs#L120) — Total sell-side volume.<br>[`AnalyticsSnapshot::last_price`](src/domain/domain.rs#L122) — Last traded price.<br>[`AnalyticsSnapshot::point_of_control`](src/domain/domain.rs#L124) — Point of control (highest volume price).<br>[`AnalyticsSnapshot::value_area_low`](src/domain/domain.rs#L126) — Lower bound of value area.<br>[`AnalyticsSnapshot::value_area_high`](src/domain/domain.rs#L128) — Upper bound of value area. |
| [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133) | Additive derived analytics computed from the current session accumulator state. | <strong>Fields:</strong> [`DerivedAnalyticsSnapshot::total_volume`](src/domain/domain.rs#L135) — Session total volume (buy_volume + sell_volume).<br>[`DerivedAnalyticsSnapshot::trade_count`](src/domain/domain.rs#L137) — Number of trades observed in the current analytics session.<br>[`DerivedAnalyticsSnapshot::vwap`](src/domain/domain.rs#L139) — Session volume-weighted average price in integer price units.<br>[`DerivedAnalyticsSnapshot::average_trade_size`](src/domain/domain.rs#L141) — Mean trade size for the current analytics session.<br>[`DerivedAnalyticsSnapshot::imbalance_bps`](src/domain/domain.rs#L143) — Directional imbalance expressed in basis points of total volume. |
| [`SessionCandleSnapshot`](src/domain/domain.rs#L148) | Session candle-style summary derived from the current analytics session. | <strong>Fields:</strong> [`SessionCandleSnapshot::open`](src/domain/domain.rs#L150) — First trade price observed in the current analytics session.<br>[`SessionCandleSnapshot::high`](src/domain/domain.rs#L152) — Highest trade price observed in the current analytics session.<br>[`SessionCandleSnapshot::low`](src/domain/domain.rs#L154) — Lowest trade price observed in the current analytics session.<br>[`SessionCandleSnapshot::close`](src/domain/domain.rs#L156) — Most recent trade price observed in the current analytics session.<br>[`SessionCandleSnapshot::trade_count`](src/domain/domain.rs#L158) — Number of trades included in the current candle/session view.<br>[`SessionCandleSnapshot::first_ts_exchange_ns`](src/domain/domain.rs#L160) — Exchange timestamp of the first trade in the current session candle.<br>[`SessionCandleSnapshot::last_ts_exchange_ns`](src/domain/domain.rs#L162) — Exchange timestamp of the latest trade in the current session candle. |
| [`IntervalCandleSnapshot`](src/domain/domain.rs#L167) | Rolling interval candle-style summary derived from recent session trades. | <strong>Fields:</strong> [`IntervalCandleSnapshot::window_ns`](src/domain/domain.rs#L169) — Width of the rolling interval represented by this snapshot.<br>[`IntervalCandleSnapshot::open`](src/domain/domain.rs#L171) — First trade price included in the interval.<br>[`IntervalCandleSnapshot::high`](src/domain/domain.rs#L173) — Highest trade price included in the interval.<br>[`IntervalCandleSnapshot::low`](src/domain/domain.rs#L175) — Lowest trade price included in the interval.<br>[`IntervalCandleSnapshot::close`](src/domain/domain.rs#L177) — Latest trade price included in the interval.<br>[`IntervalCandleSnapshot::trade_count`](src/domain/domain.rs#L179) — Number of trades included in the interval.<br>[`IntervalCandleSnapshot::total_volume`](src/domain/domain.rs#L181) — Total traded volume in the interval.<br>[`IntervalCandleSnapshot::vwap`](src/domain/domain.rs#L183) — Interval volume-weighted average price in integer price units.<br>[`IntervalCandleSnapshot::first_ts_exchange_ns`](src/domain/domain.rs#L185) — Exchange timestamp of the first trade in the interval.<br>[`IntervalCandleSnapshot::last_ts_exchange_ns`](src/domain/domain.rs#L187) — Exchange timestamp of the latest trade in the interval. |
| [`CompletedBar`](src/domain/domain.rs#L192) | A completed fixed-interval OHLCV bar. | <strong>Fields:</strong> [`CompletedBar::timestamp_ns`](src/domain/domain.rs#L194) — Bar timestamp (start of interval) in nanoseconds.<br>[`CompletedBar::open`](src/domain/domain.rs#L196) — Open price in integer price units.<br>[`CompletedBar::high`](src/domain/domain.rs#L198) — High price in integer price units.<br>[`CompletedBar::low`](src/domain/domain.rs#L200) — Low price in integer price units.<br>[`CompletedBar::close`](src/domain/domain.rs#L202) — Close price in integer price units.<br>[`CompletedBar::volume`](src/domain/domain.rs#L204) — Total volume traded in the interval.<br>[`CompletedBar::tick_count`](src/domain/domain.rs#L206) — Number of ticks in the interval.<br>[`CompletedBar::vwap`](src/domain/domain.rs#L208) — Volume-weighted average price. |
| [`BookAnalyticsSnapshot`](src/domain/domain.rs#L213) | Snapshot of book-derived analytics computed from an order book snapshot. | <strong>Fields:</strong> [`BookAnalyticsSnapshot::best_bid`](src/domain/domain.rs#L215) — Best bid price.<br>[`BookAnalyticsSnapshot::best_ask`](src/domain/domain.rs#L217) — Best ask price.<br>[`BookAnalyticsSnapshot::quoted_spread`](src/domain/domain.rs#L219) — Quoted spread (best_ask - best_bid) in price units.<br>[`BookAnalyticsSnapshot::relative_spread_bps`](src/domain/domain.rs#L221) — Relative spread in basis points of the mid-price.<br>[`BookAnalyticsSnapshot::microprice`](src/domain/domain.rs#L223) — Microprice: volume-weighted price using inside bid/ask depth.<br>[`BookAnalyticsSnapshot::bid_depth`](src/domain/domain.rs#L225) — Total bid-side volume across all levels.<br>[`BookAnalyticsSnapshot::ask_depth`](src/domain/domain.rs#L227) — Total ask-side volume across all levels.<br>[`BookAnalyticsSnapshot::depth_imbalance_bps`](src/domain/domain.rs#L230) — Depth imbalance in basis points ((bid - ask) / (bid + ask) * 10000). |
| [`compute_book_analytics`](src/domain/domain.rs#L238) | Computes book-derived analytics from a materialized order book snapshot. | Module-level function. |
| [`compute_weighted_average_price`](src/domain/domain.rs#L302) | Computes the weighted average price for an order of qty shares walking the book. | Module-level function. |
| [`compute_depth_slope`](src/domain/domain.rs#L348) | Computes the depth slope — average volume decay per level away from the top of book. | Module-level function. |
| [`compute_mid_price`](src/domain/domain.rs#L379) | Returns the mid price from a book snapshot, or None if either side is empty. | Module-level function. |
| [`compute_effective_spread_bps`](src/domain/domain.rs#L389) | Computes effective spread in basis points for a single trade. | Module-level function. |
| [`compute_realised_spread_bps`](src/domain/domain.rs#L401) | Computes realised spread in basis points. | Module-level function. |

### Trade-driven session accumulation

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22) | In-memory accumulator that updates analytics state from normalized trades. | <strong>Methods/constants:</strong> [`AnalyticsAccumulator::capture_state`](src/analytics/checkpoint/mod.rs#L37), [`AnalyticsAccumulator::profile_level_count`](src/analytics/accumulator.rs#L61), [`AnalyticsAccumulator::contains_profile_price`](src/analytics/accumulator.rs#L67), [`AnalyticsAccumulator::on_trade`](src/analytics/accumulator.rs#L71)<br>[`AnalyticsAccumulator::from_state`](src/analytics/checkpoint/mod.rs#L101), [`AnalyticsAccumulator::reset_session_delta`](src/analytics/accumulator.rs#L149), [`AnalyticsAccumulator::reset_session`](src/analytics/accumulator.rs#L160), [`AnalyticsAccumulator::snapshot`](src/analytics/accumulator.rs#L170)<br>[`AnalyticsAccumulator::enable_tickbar_state_retention`](src/analytics/checkpoint/mod.rs#L171), [`AnalyticsAccumulator::derived_snapshot`](src/analytics/accumulator.rs#L175), [`AnalyticsAccumulator::session_candle_snapshot`](src/analytics/accumulator.rs#L202), [`AnalyticsAccumulator::try_on_trade_checkpointed`](src/analytics/checkpoint/mod.rs#L203)<br>[`AnalyticsAccumulator::interval_candle_snapshot`](src/analytics/accumulator.rs#L207), [`AnalyticsAccumulator::with_tickbar`](src/analytics/accumulator.rs#L260), [`AnalyticsAccumulator::bar_series`](src/analytics/accumulator.rs#L276), [`AnalyticsAccumulator::reset_tickbar`](src/analytics/accumulator.rs#L315) |

### Signals and data quality

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`SignalState`](src/analytics/quality.rs#L15) | Output state emitted by signal modules. | [`SignalState::Neutral`](src/analytics/quality.rs#L17) — No directional bias.<br>[`SignalState::LongBias`](src/analytics/quality.rs#L19) — Long/buy bias.<br>[`SignalState::ShortBias`](src/analytics/quality.rs#L21) — Short/sell bias.<br>[`SignalState::Blocked`](src/analytics/quality.rs#L23) — Blocked due to data-quality gating. |
| [`SignalSnapshot`](src/analytics/quality.rs#L28) | Snapshot of a signal module evaluation. | <strong>Fields:</strong> [`SignalSnapshot::module_id`](src/analytics/quality.rs#L30) — Stable signal module identifier.<br>[`SignalSnapshot::state`](src/analytics/quality.rs#L32) — Current state.<br>[`SignalSnapshot::confidence_bps`](src/analytics/quality.rs#L34) — Confidence in basis points.<br>[`SignalSnapshot::quality_flags`](src/analytics/quality.rs#L36) — Active quality flags bits.<br>[`SignalSnapshot::reason`](src/analytics/quality.rs#L38) — Human-readable reason for current state. |
| [`DataQualityFlags(u32)`](src/analytics/quality.rs#L43) | Bitset wrapper for feed-quality flags. | <strong>Methods/constants:</strong> [`DataQualityFlags::NONE`](src/analytics/quality.rs#L47), [`DataQualityFlags::STALE_FEED`](src/analytics/quality.rs#L49), [`DataQualityFlags::SEQUENCE_GAP`](src/analytics/quality.rs#L51), [`DataQualityFlags::CLOCK_SKEW`](src/analytics/quality.rs#L53)<br>[`DataQualityFlags::DEPTH_TRUNCATED`](src/analytics/quality.rs#L55), [`DataQualityFlags::OUT_OF_ORDER`](src/analytics/quality.rs#L57), [`DataQualityFlags::ADAPTER_DEGRADED`](src/analytics/quality.rs#L59), [`DataQualityFlags::bits`](src/analytics/quality.rs#L62)<br>[`DataQualityFlags::from_bits_truncate`](src/analytics/quality.rs#L67), [`DataQualityFlags::intersects`](src/analytics/quality.rs#L72) |

### Pattern detection and deterministic replay

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`PatternReplayError`](src/analytics/patterns/replay.rs#L13) | A guarded pattern update could not be admitted; semantic state is unchanged. | [`PatternReplayError::NegativeVolume`](src/analytics/patterns/replay.rs#L15) — A trade has negative volume.<br>[`PatternReplayError::ArithmeticOverflow`](src/analytics/patterns/replay.rs#L17) — A native counter, level volume or delta difference would overflow.<br>[`PatternReplayError::AllocationFailed`](src/analytics/patterns/replay.rs#L19) — Reserving storage needed for the update failed.; <strong>Trait implementations:</strong> [`Display::fmt for PatternReplayError`](src/analytics/patterns/replay.rs#L22) |
| [`PatternSnapshot`](src/analytics/patterns.rs#L23) | All detected practitioner patterns in one snapshot. | <strong>Fields:</strong> [`PatternSnapshot::imbalance_detected`](src/analytics/patterns.rs#L25) — Imbalance: ask/bid volume > threshold at a level.<br>[`PatternSnapshot::stacked_imbalance_detected`](src/analytics/patterns.rs#L27) — Stacked imbalance: 3+ consecutive levels same-direction imbalance.<br>[`PatternSnapshot::absorption_detected`](src/analytics/patterns.rs#L29) — Absorption: high volume at level, delta positive, price stalls.<br>[`PatternSnapshot::exhaustion_detected`](src/analytics/patterns.rs#L31) — Exhaustion: shrinking delta on successive pushes in trend.<br>[`PatternSnapshot::initiation_detected`](src/analytics/patterns.rs#L33) — Initiation: sudden volume + delta spike breaking through level.<br>[`PatternSnapshot::tailing_detected`](src/analytics/patterns.rs#L35) — Tailing: price rejects a level with large one-sided volume.<br>[`PatternSnapshot::iceberg_detected`](src/analytics/patterns.rs#L37) — Iceberg: same level refills after being hit.<br>[`PatternSnapshot::spoofing_detected`](src/analytics/patterns.rs#L39) — Spoofing: large order appears, sits briefly, cancels.<br>[`PatternSnapshot::flip_detected`](src/analytics/patterns.rs#L41) — Flip: large bid cancels, reappears as large ask (or vice versa).<br>[`PatternSnapshot::liquidity_gap_detected`](src/analytics/patterns.rs#L43) — Liquidity gap: price zone with minimal orders between dense zones.<br>[`PatternSnapshot::stop_hunt_detected`](src/analytics/patterns.rs#L45) — Stop hunt: price pierces known level, immediately reverses.<br>[`PatternSnapshot::hidden_accumulation`](src/analytics/patterns.rs#L47) — Hidden accumulation: price flat/declining, CVD rising.<br>[`PatternSnapshot::hidden_distribution`](src/analytics/patterns.rs#L49) — Hidden distribution: price flat/rising, CVD declining.<br>[`PatternSnapshot::trapped_traders_detected`](src/analytics/patterns.rs#L51) — Trapped traders: aggressive push through level, then rejection.<br>[`PatternSnapshot::delta_clock_ns`](src/analytics/patterns.rs#L53) — Delta-clock elapsed (ns) since last significant delta event.<br>[`PatternSnapshot::trend_day`](src/analytics/patterns.rs#L55) — Trend day: price beyond initial balance with sustained delta.<br>[`PatternSnapshot::range_day`](src/analytics/patterns.rs#L57) — Range day: price oscillates inside initial balance.<br>[`PatternSnapshot::reversal_day`](src/analytics/patterns.rs#L59) — Reversal day: trend fails at key level, delta diverges.<br>[`PatternSnapshot::session_type_score`](src/analytics/patterns.rs#L61) — Session type score: 0.0=range, 1.0=trend.<br>[`PatternSnapshot::volume_entropy`](src/analytics/patterns.rs#L64) — Entropy of volume distribution across price bins.<br>[`PatternSnapshot::volume_skew`](src/analytics/patterns.rs#L66) — Volume-weighted skew of distribution.<br>[`PatternSnapshot::initial_balance_high`](src/analytics/patterns.rs#L68) — Initial balance high price.<br>[`PatternSnapshot::initial_balance_low`](src/analytics/patterns.rs#L70) — Initial balance low price.<br>[`PatternSnapshot::hvn_count`](src/analytics/patterns.rs#L72) — Number of high volume nodes (bins above mean).<br>[`PatternSnapshot::lvn_count`](src/analytics/patterns.rs#L74) — Number of low volume nodes (bins below mean / 2).<br>[`PatternSnapshot::vwap_per_bin_json`](src/analytics/patterns.rs#L76) — VWAP per bin (price→vwap map serialized as JSON in string form).<br>[`PatternSnapshot::composite_hvn`](src/analytics/patterns.rs#L78) — Composite profile: multi-session merged HVN/LVN count.<br>[`PatternSnapshot::composite_lvn`](src/analytics/patterns.rs#L80) — Composite profile: multi-session merged LVN count.; <strong>Trait implementations:</strong> [`Default::default for PatternSnapshot`](src/analytics/patterns.rs#L84) |
| [`PatternDetector`](src/analytics/patterns.rs#L123) | Detects practitioner orderflow patterns from book and trade data. | <strong>Methods/constants:</strong> [`PatternDetector::try_on_trade_replay`](src/analytics/patterns/replay.rs#L39), [`PatternDetector::try_on_book_update_at`](src/analytics/patterns/replay.rs#L95), [`PatternDetector::snapshot_at`](src/analytics/patterns/replay.rs#L160), [`PatternDetector::new`](src/analytics/patterns.rs#L184)<br>[`PatternDetector::on_trade`](src/analytics/patterns.rs#L221), [`PatternDetector::on_book_update`](src/analytics/patterns.rs#L319), [`PatternDetector::snapshot`](src/analytics/patterns.rs#L463), [`PatternDetector::reset`](src/analytics/patterns.rs#L847); <strong>Trait implementations:</strong> [`Default::default for PatternDetector`](src/analytics/patterns.rs#L177); <strong>Checkpoint implementation:</strong> [`owner_codec! for PatternDetector`](src/analytics/owner_state/patterns.rs#L12) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |

### Stateful analytics trackers

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`SpreadTracker`](src/analytics/tracking.rs#L22) | Tracks effective and realised spread for recent trades. | <strong>Methods/constants:</strong> [`SpreadTracker::new`](src/analytics/tracking.rs#L42), [`SpreadTracker::on_trade`](src/analytics/tracking.rs#L50), [`SpreadTracker::last_effective_spread_bps`](src/analytics/tracking.rs#L64), [`SpreadTracker::average_half_spread_cost_bps`](src/analytics/tracking.rs#L72)<br>[`SpreadTracker::realised_spread_bps`](src/analytics/tracking.rs#L89), [`SpreadTracker::sample_count`](src/analytics/tracking.rs#L102), [`SpreadTracker::reset`](src/analytics/tracking.rs#L107); <strong>Checkpoint implementation:</strong> [`owner_codec! for SpreadTracker`](src/analytics/owner_state/tracking.rs#L45) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`SpreadSample`](src/analytics/tracking.rs#L31) | One recorded trade for spread tracking. | <strong>Fields:</strong> [`SpreadSample::trade_price`](src/analytics/tracking.rs#L33) — Trade execution price.<br>[`SpreadSample::mid_price`](src/analytics/tracking.rs#L35) — Mid price at the time of the trade.<br>[`SpreadSample::ts_exchange_ns`](src/analytics/tracking.rs#L37) — Exchange timestamp in nanoseconds. |
| [`BookEventTracker`](src/analytics/tracking.rs#L114) | Tracks order-book update events for rate and size-distribution analytics. | <strong>Methods/constants:</strong> [`BookEventTracker::new`](src/analytics/tracking.rs#L136), [`BookEventTracker::on_book_update`](src/analytics/tracking.rs#L144), [`BookEventTracker::event_count_in_window`](src/analytics/tracking.rs#L164), [`BookEventTracker::arrival_rate_per_sec`](src/analytics/tracking.rs#L188)<br>[`BookEventTracker::cancel_rate_per_sec`](src/analytics/tracking.rs#L214), [`BookEventTracker::event_volume_in_window`](src/analytics/tracking.rs#L240), [`BookEventTracker::event_count`](src/analytics/tracking.rs#L260), [`BookEventTracker::reset`](src/analytics/tracking.rs#L265); <strong>Checkpoint implementation:</strong> [`owner_codec! for BookEventTracker`](src/analytics/owner_state/tracking.rs#L50) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`BookEventSample`](src/analytics/tracking.rs#L123) | A single book update event for analytics. | <strong>Fields:</strong> [`BookEventSample::side`](src/analytics/tracking.rs#L125) — Side of the book that was modified.<br>[`BookEventSample::action`](src/analytics/tracking.rs#L127) — Action type.<br>[`BookEventSample::size`](src/analytics/tracking.rs#L129) — Size affected.<br>[`BookEventSample::ts_exchange_ns`](src/analytics/tracking.rs#L131) — Timestamp in nanoseconds. |
| [`BookEventAnalyticsSnapshot`](src/analytics/tracking.rs#L273) | A snapshot of book-event analytics. | <strong>Fields:</strong> [`BookEventAnalyticsSnapshot::bid_arrival_rate`](src/analytics/tracking.rs#L275) — Bid-side arrival (upsert) rate per second.<br>[`BookEventAnalyticsSnapshot::ask_arrival_rate`](src/analytics/tracking.rs#L277) — Ask-side arrival rate per second.<br>[`BookEventAnalyticsSnapshot::bid_cancel_rate`](src/analytics/tracking.rs#L279) — Bid-side cancel (delete) rate per second.<br>[`BookEventAnalyticsSnapshot::ask_cancel_rate`](src/analytics/tracking.rs#L281) — Ask-side cancel rate per second.<br>[`BookEventAnalyticsSnapshot::change_intensity`](src/analytics/tracking.rs#L283) — Rate of total book updates per second.<br>[`BookEventAnalyticsSnapshot::bid_event_volume`](src/analytics/tracking.rs#L285) — Bid event volume in window.<br>[`BookEventAnalyticsSnapshot::ask_event_volume`](src/analytics/tracking.rs#L287) — Ask event volume in window.; <strong>Methods/constants:</strong> [`BookEventAnalyticsSnapshot::is_empty`](src/analytics/tracking.rs#L292); <strong>Trait implementations:</strong> [`Default::default for BookEventAnalyticsSnapshot`](src/analytics/tracking.rs#L304) |
| [`ResiliencyTracker`](src/analytics/tracking.rs#L319) | Tracks book depth before and after trades for resiliency metrics. | <strong>Methods/constants:</strong> [`ResiliencyTracker::new`](src/analytics/tracking.rs#L345), [`ResiliencyTracker::on_trade_pre`](src/analytics/tracking.rs#L354), [`ResiliencyTracker::on_trade_post`](src/analytics/tracking.rs#L369), [`ResiliencyTracker::latest_recovery_time_ms`](src/analytics/tracking.rs#L387)<br>[`ResiliencyTracker::latest_depth_elasticity`](src/analytics/tracking.rs#L419), [`ResiliencyTracker::sample_count`](src/analytics/tracking.rs#L433), [`ResiliencyTracker::reset`](src/analytics/tracking.rs#L438); <strong>Checkpoint implementation:</strong> [`owner_codec! for ResiliencyTracker`](src/analytics/owner_state/tracking.rs#L55) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`ResiliencySample`](src/analytics/tracking.rs#L328) | Book depth around a single trade. | <strong>Fields:</strong> [`ResiliencySample::pre_bid_depth`](src/analytics/tracking.rs#L330) — Bid depth immediately before trade.<br>[`ResiliencySample::pre_ask_depth`](src/analytics/tracking.rs#L332) — Ask depth immediately before trade.<br>[`ResiliencySample::post_ts`](src/analytics/tracking.rs#L334) — Timestamp right after trade (nanoseconds).<br>[`ResiliencySample::post_bid_depth`](src/analytics/tracking.rs#L336) — Bid depth at recovery check.<br>[`ResiliencySample::post_ask_depth`](src/analytics/tracking.rs#L338) — Ask depth at recovery check.<br>[`ResiliencySample::recovery_ts`](src/analytics/tracking.rs#L340) — Timestamp of recovery check. |
| [`ResiliencySnapshot`](src/analytics/tracking.rs#L446) | A snapshot of book resiliency metrics for the most recent trade. | <strong>Fields:</strong> [`ResiliencySnapshot::recovery_time_ms`](src/analytics/tracking.rs#L448) — Recovery time in milliseconds (estimate).<br>[`ResiliencySnapshot::depth_elasticity`](src/analytics/tracking.rs#L450) — Depth elasticity (pre-trade depth / recovery time).; <strong>Trait implementations:</strong> [`Default::default for ResiliencySnapshot`](src/analytics/tracking.rs#L454) |
| [`ClassificationVote`](src/analytics/tracking.rs#L464) | Result of a single trade classification method. | [`ClassificationVote::Buy`](src/analytics/tracking.rs#L466) — Buy / aggressive buy.<br>[`ClassificationVote::Sell`](src/analytics/tracking.rs#L468) — Sell / aggressive sell.<br>[`ClassificationVote::Neutral`](src/analytics/tracking.rs#L470) — Unable to classify (e.g., mid-price print). |
| [`TradeClassifier`](src/analytics/tracking.rs#L478) | Classifies trades using multiple methods: tick rule, quote rule, Lee-Ready, and consensus. | <strong>Methods/constants:</strong> [`TradeClassifier::new`](src/analytics/tracking.rs#L516), [`TradeClassifier::with_weights`](src/analytics/tracking.rs#L525), [`TradeClassifier::tick_rule`](src/analytics/tracking.rs#L537), [`TradeClassifier::quote_rule`](src/analytics/tracking.rs#L555)<br>[`TradeClassifier::lee_ready`](src/analytics/tracking.rs#L566), [`TradeClassifier::classify`](src/analytics/tracking.rs#L590), [`TradeClassifier::last_votes`](src/analytics/tracking.rs#L636), [`TradeClassifier::reset`](src/analytics/tracking.rs#L641); <strong>Trait implementations:</strong> [`Default::default for TradeClassifier`](src/analytics/tracking.rs#L509); <strong>Checkpoint implementation:</strong> [`owner_codec! for TradeClassifier`](src/analytics/owner_state/tracking.rs#L60) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`ClassifierWeights`](src/analytics/tracking.rs#L489) | Weights for the consensus voting classifier. | <strong>Fields:</strong> [`ClassifierWeights::tick_weight`](src/analytics/tracking.rs#L491) — Weight for tick rule vote.<br>[`ClassifierWeights::quote_weight`](src/analytics/tracking.rs#L493) — Weight for quote rule vote.<br>[`ClassifierWeights::lee_ready_weight`](src/analytics/tracking.rs#L495) — Weight for Lee-Ready vote (0 if not used).; <strong>Trait implementations:</strong> [`Default::default for ClassifierWeights`](src/analytics/tracking.rs#L499) |
| [`VpinSnapshot`](src/analytics/tracking.rs#L650) | A single VPIN snapshot. | <strong>Fields:</strong> [`VpinSnapshot::vpin`](src/analytics/tracking.rs#L652) — Current VPIN value (0..1).<br>[`VpinSnapshot::vpin_zscore`](src/analytics/tracking.rs#L654) — VPIN z-score relative to rolling mean/std.<br>[`VpinSnapshot::vpin_mean`](src/analytics/tracking.rs#L656) — Rolling mean VPIN.<br>[`VpinSnapshot::vpin_std`](src/analytics/tracking.rs#L658) — Rolling std VPIN.<br>[`VpinSnapshot::is_toxic`](src/analytics/tracking.rs#L660) — Whether VPIN exceeds the toxicity threshold.<br>[`VpinSnapshot::bucket_count`](src/analytics/tracking.rs#L662) — Number of complete buckets processed.; <strong>Trait implementations:</strong> [`Default::default for VpinSnapshot`](src/analytics/tracking.rs#L666) |
| [`VpinTracker`](src/analytics/tracking.rs#L684) | Tracks Volume-Synchronized Probability of Informed Trading (VPIN). | <strong>Methods/constants:</strong> [`VpinTracker::new`](src/analytics/tracking.rs#L701), [`VpinTracker::with_toxicity_threshold`](src/analytics/tracking.rs#L713), [`VpinTracker::on_trade`](src/analytics/tracking.rs#L722), [`VpinTracker::snapshot`](src/analytics/tracking.rs#L745)<br>[`VpinTracker::reset`](src/analytics/tracking.rs#L777); <strong>Checkpoint implementation:</strong> [`owner_codec! for VpinTracker`](src/analytics/owner_state/tracking.rs#L66) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`KyleLambdaTracker`](src/analytics/tracking.rs#L788) | Tracks Kyle's Lambda: ΔP = α + λ * signed_volume + ε over a rolling window. | <strong>Methods/constants:</strong> [`KyleLambdaTracker::new`](src/analytics/tracking.rs#L822), [`KyleLambdaTracker::on_trade`](src/analytics/tracking.rs#L830), [`KyleLambdaTracker::snapshot`](src/analytics/tracking.rs#L840), [`KyleLambdaTracker::reset`](src/analytics/tracking.rs#L901); <strong>Checkpoint implementation:</strong> [`owner_codec! for KyleLambdaTracker`](src/analytics/owner_state/tracking.rs#L75) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`KyleLambdaSnapshot`](src/analytics/tracking.rs#L798) | Snapshot of Kyle's Lambda estimation. | <strong>Fields:</strong> [`KyleLambdaSnapshot::lambda_bps`](src/analytics/tracking.rs#L800) — Price impact coefficient λ (in bps per unit volume).<br>[`KyleLambdaSnapshot::r_squared`](src/analytics/tracking.rs#L802) — R² of the regression.<br>[`KyleLambdaSnapshot::average_lambda_bps`](src/analytics/tracking.rs#L804) — Smoothed λ over a larger window.<br>[`KyleLambdaSnapshot::sample_count`](src/analytics/tracking.rs#L806) — Number of samples used.; <strong>Trait implementations:</strong> [`Default::default for KyleLambdaSnapshot`](src/analytics/tracking.rs#L810) |
| [`AmihudTracker`](src/analytics/tracking.rs#L908) | Tracks Amihud Illiquidity: \|return\| / dollar_volume per bar. | <strong>Methods/constants:</strong> [`AmihudTracker::new`](src/analytics/tracking.rs#L945), [`AmihudTracker::on_bar`](src/analytics/tracking.rs#L953), [`AmihudTracker::snapshot`](src/analytics/tracking.rs#L971), [`AmihudTracker::reset`](src/analytics/tracking.rs#L1000); <strong>Checkpoint implementation:</strong> [`owner_codec! for AmihudTracker`](src/analytics/owner_state/tracking.rs#L80) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`AmihudSnapshot`](src/analytics/tracking.rs#L924) | Snapshot of Amihud illiquidity. | <strong>Fields:</strong> [`AmihudSnapshot::amihud_ratio`](src/analytics/tracking.rs#L926) — Current Amihud ratio.<br>[`AmihudSnapshot::average_illiquidity`](src/analytics/tracking.rs#L928) — Average illiquidity over window.<br>[`AmihudSnapshot::bar_count`](src/analytics/tracking.rs#L930) — Number of bars used.; <strong>Trait implementations:</strong> [`Default::default for AmihudSnapshot`](src/analytics/tracking.rs#L934) |
| [`CvdEnhancements`](src/analytics/tracking.rs#L1007) | Tracks CVD (Cumulative Volume Delta) enhancements: ratio, z-score, divergence. | <strong>Methods/constants:</strong> [`CvdEnhancements::new`](src/analytics/tracking.rs#L1042), [`CvdEnhancements::on_bar`](src/analytics/tracking.rs#L1052), [`CvdEnhancements::snapshot`](src/analytics/tracking.rs#L1067), [`CvdEnhancements::reset`](src/analytics/tracking.rs#L1113); <strong>Checkpoint implementation:</strong> [`owner_codec! for CvdEnhancements`](src/analytics/owner_state/tracking.rs#L85) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`CvdEnhancementSnapshot`](src/analytics/tracking.rs#L1021) | Snapshot of CVD enhancement metrics. | <strong>Fields:</strong> [`CvdEnhancementSnapshot::delta_ratio`](src/analytics/tracking.rs#L1023) — Delta ratio: delta / volume in [-1, +1].<br>[`CvdEnhancementSnapshot::delta_zscore`](src/analytics/tracking.rs#L1025) — Z-score of delta.<br>[`CvdEnhancementSnapshot::divergence_detected`](src/analytics/tracking.rs#L1027) — Delta divergence detected (price high vs CVD low, etc.).; <strong>Trait implementations:</strong> [`Default::default for CvdEnhancementSnapshot`](src/analytics/tracking.rs#L1031) |

### Statistical models and regimes

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`VolatilitySnapshot`](src/analytics/statistics.rs#L19) | Realised volatility estimators: Classic, Parkinson, Garman-Klass, Yang-Zhang. | <strong>Fields:</strong> [`VolatilitySnapshot::classic_rv`](src/analytics/statistics.rs#L21) — Close-to-close realised volatility.<br>[`VolatilitySnapshot::parkinson`](src/analytics/statistics.rs#L23) — Parkinson high-low volatility estimate.<br>[`VolatilitySnapshot::garman_klass`](src/analytics/statistics.rs#L25) — Garman-Klass OHLC volatility estimate.<br>[`VolatilitySnapshot::yang_zhang`](src/analytics/statistics.rs#L27) — Yang-Zhang OHLC volatility estimate.; <strong>Trait implementations:</strong> [`Default::default for VolatilitySnapshot`](src/analytics/statistics.rs#L31) |
| [`VolatilityEstimator`](src/analytics/statistics.rs#L43) | Tracks OHLC prices per bar for volatility estimation. | <strong>Methods/constants:</strong> [`VolatilityEstimator::new`](src/analytics/statistics.rs#L50), [`VolatilityEstimator::on_bar`](src/analytics/statistics.rs#L57), [`VolatilityEstimator::snapshot`](src/analytics/statistics.rs#L61); <strong>Checkpoint implementation:</strong> [`owner_codec! for VolatilityEstimator`](src/analytics/owner_state/statistics.rs#L13) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`NoiseSnapshot`](src/analytics/statistics.rs#L98) | Microstructure noise estimate and signal-to-noise ratio. | <strong>Fields:</strong> [`NoiseSnapshot::noise_variance`](src/analytics/statistics.rs#L100) — Estimated microstructure noise variance.<br>[`NoiseSnapshot::signal_to_noise`](src/analytics/statistics.rs#L102) — Inverse-noise signal-to-noise proxy.; <strong>Trait implementations:</strong> [`Default::default for NoiseSnapshot`](src/analytics/statistics.rs#L106) |
| [`MicrostructureNoise`](src/analytics/statistics.rs#L116) | Tracks price returns for noise estimation. | <strong>Methods/constants:</strong> [`MicrostructureNoise::new`](src/analytics/statistics.rs#L124), [`MicrostructureNoise::on_trade`](src/analytics/statistics.rs#L132), [`MicrostructureNoise::snapshot`](src/analytics/statistics.rs#L141); <strong>Checkpoint implementation:</strong> [`owner_codec! for MicrostructureNoise`](src/analytics/owner_state/statistics.rs#L18) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`HasbrouckSnapshot`](src/analytics/statistics.rs#L173) | Hasbrouck bivariate VAR(1) for price impact decomposition. | <strong>Fields:</strong> [`HasbrouckSnapshot::permanent_impact`](src/analytics/statistics.rs#L175) — Permanent price-impact component estimate.<br>[`HasbrouckSnapshot::temporary_impact`](src/analytics/statistics.rs#L177) — Temporary price-impact component estimate.<br>[`HasbrouckSnapshot::information_share`](src/analytics/statistics.rs#L179) — Permanent-impact share of total impact.; <strong>Trait implementations:</strong> [`Default::default for HasbrouckSnapshot`](src/analytics/statistics.rs#L183) |
| [`HasbrouckVAR`](src/analytics/statistics.rs#L194) | Tracks returns and signed volume for Hasbrouck VAR. | <strong>Methods/constants:</strong> [`HasbrouckVAR::new`](src/analytics/statistics.rs#L202), [`HasbrouckVAR::on_trade`](src/analytics/statistics.rs#L210), [`HasbrouckVAR::snapshot`](src/analytics/statistics.rs#L220); <strong>Checkpoint implementation:</strong> [`owner_codec! for HasbrouckVAR`](src/analytics/owner_state/statistics.rs#L24) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`AlmgrenChrissSnapshot`](src/analytics/statistics.rs#L271) | Almgren-Chriss market impact model. | <strong>Fields:</strong> [`AlmgrenChrissSnapshot::permanent_impact_coef`](src/analytics/statistics.rs#L273) — Permanent impact coefficient estimate.<br>[`AlmgrenChrissSnapshot::temporary_impact_coef`](src/analytics/statistics.rs#L275) — Temporary impact coefficient estimate.; <strong>Trait implementations:</strong> [`Default::default for AlmgrenChrissSnapshot`](src/analytics/statistics.rs#L279) |
| [`AlmgrenChriss`](src/analytics/statistics.rs#L289) | Tracks volume and price changes for impact estimation. | <strong>Methods/constants:</strong> [`AlmgrenChriss::new`](src/analytics/statistics.rs#L297), [`AlmgrenChriss::on_trade`](src/analytics/statistics.rs#L305), [`AlmgrenChriss::snapshot`](src/analytics/statistics.rs#L315); <strong>Checkpoint implementation:</strong> [`owner_codec! for AlmgrenChriss`](src/analytics/owner_state/statistics.rs#L30) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`SpreadDecompositionSnapshot`](src/analytics/statistics.rs#L342) | Huang-Stoll spread decomposition. | <strong>Fields:</strong> [`SpreadDecompositionSnapshot::adverse_selection`](src/analytics/statistics.rs#L344) — Adverse-selection component estimate.<br>[`SpreadDecompositionSnapshot::order_processing_cost`](src/analytics/statistics.rs#L346) — Order-processing-cost component estimate.<br>[`SpreadDecompositionSnapshot::inventory_component`](src/analytics/statistics.rs#L348) — Inventory component estimate.<br>[`SpreadDecompositionSnapshot::pin`](src/analytics/statistics.rs#L350) — Probability-of-informed-trading style proxy.; <strong>Trait implementations:</strong> [`Default::default for SpreadDecompositionSnapshot`](src/analytics/statistics.rs#L354) |
| [`SpreadDecomposition`](src/analytics/statistics.rs#L366) | Tracks spreads for Huang-Stoll decomposition. | <strong>Methods/constants:</strong> [`SpreadDecomposition::new`](src/analytics/statistics.rs#L375), [`SpreadDecomposition::on_spread`](src/analytics/statistics.rs#L384), [`SpreadDecomposition::snapshot`](src/analytics/statistics.rs#L398); <strong>Checkpoint implementation:</strong> [`owner_codec! for SpreadDecomposition`](src/analytics/owner_state/statistics.rs#L36) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`ACDSnapshot`](src/analytics/statistics.rs#L422) | ACD(1,1) model for trade duration. | <strong>Fields:</strong> [`ACDSnapshot::mean_duration_ns`](src/analytics/statistics.rs#L424) — Mean observed trade duration in nanoseconds.<br>[`ACDSnapshot::intensity`](src/analytics/statistics.rs#L426) — Trade-arrival intensity proxy.<br>[`ACDSnapshot::alpha`](src/analytics/statistics.rs#L428) — Estimated ACD alpha parameter.<br>[`ACDSnapshot::beta`](src/analytics/statistics.rs#L430) — Estimated ACD beta parameter.; <strong>Trait implementations:</strong> [`Default::default for ACDSnapshot`](src/analytics/statistics.rs#L434) |
| [`ACDModel`](src/analytics/statistics.rs#L446) | Tracks trade durations and estimates ACD(1,1). | <strong>Methods/constants:</strong> [`ACDModel::new`](src/analytics/statistics.rs#L453), [`ACDModel::on_trade`](src/analytics/statistics.rs#L460), [`ACDModel::snapshot`](src/analytics/statistics.rs#L467); <strong>Checkpoint implementation:</strong> [`owner_codec! for ACDModel`](src/analytics/owner_state/statistics.rs#L43) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`Regime`](src/analytics/statistics.rs#L512) | Market regime classification. | [`Regime::Normal`](src/analytics/statistics.rs#L514) — Normal trading regime.<br>[`Regime::Stressed`](src/analytics/statistics.rs#L516) — Stressed but not crash-like regime.<br>[`Regime::FlashCrash`](src/analytics/statistics.rs#L518) — Flash-crash style spread and volatility shock.<br>[`Regime::Quiet`](src/analytics/statistics.rs#L520) — Quiet low-spread and low-volatility regime. |
| [`RegimeSnapshot`](src/analytics/statistics.rs#L526) | Snapshot of market-regime classification metrics. | <strong>Fields:</strong> [`RegimeSnapshot::regime`](src/analytics/statistics.rs#L528) — Regime discriminant matching [`Regime`](src/analytics/statistics.rs#L512).<br>[`RegimeSnapshot::spread_z`](src/analytics/statistics.rs#L530) — Spread z-score.<br>[`RegimeSnapshot::vol_z`](src/analytics/statistics.rs#L532) — Volatility z-score.<br>[`RegimeSnapshot::vpin_z`](src/analytics/statistics.rs#L534) — VPIN z-score.; <strong>Trait implementations:</strong> [`Default::default for RegimeSnapshot`](src/analytics/statistics.rs#L538) |
| [`RegimeDetector`](src/analytics/statistics.rs#L550) | Classifies market regime from spread, volatility, and VPIN. | <strong>Methods/constants:</strong> [`RegimeDetector::new`](src/analytics/statistics.rs#L559), [`RegimeDetector::on_metrics`](src/analytics/statistics.rs#L568), [`RegimeDetector::snapshot`](src/analytics/statistics.rs#L582); <strong>Checkpoint implementation:</strong> [`owner_codec! for RegimeDetector`](src/analytics/owner_state/statistics.rs#L48) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |

### Specialized and institutional analytics

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`KineticEnergySnapshot`](src/analytics/specialized.rs#L19) | Kinetic energy of order book activity. | <strong>Fields:</strong> [`KineticEnergySnapshot::kinetic_energy`](src/analytics/specialized.rs#L21) — Sum of recent order-book kinetic-energy proxy values.<br>[`KineticEnergySnapshot::order_flow_momentum`](src/analytics/specialized.rs#L23) — Latest order-flow momentum proxy.<br>[`KineticEnergySnapshot::energy_change`](src/analytics/specialized.rs#L25) — Change between the two most recent energy observations.; <strong>Trait implementations:</strong> [`Default::default for KineticEnergySnapshot`](src/analytics/specialized.rs#L29) |
| [`KineticEnergyTracker`](src/analytics/specialized.rs#L40) | Tracks book changes to compute kinetic energy analogues. | <strong>Methods/constants:</strong> [`KineticEnergyTracker::new`](src/analytics/specialized.rs#L47), [`KineticEnergyTracker::on_book_event`](src/analytics/specialized.rs#L54), [`KineticEnergyTracker::snapshot`](src/analytics/specialized.rs#L64); <strong>Checkpoint implementation:</strong> [`owner_codec! for KineticEnergyTracker`](src/analytics/owner_state/specialized.rs#L19) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`DarkPoolSnapshot`](src/analytics/specialized.rs#L89) | Dark pool analytics snapshot. | <strong>Fields:</strong> [`DarkPoolSnapshot::dark_volume_pct`](src/analytics/specialized.rs#L91) — Dark-pool volume as a percentage of observed total volume.<br>[`DarkPoolSnapshot::dark_zscore`](src/analytics/specialized.rs#L93) — Z-score of recent dark-pool volume.<br>[`DarkPoolSnapshot::dark_lit_divergence`](src/analytics/specialized.rs#L95) — Whether dark and lit flow appear divergent.; <strong>Trait implementations:</strong> [`Default::default for DarkPoolSnapshot`](src/analytics/specialized.rs#L99) |
| [`DarkPoolTracker`](src/analytics/specialized.rs#L110) | Tracks dark pool volume alongside lit volume. | <strong>Methods/constants:</strong> [`DarkPoolTracker::new`](src/analytics/specialized.rs#L118), [`DarkPoolTracker::on_day`](src/analytics/specialized.rs#L126), [`DarkPoolTracker::snapshot`](src/analytics/specialized.rs#L136); <strong>Checkpoint implementation:</strong> [`owner_codec! for DarkPoolTracker`](src/analytics/owner_state/specialized.rs#L24) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`OptionsFlowSnapshot`](src/analytics/specialized.rs#L176) | Options flow snapshot. | <strong>Fields:</strong> [`OptionsFlowSnapshot::sweep_detected`](src/analytics/specialized.rs#L178) — Whether a sweep has been observed in the rolling window.<br>[`OptionsFlowSnapshot::put_call_ratio`](src/analytics/specialized.rs#L180) — Put volume divided by call volume.<br>[`OptionsFlowSnapshot::delta_notional`](src/analytics/specialized.rs#L182) — Absolute call-minus-put notional proxy.<br>[`OptionsFlowSnapshot::gamma_positioning`](src/analytics/specialized.rs#L184) — Simplified gamma-positioning proxy.; <strong>Trait implementations:</strong> [`Default::default for OptionsFlowSnapshot`](src/analytics/specialized.rs#L188) |
| [`OptionsFlowTracker`](src/analytics/specialized.rs#L200) | Tracks options trade flow. | <strong>Methods/constants:</strong> [`OptionsFlowTracker::new`](src/analytics/specialized.rs#L214), [`OptionsFlowTracker::on_trade`](src/analytics/specialized.rs#L221), [`OptionsFlowTracker::snapshot`](src/analytics/specialized.rs#L233); <strong>Checkpoint implementation:</strong> [`owner_codec! for OptionsFlowTracker`](src/analytics/owner_state/specialized.rs#L30) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`FuturesSnapshot`](src/analytics/specialized.rs#L264) | Futures analytics snapshot. | <strong>Fields:</strong> [`FuturesSnapshot::basis_bps`](src/analytics/specialized.rs#L266) — Front-to-deferred basis in basis points.<br>[`FuturesSnapshot::calendar_spread`](src/analytics/specialized.rs#L268) — Deferred minus front contract price.<br>[`FuturesSnapshot::settlement_pressure`](src/analytics/specialized.rs#L270) — Settlement-volume pressure relative to daily average volume.<br>[`FuturesSnapshot::roll_progress`](src/analytics/specialized.rs#L272) — Contract roll progress estimate.; <strong>Trait implementations:</strong> [`Default::default for FuturesSnapshot`](src/analytics/specialized.rs#L276) |
| [`VolatilitySignaturePoint`](src/analytics/specialized.rs#L293) | Volatility signature result at a specific lag. | <strong>Fields:</strong> [`VolatilitySignaturePoint::lag`](src/analytics/specialized.rs#L295) — Lag used for the volatility estimate.<br>[`VolatilitySignaturePoint::rv`](src/analytics/specialized.rs#L297) — Realised variance at this lag. |
| [`VolatilitySignatureSnapshot`](src/analytics/specialized.rs#L303) | Volatility signature plot: RV at multiple lags. | <strong>Fields:</strong> [`VolatilitySignatureSnapshot::points`](src/analytics/specialized.rs#L305) — Fixed-size array of volatility-signature points.<br>[`VolatilitySignatureSnapshot::point_count`](src/analytics/specialized.rs#L307) — Number of valid entries in points.<br>[`VolatilitySignatureSnapshot::optimal_lag`](src/analytics/specialized.rs#L309) — First lag where realised variance materially improves.; <strong>Trait implementations:</strong> [`Default::default for VolatilitySignatureSnapshot`](src/analytics/specialized.rs#L313) |
| [`VolatilitySignature`](src/analytics/specialized.rs#L324) | Computes volatility signature from return series. | <strong>Methods/constants:</strong> [`VolatilitySignature::new`](src/analytics/specialized.rs#L331), [`VolatilitySignature::on_return`](src/analytics/specialized.rs#L338), [`VolatilitySignature::snapshot`](src/analytics/specialized.rs#L342); <strong>Checkpoint implementation:</strong> [`owner_codec! for VolatilitySignature`](src/analytics/owner_state/specialized.rs#L43) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`AgentTypeSnapshot`](src/analytics/specialized.rs#L376) | Agent-type identification snapshot. | <strong>Fields:</strong> [`AgentTypeSnapshot::irp`](src/analytics/specialized.rs#L378) — Intensity-based relative proportion proxy.<br>[`AgentTypeSnapshot::ipin`](src/analytics/specialized.rs#L380) — Informed-participation proxy.<br>[`AgentTypeSnapshot::ivpin`](src/analytics/specialized.rs#L382) — Volume-synchronised informed-participation proxy.<br>[`AgentTypeSnapshot::hft_reflexivity`](src/analytics/specialized.rs#L384) — HFT reflexivity proxy based on cancel and arrival rates.; <strong>Trait implementations:</strong> [`Default::default for AgentTypeSnapshot`](src/analytics/specialized.rs#L388) |
| [`AgentTypeDetector`](src/analytics/specialized.rs#L400) | Infers agent types from trade and book patterns. | <strong>Methods/constants:</strong> [`AgentTypeDetector::new`](src/analytics/specialized.rs#L409), [`AgentTypeDetector::on_event`](src/analytics/specialized.rs#L418), [`AgentTypeDetector::snapshot`](src/analytics/specialized.rs#L433); <strong>Checkpoint implementation:</strong> [`owner_codec! for AgentTypeDetector`](src/analytics/owner_state/specialized.rs#L48) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`LOBFeatureSnapshot`](src/analytics/specialized.rs#L460) | 40+ hand-crafted LOB features for ML models. | <strong>Fields:</strong> [`LOBFeatureSnapshot::spread_bps`](src/analytics/specialized.rs#L462) — Best-ask minus best-bid spread in basis points.<br>[`LOBFeatureSnapshot::depth_imbalance`](src/analytics/specialized.rs#L464) — Total bid-depth minus ask-depth divided by total depth.<br>[`LOBFeatureSnapshot::microprice`](src/analytics/specialized.rs#L466) — Size-weighted microprice estimate.<br>[`LOBFeatureSnapshot::depth_slope`](src/analytics/specialized.rs#L468) — Average depth slope across the top levels.<br>[`LOBFeatureSnapshot::order_intensity`](src/analytics/specialized.rs#L470) — Aggregate order-event intensity.<br>[`LOBFeatureSnapshot::price_pressure_1`](src/analytics/specialized.rs#L472) — Level-1 price-pressure feature.<br>[`LOBFeatureSnapshot::price_pressure_5`](src/analytics/specialized.rs#L474) — Top-5-level price-pressure feature.<br>[`LOBFeatureSnapshot::price_pressure_10`](src/analytics/specialized.rs#L476) — Top-10-level price-pressure feature.<br>[`LOBFeatureSnapshot::bid_ask_ratio_1`](src/analytics/specialized.rs#L478) — Level-1 bid/ask volume ratio.<br>[`LOBFeatureSnapshot::bid_ask_ratio_5`](src/analytics/specialized.rs#L480) — Top-5 bid/ask volume ratio.<br>[`LOBFeatureSnapshot::bid_ask_ratio_10`](src/analytics/specialized.rs#L482) — Top-10 bid/ask volume ratio.<br>[`LOBFeatureSnapshot::weighted_spread`](src/analytics/specialized.rs#L484) — Spread adjusted by absolute depth imbalance.<br>[`LOBFeatureSnapshot::volume_concentration`](src/analytics/specialized.rs#L486) — Top-of-book volume concentration.<br>[`LOBFeatureSnapshot::cancel_intensity`](src/analytics/specialized.rs#L488) — Cancel-rate input feature.<br>[`LOBFeatureSnapshot::arrival_intensity`](src/analytics/specialized.rs#L490) — Arrival-rate input feature.<br>[`LOBFeatureSnapshot::trade_flow_imbalance`](src/analytics/specialized.rs#L492) — Trade-flow imbalance input feature.; <strong>Trait implementations:</strong> [`Default::default for LOBFeatureSnapshot`](src/analytics/specialized.rs#L496) |
| [`DarkLitCorrelationSnapshot`](src/analytics/specialized.rs#L601) | Snapshot of dark-lit imbalance correlation. | <strong>Fields:</strong> [`DarkLitCorrelationSnapshot::correlation`](src/analytics/specialized.rs#L603) — Rolling correlation between dark and lit imbalances.<br>[`DarkLitCorrelationSnapshot::siphon_active`](src/analytics/specialized.rs#L605) — Whether negative dark-lit correlation suggests liquidity siphoning.; <strong>Trait implementations:</strong> [`Default::default for DarkLitCorrelationSnapshot`](src/analytics/specialized.rs#L609) |
| [`DarkLitCorrelator`](src/analytics/specialized.rs#L619) | Tracks rolling dark-lit imbalance correlation. | <strong>Methods/constants:</strong> [`DarkLitCorrelator::new`](src/analytics/specialized.rs#L627), [`DarkLitCorrelator::on_imbalance`](src/analytics/specialized.rs#L635), [`DarkLitCorrelator::snapshot`](src/analytics/specialized.rs#L645); <strong>Checkpoint implementation:</strong> [`owner_codec! for DarkLitCorrelator`](src/analytics/owner_state/specialized.rs#L55) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`InstitutionalFlowSnapshot`](src/analytics/specialized.rs#L678) | Snapshot of institutional-flow classification. | <strong>Fields:</strong> [`InstitutionalFlowSnapshot::institutional_buy_ratio`](src/analytics/specialized.rs#L680) — Ratio of large buy volume to total large-trade volume.<br>[`InstitutionalFlowSnapshot::crowding_score`](src/analytics/specialized.rs#L682) — Concentration of large-flow directionality.; <strong>Trait implementations:</strong> [`Default::default for InstitutionalFlowSnapshot`](src/analytics/specialized.rs#L686) |
| [`InstitutionalFlowTracker`](src/analytics/specialized.rs#L696) | Tracks large trades for institutional-flow classification. | <strong>Methods/constants:</strong> [`InstitutionalFlowTracker::new`](src/analytics/specialized.rs#L704), [`InstitutionalFlowTracker::on_trade`](src/analytics/specialized.rs#L712), [`InstitutionalFlowTracker::snapshot`](src/analytics/specialized.rs#L724); <strong>Checkpoint implementation:</strong> [`owner_codec! for InstitutionalFlowTracker`](src/analytics/owner_state/specialized.rs#L61) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`OIAnalysisSnapshot`](src/analytics/specialized.rs#L762) | Snapshot of open-interest analysis. | <strong>Fields:</strong> [`OIAnalysisSnapshot::oi_divergence`](src/analytics/specialized.rs#L764) — Whether price and open interest are diverging.<br>[`OIAnalysisSnapshot::oi_build_rate`](src/analytics/specialized.rs#L766) — Average open-interest build rate.<br>[`OIAnalysisSnapshot::max_pain_distance_bps`](src/analytics/specialized.rs#L768) — Distance to max-pain proxy in basis points.; <strong>Trait implementations:</strong> [`Default::default for OIAnalysisSnapshot`](src/analytics/specialized.rs#L772) |
| [`OIAnalyzer`](src/analytics/specialized.rs#L783) | Tracks open interest and price for divergence analysis. | <strong>Methods/constants:</strong> [`OIAnalyzer::new`](src/analytics/specialized.rs#L791), [`OIAnalyzer::on_update`](src/analytics/specialized.rs#L799), [`OIAnalyzer::snapshot`](src/analytics/specialized.rs#L811); <strong>Checkpoint implementation:</strong> [`owner_codec! for OIAnalyzer`](src/analytics/owner_state/specialized.rs#L67) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`FXSnapshot`](src/analytics/specialized.rs#L840) | Snapshot of FX-specific flow analytics. | <strong>Fields:</strong> [`FXSnapshot::cross_currency_correlation`](src/analytics/specialized.rs#L842) — Cross-currency correlation proxy.; <strong>Trait implementations:</strong> [`Default::default for FXSnapshot`](src/analytics/specialized.rs#L846) |
| [`FixedIncomeSnapshot`](src/analytics/specialized.rs#L856) | Snapshot of fixed-income flow analytics. | <strong>Fields:</strong> [`FixedIncomeSnapshot::yield_curve_positioning`](src/analytics/specialized.rs#L858) — Yield-curve positioning proxy.<br>[`FixedIncomeSnapshot::duration_weighted_flow`](src/analytics/specialized.rs#L860) — Duration-weighted flow proxy.; <strong>Trait implementations:</strong> [`Default::default for FixedIncomeSnapshot`](src/analytics/specialized.rs#L864) |
| [`CryptoSnapshot`](src/analytics/specialized.rs#L875) | Snapshot of crypto-market flow analytics. | <strong>Fields:</strong> [`CryptoSnapshot::exchange_flow_balance`](src/analytics/specialized.rs#L877) — Exchange inflow/outflow balance proxy.<br>[`CryptoSnapshot::funding_rate_basis`](src/analytics/specialized.rs#L879) — Funding-rate basis proxy.<br>[`CryptoSnapshot::wash_trading_score`](src/analytics/specialized.rs#L881) — Wash-trading score proxy.; <strong>Trait implementations:</strong> [`Default::default for CryptoSnapshot`](src/analytics/specialized.rs#L885) |
| [`AlertRule`](src/analytics/specialized.rs#L901) | Configurable real-time alert switches. | <strong>Fields:</strong> [`AlertRule::absorption_alert`](src/analytics/specialized.rs#L903) — Enables absorption alerts.<br>[`AlertRule::delta_divergence_alert`](src/analytics/specialized.rs#L905) — Enables delta-divergence alerts.<br>[`AlertRule::stacked_imbalance_alert`](src/analytics/specialized.rs#L907) — Enables stacked-imbalance alerts.<br>[`AlertRule::iceberg_alert`](src/analytics/specialized.rs#L909) — Enables iceberg alerts.<br>[`AlertRule::vpin_toxic_alert`](src/analytics/specialized.rs#L911) — Enables VPIN toxicity alerts. |
| [`StateCheckpoint: Send + 'static`](src/analytics/specialized.rs#L919) | Trait for state serialization. | <strong>Methods/constants:</strong> [`StateCheckpoint::checkpoint`](src/analytics/specialized.rs#L921), [`StateCheckpoint::restore`](src/analytics/specialized.rs#L923) |
| [`FuturesTracker`](src/analytics/specialized.rs#L928) | Tracker for futures contract roll and basis. | <strong>Methods/constants:</strong> [`FuturesTracker::new`](src/analytics/specialized.rs#L938), [`FuturesTracker::on_tick`](src/analytics/specialized.rs#L948), [`FuturesTracker::snapshot`](src/analytics/specialized.rs#L970); <strong>Checkpoint implementation:</strong> [`owner_codec! for FuturesTracker`](src/analytics/owner_state/specialized.rs#L35) via [`owner_codec!`](src/analytics/owner_state/macros.rs#L23) |
| [`AnalyticsConfig`](src/analytics/specialized.rs#L1000) | Configurable analytics thresholds and buffer sizes. | <strong>Fields:</strong> [`AnalyticsConfig::vpin_volume_bucket`](src/analytics/specialized.rs#L1002) — Volume per VPIN bucket (default 5000).<br>[`AnalyticsConfig::vpin_max_buckets`](src/analytics/specialized.rs#L1004) — Max VPIN buckets (default 50).<br>[`AnalyticsConfig::kyle_lambda_max_len`](src/analytics/specialized.rs#L1006) — Kyle's Lambda rolling window (default 100).<br>[`AnalyticsConfig::cvd_max_len`](src/analytics/specialized.rs#L1008) — CVD enhancement window (default 50).<br>[`AnalyticsConfig::vol_estimator_max_len`](src/analytics/specialized.rs#L1010) — Volatility estimator window (default 100).<br>[`AnalyticsConfig::noise_max_len`](src/analytics/specialized.rs#L1012) — Microstructure noise window (default 100).<br>[`AnalyticsConfig::hasbrouck_max_len`](src/analytics/specialized.rs#L1014) — Hasbrouck VAR window (default 100).<br>[`AnalyticsConfig::almgren_chriss_max_len`](src/analytics/specialized.rs#L1016) — Almgren-Chriss window (default 100).<br>[`AnalyticsConfig::acd_max_len`](src/analytics/specialized.rs#L1018) — ACD model window (default 100).<br>[`AnalyticsConfig::vol_signature_max_len`](src/analytics/specialized.rs#L1020) — Volatility signature window (default 200).<br>[`AnalyticsConfig::agent_max_len`](src/analytics/specialized.rs#L1022) — Agent-type detector window (default 100).<br>[`AnalyticsConfig::agent_min_samples`](src/analytics/specialized.rs#L1024) — Minimum samples for agent-type detection (default 5).<br>[`AnalyticsConfig::agent_small_trade_threshold`](src/analytics/specialized.rs#L1026) — Trade size threshold (units) for small-trade classification (default 100).<br>[`AnalyticsConfig::institutional_trade_threshold`](src/analytics/specialized.rs#L1028) — Trade size threshold (units) for institutional-flow classification (default 5000).<br>[`AnalyticsConfig::institutional_max_len`](src/analytics/specialized.rs#L1030) — Institutional-flow tracker window (default 100).<br>[`AnalyticsConfig::resiliency_max_len`](src/analytics/specialized.rs#L1032) — Book resiliency tracker window (default 1024).<br>[`AnalyticsConfig::spread_decomp_max_len`](src/analytics/specialized.rs#L1034) — Spread decomposition window (default 100).<br>[`AnalyticsConfig::regime_max_len`](src/analytics/specialized.rs#L1036) — Regime detector window (default 100).<br>[`AnalyticsConfig::cancel_arrival_window_ns`](src/analytics/specialized.rs#L1038) — Window (nanoseconds) for cancel/arrival rate computation (default 1e9 = 1s).<br>[`AnalyticsConfig::event_tracker_max_len`](src/analytics/specialized.rs#L1040) — Book event tracker ring-buffer capacity (default 65536).<br>[`AnalyticsConfig::spread_tracker_max_len`](src/analytics/specialized.rs#L1042) — Spread tracker ring-buffer capacity (default 1024).<br>[`AnalyticsConfig::default_max_len`](src/analytics/specialized.rs#L1044) — Default rolling window size for trackers not otherwise specified (default 100).; <strong>Trait implementations:</strong> [`Default::default for AnalyticsConfig`](src/analytics/specialized.rs#L1048) |
| [`compute_lob_features`](src/analytics/specialized.rs#L519) | Computes LOB features from book snapshot and trade flow. | Module-level function. |

### Native accumulator checkpoints

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`AnalyticsStateError`](src/analytics/checkpoint/contracts.rs#L17) | Accumulator checkpoint validation or retention failure. | [`AnalyticsStateError::InvalidState`](src/analytics/checkpoint/contracts.rs#L19) — Limits or serialized state are invalid.<br>[`AnalyticsStateError::UnsupportedVersion`](src/analytics/checkpoint/contracts.rs#L21) — The checkpoint schema is not supported.<br>[`AnalyticsStateError::Capacity`](src/analytics/checkpoint/contracts.rs#L23) — Declared state exceeds configured storage bounds.<br>[`AnalyticsStateError::AllocationFailed`](src/analytics/checkpoint/contracts.rs#L25) — A fallible storage reservation failed.<br>[`AnalyticsStateError::TickbarRetentionRequired`](src/analytics/checkpoint/contracts.rs#L27) — Tickbar input retention was not enabled before aggregation began.<br>[`AnalyticsStateError::TickbarRetentionLost`](src/analytics/checkpoint/contracts.rs#L29) — Retained tickbar input overflowed or could not be allocated.<br>[`AnalyticsStateError::TickbarFeatureDisabled`](src/analytics/checkpoint/contracts.rs#L31) — This build cannot restore an active tickbar owner.; <strong>Trait implementations:</strong> [`Display::fmt for AnalyticsStateError`](src/analytics/checkpoint/contracts.rs#L34) |
| [`AnalyticsStateLimits`](src/analytics/checkpoint/contracts.rs#L45) | Bounded allocation policy for native accumulator checkpoints. | <strong>Methods/constants:</strong> [`AnalyticsStateLimits::new`](src/analytics/checkpoint/contracts.rs#L55) |
| [`AnalyticsAccumulatorState`](src/analytics/checkpoint/contracts.rs#L74) | Complete native accumulator state, including profile, candle and rolling history. | <strong>Methods/constants:</strong> [`AnalyticsAccumulatorState::retained_row_count`](src/analytics/checkpoint/contracts.rs#L102), [`AnalyticsAccumulatorState::has_tickbar_state`](src/analytics/checkpoint/contracts.rs#L108), [`AnalyticsAccumulatorState::to_bytes`](src/analytics/checkpoint/wire.rs#L181), [`AnalyticsAccumulatorState::from_bytes`](src/analytics/checkpoint/wire.rs#L248) |
| [`ANALYTICS_STATE_SCHEMA_VERSION`](src/analytics/checkpoint/contracts.rs#L12) | Current binary schema version for native accumulator state. | Module-level constant. |

### Auxiliary owner-state checkpoints

| Public item | What it represents | Public members and behavior |
| --- | --- | --- |
| [`AnalyticsOwnerStateError`](src/analytics/owner_state/contracts.rs#L16) | Native owner checkpoint framing, budget or invariant failure. | [`AnalyticsOwnerStateError::InvalidFormat`](src/analytics/owner_state/contracts.rs#L18) — Header, field encoding or complete-frame boundary is invalid.<br>[`AnalyticsOwnerStateError::UnsupportedVersion`](src/analytics/owner_state/contracts.rs#L20) — The frame schema is not supported.<br>[`AnalyticsOwnerStateError::UnsupportedOwner`](src/analytics/owner_state/contracts.rs#L22) — This build does not recognize the saved owner kind.<br>[`AnalyticsOwnerStateError::WrongOwner`](src/analytics/owner_state/contracts.rs#L24) — The requested concrete owner differs from the saved owner kind.<br>[`AnalyticsOwnerStateError::Capacity`](src/analytics/owner_state/contracts.rs#L26) — An encoded, collection, configuration or accounted allocation bound failed.<br>[`AnalyticsOwnerStateError::AllocationFailed`](src/analytics/owner_state/contracts.rs#L28) — A fallible allocation reservation failed.<br>[`AnalyticsOwnerStateError::InvalidState`](src/analytics/owner_state/contracts.rs#L30) — Native parallel histories or configuration/data invariants are inconsistent.; <strong>Trait implementations:</strong> [`Display::fmt for AnalyticsOwnerStateError`](src/analytics/owner_state/contracts.rs#L33) |
| [`AnalyticsOwnerStateLimits`](src/analytics/owner_state/contracts.rs#L43) | Validated per-frame and aggregate native-state storage bounds. | <strong>Methods/constants:</strong> [`AnalyticsOwnerStateLimits::new`](src/analytics/owner_state/contracts.rs#L54); <strong>Trait implementations:</strong> [`Default::default for AnalyticsOwnerStateLimits`](src/analytics/owner_state/contracts.rs#L65) |
| [`AnalyticsOwnerStateBudget`](src/analytics/owner_state/contracts.rs#L77) | Shared accounting across multiple independently decoded native owners. | <strong>Methods/constants:</strong> [`AnalyticsOwnerStateBudget::new`](src/analytics/owner_state/contracts.rs#L84), [`AnalyticsOwnerStateBudget::used_items`](src/analytics/owner_state/contracts.rs#L92), [`AnalyticsOwnerStateBudget::used_heap_bytes`](src/analytics/owner_state/contracts.rs#L96), [`AnalyticsOwnerStateBudget::try_charge`](src/analytics/owner_state/contracts.rs#L108) |
| [`AnalyticsOwnerKind`](src/analytics/owner_state/mod.rs#L23) | Concrete auxiliary owner identity; numeric values belong to the state format. | [`AnalyticsOwnerKind::SpreadTracker`](src/analytics/owner_state/mod.rs#L25) — State owned by SpreadTracker.<br>[`AnalyticsOwnerKind::BookEventTracker`](src/analytics/owner_state/mod.rs#L27) — State owned by BookEventTracker.<br>[`AnalyticsOwnerKind::ResiliencyTracker`](src/analytics/owner_state/mod.rs#L29) — State owned by ResiliencyTracker.<br>[`AnalyticsOwnerKind::TradeClassifier`](src/analytics/owner_state/mod.rs#L31) — State owned by TradeClassifier.<br>[`AnalyticsOwnerKind::VpinTracker`](src/analytics/owner_state/mod.rs#L33) — State owned by VpinTracker.<br>[`AnalyticsOwnerKind::KyleLambdaTracker`](src/analytics/owner_state/mod.rs#L35) — State owned by KyleLambdaTracker.<br>[`AnalyticsOwnerKind::AmihudTracker`](src/analytics/owner_state/mod.rs#L37) — State owned by AmihudTracker.<br>[`AnalyticsOwnerKind::CvdEnhancements`](src/analytics/owner_state/mod.rs#L39) — State owned by CvdEnhancements.<br>[`AnalyticsOwnerKind::PatternDetector`](src/analytics/owner_state/mod.rs#L41) — State owned by PatternDetector.<br>[`AnalyticsOwnerKind::VolatilityEstimator`](src/analytics/owner_state/mod.rs#L43) — State owned by VolatilityEstimator.<br>[`AnalyticsOwnerKind::MicrostructureNoise`](src/analytics/owner_state/mod.rs#L45) — State owned by MicrostructureNoise.<br>[`AnalyticsOwnerKind::HasbrouckVAR`](src/analytics/owner_state/mod.rs#L47) — State owned by HasbrouckVAR.<br>[`AnalyticsOwnerKind::AlmgrenChriss`](src/analytics/owner_state/mod.rs#L49) — State owned by AlmgrenChriss.<br>[`AnalyticsOwnerKind::SpreadDecomposition`](src/analytics/owner_state/mod.rs#L51) — State owned by SpreadDecomposition.<br>[`AnalyticsOwnerKind::ACDModel`](src/analytics/owner_state/mod.rs#L53) — State owned by ACDModel.<br>[`AnalyticsOwnerKind::RegimeDetector`](src/analytics/owner_state/mod.rs#L55) — State owned by RegimeDetector.<br>[`AnalyticsOwnerKind::KineticEnergyTracker`](src/analytics/owner_state/mod.rs#L57) — State owned by KineticEnergyTracker.<br>[`AnalyticsOwnerKind::DarkPoolTracker`](src/analytics/owner_state/mod.rs#L59) — State owned by DarkPoolTracker.<br>[`AnalyticsOwnerKind::OptionsFlowTracker`](src/analytics/owner_state/mod.rs#L61) — State owned by OptionsFlowTracker.<br>[`AnalyticsOwnerKind::FuturesTracker`](src/analytics/owner_state/mod.rs#L63) — State owned by FuturesTracker.<br>[`AnalyticsOwnerKind::VolatilitySignature`](src/analytics/owner_state/mod.rs#L65) — State owned by VolatilitySignature.<br>[`AnalyticsOwnerKind::AgentTypeDetector`](src/analytics/owner_state/mod.rs#L67) — State owned by AgentTypeDetector.<br>[`AnalyticsOwnerKind::DarkLitCorrelator`](src/analytics/owner_state/mod.rs#L69) — State owned by DarkLitCorrelator.<br>[`AnalyticsOwnerKind::InstitutionalFlowTracker`](src/analytics/owner_state/mod.rs#L71) — State owned by InstitutionalFlowTracker.<br>[`AnalyticsOwnerKind::OIAnalyzer`](src/analytics/owner_state/mod.rs#L73) — State owned by OIAnalyzer. |
| [`AnalyticsOwnerState`](src/analytics/owner_state/mod.rs#L112) | Immutable framed state. Typed restoration validates the complete owner body. | <strong>Methods/constants:</strong> [`AnalyticsOwnerState::kind`](src/analytics/owner_state/mod.rs#L126), [`AnalyticsOwnerState::as_bytes`](src/analytics/owner_state/mod.rs#L130), [`AnalyticsOwnerState::from_bytes`](src/analytics/owner_state/mod.rs#L141) |
| [`AnalyticsOwnerCheckpoint: StateCheckpoint + sealed::Sealed + Sized`](src/analytics/owner_state/mod.rs#L194) | Sealed typed state contract for the library's auxiliary analytics owners. | <strong>Methods/constants:</strong> [`AnalyticsOwnerCheckpoint::OWNER_KIND`](src/analytics/owner_state/mod.rs#L196), [`AnalyticsOwnerCheckpoint::same_owner_configuration`](src/analytics/owner_state/mod.rs#L201), [`AnalyticsOwnerCheckpoint::capture_owner_state`](src/analytics/owner_state/mod.rs#L207), [`AnalyticsOwnerCheckpoint::from_owner_state`](src/analytics/owner_state/mod.rs#L215)<br>[`AnalyticsOwnerCheckpoint::from_owner_state_with_budget`](src/analytics/owner_state/mod.rs#L226), [`AnalyticsOwnerCheckpoint::restore_owner_state`](src/analytics/owner_state/mod.rs#L235) |
| [`ANALYTICS_OWNER_STATE_SCHEMA_VERSION`](src/analytics/owner_state/contracts.rs#L11) | Current format version for auxiliary analytics owner state. | Module-level constant. |

### What these public items mean

[`SymbolId`](src/domain/domain.rs#L15) is the stable `(venue, symbol)` identity used to keep events from
different instruments separate. [`Side`](src/domain/domain.rs#L24) means bid or ask and is used both for
book direction and trade aggressor direction; [`BookAction`](src/domain/domain.rs#L33) means whether a
book level is inserted/replaced or deleted. [`BookUpdate`](src/domain/domain.rs#L42) is one normalized
level mutation, [`BookLevel`](src/domain/domain.rs#L65) is one materialized level, and [`BookSnapshot`](src/domain/domain.rs#L76) is the
reconstructed book at a sequence boundary.

[`TradePrint`](src/domain/domain.rs#L93) is one normalized execution with integer price/size, sequence, and
exchange/receive timestamps. [`AnalyticsSnapshot`](src/domain/domain.rs#L112) is the stable session payload
for volume, delta, profile, and quality state. [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133)
contains additive derived values, while the candle snapshots represent either
the full session or a caller-selected rolling interval. [`SignalState`](src/analytics/quality.rs#L15) and
[`SignalSnapshot`](src/analytics/quality.rs#L28) are output contracts; they do not place orders.

[`DataQualityFlags`](src/analytics/quality.rs#L43) is a bitset of conditions that can make analytics unsafe to
interpret, such as stale data, sequence gaps, clock skew, truncated depth, or
out-of-order events. Consumers should propagate or gate on these flags rather
than treating a numerically valid snapshot as automatically trustworthy.

[`AnalyticsAccumulator::on_trade`](src/analytics/accumulator.rs#L71) is the state-mutating hot-path operation. The
reset methods define session boundaries. Snapshot methods are read-only views;
they do not consume events or alter state. Tickbar methods are optional and
maintain completed fixed-interval bars separately from session analytics.

## Design Principles

- Deterministic arithmetic: prices and sizes are integer values, avoiding float drift in replay/backtests.
- Stable schema: types are designed for cross-language transport and long-lived storage.
- Minimal dependencies: this crate stays small so it can be embedded broadly.

## Type Semantics Reference

### Market identity and direction

- [`SymbolId`](src/domain/domain.rs#L15) is the canonical identity key used everywhere in the project.
  `venue` should be the normalized venue name and `symbol` should remain stable for the life of a stream.
- [`Side`](src/domain/domain.rs#L24) uses `Bid` and `Ask` for both book updates and trade aggressor direction.
- [`BookAction`](src/domain/domain.rs#L33) uses `Upsert` for insert-or-replace semantics and `Delete` for level removal.

### Book event types

- [`BookUpdate`](src/domain/domain.rs#L42) represents a single level mutation.
  `level` is the depth index from top of book.
  `price` and `size` are integer-normalized values.
  `sequence`, `ts_exchange_ns`, and `ts_recv_ns` preserve replay ordering and latency analysis.
- [`BookLevel`](src/domain/domain.rs#L65) is the materialized view of one price level after runtime consolidation.
- [`BookSnapshot`](src/domain/domain.rs#L76) is the full reconstructed book for one symbol at one point in time.
  `bids` and `asks` are level-ordered arrays.
  `last_sequence` is the sequence of the last applied update.
  `ts_exchange_ns` and `ts_recv_ns` are copied from that last applied update.

### Trade event types

- [`TradePrint`](src/domain/domain.rs#L93) represents one normalized trade.
  `price` and `size` are integer-normalized.
  `aggressor_side` is the trade direction used by the analytics engine.
  `sequence` may be zero when a source does not provide a venue sequence.

### Analytics and signal output types

- [`AnalyticsSnapshot`](src/domain/domain.rs#L112) is the base session analytics payload.
  It includes directional volume, delta, cumulative delta, POC, value area, and the active quality flags.
- [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133) adds additive session totals that were intentionally kept out of the original analytics payload so older consumers would not break.
- [`SessionCandleSnapshot`](src/domain/domain.rs#L148) is a session-wide candle view derived from ingested trades.
- [`IntervalCandleSnapshot`](src/domain/domain.rs#L167) is a rolling-window candle view computed on demand from recent trades for a caller-supplied `window_ns`.
- [`SignalState`](src/analytics/quality.rs#L15) is the stable directional state machine used across the runtime and bindings.
- [`SignalSnapshot`](src/analytics/quality.rs#L28) packages state, confidence, reason text, and quality flags for downstream consumers.

## AnalyticsAccumulator Contract

[`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22) is session-oriented.

- [`AnalyticsAccumulator::on_trade`](src/analytics/accumulator.rs#L71) mutates all session analytics state from one trade.
- [`AnalyticsAccumulator::reset_session_delta`](src/analytics/accumulator.rs#L149) clears directional volume and delta state but keeps longer-lived session context that is not explicitly reset.
- [`AnalyticsAccumulator::reset_session`](src/analytics/accumulator.rs#L160) clears the full session state, including candle and derived totals.
- [`AnalyticsAccumulator::snapshot`](src/analytics/accumulator.rs#L170) returns the base analytics payload.
- [`AnalyticsAccumulator::derived_snapshot`](src/analytics/accumulator.rs#L175) returns additive totals such as `vwap` and `average_trade_size`.
- [`AnalyticsAccumulator::session_candle_snapshot`](src/analytics/accumulator.rs#L202) returns the session candle built from all trades seen since the last session reset.
- [`AnalyticsAccumulator::interval_candle_snapshot`](src/analytics/accumulator.rs#L207) computes a rolling candle over the recent trade window without mutating session state.

Important behavior:

- No book data is required for [`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22); it is trade-driven.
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

[`DataQualityFlags`](src/analytics/quality.rs#L43) is a bitset used to express data-health issues such as stale feed, sequence gaps,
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
- [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133) adds session totals such as `total_volume`, `trade_count`, `vwap`,
  `average_trade_size`, and `imbalance_bps` without changing the original analytics payload.
- [`SessionCandleSnapshot`](src/domain/domain.rs#L148) adds a candle-style session view with `open`, `high`, `low`, `close`,
  `trade_count`, and first/last exchange timestamps.
- [`IntervalCandleSnapshot`](src/domain/domain.rs#L167) adds a parameterized rolling-window candle view with `window_ns`,
  `open`, `high`, `low`, `close`, `trade_count`, `total_volume`, `vwap`, and first/last exchange timestamps.

For full orchestration and adapter integration, see `of_runtime`.

## Book Snapshot Model

[`BookSnapshot`](src/domain/domain.rs#L76) materializes the latest known order book for one symbol:

- `bids`: bid-side levels ordered by `level`
- `asks`: ask-side levels ordered by `level`
- `last_sequence`: sequence number of the most recent applied book event
- `ts_exchange_ns` / `ts_recv_ns`: timestamps from the most recent applied book event

This snapshot model is used by the runtime and exposed through the FFI and bindings.

## Choosing the Right Snapshot Type

- Use [`AnalyticsSnapshot`](src/domain/domain.rs#L112) when you want the original compact analytics contract.
- Use [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133) when you need totals such as `trade_count` or `vwap`.
- Use [`SessionCandleSnapshot`](src/domain/domain.rs#L148) when you want one candle for the entire active session.
- Use [`IntervalCandleSnapshot`](src/domain/domain.rs#L167) when you want a rolling lookback window.
- Use [`BookSnapshot`](src/domain/domain.rs#L76) when you need reconstructed depth instead of raw incremental updates.

## Real-World Use Cases

### 1. Offline research and replay analytics

Use [`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22) directly when you already have normalized trade
data and want deterministic session analytics without the full runtime.

Typical use cases:

- replaying one session from a CSV/JSONL converter
- validating a strategy hypothesis before wiring live adapters
- generating session summaries for dashboards or reports

### 2. Shared schema between components

Use `of_core` as the common contract when writing:

- custom adapters that emit normalized [`BookUpdate`](src/domain/domain.rs#L42) and [`TradePrint`](src/domain/domain.rs#L93)
- custom signal modules that consume [`AnalyticsSnapshot`](src/domain/domain.rs#L112)
- persistence or replay tools that must stay aligned with runtime semantics

### 3. Strategy prototyping before runtime integration

For early-stage ideas, it is often faster to work only with [`TradePrint`](src/domain/domain.rs#L93),
[`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22), and the output snapshot types before integrating with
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

1. use [`TradePrint`](src/domain/domain.rs#L93) and [`AnalyticsAccumulator`](src/analytics/accumulator.rs#L22) to compute deterministic features
2. test threshold logic over [`AnalyticsSnapshot`](src/domain/domain.rs#L112) and [`DerivedAnalyticsSnapshot`](src/domain/domain.rs#L133)
3. once stable, move the logic into an `of_signals::SignalModule`
4. finally run it inside `of_runtime` for live or replay orchestration

## Source organization

The crate root re-exports the stable public surface from [`src/lib.rs`](src/lib.rs). The implementation files and tests are grouped by the responsibility they own:

| Area | Files | Responsibility |
| --- | --- | --- |
| Domain contracts | [`domain/domain.rs`](src/domain/domain.rs) | Symbol identity, trade and book events, snapshots, completed bars, and book analytics calculations. |
| Session analytics | [`analytics/accumulator.rs`](src/analytics/accumulator.rs), [`analytics/quality.rs`](src/analytics/quality.rs) | Trade-driven session state, derived snapshots, rolling candles, signal outputs, and data-quality flags. |
| Pattern analysis | [`analytics/patterns.rs`](src/analytics/patterns.rs), [`analytics/patterns/replay.rs`](src/analytics/patterns/replay.rs) | Book/trade pattern detection and guarded deterministic replay operations. |
| Tracking and statistics | [`analytics/tracking.rs`](src/analytics/tracking.rs), [`analytics/statistics.rs`](src/analytics/statistics.rs) | Reusable market trackers and statistical estimators. |
| Specialized analytics | [`analytics/specialized.rs`](src/analytics/specialized.rs) | Specialized market microstructure, institutional-flow, and derivatives analytics. |
| Native accumulator checkpoints | [`analytics/checkpoint/contracts.rs`](src/analytics/checkpoint/contracts.rs), [`analytics/checkpoint/mod.rs`](src/analytics/checkpoint/mod.rs), [`analytics/checkpoint/validation.rs`](src/analytics/checkpoint/validation.rs), [`analytics/checkpoint/wire.rs`](src/analytics/checkpoint/wire.rs) | State limits and errors, capture/restore, invariant checks, and deterministic binary framing for `AnalyticsAccumulator`. |
| Auxiliary owner checkpoints | [`analytics/owner_state/contracts.rs`](src/analytics/owner_state/contracts.rs), [`analytics/owner_state/mod.rs`](src/analytics/owner_state/mod.rs), [`analytics/owner_state/codec.rs`](src/analytics/owner_state/codec.rs), [`analytics/owner_state/configuration.rs`](src/analytics/owner_state/configuration.rs), [`analytics/owner_state/tracking.rs`](src/analytics/owner_state/tracking.rs), [`analytics/owner_state/statistics.rs`](src/analytics/owner_state/statistics.rs), [`analytics/owner_state/specialized.rs`](src/analytics/owner_state/specialized.rs), [`analytics/owner_state/patterns.rs`](src/analytics/owner_state/patterns.rs), [`analytics/owner_state/macros.rs`](src/analytics/owner_state/macros.rs) | Owner identity and budgets, generic field encoding, and explicit saved field lists grouped by owner family. |
| Private support | [`support/support.rs`](src/support/support.rs) | Internal arithmetic and helper routines shared by analytics implementations. |
| Unit tests | [`testing/tests.rs`](src/testing/tests.rs), included by [`src/lib.rs`](src/lib.rs) | In-crate behavioral tests for the public domain and analytics contracts. |
| Checkpoint integration tests | [`tests/persistence/accumulator_state.rs`](tests/persistence/accumulator_state.rs), [`tests/persistence/owner_state.rs`](tests/persistence/owner_state.rs), [`tests/persistence/pattern_replay.rs`](tests/persistence/pattern_replay.rs) | Cross-module tests for serialization boundaries, owner restoration, and deterministic replay behavior. |

## Native accumulator state checkpoints

[`AnalyticsAccumulator::capture_state`](src/analytics/checkpoint/mod.rs#L37) copies native analytics, the complete
price-volume profile, session turnover/candle counters and bounded rolling-trade
history. [`AnalyticsAccumulatorState::to_bytes`](src/analytics/checkpoint/wire.rs#L181) writes deterministic schema-one
little-endian bytes. Decoding checks schema, framing, counts, sorted unique
profile prices, history/candle counts and immediate-query arithmetic before restoration.
Nonnegative volume and native candle/history invariants are required; invalid
legacy state is rejected without changing the original accumulator. State is opaque;
[`AnalyticsAccumulator::from_state`](src/analytics/checkpoint/mod.rs#L101) builds an independent candidate, preserving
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

All 25 native auxiliary owners implement [`AnalyticsOwnerCheckpoint`](src/analytics/owner_state/mod.rs#L194) and the
existing [`StateCheckpoint`](src/analytics/specialized.rs#L919) byte interface. This covers spread/book/resiliency
tracking, classification, VPIN/Kyle/Amihud/CVD, patterns, volatility/noise/VAR,
impact/spread/duration/regime models, kinetic energy, dark/options/futures flow,
volatility signatures, agent classification, dark/lit correlation, institutional
flow and open interest. Accumulator state uses its separate existing contract.

Capture includes effective owner configuration, retained history and pending work
such as partial VPIN buckets, unfinished resiliency samples and classifier memory.
Typed restoration builds an independent candidate, validates its shape and budgets,
reserves configured vector windows, then replaces the receiver. Returned errors
leave both the receiver and shared [`AnalyticsOwnerStateBudget`](src/analytics/owner_state/contracts.rs#L77) unchanged.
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

[`AnalyticsOwnerStateLimits`](src/analytics/owner_state/contracts.rs#L43) bounds encoded bytes, aggregate decoded collection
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
use [`PatternDetector::try_on_trade_replay`](src/analytics/patterns/replay.rs#L39),
[`PatternDetector::try_on_book_update_at`](src/analytics/patterns/replay.rs#L95) and [`PatternDetector::snapshot_at`](src/analytics/patterns/replay.rs#L160).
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
