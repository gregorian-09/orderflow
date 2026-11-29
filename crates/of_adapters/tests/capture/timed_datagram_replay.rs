//! Tests time-aware replay of captured UDP packets.
//!
//! The fixtures verify scheduled waits, late delivery, bursts, empty packets, end-of-file, stable
//! packet ordering, and payload preservation under bounded receives. This validates deterministic
//! timing behavior for capture replay; it does not model operating-system multicast scheduling.

use std::{error::Error as _, time::Duration};

use of_adapters::{
    CmeMdpChannelAdmission, CmeMdpChannelError, CmeMdpChannelSequencer, CmeMdpFeed, DatagramBatch,
    DatagramBatchLimits, TimedDatagramFixtureReplay, TimedDatagramReplayDecision as Decision,
    TimedDatagramReplayError as ReplayError,
};

fn batch<'batch, 'data>(packets: &'batch [&'data [u8]]) -> DatagramBatch<'batch, 'data> {
    DatagramBatch::new(packets, DatagramBatchLimits::new(16, 128, 2048).unwrap()).unwrap()
}

fn ns(value: u64) -> Duration {
    Duration::from_nanos(value)
}

#[test]
fn waits_bursts_empty_packets_late_delivery_and_eof_preserve_order_and_bytes() {
    let packets: &[&[u8]] = &[b"a", b"", b"bb", b"c"];
    let offsets = [ns(10), ns(10), ns(20), ns(50)];
    let mut replay = TimedDatagramFixtureReplay::new(batch(packets), &offsets).unwrap();
    let mut receive = [0xa5; 4];
    for elapsed in [ns(0), ns(9)] {
        assert_eq!(
            replay.poll_into(elapsed, &mut receive).unwrap(),
            Decision::Waiting {
                next_offset: ns(10)
            }
        );
        assert_eq!(receive, [0xa5; 4]);
        assert_eq!(replay.remaining(), 4);
    }
    assert_eq!(
        replay.poll_into(ns(10), &mut receive).unwrap(),
        Decision::Delivered {
            length: 1,
            offset: ns(10)
        }
    );
    assert_eq!(receive, [b'a', 0xa5, 0xa5, 0xa5]);
    assert_eq!(
        replay.poll_into(ns(10), &mut []).unwrap(),
        Decision::Delivered {
            length: 0,
            offset: ns(10)
        }
    );
    assert_eq!(
        replay.poll_into(ns(10), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: ns(20)
        }
    );
    assert_eq!(receive, [b'a', 0xa5, 0xa5, 0xa5]);
    assert_eq!(
        replay.poll_into(ns(30), &mut receive).unwrap(),
        Decision::Delivered {
            length: 2,
            offset: ns(20)
        }
    );
    assert_eq!(receive, [b'b', b'b', 0xa5, 0xa5]);
    assert_eq!(
        replay.poll_into(ns(30), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: ns(50)
        }
    );
    assert_eq!(
        replay.poll_into(ns(50), &mut receive).unwrap(),
        Decision::Delivered {
            length: 1,
            offset: ns(50)
        }
    );
    assert_eq!(receive, [b'c', b'b', 0xa5, 0xa5]);
    for elapsed in [ns(50), ns(80)] {
        assert_eq!(
            replay.poll_into(elapsed, &mut receive).unwrap(),
            Decision::EndOfInput
        );
        assert_eq!(receive, [b'c', b'b', 0xa5, 0xa5]);
        assert_eq!(replay.remaining(), 0);
        assert_eq!(replay.next_offset(), None);
    }
}

#[test]
fn schedule_validation_rejects_length_mismatches_and_first_reversed_offset() {
    let packets: &[&[u8]] = &[b"a", b"b", b"c"];
    for offsets in [&[ns(0), ns(1)][..], &[ns(0), ns(1), ns(2), ns(3)]] {
        assert_eq!(
            TimedDatagramFixtureReplay::new(batch(packets), offsets).unwrap_err(),
            ReplayError::ScheduleLength {
                datagrams: 3,
                offsets: offsets.len()
            }
        );
    }
    for (offsets, index) in [([ns(2), ns(1), ns(0)], 1), ([ns(0), ns(2), ns(1)], 2)] {
        assert_eq!(
            TimedDatagramFixtureReplay::new(batch(packets), &offsets).unwrap_err(),
            ReplayError::ReversedSchedule { index }
        );
    }
    // Equal offsets are valid bursts; constructor does not silently sort data.
    let offsets = [ns(1); 3];
    let mut replay = TimedDatagramFixtureReplay::new(batch(packets), &offsets).unwrap();
    let mut receive = [0];
    for expected in b"abc" {
        assert!(matches!(
            replay.poll_into(ns(1), &mut receive).unwrap(),
            Decision::Delivered { length: 1, .. }
        ));
        assert_eq!(receive, [*expected]);
    }
}

#[test]
fn buffer_failure_preserves_cursor_destination_and_clock_for_a_corrected_retry() {
    let offsets = [ns(100)];
    let mut replay = TimedDatagramFixtureReplay::new(batch(&[b"long"]), &offsets).unwrap();
    let mut receive = [0xa5; 6];
    assert_eq!(
        replay.poll_into(ns(50), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: ns(100)
        }
    );
    for available in 0..4 {
        let error = replay
            .poll_into(ns(200), &mut receive[..available])
            .unwrap_err();
        let ReplayError::Buffer(buffer) = error else {
            panic!("expected buffer rejection")
        };
        assert_eq!((buffer.required(), buffer.available()), (4, available));
        assert!(error.source().is_some());
        assert_eq!(receive, [0xa5; 6]);
        assert_eq!(replay.remaining(), 1);
        assert_eq!(replay.next_offset(), Some(ns(100)));
        assert_eq!(replay.last_elapsed(), Some(ns(50)));
    }
    // The failed sample at 200 must not invalidate a corrected earlier sample.
    assert_eq!(
        replay.poll_into(ns(99), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: ns(100)
        }
    );
    assert_eq!(
        replay.poll_into(ns(100), &mut receive).unwrap(),
        Decision::Delivered {
            length: 4,
            offset: ns(100)
        }
    );
    assert_eq!(&receive, b"long\xa5\xa5");
    assert_eq!(replay.last_elapsed(), Some(ns(100)));
}

#[test]
fn clock_regression_is_atomic_in_wait_delivery_and_eof_states_and_rewind_starts_a_new_origin() {
    let offsets = [ns(100), ns(200)];
    let mut replay = TimedDatagramFixtureReplay::new(batch(&[b"a", b"b"]), &offsets).unwrap();
    let mut receive = [0xa5; 2];
    for (elapsed, remaining) in [(ns(50), 2), (ns(100), 1), (ns(200), 0)] {
        replay.poll_into(elapsed, &mut receive).unwrap();
        let previous = receive;
        assert_eq!(
            replay.poll_into(elapsed - ns(1), &mut receive),
            Err(ReplayError::ClockRegression {
                previous: elapsed,
                received: elapsed - ns(1)
            })
        );
        assert_eq!(receive, previous);
        assert_eq!(replay.remaining(), remaining);
        assert_eq!(replay.last_elapsed(), Some(elapsed));
    }
    assert_eq!(
        replay.poll_into(ns(200), &mut receive).unwrap(),
        Decision::EndOfInput
    );
    let mut exhausted_clone = replay.clone();
    replay.rewind();
    assert_eq!(replay.last_elapsed(), None);
    assert_eq!(
        replay.poll_into(ns(0), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: ns(100)
        }
    );
    assert_eq!(
        exhausted_clone.poll_into(ns(200), &mut []).unwrap(),
        Decision::EndOfInput
    );
    let mut pending_clone = replay.clone();
    replay.poll_into(ns(100), &mut receive).unwrap();
    assert_eq!(pending_clone.remaining(), 2);
    assert_eq!(
        pending_clone.poll_into(ns(99), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: ns(100)
        }
    );
    assert_eq!(
        pending_clone.poll_into(ns(100), &mut receive).unwrap(),
        Decision::Delivered {
            length: 1,
            offset: ns(100)
        }
    );
}

#[test]
fn zero_and_maximum_duration_offsets_do_not_overflow_or_round_and_empty_input_is_stable() {
    let maximum = Duration::new(u64::MAX, 999_999_999);
    let offsets = [Duration::ZERO, maximum];
    let mut replay = TimedDatagramFixtureReplay::new(batch(&[b"", b"x"]), &offsets).unwrap();
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut []).unwrap(),
        Decision::Delivered {
            length: 0,
            offset: Duration::ZERO
        }
    );
    let mut receive = [0xa5];
    assert_eq!(
        replay.poll_into(maximum - ns(1), &mut receive).unwrap(),
        Decision::Waiting {
            next_offset: maximum
        }
    );
    assert_eq!(receive, [0xa5]);
    assert_eq!(
        replay.poll_into(maximum, &mut receive).unwrap(),
        Decision::Delivered {
            length: 1,
            offset: maximum
        }
    );
    assert_eq!(receive, *b"x");
    assert_eq!(
        replay.poll_into(maximum, &mut receive).unwrap(),
        Decision::EndOfInput
    );
    let mut empty = TimedDatagramFixtureReplay::new(batch(&[]), &[]).unwrap();
    for elapsed in [Duration::ZERO, maximum] {
        assert_eq!(
            empty.poll_into(elapsed, &mut receive).unwrap(),
            Decision::EndOfInput
        );
        assert_eq!(receive, *b"x");
    }
    empty.rewind();
    assert_eq!(
        empty.poll_into(Duration::ZERO, &mut []).unwrap(),
        Decision::EndOfInput
    );
}

#[test]
fn scheduled_replay_drives_cme_fault_admission_identically_for_punctual_and_late_hosts() {
    let mut first = vec![100, 0, 0, 0];
    first.extend_from_slice(&1_000_u64.to_le_bytes());
    first.extend_from_slice(&[11, 0, 2, 0, 7, 0, 9, 0, 1, 2, 3]);
    let mut after_gap = first.clone();
    after_gap[..4].copy_from_slice(&102_u32.to_le_bytes());
    let mut late = first.clone();
    late[..4].copy_from_slice(&101_u32.to_le_bytes());
    let packets: &[&[u8]] = &[&first, &first, b"bad", &after_gap, &late];
    let offsets = [ns(10), ns(10), ns(20), ns(30), ns(40)];
    let mut replay = TimedDatagramFixtureReplay::new(batch(packets), &offsets).unwrap();
    let mut receive = [0; 23];
    for lag in [Duration::ZERO, ns(100)] {
        let mut channel = CmeMdpChannelSequencer::new();
        assert_eq!(
            replay.poll_into(ns(0), &mut receive).unwrap(),
            Decision::Waiting {
                next_offset: ns(10)
            }
        );
        let mut outcomes = Vec::new();
        for offset in offsets {
            let Decision::Delivered {
                length,
                offset: scheduled,
            } = replay.poll_into(offset + lag, &mut receive).unwrap()
            else {
                panic!("packet is due")
            };
            assert_eq!(scheduled, offset);
            let outcome = match channel.admit_bytes(CmeMdpFeed::A, &receive[..length]) {
                Ok(CmeMdpChannelAdmission::First { packet }) => {
                    assert_eq!(packet.sequence(), 100);
                    "first"
                }
                Ok(CmeMdpChannelAdmission::Duplicate { sequence: 100, .. }) => "duplicate",
                Err(CmeMdpChannelError::Decode(_)) => {
                    assert_eq!(channel.next_sequence(), Some(101));
                    "malformed"
                }
                Ok(CmeMdpChannelAdmission::Gap {
                    expected: 101,
                    received: 102,
                    ..
                }) => "gap",
                Ok(CmeMdpChannelAdmission::AwaitingRecovery {
                    expected: 101,
                    received: 101,
                    ..
                }) => "blocked",
                other => panic!("unexpected admission: {other:?}"),
            };
            outcomes.push(outcome);
        }
        assert_eq!(
            outcomes,
            ["first", "duplicate", "malformed", "gap", "blocked"]
        );
        assert!(channel.recovery_required());
        assert_eq!(
            replay.poll_into(ns(40) + lag, &mut receive).unwrap(),
            Decision::EndOfInput
        );
        replay.rewind();
        assert!(channel.recovery_required()); // Only the replay cursor/clock were reset.
    }
}
