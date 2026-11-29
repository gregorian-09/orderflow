//! Whole-domain shape, replay growth and native query validation.
//!
//! Key declarations and helpers are `preflight_replay`, `validate_encoded_candidate`,
//! `validate_encoded_state`, `validate_candidate`, `validate_book_math`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `codec`, `contracts`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::engine::DetachedAdapter;
use super::*;

pub(super) fn preflight_replay<S: NativeCheckpointSignal>(
    candidate: &Engine<DetachedAdapter, S>,
    records: &[MarketDataWalRecord],
    limits: RuntimeCheckpointLimits,
) -> Result<(), RuntimeRestoreError> {
    // Budget worst-case new domain growth before executing any native update.
    // Retained vectors have fixed configured limits; per-event hash/profile/history
    // growth is conservatively charged even when a row will later be evicted.
    if !records.iter().any(|record| {
        matches!(
            record.kind,
            of_persist::MarketDataWalRecordKind::BookUpdate
                | of_persist::MarketDataWalRecordKind::TradePrint
        )
    }) {
        return Ok(());
    }
    let c = &candidate.domain.analytics_config;
    let windows = [
        c.vpin_max_buckets,
        c.kyle_lambda_max_len,
        c.cvd_max_len,
        c.vol_estimator_max_len,
        c.noise_max_len,
        c.hasbrouck_max_len,
        c.almgren_chriss_max_len,
        c.acd_max_len,
        c.vol_signature_max_len,
        c.agent_max_len,
        c.institutional_max_len,
        c.resiliency_max_len,
        c.spread_decomp_max_len,
        c.regime_max_len,
        c.event_tracker_max_len,
        c.spread_tracker_max_len,
        c.default_max_len,
    ];
    let base_per_symbol = windows
        .into_iter()
        .try_fold(0usize, |sum, n| sum.checked_add(n as usize))
        .and_then(|n| n.checked_mul(256))
        .and_then(|n| n.checked_add(32_768))
        .ok_or(RuntimeRestoreError::Capacity)?;
    #[cfg(feature = "tickbar")]
    let per_symbol = if candidate.domain.tickbar_interval_ns.is_some() {
        base_per_symbol
            .checked_add(
                limits
                    .tickbar_ticks
                    .checked_mul(24)
                    .ok_or(RuntimeRestoreError::Capacity)?,
            )
            .ok_or(RuntimeRestoreError::Capacity)?
    } else {
        base_per_symbol
    };
    #[cfg(not(feature = "tickbar"))]
    let per_symbol = base_per_symbol;
    let existing = candidate
        .checkpoint_control
        .as_ref()
        .ok_or(RuntimeRestoreError::NotConfigured)?
        .accounted_heap;
    let slots = candidate
        .domain
        .books
        .len()
        .checked_add(candidate.domain.analytics.len())
        .and_then(|n| n.checked_add(records.len()))
        .ok_or(RuntimeRestoreError::Capacity)?
        .min(limits.symbols + 1);
    let scratch = slots
        .checked_mul(1024)
        .and_then(|n| n.checked_add(1024))
        .ok_or(RuntimeRestoreError::Capacity)?;
    if existing
        .checked_add(scratch)
        .is_none_or(|n| n > limits.heap)
    {
        return Err(RuntimeRestoreError::Capacity);
    }
    let mut symbols = HashSet::new();
    symbols
        .try_reserve(slots)
        .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
    for symbol in candidate
        .domain
        .books
        .keys()
        .chain(candidate.domain.analytics.keys())
    {
        symbols.insert(symbol.clone());
    }
    for record in records {
        if record.kind == of_persist::MarketDataWalRecordKind::SegmentSeal {
            continue;
        }
        let event = of_persist::decode_normalized_market_data_record_bounded(record, 256)
            .map_err(|_| RuntimeRestoreError::Replay)?;
        let symbol = match event {
            NormalizedMarketDataRecordInput::Book { event, .. } => event.symbol,
            NormalizedMarketDataRecordInput::Trade { event, .. } => event.symbol,
            _ => return Err(RuntimeRestoreError::Replay),
        };
        if symbol.venue.is_empty() || symbol.symbol.is_empty() {
            return Err(RuntimeRestoreError::Identity);
        }
        symbols.insert(symbol);
        if symbols.len() > limits.symbols {
            return Err(RuntimeRestoreError::Capacity);
        }
    }
    let growth = per_symbol
        .checked_mul(symbols.len())
        .and_then(|n| n.checked_add(records.len().checked_mul(512)?))
        .ok_or(RuntimeRestoreError::Capacity)?;
    if existing
        .checked_add(growth)
        .and_then(|n| n.checked_add(scratch))
        .is_none_or(|total| total > limits.heap)
    {
        return Err(RuntimeRestoreError::Capacity);
    }
    Ok(())
}
pub(super) fn validate_encoded_candidate<S: NativeCheckpointSignal>(
    candidate: &Engine<DetachedAdapter, S>,
    limits: RuntimeCheckpointLimits,
) -> Result<usize, RuntimeRestoreError> {
    validate_encoded_state(
        &candidate.domain,
        &candidate.external.trade_seq,
        &candidate.external.book_seq,
        candidate.external.enabled,
        limits,
    )
}

pub(super) fn validate_encoded_state<S: NativeCheckpointSignal>(
    domain: &DomainState<S>,
    trade_seq: &HashMap<SymbolId, u64>,
    book_seq: &HashMap<SymbolId, u64>,
    external_enabled: bool,
    limits: RuntimeCheckpointLimits,
) -> Result<usize, RuntimeRestoreError> {
    let mut out = Writer::new(limits);
    // The final publishable frame includes its fixed header and integrity trailer.
    // Charge both here so a replay cannot fit the body budget but exceed capture.
    out.put(&[0; HEADER])?;
    domain_wire::write(domain, &mut out)?;
    trade_seq.write(&mut out)?;
    book_seq.write(&mut out)?;
    external_enabled.write(&mut out)?;
    out.put(&[0; DIGEST])?;
    let mut input = Reader::new(
        &out.bytes[HEADER..out.bytes.len() - DIGEST],
        limits,
        domain.signal_module.native_descriptor().id,
    )?;
    let _domain = domain_wire::read(&domain.signal_module, &mut input)?;
    let _: HashMap<SymbolId, u64> = Field::read(&mut input)?;
    let _: HashMap<SymbolId, u64> = Field::read(&mut input)?;
    let _: bool = Field::read(&mut input)?;
    if input.at != input.bytes.len() {
        return Err(RuntimeRestoreError::InvalidState);
    }
    Ok(input.budget.used_heap_bytes())
}
pub(super) fn validate_candidate<S: NativeCheckpointSignal>(
    candidate: &Engine<DetachedAdapter, S>,
) -> Result<(), RuntimeRestoreError> {
    let limits = candidate
        .checkpoint_control
        .as_ref()
        .ok_or(RuntimeRestoreError::NotConfigured)?
        .limits;
    let slots = candidate
        .domain
        .books
        .len()
        .checked_add(candidate.domain.analytics.len())
        .ok_or(RuntimeRestoreError::Capacity)?
        .min(limits.symbols + 1);
    let scratch = slots
        .checked_mul(32)
        .and_then(|n| n.checked_add(if slots == 0 { 0 } else { 64 }))
        .ok_or(RuntimeRestoreError::Capacity)?;
    let existing = candidate
        .checkpoint_control
        .as_ref()
        .ok_or(RuntimeRestoreError::NotConfigured)?
        .accounted_heap;
    if existing
        .checked_add(scratch)
        .is_none_or(|n| n > limits.heap)
    {
        return Err(RuntimeRestoreError::Capacity);
    }
    let mut symbols = HashSet::new();
    symbols
        .try_reserve(slots)
        .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
    for symbol in candidate
        .domain
        .books
        .keys()
        .chain(candidate.domain.analytics.keys())
    {
        symbols.insert(symbol);
        if symbols.len() > limits.symbols {
            return Err(RuntimeRestoreError::Capacity);
        }
    }
    macro_rules! check_keys {
        ($($field:ident),+) => {$(
            for symbol in candidate.domain.$field.keys() {
                if !symbols.contains(symbol) {
                    return Err(RuntimeRestoreError::InvalidState);
                }
            }
        )+};
    }
    check_keys!(
        latest_signals,
        latest_signal_explanations,
        pattern_observation_times,
        spread_trackers,
        event_trackers,
        resiliency_trackers,
        classifiers,
        vpin_trackers,
        kyle_lambda_trackers,
        amihud_trackers,
        cvd_enhancements,
        pattern_detectors,
        volatility_estimators,
        noise_trackers,
        hasbrouck_vars,
        almgren_chriss,
        spread_decomps,
        acd_models,
        prev_trade_ts,
        regime_detectors,
        kinetic_trackers,
        dark_pool_trackers,
        options_trackers,
        futures_trackers,
        vol_signature_trackers,
        agent_type_detectors,
        dark_lit_correlators,
        institutional_flow,
        oi_analyzers
    );
    for symbol in candidate.domain.pattern_detectors.keys() {
        if !candidate
            .domain
            .pattern_observation_times
            .contains_key(symbol)
        {
            return Err(RuntimeRestoreError::InvalidState);
        }
    }
    for symbol in candidate.domain.latest_signals.keys() {
        if !candidate.domain.analytics.contains_key(symbol) {
            return Err(RuntimeRestoreError::InvalidState);
        }
    }
    for symbol in candidate.domain.latest_signal_explanations.keys() {
        if !candidate.domain.latest_signals.contains_key(symbol) {
            return Err(RuntimeRestoreError::InvalidState);
        }
    }
    for symbol in candidate
        .external
        .trade_seq
        .keys()
        .chain(candidate.external.book_seq.keys())
    {
        if !symbols.contains(symbol) {
            return Err(RuntimeRestoreError::InvalidState);
        }
    }
    for event in &candidate.domain.last_events {
        let symbol = match event {
            RawEvent::Book(b) => &b.symbol,
            RawEvent::Trade(t) => &t.symbol,
        };
        if !symbols.contains(symbol) {
            return Err(RuntimeRestoreError::InvalidState);
        }
    }
    for symbol in symbols {
        let _ = candidate.book_analytics_snapshot(symbol);
        let _ = candidate.mid_price(symbol);
        let _ = candidate.weighted_average_price(symbol, 1);
        let _ = candidate.weighted_average_price(symbol, -1);
        let _ = candidate.depth_slope(symbol, 10);
        let _ = candidate.derived_analytics_snapshot(symbol);
        let _ = candidate.interval_candle_snapshot(symbol, 1_000_000_000);
        let _ = candidate.effective_spread_bps(symbol);
        let _ = candidate.half_spread_cost_bps(symbol, 10);
        let _ = candidate.realised_spread_bps(symbol, 10);
        let _ = candidate.book_event_analytics(symbol, 1_000_000_000);
        let _ = candidate.resiliency_snapshot(symbol);
        let _ = candidate.vpin_snapshot(symbol);
        let _ = candidate.kyle_lambda_snapshot(symbol);
        let _ = candidate.amihud_snapshot(symbol);
        let _ = candidate.cvd_enhancement_snapshot(symbol);
        let _ = candidate.pattern_snapshot(symbol);
        let _ = candidate.volatility_snapshot(symbol);
        let _ = candidate.noise_snapshot(symbol);
        let _ = candidate.hasbrouck_snapshot(symbol);
        let _ = candidate.almgren_chriss_snapshot(symbol);
        let _ = candidate.spread_decomp_snapshot(symbol);
        let _ = candidate.acd_snapshot(symbol);
        let _ = candidate.regime_snapshot(symbol);
        let _ = candidate.kinetic_energy_snapshot(symbol);
        let _ = candidate.dark_pool_snapshot(symbol);
        let _ = candidate.options_flow_snapshot(symbol);
        let _ = candidate.futures_snapshot(symbol);
        let _ = candidate.vol_signature_snapshot(symbol);
        let _ = candidate.agent_type_snapshot(symbol);
        let _ = candidate.dark_lit_correlation_snapshot(symbol);
        let _ = candidate.institutional_flow_snapshot(symbol);
        let _ = candidate.oi_analysis_snapshot(symbol);
    }
    Ok(())
}

/// Validates native book totals and top-of-book arithmetic without allocating a snapshot.
pub(crate) fn validate_book_math(
    book: &BookState,
    update: Option<&BookUpdate>,
) -> Result<(), RuntimeRestoreError> {
    let mut totals = [0i64; 2];
    let mut tops = [None; 2];
    for (index, side) in [&book.bids, &book.asks].into_iter().enumerate() {
        let mut add = |level: u16, price: i64, size: i64| -> Result<(), RuntimeRestoreError> {
            if size < 0 {
                return Err(RuntimeRestoreError::InvalidState);
            }
            totals[index] = totals[index]
                .checked_add(size)
                .ok_or(RuntimeRestoreError::InvalidState)?;
            if tops[index].is_none_or(|(old, _, _)| level < old) {
                tops[index] = Some((level, price, size));
            }
            Ok(())
        };
        let change = update.filter(|event| {
            matches!(
                (index, event.side),
                (0, of_core::Side::Bid) | (1, of_core::Side::Ask)
            )
        });
        for (key, level) in side {
            if change.is_some_and(|event| event.level == *key) {
                continue;
            }
            add(level.level, level.price, level.size)?;
        }
        if let Some(event) = change {
            if event.action == of_core::BookAction::Upsert {
                add(event.level, event.price, event.size)?;
            }
        }
    }
    totals[0]
        .checked_add(totals[1])
        .ok_or(RuntimeRestoreError::InvalidState)?;
    if let [Some((_, bid, bid_size)), Some((_, ask, ask_size))] = tops {
        bid.checked_add(ask)
            .ok_or(RuntimeRestoreError::InvalidState)?;
        if bid > 0 && ask > 0 && bid_size > 0 && ask_size > 0 {
            bid.saturating_mul(ask_size)
                .checked_add(ask.saturating_mul(bid_size))
                .ok_or(RuntimeRestoreError::InvalidState)?;
        }
    }
    Ok(())
}
