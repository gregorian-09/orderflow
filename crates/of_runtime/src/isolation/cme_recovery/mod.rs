//! Owned CME baseline/replay recovery and isolated readiness handoff.
//!
//! Key declarations and helpers are `contracts`, `polling`, `Binding`, `CmeMdpRecoveryDriver`,
//! `same_handle`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/isolation/cme_recovery` beside `contracts`, `polling`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use of_adapters::{CmeMdpMbpRecoverySession, CmeMdpRuntimeAdapter, MarketDataAdapter};
use of_readiness::{ReadinessAuthority, ReadinessError, ReadinessEvidence};
mod contracts;
mod polling;
pub use contracts::*;

struct Binding {
    handle: IsolationScope,
    ticket: Option<IsolationRecoveryTicket>,
    symbol: SymbolId,
    gate: ReadinessScope,
    metadata: Option<CmeRecoveryMetadata>,
    needs_recovery: bool,
    publication_attempted: bool,
    last_error: Option<CmeRuntimeRecoveryError>,
}

/// Owns one connected CME bridge and binds its configured instruments to
/// independent isolated runtime scopes.
///
/// Every accepted CME event is transferred to a bounded leaf queue. A source
/// failure closes all bound consumers immediately. A host-supplied recovery
/// baseline resets only the bound native scopes; permissions are republished
/// separately after queue drainage and exact sequence coverage checks. The host
/// continues to own sockets, exchange credentials, snapshot acquisition, and WAL.
pub struct CmeMdpRecoveryDriver<const CAPACITY: usize, const SYMBOL_CAPACITY: usize> {
    adapter: CmeMdpRuntimeAdapter<CAPACITY, SYMBOL_CAPACITY>,
    bindings: Vec<Binding>,
    output: Vec<RawEvent>,
    output_capacity: usize,
}

impl<const CAPACITY: usize, const SYMBOL_CAPACITY: usize>
    CmeMdpRecoveryDriver<CAPACITY, SYMBOL_CAPACITY>
{
    /// Binds a connected, subscribed CME bridge to unused source-validated scopes.
    ///
    /// Construction closes each scope and installs the adapter's trusted baseline
    /// as an explicit analytics-reset snapshot. Consumers remain closed until host
    /// metadata and permissions are supplied. The output staging limit is fixed for
    /// the driver's lifetime. Transfer of the adapter also transfers ownership on
    /// rejection; later failure leaves the affected scopes closed.
    ///
    /// # Errors
    /// Rejects unstarted runtimes, mismatched subscriptions, mixed parent sources,
    /// used scopes, exhausted fences, invalid output limits, and failed snapshot
    /// installation or native reset.
    pub fn new_resetting_analytics<S: NativeCheckpointSignal>(
        adapter: CmeMdpRuntimeAdapter<CAPACITY, SYMBOL_CAPACITY>,
        runtime: &mut IsolatedRuntime<S>,
        handles: &[IsolationScope],
        output_capacity: usize,
        receive_time_ns: u64,
    ) -> Result<Self, CmeRuntimeRecoveryError> {
        if !runtime.started
            || handles.is_empty()
            || handles.len() > 512
            || !(1..=65_536).contains(&output_capacity)
            || !adapter.health().connected
            || !adapter.is_ready()
        {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        let images = adapter
            .recovery_snapshots(receive_time_ns)
            .map_err(|_| CmeRuntimeRecoveryError::Source)?;
        if images.len() != handles.len() {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }

        let mut bindings = Vec::new();
        bindings
            .try_reserve_exact(handles.len())
            .map_err(|_| CmeRuntimeRecoveryError::Configuration)?;
        let mut source = None;
        for handle in handles {
            let scope = runtime.scope(handle)?;
            let parent = &runtime.partitions[scope.partition];
            if scope.symbol.venue != "CME"
                || scope.limits.sequences != IsolationSequencePolicy::SourceValidated
                || scope.state != IsolationState::Running
                || !runtime.parent_open(handle.slot)
                || !scope.queue.is_empty()
                || scope.applied != 0
                || scope.observations != 0
                || !scope.engine.domain.books.is_empty()
                || !scope.engine.domain.analytics.is_empty()
                || !scope.engine.external.book_seq.is_empty()
                || !scope.engine.external.trade_seq.is_empty()
                || scope.epoch >= u64::MAX - 1
                || [parent.group.epoch, runtime.sources[parent.source].epoch].contains(&u64::MAX)
                || source.is_some_and(|old| old != parent.source)
                || bindings
                    .iter()
                    .any(|binding: &Binding| binding.symbol == scope.symbol)
                || !images.iter().any(|image| image.symbol == scope.symbol)
            {
                return Err(CmeRuntimeRecoveryError::Configuration);
            }
            source = Some(parent.source);
            bindings.push(Binding {
                handle: handle.clone(),
                ticket: None,
                symbol: scope.symbol.clone(),
                gate: scope.gate.clone(),
                metadata: None,
                needs_recovery: true,
                publication_attempted: false,
                last_error: None,
            });
        }
        let mut output = Vec::new();
        output
            .try_reserve_exact(output_capacity)
            .map_err(|_| CmeRuntimeRecoveryError::Configuration)?;

        let mut driver = Self {
            adapter,
            bindings,
            output,
            output_capacity,
        };
        // The image reflects every accepted event already incorporated by the
        // source owner. Its queued normalized copies are therefore covered.
        driver.adapter.discard_pending_events();
        // Pure binding checks and all driver reservations precede scope closure.
        for binding in &mut driver.bindings {
            binding.ticket = Some(runtime.pause_scope(&binding.handle)?);
        }
        for index in 0..driver.bindings.len() {
            let binding = &driver.bindings[index];
            let ticket = binding
                .ticket
                .as_ref()
                .ok_or(CmeRuntimeRecoveryError::Configuration)?;
            let image = images
                .iter()
                .find(|image| image.symbol == binding.symbol)
                .ok_or(CmeRuntimeRecoveryError::Configuration)?;
            match polling::reset_scope(runtime, binding, ticket, image) {
                Ok(_) => {
                    driver.bindings[index].needs_recovery = false;
                    driver.bindings[index].ticket = None;
                }
                Err(error) => {
                    driver.close_all(runtime, error);
                    return Err(error);
                }
            }
        }
        Ok(driver)
    }

    /// Supplies trusted metadata and permissions for one bound instrument.
    /// Replacing the attestation revokes its existing readiness epoch.
    ///
    /// # Errors
    /// Rejects an unbound/foreign handle or a profile mismatch before changing
    /// stored metadata or consumer admission.
    pub fn set_metadata(
        &mut self,
        handle: &IsolationScope,
        metadata: CmeRecoveryMetadata,
    ) -> Result<(), CmeRuntimeRecoveryError> {
        let binding = self
            .bindings
            .iter_mut()
            .find(|binding| same_handle(&binding.handle, handle))
            .ok_or(CmeRuntimeRecoveryError::Configuration)?;
        if binding.gate.definition().profile() != metadata.profile {
            return Err(CmeRuntimeRecoveryError::Readiness(
                ReadinessError::ProfileMismatch,
            ));
        }
        if self.adapter.recovery_generation() != Some(metadata.generation) {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        if self.adapter.definition_revision(&binding.symbol) != Some(metadata.revision) {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        binding.gate.revoke()?;
        binding.metadata = Some(metadata);
        binding.publication_attempted = false;
        binding.last_error = None;
        Ok(())
    }

    /// Offers one host-received CME multicast datagram to the owned bridge.
    /// Any source failure immediately closes all bound scopes and revokes their
    /// consumers before the caller can schedule recovery.
    ///
    /// # Errors
    /// Returns a redacted source error after closing every bound scope.
    pub fn on_datagram<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        source: of_adapters::CmeMdpFeed,
        bytes: &[u8],
        monotonic_now_ns: u64,
        receive_time_ns: u64,
    ) -> Result<usize, CmeRuntimeRecoveryError> {
        match self
            .adapter
            .on_datagram(source, bytes, monotonic_now_ns, receive_time_ns)
        {
            Ok(count) if self.adapter.is_ready() => Ok(count),
            Ok(_) | Err(_) => {
                self.close_all(runtime, CmeRuntimeRecoveryError::Source);
                Err(CmeRuntimeRecoveryError::Source)
            }
        }
    }

    /// Applies a host-received definition message and fences consumers if it
    /// changes the active instrument identity or price metadata.
    ///
    /// # Errors
    /// Returns a redacted source error and closes all bindings after rejection.
    pub fn apply_definition_message<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        bytes: &[u8],
    ) -> Result<(), CmeRuntimeRecoveryError> {
        match self.adapter.apply_definition_message(bytes) {
            Ok(()) if self.adapter.is_ready() => Ok(()),
            Ok(()) | Err(_) => {
                self.close_all(runtime, CmeRuntimeRecoveryError::Source);
                Err(CmeRuntimeRecoveryError::Source)
            }
        }
    }

    /// Closes every bound scope before the host handles a transport loss or
    /// schedules external CME snapshot acquisition.
    ///
    /// # Errors
    /// Returns a configuration error only when a binding's closure fence fails.
    pub fn mark_source_lost<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
    ) -> Result<(), CmeRuntimeRecoveryError> {
        for binding in &self.bindings {
            runtime.scope(&binding.handle)?;
        }
        self.close_all(runtime, CmeRuntimeRecoveryError::Source);
        Ok(())
    }

    /// Replaces a failed source generation with a newer trusted complete baseline.
    ///
    /// Pending output from before the recovery boundary is discarded because the
    /// replacement image covers it. Each native scope resets from that image and
    /// needs fresh readiness evidence. The host must acquire snapshots and establish
    /// feed replay continuity before calling this method.
    ///
    /// # Errors
    /// Rejects stale source generations, invalid baselines or failed native resets.
    /// Every bound scope remains closed after failure.
    pub fn restart_after_recovery<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        generation: u64,
        through_packet: u32,
        sessions: &[CmeMdpMbpRecoverySession<CAPACITY>],
        receive_time_ns: u64,
    ) -> Result<usize, CmeRuntimeRecoveryError> {
        self.close_all(runtime, CmeRuntimeRecoveryError::Source);
        self.adapter
            .restart_after_recovery(generation, through_packet, sessions)
            .map_err(|_| CmeRuntimeRecoveryError::Source)?;
        self.output.clear();
        self.adapter.discard_pending_events();
        let images = self
            .adapter
            .recovery_snapshots(receive_time_ns)
            .map_err(|_| CmeRuntimeRecoveryError::Source)?;
        if images.len() != self.bindings.len() {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        for binding in &mut self.bindings {
            binding.metadata = None;
            binding.publication_attempted = false;
            binding.last_error = None;
        }
        let mut reset_count = 0;
        for index in 0..self.bindings.len() {
            let binding = &self.bindings[index];
            let ticket = binding
                .ticket
                .as_ref()
                .ok_or(CmeRuntimeRecoveryError::Configuration)?;
            let image = images
                .iter()
                .find(|image| image.symbol == binding.symbol)
                .ok_or(CmeRuntimeRecoveryError::Configuration)?;
            match polling::reset_scope(runtime, binding, ticket, image) {
                Ok(_) => {
                    reset_count += 1;
                    self.bindings[index].needs_recovery = false;
                    self.bindings[index].publication_attempted = false;
                    self.bindings[index].last_error = None;
                    self.bindings[index].ticket = None;
                }
                Err(error) => {
                    self.close_all(runtime, error);
                    return Err(error);
                }
            }
        }
        Ok(reset_count)
    }

    /// Drives bounded output admission, native work and readiness publication.
    ///
    /// # Errors
    /// Rejects invalid work bounds, source failure, and output identities that do
    /// not match a bound instrument. Global failures close all owned scopes.
    pub fn poll<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        authority: &ReadinessAuthority,
        max_work: usize,
    ) -> Result<CmeRecoveryPollReport, CmeRuntimeRecoveryError> {
        if max_work > 1_000_000 {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        for binding in &self.bindings {
            runtime.scope(&binding.handle)?;
        }
        if self.bindings.iter().any(|binding| binding.needs_recovery) {
            return Err(CmeRuntimeRecoveryError::Source);
        }
        if self.adapter.pending_events() > self.output_capacity {
            self.close_all(runtime, CmeRuntimeRecoveryError::Source);
            return Err(CmeRuntimeRecoveryError::Source);
        }
        self.output.clear();
        if self.adapter.poll(&mut self.output).is_err() {
            self.close_all(runtime, CmeRuntimeRecoveryError::Source);
            return Err(CmeRuntimeRecoveryError::Source);
        }
        let mut report = CmeRecoveryPollReport {
            observed: self.output.len(),
            ..Default::default()
        };
        let unknown_event = self.output.iter().any(|event| {
            !self
                .bindings
                .iter()
                .any(|b| b.symbol == *event_symbol(event))
        });
        if unknown_event {
            self.close_all(runtime, CmeRuntimeRecoveryError::Configuration);
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        for event in &self.output {
            let symbol = event_symbol(event);
            let Some(binding) = self
                .bindings
                .iter_mut()
                .find(|binding| &binding.symbol == symbol)
            else {
                unreachable!("event ownership was preflighted")
            };
            if let Err(error) = runtime.enqueue(&binding.handle, event, DataQualityFlags::NONE) {
                if error != IsolationError::Paused {
                    binding.last_error = Some(error.into());
                }
            }
        }
        self.output.clear();
        report.applied = runtime.drain(max_work)?.applied;
        for binding in &mut self.bindings {
            if binding.needs_recovery {
                report.failures += 1;
                continue;
            }
            let snapshot = runtime.scope_snapshot(&binding.handle)?;
            if snapshot.state == IsolationState::Paused {
                binding.last_error = Some(CmeRuntimeRecoveryError::Native(
                    snapshot.last_error.unwrap_or(IsolationError::Paused),
                ));
            }
            if !binding.publication_attempted
                && binding.last_error.is_none()
                && runtime.scope(&binding.handle)?.state == IsolationState::Running
                && runtime.scope(&binding.handle)?.queue.is_empty()
            {
                binding.publication_attempted = true;
                match polling::publish(&self.adapter, authority, runtime, binding) {
                    Ok(published) => report.published += usize::from(published),
                    Err(error) => {
                        let _ = binding.gate.revoke();
                        binding.last_error = Some(error);
                    }
                }
            }
            if binding.last_error.is_some() {
                report.failures += 1;
            }
        }
        Ok(report)
    }

    /// Borrows adapter diagnostics without exposing mutable lifecycle ownership.
    pub fn adapter(&self) -> &CmeMdpRuntimeAdapter<CAPACITY, SYMBOL_CAPACITY> {
        &self.adapter
    }

    /// Returns the most recent source, native or publication error for a scope.
    pub fn last_error(&self, handle: &IsolationScope) -> Option<CmeRuntimeRecoveryError> {
        self.bindings
            .iter()
            .find(|binding| same_handle(&binding.handle, handle))
            .and_then(|binding| binding.last_error)
    }

    fn close_all<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        error: CmeRuntimeRecoveryError,
    ) {
        for binding in &mut self.bindings {
            let _ = binding.gate.revoke();
            binding.needs_recovery = true;
            binding.publication_attempted = false;
            binding.last_error = Some(error);
            binding.ticket = runtime.pause_scope(&binding.handle).ok();
        }
    }
}

fn same_handle(left: &IsolationScope, right: &IsolationScope) -> bool {
    left.slot == right.slot && Arc::ptr_eq(&left.context, &right.context)
}

fn event_symbol(event: &RawEvent) -> &SymbolId {
    match event {
        RawEvent::Book(book) => &book.symbol,
        RawEvent::Trade(trade) => &trade.symbol,
    }
}
