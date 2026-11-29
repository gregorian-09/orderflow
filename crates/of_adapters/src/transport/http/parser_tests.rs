//! Unit tests for bounded HTTP response parsing and framing.
//!
//! The suite exercises status/header syntax, content-length and chunked bodies, size limits,
//! truncation, and rollback behavior for malformed responses. It validates parser contracts
//! independently from live socket I/O.

use super::*;
use crate::transport::{HttpEndpoint, HttpRequest, TransportCancellation, TransportErrorKind};
use std::time::Duration;

struct Input<'a> {
    bytes: &'a [u8],
    fragment: usize,
    failure: Option<usize>,
    reads: usize,
}
impl Source for Input<'_> {
    fn read(&mut self, output: &mut [u8], _: &TransportControl) -> Result<usize, HttpError> {
        if self.failure == Some(self.reads) {
            return Err(transport(crate::transport::TransportError::io(
                std::io::Error::other("secret failure"),
            )));
        }
        self.reads += 1;
        let count = output.len().min(self.fragment).min(self.bytes.len());
        output[..count].copy_from_slice(&self.bytes[..count]);
        self.bytes = &self.bytes[count..];
        Ok(count)
    }
}
fn limits() -> HttpLimits {
    HttpLimits::new(2048, 32, 4096, 8192).unwrap()
}
fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(30), TransportCancellation::default()).unwrap()
}
fn decode(
    bytes: &[u8],
    fragment: usize,
    method: HttpMethod,
    limits: HttpLimits,
) -> Result<HttpResponse, HttpError> {
    parse(
        &mut Input {
            bytes,
            fragment,
            failure: None,
            reads: 0,
        },
        method,
        limits,
        &control(),
    )
}

#[test]
fn all_fragment_boundaries_preserve_length_body_and_duplicate_fields() {
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 0005, 5\r\nContent-Length: 5\r\nSet-Cookie: secret=a\r\nSet-Cookie: secret=b\r\nX-Bytes: \xff\r\n\r\nhello";
    for fragment in 1..=wire.len() {
        let response = decode(wire, fragment, HttpMethod::Get, limits()).unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.body(), b"hello");
        assert_eq!(
            response
                .headers()
                .iter()
                .filter(|field| field.name() == "set-cookie")
                .count(),
            2
        );
        assert_eq!(response.headers().last().unwrap().value(), b"\xff");
        assert!(!format!("{response:?} {:?}", response.headers()).contains("secret"));
    }
}

#[test]
fn chunk_extensions_and_trailers_work_across_every_boundary() {
    let wire = b"HTTP/1.1 103 Early Hints\r\nLink: </secret>\r\n\r\nHTTP/1.1 200 OK\r\nTransfer-Encoding: Chunked\r\nTrailer: X-Digest\r\n\r\n2 ; foo = \"a;\\\"b\"\r\nhe\r\n3;flag\r\nllo\r\n00;last=token\r\nX-Digest: secret-digest\r\n\r\n";
    for fragment in 1..=wire.len() {
        let response = decode(wire, fragment, HttpMethod::Get, limits()).unwrap();
        assert_eq!(response.body(), b"hello");
        assert_eq!(response.trailers().len(), 1);
        assert_eq!(response.trailers()[0].name(), "x-digest");
        assert_eq!(response.trailers()[0].value(), b"secret-digest");
        assert!(response
            .headers()
            .iter()
            .all(|field| field.name() != "link"));
        assert!(!format!("{response:?} {:?}", response.trailers()).contains("secret"));
    }
}

#[test]
fn close_delimited_http10_and_empty_content_are_supported() {
    for wire in [
        b"HTTP/1.0 404 Missing\r\n\r\nmissing".as_slice(),
        b"HTTP/1.1 404 Missing\r\n\r\nmissing",
    ] {
        let response = decode(wire, 1, HttpMethod::Get, limits()).unwrap();
        assert_eq!(response.status(), 404);
        assert_eq!(response.body(), b"missing");
    }
    let response = decode(
        b"HTTP/1.1 200 \r\nContent-Length: 0\r\n\r\n",
        1,
        HttpMethod::Get,
        limits(),
    )
    .unwrap();
    assert!(response.body().is_empty());
}

#[test]
fn bodyless_responses_do_not_consume_representation_lengths_or_require_eof() {
    let huge = b"HTTP/1.1 200 OK\r\nContent-Length: 999999999999999999999999999999999999999999\r\nContent-Encoding: gzip\r\n\r\n";
    assert!(decode(huge, 1, HttpMethod::Head, limits())
        .unwrap()
        .body()
        .is_empty());
    for wire in [
        b"HTTP/1.1 304 Not Modified\r\nContent-Length: 999999999999999999999\r\n\r\n".as_slice(),
        b"HTTP/1.1 204 No Content\r\n\r\n",
    ] {
        assert!(decode(wire, 1, HttpMethod::Get, limits())
            .unwrap()
            .body()
            .is_empty());
    }
}

#[test]
fn malformed_heads_lengths_and_ambiguous_framing_fail_closed() {
    let fields = [
        "Content-Length: 1\r\nContent-Length: 2",
        "Content-Length: 1,2",
        "Content-Length: 1,",
        "Content-Length: +1",
        "Content-Length: -1",
        "Content-Length: x",
        "Content-Length:",
        "Transfer-Encoding: chunked\r\nContent-Length: 1",
        "Transfer-Encoding: chunked, chunked",
        "Content-Length : 1",
        " Content-Length: 1",
        "Bad(Name: value",
        "X-Test: bad\u{7f}",
    ];
    for fields in fields {
        let wire = format!("HTTP/1.1 200 OK\r\n{fields}\r\n\r\nx");
        assert_eq!(
            decode(wire.as_bytes(), 1, HttpMethod::Get, limits())
                .unwrap_err()
                .kind(),
            HttpErrorKind::MalformedResponse,
            "{fields}"
        );
    }
    for wire in [
        b"HTTP/1.1 099 Bad\r\n\r\n".as_slice(),
        b"HTTP/1.1 600 Bad\r\n\r\n",
        b"HTTP/1.1 200\r\n\r\n",
        b"HTTP/1.1 200 OK\n\n",
        b"HTTP/1.0 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
    ] {
        assert_eq!(
            decode(wire, 1, HttpMethod::Get, limits())
                .unwrap_err()
                .kind(),
            HttpErrorKind::MalformedResponse
        );
    }
    for status in [100, 204] {
        let wire = format!("HTTP/1.1 {status} Status\r\nContent-Length: 0\r\n\r\n");
        assert_eq!(
            decode(wire.as_bytes(), 1, HttpMethod::Get, limits())
                .unwrap_err()
                .kind(),
            HttpErrorKind::MalformedResponse
        );
    }
}

#[test]
fn truncated_heads_length_content_and_chunk_boundaries_never_return_partial_response() {
    for wire in [
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello".as_slice(),
        concat!(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
            "5\r\nhello\r\n0\r\nX-Trailer: value\r\n\r\n",
        )
        .as_bytes(),
    ] {
        for end in 0..wire.len() {
            let error = decode(&wire[..end], 3, HttpMethod::Get, limits()).unwrap_err();
            assert_eq!(error.kind(), HttpErrorKind::IncompleteResponse, "end {end}");
            assert_eq!(error.bytes_received(), end);
        }
    }
}

#[test]
fn unsupported_encodings_upgrades_and_chunk_extension_corruption_are_rejected() {
    for head in [
        "Transfer-Encoding: gzip, chunked",
        "Content-Encoding: gzip",
        "Content-Encoding: br",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\n{head}\r\n\r\n");
        assert_eq!(
            decode(wire.as_bytes(), 1, HttpMethod::Get, limits())
                .unwrap_err()
                .kind(),
            HttpErrorKind::UnsupportedProtocol
        );
    }
    assert_eq!(
        decode(
            b"HTTP/1.1 101 Switching Protocols\r\n\r\n",
            1,
            HttpMethod::Get,
            limits()
        )
        .unwrap_err()
        .kind(),
        HttpErrorKind::UnsupportedProtocol
    );
    for chunk in [
        "z",
        "-1",
        "1;",
        "1;=bad",
        "1;x=",
        "1;x=\"unterminated",
        "1;x=\"ok\"junk",
        "1;name=bad value",
    ] {
        let wire = format!(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{chunk}\r\nx\r\n0\r\n\r\n"
        );
        assert_eq!(
            decode(wire.as_bytes(), 1, HttpMethod::Get, limits())
                .unwrap_err()
                .kind(),
            HttpErrorKind::MalformedResponse,
            "{chunk}"
        );
    }
}

#[test]
fn trailers_cannot_override_framing_auth_or_connection_nominated_fields() {
    for name in [
        "Content-Length",
        "Content-Type",
        "Transfer-Encoding",
        "Authorization",
        "Set-Cookie",
        "Location",
        "X-Private",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: X-Private\r\n\r\n0\r\n{name}: secret\r\n\r\n");
        assert_eq!(
            decode(wire.as_bytes(), 1, HttpMethod::Get, limits())
                .unwrap_err()
                .kind(),
            HttpErrorKind::MalformedResponse
        );
    }
}

#[test]
fn aggregate_metadata_field_body_wire_and_interim_limits_are_enforced() {
    let metadata_wire = b"HTTP/1.1 200 OK\r\nX-Test: abc\r\nContent-Length: 0\r\n\r\n";
    assert_eq!(
        decode(
            metadata_wire,
            1,
            HttpMethod::Get,
            HttpLimits::new(metadata_wire.len() - 1, 32, 32, 1024).unwrap()
        )
        .unwrap_err()
        .kind(),
        HttpErrorKind::LimitExceeded
    );
    assert!(decode(
        metadata_wire,
        1,
        HttpMethod::Get,
        HttpLimits::new(metadata_wire.len(), 32, 32, 1024).unwrap()
    )
    .is_ok());
    assert_eq!(
        decode(
            metadata_wire,
            1,
            HttpMethod::Get,
            HttpLimits::new(512, 1, 32, 1024).unwrap()
        )
        .unwrap_err()
        .kind(),
        HttpErrorKind::LimitExceeded
    );
    for field in [
        "Content-Length: 5\r\n\r\nhello",
        "Transfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
        "\r\nhello",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\n{field}");
        assert_eq!(
            decode(
                wire.as_bytes(),
                1,
                HttpMethod::Get,
                HttpLimits::new(512, 32, 4, 1024).unwrap()
            )
            .unwrap_err()
            .kind(),
            HttpErrorKind::LimitExceeded
        );
    }
    let wire = b"HTTP/1.0 200 OK\r\n\r\nhello";
    // Metadata itself needs 19 bytes, independently of the wire bound.
    let exact = HttpLimits::new(19, 32, 32, wire.len()).unwrap();
    assert_eq!(
        decode(wire, 8192, HttpMethod::Get, exact).unwrap().body(),
        b"hello"
    );
    let short = HttpLimits::new(19, 32, 32, wire.len() - 1).unwrap();
    let error = decode(wire, 8192, HttpMethod::Get, short).unwrap_err();
    assert_eq!(error.kind(), HttpErrorKind::LimitExceeded);
    assert_eq!(error.bytes_received(), short.wire + 1);
    let mut wire = b"HTTP/1.1 103 Hints\r\n\r\n".repeat(9);
    wire.extend_from_slice(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    assert_eq!(
        decode(&wire, 1, HttpMethod::Get, limits())
            .unwrap_err()
            .kind(),
        HttpErrorKind::LimitExceeded
    );
}

#[test]
fn mid_body_source_failure_and_cancelled_control_are_redacted_and_counted() {
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";
    let mut source = Input {
        bytes: wire,
        fragment: 1,
        failure: Some(wire.len() - 2),
        reads: 0,
    };
    let error = parse(&mut source, HttpMethod::Get, limits(), &control()).unwrap_err();
    assert_eq!(error.bytes_received(), wire.len() - 2);
    assert_eq!(error.kind(), HttpErrorKind::Transport);
    assert!(!format!("{error:?} {error}").contains("secret"));
    let token = TransportCancellation::default();
    let control = TransportControl::new(Duration::from_secs(30), token.clone()).unwrap();
    token.cancel();
    let error = parse(&mut source, HttpMethod::Get, limits(), &control).unwrap_err();
    assert_eq!(
        error.transport_error().unwrap().kind(),
        TransportErrorKind::Cancelled
    );
    assert_eq!(error.bytes_received(), 0);
}

#[test]
fn request_validation_mutation_and_debug_redaction_hold_before_io() {
    let mut request = HttpRequest::new(HttpMethod::Post, "/snapshot?key=secret").unwrap();
    request
        .add_header("Authorization", b"Bearer secret")
        .unwrap();
    request.set_body(b"secret body").unwrap();
    let endpoint = HttpEndpoint::http("127.0.0.1:1".parse().unwrap(), "localhost", 80).unwrap();
    let original = request.encode_head(&endpoint, limits()).unwrap();
    for name in [
        "Host",
        "Content-Length",
        "Transfer-Encoding",
        "Connection",
        "Accept-Encoding",
        "Upgrade",
        "Expect",
        "bad name",
    ] {
        assert!(request.add_header(name, b"secret").is_err());
    }
    assert!(request
        .add_header("X-Test", b"value\r\nInjected: secret")
        .is_err());
    assert!(request.add_header("X-Test", &vec![0; 65_537]).is_err());
    assert_eq!(request.encode_head(&endpoint, limits()).unwrap(), original);
    assert!(!format!("{request:?} {endpoint:?}").contains("secret"));
    assert!(original
        .windows(b"Content-Length: 11".len())
        .any(|bytes| bytes == b"Content-Length: 11"));
    let mut get = HttpRequest::new(HttpMethod::Get, "/").unwrap();
    assert!(get.set_body(b"secret").is_err());
    for target in [
        "http://example.test/",
        "//bad\r\nInjected: secret",
        "/x#fragment",
        "/bad%",
        "/bad%gg",
        "/bad path",
        "/bad\\path",
        "/<script>",
        "*",
    ] {
        assert!(
            HttpRequest::new(HttpMethod::Get, target).is_err(),
            "accepted {target:?}"
        );
    }
    assert!(HttpRequest::new(HttpMethod::Options, "*").is_ok());
    for host in [
        "",
        "secret@localhost",
        "https://localhost",
        "localhost\r\nsecret",
    ] {
        assert!(HttpEndpoint::http("127.0.0.1:1".parse().unwrap(), host, 80).is_err());
    }
}

#[test]
fn mutations_across_framing_boundaries_preserve_publication_and_budget_bounds() {
    // Mutate valid messages throughout their status, fields, chunks and trailers.
    // Either a complete bounded response or a redacted bounded error is permitted.
    let cases: &[&[u8]] = &[
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5;x=\"y\"\r\nhello\r\n0\r\nX-End: yes\r\n\r\n",
    ];
    for original in cases {
        for offset in 0..original.len() {
            for replacement in [0, b'\r', b'\n', b':', b' ', b'9', 127, 255] {
                let mut mutated = original.to_vec();
                mutated[offset] = replacement;
                match decode(&mutated, 3, HttpMethod::Get, limits()) {
                    Ok(response) => {
                        assert!((200..=599).contains(&response.status()));
                        assert!(response.body().len() <= limits().body_bytes());
                        assert!(
                            response.headers().len() + response.trailers().len()
                                <= limits().header_count()
                        );
                    }
                    Err(error) => {
                        assert!(error.bytes_received() <= mutated.len());
                        assert!(error.bytes_received() <= limits().wire_bytes() + 1);
                        assert_eq!(error.bytes_sent(), 0);
                    }
                }
            }
        }
    }
}
