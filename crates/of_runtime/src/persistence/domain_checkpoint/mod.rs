//! Complete native-domain checkpoints and isolated restore candidates.
//!
//! Key declarations and helpers are `codec`, `contracts`, `domain_wire`, `engine`, `fields`, plus
//! related private support code. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `codec`, `contracts`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use of_signals::{NativeCheckpointSignal, SignalCheckpoint};
use sha2::{Digest, Sha256};
mod codec;
mod contracts;
mod domain_wire;
mod engine;
mod fields;
pub(super) mod validation;
use codec::{Field, Reader, Writer};
pub use contracts::*;
use domain::DomainState;

const MAGIC: &[u8; 8] = b"OFRTST\0\0";
const HEADER: usize = 88;
const DIGEST: usize = 32;

/// Immutable integrity-checked native runtime frame.
/// SHA-256 detects corruption; it does not authenticate a host or profile owner.
#[derive(Clone)]
pub struct RuntimeStateCheckpoint {
    bytes: Vec<u8>,
}
impl std::fmt::Debug for RuntimeStateCheckpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeStateCheckpoint")
            .field("encoded_bytes", &self.bytes.len())
            .field("wal_sequence", &self.wal_sequence())
            .finish()
    }
}
impl RuntimeStateCheckpoint {
    /// Validates complete framing, version and SHA-256 before copying a bounded frame.
    /// Typed candidate preparation validates all nested state and configuration.
    ///
    /// # Errors
    /// Rejects unsupported/truncated/trailing/oversized frames, invalid integrity
    /// or reservation failure. Input is never changed.
    pub fn from_bytes(
        bytes: &[u8],
        limits: RuntimeCheckpointLimits,
    ) -> Result<Self, RuntimeRestoreError> {
        if bytes.len() > limits.bytes {
            return Err(RuntimeRestoreError::Capacity);
        }
        if bytes.len() < HEADER + DIGEST || &bytes[..8] != MAGIC {
            return Err(RuntimeRestoreError::InvalidState);
        }
        if u16::from_le_bytes([bytes[8], bytes[9]]) != RUNTIME_CHECKPOINT_SCHEMA_VERSION {
            return Err(RuntimeRestoreError::UnsupportedVersion);
        }
        if bytes[10..12] != [1, 0] {
            return Err(RuntimeRestoreError::InvalidState);
        }
        let length = u32::from_le_bytes(
            bytes[12..16]
                .try_into()
                .map_err(|_| RuntimeRestoreError::InvalidState)?,
        ) as usize;
        if length.checked_add(HEADER + DIGEST) != Some(bytes.len()) {
            return Err(RuntimeRestoreError::InvalidState);
        }
        let end = bytes.len() - DIGEST;
        if Sha256::digest(&bytes[..end]).as_slice() != &bytes[end..] {
            return Err(RuntimeRestoreError::Integrity);
        }
        let mut owned = Vec::new();
        owned
            .try_reserve_exact(bytes.len())
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        owned.extend_from_slice(bytes);
        Ok(Self { bytes: owned })
    }
    /// Borrows the complete immutable frame for durable storage.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Returns the exact normalized WAL sequence represented by the saved domain.
    pub fn wal_sequence(&self) -> MarketDataWalSequence {
        let mut bytes = [0; 8];
        bytes.copy_from_slice(&self.bytes[80..88]);
        MarketDataWalSequence(u64::from_le_bytes(bytes))
    }
    /// Returns the host-attested deployment/profile identity required at restoration.
    pub fn deployment_identity(&self) -> [u8; 32] {
        let mut identity = [0; 32];
        identity.copy_from_slice(&self.bytes[16..48]);
        identity
    }
}

pub(super) struct Control {
    pub(super) identity: [u8; 32],
    pub(super) limits: RuntimeCheckpointLimits,
    pub(super) revision: u64,
    pub(super) context: Arc<()>,
    pub(super) accounted_heap: usize,
    pub(super) data_valid: bool,
    pub(super) poisoned: bool,
    pub(super) candidate_panic: bool,
}

/// An independently reconstructed and replayed native domain, bound to one engine revision.
/// It contains no live adapter, persistence, readiness authority or admission stamps.
/// Dropping an uncommitted plan has no effect on its engine.
pub struct RuntimeRestorePlan<S: NativeCheckpointSignal> {
    domain: DomainState<S>,
    trade_seq: HashMap<SymbolId, u64>,
    book_seq: HashMap<SymbolId, u64>,
    external_enabled: bool,
    context: Arc<()>,
    revision: u64,
    fingerprint: [u8; 32],
    wal_sequence: MarketDataWalSequence,
    replayed_events: usize,
    validated_wal_records: usize,
    checkpoint_events: u64,
    accounted_heap: usize,
}
impl<S: NativeCheckpointSignal> std::fmt::Debug for RuntimeRestorePlan<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeRestorePlan")
            .field("wal_sequence", &self.wal_sequence)
            .field("replayed_events", &self.replayed_events)
            .finish_non_exhaustive()
    }
}
impl<S: NativeCheckpointSignal> RuntimeRestorePlan<S> {
    // The scoped source owner already verified protocol continuity. R13's legacy
    // disabled-sequence policy deliberately does not record caches; rebuild only
    // this scoped candidate's high-water marks from its fully validated replay,
    // then revalidate the complete encoded frame and aggregate allocation budget.
    pub(super) fn advance_validated_scope_sequences(
        &mut self,
        symbol: &SymbolId,
        records: &[MarketDataWalRecord],
        limits: RuntimeCheckpointLimits,
    ) -> Result<(), RuntimeRestoreError> {
        for record in records {
            let cache = match record.kind {
                of_persist::MarketDataWalRecordKind::BookUpdate => &mut self.book_seq,
                of_persist::MarketDataWalRecordKind::TradePrint => &mut self.trade_seq,
                _ => continue,
            };
            if !cache.contains_key(symbol) {
                cache
                    .try_reserve(1)
                    .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
            }
            let value = cache.entry(symbol.clone()).or_insert(0);
            *value = (*value).max(record.event_sequence);
        }
        self.accounted_heap = validation::validate_encoded_state(
            &self.domain,
            &self.trade_seq,
            &self.book_seq,
            self.external_enabled,
            limits,
        )?;
        Ok(())
    }
    pub(super) fn validate_isolated_shape(
        &self,
        symbol: &SymbolId,
        book: usize,
        profile: usize,
        heap: usize,
    ) -> bool {
        self.accounted_heap <= heap
            && self
                .domain
                .books
                .keys()
                .chain(self.domain.analytics.keys())
                .all(|key| key == symbol)
            && self
                .domain
                .books
                .values()
                .all(|state| state.bids.len() + state.asks.len() <= book)
            && self
                .domain
                .analytics
                .values()
                .all(|state| state.profile_level_count() <= profile)
    }
    pub(super) fn covers_isolated_sequences(
        &self,
        symbol: &SymbolId,
        observed_book: u64,
        observed_trade: u64,
    ) -> bool {
        self.book_seq.get(symbol).copied().unwrap_or(0) >= observed_book
            && self.trade_seq.get(symbol).copied().unwrap_or(0) >= observed_trade
    }
    /// Returns the final contiguous WAL sequence represented by this candidate.
    pub const fn wal_sequence(&self) -> MarketDataWalSequence {
        self.wal_sequence
    }
    /// Returns native book/trade events applied after the checkpoint.
    pub const fn replayed_events(&self) -> usize {
        self.replayed_events
    }
    /// Returns all validated WAL records, including storage-only segment seals.
    pub const fn validated_wal_records(&self) -> usize {
        self.validated_wal_records
    }
}

/// Successful domain publication after complete validation and isolated replay.
/// Consumer admission remains revoked until hosts publish fresh scoped evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuntimeRestoreReport {
    /// Last contiguous WAL sequence applied to the published domain.
    pub wal_sequence: MarketDataWalSequence,
    /// WAL events processed in the isolated candidate.
    pub replayed_events: usize,
    /// Validated WAL records, including storage-only segment seals.
    pub validated_wal_records: usize,
}

fn fingerprint<A: MarketDataAdapter, S: SignalModule>(
    engine: &Engine<A, S>,
    limits: RuntimeCheckpointLimits,
) -> Result<[u8; 32], RuntimeRestoreError> {
    Ok(configuration_digest(engine, limits)?.0)
}
fn configuration_digest<A: MarketDataAdapter, S: SignalModule>(
    engine: &Engine<A, S>,
    limits: RuntimeCheckpointLimits,
) -> Result<([u8; 32], usize), RuntimeRestoreError> {
    let mut out = Writer::hashing(limits);
    engine.cfg.write(&mut out)?;
    engine.domain.analytics_config.write(&mut out)?;
    #[cfg(feature = "tickbar")]
    engine.domain.tickbar_interval_ns.write(&mut out)?;
    #[cfg(not(feature = "tickbar"))]
    Option::<i64>::None.write(&mut out)?;
    engine.external.policy.stale_after_ms.write(&mut out)?;
    engine.external.policy.enforce_sequence.write(&mut out)?;
    out.blob(engine.ingress_policy.id().as_bytes())?;
    engine
        .max_events_per_poll
        .map(|v| v as u64)
        .write(&mut out)?;
    engine.circuit_breaker.failure_threshold.write(&mut out)?;
    engine.circuit_breaker.cooldown_ms.write(&mut out)?;
    out.finish_hash()
}

impl Control {
    #[cfg(feature = "tickbar")]
    pub(crate) fn accumulator_limits(
        &self,
    ) -> Result<of_core::AnalyticsStateLimits, RuntimeRestoreError> {
        of_core::AnalyticsStateLimits::new(self.limits.rows, self.limits.tickbar_ticks)
            .map_err(|_| RuntimeRestoreError::Capacity)
    }
}

fn native_restore_error(error: of_signals::SignalCheckpointRestoreError) -> RuntimeRestoreError {
    match error {
        of_signals::SignalCheckpointRestoreError::InvalidCheckpoint(_) => {
            RuntimeRestoreError::Configuration
        }
        _ => RuntimeRestoreError::InvalidState,
    }
}
