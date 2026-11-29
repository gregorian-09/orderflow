//! Public batch journeys with observable adapter side effects and failures.
//!
//! Test cases include `frozen_mixed_commands_preserve_order_and_zero_depth`,
//! `explicit_partial_success_policies_do_not_hide_adapter_side_effects`,
//! `validation_rejects_entire_plan_before_any_adapter_operation`,
//! `maximum_count_and_component_boundaries_are_accepted`, among related boundary cases. The file is
//! grouped under `crates/of_runtime/tests/subscriptions`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_adapters::{
    AdapterError, AdapterHealth, AdapterResult, MarketDataAdapter, RawEvent, SubscribeReq,
};
use of_core::SymbolId;
use of_runtime::{
    Engine, EngineConfig, SubscriptionBatchError, SubscriptionBatchPolicy as Policy,
    SubscriptionChange as Change, SubscriptionOutcome as Outcome, MAX_SUBSCRIPTION_BATCH_ITEMS,
    MAX_SUBSCRIPTION_COMPONENT_BYTES,
};
use of_signals::DeltaMomentumSignal;
use std::sync::{Arc, Mutex};

type Trace = Arc<Mutex<Vec<(String, Option<u16>)>>>;
struct ObservedAdapter {
    trace: Trace,
}

impl MarketDataAdapter for ObservedAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        Ok(())
    }
    fn subscribe(&mut self, request: SubscribeReq) -> AdapterResult<()> {
        self.trace
            .lock()
            .unwrap()
            .push((request.symbol.symbol.clone(), Some(request.depth_levels)));
        if request.symbol.symbol == "FAIL" {
            // Deliberately fail after a side effect: compensation cannot be inferred.
            Err(AdapterError::Other("failure after submission".into()))
        } else {
            Ok(())
        }
    }
    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        self.trace.lock().unwrap().push((symbol.symbol, None));
        Ok(())
    }
    fn poll(&mut self, _: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        Ok(0)
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth::default()
    }
}

fn symbol(name: &str) -> SymbolId {
    SymbolId {
        venue: "TEST".into(),
        symbol: name.into(),
    }
}
fn subscribe(name: &str, depth_levels: u16) -> Change {
    Change::Subscribe(SubscribeReq {
        symbol: symbol(name),
        depth_levels,
    })
}
fn engine() -> (Engine<ObservedAdapter, DeltaMomentumSignal>, Trace) {
    let trace = Trace::default();
    (
        Engine::new(
            EngineConfig::default(),
            ObservedAdapter {
                trace: trace.clone(),
            },
            DeltaMomentumSignal::new(100),
        )
        .with_clock(of_runtime::ManualRuntimeClock::new(100)),
        trace,
    )
}

#[test]
fn frozen_mixed_commands_preserve_order_and_zero_depth() {
    let (mut engine, trace) = engine();
    let mut input = vec![
        subscribe("A", 0),
        Change::Unsubscribe(symbol("B")),
        subscribe("C", 20),
    ];
    let plan = engine
        .prepare_subscription_batch(&input, Policy::StopOnError)
        .unwrap();
    input.clear();
    assert!(trace.lock().unwrap().is_empty());
    assert_eq!(plan.changes().len(), 3);
    let report = engine.apply_subscription_batch(plan).unwrap();
    assert!(!report.audit_recorded());
    assert_eq!(report.policy(), Policy::StopOnError);
    assert!(report
        .results()
        .iter()
        .all(|item| matches!(item.outcome(), Outcome::Applied)));
    assert_eq!(
        *trace.lock().unwrap(),
        vec![
            ("A".into(), Some(0)),
            ("B".into(), None),
            ("C".into(), Some(20))
        ]
    );
    assert_eq!(report.results()[1].change().symbol().symbol, "B");
}

#[test]
fn explicit_partial_success_policies_do_not_hide_adapter_side_effects() {
    for policy in [Policy::StopOnError, Policy::ContinueOnError] {
        let (mut engine, trace) = engine();
        let changes = [subscribe("A", 5), subscribe("FAIL", 5), subscribe("C", 5)];
        let plan = engine.prepare_subscription_batch(&changes, policy).unwrap();
        let stale = engine.prepare_subscription_batch(&changes, policy).unwrap();
        let report = engine.apply_subscription_batch(plan).unwrap();
        assert_eq!(report.results().len(), 3);
        assert!(matches!(report.results()[0].outcome(), Outcome::Applied));
        assert!(matches!(
            report.results()[1].outcome(),
            Outcome::AdapterFailed(_)
        ));
        match policy {
            Policy::StopOnError => {
                assert!(matches!(
                    report.results()[2].outcome(),
                    Outcome::NotAttempted
                ));
                assert_eq!(trace.lock().unwrap().len(), 2);
            }
            Policy::ContinueOnError => {
                assert!(matches!(report.results()[2].outcome(), Outcome::Applied));
                assert_eq!(trace.lock().unwrap().len(), 3);
            }
            _ => unreachable!(),
        }
        assert!(matches!(
            engine.apply_subscription_batch(stale),
            Err(SubscriptionBatchError::InvalidatedPlan)
        ));
    }
}

#[test]
fn validation_rejects_entire_plan_before_any_adapter_operation() {
    let (engine, trace) = engine();
    let invalid = [subscribe("A", 5), subscribe("  ", 5)];
    assert!(matches!(
        engine.prepare_subscription_batch(&invalid, Policy::StopOnError),
        Err(SubscriptionBatchError::InvalidSymbol(1))
    ));
    let duplicate = [subscribe("A", 5), Change::Unsubscribe(symbol("A"))];
    assert!(matches!(
        engine.prepare_subscription_batch(&duplicate, Policy::StopOnError),
        Err(SubscriptionBatchError::DuplicateSymbol(1))
    ));
    let oversized = [subscribe(
        &"é".repeat(MAX_SUBSCRIPTION_COMPONENT_BYTES / 2 + 1),
        5,
    )];
    assert!(matches!(
        engine.prepare_subscription_batch(&oversized, Policy::StopOnError),
        Err(SubscriptionBatchError::InvalidSymbol(0))
    ));
    let too_many = vec![subscribe("A", 5); MAX_SUBSCRIPTION_BATCH_ITEMS + 1];
    assert!(matches!(
        engine.prepare_subscription_batch(&too_many, Policy::StopOnError),
        Err(SubscriptionBatchError::TooManyItems)
    ));
    assert!(trace.lock().unwrap().is_empty());
}

#[test]
fn maximum_count_and_component_boundaries_are_accepted() {
    let (mut engine, trace) = engine();
    let changes: Vec<_> = (0..MAX_SUBSCRIPTION_BATCH_ITEMS)
        .map(|i| {
            subscribe(
                &format!("{i:0width$}", width = MAX_SUBSCRIPTION_COMPONENT_BYTES),
                5,
            )
        })
        .collect();
    let plan = engine
        .prepare_subscription_batch(&changes, Policy::ContinueOnError)
        .unwrap();
    let report = engine.apply_subscription_batch(plan).unwrap();
    assert_eq!(report.results().len(), MAX_SUBSCRIPTION_BATCH_ITEMS);
    assert_eq!(trace.lock().unwrap().len(), MAX_SUBSCRIPTION_BATCH_ITEMS);
}

#[test]
fn foreign_plans_and_individual_attempts_invalidate_without_repeating_commands() {
    let (mut engine, trace) = engine();
    let (mut other, other_trace) = self::engine();
    let changes = [subscribe("A", 5)];
    let foreign = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    assert!(matches!(
        other.apply_subscription_batch(foreign),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    assert!(other_trace.lock().unwrap().is_empty());
    let stale = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    assert!(engine.subscribe(symbol("FAIL"), 5).is_err());
    assert!(matches!(
        engine.apply_subscription_batch(stale),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    assert_eq!(trace.lock().unwrap().len(), 1);
    let stale = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    engine.unsubscribe(symbol("B")).unwrap();
    assert!(matches!(
        engine.apply_subscription_batch(stale),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    assert_eq!(trace.lock().unwrap().len(), 2);
}

#[test]
fn lifecycle_and_backend_replacement_invalidate_plans_but_noop_does_not() {
    let (mut engine, trace) = engine();
    let changes = [subscribe("A", 5)];
    let old = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    engine.start().unwrap();
    assert!(matches!(
        engine.apply_subscription_batch(old),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    let old = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    engine.stop();
    assert!(matches!(
        engine.apply_subscription_batch(old),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    let old = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    engine = engine.with_persistence(None);
    assert!(matches!(
        engine.apply_subscription_batch(old),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    let valid = engine
        .prepare_subscription_batch(&changes, Policy::StopOnError)
        .unwrap();
    let noop = engine
        .prepare_subscription_batch(&[], Policy::StopOnError)
        .unwrap();
    let report = engine.apply_subscription_batch(noop).unwrap();
    assert!(report.results().is_empty());
    assert!(!report.audit_recorded());
    engine.apply_subscription_batch(valid).unwrap();
    assert_eq!(trace.lock().unwrap().len(), 1);
}
