//! Control-plane exposition with only fixed stage/readiness and registered-slot labels.
//!
//! Key declarations and helpers are `source_metrics_prometheus`, `value`. The file is grouped under
//! `crates/of_runtime/src/observability/source_metrics` beside `contracts`, `engine`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::{contracts::STAGES, RuntimeSourceMetricsSnapshot};
use crate::RUNTIME_LATENCY_BUCKETS_NS;
use std::fmt::{Display, Write};

/// Exports distinct source snapshots in Prometheus text format.
///
/// Labels contain only fixed owner/stage/readiness values and registered numeric
/// slots. Cardinality is proportional to host-registered adapters, never market
/// events or symbols. Callers combining engines must provide separate scrape
/// targets or otherwise distinguish their slot namespaces. This control-plane
/// operation allocates; recording measurements does not. Legacy metrics/exporters
/// retain their existing output. Provider counters that can reset are gauges.
pub fn source_metrics_prometheus(sources: &[RuntimeSourceMetricsSnapshot]) -> String {
    let mut out = String::new();
    for (name, kind, help) in [
        (
            "event_attempts_total",
            "counter",
            "Runtime event processing or delivery attempts.",
        ),
        (
            "event_successes_total",
            "counter",
            "Successful runtime event attempts.",
        ),
        (
            "event_errors_total",
            "counter",
            "Runtime event attempts returning errors.",
        ),
        (
            "discarded_events_total",
            "counter",
            "Events discarded without an attempt.",
        ),
        (
            "poll_errors_total",
            "counter",
            "Failed poll attempts, including circuit-open and injected rejections.",
        ),
        (
            "batch_queue_depth",
            "gauge",
            "Current synchronous pending batch depth.",
        ),
        (
            "batch_queue_peak",
            "gauge",
            "Largest offered synchronous batch.",
        ),
        (
            "adapter_queue_depth",
            "gauge",
            "Provider-reported queue depth.",
        ),
        (
            "adapter_queue_capacity",
            "gauge",
            "Known provider queue capacity; omitted when unknown.",
        ),
        (
            "adapter_reported_drops",
            "gauge",
            "Provider drop counter, possibly reset on reconnect.",
        ),
        (
            "adapter_reported_gaps",
            "gauge",
            "Provider gap counter, possibly reset on reconnect.",
        ),
        ("adapter_stale", "gauge", "Provider freshness concern."),
        (
            "async_channel_depth",
            "gauge",
            "Source events in the shared async channel.",
        ),
        (
            "async_channel_capacity",
            "gauge",
            "Known shared channel capacity; not reserved per source.",
        ),
        (
            "async_outstanding",
            "gauge",
            "Source staging plus channel events.",
        ),
        (
            "async_peak_outstanding",
            "gauge",
            "Largest source staging plus channel depth.",
        ),
        (
            "async_received_events_total",
            "counter",
            "Async events returned to the consumer.",
        ),
        (
            "async_abandoned_events_total",
            "counter",
            "Async events dropped before consumer receipt.",
        ),
        (
            "recoveries_started_total",
            "counter",
            "Recovery spans begun.",
        ),
        (
            "recoveries_completed_total",
            "counter",
            "Recovery spans completed at matching readiness.",
        ),
        (
            "recoveries_cancelled_total",
            "counter",
            "Recovery spans abandoned without readiness.",
        ),
        (
            "recovery_active",
            "gauge",
            "Whether a recovery span remains active.",
        ),
        (
            "recovery_age_nanoseconds",
            "gauge",
            "Valid active recovery age; omitted when unavailable.",
        ),
        (
            "receive_timing_enabled",
            "gauge",
            "Whether compatible-clock receive timing is enabled.",
        ),
        (
            "receive_timing_unavailable_total",
            "counter",
            "Disabled or missing receive-time measurements.",
        ),
        (
            "invalid_timing_observations_total",
            "counter",
            "Rejected incompatible or reversed timing observations.",
        ),
        (
            "readiness",
            "gauge",
            "Current readiness, without inferring book validity from connectivity.",
        ),
        (
            "latency_nanoseconds",
            "histogram",
            "Measured duration at a named runtime boundary.",
        ),
    ] {
        let _ = writeln!(out, "# HELP orderflow_runtime_source_{name} {help}\n# TYPE orderflow_runtime_source_{name} {kind}");
    }
    for source in sources {
        let labels = format!(
            "owner=\"{}\",source_slot=\"{}\"",
            source.kind.id(),
            source.source_slot
        );
        macro_rules! sample {
            ($name:literal, $value:expr) => {
                value(&mut out, $name, &labels, $value);
            };
        }
        sample!("event_attempts_total", source.event_attempts);
        sample!("event_successes_total", source.event_successes);
        sample!("event_errors_total", source.event_errors);
        sample!("discarded_events_total", source.discarded_events);
        sample!("poll_errors_total", source.poll_errors);
        sample!("batch_queue_depth", source.batch_queue_depth);
        sample!("batch_queue_peak", source.batch_queue_peak);
        sample!("adapter_queue_depth", source.adapter_queue_depth);
        if let Some(capacity) = source.adapter_queue_capacity {
            sample!("adapter_queue_capacity", capacity);
        }
        sample!("adapter_reported_drops", source.adapter_dropped_events);
        sample!("adapter_reported_gaps", source.adapter_gap_count);
        sample!("adapter_stale", u8::from(source.adapter_stale));
        sample!("async_channel_depth", source.async_queue.channel_depth);
        if let Some(capacity) = source.async_queue.channel_capacity {
            sample!("async_channel_capacity", capacity);
        }
        sample!("async_outstanding", source.async_queue.outstanding);
        sample!(
            "async_peak_outstanding",
            source.async_queue.peak_outstanding
        );
        sample!(
            "async_received_events_total",
            source.async_queue.received_events
        );
        sample!(
            "async_abandoned_events_total",
            source.async_queue.abandoned_events
        );
        sample!("recoveries_started_total", source.recoveries_started);
        sample!("recoveries_completed_total", source.recoveries_completed);
        sample!("recoveries_cancelled_total", source.recoveries_cancelled);
        sample!(
            "recovery_active",
            u8::from(source.active_recovery.is_some())
        );
        if let Some(age) = source.recovery_age_ns {
            sample!("recovery_age_nanoseconds", age);
        }
        sample!(
            "receive_timing_unavailable_total",
            source.receive_timing_unavailable
        );
        sample!(
            "invalid_timing_observations_total",
            source.invalid_timing_observations
        );
        sample!(
            "receive_timing_enabled",
            u8::from(source.receive_timing_enabled)
        );
        value(
            &mut out,
            "readiness",
            &format!("{labels},state=\"{}\"", source.readiness.id()),
            1,
        );
        for stage in STAGES {
            let histogram = source.histogram(stage);
            let labels = format!("{labels},stage=\"{}\"", stage.id());
            for (bound, count) in RUNTIME_LATENCY_BUCKETS_NS.iter().zip(histogram.buckets) {
                value(
                    &mut out,
                    "latency_nanoseconds_bucket",
                    &format!("{labels},le=\"{bound}\""),
                    count,
                );
            }
            value(
                &mut out,
                "latency_nanoseconds_bucket",
                &format!("{labels},le=\"+Inf\""),
                histogram.count,
            );
            value(
                &mut out,
                "latency_nanoseconds_count",
                &labels,
                histogram.count,
            );
            value(
                &mut out,
                "latency_nanoseconds_sum",
                &labels,
                histogram.sum_ns,
            );
        }
    }
    out
}
fn value(out: &mut String, name: &str, labels: &str, value: impl Display) {
    let _ = writeln!(out, "orderflow_runtime_source_{name}{{{labels}}} {value}");
}
