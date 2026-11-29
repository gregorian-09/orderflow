//! Fixed source/stage dimensions and owned diagnostic snapshots.
//!
//! Key declarations and helpers are `RuntimeSourceKind`, `RuntimeLatencyStage`, `STAGES`,
//! `RuntimeSourceReadiness`, `RuntimeAsyncQueueSnapshot`, plus related private support code. The
//! file is grouped under `crates/of_runtime/src/observability/source_metrics` beside `engine`,
//! `export`; the enclosing directory separates this responsibility from adjacent module concerns.

use super::super::metrics::RuntimeLatencyHistogramSnapshot;

/// Runtime boundary owning a source slot; never a host/provider identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeSourceKind {
    /// The single adapter or external ingress owned by an Engine.
    Engine,
    /// A registered adapter slot owned by a synchronous/asynchronous supervisor.
    Supervisor,
}
impl RuntimeSourceKind {
    /// Returns the fixed exporter label for this owner kind.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Engine => "engine",
            Self::Supervisor => "supervisor",
        }
    }
}

/// Measured stage with a fixed-memory histogram, in nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeLatencyStage {
    /// Adapter poll duration, including decoding performed inside that call.
    AdapterPoll,
    /// Accepted poll-batch availability to event processing/delivery dispatch.
    IngressQueue,
    /// Event receive timestamp to runtime ingest, enabled only for compatible clocks.
    ReceiveToIngest,
    /// Engine processing duration, including attempts returning an error.
    EventProcessing,
    /// Explicit Engine recovery start to accepted market-data-ready transition.
    MarketDataRecovery,
    /// Supervisor transport failure/degradation to healthy connectivity, not book readiness.
    TransportRecovery,
    /// Async batch availability through staging/backpressure/channel residence to receipt.
    AsyncQueue,
}
pub(super) const STAGES: [RuntimeLatencyStage; 7] = [
    RuntimeLatencyStage::AdapterPoll,
    RuntimeLatencyStage::IngressQueue,
    RuntimeLatencyStage::ReceiveToIngest,
    RuntimeLatencyStage::EventProcessing,
    RuntimeLatencyStage::MarketDataRecovery,
    RuntimeLatencyStage::TransportRecovery,
    RuntimeLatencyStage::AsyncQueue,
];
impl RuntimeLatencyStage {
    /// Returns the fixed exporter label for this stage.
    pub const fn id(self) -> &'static str {
        match self {
            Self::AdapterPoll => "adapter_poll",
            Self::IngressQueue => "ingress_queue",
            Self::ReceiveToIngest => "receive_to_ingest",
            Self::EventProcessing => "event_processing",
            Self::MarketDataRecovery => "market_data_recovery",
            Self::TransportRecovery => "transport_recovery",
            Self::AsyncQueue => "async_queue",
        }
    }
    pub(super) const fn index(self) -> usize {
        match self {
            Self::AdapterPoll => 0,
            Self::IngressQueue => 1,
            Self::ReceiveToIngest => 2,
            Self::EventProcessing => 3,
            Self::MarketDataRecovery => 4,
            Self::TransportRecovery => 5,
            Self::AsyncQueue => 6,
        }
    }
}

/// Source readiness without inferring valid market data from connectivity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeSourceReadiness {
    /// No runtime work is being accepted.
    Stopped,
    /// Supervisor reports healthy connectivity; market-data readiness is unproven.
    TransportReady,
    /// Engine is waiting for its initial market-data barrier.
    Synchronizing,
    /// Engine has explicitly accepted its market-data readiness barrier.
    MarketDataReady,
    /// Engine is explicitly rebuilding state; connectivity alone does not close it.
    Recovering,
    /// Source is degraded or unavailable.
    Degraded,
    /// Engine has deliberately closed admission.
    FailedClosed,
}
impl RuntimeSourceReadiness {
    /// Returns the fixed exporter label for this readiness state.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::TransportReady => "transport_ready",
            Self::Synchronizing => "synchronizing",
            Self::MarketDataReady => "market_data_ready",
            Self::Recovering => "recovering",
            Self::Degraded => "degraded",
            Self::FailedClosed => "failed_closed",
        }
    }
}

/// Snapshot of an async source's outstanding delivery work.
///
/// Values are sampled atomically and may change concurrently. Depth includes
/// channel entries; outstanding also includes the actor's unsent batch suffix.
/// Channel capacity is shared across all source slots, not reserved per source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct RuntimeAsyncQueueSnapshot {
    /// Source entries currently in the bounded channel.
    pub channel_depth: usize,
    /// Configured shared channel capacity, or `None` outside an async actor.
    pub channel_capacity: Option<usize>,
    /// Source entries in the actor's staging vector plus channel entries.
    pub outstanding: usize,
    /// Largest outstanding count observed for this source.
    pub peak_outstanding: usize,
    /// Entries actually returned to the consumer.
    pub received_events: u64,
    /// Staged or channel entries dropped without consumer receipt, including shutdown.
    pub abandoned_events: u64,
}

/// Fixed-size per-source counters, queue diagnostics and stage histograms.
///
/// Slots are assigned only by host registration (Engine uses slot zero).
/// No symbol, sequence, endpoint, error text or host-assigned ID creates a
/// metric dimension. Histograms use the existing runtime's fixed bounds.
/// Provider queue/loss fields are samples and may reset on provider reconnect;
/// they are exported as gauges. Runtime counters saturate instead of wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuntimeSourceMetricsSnapshot {
    /// Runtime boundary owning this source slot.
    pub kind: RuntimeSourceKind,
    /// Stable zero-based registration slot, not a provider or symbol ID.
    pub source_slot: usize,
    /// Readiness sampled from the actual owning state machine.
    pub readiness: RuntimeSourceReadiness,
    /// Event processing/delivery attempts at this boundary.
    pub event_attempts: u64,
    /// Attempts that returned success (not proof of persistence or a valid book).
    pub event_successes: u64,
    /// Attempts that returned an error; an Engine error may follow partial mutation.
    pub event_errors: u64,
    /// Events discarded without processing/delivery, including unsafe poll prefixes.
    pub discarded_events: u64,
    /// Failed poll attempts, including circuit-open/injected rejections; excludes successful empty polls.
    pub poll_errors: u64,
    /// Event slots waiting in the runtime's synchronous batch queue at sampling time.
    pub batch_queue_depth: usize,
    /// Largest offered synchronous batch, including later rejected events.
    pub batch_queue_peak: usize,
    /// Provider-reported current queue depth; legacy defaults report zero/unknown.
    pub adapter_queue_depth: usize,
    /// Provider-reported queue capacity, or `None` when unknown/unbounded.
    pub adapter_queue_capacity: Option<usize>,
    /// Provider-reported cumulative dropped events, which may reset on reconnect.
    pub adapter_dropped_events: u64,
    /// Provider-reported cumulative sequence gaps, which may reset on reconnect.
    pub adapter_gap_count: u64,
    /// Provider's own freshness assessment.
    pub adapter_stale: bool,
    /// Async channel and staging diagnostics; unavailable outside an async actor.
    pub async_queue: RuntimeAsyncQueueSnapshot,
    /// Recovery spans begun; repeated starts preserve the original start time.
    pub recoveries_started: u64,
    /// Recovery spans completed at their matching ready boundary.
    pub recoveries_completed: u64,
    /// Recovery spans abandoned by stop/fail-closed/clock replacement.
    pub recoveries_cancelled: u64,
    /// Active recovery stage, if any.
    pub active_recovery: Option<RuntimeLatencyStage>,
    /// Active span age, or `None` when inactive or clocks are incompatible.
    pub recovery_age_ns: Option<u64>,
    /// Whether the host explicitly enabled compatible-clock receive timing.
    pub receive_timing_enabled: bool,
    /// Events for which receive timing was disabled or the receive timestamp was zero.
    pub receive_timing_unavailable: u64,
    /// Reversed/incompatible clock observations rejected instead of recorded as zero.
    pub invalid_timing_observations: u64,
    pub(super) histograms: [RuntimeLatencyHistogramSnapshot; STAGES.len()],
}
impl RuntimeSourceMetricsSnapshot {
    /// Borrows the fixed histogram for a stage; unavailable stages have no samples.
    pub fn histogram(&self, stage: RuntimeLatencyStage) -> &RuntimeLatencyHistogramSnapshot {
        &self.histograms[stage.index()]
    }
}
