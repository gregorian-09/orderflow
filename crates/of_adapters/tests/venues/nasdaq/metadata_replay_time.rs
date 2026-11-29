//! Replay preserves first-receipt age independently of monotonic host admission.
//!
//! Test cases include `application_order_can_have_reversed_receipts_without_refreshing_metadata`,
//! `future_receipts_and_regressing_admission_errors_preserve_state_and_barriers`,
//! `expiry_uses_required_observations_and_handles_clock_range_without_wrapping`. The file is
//! grouped under `crates/of_adapters/tests/venues/nasdaq` beside `itch_atomic_replay`,
//! `itch_buffered_recovery`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::*;

#[test]
fn application_order_can_have_reversed_receipts_without_refreshing_metadata() {
    let policy = Policy::new(
        &[C::TradingAction],
        NonZeroU64::new(100),
        Unknown::BlockObserved,
    );
    let mut owner = State::new(policy);
    owner.begin_generation(generation(1, 1), 100).unwrap();
    owner
        .admit_observed_payload(1, 10, 100, &directory(1, b"AAPL    "))
        .unwrap();
    owner
        .admit_observed_payload(2, 5, 100, &trading(1, b"AAPL    ", b'T'))
        .unwrap();
    let snapshot = owner.snapshot(1, 100);
    assert_eq!(snapshot.readiness(), Ready::Ready);
    assert_eq!(snapshot.directory().unwrap().provenance().received_ns(), 10);
    assert_eq!(
        snapshot
            .trading_action()
            .unwrap()
            .provenance()
            .received_ns(),
        5
    );
    assert_eq!(snapshot.freshness_deadline_ns(), Some(106));
    let barrier = owner.ready_barrier(1, 100).unwrap();
    assert_eq!(barrier.metadata_revision(), Some(2));
    owner
        .admit_observed_payload(3, 1, 101, &nonmetadata())
        .unwrap();
    assert_eq!(owner.snapshot(1, 105).freshness_deadline_ns(), Some(106));
    owner.validate_barrier(&barrier, 105).unwrap();
    assert_eq!(
        owner.snapshot(1, 106).readiness(),
        Ready::Stale(C::TradingAction)
    );
    assert!(owner.snapshot(1, 106).freshness_deadline_ns().is_none());
    // Existing callers can continue with the unchanged single-clock API.
    owner
        .admit_payload(4, 102, &trading(1, b"AAPL    ", b'T'))
        .unwrap();
    assert_eq!(owner.snapshot(1, 102).freshness_deadline_ns(), Some(111));
}

#[test]
fn future_receipts_and_regressing_admission_errors_preserve_state_and_barriers() {
    let mut owner = state(Policy::new(
        &[],
        NonZeroU64::new(20),
        Unknown::BlockObserved,
    ));
    let payload = directory(1, b"AAPL    ");
    owner.admit_observed_payload(1, 90, 100, &payload).unwrap();
    let before = owner.snapshot(1, 100);
    let barrier = owner.ready_barrier(1, 100).unwrap();
    assert!(matches!(
        owner.admit_observed_payload(2, 101, 100, &nonmetadata()),
        Err(Error::ObservationAfterAdmission)
    ));
    assert!(matches!(
        owner.admit_observed_payload(2, 1, 99, &nonmetadata()),
        Err(Error::ClockRegressed)
    ));
    assert!(matches!(
        owner.admit_observed_payload(2, 1, 100, b"?"),
        Err(Error::Decode(_))
    ));
    assert!(matches!(
        owner.admit_observed_payload(0, 1, 100, &nonmetadata()),
        Err(Error::StaleSequence)
    ));
    assert_eq!(owner.snapshot(1, 100), before);
    owner.validate_barrier(&barrier, 110).unwrap();
    assert_eq!(
        owner.admit_observed_payload(1, 99, 110, &payload).unwrap(),
        Update::Duplicate
    );
    assert_eq!(
        owner
            .snapshot(1, 110)
            .directory()
            .unwrap()
            .provenance()
            .received_ns(),
        90
    );
    assert_eq!(owner.snapshot(1, 110).freshness_deadline_ns(), Some(111));
    assert!(matches!(
        owner.validate_barrier(&barrier, 111),
        Err(Error::NotReady(Ready::Stale(C::Directory)))
    ));
}

#[test]
fn expiry_uses_required_observations_and_handles_clock_range_without_wrapping() {
    let mut owner = state(Policy::new(
        &[],
        NonZeroU64::new(10),
        Unknown::AllowOptional,
    ));
    owner
        .admit_observed_payload(1, 100, 100, &directory(1, b"AAPL    "))
        .unwrap();
    owner
        .admit_observed_payload(2, 0, 100, &trading(1, b"AAPL    ", b'T'))
        .unwrap();
    assert_eq!(owner.snapshot(1, 100).freshness_deadline_ns(), Some(111));
    let mut owner = state(Policy::new(
        &[],
        NonZeroU64::new(10),
        Unknown::BlockObserved,
    ));
    owner
        .admit_observed_payload(1, u64::MAX - 10, u64::MAX, &directory(1, b"AAPL    "))
        .unwrap();
    assert_eq!(owner.snapshot(1, u64::MAX).readiness(), Ready::Ready);
    assert_eq!(owner.snapshot(1, u64::MAX).freshness_deadline_ns(), None);
    let mut mixed = state(Policy::new(
        &[C::TradingAction],
        NonZeroU64::new(u64::MAX - 5),
        Unknown::BlockObserved,
    ));
    mixed
        .admit_observed_payload(1, 10, 10, &directory(1, b"AAPL    "))
        .unwrap();
    mixed
        .admit_observed_payload(2, 0, 10, &trading(1, b"AAPL    ", b'T'))
        .unwrap();
    assert_eq!(
        mixed.snapshot(1, 10).freshness_deadline_ns(),
        Some(u64::MAX - 4)
    );
    // No finite age policy is not itself permission or evidence of readiness.
    assert_eq!(
        state(Policy::default())
            .snapshot(1, 0)
            .freshness_deadline_ns(),
        None
    );
    let mut owner = state(Policy::new(&[], None, Unknown::BlockObserved));
    owner
        .admit_payload(1, 10, &directory(1, b"AAPL    "))
        .unwrap();
    assert_eq!(owner.snapshot(1, 10).readiness(), Ready::Ready);
    assert_eq!(owner.snapshot(1, 10).freshness_deadline_ns(), None);
}
