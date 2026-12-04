# `of_analytics`

[![Crates.io](https://img.shields.io/crates/v/of_analytics.svg)](https://crates.io/crates/of_analytics)
[![Docs.rs](https://docs.rs/of_analytics/badge.svg)](https://docs.rs/of_analytics)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

`of_analytics` contains additive advanced market microstructure analytics for
Orderflow. The crate exists so heavier analytics can evolve outside
[`of_core`](../of_core/README.md) without breaking existing
[`AnalyticsAccumulator`](../of_core/src/analytics/accumulator.rs#L22), runtime, C ABI, Python, or
Java APIs.

`of_analytics` is version `0.2.0` in the broader Orderflow `0.6.0` development
line. It is a new public Rust surface with its own pre-1.0 compatibility boundary.

The first foundation is dependency-light:

- market-quality/TCA primitives for quoted spread, effective spread, realized
  spread, price improvement, quote freshness, and side-aware slippage,
- execution-quality/TCA primitives for implementation shortfall, arrival and
  decision slippage, adverse selection, trade-through, and fill-quality score,
- liquidity/depth primitives for top-of-book depth, multi-level depth,
  proportional imbalance, order-flow imbalance, depth slope, depth convexity,
  book pressure, replenishment/depletion rates, drought detection, and
  sweepability,
- market-impact primitives for Kyle-style lambda, Amihud-style illiquidity,
  calibrated expected impact, square-root impact, temporary/permanent impact,
  impact decay, and child-order attribution,
- VPIN-style fixed-bucket toxicity primitives plus post-trade markout,
  adverse-selection, quote-fade, toxic-burst, and informed-flow proxy signals,
- fixed-window volatility/noise primitives with bipower variation, jump
  variation, OHLC range estimators, signature-plot points, and intraday
  seasonality buckets,
- threshold-based market regime classification plus composite trend/range/chop,
  liquidity, spread, session, hidden-liquidity, and transition-confidence
  labels,
- feed-quality primitives for sequence gaps, out-of-order events, duplicates,
  stale events, locked/crossed books, timestamp skew, resets, health scoring,
  replay usability, primary issue selection, and operator review reports,
- feature-vector primitives for stable feature ids, ordered schemas, schema
  hashes, missing-value policy, quality labels, and reusable fixed-capacity
  writers,
- resiliency primitives for threshold-based spread/depth shock detection,
  recovery timing, and liquidity resiliency scoring,
- queue/fill primitives for passive queue position estimates, fill
  probability, expected time-to-fill, amend queue loss, top-level survival,
  cancel/replace cost, and maker/taker decision scoring,
- pattern-risk primitives for spoofing/layering, quote-stuffing, stop-run,
  absorption, momentum-ignition, iceberg, hidden accumulation/distribution,
  stacked-imbalance, and failed-breakout risk indicators,
- venue/route primitives for fill, reject, cancel, latency, route-health,
  venue-liquidity, toxicity, fill-quality, reliability, route-quality, drift,
  and degradation diagnostics,
- cross-asset primitives for rolling correlation, beta, pair divergence,
  thresholded basis pressure, latency-adjusted correlation, cross-venue
  divergence, ETF/component imbalance, and relationship-degradation
  diagnostics,
- derivatives primitives for put/call pressure, volume/open-interest anomaly,
  implied-volatility flow, gamma exposure, IV skew, term structure,
  implied-versus-realized richness, gamma pressure, futures basis, roll
  pressure, funding divergence, and aggregate derivatives stress,
- named feature profiles reserved for future impact, toxicity, volatility,
  regime, data-quality, feature-vector, resiliency, queue-fill, cross-asset,
  pattern, derivatives, institutional, and ML module boundaries.

The crate does not submit orders, manage runtime state, own persistence, or
replace existing `of_core` APIs. It consumes normalized market data and returns
typed snapshots that hosts can wire into runtime, research, or execution
systems.

## Feature Profiles

Default features, declared in [`Cargo.toml`](Cargo.toml#L21):

- [`market-quality`](Cargo.toml#L22)
- [`liquidity`](Cargo.toml#L23)

Reserved additive profiles:

- [`impact`](Cargo.toml#L24)
- [`toxicity`](Cargo.toml#L25)
- [`volatility`](Cargo.toml#L26)
- [`regime`](Cargo.toml#L27)
- [`data-quality`](Cargo.toml#L28)
- [`feature-vector`](Cargo.toml#L29)
- [`resiliency`](Cargo.toml#L30)
- [`queue-fill`](Cargo.toml#L31)
- [`cross-asset`](Cargo.toml#L32)
- [`patterns`](Cargo.toml#L33)
- [`derivatives`](Cargo.toml#L34)
- [`institutional`](Cargo.toml#L35)
- [`ml-features`](Cargo.toml#L36)
- [`all`](Cargo.toml#L37)

Each individual profile is currently an empty feature declaration;
[`all`](Cargo.toml#L37) only enables those names. None of them gate module
compilation or alter API availability: [`src/lib.rs`](src/lib.rs#L15)
re-exports the same analytics modules for every feature selection. The names
reserve future boundaries; profile-specific compilation is not implemented yet.

## Public API Meaning

The analytics types are typed calculators and snapshots, not hidden strategy
decisions. Context types such as quote, trade, depth, route, derivative, and
feature inputs carry normalized observations and timestamps. Tracker or
calculator types accumulate a bounded window; snapshot types expose the result
without mutating the input observation. Constructors validate units, capacities,
thresholds, and required metadata before a tracker is used.

The market-quality and execution-quality surfaces explain spread, slippage,
impact, adverse selection, and fill outcomes. Liquidity, queue, resiliency,
toxicity, pattern-risk, volatility, regime, cross-asset, and derivatives
surfaces answer distinct analytical questions rather than producing one
universal signal. Feature vectors and model metadata define stable input
ordering and quality/missing-value semantics for downstream models.

All profiles are additive feature boundaries. A feature flag controls compile
cost and dependency inclusion; it does not silently change the meaning of
existing [`of_core`](../of_core/README.md) snapshots. These calculations do not place orders, own
persistence, or override [`DataQualityFlags`](../of_core/src/analytics/quality.rs#L43); hosts remain responsible for
quality gating, replay validation, and execution risk.

## Public API Reference

This index links each public type, enum variant, declared field, inherent method, trait method, and associated constant defined by the crate to its exact source declaration or implementation. Use the linked type to inspect its full contract; member links open the individual declaration or implementation.

### Errors and shared contracts

| Public item | What it represents | Variants, declared fields, methods, and associated constants |
| --- | --- | --- |
| [`AnalyticsError`](src/contracts/error.rs#L16) | Advanced analytics error. | [`AnalyticsError::InvalidQuote`](src/contracts/error.rs#L18) — Quote prices, sizes, or timestamps are invalid., [`AnalyticsError::InvalidTrade`](src/contracts/error.rs#L20) — Trade price, size, side, or timestamp is invalid., [`AnalyticsError::InvalidDepth`](src/contracts/error.rs#L22) — Depth configuration or book levels are invalid.<br>[`AnalyticsError::InvalidQuality`](src/contracts/error.rs#L24) — Feed-quality event fields are invalid., [`AnalyticsError::InvalidFeature`](src/contracts/error.rs#L26) — Feature schema, feature id, or vector index is invalid., [`AnalyticsError::InvalidResiliency`](src/contracts/error.rs#L28) — Resiliency configuration or sample fields are invalid.<br>[`AnalyticsError::InvalidQueue`](src/contracts/error.rs#L30) — Queue/fill probability configuration or event fields are invalid., [`AnalyticsError::InvalidPattern`](src/contracts/error.rs#L32) — Pattern-risk configuration or input fields are invalid., [`AnalyticsError::InvalidRoute`](src/contracts/error.rs#L34) — Venue/route analytics configuration or event fields are invalid.<br>[`AnalyticsError::InvalidCrossAsset`](src/contracts/error.rs#L36) — Cross-asset analytics configuration or sample fields are invalid., [`AnalyticsError::InvalidDerivative`](src/contracts/error.rs#L38) — Derivatives analytics configuration or sample fields are invalid., [`AnalyticsError::InvalidExecution`](src/contracts/error.rs#L40) — Execution-quality benchmark fields are invalid.<br>[`AnalyticsError::MissingQuote`](src/contracts/error.rs#L42) — Requested analytics require a quote but no quote is available.<br><strong>Formatting implementation:</strong> [`Display::fmt for AnalyticsError`](src/contracts/error.rs#L46) |

### Feed and replay quality

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`FeedQualityFlags`](src/contracts/quality.rs#L16) | Feed-quality degradation flags. | [`FeedQualityFlags::OK`](src/contracts/quality.rs#L22), [`FeedQualityFlags::SEQUENCE_GAP`](src/contracts/quality.rs#L24), [`FeedQualityFlags::OUT_OF_ORDER`](src/contracts/quality.rs#L26), [`FeedQualityFlags::DUPLICATE`](src/contracts/quality.rs#L28)<br>[`FeedQualityFlags::STALE`](src/contracts/quality.rs#L30), [`FeedQualityFlags::LOCKED_BOOK`](src/contracts/quality.rs#L32), [`FeedQualityFlags::CROSSED_BOOK`](src/contracts/quality.rs#L34), [`FeedQualityFlags::TIMESTAMP_SKEW`](src/contracts/quality.rs#L36)<br>[`FeedQualityFlags::SEQUENCE_RESET`](src/contracts/quality.rs#L38), [`FeedQualityFlags::from_bits`](src/contracts/quality.rs#L41), [`FeedQualityFlags::bits`](src/contracts/quality.rs#L46), [`FeedQualityFlags::is_ok`](src/contracts/quality.rs#L51)<br>[`FeedQualityFlags::contains`](src/contracts/quality.rs#L56), [`FeedQualityFlags::union`](src/contracts/quality.rs#L61)<br><strong>Default implementation:</strong> [`FeedQualityFlags::default`](src/contracts/quality.rs#L69) |
| [`FeedQualityConfig`](src/contracts/quality.rs#L76) | Feed-quality tracker configuration. | [`FeedQualityConfig::new`](src/contracts/quality.rs#L88), [`FeedQualityConfig::stale_after_ns`](src/contracts/quality.rs#L104), [`FeedQualityConfig::max_timestamp_skew_ns`](src/contracts/quality.rs#L109), [`FeedQualityConfig::expected_sequence_step`](src/contracts/quality.rs#L114)<br><strong>Default implementation:</strong> [`FeedQualityConfig::default`](src/contracts/quality.rs#L120) |
| [`FeedQualityEvent`](src/contracts/quality.rs#L131) | Market-data event context used by feed-quality analytics. | [`FeedQualityEvent::new`](src/contracts/quality.rs#L146), [`FeedQualityEvent::from_quote`](src/contracts/quality.rs#L176), [`FeedQualityEvent::sequence`](src/contracts/quality.rs#L191), [`FeedQualityEvent::event_ts_ns`](src/contracts/quality.rs#L196)<br>[`FeedQualityEvent::receive_ts_ns`](src/contracts/quality.rs#L201), [`FeedQualityEvent::bid_price`](src/contracts/quality.rs#L206), [`FeedQualityEvent::ask_price`](src/contracts/quality.rs#L211) |
| [`FeedQualitySnapshot`](src/contracts/quality.rs#L218) | Cumulative feed-quality snapshot. | [`FeedQualitySnapshot::events`](src/contracts/quality.rs#L237), [`FeedQualitySnapshot::sequence_gap_events`](src/contracts/quality.rs#L242), [`FeedQualitySnapshot::sequence_gap_units`](src/contracts/quality.rs#L247), [`FeedQualitySnapshot::out_of_order_events`](src/contracts/quality.rs#L252)<br>[`FeedQualitySnapshot::duplicate_events`](src/contracts/quality.rs#L257), [`FeedQualitySnapshot::stale_events`](src/contracts/quality.rs#L262), [`FeedQualitySnapshot::locked_book_events`](src/contracts/quality.rs#L267), [`FeedQualitySnapshot::crossed_book_events`](src/contracts/quality.rs#L272)<br>[`FeedQualitySnapshot::timestamp_skew_events`](src/contracts/quality.rs#L277), [`FeedQualitySnapshot::sequence_reset_events`](src/contracts/quality.rs#L282), [`FeedQualitySnapshot::last_sequence`](src/contracts/quality.rs#L287), [`FeedQualitySnapshot::last_event_ts_ns`](src/contracts/quality.rs#L292)<br>[`FeedQualitySnapshot::flags`](src/contracts/quality.rs#L297), [`FeedQualitySnapshot::health_score_bps`](src/contracts/quality.rs#L302), [`FeedQualitySnapshot::sequence_gap_rate_bps`](src/contracts/quality.rs#L307), [`FeedQualitySnapshot::out_of_order_rate_bps`](src/contracts/quality.rs#L312)<br>[`FeedQualitySnapshot::duplicate_rate_bps`](src/contracts/quality.rs#L317), [`FeedQualitySnapshot::stale_rate_bps`](src/contracts/quality.rs#L322), [`FeedQualitySnapshot::bad_book_rate_bps`](src/contracts/quality.rs#L327) |
| [`FeedQualityTracker`](src/contracts/quality.rs#L338) | Allocation-free feed-quality tracker. | [`FeedQualityTracker::new`](src/contracts/quality.rs#L357), [`FeedQualityTracker::config`](src/contracts/quality.rs#L377), [`FeedQualityTracker::on_event`](src/contracts/quality.rs#L382), [`FeedQualityTracker::snapshot`](src/contracts/quality.rs#L394)<br>[`FeedQualityTracker::reset`](src/contracts/quality.rs#L414)<br><strong>Default implementation:</strong> [`FeedQualityTracker::default`](src/contracts/quality.rs#L528) |
| [`ReplayQualityConfig`](src/contracts/quality.rs#L535) | Replay-quality report thresholds. | [`ReplayQualityConfig::new`](src/contracts/quality.rs#L549), [`ReplayQualityConfig::min_events`](src/contracts/quality.rs#L567), [`ReplayQualityConfig::min_health_score_bps`](src/contracts/quality.rs#L572), [`ReplayQualityConfig::max_issue_rate_bps`](src/contracts/quality.rs#L577)<br>[`ReplayQualityConfig::max_sequence_gap_units`](src/contracts/quality.rs#L582)<br><strong>Default implementation:</strong> [`ReplayQualityConfig::default`](src/contracts/quality.rs#L588) |
| [`ReplayQualityReport`](src/contracts/quality.rs#L600) | Replay-quality report derived from feed-quality counters. | [`ReplayQualityReport::events`](src/contracts/quality.rs#L622), [`ReplayQualityReport::min_events_met`](src/contracts/quality.rs#L627), [`ReplayQualityReport::health_score_bps`](src/contracts/quality.rs#L632), [`ReplayQualityReport::sequence_gap_rate_bps`](src/contracts/quality.rs#L637)<br>[`ReplayQualityReport::out_of_order_rate_bps`](src/contracts/quality.rs#L642), [`ReplayQualityReport::duplicate_rate_bps`](src/contracts/quality.rs#L647), [`ReplayQualityReport::stale_rate_bps`](src/contracts/quality.rs#L652), [`ReplayQualityReport::bad_book_rate_bps`](src/contracts/quality.rs#L657)<br>[`ReplayQualityReport::timestamp_skew_rate_bps`](src/contracts/quality.rs#L662), [`ReplayQualityReport::sequence_reset_rate_bps`](src/contracts/quality.rs#L667), [`ReplayQualityReport::worst_issue_rate_bps`](src/contracts/quality.rs#L672), [`ReplayQualityReport::sequence_gap_units`](src/contracts/quality.rs#L677)<br>[`ReplayQualityReport::sequence_complete`](src/contracts/quality.rs#L682), [`ReplayQualityReport::primary_issue`](src/contracts/quality.rs#L687), [`ReplayQualityReport::flags`](src/contracts/quality.rs#L692), [`ReplayQualityReport::replay_usable`](src/contracts/quality.rs#L697)<br>[`ReplayQualityReport::operator_review_required`](src/contracts/quality.rs#L702) |
| [`ReplayQualityAnalyzer`](src/contracts/quality.rs#L709) | Deterministic replay-quality report analyzer. | [`ReplayQualityAnalyzer::new`](src/contracts/quality.rs#L715), [`ReplayQualityAnalyzer::config`](src/contracts/quality.rs#L720), [`ReplayQualityAnalyzer::evaluate`](src/contracts/quality.rs#L725)<br><strong>Default implementation:</strong> [`ReplayQualityAnalyzer::default`](src/contracts/quality.rs#L780) |

### Market and execution quality

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`QuoteContext`](src/market/market_quality.rs#L16) | Best bid/ask context used by market-quality analytics. | [`QuoteContext::new`](src/market/market_quality.rs#L31), [`QuoteContext::bid_price`](src/market/market_quality.rs#L57), [`QuoteContext::ask_price`](src/market/market_quality.rs#L62), [`QuoteContext::bid_qty`](src/market/market_quality.rs#L67)<br>[`QuoteContext::ask_qty`](src/market/market_quality.rs#L72), [`QuoteContext::ts_ns`](src/market/market_quality.rs#L77), [`QuoteContext::midpoint`](src/market/market_quality.rs#L82), [`QuoteContext::quoted_spread`](src/market/market_quality.rs#L87) |
| [`TradeContext`](src/market/market_quality.rs#L94) | Trade context aligned to a quote. | [`TradeContext::new`](src/market/market_quality.rs#L108), [`TradeContext::price`](src/market/market_quality.rs#L126), [`TradeContext::qty`](src/market/market_quality.rs#L131), [`TradeContext::aggressor_side`](src/market/market_quality.rs#L136)<br>[`TradeContext::ts_ns`](src/market/market_quality.rs#L141) |
| [`MarketQualitySnapshot`](src/market/market_quality.rs#L148) | Market-quality and transaction-cost snapshot for one trade/quote pair. | [`MarketQualitySnapshot::quoted_spread`](src/market/market_quality.rs#L159), [`MarketQualitySnapshot::quoted_spread_bps`](src/market/market_quality.rs#L164), [`MarketQualitySnapshot::effective_spread_bps`](src/market/market_quality.rs#L169), [`MarketQualitySnapshot::realized_spread_bps`](src/market/market_quality.rs#L175)<br>[`MarketQualitySnapshot::price_improvement_bps`](src/market/market_quality.rs#L180), [`MarketQualitySnapshot::stale_quote`](src/market/market_quality.rs#L186) |
| [`MarketQualityTracker`](src/market/market_quality.rs#L193) | Market-quality tracker retaining the latest quote. | [`MarketQualityTracker::new`](src/market/market_quality.rs#L200), [`MarketQualityTracker::max_quote_age_ns`](src/market/market_quality.rs#L208), [`MarketQualityTracker::on_quote`](src/market/market_quality.rs#L213), [`MarketQualityTracker::last_quote`](src/market/market_quality.rs#L218)<br>[`MarketQualityTracker::evaluate_trade`](src/market/market_quality.rs#L227) |
| [`ExecutionBenchmark`](src/market/market_quality.rs#L270) | Execution-quality benchmark context. | [`ExecutionBenchmark::new`](src/market/market_quality.rs#L285), [`ExecutionBenchmark::arrival_midpoint`](src/market/market_quality.rs#L315), [`ExecutionBenchmark::decision_price`](src/market/market_quality.rs#L320), [`ExecutionBenchmark::best_bid`](src/market/market_quality.rs#L325)<br>[`ExecutionBenchmark::best_ask`](src/market/market_quality.rs#L330), [`ExecutionBenchmark::future_midpoint`](src/market/market_quality.rs#L335) |
| [`ExecutionQualitySnapshot`](src/market/market_quality.rs#L342) | Execution-quality/TCA snapshot. | [`ExecutionQualitySnapshot::implementation_shortfall_bps`](src/market/market_quality.rs#L353), [`ExecutionQualitySnapshot::arrival_slippage_bps`](src/market/market_quality.rs#L358), [`ExecutionQualitySnapshot::decision_slippage_bps`](src/market/market_quality.rs#L363), [`ExecutionQualitySnapshot::adverse_selection_bps`](src/market/market_quality.rs#L368)<br>[`ExecutionQualitySnapshot::trade_through`](src/market/market_quality.rs#L373), [`ExecutionQualitySnapshot::fill_quality_score_bps`](src/market/market_quality.rs#L378) |
| [`ExecutionQualityAnalyzer`](src/market/market_quality.rs#L385) | Execution-quality/TCA analyzer. | [`ExecutionQualityAnalyzer::evaluate`](src/market/market_quality.rs#L389) |

### Liquidity and order flow

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`LiquidityDepthAnalyzer`](src/liquidity/depth.rs#L15) | Borrowed depth analyzer. | [`LiquidityDepthAnalyzer::new`](src/liquidity/depth.rs#L21), [`LiquidityDepthAnalyzer::levels`](src/liquidity/depth.rs#L26), [`LiquidityDepthAnalyzer::analyze`](src/liquidity/depth.rs#L37) |
| [`LiquidityDepthSnapshot`](src/liquidity/liquidity.rs#L16) | Liquidity/depth snapshot over borrowed book levels. | [`LiquidityDepthSnapshot::levels_used`](src/liquidity/liquidity.rs#L35), [`LiquidityDepthSnapshot::top_bid_qty`](src/liquidity/liquidity.rs#L40), [`LiquidityDepthSnapshot::top_ask_qty`](src/liquidity/liquidity.rs#L45), [`LiquidityDepthSnapshot::bid_depth`](src/liquidity/liquidity.rs#L50)<br>[`LiquidityDepthSnapshot::ask_depth`](src/liquidity/liquidity.rs#L55), [`LiquidityDepthSnapshot::proportional_imbalance_bps`](src/liquidity/liquidity.rs#L60), [`LiquidityDepthSnapshot::depth_slope_bps`](src/liquidity/liquidity.rs#L65), [`LiquidityDepthSnapshot::depth_convexity_bps`](src/liquidity/liquidity.rs#L70)<br>[`LiquidityDepthSnapshot::book_pressure_bps`](src/liquidity/liquidity.rs#L75), [`LiquidityDepthSnapshot::sweepable_buy_qty`](src/liquidity/liquidity.rs#L81), [`LiquidityDepthSnapshot::sweepable_sell_qty`](src/liquidity/liquidity.rs#L87), [`LiquidityDepthSnapshot::buy_sweepability_bps`](src/liquidity/liquidity.rs#L92)<br>[`LiquidityDepthSnapshot::sell_sweepability_bps`](src/liquidity/liquidity.rs#L97), [`LiquidityDepthSnapshot::sweepability_score_bps`](src/liquidity/liquidity.rs#L102) |
| [`LiquidityFlowEvent`](src/liquidity/liquidity.rs#L109) | Liquidity-flow event over a book observation interval. | [`LiquidityFlowEvent::new`](src/liquidity/liquidity.rs#L124), [`LiquidityFlowEvent::side`](src/liquidity/liquidity.rs#L152), [`LiquidityFlowEvent::added_qty`](src/liquidity/liquidity.rs#L157), [`LiquidityFlowEvent::removed_qty`](src/liquidity/liquidity.rs#L162)<br>[`LiquidityFlowEvent::traded_qty`](src/liquidity/liquidity.rs#L167), [`LiquidityFlowEvent::ts_ns`](src/liquidity/liquidity.rs#L172) |
| [`LiquidityFlowConfig`](src/liquidity/liquidity.rs#L179) | Liquidity-flow tracker configuration. | [`LiquidityFlowConfig::new`](src/liquidity/liquidity.rs#L197), [`LiquidityFlowConfig::window_ns`](src/liquidity/liquidity.rs#L213), [`LiquidityFlowConfig::drought_replenishment_bps`](src/liquidity/liquidity.rs#L218), [`LiquidityFlowConfig::drought_min_depletion_qty`](src/liquidity/liquidity.rs#L223)<br><strong>Default implementation:</strong> [`LiquidityFlowConfig::default`](src/liquidity/liquidity.rs#L229) |
| [`LiquidityFlowSnapshot`](src/liquidity/liquidity.rs#L240) | Liquidity-flow snapshot over accumulated book events. | [`LiquidityFlowSnapshot::events`](src/liquidity/liquidity.rs#L257), [`LiquidityFlowSnapshot::elapsed_ns`](src/liquidity/liquidity.rs#L262), [`LiquidityFlowSnapshot::bid_added_qty`](src/liquidity/liquidity.rs#L267), [`LiquidityFlowSnapshot::ask_added_qty`](src/liquidity/liquidity.rs#L272)<br>[`LiquidityFlowSnapshot::bid_depleted_qty`](src/liquidity/liquidity.rs#L277), [`LiquidityFlowSnapshot::ask_depleted_qty`](src/liquidity/liquidity.rs#L282), [`LiquidityFlowSnapshot::bid_traded_qty`](src/liquidity/liquidity.rs#L287), [`LiquidityFlowSnapshot::ask_traded_qty`](src/liquidity/liquidity.rs#L292)<br>[`LiquidityFlowSnapshot::order_flow_imbalance_bps`](src/liquidity/liquidity.rs#L297), [`LiquidityFlowSnapshot::replenishment_rate_per_sec`](src/liquidity/liquidity.rs#L302), [`LiquidityFlowSnapshot::depletion_rate_per_sec`](src/liquidity/liquidity.rs#L307), [`LiquidityFlowSnapshot::liquidity_drought`](src/liquidity/liquidity.rs#L312) |
| [`LiquidityFlowTracker`](src/liquidity/liquidity.rs#L319) | Allocation-free liquidity-flow tracker. | [`LiquidityFlowTracker::new`](src/liquidity/liquidity.rs#L334), [`LiquidityFlowTracker::config`](src/liquidity/liquidity.rs#L350), [`LiquidityFlowTracker::on_event`](src/liquidity/liquidity.rs#L355), [`LiquidityFlowTracker::snapshot`](src/liquidity/liquidity.rs#L376)<br>[`LiquidityFlowTracker::reset`](src/liquidity/liquidity.rs#L422)<br><strong>Default implementation:</strong> [`LiquidityFlowTracker::default`](src/liquidity/liquidity.rs#L445) |

### Market impact and child-order attribution

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`ImpactSample`](src/liquidity/impact.rs#L16) | Market-impact sample over a measurement interval. | [`ImpactSample::new`](src/liquidity/impact.rs#L33), [`ImpactSample::start_midpoint`](src/liquidity/impact.rs#L51), [`ImpactSample::end_midpoint`](src/liquidity/impact.rs#L56), [`ImpactSample::signed_qty`](src/liquidity/impact.rs#L61)<br>[`ImpactSample::notional`](src/liquidity/impact.rs#L66), [`ImpactSample::signed_price_change`](src/liquidity/impact.rs#L71) |
| [`ImpactSnapshot`](src/liquidity/impact.rs#L82) | Cumulative market-impact snapshot. | [`ImpactSnapshot::samples`](src/liquidity/impact.rs#L93), [`ImpactSnapshot::signed_volume`](src/liquidity/impact.rs#L98), [`ImpactSnapshot::absolute_volume`](src/liquidity/impact.rs#L103), [`ImpactSnapshot::signed_price_change`](src/liquidity/impact.rs#L108)<br>[`ImpactSnapshot::kyle_lambda_ppm`](src/liquidity/impact.rs#L114), [`ImpactSnapshot::amihud_illiquidity_ppm`](src/liquidity/impact.rs#L119) |
| [`ImpactTracker`](src/liquidity/impact.rs#L126) | Allocation-free cumulative impact tracker. | [`ImpactTracker::new`](src/liquidity/impact.rs#L137), [`ImpactTracker::on_sample`](src/liquidity/impact.rs#L149), [`ImpactTracker::snapshot`](src/liquidity/impact.rs#L167)<br><strong>Default implementation:</strong> [`ImpactTracker::default`](src/liquidity/impact.rs#L193) |
| [`ImpactCalibration`](src/liquidity/impact.rs#L200) | Calibrated market-impact parameters for pre-trade estimates. | [`ImpactCalibration::new`](src/liquidity/impact.rs#L220), [`ImpactCalibration::daily_volume`](src/liquidity/impact.rs#L242), [`ImpactCalibration::volatility_bps`](src/liquidity/impact.rs#L247), [`ImpactCalibration::square_root_coefficient_bps`](src/liquidity/impact.rs#L252)<br>[`ImpactCalibration::temporary_impact_coefficient_bps`](src/liquidity/impact.rs#L257), [`ImpactCalibration::permanent_impact_coefficient_bps`](src/liquidity/impact.rs#L262), [`ImpactCalibration::decay_half_life_ns`](src/liquidity/impact.rs#L267) |
| [`ExpectedImpactInput`](src/liquidity/impact.rs#L274) | Pre-trade impact estimate input. | [`ExpectedImpactInput::new`](src/liquidity/impact.rs#L290), [`ExpectedImpactInput::side`](src/liquidity/impact.rs#L316), [`ExpectedImpactInput::order_qty`](src/liquidity/impact.rs#L321), [`ExpectedImpactInput::expected_interval_volume`](src/liquidity/impact.rs#L326)<br>[`ExpectedImpactInput::arrival_midpoint`](src/liquidity/impact.rs#L331), [`ExpectedImpactInput::horizon_ns`](src/liquidity/impact.rs#L336), [`ExpectedImpactInput::calibration`](src/liquidity/impact.rs#L341) |
| [`ExpectedImpactSnapshot`](src/liquidity/impact.rs#L348) | Pre-trade market-impact estimate. | [`ExpectedImpactSnapshot::participation_bps`](src/liquidity/impact.rs#L362), [`ExpectedImpactSnapshot::daily_participation_bps`](src/liquidity/impact.rs#L367), [`ExpectedImpactSnapshot::square_root_impact_bps`](src/liquidity/impact.rs#L372), [`ExpectedImpactSnapshot::temporary_impact_bps`](src/liquidity/impact.rs#L377)<br>[`ExpectedImpactSnapshot::permanent_impact_bps`](src/liquidity/impact.rs#L382), [`ExpectedImpactSnapshot::instantaneous_impact_bps`](src/liquidity/impact.rs#L387), [`ExpectedImpactSnapshot::decay_remaining_bps`](src/liquidity/impact.rs#L392), [`ExpectedImpactSnapshot::expected_total_impact_bps`](src/liquidity/impact.rs#L397)<br>[`ExpectedImpactSnapshot::expected_signed_price_move`](src/liquidity/impact.rs#L402) |
| [`ExpectedImpactEstimator`](src/liquidity/impact.rs#L409) | Deterministic pre-trade market-impact estimator. | [`ExpectedImpactEstimator::estimate`](src/liquidity/impact.rs#L413) |
| [`ChildOrderImpactContext`](src/liquidity/impact.rs#L466) | Child-order impact attribution context. | [`ChildOrderImpactContext::new`](src/liquidity/impact.rs#L483), [`ChildOrderImpactContext::side`](src/liquidity/impact.rs#L514), [`ChildOrderImpactContext::parent_qty`](src/liquidity/impact.rs#L519), [`ChildOrderImpactContext::child_qty`](src/liquidity/impact.rs#L524)<br>[`ChildOrderImpactContext::arrival_midpoint`](src/liquidity/impact.rs#L529), [`ChildOrderImpactContext::child_fill_price`](src/liquidity/impact.rs#L534), [`ChildOrderImpactContext::post_child_midpoint`](src/liquidity/impact.rs#L539), [`ChildOrderImpactContext::final_midpoint`](src/liquidity/impact.rs#L544) |
| [`ChildOrderImpactSnapshot`](src/liquidity/impact.rs#L551) | Child-order impact attribution snapshot. | [`ChildOrderImpactSnapshot::child_participation_bps`](src/liquidity/impact.rs#L563), [`ChildOrderImpactSnapshot::child_slippage_bps`](src/liquidity/impact.rs#L568), [`ChildOrderImpactSnapshot::instantaneous_impact_bps`](src/liquidity/impact.rs#L573), [`ChildOrderImpactSnapshot::permanent_impact_bps`](src/liquidity/impact.rs#L578)<br>[`ChildOrderImpactSnapshot::temporary_impact_bps`](src/liquidity/impact.rs#L583), [`ChildOrderImpactSnapshot::impact_decay_bps`](src/liquidity/impact.rs#L588), [`ChildOrderImpactSnapshot::attributed_impact_bps`](src/liquidity/impact.rs#L593) |
| [`ChildOrderImpactAnalyzer`](src/liquidity/impact.rs#L600) | Deterministic child-order impact attribution analyzer. | [`ChildOrderImpactAnalyzer::evaluate`](src/liquidity/impact.rs#L604) |

### Toxicity and post-trade outcomes

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`VpinSnapshot`](src/market/toxicity.rs#L16) | VPIN-style toxicity snapshot. | [`VpinSnapshot::bucket_count`](src/market/toxicity.rs#L25), [`VpinSnapshot::current_bucket_volume`](src/market/toxicity.rs#L30), [`VpinSnapshot::vpin_bps`](src/market/toxicity.rs#L35), [`VpinSnapshot::toxicity_bps`](src/market/toxicity.rs#L40) |
| [`VpinTracker<const N: usize = 32>`](src/market/toxicity.rs#L47) | Fixed-capacity VPIN-style bucket tracker. | [`VpinTracker::new`](src/market/toxicity.rs#L63), [`VpinTracker::on_trade`](src/market/toxicity.rs#L78), [`VpinTracker::snapshot`](src/market/toxicity.rs#L93), [`VpinTracker::bucket_volume`](src/market/toxicity.rs#L119)<br>[`VpinTracker::current_bucket_volume`](src/market/toxicity.rs#L124) |
| [`ToxicityConfig`](src/market/toxicity.rs#L140) | Toxicity/adverse-selection thresholds. | [`ToxicityConfig::new`](src/market/toxicity.rs#L154), [`ToxicityConfig::markout_threshold_bps`](src/market/toxicity.rs#L180), [`ToxicityConfig::quote_fade_threshold_bps`](src/market/toxicity.rs#L185), [`ToxicityConfig::vpin_threshold_bps`](src/market/toxicity.rs#L190)<br>[`ToxicityConfig::intensity_threshold_bps`](src/market/toxicity.rs#L195)<br><strong>Default implementation:</strong> [`ToxicityConfig::default`](src/market/toxicity.rs#L201) |
| [`ToxicityInput`](src/market/toxicity.rs#L213) | Toxicity/adverse-selection observation. | [`ToxicityInput::new`](src/market/toxicity.rs#L233), [`ToxicityInput::trade`](src/market/toxicity.rs#L266), [`ToxicityInput::future_midpoint`](src/market/toxicity.rs#L271), [`ToxicityInput::pre_bid_qty`](src/market/toxicity.rs#L276)<br>[`ToxicityInput::pre_ask_qty`](src/market/toxicity.rs#L281), [`ToxicityInput::post_bid_qty`](src/market/toxicity.rs#L286), [`ToxicityInput::post_ask_qty`](src/market/toxicity.rs#L291), [`ToxicityInput::vpin_bps`](src/market/toxicity.rs#L296)<br>[`ToxicityInput::trade_intensity_bps`](src/market/toxicity.rs#L301) |
| [`ToxicitySnapshot`](src/market/toxicity.rs#L308) | Toxicity/adverse-selection risk snapshot. | [`ToxicitySnapshot::post_trade_markout_bps`](src/market/toxicity.rs#L319), [`ToxicitySnapshot::adverse_selection_score_bps`](src/market/toxicity.rs#L324), [`ToxicitySnapshot::quote_fade_bps`](src/market/toxicity.rs#L329), [`ToxicitySnapshot::informed_flow_proxy_bps`](src/market/toxicity.rs#L334)<br>[`ToxicitySnapshot::toxic_flow_burst`](src/market/toxicity.rs#L339), [`ToxicitySnapshot::toxicity_score_bps`](src/market/toxicity.rs#L344) |
| [`ToxicityAnalyzer`](src/market/toxicity.rs#L351) | Deterministic toxicity/adverse-selection analyzer. | [`ToxicityAnalyzer::new`](src/market/toxicity.rs#L357), [`ToxicityAnalyzer::config`](src/market/toxicity.rs#L362), [`ToxicityAnalyzer::evaluate`](src/market/toxicity.rs#L367)<br><strong>Default implementation:</strong> [`ToxicityAnalyzer::default`](src/market/toxicity.rs#L416) |

### Volatility and noise

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`VolatilitySnapshot`](src/market/volatility.rs#L17) | Rolling volatility/noise snapshot. | [`VolatilitySnapshot::samples`](src/market/volatility.rs#L29), [`VolatilitySnapshot::last_price`](src/market/volatility.rs#L34), [`VolatilitySnapshot::realized_vol_bps`](src/market/volatility.rs#L39), [`VolatilitySnapshot::mean_abs_return_bps`](src/market/volatility.rs#L44)<br>[`VolatilitySnapshot::bipower_vol_bps`](src/market/volatility.rs#L49), [`VolatilitySnapshot::jump_variation_bps`](src/market/volatility.rs#L54), [`VolatilitySnapshot::noise_ratio_bps`](src/market/volatility.rs#L59) |
| [`VolatilityTracker<const N: usize = 64>`](src/market/volatility.rs#L66) | Fixed-window volatility tracker. | [`VolatilityTracker::new`](src/market/volatility.rs#L79), [`VolatilityTracker::on_price`](src/market/volatility.rs#L96), [`VolatilityTracker::snapshot`](src/market/volatility.rs#L115) |
| [`OhlcVolatilityInput`](src/market/volatility.rs#L188) | OHLC volatility estimator input. | [`OhlcVolatilityInput::new`](src/market/volatility.rs#L203), [`OhlcVolatilityInput::open`](src/market/volatility.rs#L237), [`OhlcVolatilityInput::high`](src/market/volatility.rs#L242), [`OhlcVolatilityInput::low`](src/market/volatility.rs#L247)<br>[`OhlcVolatilityInput::close`](src/market/volatility.rs#L252), [`OhlcVolatilityInput::previous_close`](src/market/volatility.rs#L257) |
| [`OhlcVolatilitySnapshot`](src/market/volatility.rs#L264) | OHLC volatility estimator snapshot. | [`OhlcVolatilitySnapshot::close_to_close_vol_bps`](src/market/volatility.rs#L274), [`OhlcVolatilitySnapshot::parkinson_vol_bps`](src/market/volatility.rs#L279), [`OhlcVolatilitySnapshot::garman_klass_vol_bps`](src/market/volatility.rs#L284), [`OhlcVolatilitySnapshot::rogers_satchell_vol_bps`](src/market/volatility.rs#L289)<br>[`OhlcVolatilitySnapshot::jump_gap_bps`](src/market/volatility.rs#L294) |
| [`OhlcVolatilityEstimator`](src/market/volatility.rs#L301) | Deterministic OHLC volatility estimator. | [`OhlcVolatilityEstimator::estimate`](src/market/volatility.rs#L305) |
| [`VolatilitySignatureSnapshot`](src/market/volatility.rs#L344) | Volatility signature point over borrowed returns. | [`VolatilitySignatureSnapshot::sampling_interval_ns`](src/market/volatility.rs#L353), [`VolatilitySignatureSnapshot::samples`](src/market/volatility.rs#L358), [`VolatilitySignatureSnapshot::realized_vol_bps`](src/market/volatility.rs#L363), [`VolatilitySignatureSnapshot::noise_ratio_bps`](src/market/volatility.rs#L368) |
| [`VolatilitySignatureEstimator`](src/market/volatility.rs#L375) | Borrowed volatility signature estimator. | [`VolatilitySignatureEstimator::estimate`](src/market/volatility.rs#L384) |
| [`VolatilitySeasonalitySnapshot`](src/market/volatility.rs#L403) | Intraday volatility seasonality bucket snapshot. | [`VolatilitySeasonalitySnapshot::bucket`](src/market/volatility.rs#L413), [`VolatilitySeasonalitySnapshot::samples`](src/market/volatility.rs#L418), [`VolatilitySeasonalitySnapshot::realized_vol_bps`](src/market/volatility.rs#L423), [`VolatilitySeasonalitySnapshot::mean_abs_return_bps`](src/market/volatility.rs#L428)<br>[`VolatilitySeasonalitySnapshot::jump_count`](src/market/volatility.rs#L433) |
| [`VolatilitySeasonalityTracker<const N: usize = 96>`](src/market/volatility.rs#L440) | Fixed-bucket intraday volatility seasonality tracker. | [`VolatilitySeasonalityTracker::new`](src/market/volatility.rs#L454), [`VolatilitySeasonalityTracker::on_return`](src/market/volatility.rs#L472), [`VolatilitySeasonalityTracker::snapshot`](src/market/volatility.rs#L492), [`VolatilitySeasonalityTracker::reset`](src/market/volatility.rs#L517) |

### Market regime classification

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`RegimeKind`](src/context/regime.rs#L18) | Market regime classification. | [`RegimeKind::Quiet`](src/context/regime.rs#L20) — Quiet conditions., [`RegimeKind::Normal`](src/context/regime.rs#L22) — Normal conditions., [`RegimeKind::Volatile`](src/context/regime.rs#L24) — Volatility is elevated.<br>[`RegimeKind::Toxic`](src/context/regime.rs#L26) — Toxic flow or adverse-selection risk is elevated., [`RegimeKind::Illiquid`](src/context/regime.rs#L28) — Spread/imbalance suggests illiquidity. |
| [`RegimeInput`](src/context/regime.rs#L33) | Regime classifier input. | [`RegimeInput::new`](src/context/regime.rs#L42), [`RegimeInput::spread_bps`](src/context/regime.rs#L57), [`RegimeInput::volatility_bps`](src/context/regime.rs#L62), [`RegimeInput::toxicity_bps`](src/context/regime.rs#L67)<br>[`RegimeInput::imbalance_abs_bps`](src/context/regime.rs#L72) |
| [`RegimeSnapshot`](src/context/regime.rs#L79) | Regime snapshot. | [`RegimeSnapshot::kind`](src/context/regime.rs#L86), [`RegimeSnapshot::stress_bps`](src/context/regime.rs#L91) |
| [`RegimeClassifier`](src/context/regime.rs#L98) | Threshold-based market regime classifier. | [`RegimeClassifier::new`](src/context/regime.rs#L108), [`RegimeClassifier::classify`](src/context/regime.rs#L125)<br><strong>Default implementation:</strong> [`RegimeClassifier::default`](src/context/regime.rs#L153) |
| [`TrendRegimeKind`](src/context/regime.rs#L162) | Trend/range/chop regime label. | [`TrendRegimeKind::Trend`](src/context/regime.rs#L164) — Directional trend conditions., [`TrendRegimeKind::Range`](src/context/regime.rs#L166) — Range-bound conditions., [`TrendRegimeKind::Chop`](src/context/regime.rs#L168) — Choppy, reversal-prone conditions. |
| [`LiquidityRegimeKind`](src/context/regime.rs#L175) | Liquidity regime label. | [`LiquidityRegimeKind::Deep`](src/context/regime.rs#L177) — Deep displayed liquidity., [`LiquidityRegimeKind::Normal`](src/context/regime.rs#L179) — Normal displayed liquidity., [`LiquidityRegimeKind::Thin`](src/context/regime.rs#L181) — Thin displayed liquidity.<br>[`LiquidityRegimeKind::Hidden`](src/context/regime.rs#L183) — Hidden-liquidity proxy is elevated. |
| [`SpreadRegimeKind`](src/context/regime.rs#L190) | Spread regime label. | [`SpreadRegimeKind::Tight`](src/context/regime.rs#L192) — Tight spread conditions., [`SpreadRegimeKind::Normal`](src/context/regime.rs#L194) — Normal spread conditions., [`SpreadRegimeKind::Wide`](src/context/regime.rs#L196) — Wide spread conditions. |
| [`SessionRegimeKind`](src/context/regime.rs#L203) | Session phase regime label. | [`SessionRegimeKind::Continuous`](src/context/regime.rs#L205) — Continuous trading phase., [`SessionRegimeKind::Auction`](src/context/regime.rs#L207) — Auction or uncrossing phase., [`SessionRegimeKind::Open`](src/context/regime.rs#L209) — Opening window.<br>[`SessionRegimeKind::Close`](src/context/regime.rs#L211) — Closing window., [`SessionRegimeKind::NewsShock`](src/context/regime.rs#L213) — News-shock or event-risk window. |
| [`CompositeRegimeConfig`](src/context/regime.rs#L218) | Composite regime classifier configuration. | [`CompositeRegimeConfig::new`](src/context/regime.rs#L240), [`CompositeRegimeConfig::trend_threshold_bps`](src/context/regime.rs#L279), [`CompositeRegimeConfig::chop_threshold_bps`](src/context/regime.rs#L284), [`CompositeRegimeConfig::wide_spread_bps`](src/context/regime.rs#L289)<br>[`CompositeRegimeConfig::tight_spread_bps`](src/context/regime.rs#L294), [`CompositeRegimeConfig::volatile_threshold_bps`](src/context/regime.rs#L299), [`CompositeRegimeConfig::thin_depth`](src/context/regime.rs#L304), [`CompositeRegimeConfig::deep_depth`](src/context/regime.rs#L309)<br>[`CompositeRegimeConfig::open_window_ns`](src/context/regime.rs#L314), [`CompositeRegimeConfig::close_window_ns`](src/context/regime.rs#L319), [`CompositeRegimeConfig::news_shock_threshold_bps`](src/context/regime.rs#L324), [`CompositeRegimeConfig::hidden_liquidity_threshold_bps`](src/context/regime.rs#L329)<br><strong>Default implementation:</strong> [`CompositeRegimeConfig::default`](src/context/regime.rs#L335) |
| [`CompositeRegimeInput`](src/context/regime.rs#L354) | Composite regime classifier input. | [`CompositeRegimeInput::new`](src/context/regime.rs#L375), [`CompositeRegimeInput::trend_strength_bps`](src/context/regime.rs#L410), [`CompositeRegimeInput::chop_score_bps`](src/context/regime.rs#L415), [`CompositeRegimeInput::spread_bps`](src/context/regime.rs#L420)<br>[`CompositeRegimeInput::volatility_bps`](src/context/regime.rs#L425), [`CompositeRegimeInput::displayed_depth`](src/context/regime.rs#L430), [`CompositeRegimeInput::elapsed_since_open_ns`](src/context/regime.rs#L435), [`CompositeRegimeInput::remaining_to_close_ns`](src/context/regime.rs#L440)<br>[`CompositeRegimeInput::auction`](src/context/regime.rs#L445), [`CompositeRegimeInput::news_intensity_bps`](src/context/regime.rs#L450), [`CompositeRegimeInput::hidden_liquidity_proxy_bps`](src/context/regime.rs#L455) |
| [`CompositeRegimeSnapshot`](src/context/regime.rs#L462) | Composite regime snapshot. | [`CompositeRegimeSnapshot::trend`](src/context/regime.rs#L474), [`CompositeRegimeSnapshot::liquidity`](src/context/regime.rs#L479), [`CompositeRegimeSnapshot::spread`](src/context/regime.rs#L484), [`CompositeRegimeSnapshot::session`](src/context/regime.rs#L489)<br>[`CompositeRegimeSnapshot::volatile`](src/context/regime.rs#L494), [`CompositeRegimeSnapshot::hidden_liquidity_proxy_bps`](src/context/regime.rs#L499), [`CompositeRegimeSnapshot::transition_confidence_bps`](src/context/regime.rs#L504) |
| [`CompositeRegimeClassifier`](src/context/regime.rs#L511) | Deterministic composite regime classifier. | [`CompositeRegimeClassifier::new`](src/context/regime.rs#L517), [`CompositeRegimeClassifier::config`](src/context/regime.rs#L522), [`CompositeRegimeClassifier::classify`](src/context/regime.rs#L527)<br><strong>Default implementation:</strong> [`CompositeRegimeClassifier::default`](src/context/regime.rs#L578) |

### Feature schemas and vectors

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`FeatureId`](src/contracts/features.rs#L16) | Stable feature identifier. | [`FeatureId::new`](src/contracts/features.rs#L26), [`FeatureId::raw`](src/contracts/features.rs#L34) |
| [`FeatureUnit`](src/contracts/features.rs#L43) | Feature value unit. | [`FeatureUnit::Raw`](src/contracts/features.rs#L45) — Unitless raw value., [`FeatureUnit::Price`](src/contracts/features.rs#L47) — Integer-normalized price units., [`FeatureUnit::Quantity`](src/contracts/features.rs#L49) — Quantity units.<br>[`FeatureUnit::BasisPoints`](src/contracts/features.rs#L51) — Basis points., [`FeatureUnit::PartsPerMillion`](src/contracts/features.rs#L53) — Parts per million., [`FeatureUnit::Boolean`](src/contracts/features.rs#L55) — Boolean encoded as zero or one.<br>[`FeatureUnit::Nanoseconds`](src/contracts/features.rs#L57) — Nanoseconds., [`FeatureUnit::ScoreBasisPoints`](src/contracts/features.rs#L59) — Score in basis points, usually 0..=10,000. |
| [`FeatureQuality`](src/contracts/features.rs#L81) | Per-feature extraction quality. | [`FeatureQuality::Good`](src/contracts/features.rs#L83) — Feature value is present and usable., [`FeatureQuality::Missing`](src/contracts/features.rs#L85) — Feature value is missing., [`FeatureQuality::Stale`](src/contracts/features.rs#L87) — Feature was extracted from stale input.<br>[`FeatureQuality::Degraded`](src/contracts/features.rs#L89) — Feature was extracted from degraded input., [`FeatureQuality::Invalid`](src/contracts/features.rs#L91) — Feature value failed validation. |
| [`MissingValuePolicy`](src/contracts/features.rs#L97) | Missing-feature fill policy. | [`MissingValuePolicy::Zero`](src/contracts/features.rs#L99) — Fill missing integer feature values with zero., [`MissingValuePolicy::Sentinel`](src/contracts/features.rs#L101) — Fill missing values with an explicit sentinel., [`MissingValuePolicy::LastKnown`](src/contracts/features.rs#L103) — Reuse the last known value when the host maintains one.<br><strong>Methods:</strong> [`MissingValuePolicy::fill_value`](src/contracts/features.rs#L108) |
| [`FeatureDefinition`](src/contracts/features.rs#L126) | Feature definition inside a stable schema. | [`FeatureDefinition::new`](src/contracts/features.rs#L140), [`FeatureDefinition::id`](src/contracts/features.rs#L160), [`FeatureDefinition::name`](src/contracts/features.rs#L165), [`FeatureDefinition::unit`](src/contracts/features.rs#L170)<br>[`FeatureDefinition::scale`](src/contracts/features.rs#L175), [`FeatureDefinition::missing_policy`](src/contracts/features.rs#L180) |
| [`FeatureSchema<const N: usize>`](src/contracts/features.rs#L187) | Fixed-capacity feature schema. | [`FeatureSchema::new`](src/contracts/features.rs#L198), [`FeatureSchema::register`](src/contracts/features.rs#L214), [`FeatureSchema::len`](src/contracts/features.rs#L225), [`FeatureSchema::is_empty`](src/contracts/features.rs#L230)<br>[`FeatureSchema::definition`](src/contracts/features.rs#L235), [`FeatureSchema::contains_id`](src/contracts/features.rs#L244), [`FeatureSchema::index_of`](src/contracts/features.rs#L249), [`FeatureSchema::schema_hash`](src/contracts/features.rs#L261) |
| [`FeatureRegistry<const N: usize>`](src/contracts/features.rs#L273) | Fixed-capacity feature registry alias. | — |
| [`FeatureVector<const N: usize>`](src/contracts/features.rs#L277) | Completed fixed-capacity feature vector. | [`FeatureVector::values`](src/contracts/features.rs#L286), [`FeatureVector::qualities`](src/contracts/features.rs#L291), [`FeatureVector::len`](src/contracts/features.rs#L296), [`FeatureVector::is_empty`](src/contracts/features.rs#L301)<br>[`FeatureVector::schema_hash`](src/contracts/features.rs#L306), [`FeatureVector::value`](src/contracts/features.rs#L311), [`FeatureVector::quality`](src/contracts/features.rs#L316) |
| [`FeatureVectorWriter<const N: usize>`](src/contracts/features.rs#L323) | Reusable fixed-capacity feature-vector writer. | [`FeatureVectorWriter::new`](src/contracts/features.rs#L332), [`FeatureVectorWriter::reset`](src/contracts/features.rs#L344), [`FeatureVectorWriter::set`](src/contracts/features.rs#L361), [`FeatureVectorWriter::finish`](src/contracts/features.rs#L376) |
| [`FeatureExtractor<const N: usize>`](src/contracts/features.rs#L387) | Feature extractor contract. | [`FeatureExtractor::schema`](src/contracts/features.rs#L392), [`FeatureExtractor::extract`](src/contracts/features.rs#L400) |

### Liquidity resiliency

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`ResiliencySample`](src/liquidity/resiliency.rs#L16) | Liquidity resiliency sample. | [`ResiliencySample::new`](src/liquidity/resiliency.rs#L30), [`ResiliencySample::ts_ns`](src/liquidity/resiliency.rs#L48), [`ResiliencySample::spread_bps`](src/liquidity/resiliency.rs#L53), [`ResiliencySample::bid_depth`](src/liquidity/resiliency.rs#L58)<br>[`ResiliencySample::ask_depth`](src/liquidity/resiliency.rs#L63), [`ResiliencySample::total_depth`](src/liquidity/resiliency.rs#L68) |
| [`ResiliencyConfig`](src/liquidity/resiliency.rs#L75) | Liquidity resiliency thresholds. | [`ResiliencyConfig::new`](src/liquidity/resiliency.rs#L94), [`ResiliencyConfig::baseline_spread_bps`](src/liquidity/resiliency.rs#L116), [`ResiliencyConfig::baseline_depth`](src/liquidity/resiliency.rs#L121), [`ResiliencyConfig::shock_spread_bps`](src/liquidity/resiliency.rs#L126)<br>[`ResiliencyConfig::depth_floor_bps`](src/liquidity/resiliency.rs#L131), [`ResiliencyConfig::recovery_spread_bps`](src/liquidity/resiliency.rs#L136), [`ResiliencyConfig::recovery_depth_bps`](src/liquidity/resiliency.rs#L141) |
| [`ResiliencySnapshot`](src/liquidity/resiliency.rs#L156) | Liquidity resiliency snapshot. | [`ResiliencySnapshot::samples`](src/liquidity/resiliency.rs#L171), [`ResiliencySnapshot::shock_count`](src/liquidity/resiliency.rs#L176), [`ResiliencySnapshot::recovery_count`](src/liquidity/resiliency.rs#L181), [`ResiliencySnapshot::active_shock`](src/liquidity/resiliency.rs#L186)<br>[`ResiliencySnapshot::last_shock_ts_ns`](src/liquidity/resiliency.rs#L191), [`ResiliencySnapshot::last_recovery_ts_ns`](src/liquidity/resiliency.rs#L196), [`ResiliencySnapshot::last_recovery_time_ns`](src/liquidity/resiliency.rs#L201), [`ResiliencySnapshot::max_spread_bps`](src/liquidity/resiliency.rs#L206)<br>[`ResiliencySnapshot::min_depth`](src/liquidity/resiliency.rs#L211), [`ResiliencySnapshot::score_bps`](src/liquidity/resiliency.rs#L216) |
| [`ResiliencyTracker`](src/liquidity/resiliency.rs#L223) | Threshold-based liquidity resiliency tracker. | [`ResiliencyTracker::new`](src/liquidity/resiliency.rs#L239), [`ResiliencyTracker::config`](src/liquidity/resiliency.rs#L256), [`ResiliencyTracker::on_sample`](src/liquidity/resiliency.rs#L261), [`ResiliencyTracker::snapshot`](src/liquidity/resiliency.rs#L286)<br>[`ResiliencyTracker::reset`](src/liquidity/resiliency.rs#L306) |

### Queue position and fill decisions

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`QueueUpdateKind`](src/liquidity/queue.rs#L18) | Queue update kind. | [`QueueUpdateKind::Trade`](src/liquidity/queue.rs#L20) — Aggressive trade consumed displayed quantity at the order price., [`QueueUpdateKind::Cancel`](src/liquidity/queue.rs#L22) — Displayed quantity decreased without a known trade., [`QueueUpdateKind::Amend`](src/liquidity/queue.rs#L24) — Local order was amended and likely lost queue priority. |
| [`QueuePositionEstimate`](src/liquidity/queue.rs#L29) | Passive order queue estimate. | [`QueuePositionEstimate::new`](src/liquidity/queue.rs#L43), [`QueuePositionEstimate::qty_ahead`](src/liquidity/queue.rs#L61), [`QueuePositionEstimate::own_qty`](src/liquidity/queue.rs#L66), [`QueuePositionEstimate::total_queue_qty`](src/liquidity/queue.rs#L71)<br>[`QueuePositionEstimate::ts_ns`](src/liquidity/queue.rs#L76) |
| [`QueueFillConfig`](src/liquidity/queue.rs#L83) | Queue/fill probability configuration. | [`QueueFillConfig::new`](src/liquidity/queue.rs#L96), [`QueueFillConfig::cancel_ahead_bps`](src/liquidity/queue.rs#L112), [`QueueFillConfig::expected_depletion_per_sec`](src/liquidity/queue.rs#L117), [`QueueFillConfig::horizon_ns`](src/liquidity/queue.rs#L122) |
| [`QueueFillUpdate`](src/liquidity/queue.rs#L129) | Queue update at the local order price. | [`QueueFillUpdate::new`](src/liquidity/queue.rs#L143), [`QueueFillUpdate::kind`](src/liquidity/queue.rs#L161), [`QueueFillUpdate::qty`](src/liquidity/queue.rs#L166), [`QueueFillUpdate::total_queue_qty`](src/liquidity/queue.rs#L171)<br>[`QueueFillUpdate::ts_ns`](src/liquidity/queue.rs#L176) |
| [`QueueFillSnapshot`](src/liquidity/queue.rs#L183) | Passive fill probability snapshot. | [`QueueFillSnapshot::qty_ahead`](src/liquidity/queue.rs#L197), [`QueueFillSnapshot::own_qty_remaining`](src/liquidity/queue.rs#L202), [`QueueFillSnapshot::total_queue_qty`](src/liquidity/queue.rs#L207), [`QueueFillSnapshot::fill_probability_bps`](src/liquidity/queue.rs#L212)<br>[`QueueFillSnapshot::expected_time_to_fill_ns`](src/liquidity/queue.rs#L217), [`QueueFillSnapshot::queue_loss_after_amend`](src/liquidity/queue.rs#L222), [`QueueFillSnapshot::maker_taker_score_bps`](src/liquidity/queue.rs#L227), [`QueueFillSnapshot::top_level_survival_bps`](src/liquidity/queue.rs#L232)<br>[`QueueFillSnapshot::last_update_ts_ns`](src/liquidity/queue.rs#L237) |
| [`QueueFillTracker`](src/liquidity/queue.rs#L244) | Queue/fill probability tracker. | [`QueueFillTracker::new`](src/liquidity/queue.rs#L255), [`QueueFillTracker::config`](src/liquidity/queue.rs#L267), [`QueueFillTracker::on_update`](src/liquidity/queue.rs#L272), [`QueueFillTracker::snapshot`](src/liquidity/queue.rs#L284) |
| [`QueueDecisionConfig`](src/liquidity/queue.rs#L355) | Queue decision thresholds. | [`QueueDecisionConfig::new`](src/liquidity/queue.rs#L368), [`QueueDecisionConfig::min_fill_probability_bps`](src/liquidity/queue.rs#L387), [`QueueDecisionConfig::min_top_level_survival_bps`](src/liquidity/queue.rs#L392), [`QueueDecisionConfig::max_wait_ns`](src/liquidity/queue.rs#L397)<br><strong>Default implementation:</strong> [`QueueDecisionConfig::default`](src/liquidity/queue.rs#L403) |
| [`QueueDecisionInput`](src/liquidity/queue.rs#L414) | Queue decision economics and replacement context. | [`QueueDecisionInput::new`](src/liquidity/queue.rs#L434), [`QueueDecisionInput::snapshot`](src/liquidity/queue.rs#L462), [`QueueDecisionInput::spread_bps`](src/liquidity/queue.rs#L467), [`QueueDecisionInput::price_improvement_bps`](src/liquidity/queue.rs#L472)<br>[`QueueDecisionInput::maker_rebate_bps`](src/liquidity/queue.rs#L477), [`QueueDecisionInput::taker_fee_bps`](src/liquidity/queue.rs#L482), [`QueueDecisionInput::adverse_selection_bps`](src/liquidity/queue.rs#L487), [`QueueDecisionInput::urgency_bps`](src/liquidity/queue.rs#L492)<br>[`QueueDecisionInput::replace_price_improvement_bps`](src/liquidity/queue.rs#L497), [`QueueDecisionInput::replace_queue_loss_qty`](src/liquidity/queue.rs#L502) |
| [`QueueDecisionSnapshot`](src/liquidity/queue.rs#L509) | Queue decision snapshot. | [`QueueDecisionSnapshot::passive_edge_bps`](src/liquidity/queue.rs#L522), [`QueueDecisionSnapshot::aggressive_cost_bps`](src/liquidity/queue.rs#L527), [`QueueDecisionSnapshot::expected_wait_penalty_bps`](src/liquidity/queue.rs#L532), [`QueueDecisionSnapshot::queue_priority_loss_bps`](src/liquidity/queue.rs#L537)<br>[`QueueDecisionSnapshot::cancel_replace_cost_bps`](src/liquidity/queue.rs#L542), [`QueueDecisionSnapshot::maker_taker_decision_score_bps`](src/liquidity/queue.rs#L547), [`QueueDecisionSnapshot::prefer_passive`](src/liquidity/queue.rs#L552), [`QueueDecisionSnapshot::prefer_replace`](src/liquidity/queue.rs#L557) |
| [`QueueDecisionAnalyzer`](src/liquidity/queue.rs#L564) | Deterministic queue decision analyzer. | [`QueueDecisionAnalyzer::new`](src/liquidity/queue.rs#L570), [`QueueDecisionAnalyzer::config`](src/liquidity/queue.rs#L575), [`QueueDecisionAnalyzer::evaluate`](src/liquidity/queue.rs#L580)<br><strong>Default implementation:</strong> [`QueueDecisionAnalyzer::default`](src/liquidity/queue.rs#L628) |

### Pattern risk

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`PatternRiskLiquidity`](src/context/patterns.rs#L17) | Pattern-risk liquidity summary. | [`PatternRiskLiquidity::new`](src/context/patterns.rs#L28), [`PatternRiskLiquidity::executed_qty`](src/context/patterns.rs#L39), [`PatternRiskLiquidity::displayed_depth`](src/context/patterns.rs#L44) |
| [`PatternRiskInput`](src/context/patterns.rs#L51) | Pattern-risk input over a bounded observation window. | [`PatternRiskInput::new`](src/context/patterns.rs#L68), [`PatternRiskInput::quote_adds`](src/context/patterns.rs#L92), [`PatternRiskInput::quote_cancels`](src/context/patterns.rs#L97), [`PatternRiskInput::trades`](src/context/patterns.rs#L102)<br>[`PatternRiskInput::depth_imbalance_bps`](src/context/patterns.rs#L107), [`PatternRiskInput::price_move_bps`](src/context/patterns.rs#L112), [`PatternRiskInput::executed_qty`](src/context/patterns.rs#L117), [`PatternRiskInput::displayed_depth`](src/context/patterns.rs#L122)<br>[`PatternRiskInput::liquidity`](src/context/patterns.rs#L127), [`PatternRiskInput::window_ns`](src/context/patterns.rs#L132) |
| [`PatternRiskConfig`](src/context/patterns.rs#L139) | Pattern-risk classifier thresholds. | [`PatternRiskConfig::new`](src/context/patterns.rs#L154)<br><strong>Default implementation:</strong> [`PatternRiskConfig::default`](src/context/patterns.rs#L175) |
| [`PatternRiskSnapshot`](src/context/patterns.rs#L188) | Pattern-risk snapshot. | [`PatternRiskSnapshot::spoofing_layering_risk_bps`](src/context/patterns.rs#L199), [`PatternRiskSnapshot::quote_stuffing_risk_bps`](src/context/patterns.rs#L204), [`PatternRiskSnapshot::stop_run_risk_bps`](src/context/patterns.rs#L209), [`PatternRiskSnapshot::absorption_risk_bps`](src/context/patterns.rs#L214)<br>[`PatternRiskSnapshot::momentum_ignition_risk_bps`](src/context/patterns.rs#L219), [`PatternRiskSnapshot::overall_risk_bps`](src/context/patterns.rs#L224) |
| [`PatternRiskClassifier`](src/context/patterns.rs#L231) | Deterministic pattern-risk classifier. | [`PatternRiskClassifier::new`](src/context/patterns.rs#L237), [`PatternRiskClassifier::classify`](src/context/patterns.rs#L242)<br><strong>Default implementation:</strong> [`PatternRiskClassifier::default`](src/context/patterns.rs#L286) |
| [`PatternDetailConfig`](src/context/patterns.rs#L293) | Detailed pattern-risk configuration. | [`PatternDetailConfig::new`](src/context/patterns.rs#L307), [`PatternDetailConfig::iceberg_fill_multiple_bps`](src/context/patterns.rs#L325), [`PatternDetailConfig::stacked_imbalance_threshold_bps`](src/context/patterns.rs#L330), [`PatternDetailConfig::absorption_move_threshold_bps`](src/context/patterns.rs#L335)<br>[`PatternDetailConfig::failed_breakout_threshold_bps`](src/context/patterns.rs#L340)<br><strong>Default implementation:</strong> [`PatternDetailConfig::default`](src/context/patterns.rs#L346) |
| [`PatternDetailInput`](src/context/patterns.rs#L358) | Detailed pattern-risk input over a bounded observation window. | [`PatternDetailInput::new`](src/context/patterns.rs#L381), [`PatternDetailInput::repeated_fills_at_level`](src/context/patterns.rs#L417), [`PatternDetailInput::replenishments_at_level`](src/context/patterns.rs#L422), [`PatternDetailInput::executed_at_level_qty`](src/context/patterns.rs#L427)<br>[`PatternDetailInput::displayed_at_level_qty`](src/context/patterns.rs#L432), [`PatternDetailInput::stacked_imbalance_levels`](src/context/patterns.rs#L437), [`PatternDetailInput::stacked_imbalance_bps`](src/context/patterns.rs#L442), [`PatternDetailInput::absorbed_qty`](src/context/patterns.rs#L447)<br>[`PatternDetailInput::absorption_price_move_bps`](src/context/patterns.rs#L452), [`PatternDetailInput::breakout_move_bps`](src/context/patterns.rs#L457), [`PatternDetailInput::reversal_move_bps`](src/context/patterns.rs#L462), [`PatternDetailInput::signed_accumulation_qty`](src/context/patterns.rs#L467) |
| [`PatternDetailSnapshot`](src/context/patterns.rs#L474) | Detailed pattern-risk snapshot. | [`PatternDetailSnapshot::iceberg_risk_bps`](src/context/patterns.rs#L486), [`PatternDetailSnapshot::hidden_accumulation_bps`](src/context/patterns.rs#L491), [`PatternDetailSnapshot::hidden_distribution_bps`](src/context/patterns.rs#L496), [`PatternDetailSnapshot::stacked_imbalance_risk_bps`](src/context/patterns.rs#L501)<br>[`PatternDetailSnapshot::absorption_strength_bps`](src/context/patterns.rs#L506), [`PatternDetailSnapshot::failed_breakout_risk_bps`](src/context/patterns.rs#L511), [`PatternDetailSnapshot::overall_risk_bps`](src/context/patterns.rs#L516) |
| [`PatternDetailAnalyzer`](src/context/patterns.rs#L523) | Deterministic detailed pattern-risk analyzer. | [`PatternDetailAnalyzer::new`](src/context/patterns.rs#L529), [`PatternDetailAnalyzer::config`](src/context/patterns.rs#L534), [`PatternDetailAnalyzer::evaluate`](src/context/patterns.rs#L539)<br><strong>Default implementation:</strong> [`PatternDetailAnalyzer::default`](src/context/patterns.rs#L602) |

### Venue and route quality

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`VenueRouteEventKind`](src/context/route.rs#L18) | Venue route event kind. | [`VenueRouteEventKind::Sent`](src/context/route.rs#L20) — Child order was sent., [`VenueRouteEventKind::Fill`](src/context/route.rs#L22) — Child order received a fill., [`VenueRouteEventKind::Reject`](src/context/route.rs#L24) — Child order was rejected.<br>[`VenueRouteEventKind::Cancel`](src/context/route.rs#L26) — Child order was canceled. |
| [`VenueRouteEvent`](src/context/route.rs#L31) | Venue route analytics event. | [`VenueRouteEvent::new`](src/context/route.rs#L44), [`VenueRouteEvent::kind`](src/context/route.rs#L62), [`VenueRouteEvent::qty`](src/context/route.rs#L67), [`VenueRouteEvent::quote_to_fill_latency_ns`](src/context/route.rs#L72)<br>[`VenueRouteEvent::market_data_to_order_latency_ns`](src/context/route.rs#L77) |
| [`VenueRouteSnapshot`](src/context/route.rs#L84) | Venue route analytics snapshot. | [`VenueRouteSnapshot::sent`](src/context/route.rs#L103), [`VenueRouteSnapshot::fills`](src/context/route.rs#L108), [`VenueRouteSnapshot::rejects`](src/context/route.rs#L113), [`VenueRouteSnapshot::cancels`](src/context/route.rs#L118)<br>[`VenueRouteSnapshot::sent_qty`](src/context/route.rs#L123), [`VenueRouteSnapshot::filled_qty`](src/context/route.rs#L128), [`VenueRouteSnapshot::fill_rate_bps`](src/context/route.rs#L133), [`VenueRouteSnapshot::reject_rate_bps`](src/context/route.rs#L138)<br>[`VenueRouteSnapshot::cancel_rate_bps`](src/context/route.rs#L143), [`VenueRouteSnapshot::avg_quote_to_fill_latency_ns`](src/context/route.rs#L148), [`VenueRouteSnapshot::max_quote_to_fill_latency_ns`](src/context/route.rs#L153), [`VenueRouteSnapshot::avg_market_data_to_order_latency_ns`](src/context/route.rs#L158)<br>[`VenueRouteSnapshot::max_market_data_to_order_latency_ns`](src/context/route.rs#L163), [`VenueRouteSnapshot::route_health_bps`](src/context/route.rs#L168) |
| [`VenueRouteTracker`](src/context/route.rs#L175) | Venue route analytics tracker. | [`VenueRouteTracker::new`](src/context/route.rs#L192), [`VenueRouteTracker::on_event`](src/context/route.rs#L210), [`VenueRouteTracker::snapshot`](src/context/route.rs#L228), [`VenueRouteTracker::reset`](src/context/route.rs#L264)<br><strong>Default implementation:</strong> [`VenueRouteTracker::default`](src/context/route.rs#L292) |
| [`VenueRouteQualityConfig`](src/context/route.rs#L299) | Venue route quality thresholds. | [`VenueRouteQualityConfig::new`](src/context/route.rs#L316), [`VenueRouteQualityConfig::target_fill_rate_bps`](src/context/route.rs#L348), [`VenueRouteQualityConfig::max_reject_rate_bps`](src/context/route.rs#L353), [`VenueRouteQualityConfig::max_cancel_rate_bps`](src/context/route.rs#L358)<br>[`VenueRouteQualityConfig::max_quote_to_fill_latency_ns`](src/context/route.rs#L363), [`VenueRouteQualityConfig::max_market_data_to_order_latency_ns`](src/context/route.rs#L368), [`VenueRouteQualityConfig::degradation_threshold_bps`](src/context/route.rs#L373), [`VenueRouteQualityConfig::drift_threshold_bps`](src/context/route.rs#L378)<br><strong>Default implementation:</strong> [`VenueRouteQualityConfig::default`](src/context/route.rs#L384) |
| [`VenueRouteQualityInput`](src/context/route.rs#L399) | Venue route quality input. | [`VenueRouteQualityInput::new`](src/context/route.rs#L414), [`VenueRouteQualityInput::snapshot`](src/context/route.rs#L438), [`VenueRouteQualityInput::venue_liquidity_bps`](src/context/route.rs#L443), [`VenueRouteQualityInput::venue_toxicity_bps`](src/context/route.rs#L448)<br>[`VenueRouteQualityInput::venue_fill_quality_bps`](src/context/route.rs#L453), [`VenueRouteQualityInput::baseline_route_health_bps`](src/context/route.rs#L458) |
| [`VenueRouteQualitySnapshot`](src/context/route.rs#L465) | Venue route quality snapshot. | [`VenueRouteQualitySnapshot::venue_liquidity_score_bps`](src/context/route.rs#L478), [`VenueRouteQualitySnapshot::venue_toxicity_score_bps`](src/context/route.rs#L483), [`VenueRouteQualitySnapshot::venue_fill_quality_bps`](src/context/route.rs#L488), [`VenueRouteQualitySnapshot::latency_score_bps`](src/context/route.rs#L493)<br>[`VenueRouteQualitySnapshot::reliability_score_bps`](src/context/route.rs#L498), [`VenueRouteQualitySnapshot::route_quality_score_bps`](src/context/route.rs#L503), [`VenueRouteQualitySnapshot::route_drift_bps`](src/context/route.rs#L508), [`VenueRouteQualitySnapshot::route_degraded`](src/context/route.rs#L513) |
| [`VenueRouteQualityAnalyzer`](src/context/route.rs#L520) | Deterministic venue route quality analyzer. | [`VenueRouteQualityAnalyzer::new`](src/context/route.rs#L526), [`VenueRouteQualityAnalyzer::config`](src/context/route.rs#L531), [`VenueRouteQualityAnalyzer::evaluate`](src/context/route.rs#L536)<br><strong>Default implementation:</strong> [`VenueRouteQualityAnalyzer::default`](src/context/route.rs#L575) |

### Cross-asset relationships

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`CrossAssetSample`](src/context/cross_asset.rs#L16) | Cross-asset paired price sample. | [`CrossAssetSample::new`](src/context/cross_asset.rs#L29), [`CrossAssetSample::leader_price`](src/context/cross_asset.rs#L45), [`CrossAssetSample::follower_price`](src/context/cross_asset.rs#L50), [`CrossAssetSample::ts_ns`](src/context/cross_asset.rs#L55)<br>[`CrossAssetSample::spread`](src/context/cross_asset.rs#L60) |
| [`CrossAssetConfig`](src/context/cross_asset.rs#L67) | Cross-asset analytics configuration. | [`CrossAssetConfig::new`](src/context/cross_asset.rs#L80), [`CrossAssetConfig::divergence_threshold_bps`](src/context/cross_asset.rs#L96), [`CrossAssetConfig::basis_threshold_bps`](src/context/cross_asset.rs#L101), [`CrossAssetConfig::correlation_breakdown_bps`](src/context/cross_asset.rs#L106)<br><strong>Default implementation:</strong> [`CrossAssetConfig::default`](src/context/cross_asset.rs#L112) |
| [`CrossAssetSnapshot`](src/context/cross_asset.rs#L123) | Cross-asset analytics snapshot. | [`CrossAssetSnapshot::samples`](src/context/cross_asset.rs#L138), [`CrossAssetSnapshot::last_ts_ns`](src/context/cross_asset.rs#L143), [`CrossAssetSnapshot::correlation_bps`](src/context/cross_asset.rs#L148), [`CrossAssetSnapshot::beta_bps`](src/context/cross_asset.rs#L153)<br>[`CrossAssetSnapshot::pair_divergence_bps`](src/context/cross_asset.rs#L158), [`CrossAssetSnapshot::basis_pressure_bps`](src/context/cross_asset.rs#L163), [`CrossAssetSnapshot::pair_divergence`](src/context/cross_asset.rs#L168), [`CrossAssetSnapshot::basis_pressure`](src/context/cross_asset.rs#L173)<br>[`CrossAssetSnapshot::correlation_breakdown`](src/context/cross_asset.rs#L178), [`CrossAssetSnapshot::lead_lag_score_bps`](src/context/cross_asset.rs#L183) |
| [`CrossAssetTracker<const N: usize = 64>`](src/context/cross_asset.rs#L190) | Fixed-window cross-asset lead/lag tracker. | [`CrossAssetTracker::new`](src/context/cross_asset.rs#L207), [`CrossAssetTracker::config`](src/context/cross_asset.rs#L224), [`CrossAssetTracker::on_sample`](src/context/cross_asset.rs#L229), [`CrossAssetTracker::snapshot`](src/context/cross_asset.rs#L255)<br>[`CrossAssetTracker::reset`](src/context/cross_asset.rs#L277) |
| [`CrossAssetDiagnosticConfig`](src/context/cross_asset.rs#L346) | Cross-asset diagnostic thresholds. | [`CrossAssetDiagnosticConfig::new`](src/context/cross_asset.rs#L362), [`CrossAssetDiagnosticConfig::min_latency_adjusted_correlation_bps`](src/context/cross_asset.rs#L390), [`CrossAssetDiagnosticConfig::aggregate_divergence_threshold_bps`](src/context/cross_asset.rs#L395), [`CrossAssetDiagnosticConfig::cross_venue_divergence_threshold_bps`](src/context/cross_asset.rs#L400)<br>[`CrossAssetDiagnosticConfig::component_imbalance_threshold_bps`](src/context/cross_asset.rs#L405), [`CrossAssetDiagnosticConfig::max_sample_skew_ns`](src/context/cross_asset.rs#L410), [`CrossAssetDiagnosticConfig::min_sync_quality_bps`](src/context/cross_asset.rs#L415)<br><strong>Default implementation:</strong> [`CrossAssetDiagnosticConfig::default`](src/context/cross_asset.rs#L421) |
| [`CrossAssetDiagnosticInput`](src/context/cross_asset.rs#L435) | Cross-asset diagnostic input. | [`CrossAssetDiagnosticInput::new`](src/context/cross_asset.rs#L450), [`CrossAssetDiagnosticInput::snapshot`](src/context/cross_asset.rs#L470), [`CrossAssetDiagnosticInput::leader_event_ts_ns`](src/context/cross_asset.rs#L475), [`CrossAssetDiagnosticInput::follower_event_ts_ns`](src/context/cross_asset.rs#L480)<br>[`CrossAssetDiagnosticInput::cross_venue_divergence_bps`](src/context/cross_asset.rs#L485), [`CrossAssetDiagnosticInput::component_imbalance_bps`](src/context/cross_asset.rs#L490) |
| [`CrossAssetDiagnosticSnapshot`](src/context/cross_asset.rs#L497) | Cross-asset diagnostic snapshot. | [`CrossAssetDiagnosticSnapshot::sample_skew_ns`](src/context/cross_asset.rs#L511), [`CrossAssetDiagnosticSnapshot::synchronization_quality_bps`](src/context/cross_asset.rs#L516), [`CrossAssetDiagnosticSnapshot::latency_adjusted_correlation_bps`](src/context/cross_asset.rs#L521), [`CrossAssetDiagnosticSnapshot::cross_venue_divergence_bps`](src/context/cross_asset.rs#L526)<br>[`CrossAssetDiagnosticSnapshot::component_imbalance_bps`](src/context/cross_asset.rs#L531), [`CrossAssetDiagnosticSnapshot::aggregate_divergence_score_bps`](src/context/cross_asset.rs#L536), [`CrossAssetDiagnosticSnapshot::cross_venue_divergence`](src/context/cross_asset.rs#L541), [`CrossAssetDiagnosticSnapshot::component_imbalance`](src/context/cross_asset.rs#L546)<br>[`CrossAssetDiagnosticSnapshot::relationship_degraded`](src/context/cross_asset.rs#L551) |
| [`CrossAssetDiagnosticAnalyzer`](src/context/cross_asset.rs#L558) | Deterministic cross-asset diagnostic analyzer. | [`CrossAssetDiagnosticAnalyzer::new`](src/context/cross_asset.rs#L564), [`CrossAssetDiagnosticAnalyzer::config`](src/context/cross_asset.rs#L569), [`CrossAssetDiagnosticAnalyzer::evaluate`](src/context/cross_asset.rs#L574)<br><strong>Default implementation:</strong> [`CrossAssetDiagnosticAnalyzer::default`](src/context/cross_asset.rs#L611) |

### Options, futures, and derivatives

| Public item | What it represents | Variants, fields, methods, and associated constants |
| --- | --- | --- |
| [`OptionKind`](src/context/derivatives.rs#L18) | Option contract kind. | [`OptionKind::Call`](src/context/derivatives.rs#L20) — Call option., [`OptionKind::Put`](src/context/derivatives.rs#L22) — Put option. |
| [`OptionFlowSample`](src/context/derivatives.rs#L27) | Option flow sample. | [`OptionFlowSample::new`](src/context/derivatives.rs#L43), [`OptionFlowSample::kind`](src/context/derivatives.rs#L65), [`OptionFlowSample::volume`](src/context/derivatives.rs#L70), [`OptionFlowSample::open_interest`](src/context/derivatives.rs#L75)<br>[`OptionFlowSample::premium`](src/context/derivatives.rs#L80), [`OptionFlowSample::implied_vol_bps`](src/context/derivatives.rs#L85), [`OptionFlowSample::gamma_exposure`](src/context/derivatives.rs#L90) |
| [`OptionFlowSnapshot`](src/context/derivatives.rs#L97) | Option flow snapshot. | [`OptionFlowSnapshot::call_volume`](src/context/derivatives.rs#L115), [`OptionFlowSnapshot::put_volume`](src/context/derivatives.rs#L120), [`OptionFlowSnapshot::call_open_interest`](src/context/derivatives.rs#L125), [`OptionFlowSnapshot::put_open_interest`](src/context/derivatives.rs#L130)<br>[`OptionFlowSnapshot::call_premium`](src/context/derivatives.rs#L135), [`OptionFlowSnapshot::put_premium`](src/context/derivatives.rs#L140), [`OptionFlowSnapshot::put_call_volume_ratio_bps`](src/context/derivatives.rs#L145), [`OptionFlowSnapshot::put_call_open_interest_ratio_bps`](src/context/derivatives.rs#L150)<br>[`OptionFlowSnapshot::put_call_premium_ratio_bps`](src/context/derivatives.rs#L155), [`OptionFlowSnapshot::volume_open_interest_anomaly_bps`](src/context/derivatives.rs#L160), [`OptionFlowSnapshot::implied_vol_flow_bps`](src/context/derivatives.rs#L165), [`OptionFlowSnapshot::net_gamma_exposure`](src/context/derivatives.rs#L170)<br>[`OptionFlowSnapshot::put_call_pressure_bps`](src/context/derivatives.rs#L175) |
| [`OptionFlowTracker`](src/context/derivatives.rs#L182) | Cumulative option flow tracker. | [`OptionFlowTracker::new`](src/context/derivatives.rs#L196), [`OptionFlowTracker::on_sample`](src/context/derivatives.rs#L211), [`OptionFlowTracker::snapshot`](src/context/derivatives.rs#L238), [`OptionFlowTracker::reset`](src/context/derivatives.rs#L268)<br><strong>Default implementation:</strong> [`OptionFlowTracker::default`](src/context/derivatives.rs#L274) |
| [`FuturesBasisInput`](src/context/derivatives.rs#L281) | Futures basis input. | [`FuturesBasisInput::new`](src/context/derivatives.rs#L297), [`FuturesBasisInput::spot_price`](src/context/derivatives.rs#L324), [`FuturesBasisInput::futures_price`](src/context/derivatives.rs#L329), [`FuturesBasisInput::fair_value_price`](src/context/derivatives.rs#L334)<br>[`FuturesBasisInput::near_contract_price`](src/context/derivatives.rs#L339), [`FuturesBasisInput::far_contract_price`](src/context/derivatives.rs#L344), [`FuturesBasisInput::funding_rate_bps`](src/context/derivatives.rs#L349) |
| [`FuturesBasisSnapshot`](src/context/derivatives.rs#L356) | Futures basis snapshot. | [`FuturesBasisSnapshot::basis_bps`](src/context/derivatives.rs#L366), [`FuturesBasisSnapshot::fair_value_gap_bps`](src/context/derivatives.rs#L371), [`FuturesBasisSnapshot::calendar_spread_bps`](src/context/derivatives.rs#L376), [`FuturesBasisSnapshot::roll_pressure_bps`](src/context/derivatives.rs#L381)<br>[`FuturesBasisSnapshot::funding_basis_divergence_bps`](src/context/derivatives.rs#L386) |
| [`FuturesBasisAnalyzer`](src/context/derivatives.rs#L393) | Futures basis analyzer. | [`FuturesBasisAnalyzer::analyze`](src/context/derivatives.rs#L397) |
| [`DerivativesDiagnosticConfig`](src/context/derivatives.rs#L426) | Derivatives diagnostic thresholds. | [`DerivativesDiagnosticConfig::new`](src/context/derivatives.rs#L443), [`DerivativesDiagnosticConfig::skew_threshold_bps`](src/context/derivatives.rs#L467), [`DerivativesDiagnosticConfig::term_structure_threshold_bps`](src/context/derivatives.rs#L472), [`DerivativesDiagnosticConfig::iv_richness_threshold_bps`](src/context/derivatives.rs#L477)<br>[`DerivativesDiagnosticConfig::gamma_pressure_threshold_bps`](src/context/derivatives.rs#L482), [`DerivativesDiagnosticConfig::basis_stress_threshold_bps`](src/context/derivatives.rs#L487), [`DerivativesDiagnosticConfig::funding_stress_threshold_bps`](src/context/derivatives.rs#L492), [`DerivativesDiagnosticConfig::stress_threshold_bps`](src/context/derivatives.rs#L497)<br><strong>Default implementation:</strong> [`DerivativesDiagnosticConfig::default`](src/context/derivatives.rs#L503) |
| [`DerivativesVolatilitySurface`](src/context/derivatives.rs#L518) | Caller-supplied derivatives volatility surface summary. | [`DerivativesVolatilitySurface::new`](src/context/derivatives.rs#L534), [`DerivativesVolatilitySurface::atm_iv_bps`](src/context/derivatives.rs#L561), [`DerivativesVolatilitySurface::put_wing_iv_bps`](src/context/derivatives.rs#L566), [`DerivativesVolatilitySurface::call_wing_iv_bps`](src/context/derivatives.rs#L571)<br>[`DerivativesVolatilitySurface::front_expiry_iv_bps`](src/context/derivatives.rs#L576), [`DerivativesVolatilitySurface::back_expiry_iv_bps`](src/context/derivatives.rs#L581), [`DerivativesVolatilitySurface::realized_vol_bps`](src/context/derivatives.rs#L586) |
| [`DerivativesDiagnosticInput`](src/context/derivatives.rs#L593) | Derivatives diagnostic input. | [`DerivativesDiagnosticInput::new`](src/context/derivatives.rs#L601), [`DerivativesDiagnosticInput::option_snapshot`](src/context/derivatives.rs#L614), [`DerivativesDiagnosticInput::futures_snapshot`](src/context/derivatives.rs#L619), [`DerivativesDiagnosticInput::volatility_surface`](src/context/derivatives.rs#L624) |
| [`DerivativesDiagnosticSnapshot`](src/context/derivatives.rs#L631) | Derivatives diagnostic snapshot. | [`DerivativesDiagnosticSnapshot::skew_bps`](src/context/derivatives.rs#L650), [`DerivativesDiagnosticSnapshot::term_structure_bps`](src/context/derivatives.rs#L655), [`DerivativesDiagnosticSnapshot::iv_richness_bps`](src/context/derivatives.rs#L660), [`DerivativesDiagnosticSnapshot::gamma_pressure_bps`](src/context/derivatives.rs#L665)<br>[`DerivativesDiagnosticSnapshot::options_risk_score_bps`](src/context/derivatives.rs#L670), [`DerivativesDiagnosticSnapshot::futures_stress_score_bps`](src/context/derivatives.rs#L675), [`DerivativesDiagnosticSnapshot::derivatives_stress_score_bps`](src/context/derivatives.rs#L680), [`DerivativesDiagnosticSnapshot::skew_stress`](src/context/derivatives.rs#L685)<br>[`DerivativesDiagnosticSnapshot::term_structure_stress`](src/context/derivatives.rs#L690), [`DerivativesDiagnosticSnapshot::iv_richness_stress`](src/context/derivatives.rs#L695), [`DerivativesDiagnosticSnapshot::gamma_pressure_stress`](src/context/derivatives.rs#L700), [`DerivativesDiagnosticSnapshot::basis_stress`](src/context/derivatives.rs#L705)<br>[`DerivativesDiagnosticSnapshot::funding_basis_stress`](src/context/derivatives.rs#L710), [`DerivativesDiagnosticSnapshot::derivatives_stressed`](src/context/derivatives.rs#L715) |
| [`DerivativesDiagnosticAnalyzer`](src/context/derivatives.rs#L722) | Deterministic derivatives diagnostic analyzer. | [`DerivativesDiagnosticAnalyzer::new`](src/context/derivatives.rs#L728), [`DerivativesDiagnosticAnalyzer::config`](src/context/derivatives.rs#L733), [`DerivativesDiagnosticAnalyzer::evaluate`](src/context/derivatives.rs#L738)<br><strong>Default implementation:</strong> [`DerivativesDiagnosticAnalyzer::default`](src/context/derivatives.rs#L805) |

## Market Quality Example


```rust
use of_analytics::{MarketQualityTracker, QuoteContext, TradeContext};
use of_core::Side;

let mut tracker = MarketQualityTracker::new(1_000_000);
tracker.on_quote(QuoteContext::new(499_975, 500_025, 100, 120, 1_000)?);
let snapshot = tracker.evaluate_trade(
    TradeContext::new(500_050, 10, Side::Ask, 1_500)?,
    Some(500_075),
)?;

assert_eq!(snapshot.quoted_spread(), 50);
assert!(snapshot.effective_spread_bps() > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Execution Quality Example

```rust
use of_analytics::{ExecutionBenchmark, ExecutionQualityAnalyzer, TradeContext};
use of_core::Side;

let trade = TradeContext::new(101_000, 10, Side::Ask, 1)?;
let benchmark = ExecutionBenchmark::new(
    100_000,
    100_500,
    99_950,
    100_050,
    Some(100_750),
)?;
let snapshot = ExecutionQualityAnalyzer::evaluate(trade, benchmark);

assert!(snapshot.implementation_shortfall_bps() > 0);
assert!(snapshot.trade_through());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Liquidity Example

```rust
use of_analytics::{
    LiquidityDepthAnalyzer, LiquidityFlowConfig, LiquidityFlowEvent,
    LiquidityFlowTracker,
};
use of_core::BookLevel;
use of_core::Side;

let bids = [
    BookLevel { level: 0, price: 499_975, size: 100 },
    BookLevel { level: 1, price: 499_950, size: 80 },
    BookLevel { level: 2, price: 499_925, size: 70 },
];
let asks = [
    BookLevel { level: 0, price: 500_025, size: 120 },
    BookLevel { level: 1, price: 500_050, size: 90 },
    BookLevel { level: 2, price: 500_075, size: 60 },
];
let snapshot = LiquidityDepthAnalyzer::new(3).analyze(&bids, &asks, 150)?;

assert_eq!(snapshot.bid_depth(), 250);
assert_eq!(snapshot.ask_depth(), 270);
assert!(snapshot.sweepable_buy_qty() >= 120);
assert!(snapshot.book_pressure_bps() < 0);

let mut flow = LiquidityFlowTracker::new(LiquidityFlowConfig::default());
flow.on_event(LiquidityFlowEvent::new(Side::Bid, 100, 0, 0, 1)?);
flow.on_event(LiquidityFlowEvent::new(Side::Ask, 0, 250, 25, 500_000_001)?);
assert!(flow.snapshot().order_flow_imbalance_bps() > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Impact And Toxicity Example

```rust
use of_analytics::{
    ExpectedImpactEstimator, ExpectedImpactInput, ImpactCalibration,
    ImpactSample, ImpactTracker, ToxicityAnalyzer, ToxicityConfig,
    ToxicityInput, TradeContext, VpinTracker,
};
use of_core::Side;

let mut impact = ImpactTracker::new();
impact.on_sample(ImpactSample::new(500_000, 501_000, 100, 50_000_000)?);
assert!(impact.snapshot().kyle_lambda_ppm() > 0);

let calibration = ImpactCalibration::new(
    1_000_000,
    200,
    10_000,
    500,
    250,
    1_000_000_000,
)?;
let estimate = ExpectedImpactEstimator::estimate(ExpectedImpactInput::new(
    Side::Ask,
    1_000,
    10_000,
    100_000,
    1_000_000_000,
    calibration,
)?);
assert!(estimate.expected_total_impact_bps() > 0);

let mut vpin = VpinTracker::<4>::new(100)?;
vpin.on_trade(TradeContext::new(500_000, 80, Side::Ask, 1)?);
vpin.on_trade(TradeContext::new(500_000, 20, Side::Bid, 2)?);
assert_eq!(vpin.snapshot().bucket_count(), 1);

let toxicity = ToxicityAnalyzer::new(ToxicityConfig::default()).evaluate(
    ToxicityInput::new(
        TradeContext::new(100_000, 10, Side::Ask, 1)?,
        100_500,
        1_000,
        1_000,
        1_000,
        500,
        8_000,
        7_000,
    )?,
);
assert!(toxicity.toxic_flow_burst());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Volatility And Regime Example

```rust
use of_analytics::{
    CompositeRegimeClassifier, CompositeRegimeInput, OhlcVolatilityEstimator,
    OhlcVolatilityInput, RegimeClassifier, RegimeInput, RegimeKind,
    SessionRegimeKind, TrendRegimeKind, VolatilitySeasonalityTracker,
    VolatilitySignatureEstimator, VolatilityTracker,
};

let mut vol = VolatilityTracker::<8>::new()?;
vol.on_price(100_000)?;
vol.on_price(101_000)?;
vol.on_price(100_500)?;
let snapshot = vol.snapshot();
assert!(snapshot.bipower_vol_bps() > 0);

let regime = RegimeClassifier::default().classify(RegimeInput::new(
    5,
    snapshot.realized_vol_bps(),
    0,
    0,
));

assert!(matches!(regime.kind(), RegimeKind::Normal | RegimeKind::Volatile));

let composite = CompositeRegimeClassifier::default().classify(
    CompositeRegimeInput::new(
        8_000,
        1_000,
        1,
        20,
        2_000,
        3_600_000_000_000,
        3_600_000_000_000,
        false,
        0,
        0,
    )?,
);
assert_eq!(composite.trend(), TrendRegimeKind::Trend);
assert_eq!(composite.session(), SessionRegimeKind::Continuous);

let ohlc = OhlcVolatilityEstimator::estimate(OhlcVolatilityInput::new(
    100_000,
    102_000,
    99_000,
    101_000,
    Some(99_500),
)?);
assert!(ohlc.parkinson_vol_bps() > 0);

let signature = VolatilitySignatureEstimator::estimate(1_000_000, &[10, -10, 20, -20])?;
assert_eq!(signature.noise_ratio_bps(), 10_000);

let mut seasonality = VolatilitySeasonalityTracker::<2>::new(25)?;
seasonality.on_return(0, 10)?;
seasonality.on_return(0, -30)?;
assert_eq!(seasonality.snapshot(0)?.jump_count(), 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Data Quality Example

```rust
use of_analytics::{
    FeedQualityConfig, FeedQualityEvent, FeedQualityFlags, FeedQualityTracker,
    ReplayQualityAnalyzer,
};

let config = FeedQualityConfig::new(10, 20, 1)?;
let mut tracker = FeedQualityTracker::new(config);

tracker.on_event(FeedQualityEvent::new(
    Some(10),
    100,
    105,
    Some(99),
    Some(101),
)?);
let flags = tracker.on_event(FeedQualityEvent::new(
    Some(12),
    110,
    140,
    Some(100),
    Some(100),
)?);

assert!(flags.contains(FeedQualityFlags::SEQUENCE_GAP));
assert!(flags.contains(FeedQualityFlags::LOCKED_BOOK));
assert!(tracker.snapshot().health_score_bps() < 10_000);
let report = ReplayQualityAnalyzer::default().evaluate(tracker.snapshot());
assert!(report.operator_review_required());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Feature Vector Example

```rust
use of_analytics::{
    FeatureDefinition, FeatureId, FeatureQuality, FeatureSchema, FeatureUnit,
    FeatureVectorWriter, MissingValuePolicy,
};

let mut schema = FeatureSchema::<2>::new()?;
let spread = schema.register(FeatureDefinition::new(
    FeatureId::new(1)?,
    "spread_bps",
    FeatureUnit::BasisPoints,
    1,
    MissingValuePolicy::Sentinel(-1),
)?)?;
schema.register(FeatureDefinition::new(
    FeatureId::new(2)?,
    "quality_bps",
    FeatureUnit::ScoreBasisPoints,
    1,
    MissingValuePolicy::Zero,
)?)?;

let mut writer = FeatureVectorWriter::new(&schema);
writer.set(spread, 25, FeatureQuality::Good)?;
let vector = writer.finish();

assert_eq!(vector.values(), &[25, 0]);
assert_eq!(vector.schema_hash(), schema.schema_hash());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Resiliency Example

```rust
use of_analytics::{ResiliencyConfig, ResiliencySample, ResiliencyTracker};

let config = ResiliencyConfig::new(5, 1_000, 25, 5_000, 8, 9_000)?;
let mut tracker = ResiliencyTracker::new(config);

tracker.on_sample(ResiliencySample::new(100, 5, 500, 500)?);
let shock = tracker.on_sample(ResiliencySample::new(200, 30, 400, 400)?);
let recovered = tracker.on_sample(ResiliencySample::new(1_000_200, 7, 500, 500)?);

assert!(shock.active_shock());
assert_eq!(recovered.recovery_count(), 1);
assert_eq!(recovered.last_recovery_time_ns(), 1_000_000);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Queue And Fill Example

```rust
use of_analytics::{
    QueueDecisionAnalyzer, QueueDecisionConfig, QueueDecisionInput,
    QueueFillConfig, QueueFillTracker, QueueFillUpdate, QueuePositionEstimate,
    QueueUpdateKind,
};

let config = QueueFillConfig::new(5_000, 100, 1_000_000_000)?;
let estimate = QueuePositionEstimate::new(100, 50, 200, 1)?;
let mut tracker = QueueFillTracker::new(config, estimate);

let snapshot = tracker.on_update(QueueFillUpdate::new(
    QueueUpdateKind::Trade,
    40,
    160,
    2,
)?);

assert_eq!(snapshot.qty_ahead(), 60);
assert!(snapshot.fill_probability_bps() > 0);

let decision = QueueDecisionAnalyzer::new(
    QueueDecisionConfig::new(5_000, 5_000, 10_000_000_000)?,
)
.evaluate(QueueDecisionInput::new(
    snapshot,
    10,
    5,
    1,
    2,
    1,
    1_000,
    0,
    0,
)?);
assert!(decision.maker_taker_decision_score_bps() > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Pattern Risk Example

```rust
use of_analytics::{
    PatternDetailAnalyzer, PatternDetailInput, PatternRiskClassifier,
    PatternRiskInput, PatternRiskLiquidity,
};

let classifier = PatternRiskClassifier::default();
let snapshot = classifier.classify(PatternRiskInput::new(
    800,
    900,
    10,
    8_000,
    5,
    PatternRiskLiquidity::new(10, 1_000)?,
    1_000_000,
)?);

assert!(snapshot.spoofing_layering_risk_bps() > 0);
assert!(snapshot.quote_stuffing_risk_bps() > 0);

let detail = PatternDetailAnalyzer::default().evaluate(
    PatternDetailInput::new(8, 4, 1_000, 100, 4, 8_000, 500, 2, 30, 35, 1_000)?,
);
assert!(detail.iceberg_risk_bps() > 0);
assert!(detail.failed_breakout_risk_bps() > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Venue Route Example

```rust
use of_analytics::{
    VenueRouteEvent, VenueRouteEventKind, VenueRouteQualityAnalyzer,
    VenueRouteQualityInput, VenueRouteTracker,
};

let mut tracker = VenueRouteTracker::new();
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Sent, 100, 0, 10)?);
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Fill, 60, 100, 20)?);
let snapshot = tracker.snapshot();
let quality = VenueRouteQualityAnalyzer::default().evaluate(
    VenueRouteQualityInput::new(snapshot, 9_000, 500, 9_500, 9_500)?,
);

assert_eq!(snapshot.sent(), 1);
assert_eq!(snapshot.fills(), 1);
assert_eq!(snapshot.avg_quote_to_fill_latency_ns(), 100);
assert!(!quality.route_degraded());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Cross-Asset Example

```rust
use of_analytics::{
    CrossAssetConfig, CrossAssetDiagnosticAnalyzer, CrossAssetDiagnosticInput,
    CrossAssetSample, CrossAssetTracker,
};

let mut tracker = CrossAssetTracker::<8>::new(CrossAssetConfig::default())?;
tracker.on_sample(CrossAssetSample::new(100_000, 200_000, 1)?);
tracker.on_sample(CrossAssetSample::new(101_000, 202_000, 2)?);
tracker.on_sample(CrossAssetSample::new(102_000, 204_000, 3)?);
let snapshot = tracker.snapshot();
let diagnostic = CrossAssetDiagnosticAnalyzer::default().evaluate(
    CrossAssetDiagnosticInput::new(snapshot, 1_000_000, 1_100_000, 5, 100)?,
);

assert!(snapshot.correlation_bps() > 0);
assert!(snapshot.lead_lag_score_bps() > 0);
assert!(diagnostic.synchronization_quality_bps() > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Derivatives Example

```rust
use of_analytics::{
    DerivativesDiagnosticAnalyzer, DerivativesDiagnosticInput,
    DerivativesVolatilitySurface, FuturesBasisAnalyzer, FuturesBasisInput,
    OptionFlowSample, OptionFlowTracker, OptionKind,
};

let mut options = OptionFlowTracker::new();
options.on_sample(OptionFlowSample::new(
    OptionKind::Call,
    100,
    1_000,
    50_000,
    2_000,
    1_000,
)?);
options.on_sample(OptionFlowSample::new(
    OptionKind::Put,
    200,
    1_500,
    150_000,
    3_000,
    -2_000,
)?);
assert!(options.snapshot().put_call_pressure_bps() > 0);

let basis = FuturesBasisAnalyzer::analyze(FuturesBasisInput::new(
    100_000,
    101_000,
    100_500,
    101_000,
    102_000,
    25,
)?);
let diagnostic = DerivativesDiagnosticAnalyzer::default().evaluate(
    DerivativesDiagnosticInput::new(
        options.snapshot(),
        basis,
        DerivativesVolatilitySurface::new(3_000, 3_500, 2_500, 3_000, 3_250, 2_000)?,
    ),
);
assert!(basis.basis_bps() > 0);
assert!(diagnostic.iv_richness_bps() > 0);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Low-Latency Principles

- No async runtime dependency.
- No heap allocation in hot update/evaluate methods.
- Borrow existing `of_core` book levels instead of copying snapshots.
- Use integer arithmetic for prices, quantities, spreads, and basis points.
- Keep batch/research features separate from live hot-path trackers.

## Source organization

The crate root keeps the public re-exports and includes this README as the
rustdoc landing page. Source files follow analytical responsibility; unit
tests live in their own included test module.

| Responsibility | Source file | What it contains |
| --- | --- | --- |
| Public facade and documentation | [`src/lib.rs`](src/lib.rs#L1) | Declares the internal modules, re-exports the public analytics API, enables missing-documentation warnings, and includes the unit-test module. |
| Market quality and execution quality | [`src/market/market_quality.rs`](src/market/market_quality.rs#L1) | Quote/trade contexts, spread and slippage snapshots, and their bounded calculators. |
| Liquidity and order flow | [`src/liquidity/depth.rs`](src/liquidity/depth.rs#L1), [`src/liquidity/liquidity.rs`](src/liquidity/liquidity.rs#L1) | Borrowed book-depth analysis and streaming liquidity-flow accumulation. |
| Market impact | [`src/liquidity/impact.rs`](src/liquidity/impact.rs#L1) | Impact observations, calibrated estimates, and child-order attribution. |
| Toxicity and volatility | [`src/market/toxicity.rs`](src/market/toxicity.rs#L1), [`src/market/volatility.rs`](src/market/volatility.rs#L1) | VPIN-style buckets, toxicity measures, realized volatility, OHLC estimators, and seasonality. |
| Feed quality and feature contracts | [`src/contracts/quality.rs`](src/contracts/quality.rs#L1), [`src/contracts/features.rs`](src/contracts/features.rs#L1), [`src/contracts/error.rs`](src/contracts/error.rs#L1) | Quality observations/reports, stable feature schemas and vectors, and shared validation errors. |
| Resiliency and queue/fill | [`src/liquidity/resiliency.rs`](src/liquidity/resiliency.rs#L1), [`src/liquidity/queue.rs`](src/liquidity/queue.rs#L1) | Spread/depth shock recovery measures and passive queue/fill decision estimates. |
| Pattern risk and regimes | [`src/context/patterns.rs`](src/context/patterns.rs#L1), [`src/context/regime.rs`](src/context/regime.rs#L1) | Pattern-risk classifiers and threshold-based market-state labels. |
| Venue and route quality | [`src/context/route.rs`](src/context/route.rs#L1) | Route event tracking and quality scoring. |
| Cross-asset analytics | [`src/context/cross_asset.rs`](src/context/cross_asset.rs#L1) | Rolling pair statistics and cross-asset diagnostic snapshots. |
| Derivatives analytics | [`src/context/derivatives.rs`](src/context/derivatives.rs#L1) | Option-flow summaries, futures basis, and derivatives stress diagnostics. |
| Shared arithmetic helpers | [`src/support/support.rs`](src/support/support.rs#L1) | Private checked and bounded arithmetic reused by the public calculators. |
| Unit tests | [`src/testing/tests.rs`](src/testing/tests.rs#L1) | Focused tests for calculator contracts, boundaries, and feature-gated behavior; included from the crate root. |
