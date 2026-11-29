//! Frozen version-one field lists; live field changes require explicit schema review.
//!
//! Key declarations and helpers are `validate_pattern`, `validate_pattern_detector`,
//! `prepare_pattern_detector`. The file is grouped under `crates/of_core/src/analytics/owner_state`
//! beside `codec`, `configuration`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use super::*;
use crate::owner_state::owner_codec;

use crate::{AnalyticsOwnerStateBudget, AnalyticsOwnerStateError, AnalyticsOwnerStateLimits};
owner_codec!(PatternDetector, PatternDetector, {
    bid_level_sizes: HashMap<i64, i64> => state,
    ask_level_sizes: HashMap<i64, i64> => state,
    bid_level_timestamps: HashMap<i64, u64> => state,
    ask_level_timestamps: HashMap<i64, u64> => state,
    bid_prev_sizes: HashMap<i64, i64> => state,
    ask_prev_sizes: HashMap<i64, i64> => state,
    prior_price: i64 => state,
    prior_cvd: i64 => state,
    session_start_ns: u64 => state,
    session_delta: i64 => state,
    ib_trades: Vec<(i64, i64)> => state,
    push_highs: Vec<i64> => state,
    push_lows: Vec<i64> => state,
    push_deltas: Vec<i64> => state,
    push_volumes: Vec<i64> => state,
    level_volume: HashMap<i64, i64> => state,
    price_stall_count: u32 => state,
    prev_level_imbalance_side: i8 => state,
    stacked_count: u32 => state,
    level_first_seen: HashMap<(i8, i64), u64> => state,
    level_last_seen: HashMap<(i8, i64), u64> => state,
    level_max_size: HashMap<(i8, i64), i64> => state,
    large_bid_prices: Vec<(u64, i64, i64)> => state,
    large_ask_prices: Vec<(u64, i64, i64)> => state,
    recent_levels: Vec<(u64, i64, i64)> => state,
    last_significant_delta_ns: u64 => state,
    last_significant_delta_value: i64 => state,
    session_high: i64 => state,
    session_low: i64 => state,
    composite_level_volume: HashMap<i64, i64> => state,
}, validate_pattern_detector, prepare_pattern_detector);

fn validate_pattern(
    value: &PatternDetector,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    if value.bid_level_sizes.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.ask_level_sizes.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.bid_level_timestamps.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.ask_level_timestamps.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.bid_prev_sizes.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.ask_prev_sizes.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.level_volume.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.level_first_seen.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP * 2).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.level_last_seen.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP * 2).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.level_max_size.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP * 2).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.composite_level_volume.len() > (DEFAULT_PATTERN_PRICE_LEVEL_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.ib_trades.len() > (DEFAULT_PATTERN_HISTORY_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.push_highs.len() > (20).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.push_lows.len() > (20).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.push_deltas.len() > (20).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.push_volumes.len() > (20).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.large_bid_prices.len() > (DEFAULT_PATTERN_HISTORY_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.large_ask_prices.len() > (DEFAULT_PATTERN_HISTORY_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.recent_levels.len() > (DEFAULT_PATTERN_HISTORY_CAP).min(limits.items) {
        return Err(AnalyticsOwnerStateError::Capacity);
    }
    if value.push_highs.len() != value.push_lows.len()
        || value.push_highs.len() != value.push_deltas.len()
        || value.push_highs.len() != value.push_volumes.len()
        || ![-1, 0, 1].contains(&value.prev_level_imbalance_side)
        || value
            .level_first_seen
            .keys()
            .chain(value.level_last_seen.keys())
            .chain(value.level_max_size.keys())
            .any(|key| ![0, 1].contains(&key.0))
    {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn validate_pattern_detector(
    state: &PatternDetector,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    validate_pattern(state, limits)?;
    Ok(())
}

fn prepare_pattern_detector(
    state: &mut PatternDetector,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    let _ = (state, budget);
    Ok(())
}
