//! Native-state invariants required for safe immediate candle/analytics queries.
use super::*;

pub(super) fn validate_native(
    state: &AnalyticsAccumulatorState,
) -> Result<(), AnalyticsStateError> {
    let invalid = AnalyticsStateError::InvalidState;
    let s = &state.snapshot;
    if s.buy_volume < 0 || s.sell_volume < 0 {
        return Err(invalid);
    }
    let volume = s.buy_volume.checked_add(s.sell_volume).ok_or(invalid)?;
    if s.delta != s.buy_volume.checked_sub(s.sell_volume).ok_or(invalid)?
        || (volume > 0 && s.delta.checked_mul(10_000).is_none())
    {
        return Err(invalid);
    }
    let profile_volume = state.profile.iter().try_fold(0i64, |total, &(_, size)| {
        if size < 0 {
            return Err(invalid);
        }
        total.checked_add(size).ok_or(invalid)
    })?;
    let recent_volume = state.recent.iter().try_fold(0i64, |total, tick| {
        if tick.size < 0 {
            return Err(invalid);
        }
        total.checked_add(tick.size).ok_or(invalid)
    })?;
    // Positive bounded volume also bounds every rolling subset's i128 turnover.
    if recent_volume > volume
        || volume > profile_volume
        || state.turnover < i128::from(i64::MIN) * i128::from(volume)
        || state.turnover > i128::from(i64::MAX) * i128::from(volume)
        || state.candle.trade_count != state.trade_count
        || state.recent.len() != state.trade_count.min(MAX_SESSION_TRADES as u64) as usize
    {
        return Err(invalid);
    }
    if state.trade_count == 0 {
        if volume != 0 || state.candle != SessionCandleSnapshot::default() {
            return Err(invalid);
        }
    } else {
        let candle = &state.candle;
        let last = state.recent.last().ok_or(invalid)?;
        if candle.low > candle.high
            || candle.open < candle.low
            || candle.open > candle.high
            || candle.close != last.price
            || s.last_price != last.price
            || candle.last_ts_exchange_ns != last.ts_exchange_ns
            || state
                .recent
                .iter()
                .any(|tick| tick.price < candle.low || tick.price > candle.high)
        {
            return Err(invalid);
        }
        if state.trade_count <= MAX_SESSION_TRADES as u64 {
            let first = state.recent.first().ok_or(invalid)?;
            if candle.open != first.price
                || candle.first_ts_exchange_ns != first.ts_exchange_ns
                || recent_volume != volume
            {
                return Err(invalid);
            }
        }
    }
    Ok(())
}
