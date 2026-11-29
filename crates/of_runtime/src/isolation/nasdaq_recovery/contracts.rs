//! Explicit host permissions and bounded recovery diagnostics.
//!
//! Key declarations and helpers are `NasdaqRecoveryPermissions`, `NasdaqRuntimeRecoveryError`,
//! `NasdaqRecoveryPollReport`. The file is grouped under
//! `crates/of_runtime/src/isolation/nasdaq_recovery` beside `metadata`, `polling`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

/// Independent host permission for one pinned profile, in the receipt clock epoch.
/// Metadata identity and freshness come from the owned ITCH metadata state.
#[derive(Debug, Clone)]
pub struct NasdaqRecoveryPermissions {
    pub(super) profile: String,
    pub(super) deadline: u64,
    pub(super) signals: bool,
    pub(super) orders: bool,
}
impl NasdaqRecoveryPermissions {
    /// Validates a bounded profile and positive exclusive permission deadline.
    /// Setting both permissions false explicitly disables consumer publication.
    /// This records host policy; it authenticates no entitlement itself.
    ///
    /// # Errors
    /// Rejects an invalid profile or zero deadline before changing admission.
    pub fn new(
        profile: &str,
        deadline: u64,
        signals: bool,
        orders: bool,
    ) -> Result<Self, NasdaqRuntimeRecoveryError> {
        if deadline == 0 {
            return Err(NasdaqRuntimeRecoveryError::Configuration);
        }
        of_readiness::ReadinessScopeDefinition::new(
            "source",
            "partition",
            "NASDAQ",
            "instrument",
            profile,
        )?;
        Ok(Self {
            profile: profile.into(),
            deadline,
            signals,
            orders,
        })
    }
}

/// Redacted owned-source, native or consumer-publication failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NasdaqRuntimeRecoveryError {
    /// Invalid binding, control state, capacity or source evidence.
    Configuration,
    /// The owned transport/canonical bridge failed; explicit restart is required.
    Source,
    /// Owned metadata is incomplete, stale, invalidated or mismatched.
    Metadata,
    /// Native resource admission, reconstruction or publication failed.
    Native(IsolationError),
    /// Authority ownership, permission, freshness or evidence validation failed.
    Readiness(ReadinessError),
    /// A classifier or host control callback panicked; admission stays closed.
    CallbackPanic,
}
impl std::fmt::Display for NasdaqRuntimeRecoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Nasdaq runtime recovery: {self:?}")
    }
}
impl std::error::Error for NasdaqRuntimeRecoveryError {}
impl From<IsolationError> for NasdaqRuntimeRecoveryError {
    fn from(error: IsolationError) -> Self {
        Self::Native(error)
    }
}
impl From<ReadinessError> for NasdaqRuntimeRecoveryError {
    fn from(error: ReadinessError) -> Self {
        Self::Readiness(error)
    }
}

/// Fixed-size diagnostics for one bounded source/native scheduling turn.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct NasdaqRecoveryPollReport {
    /// Canonical records observed, including the source's baseline quote prefix.
    pub observed: usize,
    /// Verified tail records applied through native replay or live draining.
    pub applied: usize,
    /// Explicit snapshot analytics resets committed in this turn.
    pub resets: usize,
    /// Previously accumulated trades discarded at acknowledged snapshot boundaries.
    pub discarded_analytics_trades: u64,
    /// Scoped metadata/permission barriers published after native coverage.
    pub published: usize,
    /// Bound instruments with a current native or publication failure.
    pub failures: usize,
}
