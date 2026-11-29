//! Additive Engine diagnostics; legacy snapshot/export contracts remain intact.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_runtime/src/observability/source_metrics` beside `contracts`, `export`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    /// Enables receive-to-ingest latency for explicitly compatible timestamp clocks.
    ///
    /// Disabled by default. Enable only when event `ts_recv_ns` and RuntimeClock
    /// share a time origin and nanosecond scale. Zero/missing or future receive
    /// timestamps never become fabricated zero-latency samples. This changes
    /// telemetry only, not event timestamps, admission, quality or readiness.
    pub fn with_receive_latency_metrics(mut self, enabled: bool) -> Self {
        self.source_telemetry.receive_enabled(enabled);
        self
    }

    /// Returns source-slot-zero stage/queue/loss/readiness telemetry.
    ///
    /// Adapter status and runtime time are sampled only on this control-plane
    /// query. Provider status may allocate in an adapter implementation. Ingest
    /// recording uses fixed memory and never records provider IDs as labels.
    pub fn source_metrics(&self) -> RuntimeSourceMetricsSnapshot {
        let readiness = match self.readiness {
            RuntimeReadiness::Stopped => RuntimeSourceReadiness::Stopped,
            RuntimeReadiness::Synchronizing => RuntimeSourceReadiness::Synchronizing,
            RuntimeReadiness::MarketDataReady => RuntimeSourceReadiness::MarketDataReady,
            RuntimeReadiness::Recovering => RuntimeSourceReadiness::Recovering,
            RuntimeReadiness::Degraded => RuntimeSourceReadiness::Degraded,
            RuntimeReadiness::FailedClosed => RuntimeSourceReadiness::FailedClosed,
        };
        self.source_telemetry.snapshot(
            RuntimeSourceKind::Engine,
            0,
            readiness,
            self.clock.now_ns(),
            &self.adapter.operational_status(),
        )
    }

    /// Exports source telemetry separately from the unchanged legacy exporter.
    /// Only fixed owner/stage/readiness labels and numeric source slot zero occur.
    pub fn source_metrics_prometheus(&self) -> String {
        source_metrics_prometheus(&[self.source_metrics()])
    }
}
