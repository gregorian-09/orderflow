//! Drain, one owned-WAL barrier, optional native save and final resource release.
//!
//! Key declarations and helpers are `run`, `drain`. The file is grouped under
//! `crates/of_runtime/src/lifecycle/shutdown` beside `contracts`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub(super) fn run<A, S, F>(
    mut engine: Engine<A, S>,
    policy: RuntimeShutdownPolicy,
    deadline: Instant,
    token: TransportCancellation,
    progress: Arc<Progress>,
    finish: F,
) -> RuntimeShutdownReport
where
    A: MarketDataAdapter,
    S: SignalModule,
    F: FnOnce(
        &mut Engine<A, S>,
        Option<MarketDataWalSequence>,
    ) -> Result<Option<RuntimeCheckpointReport>, RuntimeShutdownFailure>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let (reason, failure) = drain(&mut engine, policy, deadline, &token, &progress);
        // No further source/native ingress or user clocks after this transition.
        engine.started = false;
        engine.readiness = RuntimeReadiness::Stopped;
        engine.source_telemetry.cancel_recovery();
        let mut report = progress.snapshot(reason);
        report.failure = failure;
        progress.phase(RuntimeShutdownPhase::WalBarrier);
        let mut anchor = None;
        if let Some(persistence) = &mut engine.market_data_persistence {
            report.wal_rejected_records = persistence.rejected_records;
            report.wal_memory_only = persistence.memory_only;
            if persistence.rejected_records != 0 || persistence.memory_only {
                report
                    .failure
                    .get_or_insert(RuntimeShutdownFailure::WalInputLoss);
            }
            match persistence.owned_writer.take() {
                Some(writer) => match writer.shutdown() {
                    Ok(metrics) => {
                        anchor = Some(
                            metrics
                                .last_synced_sequence
                                .unwrap_or(MarketDataWalSequence(0)),
                        );
                        report.wal_synced = true;
                        report.wal_metrics = Some(metrics);
                    }
                    Err(_) => {
                        report.failure.get_or_insert(RuntimeShutdownFailure::Wal);
                        report.wal_metrics = Some(persistence.producer.metrics());
                    }
                },
                None => {
                    report
                        .failure
                        .get_or_insert(RuntimeShutdownFailure::ExternalWal);
                    report.wal_metrics = Some(persistence.producer.metrics());
                }
            }
        }
        if control_reason(&token, deadline).is_none()
            && report.failure != Some(RuntimeShutdownFailure::Wal)
            && report.failure != Some(RuntimeShutdownFailure::ExternalWal)
        {
            progress.phase(RuntimeShutdownPhase::Checkpoint);
            match finish(&mut engine, anchor) {
                Ok(checkpoint) => report.checkpoint = checkpoint,
                Err(error) => {
                    report.failure.get_or_insert(error);
                }
            }
        }
        if report.failure.is_some() {
            report.reason = RuntimeShutdownReason::Failed;
        }
        if let Some(reason) = control_reason(&token, deadline) {
            report.reason = reason;
        }
        report
    }));
    let mut report = result.unwrap_or_else(|_| {
        let mut report = progress.snapshot(RuntimeShutdownReason::Failed);
        report.failure = Some(RuntimeShutdownFailure::CallbackPanic);
        report
    });
    progress.phase(RuntimeShutdownPhase::Releasing);
    engine.started = false;
    engine.readiness = RuntimeReadiness::Stopped;
    engine.revoke_consumer_scopes();
    // Catch after the earlier unwind has ended, rather than dropping the engine
    // while a source/native panic is still unwinding through it.
    if catch_unwind(AssertUnwindSafe(|| drop(engine))).is_err() {
        report
            .failure
            .get_or_insert(RuntimeShutdownFailure::DropPanic);
        report.reason = RuntimeShutdownReason::Failed;
    } else {
        report.engine_released = true;
    }
    if let Some(reason) = control_reason(&token, deadline) {
        report.reason = reason;
    }
    report
}

fn drain<A: MarketDataAdapter, S: SignalModule>(
    engine: &mut Engine<A, S>,
    policy: RuntimeShutdownPolicy,
    deadline: Instant,
    token: &TransportCancellation,
    progress: &Progress,
) -> (RuntimeShutdownReason, Option<RuntimeShutdownFailure>) {
    if !engine.started {
        return (RuntimeShutdownReason::NotRunning, None);
    }
    progress.phase(RuntimeShutdownPhase::Draining);
    let mut output = Vec::new();
    let mut applied = 0usize;
    for _ in 0..policy.polls {
        if let Some(reason) = control_reason(token, deadline) {
            return (reason, None);
        }
        output.clear();
        progress.polls.fetch_add(1, Ordering::Release);
        let polled = engine.adapter.poll(&mut output);
        progress.observed.fetch_add(output.len(), Ordering::Release);
        let count = match polled {
            Ok(count) if count == output.len() => count,
            Ok(_) => {
                return (
                    RuntimeShutdownReason::Failed,
                    Some(RuntimeShutdownFailure::AdapterCount),
                )
            }
            Err(_) => {
                return (
                    RuntimeShutdownReason::Failed,
                    Some(RuntimeShutdownFailure::AdapterPoll),
                )
            }
        };
        if let Some(reason) = control_reason(token, deadline) {
            return (reason, None);
        }
        if count == 0 {
            progress.drained.store(true, Ordering::Release);
            return (RuntimeShutdownReason::Drained, None);
        }
        // Reject an entire over-budget batch before native/persistence effects.
        let batch_limit = engine.max_events_per_poll.unwrap_or(usize::MAX);
        if count > (policy.events - applied).min(batch_limit) {
            return (RuntimeShutdownReason::BudgetReached, None);
        }
        for event in output.drain(..) {
            if let Some(reason) = control_reason(token, deadline) {
                return (reason, None);
            }
            let result = match event {
                RawEvent::Book(book) => engine.ingest_book(book, DataQualityFlags::NONE),
                RawEvent::Trade(trade) => engine.ingest_trade(trade, DataQualityFlags::NONE),
            };
            if result.is_err() {
                return (
                    RuntimeShutdownReason::Failed,
                    Some(RuntimeShutdownFailure::NativeIngest),
                );
            }
            applied += 1;
            progress.applied.store(applied, Ordering::Release);
        }
    }
    (RuntimeShutdownReason::BudgetReached, None)
}
