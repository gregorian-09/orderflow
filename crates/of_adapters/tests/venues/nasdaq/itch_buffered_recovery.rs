//! Tests bounded buffering and snapshot recovery for Nasdaq ITCH books.
//!
//! The cases exercise buffered event limits, snapshot/replay ordering, gap handling, and
//! publication only after the required recovery boundary is satisfied. They protect the recovery
//! state machine composed by the Nasdaq adapter and runtime bridge.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::decode_itch5;
use of_adapters::{
    ItchBufferedOrderBookRecovery, ItchBufferedRecoveryError, ItchBufferedReplayDecision,
    ItchGlimpseOrderSnapshot, ItchOrderBookRecoveryError, RecoveryError, RecoveryState,
    SequenceDomain,
};

#[path = "../../support/mod.rs"]
mod support;
use support::itch::{add, cancel, coordinator, order, state, RecoverySnapshot};

fn buffered(messages: usize, bytes: usize) -> ItchBufferedOrderBookRecovery {
    ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 8, messages, bytes).unwrap()
}

fn snapshot(sequence: u64, references: &[u64]) -> ItchGlimpseOrderSnapshot {
    let mut snapshot = ItchGlimpseOrderSnapshot::new(references.len().max(1)).unwrap();
    for reference in references {
        snapshot.push_payload(&add(*reference)).unwrap();
    }
    snapshot
        .push_payload(format!("G{sequence:020}").as_bytes())
        .unwrap();
    snapshot
}

#[derive(Debug, PartialEq, Eq)]
struct BufferedState {
    recovery: RecoverySnapshot,
    messages: usize,
    bytes: usize,
    front: Option<(u64, Vec<u8>)>,
}

fn observed(buffer: &ItchBufferedOrderBookRecovery) -> BufferedState {
    assert_eq!(
        buffer.retained_messages(),
        buffer.recovery().buffered_incrementals()
    );
    BufferedState {
        recovery: state(buffer.recovery()),
        messages: buffer.retained_messages(),
        bytes: buffer.retained_bytes(),
        front: buffer
            .front()
            .map(|(sequence, payload)| (sequence, payload.to_vec())),
    }
}

#[test]
fn gap_buffer_glimpse_overlap_and_duplicate_replay_match_a_clean_book() {
    let add42 = add(42);
    let cancel42 = cancel(42);
    let add43 = add(43);
    let total_bytes = add42.len() + 2 * cancel42.len() + add43.len();
    let mut buffer = buffered(4, total_bytes);
    buffer.mark_live(10).unwrap();
    buffer.observe_payload(11, &add(99)).unwrap();
    let mut receive = add42.clone();
    assert!(matches!(
        buffer.observe_payload(13, &receive).unwrap(),
        of_adapters::ItchOrderBookRecoveryDecision::Gap { .. }
    ));
    receive.fill(0xff);
    buffer.observe_payload(14, &cancel42).unwrap();
    buffer.observe_payload(14, &cancel42).unwrap();
    buffer.observe_payload(15, &add43).unwrap();
    assert_eq!(buffer.front(), Some((13, add42.as_slice())));
    assert_eq!(buffer.retained_messages(), 4);
    assert_eq!(buffer.retained_bytes(), total_bytes);
    buffer.request_snapshot().unwrap();
    let snapshot = snapshot(13, &[42]);
    buffer.install_snapshot(&snapshot).unwrap();
    let before = observed(&buffer);
    assert_eq!(
        buffer.observe_payload(16, b"malformed"),
        Err(ItchBufferedRecoveryError::ReplayInProgress)
    );
    assert_eq!(observed(&buffer), before);
    assert_eq!(
        buffer.complete_replay(),
        Err(ItchBufferedRecoveryError::Recovery(
            ItchOrderBookRecoveryError::Recovery(RecoveryError::ReplayPending { buffered: 4 })
        ))
    );
    assert_eq!(observed(&buffer), before);

    let mut remaining = total_bytes;
    for (sequence, length, discard) in [
        (13, add42.len(), true),
        (14, cancel42.len(), false),
        (14, cancel42.len(), true),
        (15, add43.len(), false),
    ] {
        let outcome = buffer.replay_next().unwrap().unwrap();
        match outcome {
            ItchBufferedReplayDecision::Discarded { sequence: actual } if discard => {
                assert_eq!(actual, sequence)
            }
            ItchBufferedReplayDecision::Replayed {
                sequence: actual,
                decision,
            } if !discard => {
                assert_eq!(actual, sequence);
                assert!(decision.is_applied());
            }
            other => panic!("unexpected replay outcome {other:?}"),
        }
        remaining -= length;
        assert_eq!(buffer.retained_bytes(), remaining);
        observed(&buffer); // Pending-count/storage conservation after every release.
        assert_eq!(buffer.recovery().state(), RecoveryState::Replaying);
    }
    assert_eq!(buffer.replay_next().unwrap(), None);
    assert_eq!(buffer.front(), None);
    buffer.complete_replay().unwrap();

    let mut clean = coordinator(4);
    snapshot.install_into(&mut clean).unwrap();
    clean.complete_replay().unwrap();
    clean
        .observe_message(14, &decode_itch5(&cancel42).unwrap())
        .unwrap();
    clean
        .observe_message(15, &decode_itch5(&add43).unwrap())
        .unwrap();
    assert_eq!(state(buffer.recovery()), state(&clean));
    assert_eq!(buffer.recovery().order_book().get(42), Some(&order(42, 75)));
    // A second gap reuses all reservations after the previous queue drained.
    buffer.observe_payload(17, &add(44)).unwrap();
    assert_eq!(buffer.front().unwrap().0, 17);
    assert_eq!(buffer.retained_messages(), 1);
    observed(&buffer);
}

#[test]
fn count_and_byte_overflow_preserve_entries_and_fail_closed_until_reset() {
    let first = add(42);
    let rejected = add(43);
    for (messages, bytes, expected) in [
        (
            1,
            first.len() + rejected.len(),
            ItchBufferedRecoveryError::MessageCapacityExceeded { capacity: 1 },
        ),
        (
            2,
            first.len(),
            ItchBufferedRecoveryError::ByteCapacityExceeded {
                capacity: first.len(),
                retained: first.len(),
                incoming: rejected.len(),
            },
        ),
    ] {
        let mut buffer = buffered(messages, bytes);
        buffer.observe_payload(11, &first).unwrap();
        assert_eq!(buffer.observe_payload(12, &rejected), Err(expected));
        assert_eq!(buffer.recovery().state(), RecoveryState::Failed);
        assert_eq!(buffer.front(), Some((11, first.as_slice())));
        assert_eq!(buffer.retained_bytes(), first.len());
        assert_eq!(buffer.retained_messages(), 1);
        assert_eq!(buffer.recovery().last_sequence(), None);
        assert!(buffer.recovery().order_book().is_empty());
        let failed = observed(&buffer);
        assert!(buffer.observe_payload(12, &rejected).is_err());
        assert!(buffer.install_snapshot(&snapshot(11, &[42])).is_err());
        assert!(buffer.mark_live(11).is_err());
        assert!(buffer.complete_replay().is_err());
        assert_eq!(observed(&buffer), failed);
        buffer.reset();
        assert_eq!(
            (buffer.max_retained_messages(), buffer.max_retained_bytes()),
            (messages, bytes)
        );
        assert_eq!(buffer.retained_messages(), 0);
        assert_eq!(buffer.retained_bytes(), 0);
        buffer.observe_payload(12, &rejected).unwrap();
        buffer.install_snapshot(&snapshot(12, &[43])).unwrap();
        assert_eq!(
            buffer.replay_next().unwrap(),
            Some(ItchBufferedReplayDecision::Discarded { sequence: 12 })
        );
        buffer.complete_replay().unwrap();
        assert_eq!(
            buffer.recovery().order_book().get(43),
            Some(&order(43, 100))
        );
    }
}

#[test]
fn live_admission_ignores_retention_budget_and_oversized_gap_closes_readiness() {
    let mut buffer = buffered(1, 1);
    buffer.mark_live(10).unwrap();
    buffer.observe_payload(11, &add(42)).unwrap();
    buffer.observe_payload(11, &add(42)).unwrap();
    buffer.observe_payload(10, &add(42)).unwrap();
    assert_eq!(buffer.retained_messages(), 0);
    assert_eq!(buffer.retained_bytes(), 0);
    let before = observed(&buffer);
    assert!(matches!(
        buffer.observe_payload(12, b"bad"),
        Err(ItchBufferedRecoveryError::Decode(_))
    ));
    assert!(matches!(
        buffer.observe_payload(12, &cancel(99)),
        Err(ItchBufferedRecoveryError::Recovery(
            ItchOrderBookRecoveryError::OrderBook(_)
        ))
    ));
    assert_eq!(observed(&buffer), before);
    let gap = add(43);
    assert_eq!(
        buffer.observe_payload(13, &gap),
        Err(ItchBufferedRecoveryError::ByteCapacityExceeded {
            capacity: 1,
            retained: 0,
            incoming: gap.len()
        })
    );
    assert_eq!(buffer.recovery().state(), RecoveryState::Failed);
    assert_eq!(buffer.recovery().last_sequence(), Some(11));
    assert_eq!(
        buffer.recovery().order_book().get(42),
        Some(&order(42, 100))
    );
    assert_eq!(buffer.front(), None);
    observed(&buffer);
}

#[test]
fn replay_gap_never_reorders_or_releases_entries_and_reset_starts_a_fresh_capture() {
    let mut buffer = buffered(2, 72);
    buffer.observe_payload(12, &add(42)).unwrap();
    buffer.observe_payload(11, &add(43)).unwrap();
    buffer.install_snapshot(&snapshot(10, &[])).unwrap();
    let before = observed(&buffer);
    for _ in 0..2 {
        assert_eq!(
            buffer.replay_next(),
            Err(ItchBufferedRecoveryError::ReplayNotContiguous {
                expected: Some(11),
                received: 12
            })
        );
        assert_eq!(observed(&buffer), before);
    }
    buffer.reset();
    buffer.observe_payload(11, &add(43)).unwrap();
    buffer.observe_payload(12, &add(42)).unwrap();
    buffer.install_snapshot(&snapshot(10, &[])).unwrap();
    for _ in 0..2 {
        assert!(
            matches!(buffer.replay_next().unwrap(), Some(ItchBufferedReplayDecision::Replayed { decision, .. }) if decision.is_applied())
        );
    }
    buffer.complete_replay().unwrap();
    assert_eq!(buffer.recovery().order_book().len(), 2);
    assert_eq!(buffer.retained_bytes(), 0);
    assert_eq!(buffer.retained_messages(), 0);
}

#[test]
fn rejected_book_transition_retains_front_for_retry_and_diagnosis() {
    let mut buffer = buffered(1, 23);
    let wire = cancel(99);
    buffer.observe_payload(11, &wire).unwrap();
    buffer.install_snapshot(&snapshot(10, &[])).unwrap();
    let before = observed(&buffer);
    for _ in 0..2 {
        assert!(matches!(
            buffer.replay_next(),
            Err(ItchBufferedRecoveryError::Recovery(
                ItchOrderBookRecoveryError::OrderBook(_)
            ))
        ));
        assert_eq!(observed(&buffer), before);
    }
    buffer.reset();
    buffer.observe_payload(11, &wire).unwrap();
    buffer.install_snapshot(&snapshot(10, &[99])).unwrap();
    assert!(
        matches!(buffer.replay_next().unwrap(), Some(ItchBufferedReplayDecision::Replayed { decision, .. }) if decision.is_applied())
    );
    buffer.complete_replay().unwrap();
    assert_eq!(buffer.recovery().order_book().get(99), Some(&order(99, 75)));
}

#[test]
fn malformed_input_and_invalid_snapshot_never_desynchronize_capture() {
    let mut buffer = ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 1, 1, 36).unwrap();
    let before = observed(&buffer);
    assert_eq!(
        buffer.replay_next(),
        Err(ItchBufferedRecoveryError::ReplayNotActive {
            state: RecoveryState::AwaitingSnapshot
        })
    );
    assert_eq!(observed(&buffer), before);
    buffer.observe_payload(11, &add(42)).unwrap();
    let before = observed(&buffer);
    assert!(matches!(
        buffer.observe_payload(12, b"bad"),
        Err(ItchBufferedRecoveryError::Decode(_))
    ));
    assert_eq!(observed(&buffer), before);
    let incomplete = ItchGlimpseOrderSnapshot::new(1).unwrap();
    assert!(buffer.install_snapshot(&incomplete).is_err());
    assert!(buffer.install_snapshot(&snapshot(11, &[42, 43])).is_err());
    assert_eq!(observed(&buffer), before);
    buffer.install_snapshot(&snapshot(11, &[42])).unwrap();
    buffer.replay_next().unwrap();
    buffer.complete_replay().unwrap();
    assert_eq!(
        buffer.recovery().order_book().get(42),
        Some(&order(42, 100))
    );
    assert_eq!(buffer.retained_messages(), 0);
    observed(&buffer);
}

#[test]
fn maximum_sequence_is_discarded_without_incrementing_or_underflowing() {
    let mut buffer = buffered(1, 36);
    buffer.observe_payload(u64::MAX, &add(42)).unwrap();
    buffer.install_snapshot(&snapshot(u64::MAX, &[42])).unwrap();
    assert_eq!(
        buffer.replay_next().unwrap(),
        Some(ItchBufferedReplayDecision::Discarded { sequence: u64::MAX })
    );
    assert_eq!(buffer.replay_next().unwrap(), None);
    buffer.complete_replay().unwrap();
    assert_eq!(buffer.recovery().next_expected(), None);
    assert_eq!(buffer.retained_bytes(), 0);
    observed(&buffer);
}

#[test]
fn impossible_reservations_and_zero_budgets_return_errors() {
    for (messages, bytes) in [(0, 36), (1, 0)] {
        assert!(matches!(
            ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 8, messages, bytes),
            Err(ItchBufferedRecoveryError::ZeroCapacity)
        ));
    }
    for (messages, bytes) in [(usize::MAX, 1), (1, usize::MAX)] {
        assert!(matches!(
            ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 8, messages, bytes),
            Err(ItchBufferedRecoveryError::BufferAllocationFailed)
        ));
    }
}
