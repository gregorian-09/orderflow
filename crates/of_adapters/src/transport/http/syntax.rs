//! Shared HTTP token, field-value, and request-target syntax checks.
//!
//! These helpers validate the byte-level grammar used by the request encoder and response parser,
//! including header delimiters and forbidden trailer names. Keeping syntax rules centralized
//! prevents the client from accepting values that the parser interprets differently.

use super::{malformed, HttpError, HttpHeader};

pub(super) fn token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}
pub(super) fn value(byte: u8) -> bool {
    byte == b'\t' || (byte >= 32 && byte != 127)
}
pub(super) fn trim(mut bytes: &[u8]) -> &[u8] {
    while bytes
        .first()
        .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
    {
        bytes = &bytes[1..];
    }
    while bytes
        .last()
        .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
    {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}
pub(super) fn header(line: &[u8]) -> Result<HttpHeader, HttpError> {
    let colon = line
        .iter()
        .position(|byte| *byte == b':')
        .ok_or_else(malformed)?;
    let name = &line[..colon];
    let contents = trim(&line[colon + 1..]);
    if name.is_empty()
        || name.len() > 256
        || !name.iter().copied().all(token)
        || !contents.iter().copied().all(value)
    {
        return Err(malformed());
    }
    Ok(HttpHeader {
        name: std::str::from_utf8(name)
            .map_err(|_| malformed())?
            .to_ascii_lowercase(),
        value: contents.to_vec(),
    })
}

pub(super) fn forbidden_trailer(name: &str) -> bool {
    matches!(
        name,
        "content-length"
            | "transfer-encoding"
            | "host"
            | "connection"
            | "trailer"
            | "te"
            | "upgrade"
            | "content-encoding"
            | "content-type"
            | "content-range"
            | "authorization"
            | "proxy-authorization"
            | "proxy-authenticate"
            | "www-authenticate"
            | "cookie"
            | "set-cookie"
            | "location"
            | "cache-control"
            | "expect"
            | "max-forwards"
            | "range"
            | "age"
            | "expires"
            | "retry-after"
            | "vary"
    )
}

pub(super) fn target(method: super::HttpMethod, target: &str) -> bool {
    if target == "*" {
        return method == super::HttpMethod::Options;
    }
    if !target.starts_with('/') || target.len() > 8192 {
        return false;
    }
    let mut bytes = target.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            if !bytes.next().is_some_and(|byte| byte.is_ascii_hexdigit())
                || !bytes.next().is_some_and(|byte| byte.is_ascii_hexdigit())
            {
                return false;
            }
        } else if !byte.is_ascii_alphanumeric() && !b"-._~!$&'()*+,;=:@/?".contains(&byte) {
            return false;
        }
    }
    true
}
