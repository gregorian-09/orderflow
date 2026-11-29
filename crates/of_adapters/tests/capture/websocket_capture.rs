//! Tests the binary container format for captured WebSocket messages.
//!
//! Golden bytes and round-trip cases cover owned text/binary payloads, empty messages, validation,
//! and feeding captured data into timed replay. The tests pin the capture container contract; they
//! do not open a live WebSocket connection or certify venue message content.

use std::{
    io::{self, Cursor, Write},
    time::Duration,
};

use of_adapters::{
    write_datagram_capture, write_stream_capture, write_websocket_capture,
    CaptureContainerError as ContainerError, DatagramBatch, DatagramBatchError,
    DatagramBatchLimits, DatagramCapture, DatagramCaptureError, StreamCapture, StreamCaptureError,
    TimedWebSocketFixtureReplay, TimedWebSocketReplayDecision as Decision, WebSocketCapture,
    WebSocketCaptureError as CaptureError, WebSocketFixtureMessageKind as Kind,
    WebSocketFixtureReplayError as ReplayError,
};

// Independent v1 literal: binary type 2, two payload bytes, offset 2s + 3ns.
const GOLDEN: &[u8] =
    b"OFWSCAP\0\x01\0\0\0\x01\0\0\0\x02\0\0\0\0\0\0\0\x03\0\0\0\x02\0\0\0\x02\0\xff";

fn limits() -> DatagramBatchLimits {
    DatagramBatchLimits::new(8, 32768, 65536).unwrap()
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
fn golden_bytes_owned_unicode_binary_and_empty_messages_feed_timed_replay() {
    assert_eq!(
        encode(&[b"\0\xff"], &[Kind::Binary], &[Duration::new(2, 3)]),
        GOLDEN
    );
    let large = vec![0xfe; 20000];
    let payloads: &[&[u8]] = &["é".as_bytes(), b"", b"not JSON", &large];
    let kinds = [Kind::Text, Kind::Binary, Kind::Text, Kind::Binary];
    let offsets = [
        Duration::from_nanos(10),
        Duration::from_nanos(10),
        Duration::from_nanos(20),
        Duration::MAX,
    ];
    let mut bytes = encode(payloads, &kinds, &offsets);
    let capture = WebSocketCapture::read_from(&mut Cursor::new(&bytes), limits()).unwrap();
    bytes.fill(0xa5);
    assert_eq!(capture.len(), 4);
    assert!(!capture.is_empty());
    assert_eq!(capture.total_bytes(), 20010);
    assert_eq!(capture.kinds(), kinds);
    assert_eq!(capture.offsets(), offsets);
    let refs: Vec<_> = capture.payloads().collect();
    assert_eq!(refs, payloads);
    let mut replay = TimedWebSocketFixtureReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.kinds(),
        capture.offsets(),
    )
    .unwrap();
    let mut receive = vec![0xa5; 20001];
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut receive),
        Ok(Decision::Waiting {
            next_offset: offsets[0]
        })
    );
    assert!(receive.iter().all(|byte| *byte == 0xa5));
    for index in 0..4 {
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
    }
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut []),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn transport_signatures_versions_and_type_tags_are_never_guessed() {
    let payloads: &[&[u8]] = &[b"x"];
    let batch = DatagramBatch::new(payloads, limits()).unwrap();
    let mut datagrams = Vec::new();
    write_datagram_capture(&mut datagrams, batch, &[Duration::ZERO]).unwrap();
    let mut stream = Vec::new();
    write_stream_capture(&mut stream, batch, &[Duration::ZERO]).unwrap();
    for bytes in [datagrams, stream] {
        assert!(matches!(
            WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()),
            Err(CaptureError::Container(ContainerError::InvalidMagic))
        ));
    }
    assert!(matches!(
        DatagramCapture::read_from(&mut Cursor::new(GOLDEN), limits()),
        Err(DatagramCaptureError::InvalidMagic)
    ));
    assert!(matches!(
        StreamCapture::read_from(&mut Cursor::new(GOLDEN), limits()),
        Err(StreamCaptureError::Container(ContainerError::InvalidMagic))
    ));
    let mut bytes = GOLDEN.to_vec();
    bytes[8..12].copy_from_slice(&2_u32.to_le_bytes());
    assert!(matches!(
        WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()),
        Err(CaptureError::Container(
            ContainerError::UnsupportedVersion { version: 2 }
        ))
    ));
    for tag in [0, 6, 255] {
        let mut bytes = GOLDEN.to_vec();
        bytes[32] = tag;
        assert!(
            matches!(WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()), Err(CaptureError::UnknownKind { index: 0, tag: actual }) if actual == tag)
        );
    }
    let mut bytes = GOLDEN.to_vec();
    bytes[32] = 1; // The same binary bytes are invalid when tagged text.
    assert!(matches!(
        WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()),
        Err(CaptureError::Replay(ReplayError::InvalidText {
            index: 0,
            ..
        }))
    ));
}

#[test]
fn truncation_trailing_bytes_and_budgets_fail_before_capture_publication() {
    let bytes = encode(
        &[b"a", b"", b"b"],
        &[Kind::Text, Kind::Binary, Kind::Text],
        &[Duration::ZERO; 3],
    );
    for end in 0..bytes.len() {
        assert!(
            matches!(
                WebSocketCapture::read_from(&mut Cursor::new(&bytes[..end]), limits()),
                Err(CaptureError::Container(ContainerError::Truncated { .. }))
            ),
            "cut={end}"
        );
    }
    let mut bytes = bytes;
    bytes.push(0);
    assert!(matches!(
        WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()),
        Err(CaptureError::Container(ContainerError::TrailingData))
    ));
    let mut reader = Cursor::new(GOLDEN);
    assert!(matches!(
        WebSocketCapture::read_from(&mut reader, DatagramBatchLimits::new(1, 1, 1).unwrap()),
        Err(CaptureError::Container(ContainerError::Limit(
            DatagramBatchError::DatagramTooLarge { .. }
        )))
    ));
    assert_eq!(reader.position(), 32); // Neither tag nor rejected payload is read.
    let mut bytes = GOLDEN[..33].to_vec();
    bytes[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        WebSocketCapture::read_from(
            &mut Cursor::new(bytes),
            DatagramBatchLimits::new(1, usize::MAX, usize::MAX).unwrap()
        ),
        Err(CaptureError::Container(ContainerError::Truncated {
            field: "payload",
            ..
        }))
    ));
}

struct ShortWriter {
    bytes: Vec<u8>,
    stop: usize,
}
impl Write for ShortWriter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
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
fn writer_validation_is_atomic_and_io_failures_leave_only_written_prefixes() {
    use std::error::Error as _;
    for (payloads, kinds, offsets) in [
        (&[&b"x"[..]][..], &[Kind::Text][..], &[][..]),
        (&[&b"x"[..]][..], &[][..], &[Duration::ZERO][..]),
        (
            &[&b"\xff"[..]][..],
            &[Kind::Text][..],
            &[Duration::ZERO][..],
        ),
        (
            &[&b"x"[..], &b"y"[..]][..],
            &[Kind::Text; 2][..],
            &[Duration::from_secs(1), Duration::ZERO][..],
        ),
    ] {
        let mut output = b"existing".to_vec();
        assert!(matches!(
            write_websocket_capture(
                &mut output,
                DatagramBatch::new(payloads, limits()).unwrap(),
                kinds,
                offsets
            ),
            Err(CaptureError::Replay(_))
        ));
        assert_eq!(output, b"existing");
    }
    let payloads: &[&[u8]] = &[b"\0\xff"];
    let batch = DatagramBatch::new(payloads, limits()).unwrap();
    for stop in 0..=GOLDEN.len() {
        let mut output = ShortWriter {
            bytes: Vec::new(),
            stop,
        };
        let result =
            write_websocket_capture(&mut output, batch, &[Kind::Binary], &[Duration::new(2, 3)]);
        if stop == GOLDEN.len() {
            result.unwrap();
        } else {
            let error = result.unwrap_err();
            assert!(error.source().is_some());
            assert!(
                matches!(error, CaptureError::Container(ContainerError::Io(ref error)) if error.kind() == io::ErrorKind::BrokenPipe)
            );
        }
        assert_eq!(output.bytes, GOLDEN[..stop]);
    }
    let empty =
        WebSocketCapture::read_from(&mut Cursor::new(encode(&[], &[], &[])), limits()).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.total_bytes(), 0);
    assert!(empty.kinds().is_empty());
    assert!(empty.offsets().is_empty());
}

#[cfg(feature = "binance")]
const TRADE: &str =
    r#"{"e":"aggTrade","s":"BTCUSDT","a":1,"p":"10","q":"2","T":1710000000001,"m":true}"#;

#[cfg(feature = "binance")]
fn assert_binance_replay(capture: &WebSocketCapture) {
    use of_adapters::{
        binance::BinanceAdapter, AdapterConfig, MarketDataAdapter, ProviderKind, RawEvent,
    };
    let refs: Vec<_> = capture.payloads().collect();
    for late in [false, true] {
        let mut adapter = BinanceAdapter::from_config(&AdapterConfig {
            provider: ProviderKind::Binance,
            credentials: None,
            endpoint: Some("mock://binance".into()),
            app_name: None,
        })
        .unwrap();
        let mut replay = TimedWebSocketFixtureReplay::new(
            DatagramBatch::new(&refs, capture.limits()).unwrap(),
            capture.kinds(),
            capture.offsets(),
        )
        .unwrap();
        let mut events = Vec::new();
        let mut binary = Vec::new();
        let mut receive = [0; 1024];
        let mut elapsed = Duration::ZERO;
        loop {
            match replay.poll_into(elapsed, &mut receive).unwrap() {
                Decision::Waiting { next_offset } => {
                    elapsed = if late { Duration::MAX } else { next_offset }
                }
                Decision::Delivered {
                    length,
                    kind: Kind::Text,
                    ..
                } => {
                    adapter.replay_raw_messages(
                        &[std::str::from_utf8(&receive[..length]).unwrap()],
                        &mut events,
                    );
                }
                Decision::Delivered {
                    length,
                    kind: Kind::Binary,
                    ..
                } => binary.push(receive[..length].to_vec()),
                Decision::EndOfInput => break,
                other => panic!("unexpected decision {other:?}"),
            }
        }
        assert_eq!(events.len(), 1);
        assert!(
            matches!(&events[0], RawEvent::Trade(trade) if trade.price == 10000000 && trade.size == 2000 && trade.ts_recv_ns == 0)
        );
        assert_eq!(binary, [b"\xff\0".to_vec()]);
        assert!(adapter
            .health()
            .protocol_info
            .unwrap()
            .contains("parse_errors=1"));
    }
}

#[cfg(feature = "binance")]
#[test]
fn captured_types_drive_punctual_and_late_binance_parser_dispatch() {
    let payloads: &[&[u8]] = &[TRADE.as_bytes(), b"\xff\0", br#"{"e":"aggTrade""#];
    let bytes = encode(
        payloads,
        &[Kind::Text, Kind::Binary, Kind::Text],
        &[Duration::from_nanos(10); 3],
    );
    assert_binance_replay(&WebSocketCapture::read_from(&mut Cursor::new(bytes), limits()).unwrap());
}

#[cfg(all(feature = "binance", not(miri)))]
#[test]
fn native_file_to_timed_binance_replay_preserves_message_types_and_faults() {
    use std::{
        fs::{self, OpenOptions},
        time::SystemTime,
    };
    let path = std::env::temp_dir().join(format!(
        "orderflow-websocket-{}-{}.bin",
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
    let payloads: &[&[u8]] = &[TRADE.as_bytes(), b"\xff\0", br#"{"e":"aggTrade""#];
    write_websocket_capture(
        &mut file,
        DatagramBatch::new(payloads, limits()).unwrap(),
        &[Kind::Text, Kind::Binary, Kind::Text],
        &[Duration::from_nanos(10); 3],
    )
    .unwrap();
    drop(file);
    assert_binance_replay(&WebSocketCapture::open(&path, limits()).unwrap());
}
