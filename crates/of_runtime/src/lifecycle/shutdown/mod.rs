//! One owned shutdown worker; caller reporting never runs provider or filesystem code.
//!
//! Key declarations and helpers are `contracts`, `worker`, `Progress`, `RuntimeShutdownTask`,
//! `control_reason`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/lifecycle/shutdown` beside `contracts`, `worker`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
use of_adapters::transport::TransportCancellation;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering},
        mpsc, Arc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
mod contracts;
mod worker;
pub use contracts::*;

#[derive(Debug)]
struct Progress {
    phase: AtomicU8,
    polls: AtomicUsize,
    observed: AtomicUsize,
    applied: AtomicUsize,
    drained: AtomicBool,
}
impl Progress {
    fn new() -> Self {
        Self {
            phase: AtomicU8::new(RuntimeShutdownPhase::Starting as u8),
            polls: AtomicUsize::new(0),
            observed: AtomicUsize::new(0),
            applied: AtomicUsize::new(0),
            drained: AtomicBool::new(false),
        }
    }
    fn phase(&self, phase: RuntimeShutdownPhase) {
        self.phase.store(phase as u8, Ordering::Release);
    }
    fn snapshot(&self, reason: RuntimeShutdownReason) -> RuntimeShutdownReport {
        let phase = match self.phase.load(Ordering::Acquire) {
            1 => RuntimeShutdownPhase::Draining,
            2 => RuntimeShutdownPhase::WalBarrier,
            3 => RuntimeShutdownPhase::Checkpoint,
            4 => RuntimeShutdownPhase::Releasing,
            _ => RuntimeShutdownPhase::Starting,
        };
        // Applied is published only after observed. Acquire it first so a
        // concurrent completed ingestion cannot exceed this snapshot's observed.
        let applied = self.applied.load(Ordering::Acquire);
        let observed = self.observed.load(Ordering::Acquire);
        RuntimeShutdownReport {
            reason,
            phase,
            worker_finished: false,
            engine_released: false,
            drain_complete: self.drained.load(Ordering::Acquire),
            polls: self.polls.load(Ordering::Acquire),
            observed_events: observed,
            applied_events: applied,
            unconfirmed_events: observed.saturating_sub(applied),
            failure: None,
            wal_synced: false,
            wal_rejected_records: 0,
            wal_memory_only: false,
            wal_metrics: None,
            checkpoint: None,
        }
    }
}

/// Owned, nonblocking observation of a consuming engine shutdown.
///
/// The engine moves to one worker; consumers revoke before ownership transfer.
/// A separate observer joins it, including thread-local destruction, so caller
/// reporting never risks blocking in `JoinHandle::join` after `is_finished`.
/// Caller waits never execute adapter, signal, persistence or destructor callbacks.
/// Cancellation/deadline stops new drain/checkpoint work between callbacks; it
/// cannot kill an in-flight Rust callback or OS sync. Reports explicitly retain
/// `worker_finished == false` until cleanup really ends. Keep the task to observe
/// late completion. Dropping it requests cancellation and detaches that one worker;
/// resource release or durability must not then be assumed. No second engine owner
/// exists and no successful report is manufactured on timeout.
#[derive(Debug)]
#[must_use = "retain the task to observe actual resource release and durability"]
pub struct RuntimeShutdownTask {
    _observer: JoinHandle<()>,
    completion: mpsc::Receiver<RuntimeShutdownReport>,
    progress: Arc<Progress>,
    cancellation: TransportCancellation,
    deadline: Instant,
    finished: Option<RuntimeShutdownReport>,
}
impl RuntimeShutdownTask {
    /// Returns a cloneable cooperative cancellation token for this shutdown only.
    pub fn cancellation_token(&self) -> TransportCancellation {
        self.cancellation.clone()
    }
    /// Stops new drain/checkpoint work at the next worker control boundary.
    /// WAL/resource cleanup can continue and is reflected in subsequent reports.
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }
    /// Samples progress without waiting, joining or invoking user callbacks/I/O.
    /// Completion arrives only after the observer has joined the owned worker.
    pub fn report(&mut self) -> RuntimeShutdownReport {
        if self.finished.is_none() {
            match self.completion.try_recv() {
                Ok(report) => self.finished = Some(report),
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.cancellation.cancel();
                    let mut report = self.progress.snapshot(RuntimeShutdownReason::Failed);
                    report.failure = Some(RuntimeShutdownFailure::WorkerPanic);
                    // Observer loss gives no proof that the engine worker ended.
                    self.finished = Some(report);
                }
            }
        }
        self.finished.clone().unwrap_or_else(|| {
            self.progress.snapshot(
                control_reason(&self.cancellation, self.deadline)
                    .unwrap_or(RuntimeShutdownReason::Running),
            )
        })
    }
    /// Waits at most `max_wait` and the remaining shutdown deadline for a worker
    /// notification. May return earlier with an in-progress report; poll again
    /// to observe final thread/destructor completion. A zero wait is nonblocking.
    pub fn wait(&mut self, max_wait: Duration) -> RuntimeShutdownReport {
        let report = self.report();
        if report.worker_finished || self.cancellation.is_cancelled() {
            return report;
        }
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        let wait = remaining.min(max_wait);
        if !wait.is_zero() {
            if let Ok(report) = self.completion.recv_timeout(wait) {
                self.finished = Some(report);
            }
        }
        self.report()
    }
}
impl Drop for RuntimeShutdownTask {
    fn drop(&mut self) {
        self.cancellation.cancel();
    }
}

fn control_reason(
    token: &TransportCancellation,
    deadline: Instant,
) -> Option<RuntimeShutdownReason> {
    if token.is_cancelled() {
        Some(RuntimeShutdownReason::Cancelled)
    } else if Instant::now() >= deadline {
        Some(RuntimeShutdownReason::TimedOut)
    } else {
        None
    }
}

impl<A: MarketDataAdapter + 'static, S: SignalModule + 'static> Engine<A, S> {
    /// Consumes the engine into a bounded-wait shutdown task. Revokes consumers,
    /// drains ready input under total budgets, stops/syncs an owned WAL, then
    /// releases owned resources. Native checkpoint capture is not requested.
    /// Existing `stop` and `shutdown_gracefully` retain their behavior.
    ///
    /// # Errors
    /// Invalid deadline or thread creation returns the unchanged engine. A failed
    /// ownership transfer returns native state with consumer permission revoked.
    pub fn shutdown_owned(
        self,
        policy: RuntimeShutdownPolicy,
    ) -> Result<RuntimeShutdownTask, RuntimeShutdownStartError<A, S>> {
        launch(self, policy, |_, _| Ok(None))
    }
}
impl<A: MarketDataAdapter + 'static, S: of_signals::NativeCheckpointSignal + 'static> Engine<A, S> {
    /// Consumes the engine and saves a complete native checkpoint after one actual
    /// owned-WAL shutdown barrier. The producer stops before the anchor is sampled;
    /// inner/outer anchors match and no second barrier or audit can advance them.
    /// Native prefix validity must already have been source-attested; shutdown
    /// never promotes incomplete data. The store must sync files before rename.
    /// Deadline/cancellation can skip a new checkpoint while WAL cleanup continues.
    ///
    /// # Errors
    /// Missing native configuration/owned WAL, unsynced store, invalid deadline or
    /// spawn failure returns the unchanged engine. Later failures are task reports;
    /// transfer failure returns native state with consumer admission revoked.
    pub fn shutdown_owned_with_checkpoint(
        self,
        policy: RuntimeShutdownPolicy,
        store: FileMarketDataCheckpointStore,
    ) -> Result<RuntimeShutdownTask, RuntimeShutdownStartError<A, S>> {
        let failure = if self.checkpoint_control.is_none() {
            Some(RuntimeShutdownStartFailure::CheckpointNotConfigured)
        } else if self
            .market_data_persistence
            .as_ref()
            .is_none_or(|p| p.owned_writer.is_none())
        {
            Some(RuntimeShutdownStartFailure::WalNotOwned)
        } else if !store.config().sync_on_save() {
            Some(RuntimeShutdownStartFailure::UnsyncedCheckpointStore)
        } else {
            None
        };
        if let Some(reason) = failure {
            return Err(RuntimeShutdownStartError {
                reason,
                engine: Box::new(self),
            });
        }
        launch(self, policy, move |engine, anchor| {
            let anchor = anchor.ok_or(RuntimeShutdownFailure::Checkpoint)?;
            engine
                .save_runtime_state_checkpoint_at_barrier(&store, anchor, true)
                .map(Some)
                .map_err(|_| RuntimeShutdownFailure::Checkpoint)
        })
    }
}

fn launch<A, S, F>(
    mut engine: Engine<A, S>,
    policy: RuntimeShutdownPolicy,
    finish: F,
) -> Result<RuntimeShutdownTask, RuntimeShutdownStartError<A, S>>
where
    A: MarketDataAdapter + 'static,
    S: SignalModule + 'static,
    F: FnOnce(
            &mut Engine<A, S>,
            Option<MarketDataWalSequence>,
        ) -> Result<Option<RuntimeCheckpointReport>, RuntimeShutdownFailure>
        + Send
        + 'static,
{
    let Some(deadline) = Instant::now().checked_add(policy.timeout) else {
        return Err(RuntimeShutdownStartError {
            reason: RuntimeShutdownStartFailure::InvalidPolicy,
            engine: Box::new(engine),
        });
    };
    let progress = Arc::new(Progress::new());
    let worker_progress = progress.clone();
    let cancellation = TransportCancellation::default();
    let worker_cancel = cancellation.clone();
    let (handoff, receive) = mpsc::sync_channel(1);
    // Spawn without capturing the engine: OS launch failure must not destroy its
    // adapter or block the caller in a persistence destructor.
    let worker = std::thread::Builder::new()
        .name("orderflow-shutdown".into())
        .spawn(move || match receive.recv() {
            Ok(engine) => worker::run(
                engine,
                policy,
                deadline,
                worker_cancel,
                worker_progress,
                finish,
            ),
            Err(_) => worker_progress.snapshot(RuntimeShutdownReason::Cancelled),
        });
    let worker = match worker {
        Ok(worker) => worker,
        Err(_) => {
            return Err(RuntimeShutdownStartError {
                reason: RuntimeShutdownStartFailure::SpawnFailed,
                engine: Box::new(engine),
            })
        }
    };
    let (notify, completion) = mpsc::sync_channel(1);
    let observer_progress = progress.clone();
    let observer_cancel = cancellation.clone();
    // is_finished only observes the main function, not arbitrary TLS cleanup.
    // Join on this observer, never on the caller, and publish proof afterward.
    let observer = std::thread::Builder::new()
        .name("orderflow-shutdown-observer".into())
        .spawn(move || {
            let mut report = worker.join().unwrap_or_else(|_| {
                let mut report = observer_progress.snapshot(RuntimeShutdownReason::Failed);
                report.failure = Some(RuntimeShutdownFailure::WorkerPanic);
                report
            });
            report.worker_finished = true;
            report.phase = RuntimeShutdownPhase::Finished;
            if let Some(reason) = control_reason(&observer_cancel, deadline) {
                report.reason = reason;
            }
            let _ = notify.try_send(report);
        });
    let observer = match observer {
        Ok(observer) => observer,
        Err(_) => {
            return Err(RuntimeShutdownStartError {
                reason: RuntimeShutdownStartFailure::SpawnFailed,
                engine: Box::new(engine),
            })
        }
    };
    engine.revoke_consumer_scopes();
    engine.checkpoint_domain_mutated();
    engine.invalidate_subscription_plans();
    if let Err(error) = handoff.try_send(engine) {
        let engine = match error {
            mpsc::TrySendError::Full(engine) | mpsc::TrySendError::Disconnected(engine) => engine,
        };
        return Err(RuntimeShutdownStartError {
            reason: RuntimeShutdownStartFailure::TransferFailed,
            engine: Box::new(engine),
        });
    }
    Ok(RuntimeShutdownTask {
        _observer: observer,
        completion,
        progress,
        cancellation,
        deadline,
        finished: None,
    })
}
