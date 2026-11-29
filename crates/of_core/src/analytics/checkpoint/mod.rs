//! Native accumulator checkpoint capture and reconstruction.
//!
//! Key declarations and helpers are `contracts`, `validation`, `wire`, `copy_rows`. The file is
//! grouped under `crates/of_core/src/analytics/checkpoint` beside `contracts`, `validation`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

mod contracts;
mod validation;
mod wire;
use super::*;
#[cfg(feature = "tickbar")]
pub(super) use contracts::TickbarRetention;
use contracts::TickbarState;
pub use contracts::{
    AnalyticsAccumulatorState, AnalyticsStateError, AnalyticsStateLimits,
    ANALYTICS_STATE_SCHEMA_VERSION,
};

fn copy_rows<T: Copy>(rows: &[T]) -> Result<Vec<T>, AnalyticsStateError> {
    let mut copied = Vec::new();
    copied
        .try_reserve_exact(rows.len())
        .map_err(|_| AnalyticsStateError::AllocationFailed)?;
    copied.extend_from_slice(rows);
    Ok(copied)
}

impl AnalyticsAccumulator {
    /// Captures all native accumulator state without draining bars or changing queries.
    /// Active tickbar history requires opt-in retention before its first accepted tick.
    /// Serialized state has its own version and does not authorize runtime readiness.
    ///
    /// # Errors
    /// Rejects profile/tick bounds, missing/lost tickbar retention or reservation
    /// failures or invalid native/query/tickbar arithmetic without changing the accumulator or
    /// its pending bar output.
    pub fn capture_state(
        &self,
        limits: AnalyticsStateLimits,
    ) -> Result<AnalyticsAccumulatorState, AnalyticsStateError> {
        if self.volume_profile.len() > limits.profile_levels {
            return Err(AnalyticsStateError::Capacity);
        }
        let mut profile = Vec::new();
        profile
            .try_reserve_exact(self.volume_profile.len())
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        profile.extend(
            self.volume_profile
                .iter()
                .map(|(&price, &volume)| (price, volume)),
        );
        profile.sort_unstable_by_key(|row| row.0);
        #[cfg(feature = "tickbar")]
        let tickbar = if self.tick_aggregator.is_some() {
            let ticks = match &self.tickbar_retention {
                Some(retained) if !retained.valid => {
                    return Err(AnalyticsStateError::TickbarRetentionLost)
                }
                Some(retained) => {
                    if retained.ticks.len() > limits.tickbar_ticks {
                        return Err(AnalyticsStateError::Capacity);
                    }
                    copy_rows(&retained.ticks)?
                }
                None if self.tickbar_has_ticks => {
                    return Err(AnalyticsStateError::TickbarRetentionRequired)
                }
                None => Vec::new(),
            };
            let state = TickbarState {
                interval_ns: self.tick_interval_ns,
                ticks,
            };
            wire::validate_tickbar(&state)?;
            Some(state)
        } else {
            None
        };
        #[cfg(not(feature = "tickbar"))]
        let tickbar = None;
        let state = AnalyticsAccumulatorState {
            snapshot: self.snapshot.clone(),
            profile,
            trade_count: self.session_trade_count,
            turnover: self.session_turnover,
            candle: self.session_candle.clone(),
            recent: copy_rows(&self.session_trades)?,
            tickbar,
        };
        validation::validate_native(&state)?;
        Ok(state)
    }

    /// Constructs an independent accumulator from previously validated native state.
    /// Future trades and rolling/profile/candle queries continue from the saved state.
    ///
    /// # Errors
    /// Rejects storage bounds, unavailable tickbar support, invalid native/tickbar input
    /// or reservation failures. No existing accumulator is modified on failure.
    pub fn from_state(
        state: &AnalyticsAccumulatorState,
        limits: AnalyticsStateLimits,
    ) -> Result<Self, AnalyticsStateError> {
        validation::validate_native(state)?;
        if state.profile.len() > limits.profile_levels || state.recent.len() > MAX_SESSION_TRADES {
            return Err(AnalyticsStateError::Capacity);
        }
        let mut restored = Self::default();
        restored
            .volume_profile
            .try_reserve(state.profile.len())
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        for &(price, volume) in &state.profile {
            restored.volume_profile.insert(price, volume);
        }
        restored.snapshot = state.snapshot.clone();
        restored.session_trade_count = state.trade_count;
        restored.session_turnover = state.turnover;
        restored.session_candle = state.candle.clone();
        restored.session_trades = copy_rows(&state.recent)?;
        if let Some(tickbar) = &state.tickbar {
            wire::validate_tickbar(tickbar)?;
            if tickbar.ticks.len() > limits.tickbar_ticks {
                return Err(AnalyticsStateError::Capacity);
            }
            #[cfg(not(feature = "tickbar"))]
            return Err(AnalyticsStateError::TickbarFeatureDisabled);
            #[cfg(feature = "tickbar")]
            {
                let first = tickbar
                    .ticks
                    .first()
                    .map_or(0, |tick| tick.ts_exchange_ns as i64);
                let mut agg = wire::tickbar_for_replay(tickbar.interval_ns, first)?;
                for tick in &tickbar.ticks {
                    agg.push_tick(tickbar::Tick::from_trade(
                        tick.ts_exchange_ns as i64,
                        tick.price as f64,
                        tick.size as f64,
                    ))
                    .map_err(|_| AnalyticsStateError::InvalidState)?;
                }
                restored.tick_aggregator = Some(agg);
                restored.tick_interval_ns = tickbar.interval_ns;
                restored.tickbar_has_ticks = !tickbar.ticks.is_empty();
                let mut ticks = Vec::new();
                ticks
                    .try_reserve_exact(limits.tickbar_ticks)
                    .map_err(|_| AnalyticsStateError::AllocationFailed)?;
                ticks.extend_from_slice(&tickbar.ticks);
                restored.tickbar_retention = Some(TickbarRetention::new(
                    ticks,
                    limits.tickbar_ticks,
                    tickbar.interval_ns,
                )?);
            }
        }
        Ok(restored)
    }

    /// Enables bounded tickbar input retention before an aggregator accepts ticks.
    /// Legacy `on_trade` continues after retention loss, but capture then fails.
    /// Use `try_on_trade_checkpointed` to reject retention overflow before mutation.
    /// Default accumulation allocates no checkpoint journal.
    ///
    /// # Errors
    /// Rejects inactive aggregation, already configured retention, late enablement
    /// or reservation failure without changing state.
    #[cfg(feature = "tickbar")]
    pub fn enable_tickbar_state_retention(
        &mut self,
        limits: AnalyticsStateLimits,
    ) -> Result<(), AnalyticsStateError> {
        if self.tick_aggregator.is_none() {
            return Err(AnalyticsStateError::InvalidState);
        }
        if self.tickbar_has_ticks || self.tickbar_retention.is_some() {
            return Err(AnalyticsStateError::TickbarRetentionRequired);
        }
        let mut ticks = Vec::new();
        ticks
            .try_reserve_exact(limits.tickbar_ticks)
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        self.tickbar_retention = Some(TickbarRetention::new(
            ticks,
            limits.tickbar_ticks,
            self.tick_interval_ns,
        )?);
        Ok(())
    }

    /// Applies a trade only if opt-in tickbar retention can retain another accepted tick.
    /// Native accumulation and ignored out-of-order tickbar behavior otherwise
    /// match `on_trade`. Limits constrain retained ticks, not completed bar count.
    ///
    /// # Errors
    /// Returns retention, invalid-time, capacity or allocation failure before any
    /// accumulator mutation. Replay work bounds also apply to guarded ingestion.
    /// Native mutation/query arithmetic and upstream tickbar volume/numerator
    /// overflow are rejected before mutation. Reservations may grow private
    /// capacity. Legacy `on_trade` retains its existing behavior.
    pub fn try_on_trade_checkpointed(
        &mut self,
        trade: &TradePrint,
    ) -> Result<(), AnalyticsStateError> {
        validation::validate_trade(self, trade)?;
        self.session_trades
            .try_reserve_exact(1)
            .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        if !self.volume_profile.contains_key(&trade.price) {
            self.volume_profile
                .try_reserve(1)
                .map_err(|_| AnalyticsStateError::AllocationFailed)?;
        }
        #[cfg(feature = "tickbar")]
        if self.tick_aggregator.is_some() {
            let retained = self
                .tickbar_retention
                .as_mut()
                .ok_or(AnalyticsStateError::TickbarRetentionRequired)?;
            if !retained.valid {
                return Err(AnalyticsStateError::TickbarRetentionLost);
            }
            if retained
                .ticks
                .last()
                .is_some_and(|last| (trade.ts_exchange_ns as i64) < (last.ts_exchange_ns as i64))
            {
                self.on_trade(trade);
                return Ok(());
            }
            retained.validate_next(
                RecentTradeSample {
                    price: trade.price,
                    size: trade.size,
                    ts_exchange_ns: trade.ts_exchange_ns,
                },
                self.tick_interval_ns,
            )?;
            if retained.ticks.len() == retained.limit {
                return Err(AnalyticsStateError::Capacity);
            }
            retained
                .ticks
                .try_reserve_exact(1)
                .map_err(|_| AnalyticsStateError::AllocationFailed)?;
            let first = retained
                .ticks
                .first()
                .map_or(trade.ts_exchange_ns as i64, |tick| {
                    tick.ts_exchange_ns as i64
                });
            let origin = wire::replay_origin(first, self.tick_interval_ns)?;
            wire::validate_tick_time(trade.ts_exchange_ns as i64, self.tick_interval_ns, origin)?;
            if !self.tickbar_has_ticks {
                self.tick_aggregator =
                    Some(wire::tickbar_for_replay(self.tick_interval_ns, first)?);
            }
        }
        self.on_trade(trade);
        Ok(())
    }
}
