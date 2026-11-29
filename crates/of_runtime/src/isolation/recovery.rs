//! Scoped closure generations and complete native recovery publication.
//!
//! Key declarations and helpers are `IsolationRecoveryTicket`, `IsolationRestorePlan`. The file is
//! grouped under `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Owner-bound source/partition/instrument closure generations for recovery.
/// Parent reopening alone never resumes an instrument. Repeated closure makes
/// older tickets and prepared plans stale; counters never wrap.
#[derive(Debug, Clone)]
pub struct IsolationRecoveryTicket {
    context: Arc<()>,
    pub(super) slot: usize,
    source_epoch: u64,
    partition_epoch: u64,
    scope_epoch: u64,
}

/// Independently reconstructed native scope state awaiting exclusive publication.
/// It carries no restored consumer permissions. Dropping it leaves live state intact.
pub struct IsolationRestorePlan<S: NativeCheckpointSignal> {
    ticket: IsolationRecoveryTicket,
    native: RuntimeRestorePlan<S>,
    observations: u64,
}
impl<S: NativeCheckpointSignal> std::fmt::Debug for IsolationRestorePlan<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IsolationRestorePlan")
            .field("scope", &self.ticket.slot)
            .field("native", &self.native)
            .finish()
    }
}
impl<S: NativeCheckpointSignal> IsolatedRuntime<S> {
    /// Closes an instrument, discards its queued input and revokes its consumer
    /// epoch before returning a fresh recovery ticket. Peers retain state/admission.
    ///
    /// # Errors
    /// Rejects a foreign handle or exhausted closure generations. Exhaustion
    /// remains permanently closed rather than wrapping.
    pub fn pause_scope(
        &mut self,
        handle: &IsolationScope,
    ) -> Result<IsolationRecoveryTicket, IsolationError> {
        self.scope(handle)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        self.close_scope(handle.slot);
        self.recovery_ticket(handle)
    }
    /// Closes all descendants of one source and invalidates their older tickets.
    /// No clock, transport or persistence callback is invoked.
    ///
    /// # Errors
    /// Rejects a foreign source. Generation exhaustion leaves descendants closed.
    pub fn pause_source(&mut self, handle: &IsolationSource) -> Result<(), IsolationError> {
        self.owns(&handle.context)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        let source = self
            .sources
            .get_mut(handle.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        source.paused = true;
        source.epoch = source.epoch.saturating_add(1);
        for slot in 0..self.scopes.len() {
            if self.partitions[self.scopes[slot].partition].source == handle.slot {
                self.close_scope(slot);
            }
        }
        Ok(())
    }
    /// Closes all descendants of one partition, preserving sibling partitions.
    ///
    /// # Errors
    /// Rejects a foreign partition. Generation exhaustion stays closed.
    pub fn pause_partition(&mut self, handle: &IsolationPartition) -> Result<(), IsolationError> {
        self.owns(&handle.context)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        let partition = self
            .partitions
            .get_mut(handle.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        partition.group.paused = true;
        partition.group.epoch = partition.group.epoch.saturating_add(1);
        for slot in 0..self.scopes.len() {
            if self.scopes[slot].partition == handle.slot {
                self.close_scope(slot);
            }
        }
        Ok(())
    }
    /// Removes the source resource fence, without reopening any partition,
    /// instrument, cached signal or consumer epoch.
    ///
    /// # Errors
    /// Rejects a foreign source or exhausted source generation.
    pub fn resume_source(&mut self, handle: &IsolationSource) -> Result<(), IsolationError> {
        self.owns(&handle.context)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        let source = self
            .sources
            .get_mut(handle.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        if source.epoch == u64::MAX {
            return Err(IsolationError::StaleRecovery);
        }
        source.paused = false;
        Ok(())
    }
    /// Removes only a partition resource fence. Its instruments still require
    /// complete native restoration, followed by fresh consumer evidence.
    ///
    /// # Errors
    /// Rejects foreign partitions or exhausted generations.
    pub fn resume_partition(&mut self, handle: &IsolationPartition) -> Result<(), IsolationError> {
        self.owns(&handle.context)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        let partition = self
            .partitions
            .get_mut(handle.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        if partition.group.epoch == u64::MAX {
            return Err(IsolationError::StaleRecovery);
        }
        partition.group.paused = false;
        Ok(())
    }
    /// Borrows current closure generations without resetting work or deadlines.
    /// This is useful after an automatic overflow or parent closure.
    ///
    /// # Errors
    /// Rejects foreign, running or exhausted scopes.
    pub fn recovery_ticket(
        &self,
        handle: &IsolationScope,
    ) -> Result<IsolationRecoveryTicket, IsolationError> {
        let scope = self.scope(handle)?;
        let partition = &self.partitions[scope.partition];
        let source = &self.sources[partition.source];
        if scope.state != IsolationState::Paused
            || scope.observations == u64::MAX
            || [scope.epoch, partition.group.epoch, source.epoch].contains(&u64::MAX)
        {
            return Err(IsolationError::StaleRecovery);
        }
        Ok(IsolationRecoveryTicket {
            context: Arc::clone(&self.context),
            slot: handle.slot,
            source_epoch: source.epoch,
            partition_epoch: partition.group.epoch,
            scope_epoch: scope.epoch,
        })
    }
    pub(super) fn check_ticket(
        &self,
        ticket: &IsolationRecoveryTicket,
    ) -> Result<(), IsolationError> {
        self.owns(&ticket.context)?;
        let scope = self
            .scopes
            .get(ticket.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        let partition = &self.partitions[scope.partition];
        let source = &self.sources[partition.source];
        if scope.state != IsolationState::Paused
            || scope.observations == u64::MAX
            || scope.epoch != ticket.scope_epoch
            || partition.group.epoch != ticket.partition_epoch
            || source.epoch != ticket.source_epoch
            || [scope.epoch, partition.group.epoch, source.epoch].contains(&u64::MAX)
        {
            return Err(IsolationError::StaleRecovery);
        }
        Ok(())
    }

    /// Attests a complete drained prefix and captures its trusted WAL boundary.
    /// The host coordinates actual durable WAL ownership; this owner writes no WAL.
    /// Native schema/configuration and deployment identity retain the complete
    /// runtime checkpoint contract. This does not publish consumer permission.
    ///
    /// # Errors
    /// Rejects foreign/unstarted/paused scopes, pending queues, invalid native
    /// state or checkpoint budgets. Host-clock panic closes only this instrument.
    pub fn capture_scope_checkpoint(
        &mut self,
        handle: &IsolationScope,
        anchor: MarketDataWalSequence,
    ) -> Result<RuntimeStateCheckpoint, IsolationError> {
        self.scope(handle)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        if !self.parent_open(handle.slot)
            || self.scopes[handle.slot].state != IsolationState::Running
        {
            return Err(IsolationError::Paused);
        }
        if !self.scopes[handle.slot].queue.is_empty() {
            return Err(IsolationError::Capacity);
        }
        let scope = &mut self.scopes[handle.slot];
        match catch_unwind(AssertUnwindSafe(|| {
            scope
                .engine
                .mark_market_data_ready()
                .map_err(|_| IsolationError::NativeFailure)?;
            scope
                .engine
                .capture_runtime_state(anchor)
                .map_err(IsolationError::Restore)
        })) {
            Ok(result) => result,
            Err(_) => {
                self.scopes[handle.slot].last_error = Some(IsolationError::NativeFailure);
                self.close_scope(handle.slot);
                Err(IsolationError::NativeFailure)
            }
        }
    }

    /// Prepares independent full native recovery under exact closure generations.
    /// WAL records must already be checksum-validated by the trusted host owner.
    /// Shape checks prohibit adding another symbol or exceeding leaf book/profile
    /// limits. At most half the native reservation may be occupied by reconstructed
    /// accounted storage, retaining conservative headroom for fixed native maps,
    /// histories and newly created bounded owners during subsequent ingestion.
    ///
    /// # Errors
    /// Rejects foreign/stale tickets, incompatible or oversized state and invalid
    /// replay without modifying native owners, queues or consumer admission.
    pub fn prepare_scope_restore(
        &self,
        ticket: &IsolationRecoveryTicket,
        checkpoint: &RuntimeStateCheckpoint,
        records: &[MarketDataWalRecord],
        target: MarketDataWalSequence,
    ) -> Result<IsolationRestorePlan<S>, IsolationError> {
        self.check_ticket(ticket)?;
        let scope = &self.scopes[ticket.slot];
        if records.len() as u64 > scope.limits.epoch_work {
            return Err(IsolationError::Capacity);
        }
        let mut plan = scope
            .engine
            .prepare_runtime_restore_checked(checkpoint, records, target, |domain| {
                native::validate_configuration(domain)?;
                native::validate_replay(records, &scope.symbol, scope.limits)
            })
            .map_err(IsolationError::Restore)?;
        if scope.limits.sequences == IsolationSequencePolicy::SourceValidated {
            plan.advance_validated_scope_sequences(
                &scope.symbol,
                records,
                scope
                    .engine
                    .checkpoint_control
                    .as_ref()
                    .ok_or(IsolationError::Configuration)?
                    .limits,
            )
            .map_err(IsolationError::Restore)?;
        }
        if !plan.covers_isolated_sequences(&scope.symbol, scope.observed_book, scope.observed_trade)
        {
            return Err(IsolationError::UncoveredInput);
        }
        if !plan.validate_isolated_shape(
            &scope.symbol,
            scope.limits.book,
            scope.limits.profile,
            scope.limits.reservation().state_bytes / 2,
        ) {
            return Err(IsolationError::Capacity);
        }
        Ok(IsolationRestorePlan {
            ticket: ticket.clone(),
            native: plan,
            observations: scope.observations,
        })
    }
    /// Publishes a verified independent candidate and resets this leaf's epoch
    /// work counter. Parent fences must be explicitly removed first. Successful
    /// publication still revokes cached stamps: hosts publish fresh exact-scope
    /// evidence and ingest a fresh signal before consumer admission can resume.
    ///
    /// # Errors
    /// Rejects stale/foreign plans, closed parents or native publication failure
    /// before changing resource state, counters, queues or native domain owners.
    pub fn commit_scope_restore(
        &mut self,
        plan: IsolationRestorePlan<S>,
    ) -> Result<RuntimeRestoreReport, IsolationError> {
        self.check_ticket(&plan.ticket)?;
        if !self.started || !self.parent_open(plan.ticket.slot) {
            return Err(IsolationError::StaleRecovery);
        }
        let scope = &mut self.scopes[plan.ticket.slot];
        if scope.observations != plan.observations {
            return Err(IsolationError::StaleRecovery);
        }
        let report = scope
            .engine
            .commit_runtime_restore(plan.native)
            .map_err(IsolationError::Restore)?;
        scope.state = IsolationState::Running;
        scope.epoch_events = 0;
        scope.last_error = None;
        Ok(report)
    }

    /// Drains completed bars within this instrument's bounded retained input.
    ///
    /// # Errors
    /// Rejects foreign or resource-paused scopes. Destructive native queries make
    /// previously prepared native plans stale, as in the base engine contract.
    #[cfg(feature = "tickbar")]
    pub fn bar_series(
        &mut self,
        handle: &IsolationScope,
    ) -> Result<Option<Vec<CompletedBar>>, IsolationError> {
        self.scope(handle)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        if !self.parent_open(handle.slot)
            || self.scopes[handle.slot].state != IsolationState::Running
        {
            return Err(IsolationError::Paused);
        }
        let scope = &mut self.scopes[handle.slot];
        Ok(scope.engine.bar_series(&scope.symbol))
    }
}
