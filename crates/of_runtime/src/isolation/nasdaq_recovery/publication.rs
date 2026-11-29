//! Metadata barriers and independent permission, after exact native coverage.
//!
//! Key declarations and helpers are `refresh_publication`. The file is grouped under
//! `crates/of_runtime/src/isolation/nasdaq_recovery` beside `contracts`, `metadata`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;

#[allow(clippy::too_many_arguments)] // Fixed owner inputs; no mutable callback context.
pub(super) fn refresh_publication<C: ItchTradeClassifier, S: NativeCheckpointSignal>(
    adapter: &ItchMarketDataAdapter<C>,
    metadata: &ItchMetadataState,
    batch: Option<ItchNormalizedBatch>,
    runtime: &IsolatedRuntime<S>,
    authority: &ReadinessAuthority,
    binding: &mut Binding,
    now: u64,
    source_live: bool,
) -> Result<bool, Error> {
    if let Some(error) = binding.fault {
        return Err(error);
    }
    let Some(permission) = &binding.permissions else {
        return Ok(false);
    };
    let action = if permission.signals {
        ReadinessAction::Signal
    } else if permission.orders {
        ReadinessAction::Order
    } else {
        return Ok(false);
    };
    if binding.published {
        if let Err(error) = binding.gate.admit(action) {
            binding.published = false;
            binding.attempted = error != ReadinessError::NotReady;
            if binding.attempted {
                return Err(error.into());
            }
        }
    }
    if binding.published || binding.attempted || !source_live {
        return Ok(false);
    }
    let scope = runtime.scope(&binding.handle)?;
    if !runtime.parent_open(binding.handle.slot)
        || scope.state != IsolationState::Running
        || !scope.queue.is_empty()
    {
        return Ok(false);
    }
    binding.attempted = true;
    let batch = batch.ok_or(Error::Configuration)?;
    let image = adapter
        .recovery_image(&binding.symbol)
        .ok_or(Error::Configuration)?;
    let snapshot = metadata.snapshot(binding.locate, now);
    if image.batch() != batch
        || !adapter.validates_recovery_image(&image)
        || snapshot.through_sequence() != Some(batch.through_sequence)
        || snapshot
            .directory()
            .is_none_or(|d| d.value().stock() != &binding.stock)
    {
        return Err(Error::Metadata);
    }
    let barrier = metadata
        .ready_barrier(binding.locate, now)
        .map_err(|_| Error::Metadata)?;
    let revision = barrier.metadata_revision().ok_or(Error::Metadata)?;
    let deadline = snapshot
        .freshness_deadline_ns()
        .map_or(permission.deadline, |age| age.min(permission.deadline));
    let ticket = authority.begin_recovery(&binding.gate)?;
    let evidence = ReadinessEvidence::new(
        &binding.gate,
        &permission.profile,
        barrier.generation().id(),
        revision,
        deadline,
        batch.through_sequence,
        permission.signals,
        permission.orders,
    )?;
    let plan = authority.prepare(&ticket, evidence)?;
    metadata
        .validate_barrier(&barrier, now)
        .map_err(|_| Error::Metadata)?;
    if !adapter.validates_recovery_image(&image) {
        return Err(Error::Configuration);
    }
    authority.publish(plan)?;
    binding.published = true;
    binding.last_error = None;
    Ok(true)
}
