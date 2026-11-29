//! Optional accepted-stream evidence for coordinated native and metadata recovery.
//!
//! Key declarations and helpers are `ItchAcceptedPayload`, `ItchRecoveryImage`. The file is grouped
//! under `crates/of_adapters/src/venues/nasdaq/itch_bridge` beside `contracts`, `readiness`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_core::BookSnapshot;
use std::sync::Arc;

/// One complete supported ITCH application payload from an accepted source batch.
/// Fixed storage preserves original provider sequence, first receipt and lane;
/// no rejected batch or failed candidate can publish a successful prefix here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchAcceptedPayload {
    sequence: u64,
    received_ns: u64,
    retransmission: bool,
    bytes: [u8; 50],
    length: u8,
}
impl ItchAcceptedPayload {
    pub(super) fn new(
        wire: ServiceMessage,
        payload: &[u8],
    ) -> Result<Self, ItchNormalizationError> {
        if payload.len() > 50 {
            return Err(ItchNormalizationError::Capacity);
        }
        let mut bytes = [0; 50];
        bytes[..payload.len()].copy_from_slice(payload);
        Ok(Self {
            sequence: wire.sequence,
            received_ns: wire.received_ns,
            retransmission: wire.retransmission,
            bytes,
            length: payload.len() as u8,
        })
    }
    /// Returns the exact application-channel sequence assigned by the provider.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }
    /// Returns the first accepted transport receipt epoch sample for this payload.
    pub const fn received_ns(self) -> u64 {
        self.received_ns
    }
    /// Reports whether this payload arrived through the retransmission lane.
    pub const fn retransmission(self) -> bool {
        self.retransmission
    }
    /// Borrows the original complete supported application payload.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.length)]
    }
}

/// Immutable baseline/final quote images bound to one accepted adapter revision.
/// Quote-image exchange times are zero because per-level times are not available;
/// canonical event payloads retain actual message timestamps. An image proves no
/// metadata completeness, aggressor classification policy or trading permission.
#[derive(Debug, Clone)]
pub struct ItchRecoveryImage {
    context: Arc<()>,
    revision: u64,
    batch: ItchNormalizedBatch,
    baseline_events: usize,
    baseline: BookSnapshot,
    current: BookSnapshot,
}
impl ItchRecoveryImage {
    /// Returns the accepted batch's exact session, generation and history coverage.
    pub const fn batch(&self) -> ItchNormalizedBatch {
        self.batch
    }
    /// Returns complete subscribed quotes before post-snapshot message replay.
    pub fn baseline(&self) -> &BookSnapshot {
        &self.baseline
    }
    /// Returns complete subscribed quotes after the accepted message replay.
    pub fn current(&self) -> &BookSnapshot {
        &self.current
    }
    /// Returns the batch-wide canonical prefix emitted by baseline quote replacement.
    /// Skip this prefix when seeding the full baseline then replaying canonical
    /// events; the count includes all subscribed instruments, not only this image.
    pub const fn baseline_event_count(&self) -> usize {
        self.baseline_events
    }
}
impl<C> ItchMarketDataAdapter<C> {
    /// Returns the configured wire locate and padded stock of an active subscription.
    /// This binds metadata checks to the actual canonical mapping without
    /// fabricating an identity from the output symbol or directory alone.
    pub fn recovery_identity(&self, symbol: &SymbolId) -> Option<(u16, [u8; 8])> {
        self.normalizer.recovery_identity(symbol)
    }
    /// Enables bounded accepted payloads and separate baseline/final quote evidence.
    /// Must be called once, with 1..=65,536 application payloads per accepted batch.
    /// Allocates two fixed payload buffers and two extra quote buffers per active
    /// side; later subscriptions reserve their quote storage before activation.
    /// The next complete source publication establishes evidence. Idle reprojection
    /// can establish an already accepted book without inventing trades or payloads.
    /// Default adapters retain their previous output and allocation behavior.
    ///
    /// # Errors
    /// Rejects repeated/invalid configuration or reservation failure without changing
    /// published quotes, payloads, service books or source readiness.
    pub fn enable_recovery_evidence(
        &mut self,
        payload_capacity: usize,
    ) -> Result<(), ItchNormalizationError> {
        self.normalizer.enable_evidence(payload_capacity)
    }
    /// Borrows the last accepted payload batch, which remains diagnostic after errors.
    /// Revalidate a recovery image before using it as current source evidence.
    pub fn accepted_payloads(&self) -> &[ItchAcceptedPayload] {
        self.normalizer.payloads()
    }
    /// Returns the active immutable canonical symbol/depth subscription, if any.
    pub fn recovery_subscription(&self, symbol: &SymbolId) -> Option<SubscribeReq> {
        Some(SubscribeReq {
            symbol: symbol.clone(),
            depth_levels: self.normalizer.subscription_depth(symbol)?,
        })
    }
    /// Captures accepted baseline/final quotes only while service and projection agree.
    /// Allocation is bounded by the configured subscribed rank count.
    pub fn recovery_image(&self, symbol: &SymbolId) -> Option<ItchRecoveryImage> {
        let batch = self.last_batch()?;
        let revision = self.normalizer.publication_revision()?;
        if !self.accepted_boundary(batch) {
            return None;
        }
        let (baseline, current) = self.normalizer.evidence_books(symbol)?;
        Some(ItchRecoveryImage {
            context: Arc::clone(self.normalizer.evidence_context()?),
            revision,
            batch,
            baseline_events: self.normalizer.baseline_event_count(),
            baseline,
            current,
        })
    }
    /// Checks actual owner, accepted revision, active subscription and source boundary.
    /// New publications, subscription changes, cancellation and closed recovery
    /// invalidate images. Keep exclusive adapter ownership through downstream use.
    pub fn validates_recovery_image(&self, image: &ItchRecoveryImage) -> bool {
        self.normalizer
            .evidence_context()
            .is_some_and(|c| Arc::ptr_eq(c, &image.context))
            && self.normalizer.publication_revision() == Some(image.revision)
            && self.last_batch() == Some(image.batch)
            && self
                .normalizer
                .subscription_depth(&image.current.symbol)
                .is_some()
            && self.accepted_boundary(image.batch)
    }
    fn accepted_boundary(&self, batch: ItchNormalizedBatch) -> bool {
        self.last_error.is_none()
            && self.service_status().is_some_and(|s| {
                s.state == ItchServiceState::Live
                    && s.generation == batch.generation
                    && s.last_sequence == Some(batch.through_sequence)
            })
    }
}
