//! Synchronous multi-adapter supervision and aggregate health.
//!
//! Key declarations and helpers are `AdapterHandle`, `AdapterSupervisorError`,
//! `SupervisedAdapterState`, `AdapterAggregateHealth`, `AdapterSupervisorConfig`, plus related
//! private support code. The file is grouped under `crates/of_runtime/src/supervision` beside
//! `async_supervisor`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use of_adapters::{AdapterHealth, AdapterOperationalStatus, MarketDataAdapter, RawEvent};
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use super::{
    source_metrics_prometheus, RuntimeClock, RuntimeLatencyStage, RuntimeSourceKind,
    RuntimeSourceMetricsSnapshot, RuntimeSourceReadiness, SourceTelemetry, SystemRuntimeClock,
};

/// Stable handle identifying an adapter owned by [`AdapterSupervisor`].
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AdapterHandle(usize);

impl AdapterHandle {
    /// Returns the zero-based adapter slot index.
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Error returned when registering an adapter with a supervisor.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterSupervisorError {
    /// Adapter identifiers must contain at least one non-whitespace character.
    EmptyId,
    /// An adapter identifier is already registered.
    DuplicateId(String),
}

impl fmt::Display for AdapterSupervisorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => formatter.write_str("adapter supervisor id cannot be empty"),
            Self::DuplicateId(id) => {
                write!(formatter, "adapter supervisor id already exists: {id}")
            }
        }
    }
}

impl Error for AdapterSupervisorError {}

/// Lifecycle state tracked for one supervised adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SupervisedAdapterState {
    /// The adapter has not connected in the current supervisor cycle.
    #[default]
    Stopped,
    /// The adapter is connected and reports healthy streaming state.
    Streaming,
    /// The adapter is connected or responding but reports degraded state or a poll failure.
    Degraded,
    /// The adapter failed to connect and cannot currently provide events.
    Failed,
}

impl SupervisedAdapterState {
    /// Returns the stable lowercase state identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Streaming => "streaming",
            Self::Degraded => "degraded",
            Self::Failed => "failed",
        }
    }
}

/// Aggregate readiness of all adapters owned by a supervisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum AdapterAggregateHealth {
    /// No adapters have been registered.
    #[default]
    Empty,
    /// Every registered adapter is healthy and streaming.
    Healthy,
    /// The configured minimum is healthy, but at least one adapter is degraded, stopped, or failed.
    Degraded,
    /// Fewer than the configured minimum number of adapters are healthy.
    Unavailable,
}

impl AdapterAggregateHealth {
    /// Returns the stable lowercase aggregate identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Unavailable => "unavailable",
        }
    }

    /// Returns whether the configured minimum healthy-adapter threshold is met.
    pub const fn is_available(self) -> bool {
        matches!(self, Self::Healthy | Self::Degraded)
    }
}

/// Configuration for multi-adapter aggregate health.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdapterSupervisorConfig {
    minimum_healthy: usize,
}

impl Default for AdapterSupervisorConfig {
    fn default() -> Self {
        Self { minimum_healthy: 1 }
    }
}

impl AdapterSupervisorConfig {
    /// Creates a supervisor configuration requiring one healthy adapter.
    pub const fn new() -> Self {
        Self { minimum_healthy: 1 }
    }

    /// Sets the minimum number of healthy adapters required for availability.
    ///
    /// Zero is normalized to one so an empty or fully failed supervisor cannot
    /// accidentally report an available market-data source.
    pub const fn with_minimum_healthy(mut self, minimum_healthy: usize) -> Self {
        self.minimum_healthy = if minimum_healthy == 0 {
            1
        } else {
            minimum_healthy
        };
        self
    }

    /// Returns the minimum healthy-adapter threshold.
    pub const fn minimum_healthy(&self) -> usize {
        self.minimum_healthy
    }
}

/// Bounded reconnect policy for one supervised adapter.
///
/// The policy computes delays but never sleeps. `max_attempts` counts
/// reconnect attempts after a failed connection or poll. A value of zero
/// disables automatic reconnect and preserves the supervisor's observation
/// only behavior. The default is disabled so reconnect ownership remains an
/// explicit deployment choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdapterRestartPolicy {
    max_attempts: u32,
    base_delay_ms: u64,
    max_delay_ms: u64,
    jitter_bps: u16,
}

impl Default for AdapterRestartPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 0,
            base_delay_ms: 100,
            max_delay_ms: 30_000,
            jitter_bps: 0,
        }
    }
}

impl AdapterRestartPolicy {
    /// Creates a bounded exponential policy.
    ///
    /// Delays start at `base_delay_ms`, double for each attempt, and cap at
    /// `max_delay_ms`. Millisecond values are clamped to at least one so an
    /// enabled policy cannot create a zero-delay reconnect loop.
    pub const fn new(max_attempts: u32, base_delay_ms: u64, max_delay_ms: u64) -> Self {
        let base_delay_ms = if base_delay_ms == 0 { 1 } else { base_delay_ms };
        let max_delay_ms = if max_delay_ms < base_delay_ms {
            base_delay_ms
        } else {
            max_delay_ms
        };
        Self {
            max_attempts,
            base_delay_ms,
            max_delay_ms,
            jitter_bps: 0,
        }
    }

    /// Sets the percentage of deterministic delay jitter in basis points.
    ///
    /// `0` disables jitter and `10_000` permits a full plus-or-minus range
    /// around the calculated delay. The supervisor uses a stable hash of the
    /// adapter id and attempt, keeping replay and tests deterministic while
    /// still separating adapters that fail together.
    pub const fn with_jitter_bps(mut self, jitter_bps: u16) -> Self {
        self.jitter_bps = if jitter_bps > 10_000 {
            10_000
        } else {
            jitter_bps
        };
        self
    }

    /// Returns the maximum number of automatic reconnect attempts.
    pub const fn max_attempts(self) -> u32 {
        self.max_attempts
    }

    /// Returns the initial reconnect delay in milliseconds.
    pub const fn base_delay_ms(self) -> u64 {
        self.base_delay_ms
    }

    /// Returns the maximum reconnect delay in milliseconds.
    pub const fn max_delay_ms(self) -> u64 {
        self.max_delay_ms
    }

    /// Returns jitter in basis points.
    pub const fn jitter_bps(self) -> u16 {
        self.jitter_bps
    }

    /// Returns whether automatic reconnect is enabled.
    pub const fn is_enabled(self) -> bool {
        self.max_attempts > 0
    }

    /// Returns the uncoupled exponential delay for a one-based attempt number.
    pub const fn delay_ms_for_attempt(self, attempt: u32) -> Option<u64> {
        if attempt == 0 || attempt > self.max_attempts {
            return None;
        }
        let raw_shift = attempt.saturating_sub(1);
        let shift = if raw_shift > 63 { 63 } else { raw_shift };
        let multiplier = 1u64 << shift;
        let delay = self.base_delay_ms.saturating_mul(multiplier);
        Some(if delay > self.max_delay_ms {
            self.max_delay_ms
        } else {
            delay
        })
    }
}

/// One event emitted by a supervised adapter poll.
#[derive(Debug, Clone)]
pub struct SupervisedAdapterEvent {
    /// Adapter slot that produced the event.
    pub adapter: AdapterHandle,
    /// Normalized event emitted by that adapter.
    pub event: RawEvent,
}

/// Per-adapter status included in an aggregate supervisor snapshot.
#[derive(Debug, Clone)]
pub struct SupervisedAdapterStatus {
    /// Stable supervisor handle.
    pub handle: AdapterHandle,
    /// Host-assigned adapter identifier.
    pub id: String,
    /// Supervisor lifecycle state.
    pub state: SupervisedAdapterState,
    /// Latest adapter health snapshot.
    pub health: AdapterHealth,
    /// Latest typed operational status.
    pub operational: AdapterOperationalStatus,
    /// Consecutive poll failures since the last successful poll.
    pub consecutive_failures: u32,
    /// Total poll failures observed by this supervisor.
    pub poll_errors: u64,
    /// Events discarded from a failed poll because partial admission is unsafe.
    pub discarded_events: u64,
    /// Events emitted successfully by this adapter through this supervisor.
    pub events_processed: u64,
}

/// Restart state for one adapter included in an aggregate supervisor snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdapterRestartStatus {
    /// Stable supervisor handle for the adapter.
    pub handle: AdapterHandle,
    /// Number of one-based reconnect attempts consumed by the current failure episode.
    ///
    /// The value is zero while no reconnect has been scheduled and remains at
    /// the last consumed attempt after the budget is exhausted.
    pub restart_attempts: u32,
    /// Runtime-clock deadline for the next reconnect attempt.
    pub next_restart_ns: Option<u64>,
    /// True when the configured reconnect budget has been exhausted.
    pub restart_exhausted: bool,
}

/// Low-cardinality aggregate view of supervised adapters.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct AdapterSupervisorSnapshot {
    /// Monotonic health transition sequence.
    pub health_seq: u64,
    /// Aggregate health classification.
    pub aggregate: AdapterAggregateHealth,
    /// Minimum healthy-adapter threshold used for `aggregate`.
    pub minimum_healthy: usize,
    /// Number of registered adapters.
    pub total_adapters: usize,
    /// Number of adapters in healthy streaming state.
    pub healthy_adapters: usize,
    /// Number of adapters reporting degraded state.
    pub degraded_adapters: usize,
    /// Number of adapters that failed to connect.
    pub failed_adapters: usize,
    /// True when automatic reconnect is enabled.
    pub restart_policy_enabled: bool,
    /// Number of adapters that exhausted their reconnect budget.
    pub restart_exhausted_adapters: usize,
    /// Per-adapter diagnostic status in registration order.
    pub adapters: Vec<SupervisedAdapterStatus>,
    /// Per-adapter reconnect state in the same registration order as `adapters`.
    pub restart_statuses: Vec<AdapterRestartStatus>,
}

impl Default for AdapterSupervisorSnapshot {
    fn default() -> Self {
        Self {
            health_seq: 0,
            aggregate: AdapterAggregateHealth::Empty,
            minimum_healthy: 1,
            total_adapters: 0,
            healthy_adapters: 0,
            degraded_adapters: 0,
            failed_adapters: 0,
            restart_policy_enabled: false,
            restart_exhausted_adapters: 0,
            adapters: Vec::new(),
            restart_statuses: Vec::new(),
        }
    }
}

impl AdapterSupervisorSnapshot {
    /// Returns true when the configured healthy-adapter threshold is met.
    pub const fn is_available(&self) -> bool {
        self.aggregate.is_available()
    }
}

struct SupervisedAdapter {
    telemetry: SourceTelemetry,
    id: String,
    adapter: Box<dyn MarketDataAdapter>,
    started: bool,
    state: SupervisedAdapterState,
    health: AdapterHealth,
    operational: AdapterOperationalStatus,
    consecutive_failures: u32,
    poll_errors: u64,
    discarded_events: u64,
    events_processed: u64,
    restart_attempts: u32,
    next_restart_ns: Option<u64>,
    restart_exhausted: bool,
}

/// Synchronous owner and health supervisor for multiple market-data adapters.
///
/// The supervisor is deliberately separate from [`crate::Engine`]. Existing
/// hosts keep the one-adapter `Engine<A, S>` API, while multi-venue hosts can
/// register adapters, connect them as a group, route normalized events by
/// [`AdapterHandle`], and gate downstream consumers on one aggregate snapshot.
/// The normal poll path reuses one scratch vector and does not allocate an
/// adapter id for every event.
pub struct AdapterSupervisor {
    config: AdapterSupervisorConfig,
    restart_policy: AdapterRestartPolicy,
    clock: Arc<dyn RuntimeClock>,
    adapters: Vec<SupervisedAdapter>,
    poll_scratch: Vec<RawEvent>,
    snapshot: AdapterSupervisorSnapshot,
    last_fingerprint: String,
    receive_latency_enabled: bool,
    #[cfg(feature = "async-supervisor")]
    async_event_capacity: Option<usize>,
}

impl Default for AdapterSupervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl AdapterSupervisor {
    /// Creates an empty supervisor with the default one-adapter threshold.
    pub fn new() -> Self {
        Self::with_config(AdapterSupervisorConfig::default())
    }

    /// Creates an empty supervisor with explicit aggregate-health policy.
    pub fn with_config(config: AdapterSupervisorConfig) -> Self {
        Self {
            snapshot: AdapterSupervisorSnapshot {
                minimum_healthy: config.minimum_healthy(),
                ..AdapterSupervisorSnapshot::default()
            },
            config,
            restart_policy: AdapterRestartPolicy::default(),
            clock: Arc::new(SystemRuntimeClock::default()),
            adapters: Vec::new(),
            poll_scratch: Vec::new(),
            last_fingerprint: String::new(),
            receive_latency_enabled: false,
            #[cfg(feature = "async-supervisor")]
            async_event_capacity: None,
        }
    }

    /// Registers a boxed adapter and returns its stable handle.
    ///
    /// Registration is a control-plane operation and should happen before
    /// [`Self::connect_all`]. Handles remain stable for the lifetime of the
    /// supervisor because adapters are not removed by this API.
    pub fn add_adapter(
        &mut self,
        id: impl Into<String>,
        adapter: Box<dyn MarketDataAdapter>,
    ) -> Result<AdapterHandle, AdapterSupervisorError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(AdapterSupervisorError::EmptyId);
        }
        if self.adapters.iter().any(|entry| entry.id == id) {
            return Err(AdapterSupervisorError::DuplicateId(id));
        }
        let handle = AdapterHandle(self.adapters.len());
        let mut telemetry = SourceTelemetry::default();
        telemetry.receive_enabled(self.receive_latency_enabled);
        #[cfg(feature = "async-supervisor")]
        if let Some(capacity) = self.async_event_capacity {
            telemetry.enable_async_queue(capacity);
        }
        self.adapters.push(SupervisedAdapter {
            telemetry,
            id,
            adapter,
            started: false,
            state: SupervisedAdapterState::Stopped,
            health: AdapterHealth::default(),
            operational: AdapterOperationalStatus::default(),
            consecutive_failures: 0,
            poll_errors: 0,
            discarded_events: 0,
            events_processed: 0,
            restart_attempts: 0,
            next_restart_ns: None,
            restart_exhausted: false,
        });
        self.refresh_snapshot();
        Ok(handle)
    }

    /// Returns the number of registered adapters.
    pub const fn adapter_count(&self) -> usize {
        self.adapters.len()
    }

    /// Returns the host-assigned id for a handle, if it is still valid.
    pub fn adapter_id(&self, handle: AdapterHandle) -> Option<&str> {
        self.adapters.get(handle.0).map(|entry| entry.id.as_str())
    }

    /// Replaces the automatic reconnect policy and clears pending attempts.
    pub fn with_restart_policy(mut self, policy: AdapterRestartPolicy) -> Self {
        self.set_restart_policy(policy);
        self
    }

    /// Replaces the automatic reconnect policy and clears pending attempts.
    pub fn set_restart_policy(&mut self, policy: AdapterRestartPolicy) {
        self.restart_policy = policy;
        for entry in &mut self.adapters {
            entry.restart_attempts = 0;
            entry.next_restart_ns = None;
            entry.restart_exhausted = false;
        }
        self.refresh_snapshot();
    }

    /// Returns the configured reconnect policy.
    pub const fn restart_policy(&self) -> AdapterRestartPolicy {
        self.restart_policy
    }

    /// Replaces the clock used for reconnect deadlines without sleeping.
    /// Active telemetry recovery spans are cancelled before changing time origins.
    pub fn with_clock<C: RuntimeClock + 'static>(mut self, clock: C) -> Self {
        for entry in &mut self.adapters {
            entry.telemetry.cancel_recovery();
        }
        self.clock = Arc::new(clock);
        self
    }

    /// Connects every registered adapter and refreshes aggregate health.
    ///
    /// A failed adapter does not prevent other adapters from connecting. The
    /// snapshot records each failure, allowing a host to continue only when
    /// its configured minimum healthy-adapter threshold is met.
    pub fn connect_all(&mut self) -> &AdapterSupervisorSnapshot {
        let now_ns = self.clock.now_ns();
        let policy = self.restart_policy;
        for entry in &mut self.adapters {
            entry.started = false;
            entry.consecutive_failures = 0;
            entry.restart_attempts = 0;
            entry.next_restart_ns = None;
            entry.restart_exhausted = false;
            Self::attempt_connect(entry, policy, now_ns, self.clock.as_ref());
        }
        self.refresh_snapshot();
        &self.snapshot
    }

    /// Polls every connected adapter and writes normalized events to `out`.
    ///
    /// Events from a successful adapter poll are appended with their adapter
    /// handle. If an adapter returns an error after appending partial events,
    /// those events are discarded as one unsafe batch. Other adapters continue
    /// to be polled, and the returned snapshot exposes the aggregate result.
    /// The caller should clear or reuse `out`; this method clears it first.
    pub fn poll_all(
        &mut self,
        out: &mut Vec<SupervisedAdapterEvent>,
    ) -> &AdapterSupervisorSnapshot {
        out.clear();
        let now_ns = self.clock.now_ns();
        let policy = self.restart_policy;
        let clock = self.clock.clone();
        let (adapters, scratch) = (&mut self.adapters, &mut self.poll_scratch);
        for (index, entry) in adapters.iter_mut().enumerate() {
            if !entry.started {
                if entry
                    .next_restart_ns
                    .is_some_and(|next_attempt_ns| now_ns >= next_attempt_ns)
                    && Self::attempt_connect(entry, policy, now_ns, clock.as_ref())
                {
                    // A successful reconnect starts a fresh poll cycle;
                    // session establishment and event admission stay separate.
                    continue;
                }
                continue;
            }
            scratch.clear();
            let polled_at = clock.now_ns();
            let outcome = entry.adapter.poll(scratch);
            let ready_at = clock.now_ns();
            entry
                .telemetry
                .observe(RuntimeLatencyStage::AdapterPoll, polled_at, ready_at);
            #[cfg(feature = "async-supervisor")]
            {
                entry.telemetry.batch_ready_at = Some(ready_at);
            }
            entry.telemetry.queue_begin(scratch.len());
            match outcome {
                Ok(_) => {
                    entry.consecutive_failures = 0;
                    entry.events_processed =
                        entry.events_processed.saturating_add(scratch.len() as u64);
                    let handle = AdapterHandle(index);
                    for event in scratch.drain(..) {
                        let dispatched_at = clock.now_ns();
                        entry.telemetry.dequeue();
                        entry.telemetry.observe(
                            RuntimeLatencyStage::IngressQueue,
                            ready_at,
                            dispatched_at,
                        );
                        entry.telemetry.receive(&event, dispatched_at);
                        entry.telemetry.attempt();
                        out.push(SupervisedAdapterEvent {
                            adapter: handle,
                            event,
                        });
                        entry.telemetry.success();
                    }
                    Self::refresh_entry_health(entry);
                    if entry.state == SupervisedAdapterState::Streaming {
                        entry.telemetry.complete_recovery(clock.now_ns());
                    } else {
                        entry
                            .telemetry
                            .begin_recovery(RuntimeLatencyStage::TransportRecovery, clock.now_ns());
                    }
                }
                Err(error) => {
                    entry.telemetry.poll_error();
                    entry.telemetry.discard(scratch.len());
                    entry
                        .telemetry
                        .begin_recovery(RuntimeLatencyStage::TransportRecovery, clock.now_ns());
                    entry.consecutive_failures = entry.consecutive_failures.saturating_add(1);
                    entry.poll_errors = entry.poll_errors.saturating_add(1);
                    entry.discarded_events =
                        entry.discarded_events.saturating_add(scratch.len() as u64);
                    scratch.clear();
                    entry.started = false;
                    Self::refresh_entry_health(entry);
                    entry.health.degraded = true;
                    entry.health.last_error = Some(error.to_string());
                    entry.state = SupervisedAdapterState::Degraded;
                    Self::schedule_restart(entry, policy, now_ns);
                }
            }
            entry.telemetry.queue_clear();
        }
        self.refresh_snapshot();
        &self.snapshot
    }

    /// Returns the latest aggregate snapshot without polling adapters.
    pub fn snapshot(&self) -> &AdapterSupervisorSnapshot {
        &self.snapshot
    }

    /// Enables receive-to-dispatch age only when provider timestamps and RuntimeClock
    /// explicitly share a time origin and nanosecond scale. Disabled by default.
    /// Existing and subsequently registered slots receive the setting.
    pub fn with_receive_latency_metrics(mut self, enabled: bool) -> Self {
        self.receive_latency_enabled = enabled;
        for entry in &mut self.adapters {
            entry.telemetry.receive_enabled(enabled);
        }
        self
    }

    /// Returns fixed-size per-source stage/queue/loss diagnostics in slot order.
    /// Allocates only the returned control-plane vector. Healthy connectivity is
    /// TransportReady, never proof of MarketDataReady. Provider status is the
    /// latest existing supervision sample; active recovery ages use the query clock.
    pub fn source_metrics(&self) -> Vec<RuntimeSourceMetricsSnapshot> {
        let now = self.clock.now_ns();
        self.adapters
            .iter()
            .enumerate()
            .map(|(slot, entry)| {
                let readiness = match entry.state {
                    SupervisedAdapterState::Stopped => RuntimeSourceReadiness::Stopped,
                    SupervisedAdapterState::Streaming => RuntimeSourceReadiness::TransportReady,
                    SupervisedAdapterState::Degraded | SupervisedAdapterState::Failed => {
                        RuntimeSourceReadiness::Degraded
                    }
                };
                entry.telemetry.snapshot(
                    RuntimeSourceKind::Supervisor,
                    slot,
                    readiness,
                    now,
                    &entry.operational,
                )
            })
            .collect()
    }

    /// Exports all registered numeric slots using fixed stage/readiness labels.
    /// No host-assigned adapter identifier, endpoint or symbol is exported.
    pub fn source_metrics_prometheus(&self) -> String {
        source_metrics_prometheus(&self.source_metrics())
    }

    #[cfg(feature = "async-supervisor")]
    pub(super) fn configure_async_queue(&mut self, capacity: usize) {
        self.async_event_capacity = Some(capacity);
        for entry in &mut self.adapters {
            entry.telemetry.enable_async_queue(capacity);
        }
    }
    #[cfg(feature = "async-supervisor")]
    pub(super) fn timed_event(
        &self,
        event: SupervisedAdapterEvent,
        ready_at: u64,
    ) -> super::TimedSupervisedEvent {
        let queue = self.adapters[event.adapter.index()]
            .telemetry
            .queue
            .as_ref()
            .expect("async actor configures every registered source queue")
            .clone();
        let ready_at = self.adapters[event.adapter.index()]
            .telemetry
            .batch_ready_at
            .unwrap_or(ready_at);
        super::TimedSupervisedEvent::new(event, queue, self.clock.clone(), ready_at)
    }
    #[cfg(feature = "async-supervisor")]
    pub(super) fn cancel_telemetry_recoveries(&mut self) {
        for entry in &mut self.adapters {
            entry.telemetry.cancel_recovery();
        }
    }
    #[cfg(feature = "async-supervisor")]
    pub(super) fn now_ns(&self) -> u64 {
        self.clock.now_ns()
    }

    fn refresh_entry_health(entry: &mut SupervisedAdapter) {
        entry.health = entry.adapter.health();
        entry.operational = entry.adapter.operational_status();
        entry.state = if !entry.started {
            SupervisedAdapterState::Stopped
        } else if entry.health.connected && !entry.health.degraded {
            SupervisedAdapterState::Streaming
        } else {
            SupervisedAdapterState::Degraded
        };
    }

    fn attempt_connect(
        entry: &mut SupervisedAdapter,
        policy: AdapterRestartPolicy,
        now_ns: u64,
        clock: &dyn RuntimeClock,
    ) -> bool {
        match entry.adapter.connect() {
            Ok(()) => {
                entry.started = true;
                entry.consecutive_failures = 0;
                entry.restart_attempts = 0;
                entry.next_restart_ns = None;
                entry.restart_exhausted = false;
                entry.health = entry.adapter.health();
                entry.operational = entry.adapter.operational_status();
                entry.state = if entry.health.connected && !entry.health.degraded {
                    SupervisedAdapterState::Streaming
                } else {
                    SupervisedAdapterState::Degraded
                };
                if entry.state == SupervisedAdapterState::Streaming {
                    entry.telemetry.complete_recovery(clock.now_ns());
                } else {
                    entry
                        .telemetry
                        .begin_recovery(RuntimeLatencyStage::TransportRecovery, clock.now_ns());
                }
                true
            }
            Err(error) => {
                entry
                    .telemetry
                    .begin_recovery(RuntimeLatencyStage::TransportRecovery, clock.now_ns());
                entry.started = false;
                entry.state = SupervisedAdapterState::Failed;
                entry.health = entry.adapter.health();
                entry.health.last_error = Some(error.to_string());
                entry.operational = entry.adapter.operational_status();
                Self::schedule_restart(entry, policy, now_ns);
                false
            }
        }
    }

    fn schedule_restart(entry: &mut SupervisedAdapter, policy: AdapterRestartPolicy, now_ns: u64) {
        let next_attempt = entry.restart_attempts.saturating_add(1);
        let Some(delay_ms) = policy.delay_ms_for_attempt(next_attempt) else {
            entry.next_restart_ns = None;
            entry.restart_exhausted = policy.is_enabled();
            return;
        };
        entry.restart_attempts = next_attempt;
        let delay_ns = jittered_delay_ns(delay_ms, policy.jitter_bps(), &entry.id, next_attempt);
        entry.next_restart_ns = Some(now_ns.saturating_add(delay_ns));
        entry.restart_exhausted = false;
    }

    fn refresh_snapshot(&mut self) {
        let mut healthy_adapters = 0;
        let mut degraded_adapters = 0;
        let mut failed_adapters = 0;
        let mut restart_statuses = Vec::with_capacity(self.adapters.len());
        let adapters = self
            .adapters
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                match entry.state {
                    SupervisedAdapterState::Streaming => healthy_adapters += 1,
                    SupervisedAdapterState::Degraded => degraded_adapters += 1,
                    SupervisedAdapterState::Failed => failed_adapters += 1,
                    SupervisedAdapterState::Stopped => {}
                }
                restart_statuses.push(AdapterRestartStatus {
                    handle: AdapterHandle(index),
                    restart_attempts: entry.restart_attempts,
                    next_restart_ns: entry.next_restart_ns,
                    restart_exhausted: entry.restart_exhausted,
                });
                SupervisedAdapterStatus {
                    handle: AdapterHandle(index),
                    id: entry.id.clone(),
                    state: entry.state,
                    health: entry.health.clone(),
                    operational: entry.operational.clone(),
                    consecutive_failures: entry.consecutive_failures,
                    poll_errors: entry.poll_errors,
                    discarded_events: entry.discarded_events,
                    events_processed: entry.events_processed,
                }
            })
            .collect::<Vec<_>>();
        let total_adapters = adapters.len();
        let aggregate = if total_adapters == 0 {
            AdapterAggregateHealth::Empty
        } else if healthy_adapters < self.config.minimum_healthy() {
            AdapterAggregateHealth::Unavailable
        } else if healthy_adapters == total_adapters {
            AdapterAggregateHealth::Healthy
        } else {
            AdapterAggregateHealth::Degraded
        };
        let fingerprint = adapters
            .iter()
            .map(|entry| {
                format!(
                    "{}:{}:{}:{}:{}",
                    entry.id,
                    entry.state.id(),
                    entry.health.connected,
                    entry.health.degraded,
                    entry.health.last_error.as_deref().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
            .join("|");
        if fingerprint != self.last_fingerprint {
            self.snapshot.health_seq = self.snapshot.health_seq.saturating_add(1);
            self.last_fingerprint = fingerprint;
        }
        self.snapshot.aggregate = aggregate;
        self.snapshot.minimum_healthy = self.config.minimum_healthy();
        self.snapshot.total_adapters = total_adapters;
        self.snapshot.healthy_adapters = healthy_adapters;
        self.snapshot.degraded_adapters = degraded_adapters;
        self.snapshot.failed_adapters = failed_adapters;
        self.snapshot.restart_policy_enabled = self.restart_policy.is_enabled();
        let restart_exhausted_adapters = restart_statuses
            .iter()
            .filter(|entry| entry.restart_exhausted)
            .count();
        self.snapshot.restart_exhausted_adapters = restart_exhausted_adapters;
        self.snapshot.adapters = adapters;
        self.snapshot.restart_statuses = restart_statuses;
    }
}

fn jittered_delay_ns(delay_ms: u64, jitter_bps: u16, adapter_id: &str, attempt: u32) -> u64 {
    let base_ns = delay_ms.saturating_mul(1_000_000);
    let span_ns = base_ns.saturating_mul(jitter_bps as u64) / 10_000;
    if span_ns == 0 {
        return base_ns;
    }
    let range = span_ns.saturating_mul(2).saturating_add(1);
    let offset = stable_restart_hash(adapter_id, attempt) % range;
    base_ns
        .saturating_sub(span_ns)
        .saturating_add(offset)
        .max(1)
}

fn stable_restart_hash(adapter_id: &str, attempt: u32) -> u64 {
    let mut hash = 0xcbf29ce484222325u64 ^ u64::from(attempt);
    for byte in adapter_id.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
