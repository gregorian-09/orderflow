//! Public signal-to-execution journeys, including final queued dispatch fencing.
//!
//! Test cases include
//! `signal_to_oms_requires_current_epoch_and_rejections_preserve_order_side_effects`,
//! `invalidation_covers_scoped_quality_batches_global_reconnect_staleness_and_stop`,
//! `queued_pre_recovery_intent_is_rechecked_by_the_execution_worker`,
//! `callback_revocation_and_unwind_cannot_publish_a_fresh_signal`. The file is grouped under
//! `crates/of_runtime/tests/safety`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use of_adapters::MockAdapter;
use of_core::{
    AnalyticsSnapshot, DataQualityFlags, Side, SignalSnapshot, SignalState, SymbolId, TradePrint,
};
use of_execution::{
    AllowAllRiskGate, ExecutionEngine, ExecutionEventBuffer, InMemoryJournal, RouteConfig,
    RouteKey, SimExecutionAdapter,
};
use of_execution_core::{
    AmendRequest, CancelRequest, ExecutionSymbol, FixedAscii, OrderPrice, OrderQty, OrderRequest,
    OrderSide, OrderType, RiskLimits, TimeInForce,
};
use of_runtime::{
    readiness::*, Engine, EngineConfig, ExternalFeedPolicy, ManualRuntimeClock,
    SubscriptionBatchPolicy, SubscriptionChange,
};
use of_signals::{SignalGateDecision, SignalModule};
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Arc,
};

struct PermissiveSignal(Arc<AtomicUsize>);
impl SignalModule for PermissiveSignal {
    fn on_analytics(&mut self, _: &AnalyticsSnapshot) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
    fn snapshot(&self) -> SignalSnapshot {
        SignalSnapshot {
            module_id: "test",
            state: SignalState::LongBias,
            confidence_bps: 10_000,
            quality_flags: 0,
            reason: "always".into(),
        }
    }
    fn quality_gate(&self, _: DataQualityFlags) -> SignalGateDecision {
        SignalGateDecision::Pass
    }
}
fn symbol(name: &str) -> SymbolId {
    SymbolId {
        venue: "SIM".into(),
        symbol: name.into(),
    }
}
fn trade(name: &str, seq: u64) -> TradePrint {
    TradePrint {
        symbol: symbol(name),
        price: 100,
        size: 2,
        aggressor_side: Side::Ask,
        sequence: seq,
        ts_exchange_ns: seq,
        ts_recv_ns: seq,
    }
}
fn id<const N: usize>(s: &str) -> FixedAscii<N> {
    FixedAscii::new(s).unwrap()
}
fn route() -> RouteConfig {
    RouteConfig {
        route_id: id("SIM"),
        account_id: id("ACC"),
        symbol: ExecutionSymbol::new("SIM", "ONE").unwrap(),
        enabled: true,
        risk_limits: RiskLimits {
            kill_switch: false,
            max_order_qty: 100,
            max_order_notional: 1_000_000,
            max_open_orders: 10,
            max_open_notional: 10_000_000,
            price_band_ticks: 0,
        },
    }
}
fn order(client: &str) -> OrderRequest {
    OrderRequest {
        client_order_id: id(client),
        account_id: id("ACC"),
        route_id: id("SIM"),
        strategy_id: id("STRAT"),
        symbol: route().symbol,
        side: OrderSide::Buy,
        order_type: OrderType::Limit,
        time_in_force: TimeInForce::Day,
        quantity: OrderQty(10),
        limit_price: OrderPrice(100),
        stop_price: OrderPrice(0),
        ts_exchange_ns: 1,
        ts_recv_ns: 2,
    }
}
fn publish(owner: &ReadinessAuthority, scope: &ReadinessScope, revision: u64) {
    let ticket = owner.begin_recovery(scope).unwrap();
    let proof = ReadinessEvidence::new(
        scope,
        "v1",
        1,
        revision,
        1_000_000_000,
        revision,
        true,
        true,
    )
    .unwrap();
    owner
        .publish(owner.prepare(&ticket, proof).unwrap())
        .unwrap();
}
fn scopes() -> (
    ReadinessAuthority,
    ReadinessScope,
    ReadinessScope,
    Arc<AtomicU64>,
) {
    let clock = Arc::new(AtomicU64::new(100));
    let observed = clock.clone();
    let mut owner = ReadinessAuthority::new(2, move || observed.load(Ordering::Relaxed)).unwrap();
    let mut add = |name| {
        owner
            .add_scope(ReadinessScopeDefinition::new("feed", "p", "SIM", name, "v1").unwrap())
            .unwrap()
    };
    let one = add("ONE");
    let two = add("TWO");
    (owner, one, two, clock)
}
fn runtime(calls: Arc<AtomicUsize>) -> Engine<MockAdapter, PermissiveSignal> {
    Engine::new(
        EngineConfig {
            enable_persistence: false,
            audit_log_path: String::new(),
            ..EngineConfig::default()
        },
        MockAdapter::default(),
        PermissiveSignal(calls),
    )
    .with_clock(ManualRuntimeClock::new(0))
}

#[test]
fn signal_to_oms_requires_current_epoch_and_rejections_preserve_order_side_effects() {
    let (owner, one, two, clock) = scopes();
    let calls = Arc::new(AtomicUsize::new(0));
    let mut md = runtime(calls.clone());
    md.configure_consumer_gate(&[(symbol("ONE"), one.clone()), (symbol("TWO"), two.clone())])
        .unwrap();
    md.start().unwrap();
    md.mark_market_data_ready().unwrap();
    md.ingest_trade(trade("ONE", 1), DataQualityFlags::NONE)
        .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    assert!(md.analytics_snapshot(&symbol("ONE")).is_some());
    assert_eq!(
        md.signal_snapshot(&symbol("ONE")).unwrap().state,
        SignalState::Blocked
    );
    publish(&owner, &one, 1);
    publish(&owner, &two, 1);
    md.ingest_trade(trade("ONE", 2), DataQualityFlags::NONE)
        .unwrap();
    md.ingest_trade(trade("TWO", 1), DataQualityFlags::NONE)
        .unwrap();
    let signal = md.readiness_signal_snapshot(&symbol("ONE")).unwrap();
    assert_eq!(signal.signal.state, SignalState::LongBias);
    let r = route();
    let key = RouteKey::new(r.route_id, r.account_id, r.symbol);
    let mut exec = ExecutionEngine::new(
        SimExecutionAdapter::default().with_partial_fill(true),
        AllowAllRiskGate,
        InMemoryJournal::default(),
        vec![r],
    );
    assert!(exec.configure_consumer_gate(&[]).is_err());
    exec.configure_consumer_gate(&[(key, one.clone())]).unwrap();
    exec.start().unwrap();
    let mut out = ExecutionEventBuffer::with_capacity(16);
    assert!(exec.submit(order("missing"), &mut out).is_err());
    assert!(exec.journal().records().is_empty());
    assert!(out.is_empty());
    exec.submit_with_readiness(order("first"), signal.stamp.clone(), &mut out)
        .unwrap();
    let count = exec.journal().records().len();
    let outputs = out.len();
    one.revoke().unwrap();
    assert!(exec.runbook_snapshot().new_submissions_blocked);
    assert_eq!(exec.runbook_snapshot().available_route_count, 0);
    assert!(md.readiness_signal_snapshot(&symbol("ONE")).is_err());
    assert_eq!(
        md.signal_snapshot(&symbol("ONE")).unwrap().state,
        SignalState::Blocked
    );
    assert!(md.signal_explanation_json(&symbol("ONE")).is_none());
    assert!(md.readiness_signal_snapshot(&symbol("TWO")).is_ok());
    assert!(exec
        .submit_with_readiness(order("closed"), signal.stamp.clone(), &mut out)
        .is_err());
    assert_eq!(exec.journal().records().len(), count);
    assert_eq!(out.len(), outputs);
    assert!(exec.order_state(&id("closed")).is_none());
    publish(&owner, &one, 2);
    assert!(md.readiness_signal_snapshot(&symbol("ONE")).is_err());
    assert!(exec
        .submit_with_readiness(order("old"), signal.stamp, &mut out)
        .is_err());
    md.ingest_trade(trade("ONE", 3), DataQualityFlags::NONE)
        .unwrap();
    let fresh = md.readiness_signal_snapshot(&symbol("ONE")).unwrap();
    exec.submit_with_readiness(order("fresh"), fresh.stamp.clone(), &mut out)
        .unwrap();
    let amend = AmendRequest {
        client_order_id: id("amend"),
        orig_client_order_id: id("fresh"),
        account_id: id("ACC"),
        route_id: id("SIM"),
        symbol: r.symbol,
        quantity: OrderQty(8),
        limit_price: OrderPrice(101),
        venue_order_id: Default::default(),
        ts_recv_ns: 4,
    };
    let accepted_amend = AmendRequest {
        client_order_id: id("replace"),
        orig_client_order_id: id("first"),
        ..amend
    };
    exec.amend_with_readiness(accepted_amend, fresh.stamp.clone(), &mut out)
        .unwrap();
    assert_eq!(exec.metrics().amended, 1);
    clock.store(1_000_000_000, Ordering::Relaxed);
    let count = exec.journal().records().len();
    let outputs = out.len();
    assert!(exec
        .amend_with_readiness(amend, fresh.stamp, &mut out)
        .is_err());
    assert_eq!(
        exec.last_readiness_rejection(),
        Some(ReadinessError::Expired)
    );
    assert_eq!(exec.journal().records().len(), count);
    assert_eq!(out.len(), outputs);
    exec.cancel(
        CancelRequest {
            client_order_id: id("cancel"),
            orig_client_order_id: id("fresh"),
            account_id: id("ACC"),
            route_id: id("SIM"),
            symbol: r.symbol,
            venue_order_id: Default::default(),
            ts_recv_ns: 6,
        },
        &mut out,
    )
    .unwrap();
    assert!(exec.journal().records().len() > count);
}

#[test]
fn invalidation_covers_scoped_quality_batches_global_reconnect_staleness_and_stop() {
    let (owner, one, two, _) = scopes();
    let clock = ManualRuntimeClock::new(0);
    let mut md = runtime(Arc::default()).with_clock(clock.clone());
    assert!(md
        .configure_consumer_gate(&[(symbol("TWO"), one.clone())])
        .is_err());
    md.configure_consumer_gate(&[(symbol("ONE"), one.clone()), (symbol("TWO"), two.clone())])
        .unwrap();
    md.start().unwrap();
    publish(&owner, &one, 1);
    publish(&owner, &two, 1);
    md.ingest_trade(trade("ONE", 1), DataQualityFlags::SEQUENCE_GAP)
        .unwrap();
    assert!(one.admit(ReadinessAction::Order).is_err());
    assert!(two.admit(ReadinessAction::Order).is_ok());
    publish(&owner, &one, 2);
    let plan = md
        .prepare_subscription_batch(
            &[SubscriptionChange::Unsubscribe(symbol("ONE"))],
            SubscriptionBatchPolicy::StopOnError,
        )
        .unwrap();
    md.apply_subscription_batch(plan).unwrap();
    assert!(one.admit(ReadinessAction::Order).is_err());
    assert!(two.admit(ReadinessAction::Order).is_ok());
    publish(&owner, &one, 3);
    md.set_external_reconnecting(true).unwrap();
    assert!(one.admit(ReadinessAction::Order).is_err());
    assert!(two.admit(ReadinessAction::Order).is_err());
    md.set_external_reconnecting(false).unwrap();
    publish(&owner, &one, 4);
    publish(&owner, &two, 2);
    md.configure_external_feed(ExternalFeedPolicy {
        stale_after_ms: 1,
        enforce_sequence: false,
    })
    .unwrap();
    md.ingest_trade(trade("ONE", 2), DataQualityFlags::NONE)
        .unwrap();
    clock.set_now_ns(1_000_001);
    md.external_health_tick().unwrap();
    assert!(one.admit(ReadinessAction::Order).is_err());
    assert!(two.admit(ReadinessAction::Order).is_err());
    publish(&owner, &one, 5);
    md.stop();
    assert!(one.admit(ReadinessAction::Order).is_err());
}

#[test]
fn queued_pre_recovery_intent_is_rechecked_by_the_execution_worker() {
    use of_execution::{
        ConcurrentExecutionConfig, ConcurrentExecutionEngine, ExecutionCommand, ExecutionJournal,
        ExecutionResult, JournalCommandKind, JournalRecord,
    };
    use of_execution_core::{ClientOrderId, ExecutionEvent};
    use std::{sync::mpsc, time::Duration};
    struct PausedJournal {
        journal: InMemoryJournal,
        entered: mpsc::SyncSender<()>,
        release: Option<mpsc::Receiver<()>>,
    }
    impl ExecutionJournal for PausedJournal {
        fn record_command(
            &mut self,
            kind: JournalCommandKind,
            id: ClientOrderId,
            ts: u64,
        ) -> ExecutionResult<()> {
            if let Some(release) = self.release.take() {
                self.entered.send(()).unwrap();
                release.recv_timeout(Duration::from_secs(10)).unwrap();
            }
            self.journal.record_command(kind, id, ts)
        }
        fn record_event(&mut self, event: &ExecutionEvent) -> ExecutionResult<()> {
            self.journal.record_event(event)
        }
        fn replay(&self, out: &mut Vec<JournalRecord>) -> ExecutionResult<usize> {
            self.journal.replay(out)
        }
    }
    let (owner, scope, _, _) = scopes();
    publish(&owner, &scope, 1);
    let old = scope.admit(ReadinessAction::Signal).unwrap().stamp();
    let (entered_tx, entered_rx) = mpsc::sync_channel(1);
    let (release_tx, release_rx) = mpsc::sync_channel(1);
    let r = route();
    let mut engine = ExecutionEngine::new(
        SimExecutionAdapter::default(),
        AllowAllRiskGate,
        PausedJournal {
            journal: InMemoryJournal::default(),
            entered: entered_tx,
            release: Some(release_rx),
        },
        vec![r],
    );
    engine
        .configure_consumer_gate(&[(
            RouteKey::new(r.route_id, r.account_id, r.symbol),
            scope.clone(),
        )])
        .unwrap();
    let mut worker = ConcurrentExecutionEngine::spawn(
        engine,
        ConcurrentExecutionConfig {
            command_capacity: 4,
            report_capacity: 4,
            event_buffer_capacity: 8,
        },
    )
    .unwrap();
    let sender = worker.command_sender();
    sender
        .send_with_readiness(ExecutionCommand::Submit(order("admitted")), old.clone())
        .unwrap();
    entered_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    sender
        .try_send_with_readiness(ExecutionCommand::Submit(order("queued")), old)
        .unwrap();
    publish(&owner, &scope, 2); // Revocation/publication must not deadlock on the blocked journal callback.
    let fresh = scope.admit(ReadinessAction::Signal).unwrap().stamp();
    sender
        .send_with_readiness(ExecutionCommand::Submit(order("new")), fresh)
        .unwrap();
    release_tx.send(()).unwrap();
    let first = worker.recv_report_timeout(Duration::from_secs(10)).unwrap();
    let stale = worker.recv_report_timeout(Duration::from_secs(10)).unwrap();
    let current = worker.recv_report_timeout(Duration::from_secs(10)).unwrap();
    assert!(first.result.is_ok());
    assert!(stale.result.is_err());
    assert!(stale.events.is_empty());
    assert!(current.result.is_ok());
    assert_eq!(current.events.as_slice()[0].client_order_id, id("new"));
    worker.request_stop().unwrap();
    worker.join().unwrap();
}

#[test]
fn callback_revocation_and_unwind_cannot_publish_a_fresh_signal() {
    struct Callback {
        scope: ReadinessScope,
        panic: bool,
    }
    impl SignalModule for Callback {
        fn on_analytics(&mut self, _: &AnalyticsSnapshot) {
            if self.panic {
                panic!("signal callback failed");
            }
            self.scope.revoke().unwrap();
        }
        fn snapshot(&self) -> SignalSnapshot {
            PermissiveSignal(Arc::default()).snapshot()
        }
        fn quality_gate(&self, _: DataQualityFlags) -> SignalGateDecision {
            SignalGateDecision::Pass
        }
    }
    for panic in [false, true] {
        let (owner, scope, _, _) = scopes();
        let mut md = Engine::new(
            EngineConfig {
                enable_persistence: false,
                audit_log_path: String::new(),
                ..EngineConfig::default()
            },
            MockAdapter::default(),
            Callback {
                scope: scope.clone(),
                panic,
            },
        )
        .with_clock(ManualRuntimeClock::new(0));
        md.configure_consumer_gate(&[(symbol("ONE"), scope.clone())])
            .unwrap();
        md.start().unwrap();
        publish(&owner, &scope, 1);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            md.ingest_trade(trade("ONE", 1), DataQualityFlags::NONE)
        }));
        assert_eq!(result.is_err(), panic);
        assert!(scope.admit(ReadinessAction::Order).is_err());
        assert!(md.readiness_signal_snapshot(&symbol("ONE")).is_err());
    }
}
