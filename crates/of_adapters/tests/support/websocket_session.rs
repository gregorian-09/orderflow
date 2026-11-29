//! Shared deterministic fixtures for WebSocket session-capture tests.
//!
//! This support module defines representative text, binary, ping/pong, and close events, bounded
//! replay limits, and timing offsets used by sibling integration tests. Its policy assertions keep
//! capture and replay tests aligned on event ordering and lifecycle behavior.

use std::time::{Duration, Instant};

use of_adapters::{
    DatagramBatch, DatagramBatchLimits, TimedWebSocketSessionReplay,
    WebSocketFixtureMessageKind as Message, WebSocketPolicy, WebSocketPolicyError,
    WebSocketPolicyState, WebSocketSessionEventKind as Kind,
    WebSocketSessionReplayDecision as Decision,
};

pub const PAYLOADS: [&[u8]; 8] = [
    b"timeout",
    b"",
    b"subscribe",
    b"peer reset",
    b"subscribe",
    b"",
    b"subscribe",
    b"",
];
pub const KINDS: [Kind; 8] = [
    Kind::ConnectFailed,
    Kind::Connected,
    Kind::Message(Message::Text),
    Kind::Disconnected,
    Kind::Message(Message::Text),
    Kind::Connected,
    Kind::Message(Message::Text),
    Kind::Disconnected,
];

pub fn limits() -> DatagramBatchLimits {
    DatagramBatchLimits::new(8, 256, 2048).unwrap()
}

pub fn offsets() -> [Duration; 8] {
    std::array::from_fn(|index| Duration::from_nanos(index as u64 + 1))
}

// The host applies lifecycle observations to the real reusable connection policy.
pub fn assert_policy_trace(payloads: &[&[u8]], kinds: &[Kind], offsets: &[Duration]) {
    for late in [false, true] {
        let mut replay = TimedWebSocketSessionReplay::new(
            DatagramBatch::new(payloads, limits()).unwrap(),
            kinds,
            offsets,
        )
        .unwrap();
        let mut state =
            WebSocketPolicyState::new(WebSocketPolicy::new(Duration::from_secs(60), 4, 8).unwrap());
        let origin = Instant::now();
        let mut elapsed = Duration::ZERO;
        let mut receive = [0; 256];
        let mut outcomes = Vec::new();
        loop {
            match replay.poll_into(elapsed, &mut receive).unwrap() {
                Decision::Waiting { next_offset } => {
                    elapsed = if late {
                        Duration::from_nanos(100)
                    } else {
                        next_offset
                    }
                }
                Decision::Delivered { length, kind, .. } => match kind {
                    Kind::ConnectFailed => {
                        assert_eq!(&receive[..length], b"timeout");
                        assert_eq!(state.connection_age(origin + elapsed), None);
                        outcomes.push("failed");
                    }
                    Kind::Connected => {
                        assert_eq!(length, 0);
                        state.connected(origin + elapsed);
                        outcomes.push("connected");
                    }
                    Kind::Disconnected => {
                        state.disconnected();
                        assert_eq!(state.active_streams(), 0);
                        outcomes.push("disconnected");
                    }
                    Kind::Message(Message::Text) => {
                        assert_eq!(&receive[..length], b"subscribe");
                        match state.reserve_streams(origin + elapsed, 1) {
                            Ok(()) => {
                                assert_eq!(state.active_streams(), 1);
                                outcomes.push("subscribed");
                            }
                            Err(WebSocketPolicyError::NotConnected) => outcomes.push("rejected"),
                            other => panic!("unexpected host policy result: {other:?}"),
                        }
                    }
                    other => panic!("unexpected fixture event: {other:?}"),
                },
                Decision::EndOfInput => break,
                other => panic!("unexpected replay decision: {other:?}"),
            }
        }
        assert_eq!(
            outcomes,
            [
                "failed",
                "connected",
                "subscribed",
                "disconnected",
                "rejected",
                "connected",
                "subscribed",
                "disconnected"
            ]
        );
        assert_eq!(state.connection_age(origin + elapsed), None);
    }
}
