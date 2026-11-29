//! Drive source transitions before admitting live events or publishing consumers.
//!
//! Key declarations and helpers are `close`, `synchronize`, `reset`, `publish`. The file is grouped
//! under `crates/of_runtime/src/isolation/binance_recovery` beside `contracts`, `tests`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

impl BinanceRecoveryDriver {
    /// Drives one bounded adapter poll, native drain and per-scope recovery turn.
    ///
    /// Source generations close affected scopes before any batch records enter
    /// native processing. During recovery, batch records only advance observed
    /// coverage; the final accepted book seeds an explicit analytics reset and
    /// batch trades are acknowledged as discarded. The baseline is an empty
    /// ephemeral normalized journal at WAL ordinal zero, with no durability claim.
    /// Unaffected scopes continue normal input and retain admission stamps.
    /// Metadata and permission are checked independently after native publication;
    /// fresh trades must then evaluate a new signal. This never restamps old output.
    ///
    /// Per-scope errors stay in diagnostics and the report so peers keep advancing.
    /// Native queued work is bounded by `max_work` and all registered quotas. No
    /// automatic reset bypasses a live scope's resource failure in the same source
    /// generation. Calling this also drains other eligible runtime scopes under
    /// that explicit work bound. Hosts retain exclusive scheduling ownership.
    ///
    /// # Errors
    /// Rejects foreign runtime handles before polling. Global service failures or
    /// unexpected output identities close all bound scopes; previous successful
    /// native turns and external network effects are not rolled back.
    pub fn poll<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        authority: &ReadinessAuthority,
        max_work: usize,
    ) -> Result<BinanceRecoveryPollReport, BinanceRuntimeRecoveryError> {
        if max_work > 1_000_000 {
            return Err(BinanceRuntimeRecoveryError::Configuration);
        }
        for binding in &self.bindings {
            runtime.scope(&binding.handle)?;
        }
        self.output.clear();
        // Check before and after polling: a complete recovery can occur inside
        // this call without an externally observable non-ready intermediate state.
        for binding in &mut self.bindings {
            if let Err(error) = synchronize(&self.adapter, runtime, binding) {
                binding.last_error = Some(error);
            }
        }
        if let Err(error) = self.adapter.poll_service(&mut self.output) {
            self.close_all(runtime, BinanceRuntimeRecoveryError::Source(error));
            return Err(BinanceRuntimeRecoveryError::Source(error));
        }
        for binding in &mut self.bindings {
            if let Err(error) = synchronize(&self.adapter, runtime, binding) {
                binding.last_error = Some(error);
            }
        }
        let mut report = BinanceRecoveryPollReport {
            observed: self.output.len(),
            ..Default::default()
        };
        for event in &self.output {
            let symbol = match event {
                RawEvent::Book(b) => &b.symbol,
                RawEvent::Trade(t) => &t.symbol,
            };
            let Some(binding) = self.bindings.iter_mut().find(|b| &b.symbol == symbol) else {
                self.close_all(runtime, BinanceRuntimeRecoveryError::Configuration);
                return Err(BinanceRuntimeRecoveryError::Configuration);
            };
            if let Err(error) = runtime.enqueue(&binding.handle, event, DataQualityFlags::NONE) {
                if matches!(event, RawEvent::Trade(_)) {
                    report.discarded_trades += 1;
                }
                // Paused input still advances immutable high-water coverage.
                if error != IsolationError::Paused {
                    binding.last_error = Some(error.into());
                }
            }
        }
        self.output.clear();
        report.applied = runtime.drain(max_work)?.applied;
        for binding in &mut self.bindings {
            let state = runtime.scope_snapshot(&binding.handle)?;
            if !binding.needs_recovery && state.state == IsolationState::Paused {
                binding.last_error = Some(BinanceRuntimeRecoveryError::Native(
                    state.last_error.unwrap_or(IsolationError::Paused),
                ));
            }
            if binding.needs_recovery
                && self.adapter.depth_ready(&binding.symbol)
                && self
                    .adapter
                    .snapshot_status(&binding.symbol)
                    .is_some_and(|s| Some(s.generation()) != binding.generation)
            {
                let result =
                    catch_unwind(AssertUnwindSafe(|| reset(&self.adapter, runtime, binding)));
                match result {
                    Ok(Ok(reset)) => {
                        report.resets += 1;
                        report.discarded_analytics_trades = report
                            .discarded_analytics_trades
                            .saturating_add(reset.discarded_analytics_trades);
                        binding.last_error = None;
                    }
                    Ok(Err(error)) => {
                        binding.last_error = Some(error);
                    }
                    Err(_) => {
                        let _ = binding.gate.revoke();
                        binding.last_error = Some(BinanceRuntimeRecoveryError::CallbackPanic);
                    }
                }
            }
            if !binding.needs_recovery
                && !binding.publication_attempted
                && runtime.scope(&binding.handle)?.state == IsolationState::Running
                && self.adapter.depth_ready(&binding.symbol)
                && binding.metadata.is_some()
            {
                binding.publication_attempted = true;
                match catch_unwind(AssertUnwindSafe(|| {
                    publish(&self.adapter, authority, binding)
                })) {
                    Ok(Ok(())) => {
                        report.published += 1;
                        binding.last_error = None;
                    }
                    Ok(Err(error)) => {
                        let _ = binding.gate.revoke();
                        binding.last_error = Some(error);
                    }
                    Err(_) => {
                        let _ = binding.gate.revoke();
                        binding.last_error = Some(BinanceRuntimeRecoveryError::CallbackPanic);
                    }
                }
            }
            if binding.last_error.is_some() {
                report.failures += 1;
            }
        }
        Ok(report)
    }

    /// Explicitly restarts one bound source subscription after closing its native
    /// scope and invalidating old plans. Uses the original immutable symbol/depth;
    /// peers retain state and admission while actual REST/stream recovery runs.
    /// This acknowledges a new analytics-reset boundary and never resets native
    /// resource budgets under an unchanged source generation.
    ///
    /// # Errors
    /// Foreign/unbound handles reject before source effects. Later control/worker
    /// failure leaves the target closed; a lost shared transport closes all bound
    /// scopes. A rejected source restart cannot reopen the prior accepted book.
    pub fn restart_scope<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        handle: &IsolationScope,
    ) -> Result<(), BinanceRuntimeRecoveryError> {
        runtime.scope(handle)?;
        let binding = self
            .bindings
            .iter_mut()
            .find(|b| {
                b.handle.slot == handle.slot && Arc::ptr_eq(&b.handle.context, &handle.context)
            })
            .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
        if let Err(error) = close(runtime, binding) {
            binding.last_error = Some(error);
            return Err(error);
        }
        let request = SubscribeReq {
            symbol: binding.symbol.clone(),
            depth_levels: binding.depth,
        };
        if let Err(error) = self.adapter.subscribe_depth(request) {
            binding.last_error = Some(BinanceRuntimeRecoveryError::Source(error));
            if !self.adapter.health().connected {
                self.close_all(runtime, BinanceRuntimeRecoveryError::Source(error));
            }
            return Err(BinanceRuntimeRecoveryError::Source(error));
        }
        binding.observed_generation = self
            .adapter
            .snapshot_status(&binding.symbol)
            .map(|s| s.generation());
        binding.last_error = None;
        Ok(())
    }

    fn close_all<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        error: BinanceRuntimeRecoveryError,
    ) {
        for binding in &mut self.bindings {
            let generation = self
                .adapter
                .snapshot_status(&binding.symbol)
                .map(|s| s.generation());
            if generation != binding.observed_generation
                || !binding.needs_recovery
                || runtime
                    .scope(&binding.handle)
                    .is_ok_and(|s| s.state != IsolationState::Paused)
            {
                let _ = close(runtime, binding);
            }
            binding.observed_generation = generation;
            binding.last_error = Some(error);
        }
    }
}

fn close<S: NativeCheckpointSignal>(
    runtime: &mut IsolatedRuntime<S>,
    binding: &mut Binding,
) -> Result<(), BinanceRuntimeRecoveryError> {
    binding.needs_recovery = true;
    binding.publication_attempted = false;
    // A new actual source generation invalidates old native plans even if an
    // earlier native/resource fault had already closed this instrument.
    runtime.pause_scope(&binding.handle)?;
    Ok(())
}
fn synchronize<S: NativeCheckpointSignal>(
    adapter: &BinanceSnapshotAdapter,
    runtime: &mut IsolatedRuntime<S>,
    binding: &mut Binding,
) -> Result<(), BinanceRuntimeRecoveryError> {
    let status = adapter
        .snapshot_status(&binding.symbol)
        .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
    if let Some(error) = status.last_error() {
        binding.last_error = Some(BinanceRuntimeRecoveryError::Source(error));
    }
    let changed = binding.observed_generation != Some(status.generation());
    binding.observed_generation = Some(status.generation());
    if !adapter.depth_ready(&binding.symbol) || binding.generation != Some(status.generation()) {
        // Repeated unavailable polls must not consume new revocation epochs.
        if changed
            || !binding.needs_recovery
            || runtime.scope(&binding.handle)?.state != IsolationState::Paused
        {
            close(runtime, binding)?;
        }
    }
    Ok(())
}
fn reset<S: NativeCheckpointSignal>(
    adapter: &BinanceSnapshotAdapter,
    runtime: &mut IsolatedRuntime<S>,
    binding: &mut Binding,
) -> Result<IsolationSnapshotResetReport, BinanceRuntimeRecoveryError> {
    let image = adapter
        .recovery_image(&binding.symbol)
        .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
    let ticket = runtime.recovery_ticket(&binding.handle)?;
    let observed = runtime.scope_snapshot(&binding.handle)?;
    let boundary = IsolationSnapshotResetBoundary::new(
        MarketDataWalSequence(0),
        observed.observed_trade_sequence,
    )?;
    let plan = runtime.prepare_scope_snapshot_reset(
        &ticket,
        image.book(),
        boundary,
        &[],
        MarketDataWalSequence(0),
    )?;
    if !adapter.validates_recovery_image(&image) {
        return Err(BinanceRuntimeRecoveryError::Configuration);
    }
    let report = runtime.commit_scope_snapshot_reset(plan)?;
    binding.generation = Some(image.generation());
    binding.recovery_anchor = image.book().last_sequence;
    binding.needs_recovery = false;
    binding.publication_attempted = false;
    Ok(report)
}
fn publish(
    adapter: &BinanceSnapshotAdapter,
    authority: &ReadinessAuthority,
    binding: &Binding,
) -> Result<(), BinanceRuntimeRecoveryError> {
    let metadata = binding
        .metadata
        .as_ref()
        .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
    let image = adapter
        .recovery_image(&binding.symbol)
        .ok_or(BinanceRuntimeRecoveryError::Configuration)?;
    if binding.generation != Some(image.generation()) || !adapter.validates_recovery_image(&image) {
        return Err(BinanceRuntimeRecoveryError::Configuration);
    }
    let ticket = authority.begin_recovery(&binding.gate)?;
    let evidence = ReadinessEvidence::new(
        &binding.gate,
        &metadata.profile,
        metadata.generation,
        metadata.revision,
        metadata.deadline,
        binding.recovery_anchor,
        metadata.signals,
        metadata.orders,
    )?;
    authority.publish(authority.prepare(&ticket, evidence)?)?;
    Ok(())
}
