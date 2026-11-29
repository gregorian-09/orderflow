//! Replayable market-domain ownership, separate from live runtime resources.
//!
//! Keeping native model state in one owner allows checkpoint restoration to construct and validate
//! an independent candidate before publishing it. Adapter, persistence, clock, admission
//! authority/stamps and telemetry ownership stay in `Engine`; replacing domain state must never
//! restore permission to trade.
//!
//! This is an ownership boundary, not a serialized schema. No `Clone` contract is imposed on user
//! signal modules: cloning an arbitrary module can alias state.

use super::*;

pub(super) struct DomainState<S> {
    pub(super) signal_module: S,
    pub(super) books: HashMap<SymbolId, BookState>,
    pub(super) analytics: HashMap<SymbolId, AnalyticsAccumulator>,
    pub(super) latest_signals: HashMap<SymbolId, SignalSnapshot>,
    pub(super) latest_signal_explanations: HashMap<SymbolId, String>,
    pub(super) processed_events: u64,
    /// Last recorded observation clock per symbol for deterministic patterns.
    pub(super) pattern_observation_times: HashMap<SymbolId, u64>,
    pub(super) last_events: Vec<RawEvent>,
    #[cfg(feature = "tickbar")]
    pub(super) tickbar_interval_ns: Option<i64>,
    /// Per-symbol spread trackers for effective/realised spread.
    pub(super) spread_trackers: HashMap<SymbolId, SpreadTracker>,
    /// Per-symbol book event trackers for arrival/cancel rates.
    pub(super) event_trackers: HashMap<SymbolId, BookEventTracker>,
    /// Per-symbol resiliency trackers for depth recovery.
    pub(super) resiliency_trackers: HashMap<SymbolId, ResiliencyTracker>,
    /// Per-symbol trade classifiers.
    pub(super) classifiers: HashMap<SymbolId, TradeClassifier>,
    /// Per-symbol VPIN trackers.
    pub(super) vpin_trackers: HashMap<SymbolId, VpinTracker>,
    /// Per-symbol Kyle's Lambda trackers.
    pub(super) kyle_lambda_trackers: HashMap<SymbolId, KyleLambdaTracker>,
    /// Per-symbol Amihud trackers.
    pub(super) amihud_trackers: HashMap<SymbolId, AmihudTracker>,
    /// Per-symbol CVD enhancement trackers.
    pub(super) cvd_enhancements: HashMap<SymbolId, CvdEnhancements>,
    /// Per-symbol pattern detectors.
    pub(super) pattern_detectors: HashMap<SymbolId, PatternDetector>,
    /// Per-symbol volatility estimators.
    pub(super) volatility_estimators: HashMap<SymbolId, VolatilityEstimator>,
    /// Per-symbol microstructure noise trackers.
    pub(super) noise_trackers: HashMap<SymbolId, MicrostructureNoise>,
    /// Per-symbol Hasbrouck VAR trackers.
    pub(super) hasbrouck_vars: HashMap<SymbolId, HasbrouckVAR>,
    /// Per-symbol Almgren-Chriss trackers.
    pub(super) almgren_chriss: HashMap<SymbolId, AlmgrenChriss>,
    /// Per-symbol spread decomposition trackers.
    pub(super) spread_decomps: HashMap<SymbolId, SpreadDecomposition>,
    /// Per-symbol ACD model trackers.
    pub(super) acd_models: HashMap<SymbolId, ACDModel>,
    /// Previous trade timestamps for ACD duration calculation.
    pub(super) prev_trade_ts: HashMap<SymbolId, u64>,
    /// Per-symbol regime detectors.
    pub(super) regime_detectors: HashMap<SymbolId, RegimeDetector>,
    /// Per-symbol kinetic energy trackers.
    pub(super) kinetic_trackers: HashMap<SymbolId, KineticEnergyTracker>,
    /// Per-symbol dark pool trackers.
    pub(super) dark_pool_trackers: HashMap<SymbolId, DarkPoolTracker>,
    /// Per-symbol options flow trackers.
    pub(super) options_trackers: HashMap<SymbolId, OptionsFlowTracker>,
    /// Per-symbol futures trackers.
    pub(super) futures_trackers: HashMap<SymbolId, FuturesTracker>,
    /// Per-symbol volatility signature trackers.
    pub(super) vol_signature_trackers: HashMap<SymbolId, VolatilitySignature>,
    /// Per-symbol agent-type detectors.
    pub(super) agent_type_detectors: HashMap<SymbolId, AgentTypeDetector>,
    /// Per-symbol dark-lit correlators.
    pub(super) dark_lit_correlators: HashMap<SymbolId, DarkLitCorrelator>,
    /// Per-symbol institutional flow trackers.
    pub(super) institutional_flow: HashMap<SymbolId, InstitutionalFlowTracker>,
    /// Per-symbol OI analyzers.
    pub(super) oi_analyzers: HashMap<SymbolId, OIAnalyzer>,
    /// Analytics thresholds and buffer sizes.
    pub(super) analytics_config: AnalyticsConfig,
}

impl<S> DomainState<S> {
    pub(super) fn new(signal_module: S) -> Self {
        Self {
            signal_module,
            books: HashMap::new(),
            analytics: HashMap::new(),
            latest_signals: HashMap::new(),
            latest_signal_explanations: HashMap::new(),
            processed_events: 0,
            pattern_observation_times: HashMap::new(),
            last_events: Vec::new(),
            #[cfg(feature = "tickbar")]
            tickbar_interval_ns: None,
            spread_trackers: HashMap::new(),
            event_trackers: HashMap::new(),
            resiliency_trackers: HashMap::new(),
            classifiers: HashMap::new(),
            vpin_trackers: HashMap::new(),
            kyle_lambda_trackers: HashMap::new(),
            amihud_trackers: HashMap::new(),
            cvd_enhancements: HashMap::new(),
            pattern_detectors: HashMap::new(),
            volatility_estimators: HashMap::new(),
            noise_trackers: HashMap::new(),
            hasbrouck_vars: HashMap::new(),
            almgren_chriss: HashMap::new(),
            spread_decomps: HashMap::new(),
            acd_models: HashMap::new(),
            prev_trade_ts: HashMap::new(),
            regime_detectors: HashMap::new(),
            kinetic_trackers: HashMap::new(),
            dark_pool_trackers: HashMap::new(),
            options_trackers: HashMap::new(),
            futures_trackers: HashMap::new(),
            vol_signature_trackers: HashMap::new(),
            agent_type_detectors: HashMap::new(),
            dark_lit_correlators: HashMap::new(),
            institutional_flow: HashMap::new(),
            oi_analyzers: HashMap::new(),
            analytics_config: sanitize_analytics_config(AnalyticsConfig::default()),
        }
    }
}
