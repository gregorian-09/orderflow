//! Tests WebSocket control-frame validation and handling.
//!
//! The cases cover control opcodes, payload constraints, close/ping/pong behavior, and
//! malformed-frame rejection through the public WebSocket helpers. They validate protocol control
//! semantics independently from any venue's application-message decoder.

use std::{io::Cursor, time::Duration};

use of_adapters::{
    write_websocket_capture, DatagramBatch, DatagramBatchLimits, TimedDatagramReplayError,
    TimedWebSocketFixtureReplay, TimedWebSocketReplayDecision as Decision, WebSocketCapture,
    WebSocketCaptureError as CaptureError, WebSocketClosePayloadError as CloseError,
    WebSocketFixtureClose, WebSocketFixtureMessageKind as Kind,
    WebSocketFixtureReplayError as ReplayError,
};

fn limits() -> DatagramBatchLimits {
    DatagramBatchLimits::new(8, 256, 2048).unwrap()
}

fn encode(payloads: &[&[u8]], kinds: &[Kind], offsets: &[Duration]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_websocket_capture(
        &mut bytes,
        DatagramBatch::new(payloads, limits()).unwrap(),
        kinds,
        offsets,
    )
    .unwrap();
    bytes
}

#[test]
fn ping_pong_capture_tags_match_independent_literal_and_empty_controls_are_deliveries() {
    let payloads: &[&[u8]] = &[b"", b""];
    let kinds = [Kind::Ping, Kind::Pong];
    let offsets = [Duration::ZERO; 2];
    let bytes = encode(payloads, &kinds, &offsets);
    let mut expected = b"OFWSCAP\0\x01\0\0\0\x02\0\0\0".to_vec();
    for tag in [3, 4] {
        expected.extend_from_slice(&[0; 16]);
        expected.push(tag);
    }
    assert_eq!(bytes, expected);
    let capture = WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()).unwrap();
    let refs: Vec<_> = capture.payloads().collect();
    let mut replay = TimedWebSocketFixtureReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.kinds(),
        capture.offsets(),
    )
    .unwrap();
    for kind in kinds {
        assert_eq!(
            replay.poll_into(Duration::ZERO, &mut []),
            Ok(Decision::Delivered {
                length: 0,
                kind,
                offset: Duration::ZERO
            })
        );
    }
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut []),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn mixed_unsolicited_duplicate_and_maximum_controls_preserve_order_and_retry_state() {
    let control = [0xff; 125];
    let binary = [0xfe; 126]; // Data messages do not have the control size limit.
    let payloads: &[&[u8]] = &[b"\xff", b"text", &control, &control, &binary];
    let kinds = [Kind::Pong, Kind::Text, Kind::Ping, Kind::Ping, Kind::Binary];
    let offsets = [Duration::from_nanos(10); 5];
    let capture = WebSocketCapture::read_from(
        &mut Cursor::new(encode(payloads, &kinds, &offsets)),
        limits(),
    )
    .unwrap();
    let refs: Vec<_> = capture.payloads().collect();
    let mut replay = TimedWebSocketFixtureReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.kinds(),
        capture.offsets(),
    )
    .unwrap();
    let mut receive = [0xa5; 128];
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut receive),
        Ok(Decision::Waiting {
            next_offset: offsets[0]
        })
    );
    for index in 0..payloads.len() {
        receive.fill(0xa5);
        let previous = replay.last_elapsed();
        let error = replay
            .poll_into(Duration::MAX, &mut receive[..payloads[index].len() - 1])
            .unwrap_err();
        assert!(matches!(
            error,
            ReplayError::Timing(TimedDatagramReplayError::Buffer(_))
        ));
        assert_eq!(receive, [0xa5; 128]);
        assert_eq!(replay.remaining(), payloads.len() - index);
        assert_eq!(replay.last_elapsed(), previous);
        assert_eq!(
            replay.poll_into(offsets[index], &mut receive),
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
    }
    // Replay synthesizes no response to Ping, and filters no unsolicited Pong.
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut receive),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn oversized_controls_fail_constructor_writer_and_loader_without_partial_publication() {
    let oversized = [0xff; 126];
    let payloads: &[&[u8]] = &[b"ok", &oversized];
    let batch = DatagramBatch::new(payloads, limits()).unwrap();
    let offsets = [Duration::ZERO; 2];
    for (kind, tag) in [(Kind::Ping, 3), (Kind::Pong, 4)] {
        let kinds = [Kind::Text, kind];
        let expected = ReplayError::ControlPayloadTooLarge {
            index: 1,
            length: 126,
            max: 125,
        };
        assert_eq!(
            TimedWebSocketFixtureReplay::new(batch, &kinds, &offsets).unwrap_err(),
            expected
        );
        let mut output = b"existing".to_vec();
        assert!(
            matches!(write_websocket_capture(&mut output, batch, &kinds, &offsets), Err(CaptureError::Replay(error)) if error == expected)
        );
        assert_eq!(output, b"existing");
        // Store an ordinary binary message, then corrupt only its type tag.
        let mut bytes = encode(payloads, &[Kind::Text, Kind::Binary], &offsets);
        let second_tag = 16 + 17 + payloads[0].len() + 16;
        bytes[second_tag] = tag;
        assert!(
            matches!(WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()), Err(CaptureError::Replay(error)) if error == expected)
        );
    }
}

#[test]
fn close_decoder_checks_network_order_codes_utf8_and_full_control_size() {
    assert_eq!(WebSocketFixtureClose::decode(b"").unwrap().code(), None);
    assert_eq!(WebSocketFixtureClose::decode(b"").unwrap().reason(), "");
    let payload = b"\x03\xe8done \xc3\xa9";
    let close = WebSocketFixtureClose::decode(payload).unwrap();
    assert_eq!(close.code(), Some(1000));
    assert_eq!(close.reason(), "done é");
    assert_eq!(close.reason().as_ptr(), payload[2..].as_ptr());
    assert_eq!(
        WebSocketFixtureClose::decode(b"\x03"),
        Err(CloseError::IncompleteCode)
    );
    assert!(matches!(
        WebSocketFixtureClose::decode(b"\x03\xe8\xff"),
        Err(CloseError::InvalidReason(_))
    ));
    for code in [
        1000_u16, 1003, 1007, 1011, 1012, 1013, 1014, 3000, 3999, 4000, 4999,
    ] {
        assert_eq!(
            WebSocketFixtureClose::decode(&code.to_be_bytes())
                .unwrap()
                .code(),
            Some(code)
        );
    }
    for code in [
        0_u16,
        999,
        1004,
        1005,
        1006,
        1015,
        1016,
        2999,
        5000,
        u16::MAX,
    ] {
        assert_eq!(
            WebSocketFixtureClose::decode(&code.to_be_bytes()),
            Err(CloseError::UnsupportedCode { code })
        );
    }
    let mut maximum = vec![b'a'; 125];
    maximum[..2].copy_from_slice(&1000_u16.to_be_bytes());
    assert_eq!(
        WebSocketFixtureClose::decode(&maximum)
            .unwrap()
            .reason()
            .len(),
        123
    );
    maximum.push(b'a');
    assert_eq!(
        WebSocketFixtureClose::decode(&maximum),
        Err(CloseError::TooLarge {
            length: 126,
            max: 125
        })
    );
}

#[test]
fn close_capture_and_timed_delivery_do_not_discard_following_fault_records() {
    let payloads: &[&[u8]] = &[b"before", b"\x03\xe8done", b"after", b""];
    let kinds = [Kind::Text, Kind::Close, Kind::Binary, Kind::Close];
    let offsets = [
        Duration::ZERO,
        Duration::from_nanos(10),
        Duration::from_nanos(10),
        Duration::from_nanos(20),
    ];
    let bytes = encode(payloads, &kinds, &offsets);
    assert_eq!(bytes[16 + 17 + payloads[0].len() + 16], 5);
    let capture = WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()).unwrap();
    let refs: Vec<_> = capture.payloads().collect();
    let mut replay = TimedWebSocketFixtureReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.kinds(),
        capture.offsets(),
    )
    .unwrap();
    let mut receive = [0xa5; 8];
    replay.poll_into(Duration::ZERO, &mut receive).unwrap();
    receive.fill(0xa5);
    assert!(matches!(
        replay.poll_into(Duration::MAX, &mut receive[..1]),
        Err(ReplayError::Timing(TimedDatagramReplayError::Buffer(_)))
    ));
    assert_eq!(receive, [0xa5; 8]);
    assert_eq!(replay.remaining(), 3);
    assert_eq!(replay.last_elapsed(), Some(Duration::ZERO));
    for index in 1..4 {
        assert_eq!(
            replay.poll_into(offsets[index], &mut receive),
            Ok(Decision::Delivered {
                length: payloads[index].len(),
                kind: kinds[index],
                offset: offsets[index]
            })
        );
        assert_eq!(&receive[..payloads[index].len()], payloads[index]);
        if kinds[index] == Kind::Close {
            let close = WebSocketFixtureClose::decode(&receive[..payloads[index].len()]).unwrap();
            assert_eq!(close.code(), if index == 1 { Some(1000) } else { None });
        }
    }
    assert_eq!(
        replay.poll_into(offsets[3], &mut []),
        Ok(Decision::EndOfInput)
    );
    let empty_bytes = encode(&[b""], &[Kind::Close], &[Duration::ZERO]);
    let mut expected = b"OFWSCAP\0\x01\0\0\0\x01\0\0\0".to_vec();
    expected.extend_from_slice(&[0; 16]);
    expected.push(5);
    assert_eq!(empty_bytes, expected);
}

#[test]
fn invalid_close_payloads_reject_replay_file_loading_and_writer_before_output() {
    use std::error::Error as _;
    let oversized = [b'a'; 126];
    for payload in [
        &b"x"[..],
        &b"\x03\xed"[..],
        &b"\x03\xe8\xff"[..],
        &oversized[..],
    ] {
        let payloads = [payload];
        let kinds = [Kind::Close];
        let offsets = [Duration::ZERO];
        let batch = DatagramBatch::new(&payloads, limits()).unwrap();
        let expected = WebSocketFixtureClose::decode(payload).unwrap_err();
        let error = TimedWebSocketFixtureReplay::new(batch, &kinds, &offsets).unwrap_err();
        assert_eq!(
            error,
            ReplayError::InvalidClose {
                index: 0,
                error: expected
            }
        );
        assert!(error.source().is_some());
        let mut output = b"existing".to_vec();
        assert!(
            matches!(write_websocket_capture(&mut output, batch, &kinds, &offsets), Err(CaptureError::Replay(error)) if error == ReplayError::InvalidClose { index: 0, error: expected })
        );
        assert_eq!(output, b"existing");
        let mut bytes = encode(&payloads, &[Kind::Binary], &offsets);
        bytes[32] = 5;
        assert!(
            matches!(WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()), Err(CaptureError::Replay(error)) if error == ReplayError::InvalidClose { index: 0, error: expected })
        );
    }
}
