//! Bounded source telemetry; recording never creates event-derived metric labels.
//!
//! Key declarations and helpers are `contracts`, `export`, `queue`, `SourceTelemetry`. The file is
//! grouped under `crates/of_runtime/src/observability/source_metrics` beside `contracts`, `engine`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

mod contracts;
mod export;
#[cfg(feature = "async-supervisor")]
mod queue;
pub use contracts::*;
pub use export::source_metrics_prometheus;
#[cfg(feature = "async-supervisor")]
pub(crate) use queue::TimedSupervisedEvent;

use super::metrics::RuntimeLatencyHistogram;
use contracts::STAGES;
use of_adapters::{AdapterOperationalStatus, RawEvent};

#[derive(Default)]
pub(crate) struct SourceTelemetry {
    histograms: [RuntimeLatencyHistogram; STAGES.len()],
    attempts: u64,
    successes: u64,
    errors: u64,
    discarded: u64,
    poll_errors: u64,
    queue_depth: usize,
    queue_peak: usize,
    #[cfg(feature = "async-supervisor")]
    pub(crate) batch_ready_at: Option<u64>,
    recovery: Option<(RuntimeLatencyStage, u64)>,
    recovery_started: u64,
    recovery_completed: u64,
    recovery_cancelled: u64,
    receive_enabled: bool,
    receive_unavailable: u64,
    invalid_times: u64,
    #[cfg(feature = "async-supervisor")]
    pub(crate) queue: Option<std::sync::Arc<queue::AsyncQueueTelemetry>>,
}
impl SourceTelemetry {
    pub(crate) fn receive_enabled(&mut self, enabled: bool) {
        self.receive_enabled = enabled;
    }
    pub(crate) fn observe(&mut self, stage: RuntimeLatencyStage, start: u64, end: u64) {
        match end.checked_sub(start) {
            Some(duration) => self.histograms[stage.index()].observe(duration),
            None => self.invalid_times = self.invalid_times.saturating_add(1),
        }
    }
    pub(crate) fn receive(&mut self, event: &RawEvent, now: u64) {
        let received = match event {
            RawEvent::Trade(t) => t.ts_recv_ns,
            RawEvent::Book(b) => b.ts_recv_ns,
        };
        if !self.receive_enabled || received == 0 {
            self.receive_unavailable = self.receive_unavailable.saturating_add(1);
        } else {
            self.observe(RuntimeLatencyStage::ReceiveToIngest, received, now);
        }
    }
    pub(crate) fn attempt(&mut self) {
        self.attempts = self.attempts.saturating_add(1);
    }
    pub(crate) fn success(&mut self) {
        self.successes = self.successes.saturating_add(1);
    }
    pub(crate) fn error(&mut self) {
        self.errors = self.errors.saturating_add(1);
    }
    pub(crate) fn discard(&mut self, count: usize) {
        self.discarded = self.discarded.saturating_add(count as u64);
    }
    pub(crate) fn poll_error(&mut self) {
        self.poll_errors = self.poll_errors.saturating_add(1);
    }
    pub(crate) fn queue_begin(&mut self, count: usize) {
        self.queue_depth = count;
        self.queue_peak = self.queue_peak.max(count);
    }
    pub(crate) fn dequeue(&mut self) {
        self.queue_depth = self.queue_depth.saturating_sub(1);
    }
    pub(crate) fn queue_clear(&mut self) {
        self.queue_depth = 0;
    }
    pub(crate) fn discard_pending(&mut self) {
        self.discard(self.queue_depth);
        self.queue_clear();
    }
    pub(crate) fn begin_recovery(&mut self, stage: RuntimeLatencyStage, now: u64) {
        if self.recovery.is_none() {
            self.recovery = Some((stage, now));
            self.recovery_started = self.recovery_started.saturating_add(1);
        }
    }
    pub(crate) fn complete_recovery(&mut self, now: u64) {
        if let Some((stage, start)) = self.recovery.take() {
            self.observe(stage, start, now);
            self.recovery_completed = self.recovery_completed.saturating_add(1);
        }
    }
    pub(crate) fn cancel_recovery(&mut self) {
        if self.recovery.take().is_some() {
            self.recovery_cancelled = self.recovery_cancelled.saturating_add(1);
        }
    }
    pub(crate) fn snapshot(
        &self,
        kind: RuntimeSourceKind,
        source_slot: usize,
        readiness: RuntimeSourceReadiness,
        now: u64,
        provider: &AdapterOperationalStatus,
    ) -> RuntimeSourceMetricsSnapshot {
        #[allow(
            unused_mut,
            reason = "the optional async feature overlays shared queue counters"
        )]
        let mut result = RuntimeSourceMetricsSnapshot {
            kind,
            source_slot,
            readiness,
            event_attempts: self.attempts,
            event_successes: self.successes,
            event_errors: self.errors,
            discarded_events: self.discarded,
            poll_errors: self.poll_errors,
            batch_queue_depth: self.queue_depth,
            batch_queue_peak: self.queue_peak,
            adapter_queue_depth: provider.queue_depth,
            adapter_queue_capacity: provider.queue_capacity,
            adapter_dropped_events: provider.dropped_events,
            adapter_gap_count: provider.gap_count,
            adapter_stale: provider.stale,
            async_queue: RuntimeAsyncQueueSnapshot::default(),
            recoveries_started: self.recovery_started,
            recoveries_completed: self.recovery_completed,
            recoveries_cancelled: self.recovery_cancelled,
            active_recovery: self.recovery.map(|(stage, _)| stage),
            recovery_age_ns: self.recovery.and_then(|(_, start)| now.checked_sub(start)),
            receive_timing_enabled: self.receive_enabled,
            receive_timing_unavailable: self.receive_unavailable,
            invalid_timing_observations: self.invalid_times,
            histograms: self.histograms.map(|histogram| histogram.snapshot()),
        };
        #[cfg(feature = "async-supervisor")]
        if let Some(queue) = &self.queue {
            queue.overlay(&mut result);
        }
        result
    }
}
