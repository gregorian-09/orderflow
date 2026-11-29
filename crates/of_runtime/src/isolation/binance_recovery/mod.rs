//! Owned Binance transport driving, isolated native recovery and admission handoff.
//!
//! Key declarations and helpers are `contracts`, `polling`, `Binding`, `BinanceRecoveryDriver`. The
//! file is grouped under `crates/of_runtime/src/isolation/binance_recovery` beside `contracts`,
//! `polling`; the enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_adapters::binance::{BinanceSnapshotAdapter, BinanceSnapshotError};
use of_readiness::{ReadinessAuthority, ReadinessError, ReadinessEvidence};
mod contracts;
mod polling;
#[cfg(test)]
mod tests;
pub use contracts::*;

struct Binding {
    handle: IsolationScope,
    symbol: SymbolId,
    depth: u16,
    gate: ReadinessScope,
    generation: Option<u64>,
    observed_generation: Option<u64>,
    recovery_anchor: u64,
    needs_recovery: bool,
    metadata: Option<BinanceRecoveryMetadata>,
    publication_attempted: bool,
    last_error: Option<BinanceRuntimeRecoveryError>,
}

/// Drives one exclusively owned Binance snapshot service into fixed runtime scopes.
///
/// Each successful recovery deliberately resets analytics at the complete current
/// accepted book. This explicitly acknowledges missing Binance trade history,
/// including canonical trades observed while recovery is closed. Future trades
/// start fresh analytics; a book snapshot never masquerades as trade replay.
/// Configure source-validated isolated scopes and a connected/subscribed adapter
/// first. Hosts authenticate source/profile metadata and supply expiry/permissions.
/// This owner drives actual bounded REST/stream recovery and publishes evidence
/// only after independently validated native state is committed. It writes no WAL.
/// Poll regularly to drive service timeouts; adapter cancellation may join one
/// bounded HTTP request. Runtime resource failures stay closed until a new source
/// recovery generation instead of silently resetting resource budgets.
pub struct BinanceRecoveryDriver {
    adapter: BinanceSnapshotAdapter,
    bindings: Vec<Binding>,
    output: Vec<RawEvent>,
}
impl BinanceRecoveryDriver {
    /// Binds an already connected/subscribed service to started isolated scopes.
    /// All bindings must share one source and have distinct canonical instruments.
    /// Construction reserves control state before closing their consumer scopes.
    /// Passing the service transfers transport ownership, including on rejection.
    /// Dropping a rejected source also revokes any scopes it already owned.
    /// Enables strict typed/provider-ID trade ingress, starting fresh source
    /// recovery and discarding queued legacy output. Existing HTTP work can be
    /// cancelled/joined within its service request deadline after native closure.
    ///
    /// # Errors
    /// Rejects missing subscriptions, foreign/duplicate/mixed-source handles,
    /// non-source-validated policies, exhausted fences or allocation failure before
    /// native closure. Subsequent source activation failure leaves all bindings
    /// closed; network effects and permission revocation cannot be rolled back.
    pub fn new_resetting_analytics<S: NativeCheckpointSignal>(
        mut adapter: BinanceSnapshotAdapter,
        runtime: &mut IsolatedRuntime<S>,
        handles: &[IsolationScope],
    ) -> Result<Self, BinanceRuntimeRecoveryError> {
        if !runtime.started
            || handles.is_empty()
            || handles.len() > 512
            || !adapter.health().connected
            || adapter.recovery_symbols().len() != handles.len()
        {
            return Err(BinanceRuntimeRecoveryError::Configuration);
        }
        let mut bindings: Vec<Binding> = Vec::new();
        bindings
            .try_reserve_exact(handles.len())
            .map_err(|_| BinanceRuntimeRecoveryError::Configuration)?;
        let mut source = None;
        for handle in handles {
            let scope = runtime.scope(handle)?;
            let request = adapter
                .recovery_subscription(&scope.symbol)
                .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
            let parent = &runtime.partitions[scope.partition];
            if scope.symbol.venue != "BINANCE"
                || scope.limits.sequences != IsolationSequencePolicy::SourceValidated
                || scope.epoch >= u64::MAX - 1
                || scope.observations == u64::MAX
                || [parent.group.epoch, runtime.sources[parent.source].epoch].contains(&u64::MAX)
                || source.is_some_and(|old| old != parent.source)
                || bindings.iter().any(|old| old.symbol == scope.symbol)
                || adapter.snapshot_status(&scope.symbol).is_none()
            {
                return Err(BinanceRuntimeRecoveryError::Configuration);
            }
            source = Some(parent.source);
            bindings.push(Binding {
                handle: handle.clone(),
                symbol: scope.symbol.clone(),
                depth: request.depth_levels,
                gate: scope.gate.clone(),
                generation: None,
                observed_generation: adapter
                    .snapshot_status(&scope.symbol)
                    .map(|s| s.generation()),
                recovery_anchor: 0,
                needs_recovery: true,
                metadata: None,
                publication_attempted: false,
                last_error: None,
            });
        }
        // All pure/fallible binding preflight precedes closure. Consumers must
        // be closed before source activation can cancel/reset live transport.
        let mut source_scopes = Vec::new();
        source_scopes
            .try_reserve_exact(bindings.len())
            .map_err(|_| BinanceRuntimeRecoveryError::Configuration)?;
        source_scopes.extend(
            bindings
                .iter()
                .map(|binding| (binding.symbol.clone(), binding.gate.clone())),
        );
        adapter.configure_readiness_scopes(&source_scopes)?;
        for binding in &bindings {
            runtime.pause_scope(&binding.handle)?;
        }
        adapter
            .enable_strict_trade_ingress()
            .map_err(BinanceRuntimeRecoveryError::Source)?;
        for binding in &mut bindings {
            binding.observed_generation = adapter
                .snapshot_status(&binding.symbol)
                .map(|s| s.generation());
        }
        Ok(Self {
            adapter,
            bindings,
            output: Vec::new(),
        })
    }

    /// Supplies trusted pinned metadata separately from actual source recovery.
    /// Replacing metadata revokes admission and requires a new publication and
    /// subsequent signal. It does not reset native analytics or open a resource.
    ///
    /// # Errors
    /// Rejects unbound handles and mismatched profiles before changing admission.
    pub fn set_metadata(
        &mut self,
        handle: &IsolationScope,
        metadata: BinanceRecoveryMetadata,
    ) -> Result<(), BinanceRuntimeRecoveryError> {
        let binding = self
            .bindings
            .iter_mut()
            .find(|b| {
                b.handle.slot == handle.slot && Arc::ptr_eq(&b.handle.context, &handle.context)
            })
            .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
        if binding.gate.definition().profile() != metadata.profile {
            return Err(BinanceRuntimeRecoveryError::Readiness(
                ReadinessError::ProfileMismatch,
            ));
        }
        binding.gate.revoke()?;
        binding.metadata = Some(metadata);
        binding.publication_attempted = false;
        Ok(())
    }
    /// Borrows source diagnostics without exposing mutable transport ownership.
    pub fn adapter(&self) -> &BinanceSnapshotAdapter {
        &self.adapter
    }
    /// Returns the most recent per-scope failure, if this driver owns the handle.
    pub fn last_error(&self, handle: &IsolationScope) -> Option<BinanceRuntimeRecoveryError> {
        self.bindings
            .iter()
            .find(|b| {
                b.handle.slot == handle.slot && Arc::ptr_eq(&b.handle.context, &handle.context)
            })
            .and_then(|b| b.last_error)
    }
    /// Revokes all bound consumers before cancelling/joining the owned service.
    /// Native diagnostic state is retained; this service cannot be restarted.
    pub fn cancel(&mut self) {
        for binding in &mut self.bindings {
            let _ = binding.gate.revoke();
            binding.needs_recovery = true;
            binding.last_error = Some(BinanceRuntimeRecoveryError::Source(
                BinanceSnapshotError::Cancelled,
            ));
        }
        self.adapter.cancel();
    }
}
impl Drop for BinanceRecoveryDriver {
    fn drop(&mut self) {
        for binding in &self.bindings {
            let _ = binding.gate.revoke();
        }
    }
}
