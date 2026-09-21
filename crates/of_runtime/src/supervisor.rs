//! Synchronous multi-adapter supervision and aggregate health.

use of_adapters::{AdapterHealth, AdapterOperationalStatus, MarketDataAdapter, RawEvent};
use std::error::Error;
use std::fmt;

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
    /// Per-adapter diagnostic status in registration order.
    pub adapters: Vec<SupervisedAdapterStatus>,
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
            adapters: Vec::new(),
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
    adapters: Vec<SupervisedAdapter>,
    poll_scratch: Vec<RawEvent>,
    snapshot: AdapterSupervisorSnapshot,
    last_fingerprint: String,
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
            adapters: Vec::new(),
            poll_scratch: Vec::new(),
            last_fingerprint: String::new(),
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
        self.adapters.push(SupervisedAdapter {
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

    /// Connects every registered adapter and refreshes aggregate health.
    ///
    /// A failed adapter does not prevent other adapters from connecting. The
    /// snapshot records each failure, allowing a host to continue only when
    /// its configured minimum healthy-adapter threshold is met.
    pub fn connect_all(&mut self) -> &AdapterSupervisorSnapshot {
        for entry in &mut self.adapters {
            entry.started = false;
            entry.consecutive_failures = 0;
            match entry.adapter.connect() {
                Ok(()) => {
                    entry.started = true;
                    entry.state = SupervisedAdapterState::Streaming;
                    entry.health = entry.adapter.health();
                    entry.operational = entry.adapter.operational_status();
                    if !entry.health.connected || entry.health.degraded {
                        entry.state = SupervisedAdapterState::Degraded;
                    }
                }
                Err(error) => {
                    entry.state = SupervisedAdapterState::Failed;
                    entry.health = entry.adapter.health();
                    entry.health.last_error = Some(error.to_string());
                    entry.operational = entry.adapter.operational_status();
                }
            }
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
        let (adapters, scratch) = (&mut self.adapters, &mut self.poll_scratch);
        for (index, entry) in adapters.iter_mut().enumerate() {
            if !entry.started {
                continue;
            }
            scratch.clear();
            match entry.adapter.poll(scratch) {
                Ok(_) => {
                    entry.consecutive_failures = 0;
                    entry.events_processed =
                        entry.events_processed.saturating_add(scratch.len() as u64);
                    let handle = AdapterHandle(index);
                    out.extend(scratch.drain(..).map(|event| SupervisedAdapterEvent {
                        adapter: handle,
                        event,
                    }));
                    Self::refresh_entry_health(entry);
                }
                Err(error) => {
                    entry.consecutive_failures = entry.consecutive_failures.saturating_add(1);
                    entry.poll_errors = entry.poll_errors.saturating_add(1);
                    entry.discarded_events =
                        entry.discarded_events.saturating_add(scratch.len() as u64);
                    scratch.clear();
                    Self::refresh_entry_health(entry);
                    entry.health.degraded = true;
                    entry.health.last_error = Some(error.to_string());
                    entry.state = SupervisedAdapterState::Degraded;
                }
            }
        }
        self.refresh_snapshot();
        &self.snapshot
    }

    /// Returns the latest aggregate snapshot without polling adapters.
    pub fn snapshot(&self) -> &AdapterSupervisorSnapshot {
        &self.snapshot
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

    fn refresh_snapshot(&mut self) {
        let mut healthy_adapters = 0;
        let mut degraded_adapters = 0;
        let mut failed_adapters = 0;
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
        self.snapshot.adapters = adapters;
    }
}
