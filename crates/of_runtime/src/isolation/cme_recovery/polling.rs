//! CME native snapshot resets and exact-scope readiness publication.
//!
//! Key declarations and helpers are `reset_scope`, `publish`. The file is grouped under
//! `crates/of_runtime/src/isolation/cme_recovery` beside `contracts`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
use of_core::BookSnapshot;
use of_persist::MarketDataWalSequence;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub(super) fn reset_scope<S: NativeCheckpointSignal>(
    runtime: &mut IsolatedRuntime<S>,
    binding: &Binding,
    ticket: &IsolationRecoveryTicket,
    image: &BookSnapshot,
) -> Result<IsolationSnapshotResetReport, CmeRuntimeRecoveryError> {
    if image.symbol != binding.symbol {
        return Err(CmeRuntimeRecoveryError::Configuration);
    }
    let trade_reset = runtime
        .scope_snapshot(&binding.handle)?
        .observed_trade_sequence;
    let boundary = IsolationSnapshotResetBoundary::new(MarketDataWalSequence(0), trade_reset)?;
    let plan = runtime.prepare_scope_snapshot_reset(
        ticket,
        image,
        boundary,
        &[],
        MarketDataWalSequence(0),
    )?;
    Ok(runtime.commit_scope_snapshot_reset(plan)?)
}

pub(super) fn publish<
    const CAPACITY: usize,
    const SYMBOL_CAPACITY: usize,
    S: NativeCheckpointSignal,
>(
    adapter: &CmeMdpRuntimeAdapter<CAPACITY, SYMBOL_CAPACITY>,
    authority: &ReadinessAuthority,
    runtime: &IsolatedRuntime<S>,
    binding: &Binding,
) -> Result<bool, CmeRuntimeRecoveryError> {
    let Some(metadata) = &binding.metadata else {
        return Ok(false);
    };
    if metadata.generation
        != adapter
            .recovery_generation()
            .ok_or(CmeRuntimeRecoveryError::Source)?
        || !adapter.is_ready()
    {
        return Err(CmeRuntimeRecoveryError::Source);
    }
    let scope = runtime.scope(&binding.handle)?;
    if !runtime.parent_open(binding.handle.slot)
        || scope.state != IsolationState::Running
        || !scope.queue.is_empty()
    {
        return Ok(false);
    }
    let native = runtime
        .book_snapshot(&binding.handle)?
        .ok_or(CmeRuntimeRecoveryError::Native(IsolationError::NotReady))?;
    let observed = runtime
        .scope_snapshot(&binding.handle)?
        .observed_book_sequence;
    if native.last_sequence < observed {
        return Err(CmeRuntimeRecoveryError::Native(
            IsolationError::UncoveredInput,
        ));
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let ticket = authority.begin_recovery(&binding.gate)?;
        let evidence = ReadinessEvidence::new(
            &binding.gate,
            &metadata.profile,
            metadata.generation,
            metadata.revision,
            metadata.deadline,
            native.last_sequence,
            metadata.signals,
            metadata.orders,
        )?;
        let publication = authority.prepare(&ticket, evidence)?;
        authority.publish(publication)?;
        Ok::<(), ReadinessError>(())
    }));
    match result {
        Ok(Ok(())) => Ok(true),
        Ok(Err(error)) => Err(error.into()),
        Err(_) => Err(CmeRuntimeRecoveryError::CallbackPanic),
    }
}
