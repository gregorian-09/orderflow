//! Real loopback journeys for the reusable binary stream backend.
//!
//! Test cases include `tcp_fragmented_receive_and_owned_send_survive_rejected_admission`,
//! `half_close_preserves_write_direction`,
//! `framed_consumer_receive_maximum_preserves_unread_bytes_and_rejected_output`,
//! `receive_admission_cancellation_preserves_queue_but_send_cancellation_is_terminal`, among
//! related boundary cases. The file is grouped under `crates/of_adapters/tests/transport` beside
//! `datagram_transport`, `http_transport`; the enclosing directory separates this responsibility
//! from adjacent module concerns.

use of_adapters::transport::{
    StreamLimits, StreamReceive, StreamSend, StreamState, StreamTransport, TransportCancellation,
    TransportControl, TransportErrorKind, TransportTlsConfig,
};
use std::{
    io::{Read, Write},
    net::{Shutdown, TcpListener},
    thread,
    time::Duration,
};

fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(5), TransportCancellation::default()).unwrap()
}

fn limits() -> StreamLimits {
    StreamLimits::new(32, 64).unwrap()
}

fn receive(stream: &mut StreamTransport, control: &TransportControl, expected: usize) -> Vec<u8> {
    let mut output = [0; 32];
    let mut received = Vec::new();
    loop {
        match stream.try_receive(&mut output, control).unwrap() {
            StreamReceive::Data(count) => {
                received.extend_from_slice(&output[..count]);
                if received.len() >= expected {
                    return received;
                }
            }
            StreamReceive::Pending => thread::sleep(Duration::from_millis(1)),
            StreamReceive::Eof => panic!("premature EOF"),
        }
    }
}

fn send(stream: &mut StreamTransport, bytes: &[u8], control: &TransportControl) {
    stream.begin_send(bytes, control).unwrap();
    loop {
        match stream.poll_send().unwrap() {
            StreamSend::Complete(count) => {
                assert_eq!(count, bytes.len());
                return;
            }
            StreamSend::Pending => thread::sleep(Duration::from_millis(1)),
        }
    }
}

#[test]
fn tcp_fragmented_receive_and_owned_send_survive_rejected_admission() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut bytes = [0; 6];
        socket.read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes, b"abcdef");
        socket.write_all(b"one").unwrap();
        let mut ack = [0];
        socket.read_exact(&mut ack).unwrap();
        assert_eq!(&ack, b"!");
        socket.write_all(b"two").unwrap();
    });
    let control = control();
    let mut stream = StreamTransport::connect(peer, limits(), None, &control).unwrap();
    assert_eq!(
        stream.begin_send(&[0; 65], &control).unwrap_err().kind(),
        TransportErrorKind::LimitExceeded
    );
    let mut input = b"abcdef".to_vec();
    stream.begin_send(&input, &control).unwrap();
    input.fill(b'X');
    assert_eq!(
        stream
            .begin_send(b"overwrite", &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidState
    );
    assert_eq!(stream.pending_bytes(), 6);
    assert!(!format!("{stream:?}").contains("abcdef"));
    while stream.poll_send().unwrap() == StreamSend::Pending {
        thread::yield_now();
    }
    let mut undersized = [42; 31];
    assert_eq!(
        stream
            .try_receive(&mut undersized, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::InvalidInput
    );
    assert_eq!(undersized, [42; 31]);
    assert_eq!(receive(&mut stream, &control, 3), b"one");
    send(&mut stream, b"!", &control);
    assert_eq!(receive(&mut stream, &control, 3), b"two");
    server.join().unwrap();
    let mut output = [42; 32];
    loop {
        match stream.try_receive(&mut output, &control).unwrap() {
            StreamReceive::Pending => thread::yield_now(),
            StreamReceive::Eof => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(output, [42; 32]);
    assert_eq!(stream.close(), 0);
    assert_eq!(stream.close(), 0);
    assert_eq!(stream.state(), StreamState::Closed);
    assert_eq!(
        stream.begin_send(b"late", &control).unwrap_err().kind(),
        TransportErrorKind::InvalidState
    );
}

#[test]
fn half_close_preserves_write_direction() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        socket.shutdown(Shutdown::Write).unwrap();
        let mut bytes = [0; 3];
        socket.read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes, b"ack");
    });
    let control = control();
    let mut stream = StreamTransport::connect(peer, limits(), None, &control).unwrap();
    let mut output = [9; 32];
    while stream.try_receive(&mut output, &control).unwrap() != StreamReceive::Eof {
        thread::yield_now();
    }
    assert_eq!(output, [9; 32]);
    assert_eq!(stream.state(), StreamState::Open);
    send(&mut stream, b"ack", &control);
    server.join().unwrap();
}

#[test]
fn framed_consumer_receive_maximum_preserves_unread_bytes_and_rejected_output() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket.write_all(b"abcdef").unwrap();
    });
    let control = control();
    let mut stream = StreamTransport::connect(peer, limits(), None, &control).unwrap();
    let mut output = [42; 4];
    for maximum in [0, 5, 33] {
        assert_eq!(
            stream
                .try_receive_max(&mut output, maximum, &control)
                .unwrap_err()
                .kind(),
            TransportErrorKind::InvalidInput
        );
        assert_eq!(output, [42; 4]);
        assert_eq!(stream.state(), StreamState::Open);
    }
    for expected in [b"ab", b"cd", b"ef"] {
        let mut received = Vec::new();
        while received.len() < expected.len() {
            output.fill(42);
            match stream
                .try_receive_max(&mut output, 2 - received.len(), &control)
                .unwrap()
            {
                StreamReceive::Data(count) => {
                    assert!(count <= 2 - received.len());
                    received.extend_from_slice(&output[..count]);
                    assert!(output[count..].iter().all(|byte| *byte == 42));
                }
                StreamReceive::Pending => thread::yield_now(),
                StreamReceive::Eof => panic!("receive consumed bytes beyond the requested bound"),
            }
        }
        assert_eq!(received, expected);
    }
    server.join().unwrap();
}

#[test]
fn receive_admission_cancellation_preserves_queue_but_send_cancellation_is_terminal() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut stream =
        StreamTransport::connect(listener.local_addr().unwrap(), limits(), None, &control())
            .unwrap();
    let (_server, _) = listener.accept().unwrap();
    let token = TransportCancellation::default();
    let send_control = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    stream.begin_send(b"secret", &send_control).unwrap();
    token.cancel();
    let mut output = [17; 32];
    assert_eq!(
        stream
            .try_receive(&mut output, &send_control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Cancelled
    );
    assert_eq!(stream.state(), StreamState::Open);
    assert_eq!(stream.pending_bytes(), 6);
    assert_eq!(output, [17; 32]);
    let error = stream.poll_send().unwrap_err();
    assert_eq!(error.kind(), TransportErrorKind::Cancelled);
    assert_eq!(error.transferred(), 0);
    assert_eq!(stream.state(), StreamState::Failed);
    assert_eq!(
        stream.poll_send().unwrap_err().kind(),
        TransportErrorKind::InvalidState
    );
    assert_eq!(stream.close(), 6);
    assert_eq!(stream.close(), 0);
}

#[test]
fn pending_receive_and_expired_send_leave_caller_output_unchanged() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut stream =
        StreamTransport::connect(listener.local_addr().unwrap(), limits(), None, &control())
            .unwrap();
    let (_server, _) = listener.accept().unwrap();
    let mut output = [17; 32];
    assert_eq!(
        stream.try_receive(&mut output, &control()).unwrap(),
        StreamReceive::Pending
    );
    let short =
        TransportControl::new(Duration::from_millis(1), TransportCancellation::default()).unwrap();
    stream.begin_send(b"queued", &short).unwrap();
    thread::sleep(Duration::from_millis(3));
    assert_eq!(
        stream.try_receive(&mut output, &short).unwrap_err().kind(),
        TransportErrorKind::TimedOut
    );
    assert_eq!(stream.state(), StreamState::Open);
    assert_eq!(
        stream.poll_send().unwrap_err().kind(),
        TransportErrorKind::TimedOut
    );
    assert_eq!(stream.state(), StreamState::Failed);
    assert_eq!(output, [17; 32]);
}

#[test]
fn endpoint_and_cancelled_connect_preflight() {
    for peer in [
        "0.0.0.0:1234",
        "224.0.0.1:1234",
        "255.255.255.255:1234",
        "127.0.0.1:0",
        "[::]:1234",
        "[ff02::1]:1234",
        "[::ffff:224.0.0.1]:1234",
        "[::ffff:0.0.0.0]:1234",
        "[::ffff:255.255.255.255]:1234",
    ] {
        assert_eq!(
            StreamTransport::connect(peer.parse().unwrap(), limits(), None, &control())
                .unwrap_err()
                .kind(),
            TransportErrorKind::InvalidInput
        );
    }
    let token = TransportCancellation::default();
    let control = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    token.cancel();
    assert_eq!(
        StreamTransport::connect("127.0.0.1:1".parse().unwrap(), limits(), None, &control)
            .unwrap_err()
            .kind(),
        TransportErrorKind::Cancelled
    );
}

#[cfg(not(feature = "transport-tls"))]
#[test]
fn disabled_tls_never_connects_or_falls_back_to_plaintext() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let config = TransportTlsConfig::new("localhost").unwrap();
    assert_eq!(
        StreamTransport::connect(
            listener.local_addr().unwrap(),
            limits(),
            Some(&config),
            &control()
        )
        .unwrap_err()
        .kind(),
        TransportErrorKind::FeatureDisabled
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[cfg(feature = "transport-tls")]
mod tls {
    use super::*;
    const ROOT: &[u8] = include_bytes!("../support/tls/ca.pem");
    const IDENTITY: &[u8] = include_bytes!("../support/tls/server.p12");

    fn server() -> (std::net::SocketAddr, thread::JoinHandle<bool>) {
        let identity = native_tls::Identity::from_pkcs12(IDENTITY, "").unwrap();
        let acceptor = native_tls::TlsAcceptor::new(identity).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let peer = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let Ok(mut socket) = acceptor.accept(socket) else {
                return false;
            };
            let mut bytes = [0; 6];
            if socket.read_exact(&mut bytes).is_err() {
                return false;
            }
            assert_eq!(&bytes, b"secret");
            socket.write_all(b"verified").unwrap();
            true
        });
        (peer, handle)
    }

    #[test]
    fn trusted_verified_tls_and_client_identity_configuration() {
        let mut config = TransportTlsConfig::new("localhost").unwrap();
        config.add_root_pem(ROOT).unwrap();
        config.set_identity_pkcs12(IDENTITY, "").unwrap();
        let before = format!("{config:?}");
        assert!(config
            .set_identity_pkcs12(b"malformed private key", "secret password")
            .is_err());
        assert!(config.add_root_pem(b"malformed root").is_err());
        assert_eq!(format!("{config:?}"), before);
        let (peer, server) = server();
        let control = control();
        let mut stream = StreamTransport::connect(peer, limits(), Some(&config), &control).unwrap();
        send(&mut stream, b"secret", &control);
        assert_eq!(receive(&mut stream, &control, 8), b"verified");
        assert!(server.join().unwrap());
        assert!(!format!("{stream:?}").contains("secret"));
    }

    #[test]
    fn untrusted_certificate_and_wrong_hostname_are_rejected() {
        for (name, add_root) in [("localhost", false), ("wrong.example", true)] {
            let (peer, server) = server();
            let mut config = TransportTlsConfig::new(name).unwrap();
            if add_root {
                config.add_root_pem(ROOT).unwrap();
            }
            let error =
                StreamTransport::connect(peer, limits(), Some(&config), &control()).unwrap_err();
            assert_eq!(error.kind(), TransportErrorKind::Tls);
            assert!(!server.join().unwrap());
        }
    }

    #[test]
    fn tls_handshake_deadline_is_bounded_when_peer_never_replies() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let peer = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (_socket, _) = listener.accept().unwrap();
            thread::sleep(Duration::from_millis(800));
        });
        let config = TransportTlsConfig::new("localhost").unwrap();
        let control =
            TransportControl::new(Duration::from_millis(400), TransportCancellation::default())
                .unwrap();
        assert_eq!(
            StreamTransport::connect(peer, limits(), Some(&config), &control)
                .unwrap_err()
                .kind(),
            TransportErrorKind::TimedOut
        );
        server.join().unwrap();
    }

    #[test]
    fn tls_handshake_observes_cancellation_after_client_hello() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let peer = listener.local_addr().unwrap();
        let token = TransportCancellation::default();
        let host_token = token.clone();
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            socket.read_exact(&mut [0; 1]).unwrap();
            host_token.cancel();
            // Keep the peer alive until the client observes the token.
            let _ = socket.read(&mut [0; 4096]);
            thread::sleep(Duration::from_millis(20));
        });
        let config = TransportTlsConfig::new("localhost").unwrap();
        let control = TransportControl::new(Duration::from_secs(5), token).unwrap();
        assert_eq!(
            StreamTransport::connect(peer, limits(), Some(&config), &control)
                .unwrap_err()
                .kind(),
            TransportErrorKind::Cancelled
        );
        server.join().unwrap();
    }
}
