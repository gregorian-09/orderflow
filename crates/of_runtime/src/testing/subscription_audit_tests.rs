//! Native audit admission and post-action failure journeys.
//!
//! Test cases include `admission_failure_preserves_engine_state_and_unsubmitted_plans`,
//! `post_action_audit_failure_reports_applied_commands_for_both_policies`,
//! `reload_invalidates_plans_and_legacy_audit_preserves_escaped_symbols`. The file is grouped under
//! `crates/of_runtime/src/testing` beside `tests`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;
use crate::engine::AuditLog;
use of_adapters::{AdapterHealth, AdapterResult, RawEvent};
use of_signals::DeltaMomentumSignal;
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "orderflow-subscription-audit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn audit_path(&self) -> PathBuf {
        self.0.join("audit.log")
    }
    fn engine(&self, sabotage: bool) -> (Engine<Adapter, DeltaMomentumSignal>, Arc<AtomicUsize>) {
        let cfg = super::super::EngineConfig {
            audit_log_path: self.audit_path().to_str().unwrap().into(),
            ..super::super::EngineConfig::default()
        };
        let audit = AuditLog::new(
            &cfg.audit_log_path,
            cfg.audit_max_bytes,
            cfg.audit_max_files,
            cfg.audit_redact_tokens.clone(),
        )
        .unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let adapter = Adapter {
            calls: calls.clone(),
            sabotage: sabotage.then(|| self.audit_path()),
        };
        (
            Engine::new(cfg, adapter, DeltaMomentumSignal::new(100)).with_audit(Some(audit)),
            calls,
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
struct Adapter {
    calls: Arc<AtomicUsize>,
    sabotage: Option<PathBuf>,
}
impl MarketDataAdapter for Adapter {
    fn connect(&mut self) -> AdapterResult<()> {
        Ok(())
    }
    fn subscribe(&mut self, _: SubscribeReq) -> AdapterResult<()> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if let Some(path) = self.sabotage.take() {
            fs::remove_file(&path).unwrap();
            fs::create_dir(&path).unwrap();
        }
        Ok(())
    }
    fn unsubscribe(&mut self, _: SymbolId) -> AdapterResult<()> {
        Ok(())
    }
    fn poll(&mut self, _: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        Ok(0)
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth::default()
    }
}
fn change(name: &str) -> SubscriptionChange {
    SubscriptionChange::Subscribe(SubscribeReq {
        symbol: SymbolId {
            venue: "TEST".into(),
            symbol: name.into(),
        },
        depth_levels: 5,
    })
}

#[test]
fn admission_failure_preserves_engine_state_and_unsubmitted_plans() {
    let fixture = Fixture::new();
    let (mut engine, calls) = fixture.engine(false);
    let changes = [change("A")];
    let plan = engine
        .prepare_subscription_batch(&changes, SubscriptionBatchPolicy::StopOnError)
        .unwrap();
    let retry = engine
        .prepare_subscription_batch(&changes, SubscriptionBatchPolicy::StopOnError)
        .unwrap();
    let state = engine.state_hash();
    fs::create_dir(fixture.audit_path()).unwrap();
    assert!(matches!(
        engine.apply_subscription_batch(plan),
        Err(SubscriptionBatchError::AuditAdmission(_))
    ));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    assert_eq!(engine.state_hash(), state);
    let noop = engine
        .prepare_subscription_batch(&[], SubscriptionBatchPolicy::StopOnError)
        .unwrap();
    assert!(!engine
        .apply_subscription_batch(noop)
        .unwrap()
        .audit_recorded());
    fs::remove_dir(fixture.audit_path()).unwrap();
    assert!(engine
        .apply_subscription_batch(retry)
        .unwrap()
        .audit_recorded());
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}

#[test]
fn post_action_audit_failure_reports_applied_commands_for_both_policies() {
    for policy in [
        SubscriptionBatchPolicy::StopOnError,
        SubscriptionBatchPolicy::ContinueOnError,
    ] {
        let fixture = Fixture::new();
        let (mut engine, calls) = fixture.engine(true);
        let plan = engine
            .prepare_subscription_batch(&[change("A"), change("B")], policy)
            .unwrap();
        let report = engine.apply_subscription_batch(plan).unwrap();
        assert!(report.audit_recorded());
        assert!(matches!(
            report.results()[0].outcome(),
            SubscriptionOutcome::AppliedAuditFailed(_)
        ));
        if policy == SubscriptionBatchPolicy::StopOnError {
            assert!(matches!(
                report.results()[1].outcome(),
                SubscriptionOutcome::NotAttempted
            ));
            assert_eq!(calls.load(Ordering::Relaxed), 1);
        } else {
            assert!(matches!(
                report.results()[1].outcome(),
                SubscriptionOutcome::AppliedAuditFailed(_)
            ));
            assert_eq!(calls.load(Ordering::Relaxed), 2);
        }
    }
}

#[test]
fn reload_invalidates_plans_and_legacy_audit_preserves_escaped_symbols() {
    let fixture = Fixture::new();
    let (mut engine, calls) = fixture.engine(false);
    let plan = engine
        .prepare_subscription_batch(&[change("A")], SubscriptionBatchPolicy::StopOnError)
        .unwrap();
    let mut cfg = engine.configuration().clone();
    cfg.audit_max_files += 1;
    let reload = engine.prepare_config_reload(cfg).unwrap();
    engine.apply_config_reload(reload).unwrap();
    assert!(matches!(
        engine.apply_subscription_batch(plan),
        Err(SubscriptionBatchError::InvalidatedPlan)
    ));
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let name = "A\"\\\nΩ";
    engine.subscribe(change(name).symbol().clone(), 0).unwrap();
    let text = fs::read_to_string(fixture.audit_path()).unwrap();
    let last: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(last["event"], "subscription_added");
    assert_eq!(last["details"]["symbol"], name);
    assert_eq!(last["details"]["depth_levels"], 0);
}
