//! Exhaustive domain field order for runtime schema one.
//!
//! Key declarations and helpers are `write`, `read`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `codec`, `contracts`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

pub(super) fn write<S: NativeCheckpointSignal>(
    domain: &DomainState<S>,
    out: &mut Writer,
) -> Result<(), RuntimeRestoreError> {
    let DomainState {
        signal_module,
        books,
        analytics,
        latest_signals,
        latest_signal_explanations,
        processed_events,
        pattern_observation_times,
        last_events,
        spread_trackers,
        event_trackers,
        resiliency_trackers,
        classifiers,
        vpin_trackers,
        kyle_lambda_trackers,
        amihud_trackers,
        cvd_enhancements,
        pattern_detectors,
        volatility_estimators,
        noise_trackers,
        hasbrouck_vars,
        almgren_chriss,
        spread_decomps,
        acd_models,
        prev_trade_ts,
        regime_detectors,
        kinetic_trackers,
        dark_pool_trackers,
        options_trackers,
        futures_trackers,
        vol_signature_trackers,
        agent_type_detectors,
        dark_lit_correlators,
        institutional_flow,
        oi_analyzers,
        analytics_config,
        #[cfg(feature = "tickbar")]
        tickbar_interval_ns,
    } = domain;
    signal_module
        .try_native_checkpoint()
        .map_err(|_| RuntimeRestoreError::InvalidState)?
        .write(out)?;
    books.write(out)?;
    analytics.write(out)?;
    latest_signals.write(out)?;
    latest_signal_explanations.write(out)?;
    processed_events.write(out)?;
    pattern_observation_times.write(out)?;
    last_events.write(out)?;
    spread_trackers.write(out)?;
    event_trackers.write(out)?;
    resiliency_trackers.write(out)?;
    classifiers.write(out)?;
    vpin_trackers.write(out)?;
    kyle_lambda_trackers.write(out)?;
    amihud_trackers.write(out)?;
    cvd_enhancements.write(out)?;
    pattern_detectors.write(out)?;
    volatility_estimators.write(out)?;
    noise_trackers.write(out)?;
    hasbrouck_vars.write(out)?;
    almgren_chriss.write(out)?;
    spread_decomps.write(out)?;
    acd_models.write(out)?;
    prev_trade_ts.write(out)?;
    regime_detectors.write(out)?;
    kinetic_trackers.write(out)?;
    dark_pool_trackers.write(out)?;
    options_trackers.write(out)?;
    futures_trackers.write(out)?;
    vol_signature_trackers.write(out)?;
    agent_type_detectors.write(out)?;
    dark_lit_correlators.write(out)?;
    institutional_flow.write(out)?;
    oi_analyzers.write(out)?;
    analytics_config.write(out)?;
    #[cfg(feature = "tickbar")]
    tickbar_interval_ns.write(out)?;
    #[cfg(not(feature = "tickbar"))]
    Option::<i64>::None.write(out)?;
    Ok(())
}
pub(super) fn read<S: NativeCheckpointSignal>(
    configured: &S,
    input: &mut Reader<'_>,
) -> Result<DomainState<S>, RuntimeRestoreError> {
    let checkpoint = SignalCheckpoint::read(input)?;
    let signal_module = configured
        .independent_from_checkpoint(&checkpoint)
        .map_err(native_restore_error)?;
    let books: HashMap<SymbolId, BookState> = Field::read(input)?;
    let analytics: HashMap<SymbolId, AnalyticsAccumulator> = Field::read(input)?;
    let latest_signals: HashMap<SymbolId, SignalSnapshot> = Field::read(input)?;
    let latest_signal_explanations: HashMap<SymbolId, String> = Field::read(input)?;
    let processed_events: u64 = Field::read(input)?;
    let pattern_observation_times: HashMap<SymbolId, u64> = Field::read(input)?;
    let last_events: Vec<RawEvent> = Field::read(input)?;
    let spread_trackers: HashMap<SymbolId, SpreadTracker> = Field::read(input)?;
    let event_trackers: HashMap<SymbolId, BookEventTracker> = Field::read(input)?;
    let resiliency_trackers: HashMap<SymbolId, ResiliencyTracker> = Field::read(input)?;
    let classifiers: HashMap<SymbolId, TradeClassifier> = Field::read(input)?;
    let vpin_trackers: HashMap<SymbolId, VpinTracker> = Field::read(input)?;
    let kyle_lambda_trackers: HashMap<SymbolId, KyleLambdaTracker> = Field::read(input)?;
    let amihud_trackers: HashMap<SymbolId, AmihudTracker> = Field::read(input)?;
    let cvd_enhancements: HashMap<SymbolId, CvdEnhancements> = Field::read(input)?;
    let pattern_detectors: HashMap<SymbolId, PatternDetector> = Field::read(input)?;
    let volatility_estimators: HashMap<SymbolId, VolatilityEstimator> = Field::read(input)?;
    let noise_trackers: HashMap<SymbolId, MicrostructureNoise> = Field::read(input)?;
    let hasbrouck_vars: HashMap<SymbolId, HasbrouckVAR> = Field::read(input)?;
    let almgren_chriss: HashMap<SymbolId, AlmgrenChriss> = Field::read(input)?;
    let spread_decomps: HashMap<SymbolId, SpreadDecomposition> = Field::read(input)?;
    let acd_models: HashMap<SymbolId, ACDModel> = Field::read(input)?;
    let prev_trade_ts: HashMap<SymbolId, u64> = Field::read(input)?;
    let regime_detectors: HashMap<SymbolId, RegimeDetector> = Field::read(input)?;
    let kinetic_trackers: HashMap<SymbolId, KineticEnergyTracker> = Field::read(input)?;
    let dark_pool_trackers: HashMap<SymbolId, DarkPoolTracker> = Field::read(input)?;
    let options_trackers: HashMap<SymbolId, OptionsFlowTracker> = Field::read(input)?;
    let futures_trackers: HashMap<SymbolId, FuturesTracker> = Field::read(input)?;
    let vol_signature_trackers: HashMap<SymbolId, VolatilitySignature> = Field::read(input)?;
    let agent_type_detectors: HashMap<SymbolId, AgentTypeDetector> = Field::read(input)?;
    let dark_lit_correlators: HashMap<SymbolId, DarkLitCorrelator> = Field::read(input)?;
    let institutional_flow: HashMap<SymbolId, InstitutionalFlowTracker> = Field::read(input)?;
    let oi_analyzers: HashMap<SymbolId, OIAnalyzer> = Field::read(input)?;
    let analytics_config: AnalyticsConfig = Field::read(input)?;
    let saved_tickbar_interval: Option<i64> = Field::read(input)?;
    #[cfg(not(feature = "tickbar"))]
    if saved_tickbar_interval.is_some() {
        return Err(RuntimeRestoreError::Tickbar);
    }
    Ok(DomainState {
        signal_module,
        books,
        analytics,
        latest_signals,
        latest_signal_explanations,
        processed_events,
        pattern_observation_times,
        last_events,
        spread_trackers,
        event_trackers,
        resiliency_trackers,
        classifiers,
        vpin_trackers,
        kyle_lambda_trackers,
        amihud_trackers,
        cvd_enhancements,
        pattern_detectors,
        volatility_estimators,
        noise_trackers,
        hasbrouck_vars,
        almgren_chriss,
        spread_decomps,
        acd_models,
        prev_trade_ts,
        regime_detectors,
        kinetic_trackers,
        dark_pool_trackers,
        options_trackers,
        futures_trackers,
        vol_signature_trackers,
        agent_type_detectors,
        dark_lit_correlators,
        institutional_flow,
        oi_analyzers,
        analytics_config,
        #[cfg(feature = "tickbar")]
        tickbar_interval_ns: saved_tickbar_interval,
    })
}
