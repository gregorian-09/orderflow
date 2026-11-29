//! Explicit baseline reset with bounded available post-snapshot replay.
//!
//! Key declarations and helpers are `reset_scope`. The file is grouped under
//! `crates/of_runtime/src/isolation/nasdaq_recovery` beside `contracts`, `metadata`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::polling::event_symbol;
use super::*;

pub(super) fn reset_scope<C: ItchTradeClassifier, S: NativeCheckpointSignal>(
    adapter: &ItchMarketDataAdapter<C>,
    runtime: &mut IsolatedRuntime<S>,
    binding: &Binding,
    events: &[RawEvent],
) -> Result<IsolationSnapshotResetReport, Error> {
    let image = adapter
        .recovery_image(&binding.symbol)
        .ok_or(Error::Configuration)?;
    let ticket = runtime.pause_scope(&binding.handle)?;
    let mut records = Vec::new();
    let count = events
        .iter()
        .filter(|e| event_symbol(e) == &binding.symbol)
        .count();
    if count as u64 > runtime.scope(&binding.handle)?.limits.epoch_work {
        return Err(Error::Native(IsolationError::Capacity));
    }
    records
        .try_reserve_exact(count)
        .map_err(|_| Error::Configuration)?;
    for event in events.iter().filter(|e| event_symbol(e) == &binding.symbol) {
        // Paused offers still register all real input watermarks and invalidate
        // stale external plans. Replay independently validates numeric/shape limits.
        let _ = runtime.enqueue(&binding.handle, event, DataQualityFlags::NONE);
        let input = match event {
            RawEvent::Book(b) => NormalizedMarketDataRecordInput::book(b.clone()),
            RawEvent::Trade(t) => NormalizedMarketDataRecordInput::trade(t.clone()),
        };
        let mut payload = Vec::new();
        input
            .encode_into(&mut payload)
            .map_err(|_| Error::Configuration)?;
        records.push(MarketDataWalRecord::new(
            MarketDataWalSequence(records.len() as u64 + 1),
            input.record_kind(),
            input.sequence(),
            input.sequence(),
            input.ts_exchange_ns(),
            input.ts_recv_ns(),
            payload,
        ));
    }
    let boundary = IsolationSnapshotResetBoundary::new(
        MarketDataWalSequence(0),
        image.baseline().last_sequence,
    )?;
    let plan = runtime.prepare_scope_snapshot_reset(
        &ticket,
        image.baseline(),
        boundary,
        &records,
        MarketDataWalSequence(count as u64),
    )?;
    if !adapter.validates_recovery_image(&image) {
        return Err(Error::Configuration);
    }
    Ok(runtime.commit_scope_snapshot_reset(plan)?)
}
