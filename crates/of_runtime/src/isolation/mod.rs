//! Static hierarchical reservations and independent native processing owners.
//!
//! Key declarations and helpers are `binance_recovery`, `cme_recovery`, `nasdaq_recovery`,
//! `contracts`, `handles`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
use of_readiness::ReadinessScope;
use of_signals::NativeCheckpointSignal;
use std::{collections::VecDeque, sync::Arc};
#[cfg(feature = "binance-recovery")]
mod binance_recovery;
#[cfg(feature = "cme-recovery")]
mod cme_recovery;
#[cfg(feature = "nasdaq-recovery")]
mod nasdaq_recovery;
#[cfg(feature = "nasdaq-recovery")]
pub use nasdaq_recovery::{
    NasdaqRecoveryDriver, NasdaqRecoveryPermissions, NasdaqRecoveryPollReport,
    NasdaqRuntimeRecoveryError,
};
mod contracts;
#[cfg(feature = "binance-recovery")]
pub use binance_recovery::{
    BinanceRecoveryDriver, BinanceRecoveryMetadata, BinanceRecoveryPollReport,
    BinanceRuntimeRecoveryError,
};
#[cfg(feature = "cme-recovery")]
pub use cme_recovery::{
    CmeMdpRecoveryDriver, CmeRecoveryMetadata, CmeRecoveryPollReport, CmeRuntimeRecoveryError,
};
mod handles;
mod native;
mod processing;
mod queue;
mod recovery;
mod snapshot_reset;
mod topology;
pub use contracts::*;
pub use handles::{IsolationPartition, IsolationScope, IsolationSource};
use queue::QueuedEvent;
pub use recovery::{IsolationRecoveryTicket, IsolationRestorePlan};
pub use snapshot_reset::{
    IsolationSnapshotResetBoundary, IsolationSnapshotResetPlan, IsolationSnapshotResetReport,
};
#[cfg(test)]
#[path = "testing/invariants.rs"]
mod tests;

struct Group {
    id: String,
    budget: IsolationBudget,
    reserved: IsolationBudget,
    paused: bool,
    epoch: u64,
    work_used: usize,
}
struct Partition {
    group: Group,
    source: usize,
}
struct Scope<S: NativeCheckpointSignal> {
    partition: usize,
    symbol: SymbolId,
    gate: ReadinessScope,
    limits: IsolationScopeLimits,
    engine: Engine<native::ScopeAdapter, S>,
    queue: VecDeque<QueuedEvent>,
    state: IsolationState,
    epoch: u64,
    epoch_events: u64,
    drain_work: usize,
    applied: u64,
    discarded: u64,
    pauses: u64,
    observations: u64,
    observed_book: u64,
    observed_trade: u64,
    last_error: Option<IsolationError>,
}

/// Opt-in resource isolation below a shared normalized adapter boundary.
///
/// Register sources, partitions and exact instruments before the first enqueue
/// or drain. Each child reserves its complete queue/native maxima at registration;
/// peers cannot borrow those reservations. Compact queues retain no event-derived
/// strings. Draining rotates instrument slots with one event per turn and a finite
/// caller-supplied work bound. Each instrument owns independent native analytics
/// and signal state; resource faults close only that instrument and revoke its
/// consumer scope. Parent closures explicitly affect their own descendants.
///
/// This owner consumes normalized input from shared adapters; it never clones
/// connections or polls arbitrary blocking callbacks. Transport allocations and
/// callback deadlines belong to the adapter/host. There is no background task,
/// implicit retry or persistence I/O. Hosts retain WAL ownership and can use
/// complete native checkpoint recovery before resuming a closed instrument.
/// Consumer permission is always checked through the existing scoped authority.
pub struct IsolatedRuntime<S: NativeCheckpointSignal> {
    context: Arc<()>,
    clock: Arc<dyn RuntimeClock>,
    budget: IsolationBudget,
    reserved: IsolationBudget,
    max_sources: usize,
    max_partitions: usize,
    sources: Vec<Group>,
    partitions: Vec<Partition>,
    scopes: Vec<Scope<S>>,
    cursor: usize,
    started: bool,
}
impl<S: NativeCheckpointSignal> IsolatedRuntime<S> {
    /// Creates an empty static topology with explicit aggregate reservations and
    /// a shared host clock. Source/partition counts each lie in 1..=4096.
    ///
    /// # Errors
    /// Rejects invalid counts or an empty root budget before registration.
    pub fn new<C: RuntimeClock + 'static>(
        max_sources: usize,
        max_partitions: usize,
        budget: IsolationBudget,
        clock: C,
    ) -> Result<Self, IsolationError> {
        if !(1..=4096).contains(&max_sources)
            || !(1..=4096).contains(&max_partitions)
            || budget.scopes == 0
        {
            return Err(IsolationError::Configuration);
        }
        Ok(Self {
            context: Arc::new(()),
            clock: Arc::new(clock),
            budget,
            reserved: IsolationBudget::default(),
            max_sources,
            max_partitions,
            sources: Vec::new(),
            partitions: Vec::new(),
            scopes: Vec::new(),
            cursor: 0,
            started: false,
        })
    }
    fn owns(&self, context: &Arc<()>) -> Result<(), IsolationError> {
        if Arc::ptr_eq(context, &self.context) {
            Ok(())
        } else {
            Err(IsolationError::ForeignHandle)
        }
    }
    fn scope(&self, handle: &IsolationScope) -> Result<&Scope<S>, IsolationError> {
        self.owns(&handle.context)?;
        self.scopes
            .get(handle.slot)
            .ok_or(IsolationError::ForeignHandle)
    }
    fn parent_open(&self, slot: usize) -> bool {
        let partition = &self.partitions[self.scopes[slot].partition];
        !partition.group.paused && !self.sources[partition.source].paused
    }
    fn close_scope(&mut self, slot: usize) {
        let scope = &mut self.scopes[slot];
        scope.discarded = scope.discarded.saturating_add(scope.queue.len() as u64);
        scope.queue.clear();
        scope.state = IsolationState::Paused;
        scope.epoch = scope.epoch.saturating_add(1);
        scope.pauses = scope.pauses.saturating_add(1);
        let _ = scope.gate.revoke();
        // Closing a resource scope must never call a host clock or transport.
        scope.engine.readiness = RuntimeReadiness::Recovering;
        scope.engine.signal_stamps.clear();
    }
}
