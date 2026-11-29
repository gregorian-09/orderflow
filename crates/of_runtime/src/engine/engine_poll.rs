//! Runtime poll-buffer ownership and batch admission.
//!
//! Key declarations and helpers are `DEFAULT_POLL_BUFFER_RETENTION`, `PollEventBuffer`. The file is
//! grouped under `crates/of_runtime/src/engine` beside `clock`, `engine`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;

const DEFAULT_POLL_BUFFER_RETENTION: usize = 4096;

/// Owns only empty event-vector storage between calls; event payloads are
/// always dropped before applying the retention limit, including error paths.
pub(super) struct PollEventBuffer {
    events: Vec<RawEvent>,
    retention: usize,
}

impl Default for PollEventBuffer {
    fn default() -> Self {
        Self {
            events: Vec::new(),
            retention: DEFAULT_POLL_BUFFER_RETENTION,
        }
    }
}

impl PollEventBuffer {
    pub(super) fn take(&mut self) -> Vec<RawEvent> {
        std::mem::take(&mut self.events)
    }

    pub(super) fn recycle(&mut self, mut events: Vec<RawEvent>) {
        events.clear();
        if events.capacity() <= self.retention {
            self.events = events;
        }
        // An oversized allocation is dropped rather than pinned by one burst.
    }
}

impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    /// Configures how many input-event slots may be retained between polls.
    ///
    /// The default is 4,096 slots, allocated lazily. A value of zero disables
    /// retention. Buffers whose actual allocation capacity exceeds this limit
    /// are released after the poll, even if the adapter returned few events.
    /// Lowering the limit immediately releases oversized idle input storage.
    ///
    /// This bounds retained empty-vector storage, not an adapter's transient
    /// allocation or batch size, event payload allocations, `last_events()`, or
    /// analytics. Use [`Self::with_max_events_per_poll`] and an ingress policy
    /// separately to control event admission. No event is dropped because of
    /// this retention setting, and polling, readiness and output order are unchanged.
    pub fn with_poll_buffer_retention(mut self, max_retained_events: usize) -> Self {
        self.set_poll_buffer_retention(max_retained_events);
        self
    }

    /// Sets the retained input-slot budget without changing admission policy or events.
    ///
    /// Zero disables retention. An idle buffer exceeding the new bound is
    /// released immediately; the last-event snapshot remains unchanged.
    pub fn set_poll_buffer_retention(&mut self, max_retained_events: usize) {
        self.poll_events.retention = max_retained_events;
        if self.poll_events.events.capacity() > max_retained_events {
            self.poll_events.events = Vec::new();
        }
    }

    /// Returns the configured input-slot retention budget; zero disables reuse.
    pub fn poll_buffer_retention(&self) -> usize {
        self.poll_events.retention
    }

    /// Returns the currently retained empty input-vector capacity, in event slots.
    ///
    /// This is an allocation diagnostic, not a count of pending or last events.
    /// It never exceeds [`Self::poll_buffer_retention`] after a returned poll.
    pub fn poll_buffer_capacity(&self) -> usize {
        self.poll_events.events.capacity()
    }

    /// Polls the adapter once and processes the returned events in their original order.
    ///
    /// Reuses empty input-vector storage within [`Self::poll_buffer_retention`].
    /// Every returned error clears unprocessed input and either recycles the
    /// allocation or releases it if oversized. An adapter may append events and
    /// then fail; those events are never admitted or carried into the next poll.
    /// Existing `last_events()` and ingress-policy behavior is preserved.
    ///
    /// # Errors
    /// Returns existing not-started, circuit-breaker, adapter, event-processing,
    /// audit or backpressure errors. This does not make processing transactional:
    /// an event-processing error can follow earlier successfully applied events.
    pub fn poll_once(&mut self, quality_flags: DataQualityFlags) -> Result<usize, RuntimeError> {
        self.checkpoint_domain_mutated();
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }

        if quality_flags.bits() != 0 {
            self.revoke_consumer_scopes();
        }
        let now_ns = self.clock.now_ns();
        let faults = self.fault_injection.begin_poll();
        self.runtime_metrics.record_poll();
        if self.circuit_breaker.is_open_at(now_ns) {
            self.runtime_metrics.record_poll_error();
            self.source_telemetry.poll_error();
            self.revoke_consumer_scopes();
            self.fault_injection.finish_poll();
            let effective_quality =
                combine_quality_flags(quality_flags, DataQualityFlags::ADAPTER_DEGRADED);
            self.update_health_state(effective_quality);
            return Err(RuntimeError::Adapter(format!(
                "circuit_open: cooldown_ms={} consecutive_failures={}",
                self.circuit_breaker.cooldown_ms, self.circuit_breaker.consecutive_failures
            )));
        }

        if faults
            .iter()
            .any(|fault| matches!(fault, RuntimeFault::AdapterPollFailure))
        {
            self.fault_injection
                .apply_batch_faults(&faults, &mut Vec::new());
            self.runtime_metrics.record_poll_error();
            self.source_telemetry.poll_error();
            self.revoke_consumer_scopes();
            let finished_ns = self.clock.now_ns();
            self.runtime_metrics
                .record_poll_latency(finished_ns.saturating_sub(now_ns));
            self.circuit_breaker.record_failure(now_ns);
            self.fault_injection.finish_poll();
            let effective_quality =
                combine_quality_flags(quality_flags, DataQualityFlags::ADAPTER_DEGRADED);
            self.update_health_state(effective_quality);
            return Err(RuntimeError::Adapter(injected_poll_error().to_string()));
        }

        let mut events = self.poll_events.take();
        let result = self.poll_adapter_batch(&mut events, &faults, now_ns, quality_flags);
        self.source_telemetry.queue_clear();
        self.poll_events.recycle(events);
        result
    }

    fn poll_adapter_batch(
        &mut self,
        events: &mut Vec<RawEvent>,
        faults: &[RuntimeFault],
        now_ns: u64,
        quality_flags: DataQualityFlags,
    ) -> Result<usize, RuntimeError> {
        let polled_at_ns = self.clock.now_ns();
        if let Err(err) = self.adapter.poll(events) {
            self.source_telemetry.queue_begin(events.len());
            self.source_telemetry.discard(events.len());
            self.runtime_metrics.record_poll_error();
            self.source_telemetry.poll_error();
            self.revoke_consumer_scopes();
            let finished_ns = self.clock.now_ns();
            self.runtime_metrics
                .record_poll_latency(finished_ns.saturating_sub(now_ns));
            self.source_telemetry.observe(
                RuntimeLatencyStage::AdapterPoll,
                polled_at_ns,
                finished_ns,
            );
            self.circuit_breaker.record_failure(now_ns);
            self.fault_injection.finish_poll();
            let effective_quality =
                combine_quality_flags(quality_flags, DataQualityFlags::ADAPTER_DEGRADED);
            self.update_health_state(effective_quality);
            return Err(RuntimeError::Adapter(err.to_string()));
        }
        let batch_ready_ns = self.clock.now_ns();
        self.runtime_metrics
            .record_poll_latency(batch_ready_ns.saturating_sub(now_ns));
        self.source_telemetry.observe(
            RuntimeLatencyStage::AdapterPoll,
            polled_at_ns,
            batch_ready_ns,
        );
        self.circuit_breaker.record_success();

        let injected_quality = self.fault_injection.apply_batch_faults(faults, events);
        let drained_events = events.len();
        self.source_telemetry.queue_begin(drained_events);
        let mut effective_quality = combine_quality_flags(quality_flags, injected_quality);
        let backpressure = self
            .max_events_per_poll
            .filter(|max| drained_events > *max)
            .map(|max| {
                let dropped = if matches!(self.ingress_policy, IngressPolicy::FailClosed) {
                    drained_events
                } else {
                    drained_events.saturating_sub(max)
                };
                self.backpressure_dropped_events = self
                    .backpressure_dropped_events
                    .saturating_add(dropped as u64);
                self.source_telemetry.discard(dropped);
                events.truncate(max);
                dropped
            });

        if backpressure.is_some() {
            self.revoke_consumer_scopes();
            effective_quality =
                combine_quality_flags(effective_quality, DataQualityFlags::ADAPTER_DEGRADED);
        }

        let fail_closed =
            backpressure.is_some() && matches!(self.ingress_policy, IngressPolicy::FailClosed);
        if fail_closed {
            self.domain.last_events.clear();
            self.source_telemetry.cancel_recovery();
            self.started = false;
            self.readiness = RuntimeReadiness::FailedClosed;
        } else {
            self.domain.last_events = events.clone();
        }

        self.source_telemetry.queue_begin(events.len());
        if !fail_closed {
            for event in events.drain(..) {
                self.source_telemetry.dequeue();
                self.source_telemetry.observe(
                    RuntimeLatencyStage::IngressQueue,
                    batch_ready_ns,
                    self.clock.now_ns(),
                );
                if let Err(error) = self.process_event(event, effective_quality, true) {
                    self.source_telemetry.discard_pending();
                    self.fault_injection.finish_poll();
                    return Err(error);
                }
            }
        }
        self.fault_injection.finish_poll();
        self.update_health_state(effective_quality);

        if let Some(dropped) = backpressure {
            self.audit_event(
                "backpressure",
                &format!(
                    "{{\"drained_events\":{},\"processed_events\":{},\"dropped_events\":{},\"max_events_per_poll\":{}}}",
                    drained_events,
                    self.domain.last_events.len(),
                    dropped,
                    self.max_events_per_poll.unwrap_or(0)
                ),
            )?;
            if fail_closed {
                self.audit_event(
                    "runtime_failed_closed",
                    &format!(
                        "{{\"reason\":\"backpressure\",\"ingress_policy\":\"{}\"}}",
                        self.ingress_policy.id()
                    ),
                )?;
            }
            let message = if fail_closed {
                format!(
                    "backpressure: policy={} drained_events={drained_events} processed_events={} dropped_events={dropped} max_events_per_poll={}",
                    self.ingress_policy.id(),
                    self.domain.last_events.len(),
                    self.max_events_per_poll.unwrap_or(0)
                )
            } else {
                format!(
                    "backpressure: drained_events={drained_events} processed_events={} dropped_events={dropped} max_events_per_poll={}",
                    self.domain.last_events.len(),
                    self.max_events_per_poll.unwrap_or(0)
                )
            };
            return Err(RuntimeError::Adapter(message));
        }

        Ok(self.domain.last_events.len())
    }
}
