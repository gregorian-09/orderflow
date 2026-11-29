//! HTTP/HTTPS journeys against bounded local servers; no external network traffic.
//!
//! Test cases include
//! `fragmented_length_response_and_authenticated_post_are_complete_and_redacted`,
//! `chunked_interim_response_and_trailer_complete_without_server_eof`,
//! `close_delimited_status_and_head_semantics_are_preserved`,
//! `redirect_status_is_returned_without_connecting_to_location`, among related boundary cases. The
//! file is grouped under `crates/of_adapters/tests/transport` beside `datagram_transport`,
//! `stream_end_of_input`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use of_adapters::transport::{
    HttpEndpoint, HttpErrorKind, HttpLimits, HttpMethod, HttpRequest, HttpTransport,
    TransportCancellation, TransportControl, TransportErrorKind,
};
use std::{
    io::{self, Read, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

fn limits() -> HttpLimits {
    HttpLimits::new(8192, 64, 1024 * 1024, 2 * 1024 * 1024).unwrap()
}
fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(5), TransportCancellation::default()).unwrap()
}
fn accept(listener: &TcpListener) -> Option<TcpStream> {
    listener.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match listener.accept() {
            Ok((socket, _)) => {
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                socket
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                return Some(socket);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return None;
                }
                thread::sleep(Duration::from_millis(1));
            }
            Err(error) => panic!("accept: {error}"),
        }
    }
}
fn request(socket: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut wire = Vec::new();
    while !wire.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        socket.read_exact(&mut byte)?;
        wire.push(byte[0]);
        assert!(wire.len() < 8192);
    }
    let text = std::str::from_utf8(&wire).unwrap();
    let length = text
        .lines()
        .find_map(|line| line.strip_prefix("Content-Length: "))
        .map(|value| value.parse::<usize>().unwrap())
        .unwrap_or(0);
    let start = wire.len();
    wire.resize(start + length, 0);
    socket.read_exact(&mut wire[start..])?;
    Ok(wire)
}
fn serve(response: &[u8], eof: bool, fragment: usize) -> (SocketAddr, thread::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let response = response.to_vec();
    let server = thread::spawn(move || {
        let mut socket = accept(&listener).expect("client did not connect");
        let received = request(&mut socket).unwrap();
        for bytes in response.chunks(fragment) {
            if socket.write_all(bytes).is_err() {
                break;
            }
        }
        if eof {
            let _ = socket.shutdown(Shutdown::Write);
        }
        // Length/chunked responses must finish without waiting for server EOF.
        let _ = socket.read(&mut [0; 1]);
        received
    });
    (address, server)
}
fn endpoint(address: SocketAddr) -> HttpEndpoint {
    HttpEndpoint::http(address, "localhost", address.port()).unwrap()
}

#[test]
fn fragmented_length_response_and_authenticated_post_are_complete_and_redacted() {
    let (address, server) = serve(
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nSet-Cookie: secret=value\r\n\r\nhello",
        false,
        1,
    );
    let mut request = HttpRequest::new(HttpMethod::Post, "/snapshot?key=secret").unwrap();
    request
        .add_header("Authorization", b"Bearer secret")
        .unwrap();
    request.set_body(b"secret body").unwrap();
    let response = HttpTransport
        .execute(&endpoint(address), &request, limits(), &control())
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.body(), b"hello");
    assert!(!format!("{request:?} {response:?} {:?}", response.headers()).contains("secret"));
    let received = server.join().unwrap();
    let text = String::from_utf8(received).unwrap();
    assert!(text.starts_with("POST /snapshot?key=secret HTTP/1.1\r\n"));
    assert!(text.contains(&format!("Host: localhost:{}\r\n", address.port())));
    assert!(text.contains("Connection: close\r\n"));
    assert!(text.contains("Accept-Encoding: identity\r\n"));
    assert!(text.contains("authorization: Bearer secret\r\n"));
    assert!(text.ends_with("\r\n\r\nsecret body"));
}

#[test]
fn chunked_interim_response_and_trailer_complete_without_server_eof() {
    let wire = concat!(
        "HTTP/1.1 100 Continue\r\n\r\n",
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
        "2;name=\"v;1\"\r\nhe\r\n3\r\nllo\r\n0\r\nX-Digest: digest\r\n\r\n",
    );
    let (address, server) = serve(wire.as_bytes(), false, 3);
    let response = HttpTransport
        .execute(
            &endpoint(address),
            &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
            limits(),
            &control(),
        )
        .unwrap();
    assert_eq!(response.body(), b"hello");
    assert_eq!(response.trailers()[0].name(), "x-digest");
    assert_eq!(response.trailers()[0].value(), b"digest");
    assert!(server.join().unwrap().starts_with(b"GET / HTTP/1.1\r\n"));
}

#[test]
fn close_delimited_status_and_head_semantics_are_preserved() {
    let (address, server) = serve(
        b"HTTP/1.0 503 Unavailable\r\nRetry-After: 1\r\n\r\nunavailable",
        true,
        2,
    );
    let response = HttpTransport
        .execute(
            &endpoint(address),
            &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
            limits(),
            &control(),
        )
        .unwrap();
    assert_eq!(response.status(), 503);
    assert_eq!(response.body(), b"unavailable");
    server.join().unwrap();
    let (address, server) = serve(
        b"HTTP/1.1 200 OK\r\nContent-Length: 999999999999999999999999\r\n\r\n",
        false,
        1,
    );
    let response = HttpTransport
        .execute(
            &endpoint(address),
            &HttpRequest::new(HttpMethod::Head, "/").unwrap(),
            limits(),
            &control(),
        )
        .unwrap();
    assert!(response.body().is_empty());
    server.join().unwrap();
}

#[test]
fn redirect_status_is_returned_without_connecting_to_location() {
    let target = TcpListener::bind("127.0.0.1:0").unwrap();
    target.set_nonblocking(true).unwrap();
    let wire = format!(
        "HTTP/1.1 302 Redirect\r\nLocation: http://{}/secret\r\nContent-Length: 0\r\n\r\n",
        target.local_addr().unwrap()
    );
    let (address, server) = serve(wire.as_bytes(), false, 8192);
    let response = HttpTransport
        .execute(
            &endpoint(address),
            &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
            limits(),
            &control(),
        )
        .unwrap();
    assert_eq!(response.status(), 302);
    assert_eq!(
        target.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    server.join().unwrap();
}

#[test]
fn malformed_late_trailer_truncation_and_excessive_body_never_publish_responses() {
    for (wire, expected, eof) in [
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhe".as_slice(),
            HttpErrorKind::IncompleteResponse,
            true,
        ),
        (
            concat!(
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
                "2\r\nhe\r\n0\r\nContent-Length: 2\r\n\r\n",
            )
            .as_bytes(),
            HttpErrorKind::MalformedResponse,
            false,
        ),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\n",
            HttpErrorKind::MalformedResponse,
            false,
        ),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 999999999999999999999999\r\n\r\n",
            HttpErrorKind::LimitExceeded,
            false,
        ),
    ] {
        let (address, server) = serve(wire, eof, 1);
        let request = HttpRequest::new(HttpMethod::Get, "/secret").unwrap();
        let error = HttpTransport
            .execute(&endpoint(address), &request, limits(), &control())
            .unwrap_err();
        assert_eq!(error.kind(), expected);
        assert!(error.bytes_sent() > 0);
        assert!(error.bytes_received() > 0);
        assert!(!format!("{error:?} {error}").contains("secret"));
        server.join().unwrap();
    }
}

#[test]
fn request_budget_or_cancellation_failure_opens_no_socket() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = endpoint(listener.local_addr().unwrap());
    let mut request = HttpRequest::new(HttpMethod::Post, "/").unwrap();
    request.set_body(b"over budget").unwrap();
    let error = HttpTransport
        .execute(
            &endpoint,
            &request,
            HttpLimits::new(1024, 32, 1, 2048).unwrap(),
            &control(),
        )
        .unwrap_err();
    assert_eq!(error.kind(), HttpErrorKind::LimitExceeded);
    assert_eq!(error.bytes_sent(), 0);
    let token = TransportCancellation::default();
    let cancelled = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    token.cancel();
    let error = HttpTransport
        .execute(&endpoint, &request, limits(), &cancelled)
        .unwrap_err();
    assert_eq!(
        error.transport_error().unwrap().kind(),
        TransportErrorKind::Cancelled
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[test]
fn slow_drip_does_not_refresh_the_single_response_deadline() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let mut socket = accept(&listener).unwrap();
        if request(&mut socket).is_err() {
            return;
        }
        let _ = socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 40\r\n\r\n");
        for _ in 0..40 {
            if socket.write_all(b"x").is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
    });
    let control =
        TransportControl::new(Duration::from_millis(250), TransportCancellation::default())
            .unwrap();
    let error = HttpTransport
        .execute(
            &endpoint(address),
            &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
            limits(),
            &control,
        )
        .unwrap_err();
    assert_eq!(
        error.transport_error().unwrap().kind(),
        TransportErrorKind::TimedOut
    );
    assert!(error.bytes_sent() > 0);
    server.join().unwrap();
}

#[test]
fn response_cancellation_releases_the_socket_without_publishing_partial_body() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let token = TransportCancellation::default();
    let server_token = token.clone();
    let server = thread::spawn(move || {
        let mut socket = accept(&listener).unwrap();
        let received = request(&mut socket).unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhe")
            .unwrap();
        server_token.cancel();
        let mut byte = [0];
        match socket.read(&mut byte) {
            Ok(0) => {}
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {}
            result => panic!("cancelled request kept its socket open: {result:?}"),
        }
        received
    });
    let control = TransportControl::new(Duration::from_secs(5), token).unwrap();
    let error = HttpTransport
        .execute(
            &endpoint(address),
            &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
            limits(),
            &control,
        )
        .unwrap_err();
    assert_eq!(
        error.transport_error().unwrap().kind(),
        TransportErrorKind::Cancelled
    );
    assert!(error.bytes_sent() > 0);
    server.join().unwrap();
}

#[cfg(not(feature = "transport-tls"))]
#[test]
fn https_disabled_fails_before_any_plaintext_or_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let tls = of_adapters::transport::TransportTlsConfig::new("localhost").unwrap();
    let endpoint = HttpEndpoint::https(listener.local_addr().unwrap(), 443, tls).unwrap();
    let error = HttpTransport
        .execute(
            &endpoint,
            &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
            limits(),
            &control(),
        )
        .unwrap_err();
    assert_eq!(
        error.transport_error().unwrap().kind(),
        TransportErrorKind::FeatureDisabled
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[cfg(feature = "transport-tls")]
mod tls {
    use super::*;
    use of_adapters::transport::TransportTlsConfig;
    fn server() -> (SocketAddr, thread::JoinHandle<Option<Vec<u8>>>) {
        let identity =
            native_tls::Identity::from_pkcs12(include_bytes!("../support/tls/server.p12"), "")
                .unwrap();
        let acceptor = native_tls::TlsAcceptor::new(identity).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let socket = accept(&listener)?;
            let Ok(mut tls) = acceptor.accept(socket) else {
                return None;
            };
            let received = request(&mut tls).ok()?;
            tls.write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n6\r\nsecure\r\n0\r\n\r\n",
            )
            .ok()?;
            let _ = tls.read(&mut [0; 1]);
            Some(received)
        });
        (address, server)
    }
    #[test]
    fn verified_https_binds_host_to_certificate_identity_and_frames_response() {
        let (address, server) = server();
        let mut config = TransportTlsConfig::new("localhost").unwrap();
        config
            .add_root_pem(include_bytes!("../support/tls/ca.pem"))
            .unwrap();
        let endpoint = HttpEndpoint::https(address, 443, config).unwrap();
        let response = HttpTransport
            .execute(
                &endpoint,
                &HttpRequest::new(HttpMethod::Get, "/secret").unwrap(),
                limits(),
                &control(),
            )
            .unwrap();
        assert_eq!(response.body(), b"secure");
        let request = String::from_utf8(server.join().unwrap().unwrap()).unwrap();
        assert!(request.contains("Host: localhost:443\r\n"));
    }
    #[test]
    fn https_untrusted_and_wrong_hostname_fail_without_request_plaintext() {
        for (name, root) in [("localhost", false), ("wrong.example", true)] {
            let (address, server) = server();
            let mut config = TransportTlsConfig::new(name).unwrap();
            if root {
                config
                    .add_root_pem(include_bytes!("../support/tls/ca.pem"))
                    .unwrap();
            }
            let endpoint = HttpEndpoint::https(address, 443, config).unwrap();
            let error = HttpTransport
                .execute(
                    &endpoint,
                    &HttpRequest::new(HttpMethod::Get, "/secret").unwrap(),
                    limits(),
                    &control(),
                )
                .unwrap_err();
            assert_eq!(
                error.transport_error().unwrap().kind(),
                TransportErrorKind::Tls
            );
            assert_eq!(error.bytes_sent(), 0);
            assert!(server.join().unwrap().is_none());
        }
    }

    #[test]
    fn close_delimited_https_is_rejected_independently_of_tls_shutdown() {
        for authenticated_shutdown in [true, false] {
            let identity =
                native_tls::Identity::from_pkcs12(include_bytes!("../support/tls/server.p12"), "")
                    .unwrap();
            let acceptor = native_tls::TlsAcceptor::new(identity).unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let server = thread::spawn(move || {
                let socket = accept(&listener).unwrap();
                let mut tls = acceptor.accept(socket).unwrap();
                request(&mut tls).unwrap();
                tls.write_all(b"HTTP/1.1 200 OK\r\n\r\nsecure").unwrap();
                if authenticated_shutdown {
                    let _ = tls.shutdown();
                } else {
                    // Drop below TLS without a close_notify; EOF is unauthenticated.
                    let _ = tls.get_ref().shutdown(Shutdown::Both);
                }
            });
            let mut config = TransportTlsConfig::new("localhost").unwrap();
            config
                .add_root_pem(include_bytes!("../support/tls/ca.pem"))
                .unwrap();
            let result = HttpTransport.execute(
                &HttpEndpoint::https(address, 443, config).unwrap(),
                &HttpRequest::new(HttpMethod::Get, "/").unwrap(),
                limits(),
                &control(),
            );
            assert_eq!(
                result.unwrap_err().kind(),
                HttpErrorKind::UnsupportedProtocol
            );
            server.join().unwrap();
        }
    }
}
