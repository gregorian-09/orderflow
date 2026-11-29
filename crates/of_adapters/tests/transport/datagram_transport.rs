//! Native bounded UDP/multicast journeys. All test traffic stays on the local host.
//!
//! Test cases include `udp_exact_bound_empty_datagrams_and_reply_preserve_sources`,
//! `maximum_portable_udp_payload_is_delivered_without_truncation`,
//! `small_buffer_cancellation_and_expiry_do_not_consume_queued_datagram`,
//! `consumed_oversize_is_explicit_loss_followed_by_intact_next_packet`, among related boundary
//! cases. The file is grouped under `crates/of_adapters/tests/transport` beside `http_transport`,
//! `stream_end_of_input`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use of_adapters::transport::{
    DatagramConfig, DatagramReceive, DatagramSend, DatagramState, DatagramTransport,
    MulticastMembership, TransportCancellation, TransportControl, TransportErrorKind,
};
use std::{
    io,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    thread,
    time::Duration,
};

fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(5), TransportCancellation::default()).unwrap()
}

fn config(address: &str, cap: usize) -> DatagramConfig {
    DatagramConfig::new(address.parse().unwrap(), cap).unwrap()
}

fn next(
    backend: &mut DatagramTransport,
    output: &mut [u8],
    control: &TransportControl,
) -> DatagramReceive {
    loop {
        match backend.try_receive(output, control).unwrap() {
            DatagramReceive::Pending => thread::sleep(Duration::from_millis(1)),
            other => return other,
        }
    }
}

fn send(
    backend: &mut DatagramTransport,
    payload: &[u8],
    destination: SocketAddr,
    control: &TransportControl,
) {
    loop {
        match backend.try_send_to(payload, destination, control).unwrap() {
            DatagramSend::Pending => thread::sleep(Duration::from_millis(1)),
            DatagramSend::Sent(count) => {
                assert_eq!(count, payload.len());
                return;
            }
        }
    }
}

#[test]
fn udp_exact_bound_empty_datagrams_and_reply_preserve_sources() {
    let control = control();
    let mut first = DatagramTransport::bind(&config("127.0.0.1:0", 32), &control).unwrap();
    let mut second = DatagramTransport::bind(&config("127.0.0.1:0", 32), &control).unwrap();
    let mut output = [42; 40];
    send(&mut first, &[7; 32], second.local_address(), &control);
    assert_eq!(
        next(&mut second, &mut output, &control),
        DatagramReceive::Data {
            bytes: 32,
            source: first.local_address()
        }
    );
    assert_eq!(&output[..32], &[7; 32]);
    assert_eq!(&output[32..], &[42; 8]);
    output.fill(42);
    send(&mut second, b"", first.local_address(), &control);
    assert_eq!(
        next(&mut first, &mut output, &control),
        DatagramReceive::Data {
            bytes: 0,
            source: second.local_address()
        }
    );
    assert_eq!(output, [42; 40]);
    assert_eq!(first.state(), DatagramState::Bound);
    send(&mut first, b"after empty", second.local_address(), &control);
    assert_eq!(
        next(&mut second, &mut output, &control),
        DatagramReceive::Data {
            bytes: 11,
            source: first.local_address()
        }
    );
    assert_eq!(&output[..11], b"after empty");
}

#[test]
fn maximum_portable_udp_payload_is_delivered_without_truncation() {
    let control = control();
    for address in ["127.0.0.1:0", "[::1]:0"] {
        let mut sender = DatagramTransport::bind(&config(address, 65_507), &control).unwrap();
        let mut receiver = DatagramTransport::bind(&config(address, 65_507), &control).unwrap();
        let payload = vec![7; 65_507];
        send(&mut sender, &payload, receiver.local_address(), &control);
        let mut output = vec![42; 65_507];
        assert_eq!(
            next(&mut receiver, &mut output, &control),
            DatagramReceive::Data {
                bytes: payload.len(),
                source: sender.local_address(),
            }
        );
        assert_eq!(output, payload);
        assert_eq!(
            sender
                .try_send_to(&vec![7; 65_508], receiver.local_address(), &control)
                .unwrap_err()
                .kind(),
            TransportErrorKind::LimitExceeded
        );
        assert_eq!(sender.state(), DatagramState::Bound);
    }
}

#[test]
fn small_buffer_cancellation_and_expiry_do_not_consume_queued_datagram() {
    let control = control();
    let mut receiver = DatagramTransport::bind(&config("127.0.0.1:0", 32), &control).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    sender
        .send_to(b"retained", receiver.local_address())
        .unwrap();
    let mut small = [42; 31];
    assert_eq!(
        receiver
            .try_receive(&mut small, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidInput
    );
    assert_eq!(small, [42; 31]);
    let token = TransportCancellation::default();
    let cancelled = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    token.cancel();
    let mut output = [42; 32];
    assert_eq!(
        receiver
            .try_receive(&mut output, &cancelled)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Cancelled
    );
    let expired =
        TransportControl::new(Duration::from_millis(1), TransportCancellation::default()).unwrap();
    thread::sleep(Duration::from_millis(3));
    assert_eq!(
        receiver
            .try_receive(&mut output, &expired)
            .unwrap_err()
            .kind(),
        TransportErrorKind::TimedOut
    );
    assert_eq!(output, [42; 32]);
    assert_eq!(receiver.state(), DatagramState::Bound);
    assert_eq!(
        next(&mut receiver, &mut output, &control),
        DatagramReceive::Data {
            bytes: 8,
            source: sender.local_addr().unwrap()
        }
    );
    assert_eq!(&output[..8], b"retained");
}

#[test]
fn consumed_oversize_is_explicit_loss_followed_by_intact_next_packet() {
    let control = control();
    let mut receiver = DatagramTransport::bind(&config("127.0.0.1:0", 32), &control).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    for length in [33, 40_000] {
        sender
            .send_to(&vec![7; length], receiver.local_address())
            .unwrap();
        let mut output = [42; 32];
        let DatagramReceive::Oversized { source, at_least } =
            next(&mut receiver, &mut output, &control)
        else {
            panic!("published oversized packet");
        };
        assert_eq!(at_least, 33);
        #[cfg(not(windows))]
        assert_eq!(source, Some(sender.local_addr().unwrap()));
        #[cfg(windows)]
        if length > 33 {
            assert_eq!(source, None);
        }
        assert_eq!(output, [42; 32]);
        assert_eq!(receiver.state(), DatagramState::Bound);
        sender.send_to(b"next", receiver.local_address()).unwrap();
        assert_eq!(
            next(&mut receiver, &mut output, &control),
            DatagramReceive::Data {
                bytes: 4,
                source: sender.local_addr().unwrap()
            }
        );
        assert_eq!(&output[..4], b"next");
        output.fill(42);
        assert_eq!(
            receiver.try_receive(&mut output, &control).unwrap(),
            DatagramReceive::Pending
        );
        assert_eq!(output, [42; 32]);
    }
}

#[test]
fn rejected_sends_have_no_socket_effect_and_preserve_owner() {
    let control = control();
    let mut sender = DatagramTransport::bind(&config("127.0.0.1:0", 32), &control).unwrap();
    let recipient = UdpSocket::bind("127.0.0.1:0").unwrap();
    recipient.set_nonblocking(true).unwrap();
    let destination = recipient.local_addr().unwrap();
    assert_eq!(
        sender
            .try_send_to(&[7; 33], destination, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::LimitExceeded
    );
    assert_eq!(
        sender
            .try_send_to(b"secret", "127.0.0.1:0".parse().unwrap(), &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidInput
    );
    let token = TransportCancellation::default();
    let cancelled = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    token.cancel();
    assert_eq!(
        sender
            .try_send_to(b"secret", destination, &cancelled)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Cancelled
    );
    assert_eq!(
        recipient.recv_from(&mut [0; 32]).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    assert_eq!(sender.state(), DatagramState::Bound);
    assert!(!format!("{sender:?}").contains("127.0.0.1"));
    assert!(!format!("{sender:?}").contains("secret"));
    send(&mut sender, b"valid", destination, &control);
    recipient.set_nonblocking(false).unwrap();
    recipient
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut output = [0; 32];
    let (count, source) = recipient.recv_from(&mut output).unwrap();
    assert_eq!(&output[..count], b"valid");
    assert_eq!(source, sender.local_address());
}

#[test]
fn close_and_drop_release_port_and_reject_terminal_io() {
    let control = control();
    let mut backend = DatagramTransport::bind(&config("127.0.0.1:0", 32), &control).unwrap();
    let address = backend.local_address();
    assert!(UdpSocket::bind(address).is_err());
    backend.close();
    backend.close();
    assert_eq!(backend.state(), DatagramState::Closed);
    let rebound = UdpSocket::bind(address).unwrap();
    let mut output = [42; 32];
    assert_eq!(
        backend
            .try_receive(&mut output, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidState
    );
    assert_eq!(
        backend
            .try_send_to(b"late", address, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidState
    );
    assert_eq!(output, [42; 32]);
    assert_eq!(backend.local_address(), address);
    drop(rebound);
    let backend =
        DatagramTransport::bind(&DatagramConfig::new(address, 32).unwrap(), &control).unwrap();
    drop(backend);
    assert!(UdpSocket::bind(address).is_ok());
}

fn multicast(group: Ipv4Addr, port: u16) -> DatagramConfig {
    let mut config =
        DatagramConfig::new(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)), 32).unwrap();
    config.set_reuse_address(true);
    config
        .set_multicast_interface_v4(Ipv4Addr::LOCALHOST)
        .unwrap();
    config.set_multicast_hops(0);
    config
        .add_membership(MulticastMembership::ipv4(group, Ipv4Addr::LOCALHOST).unwrap())
        .unwrap();
    config
}

#[test]
fn ipv4_multicast_loopback_and_owner_close_preserve_other_membership() {
    let control = control();
    let group = Ipv4Addr::new(239, 192, 10, 41);
    let mut first = DatagramTransport::bind(&multicast(group, 0), &control).unwrap();
    let port = first.local_address().port();
    let mut second = DatagramTransport::bind(&multicast(group, port), &control).unwrap();
    let mut sender_config = config("127.0.0.1:0", 32);
    sender_config
        .set_multicast_interface_v4(Ipv4Addr::LOCALHOST)
        .unwrap();
    sender_config.set_multicast_hops(0);
    let mut sender = DatagramTransport::bind(&sender_config, &control).unwrap();
    let mut output = [42; 32];
    send(
        &mut sender,
        b"both",
        SocketAddr::from((group, port)),
        &control,
    );
    for receiver in [&mut first, &mut second] {
        assert_eq!(
            next(receiver, &mut output, &control),
            DatagramReceive::Data {
                bytes: 4,
                source: sender.local_address()
            }
        );
        assert_eq!(&output[..4], b"both");
    }
    first.close();
    send(
        &mut sender,
        b"remaining",
        SocketAddr::from((group, port)),
        &control,
    );
    assert_eq!(
        next(&mut second, &mut output, &control),
        DatagramReceive::Data {
            bytes: 9,
            source: sender.local_address()
        }
    );
    assert_eq!(&output[..9], b"remaining");
}

#[cfg(target_os = "linux")]
#[test]
fn shared_multicast_port_never_admits_another_sockets_group() {
    let control = control();
    let first_group = Ipv4Addr::new(239, 192, 10, 42);
    let second_group = Ipv4Addr::new(239, 192, 10, 43);
    let mut first = DatagramTransport::bind(&multicast(first_group, 0), &control).unwrap();
    let port = first.local_address().port();
    let mut second = DatagramTransport::bind(&multicast(second_group, port), &control).unwrap();
    let mut sender_config = config("127.0.0.1:0", 32);
    sender_config
        .set_multicast_interface_v4(Ipv4Addr::LOCALHOST)
        .unwrap();
    sender_config.set_multicast_hops(0);
    let mut sender = DatagramTransport::bind(&sender_config, &control).unwrap();
    send(
        &mut sender,
        b"first",
        SocketAddr::from((first_group, port)),
        &control,
    );
    send(
        &mut sender,
        b"second",
        SocketAddr::from((second_group, port)),
        &control,
    );
    for (receiver, expected) in [
        (&mut first, b"first".as_slice()),
        (&mut second, b"second".as_slice()),
    ] {
        let mut output = [42; 32];
        assert_eq!(
            next(receiver, &mut output, &control),
            DatagramReceive::Data {
                bytes: expected.len(),
                source: sender.local_address()
            }
        );
        assert_eq!(&output[..expected.len()], expected);
        output.fill(42);
        assert_eq!(
            receiver.try_receive(&mut output, &control).unwrap(),
            DatagramReceive::Pending
        );
        assert_eq!(output, [42; 32]);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn failing_later_membership_rolls_back_candidate_socket_and_prior_join() {
    let control = control();
    let probe = UdpSocket::bind("0.0.0.0:0").unwrap();
    let address = probe.local_addr().unwrap();
    drop(probe);
    let mut valid = multicast(Ipv4Addr::new(239, 192, 10, 44), address.port());
    valid.set_reuse_address(false);
    let initial = DatagramTransport::bind(&valid, &control).unwrap();
    drop(initial);
    let mut invalid = valid.clone();
    invalid
        .add_membership(
            MulticastMembership::ipv4(Ipv4Addr::new(239, 192, 10, 45), Ipv4Addr::new(192, 0, 2, 1))
                .unwrap(),
        )
        .unwrap();
    let before = invalid.clone();
    assert_eq!(
        DatagramTransport::bind(&invalid, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Io
    );
    assert_eq!(invalid, before);
    // No leaked candidate owns the port or membership; a valid owner can rejoin.
    let retry = DatagramTransport::bind(&valid, &control).unwrap();
    assert_eq!(retry.local_address(), address);
}

#[test]
fn cancelled_bind_fails_before_existing_port_conflict() {
    let occupied = UdpSocket::bind("127.0.0.1:0").unwrap();
    let config = DatagramConfig::new(occupied.local_addr().unwrap(), 32).unwrap();
    let token = TransportCancellation::default();
    let cancelled = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    token.cancel();
    assert_eq!(
        DatagramTransport::bind(&config, &cancelled)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Cancelled
    );
    assert_eq!(
        DatagramTransport::bind(&config, &control())
            .unwrap_err()
            .kind(),
        TransportErrorKind::Io
    );
}

#[test]
fn ipv6_only_loopback_preserves_source_and_zero_datagram() {
    let control = control();
    let mut first = DatagramTransport::bind(&config("[::1]:0", 32), &control).unwrap();
    let mut second = DatagramTransport::bind(&config("[::1]:0", 32), &control).unwrap();
    let mut output = [42; 32];
    send(&mut first, b"ipv6", second.local_address(), &control);
    assert_eq!(
        next(&mut second, &mut output, &control),
        DatagramReceive::Data {
            bytes: 4,
            source: first.local_address()
        }
    );
    assert_eq!(&output[..4], b"ipv6");
    output.fill(42);
    send(&mut second, b"", first.local_address(), &control);
    assert_eq!(
        next(&mut first, &mut output, &control),
        DatagramReceive::Data {
            bytes: 0,
            source: second.local_address()
        }
    );
    assert_eq!(output, [42; 32]);
}

#[cfg(target_os = "linux")]
#[test]
fn ipv6_membership_join_and_terminal_send_error_release_socket() {
    let control = control();
    let interface = std::fs::read_to_string("/sys/class/net/lo/ifindex")
        .unwrap()
        .trim()
        .parse::<u32>()
        .unwrap();
    let mut config = config("[::]:0", 32);
    config
        .add_membership(
            MulticastMembership::ipv6("ff01::cafe".parse().unwrap(), interface).unwrap(),
        )
        .unwrap();
    config.set_multicast_interface_v6(interface).unwrap();
    config.set_multicast_hops(0);
    let mut backend = DatagramTransport::bind(&config, &control).unwrap();
    let address = backend.local_address();
    // A nonexistent interface fails routing before any traffic can leave this host.
    let destination = "[fe80::1%4294967295]:9999".parse().unwrap();
    assert_eq!(
        backend
            .try_send_to(b"bounded", destination, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Io
    );
    assert_eq!(backend.state(), DatagramState::Failed);
    assert!(UdpSocket::bind(address).is_ok());
    assert_eq!(
        backend
            .try_send_to(b"late", destination, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidState
    );
}
