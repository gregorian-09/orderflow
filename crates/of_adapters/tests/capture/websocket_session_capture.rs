//! Tests serialization and round-trip of WebSocket session event captures.
//!
//! The cases pin event lifecycle tags, existing message tags, owned payloads, literal bytes, and
//! rejection of malformed schedules or metadata. The format connects session recording to the
//! replay path tested in `websocket_session_replay`.

use std::{
    io::{self, Cursor, Write},
    time::Duration,
};

use of_adapters::{
    write_websocket_capture, write_websocket_session_capture,
    CaptureContainerError as ContainerError, DatagramBatch, DatagramBatchError,
    DatagramBatchLimits, TimedWebSocketSessionReplay, WebSocketCapture, WebSocketCaptureError,
    WebSocketFixtureMessageKind as Message, WebSocketSessionCapture,
    WebSocketSessionCaptureError as CaptureError, WebSocketSessionEventKind as Kind,
    WebSocketSessionReplayDecision as Decision, WebSocketSessionReplayError as ReplayError,
};

#[path = "../support/websocket_session.rs"]
mod support;

fn encode(payloads: &[&[u8]], kinds: &[Kind], offsets: &[Duration]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_websocket_session_capture(
        &mut bytes,
        DatagramBatch::new(payloads, support::limits()).unwrap(),
        kinds,
        offsets,
    )
    .unwrap();
    bytes
}

#[test]
fn literal_lifecycle_tags_and_existing_message_tags_round_trip_with_owned_storage() {
    let payloads: &[&[u8]] = &[b"", b"d", b"f"];
    let kinds = [Kind::Connected, Kind::Disconnected, Kind::ConnectFailed];
    let offsets = [Duration::new(2, 3); 3];
    let bytes = encode(payloads, &kinds, &offsets);
    let mut expected = b"OFWSEVT\0\x01\0\0\0\x03\0\0\0".to_vec();
    for (tag, payload) in [(16, &b""[..]), (17, &b"d"[..]), (18, &b"f"[..])] {
        expected.extend_from_slice(b"\x02\0\0\0\0\0\0\0\x03\0\0\0");
        expected.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        expected.push(tag);
        expected.extend_from_slice(payload);
    }
    assert_eq!(bytes, expected);
    let payloads: &[&[u8]] = &[b"text", b"\xff", b"", b"\xfe", b"\x03\xe8"];
    let kinds = [
        Message::Text,
        Message::Binary,
        Message::Ping,
        Message::Pong,
        Message::Close,
    ]
    .map(Kind::Message);
    let offsets = [Duration::MAX; 5];
    let mut bytes = encode(payloads, &kinds, &offsets);
    let mut position = 16;
    for (index, payload) in payloads.iter().enumerate() {
        assert_eq!(bytes[position + 16], index as u8 + 1);
        position += 17 + payload.len();
    }
    let capture =
        WebSocketSessionCapture::read_from(&mut Cursor::new(&bytes), support::limits()).unwrap();
    bytes.fill(0xa5);
    assert_eq!(capture.len(), 5);
    assert!(!capture.is_empty());
    assert_eq!(capture.total_bytes(), 8);
    assert_eq!(capture.kinds(), kinds);
    assert_eq!(capture.offsets(), offsets);
    let refs: Vec<_> = capture.payloads().collect();
    assert_eq!(refs, payloads);
    let mut replay = TimedWebSocketSessionReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.kinds(),
        capture.offsets(),
    )
    .unwrap();
    for index in 0..5 {
        let mut receive = [0xa5; 8];
        assert_eq!(
            replay.poll_into(Duration::MAX, &mut receive),
            Ok(Decision::Delivered {
                length: payloads[index].len(),
                kind: kinds[index],
                offset: Duration::MAX
            })
        );
        assert_eq!(&receive[..payloads[index].len()], payloads[index]);
        assert!(receive[payloads[index].len()..]
            .iter()
            .all(|byte| *byte == 0xa5));
    }
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut []),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn every_truncated_prefix_fails_then_reopened_complete_capture_restarts_policy_trace() {
    let bytes = encode(&support::PAYLOADS, &support::KINDS, &support::offsets());
    for end in 0..bytes.len() {
        assert!(
            matches!(
                WebSocketSessionCapture::read_from(
                    &mut Cursor::new(&bytes[..end]),
                    support::limits()
                ),
                Err(CaptureError::Container(ContainerError::Truncated { .. }))
            ),
            "cut={end}"
        );
    }
    // Reopen from the origin after a failed load; no partial capture was published.
    for _ in 0..2 {
        let capture =
            WebSocketSessionCapture::read_from(&mut Cursor::new(&bytes), support::limits())
                .unwrap();
        let refs: Vec<_> = capture.payloads().collect();
        support::assert_policy_trace(&refs, capture.kinds(), capture.offsets());
        let mut replay = TimedWebSocketSessionReplay::new(
            DatagramBatch::new(&refs, capture.limits()).unwrap(),
            capture.kinds(),
            capture.offsets(),
        )
        .unwrap();
        for _ in 0..2 {
            let mut receive = [0; 256];
            for (index, offset) in capture.offsets().iter().enumerate() {
                assert_eq!(
                    replay.poll_into(*offset, &mut receive),
                    Ok(Decision::Delivered {
                        length: refs[index].len(),
                        kind: capture.kinds()[index],
                        offset: *offset
                    })
                );
                assert_eq!(&receive[..refs[index].len()], refs[index]);
            }
            assert_eq!(
                replay.poll_into(Duration::MAX, &mut []),
                Ok(Decision::EndOfInput)
            );
            replay.rewind();
            assert_eq!(replay.last_elapsed(), None);
        }
    }
    let mut extra = bytes;
    extra.push(0);
    assert!(matches!(
        WebSocketSessionCapture::read_from(&mut Cursor::new(extra), support::limits()),
        Err(CaptureError::Container(ContainerError::TrailingData))
    ));
}

#[test]
fn identity_unknown_events_payload_validation_and_budgets_reject_before_publication() {
    let payloads: &[&[u8]] = &[b"x"];
    let batch = DatagramBatch::new(payloads, support::limits()).unwrap();
    let mut message_file = Vec::new();
    write_websocket_capture(
        &mut message_file,
        batch,
        &[Message::Text],
        &[Duration::ZERO],
    )
    .unwrap();
    assert!(matches!(
        WebSocketSessionCapture::read_from(&mut Cursor::new(message_file), support::limits()),
        Err(CaptureError::Container(ContainerError::InvalidMagic))
    ));
    let bytes = encode(
        payloads,
        &[Kind::Message(Message::Binary)],
        &[Duration::ZERO],
    );
    assert!(matches!(
        WebSocketCapture::read_from(&mut Cursor::new(&bytes), support::limits()),
        Err(WebSocketCaptureError::Container(
            ContainerError::InvalidMagic
        ))
    ));
    for tag in [0, 6, 19, 255] {
        let mut bad = bytes.clone();
        bad[32] = tag;
        assert!(
            matches!(WebSocketSessionCapture::read_from(&mut Cursor::new(bad), support::limits()), Err(CaptureError::UnknownKind { index: 0, tag: actual }) if actual == tag)
        );
    }
    let mut bad = bytes.clone();
    bad[32] = 16;
    assert!(matches!(
        WebSocketSessionCapture::read_from(&mut Cursor::new(bad), support::limits()),
        Err(CaptureError::Replay(ReplayError::ConnectedPayload {
            index: 0,
            length: 1
        }))
    ));
    for tag in [17, 18] {
        let mut bad = bytes.clone();
        bad[32] = tag;
        bad[33] = 0xff;
        assert!(matches!(
            WebSocketSessionCapture::read_from(&mut Cursor::new(bad), support::limits()),
            Err(CaptureError::Replay(ReplayError::InvalidDiagnostic {
                index: 0,
                ..
            }))
        ));
    }
    let mut bad = bytes.clone();
    bad[8..12].copy_from_slice(&2_u32.to_le_bytes());
    assert!(matches!(
        WebSocketSessionCapture::read_from(&mut Cursor::new(bad), support::limits()),
        Err(CaptureError::Container(
            ContainerError::UnsupportedVersion { version: 2 }
        ))
    ));
    let mut reader = Cursor::new(bytes);
    let exact =
        WebSocketSessionCapture::read_from(&mut reader, DatagramBatchLimits::new(1, 1, 1).unwrap())
            .unwrap();
    assert_eq!(exact.total_bytes(), 1);
    let bytes = encode(&[b"ab"], &[Kind::Disconnected], &[Duration::ZERO]);
    for limit in [
        DatagramBatchLimits::new(1, 1, 2).unwrap(),
        DatagramBatchLimits::new(1, 2, 1).unwrap(),
    ] {
        let mut reader = Cursor::new(&bytes);
        assert!(matches!(
            WebSocketSessionCapture::read_from(&mut reader, limit),
            Err(CaptureError::Container(ContainerError::Limit(
                DatagramBatchError::DatagramTooLarge { .. }
                    | DatagramBatchError::TotalBytesTooLarge { .. }
            )))
        ));
        assert_eq!(reader.position(), 32);
    }
}

struct ShortWriter {
    bytes: Vec<u8>,
    stop: usize,
    interrupt: bool,
}
impl Write for ShortWriter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if self.interrupt {
            self.interrupt = false;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.bytes.len() == self.stop {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let length = input.len().min(3).min(self.stop - self.bytes.len());
        self.bytes.extend_from_slice(&input[..length]);
        Ok(length)
    }
    fn flush(&mut self) -> io::Result<()> {
        panic!("no implicit flush")
    }
}

#[test]
fn validation_leaves_writer_untouched_and_short_io_failures_leave_exact_prefixes() {
    for (payload, kind) in [
        (b"x".as_slice(), Kind::Connected),
        (b"\xff".as_slice(), Kind::Disconnected),
    ] {
        let payloads = [payload];
        let mut bytes = b"existing".to_vec();
        assert!(matches!(
            write_websocket_session_capture(
                &mut bytes,
                DatagramBatch::new(&payloads, support::limits()).unwrap(),
                &[kind],
                &[Duration::ZERO]
            ),
            Err(CaptureError::Replay(_))
        ));
        assert_eq!(bytes, b"existing");
    }
    let payloads: &[&[u8]] = &[b"", b"reset"];
    let kinds = [Kind::Connected, Kind::Disconnected];
    let offsets = [Duration::ZERO; 2];
    let batch = DatagramBatch::new(payloads, support::limits()).unwrap();
    for schedule in [&[][..], &[Duration::from_secs(1), Duration::ZERO]] {
        let mut bytes = b"existing".to_vec();
        assert!(matches!(
            write_websocket_session_capture(&mut bytes, batch, &kinds, schedule),
            Err(CaptureError::Replay(_))
        ));
        assert_eq!(bytes, b"existing");
    }
    let expected = encode(payloads, &kinds, &offsets);
    for stop in [0, 5, 16, 32, 33, expected.len() - 1, expected.len()] {
        let mut writer = ShortWriter {
            bytes: Vec::new(),
            stop,
            interrupt: true,
        };
        let result = write_websocket_session_capture(&mut writer, batch, &kinds, &offsets);
        if stop == expected.len() {
            result.unwrap();
        } else {
            assert!(
                matches!(result, Err(CaptureError::Container(ContainerError::Io(ref e))) if e.kind() == io::ErrorKind::BrokenPipe)
            );
        }
        assert_eq!(writer.bytes, expected[..stop]);
    }
    let empty = WebSocketSessionCapture::read_from(
        &mut Cursor::new(encode(&[], &[], &[])),
        support::limits(),
    )
    .unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.total_bytes(), 0);
    assert!(empty.kinds().is_empty());
    assert!(empty.offsets().is_empty());
}

#[cfg(not(miri))]
#[test]
fn file_to_timed_reconnect_policy_trace_round_trips_end_to_end() {
    use std::{
        fs::{self, OpenOptions},
        time::SystemTime,
    };
    let path = std::env::temp_dir().join(format!(
        "orderflow-session-{}-{}.bin",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }
    let _cleanup = Cleanup(path.clone());
    write_websocket_session_capture(
        &mut file,
        DatagramBatch::new(&support::PAYLOADS, support::limits()).unwrap(),
        &support::KINDS,
        &support::offsets(),
    )
    .unwrap();
    drop(file);
    let capture = WebSocketSessionCapture::open(&path, support::limits()).unwrap();
    let refs: Vec<_> = capture.payloads().collect();
    support::assert_policy_trace(&refs, capture.kinds(), capture.offsets());
}
