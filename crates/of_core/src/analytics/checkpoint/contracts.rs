//! Opaque accumulator state and bounded checkpoint allocation policy.
use super::super::*;

/// Current binary schema version for native accumulator state.
pub const ANALYTICS_STATE_SCHEMA_VERSION: u16 = 1;

/// Accumulator checkpoint validation or retention failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnalyticsStateError {
    /// Limits or serialized state are invalid.
    InvalidState,
    /// The checkpoint schema is not supported.
    UnsupportedVersion,
    /// Declared state exceeds configured storage bounds.
    Capacity,
    /// A fallible storage reservation failed.
    AllocationFailed,
    /// Tickbar input retention was not enabled before aggregation began.
    TickbarRetentionRequired,
    /// Retained tickbar input overflowed or could not be allocated.
    TickbarRetentionLost,
    /// This build cannot restore an active tickbar owner.
    TickbarFeatureDisabled,
}
impl std::fmt::Display for AnalyticsStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "analytics checkpoint: {self:?}")
    }
}
impl std::error::Error for AnalyticsStateError {}

/// Bounded allocation policy for native accumulator checkpoints.
/// Recent-trade state also retains the accumulator's existing 100,000-row bound.
/// Tickbar restoration skips empty leading windows without changing the bar grid,
/// then advances at most 1,048,576 upstream windows.
#[derive(Debug, Clone, Copy)]
pub struct AnalyticsStateLimits {
    pub(super) profile_levels: usize,
    pub(super) tickbar_ticks: usize,
}
impl AnalyticsStateLimits {
    /// Validates positive profile-level and retained tick counts, each at most 1,048,576.
    /// These bounds apply before allocating decoded or copied rows.
    ///
    /// # Errors
    /// Returns invalid-state errors for zero or oversized bounds.
    pub fn new(profile_levels: usize, tickbar_ticks: usize) -> Result<Self, AnalyticsStateError> {
        if profile_levels == 0
            || tickbar_ticks == 0
            || profile_levels > 1_048_576
            || tickbar_ticks > 1_048_576
        {
            return Err(AnalyticsStateError::InvalidState);
        }
        Ok(Self {
            profile_levels,
            tickbar_ticks,
        })
    }
}

/// Complete native accumulator state, including profile, candle and rolling history.
/// Fields are opaque so validation cannot be bypassed by mutable construction.
/// This value does not represent runtime books, signal state or a recovery barrier.
#[derive(Debug, Clone)]
pub struct AnalyticsAccumulatorState {
    pub(super) snapshot: AnalyticsSnapshot,
    pub(super) profile: Vec<(i64, i64)>,
    pub(super) trade_count: u64,
    pub(super) turnover: i128,
    pub(super) candle: SessionCandleSnapshot,
    pub(super) recent: Vec<RecentTradeSample>,
    pub(super) tickbar: Option<TickbarState>,
}
#[derive(Debug, Clone)]
pub(super) struct TickbarState {
    pub(super) interval_ns: i64,
    pub(super) ticks: Vec<RecentTradeSample>,
}

#[cfg(feature = "tickbar")]
pub(crate) struct TickbarRetention {
    pub(crate) ticks: Vec<RecentTradeSample>,
    pub(crate) limit: usize,
    pub(crate) valid: bool,
}
