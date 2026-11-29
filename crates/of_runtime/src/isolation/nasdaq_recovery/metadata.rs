//! Complete accepted payload admission and explicit metadata-owner replacement.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_runtime/src/isolation/nasdaq_recovery` beside `contracts`, `polling`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

impl<C: ItchTradeClassifier> NasdaqRecoveryDriver<C> {
    /// Adopts independently rebuilt metadata at the current accepted channel anchor.
    /// Use this after a snapshot omitted required directory/control history. The
    /// host authenticates its provenance; policy must match and generation must
    /// strictly increase. Every bound locate must be ready and name its configured
    /// source stock. Successful replacement revokes all prior consumer epochs.
    /// Native state and source connection are preserved.
    ///
    /// # Errors
    /// Rejects policy/generation/session/anchor/identity/freshness mismatch before
    /// replacing the old owner or changing admission.
    pub fn replace_metadata(
        &mut self,
        metadata: ItchMetadataState,
        now_ns: u64,
    ) -> Result<(), Error> {
        let batch = self.batch.ok_or(Error::Metadata)?;
        let generation = metadata.generation().ok_or(Error::Metadata)?;
        if metadata.policy() != self.metadata.policy()
            || self
                .metadata
                .generation()
                .is_some_and(|old| generation.id() <= old.id())
            || *generation.session() != batch.session
        {
            return Err(Error::Metadata);
        }
        for binding in &self.bindings {
            let snapshot = metadata.snapshot(binding.locate, now_ns);
            if snapshot.through_sequence() != Some(batch.through_sequence)
                || snapshot.readiness() != ItchMetadataReadiness::Ready
                || snapshot
                    .directory()
                    .is_none_or(|d| d.value().stock() != &binding.stock)
            {
                return Err(Error::Metadata);
            }
        }
        for binding in &mut self.bindings {
            let _ = binding.gate.revoke();
            binding.published = false;
            binding.attempted = false;
        }
        self.metadata = metadata;
        Ok(())
    }
}

impl<C: ItchTradeClassifier> NasdaqRecoveryDriver<C> {
    pub(super) fn admit_metadata(
        &mut self,
        batch: ItchNormalizedBatch,
        now: u64,
        gap: bool,
    ) -> bool {
        let mut changed = false;
        let result = (|| {
            let current = self.metadata.snapshot(self.bindings[0].locate, now);
            let anchor = current.through_sequence().or_else(|| {
                self.metadata
                    .generation()
                    .and_then(|g| g.first_sequence().checked_sub(1))
            });
            // Restart can skip source input accepted immediately before a
            // failed/cancelled driver handoff. Do not carry metadata across it.
            let restart_gap = self.reset_next
                && self.batch.is_some()
                && (anchor != Some(batch.snapshot_sequence)
                    || matches!(current.readiness(), ItchMetadataReadiness::Invalidated(_)));
            if gap || restart_gap || self.metadata.generation().is_none() {
                let id = self
                    .metadata
                    .generation()
                    .map_or(Some(1), |g| g.id().checked_add(1))
                    .ok_or(Error::Metadata)?;
                let first = batch
                    .snapshot_sequence
                    .checked_add(1)
                    .ok_or(Error::Metadata)?;
                let generation = ItchMetadataGeneration::new(
                    id,
                    batch.session,
                    first,
                    ItchMetadataOrigin::Recovery,
                )
                .map_err(|_| Error::Metadata)?;
                self.metadata
                    .begin_generation(generation, now)
                    .map_err(|_| Error::Metadata)?;
                changed = true;
            }
            let generation = self.metadata.generation().ok_or(Error::Metadata)?;
            let snapshot = self.metadata.snapshot(self.bindings[0].locate, now);
            let anchor = snapshot
                .through_sequence()
                .or_else(|| generation.first_sequence().checked_sub(1));
            if *generation.session() != batch.session || anchor != Some(batch.snapshot_sequence) {
                return Err(Error::Metadata);
            }
            for payload in self.adapter.accepted_payloads() {
                match self
                    .metadata
                    .admit_observed_payload(
                        payload.sequence(),
                        payload.received_ns(),
                        now,
                        payload.as_bytes(),
                    )
                    .map_err(|_| Error::Metadata)?
                {
                    ItchMetadataUpdate::Applied(_) => changed = true,
                    ItchMetadataUpdate::Invalidated(_) => return Err(Error::Metadata),
                    _ => {}
                }
            }
            Ok(())
        })();
        if result.is_err() {
            self.metadata.invalidate();
        }
        if changed || result.is_err() {
            for binding in &mut self.bindings {
                let _ = binding.gate.revoke();
                binding.published = false;
                binding.attempted = false;
            }
        }
        result.is_ok()
    }
}
