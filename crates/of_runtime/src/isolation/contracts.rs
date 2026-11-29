//! Validated reservations and lifecycle contracts for the scoped runtime.
//!
//! Key declarations and helpers are `IsolationError`, `IsolationSequencePolicy`, `IsolationBudget`,
//! `IsolationScopeLimits`, `IsolationState`, plus related private support code. The file is grouped
//! under `crates/of_runtime/src/isolation` beside `handles`, `native`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

/// Scoped ingress, registration or recovery failure. Errors never name credentials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IsolationError {
    /// A limit, identity or parent/child relationship is invalid.
    Configuration,
    /// A handle or recovery ticket belongs to another runtime.
    ForeignHandle,
    /// Registration is frozen after processing starts.
    Started,
    /// Processing requires an explicitly started static topology.
    NotStarted,
    /// Registration or admission exceeds its independently reserved budget.
    Capacity,
    /// A fallible reservation failed before publication.
    AllocationFailed,
    /// The selected source, partition or instrument is paused.
    Paused,
    /// Input names another instrument or has unsupported numeric/quality state.
    InvalidEvent,
    /// Native processing failed; only the affected scope was closed.
    NativeFailure,
    /// A recovery ticket is stale or its parent is still paused.
    StaleRecovery,
    /// The recovery candidate does not cover all offered native sequence watermarks.
    UncoveredInput,
    /// Complete native reconstruction or publication failed.
    Restore(super::RuntimeRestoreError),
    /// Consumer admission requires fresh scoped evidence and a fresh signal.
    NotReady,
}

/// Owner of continuity validation for normalized instrument records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IsolationSequencePolicy {
    /// Require consecutive native counters separately for books and trades.
    /// This is the conservative default external-ingest contract.
    PerKindContiguous,
    /// The pinned adapter/service owner already validates actual wire continuity.
    /// Repeated packet sequences and sparse per-instrument/kind counters are
    /// permitted. Quality flags, global WAL continuity and observed-watermark
    /// recovery checks still apply. This is an explicit trusted-host assertion.
    SourceValidated,
}
impl fmt::Display for IsolationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runtime isolation: {self:?}")
    }
}
impl Error for IsolationError {}

/// Reserved capacity for a runtime, source or partition.
/// Children reserve their complete maxima before registration commits. Queue
/// bytes count compact native records; state bytes conservatively account native
/// owner storage, not RSS, allocator overhead, caller input or checkpoint scratch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IsolationBudget {
    pub(super) scopes: usize,
    pub(super) queue_bytes: usize,
    pub(super) state_bytes: usize,
    pub(super) work: usize,
}
impl IsolationBudget {
    /// Validates positive instrument slots, queue bytes and accounted native bytes.
    ///
    /// # Errors
    /// Rejects zero, more than 4096 scopes, queue bytes above 1 GiB or native
    /// bytes above 1 TiB. Zero-valued `Default` reserves no capacity.
    pub fn new(
        scopes: usize,
        queue_bytes: usize,
        state_bytes: usize,
    ) -> Result<Self, IsolationError> {
        if !(1..=4096).contains(&scopes)
            || !(1..=1_073_741_824).contains(&queue_bytes)
            || state_bytes == 0
            || state_bytes as u64 > 1_099_511_627_776
        {
            return Err(IsolationError::Configuration);
        }
        Ok(Self {
            scopes,
            queue_bytes,
            state_bytes,
            work: scopes,
        })
    }
    /// Multiplies a reservation for independent identical children.
    ///
    /// # Errors
    /// Rejects zero, arithmetic overflow or aggregate constructor bounds.
    pub fn multiplied(self, children: usize) -> Result<Self, IsolationError> {
        Self::new(
            self.scopes
                .checked_mul(children)
                .ok_or(IsolationError::Capacity)?,
            self.queue_bytes
                .checked_mul(children)
                .ok_or(IsolationError::Capacity)?,
            self.state_bytes
                .checked_mul(children)
                .ok_or(IsolationError::Capacity)?,
        )?
        .with_work_per_drain(
            self.work
                .checked_mul(children)
                .ok_or(IsolationError::Capacity)?,
        )
    }
    /// Sets a per-drain processing quota, at least one turn per reserved scope.
    ///
    /// # Errors
    /// Rejects quotas below the reserved scope count or above 1,000,000.
    pub fn with_work_per_drain(mut self, work: usize) -> Result<Self, IsolationError> {
        if work < self.scopes || work > 1_000_000 {
            return Err(IsolationError::Configuration);
        }
        self.work = work;
        Ok(self)
    }
    /// Returns independently reserved instrument slots.
    pub const fn scopes(self) -> usize {
        self.scopes
    }
    /// Returns reserved compact queue storage in bytes.
    pub const fn queue_bytes(self) -> usize {
        self.queue_bytes
    }
    /// Returns conservative native-state storage reservations in bytes.
    pub const fn state_bytes(self) -> usize {
        self.state_bytes
    }
    /// Returns the independent native-processing quota per drain call.
    pub const fn work_per_drain(self) -> usize {
        self.work
    }
    pub(super) fn checked_reserve(self, child: Self, limit: Self) -> Result<Self, IsolationError> {
        let next = Self {
            scopes: self
                .scopes
                .checked_add(child.scopes)
                .ok_or(IsolationError::Capacity)?,
            queue_bytes: self
                .queue_bytes
                .checked_add(child.queue_bytes)
                .ok_or(IsolationError::Capacity)?,
            state_bytes: self
                .state_bytes
                .checked_add(child.state_bytes)
                .ok_or(IsolationError::Capacity)?,
            work: self
                .work
                .checked_add(child.work)
                .ok_or(IsolationError::Capacity)?,
        };
        if next.scopes > limit.scopes
            || next.queue_bytes > limit.queue_bytes
            || next.state_bytes > limit.state_bytes
            || next.work > limit.work
        {
            return Err(IsolationError::Capacity);
        }
        Ok(next)
    }
}

/// Fixed per-instrument queue, state-growth and processing-work limits.
/// The native owner reservation is 256 MiB, covering bounded rolling history,
/// pattern maps and configured windows. It is reserved logically, not allocated
/// eagerly. Retained checkpoint/output/input buffers are separate from this
/// conservative native-state accounting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsolationScopeLimits {
    pub(super) queue: usize,
    pub(super) book: usize,
    pub(super) profile: usize,
    pub(super) window: u32,
    pub(super) epoch_work: u64,
    pub(super) drain_work: usize,
    pub(super) sequences: IsolationSequencePolicy,
    pub(super) max_price: i64,
    pub(super) max_size: i64,
    pub(super) tickbar_ns: Option<i64>,
}
impl IsolationScopeLimits {
    /// Validates queue slots, total book levels, profile prices, tracker window
    /// and native events per recovery epoch. A full queue or exhausted epoch
    /// closes this instrument and discards its pending work, never its peers'.
    /// Per-drain instrument work defaults to one attempt.
    ///
    /// # Errors
    /// Rejects queue outside 1..=65536, book/profile outside 1..=4096, window
    /// outside 1..=256 or epoch work outside 1..=1,000,000.
    pub fn new(
        queue: usize,
        book: usize,
        profile: usize,
        window: u32,
        epoch_work: u64,
    ) -> Result<Self, IsolationError> {
        if !(1..=65536).contains(&queue)
            || !(1..=4096).contains(&book)
            || !(1..=4096).contains(&profile)
            || !(1..=256).contains(&window)
            || !(1..=1_000_000).contains(&epoch_work)
        {
            return Err(IsolationError::Configuration);
        }
        Ok(Self {
            queue,
            book,
            profile,
            window,
            epoch_work,
            drain_work: 1,
            sequences: IsolationSequencePolicy::PerKindContiguous,
            max_price: 1_000_000_000,
            max_size: 1_000_000,
            tickbar_ns: None,
        })
    }
    /// Selects actual source-owned continuity instead of per-kind counters when
    /// a pinned adapter/service already validates wire/session continuity.
    /// Existing legacy engine sequence policy and defaults are unchanged.
    pub fn with_sequence_policy(mut self, policy: IsolationSequencePolicy) -> Self {
        self.sequences = policy;
        self
    }
    /// Sets the instrument's normalized absolute-price and event-size envelope.
    /// VPIN's volume bucket uses the size maximum, bounding bucket work per event.
    /// Defaults are 1,000,000,000 price units and 1,000,000 size units.
    ///
    /// # Errors
    /// Rejects price outside 1..=1,000,000,000,000, size outside
    /// 1..=1,000,000,000, or a price × size × 4096 product exceeding `i64::MAX`.
    /// The conservative product bound covers a maximum-depth book's native
    /// integer price/volume reductions; it does not replace checked native state.
    pub fn with_numeric_limits(
        mut self,
        max_absolute_price: i64,
        max_event_size: i64,
    ) -> Result<Self, IsolationError> {
        if !(1..=1_000_000_000_000).contains(&max_absolute_price)
            || !(1..=1_000_000_000).contains(&max_event_size)
            || max_absolute_price
                .checked_mul(max_event_size)
                .and_then(|n| n.checked_mul(4096))
                .is_none()
        {
            return Err(IsolationError::Configuration);
        }
        self.max_price = max_absolute_price;
        self.max_size = max_event_size;
        Ok(self)
    }
    /// Sets this instrument's independent per-drain attempt quota.
    /// The default is one. Parent budgets must reserve this complete maximum;
    /// unused instrument work cannot be borrowed by another instrument.
    ///
    /// # Errors
    /// Rejects zero or quotas above 1,000,000.
    pub fn with_work_per_drain(mut self, work: usize) -> Result<Self, IsolationError> {
        if !(1..=1_000_000).contains(&work) {
            return Err(IsolationError::Configuration);
        }
        self.drain_work = work;
        Ok(self)
    }
    /// Enables retained tickbars. One event may advance at most 64 windows and
    /// one owner retains at most 16,384 inputs until bars are drained or restored.
    ///
    /// # Errors
    /// Rejects nonpositive or sub-second intervals, and builds without tickbar.
    pub fn with_tickbar(mut self, interval_ns: i64) -> Result<Self, IsolationError> {
        if !cfg!(feature = "tickbar") || interval_ns < 1_000_000_000 {
            return Err(IsolationError::Configuration);
        }
        self.tickbar_ns = Some(interval_ns);
        Ok(self)
    }
    /// Returns the complete parent reservation for this instrument.
    pub fn reservation(self) -> IsolationBudget {
        IsolationBudget {
            scopes: 1,
            queue_bytes: self.queue * std::mem::size_of::<super::queue::QueuedEvent>(),
            state_bytes: 268_435_456,
            work: self.drain_work,
        }
    }
}

/// Resource admission state; `Running` does not grant consumer readiness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IsolationState {
    /// Resource admission is enabled; consumer authority is checked separately.
    Running,
    /// Resource admission is closed until explicit validated recovery.
    Paused,
}

/// Fixed-cardinality per-instrument resource diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct IsolationScopeSnapshot {
    /// Resource admission state, independent of market-data permission.
    pub state: IsolationState,
    /// Pending compact queue records.
    pub queued: usize,
    /// Successfully applied native events in this recovery epoch.
    pub epoch_events: u64,
    /// Attempts charged to this instrument in the latest drain call.
    pub drain_work: usize,
    /// Scheduled native events applied across all epochs; restore replay is separate.
    pub applied: u64,
    /// Discarded queued/rejected offered records across all epochs.
    pub discarded: u64,
    /// Number of explicit or automatic resource closures.
    pub pauses: u64,
    /// Highest native book sequence offered, including discarded input.
    pub observed_book_sequence: u64,
    /// Highest native trade sequence offered, including discarded input.
    pub observed_trade_sequence: u64,
    /// Most recent automatic closure error; cleared by successful restoration.
    /// `None` with a paused scope denotes an explicit/parent closure.
    pub last_error: Option<IsolationError>,
}

/// One bounded fair drain call. Each visited ready instrument receives one turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct IsolationDrainReport {
    /// Queue records attempted; failures consume the same finite work budget.
    pub attempted: usize,
    /// Native events successfully applied.
    pub applied: usize,
    /// Instruments closed after failed preflight or native processing.
    pub paused: usize,
}

/// Source or partition reservations and currently retained descendant work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct IsolationGroupSnapshot {
    /// Parent resource fence; reopening it never reopens descendants.
    pub state: IsolationState,
    /// Hard configured maxima, including independent per-drain work.
    pub budget: IsolationBudget,
    /// Sum of complete child reservations; never exceeds the budget.
    pub reserved: IsolationBudget,
    /// Pending compact records in descendant queues.
    pub queued: usize,
    /// Descendant instruments with enabled resource admission.
    pub running_scopes: usize,
    /// Descendant instruments awaiting explicit recovery.
    pub paused_scopes: usize,
    /// Attempted native records charged during the latest drain call.
    pub drain_work: usize,
}
