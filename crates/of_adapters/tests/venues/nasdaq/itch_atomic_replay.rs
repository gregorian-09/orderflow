//! Tests transactional replay of Nasdaq ITCH events into recovered state.
//!
//! Valid replay batches publish as a coherent result, while malformed or late failures preserve the
//! prior visible book and prevent a successful prefix from being mistaken for complete recovery.
//! The buffered recovery service uses this behavior before readiness is restored.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::{
    ItchBufferedOrderBookRecovery, ItchBufferedRecoveryError as Error, ItchGlimpseOrderSnapshot,
    ItchOrderBookRecovery, RecoveryDeadline, RecoveryState, SequenceDomain,
};
use std::time::{Duration, Instant};

#[path = "../../support/mod.rs"]
mod support;
use support::itch::{add, cancel, coordinator, order, state, RecoverySnapshot};

fn owner() -> ItchBufferedOrderBookRecovery {
    ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 8, 16, 1024).unwrap()
}

fn sealed(sequence: u64, references: &[u64]) -> ItchGlimpseOrderSnapshot {
    let mut snapshot = ItchGlimpseOrderSnapshot::new(8).unwrap();
    for reference in references {
        snapshot.push_payload(&add(*reference)).unwrap();
    }
    snapshot
        .push_payload(format!("G{sequence:020}").as_bytes())
        .unwrap();
    snapshot
}

#[derive(Debug, PartialEq, Eq)]
struct Captured {
    recovery: RecoverySnapshot,
    count: usize,
    bytes: usize,
    front: Option<(u64, Vec<u8>)>,
}

fn captured(owner: &ItchBufferedOrderBookRecovery) -> Captured {
    Captured {
        recovery: state(owner.recovery()),
        count: owner.retained_messages(),
        bytes: owner.retained_bytes(),
        front: owner.front().map(|(seq, bytes)| (seq, bytes.to_vec())),
    }
}

#[test]
fn snapshot_overlap_discards_covered_lifecycles_and_publishes_complete_tail() {
    let mut owner = owner();
    owner.observe_payload(11, &add(42)).unwrap();
    owner.observe_payload(12, &cancel(42)).unwrap();
    owner.observe_payload(13, &add(43)).unwrap();
    owner.observe_payload(14, &cancel(43)).unwrap();
    let mut scratch = coordinator(16);
    owner
        .install_snapshot_replay(&sealed(12, &[42]), &mut scratch)
        .unwrap();
    assert_eq!(owner.recovery().state(), RecoveryState::Live);
    assert_eq!(owner.recovery().last_sequence(), Some(14));
    assert_eq!(owner.recovery().buffered_incrementals(), 0);
    assert_eq!(owner.recovery().order_book().get(42), Some(&order(42, 100)));
    assert_eq!(owner.recovery().order_book().get(43), Some(&order(43, 75)));
    assert_eq!((owner.retained_messages(), owner.retained_bytes()), (0, 0));
    owner.observe_payload(15, &cancel(42)).unwrap();
    assert_eq!(owner.recovery().order_book().get(42), Some(&order(42, 75)));
}

#[test]
fn late_book_failure_keeps_original_queue_and_allows_corrected_snapshot_retry() {
    let mut owner = owner();
    owner.observe_payload(11, &add(2)).unwrap();
    owner.observe_payload(12, &cancel(999)).unwrap();
    let before = captured(&owner);
    let mut scratch = coordinator(16);
    for _ in 0..3 {
        assert!(matches!(
            owner.install_snapshot_replay(&sealed(10, &[1]), &mut scratch),
            Err(Error::Recovery(_))
        ));
        assert_eq!(captured(&owner), before);
    }
    owner
        .install_snapshot_replay(&sealed(10, &[1, 999]), &mut scratch)
        .unwrap();
    assert_eq!(owner.recovery().order_book().len(), 3);
    assert_eq!(owner.recovery().order_book().get(2), Some(&order(2, 100)));
    assert_eq!(
        owner.recovery().order_book().get(999),
        Some(&order(999, 75))
    );
    assert_eq!(owner.recovery().last_sequence(), Some(12));
}

#[test]
fn replay_gap_does_not_publish_prefix_and_a_newer_snapshot_can_cover_it() {
    let mut owner = owner();
    owner.observe_payload(11, &add(1)).unwrap();
    owner.observe_payload(13, &add(3)).unwrap();
    let before = captured(&owner);
    let mut scratch = coordinator(16);
    assert_eq!(
        owner.install_snapshot_replay(&sealed(10, &[]), &mut scratch),
        Err(Error::ReplayNotContiguous {
            expected: Some(12),
            received: 13
        })
    );
    assert_eq!(captured(&owner), before);
    owner
        .install_snapshot_replay(&sealed(13, &[1, 3]), &mut scratch)
        .unwrap();
    assert_eq!(owner.recovery().last_sequence(), Some(13));
    assert_eq!(owner.recovery().order_book().len(), 2);
}

#[test]
fn capacity_failure_after_eight_successful_updates_preserves_empty_published_book() {
    let mut owner = owner();
    for i in 1..=9 {
        owner.observe_payload(10 + i, &add(i)).unwrap();
    }
    let before = captured(&owner);
    assert!(matches!(
        owner.install_snapshot_replay(&sealed(10, &[]), &mut coordinator(16)),
        Err(Error::Recovery(_))
    ));
    assert_eq!(captured(&owner), before);
    assert!(owner.recovery().order_book().is_empty());
}

#[test]
fn scratch_domain_order_capacity_and_replay_limit_must_match() {
    let mut owner = owner();
    owner.observe_payload(11, &add(1)).unwrap();
    let before = captured(&owner);
    for (domain, orders, retained) in [
        (SequenceDomain::Message, 8, 16),
        (SequenceDomain::Channel, 16, 16),
        (SequenceDomain::Channel, 8, 8),
    ] {
        let mut scratch = ItchOrderBookRecovery::new(domain, orders, retained).unwrap();
        let scratch_before = state(&scratch);
        assert_eq!(
            owner.install_snapshot_replay(&sealed(10, &[]), &mut scratch),
            Err(Error::IncompatibleReplayScratch)
        );
        assert_eq!(captured(&owner), before);
        assert_eq!(state(&scratch), scratch_before);
    }
}

#[test]
fn unsealed_snapshot_does_not_consume_retention_and_scratch_can_be_reused() {
    let mut owner = owner();
    owner.observe_payload(11, &add(1)).unwrap();
    let before = captured(&owner);
    let mut snapshot = ItchGlimpseOrderSnapshot::new(8).unwrap();
    let mut scratch = coordinator(16);
    assert!(matches!(
        owner.install_snapshot_replay(&snapshot, &mut scratch),
        Err(Error::Snapshot(_))
    ));
    assert_eq!(captured(&owner), before);
    snapshot.push_payload(b"G00000000000000000010").unwrap();
    owner
        .install_snapshot_replay(&snapshot, &mut scratch)
        .unwrap();
    assert_eq!(snapshot.snapshot_sequence(), Some(10));
    assert_eq!(owner.recovery().order_book().get(1), Some(&order(1, 100)));
}

#[test]
fn repeated_generations_reuse_scratch_without_leaking_old_orders_or_capacity() {
    let mut owner = owner();
    let mut scratch = coordinator(16);
    for generation in 1..=40 {
        owner.reset();
        owner.observe_payload(11, &add(generation)).unwrap();
        owner.observe_payload(12, &cancel(generation)).unwrap();
        owner
            .install_snapshot_replay(&sealed(10, &[]), &mut scratch)
            .unwrap();
        assert_eq!(owner.recovery().order_book().len(), 1);
        assert_eq!(
            owner.recovery().order_book().get(generation),
            Some(&order(generation, 75))
        );
        assert_eq!(owner.recovery().order_book().capacity(), 8);
        assert_eq!(
            (owner.max_retained_messages(), owner.max_retained_bytes()),
            (16, 1024)
        );
    }
}

#[test]
fn live_and_failed_owners_cannot_bypass_the_recovery_lifecycle() {
    let mut owner = owner();
    let mut scratch = coordinator(16);
    owner.mark_live(10).unwrap();
    owner.observe_payload(11, &add(1)).unwrap();
    let live = captured(&owner);
    assert!(owner
        .install_snapshot_replay(&sealed(11, &[]), &mut scratch)
        .is_err());
    assert_eq!(captured(&owner), live);
    owner.observe_payload(13, &add(3)).unwrap();
    let start = Instant::now();
    let deadline = RecoveryDeadline::new(start, Duration::from_secs(1)).unwrap();
    owner
        .check_recovery_deadline(&deadline, start + Duration::from_secs(1))
        .unwrap_err();
    let failed = captured(&owner);
    assert!(owner
        .install_snapshot_replay(&sealed(13, &[1, 3]), &mut scratch)
        .is_err());
    assert_eq!(captured(&owner), failed);
    assert_eq!(owner.recovery().state(), RecoveryState::Failed);
}

#[test]
fn post_gap_snapshot_replaces_old_book_only_after_complete_replay() {
    let mut owner = owner();
    let mut scratch = coordinator(16);
    owner.mark_live(10).unwrap();
    owner.observe_payload(11, &add(1)).unwrap();
    owner.observe_payload(13, &add(3)).unwrap();
    owner.observe_payload(14, &cancel(3)).unwrap();
    owner.request_snapshot().unwrap();
    owner
        .install_snapshot_replay(&sealed(12, &[2]), &mut scratch)
        .unwrap();
    assert_eq!(owner.recovery().state(), RecoveryState::Live);
    assert_eq!(owner.recovery().order_book().len(), 2);
    assert!(owner.recovery().order_book().get(1).is_none());
    assert_eq!(owner.recovery().order_book().get(2), Some(&order(2, 100)));
    assert_eq!(owner.recovery().order_book().get(3), Some(&order(3, 75)));
    assert_eq!(owner.recovery().last_sequence(), Some(14));
}
