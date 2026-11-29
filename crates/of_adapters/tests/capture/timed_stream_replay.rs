//! Tests timed replay of stream chunks through partial reads.
//!
//! The tests verify offsets, ordering, wait/burst behavior, late delivery, and retry after
//! destination or clock errors without losing the partial-read cursor. These guarantees let
//! deterministic stream fixtures reproduce transport timing while remaining independent of sockets.

use std::{error::Error as _, time::Duration};

use of_adapters::{
    DatagramBatch, DatagramBatchLimits, StreamReplayBufferError, TimedStreamFixtureReplay,
    TimedStreamReplayDecision as Decision, TimedStreamReplayError as ReplayError,
};

fn batch<'a, 'b>(chunks: &'a [&'b [u8]]) -> DatagramBatch<'a, 'b> {
    DatagramBatch::new(chunks, DatagramBatchLimits::new(16, 64, 256).unwrap()).unwrap()
}

fn ns(value: u64) -> Duration {
    Duration::from_nanos(value)
}

#[test]
fn partial_reads_keep_offsets_and_order_through_waits_bursts_and_late_delivery() {
    let chunks: &[&[u8]] = &[b"abc", b"", b"de", b"f"];
    let offsets = [ns(10), ns(10), ns(20), ns(50)];
    let mut replay = TimedStreamFixtureReplay::new(batch(chunks), &offsets).unwrap();
    let mut receive = [0xa5; 2];
    for elapsed in [ns(0), ns(9)] {
        assert_eq!(
            replay.poll_into(elapsed, &mut receive),
            Ok(Decision::Waiting {
                next_offset: ns(10)
            })
        );
        assert_eq!(receive, [0xa5; 2]);
        assert_eq!(replay.remaining_bytes(), 6);
    }
    for (elapsed, offset, bytes, chunks_left, bytes_left) in [
        (ns(10), ns(10), &b"ab"[..], 4, 4),
        (ns(15), ns(10), &b"c"[..], 3, 3),
        (ns(15), ns(10), &b""[..], 2, 3),
        (ns(30), ns(20), &b"de"[..], 1, 1),
        (ns(60), ns(50), &b"f"[..], 0, 0),
    ] {
        receive.fill(0xa5);
        assert_eq!(
            replay.poll_into(elapsed, &mut receive),
            Ok(Decision::Delivered {
                length: bytes.len(),
                offset
            })
        );
        assert_eq!(&receive[..bytes.len()], bytes);
        assert!(receive[bytes.len()..].iter().all(|byte| *byte == 0xa5));
        assert_eq!(replay.remaining_chunks(), chunks_left);
        assert_eq!(replay.remaining_bytes(), bytes_left);
        assert_eq!(
            replay.next_offset(),
            offsets.get(offsets.len() - chunks_left).copied()
        );
        assert_eq!(replay.last_elapsed(), Some(elapsed));
    }
    for elapsed in [ns(60), ns(100)] {
        receive.fill(0xa5);
        assert_eq!(
            replay.poll_into(elapsed, &mut receive),
            Ok(Decision::EndOfInput)
        );
        assert_eq!(receive, [0xa5; 2]);
        assert_eq!(replay.last_elapsed(), Some(elapsed));
    }
}

#[test]
fn errors_preserve_partial_cursor_destination_and_clock_for_corrected_retries() {
    let chunks: &[&[u8]] = &[b"abc"];
    let offsets = [ns(10)];
    let mut replay = TimedStreamFixtureReplay::new(batch(chunks), &offsets).unwrap();
    let mut receive = [0xa5; 2];
    assert_eq!(
        replay.poll_into(ns(5), &mut []),
        Ok(Decision::Waiting {
            next_offset: ns(10)
        })
    );
    for elapsed in [ns(100), ns(10)] {
        let error = replay.poll_into(elapsed, &mut []).unwrap_err();
        assert_eq!(error, ReplayError::Buffer(StreamReplayBufferError));
        assert!(error.source().is_some());
        assert_eq!(replay.remaining_bytes(), 3);
        assert_eq!(replay.last_elapsed(), Some(ns(5)));
    }
    assert_eq!(
        replay.poll_into(ns(10), &mut receive),
        Ok(Decision::Delivered {
            length: 2,
            offset: ns(10)
        })
    );
    assert_eq!(receive, *b"ab");
    assert_eq!(
        replay.poll_into(ns(100), &mut []),
        Err(ReplayError::Buffer(StreamReplayBufferError))
    );
    for destination_len in [0, 2] {
        assert_eq!(
            replay.poll_into(ns(9), &mut receive[..destination_len]),
            Err(ReplayError::ClockRegression {
                previous: ns(10),
                received: ns(9)
            })
        );
        assert_eq!(receive, *b"ab");
        assert_eq!(replay.last_elapsed(), Some(ns(10)));
        assert_eq!(replay.remaining_chunks(), 1);
        assert_eq!(replay.remaining_bytes(), 1);
        assert_eq!(replay.next_offset(), Some(ns(10)));
    }
    assert_eq!(
        replay.poll_into(ns(10), &mut receive),
        Ok(Decision::Delivered {
            length: 1,
            offset: ns(10)
        })
    );
    assert_eq!(receive, *b"cb");
    assert_eq!(
        replay.poll_into(ns(20), &mut receive),
        Ok(Decision::EndOfInput)
    );
    assert_eq!(
        replay.poll_into(ns(19), &mut receive),
        Err(ReplayError::ClockRegression {
            previous: ns(20),
            received: ns(19)
        })
    );
    assert_eq!(receive, *b"cb");
    assert_eq!(replay.last_elapsed(), Some(ns(20)));
}

#[test]
fn schedule_validation_rejects_mismatch_and_reports_first_regression() {
    let chunks: &[&[u8]] = &[b"a", b"b", b"c"];
    for offsets in [&[ns(0), ns(1)][..], &[ns(0), ns(1), ns(2), ns(3)]] {
        assert_eq!(
            TimedStreamFixtureReplay::new(batch(chunks), offsets).unwrap_err(),
            ReplayError::ScheduleLength {
                chunks: 3,
                offsets: offsets.len()
            }
        );
    }
    for (offsets, index) in [([ns(2), ns(1), ns(0)], 1), ([ns(0), ns(2), ns(1)], 2)] {
        assert_eq!(
            TimedStreamFixtureReplay::new(batch(chunks), &offsets).unwrap_err(),
            ReplayError::ReversedSchedule { index }
        );
    }
    assert_eq!(
        TimedStreamFixtureReplay::new(batch(&[]), &[ns(0)]).unwrap_err(),
        ReplayError::ScheduleLength {
            chunks: 0,
            offsets: 1
        }
    );
}

#[test]
fn empty_input_empty_chunks_and_full_duration_range_have_distinct_outcomes() {
    let mut empty = TimedStreamFixtureReplay::new(batch(&[]), &[]).unwrap();
    assert_eq!(empty.last_elapsed(), None);
    assert_eq!(
        empty.poll_into(Duration::MAX, &mut []),
        Ok(Decision::EndOfInput)
    );
    empty.rewind();
    assert_eq!(
        empty.poll_into(Duration::ZERO, &mut []),
        Ok(Decision::EndOfInput)
    );

    let chunks: &[&[u8]] = &[b"", b"x", b""];
    let offsets = [Duration::ZERO, Duration::MAX, Duration::MAX];
    let mut replay = TimedStreamFixtureReplay::new(batch(chunks), &offsets).unwrap();
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut []),
        Ok(Decision::Delivered {
            length: 0,
            offset: Duration::ZERO
        })
    );
    assert_eq!(
        replay.poll_into(Duration::MAX - ns(1), &mut []),
        Ok(Decision::Waiting {
            next_offset: Duration::MAX
        })
    );
    let mut receive = [0];
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut receive),
        Ok(Decision::Delivered {
            length: 1,
            offset: Duration::MAX
        })
    );
    assert_eq!(receive, *b"x");
    assert_eq!(replay.remaining_bytes(), 0);
    assert_eq!(replay.remaining_chunks(), 1);
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut []),
        Ok(Decision::Delivered {
            length: 0,
            offset: Duration::MAX
        })
    );
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut []),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn clone_retains_partial_position_and_clock_while_rewind_starts_a_new_origin() {
    let chunks: &[&[u8]] = &[b"abc"];
    let offsets = [ns(10)];
    let mut replay = TimedStreamFixtureReplay::new(batch(chunks), &offsets).unwrap();
    assert!(matches!(
        replay.poll_into(ns(20), &mut [0; 2]),
        Ok(Decision::Delivered { length: 2, .. })
    ));
    let mut cloned = replay.clone();
    replay.rewind();
    assert_eq!(replay.last_elapsed(), None);
    assert_eq!(replay.remaining_bytes(), 3);
    assert_eq!(
        replay.poll_into(ns(0), &mut []),
        Ok(Decision::Waiting {
            next_offset: ns(10)
        })
    );
    let mut receive = [0; 8];
    assert_eq!(
        cloned.poll_into(ns(10), &mut receive),
        Err(ReplayError::ClockRegression {
            previous: ns(20),
            received: ns(10)
        })
    );
    assert_eq!(
        cloned.poll_into(ns(20), &mut receive),
        Ok(Decision::Delivered {
            length: 1,
            offset: ns(10)
        })
    );
    assert_eq!(receive[0], b'c');
    assert_eq!(
        replay.poll_into(ns(10), &mut receive),
        Ok(Decision::Delivered {
            length: 3,
            offset: ns(10)
        })
    );
    assert_eq!(&receive[..3], b"abc");
    assert_eq!(cloned.remaining_bytes(), 0);
    assert_eq!(cloned.last_elapsed(), Some(ns(20)));
}

#[cfg(feature = "soupbintcp")]
#[test]
fn punctual_and_late_partial_streams_produce_identical_soup_packets() {
    use of_adapters::soupbintcp::{SoupBinTcpFramer, SoupBinTcpPacketType};

    let wire = b"\x00\x04SABC\x00\x01H\x00\x02SZ";
    for split in 0..=wire.len() {
        let chunks: &[&[u8]] = &[&wire[..split], b"", &wire[split..]];
        let offsets = [ns(10), ns(10), ns(20)];
        for width in [1, 2, wire.len()] {
            for late in [false, true] {
                let mut replay = TimedStreamFixtureReplay::new(batch(chunks), &offsets).unwrap();
                let mut scratch = [0; 32];
                let mut framer = SoupBinTcpFramer::new(&mut scratch, 16).unwrap();
                let mut receive = [0; 16];
                let mut packets = Vec::new();
                let mut elapsed = Duration::ZERO;
                loop {
                    match replay.poll_into(elapsed, &mut receive[..width]).unwrap() {
                        Decision::Waiting { next_offset } => {
                            elapsed = if late { ns(100) } else { next_offset };
                        }
                        Decision::Delivered { length, offset } => {
                            assert!(offset <= elapsed);
                            framer.push(&receive[..length]).unwrap();
                            while let Some(packet) = framer.next_packet().unwrap() {
                                packets.push((packet.packet_type(), packet.payload().to_vec()));
                            }
                        }
                        Decision::EndOfInput => break,
                        _ => panic!("unexpected future replay decision"),
                    }
                }
                framer.validate_end_of_input().unwrap();
                assert_eq!(
                    packets,
                    [
                        (SoupBinTcpPacketType::SequencedData, b"ABC".to_vec()),
                        (SoupBinTcpPacketType::ServerHeartbeat, vec![]),
                        (SoupBinTcpPacketType::SequencedData, b"Z".to_vec()),
                    ]
                );
            }
        }
    }
}
