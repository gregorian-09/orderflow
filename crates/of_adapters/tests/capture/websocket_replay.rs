//! Tests replay of captured WebSocket message payloads and kinds.
//!
//! The cases cover text, binary, empty messages, burst/late schedules, and validation of kind tags
//! and timing metadata before publication. Session lifecycle-event replay is tested separately in
//! `websocket_session_replay`.

use std::{error::Error as _, time::Duration};

use of_adapters::{
    DatagramBatch, DatagramBatchLimits, TimedDatagramReplayError as TimingError,
    TimedWebSocketFixtureReplay, TimedWebSocketReplayDecision as Decision,
    WebSocketFixtureMessageKind as Kind, WebSocketFixtureReplayError as ReplayError,
};

fn batch<'a, 'b>(payloads: &'a [&'b [u8]]) -> DatagramBatch<'a, 'b> {
    DatagramBatch::new(payloads, DatagramBatchLimits::new(8, 1024, 8192).unwrap()).unwrap()
}

fn ns(value: u64) -> Duration {
    Duration::from_nanos(value)
}

#[test]
fn typed_empty_burst_and_late_messages_preserve_bytes_order_and_unused_tail() {
    let payloads: &[&[u8]] = &["é".as_bytes(), b"", b"\0\xff", b"not JSON", b""];
    let kinds = [
        Kind::Text,
        Kind::Binary,
        Kind::Binary,
        Kind::Text,
        Kind::Text,
    ];
    let offsets = [ns(10), ns(10), ns(20), ns(30), Duration::MAX];
    let mut replay = TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &offsets).unwrap();
    let mut receive = [0xa5; 16];
    for elapsed in [Duration::ZERO, ns(9)] {
        assert_eq!(
            replay.poll_into(elapsed, &mut receive),
            Ok(Decision::Waiting {
                next_offset: ns(10)
            })
        );
        assert_eq!(receive, [0xa5; 16]);
        assert_eq!(replay.remaining(), 5);
        assert_eq!(replay.last_elapsed(), Some(elapsed));
    }
    for (index, elapsed) in [ns(10), ns(10), ns(25), ns(100), Duration::MAX]
        .into_iter()
        .enumerate()
    {
        receive.fill(0xa5);
        assert_eq!(
            replay.poll_into(elapsed, &mut receive),
            Ok(Decision::Delivered {
                length: payloads[index].len(),
                kind: kinds[index],
                offset: offsets[index]
            })
        );
        assert_eq!(&receive[..payloads[index].len()], payloads[index]);
        assert!(receive[payloads[index].len()..]
            .iter()
            .all(|byte| *byte == 0xa5));
        assert_eq!(replay.remaining(), 4 - index);
        assert_eq!(replay.next_offset(), offsets.get(index + 1).copied());
    }
    for _ in 0..2 {
        assert_eq!(
            replay.poll_into(Duration::MAX, &mut []),
            Ok(Decision::EndOfInput)
        );
    }
    let mut empty = TimedWebSocketFixtureReplay::new(batch(&[]), &[], &[]).unwrap();
    assert_eq!(
        empty.poll_into(Duration::ZERO, &mut []),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn validation_rejects_tag_mismatch_invalid_text_and_bad_schedules_before_replay() {
    let payloads: &[&[u8]] = &[b"ok", b"\xff", b"\xfe"];
    for kinds in [&[Kind::Text][..], &[Kind::Text; 4]] {
        assert_eq!(
            TimedWebSocketFixtureReplay::new(batch(payloads), kinds, &[ns(0); 3]).unwrap_err(),
            ReplayError::KindsLength {
                messages: 3,
                kinds: kinds.len()
            }
        );
    }
    let kinds = [Kind::Text; 3];
    let error = TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &[ns(0); 3]).unwrap_err();
    assert!(error.source().is_some());
    assert!(
        matches!(error, ReplayError::InvalidText { index: 1, error } if error.valid_up_to() == 0)
    );
    let kinds = [Kind::Text, Kind::Binary, Kind::Binary];
    assert_eq!(
        TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &[ns(0)]).unwrap_err(),
        ReplayError::Timing(TimingError::ScheduleLength {
            datagrams: 3,
            offsets: 1
        })
    );
    assert_eq!(
        TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &[ns(1), ns(0), ns(0)])
            .unwrap_err(),
        ReplayError::Timing(TimingError::ReversedSchedule { index: 1 })
    );
    // Binary payloads retain bytes that would be invalid as text.
    let offsets = [ns(0); 3];
    let mut replay = TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &offsets).unwrap();
    let mut receive = [0; 2];
    for payload in payloads {
        assert!(matches!(
            replay.poll_into(ns(0), &mut receive),
            Ok(Decision::Delivered { .. })
        ));
        assert_eq!(&receive[..payload.len()], *payload);
    }
}

#[test]
fn undersized_buffers_and_clock_regressions_preserve_message_tag_and_retry_anchor() {
    let payloads: &[&[u8]] = &[b"abc", b""];
    let kinds = [Kind::Text, Kind::Binary];
    let offsets = [ns(10); 2];
    let mut replay = TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &offsets).unwrap();
    let mut receive = [0xa5; 4];
    replay.poll_into(ns(5), &mut receive).unwrap();
    for capacity in 0..3 {
        let error = replay
            .poll_into(ns(100), &mut receive[..capacity])
            .unwrap_err();
        assert!(
            matches!(error, ReplayError::Timing(TimingError::Buffer(e)) if e.required() == 3 && e.available() == capacity)
        );
        assert!(error.source().is_some());
        assert_eq!(receive, [0xa5; 4]);
        assert_eq!(replay.last_elapsed(), Some(ns(5)));
        assert_eq!(replay.remaining(), 2);
    }
    assert_eq!(
        replay.poll_into(ns(10), &mut receive),
        Ok(Decision::Delivered {
            length: 3,
            kind: Kind::Text,
            offset: ns(10)
        })
    );
    assert_eq!(receive, [b'a', b'b', b'c', 0xa5]);
    assert_eq!(
        replay.poll_into(ns(9), &mut receive),
        Err(ReplayError::Timing(TimingError::ClockRegression {
            previous: ns(10),
            received: ns(9)
        }))
    );
    assert_eq!(receive, [b'a', b'b', b'c', 0xa5]);
    assert_eq!(replay.remaining(), 1);
    assert_eq!(
        replay.poll_into(ns(10), &mut []),
        Ok(Decision::Delivered {
            length: 0,
            kind: Kind::Binary,
            offset: ns(10)
        })
    );
    assert_eq!(
        replay.poll_into(ns(20), &mut receive),
        Ok(Decision::EndOfInput)
    );
    assert_eq!(
        replay.poll_into(ns(19), &mut receive),
        Err(ReplayError::Timing(TimingError::ClockRegression {
            previous: ns(20),
            received: ns(19)
        }))
    );
    assert_eq!(replay.last_elapsed(), Some(ns(20)));
    assert_eq!(receive, [b'a', b'b', b'c', 0xa5]);
}

#[test]
fn clones_retain_message_position_and_clock_while_rewind_permits_new_origin() {
    let payloads: &[&[u8]] = &[b"a", b"b"];
    let kinds = [Kind::Binary, Kind::Text];
    let offsets = [ns(10), ns(20)];
    let mut replay = TimedWebSocketFixtureReplay::new(batch(payloads), &kinds, &offsets).unwrap();
    replay.poll_into(ns(30), &mut [0]).unwrap();
    let mut cloned = replay.clone();
    replay.rewind();
    assert_eq!(replay.last_elapsed(), None);
    assert_eq!(replay.remaining(), 2);
    assert_eq!(
        replay.poll_into(ns(0), &mut []),
        Ok(Decision::Waiting {
            next_offset: ns(10)
        })
    );
    assert_eq!(
        cloned.poll_into(ns(20), &mut []),
        Err(ReplayError::Timing(TimingError::ClockRegression {
            previous: ns(30),
            received: ns(20)
        }))
    );
    let mut receive = [0];
    assert_eq!(
        cloned.poll_into(ns(30), &mut receive),
        Ok(Decision::Delivered {
            length: 1,
            kind: Kind::Text,
            offset: ns(20)
        })
    );
    assert_eq!(&receive, b"b");
    assert_eq!(
        replay.poll_into(ns(10), &mut receive),
        Ok(Decision::Delivered {
            length: 1,
            kind: Kind::Binary,
            offset: ns(10)
        })
    );
    assert_eq!(&receive, b"a");
    assert_eq!(cloned.remaining(), 0);
}

#[cfg(feature = "binance")]
#[test]
fn punctual_and_late_text_replay_match_binance_parser_events_and_fault_counters() {
    use of_adapters::{
        binance::BinanceAdapter, AdapterConfig, MarketDataAdapter, ProviderKind, RawEvent,
    };
    let text = [
        r#"{"e":"aggTrade","s":"BTCUSDT","a":1,"p":"10","q":"2","T":1710000000001,"m":true}"#,
        r#"{"e":"aggTrade""#,
        r#"{"e":"depthUpdate","E":1710000000002,"s":"BTCUSDT","U":157,"u":160,"b":[["9","3"]],"a":[["10","4"]]}"#,
    ];
    let payloads: Vec<_> = text.iter().map(|message| message.as_bytes()).collect();
    let kinds = [Kind::Text; 3];
    let offsets = [ns(10), ns(10), ns(20)];
    let cfg = AdapterConfig {
        provider: ProviderKind::Binance,
        credentials: None,
        endpoint: Some("mock://binance".into()),
        app_name: None,
    };
    let mut baseline = BinanceAdapter::from_config(&cfg).unwrap();
    let mut expected = Vec::new();
    assert_eq!(baseline.replay_raw_messages(&text, &mut expected), 3);
    for late in [false, true] {
        let mut adapter = BinanceAdapter::from_config(&cfg).unwrap();
        let mut replay =
            TimedWebSocketFixtureReplay::new(batch(&payloads), &kinds, &offsets).unwrap();
        let mut receive = [0; 1024];
        let mut events = Vec::new();
        let mut elapsed = Duration::ZERO;
        loop {
            match replay.poll_into(elapsed, &mut receive).unwrap() {
                Decision::Waiting { next_offset } => {
                    elapsed = if late { ns(100) } else { next_offset }
                }
                Decision::Delivered {
                    length,
                    kind: Kind::Text,
                    ..
                } => {
                    let text = std::str::from_utf8(&receive[..length]).unwrap();
                    adapter.replay_raw_messages(&[text], &mut events);
                }
                Decision::EndOfInput => break,
                other => panic!("unexpected replay decision: {other:?}"),
            }
        }
        assert_eq!(format!("{events:?}"), format!("{expected:?}"));
        assert!(events.iter().all(|event| match event {
            RawEvent::Trade(trade) => trade.ts_recv_ns == 0,
            RawEvent::Book(book) => book.ts_recv_ns == 0,
        }));
        let protocol = adapter.health().protocol_info.unwrap();
        assert!(protocol.contains("parse_errors=1"));
        assert!(protocol.contains("messages_received=3"));
    }
}
