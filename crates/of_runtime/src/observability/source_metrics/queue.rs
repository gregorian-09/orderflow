//! Async delivery ownership and lock-free per-source queue measurements.
//!
//! Key declarations and helpers are `AsyncQueueTelemetry`, `add`, `TimedSupervisedEvent`. The file
//! is grouped under `crates/of_runtime/src/observability/source_metrics` beside `contracts`,
//! `engine`; the enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::{
    RuntimeClock, RuntimeLatencyHistogramSnapshot, SupervisedAdapterEvent,
    RUNTIME_LATENCY_BUCKETS_NS,
};
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Arc,
};

pub(crate) struct AsyncQueueTelemetry {
    capacity: usize,
    outstanding: AtomicUsize,
    depth: AtomicUsize,
    peak: AtomicUsize,
    received: AtomicU64,
    abandoned: AtomicU64,
    invalid: AtomicU64,
    bins: [AtomicU64; RUNTIME_LATENCY_BUCKETS_NS.len() + 1],
    sum: AtomicU64,
    maximum: AtomicU64,
}
fn add(counter: &AtomicU64, value: u64) {
    let mut old = counter.load(Ordering::Relaxed);
    loop {
        match counter.compare_exchange_weak(
            old,
            old.saturating_add(value),
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return,
            Err(current) => old = current,
        }
    }
}
impl AsyncQueueTelemetry {
    fn new(capacity: usize) -> Self {
        Self {
            capacity,
            outstanding: AtomicUsize::new(0),
            depth: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            received: AtomicU64::new(0),
            abandoned: AtomicU64::new(0),
            invalid: AtomicU64::new(0),
            bins: std::array::from_fn(|_| AtomicU64::new(0)),
            sum: AtomicU64::new(0),
            maximum: AtomicU64::new(0),
        }
    }
    pub(crate) fn overlay(&self, snapshot: &mut RuntimeSourceMetricsSnapshot) {
        let depth = self.depth.load(Ordering::Relaxed);
        let outstanding = self.outstanding.load(Ordering::Relaxed).max(depth);
        snapshot.async_queue = RuntimeAsyncQueueSnapshot {
            channel_depth: depth,
            channel_capacity: Some(self.capacity),
            outstanding,
            peak_outstanding: self.peak.load(Ordering::Relaxed).max(outstanding),
            received_events: self.received.load(Ordering::Relaxed),
            abandoned_events: self.abandoned.load(Ordering::Relaxed),
        };
        // Count derives from the same sampled exclusive bins as cumulative buckets.
        // Concurrent observation can skew sum/max slightly, but +Inf can never be
        // less than a finite bucket and count cannot disagree with sampled bins.
        let bins = self.bins.each_ref().map(|bin| bin.load(Ordering::Relaxed));
        let mut count = 0_u64;
        let buckets = std::array::from_fn(|index| {
            count = count.saturating_add(bins[index]);
            count
        });
        count = count.saturating_add(bins[RUNTIME_LATENCY_BUCKETS_NS.len()]);
        snapshot.histograms[RuntimeLatencyStage::AsyncQueue.index()] =
            RuntimeLatencyHistogramSnapshot {
                count,
                sum_ns: self.sum.load(Ordering::Relaxed),
                max_ns: self.maximum.load(Ordering::Relaxed),
                buckets,
            };
        snapshot.invalid_timing_observations = snapshot
            .invalid_timing_observations
            .saturating_add(self.invalid.load(Ordering::Relaxed));
    }
    fn observe(&self, start: u64, end: u64) {
        if let Some(duration) = end.checked_sub(start) {
            add(&self.sum, duration);
            self.maximum.fetch_max(duration, Ordering::Relaxed);
            let index = RUNTIME_LATENCY_BUCKETS_NS
                .iter()
                .position(|bound| duration <= *bound)
                .unwrap_or(RUNTIME_LATENCY_BUCKETS_NS.len());
            add(&self.bins[index], 1);
        } else {
            add(&self.invalid, 1);
        }
    }
}
impl SourceTelemetry {
    pub(crate) fn enable_async_queue(&mut self, capacity: usize) {
        self.queue = Some(Arc::new(AsyncQueueTelemetry::new(capacity)));
    }
}

/// Private event envelope: Drop accounts for every abandoned staging/channel entry.
/// One envelope is created per batch entry before any channel sends. This keeps
/// backpressure, suffix abandonment and receiver destruction attributable without
/// changing the public event layout or putting identifiers into metrics labels.
pub(crate) struct TimedSupervisedEvent {
    event: Option<SupervisedAdapterEvent>,
    telemetry: Arc<AsyncQueueTelemetry>,
    clock: Arc<dyn RuntimeClock>,
    ready_at: u64,
    enqueued: bool,
}
impl TimedSupervisedEvent {
    pub(crate) fn new(
        event: SupervisedAdapterEvent,
        telemetry: Arc<AsyncQueueTelemetry>,
        clock: Arc<dyn RuntimeClock>,
        ready_at: u64,
    ) -> Self {
        let outstanding = telemetry.outstanding.fetch_add(1, Ordering::Relaxed) + 1;
        telemetry.peak.fetch_max(outstanding, Ordering::Relaxed);
        Self {
            event: Some(event),
            telemetry,
            clock,
            ready_at,
            enqueued: false,
        }
    }
    pub(crate) fn mark_enqueued(&mut self) {
        self.telemetry.depth.fetch_add(1, Ordering::Relaxed);
        self.enqueued = true;
    }
    pub(crate) fn deliver(mut self) -> SupervisedAdapterEvent {
        self.telemetry.observe(self.ready_at, self.clock.now_ns());
        add(&self.telemetry.received, 1);
        self.event.take().expect("delivery envelope owns its event")
    }
}
impl Drop for TimedSupervisedEvent {
    fn drop(&mut self) {
        if self.enqueued {
            self.telemetry.depth.fetch_sub(1, Ordering::Relaxed);
        }
        self.telemetry.outstanding.fetch_sub(1, Ordering::Relaxed);
        if self.event.is_some() {
            add(&self.telemetry.abandoned, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdapterSupervisor, ManualRuntimeClock};
    use of_adapters::{AdapterOperationalStatus, MockAdapter};
    use of_core::{Side, SymbolId, TradePrint};

    #[test]
    fn concurrent_receipt_abandonment_and_snapshots_preserve_histogram_and_queue_invariants() {
        let mut supervisor = AdapterSupervisor::new();
        let handle = supervisor
            .add_adapter("not-a-metric-label", Box::new(MockAdapter::default()))
            .unwrap();
        let queue = Arc::new(AsyncQueueTelemetry::new(1));
        let worker_queue = queue.clone();
        let writer = std::thread::spawn(move || {
            let clock = Arc::new(ManualRuntimeClock::new(1));
            for index in 0..99 {
                let event = SupervisedAdapterEvent {
                    adapter: handle,
                    event: RawEvent::Trade(TradePrint {
                        symbol: SymbolId {
                            venue: "SIM".into(),
                            symbol: "TEST".into(),
                        },
                        price: 100,
                        size: 1,
                        aggressor_side: Side::Bid,
                        sequence: index,
                        ts_exchange_ns: 1,
                        ts_recv_ns: 1,
                    }),
                };
                let mut envelope =
                    TimedSupervisedEvent::new(event, worker_queue.clone(), clock.clone(), 0);
                envelope.mark_enqueued();
                if index % 3 != 0 {
                    envelope.deliver();
                }
            }
        });
        let telemetry = SourceTelemetry {
            queue: Some(queue),
            ..SourceTelemetry::default()
        };
        for _ in 0..99 {
            let source = telemetry.snapshot(
                RuntimeSourceKind::Supervisor,
                0,
                RuntimeSourceReadiness::TransportReady,
                1,
                &AdapterOperationalStatus::default(),
            );
            let histogram = source.histogram(RuntimeLatencyStage::AsyncQueue);
            assert!(histogram.buckets.windows(2).all(|pair| pair[0] <= pair[1]));
            assert!(histogram
                .buckets
                .iter()
                .all(|count| *count <= histogram.count));
            assert!(source.async_queue.channel_depth <= 1);
            assert!(source.async_queue.channel_depth <= source.async_queue.outstanding);
        }
        writer.join().unwrap();
        let source = telemetry.snapshot(
            RuntimeSourceKind::Supervisor,
            0,
            RuntimeSourceReadiness::TransportReady,
            1,
            &AdapterOperationalStatus::default(),
        );
        assert_eq!(
            (
                source.async_queue.received_events,
                source.async_queue.abandoned_events
            ),
            (66, 33)
        );
        assert_eq!(
            (
                source.async_queue.channel_depth,
                source.async_queue.outstanding
            ),
            (0, 0)
        );
        assert_eq!(
            (
                source.histogram(RuntimeLatencyStage::AsyncQueue).count,
                source.histogram(RuntimeLatencyStage::AsyncQueue).sum_ns
            ),
            (66, 66)
        );
    }
}
