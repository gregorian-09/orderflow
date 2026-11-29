//! Tests replay of WebSocket messages together with session lifecycle events.
//!
//! Captured connect, disconnect, close, and message events are replayed in deterministic order
//! through the host reconnect policy, including late, repeated, and out-of-order schedules. The
//! shared fixture vocabulary lives in `tests/support/websocket_session.rs`.

use std::{error::Error as _, time::Duration};

use of_adapters::{
    DatagramBatch, TimedDatagramReplayError as TimingError, TimedWebSocketSessionReplay,
    WebSocketFixtureMessageKind as Message, WebSocketFixtureReplayError as MessageError,
    WebSocketSessionEventKind as Kind, WebSocketSessionReplayDecision as Decision,
    WebSocketSessionReplayError as ReplayError,
};

#[path = "../support/websocket_session.rs"]
mod support;

fn ns(value: u64) -> Duration {
    Duration::from_nanos(value)
}

#[test]
fn reconnect_trace_drives_real_host_policy_identically_when_punctual_or_late() {
    support::assert_policy_trace(&support::PAYLOADS, &support::KINDS, &support::offsets());
}

#[test]
fn repeated_out_of_order_empty_and_binary_events_preserve_order_and_offsets() {
    let payloads: &[&[u8]] = &[b"", b"", b"\xff", b"", "reset é".as_bytes(), b""];
    let kinds = [
        Kind::Disconnected,
        Kind::Connected,
        Kind::Message(Message::Binary),
        Kind::Message(Message::Close),
        Kind::ConnectFailed,
        Kind::Connected,
    ];
    let offsets = [ns(10), ns(10), ns(20), ns(20), ns(30), Duration::MAX];
    let batch = DatagramBatch::new(payloads, support::limits()).unwrap();
    let mut replay = TimedWebSocketSessionReplay::new(batch, &kinds, &offsets).unwrap();
    let mut receive = [0xa5; 32];
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut receive),
        Ok(Decision::Waiting {
            next_offset: ns(10)
        })
    );
    assert_eq!(receive, [0xa5; 32]);
    for index in 0..payloads.len() {
        receive.fill(0xa5);
        assert_eq!(
            replay.poll_into(Duration::MAX, &mut receive),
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
        assert_eq!(replay.remaining(), payloads.len() - index - 1);
    }
    assert_eq!(replay.next_offset(), None);
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut []),
        Ok(Decision::EndOfInput)
    );
    let mut empty = TimedWebSocketSessionReplay::new(
        DatagramBatch::new(&[], support::limits()).unwrap(),
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(
        empty.poll_into(Duration::ZERO, &mut []),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn metadata_diagnostics_message_contracts_and_schedule_validate_before_publication() {
    let payloads: &[&[u8]] = &[b"x"];
    let batch = DatagramBatch::new(payloads, support::limits()).unwrap();
    assert_eq!(
        TimedWebSocketSessionReplay::new(batch, &[], &[]).unwrap_err(),
        ReplayError::KindsLength {
            events: 1,
            kinds: 0
        }
    );
    assert_eq!(
        TimedWebSocketSessionReplay::new(batch, &[Kind::Connected], &[ns(0)]).unwrap_err(),
        ReplayError::ConnectedPayload {
            index: 0,
            length: 1
        }
    );
    let bad: &[&[u8]] = &[b"\xff"];
    for kind in [Kind::Disconnected, Kind::ConnectFailed] {
        let error = TimedWebSocketSessionReplay::new(
            DatagramBatch::new(bad, support::limits()).unwrap(),
            &[kind],
            &[ns(0)],
        )
        .unwrap_err();
        assert!(error.source().is_some());
        assert!(matches!(
            error,
            ReplayError::InvalidDiagnostic { index: 0, .. }
        ));
    }
    let error = TimedWebSocketSessionReplay::new(
        DatagramBatch::new(bad, support::limits()).unwrap(),
        &[Kind::Message(Message::Text)],
        &[ns(0)],
    )
    .unwrap_err();
    assert!(matches!(
        error,
        ReplayError::Message(MessageError::InvalidText { index: 0, .. })
    ));
    let oversized = [0; 126];
    let controls: &[&[u8]] = &[&oversized];
    assert!(matches!(
        TimedWebSocketSessionReplay::new(
            DatagramBatch::new(controls, support::limits()).unwrap(),
            &[Kind::Message(Message::Ping)],
            &[ns(0)]
        ),
        Err(ReplayError::Message(
            MessageError::ControlPayloadTooLarge { .. }
        ))
    ));
    assert!(matches!(
        TimedWebSocketSessionReplay::new(batch, &[Kind::Message(Message::Close)], &[ns(0)]),
        Err(ReplayError::Message(MessageError::InvalidClose { .. }))
    ));
    assert_eq!(
        TimedWebSocketSessionReplay::new(batch, &[Kind::Disconnected], &[]).unwrap_err(),
        ReplayError::Timing(TimingError::ScheduleLength {
            datagrams: 1,
            offsets: 0
        })
    );
    let payloads: &[&[u8]] = &[b"", b""];
    assert_eq!(
        TimedWebSocketSessionReplay::new(
            DatagramBatch::new(payloads, support::limits()).unwrap(),
            &[Kind::Connected; 2],
            &[ns(2), ns(1)]
        )
        .unwrap_err(),
        ReplayError::Timing(TimingError::ReversedSchedule { index: 1 })
    );
}

#[test]
fn failed_delivery_clock_clone_and_rewind_keep_independent_retryable_state() {
    let payloads: &[&[u8]] = &[b"reset", b""];
    let kinds = [Kind::Disconnected, Kind::Connected];
    let offsets = [ns(10); 2];
    let mut replay = TimedWebSocketSessionReplay::new(
        DatagramBatch::new(payloads, support::limits()).unwrap(),
        &kinds,
        &offsets,
    )
    .unwrap();
    let mut receive = [0xa5; 8];
    replay.poll_into(ns(5), &mut receive).unwrap();
    for capacity in 0..5 {
        assert!(matches!(
            replay.poll_into(ns(100), &mut receive[..capacity]),
            Err(ReplayError::Timing(TimingError::Buffer(_)))
        ));
        assert_eq!(receive, [0xa5; 8]);
        assert_eq!(replay.last_elapsed(), Some(ns(5)));
        assert_eq!(replay.remaining(), 2);
    }
    replay.poll_into(ns(10), &mut receive).unwrap();
    let mut cloned = replay.clone();
    replay.rewind();
    assert_eq!(replay.last_elapsed(), None);
    assert_eq!(replay.remaining(), 2);
    assert!(matches!(
        replay.poll_into(ns(0), &mut []),
        Ok(Decision::Waiting { .. })
    ));
    let before = receive;
    assert_eq!(
        cloned.poll_into(ns(9), &mut receive),
        Err(ReplayError::Timing(TimingError::ClockRegression {
            previous: ns(10),
            received: ns(9)
        }))
    );
    assert_eq!(receive, before);
    assert_eq!(
        cloned.poll_into(ns(10), &mut []),
        Ok(Decision::Delivered {
            length: 0,
            kind: Kind::Connected,
            offset: ns(10)
        })
    );
    assert_eq!(cloned.poll_into(ns(20), &mut []), Ok(Decision::EndOfInput));
    assert_eq!(
        cloned.poll_into(ns(19), &mut receive),
        Err(ReplayError::Timing(TimingError::ClockRegression {
            previous: ns(20),
            received: ns(19)
        }))
    );
    assert_eq!(receive, before);
    assert_eq!(cloned.last_elapsed(), Some(ns(20)));
}
