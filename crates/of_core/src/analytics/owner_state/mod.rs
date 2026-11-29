//! Explicit, bounded schema-one archives for auxiliary analytics owners.
//!
//! Key declarations and helpers are `codec`, `configuration`, `contracts`, `macros`, `MAGIC`, plus
//! related private support code. The file is grouped under
//! `crates/of_core/src/analytics/owner_state` beside `codec`, `configuration`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

pub(crate) mod codec;
pub(crate) mod configuration;
mod contracts;
pub(crate) mod macros;
use crate::StateCheckpoint;
use codec::{Decoder, Encoder, Field};
pub use contracts::*;
pub(crate) use macros::{field_codec, owner_codec};
const MAGIC: &[u8; 8] = b"OFOWNER\0";
const HEADER: usize = 16;

/// Concrete auxiliary owner identity; numeric values belong to the state format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
#[non_exhaustive]
pub enum AnalyticsOwnerKind {
    /// State owned by `SpreadTracker`.
    SpreadTracker = 1,
    /// State owned by `BookEventTracker`.
    BookEventTracker = 2,
    /// State owned by `ResiliencyTracker`.
    ResiliencyTracker = 3,
    /// State owned by `TradeClassifier`.
    TradeClassifier = 4,
    /// State owned by `VpinTracker`.
    VpinTracker = 5,
    /// State owned by `KyleLambdaTracker`.
    KyleLambdaTracker = 6,
    /// State owned by `AmihudTracker`.
    AmihudTracker = 7,
    /// State owned by `CvdEnhancements`.
    CvdEnhancements = 8,
    /// State owned by `PatternDetector`.
    PatternDetector = 9,
    /// State owned by `VolatilityEstimator`.
    VolatilityEstimator = 10,
    /// State owned by `MicrostructureNoise`.
    MicrostructureNoise = 11,
    /// State owned by `HasbrouckVAR`.
    HasbrouckVAR = 12,
    /// State owned by `AlmgrenChriss`.
    AlmgrenChriss = 13,
    /// State owned by `SpreadDecomposition`.
    SpreadDecomposition = 14,
    /// State owned by `ACDModel`.
    ACDModel = 15,
    /// State owned by `RegimeDetector`.
    RegimeDetector = 16,
    /// State owned by `KineticEnergyTracker`.
    KineticEnergyTracker = 17,
    /// State owned by `DarkPoolTracker`.
    DarkPoolTracker = 18,
    /// State owned by `OptionsFlowTracker`.
    OptionsFlowTracker = 19,
    /// State owned by `FuturesTracker`.
    FuturesTracker = 20,
    /// State owned by `VolatilitySignature`.
    VolatilitySignature = 21,
    /// State owned by `AgentTypeDetector`.
    AgentTypeDetector = 22,
    /// State owned by `DarkLitCorrelator`.
    DarkLitCorrelator = 23,
    /// State owned by `InstitutionalFlowTracker`.
    InstitutionalFlowTracker = 24,
    /// State owned by `OIAnalyzer`.
    OIAnalyzer = 25,
}
impl TryFrom<u16> for AnalyticsOwnerKind {
    type Error = AnalyticsOwnerStateError;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::SpreadTracker),
            2 => Ok(Self::BookEventTracker),
            3 => Ok(Self::ResiliencyTracker),
            4 => Ok(Self::TradeClassifier),
            5 => Ok(Self::VpinTracker),
            6 => Ok(Self::KyleLambdaTracker),
            7 => Ok(Self::AmihudTracker),
            8 => Ok(Self::CvdEnhancements),
            9 => Ok(Self::PatternDetector),
            10 => Ok(Self::VolatilityEstimator),
            11 => Ok(Self::MicrostructureNoise),
            12 => Ok(Self::HasbrouckVAR),
            13 => Ok(Self::AlmgrenChriss),
            14 => Ok(Self::SpreadDecomposition),
            15 => Ok(Self::ACDModel),
            16 => Ok(Self::RegimeDetector),
            17 => Ok(Self::KineticEnergyTracker),
            18 => Ok(Self::DarkPoolTracker),
            19 => Ok(Self::OptionsFlowTracker),
            20 => Ok(Self::FuturesTracker),
            21 => Ok(Self::VolatilitySignature),
            22 => Ok(Self::AgentTypeDetector),
            23 => Ok(Self::DarkLitCorrelator),
            24 => Ok(Self::InstitutionalFlowTracker),
            25 => Ok(Self::OIAnalyzer),
            _ => Err(AnalyticsOwnerStateError::UnsupportedOwner),
        }
    }
}

/// Immutable framed state. Typed restoration validates the complete owner body.
/// Frames provide no authentication, runtime identity, WAL anchor or readiness.
#[derive(Clone)]
pub struct AnalyticsOwnerState {
    kind: AnalyticsOwnerKind,
    bytes: Vec<u8>,
}
impl std::fmt::Debug for AnalyticsOwnerState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnalyticsOwnerState")
            .field("kind", &self.kind)
            .field("encoded_bytes", &self.bytes.len())
            .finish()
    }
}
impl AnalyticsOwnerState {
    /// Returns the concrete owner kind required for typed reconstruction.
    pub const fn kind(&self) -> AnalyticsOwnerKind {
        self.kind
    }
    /// Borrows the complete versioned frame without copying its bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Checks framing/version/kind and copies a bounded immutable frame.
    ///
    /// This checks framing only; use the concrete owner's typed restoration to
    /// validate fields, collection budgets and native invariants before use.
    ///
    /// # Errors
    /// Rejects oversized/truncated/trailing frames, unsupported schema/kind or
    /// allocation reservation failure. Input bytes are never changed.
    pub fn from_bytes(
        bytes: &[u8],
        limits: AnalyticsOwnerStateLimits,
    ) -> Result<Self, AnalyticsOwnerStateError> {
        if bytes.len() > limits.bytes {
            return Err(AnalyticsOwnerStateError::Capacity);
        }
        if bytes.len() < HEADER || &bytes[..8] != MAGIC {
            return Err(AnalyticsOwnerStateError::InvalidFormat);
        }
        let word = |offset| -> u16 { u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) };
        if word(8) != ANALYTICS_OWNER_STATE_SCHEMA_VERSION {
            return Err(AnalyticsOwnerStateError::UnsupportedVersion);
        }
        let kind = AnalyticsOwnerKind::try_from(word(10))?;
        let body = u32::from_le_bytes(
            bytes[12..16]
                .try_into()
                .map_err(|_| AnalyticsOwnerStateError::InvalidFormat)?,
        ) as usize;
        if body.checked_add(HEADER) != Some(bytes.len()) {
            return Err(AnalyticsOwnerStateError::InvalidFormat);
        }
        let mut owned = Vec::new();
        owned
            .try_reserve_exact(bytes.len())
            .map_err(|_| AnalyticsOwnerStateError::AllocationFailed)?;
        owned.extend_from_slice(bytes);
        Ok(Self { kind, bytes: owned })
    }
}

pub(crate) mod sealed {
    pub trait Sealed {}
}
/// Sealed typed state contract for the library's auxiliary analytics owners.
/// State includes effective owner configuration, histories and pending samples.
/// Runtime identity/configuration permission and WAL publication remain separate.
/// Pattern archives preserve map contents. Use the detector's explicit replay
/// updates and `snapshot_at` for deterministic continuation; legacy hash eviction
/// and wall-clock observations do not provide deterministic replay at capacity.
///
/// # Example
/// ```
/// use of_core::{AnalyticsOwnerCheckpoint, AnalyticsOwnerStateLimits, SpreadTracker};
/// let mut live = SpreadTracker::new(32);
/// live.on_trade(101, 100, 1);
/// let limits = AnalyticsOwnerStateLimits::default();
/// let saved = live.capture_owner_state(limits)?;
/// let mut restored = SpreadTracker::from_owner_state(&saved, limits)?;
/// restored.on_trade(102, 101, 2);
/// # Ok::<(), of_core::AnalyticsOwnerStateError>(())
/// ```
pub trait AnalyticsOwnerCheckpoint: StateCheckpoint + sealed::Sealed + Sized {
    /// Stable owner kind required by this concrete type.
    const OWNER_KIND: AnalyticsOwnerKind;
    /// Compares effective configuration while ignoring counters, observations
    /// and retained history. Floating-point parameters compare by exact bits.
    /// This allocation-free check does not authenticate either owner or replace
    /// state validation; immutable hosts can reject saved configuration drift.
    fn same_owner_configuration(&self, configured: &Self) -> bool;
    /// Captures a deterministic frame without mutating the owner.
    ///
    /// # Errors
    /// Rejects invalid native invariants, configured/retained bounds, scratch
    /// allocation limits or reservation failure before returning any frame.
    fn capture_owner_state(
        &self,
        limits: AnalyticsOwnerStateLimits,
    ) -> Result<AnalyticsOwnerState, AnalyticsOwnerStateError>;
    /// Constructs an independent owner under fresh accounting.
    ///
    /// # Errors
    /// Returns typed framing, kind, field, budget or invariant failures.
    fn from_owner_state(
        state: &AnalyticsOwnerState,
        limits: AnalyticsOwnerStateLimits,
    ) -> Result<Self, AnalyticsOwnerStateError> {
        Self::from_owner_state_with_budget(state, &mut AnalyticsOwnerStateBudget::new(limits))
    }
    /// Constructs an independent owner using shared aggregate decode accounting.
    ///
    /// # Errors
    /// Every returned failure preserves the caller's budget; successful calls
    /// charge decoded storage plus conservative temporary collection storage.
    fn from_owner_state_with_budget(
        state: &AnalyticsOwnerState,
        budget: &mut AnalyticsOwnerStateBudget,
    ) -> Result<Self, AnalyticsOwnerStateError>;
    /// Replaces the owner only after complete independent reconstruction succeeds.
    /// Effective saved configuration replaces receiver configuration as part of state.
    ///
    /// # Errors
    /// Every returned failure leaves the receiver unchanged.
    fn restore_owner_state(
        &mut self,
        state: &AnalyticsOwnerState,
        limits: AnalyticsOwnerStateLimits,
    ) -> Result<(), AnalyticsOwnerStateError> {
        let candidate = Self::from_owner_state(state, limits)?;
        *self = candidate;
        Ok(())
    }
}

pub(crate) trait Owner: Field {
    const KIND: AnalyticsOwnerKind;
    fn validate(&self, limits: AnalyticsOwnerStateLimits) -> Result<(), AnalyticsOwnerStateError>;
    fn prepare(
        &mut self,
        budget: &mut AnalyticsOwnerStateBudget,
    ) -> Result<(), AnalyticsOwnerStateError>;
}
pub(crate) fn capture<T: Owner>(
    value: &T,
    limits: AnalyticsOwnerStateLimits,
) -> Result<AnalyticsOwnerState, AnalyticsOwnerStateError> {
    value.validate(limits)?;
    let mut measure = Encoder {
        bytes: Vec::new(),
        size: HEADER,
        measuring: true,
        budget: AnalyticsOwnerStateBudget::new(limits),
    };
    value.encode(&mut measure)?;
    let body =
        u32::try_from(measure.size - HEADER).map_err(|_| AnalyticsOwnerStateError::Capacity)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(measure.size)
        .map_err(|_| AnalyticsOwnerStateError::AllocationFailed)?;
    let mut writer = Encoder {
        bytes,
        size: 0,
        measuring: false,
        budget: AnalyticsOwnerStateBudget::new(limits),
    };
    writer.put(MAGIC)?;
    ANALYTICS_OWNER_STATE_SCHEMA_VERSION.encode(&mut writer)?;
    (T::KIND as u16).encode(&mut writer)?;
    body.encode(&mut writer)?;
    value.encode(&mut writer)?;
    if writer.size != measure.size {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(AnalyticsOwnerState {
        kind: T::KIND,
        bytes: writer.bytes,
    })
}
pub(crate) fn reconstruct<T: Owner>(
    state: &AnalyticsOwnerState,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<T, AnalyticsOwnerStateError> {
    if state.kind != T::KIND {
        return Err(AnalyticsOwnerStateError::WrongOwner);
    }
    if state.bytes.len() > budget.limits.bytes {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    let mut reader = Decoder {
        bytes: &state.bytes[HEADER..],
        position: 0,
        budget: *budget,
    };
    let mut value = T::decode(&mut reader)?;
    if reader.position != reader.bytes.len() {
        return Err(AnalyticsOwnerStateError::InvalidFormat);
    }
    value.validate(budget.limits)?;
    value.prepare(&mut reader.budget)?;
    *budget = reader.budget;
    Ok(value)
}
pub(crate) fn legacy_capture<T: Owner>(value: &T) -> Result<Vec<u8>, String> {
    capture(value, AnalyticsOwnerStateLimits::default())
        .map(|state| state.bytes)
        .map_err(|error| error.to_string())
}
pub(crate) fn legacy_restore<T: Owner>(value: &mut T, bytes: &[u8]) -> Result<(), String> {
    let limits = AnalyticsOwnerStateLimits::default();
    let state =
        AnalyticsOwnerState::from_bytes(bytes, limits).map_err(|error| error.to_string())?;
    let candidate = reconstruct(&state, &mut AnalyticsOwnerStateBudget::new(limits))
        .map_err(|error| error.to_string())?;
    *value = candidate;
    Ok(())
}

pub(crate) fn window(
    capacity: usize,
    lengths: &[usize],
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    if capacity > limits.items || lengths.iter().any(|length| *length > capacity) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    Ok(())
}

pub(crate) fn reserve_window<T>(
    values: &mut Vec<T>,
    capacity: usize,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    if capacity > values.capacity() {
        // Charge a complete replacement allocation as well as the decoded rows,
        // covering the temporary peak when an allocator cannot grow in place.
        budget.claim_heap(
            capacity
                .checked_mul(std::mem::size_of::<T>())
                .ok_or(AnalyticsOwnerStateError::Capacity)?,
        )?;
        values
            .try_reserve_exact(capacity - values.len())
            .map_err(|_| AnalyticsOwnerStateError::AllocationFailed)?;
    }
    Ok(())
}
