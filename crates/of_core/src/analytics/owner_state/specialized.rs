//! Frozen version-one field lists; live field changes require explicit schema review.
//!
//! Key declarations and helpers are `validate_institutional`, `validate_kinetic_energy_tracker`,
//! `prepare_kinetic_energy_tracker`, `validate_dark_pool_tracker`, `prepare_dark_pool_tracker`,
//! plus related private support code. The file is grouped under
//! `crates/of_core/src/analytics/owner_state` beside `codec`, `configuration`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::owner_state::field_codec;
use crate::owner_state::{owner_codec, reserve_window, window};
use crate::{AnalyticsOwnerStateBudget, AnalyticsOwnerStateError, AnalyticsOwnerStateLimits};
field_codec!(OptionsTradeSample {
    is_call: bool,
    volume: f64,
    is_sweep: bool,
});

owner_codec!(KineticEnergyTracker, KineticEnergyTracker, {
    prev_energies: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_kinetic_energy_tracker, prepare_kinetic_energy_tracker);

owner_codec!(DarkPoolTracker, DarkPoolTracker, {
    dark_volumes: Vec<f64> => state,
    lit_volumes: Vec<f64> => state,
    max_days: usize => configuration,
}, validate_dark_pool_tracker, prepare_dark_pool_tracker);

owner_codec!(OptionsFlowTracker, OptionsFlowTracker, {
    trades: Vec<OptionsTradeSample> => state,
    max_len: usize => configuration,
}, validate_options_flow_tracker, prepare_options_flow_tracker);

owner_codec!(FuturesTracker, FuturesTracker, {
    front_prices: Vec<f64> => state,
    deferred_prices: Vec<f64> => state,
    settle_volumes: Vec<f64> => state,
    daily_avg_volumes: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_futures_tracker, prepare_futures_tracker);

owner_codec!(VolatilitySignature, VolatilitySignature, {
    returns: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_volatility_signature, prepare_volatility_signature);

owner_codec!(AgentTypeDetector, AgentTypeDetector, {
    trade_sizes_f: Vec<f64> => state,
    cancel_rates: Vec<f64> => state,
    arrivals: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_agent_type_detector, prepare_agent_type_detector);

owner_codec!(DarkLitCorrelator, DarkLitCorrelator, {
    dark_imbalances: Vec<f64> => state,
    lit_imbalances: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_dark_lit_correlator, prepare_dark_lit_correlator);

owner_codec!(InstitutionalFlowTracker, InstitutionalFlowTracker, {
    large_trades: Vec<(i64, i64)> => state,
    total_volume: i64 => state,
    max_len: usize => configuration,
}, validate_institutional_flow_tracker, prepare_institutional_flow_tracker);

owner_codec!(OIAnalyzer, OIAnalyzer, {
    oi_values: Vec<f64> => state,
    price_values: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_oi_analyzer, prepare_oi_analyzer);

fn validate_institutional(
    value: &InstitutionalFlowTracker,
) -> Result<(), AnalyticsOwnerStateError> {
    let total = value
        .large_trades
        .iter()
        .try_fold(0i64, |sum, &(size, side)| {
            if size < 0 || ![-1, 1].contains(&side) {
                return Err(AnalyticsOwnerStateError::InvalidState);
            }
            sum.checked_add(size)
                .ok_or(AnalyticsOwnerStateError::InvalidState)
        })?;
    if total != value.total_volume {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn validate_kinetic_energy_tracker(
    state: &KineticEnergyTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_len, &[state.prev_energies.len()], limits)?;
    Ok(())
}

fn prepare_kinetic_energy_tracker(
    state: &mut KineticEnergyTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.prev_energies, state.max_len, budget)?;
    Ok(())
}

fn validate_dark_pool_tracker(
    state: &DarkPoolTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_days,
        &[state.dark_volumes.len(), state.lit_volumes.len()],
        limits,
    )?;
    if state.lit_volumes.len() != state.dark_volumes.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_dark_pool_tracker(
    state: &mut DarkPoolTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.dark_volumes, state.max_days, budget)?;
    reserve_window(&mut state.lit_volumes, state.max_days, budget)?;
    Ok(())
}

fn validate_options_flow_tracker(
    state: &OptionsFlowTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_len, &[state.trades.len()], limits)?;
    Ok(())
}

fn prepare_options_flow_tracker(
    state: &mut OptionsFlowTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.trades, state.max_len, budget)?;
    Ok(())
}

fn validate_futures_tracker(
    state: &FuturesTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[
            state.front_prices.len(),
            state.deferred_prices.len(),
            state.settle_volumes.len(),
            state.daily_avg_volumes.len(),
        ],
        limits,
    )?;
    if state.deferred_prices.len() != state.front_prices.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    if state.daily_avg_volumes.len() != state.settle_volumes.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_futures_tracker(
    state: &mut FuturesTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.front_prices, state.max_len, budget)?;
    reserve_window(&mut state.deferred_prices, state.max_len, budget)?;
    reserve_window(&mut state.settle_volumes, state.max_len, budget)?;
    reserve_window(&mut state.daily_avg_volumes, state.max_len, budget)?;
    Ok(())
}

fn validate_volatility_signature(
    state: &VolatilitySignature,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_len, &[state.returns.len()], limits)?;
    Ok(())
}

fn prepare_volatility_signature(
    state: &mut VolatilitySignature,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.returns, state.max_len, budget)?;
    Ok(())
}

fn validate_agent_type_detector(
    state: &AgentTypeDetector,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[
            state.trade_sizes_f.len(),
            state.cancel_rates.len(),
            state.arrivals.len(),
        ],
        limits,
    )?;
    if state.cancel_rates.len() != state.trade_sizes_f.len()
        || state.arrivals.len() != state.trade_sizes_f.len()
    {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_agent_type_detector(
    state: &mut AgentTypeDetector,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.trade_sizes_f, state.max_len, budget)?;
    reserve_window(&mut state.cancel_rates, state.max_len, budget)?;
    reserve_window(&mut state.arrivals, state.max_len, budget)?;
    Ok(())
}

fn validate_dark_lit_correlator(
    state: &DarkLitCorrelator,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[state.dark_imbalances.len(), state.lit_imbalances.len()],
        limits,
    )?;
    if state.lit_imbalances.len() != state.dark_imbalances.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_dark_lit_correlator(
    state: &mut DarkLitCorrelator,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.dark_imbalances, state.max_len, budget)?;
    reserve_window(&mut state.lit_imbalances, state.max_len, budget)?;
    Ok(())
}

fn validate_institutional_flow_tracker(
    state: &InstitutionalFlowTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_len, &[state.large_trades.len()], limits)?;
    validate_institutional(state)?;
    Ok(())
}

fn prepare_institutional_flow_tracker(
    state: &mut InstitutionalFlowTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.large_trades, state.max_len, budget)?;
    Ok(())
}

fn validate_oi_analyzer(
    state: &OIAnalyzer,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[state.oi_values.len(), state.price_values.len()],
        limits,
    )?;
    if state.price_values.len() != state.oi_values.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_oi_analyzer(
    state: &mut OIAnalyzer,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.oi_values, state.max_len, budget)?;
    reserve_window(&mut state.price_values, state.max_len, budget)?;
    Ok(())
}
