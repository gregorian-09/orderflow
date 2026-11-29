//! Exclusive source ownership, real metadata admission and native handoff.
//!
//! Key declarations and helpers are `contracts`, `metadata`, `polling`, `publication`, `snapshot`,
//! plus related private support code. The file is grouped under
//! `crates/of_runtime/src/isolation/nasdaq_recovery` beside `contracts`, `metadata`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use of_adapters::{
    ItchMarketDataAdapter, ItchMetadataGeneration, ItchMetadataOrigin, ItchMetadataReadiness,
    ItchMetadataState, ItchMetadataUpdate, ItchNormalizedBatch, ItchServiceState,
    ItchTradeClassifier, ItchTradeHistory,
};
use of_readiness::{ReadinessAction, ReadinessAuthority, ReadinessError, ReadinessEvidence};
use std::panic::{catch_unwind, AssertUnwindSafe};
mod contracts;
mod metadata;
mod polling;
mod publication;
mod snapshot;
#[cfg(test)]
mod tests;
pub use contracts::*;
use NasdaqRuntimeRecoveryError as Error;

struct Binding {
    handle: IsolationScope,
    symbol: SymbolId,
    locate: u16,
    stock: [u8; 8],
    gate: ReadinessScope,
    permissions: Option<NasdaqRecoveryPermissions>,
    published: bool,
    attempted: bool,
    fault: Option<Error>,
    last_error: Option<Error>,
}

/// Owns one Nasdaq application channel, metadata state and fixed native bindings.
///
/// Continuous source recovery preserves the verified native prefix and queued
/// canonical input. Only atomically accepted replay tails enter native queues;
/// consumers close at source loss and reopen after the queue is drained and
/// metadata/permissions validate. No full native checkpoint is copied per batch.
/// Cold bootstrap, explicit restart and snapshot-covered history gaps instead
/// reset analytics at the actual baseline, then replay available later trades.
/// Native resource failures stay closed during continuous recovery.
///
/// Configure connected/subscribed source and started, unused source-validated
/// runtime scopes first. Metadata must come from the same session and baseline;
/// fresh metadata starts empty and requires real directory/control messages.
/// Host permission is independent of metadata completeness. This owner writes
/// no durable WAL and creates no background worker. Keep exclusive scheduling
/// ownership of bound native scopes and recovery publication.
pub struct NasdaqRecoveryDriver<C: ItchTradeClassifier> {
    adapter: ItchMarketDataAdapter<C>,
    metadata: ItchMetadataState,
    bindings: Vec<Binding>,
    output: Vec<RawEvent>,
    batch: Option<ItchNormalizedBatch>,
    reset_next: bool,
    terminal: Option<Error>,
}
impl<C: ItchTradeClassifier> NasdaqRecoveryDriver<C> {
    /// Transfers a connected source and metadata owner to fixed unused scopes.
    /// The explicit policy acknowledges analytics loss at bootstrap, snapshot
    /// gaps and operator-requested restart, while preserving continuous replay.
    /// Enables accepted recovery evidence once with `payload_capacity` in
    /// 1..=65,536; passing an already-enabled source is rejected. A preseeded
    /// metadata owner must represent the first accepted snapshot boundary exactly.
    /// Pure preflight/reservation precedes native closure; source ownership is
    /// transferred even on rejection, including any existing source bindings.
    ///
    /// # Errors
    /// Rejects foreign/duplicate/mixed-source handles, missing subscriptions,
    /// used native scopes, incompatible policies or reservation failure. After
    /// source bindings are installed, later errors leave consumer admission closed.
    pub fn new_resetting_at_snapshots<S: NativeCheckpointSignal>(
        mut adapter: ItchMarketDataAdapter<C>,
        metadata: ItchMetadataState,
        runtime: &mut IsolatedRuntime<S>,
        handles: &[IsolationScope],
        payload_capacity: usize,
    ) -> Result<Self, Error> {
        if !runtime.started
            || handles.is_empty()
            || handles.len() > 512
            || adapter
                .service_status()
                .is_none_or(|s| s.state == ItchServiceState::Closed)
        {
            return Err(Error::Configuration);
        }
        let mut bindings: Vec<Binding> = Vec::new();
        bindings
            .try_reserve_exact(handles.len())
            .map_err(|_| Error::Configuration)?;
        let mut source = None;
        for handle in handles {
            let scope = runtime.scope(handle)?;
            let (locate, stock) = adapter
                .recovery_identity(&scope.symbol)
                .ok_or(Error::Configuration)?;
            let parent = &runtime.partitions[scope.partition];
            if scope.limits.sequences != IsolationSequencePolicy::SourceValidated
                || scope.symbol.venue != "NASDAQ"
                || !scope.queue.is_empty()
                || scope.applied != 0
                || scope.observations != 0
                || scope.state != IsolationState::Running
                || !runtime.parent_open(handle.slot)
                || !scope.engine.domain.books.is_empty()
                || !scope.engine.domain.analytics.is_empty()
                || !scope.engine.external.book_seq.is_empty()
                || !scope.engine.external.trade_seq.is_empty()
                || scope.epoch >= u64::MAX - 1
                || [parent.group.epoch, runtime.sources[parent.source].epoch].contains(&u64::MAX)
                || source.is_some_and(|old| old != parent.source)
                || bindings.iter().any(|b| b.symbol == scope.symbol)
            {
                return Err(Error::Configuration);
            }
            source = Some(parent.source);
            bindings.push(Binding {
                handle: handle.clone(),
                symbol: scope.symbol.clone(),
                locate,
                stock,
                gate: scope.gate.clone(),
                permissions: None,
                published: false,
                attempted: false,
                fault: None,
                last_error: None,
            });
        }
        adapter
            .enable_recovery_evidence(payload_capacity)
            .map_err(|_| Error::Configuration)?;
        let mut scopes = Vec::new();
        scopes
            .try_reserve_exact(bindings.len())
            .map_err(|_| Error::Configuration)?;
        scopes.extend(bindings.iter().map(|b| (b.symbol.clone(), b.gate.clone())));
        adapter.configure_readiness_scopes(&scopes)?;
        for binding in &bindings {
            runtime.pause_scope(&binding.handle)?;
        }
        Ok(Self {
            adapter,
            metadata,
            bindings,
            output: Vec::new(),
            batch: None,
            reset_next: true,
            terminal: None,
        })
    }

    /// Replaces the trusted permission for one bound profile and revokes its epoch.
    /// This never resets analytics or reopens native resource/parent fences.
    /// Both permissions false keep the scope closed until explicit replacement.
    ///
    /// # Errors
    /// Rejects a foreign handle or profile mismatch before changing admission.
    /// Epoch exhaustion remains closed and preserves the stored permission.
    pub fn set_permissions(
        &mut self,
        handle: &IsolationScope,
        permissions: NasdaqRecoveryPermissions,
    ) -> Result<(), Error> {
        let binding = self
            .bindings
            .iter_mut()
            .find(|b| same_handle(&b.handle, handle))
            .ok_or(Error::Configuration)?;
        if permissions.profile != binding.gate.definition().profile() {
            return Err(Error::Readiness(ReadinessError::ProfileMismatch));
        }
        binding.gate.revoke()?;
        binding.permissions = Some(permissions);
        binding.published = false;
        binding.attempted = false;
        Ok(())
    }
    /// Borrows source diagnostics without exposing mutable transport ownership.
    pub fn adapter(&self) -> &ItchMarketDataAdapter<C> {
        &self.adapter
    }
    /// Borrows the actual metadata owner for provenance/readiness diagnostics.
    pub fn metadata(&self) -> &ItchMetadataState {
        &self.metadata
    }
    /// Returns the most recent bound instrument failure, if any.
    pub fn last_error(&self, handle: &IsolationScope) -> Option<Error> {
        self.bindings
            .iter()
            .find(|b| same_handle(&b.handle, handle))
            .and_then(|b| b.last_error)
    }
    /// Closes consumer admission before releasing owned sockets.
    /// Subsequent polling rejects until explicit analytics-resetting restart.
    pub fn cancel(&mut self) {
        self.terminal = Some(Error::Source);
        for binding in &mut self.bindings {
            let _ = binding.gate.revoke();
            binding.published = false;
            binding.last_error = Some(Error::Source);
        }
        self.adapter.close();
    }
    /// Explicitly discards queued/native history at the next real source baseline.
    /// Revokes consumers and native plans before reconnecting the owned service.
    /// Snapshot-covered metadata gaps still clear all old administrative facts.
    ///
    /// # Errors
    /// Rejects foreign runtime ownership before effects; later failure leaves all
    /// bound consumers closed. Transport/network effects cannot be rolled back.
    pub fn restart_resetting_analytics<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
    ) -> Result<(), Error> {
        for binding in &self.bindings {
            runtime.scope(&binding.handle)?;
        }
        self.cancel();
        for binding in &mut self.bindings {
            runtime.pause_scope(&binding.handle)?;
            binding.attempted = false;
        }
        self.reset_next = true;
        self.adapter.connect().map_err(|_| Error::Source)?;
        self.terminal = None;
        Ok(())
    }
}
impl<C: ItchTradeClassifier> Drop for NasdaqRecoveryDriver<C> {
    fn drop(&mut self) {
        self.cancel();
    }
}
fn same_handle(left: &IsolationScope, right: &IsolationScope) -> bool {
    left.slot == right.slot && Arc::ptr_eq(&left.context, &right.context)
}
