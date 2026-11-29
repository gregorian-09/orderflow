//! Validated HTTP request construction and wire serialization.
//!
//! [`HttpRequest`] stores a method, endpoint, headers, and optional body, then encodes them into
//! the bounded HTTP/1 request format consumed by `client`. Request-line and header syntax are
//! checked before writing so malformed user input does not produce a partial request on the
//! transport.

use super::{
    allocation, invalid, limit, reserve, syntax, HttpEndpoint, HttpError, HttpHeader, HttpLimits,
    HttpMethod,
};
use std::fmt;

/// Validated owned request. Debug redacts target/query, header names/values and body.
/// Mutators stage owned input before publication; rejected changes preserve prior state.
pub struct HttpRequest {
    pub(super) method: HttpMethod,
    target: String,
    headers: Vec<HttpHeader>,
    pub(super) body: Vec<u8>,
    header_bytes: usize,
}
impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpRequest")
            .field("method", &self.method)
            .field("target_bytes", &self.target.len())
            .field("header_count", &self.headers.len())
            .field("body_bytes", &self.body.len())
            .finish()
    }
}
impl HttpRequest {
    /// Creates an origin-form request (ASCII path/query with validated percent escapes).
    /// OPTIONS additionally permits `*`. Targets are capped at 8192 bytes.
    ///
    /// # Errors
    /// Rejects URL/authority forms, fragments, whitespace, controls, non-URI ASCII,
    /// malformed percent escapes or excessive length without I/O.
    pub fn new(method: HttpMethod, target: &str) -> Result<Self, HttpError> {
        if !syntax::target(method, target) {
            return Err(invalid());
        }
        Ok(Self {
            method,
            target: target.to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
            header_bytes: 0,
        })
    }

    /// Adds one field, capped in aggregate at 1024 fields and 64 KiB before encoding.
    /// Repeated custom fields are retained in order. Values may contain obs-text.
    ///
    /// # Errors
    /// Rejects invalid names/controls, excessive bytes/count or allocation failure.
    /// Host, length, transfer/connection/upgrade/expect and accept-encoding fields
    /// are client-controlled and cannot be overridden. Failure preserves the request.
    pub fn add_header(&mut self, name: &str, value: &[u8]) -> Result<(), HttpError> {
        if value.len() > 65_536 || self.headers.len() >= 1024 {
            return Err(limit());
        }
        if name.is_empty()
            || name.len() > 256
            || !name.bytes().all(syntax::token)
            || !value.iter().copied().all(syntax::value)
        {
            return Err(invalid());
        }
        let name = name.to_ascii_lowercase();
        if matches!(
            name.as_str(),
            "host"
                | "content-length"
                | "transfer-encoding"
                | "connection"
                | "accept-encoding"
                | "te"
                | "trailer"
                | "upgrade"
                | "expect"
                | "proxy-connection"
        ) {
            return Err(invalid());
        }
        let bytes = self
            .header_bytes
            .checked_add(name.len())
            .and_then(|bytes| bytes.checked_add(value.len()))
            .and_then(|bytes| bytes.checked_add(4))
            .filter(|bytes| *bytes <= 65_536)
            .ok_or_else(limit)?;
        let mut contents = reserve(value.len())?;
        contents.extend_from_slice(value);
        self.headers
            .try_reserve_exact(1)
            .map_err(|_| allocation())?;
        self.headers.push(HttpHeader {
            name,
            value: contents,
        });
        self.header_bytes = bytes;
        Ok(())
    }

    /// Replaces content atomically, capped at 16 MiB. GET and HEAD reject content.
    ///
    /// # Errors
    /// Rejects unsupported method content, excessive length or allocation failure.
    /// Execution applies the selected, potentially smaller, request body budget.
    pub fn set_body(&mut self, body: &[u8]) -> Result<(), HttpError> {
        if matches!(self.method, HttpMethod::Get | HttpMethod::Head) && !body.is_empty() {
            return Err(invalid());
        }
        if body.len() > 16_777_216 {
            return Err(limit());
        }
        let mut candidate = reserve(body.len())?;
        candidate.extend_from_slice(body);
        self.body = candidate;
        Ok(())
    }

    pub(super) fn encode_head(
        &self,
        endpoint: &HttpEndpoint,
        limits: HttpLimits,
    ) -> Result<Vec<u8>, HttpError> {
        let length = !self.body.is_empty()
            || matches!(
                self.method,
                HttpMethod::Post | HttpMethod::Put | HttpMethod::Patch
            );
        if self.body.len() > limits.body
            || self.headers.len() + 3 + usize::from(length) > limits.fields
        {
            return Err(limit());
        }
        let mut head = reserve(limits.metadata)?;
        let mut append = |bytes: &[u8]| -> Result<(), HttpError> {
            if head.len() + bytes.len() > limits.metadata {
                return Err(limit());
            }
            head.extend_from_slice(bytes);
            Ok(())
        };
        append(self.method.bytes())?;
        append(b" ")?;
        append(self.target.as_bytes())?;
        append(b" HTTP/1.1\r\nHost: ")?;
        append(endpoint.authority.as_bytes())?;
        append(b"\r\nConnection: close\r\nAccept-Encoding: identity\r\n")?;
        if length {
            append(format!("Content-Length: {}\r\n", self.body.len()).as_bytes())?;
        }
        for field in &self.headers {
            append(field.name.as_bytes())?;
            append(b": ")?;
            append(&field.value)?;
            append(b"\r\n")?;
        }
        append(b"\r\n")?;
        Ok(head)
    }
}
