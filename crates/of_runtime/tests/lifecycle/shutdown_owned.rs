//! Owned shutdown proves drain/durability and reports unfinished callbacks honestly.
//!
//! Test cases include `budgets_reject_whole_unapplied_batches_and_report_unobserved_eof`,
//! `poll_budget_preserves_confirmed_work_without_claiming_a_complete_drain`,
//! `shutdown_does_not_bypass_the_engines_existing_per_poll_limit`,
//! `adapter_errors_counts_and_panics_never_admit_an_unvalidated_prefix`. The file is grouped under
//! `crates/of_runtime/tests/lifecycle`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use of_adapters::*;
use of_core::*;
use of_persist::*;
use of_runtime::{readiness::*, *};
use of_signals::DeltaMomentumSignal;
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};

#[path = "shutdown_owned/support.rs"]
mod support;
use support::*;
#[path = "shutdown_owned/concurrency.rs"]
mod concurrency;
#[path = "shutdown_owned/durability.rs"]
mod durability;

#[test]
fn budgets_reject_whole_unapplied_batches_and_report_unobserved_eof() {
    let (mut engine, released, _) = engine(vec![Step::Events(vec![trade(1), trade(2), trade(3)])]);
    let (authority, gate) = gated(&mut engine);
    engine.start().unwrap();
    open(&authority, &gate);
    let stamp = gate.admit(ReadinessAction::Order).unwrap().stamp();
    let mut task = engine.shutdown_owned(policy(4, 2)).unwrap();
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_err());
    let report = finish(&mut task);
    assert_eq!(report.reason, RuntimeShutdownReason::BudgetReached);
    assert_eq!(
        (
            report.observed_events,
            report.applied_events,
            report.unconfirmed_events
        ),
        (3, 0, 3)
    );
    assert!(!report.drain_complete);
    assert!(!report.wal_synced);
    assert!(report.engine_released && released.load(Ordering::SeqCst));
}

#[test]
fn poll_budget_preserves_confirmed_work_without_claiming_a_complete_drain() {
    let (mut engine, released, _) = engine(vec![
        Step::Events(vec![trade(1)]),
        Step::Events(vec![trade(2)]),
    ]);
    engine.start().unwrap();
    let report = finish(&mut engine.shutdown_owned(policy(1, 10)).unwrap());
    assert_eq!(report.reason, RuntimeShutdownReason::BudgetReached);
    assert_eq!(
        (report.polls, report.observed_events, report.applied_events),
        (1, 1, 1)
    );
    assert!(!report.drain_complete);
    assert!(released.load(Ordering::SeqCst));
}

#[test]
fn shutdown_does_not_bypass_the_engines_existing_per_poll_limit() {
    let (source, _, _) = engine(vec![Step::Events(vec![trade(1), trade(2)])]);
    let mut source = source.with_max_events_per_poll(Some(1));
    source.start().unwrap();
    let report = finish(&mut source.shutdown_owned(policy(3, 10)).unwrap());
    assert_eq!(report.reason, RuntimeShutdownReason::BudgetReached);
    assert_eq!(
        (
            report.observed_events,
            report.applied_events,
            report.unconfirmed_events
        ),
        (2, 0, 2)
    );
}

#[test]
fn adapter_errors_counts_and_panics_never_admit_an_unvalidated_prefix() {
    for (step, failure, observed) in [
        (
            Step::Error(vec![trade(1), trade(2)]),
            RuntimeShutdownFailure::AdapterPoll,
            2,
        ),
        (Step::WrongCount, RuntimeShutdownFailure::AdapterCount, 1),
        (Step::Panic, RuntimeShutdownFailure::CallbackPanic, 0),
    ] {
        let (mut engine, released, _) = engine(vec![step]);
        engine.start().unwrap();
        let report = finish(&mut engine.shutdown_owned(policy(3, 10)).unwrap());
        assert_eq!(report.reason, RuntimeShutdownReason::Failed);
        assert_eq!(report.failure, Some(failure));
        assert_eq!(report.applied_events, 0);
        assert_eq!(report.observed_events, observed);
        assert!(report.engine_released && released.load(Ordering::SeqCst));
    }
}
