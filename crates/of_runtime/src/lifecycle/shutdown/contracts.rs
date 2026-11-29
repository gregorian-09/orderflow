//! Shutdown limits, observable phases and ownership-preserving launch errors.
//!
//! Key declarations and helpers are `RuntimeShutdownPolicy`, `RuntimeShutdownPhase`,
//! `RuntimeShutdownReason`, `RuntimeShutdownFailure`, `RuntimeShutdownReport`, plus related private
//! support code. The file is grouped under `crates/of_runtime/src/lifecycle/shutdown` beside
//! `worker`; the enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

/// Explicit shutdown deadline and total callback/event admission budgets.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeShutdownPolicy {
    pub(super) timeout: Duration,
    pub(super) polls: usize,
    pub(super) events: usize,
}
impl RuntimeShutdownPolicy {
    /// Validates total poll/event bounds in 1..=1,000,000.
    /// Zero timeout sets an immediate deadline for new drain/checkpoint work.
    /// Callbacks and OS I/O are cooperative; caller waits remain bounded even
    /// when a worker operation cannot be interrupted.
    ///
    /// # Errors
    /// Rejects invalid count budgets without consuming an engine.
    pub fn new(
        timeout: Duration,
        max_polls: usize,
        max_events: usize,
    ) -> Result<Self, RuntimeShutdownStartFailure> {
        if !(1..=1_000_000).contains(&max_polls) || !(1..=1_000_000).contains(&max_events) {
            return Err(RuntimeShutdownStartFailure::InvalidPolicy);
        }
        Ok(Self {
            timeout,
            polls: max_polls,
            events: max_events,
        })
    }
}

/// Current owned-worker stage; completion is confirmed by joining a finished worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[non_exhaustive]
pub enum RuntimeShutdownPhase {
    /// The worker is waiting for ownership transfer or scheduling.
    Starting,
    /// Bounded source polling and native ingestion are in progress.
    Draining,
    /// The owned WAL is stopping admission, draining and synchronizing.
    WalBarrier,
    /// Complete native state is being captured and atomically stored.
    Checkpoint,
    /// Owned adapter, signal and persistence resources are being destroyed.
    Releasing,
    /// The worker and owned engine resources have finished.
    Finished,
}

/// Drain/control result, separate from worker completion and durability evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeShutdownReason {
    /// The worker has not confirmed a final result.
    Running,
    /// A successful empty source poll ended the ready-input drain.
    Drained,
    /// A finite poll/event budget ended the drain before an empty poll.
    BudgetReached,
    /// The cooperative cancellation token was set.
    Cancelled,
    /// The shutdown deadline expired; cleanup can still be running.
    TimedOut,
    /// The engine was already stopped, so no new native input was admitted.
    NotRunning,
    /// A source, native, durability, checkpoint or destructor operation failed.
    Failed,
}

/// Redacted failure category; no provider credentials or filesystem errors escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeShutdownFailure {
    /// Adapter polling returned an error.
    AdapterPoll,
    /// Adapter count disagreed with the complete returned batch.
    AdapterCount,
    /// Native ingestion did not confirm successful application.
    NativeIngest,
    /// The runtime has only a host-owned WAL producer and cannot prove its barrier.
    ExternalWal,
    /// The owned WAL failed its drain/sync/join boundary.
    Wal,
    /// Native persistence rejected input or switched to memory-only operation.
    /// Syncing the accepted WAL prefix does not prove a complete native journal.
    WalInputLoss,
    /// Complete native capture or checkpoint storage failed.
    Checkpoint,
    /// A source/native/control callback panicked on the owned worker.
    CallbackPanic,
    /// Destruction of an owned resource panicked.
    DropPanic,
    /// Worker execution ended without a confirmed report.
    WorkerPanic,
}

/// Shutdown snapshot with explicit completion and persistence proof.
/// Counts cover observed canonical input, not unknown upstream/socket backlog.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RuntimeShutdownReport {
    /// Drain/control result. Timeout/cancellation does not imply worker completion.
    pub reason: RuntimeShutdownReason,
    /// Most recently observed worker stage.
    pub phase: RuntimeShutdownPhase,
    /// True only after the worker has ended and its report has been joined.
    pub worker_finished: bool,
    /// True only after engine destruction returned successfully.
    pub engine_released: bool,
    /// True when a successful empty poll proved no immediately ready batch.
    pub drain_complete: bool,
    /// Source poll callbacks begun, including a currently blocked callback.
    pub polls: usize,
    /// Complete canonical records returned by source polls so far.
    pub observed_events: usize,
    /// Native ingestion calls that returned success.
    pub applied_events: usize,
    /// Observed records not confirmed applied, including failed or unattempted input.
    /// A failed native callback may have partial effects; this is not a rollback claim.
    pub unconfirmed_events: usize,
    /// First failure category, if one is confirmed.
    pub failure: Option<RuntimeShutdownFailure>,
    /// True only after the engine-owned WAL shutdown barrier succeeded.
    pub wal_synced: bool,
    /// Native persistence submissions rejected during this engine's lifetime.
    pub wal_rejected_records: u64,
    /// True when runtime policy disabled further journaling after a rejection.
    pub wal_memory_only: bool,
    /// Final observed writer metrics, when a normalized producer was configured.
    pub wal_metrics: Option<BoundedMarketDataWriterMetrics>,
    /// Saved native checkpoint at the same confirmed WAL barrier, if requested.
    /// Store policy requires file sync before atomic rename; filesystem namespace
    /// power-loss guarantees remain those of the existing checkpoint store.
    pub checkpoint: Option<RuntimeCheckpointReport>,
}

/// Rejected launch category, with the engine returned by the enclosing error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeShutdownStartFailure {
    /// Invalid counts or an unrepresentable monotonic deadline.
    InvalidPolicy,
    /// Native checkpoint capture has not been configured.
    CheckpointNotConfigured,
    /// A native checkpoint requires an engine-owned normalized WAL.
    WalNotOwned,
    /// The selected checkpoint store does not request file synchronization.
    UnsyncedCheckpointStore,
    /// The OS could not create a shutdown worker; the engine is untouched.
    SpawnFailed,
    /// The launched worker could not receive ownership; admission remains closed.
    TransferFailed,
}
impl std::fmt::Display for RuntimeShutdownStartFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shutdown start: {self:?}")
    }
}
impl std::error::Error for RuntimeShutdownStartFailure {}

/// Launch failure retaining the original engine for correction, retry or inspection.
pub struct RuntimeShutdownStartError<A: MarketDataAdapter, S: SignalModule> {
    pub(super) reason: RuntimeShutdownStartFailure,
    pub(super) engine: Box<Engine<A, S>>,
}
impl<A: MarketDataAdapter, S: SignalModule> RuntimeShutdownStartError<A, S> {
    /// Returns the rejected launch category without invoking a callback.
    pub fn reason(&self) -> RuntimeShutdownStartFailure {
        self.reason
    }
    /// Returns engine ownership. Preflight/spawn failure preserves its state and
    /// admission; transfer failure preserves native state with consumers revoked.
    pub fn into_engine(self) -> Engine<A, S> {
        *self.engine
    }
}
impl<A: MarketDataAdapter, S: SignalModule> std::fmt::Debug for RuntimeShutdownStartError<A, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeShutdownStartError")
            .field("reason", &self.reason)
            .finish_non_exhaustive()
    }
}
impl<A: MarketDataAdapter, S: SignalModule> std::fmt::Display for RuntimeShutdownStartError<A, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.reason.fmt(f)
    }
}
impl<A: MarketDataAdapter, S: SignalModule> std::error::Error for RuntimeShutdownStartError<A, S> {}
