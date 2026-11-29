//! Unit tests for stream connection, partial I/O, and TLS configuration behavior.
//!
//! The cases verify pending/complete transitions, bounded reads and writes, cancellation, peer
//! validation, and preservation of buffered state across retryable operations. Protocol framing is
//! tested independently above this transport layer.

use super::*;
use crate::transport::TransportCancellation;
use std::{collections::VecDeque, time::Duration};

fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(30), TransportCancellation::default()).unwrap()
}

enum Action {
    Accept(usize),
    Error(io::ErrorKind),
}

struct Writer {
    actions: VecDeque<Action>,
    bytes: Vec<u8>,
    inputs: Vec<Vec<u8>>,
    pointers: Vec<usize>,
}

impl Writer {
    fn new(actions: impl IntoIterator<Item = Action>) -> Self {
        Self {
            actions: actions.into_iter().collect(),
            bytes: Vec::new(),
            inputs: Vec::new(),
            pointers: Vec::new(),
        }
    }
}

impl Write for Writer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.inputs.push(bytes.to_vec());
        self.pointers.push(bytes.as_ptr() as usize);
        match self.actions.pop_front().expect("unexpected retry") {
            Action::Accept(count) => {
                let count = count.min(bytes.len());
                self.bytes.extend_from_slice(&bytes[..count]);
                Ok(count)
            }
            Action::Error(kind) => Err(io::Error::from(kind)),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn pending(control: TransportControl) -> PendingSend {
    PendingSend {
        bytes: b"abcdef".to_vec(),
        offset: 0,
        control: Some(control),
    }
}

#[test]
fn retries_keep_exact_suffix_and_address_without_duplicate_bytes() {
    let mut send = pending(control());
    let mut writer = Writer::new([
        Action::Accept(2),
        Action::Error(io::ErrorKind::WouldBlock),
        Action::Error(io::ErrorKind::Interrupted),
        Action::Accept(1),
        Action::Accept(3),
    ]);
    for _ in 0..4 {
        assert_eq!(send.poll(&mut writer).unwrap(), StreamSend::Pending);
    }
    assert_eq!(send.poll(&mut writer).unwrap(), StreamSend::Complete(6));
    assert_eq!(writer.bytes, b"abcdef");
    assert_eq!(
        writer.inputs,
        [
            b"abcdef".to_vec(),
            b"cdef".to_vec(),
            b"cdef".to_vec(),
            b"cdef".to_vec(),
            b"def".to_vec()
        ]
    );
    assert_eq!(writer.pointers[1], writer.pointers[2]);
    assert_eq!(writer.pointers[2], writer.pointers[3]);
    assert!(send.control.is_none());
    assert!(send.bytes.is_empty());
    assert_eq!(send.offset, 0);
}

#[test]
fn failed_partial_send_reports_confirmed_offset_and_retains_bytes() {
    for kind in [io::ErrorKind::BrokenPipe, io::ErrorKind::ConnectionReset] {
        let mut send = pending(control());
        let mut writer = Writer::new([Action::Accept(2), Action::Error(kind)]);
        assert_eq!(send.poll(&mut writer).unwrap(), StreamSend::Pending);
        let error = send.poll(&mut writer).unwrap_err();
        assert_eq!(error.io_kind(), Some(kind));
        assert_eq!(error.transferred(), 2);
        assert_eq!(send.bytes, b"abcdef");
        assert_eq!(send.offset, 2);
    }
}

#[test]
fn cancellation_after_partial_send_prevents_further_write() {
    let cancellation = TransportCancellation::default();
    let control = TransportControl::new(Duration::from_secs(30), cancellation.clone()).unwrap();
    let mut send = pending(control);
    let mut writer = Writer::new([Action::Accept(2)]);
    assert_eq!(send.poll(&mut writer).unwrap(), StreamSend::Pending);
    cancellation.cancel();
    let error = send.poll(&mut writer).unwrap_err();
    assert_eq!(error.kind(), TransportErrorKind::Cancelled);
    assert_eq!(error.transferred(), 2);
    assert_eq!(writer.bytes, b"ab");
}

#[test]
fn zero_write_is_fatal_and_empty_message_completes_without_io() {
    let mut send = pending(control());
    let mut writer = Writer::new([Action::Accept(0)]);
    assert_eq!(
        send.poll(&mut writer).unwrap_err().io_kind(),
        Some(io::ErrorKind::WriteZero)
    );
    send.bytes.clear();
    assert_eq!(send.poll(&mut writer).unwrap(), StreamSend::Complete(0));
}

#[test]
fn deadline_is_shared_not_refreshed_by_clone() {
    let original =
        TransportControl::new(Duration::from_millis(1), TransportCancellation::default()).unwrap();
    let copied = original.clone();
    std::thread::sleep(Duration::from_millis(2));
    assert_eq!(
        original.remaining().unwrap_err().kind(),
        TransportErrorKind::TimedOut
    );
    assert_eq!(
        copied.remaining().unwrap_err().kind(),
        TransportErrorKind::TimedOut
    );
}

#[test]
fn configuration_bounds_and_redaction() {
    for (receive, send) in [(0, 1), (1, 0), (16_777_217, 1), (1, usize::MAX)] {
        assert_eq!(
            StreamLimits::new(receive, send).unwrap_err().kind(),
            TransportErrorKind::InvalidInput
        );
    }
    assert!(TransportControl::new(Duration::ZERO, TransportCancellation::default()).is_err());
    for name in [
        "",
        "https://localhost",
        "secret@localhost",
        "foo/bar",
        "foo\r\nsecret",
        "-bad.test",
        "bad-.test",
        "a..b",
        "é.test",
    ] {
        assert!(TransportTlsConfig::new(name).is_err(), "accepted {name:?}");
    }
    for name in ["localhost", "example.test", "127.0.0.1", "::1"] {
        assert!(TransportTlsConfig::new(name).is_ok());
    }
    let error = TransportError::io(io::Error::other("password=secret"));
    assert!(!format!("{error} {error:?}").contains("secret"));
    let mut tls = TransportTlsConfig::new("localhost").unwrap();
    assert!(tls
        .set_identity_pkcs12(b"private material", "password=secret")
        .is_err());
    assert!(tls.add_root_pem(b"private material").is_err());
    let debug = format!("{tls:?}");
    assert!(!debug.contains("private"));
    assert!(!debug.contains("secret"));
    assert!(debug.contains("additional_root_count: 0"));
    assert!(debug.contains("identity_present: false"));
}
