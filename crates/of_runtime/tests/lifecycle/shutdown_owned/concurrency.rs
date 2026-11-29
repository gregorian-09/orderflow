//! Cancellation, deadlines and destruction across actual owned worker threads.
//!
//! Test cases include
//! `cancelled_blocking_callback_remains_pending_and_cannot_apply_its_late_batch`,
//! `dropping_a_pending_task_detaches_without_waiting_and_requests_cancellation`,
//! `deadline_returns_an_unfinished_report_while_a_source_callback_is_blocked`,
//! `immediate_deadline_admits_no_source_callback_and_stopped_engines_stay_stopped`, among related
//! boundary cases. The file is grouped under `crates/of_runtime/tests/lifecycle/shutdown_owned`
//! beside `durability`, `support`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use super::*;

#[test]
fn cancelled_blocking_callback_remains_pending_and_cannot_apply_its_late_batch() {
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, blocked) = mpsc::sync_channel(1);
    let (mut engine, released, _) = engine(vec![Step::Block(entered, blocked, vec![trade(1)])]);
    let (authority, gate) = gated(&mut engine);
    engine.start().unwrap();
    open(&authority, &gate);
    let mut task = engine.shutdown_owned(policy(3, 10)).unwrap();
    seen.recv_timeout(Duration::from_secs(3)).unwrap();
    let report = task.wait(Duration::ZERO);
    assert!(!report.worker_finished && !report.engine_released);
    assert_eq!(report.phase, RuntimeShutdownPhase::Draining);
    task.cancellation_token().cancel();
    let cancelled = task.wait(Duration::from_secs(10));
    assert_eq!(cancelled.reason, RuntimeShutdownReason::Cancelled);
    assert!(!cancelled.worker_finished);
    assert!(!released.load(Ordering::SeqCst));
    assert!(gate.admit(ReadinessAction::Order).is_err());
    release.send(()).unwrap();
    let report = finish(&mut task);
    assert_eq!(report.reason, RuntimeShutdownReason::Cancelled);
    assert_eq!(
        (
            report.observed_events,
            report.applied_events,
            report.unconfirmed_events
        ),
        (1, 0, 1)
    );
    assert!(report.engine_released);
}

#[test]
fn dropping_a_pending_task_detaches_without_waiting_and_requests_cancellation() {
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, blocked) = mpsc::sync_channel(1);
    let (mut engine, released, _) = engine(vec![Step::Block(entered, blocked, vec![])]);
    engine.start().unwrap();
    let task = engine.shutdown_owned(policy(3, 10)).unwrap();
    seen.recv_timeout(Duration::from_secs(3)).unwrap();
    let token = task.cancellation_token();
    drop(task);
    assert!(token.is_cancelled());
    assert!(!released.load(Ordering::SeqCst));
    release.send(()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !released.load(Ordering::SeqCst) {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
}

#[cfg(not(miri))] // Real monotonic deadline; the Miri suite uses immediate expiry.
#[test]
fn deadline_returns_an_unfinished_report_while_a_source_callback_is_blocked() {
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, blocked) = mpsc::sync_channel(1);
    let (mut source, released, _) = engine(vec![Step::Block(entered, blocked, vec![trade(1)])]);
    source.start().unwrap();
    let mut task = source
        .shutdown_owned(RuntimeShutdownPolicy::new(Duration::from_secs(1), 3, 10).unwrap())
        .unwrap();
    match seen.recv_timeout(Duration::from_secs(3)) {
        Ok(()) => {
            let report = task.wait(Duration::from_secs(2));
            assert_eq!(report.reason, RuntimeShutdownReason::TimedOut);
            assert_eq!(report.phase, RuntimeShutdownPhase::Draining);
            assert!(!report.worker_finished && !report.engine_released);
            assert!(!released.load(Ordering::SeqCst));
            release.send(()).unwrap();
            let report = finish(&mut task);
            assert_eq!(report.reason, RuntimeShutdownReason::TimedOut);
            assert_eq!((report.observed_events, report.applied_events), (1, 0));
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            // If OS scheduling consumed the entire deadline before the worker
            // began, it must skip polling rather than invoke an expired callback.
            let report = finish(&mut task);
            assert_eq!(report.reason, RuntimeShutdownReason::TimedOut);
            assert_eq!(report.polls, 0);
        }
        Err(error) => panic!("worker neither entered nor expired: {error}"),
    }
}

#[test]
fn immediate_deadline_admits_no_source_callback_and_stopped_engines_stay_stopped() {
    let (mut engine, released, polls) = engine(vec![Step::Panic]);
    engine.start().unwrap();
    let report = finish(
        &mut engine
            .shutdown_owned(RuntimeShutdownPolicy::new(Duration::ZERO, 1, 1).unwrap())
            .unwrap(),
    );
    assert_eq!(report.reason, RuntimeShutdownReason::TimedOut);
    assert_eq!(polls.load(Ordering::SeqCst), 0);
    assert!(released.load(Ordering::SeqCst));
    let (engine, _, polls) = self::engine(vec![Step::Panic]);
    let report = finish(&mut engine.shutdown_owned(policy(1, 1)).unwrap());
    assert_eq!(report.reason, RuntimeShutdownReason::NotRunning);
    assert_eq!(polls.load(Ordering::SeqCst), 0);
}

#[test]
fn native_clock_and_destructor_panics_are_reported_after_owned_release_attempts() {
    struct Clock(Arc<AtomicBool>);
    impl RuntimeClock for Clock {
        fn now_ns(&self) -> u64 {
            assert!(!self.0.load(Ordering::SeqCst), "native clock failed");
            100
        }
    }
    let flag = Arc::new(AtomicBool::new(false));
    let (source, released, _) = engine(vec![Step::Events(vec![trade(1)])]);
    let mut source = source.with_clock(Clock(flag.clone()));
    source.start().unwrap();
    flag.store(true, Ordering::SeqCst);
    let report = finish(&mut source.shutdown_owned(policy(3, 10)).unwrap());
    assert_eq!(report.failure, Some(RuntimeShutdownFailure::CallbackPanic));
    assert_eq!(
        (
            report.observed_events,
            report.applied_events,
            report.unconfirmed_events
        ),
        (1, 0, 1)
    );
    assert!(report.engine_released && released.load(Ordering::SeqCst));
    let (mut source, released, _) = engine(vec![Step::DropPanic]);
    source.start().unwrap();
    let report = finish(&mut source.shutdown_owned(policy(3, 10)).unwrap());
    assert_eq!(report.reason, RuntimeShutdownReason::Failed);
    assert_eq!(report.failure, Some(RuntimeShutdownFailure::DropPanic));
    assert!(!report.engine_released && released.load(Ordering::SeqCst));
}
