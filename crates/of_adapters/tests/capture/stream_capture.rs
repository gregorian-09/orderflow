//! Tests the persistent container format for captured stream chunks.
//!
//! Golden wire bytes and owned round trips cover empty chunks, timed partial delivery, transport
//! identity, version checks, and malformed input. The stream replay integration tests exercise how
//! these loaded chunks are consumed by bounded readers.

use std::{
    io::{self, Cursor, Write},
    time::Duration,
};

use of_adapters::{
    write_datagram_capture, write_stream_capture, CaptureContainerError as ContainerError,
    DatagramBatch, DatagramBatchError, DatagramBatchLimits, DatagramCapture, DatagramCaptureError,
    StreamCapture, StreamCaptureError as CaptureError, TimedStreamFixtureReplay,
    TimedStreamReplayDecision as Decision,
};

// Independent v1 literal: two bytes at 2 seconds plus 3 nanoseconds.
const GOLDEN: &[u8] = b"OFSTCAP\0\x01\0\0\0\x01\0\0\0\x02\0\0\0\0\0\0\0\x03\0\0\0\x02\0\0\0\0\xff";

fn limits() -> DatagramBatchLimits {
    DatagramBatchLimits::new(8, 32768, 65536).unwrap()
}

fn encode(chunks: &[&[u8]], offsets: &[Duration]) -> Vec<u8> {
    let mut output = Vec::new();
    write_stream_capture(
        &mut output,
        DatagramBatch::new(chunks, limits()).unwrap(),
        offsets,
    )
    .unwrap();
    output
}

#[test]
fn golden_bytes_and_owned_chunks_preserve_empty_and_partial_timed_delivery() {
    assert_eq!(encode(&[b"\0\xff"], &[Duration::new(2, 3)]), GOLDEN);
    let large = vec![0x5a; 20000]; // Exercise several bounded payload reads.
    let chunks: &[&[u8]] = &[b"abc", b"", &large];
    let offsets = [Duration::ZERO, Duration::ZERO, Duration::MAX];
    let mut bytes = encode(chunks, &offsets);
    let capture = StreamCapture::read_from(&mut Cursor::new(&bytes), limits()).unwrap();
    bytes.fill(0xff);
    assert_eq!(capture.len(), 3);
    assert!(!capture.is_empty());
    assert_eq!(capture.total_bytes(), 20003);
    assert_eq!(capture.offsets(), offsets);
    let refs: Vec<_> = capture.chunks().collect();
    assert_eq!(refs, chunks);
    let mut replay = TimedStreamFixtureReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.offsets(),
    )
    .unwrap();
    let mut receive = [0xa5; 2];
    let mut delivered = Vec::new();
    while let Decision::Delivered { length, offset } =
        replay.poll_into(Duration::ZERO, &mut receive).unwrap()
    {
        assert_eq!(offset, Duration::ZERO);
        delivered.extend_from_slice(&receive[..length]);
    }
    assert_eq!(delivered, b"abc");
    assert_eq!(replay.remaining_chunks(), 1);
    let mut receive = vec![0xa5; 20001];
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut receive),
        Ok(Decision::Delivered {
            length: 20000,
            offset: Duration::MAX
        })
    );
    assert_eq!(&receive[..20000], large);
    assert_eq!(receive[20000], 0xa5);
    assert_eq!(
        replay.poll_into(Duration::MAX, &mut receive),
        Ok(Decision::EndOfInput)
    );
}

#[test]
fn loaders_reject_other_transport_identity_and_unknown_versions() {
    let mut datagram = Vec::new();
    write_datagram_capture(
        &mut datagram,
        DatagramBatch::new(&[b"x"], limits()).unwrap(),
        &[Duration::ZERO],
    )
    .unwrap();
    assert!(matches!(
        StreamCapture::read_from(&mut Cursor::new(datagram), limits()),
        Err(CaptureError::Container(ContainerError::InvalidMagic))
    ));
    assert!(matches!(
        DatagramCapture::read_from(&mut Cursor::new(GOLDEN), limits()),
        Err(DatagramCaptureError::InvalidMagic)
    ));
    let mut bytes = GOLDEN.to_vec();
    bytes[8..12].copy_from_slice(&2_u32.to_le_bytes());
    let mut reader = Cursor::new(bytes);
    assert!(matches!(
        StreamCapture::read_from(&mut reader, limits()),
        Err(CaptureError::Container(
            ContainerError::UnsupportedVersion { version: 2 }
        ))
    ));
    assert_eq!(reader.position(), 16);
}

#[test]
fn truncated_containers_and_hostile_headers_never_publish_partial_capture() {
    let bytes = encode(&[b"ab", b"", b"c"], &[Duration::ZERO; 3]);
    for end in 0..bytes.len() {
        assert!(matches!(
            StreamCapture::read_from(&mut Cursor::new(&bytes[..end]), limits()),
            Err(CaptureError::Container(ContainerError::Truncated { .. }))
        ));
    }
    let mut extra = bytes;
    extra.push(0);
    assert!(matches!(
        StreamCapture::read_from(&mut Cursor::new(extra), limits()),
        Err(CaptureError::Container(ContainerError::TrailingData))
    ));
    let mut bytes = GOLDEN.to_vec();
    bytes[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        StreamCapture::read_from(&mut Cursor::new(bytes), limits()),
        Err(CaptureError::Container(
            ContainerError::InvalidNanoseconds { record: 0, .. }
        ))
    ));
    let mut bytes = encode(&[b"a", b"b"], &[Duration::ZERO; 2]);
    bytes[16..24].copy_from_slice(&1_u64.to_le_bytes());
    assert!(matches!(
        StreamCapture::read_from(&mut Cursor::new(bytes), limits()),
        Err(CaptureError::Container(ContainerError::ReversedOffset {
            record: 1
        }))
    ));
    let mut reader = Cursor::new(GOLDEN);
    let small = DatagramBatchLimits::new(1, 1, 1).unwrap();
    assert!(matches!(
        StreamCapture::read_from(&mut reader, small),
        Err(CaptureError::Container(ContainerError::Limit(
            DatagramBatchError::DatagramTooLarge { .. }
        )))
    ));
    assert_eq!(reader.position(), 32);
    // Payload size is in budget but the bytes do not exist: no giant reservation.
    let mut bytes = GOLDEN[..32].to_vec();
    bytes[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        StreamCapture::read_from(
            &mut Cursor::new(bytes),
            DatagramBatchLimits::new(1, usize::MAX, usize::MAX).unwrap()
        ),
        Err(CaptureError::Container(ContainerError::Truncated {
            field: "payload",
            ..
        }))
    ));
}

struct FailingWriter {
    bytes: Vec<u8>,
    stop: usize,
}
impl Write for FailingWriter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if self.bytes.len() == self.stop {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let length = input.len().min(3).min(self.stop - self.bytes.len());
        self.bytes.extend_from_slice(&input[..length]);
        Ok(length)
    }
    fn flush(&mut self) -> io::Result<()> {
        panic!("writer must not flush implicitly")
    }
}

#[test]
fn validation_precedes_writes_and_io_failure_retains_only_the_written_prefix() {
    use std::error::Error as _;
    let chunks: &[&[u8]] = &[b"a", b"b"];
    let batch = DatagramBatch::new(chunks, limits()).unwrap();
    for offsets in [
        &[Duration::ZERO][..],
        &[Duration::from_secs(1), Duration::ZERO],
    ] {
        let mut output = b"existing".to_vec();
        assert!(matches!(
            write_stream_capture(&mut output, batch, offsets),
            Err(CaptureError::Schedule(_))
        ));
        assert_eq!(output, b"existing");
    }
    let chunks = [&b"\0\xff"[..]];
    let batch = DatagramBatch::new(&chunks, limits()).unwrap();
    for stop in [0, 5, 16, 31, 33, GOLDEN.len()] {
        let mut writer = FailingWriter {
            bytes: Vec::new(),
            stop,
        };
        let result = write_stream_capture(&mut writer, batch, &[Duration::new(2, 3)]);
        if stop == GOLDEN.len() {
            result.unwrap();
        } else {
            let error = result.unwrap_err();
            assert!(error.source().is_some());
            assert!(
                matches!(error, CaptureError::Container(ContainerError::Io(ref e)) if e.kind() == io::ErrorKind::BrokenPipe)
            );
        }
        assert_eq!(writer.bytes, GOLDEN[..stop]);
    }
    let empty = StreamCapture::read_from(&mut Cursor::new(encode(&[], &[])), limits()).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.total_bytes(), 0);
    assert!(empty.offsets().is_empty());
}

#[cfg(feature = "soupbintcp")]
fn assert_soup_replay(capture: &StreamCapture) {
    use of_adapters::soupbintcp::{SoupBinTcpFramer, SoupBinTcpPacketType};
    let refs: Vec<_> = capture.chunks().collect();
    let mut replay = TimedStreamFixtureReplay::new(
        DatagramBatch::new(&refs, capture.limits()).unwrap(),
        capture.offsets(),
    )
    .unwrap();
    for late in [false, true] {
        let mut scratch = [0; 32];
        let mut framer = SoupBinTcpFramer::new(&mut scratch, 16).unwrap();
        let mut receive = [0; 2];
        let mut elapsed = Duration::ZERO;
        let mut packets = Vec::new();
        loop {
            match replay.poll_into(elapsed, &mut receive).unwrap() {
                Decision::Waiting { next_offset } => {
                    elapsed = if late { Duration::MAX } else { next_offset }
                }
                Decision::Delivered { length, .. } => {
                    framer.push(&receive[..length]).unwrap();
                    while let Some(packet) = framer.next_packet().unwrap() {
                        packets.push((packet.packet_type(), packet.payload().to_vec()));
                    }
                }
                Decision::EndOfInput => break,
                _ => panic!("unexpected future decision"),
            }
        }
        framer.validate_end_of_input().unwrap();
        assert_eq!(
            packets,
            [
                (SoupBinTcpPacketType::SequencedData, b"ABC".to_vec()),
                (SoupBinTcpPacketType::ServerHeartbeat, vec![])
            ]
        );
        replay.rewind();
    }
}

#[cfg(feature = "soupbintcp")]
#[test]
fn captured_split_and_coalesced_frames_feed_punctual_and_late_soup_replay() {
    let chunks: &[&[u8]] = &[b"\0", b"", b"\x04SABC\0\x01H"];
    let bytes = encode(
        chunks,
        &[Duration::ZERO, Duration::ZERO, Duration::from_nanos(10)],
    );
    assert_soup_replay(&StreamCapture::read_from(&mut Cursor::new(bytes), limits()).unwrap());
}

#[cfg(all(feature = "soupbintcp", not(miri)))]
#[test]
fn file_writer_loader_and_timed_soup_replay_work_end_to_end() {
    use std::{
        fs::{self, OpenOptions},
        time::SystemTime,
    };
    let path = std::env::temp_dir().join(format!(
        "orderflow-stream-{}-{}.bin",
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
    let chunks: &[&[u8]] = &[b"\0\x04S", b"", b"ABC\0\x01H"];
    write_stream_capture(
        &mut file,
        DatagramBatch::new(chunks, limits()).unwrap(),
        &[Duration::from_nanos(10); 3],
    )
    .unwrap();
    drop(file);
    assert_soup_replay(&StreamCapture::open(&path, limits()).unwrap());
}
