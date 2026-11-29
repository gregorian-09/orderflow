//! Unit tests for UDP transport state, validation, and bounded I/O behavior.
//!
//! The suite exercises packet send/receive outcomes, cancellation, multicast setup errors, and
//! unchanged caller buffers on failure. It protects the low-level datagram implementation used by
//! venue adapters; sequencing and protocol recovery are covered by separate tests.

use super::*;

fn source() -> SocketAddr {
    "127.0.0.1:1234".parse().unwrap()
}

#[test]
fn complete_zero_and_exact_bound_datagrams_preserve_unused_output() {
    let scratch = b"abcdefghi";
    for count in [0, 3, 8] {
        let mut output = [42; 10];
        assert_eq!(
            finish_receive(scratch, 8, Ok((count, source())), &mut output).unwrap(),
            DatagramReceive::Data {
                bytes: count,
                source: source()
            }
        );
        assert_eq!(&output[..count], &scratch[..count]);
        assert!(output[count..].iter().all(|byte| *byte == 42));
    }
}

#[test]
fn consumed_oversize_preserves_output_and_reports_only_a_lower_bound() {
    let mut output = [42; 8];
    assert_eq!(
        finish_receive(b"abcdefghi", 8, Ok((9, source())), &mut output).unwrap(),
        DatagramReceive::Oversized {
            source: Some(source()),
            at_least: 9
        }
    );
    assert_eq!(output, [42; 8]);
}

#[test]
fn blocked_interrupted_and_failed_receives_never_publish_partial_scratch() {
    let mut output = [42; 8];
    for kind in [io::ErrorKind::WouldBlock, io::ErrorKind::Interrupted] {
        assert_eq!(
            finish_receive(b"sensitive", 8, Err(io::Error::from(kind)), &mut output).unwrap(),
            DatagramReceive::Pending
        );
        assert_eq!(output, [42; 8]);
    }
    let error = finish_receive(
        b"sensitive",
        8,
        Err(io::Error::new(
            io::ErrorKind::ConnectionReset,
            "sensitive address",
        )),
        &mut output,
    )
    .unwrap_err();
    assert_eq!(output, [42; 8]);
    assert_eq!(error.io_kind(), Some(io::ErrorKind::ConnectionReset));
    assert!(!format!("{error:?} {error}").contains("sensitive"));
}

#[test]
fn sends_distinguish_zero_length_partial_blocking_and_fatal_errors() {
    for count in [0, 8] {
        assert_eq!(
            finish_send(Ok(count), count).unwrap(),
            DatagramSend::Sent(count)
        );
    }
    for kind in [io::ErrorKind::WouldBlock, io::ErrorKind::Interrupted] {
        assert_eq!(
            finish_send(Err(io::Error::from(kind)), 8).unwrap(),
            DatagramSend::Pending
        );
    }
    let short = finish_send(Ok(3), 8).unwrap_err();
    assert_eq!(short.transferred(), 3);
    assert_eq!(short.io_kind(), Some(io::ErrorKind::WriteZero));
    assert_eq!(
        finish_send(Err(io::Error::from(io::ErrorKind::NetworkUnreachable)), 8)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Io
    );
}

#[cfg(windows)]
#[test]
fn winsock_message_size_is_consumed_loss_without_source_or_output() {
    let mut output = [42; 8];
    assert_eq!(
        finish_receive(
            b"sensitive",
            8,
            Err(io::Error::from_raw_os_error(10040)),
            &mut output
        )
        .unwrap(),
        DatagramReceive::Oversized {
            source: None,
            at_least: 9
        }
    );
    assert_eq!(output, [42; 8]);
}
