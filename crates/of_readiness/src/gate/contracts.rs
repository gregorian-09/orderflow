//! Immutable identities and trusted-host metadata attestations.
//!
//! Key declarations and helpers are `ReadinessError`, `ReadinessScopeDefinition`,
//! `ReadinessAction`, `ReadinessEvidence`, `valid_identity`. The file is grouped under
//! `crates/of_readiness/src/gate` beside `authority`, `tests`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use std::{
    error::Error,
    fmt,
    sync::{atomic::Ordering, Arc},
};

/// Admission failure; errors never authorize consumer side effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadinessError {
    /// Invalid identity, binding or evidence field.
    InvalidConfiguration,
    /// Configured scope capacity is exhausted.
    Capacity,
    /// A fallible control-plane reservation failed.
    AllocationFailed,
    /// Evidence or handle belongs to another controller or scope.
    ForeignScope,
    /// No current ready barrier is published.
    NotReady,
    /// Metadata freshness deadline has elapsed.
    Expired,
    /// Current evidence forbids this consumer action.
    PermissionDenied,
    /// Configured and attested profiles differ.
    ProfileMismatch,
    /// Metadata identity or recovery anchor regressed.
    EvidenceRegression,
    /// Recovery evidence, publication or intent belongs to an obsolete epoch.
    Obsolete,
    /// Poisoned evidence storage requires a new controller.
    Poisoned,
    /// Revocation epoch is exhausted; admission remains permanently closed.
    EpochExhausted,
}
impl fmt::Display for ReadinessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "consumer readiness: {self:?}")
    }
}
impl Error for ReadinessError {}

/// Exact immutable source/partition/venue/instrument/profile binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadinessScopeDefinition {
    source: String,
    partition: String,
    venue: String,
    instrument: String,
    profile: String,
}
impl ReadinessScopeDefinition {
    /// Validates five nonempty ASCII components without whitespace or controls.
    ///
    /// # Errors
    /// Rejects invalid components or any component longer than 128 bytes.
    pub fn new(
        source: &str,
        partition: &str,
        venue: &str,
        instrument: &str,
        profile: &str,
    ) -> Result<Self, ReadinessError> {
        if ![source, partition, venue, instrument, profile]
            .iter()
            .all(|s| valid_identity(s))
        {
            return Err(ReadinessError::InvalidConfiguration);
        }
        Ok(Self {
            source: source.into(),
            partition: partition.into(),
            venue: venue.into(),
            instrument: instrument.into(),
            profile: profile.into(),
        })
    }
    /// Returns the configured source identity.
    pub fn source(&self) -> &str {
        &self.source
    }
    /// Returns the configured partition identity.
    pub fn partition(&self) -> &str {
        &self.partition
    }
    /// Returns the canonical venue identity.
    pub fn venue(&self) -> &str {
        &self.venue
    }
    /// Returns the canonical instrument identity.
    pub fn instrument(&self) -> &str {
        &self.instrument
    }
    /// Returns the expected pinned profile identity.
    pub fn profile(&self) -> &str {
        &self.profile
    }
}

/// Consumer permission evaluated independently of metadata completeness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadinessAction {
    /// Evaluate or publish a market-data-driven signal.
    Signal,
    /// Submit new exposure or amend an order.
    Order,
}

/// Trusted host attestation bound to one scope and its current recovery epoch.
/// Derive facts from actual pinned-profile owners; this does not authenticate
/// artifacts or establish venue permission. Revoke before metadata replacement.
#[derive(Debug, Clone)]
pub struct ReadinessEvidence {
    pub(super) context: Arc<()>,
    pub(super) index: usize,
    pub(super) word: u64,
    pub(super) profile: String,
    pub(super) generation: u64,
    pub(super) revision: u64,
    pub(super) deadline: u64,
    pub(super) anchor: u64,
    pub(super) signals: bool,
    pub(super) orders: bool,
}
impl ReadinessEvidence {
    /// Attests metadata and permissions after `begin_recovery` for a closed epoch.
    /// Deadline uses the authority's clock; equality means expired. A newer
    /// metadata generation permits a new session's lower recovery anchor.
    ///
    /// # Errors
    /// Rejects invalid profile text, zero metadata identity or zero expiry.
    #[allow(clippy::too_many_arguments)] // A single immutable attestation of independent host facts.
    pub fn new(
        scope: &super::ReadinessScope,
        profile: &str,
        generation: u64,
        revision: u64,
        deadline: u64,
        anchor: u64,
        signals: bool,
        orders: bool,
    ) -> Result<Self, ReadinessError> {
        if !valid_identity(profile) || generation == 0 || revision == 0 || deadline == 0 {
            return Err(ReadinessError::InvalidConfiguration);
        }
        Ok(Self {
            context: scope.inner.context.clone(),
            index: scope.inner.index,
            word: scope.inner.word.load(Ordering::Acquire),
            profile: profile.into(),
            generation,
            revision,
            deadline,
            anchor,
            signals,
            orders,
        })
    }
}
fn valid_identity(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.is_ascii()
        && !s
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
}
