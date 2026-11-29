//! Synthetic transport boundary and frozen bounded native analytics settings.
//!
//! Key declarations and helpers are `ScopeAdapter`, `SharedClock`, `build`, `scoped_identity`,
//! `validate_configuration`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
use of_core::AnalyticsOwnerCheckpoint;
use sha2::{Digest, Sha256};
pub(super) struct ScopeAdapter;
impl MarketDataAdapter for ScopeAdapter {
    fn connect(&mut self) -> of_adapters::AdapterResult<()> {
        Ok(())
    }
    fn subscribe(&mut self, _: SubscribeReq) -> of_adapters::AdapterResult<()> {
        Err(of_adapters::AdapterError::NotConfigured(
            "scoped runtime owns no transport",
        ))
    }
    fn unsubscribe(&mut self, _: SymbolId) -> of_adapters::AdapterResult<()> {
        Err(of_adapters::AdapterError::NotConfigured(
            "scoped runtime owns no transport",
        ))
    }
    fn poll(&mut self, _: &mut Vec<RawEvent>) -> of_adapters::AdapterResult<usize> {
        Err(of_adapters::AdapterError::NotConfigured(
            "scoped runtime consumes explicit normalized ingress",
        ))
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: true,
            degraded: false,
            last_error: None,
            protocol_info: None,
        }
    }
}
struct SharedClock(Arc<dyn RuntimeClock>);
impl RuntimeClock for SharedClock {
    fn now_ns(&self) -> u64 {
        self.0.now_ns()
    }
}

pub(super) fn build<S: NativeCheckpointSignal>(
    signal: S,
    gate: &ReadinessScope,
    symbol: &SymbolId,
    limits: IsolationScopeLimits,
    identity: [u8; 32],
    clock: Arc<dyn RuntimeClock>,
) -> Result<Engine<ScopeAdapter, S>, IsolationError> {
    if identity == [0; 32] {
        return Err(IsolationError::Configuration);
    }
    signal
        .try_native_checkpoint()
        .map_err(|_| IsolationError::Configuration)?;
    let mut engine =
        Engine::new(EngineConfig::default(), ScopeAdapter, signal).with_clock(SharedClock(clock));
    let checkpoint_limits = RuntimeCheckpointLimits::new(
        16_777_216,
        1,
        1_048_576,
        limits.reservation().state_bytes,
        limits.epoch_work as usize,
    )
    .map_err(|_| IsolationError::Configuration)?;
    engine
        .configure_runtime_checkpoints(scoped_identity(identity, gate, limits), checkpoint_limits)
        .map_err(|_| IsolationError::Configuration)?;
    engine.set_analytics_config(config(limits.window, limits.max_size));
    engine.external.policy.enforce_sequence =
        limits.sequences == IsolationSequencePolicy::PerKindContiguous;
    #[cfg(feature = "tickbar")]
    engine.set_tickbar_interval(limits.tickbar_ns);
    engine
        .configure_consumer_gate(&[(symbol.clone(), gate.clone())])
        .map_err(|_| IsolationError::Configuration)?;
    // Startup is deferred until registration is frozen; failed registration
    // must not revoke a host's already-published gate as a side effect.
    Ok(engine)
}

fn scoped_identity(
    base: [u8; 32],
    gate: &ReadinessScope,
    limits: IsolationScopeLimits,
) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"OFISOLATE\x01");
    digest.update(base);
    let definition = gate.definition();
    for text in [
        definition.source(),
        definition.partition(),
        definition.venue(),
        definition.instrument(),
        definition.profile(),
    ] {
        digest.update((text.len() as u32).to_le_bytes());
        digest.update(text.as_bytes());
    }
    for value in [
        limits.queue as u64,
        limits.book as u64,
        limits.profile as u64,
        u64::from(limits.window),
        limits.epoch_work,
        limits.drain_work as u64,
    ] {
        digest.update(value.to_le_bytes());
    }
    digest.update(limits.max_price.to_le_bytes());
    digest.update(limits.max_size.to_le_bytes());
    digest.update(limits.tickbar_ns.unwrap_or(0).to_le_bytes());
    digest.update([match limits.sequences {
        IsolationSequencePolicy::PerKindContiguous => 0,
        IsolationSequencePolicy::SourceValidated => 1,
    }]);
    digest.finalize().into()
}

pub(super) fn validate_configuration<S: NativeCheckpointSignal>(
    domain: &super::super::domain::DomainState<S>,
) -> Result<(), RuntimeRestoreError> {
    let c = &domain.analytics_config;
    macro_rules! check {
        ($field:ident, $configured:expr) => {
            if !domain.$field.is_empty() {
                let configured = $configured;
                if domain
                    .$field
                    .values()
                    .any(|owner| !owner.same_owner_configuration(&configured))
                {
                    return Err(RuntimeRestoreError::Configuration);
                }
            }
        };
    }
    check!(
        spread_trackers,
        SpreadTracker::new(c.spread_tracker_max_len as usize)
    );
    check!(
        event_trackers,
        BookEventTracker::new(c.event_tracker_max_len as usize)
    );
    check!(
        resiliency_trackers,
        ResiliencyTracker::new(c.resiliency_max_len as usize)
    );
    check!(classifiers, TradeClassifier::new());
    check!(
        vpin_trackers,
        VpinTracker::new(c.vpin_volume_bucket, c.vpin_max_buckets as usize)
    );
    check!(
        kyle_lambda_trackers,
        KyleLambdaTracker::new(c.kyle_lambda_max_len as usize)
    );
    check!(
        amihud_trackers,
        AmihudTracker::new(c.default_max_len as usize)
    );
    check!(
        cvd_enhancements,
        CvdEnhancements::new(c.cvd_max_len as usize)
    );
    check!(pattern_detectors, PatternDetector::new());
    check!(
        volatility_estimators,
        VolatilityEstimator::new(c.vol_estimator_max_len as usize)
    );
    check!(
        noise_trackers,
        MicrostructureNoise::new(c.noise_max_len as usize)
    );
    check!(
        hasbrouck_vars,
        HasbrouckVAR::new(c.hasbrouck_max_len as usize)
    );
    check!(
        almgren_chriss,
        AlmgrenChriss::new(c.almgren_chriss_max_len as usize)
    );
    check!(
        spread_decomps,
        SpreadDecomposition::new(c.spread_decomp_max_len as usize)
    );
    check!(acd_models, ACDModel::new(c.acd_max_len as usize));
    check!(
        regime_detectors,
        RegimeDetector::new(c.regime_max_len as usize)
    );
    check!(
        kinetic_trackers,
        KineticEnergyTracker::new(c.default_max_len as usize)
    );
    check!(
        dark_pool_trackers,
        DarkPoolTracker::new(c.default_max_len as usize)
    );
    check!(
        options_trackers,
        OptionsFlowTracker::new(c.default_max_len as usize)
    );
    check!(
        futures_trackers,
        FuturesTracker::new(c.default_max_len as usize)
    );
    check!(
        vol_signature_trackers,
        VolatilitySignature::new(c.vol_signature_max_len as usize)
    );
    check!(
        agent_type_detectors,
        AgentTypeDetector::new(c.agent_max_len as usize)
    );
    check!(
        dark_lit_correlators,
        DarkLitCorrelator::new(c.default_max_len as usize)
    );
    check!(
        institutional_flow,
        InstitutionalFlowTracker::new(c.institutional_max_len as usize)
    );
    check!(oi_analyzers, OIAnalyzer::new(c.default_max_len as usize));
    Ok(())
}

fn config(window: u32, max_size: i64) -> AnalyticsConfig {
    // Exhaustive fields force a deliberate resource review for new native knobs.
    AnalyticsConfig {
        vpin_volume_bucket: max_size,
        vpin_max_buckets: window,
        kyle_lambda_max_len: window,
        cvd_max_len: window,
        vol_estimator_max_len: window,
        noise_max_len: window,
        hasbrouck_max_len: window,
        almgren_chriss_max_len: window,
        acd_max_len: window,
        vol_signature_max_len: window,
        agent_max_len: window,
        agent_min_samples: 5,
        agent_small_trade_threshold: 100.0,
        institutional_trade_threshold: 5000,
        institutional_max_len: window,
        resiliency_max_len: window,
        spread_decomp_max_len: window,
        regime_max_len: window,
        cancel_arrival_window_ns: 1_000_000_000,
        event_tracker_max_len: window,
        spread_tracker_max_len: window,
        default_max_len: window,
    }
}

pub(super) fn validate_replay(
    records: &[MarketDataWalRecord],
    symbol: &SymbolId,
    limits: IsolationScopeLimits,
) -> Result<(), RuntimeRestoreError> {
    for record in records {
        if record.kind == of_persist::MarketDataWalRecordKind::SegmentSeal {
            continue;
        }
        let decoded = of_persist::decode_normalized_market_data_record_bounded(record, 256)
            .map_err(|_| RuntimeRestoreError::Replay)?;
        let (actual, price, size, sequence, time, quality) = match &decoded {
            NormalizedMarketDataRecordInput::Book {
                event,
                quality_flags_bits,
            } => (
                &event.symbol,
                event.price,
                event.size,
                event.sequence,
                event.ts_exchange_ns,
                *quality_flags_bits,
            ),
            NormalizedMarketDataRecordInput::Trade {
                event,
                quality_flags_bits,
            } => (
                &event.symbol,
                event.price,
                event.size,
                event.sequence,
                event.ts_exchange_ns,
                *quality_flags_bits,
            ),
            _ => return Err(RuntimeRestoreError::Replay),
        };
        if actual != symbol {
            return Err(RuntimeRestoreError::Identity);
        }
        if quality != 0 || !super::processing::numeric(price, size, sequence, time, limits) {
            return Err(RuntimeRestoreError::Replay);
        }
    }
    Ok(())
}
