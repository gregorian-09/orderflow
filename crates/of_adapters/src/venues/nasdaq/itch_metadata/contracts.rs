//! Policy, generation and outcome contracts for coordinated ITCH metadata.
//!
//! Key declarations and helpers are `ItchMetadataComponent`, `ItchMetadataUnknownPolicy`,
//! `ItchMetadataPolicy`, `ItchMetadataOrigin`, `ItchMetadataGeneration`, plus related private
//! support code. The file is grouped under `crates/of_adapters/src/venues/nasdaq/itch_metadata`
//! beside `admission`, `readiness`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use std::{error::Error, fmt, num::NonZeroU64};

use crate::{
    itch::ItchDecodeError, ItchDirectoryError, ItchMwcbError, ItchRegShoError,
    ItchSystemEventError, ItchTradingActionError,
};

/// A metadata component considered by the readiness policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMetadataComponent {
    /// Stock Directory mapping and instrument attributes; always required.
    Directory,
    /// Per-security Stock Trading Action observation.
    TradingAction,
    /// Per-security Reg SHO price-test observation.
    RegSho,
    /// Session-wide System Event observation.
    SystemEvent,
    /// Session-wide MWCB decline-price levels.
    MwcbLevels,
    /// Session-wide MWCB breach observation; absence does not mean no breach.
    MwcbStatus,
}

impl ItchMetadataComponent {
    pub(super) const ALL: [Self; 6] = [
        Self::Directory,
        Self::TradingAction,
        Self::RegSho,
        Self::SystemEvent,
        Self::MwcbLevels,
        Self::MwcbStatus,
    ];
    pub(super) const fn index(self) -> usize {
        match self {
            Self::Directory => 0,
            Self::TradingAction => 1,
            Self::RegSho => 2,
            Self::SystemEvent => 3,
            Self::MwcbLevels => 4,
            Self::MwcbStatus => 5,
        }
    }
}

/// Handling of observed unknown `H`/`Y`/`S`/`W` control bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMetadataUnknownPolicy {
    /// Any observed unknown control closes metadata readiness, even if optional.
    BlockObserved,
    /// Unknown optional controls remain visible but do not block the barrier.
    /// Unknown required controls always block.
    AllowOptional,
}

/// Immutable per-owner completeness and receive-age policy.
///
/// Directory is always required. Age applies to required observations since their
/// last accepted update, not the last duplicate or unrelated feed activity.
/// Static directory/control records need not be periodically retransmitted:
/// hosts must choose age limits appropriate to their source and recovery policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMetadataPolicy {
    required: u8,
    max_age_ns: Option<NonZeroU64>,
    unknown: ItchMetadataUnknownPolicy,
}

impl ItchMetadataPolicy {
    /// Creates a policy; repeated components are harmless and Directory is implicit.
    /// `None` disables age expiry without fabricating freshness evidence.
    pub fn new(
        required: &[ItchMetadataComponent],
        max_age_ns: Option<NonZeroU64>,
        unknown: ItchMetadataUnknownPolicy,
    ) -> Self {
        let mut mask = 1;
        for component in required {
            mask |= 1 << component.index();
        }
        Self {
            required: mask,
            max_age_ns,
            unknown,
        }
    }
    /// Reports whether this component must be present, known and fresh.
    pub const fn requires(self, component: ItchMetadataComponent) -> bool {
        self.required & (1 << component.index()) != 0
    }
    /// Returns the optional inclusive maximum receive age of required observations.
    pub const fn max_age_ns(self) -> Option<NonZeroU64> {
        self.max_age_ns
    }
    /// Returns the selected handling of unknown optional controls.
    pub const fn unknown_policy(self) -> ItchMetadataUnknownPolicy {
        self.unknown
    }
}

impl Default for ItchMetadataPolicy {
    /// Requires every component, blocks observed unknowns and disables age expiry.
    fn default() -> Self {
        Self::new(
            &ItchMetadataComponent::ALL,
            None,
            ItchMetadataUnknownPolicy::BlockObserved,
        )
    }
}

/// Host-reported source provenance; it is not an entitlement or transport attestation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMetadataOrigin {
    /// Host-admitted live application messages.
    Live,
    /// Retained/replayed recovery application messages.
    Recovery,
    /// Offline replay or fixture application messages.
    Replay,
}

/// Validated identity and application-sequence anchor for one metadata rebuild.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMetadataGeneration {
    id: u64,
    session: [u8; 10],
    first_sequence: u64,
    origin: ItchMetadataOrigin,
}

impl ItchMetadataGeneration {
    /// Constructs a generation descriptor without mutating an owner.
    ///
    /// # Errors
    /// Rejects zero IDs, zero sequences and an exhausted `u64::MAX` first sequence.
    pub fn new(
        id: u64,
        session: [u8; 10],
        first_sequence: u64,
        origin: ItchMetadataOrigin,
    ) -> Result<Self, ItchMetadataError> {
        if id == 0 || first_sequence == 0 || first_sequence == u64::MAX {
            return Err(ItchMetadataError::InvalidGeneration);
        }
        Ok(Self {
            id,
            session,
            first_sequence,
            origin,
        })
    }
    /// Returns the host's nonzero, strictly increasing rebuild identifier.
    pub const fn id(self) -> u64 {
        self.id
    }
    /// Returns the host-reported ten-byte source-session identity.
    pub const fn session(&self) -> &[u8; 10] {
        &self.session
    }
    /// Returns the first expected application sequence in this rebuild.
    pub const fn first_sequence(self) -> u64 {
        self.first_sequence
    }
    /// Returns the host-reported provenance class.
    pub const fn origin(self) -> ItchMetadataOrigin {
        self.origin
    }
}

/// Generation, application sequence and receive-clock evidence for an observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMetadataProvenance {
    pub(super) generation_id: u64,
    pub(super) sequence: u64,
    pub(super) received_ns: u64,
}
impl ItchMetadataProvenance {
    /// Returns the containing snapshot's generation ID.
    pub const fn generation_id(self) -> u64 {
        self.generation_id
    }
    /// Returns the application sequence which supplied this component.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }
    /// Returns the host's monotonic receive time, not exchange time since midnight.
    pub const fn received_ns(self) -> u64 {
        self.received_ns
    }
}

/// A copied metadata value paired with its generation-specific source evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchObservedMetadata<T> {
    pub(super) value: T,
    pub(super) provenance: ItchMetadataProvenance,
}
impl<T> ItchObservedMetadata<T> {
    /// Borrows the observed raw/value record without assigning trading permission.
    pub const fn value(&self) -> &T {
        &self.value
    }
    /// Returns the application's observation provenance.
    pub const fn provenance(&self) -> ItchMetadataProvenance {
        self.provenance
    }
}

/// A discontinuity which permanently closes the current generation until rebuild.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMetadataInvalidation {
    /// Transport/recovery owner explicitly invalidated continuity.
    ExternalDiscontinuity,
    /// A higher sequence skipped one or more application messages.
    SequenceGap {
        /// Next expected sequence.
        expected: u64,
        /// Received sequence, whose payload was not applied.
        received: u64,
    },
    /// An immediate repeated sequence carried different payload bytes.
    ConflictingRepeat,
    /// An intraday directory update attempted to change locate identity.
    DirectoryRemap,
    /// Start-of-messages was observed after this generation already accepted data.
    RestartObserved,
    /// End-of-messages was accepted; no later messages may reopen this generation.
    EndMessages,
    /// The application sequence domain reached its reserved exhausted boundary.
    SequenceExhausted,
}

/// Metadata-only readiness; it does not assert trading permission or book recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMetadataReadiness {
    /// No explicit generation has been installed.
    AwaitingGeneration,
    /// The generation was invalidated and needs a complete coordinated rebuild.
    Invalidated(ItchMetadataInvalidation),
    /// Query time precedes the last admitted receive time.
    ClockRegressed,
    /// Required evidence has not been observed.
    Missing(ItchMetadataComponent),
    /// A required observation exceeds the configured receive-age limit.
    Stale(ItchMetadataComponent),
    /// Observed unknown control bytes are disallowed by the current policy.
    Unknown(ItchMetadataComponent),
    /// Per-security control evidence names a different stock from the directory.
    SymbolMismatch(ItchMetadataComponent),
    /// Required metadata is present, known and fresh under the selected policy.
    Ready,
}

/// Successful stream-admission result, including explicit fail-closed transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMetadataUpdate {
    /// A metadata component was accepted at its application sequence.
    Applied(ItchMetadataComponent),
    /// A valid nonmetadata payload advanced stream continuity only.
    Ignored,
    /// The exact immediately previous sequence/payload repeated; freshness is unchanged.
    Duplicate,
    /// Continuity/lifecycle evidence closed readiness; rebuild is required.
    Invalidated(ItchMetadataInvalidation),
}

/// Rejected input/barrier; every returned error preserves all coordinator state.
/// Invalidation is an explicit successful update outcome, rather than an `Err`.
#[derive(Debug)]
#[non_exhaustive]
pub enum ItchMetadataError {
    /// No generation exists or the installed generation has been invalidated.
    GenerationUnavailable,
    /// Invalid descriptor or non-increasing generation ID.
    InvalidGeneration,
    /// Receive time, or an explicit admission clock, precedes the last accepted clock.
    ClockRegressed,
    /// An original observation receipt is later than its host admission time.
    ObservationAfterAdmission,
    /// Input is older than the immediately previous application sequence.
    StaleSequence,
    /// Input exceeds the pinned decoder's 50-byte maximum supported message length.
    PayloadTooLong,
    /// A directory record contains no non-padding symbol bytes.
    EmptyDirectorySymbol,
    /// Existing ITCH decoder rejected the payload.
    Decode(ItchDecodeError),
    /// Directory validation rejected the payload.
    Directory(ItchDirectoryError),
    /// Trading-action validation rejected the payload.
    TradingAction(ItchTradingActionError),
    /// Reg SHO validation rejected the payload.
    RegSho(ItchRegShoError),
    /// System Event validation rejected the payload.
    SystemEvent(ItchSystemEventError),
    /// MWCB validation rejected the payload.
    Mwcb(ItchMwcbError),
    /// The supplied barrier belongs to another owner/generation or obsolete metadata.
    ObsoleteBarrier,
    /// Required metadata cannot currently establish a ready barrier.
    NotReady(ItchMetadataReadiness),
}
impl fmt::Display for ItchMetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GenerationUnavailable => f.write_str("ITCH metadata needs an open generation"),
            Self::InvalidGeneration => {
                f.write_str("ITCH metadata needs a valid, strictly newer generation")
            }
            Self::ClockRegressed => f.write_str("ITCH metadata receive clock regressed"),
            Self::ObservationAfterAdmission => {
                f.write_str("ITCH metadata observation follows admission time")
            }
            Self::StaleSequence => f.write_str("ITCH metadata application sequence is stale"),
            Self::PayloadTooLong => {
                f.write_str("ITCH metadata payload exceeds the pinned 50-byte limit")
            }
            Self::EmptyDirectorySymbol => f.write_str("ITCH metadata directory symbol is empty"),
            Self::Decode(error) => write!(f, "ITCH metadata decode failed: {error}"),
            Self::Directory(error) => write!(f, "ITCH metadata directory rejected: {error}"),
            Self::TradingAction(error) => {
                write!(f, "ITCH metadata trading action rejected: {error}")
            }
            Self::RegSho(error) => write!(f, "ITCH metadata Reg SHO rejected: {error}"),
            Self::SystemEvent(error) => write!(f, "ITCH metadata System Event rejected: {error}"),
            Self::Mwcb(error) => write!(f, "ITCH metadata MWCB rejected: {error}"),
            Self::ObsoleteBarrier => f.write_str(
                "ITCH metadata barrier belongs to another owner/generation or obsolete observation",
            ),
            Self::NotReady(reason) => write!(f, "ITCH metadata barrier is blocked: {reason:?}"),
        }
    }
}
impl Error for ItchMetadataError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(e) => Some(e),
            Self::Directory(e) => Some(e),
            Self::TradingAction(e) => Some(e),
            Self::RegSho(e) => Some(e),
            Self::SystemEvent(e) => Some(e),
            Self::Mwcb(e) => Some(e),
            _ => None,
        }
    }
}
