//! Native-model identity/configuration binding and atomic restore under malformed state.
//!
//! Test cases include `all_six_native_models_restore_and_continue_through_the_public_trait`,
//! `changed_threshold_and_auxiliary_configuration_cannot_be_imported`,
//! `unsafe_native_arithmetic_is_rejected_without_querying_or_mutating_the_receiver`,
//! `sweep_zero_threshold_short_circuiting_preserves_safe_extreme_inputs`, among related boundary
//! cases. The file is grouped under `crates/of_signals/tests/persistence`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use of_core::{AnalyticsSnapshot, SignalSnapshot, SignalState};
use of_signals::*;

fn analytics(delta: i64) -> AnalyticsSnapshot {
    AnalyticsSnapshot {
        delta,
        cumulative_delta: delta * 2,
        buy_volume: delta.max(0),
        sell_volume: (-delta).max(0),
        last_price: 102,
        point_of_control: 100,
        value_area_low: 99,
        value_area_high: 101,
    }
}
fn same(left: SignalSnapshot, right: SignalSnapshot) {
    assert_eq!(left.module_id, right.module_id);
    assert_eq!(left.state, right.state);
    assert_eq!(left.confidence_bps, right.confidence_bps);
    assert_eq!(left.quality_flags, right.quality_flags);
    assert_eq!(left.reason, right.reason);
}
fn journey<S: CheckpointableSignal + Clone>(mut original: S, mut restored: S) {
    original.on_analytics(&analytics(300));
    assert!(
        describe_signal(original.snapshot().module_id)
            .unwrap()
            .checkpointable
    );
    let checkpoint = original.checkpoint();
    assert!(!checkpoint.payload.is_empty());
    restored.restore_checkpoint(&checkpoint).unwrap();
    same(original.snapshot(), restored.snapshot());
    for delta in [-300, 0, 500] {
        let snapshot = analytics(delta);
        original.on_analytics(&snapshot);
        restored.on_analytics(&snapshot);
        same(original.snapshot(), restored.snapshot());
    }
    let expected = restored.snapshot();
    for end in 0..checkpoint.payload.len() {
        let mut truncated = checkpoint.clone();
        truncated.payload.truncate(end);
        assert!(
            restored.restore_checkpoint(&truncated).is_err(),
            "accepted prefix {end}"
        );
        same(expected.clone(), restored.snapshot());
    }
    let mut trailing = checkpoint.clone();
    trailing.payload.push(0);
    assert!(restored.restore_checkpoint(&trailing).is_err());
    same(expected.clone(), restored.snapshot());
    let mut wrong = checkpoint.clone();
    wrong.module_id = "foreign".into();
    assert!(matches!(
        restored.restore_checkpoint(&wrong),
        Err(SignalCheckpointRestoreError::InvalidCheckpoint(_))
    ));
    let mut wrong = checkpoint.clone();
    wrong.signal_version = "future".into();
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.schema_version += 1;
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.payload[8..10].copy_from_slice(&2u16.to_le_bytes());
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.config_hash ^= 1;
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.payload[11] ^= 1; // Preserve the hash: exact parameter bytes still have to match.
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.state = SignalState::Blocked;
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.calibration_id = Some(7);
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.confidence_bps ^= 1;
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint.clone();
    wrong.quality_flags = 1;
    assert!(restored.restore_checkpoint(&wrong).is_err());
    let mut wrong = checkpoint;
    wrong.reason = "forged".into();
    assert!(restored.restore_checkpoint(&wrong).is_err());
    same(expected, restored.snapshot());
}

#[test]
fn all_six_native_models_restore_and_continue_through_the_public_trait() {
    journey(DeltaMomentumSignal::new(100), DeltaMomentumSignal::new(100));
    journey(
        VolumeImbalanceSignal::new(100),
        VolumeImbalanceSignal::new(100),
    );
    journey(
        CumulativeDeltaSignal::new(250),
        CumulativeDeltaSignal::new(250),
    );
    journey(AbsorptionSignal::new(150, 2), AbsorptionSignal::new(150, 2));
    journey(ExhaustionSignal::new(150), ExhaustionSignal::new(150));
    journey(
        SweepDetectionSignal::new(150, 1),
        SweepDetectionSignal::new(150, 1),
    );
    assert!(!describe_signal("composite_v1").unwrap().checkpointable);
}

#[test]
fn changed_threshold_and_auxiliary_configuration_cannot_be_imported() {
    let original = AbsorptionSignal::new(150, 2);
    let checkpoint = original.try_checkpoint().unwrap();
    let mut wrong_threshold = AbsorptionSignal::new(151, 2);
    let mut wrong_band = AbsorptionSignal::new(150, 3);
    assert!(wrong_threshold.restore_checkpoint(&checkpoint).is_err());
    assert!(wrong_band.restore_checkpoint(&checkpoint).is_err());
    same(
        original.snapshot(),
        AbsorptionSignal::new(150, 2).snapshot(),
    );
    same(
        wrong_threshold.snapshot(),
        AbsorptionSignal::new(151, 2).snapshot(),
    );
    same(
        wrong_band.snapshot(),
        AbsorptionSignal::new(150, 3).snapshot(),
    );
}

#[test]
fn unsafe_native_arithmetic_is_rejected_without_querying_or_mutating_the_receiver() {
    let mut source = VolumeImbalanceSignal::default();
    let mut receiver = VolumeImbalanceSignal::default();
    receiver.on_analytics(&analytics(300));
    let expected = receiver.snapshot();
    let mut bad = analytics(0);
    bad.buy_volume = i64::MAX;
    bad.sell_volume = -1;
    source.on_analytics(&bad);
    assert!(matches!(
        source.try_checkpoint(),
        Err(BuiltinCheckpointError::InvalidState)
    ));
    let marker = source.checkpoint();
    assert!(marker.payload.is_empty());
    assert!(receiver.restore_checkpoint(&marker).is_err());
    same(expected.clone(), receiver.snapshot());
    let mut corrupt = VolumeImbalanceSignal::default().try_checkpoint().unwrap();
    // One parameter precedes the eight analytics words. Overflow only the model's subtraction.
    corrupt.payload[35..43].copy_from_slice(&i64::MAX.to_le_bytes());
    corrupt.payload[43..51].copy_from_slice(&(-1i64).to_le_bytes());
    assert!(receiver.restore_checkpoint(&corrupt).is_err());
    same(expected, receiver.snapshot());
    let invalid = DeltaMomentumSignal::new(-1);
    assert!(matches!(
        invalid.try_checkpoint(),
        Err(BuiltinCheckpointError::InvalidState)
    ));
    assert!(invalid.checkpoint().payload.is_empty());
}

#[test]
fn sweep_zero_threshold_short_circuiting_preserves_safe_extreme_inputs() {
    let mut source = SweepDetectionSignal::new(0, 1);
    let mut latest = analytics(0);
    latest.last_price = 100;
    latest.value_area_high = 99;
    latest.value_area_low = i64::MIN;
    source.on_analytics(&latest);
    let state = source.try_checkpoint().unwrap(); // First branch succeeds; the unused lower subtraction must not run.
    let mut receiver = SweepDetectionSignal::new(0, 1);
    receiver.restore_checkpoint(&state).unwrap();
    same(source.snapshot(), receiver.snapshot());
    latest.value_area_high = 101;
    source.on_analytics(&latest);
    assert!(matches!(
        source.try_checkpoint(),
        Err(BuiltinCheckpointError::InvalidState)
    ));
    let mut inactive = SweepDetectionSignal::new(150, 1);
    latest.value_area_high = i64::MAX;
    inactive.on_analytics(&latest);
    let state = inactive.try_checkpoint().unwrap();
    let mut restored = SweepDetectionSignal::new(150, 1);
    restored.restore_checkpoint(&state).unwrap();
    same(inactive.snapshot(), restored.snapshot());
}

fn independent<S: NativeCheckpointSignal>(mut model: S) {
    let initial = model.try_native_checkpoint().unwrap();
    model.on_analytics(&analytics(300));
    let saved = model.try_native_checkpoint().unwrap();
    let expected = model.snapshot();
    model.on_analytics(&analytics(-300));
    let current = model.try_native_checkpoint().unwrap();
    let current_snapshot = model.snapshot();
    let mut fresh = model.fresh_configured();
    let fresh_state = fresh.try_native_checkpoint().unwrap();
    assert_eq!(initial.payload, fresh_state.payload);
    assert_eq!(initial.config_hash, fresh_state.config_hash);
    fresh.on_analytics(&analytics(500));
    same(current_snapshot.clone(), model.snapshot());
    let restored = model.independent_from_checkpoint(&saved).unwrap();
    same(expected, restored.snapshot());
    same(current_snapshot.clone(), model.snapshot());
    assert_eq!(
        model.try_native_checkpoint().unwrap().payload,
        current.payload
    );
    let mut bad = saved;
    bad.payload.clear();
    assert!(model.independent_from_checkpoint(&bad).is_err());
    same(current_snapshot, model.snapshot());
}
#[test]
fn native_candidates_reconstruct_without_mutating_the_receiver() {
    independent(DeltaMomentumSignal::new(100));
    independent(VolumeImbalanceSignal::new(100));
    independent(CumulativeDeltaSignal::new(100));
    independent(AbsorptionSignal::new(100, 2));
    independent(ExhaustionSignal::new(100));
    independent(SweepDetectionSignal::new(100, 1));
}
fn unsafe_receiver<S: NativeCheckpointSignal>(mut model: S, invalid: AnalyticsSnapshot) {
    model.on_analytics(&analytics(300));
    let saved = model.try_native_checkpoint().unwrap();
    let expected = model.snapshot();
    model.on_analytics(&invalid);
    assert!(model.try_native_checkpoint().is_err());
    // Reset construction reads parameters even when current observations would
    // overflow model evaluation. It never captures or evaluates the receiver.
    assert!(model.fresh_configured().try_native_checkpoint().is_ok());
    let candidate = model.independent_from_checkpoint(&saved).unwrap();
    same(expected, candidate.snapshot());
    assert!(model.try_native_checkpoint().is_err());
}
#[test]
fn unsafe_current_analytics_are_never_evaluated_during_independent_restoration() {
    unsafe_receiver(
        VolumeImbalanceSignal::new(100),
        AnalyticsSnapshot {
            buy_volume: i64::MAX,
            sell_volume: i64::MIN,
            ..analytics(1)
        },
    );
    unsafe_receiver(
        AbsorptionSignal::new(100, 2),
        AnalyticsSnapshot {
            last_price: i64::MAX,
            point_of_control: i64::MIN,
            ..analytics(1)
        },
    );
    unsafe_receiver(
        SweepDetectionSignal::new(100, 1),
        AnalyticsSnapshot {
            value_area_high: i64::MAX,
            ..analytics(300)
        },
    );
}
