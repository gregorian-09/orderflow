//! Native continuation equivalence, malformed payloads and optional tickbar ownership.
//!
//! Test cases include
//! `opaque_state_roundtrips_profile_candle_recent_history_and_continues_identically`,
//! `every_truncated_prefix_trailing_bytes_and_unknown_versions_reject_without_mutation`,
//! `limits_duplicate_prices_and_forged_counts_reject_before_restoration`,
//! `wire_tickbar_payload_is_explicit_across_feature_builds_and_work_is_bounded`, among related
//! boundary cases. The file is grouped under `crates/of_core/tests/persistence` beside
//! `owner_state`, `pattern_replay`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use of_core::*;

fn limits() -> AnalyticsStateLimits {
    AnalyticsStateLimits::new(64, 64).unwrap()
}
fn trade(price: i64, size: i64, time: u64, side: Side) -> TradePrint {
    TradePrint {
        symbol: SymbolId {
            venue: "SIM".into(),
            symbol: "ES".into(),
        },
        price,
        size,
        aggressor_side: side,
        sequence: time,
        ts_exchange_ns: time,
        ts_recv_ns: time + 1,
    }
}
fn bytes(acc: &AnalyticsAccumulator) -> Vec<u8> {
    acc.capture_state(limits()).unwrap().to_bytes().unwrap()
}
fn populated() -> AnalyticsAccumulator {
    let mut acc = AnalyticsAccumulator::default();
    for value in [
        trade(100, 3, 10, Side::Ask),
        trade(102, 5, 12, Side::Bid),
        trade(101, 4, 11, Side::Ask),
    ] {
        acc.on_trade(&value);
    }
    acc
}
fn compare_queries(left: &AnalyticsAccumulator, right: &AnalyticsAccumulator) {
    assert_eq!(bytes(left), bytes(right));
    assert_eq!(left.derived_snapshot(), right.derived_snapshot());
    assert_eq!(
        left.session_candle_snapshot(),
        right.session_candle_snapshot()
    );
    for window in [0, 1, 3, u64::MAX] {
        assert_eq!(
            left.interval_candle_snapshot(window),
            right.interval_candle_snapshot(window)
        );
    }
}
#[test]
fn opaque_state_roundtrips_profile_candle_recent_history_and_continues_identically() {
    let mut original = populated();
    let encoded = bytes(&original);
    let state = AnalyticsAccumulatorState::from_bytes(&encoded, limits()).unwrap();
    let mut restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    compare_queries(&original, &restored);
    for value in [trade(99, 2, 15, Side::Bid), trade(102, 1, 16, Side::Ask)] {
        original.on_trade(&value);
        restored.on_trade(&value);
        compare_queries(&original, &restored);
    }
    original.reset_session_delta();
    let state = original.capture_state(limits()).unwrap();
    restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    compare_queries(&original, &restored); // Profile/cumulative delta survive the session reset.
    let next = trade(104, 7, 20, Side::Ask);
    original.on_trade(&next);
    restored.on_trade(&next);
    compare_queries(&original, &restored);
    original.reset_session();
    let state = AnalyticsAccumulatorState::from_bytes(&bytes(&original), limits()).unwrap();
    restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    compare_queries(&original, &restored);
}

#[test]
fn every_truncated_prefix_trailing_bytes_and_unknown_versions_reject_without_mutation() {
    let original = populated();
    let encoded = bytes(&original);
    for end in 0..encoded.len() {
        assert!(
            AnalyticsAccumulatorState::from_bytes(&encoded[..end], limits()).is_err(),
            "accepted prefix {end}"
        );
    }
    let mut trailing = encoded.clone();
    trailing.push(0);
    assert!(AnalyticsAccumulatorState::from_bytes(&trailing, limits()).is_err());
    let mut version = encoded.clone();
    version[8..10].copy_from_slice(&(ANALYTICS_STATE_SCHEMA_VERSION + 1).to_le_bytes());
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&version, limits()),
        Err(AnalyticsStateError::UnsupportedVersion)
    ));
    assert_eq!(encoded, bytes(&original));
}

#[test]
fn limits_duplicate_prices_and_forged_counts_reject_before_restoration() {
    let original = populated();
    let encoded = bytes(&original);
    let tiny = AnalyticsStateLimits::new(1, 1).unwrap();
    assert!(matches!(
        original.capture_state(tiny),
        Err(AnalyticsStateError::Capacity)
    ));
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&encoded, tiny),
        Err(AnalyticsStateError::Capacity)
    ));
    let state = original.capture_state(limits()).unwrap();
    assert!(matches!(
        AnalyticsAccumulator::from_state(&state, tiny),
        Err(AnalyticsStateError::Capacity)
    ));
    let mut duplicate = encoded.clone();
    let first = duplicate[159..167].to_vec();
    duplicate[175..183].copy_from_slice(&first);
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&duplicate, limits()),
        Err(AnalyticsStateError::InvalidState)
    ));
    let mut count = encoded.clone();
    count[155..159].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&count, limits()),
        Err(AnalyticsStateError::Capacity)
    ));
    assert_eq!(encoded, bytes(&original));
}

#[test]
fn wire_tickbar_payload_is_explicit_across_feature_builds_and_work_is_bounded() {
    let mut payload = bytes(&AnalyticsAccumulator::default());
    assert_eq!(payload.len(), 163);
    payload[10] = 1;
    payload.extend_from_slice(&10i64.to_le_bytes());
    payload.extend_from_slice(&0u32.to_le_bytes());
    let state = AnalyticsAccumulatorState::from_bytes(&payload, limits()).unwrap();
    #[cfg(not(feature = "tickbar"))]
    assert!(matches!(
        AnalyticsAccumulator::from_state(&state, limits()),
        Err(AnalyticsStateError::TickbarFeatureDisabled)
    ));
    #[cfg(feature = "tickbar")]
    assert_eq!(
        bytes(&AnalyticsAccumulator::from_state(&state, limits()).unwrap()),
        payload
    );
    let count_at = payload.len() - 4;
    payload[count_at..].copy_from_slice(&1u32.to_le_bytes());
    payload.extend_from_slice(&100i64.to_le_bytes());
    payload.extend_from_slice(&1i64.to_le_bytes());
    payload.extend_from_slice(&10_485_780u64.to_le_bytes());
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&payload, limits()),
        Err(AnalyticsStateError::Capacity)
    ));
}

#[test]
fn malformed_tickbar_arithmetic_rejects_before_invoking_the_upstream_aggregator() {
    let mut payload = bytes(&AnalyticsAccumulator::default());
    payload[10] = 1;
    payload.extend_from_slice(&10i64.to_le_bytes());
    payload.extend_from_slice(&1u32.to_le_bytes());
    payload.extend_from_slice(&i64::MAX.to_le_bytes());
    payload.extend_from_slice(&2i64.to_le_bytes());
    payload.extend_from_slice(&0u64.to_le_bytes());
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&payload, limits()),
        Err(AnalyticsStateError::InvalidState)
    ));
}

#[test]
fn malformed_native_query_arithmetic_rejects_and_negative_prices_roundtrip() {
    let mut malformed = bytes(&AnalyticsAccumulator::default());
    malformed[27..35].copy_from_slice(&i64::MAX.to_le_bytes());
    malformed[35..43].copy_from_slice(&1i64.to_le_bytes());
    assert!(matches!(
        AnalyticsAccumulatorState::from_bytes(&malformed, limits()),
        Err(AnalyticsStateError::InvalidState)
    ));
    let mut original = AnalyticsAccumulator::default();
    original.on_trade(&trade(1, i64::MAX, 1, Side::Ask));
    assert!(matches!(
        original.capture_state(limits()),
        Err(AnalyticsStateError::InvalidState)
    ));
    assert_eq!(original.snapshot().buy_volume, i64::MAX); // Failed capture leaves legacy state intact.
    let mut negative = AnalyticsAccumulator::default();
    negative.on_trade(&trade(i64::MIN, 1, 2, Side::Bid));
    let state = AnalyticsAccumulatorState::from_bytes(&bytes(&negative), limits()).unwrap();
    compare_queries(
        &negative,
        &AnalyticsAccumulator::from_state(&state, limits()).unwrap(),
    );
}

#[cfg(feature = "tickbar")]
#[test]
fn tickbar_pending_completed_and_future_bars_survive_nondestructive_capture() {
    let mut original = AnalyticsAccumulator::with_tickbar(10);
    original.enable_tickbar_state_retention(limits()).unwrap();
    for value in [
        trade(100, 2, 0, Side::Ask),
        trade(102, 3, 5, Side::Bid),
        trade(101, 4, 12, Side::Ask),
    ] {
        original.try_on_trade_checkpointed(&value).unwrap();
    }
    let before = bytes(&original);
    let state = AnalyticsAccumulatorState::from_bytes(&before, limits()).unwrap();
    let mut restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    compare_queries(&original, &restored);
    for value in [trade(104, 1, 18, Side::Ask), trade(99, 3, 25, Side::Bid)] {
        original.try_on_trade_checkpointed(&value).unwrap();
        restored.try_on_trade_checkpointed(&value).unwrap();
    }
    let bars = original.bar_series().unwrap();
    assert_eq!(bars, restored.bar_series().unwrap());
    assert_eq!(bars.len(), 3);
    compare_queries(&original, &restored);
    let value = trade(103, 2, 30, Side::Ask);
    original.try_on_trade_checkpointed(&value).unwrap();
    restored.try_on_trade_checkpointed(&value).unwrap();
    assert_eq!(original.bar_series(), restored.bar_series());
}

#[cfg(feature = "tickbar")]
#[test]
fn retention_loss_never_produces_a_partial_checkpoint_and_guarded_overflow_preserves_state() {
    let tiny = AnalyticsStateLimits::new(64, 1).unwrap();
    let mut original = AnalyticsAccumulator::with_tickbar(10);
    original.enable_tickbar_state_retention(tiny).unwrap();
    original
        .try_on_trade_checkpointed(&trade(100, 1, 0, Side::Ask))
        .unwrap();
    let before = bytes(&original);
    assert_eq!(
        original.try_on_trade_checkpointed(&trade(101, 1, 1, Side::Ask)),
        Err(AnalyticsStateError::Capacity)
    );
    assert_eq!(bytes(&original), before);
    original.on_trade(&trade(101, 1, 1, Side::Ask)); // Legacy ingestion remains available, with explicit capture failure.
    assert!(matches!(
        original.capture_state(limits()),
        Err(AnalyticsStateError::TickbarRetentionLost)
    ));
    original.bar_series();
    original
        .try_on_trade_checkpointed(&trade(102, 1, 20, Side::Ask))
        .unwrap();
    assert!(original.capture_state(limits()).is_ok());
    let mut legacy = AnalyticsAccumulator::with_tickbar(10);
    legacy.on_trade(&trade(100, 1, 0, Side::Ask));
    assert!(matches!(
        legacy.capture_state(limits()),
        Err(AnalyticsStateError::TickbarRetentionRequired)
    ));
    let snapshot = legacy.snapshot();
    assert!(legacy.enable_tickbar_state_retention(limits()).is_err());
    assert_eq!(snapshot.last_price, legacy.snapshot().last_price);
}

#[cfg(feature = "tickbar")]
#[test]
fn epoch_timestamps_skip_only_empty_leading_windows_and_keep_the_original_bar_grid() {
    let epoch = 1_700_000_000_000_000_000;
    let mut original = AnalyticsAccumulator::with_tickbar(1_000_000_000);
    original.enable_tickbar_state_retention(limits()).unwrap();
    for value in [
        trade(100, 1, epoch + 2, Side::Ask),
        trade(102, 3, epoch + 500_000_000, Side::Bid),
    ] {
        original.try_on_trade_checkpointed(&value).unwrap();
    }
    let state = AnalyticsAccumulatorState::from_bytes(&bytes(&original), limits()).unwrap();
    let mut restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    let next = trade(103, 2, epoch + 1_000_000_000, Side::Ask);
    original.try_on_trade_checkpointed(&next).unwrap();
    restored.try_on_trade_checkpointed(&next).unwrap();
    let bars = original.bar_series().unwrap();
    assert_eq!(bars, restored.bar_series().unwrap());
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].timestamp_ns, epoch as i64);
    assert_eq!(bars[1].timestamp_ns, epoch as i64 + 1_000_000_000);
    assert_eq!(
        (
            bars[0].open,
            bars[0].high,
            bars[0].low,
            bars[0].close,
            bars[0].volume,
            bars[0].tick_count
        ),
        (100, 102, 100, 102, 4, 2)
    );
}

#[cfg(feature = "tickbar")]
#[test]
fn ignored_out_of_order_tickbar_input_still_updates_native_state_when_retention_is_full() {
    let tiny = AnalyticsStateLimits::new(64, 1).unwrap();
    let mut original = AnalyticsAccumulator::with_tickbar(10);
    original.enable_tickbar_state_retention(tiny).unwrap();
    original
        .try_on_trade_checkpointed(&trade(100, 1, 2, Side::Ask))
        .unwrap();
    original
        .try_on_trade_checkpointed(&trade(200, 3, 1, Side::Ask))
        .unwrap();
    let state = AnalyticsAccumulatorState::from_bytes(&bytes(&original), limits()).unwrap();
    let mut restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    compare_queries(&original, &restored);
    assert_eq!(original.snapshot().buy_volume, 4);
    let bars = original.bar_series().unwrap();
    assert_eq!(bars, restored.bar_series().unwrap());
    assert_eq!(bars[0].volume, 1);
}

#[cfg(feature = "tickbar")]
#[test]
fn final_representable_tickbar_window_restores_but_advancing_past_it_is_rejected() {
    let mut original = AnalyticsAccumulator::with_tickbar(i64::MAX);
    original.enable_tickbar_state_retention(limits()).unwrap();
    original
        .try_on_trade_checkpointed(&trade(100, 1, i64::MAX as u64 - 1, Side::Ask))
        .unwrap();
    let before = bytes(&original);
    let state = AnalyticsAccumulatorState::from_bytes(&before, limits()).unwrap();
    let mut restored = AnalyticsAccumulator::from_state(&state, limits()).unwrap();
    assert_eq!(
        original.try_on_trade_checkpointed(&trade(101, 1, i64::MAX as u64, Side::Ask)),
        Err(AnalyticsStateError::InvalidState)
    );
    assert_eq!(bytes(&original), before);
    assert_eq!(original.bar_series(), restored.bar_series());
}

#[test]
fn guarded_native_arithmetic_rejects_before_mutation_in_every_build_mode() {
    let mut acc = AnalyticsAccumulator::default();
    let saved = acc.capture_state(limits()).unwrap().to_bytes().unwrap();
    for value in [
        trade(100, -1, 1, Side::Ask),
        trade(100, i64::MAX, 1, Side::Ask),
    ] {
        assert!(acc.try_on_trade_checkpointed(&value).is_err());
        assert_eq!(
            acc.capture_state(limits()).unwrap().to_bytes().unwrap(),
            saved
        );
    }
    // Native turnover is i128; valid large-price trades without tickbar must not
    // be narrowed to the upstream tickbar's i64 numerator contract.
    acc.try_on_trade_checkpointed(&trade(i64::MAX, 2, 1, Side::Ask))
        .unwrap();
    assert_eq!(acc.derived_snapshot().vwap, i64::MAX);
}
#[cfg(feature = "tickbar")]
#[test]
fn guarded_tickbar_numerator_cache_restores_and_resets_atomically() {
    let mut original = AnalyticsAccumulator::with_tickbar(100);
    original.enable_tickbar_state_retention(limits()).unwrap();
    let empty = original
        .capture_state(limits())
        .unwrap()
        .to_bytes()
        .unwrap();
    assert!(original
        .try_on_trade_checkpointed(&trade(i64::MAX, 2, 1, Side::Ask))
        .is_err());
    assert_eq!(
        original
            .capture_state(limits())
            .unwrap()
            .to_bytes()
            .unwrap(),
        empty
    );
    let price = 5_000_000_000_000_000_000;
    original
        .try_on_trade_checkpointed(&trade(price, 1, 1, Side::Ask))
        .unwrap();
    let saved = original.capture_state(limits()).unwrap();
    let mut restored = AnalyticsAccumulator::from_state(&saved, limits()).unwrap();
    for owner in [&mut original, &mut restored] {
        assert!(owner
            .try_on_trade_checkpointed(&trade(price, 1, 2, Side::Ask))
            .is_err());
        assert_eq!(
            owner.capture_state(limits()).unwrap().to_bytes().unwrap(),
            saved.to_bytes().unwrap()
        );
        owner
            .try_on_trade_checkpointed(&trade(price, 1, 101, Side::Ask))
            .unwrap();
    }
    assert_eq!(original.bar_series(), restored.bar_series());
    for owner in [&mut original, &mut restored] {
        owner
            .try_on_trade_checkpointed(&trade(price, 1, 102, Side::Ask))
            .unwrap();
    }
    assert_eq!(
        original
            .capture_state(limits())
            .unwrap()
            .to_bytes()
            .unwrap(),
        restored
            .capture_state(limits())
            .unwrap()
            .to_bytes()
            .unwrap()
    );
}
