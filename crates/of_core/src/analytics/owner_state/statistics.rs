//! Frozen version-one field lists; live field changes require explicit schema review.
//!
//! Key declarations and helpers are `validate_volatility_estimator`,
//! `prepare_volatility_estimator`, `validate_microstructure_noise`, `prepare_microstructure_noise`,
//! `validate_hasbrouck_var`, plus related private support code. The file is grouped under
//! `crates/of_core/src/analytics/owner_state` beside `codec`, `configuration`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::owner_state::{owner_codec, reserve_window, window};

use crate::{AnalyticsOwnerStateBudget, AnalyticsOwnerStateError, AnalyticsOwnerStateLimits};
owner_codec!(VolatilityEstimator, VolatilityEstimator, {
    bars: Vec<(f64, f64, f64, f64)> => state,
    max_bars: usize => configuration,
}, validate_volatility_estimator, prepare_volatility_estimator);

owner_codec!(MicrostructureNoise, MicrostructureNoise, {
    returns: Vec<f64> => state,
    max_len: usize => configuration,
    last_price: Option<i64> => state,
}, validate_microstructure_noise, prepare_microstructure_noise);

owner_codec!(HasbrouckVAR, HasbrouckVAR, {
    returns: Vec<f64> => state,
    signed_volumes: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_hasbrouck_var, prepare_hasbrouck_var);

owner_codec!(AlmgrenChriss, AlmgrenChriss, {
    price_changes: Vec<f64> => state,
    signed_volumes: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_almgren_chriss, prepare_almgren_chriss);

owner_codec!(SpreadDecomposition, SpreadDecomposition, {
    effective_spreads: Vec<f64> => state,
    realised_spreads: Vec<f64> => state,
    quoted_spreads: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_spread_decomposition, prepare_spread_decomposition);

owner_codec!(ACDModel, ACDModel, {
    durations: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_acd_model, prepare_acd_model);

owner_codec!(RegimeDetector, RegimeDetector, {
    spreads: Vec<f64> => state,
    vols: Vec<f64> => state,
    vpins: Vec<f64> => state,
    max_len: usize => configuration,
}, validate_regime_detector, prepare_regime_detector);

fn validate_volatility_estimator(
    state: &VolatilityEstimator,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_bars, &[state.bars.len()], limits)?;
    Ok(())
}

fn prepare_volatility_estimator(
    state: &mut VolatilityEstimator,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.bars, state.max_bars, budget)?;
    Ok(())
}

fn validate_microstructure_noise(
    state: &MicrostructureNoise,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_len, &[state.returns.len()], limits)?;
    Ok(())
}

fn prepare_microstructure_noise(
    state: &mut MicrostructureNoise,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.returns, state.max_len, budget)?;
    Ok(())
}

fn validate_hasbrouck_var(
    state: &HasbrouckVAR,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[state.returns.len(), state.signed_volumes.len()],
        limits,
    )?;
    if state.signed_volumes.len() != state.returns.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_hasbrouck_var(
    state: &mut HasbrouckVAR,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.returns, state.max_len, budget)?;
    reserve_window(&mut state.signed_volumes, state.max_len, budget)?;
    Ok(())
}

fn validate_almgren_chriss(
    state: &AlmgrenChriss,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[state.price_changes.len(), state.signed_volumes.len()],
        limits,
    )?;
    if state.signed_volumes.len() != state.price_changes.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_almgren_chriss(
    state: &mut AlmgrenChriss,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.price_changes, state.max_len, budget)?;
    reserve_window(&mut state.signed_volumes, state.max_len, budget)?;
    Ok(())
}

fn validate_spread_decomposition(
    state: &SpreadDecomposition,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[
            state.effective_spreads.len(),
            state.realised_spreads.len(),
            state.quoted_spreads.len(),
        ],
        limits,
    )?;
    if state.realised_spreads.len() != state.effective_spreads.len()
        || state.quoted_spreads.len() != state.effective_spreads.len()
    {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_spread_decomposition(
    state: &mut SpreadDecomposition,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.effective_spreads, state.max_len, budget)?;
    reserve_window(&mut state.realised_spreads, state.max_len, budget)?;
    reserve_window(&mut state.quoted_spreads, state.max_len, budget)?;
    Ok(())
}

fn validate_acd_model(
    state: &ACDModel,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_len, &[state.durations.len()], limits)?;
    Ok(())
}

fn prepare_acd_model(
    state: &mut ACDModel,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.durations, state.max_len, budget)?;
    Ok(())
}

fn validate_regime_detector(
    state: &RegimeDetector,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.max_len,
        &[state.spreads.len(), state.vols.len(), state.vpins.len()],
        limits,
    )?;
    if state.vols.len() != state.spreads.len() || state.vpins.len() != state.spreads.len() {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn prepare_regime_detector(
    state: &mut RegimeDetector,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.spreads, state.max_len, budget)?;
    reserve_window(&mut state.vols, state.max_len, budget)?;
    reserve_window(&mut state.vpins, state.max_len, budget)?;
    Ok(())
}
