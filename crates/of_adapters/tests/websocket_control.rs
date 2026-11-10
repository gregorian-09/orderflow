use std::{io::Cursor, time::Duration};

use of_adapters::{
    write_websocket_capture, DatagramBatch, DatagramBatchLimits, TimedDatagramReplayError,
    TimedWebSocketFixtureReplay, TimedWebSocketReplayDecision as Decision, WebSocketCapture,
    WebSocketCaptureError as CaptureError, WebSocketFixtureMessageKind as Kind,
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
