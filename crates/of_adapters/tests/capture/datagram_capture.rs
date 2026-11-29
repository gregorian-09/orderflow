//! Tests serialization and validation of captured datagram batches.
//!
//! The fixtures pin literal container bytes, packet boundaries, empty payloads, ownership after
//! loading, and rejection of truncated or over-limit input. Timed replay tests consume the same
//! persisted representation through a separate integration target.

use std::{
    io::{self, Cursor, Read, Write},
    time::Duration,
};

use of_adapters::{
    write_datagram_capture, CmeMdpChannelAdmission, CmeMdpChannelSequencer, CmeMdpFeed,
    DatagramBatch, DatagramBatchError, DatagramBatchLimits, DatagramCapture,
    DatagramCaptureError as CaptureError, TimedDatagramFixtureReplay,
    TimedDatagramReplayDecision as Decision,
};

// Independent literal for v1: one packet, offset 2s + 3ns, two payload bytes.
const GOLDEN: &[u8] = b"OFDGCAP\0\x01\0\0\0\x01\0\0\0\x02\0\0\0\0\0\0\0\x03\0\0\0\x02\0\0\0\0\xff";

fn limits(count: usize, packet: usize, total: usize) -> DatagramBatchLimits {
    DatagramBatchLimits::new(count, packet, total).unwrap()
}

fn encode(packets: &[&[u8]], offsets: &[Duration]) -> Vec<u8> {
    let batch = DatagramBatch::new(packets, limits(8, 32768, 65536)).unwrap();
    let mut bytes = Vec::new();
    write_datagram_capture(&mut bytes, batch, offsets).unwrap();
    bytes
}

#[test]
fn wire_bytes_match_a_literal_and_owned_payloads_feed_timed_replay() {
    assert_eq!(encode(&[b"\0\xff"], &[Duration::new(2, 3)]), GOLDEN);
    let maximum = Duration::new(u64::MAX, 999_999_999);
    let large = vec![0x5a; 20_000]; // More than one payload-read chunk.
    let packets: &[&[u8]] = &[b"abc", b"", &large];
    let offsets = [Duration::ZERO, Duration::ZERO, maximum];
    let mut bytes = encode(packets, &offsets);
    let capture =
        DatagramCapture::read_from(&mut Cursor::new(&bytes), limits(3, 20000, 20003)).unwrap();
    bytes.fill(0xff); // Capture ownership must outlive reused input buffers.
    assert_eq!(capture.len(), 3);
    assert_eq!(capture.total_bytes(), 20003);
    assert_eq!(capture.offsets(), offsets);
    let packets: Vec<_> = capture.datagrams().collect();
    assert_eq!(packets, vec![&b"abc"[..], &b""[..], &large]);
    let mut replay = TimedDatagramFixtureReplay::new(
        DatagramBatch::new(&packets, capture.limits()).unwrap(),
        capture.offsets(),
    )
    .unwrap();
    let mut receive = vec![0xa5; 20001];
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut receive).unwrap(),
        Decision::Delivered {
            length: 3,
            offset: Duration::ZERO
        }
    );
    assert_eq!(
        replay.poll_into(Duration::ZERO, &mut []).unwrap(),
        Decision::Delivered {
            length: 0,
            offset: Duration::ZERO
        }
    );
    assert_eq!(
        replay.poll_into(maximum, &mut receive).unwrap(),
        Decision::Delivered {
            length: 20000,
            offset: maximum
        }
    );
    assert_eq!(&receive[..20000], large);
    assert_eq!(receive[20000], 0xa5);
    assert_eq!(
        replay.poll_into(maximum, &mut receive).unwrap(),
        Decision::EndOfInput
    );
}

#[test]
fn every_truncated_prefix_is_rejected_including_between_complete_records() {
    let bytes = encode(&[b"abc", b"", b"d"], &[Duration::ZERO; 3]);
    for cut in 0..bytes.len() {
        let error = DatagramCapture::read_from(&mut Cursor::new(&bytes[..cut]), limits(3, 3, 4))
            .unwrap_err();
        assert!(
            matches!(error, CaptureError::Truncated { .. }),
            "cut={cut}: {error}"
        );
    }
    let capture = DatagramCapture::read_from(&mut Cursor::new(&bytes), limits(3, 3, 4)).unwrap();
    assert_eq!(
        capture.datagrams().collect::<Vec<_>>(),
        vec![&b"abc"[..], &b""[..], &b"d"[..]]
    );
    let mut extra = bytes;
    extra.extend_from_slice(b"extra");
    assert!(matches!(
        DatagramCapture::read_from(&mut Cursor::new(extra), limits(3, 3, 4)),
        Err(CaptureError::TrailingData)
    ));
}

#[test]
fn invalid_identity_and_timestamps_are_rejected_before_payload_admission() {
    let mut bytes = GOLDEN.to_vec();
    bytes[0] ^= 0xff;
    assert!(matches!(
        DatagramCapture::read_from(&mut Cursor::new(bytes), limits(2, 4, 8)),
        Err(CaptureError::InvalidMagic)
    ));
    let mut bytes = GOLDEN.to_vec();
    bytes[8..12].copy_from_slice(&2_u32.to_le_bytes());
    let mut input = Cursor::new(bytes);
    assert!(matches!(
        DatagramCapture::read_from(&mut input, limits(2, 4, 8)),
        Err(CaptureError::UnsupportedVersion { version: 2 })
    ));
    assert_eq!(input.position(), 16);
    for nanos in [1_000_000_000_u32, u32::MAX] {
        let mut bytes = GOLDEN.to_vec();
        bytes[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
        bytes[24..28].copy_from_slice(&nanos.to_le_bytes());
        let mut input = Cursor::new(bytes);
        assert!(matches!(
            DatagramCapture::read_from(&mut input, limits(2, 4, 8)),
            Err(CaptureError::InvalidNanoseconds { record: 0, .. })
        ));
        assert_eq!(input.position(), 32);
    }
    let mut bytes = encode(
        &[b"ab", b"cd"],
        &[Duration::from_secs(1), Duration::from_secs(2)],
    );
    bytes[34..42].copy_from_slice(&0_u64.to_le_bytes());
    let mut input = Cursor::new(bytes);
    assert!(matches!(
        DatagramCapture::read_from(&mut input, limits(2, 4, 8)),
        Err(CaptureError::ReversedOffset { record: 1 })
    ));
    assert_eq!(input.position(), 50); // Reversed record's payload is not read.
}

#[test]
fn count_packet_and_aggregate_limits_are_checked_before_reading_rejected_payloads() {
    let bytes = encode(&[b"abc", b"def"], &[Duration::ZERO; 2]);
    for (budget, consumed, expected) in [
        (limits(1, 3, 6), 16, "count"),
        (limits(2, 2, 6), 32, "packet"),
        (limits(2, 3, 5), 51, "total"),
    ] {
        let mut input = Cursor::new(&bytes);
        let error = DatagramCapture::read_from(&mut input, budget).unwrap_err();
        match (expected, error) {
            (
                "count",
                CaptureError::Limit(DatagramBatchError::TooManyDatagrams { count: 2, max: 1 }),
            )
            | (
                "packet",
                CaptureError::Limit(DatagramBatchError::DatagramTooLarge {
                    index: 0,
                    length: 3,
                    max: 2,
                }),
            )
            | (
                "total",
                CaptureError::Limit(DatagramBatchError::TotalBytesTooLarge { total: 6, max: 5 }),
            ) => {}
            (_, error) => panic!("unexpected {expected} rejection: {error}"),
        }
        assert_eq!(input.position(), consumed);
    }
    let mut bytes = GOLDEN[..32].to_vec();
    bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut input = Cursor::new(bytes);
    assert!(matches!(
        DatagramCapture::read_from(&mut input, limits(2, 4, 8)),
        Err(CaptureError::Limit(
            DatagramBatchError::TooManyDatagrams { .. }
        ))
    ));
    assert_eq!(input.position(), 16);
}

#[test]
fn forged_large_length_does_not_allocate_declared_payload_before_bytes_arrive() {
    let mut bytes = GOLDEN[..32].to_vec();
    bytes[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        DatagramCapture::read_from(&mut Cursor::new(bytes), limits(1, usize::MAX, usize::MAX)),
        Err(CaptureError::Truncated {
            field: "payload",
            record: Some(0)
        })
    ));
}

struct ShortReader<'a> {
    input: Cursor<&'a [u8]>,
    fail_at: Option<u64>,
    interrupt: bool,
    interrupt_at: Option<u64>,
}

impl Read for ShortReader<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.interrupt {
            self.interrupt = false;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.interrupt_at == Some(self.input.position()) {
            self.interrupt_at = None;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.fail_at == Some(self.input.position()) {
            return Err(io::ErrorKind::ConnectionReset.into());
        }
        let available = self
            .fail_at
            .map_or(3, |at| (at - self.input.position()).min(3) as usize);
        let count = out.len().min(available);
        self.input.read(&mut out[..count])
    }
}

struct ShortWriter {
    output: Vec<u8>,
    fail_at: Option<usize>,
    interrupt: bool,
}

impl Write for ShortWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.interrupt {
            self.interrupt = false;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.fail_at == Some(self.output.len()) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let available = self.fail_at.map_or(3, |at| (at - self.output.len()).min(3));
        let count = bytes.len().min(available);
        self.output.extend_from_slice(&bytes[..count]);
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn short_io_interruptions_and_real_io_errors_preserve_their_contracts() {
    use std::error::Error as _;
    let budget = limits(1, 2, 2);
    let mut input = ShortReader {
        input: Cursor::new(GOLDEN),
        fail_at: None,
        interrupt: true,
        interrupt_at: Some(GOLDEN.len() as u64),
    };
    let capture = DatagramCapture::read_from(&mut input, budget).unwrap();
    let packets: Vec<_> = capture.datagrams().collect();
    let batch = DatagramBatch::new(&packets, budget).unwrap();
    let mut output = ShortWriter {
        output: Vec::new(),
        fail_at: None,
        interrupt: true,
    };
    write_datagram_capture(&mut output, batch, capture.offsets()).unwrap();
    assert_eq!(output.output, GOLDEN);
    for at in [0, 5, 16, 31, 33] {
        let mut input = ShortReader {
            input: Cursor::new(GOLDEN),
            fail_at: Some(at),
            interrupt: false,
            interrupt_at: None,
        };
        let error = DatagramCapture::read_from(&mut input, budget).unwrap_err();
        assert!(error.source().is_some());
        assert!(
            matches!(error, CaptureError::Io(ref error) if error.kind() == io::ErrorKind::ConnectionReset)
        );
        let mut output = ShortWriter {
            output: Vec::new(),
            fail_at: Some(at as usize),
            interrupt: false,
        };
        let error = write_datagram_capture(&mut output, batch, capture.offsets()).unwrap_err();
        assert!(
            matches!(error, CaptureError::Io(ref error) if error.kind() == io::ErrorKind::BrokenPipe)
        );
        assert_eq!(output.output, GOLDEN[..at as usize]);
    }
    let mut input = ShortReader {
        input: Cursor::new(GOLDEN),
        fail_at: Some(GOLDEN.len() as u64),
        interrupt: false,
        interrupt_at: None,
    };
    assert!(matches!(DatagramCapture::read_from(&mut input, budget),
        Err(CaptureError::Io(ref error)) if error.kind() == io::ErrorKind::ConnectionReset));
}

#[test]
fn invalid_write_schedules_leave_existing_destination_untouched_and_empty_capture_is_valid() {
    let packets: &[&[u8]] = &[b"a", b"b"];
    let batch = DatagramBatch::new(packets, limits(2, 1, 2)).unwrap();
    for offsets in [
        &[Duration::ZERO][..],
        &[Duration::from_secs(1), Duration::ZERO],
    ] {
        let mut destination = b"existing".to_vec();
        assert!(matches!(
            write_datagram_capture(&mut destination, batch, offsets),
            Err(CaptureError::Schedule(_))
        ));
        assert_eq!(destination, b"existing");
    }
    let empty = encode(&[], &[]);
    let capture = DatagramCapture::read_from(&mut Cursor::new(empty), limits(1, 1, 1)).unwrap();
    assert!(capture.is_empty());
    assert_eq!(capture.total_bytes(), 0);
    assert!(capture.offsets().is_empty());
}

fn cme_packets() -> Vec<Vec<u8>> {
    let mut first = vec![100, 0, 0, 0];
    first.extend_from_slice(&1_000_u64.to_le_bytes());
    first.extend_from_slice(&[11, 0, 2, 0, 7, 0, 9, 0, 1, 2, 3]);
    let mut gap = first.clone();
    gap[..4].copy_from_slice(&102_u32.to_le_bytes());
    let mut late = first.clone();
    late[..4].copy_from_slice(&101_u32.to_le_bytes());
    vec![first.clone(), first, gap, late]
}

fn assert_cme_replay(capture: &DatagramCapture) {
    let packets: Vec<_> = capture.datagrams().collect();
    let batch = DatagramBatch::new(&packets, capture.limits()).unwrap();
    let mut replay = TimedDatagramFixtureReplay::new(batch, capture.offsets()).unwrap();
    for _ in 0..2 {
        let mut channel = CmeMdpChannelSequencer::new();
        let mut receive = [0; 23];
        let mut outcomes = Vec::new();
        for &offset in capture.offsets() {
            let Decision::Delivered { length, .. } =
                replay.poll_into(offset, &mut receive).unwrap()
            else {
                panic!("packet is due")
            };
            outcomes.push(
                match channel
                    .admit_bytes(CmeMdpFeed::A, &receive[..length])
                    .unwrap()
                {
                    CmeMdpChannelAdmission::First { .. } => "first",
                    CmeMdpChannelAdmission::Duplicate { .. } => "duplicate",
                    CmeMdpChannelAdmission::Gap { .. } => "gap",
                    CmeMdpChannelAdmission::AwaitingRecovery { .. } => "blocked",
                    other => panic!("unexpected admission: {other:?}"),
                },
            );
        }
        assert_eq!(outcomes, ["first", "duplicate", "gap", "blocked"]);
        assert!(channel.recovery_required());
        replay.rewind();
    }
}

#[test]
fn loaded_capture_replays_cme_duplicates_gaps_and_recovery_without_losing_boundaries() {
    let packets = cme_packets();
    let refs: Vec<_> = packets.iter().map(Vec::as_slice).collect();
    let offsets = [
        Duration::ZERO,
        Duration::ZERO,
        Duration::from_nanos(1),
        Duration::from_nanos(2),
    ];
    let capture =
        DatagramCapture::read_from(&mut Cursor::new(encode(&refs, &offsets)), limits(4, 23, 92))
            .unwrap();
    assert_cme_replay(&capture);
}

#[test]
#[cfg(not(miri))]
fn file_writer_loader_and_timed_profile_replay_work_end_to_end() {
    use std::{
        fs::{self, OpenOptions},
        time::SystemTime,
    };
    let path = std::env::temp_dir().join(format!(
        "orderflow-capture-{}-{}.bin",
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
    let packets = cme_packets();
    let refs: Vec<_> = packets.iter().map(Vec::as_slice).collect();
    let budget = limits(4, 23, 92);
    write_datagram_capture(
        &mut file,
        DatagramBatch::new(&refs, budget).unwrap(),
        &[Duration::ZERO; 4],
    )
    .unwrap();
    drop(file);
    assert_cme_replay(&DatagramCapture::open(&path, budget).unwrap());
}
