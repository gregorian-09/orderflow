//! Hostile complete checkpoints and exhaustion of private monotonic fences.
//!
//! Test cases include `snapshot_reset_repairs_poisoned_model_without_evaluating_its_observations`,
//! `exhausted_closure_and_observation_generations_never_wrap_or_reopen`,
//! `compatible_native_frames_cannot_expand_leaf_symbols_book_or_profile`,
//! `failed_native_registration_does_not_revoke_existing_or_offered_host_gates`, among related
//! boundary cases. The file is grouped under `crates/of_runtime/src/isolation/testing`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_core::{BookAction, Side};
use of_readiness::{
    ReadinessAction, ReadinessAuthority, ReadinessEvidence, ReadinessScopeDefinition,
};
use of_signals::DeltaMomentumSignal;

fn setup(
    started: bool,
) -> (
    IsolatedRuntime<DeltaMomentumSignal>,
    IsolationSource,
    IsolationPartition,
    IsolationScope,
    ReadinessAuthority,
) {
    let limits = IsolationScopeLimits::new(4, 2, 2, 4, 100).unwrap();
    let budget = limits
        .reservation()
        .multiplied(2)
        .unwrap()
        .with_work_per_drain(16)
        .unwrap();
    let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(10_000)).unwrap();
    let source = runtime.add_source("source", budget).unwrap();
    let partition = runtime.add_partition(&source, "partition", budget).unwrap();
    let mut authority = ReadinessAuthority::new(2, || 100).unwrap();
    let gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("source", "partition", "TEST", "A", "pinned").unwrap(),
        )
        .unwrap();
    let scope = runtime
        .add_scope(
            &partition,
            gate,
            DeltaMomentumSignal::new(1),
            limits,
            [1; 32],
        )
        .unwrap();
    if started {
        runtime.start().unwrap();
    }
    (runtime, source, partition, scope, authority)
}
fn trade(symbol: SymbolId, sequence: u64, price: i64) -> TradePrint {
    TradePrint {
        symbol,
        sequence,
        price,
        size: 1,
        aggressor_side: Side::Ask,
        ts_exchange_ns: sequence,
        ts_recv_ns: sequence,
    }
}
fn publish(authority: &ReadinessAuthority, gate: &ReadinessScope) {
    let ticket = authority.begin_recovery(gate).unwrap();
    let evidence = ReadinessEvidence::new(gate, "pinned", 1, 1, 10_000, 1, true, true).unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence).unwrap())
        .unwrap();
}

#[test]
fn snapshot_reset_repairs_poisoned_model_without_evaluating_its_observations() {
    use of_signals::VolumeImbalanceSignal;
    let limits = IsolationScopeLimits::new(4, 2, 2, 4, 100).unwrap();
    let budget = limits.reservation();
    let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(10)).unwrap();
    let source = runtime.add_source("source", budget).unwrap();
    let partition = runtime.add_partition(&source, "partition", budget).unwrap();
    let mut authority = ReadinessAuthority::new(1, || 100).unwrap();
    let gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("source", "partition", "TEST", "A", "pinned").unwrap(),
        )
        .unwrap();
    let handle = runtime
        .add_scope(
            &partition,
            gate,
            VolumeImbalanceSignal::new(17),
            limits,
            [1; 32],
        )
        .unwrap();
    runtime.start().unwrap();
    let ticket = runtime.pause_scope(&handle).unwrap();
    let engine = &mut runtime.scopes[0].engine;
    engine
        .domain
        .signal_module
        .on_analytics(&AnalyticsSnapshot {
            buy_volume: i64::MAX,
            sell_volume: i64::MIN,
            ..AnalyticsSnapshot::default()
        });
    engine.checkpoint_control.as_mut().unwrap().poisoned = true;
    assert!(engine.domain.signal_module.try_native_checkpoint().is_err());
    let snapshot = BookSnapshot {
        symbol: runtime.scopes[0].symbol.clone(),
        bids: vec![],
        asks: vec![],
        last_sequence: 7,
        ts_exchange_ns: 0,
        ts_recv_ns: 100,
    };
    let plan = runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &snapshot,
            IsolationSnapshotResetBoundary::new(MarketDataWalSequence(10), 0).unwrap(),
            &[],
            MarketDataWalSequence(10),
        )
        .unwrap();
    assert!(runtime.scopes[0]
        .engine
        .domain
        .signal_module
        .try_native_checkpoint()
        .is_err());
    runtime.commit_scope_snapshot_reset(plan).unwrap();
    let restored = runtime.scopes[0]
        .engine
        .domain
        .signal_module
        .try_native_checkpoint()
        .unwrap();
    let expected = VolumeImbalanceSignal::new(17)
        .try_native_checkpoint()
        .unwrap();
    assert_eq!(restored.payload, expected.payload);
    assert_eq!(restored.config_hash, expected.config_hash);
    assert!(
        !runtime.scopes[0]
            .engine
            .checkpoint_control
            .as_ref()
            .unwrap()
            .poisoned
    );
}

#[test]
fn exhausted_closure_and_observation_generations_never_wrap_or_reopen() {
    for kind in 0..3 {
        let (mut runtime, source, partition, handle, _) = setup(true);
        match kind {
            0 => runtime.scopes[0].epoch = u64::MAX - 1,
            1 => runtime.sources[0].epoch = u64::MAX - 1,
            _ => runtime.scopes[0].observations = u64::MAX - 1,
        }
        match kind {
            0 => assert_eq!(
                runtime.pause_scope(&handle).unwrap_err(),
                IsolationError::StaleRecovery
            ),
            1 => {
                runtime.pause_source(&source).unwrap();
                assert_eq!(
                    runtime.resume_source(&source),
                    Err(IsolationError::StaleRecovery)
                );
            }
            _ => {
                let event = RawEvent::Trade(trade(runtime.scopes[0].symbol.clone(), 1, 100));
                assert_eq!(
                    runtime.enqueue(&handle, &event, DataQualityFlags::NONE),
                    Err(IsolationError::Capacity)
                );
            }
        }
        assert_eq!(
            runtime.recovery_ticket(&handle).unwrap_err(),
            IsolationError::StaleRecovery
        );
        runtime.pause_partition(&partition).unwrap();
        runtime.resume_partition(&partition).unwrap();
        assert_eq!(runtime.scopes[0].state, IsolationState::Paused);
        assert!(runtime.recovery_ticket(&handle).is_err());
    }
}

#[test]
fn compatible_native_frames_cannot_expand_leaf_symbols_book_or_profile() {
    let (mut runtime, _, _, handle, _) = setup(true);
    let symbol = runtime.scopes[0].symbol.clone();
    runtime
        .enqueue(
            &handle,
            &RawEvent::Trade(trade(symbol.clone(), 1, 100)),
            DataQualityFlags::NONE,
        )
        .unwrap();
    runtime.drain(1).unwrap();
    let prefix = runtime
        .capture_scope_checkpoint(&handle, MarketDataWalSequence(1))
        .unwrap();
    let ticket = runtime.pause_scope(&handle).unwrap();
    let before = runtime.scope_snapshot(&handle).unwrap();
    for kind in 0..3 {
        let scope = &runtime.scopes[0];
        let mut rogue = native::build(
            DeltaMomentumSignal::new(1),
            &scope.gate,
            &symbol,
            scope.limits,
            [1; 32],
            Arc::new(ManualRuntimeClock::new(10_000)),
        )
        .unwrap();
        // An untrusted producer may encode a valid broader runtime frame;
        // the target's single-symbol policy must still reject it before use.
        rogue.checkpoint_control.as_mut().unwrap().limits = RuntimeCheckpointLimits::default();
        rogue.started = true;
        rogue
            .ingest_trade(trade(symbol.clone(), 1, 100), DataQualityFlags::NONE)
            .unwrap();
        if kind == 0 {
            rogue
                .ingest_trade(
                    trade(
                        SymbolId {
                            venue: "TEST".into(),
                            symbol: "FOREIGN".into(),
                        },
                        1,
                        100,
                    ),
                    DataQualityFlags::NONE,
                )
                .unwrap();
        } else if kind == 1 {
            for level in 0..3 {
                rogue
                    .ingest_book(
                        BookUpdate {
                            symbol: symbol.clone(),
                            side: Side::Bid,
                            level,
                            price: 100 - i64::from(level),
                            size: 1,
                            action: BookAction::Upsert,
                            sequence: u64::from(level) + 1,
                            ts_exchange_ns: 1,
                            ts_recv_ns: 1,
                        },
                        DataQualityFlags::NONE,
                    )
                    .unwrap();
            }
        } else {
            for sequence in 2..=3 {
                rogue
                    .ingest_trade(
                        trade(symbol.clone(), sequence, 99 + sequence as i64),
                        DataQualityFlags::NONE,
                    )
                    .unwrap();
            }
        }
        rogue.mark_market_data_ready().unwrap();
        let frame = rogue
            .capture_runtime_state(MarketDataWalSequence(4))
            .unwrap();
        let expected = if kind == 0 {
            IsolationError::Restore(RuntimeRestoreError::Capacity)
        } else {
            IsolationError::Capacity
        };
        assert_eq!(
            runtime
                .prepare_scope_restore(&ticket, &frame, &[], MarketDataWalSequence(4))
                .unwrap_err(),
            expected
        );
        assert_eq!(runtime.scope_snapshot(&handle).unwrap(), before);
        assert_eq!(
            runtime.scopes[0]
                .engine
                .capture_runtime_state(MarketDataWalSequence(1))
                .unwrap()
                .as_bytes(),
            prefix.as_bytes()
        );
    }
}

#[test]
fn failed_native_registration_does_not_revoke_existing_or_offered_host_gates() {
    let (mut runtime, _, partition, _, mut authority) = setup(false);
    let existing = runtime.scopes[0].gate.clone();
    let offered = authority
        .add_scope(
            ReadinessScopeDefinition::new("source", "partition", "TEST", "B", "pinned").unwrap(),
        )
        .unwrap();
    publish(&authority, &existing);
    publish(&authority, &offered);
    let old = existing.admit(ReadinessAction::Order).unwrap().stamp();
    let proposed = offered.admit(ReadinessAction::Order).unwrap().stamp();
    let before = runtime.partition_snapshot(&partition).unwrap();
    assert_eq!(
        runtime
            .add_scope(
                &partition,
                offered.clone(),
                DeltaMomentumSignal::new(-1),
                runtime.scopes[0].limits,
                [2; 32]
            )
            .unwrap_err(),
        IsolationError::Configuration
    );
    assert_eq!(runtime.partition_snapshot(&partition).unwrap(), before);
    assert!(existing.admit_stamp(&old, ReadinessAction::Order).is_ok());
    assert!(offered
        .admit_stamp(&proposed, ReadinessAction::Order)
        .is_ok());
}

#[test]
fn saved_effective_owner_configuration_is_checked_before_any_replay_decode() {
    let (mut runtime, _, _, handle, _) = setup(true);
    let symbol = runtime.scopes[0].symbol.clone();
    runtime
        .enqueue(
            &handle,
            &RawEvent::Trade(trade(symbol.clone(), 1, 100)),
            DataQualityFlags::NONE,
        )
        .unwrap();
    runtime.drain(1).unwrap();
    runtime
        .capture_scope_checkpoint(&handle, MarketDataWalSequence(1))
        .unwrap();
    let ticket = runtime.pause_scope(&handle).unwrap();
    let before = runtime.scope_snapshot(&handle).unwrap();
    for kind in 0..3 {
        let scope = &runtime.scopes[0];
        let mut rogue = native::build(
            DeltaMomentumSignal::new(1),
            &scope.gate,
            &symbol,
            scope.limits,
            [1; 32],
            Arc::new(ManualRuntimeClock::new(10_000)),
        )
        .unwrap();
        rogue.started = true;
        rogue
            .ingest_trade(trade(symbol.clone(), 1, 100), DataQualityFlags::NONE)
            .unwrap();
        match kind {
            0 => {
                rogue
                    .domain
                    .vpin_trackers
                    .insert(symbol.clone(), VpinTracker::new(1, 4));
            }
            1 => {
                rogue
                    .domain
                    .event_trackers
                    .insert(symbol.clone(), BookEventTracker::new(5));
            }
            _ => {
                rogue.domain.classifiers.insert(
                    symbol.clone(),
                    TradeClassifier::with_weights(of_core::ClassifierWeights {
                        tick_weight: 1.0,
                        quote_weight: 0.0,
                        lee_ready_weight: 0.0,
                    }),
                );
            }
        }
        rogue.mark_market_data_ready().unwrap();
        let frame = rogue
            .capture_runtime_state(MarketDataWalSequence(1))
            .unwrap();
        // The malformed record would report Replay if decoded first. Effective
        // native configuration must be rejected before replay processing starts.
        let malformed = MarketDataWalRecord::new(
            MarketDataWalSequence(2),
            of_persist::MarketDataWalRecordKind::TradePrint,
            2,
            2,
            2,
            2,
            Vec::new(),
        );
        assert_eq!(
            runtime
                .prepare_scope_restore(&ticket, &frame, &[malformed], MarketDataWalSequence(2))
                .unwrap_err(),
            IsolationError::Restore(RuntimeRestoreError::Configuration)
        );
        assert_eq!(runtime.scope_snapshot(&handle).unwrap(), before);
    }
}
