//! Tests fixed-deadline semantics for bounded recovery workflows.
//!
//! The cases pin exact expiry boundaries, ensure checks do not slide the deadline, and cover clocks
//! before the start instant and maximum-duration budgets. They protect the reusable recovery
//! deadline contract consumed by venue replay and runtime recovery orchestration.

use std::time::{Duration, Instant};

use of_adapters::{RecoveryDeadline, RecoveryDeadlineError};

#[test]
fn fixed_deadline_expires_at_exact_boundary_without_sliding_on_checks() {
    let start = Instant::now();
    assert_eq!(
        RecoveryDeadline::new(start, Duration::ZERO),
        Err(RecoveryDeadlineError::ZeroTimeout)
    );
    let deadline = RecoveryDeadline::new(start, Duration::from_nanos(10)).unwrap();
    let before = deadline;
    for elapsed in [0, 8, 3, 9] {
        deadline
            .check(start + Duration::from_nanos(elapsed))
            .unwrap();
    }
    for elapsed in [10, 11] {
        assert_eq!(
            deadline.check(start + Duration::from_nanos(elapsed)),
            Err(RecoveryDeadlineError::Expired {
                elapsed: Duration::from_nanos(elapsed),
                timeout: Duration::from_nanos(10),
            })
        );
        assert_eq!(deadline, before);
    }
}

#[test]
fn clock_before_start_is_rejected_and_maximum_budget_needs_no_instant_addition() {
    let now = Instant::now();
    let start = now + Duration::from_secs(1);
    let deadline = RecoveryDeadline::new(start, Duration::MAX).unwrap();
    assert_eq!(
        deadline.check(now),
        Err(RecoveryDeadlineError::ClockBeforeStart)
    );
    deadline.check(start + Duration::from_secs(1)).unwrap();
    assert_eq!(deadline.started_at(), start);
    assert_eq!(deadline.timeout(), Duration::MAX);
}

#[cfg(feature = "nasdaq_itch")]
#[path = "../support/mod.rs"]
mod support;

#[cfg(feature = "nasdaq_itch")]
mod itch {
    use super::support::itch::{add, cancel, coordinator, order, state};
    use super::*;
    use of_adapters::itch::decode_itch5;
    use of_adapters::{
        ItchBufferedOrderBookRecovery, ItchBufferedRecoveryError, ItchGlimpseOrderSnapshot,
        ItchOrder, RecoveryState, SequenceDomain,
    };

    fn buffered() -> ItchBufferedOrderBookRecovery {
        ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 8, 3, 128).unwrap()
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
    struct RetainedEvidence {
        boundary: Option<u64>,
        expected: Option<u64>,
        pending: usize,
        messages: usize,
        bytes: usize,
        front: Option<(u64, Vec<u8>)>,
        orders: Vec<ItchOrder>,
    }

    fn evidence(buffer: &ItchBufferedOrderBookRecovery) -> RetainedEvidence {
        RetainedEvidence {
            boundary: buffer.recovery().last_sequence(),
            expected: buffer.recovery().next_expected(),
            pending: buffer.recovery().buffered_incrementals(),
            messages: buffer.retained_messages(),
            bytes: buffer.retained_bytes(),
            front: buffer
                .front()
                .map(|(sequence, payload)| (sequence, payload.to_vec())),
            orders: buffer.recovery().order_book().iter().copied().collect(),
        }
    }

    #[test]
    fn timeout_closes_every_active_phase_without_losing_recovery_evidence() {
        let start = Instant::now();
        let timeout = Duration::from_secs(10);
        let deadline = RecoveryDeadline::new(start, timeout).unwrap();
        for phase in [
            RecoveryState::AwaitingSnapshot,
            RecoveryState::GapDetected,
            RecoveryState::Replaying,
        ] {
            let mut buffer = buffered();
            if phase == RecoveryState::AwaitingSnapshot {
                buffer.observe_payload(11, &add(42)).unwrap();
            } else {
                buffer.mark_live(10).unwrap();
                buffer.observe_payload(11, &add(99)).unwrap();
                buffer.observe_payload(13, &add(42)).unwrap();
                if phase == RecoveryState::Replaying {
                    buffer.observe_payload(14, &cancel(42)).unwrap();
                    buffer.install_snapshot(&snapshot(13, &[42])).unwrap();
                }
            }
            assert_eq!(buffer.recovery().state(), phase);
            let before = evidence(&buffer);
            buffer
                .check_recovery_deadline(&deadline, start + Duration::from_secs(9))
                .unwrap();
            assert_eq!(buffer.recovery().state(), phase);
            assert_eq!(evidence(&buffer), before);
            assert_eq!(
                buffer.check_recovery_deadline(&deadline, start + timeout),
                Err(ItchBufferedRecoveryError::Deadline(
                    RecoveryDeadlineError::Expired {
                        elapsed: timeout,
                        timeout
                    }
                ))
            );
            assert_eq!(buffer.recovery().state(), RecoveryState::Failed);
            assert_eq!(evidence(&buffer), before);
            assert!(buffer.complete_replay().is_err());
            assert!(buffer.replay_next().is_err());
            assert!(buffer.install_snapshot(&snapshot(13, &[42])).is_err());
            assert!(buffer.observe_payload(15, &add(43)).is_err());
            assert_eq!(
                buffer.check_recovery_deadline(&deadline, start),
                Err(ItchBufferedRecoveryError::RecoveryAlreadyFailed)
            );
            assert_eq!(evidence(&buffer), before);
        }
    }

    #[test]
    fn traffic_and_partial_replay_do_not_extend_deadline_and_reset_allows_a_new_attempt() {
        let start = Instant::now();
        let deadline = RecoveryDeadline::new(start, Duration::from_secs(10)).unwrap();
        let mut buffer = buffered();
        buffer.observe_payload(11, &add(42)).unwrap();
        buffer
            .check_recovery_deadline(&deadline, start + Duration::from_secs(1))
            .unwrap();
        buffer.observe_payload(12, &cancel(42)).unwrap();
        buffer
            .check_recovery_deadline(&deadline, start + Duration::from_secs(5))
            .unwrap();
        let snapshot = snapshot(10, &[]);
        buffer.install_snapshot(&snapshot).unwrap();
        buffer.replay_next().unwrap();
        assert_eq!(
            buffer.recovery().order_book().get(42),
            Some(&order(42, 100))
        );
        let before = evidence(&buffer);
        assert!(matches!(
            buffer.check_recovery_deadline(&deadline, start + Duration::from_secs(10)),
            Err(ItchBufferedRecoveryError::Deadline(
                RecoveryDeadlineError::Expired { .. }
            ))
        ));
        assert_eq!(buffer.recovery().state(), RecoveryState::Failed);
        assert_eq!(evidence(&buffer), before);
        assert_eq!(buffer.front().unwrap().0, 12);

        buffer.reset();
        let fresh_start = start + Duration::from_secs(20);
        let fresh = RecoveryDeadline::new(fresh_start, Duration::from_secs(10)).unwrap();
        buffer.observe_payload(11, &add(42)).unwrap();
        buffer.observe_payload(12, &cancel(42)).unwrap();
        buffer.install_snapshot(&snapshot).unwrap();
        buffer
            .check_recovery_deadline(&fresh, fresh_start + Duration::from_secs(1))
            .unwrap();
        for _ in 0..2 {
            buffer.replay_next().unwrap();
        }
        buffer
            .check_recovery_deadline(&fresh, fresh_start + Duration::from_secs(9))
            .unwrap();
        buffer.complete_replay().unwrap();
        let live = state(buffer.recovery());
        buffer
            .check_recovery_deadline(&deadline, start + Duration::from_secs(100))
            .unwrap();
        assert_eq!(state(buffer.recovery()), live);

        let mut clean = coordinator(2);
        snapshot.install_into(&mut clean).unwrap();
        clean.complete_replay().unwrap();
        clean
            .observe_message(11, &decode_itch5(&add(42)).unwrap())
            .unwrap();
        clean
            .observe_message(12, &decode_itch5(&cancel(42)).unwrap())
            .unwrap();
        assert_eq!(state(buffer.recovery()), state(&clean));
    }

    #[test]
    fn invalid_clock_is_atomic_and_empty_replay_still_needs_a_timely_completion() {
        let now = Instant::now();
        let start = now + Duration::from_secs(1);
        let deadline = RecoveryDeadline::new(start, Duration::from_secs(1)).unwrap();
        let mut buffer = buffered();
        let before = state(buffer.recovery());
        assert_eq!(
            buffer.check_recovery_deadline(&deadline, now),
            Err(ItchBufferedRecoveryError::Deadline(
                RecoveryDeadlineError::ClockBeforeStart
            ))
        );
        assert_eq!(state(buffer.recovery()), before);
        assert_eq!(buffer.retained_messages(), 0);
        buffer.install_snapshot(&snapshot(10, &[])).unwrap();
        assert_eq!(buffer.replay_next().unwrap(), None);
        assert!(matches!(
            buffer.check_recovery_deadline(&deadline, start + Duration::from_secs(1)),
            Err(ItchBufferedRecoveryError::Deadline(
                RecoveryDeadlineError::Expired { .. }
            ))
        ));
        assert!(buffer.complete_replay().is_err());
        assert_eq!(buffer.recovery().state(), RecoveryState::Failed);
        assert_eq!(buffer.recovery().last_sequence(), Some(10));
    }

    #[test]
    fn deadline_checks_cannot_clear_a_prior_capacity_failure() {
        let mut buffer =
            ItchBufferedOrderBookRecovery::new(SequenceDomain::Channel, 8, 1, 36).unwrap();
        buffer.observe_payload(11, &add(42)).unwrap();
        assert!(buffer.observe_payload(12, &add(43)).is_err());
        let before = evidence(&buffer);
        let start = Instant::now();
        let deadline = RecoveryDeadline::new(start, Duration::from_secs(1)).unwrap();
        assert_eq!(
            buffer.check_recovery_deadline(&deadline, start),
            Err(ItchBufferedRecoveryError::RecoveryAlreadyFailed)
        );
        assert_eq!(buffer.recovery().state(), RecoveryState::Failed);
        assert_eq!(evidence(&buffer), before);
    }
}
