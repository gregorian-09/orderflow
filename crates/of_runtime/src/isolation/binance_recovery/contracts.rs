//! Explicit history-loss policy, trusted metadata and bounded poll diagnostics.
//!
//! Key declarations and helpers are `BinanceRecoveryMetadata`, `BinanceRuntimeRecoveryError`,
//! `BinanceRecoveryPollReport`. The file is grouped under
//! `crates/of_runtime/src/isolation/binance_recovery` beside `polling`, `tests`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

/// Trusted host metadata and permissions for one pinned instrument profile.
/// Metadata generation/revision are independent of the service recovery generation.
/// The deadline uses the readiness authority's nondecreasing clock.
#[derive(Debug, Clone)]
pub struct BinanceRecoveryMetadata {
    pub(super) profile: String,
    pub(super) generation: u64,
    pub(super) revision: u64,
    pub(super) deadline: u64,
    pub(super) signals: bool,
    pub(super) orders: bool,
}
impl BinanceRecoveryMetadata {
    /// Validates nonzero metadata identity/expiry and bounded ASCII profile text.
    /// This records a host attestation; it does not authenticate metadata itself.
    ///
    /// # Errors
    /// Rejects invalid profile components, zero identity or zero expiry.
    pub fn new(
        profile: &str,
        generation: u64,
        revision: u64,
        deadline: u64,
        signals: bool,
        orders: bool,
    ) -> Result<Self, BinanceRuntimeRecoveryError> {
        if generation == 0 || revision == 0 || deadline == 0 {
            return Err(BinanceRuntimeRecoveryError::Configuration);
        }
        of_readiness::ReadinessScopeDefinition::new(
            "source",
            "partition",
            "BINANCE",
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
pub enum BinanceRuntimeRecoveryError {
    /// Binding, policy, metadata or control-state reservation is invalid.
    Configuration,
    /// The actual REST/stream service failed or is not connected.
    Source(BinanceSnapshotError),
    /// Native scope admission, reconstruction or atomic publication failed.
    Native(IsolationError),
    /// Trusted metadata, authority identity, permission or freshness failed.
    Readiness(ReadinessError),
    /// A native or host control-plane callback panicked; admission stays closed.
    CallbackPanic,
}
impl std::fmt::Display for BinanceRuntimeRecoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Binance runtime recovery: {self:?}")
    }
}
impl std::error::Error for BinanceRuntimeRecoveryError {}
impl From<IsolationError> for BinanceRuntimeRecoveryError {
    fn from(error: IsolationError) -> Self {
        Self::Native(error)
    }
}
impl From<ReadinessError> for BinanceRuntimeRecoveryError {
    fn from(error: ReadinessError) -> Self {
        Self::Readiness(error)
    }
}

/// Fixed-size summary of one bounded service/native scheduling turn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct BinanceRecoveryPollReport {
    /// Canonical output records observed, including discarded recovery input.
    pub observed: usize,
    /// Live queued native input applied by the bounded runtime drain.
    pub applied: usize,
    /// Complete book-only snapshot resets published in this turn.
    pub resets: usize,
    /// Canonical batch trades discarded while native scope admission was closed.
    pub discarded_trades: usize,
    /// Previously accumulated trades discarded by snapshot resets in this turn.
    pub discarded_analytics_trades: u64,
    /// Scope readiness barriers published after native recovery and metadata checks.
    pub published: usize,
    /// Per-scope failures, available through the driver's diagnostics.
    pub failures: usize,
}
