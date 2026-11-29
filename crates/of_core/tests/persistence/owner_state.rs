//! Public native-owner continuation and untrusted archive failure journeys.
//!
//! Test cases include
//! `effective_owner_configuration_compares_all_windows_and_exact_scalar_parameters`,
//! `framing_types_and_aggregate_budgets_fail_atomically`,
//! `floating_point_payloads_and_disabled_windows_are_preserved`,
//! `mismatched_futures_histories_cannot_reach_native_eviction`, among related boundary cases. The
//! file is grouped under `crates/of_core/tests/persistence` beside `accumulator_state`,
//! `pattern_replay`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use of_core::*;

fn journey<T: AnalyticsOwnerCheckpoint>(mut original: T, event: impl Fn(&mut T, i64)) {
    let limits = AnalyticsOwnerStateLimits::default();
    let configured =
        T::from_owner_state(&original.capture_owner_state(limits).unwrap(), limits).unwrap();
    for prefix in 0..5 {
        let state = original.capture_owner_state(limits).unwrap();
        let framed = AnalyticsOwnerState::from_bytes(state.as_bytes(), limits).unwrap();
        assert_eq!(framed.kind(), T::OWNER_KIND);
        let mut restored = T::from_owner_state(&framed, limits).unwrap();
        assert_eq!(restored.checkpoint().unwrap(), state.as_bytes());
        // Continue both independent owners through pending work and eviction.
        for future in prefix..prefix + 5 {
            event(&mut original, future);
            event(&mut restored, future);
            assert!(original.same_owner_configuration(&configured));
            assert!(restored.same_owner_configuration(&configured));
            assert_eq!(
                original.checkpoint().unwrap(),
                restored.checkpoint().unwrap()
            );
        }
    }
    let saved = original.checkpoint().unwrap();
    for end in 0..saved.len() {
        assert!(original.restore(&saved[..end]).is_err());
    }
    assert_eq!(original.checkpoint().unwrap(), saved);
    let mut trailing = saved.clone();
    trailing.push(0);
    assert!(original.restore(&trailing).is_err());
    assert_eq!(original.checkpoint().unwrap(), saved);
}

#[test]
fn effective_owner_configuration_compares_all_windows_and_exact_scalar_parameters() {
    macro_rules! window {
        ($($t:ty),+) => {$(
            assert!(!<$t>::new(4).same_owner_configuration(&<$t>::new(5)), stringify!($t));
        )+};
    }
    window!(
        SpreadTracker,
        BookEventTracker,
        ResiliencyTracker,
        KyleLambdaTracker,
        AmihudTracker,
        CvdEnhancements,
        VolatilityEstimator,
        MicrostructureNoise,
        HasbrouckVAR,
        AlmgrenChriss,
        SpreadDecomposition,
        ACDModel,
        RegimeDetector,
        KineticEnergyTracker,
        DarkPoolTracker,
        OptionsFlowTracker,
        FuturesTracker,
        VolatilitySignature,
        AgentTypeDetector,
        DarkLitCorrelator,
        InstitutionalFlowTracker,
        OIAnalyzer
    );
    assert!(!VpinTracker::new(17, 4).same_owner_configuration(&VpinTracker::new(18, 4)));
    assert!(!VpinTracker::new(17, 4).same_owner_configuration(&VpinTracker::new(17, 5)));
    let zero = VpinTracker::new(17, 4).with_toxicity_threshold(0.0);
    assert!(!zero.same_owner_configuration(&VpinTracker::new(17, 4).with_toxicity_threshold(-0.0)));
    let nan = f64::from_bits(0x7ff8_0000_0000_0042);
    let a = VpinTracker::new(17, 4).with_toxicity_threshold(nan);
    assert!(a.same_owner_configuration(&VpinTracker::new(17, 4).with_toxicity_threshold(nan)));
    assert!(!a.same_owner_configuration(&VpinTracker::new(17, 4).with_toxicity_threshold(f64::NAN)));
    assert!(
        !TradeClassifier::new().same_owner_configuration(&TradeClassifier::with_weights(
            ClassifierWeights {
                tick_weight: 0.0,
                ..ClassifierWeights::default()
            }
        ))
    );
}
macro_rules! owner {
    ($name:ident, $new:expr, |$s:ident, $i:ident| $event:block) => {
        #[test]
        fn $name() {
            journey($new, |$s, $i| $event);
        }
    };
}
owner!(spread, SpreadTracker::new(4), |s, i| {
    s.on_trade(100 + i, 100, i as u64);
});
owner!(book_events, BookEventTracker::new(4), |s, i| {
    s.on_book_update(Side::Bid, BookAction::Upsert, i, i as u64);
});
owner!(resiliency, ResiliencyTracker::new(4), |s, i| {
    if i % 2 == 0 {
        s.on_trade_pre(50 + i, 60);
    } else {
        s.on_trade_post(55, 65, i as u64);
    }
});
owner!(classifier, TradeClassifier::new(), |s, i| {
    s.classify(100 + i % 3, i + 1, 100, 102);
});
owner!(vpin, VpinTracker::new(17, 4), |s, i| {
    s.on_trade(i % 5 + 1, i % 3);
});
owner!(kyle, KyleLambdaTracker::new(4), |s, i| {
    s.on_trade(i - 5, i % 3);
});
owner!(amihud, AmihudTracker::new(4), |s, i| {
    s.on_bar(100.0 + i as f64, 1000.0, 100.0);
});
owner!(cvd, CvdEnhancements::new(4), |s, i| {
    s.on_bar(i - 5, 10, 100 + i);
});
owner!(patterns, PatternDetector::new(), |s, i| {
    s.on_trade(100 + i % 5, i + 1, Side::Bid, i as u64 + 1, i * 100, i, 0);
});
owner!(volatility, VolatilityEstimator::new(4), |s, i| {
    s.on_bar(100.0, 102.0 + i as f64, 98.0, 101.0);
});
owner!(noise, MicrostructureNoise::new(4), |s, i| {
    s.on_trade(100 + i, 2);
});
owner!(hasbrouck, HasbrouckVAR::new(4), |s, i| {
    s.on_trade(i as f64 / 100.0, i as f64 - 5.0);
});
owner!(almgren, AlmgrenChriss::new(4), |s, i| {
    s.on_trade(i as f64 / 100.0, i as f64 - 5.0);
});
owner!(spread_decomposition, SpreadDecomposition::new(4), |s, i| {
    s.on_spread(i as f64, 2.0, 3.0);
});
owner!(acd, ACDModel::new(4), |s, i| {
    s.on_trade((i + 1) as u64 * 1000, i as u64 * 1000);
});
owner!(regime, RegimeDetector::new(4), |s, i| {
    s.on_metrics(i as f64, 2.0, 0.3);
});
owner!(kinetic, KineticEnergyTracker::new(4), |s, i| {
    s.on_book_event(1, i, 1000);
});
owner!(dark_pool, DarkPoolTracker::new(4), |s, i| {
    s.on_day(i as f64, 100.0);
});
owner!(options, OptionsFlowTracker::new(4), |s, i| {
    s.on_trade(i % 2 == 0, i as f64, 100.0, i % 3 == 0);
});
owner!(futures, FuturesTracker::new(4), |s, i| {
    s.on_tick(100.0 + i as f64, 101.0, 50.0, 100.0);
});
owner!(signature, VolatilitySignature::new(4), |s, i| {
    s.on_return(i as f64 / 100.0);
});
owner!(agent, AgentTypeDetector::new(4), |s, i| {
    s.on_event(i, 0.1, 2.0);
});
owner!(dark_lit, DarkLitCorrelator::new(4), |s, i| {
    s.on_imbalance(i as f64, 0.2);
});
owner!(institutional, InstitutionalFlowTracker::new(4), |s, i| {
    s.on_trade(i + 1000, i % 2 == 0);
});
owner!(oi, OIAnalyzer::new(4), |s, i| {
    s.on_update(i as f64 + 100.0, 100.0);
});

#[test]
fn framing_types_and_aggregate_budgets_fail_atomically() {
    let limits = AnalyticsOwnerStateLimits::default();
    let mut spread = SpreadTracker::new(4);
    spread.on_trade(101, 100, 1);
    let state = spread.capture_owner_state(limits).unwrap();
    assert!(matches!(
        VpinTracker::from_owner_state(&state, limits),
        Err(AnalyticsOwnerStateError::WrongOwner)
    ));
    let tight = AnalyticsOwnerStateLimits::new(1024, 4, 150).unwrap();
    let mut budget = AnalyticsOwnerStateBudget::new(tight);
    let _first = SpreadTracker::from_owner_state_with_budget(&state, &mut budget).unwrap();
    assert_eq!(budget.used_items(), 1);
    assert!(budget.used_heap_bytes() > 0);
    let admitted = budget;
    assert!(SpreadTracker::from_owner_state_with_budget(&state, &mut budget).is_err());
    assert_eq!(budget, admitted);
    for (offset, byte, error) in [
        (8, 2, AnalyticsOwnerStateError::UnsupportedVersion),
        (10, 255, AnalyticsOwnerStateError::UnsupportedOwner),
    ] {
        let mut bad = state.as_bytes().to_vec();
        bad[offset] = byte;
        assert_eq!(
            AnalyticsOwnerState::from_bytes(&bad, limits).unwrap_err(),
            error
        );
    }
    // Rewrite framing lengths so each truncated body reaches the typed parser.
    for end in 16..state.as_bytes().len() {
        let mut bad = state.as_bytes()[..end].to_vec();
        bad[12..16].copy_from_slice(&((end - 16) as u32).to_le_bytes());
        let bad = AnalyticsOwnerState::from_bytes(&bad, limits).unwrap();
        let before = budget;
        assert!(SpreadTracker::from_owner_state_with_budget(&bad, &mut budget).is_err());
        assert_eq!(budget, before);
    }
    let saved = spread.checkpoint().unwrap();
    // A forged enormous row count must fail before reserving its storage.
    let mut bad = saved.clone();
    bad[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(spread.restore(&bad).is_err());
    assert_eq!(spread.checkpoint().unwrap(), saved);
    // Configuration smaller than retained history is rejected after decoding.
    bad = saved.clone();
    let end = bad.len();
    bad[end - 8..].copy_from_slice(&0u64.to_le_bytes());
    assert!(spread.restore(&bad).is_err());
    assert_eq!(spread.checkpoint().unwrap(), saved);
}

#[test]
fn floating_point_payloads_and_disabled_windows_are_preserved() {
    let mut owner = VolatilitySignature::new(4);
    owner.on_return(f64::from_bits(0x7ff8_0000_0000_0042));
    owner.on_return(-0.0);
    let bytes = owner.checkpoint().unwrap();
    let mut restored = VolatilitySignature::new(0);
    restored.restore(&bytes).unwrap();
    assert_eq!(restored.checkpoint().unwrap(), bytes);
    restored.on_return(0.5);
    owner.on_return(0.5);
    assert_eq!(restored.checkpoint().unwrap(), owner.checkpoint().unwrap());
    journey(SpreadTracker::new(0), |s, i| s.on_trade(i, i, 0));
    journey(VpinTracker::new(0, 0), |s, _| s.on_trade(1, 2));
}

#[test]
fn mismatched_futures_histories_cannot_reach_native_eviction() {
    let mut owner = FuturesTracker::new(1);
    owner.on_tick(100.0, 101.0, 20.0, 50.0);
    let saved = owner.checkpoint().unwrap();
    // Four count-prefixed f64 histories start at byte 16; remove one settlement
    // row while keeping a fully framed, individually bounded payload.
    let mut bad = saved.clone();
    bad[40..44].copy_from_slice(&0u32.to_le_bytes());
    bad.drain(44..52);
    let len = bad.len() - 16;
    bad[12..16].copy_from_slice(&(len as u32).to_le_bytes());
    assert!(owner.restore(&bad).is_err());
    assert_eq!(owner.checkpoint().unwrap(), saved);
    owner.on_tick(102.0, 103.0, 30.0, 60.0);
}

#[test]
fn spread_schema_one_has_a_fixed_wire_fixture() {
    let mut owner = SpreadTracker::new(4);
    owner.on_trade(101, 100, 7);
    // This fixture is intentionally independent of the encoder implementation.
    let mut expected = b"OFOWNER\0\x01\0\x01\0\x24\0\0\0\x01\0\0\0".to_vec();
    expected.extend_from_slice(&101i64.to_le_bytes());
    expected.extend_from_slice(&100i64.to_le_bytes());
    expected.extend_from_slice(&7u64.to_le_bytes());
    expected.extend_from_slice(&4u64.to_le_bytes());
    assert_eq!(owner.checkpoint().unwrap(), expected);
    let mut restored = SpreadTracker::new(0);
    restored.restore(&expected).unwrap();
    assert_eq!(restored.checkpoint().unwrap(), expected);
}

#[test]
fn external_composition_charges_are_atomic_across_both_counters() {
    let limits = AnalyticsOwnerStateLimits::new(1024, 4, 64).unwrap();
    let mut budget = AnalyticsOwnerStateBudget::new(limits);
    budget.try_charge(1, 32).unwrap();
    let before = budget;
    assert!(budget.try_charge(2, 33).is_err());
    assert_eq!(budget, before);
    assert!(budget.try_charge(4, 0).is_err());
    assert_eq!(budget, before);
    assert!(budget.try_charge(usize::MAX, 0).is_err());
    assert_eq!(budget, before);
    budget.try_charge(3, 32).unwrap();
    assert_eq!(budget.used_items(), 4);
    assert_eq!(budget.used_heap_bytes(), 64);
}
