#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::decode_itch5;
use of_adapters::{
    ItchOrder, ItchOrderBookRecovery, ItchOrderBookRecoveryDecision, ItchOrderBookRecoveryError,
    RecoveryError, RecoveryOperation, RecoveryState, SequenceDomain,
};

fn add(reference: u64) -> Vec<u8> {
    let mut wire = vec![0; 11];
    wire[0] = b'A';
    wire[2] = 1; // Stock locate 1, big endian.
    wire.extend_from_slice(&reference.to_be_bytes());
    wire.push(b'B');
    wire.extend_from_slice(&100_u32.to_be_bytes());
    wire.extend_from_slice(b"AAPL    ");
    wire.extend_from_slice(&100_000_u32.to_be_bytes());
    wire
}

fn cancel(reference: u64) -> Vec<u8> {
    let mut wire = vec![0; 11];
    wire[0] = b'X';
    wire[2] = 1;
    wire.extend_from_slice(&reference.to_be_bytes());
    wire.extend_from_slice(&25_u32.to_be_bytes());
    wire
}

fn order(reference: u64, shares: u32) -> ItchOrder {
    ItchOrder {
        order_reference_number: reference,
        stock_locate: 1,
        buy_sell_indicator: b'B',
        shares,
        stock: *b"AAPL    ",
        price: 100_000,
        attribution: [b' '; 4],
        has_attribution: false,
    }
}

fn coordinator(capacity: usize) -> ItchOrderBookRecovery {
    ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, capacity).unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct RecoverySnapshot {
    state: RecoveryState,
    last_sequence: Option<u64>,
    next_expected: Option<u64>,
    pending: usize,
    orders: Vec<ItchOrder>,
}

fn state(recovery: &ItchOrderBookRecovery) -> RecoverySnapshot {
    RecoverySnapshot {
        state: recovery.state(),
        last_sequence: recovery.last_sequence(),
        next_expected: recovery.next_expected(),
        pending: recovery.buffered_incrementals(),
        orders: recovery.order_book().iter().copied().collect(),
    }
}

#[test]
fn newer_snapshot_discards_covered_add_and_cancel_without_reapplying_them() {
    let mut recovery = coordinator(3);
    let wires = [add(42), cancel(42), add(43)];
    for (sequence, wire) in (11..=13).zip(&wires) {
        assert!(matches!(
            recovery
                .observe_message(sequence, &decode_itch5(wire).unwrap())
                .unwrap(),
            ItchOrderBookRecoveryDecision::Buffered { .. }
        ));
    }
    recovery.install_snapshot(12, &[order(42, 75)]).unwrap();
    let before = state(&recovery);
    assert_eq!(
        recovery.discard_replayed(13),
        Err(ItchOrderBookRecoveryError::UncoveredReplaySequence { sequence: 13 })
    );
    assert_eq!(state(&recovery), before);
    assert_eq!(
        recovery.complete_replay(),
        Err(ItchOrderBookRecoveryError::Recovery(
            RecoveryError::ReplayPending { buffered: 3 }
        ))
    );

    for sequence in [11, 12] {
        recovery.discard_replayed(sequence).unwrap();
        assert_eq!(recovery.order_book().get(42), Some(&order(42, 75)));
        assert_eq!(recovery.last_sequence(), Some(12));
        assert_eq!(recovery.state(), RecoveryState::Replaying);
    }
    assert_eq!(recovery.buffered_incrementals(), 1);
    assert!(recovery
        .observe_message(13, &decode_itch5(&wires[2]).unwrap())
        .unwrap()
        .is_applied());
    recovery.complete_replay().unwrap();
    assert_eq!(recovery.state(), RecoveryState::Live);
    assert_eq!(recovery.order_book().len(), 2);
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 75)));
    assert_eq!(recovery.order_book().get(43), Some(&order(43, 100)));
}

#[test]
fn post_gap_snapshot_overlap_can_finish_replay_and_resume_live_updates() {
    let mut recovery = coordinator(2);
    recovery.mark_live(10).unwrap();
    let add42 = add(42);
    let cancel42 = cancel(42);
    assert!(matches!(
        recovery
            .observe_message(12, &decode_itch5(&add42).unwrap())
            .unwrap(),
        ItchOrderBookRecoveryDecision::Gap {
            expected: 11,
            received: 12,
            buffered: 1
        }
    ));
    recovery
        .observe_message(13, &decode_itch5(&cancel42).unwrap())
        .unwrap();
    recovery.request_snapshot().unwrap();
    recovery.install_snapshot(12, &[order(42, 100)]).unwrap();
    recovery.discard_replayed(12).unwrap();
    assert_eq!(recovery.buffered_incrementals(), 1);
    assert!(recovery
        .observe_message(13, &decode_itch5(&cancel42).unwrap())
        .unwrap()
        .is_applied());
    recovery.complete_replay().unwrap();
    assert!(recovery
        .observe_message(14, &decode_itch5(&cancel42).unwrap())
        .unwrap()
        .is_applied());
    assert_eq!(recovery.last_sequence(), Some(14));
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 50)));
}

#[test]
fn duplicate_of_an_applied_replay_entry_decrements_only_its_pending_count() {
    let mut recovery = coordinator(3);
    let wire = add(42);
    let message = decode_itch5(&wire).unwrap();
    for _ in 0..2 {
        recovery.observe_message(11, &message).unwrap();
    }
    let second_wire = add(43);
    let second = decode_itch5(&second_wire).unwrap();
    recovery.observe_message(12, &second).unwrap();
    recovery.install_snapshot(10, &[]).unwrap();
    assert!(recovery.observe_message(11, &message).unwrap().is_applied());
    assert_eq!(recovery.buffered_incrementals(), 2);
    assert!(matches!(
        recovery.observe_message(11, &message).unwrap(),
        ItchOrderBookRecoveryDecision::Duplicate { last: 11 }
    ));
    assert_eq!(recovery.buffered_incrementals(), 2);
    recovery.discard_replayed(11).unwrap();
    assert_eq!(recovery.buffered_incrementals(), 1);
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 100)));
    assert!(recovery.observe_message(12, &second).unwrap().is_applied());
    recovery.complete_replay().unwrap();
    assert_eq!(recovery.order_book().len(), 2);
}

#[test]
fn discard_rejects_every_non_replay_state_without_mutation() {
    let wire = add(42);
    let message = decode_itch5(&wire).unwrap();
    let awaiting = coordinator(1);
    let mut live = coordinator(1);
    live.mark_live(10).unwrap();
    let mut gap = coordinator(1);
    gap.mark_live(10).unwrap();
    gap.observe_message(12, &message).unwrap();
    let mut failed = coordinator(1);
    failed.observe_message(11, &message).unwrap();
    assert!(failed.observe_message(12, &message).is_err());
    assert_eq!(failed.state(), RecoveryState::Failed);
    for mut recovery in [awaiting, live, gap, failed] {
        let before = state(&recovery);
        assert_eq!(
            recovery.discard_replayed(0),
            Err(ItchOrderBookRecoveryError::Recovery(
                RecoveryError::InvalidTransition {
                    state: recovery.state(),
                    operation: RecoveryOperation::DiscardReplay
                }
            ))
        );
        assert_eq!(state(&recovery), before);
    }
}

#[test]
fn maximum_sequence_is_covered_and_extra_discards_cannot_underflow_the_barrier() {
    let mut recovery = coordinator(1);
    let wire = add(42);
    recovery
        .observe_message(u64::MAX, &decode_itch5(&wire).unwrap())
        .unwrap();
    recovery
        .install_snapshot(u64::MAX, &[order(42, 100)])
        .unwrap();
    recovery.discard_replayed(u64::MAX).unwrap();
    let before = state(&recovery);
    assert_eq!(
        recovery.discard_replayed(u64::MAX),
        Err(ItchOrderBookRecoveryError::Recovery(
            RecoveryError::NoBufferedReplay
        ))
    );
    assert_eq!(state(&recovery), before);
    assert_eq!(recovery.state(), RecoveryState::Replaying);
    recovery.complete_replay().unwrap();
    assert_eq!(recovery.last_sequence(), Some(u64::MAX));
    assert_eq!(recovery.next_expected(), None);
}
