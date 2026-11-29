//! Typed runtime latency metrics and low-cardinality exporters.
//!
//! Key declarations and helpers are `RUNTIME_LATENCY_BUCKETS_NS`,
//! `RuntimeLatencyHistogramSnapshot`, `RuntimeMetricsSnapshot`, `RuntimeMetricsExporter`,
//! `PrometheusTextExporter`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/observability` beside `wire_discovery`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

/// Finite upper bounds, in nanoseconds, used by runtime latency histograms.
///
/// The `+Inf` bucket is implicit and always equals the histogram sample count.
/// The bounds are intentionally fixed so recording a measurement never grows
/// a map or allocates on the event path.
pub const RUNTIME_LATENCY_BUCKETS_NS: [u64; 9] = [
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
    1_000_000_000,
    5_000_000_000,
    30_000_000_000,
];

/// Snapshot of one fixed-bound latency histogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuntimeLatencyHistogramSnapshot {
    /// Number of observations, including values above the final finite bound.
    pub count: u64,
    /// Saturating sum of all observed latency values in nanoseconds.
    pub sum_ns: u64,
    /// Largest observed latency in nanoseconds.
    pub max_ns: u64,
    /// Cumulative counts for [`RUNTIME_LATENCY_BUCKETS_NS`] in order.
    pub buckets: [u64; RUNTIME_LATENCY_BUCKETS_NS.len()],
}

impl Default for RuntimeLatencyHistogramSnapshot {
    fn default() -> Self {
        Self {
            count: 0,
            sum_ns: 0,
            max_ns: 0,
            buckets: [0; RUNTIME_LATENCY_BUCKETS_NS.len()],
        }
    }
}

/// Typed runtime metrics snapshot suitable for custom exporters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct RuntimeMetricsSnapshot {
    /// Number of adapter poll attempts.
    pub polls: u64,
    /// Number of adapter poll failures or circuit-open rejections.
    pub poll_errors: u64,
    /// Number of normalized events processed by the engine.
    pub processed_events: u64,
    /// Number of events rejected by a configured poll-ingress limit.
    pub backpressure_dropped_events: u64,
    /// Event processing duration histogram.
    pub event_processing_latency: RuntimeLatencyHistogramSnapshot,
    /// Adapter poll duration histogram.
    pub poll_latency: RuntimeLatencyHistogramSnapshot,
}

/// Exporter contract for typed runtime metrics snapshots.
pub trait RuntimeMetricsExporter {
    /// Renders one metrics snapshot for an external monitoring system.
    fn export(&self, snapshot: &RuntimeMetricsSnapshot) -> String;
}

/// Prometheus text-format exporter with deliberately zero dynamic labels.
#[derive(Debug, Clone, Copy, Default)]
pub struct PrometheusTextExporter;

impl PrometheusTextExporter {
    /// Creates a stateless Prometheus text exporter.
    pub const fn new() -> Self {
        Self
    }
}

impl RuntimeMetricsExporter for PrometheusTextExporter {
    fn export(&self, snapshot: &RuntimeMetricsSnapshot) -> String {
        let mut output = String::new();
        write_counter(
            &mut output,
            "orderflow_runtime_polls_total",
            "Total adapter poll attempts.",
            snapshot.polls,
        );
        write_counter(
            &mut output,
            "orderflow_runtime_poll_errors_total",
            "Total adapter poll failures or circuit-open rejections.",
            snapshot.poll_errors,
        );
        write_counter(
            &mut output,
            "orderflow_runtime_processed_events_total",
            "Total normalized events processed by the runtime.",
            snapshot.processed_events,
        );
        write_counter(
            &mut output,
            "orderflow_runtime_backpressure_dropped_events_total",
            "Total events rejected by the configured poll-ingress limit.",
            snapshot.backpressure_dropped_events,
        );
        write_histogram(
            &mut output,
            "orderflow_runtime_event_processing_latency_nanoseconds",
            "Normalized event processing latency in nanoseconds.",
            &snapshot.event_processing_latency,
        );
        write_histogram(
            &mut output,
            "orderflow_runtime_poll_latency_nanoseconds",
            "Adapter poll latency in nanoseconds.",
            &snapshot.poll_latency,
        );
        output
    }
}

impl RuntimeMetricsSnapshot {
    /// Renders this snapshot using the built-in Prometheus exporter.
    pub fn prometheus_text(self) -> String {
        PrometheusTextExporter::new().export(&self)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RuntimeMetrics {
    polls: u64,
    poll_errors: u64,
    event_processing_latency: RuntimeLatencyHistogram,
    poll_latency: RuntimeLatencyHistogram,
}

impl RuntimeMetrics {
    pub(crate) fn record_poll(&mut self) {
        self.polls = self.polls.saturating_add(1);
    }

    pub(crate) fn record_poll_error(&mut self) {
        self.poll_errors = self.poll_errors.saturating_add(1);
    }

    pub(crate) fn record_event_processing_latency(&mut self, latency_ns: u64) {
        self.event_processing_latency.observe(latency_ns);
    }

    pub(crate) fn record_poll_latency(&mut self, latency_ns: u64) {
        self.poll_latency.observe(latency_ns);
    }

    pub(crate) fn snapshot(
        &self,
        processed_events: u64,
        backpressure_dropped_events: u64,
    ) -> RuntimeMetricsSnapshot {
        RuntimeMetricsSnapshot {
            polls: self.polls,
            poll_errors: self.poll_errors,
            processed_events,
            backpressure_dropped_events,
            event_processing_latency: self.event_processing_latency.snapshot(),
            poll_latency: self.poll_latency.snapshot(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RuntimeLatencyHistogram {
    count: u64,
    sum_ns: u64,
    max_ns: u64,
    buckets: [u64; RUNTIME_LATENCY_BUCKETS_NS.len()],
}

impl RuntimeLatencyHistogram {
    pub(crate) fn observe(&mut self, latency_ns: u64) {
        self.count = self.count.saturating_add(1);
        self.sum_ns = self.sum_ns.saturating_add(latency_ns);
        self.max_ns = self.max_ns.max(latency_ns);
        if let Some(index) = RUNTIME_LATENCY_BUCKETS_NS
            .iter()
            .position(|bound| latency_ns <= *bound)
        {
            self.buckets[index] = self.buckets[index].saturating_add(1);
        }
    }

    pub(crate) fn snapshot(self) -> RuntimeLatencyHistogramSnapshot {
        let mut cumulative: u64 = 0;
        let mut buckets = [0; RUNTIME_LATENCY_BUCKETS_NS.len()];
        for (index, count) in self.buckets.into_iter().enumerate() {
            cumulative = cumulative.saturating_add(count);
            buckets[index] = cumulative;
        }
        RuntimeLatencyHistogramSnapshot {
            count: self.count,
            sum_ns: self.sum_ns,
            max_ns: self.max_ns,
            buckets,
        }
    }
}

fn write_counter(output: &mut String, name: &str, help: &str, value: u64) {
    output.push_str("# HELP ");
    output.push_str(name);
    output.push(' ');
    output.push_str(help);
    output.push('\n');
    output.push_str("# TYPE ");
    output.push_str(name);
    output.push_str(" counter\n");
    output.push_str(name);
    output.push(' ');
    output.push_str(&value.to_string());
    output.push('\n');
}

fn write_histogram(
    output: &mut String,
    name: &str,
    help: &str,
    snapshot: &RuntimeLatencyHistogramSnapshot,
) {
    output.push_str("# HELP ");
    output.push_str(name);
    output.push(' ');
    output.push_str(help);
    output.push('\n');
    output.push_str("# TYPE ");
    output.push_str(name);
    output.push_str(" histogram\n");
    for (bound, count) in RUNTIME_LATENCY_BUCKETS_NS
        .iter()
        .zip(snapshot.buckets.iter())
    {
        output.push_str(name);
        output.push_str("_bucket{le=\"");
        output.push_str(&bound.to_string());
        output.push_str("\"} ");
        output.push_str(&count.to_string());
        output.push('\n');
    }
    output.push_str(name);
    output.push_str("_bucket{le=\"+Inf\"} ");
    output.push_str(&snapshot.count.to_string());
    output.push('\n');
    output.push_str(name);
    output.push_str("_sum ");
    output.push_str(&snapshot.sum_ns.to_string());
    output.push('\n');
    output.push_str(name);
    output.push_str("_count ");
    output.push_str(&snapshot.count.to_string());
    output.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn histogram_snapshot_is_cumulative_and_bounded() {
        let mut metrics = RuntimeMetrics::default();
        metrics.record_event_processing_latency(1_000);
        metrics.record_event_processing_latency(2_000);
        metrics.record_event_processing_latency(31_000_000_000);

        let snapshot = metrics.snapshot(3, 0);
        assert_eq!(snapshot.event_processing_latency.count, 3);
        assert_eq!(snapshot.event_processing_latency.buckets[0], 1);
        assert_eq!(snapshot.event_processing_latency.buckets[1], 2);
        assert_eq!(snapshot.event_processing_latency.buckets[8], 2);
        assert_eq!(snapshot.event_processing_latency.max_ns, 31_000_000_000);
    }

    #[test]
    fn prometheus_export_has_fixed_names_and_histogram_inf_bucket() {
        let mut metrics = RuntimeMetrics::default();
        metrics.record_poll();
        metrics.record_poll_error();
        let snapshot = metrics.snapshot(4, 2);
        let text = snapshot.prometheus_text();

        assert!(text.contains("# TYPE orderflow_runtime_polls_total counter"));
        assert!(text.contains("orderflow_runtime_processed_events_total 4"));
        assert!(text.contains(
            "orderflow_runtime_event_processing_latency_nanoseconds_bucket{le=\"+Inf\"} 0"
        ));
        assert!(!text.contains("symbol="));
        assert!(!text.contains("sequence="));
    }
}
