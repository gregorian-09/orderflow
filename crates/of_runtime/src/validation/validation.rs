//! Deterministic runtime fault injection and canonical state validation.
//!
//! Key declarations and helpers are `RUNTIME_STATE_HASH_SCHEMA_VERSION`, `RuntimeFault`,
//! `RuntimeFaultPlanError`, `RuntimeFaultPlan`, `validate_fault_schedule`, plus related private
//! support code. The file is grouped under `crates/of_runtime/src/validation`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use of_adapters::{AdapterError, RawEvent};
use of_core::DataQualityFlags;
use sha2::{Digest, Sha256};

/// Schema version for RuntimeStateHash canonical field encoding.
pub const RUNTIME_STATE_HASH_SCHEMA_VERSION: u32 = 1;

/// A deterministic fault applied at one runtime poll boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeFault {
    /// Fails the adapter poll before the wrapped adapter is called.
    AdapterPollFailure,
    /// Appends a second copy of the adapter batch.
    DuplicateEvents,
    /// Reverses the adapter batch to simulate out-of-order delivery.
    OutOfOrderEvents,
    /// Removes up to count events from the end of the adapter batch.
    DropEvents {
        /// Maximum number of events to remove.
        count: usize,
    },
    /// Truncates a batch to a synthetic queue capacity and marks degradation.
    QueueSaturation {
        /// Maximum number of events allowed through the synthetic queue.
        capacity: usize,
    },
    /// Marks the poll as having a sequence gap without changing source data.
    SequenceGap {
        /// Synthetic sequence advance used in the fault report.
        advance_by: u64,
    },
    /// Marks the poll as stale without sleeping or consulting wall-clock time.
    StaleTimestamp {
        /// Synthetic age recorded in the fault report, in nanoseconds.
        age_ns: u64,
    },
    /// Makes persistence fail before the first event in this poll is applied.
    PersistenceFailure,
}

/// Error returned when a fault plan contains an invalid schedule or parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeFaultPlanError {
    /// Poll numbers start at one.
    ZeroPoll,
    /// A sequence-gap fault must advance by at least one.
    ZeroSequenceAdvance,
    /// A stale-timestamp fault must report a positive age.
    ZeroStaleAge,
    /// A drop fault must remove at least one event.
    ZeroDropCount,
}

impl fmt::Display for RuntimeFaultPlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroPoll => write!(f, "fault poll number must be greater than zero"),
            Self::ZeroSequenceAdvance => {
                write!(f, "sequence gap advance must be greater than zero")
            }
            Self::ZeroStaleAge => write!(f, "stale timestamp age must be greater than zero"),
            Self::ZeroDropCount => write!(f, "dropped event count must be greater than zero"),
        }
    }
}

impl Error for RuntimeFaultPlanError {}

/// Ordered schedule of deterministic faults keyed by one-based poll number.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuntimeFaultPlan {
    faults: BTreeMap<u64, Vec<RuntimeFault>>,
}

impl RuntimeFaultPlan {
    /// Creates an empty plan. An empty plan has no scheduled fault work.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one fault to a one-based poll number.
    ///
    /// Multiple faults may be scheduled for one poll and are applied in call
    /// order. The runtime validates the fault before changing the plan.
    pub fn with_fault(
        mut self,
        poll: u64,
        fault: RuntimeFault,
    ) -> Result<Self, RuntimeFaultPlanError> {
        validate_fault_schedule(poll, &fault)?;
        self.faults.entry(poll).or_default().push(fault);
        Ok(self)
    }

    /// Returns whether this plan contains no scheduled faults.
    pub fn is_empty(&self) -> bool {
        self.faults.is_empty()
    }

    /// Returns the number of poll boundaries with at least one fault.
    pub fn scheduled_poll_count(&self) -> usize {
        self.faults.len()
    }

    pub(crate) fn faults_at(&self, poll: u64) -> Option<&[RuntimeFault]> {
        self.faults.get(&poll).map(Vec::as_slice)
    }
}

fn validate_fault_schedule(poll: u64, fault: &RuntimeFault) -> Result<(), RuntimeFaultPlanError> {
    if poll == 0 {
        return Err(RuntimeFaultPlanError::ZeroPoll);
    }
    match fault {
        RuntimeFault::DropEvents { count } if *count == 0 => {
            Err(RuntimeFaultPlanError::ZeroDropCount)
        }
        RuntimeFault::SequenceGap { advance_by } if *advance_by == 0 => {
            Err(RuntimeFaultPlanError::ZeroSequenceAdvance)
        }
        RuntimeFault::StaleTimestamp { age_ns } if *age_ns == 0 => {
            Err(RuntimeFaultPlanError::ZeroStaleAge)
        }
        _ => Ok(()),
    }
}

/// Cumulative report of faults applied by an engine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuntimeFaultReport {
    /// Number of engine polls observed while a plan was configured.
    pub polls: u64,
    /// Number of scheduled fault actions applied.
    pub faults_applied: u64,
    /// Number of injected adapter poll failures.
    pub poll_failures: u64,
    /// Number of duplicated events appended to batches.
    pub duplicated_events: u64,
    /// Number of events removed by drop or queue-saturation faults.
    pub dropped_events: u64,
    /// Number of queue-saturation actions.
    pub queue_saturations: u64,
    /// Number of synthetic persistence failures.
    pub persistence_failures: u64,
    /// Quality flags raised by scheduled quality faults.
    pub quality_flags_bits: u32,
}

/// Canonical digest of externally meaningful runtime replay state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuntimeStateHash([u8; 32]);

impl RuntimeStateHash {
    /// Returns the canonical field-encoding schema version.
    pub const fn schema_version() -> u32 {
        RUNTIME_STATE_HASH_SCHEMA_VERSION
    }

    /// Returns the raw SHA-256 digest bytes.
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Returns the lowercase hexadecimal digest used in reports and fixtures.
    pub fn to_hex(self) -> String {
        let mut output = String::with_capacity(64);
        for byte in self.0 {
            output.push(hex_digit(byte >> 4));
            output.push(hex_digit(byte & 0x0f));
        }
        output
    }
}

const fn hex_digit(value: u8) -> char {
    match value {
        0..=9 => (b'0' + value) as char,
        _ => (b'a' + value - 10) as char,
    }
}

#[derive(Debug, Default)]
pub(crate) struct RuntimeFaultController {
    plan: RuntimeFaultPlan,
    next_poll: u64,
    report: RuntimeFaultReport,
    persistence_failure_active: bool,
}

impl RuntimeFaultController {
    pub(crate) fn new(plan: RuntimeFaultPlan) -> Self {
        Self {
            plan,
            ..Self::default()
        }
    }

    pub(crate) fn plan(&self) -> &RuntimeFaultPlan {
        &self.plan
    }

    pub(crate) fn replace_plan(&mut self, plan: RuntimeFaultPlan) {
        self.plan = plan;
        self.next_poll = 0;
        self.report = RuntimeFaultReport::default();
        self.persistence_failure_active = false;
    }

    pub(crate) fn begin_poll(&mut self) -> Vec<RuntimeFault> {
        self.persistence_failure_active = false;
        if self.plan.is_empty() {
            return Vec::new();
        }
        self.next_poll = self.next_poll.saturating_add(1);
        self.report.polls = self.report.polls.saturating_add(1);
        self.plan
            .faults_at(self.next_poll)
            .map(|faults| faults.to_vec())
            .unwrap_or_default()
    }

    pub(crate) fn apply_batch_faults(
        &mut self,
        faults: &[RuntimeFault],
        events: &mut Vec<RawEvent>,
    ) -> DataQualityFlags {
        let mut quality_flags = DataQualityFlags::NONE;
        for fault in faults {
            self.report.faults_applied = self.report.faults_applied.saturating_add(1);
            match fault {
                RuntimeFault::AdapterPollFailure => {
                    self.report.poll_failures = self.report.poll_failures.saturating_add(1);
                }
                RuntimeFault::DuplicateEvents => {
                    self.report.duplicated_events = self
                        .report
                        .duplicated_events
                        .saturating_add(events.len() as u64);
                    let duplicate = events.clone();
                    events.extend(duplicate);
                }
                RuntimeFault::OutOfOrderEvents => {
                    events.reverse();
                    quality_flags = quality_flags | DataQualityFlags::OUT_OF_ORDER;
                }
                RuntimeFault::DropEvents { count } => {
                    let dropped = (*count).min(events.len());
                    events.truncate(events.len().saturating_sub(*count));
                    self.report.dropped_events =
                        self.report.dropped_events.saturating_add(dropped as u64);
                    quality_flags = quality_flags | DataQualityFlags::ADAPTER_DEGRADED;
                }
                RuntimeFault::QueueSaturation { capacity } => {
                    if events.len() > *capacity {
                        let dropped = events.len() - *capacity;
                        events.truncate(*capacity);
                        self.report.dropped_events =
                            self.report.dropped_events.saturating_add(dropped as u64);
                    }
                    self.report.queue_saturations = self.report.queue_saturations.saturating_add(1);
                    quality_flags = quality_flags | DataQualityFlags::ADAPTER_DEGRADED;
                }
                RuntimeFault::SequenceGap { .. } => {
                    quality_flags = quality_flags | DataQualityFlags::SEQUENCE_GAP;
                }
                RuntimeFault::StaleTimestamp { .. } => {
                    quality_flags = quality_flags | DataQualityFlags::STALE_FEED;
                }
                RuntimeFault::PersistenceFailure => {
                    self.report.persistence_failures =
                        self.report.persistence_failures.saturating_add(1);
                    self.persistence_failure_active = true;
                }
            }
        }
        self.report.quality_flags_bits |= quality_flags.bits();
        quality_flags
    }

    pub(crate) fn persistence_failure_active(&self) -> bool {
        self.persistence_failure_active
    }

    pub(crate) fn finish_poll(&mut self) {
        self.persistence_failure_active = false;
    }

    pub(crate) fn report(&self) -> RuntimeFaultReport {
        self.report
    }
}

/// Internal canonical byte writer used by RuntimeStateHash.
#[derive(Debug)]
pub(crate) struct RuntimeStateHasher {
    hasher: Sha256,
}

impl RuntimeStateHasher {
    pub(crate) fn new() -> Self {
        Self {
            hasher: Sha256::new(),
        }
    }

    pub(crate) fn tag(&mut self, value: &'static [u8]) {
        self.hasher.update([value.len() as u8]);
        self.hasher.update(value);
    }

    pub(crate) fn bytes(&mut self, value: &[u8]) {
        self.hasher.update((value.len() as u64).to_le_bytes());
        self.hasher.update(value);
    }

    pub(crate) fn string(&mut self, value: &str) {
        self.bytes(value.as_bytes());
    }

    pub(crate) fn u64(&mut self, value: u64) {
        self.hasher.update(value.to_le_bytes());
    }

    pub(crate) fn i64(&mut self, value: i64) {
        self.hasher.update(value.to_le_bytes());
    }

    pub(crate) fn u32(&mut self, value: u32) {
        self.hasher.update(value.to_le_bytes());
    }

    pub(crate) fn bool(&mut self, value: bool) {
        self.hasher.update([u8::from(value)]);
    }

    pub(crate) fn finish(self) -> RuntimeStateHash {
        let digest = self.hasher.finalize();
        let mut bytes = [0_u8; 32];
        bytes.copy_from_slice(&digest);
        RuntimeStateHash(bytes)
    }
}

pub(crate) fn injected_poll_error() -> AdapterError {
    AdapterError::Other("deterministic fault: adapter poll failure".to_owned())
}
