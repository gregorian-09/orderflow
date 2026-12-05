# Core analytics trackers and state types

`of_core` contains stateful calculators in addition to its domain snapshots and [`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22). These types own small, caller-updated calculation state. They do not subscribe to a market feed, fetch external context, or choose whether a result is safe to trade on. Use the linked topic references for the output meaning and formulas; this page maps the concrete Rust types to those workflows.

## Spread, book events, and flow

| Symbol | Purpose and workflow |
| --- | --- |
| [`SpreadTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L22) | Retains quote observations for spread and execution-quality calculations. See [Market and execution quality](market-and-execution-quality.md). |
| [`SpreadSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L31) | One quote/spread observation consumed by the tracker; preserve its price scale and timestamps. |
| [`BookEventTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L114) | Accumulates book-event observations used by event-level analytics. See [Market and execution quality](market-and-execution-quality.md) and [Detailed pattern analysis](detailed-pattern-analysis.md). |
| [`BookEventSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L123) | The per-event input shape for book-event tracking. |
| [`ClassifierWeights`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L489) | Explicit weights for heuristic classifier outputs; these are caller-selected parameters, not a trained model guarantee. See [Pattern-risk classification](pattern-risk-classification.md). |
| [`KyleLambdaTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L788) | Tracks a price-impact regression estimate from supplied observations. See [Market impact and pre-trade estimation](market-impact-and-estimation.md). |
| [`AmihudTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L908) | Tracks a price-change/liquidity proxy from supplied returns and volume. Interpret with the sampling and unit caveats in [Market impact and pre-trade estimation](market-impact-and-estimation.md). |
| [`CvdEnhancements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L1007) | Maintains cumulative-volume-delta derived state. See [Liquidity depth and flow](liquidity-depth-and-flow.md). |

## Patterns and statistical models

| Symbol | Purpose and workflow |
| --- | --- |
| [`PatternDetector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L123) | Classifies supplied observations into heuristic price/book patterns. See [Detailed pattern analysis](detailed-pattern-analysis.md). |
| [`PatternReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns/replay.rs#L13) | Reports invalid or incomplete pattern replay input. See [Detailed pattern analysis](detailed-pattern-analysis.md). |
| [`MicrostructureNoise`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L116) | Estimates noise from an ordered price series. The host chooses sampling and missing-data policy. See [Volatility and noise](volatility-and-noise.md). |
| [`HasbrouckVAR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L194) | Estimates the Hasbrouck VAR measure over explicit observations. See [Volatility and noise](volatility-and-noise.md). |
| [`ACDModel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L446) | Models durations between supplied market events. See [Market regime classification](market-regime-classification.md). |
| [`RegimeDetector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L550) | Classifies caller-provided statistics into configured market regimes. See [Market regime classification](market-regime-classification.md). |

## Specialized market and instrument state

| Symbol | Purpose and workflow |
| --- | --- |
| [`KineticEnergyTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L40) | Tracks price/flow momentum-style energy. See [Volatility and noise](volatility-and-noise.md) and [Detailed pattern analysis](detailed-pattern-analysis.md). |
| [`DarkPoolTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L110) | Accumulates caller-labeled off-exchange observations. See [Option flow and futures basis](option-flow-and-futures-basis.md) for related flow boundaries. |
| [`OptionsFlowTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L200) | Aggregates option-flow inputs supplied by the host. It does not source a derivatives feed. See [Option flow and futures basis](option-flow-and-futures-basis.md). |
| [`VolatilitySignaturePoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L293) | Stores one horizon-specific volatility observation. See [Volatility and noise](volatility-and-noise.md). |
| [`AgentTypeDetector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L400) | Applies heuristic agent-flow labels to supplied observations. Labels are estimates, not confirmed participant identities. See [Pattern-risk classification](pattern-risk-classification.md). |
| [`DarkLitCorrelator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L619) | Compares host-supplied dark and lit activity observations. See [Cross-asset diagnostics](cross-asset-diagnostics.md). |
| [`InstitutionalFlowTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L696) | Tracks large/institutional-style flow proxies; classification is based on supplied thresholds and inputs. See [Liquidity depth and flow](liquidity-depth-and-flow.md). |
| [`OIAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L783) | Analyzes open-interest observations supplied by the host. See [Derivatives diagnostics](derivatives-diagnostics.md). |
| [`FXSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L840) | Snapshot contract for caller-provided FX observations. |
| [`FixedIncomeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L856) | Snapshot contract for caller-provided fixed-income observations. |
| [`CryptoSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L875) | Snapshot contract for caller-provided crypto observations. |
| [`AlertRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L901) | Caller-configured threshold/action input for analytics alerting; it is not an alert dispatcher. |
| [`FuturesTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L928) | Aggregates futures observations used by the futures analytics surface. See [Option flow and futures basis](option-flow-and-futures-basis.md). |
| [`AnalyticsConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1000) | Configuration for optional/specialized accumulator behavior. Review field defaults and scales before constructing host configuration. |

## Checkpointed owner state

[`AnalyticsOwnerKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/mod.rs#L23) distinguishes the owner-state family. [`AnalyticsOwnerState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/mod.rs#L112) and [`AnalyticsOwnerCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/mod.rs#L194) represent state and its persisted form; [`AnalyticsOwnerStateError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L16), [`AnalyticsOwnerStateLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L43), and [`AnalyticsOwnerStateBudget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/contracts.rs#L77) define validation and bounded restore constraints. The private-sealing marker [`Sealed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/owner_state/mod.rs#L174) prevents downstream implementation of the sealed owner trait surface.

Checkpoint restore validates the checkpoint against its configured limits before state publication. Treat an unsupported owner/version, checksum failure, or capacity rejection as a restore failure; do not partially install state. See [Analytics accumulator](analytics-accumulator.md), [Runtime native checkpoints](runtime-native-checkpoints.md), and [Signal checkpoints](signal-checkpoints.md) for the cross-component checkpoint boundaries.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`PatternSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L23)

| Field | Meaning |
| --- | --- |
| [`hidden_accumulation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L47) | Hidden accumulation: price flat/declining, CVD rising. |
| [`hidden_distribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L49) | Hidden distribution: price flat/rising, CVD declining. |
| [`imbalance_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L25) | Imbalance: ask/bid volume > threshold at a level. |
| [`stacked_imbalance_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L27) | Stacked imbalance: 3+ consecutive levels same-direction imbalance. |
| [`absorption_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L29) | Absorption: high volume at level, delta positive, price stalls. |
| [`exhaustion_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L31) | Exhaustion: shrinking delta on successive pushes in trend. |
| [`initiation_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L33) | Initiation: sudden volume + delta spike breaking through level. |
| [`tailing_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L35) | Tailing: price rejects a level with large one-sided volume. |
| [`iceberg_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L37) | Iceberg: same level refills after being hit. |
| [`spoofing_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L39) | Spoofing: large order appears, sits briefly, cancels. |
| [`flip_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L41) | Flip: large bid cancels, reappears as large ask (or vice versa). |
| [`liquidity_gap_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L43) | Liquidity gap: price zone with minimal orders between dense zones. |
| [`stop_hunt_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L45) | Stop hunt: price pierces known level, immediately reverses. |
| [`trapped_traders_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L51) | Trapped traders: aggressive push through level, then rejection. |
| [`delta_clock_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L53) | Delta-clock elapsed (ns) since last significant delta event. |
| [`trend_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L55) | Trend day: price beyond initial balance with sustained delta. |
| [`range_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L57) | Range day: price oscillates inside initial balance. |
| [`reversal_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L59) | Reversal day: trend fails at key level, delta diverges. |
| [`session_type_score`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L61) | Session type score: 0.0=range, 1.0=trend. |
| [`volume_entropy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L64) | Entropy of volume distribution across price bins. |
| [`volume_skew`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L66) | Volume-weighted skew of distribution. |
| [`initial_balance_high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L68) | Initial balance high price. |
| [`initial_balance_low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L70) | Initial balance low price. |
| [`hvn_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L72) | Number of high volume nodes (bins above mean). |
| [`lvn_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L74) | Number of low volume nodes (bins below mean / 2). |
| [`vwap_per_bin_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L76) | VWAP per bin (price→vwap map serialized as JSON in string form). |
| [`composite_hvn`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L78) | Composite profile: multi-session merged HVN/LVN count. |
| [`composite_lvn`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/patterns.rs#L80) | Composite profile: multi-session merged LVN count. |

### [`KineticEnergySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L19)

| Field | Meaning |
| --- | --- |
| [`kinetic_energy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L21) | Sum of recent order-book kinetic-energy proxy values. |
| [`order_flow_momentum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L23) | Latest order-flow momentum proxy. |
| [`energy_change`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L25) | Change between the two most recent energy observations. |

### [`DarkPoolSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L89)

| Field | Meaning |
| --- | --- |
| [`dark_volume_pct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L91) | Dark-pool volume as a percentage of observed total volume. |
| [`dark_zscore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L93) | Z-score of recent dark-pool volume. |
| [`dark_lit_divergence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L95) | Whether dark and lit flow appear divergent. |

### [`OptionsFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L176)

| Field | Meaning |
| --- | --- |
| [`sweep_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L178) | Whether a sweep has been observed in the rolling window. |
| [`put_call_ratio`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L180) | Put volume divided by call volume. |
| [`delta_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L182) | Absolute call-minus-put notional proxy. |
| [`gamma_positioning`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L184) | Simplified gamma-positioning proxy. |

### [`FuturesSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L264)

| Field | Meaning |
| --- | --- |
| [`basis_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L266) | Front-to-deferred basis in basis points. |
| [`calendar_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L268) | Deferred minus front contract price. |
| [`settlement_pressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L270) | Settlement-volume pressure relative to daily average volume. |
| [`roll_progress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L272) | Contract roll progress estimate. |

### [`AgentTypeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L376)

| Field | Meaning |
| --- | --- |
| [`irp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L378) | Intensity-based relative proportion proxy. |
| [`ipin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L380) | Informed-participation proxy. |
| [`ivpin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L382) | Volume-synchronised informed-participation proxy. |
| [`hft_reflexivity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L384) | HFT reflexivity proxy based on cancel and arrival rates. |

### [`LOBFeatureSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L460)

| Field | Meaning |
| --- | --- |
| [`spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L462) | Best-ask minus best-bid spread in basis points. |
| [`depth_imbalance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L464) | Total bid-depth minus ask-depth divided by total depth. |
| [`microprice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L466) | Size-weighted microprice estimate. |
| [`depth_slope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L468) | Average depth slope across the top levels. |
| [`order_intensity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L470) | Aggregate order-event intensity. |
| [`price_pressure_1`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L472) | Level-1 price-pressure feature. |
| [`price_pressure_5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L474) | Top-5-level price-pressure feature. |
| [`price_pressure_10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L476) | Top-10-level price-pressure feature. |
| [`bid_ask_ratio_1`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L478) | Level-1 bid/ask volume ratio. |
| [`bid_ask_ratio_5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L480) | Top-5 bid/ask volume ratio. |
| [`bid_ask_ratio_10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L482) | Top-10 bid/ask volume ratio. |
| [`weighted_spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L484) | Spread adjusted by absolute depth imbalance. |
| [`volume_concentration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L486) | Top-of-book volume concentration. |
| [`cancel_intensity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L488) | Cancel-rate input feature. |
| [`arrival_intensity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L490) | Arrival-rate input feature. |
| [`trade_flow_imbalance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L492) | Trade-flow imbalance input feature. |

### [`DarkLitCorrelationSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L601)

| Field | Meaning |
| --- | --- |
| [`correlation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L603) | Rolling correlation between dark and lit imbalances. |
| [`siphon_active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L605) | Whether negative dark-lit correlation suggests liquidity siphoning. |

### [`InstitutionalFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L678)

| Field | Meaning |
| --- | --- |
| [`institutional_buy_ratio`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L680) | Ratio of large buy volume to total large-trade volume. |
| [`crowding_score`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L682) | Concentration of large-flow directionality. |

### [`OIAnalysisSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L762)

| Field | Meaning |
| --- | --- |
| [`oi_divergence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L764) | Whether price and open interest are diverging. |
| [`oi_build_rate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L766) | Average open-interest build rate. |
| [`max_pain_distance_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L768) | Distance to max-pain proxy in basis points. |

### [`FXSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L840)

| Field | Meaning |
| --- | --- |
| [`cross_currency_correlation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L842) | Cross-currency correlation proxy. |

### [`FixedIncomeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L856)

| Field | Meaning |
| --- | --- |
| [`yield_curve_positioning`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L858) | Yield-curve positioning proxy. |
| [`duration_weighted_flow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L860) | Duration-weighted flow proxy. |

### [`CryptoSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L875)

| Field | Meaning |
| --- | --- |
| [`exchange_flow_balance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L877) | Exchange inflow/outflow balance proxy. |
| [`funding_rate_basis`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L879) | Funding-rate basis proxy. |
| [`wash_trading_score`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L881) | Wash-trading score proxy. |

### [`AlertRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L901)

| Field | Meaning |
| --- | --- |
| [`absorption_alert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L903) | Enables absorption alerts. |
| [`delta_divergence_alert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L905) | Enables delta-divergence alerts. |
| [`stacked_imbalance_alert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L907) | Enables stacked-imbalance alerts. |
| [`iceberg_alert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L909) | Enables iceberg alerts. |
| [`vpin_toxic_alert`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L911) | Enables VPIN toxicity alerts. |

### [`AnalyticsConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1000)

| Field | Meaning |
| --- | --- |
| [`vpin_volume_bucket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1002) | Volume per VPIN bucket (default 5000). |
| [`vpin_max_buckets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1004) | Max VPIN buckets (default 50). |
| [`kyle_lambda_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1006) | Kyle's Lambda rolling window (default 100). |
| [`cvd_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1008) | CVD enhancement window (default 50). |
| [`vol_estimator_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1010) | Volatility estimator window (default 100). |
| [`noise_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1012) | Microstructure noise window (default 100). |
| [`hasbrouck_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1014) | Hasbrouck VAR window (default 100). |
| [`almgren_chriss_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1016) | Almgren-Chriss window (default 100). |
| [`acd_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1018) | ACD model window (default 100). |
| [`vol_signature_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1020) | Volatility signature window (default 200). |
| [`agent_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1022) | Agent-type detector window (default 100). |
| [`agent_min_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1024) | Minimum samples for agent-type detection (default 5). |
| [`agent_small_trade_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1026) | Trade size threshold (units) for small-trade classification (default 100). |
| [`institutional_trade_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1028) | Trade size threshold (units) for institutional-flow classification (default 5000). |
| [`institutional_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1030) | Institutional-flow tracker window (default 100). |
| [`resiliency_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1032) | Book resiliency tracker window (default 1024). |
| [`spread_decomp_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1034) | Spread decomposition window (default 100). |
| [`regime_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1036) | Regime detector window (default 100). |
| [`cancel_arrival_window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1038) | Window (nanoseconds) for cancel/arrival rate computation (default 1e9 = 1s). |
| [`event_tracker_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1040) | Book event tracker ring-buffer capacity (default 65536). |
| [`spread_tracker_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1042) | Spread tracker ring-buffer capacity (default 1024). |
| [`default_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L1044) | Default rolling window size for trackers not otherwise specified (default 100). |

### [`VolatilitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L19)

| Field | Meaning |
| --- | --- |
| [`parkinson`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L23) | Parkinson high-low volatility estimate. |
| [`garman_klass`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L25) | Garman-Klass OHLC volatility estimate. |
| [`classic_rv`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L21) | Close-to-close realised volatility. |
| [`yang_zhang`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L27) | Yang-Zhang OHLC volatility estimate. |

### [`NoiseSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L98)

| Field | Meaning |
| --- | --- |
| [`noise_variance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L100) | Estimated microstructure noise variance. |
| [`signal_to_noise`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L102) | Inverse-noise signal-to-noise proxy. |

### [`HasbrouckSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L173)

| Field | Meaning |
| --- | --- |
| [`permanent_impact`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L175) | Permanent price-impact component estimate. |
| [`temporary_impact`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L177) | Temporary price-impact component estimate. |
| [`information_share`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L179) | Permanent-impact share of total impact. |

### [`SpreadDecompositionSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L342)

| Field | Meaning |
| --- | --- |
| [`adverse_selection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L344) | Adverse-selection component estimate. |
| [`pin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L350) | Probability-of-informed-trading style proxy. |
| [`order_processing_cost`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L346) | Order-processing-cost component estimate. |
| [`inventory_component`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L348) | Inventory component estimate. |

### [`ACDSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L422)

| Field | Meaning |
| --- | --- |
| [`intensity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L426) | Trade-arrival intensity proxy. |
| [`alpha`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L428) | Estimated ACD alpha parameter. |
| [`beta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L430) | Estimated ACD beta parameter. |
| [`mean_duration_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L424) | Mean observed trade duration in nanoseconds. |

### [`RegimeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L526)

| Field | Meaning |
| --- | --- |
| [`regime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L528) | Regime discriminant matching [`Regime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L512). |
| [`spread_z`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L530) | Spread z-score. |
| [`vol_z`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L532) | Volatility z-score. |
| [`vpin_z`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L534) | VPIN z-score. |

### [`SpreadSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L31)

| Field | Meaning |
| --- | --- |
| [`mid_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L35) | Mid price at the time of the trade. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L37) | Exchange timestamp in nanoseconds. |
| [`trade_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L33) | Trade execution price. |

### [`BookEventAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L273)

| Field | Meaning |
| --- | --- |
| [`bid_arrival_rate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L275) | Bid-side arrival (upsert) rate per second. |
| [`ask_arrival_rate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L277) | Ask-side arrival rate per second. |
| [`bid_cancel_rate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L279) | Bid-side cancel (delete) rate per second. |
| [`ask_cancel_rate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L281) | Ask-side cancel rate per second. |
| [`change_intensity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L283) | Rate of total book updates per second. |
| [`bid_event_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L285) | Bid event volume in window. |
| [`ask_event_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L287) | Ask event volume in window. |

### [`ResiliencySample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L328)

| Field | Meaning |
| --- | --- |
| [`recovery_ts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L340) | Timestamp of recovery check. |
| [`pre_bid_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L330) | Bid depth immediately before trade. |
| [`pre_ask_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L332) | Ask depth immediately before trade. |
| [`post_ts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L334) | Timestamp right after trade (nanoseconds). |
| [`post_bid_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L336) | Bid depth at recovery check. |
| [`post_ask_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L338) | Ask depth at recovery check. |

### [`ClassifierWeights`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L489)

| Field | Meaning |
| --- | --- |
| [`tick_weight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L491) | Weight for tick rule vote. |
| [`quote_weight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L493) | Weight for quote rule vote. |
| [`lee_ready_weight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L495) | Weight for Lee-Ready vote (0 if not used). |

### [`VpinSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L650)

| Field | Meaning |
| --- | --- |
| [`vpin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L652) | Current VPIN value (0..1). |
| [`bucket_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L662) | Number of complete buckets processed. |
| [`vpin_zscore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L654) | VPIN z-score relative to rolling mean/std. |
| [`vpin_mean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L656) | Rolling mean VPIN. |
| [`vpin_std`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L658) | Rolling std VPIN. |
| [`is_toxic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L660) | Whether VPIN exceeds the toxicity threshold. |

### [`KyleLambdaSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L798)

| Field | Meaning |
| --- | --- |
| [`sample_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L806) | Number of samples used. |
| [`lambda_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L800) | Price impact coefficient λ (in bps per unit volume). |
| [`r_squared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L802) | R² of the regression. |
| [`average_lambda_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L804) | Smoothed λ over a larger window. |

### [`AmihudSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L924)

| Field | Meaning |
| --- | --- |
| [`amihud_ratio`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L926) | Current Amihud ratio. |
| [`average_illiquidity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L928) | Average illiquidity over window. |
| [`bar_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L930) | Number of bars used. |

### [`CvdEnhancementSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L1021)

| Field | Meaning |
| --- | --- |
| [`delta_ratio`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L1023) | Delta ratio: delta / volume in [-1, +1]. |
| [`delta_zscore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L1025) | Z-score of delta. |
| [`divergence_detected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L1027) | Delta divergence detected (price high vs CVD low, etc.). |

### [`VolatilitySignaturePoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L293)

| Field | Meaning |
| --- | --- |
| [`lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L295) | Lag used for the volatility estimate. |
| [`rv`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L297) | Realised variance at this lag. |

### [`AlmgrenChrissSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L271)

| Field | Meaning |
| --- | --- |
| [`permanent_impact_coef`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L273) | Permanent impact coefficient estimate. |
| [`temporary_impact_coef`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/statistics.rs#L275) | Temporary impact coefficient estimate. |

### [`BookEventSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L123)

| Field | Meaning |
| --- | --- |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L125) | Side of the book that was modified. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L127) | Action type. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L129) | Size affected. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L131) | Timestamp in nanoseconds. |

### [`ResiliencySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L446)

| Field | Meaning |
| --- | --- |
| [`recovery_time_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L448) | Recovery time in milliseconds (estimate). |
| [`depth_elasticity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/tracking.rs#L450) | Depth elasticity (pre-trade depth / recovery time). |

The legacy [`StateCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/specialized.rs#L919) trait serializes and restores an opaque byte payload for its implementing tracker. It is distinct from the owner-state checkpoint format above and does not carry the same typed owner, version, and checksum metadata.
