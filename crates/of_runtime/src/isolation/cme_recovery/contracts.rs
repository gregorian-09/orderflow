//! CME recovery permissions and bounded poll diagnostics.
//!
//! Key declarations and helpers are `CmeRecoveryMetadata`, `CmeRuntimeRecoveryError`,
//! `CmeRecoveryPollReport`. The file is grouped under
//! `crates/of_runtime/src/isolation/cme_recovery` beside `polling`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;

/// Trusted host metadata and consumer permissions for one CME profile.
///
/// `generation` names the installed CME baseline; `revision` identifies the
/// independently verified instrument metadata. The deadline uses the readiness
/// authority's nondecreasing clock. This value records host attestation; it does
/// not authenticate CME entitlement or metadata provenance by itself.
#[derive(Debug, Clone)]
pub struct CmeRecoveryMetadata {
    pub(super) profile: String,
    pub(super) generation: u64,
    pub(super) revision: u64,
    pub(super) deadline: u64,
    pub(super) signals: bool,
    pub(super) orders: bool,
}
impl CmeRecoveryMetadata {
    /// Validates nonzero baseline/metadata identity, expiry and bounded profile text.
    /// Setting both permissions false keeps consumers closed.
    ///
    /// # Errors
    /// Rejects a zero identity or deadline, or an invalid profile.
    pub fn new(
        profile: &str,
        generation: u64,
        revision: u64,
        deadline: u64,
        signals: bool,
        orders: bool,
    ) -> Result<Self, CmeRuntimeRecoveryError> {
        if generation == 0 || revision == 0 || deadline == 0 {
            return Err(CmeRuntimeRecoveryError::Configuration);
        }
        of_readiness::ReadinessScopeDefinition::new(
            "source",
            "partition",
            "CME",
            "instrument",
            profile,
        )?;
        Ok(Self {
            profile: profile.into(),
            generation,
            revision,
            deadline,
            signals,
            orders,
        })
    }
}

/// Redacted source, native recovery or consumer publication failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeRuntimeRecoveryError {
    /// Invalid binding, policy, metadata or control-state reservation.
    Configuration,
    /// The owned CME bridge failed or did not provide valid source evidence.
    Source,
    /// Native scope admission, reconstruction or atomic publication failed.
    Native(IsolationError),
    /// Trusted metadata, authority identity, permission or freshness failed.
    Readiness(ReadinessError),
    /// A host-owned readiness clock panicked; all affected consumers stay closed.
    CallbackPanic,
}
impl std::fmt::Display for CmeRuntimeRecoveryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "CME runtime recovery: {self:?}")
    }
}
impl std::error::Error for CmeRuntimeRecoveryError {}
impl From<IsolationError> for CmeRuntimeRecoveryError {
    fn from(error: IsolationError) -> Self {
        Self::Native(error)
    }
}
impl From<ReadinessError> for CmeRuntimeRecoveryError {
    fn from(error: ReadinessError) -> Self {
        Self::Readiness(error)
    }
}

/// Fixed-size summary of one bounded CME/native scheduling turn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct CmeRecoveryPollReport {
    /// Canonical events polled from the bridge.
    pub observed: usize,
    /// Live native events applied through the bounded runtime drain.
    pub applied: usize,
    /// Prior analytics trades discarded by a complete snapshot reset.
    pub discarded_analytics_trades: u64,
    /// Scoped readiness barriers published after native and metadata validation.
    pub published: usize,
    /// Bound instruments with a current source, native or publication failure.
    pub failures: usize,
}
