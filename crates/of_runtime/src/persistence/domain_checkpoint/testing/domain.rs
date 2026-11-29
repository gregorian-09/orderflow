//! Exhaustive runtime ownership composition, including owners not fed by ordinary ticks.
//!
//! Test cases include `all_twenty_five_auxiliary_owners_survive_runtime_publication`,
//! `panic_or_invalid_native_replay_stays_inside_the_independent_candidate`,
//! `publication_failures_preserve_the_complete_live_domain`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint/testing` beside `codec`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use of_signals::DeltaMomentumSignal;
use std::sync::atomic::{AtomicUsize, Ordering};

fn engine() -> Engine<DetachedAdapter, DeltaMomentumSignal> {
    let mut e = Engine::new(
        EngineConfig::default(),
        DetachedAdapter,
        DeltaMomentumSignal::new(100),
    );
    e.configure_runtime_checkpoints([7; 32], RuntimeCheckpointLimits::default())
        .unwrap();
    e.clock = Arc::new(ManualRuntimeClock::new(10_000));
    e.started = true;
    e
}
#[test]
fn all_twenty_five_auxiliary_owners_survive_runtime_publication() {
    let symbol = SymbolId {
        venue: "TEST".into(),
        symbol: "ABC".into(),
    };
    let mut source = engine();
    source
        .ingest_book(
            BookUpdate {
                symbol: symbol.clone(),
                side: Side::Bid,
                level: 0,
                price: 100,
                size: 20,
                action: BookAction::Upsert,
                sequence: 1,
                ts_exchange_ns: 1_000,
                ts_recv_ns: 1_001,
            },
            DataQualityFlags::NONE,
        )
        .unwrap();
    source
        .ingest_trade(
            TradePrint {
                symbol: symbol.clone(),
                price: 101,
                size: 10,
                aggressor_side: Side::Bid,
                sequence: 1,
                ts_exchange_ns: 4_000,
                ts_recv_ns: 4_001,
            },
            DataQualityFlags::NONE,
        )
        .unwrap();
    macro_rules! put {
        ($field:ident,$value:expr,|$s:ident|$update:block) => {
            let mut $s = $value;
            $update;
            source.domain.$field.insert(symbol.clone(), $s);
        };
    }
    put!(spread_trackers, SpreadTracker::new(4), |m| {
        m.on_trade(101, 100, 4_000);
    });
    put!(event_trackers, BookEventTracker::new(4), |m| {
        m.on_book_update(Side::Bid, BookAction::Upsert, 20, 1_000);
    });
    put!(resiliency_trackers, ResiliencyTracker::new(4), |m| {
        m.on_trade_pre(20, 30);
    });
    put!(classifiers, TradeClassifier::new(), |m| {
        m.classify(101, 10, 100, 102);
    });
    put!(vpin_trackers, VpinTracker::new(17, 4), |m| {
        m.on_trade(5, 2);
    });
    put!(kyle_lambda_trackers, KyleLambdaTracker::new(4), |m| {
        m.on_trade(10, 1);
    });
    put!(amihud_trackers, AmihudTracker::new(4), |m| {
        m.on_bar(101.0, 10.0, 100.0);
    });
    put!(cvd_enhancements, CvdEnhancements::new(4), |m| {
        m.on_bar(10, 10, 101);
    });
    put!(pattern_detectors, PatternDetector::new(), |m| {
        m.try_on_trade_replay(101, 10, 4_000, 10).unwrap();
        m.try_on_book_update_at(Side::Bid, 100, 20, 4_001).unwrap();
    });
    put!(volatility_estimators, VolatilityEstimator::new(4), |m| {
        m.on_bar(100.0, 102.0, 99.0, 101.0);
    });
    put!(noise_trackers, MicrostructureNoise::new(4), |m| {
        m.on_trade(100, 10);
        m.on_trade(101, 10);
    });
    put!(hasbrouck_vars, HasbrouckVAR::new(4), |m| {
        m.on_trade(0.01, 10.0);
    });
    put!(almgren_chriss, AlmgrenChriss::new(4), |m| {
        m.on_trade(1.0, 10.0);
    });
    put!(spread_decomps, SpreadDecomposition::new(4), |m| {
        m.on_spread(1.0, 2.0, 3.0);
    });
    put!(acd_models, ACDModel::new(4), |m| {
        m.on_trade(4_000, 1_000);
    });
    put!(regime_detectors, RegimeDetector::new(4), |m| {
        m.on_metrics(1.0, 0.01, 0.1);
    });
    put!(kinetic_trackers, KineticEnergyTracker::new(4), |m| {
        m.on_book_event(0, 20, 100);
    });
    put!(dark_pool_trackers, DarkPoolTracker::new(4), |m| {
        m.on_day(20.0, 50.0);
    });
    put!(options_trackers, OptionsFlowTracker::new(4), |m| {
        m.on_trade(true, 2.0, 100.0, true);
    });
    put!(futures_trackers, FuturesTracker::new(4), |m| {
        m.on_tick(100.0, 102.0, 10.0, 50.0);
    });
    put!(vol_signature_trackers, VolatilitySignature::new(4), |m| {
        m.on_return(-0.0);
        m.on_return(f64::from_bits(0x7ff8_0000_0000_0042));
    });
    put!(agent_type_detectors, AgentTypeDetector::new(4), |m| {
        m.on_event(10, 0.1, 0.2);
    });
    put!(dark_lit_correlators, DarkLitCorrelator::new(4), |m| {
        m.on_imbalance(0.1, 0.2);
    });
    put!(institutional_flow, InstitutionalFlowTracker::new(4), |m| {
        m.on_trade(1_000, true);
    });
    put!(oi_analyzers, OIAnalyzer::new(4), |m| {
        m.on_update(100.0, 101.0);
    });
    source.mark_market_data_ready().unwrap();
    let frame = source
        .capture_runtime_state(MarketDataWalSequence(2))
        .unwrap();
    let mut target = engine();
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_runtime_restore(&frame, &[], MarketDataWalSequence(2))
        .unwrap();
    target.commit_runtime_restore(plan).unwrap();
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(2))
            .unwrap()
            .as_bytes(),
        frame.as_bytes()
    );
    assert!(source.domain.options_trackers.contains_key(&symbol));
    assert!(target.domain.options_trackers.contains_key(&symbol));
}

#[test]
fn panic_or_invalid_native_replay_stays_inside_the_independent_candidate() {
    let symbol = SymbolId {
        venue: "TEST".into(),
        symbol: "ABC".into(),
    };
    let mut source = engine();
    for (side, sequence, price) in [(Side::Bid, 1, 100), (Side::Ask, 2, 102)] {
        source
            .ingest_book(
                BookUpdate {
                    symbol: symbol.clone(),
                    side,
                    level: 0,
                    price,
                    size: 20,
                    action: BookAction::Upsert,
                    sequence,
                    ts_exchange_ns: sequence * 1_000,
                    ts_recv_ns: sequence * 1_000 + 1,
                },
                DataQualityFlags::NONE,
            )
            .unwrap();
    }
    source
        .ingest_trade(
            TradePrint {
                symbol: symbol.clone(),
                price: 101,
                size: 10,
                aggressor_side: Side::Ask,
                sequence: 1,
                ts_exchange_ns: 3_000,
                ts_recv_ns: 3_001,
            },
            DataQualityFlags::NONE,
        )
        .unwrap();
    let mut cvd = CvdEnhancements::new(4);
    cvd.on_bar(i64::MAX - 1, 1, 101);
    source.domain.cvd_enhancements.insert(symbol.clone(), cvd);
    source.mark_market_data_ready().unwrap();
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let mut target = engine();
    target.begin_recovery().unwrap();
    let before = target.state_hash_hex();
    let event = TradePrint {
        symbol,
        price: 102,
        size: 2,
        aggressor_side: Side::Ask,
        sequence: 2,
        ts_exchange_ns: 4_000,
        ts_recv_ns: 4_001,
    };
    let mut payload = Vec::new();
    NormalizedMarketDataRecordInput::trade(event.clone())
        .encode_into(&mut payload)
        .unwrap();
    let record = MarketDataWalRecord::new(
        MarketDataWalSequence(4),
        of_persist::MarketDataWalRecordKind::TradePrint,
        2,
        2,
        event.ts_exchange_ns,
        event.ts_recv_ns,
        payload,
    );
    let error = target
        .prepare_runtime_restore(&saved, &[record], MarketDataWalSequence(4))
        .unwrap_err();
    assert!(matches!(
        error,
        RuntimeRestoreError::CandidatePanic | RuntimeRestoreError::InvalidState
    ));
    assert_eq!(target.state_hash_hex(), before);
    assert!(!target.checkpoint_control.as_ref().unwrap().poisoned);
}

struct PublicationAdapter(Arc<AtomicUsize>);
impl MarketDataAdapter for PublicationAdapter {
    fn connect(&mut self) -> of_adapters::AdapterResult<()> {
        Ok(())
    }
    fn subscribe(&mut self, _: SubscribeReq) -> of_adapters::AdapterResult<()> {
        Ok(())
    }
    fn unsubscribe(&mut self, _: SymbolId) -> of_adapters::AdapterResult<()> {
        Ok(())
    }
    fn poll(&mut self, _: &mut Vec<RawEvent>) -> of_adapters::AdapterResult<usize> {
        Ok(0)
    }
    fn health(&self) -> AdapterHealth {
        let mode = self.0.load(Ordering::Relaxed);
        assert_ne!(mode, 2, "injected adapter health panic");
        AdapterHealth {
            degraded: mode == 1,
            ..DetachedAdapter.health()
        }
    }
}
struct PublicationClock(Arc<AtomicUsize>);
impl RuntimeClock for PublicationClock {
    fn now_ns(&self) -> u64 {
        assert_ne!(self.0.load(Ordering::Relaxed), 3, "injected clock panic");
        10_000
    }
}

#[test]
fn publication_failures_preserve_the_complete_live_domain() {
    let mut source = engine();
    source.mark_market_data_ready().unwrap();
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(0))
        .unwrap();
    let mode = Arc::new(AtomicUsize::new(0));
    let mut target = Engine::new(
        EngineConfig::default(),
        PublicationAdapter(Arc::clone(&mode)),
        DeltaMomentumSignal::new(100),
    )
    .with_clock(PublicationClock(Arc::clone(&mode)));
    target
        .configure_runtime_checkpoints([7; 32], RuntimeCheckpointLimits::default())
        .unwrap();
    target.start().unwrap();
    target
        .ingest_trade(
            TradePrint {
                symbol: SymbolId {
                    venue: "TEST".into(),
                    symbol: "LIVE".into(),
                },
                price: 101,
                size: 2,
                aggressor_side: Side::Ask,
                sequence: 1,
                ts_exchange_ns: 1_000,
                ts_recv_ns: 1_001,
            },
            DataQualityFlags::NONE,
        )
        .unwrap();
    target.mark_market_data_ready().unwrap();
    let before = target
        .capture_runtime_state(MarketDataWalSequence(1))
        .unwrap();
    assert_ne!(before.as_bytes(), saved.as_bytes());
    for fault in 0..=3 {
        if fault > 0 {
            target.begin_recovery().unwrap();
        }
        let plan = target
            .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(0))
            .unwrap();
        let revision = target.checkpoint_control.as_ref().unwrap().revision;
        let readiness = target.readiness;
        mode.store(fault, Ordering::Relaxed);
        let expected = if fault < 2 {
            RuntimeRestoreError::NotRecovering
        } else {
            RuntimeRestoreError::CandidatePanic
        };
        assert_eq!(target.commit_runtime_restore(plan).unwrap_err(), expected);
        mode.store(0, Ordering::Relaxed);
        assert_eq!(target.readiness, readiness);
        assert_eq!(
            target.checkpoint_control.as_ref().unwrap().revision,
            revision
        );
        assert_eq!(
            target
                .capture_runtime_state(MarketDataWalSequence(1))
                .unwrap()
                .as_bytes(),
            before.as_bytes()
        );
    }
    let plan = target
        .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(0))
        .unwrap();
    target.commit_runtime_restore(plan).unwrap();
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(0))
            .unwrap()
            .as_bytes(),
        saved.as_bytes()
    );
}
