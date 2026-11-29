//! Accepted source tails are the only input admitted to native processing.
//!
//! Key declarations and helpers are `event_symbol`. The file is grouped under
//! `crates/of_runtime/src/isolation/nasdaq_recovery` beside `contracts`, `metadata`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

impl<C: ItchTradeClassifier> NasdaqRecoveryDriver<C> {
    /// Drives bounded source I/O, accepted metadata, native work and publication.
    /// `received_ns` and authority deadlines must use the same nondecreasing host
    /// epoch. Original payload receipts retain their age through retransmission.
    /// Source gaps close consumers immediately inside source polling. Already
    /// verified queued native input may drain while transport recovery proceeds.
    /// Continuous accepted tails skip the source's baseline quote prefix and
    /// preserve native history and work budgets. Snapshot boundaries deliberately
    /// reset analytics before replaying their available tail, bounded by each
    /// scope's reconstruction/epoch limits. `max_work` bounds normal live draining
    /// and can also drain other registered scopes. Fresh signals require a later
    /// actual trade after consumer publication; cached output is never restamped.
    ///
    /// Per-scope native/publication failures remain diagnostic so peers progress.
    /// No native failure is automatically cleared by continuous source recovery.
    /// Operator parent fences must be explicitly removed before publication.
    ///
    /// # Errors
    /// Foreign handles and invalid work bounds reject before I/O. Source errors,
    /// classifier panic or inconsistent accepted evidence close all bindings and
    /// require explicit restart; earlier native work/network effects persist.
    pub fn poll_at<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        authority: &ReadinessAuthority,
        received_ns: u64,
        max_work: usize,
    ) -> Result<NasdaqRecoveryPollReport, Error> {
        if max_work > 1_000_000 {
            return Err(Error::Configuration);
        }
        for binding in &self.bindings {
            runtime.scope(&binding.handle)?;
        }
        if let Some(error) = self.terminal {
            return Err(error);
        }
        self.output.clear();
        let result = catch_unwind(AssertUnwindSafe(|| {
            self.adapter.poll_at(&mut self.output, received_ns)
        }));
        let failure = match result {
            Ok(Ok(_)) => None,
            Ok(Err(_)) => Some(Error::Source),
            Err(_) => Some(Error::CallbackPanic),
        };
        if let Some(error) = failure {
            self.fail_source(runtime, error);
            return Err(error);
        }
        let mut report = NasdaqRecoveryPollReport {
            observed: self.output.len(),
            ..Default::default()
        };
        let state = self.adapter.service_status().map(|s| s.state);
        if state.is_none_or(|s| s == ItchServiceState::Closed) {
            self.fail_source(runtime, Error::Source);
            return Err(Error::Source);
        }
        let source_live = state == Some(ItchServiceState::Live);
        if source_live {
            let Some(batch) = self.adapter.last_batch() else {
                self.fail_source(runtime, Error::Configuration);
                return Err(Error::Configuration);
            };
            if self.batch != Some(batch) {
                if let Err(error) = self.accept_batch(runtime, batch, received_ns, &mut report) {
                    self.fail_source(runtime, error);
                    return Err(error);
                }
            } else if !self.output.is_empty() {
                self.fail_source(runtime, Error::Configuration);
                return Err(Error::Configuration);
            }
        }
        self.output.clear();
        report.applied += runtime.drain(max_work)?.applied;
        for binding in &mut self.bindings {
            if runtime.scope(&binding.handle)?.state == IsolationState::Paused && !self.reset_next {
                binding.fault = Some(Error::Native(
                    runtime
                        .scope(&binding.handle)?
                        .last_error
                        .unwrap_or(IsolationError::Paused),
                ));
            }
            // Source-owned revocation also covers holes filled inside one poll.
            // Admission checks expiry and catches clock panic independently per leaf.
            let result = catch_unwind(AssertUnwindSafe(|| {
                publication::refresh_publication(
                    &self.adapter,
                    &self.metadata,
                    self.batch,
                    runtime,
                    authority,
                    binding,
                    received_ns,
                    source_live && !self.reset_next,
                )
            }));
            match result {
                Ok(Ok(published)) => report.published += usize::from(published),
                Ok(Err(error)) => {
                    if binding.last_error != Some(error) || binding.published {
                        let _ = binding.gate.revoke();
                    }
                    binding.published = false;
                    binding.last_error = Some(error);
                }
                Err(_) => {
                    let _ = binding.gate.revoke();
                    binding.published = false;
                    binding.attempted = true;
                    binding.last_error = Some(Error::CallbackPanic);
                }
            }
            if let Some(error) = binding.fault {
                binding.last_error = Some(error);
            }
            if binding.last_error.is_some() {
                report.failures += 1;
            }
        }
        Ok(report)
    }

    fn accept_batch<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        batch: ItchNormalizedBatch,
        now: u64,
        report: &mut NasdaqRecoveryPollReport,
    ) -> Result<(), Error> {
        let image = self
            .adapter
            .recovery_image(&self.bindings[0].symbol)
            .ok_or(Error::Configuration)?;
        if image.batch() != batch || image.baseline_event_count() > self.output.len() {
            return Err(Error::Configuration);
        }
        if let Some(previous) = self.batch {
            if previous.session != batch.session {
                return Err(Error::Configuration);
            }
            let after = match batch.trade_history {
                ItchTradeHistory::Continuous { after }
                | ItchTradeHistory::SnapshotGap { after, .. } => after,
                _ => return Err(Error::Configuration),
            };
            // Explicit restart acknowledges a baseline beyond an accepted
            // source batch that may have failed before driver handoff. The
            // owned source and native observed-input fences still validate it.
            if after != previous.through_sequence && !self.reset_next {
                return Err(Error::Configuration);
            }
        }
        let gap = matches!(batch.trade_history, ItchTradeHistory::SnapshotGap { .. });
        let reset = self.reset_next || gap;
        let metadata_ok = self.admit_metadata(batch, now, gap);
        let prefix = image.baseline_event_count();
        for event in &self.output {
            let symbol = event_symbol(event);
            if !self.bindings.iter().any(|b| &b.symbol == symbol) {
                return Err(Error::Configuration);
            }
        }
        for binding in &mut self.bindings {
            if reset {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    super::snapshot::reset_scope(
                        &self.adapter,
                        runtime,
                        binding,
                        &self.output[prefix..],
                    )
                }));
                match result {
                    Ok(Ok(reset)) => {
                        report.resets += 1;
                        report.applied += reset.native.replayed_events;
                        report.discarded_analytics_trades = report
                            .discarded_analytics_trades
                            .saturating_add(reset.discarded_analytics_trades);
                        binding.fault = None;
                        binding.last_error = None;
                    }
                    Ok(Err(error)) => {
                        binding.fault = Some(error);
                    }
                    Err(_) => {
                        binding.fault = Some(Error::CallbackPanic);
                    }
                }
                binding.published = false;
                binding.attempted = false;
            } else {
                for event in self.output[prefix..]
                    .iter()
                    .filter(|e| event_symbol(e) == &binding.symbol)
                {
                    if let Err(error) =
                        runtime.enqueue(&binding.handle, event, DataQualityFlags::NONE)
                    {
                        binding.fault = Some(error.into());
                    }
                }
            }
            if !metadata_ok {
                binding.last_error = Some(Error::Metadata);
            }
        }
        self.batch = Some(batch);
        self.reset_next = false;
        Ok(())
    }

    fn fail_source<S: NativeCheckpointSignal>(
        &mut self,
        runtime: &mut IsolatedRuntime<S>,
        error: Error,
    ) {
        self.cancel();
        self.terminal = Some(error);
        self.output.clear();
        for binding in &mut self.bindings {
            let _ = runtime.pause_scope(&binding.handle);
            binding.last_error = Some(error);
        }
    }
}

pub(super) fn event_symbol(event: &RawEvent) -> &SymbolId {
    match event {
        RawEvent::Book(b) => &b.symbol,
        RawEvent::Trade(t) => &t.symbol,
    }
}
