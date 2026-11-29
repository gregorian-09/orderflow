//! Frozen version-one field lists; live field changes require explicit schema review.
//!
//! Key declarations and helpers are `checked_sum`, `validate_vpin`, `validate_resiliency`,
//! `validate_spread_tracker`, `prepare_spread_tracker`, plus related private support code. The file
//! is grouped under `crates/of_core/src/analytics/owner_state` beside `codec`, `configuration`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::owner_state::field_codec;
use crate::owner_state::{owner_codec, reserve_window, window};
use crate::{AnalyticsOwnerStateBudget, AnalyticsOwnerStateError, AnalyticsOwnerStateLimits};
field_codec!(SpreadSample {
    trade_price: i64,
    mid_price: i64,
    ts_exchange_ns: u64,
});

field_codec!(BookEventSample {
    side: Side,
    action: BookAction,
    size: i64,
    ts_exchange_ns: u64,
});

field_codec!(ResiliencySample {
    pre_bid_depth: i64,
    pre_ask_depth: i64,
    post_ts: u64,
    post_bid_depth: i64,
    post_ask_depth: i64,
    recovery_ts: u64,
});

field_codec!(ClassifierWeights {
    tick_weight: f64,
    quote_weight: f64,
    lee_ready_weight: f64,
});

field_codec!(AmihudBar {
    dollar_volume: f64,
    abs_return: f64,
});

owner_codec!(SpreadTracker, SpreadTracker, {
    samples: Vec<SpreadSample> => state,
    max_samples: usize => configuration,
}, validate_spread_tracker, prepare_spread_tracker);

owner_codec!(BookEventTracker, BookEventTracker, {
    events: Vec<BookEventSample> => state,
    max_events: usize => configuration,
}, validate_book_event_tracker, prepare_book_event_tracker);

owner_codec!(ResiliencyTracker, ResiliencyTracker, {
    snapshots: Vec<ResiliencySample> => state,
    max_samples: usize => configuration,
}, validate_resiliency_tracker, prepare_resiliency_tracker);

owner_codec!(TradeClassifier, TradeClassifier, {
    last_price: Option<i64> => state,
    weights: ClassifierWeights => configuration,
    last_votes: [ClassificationVote; 3] => state,
}, validate_trade_classifier, prepare_trade_classifier);

owner_codec!(VpinTracker, VpinTracker, {
    bucket_volume: i64 => configuration,
    current_buy_vol: i64 => state,
    current_sell_vol: i64 => state,
    bucket_vpins: Vec<f64> => state,
    max_buckets: usize => configuration,
    toxicity_threshold: f64 => configuration,
}, validate_vpin_tracker, prepare_vpin_tracker);

owner_codec!(KyleLambdaTracker, KyleLambdaTracker, {
    samples: Vec<(i64, i64)> => state,
    max_samples: usize => configuration,
}, validate_kyle_lambda_tracker, prepare_kyle_lambda_tracker);

owner_codec!(AmihudTracker, AmihudTracker, {
    bars: Vec<AmihudBar> => state,
    window: usize => configuration,
}, validate_amihud_tracker, prepare_amihud_tracker);

owner_codec!(CvdEnhancements, CvdEnhancements, {
    delta_window: Vec<i64> => state,
    volume_window: Vec<i64> => state,
    price_window: Vec<i64> => state,
    window: usize => configuration,
}, validate_cvd_enhancements, prepare_cvd_enhancements);

fn checked_sum(values: &[i64]) -> Result<i64, AnalyticsOwnerStateError> {
    values.iter().try_fold(0i64, |sum, &v| {
        sum.checked_add(v)
            .ok_or(AnalyticsOwnerStateError::InvalidState)
    })
}
fn validate_vpin(value: &VpinTracker) -> Result<(), AnalyticsOwnerStateError> {
    if value.current_buy_vol < 0
        || value.current_sell_vol < 0
        || value
            .current_buy_vol
            .checked_add(value.current_sell_vol)
            .is_none()
    {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    if (value.bucket_volume <= 0 || value.max_buckets == 0)
        && (value.current_buy_vol != 0
            || value.current_sell_vol != 0
            || !value.bucket_vpins.is_empty())
    {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}
fn validate_resiliency(value: &ResiliencyTracker) -> Result<(), AnalyticsOwnerStateError> {
    if value.snapshots.iter().any(|s| {
        s.pre_bid_depth.checked_add(s.pre_ask_depth).is_none()
            || s.post_bid_depth.checked_add(s.post_ask_depth).is_none()
    }) {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    Ok(())
}

fn validate_spread_tracker(
    state: &SpreadTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_samples, &[state.samples.len()], limits)?;
    Ok(())
}

fn prepare_spread_tracker(
    state: &mut SpreadTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.samples, state.max_samples, budget)?;
    Ok(())
}

fn validate_book_event_tracker(
    state: &BookEventTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_events, &[state.events.len()], limits)?;
    Ok(())
}

fn prepare_book_event_tracker(
    state: &mut BookEventTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.events, state.max_events, budget)?;
    Ok(())
}

fn validate_resiliency_tracker(
    state: &ResiliencyTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_samples, &[state.snapshots.len()], limits)?;
    validate_resiliency(state)?;
    Ok(())
}

fn prepare_resiliency_tracker(
    state: &mut ResiliencyTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.snapshots, state.max_samples, budget)?;
    Ok(())
}

fn validate_trade_classifier(
    state: &TradeClassifier,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    let _ = (state, limits);
    Ok(())
}

fn prepare_trade_classifier(
    state: &mut TradeClassifier,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    let _ = (state, budget);
    Ok(())
}

fn validate_vpin_tracker(
    state: &VpinTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_buckets, &[state.bucket_vpins.len()], limits)?;
    validate_vpin(state)?;
    Ok(())
}

fn prepare_vpin_tracker(
    state: &mut VpinTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.bucket_vpins, state.max_buckets, budget)?;
    Ok(())
}

fn validate_kyle_lambda_tracker(
    state: &KyleLambdaTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.max_samples, &[state.samples.len()], limits)?;
    Ok(())
}

fn prepare_kyle_lambda_tracker(
    state: &mut KyleLambdaTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.samples, state.max_samples, budget)?;
    Ok(())
}

fn validate_amihud_tracker(
    state: &AmihudTracker,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(state.window, &[state.bars.len()], limits)?;
    Ok(())
}

fn prepare_amihud_tracker(
    state: &mut AmihudTracker,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.bars, state.window, budget)?;
    Ok(())
}

fn validate_cvd_enhancements(
    state: &CvdEnhancements,
    limits: AnalyticsOwnerStateLimits,
) -> Result<(), AnalyticsOwnerStateError> {
    window(
        state.window,
        &[
            state.delta_window.len(),
            state.volume_window.len(),
            state.price_window.len(),
        ],
        limits,
    )?;
    if state.volume_window.len() != state.delta_window.len()
        || state.price_window.len() != state.delta_window.len()
    {
        return Err(AnalyticsOwnerStateError::InvalidState);
    }
    checked_sum(&state.delta_window)?;
    checked_sum(&state.volume_window)?;
    Ok(())
}

fn prepare_cvd_enhancements(
    state: &mut CvdEnhancements,
    budget: &mut AnalyticsOwnerStateBudget,
) -> Result<(), AnalyticsOwnerStateError> {
    reserve_window(&mut state.delta_window, state.window, budget)?;
    reserve_window(&mut state.volume_window, state.window, budget)?;
    reserve_window(&mut state.price_window, state.window, budget)?;
    Ok(())
}
