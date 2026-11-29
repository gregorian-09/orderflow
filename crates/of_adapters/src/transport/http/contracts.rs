//! Public types and limits for the adapter crate's bounded HTTP/1 client.
//!
//! This module defines request methods, endpoints, headers, responses, parser limits, and
//! structured errors shared by request encoding, response parsing, and network execution. It owns
//! validation contracts, while `request`, `parser`, and `client` implement serialization, framing,
//! and I/O respectively.

use super::invalid;
use crate::transport::{TransportError, TransportTlsConfig};
use std::{fmt, net::SocketAddr};

/// Failure category with no request targets, header values or response body text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HttpErrorKind {
    /// Request, endpoint or limit validation failed before admission.
    InvalidInput,
    /// A configured byte/count bound or allocation budget was exceeded.
    LimitExceeded,
    /// Status, fields or framing are malformed or ambiguous.
    MalformedResponse,
    /// EOF arrived before a framed response completed.
    IncompleteResponse,
    /// Transfer/content coding, protocol switching or HTTPS close framing is unsupported.
    UnsupportedProtocol,
    /// Inspect the optional redacted transport error for cancellation/TLS/I/O details.
    Transport,
}

/// Redacted error with confirmed request-write and observed HTTP plaintext counts.
///
/// Requests can have remote effects beyond confirmed bytes. Counts never establish
/// rollback or safe retry. No response, including a partial body, is published on error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpError {
    pub(super) kind: HttpErrorKind,
    pub(super) transport: Option<TransportError>,
    pub(super) sent: usize,
    pub(super) received: usize,
}

impl HttpError {
    pub(super) fn new(kind: HttpErrorKind) -> Self {
        Self {
            kind,
            transport: None,
            sent: 0,
            received: 0,
        }
    }
    /// Returns the stable failure category.
    pub fn kind(self) -> HttpErrorKind {
        self.kind
    }
    /// Returns optional redacted transport details.
    pub fn transport_error(self) -> Option<TransportError> {
        self.transport
    }
    /// Returns HTTP request bytes positively accepted by writes before failure.
    pub fn bytes_sent(self) -> usize {
        self.sent
    }
    /// Returns HTTP plaintext received, including bounded framing lookahead.
    pub fn bytes_received(self) -> usize {
        self.received
    }
}
impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "HTTP {:?} (sent: {}, received: {}, transport: {:?})",
            self.kind, self.sent, self.received, self.transport
        )
    }
}
impl std::error::Error for HttpError {}

/// Explicit aggregate metadata/count, body and response-wire byte budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpLimits {
    pub(super) metadata: usize,
    pub(super) fields: usize,
    pub(super) body: usize,
    pub(super) wire: usize,
}
impl HttpLimits {
    /// Validates aggregate HTTP metadata, field, content and wire budgets.
    /// Metadata permits 1..=64 KiB, fields 1..=1024, body 0..=16 MiB and wire
    /// metadata..=32 MiB. Metadata/count budgets aggregate all
    /// interim heads, final head, chunk extensions and trailers. At most eight
    /// interim responses are accepted. Wire counts HTTP plaintext, excluding TLS.
    ///
    /// # Errors
    /// Rejects zero/over-limit or inconsistent budgets without I/O.
    pub fn new(
        metadata: usize,
        fields: usize,
        body: usize,
        wire: usize,
    ) -> Result<Self, HttpError> {
        if metadata == 0
            || metadata > 65_536
            || fields == 0
            || fields > 1024
            || body > 16_777_216
            || wire < metadata
            || wire > 33_554_432
        {
            return Err(invalid());
        }
        Ok(Self {
            metadata,
            fields,
            body,
            wire,
        })
    }
    /// Returns the aggregate response metadata byte limit.
    pub fn metadata_bytes(self) -> usize {
        self.metadata
    }
    /// Returns the aggregate response header/trailer field count limit.
    pub fn header_count(self) -> usize {
        self.fields
    }
    /// Returns the response body byte limit, also applied to outgoing request bodies.
    pub fn body_bytes(self) -> usize {
        self.body
    }
    /// Returns the response-wire cap; at most one extra byte probes close-delimited EOF.
    pub fn wire_bytes(self) -> usize {
        self.wire
    }
}

/// Supported origin-server methods; CONNECT, TRACE and protocol upgrades are excluded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HttpMethod {
    /// Retrieves a resource without a request body.
    Get,
    /// Retrieves representation metadata without request or response content.
    Head,
    /// Submits bounded content, including an explicit zero-length body.
    Post,
    /// Replaces a resource with bounded content.
    Put,
    /// Applies bounded modification content.
    Patch,
    /// Deletes a resource; bounded content is permitted by this client profile.
    Delete,
    /// Queries options; supports origin-form or the `*` target.
    Options,
}
impl HttpMethod {
    pub(super) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Get => b"GET",
            Self::Head => b"HEAD",
            Self::Post => b"POST",
            Self::Put => b"PUT",
            Self::Patch => b"PATCH",
            Self::Delete => b"DELETE",
            Self::Options => b"OPTIONS",
        }
    }
}

/// Resolved peer and independent logical origin, with HTTPS bound to its TLS name.
/// Debug excludes origin/peer text and identity material. Hosts own DNS/routing.
pub struct HttpEndpoint {
    pub(super) peer: SocketAddr,
    pub(super) authority: String,
    pub(super) tls: Option<TransportTlsConfig>,
}
impl fmt::Debug for HttpEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpEndpoint")
            .field("https", &self.tls.is_some())
            .finish()
    }
}
impl HttpEndpoint {
    #[cfg(feature = "binance")]
    pub(crate) fn requires_tls(&self) -> bool {
        self.tls.is_some()
    }
    /// Creates an HTTP origin from a resolved unicast peer, hostname/IP and origin port.
    /// The origin port can differ from the resolved peer port for explicit routing.
    ///
    /// # Errors
    /// Rejects invalid peer/hostname, origin port zero or URL/userinfo-like host text.
    pub fn http(peer: SocketAddr, host: &str, port: u16) -> Result<Self, HttpError> {
        crate::transport::stream::validate_peer(peer).map_err(|_| invalid())?;
        // Reuse the exact validated TLS hostname syntax even for plaintext origins.
        let _ = TransportTlsConfig::new(host).map_err(|_| invalid())?;
        Ok(Self {
            peer,
            authority: authority(host, port)?,
            tls: None,
        })
    }
    /// Creates HTTPS with Host and certificate hostname derived from the same TLS config.
    ///
    /// # Errors
    /// Rejects an invalid peer or origin port zero. Disabled TLS is reported by
    /// execution before any socket is opened; plaintext fallback is never used.
    pub fn https(peer: SocketAddr, port: u16, tls: TransportTlsConfig) -> Result<Self, HttpError> {
        crate::transport::stream::validate_peer(peer).map_err(|_| invalid())?;
        Ok(Self {
            peer,
            authority: authority(&tls.server_name, port)?,
            tls: Some(tls),
        })
    }
}
fn authority(host: &str, port: u16) -> Result<String, HttpError> {
    if port == 0 {
        return Err(invalid());
    }
    if host.parse::<std::net::Ipv6Addr>().is_ok() {
        Ok(format!("[{host}]:{port}"))
    } else {
        Ok(format!("{host}:{port}"))
    }
}

/// Validated field with a lowercase ASCII name and arbitrary permitted value bytes.
/// Debug deliberately excludes both name and value text.
#[derive(Clone, PartialEq, Eq)]
pub struct HttpHeader {
    pub(super) name: String,
    pub(super) value: Vec<u8>,
}
impl fmt::Debug for HttpHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpHeader")
            .field("name_bytes", &self.name.len())
            .field("value_bytes", &self.value.len())
            .finish()
    }
}
impl HttpHeader {
    /// Returns the lowercase field name explicitly.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Returns unmodified permitted value bytes, excluding surrounding response OWS.
    pub fn value(&self) -> &[u8] {
        &self.value
    }
}

/// One completely framed response. Error/redirect status codes remain inspectable data.
/// Debug excludes fields, reason phrases and body content. Trailers never override headers.
pub struct HttpResponse {
    pub(super) status: u16,
    pub(super) headers: Vec<HttpHeader>,
    pub(super) trailers: Vec<HttpHeader>,
    pub(super) body: Vec<u8>,
}
impl fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpResponse")
            .field("status", &self.status)
            .field("header_count", &self.headers.len())
            .field("trailer_count", &self.trailers.len())
            .field("body_bytes", &self.body.len())
            .finish()
    }
}
impl HttpResponse {
    /// Returns the final status (200..=599).
    pub fn status(&self) -> u16 {
        self.status
    }
    /// Returns final-head fields in receive order, without merging duplicates.
    pub fn headers(&self) -> &[HttpHeader] {
        &self.headers
    }
    /// Returns permitted chunk trailers separately from final-head fields.
    pub fn trailers(&self) -> &[HttpHeader] {
        &self.trailers
    }
    /// Returns the complete, transfer-decoded, identity-encoded response content.
    pub fn body(&self) -> &[u8] {
        &self.body
    }
}
