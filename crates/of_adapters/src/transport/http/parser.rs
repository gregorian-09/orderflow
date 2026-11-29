//! Incremental HTTP/1 response parser over a bounded byte source.
//!
//! The parser reads status lines, headers, and response bodies under configured limits, handling
//! content length and chunked transfer framing before returning an
//! [`HttpResponse`](super::HttpResponse). Socket reads are supplied through the local `Source`
//! abstraction by `client`; syntax validation and public request/response contracts live in sibling
//! modules.

use super::{
    allocation, limit, malformed, reserve, syntax, transport, HttpError, HttpErrorKind, HttpHeader,
    HttpLimits, HttpMethod, HttpResponse,
};
use crate::transport::TransportControl;

pub(super) trait Source {
    fn read(&mut self, output: &mut [u8], control: &TransportControl) -> Result<usize, HttpError>;

    // native-tls does not portably distinguish close_notify from truncated TLS EOF.
    // Secure bodies must therefore prove completion through HTTP framing instead.
    fn requires_body_framing(&self) -> bool {
        false
    }
}

struct Reader<'a, S> {
    source: &'a mut S,
    control: &'a TransportControl,
    limits: HttpLimits,
    buffer: [u8; 8192],
    start: usize,
    end: usize,
    wire: usize,
    metadata: usize,
    fields: usize,
}

impl<S: Source> Reader<'_, S> {
    fn ready(&mut self) -> Result<bool, HttpError> {
        self.control.remaining().map_err(transport)?;
        if self.start != self.end {
            return Ok(true);
        }
        let maximum = (self.limits.wire.saturating_sub(self.wire) + 1).min(self.buffer.len());
        let count = self
            .source
            .read(&mut self.buffer[..maximum], self.control)?;
        self.wire += count;
        if self.wire > self.limits.wire {
            return Err(limit());
        }
        self.start = 0;
        self.end = count;
        Ok(count != 0)
    }

    fn byte(&mut self) -> Result<Option<u8>, HttpError> {
        if !self.ready()? {
            return Ok(None);
        }
        let byte = self.buffer[self.start];
        self.start += 1;
        Ok(Some(byte))
    }

    fn required(&mut self) -> Result<u8, HttpError> {
        self.byte()?
            .ok_or_else(|| HttpError::new(HttpErrorKind::IncompleteResponse))
    }

    fn line(&mut self) -> Result<Vec<u8>, HttpError> {
        let mut line = Vec::new();
        loop {
            // Check before reading the next byte; metadata rejection cannot consume
            // an unbounded extra line. Wire EOF uses a single-byte lookahead cap.
            if self.metadata >= self.limits.metadata {
                return Err(limit());
            }
            let byte = self.required()?;
            self.metadata += 1;
            if byte == b'\r' {
                if self.metadata >= self.limits.metadata {
                    return Err(limit());
                }
                let end = self.required()?;
                self.metadata += 1;
                if end != b'\n' {
                    return Err(malformed());
                }
                return Ok(line);
            }
            if byte == b'\n' {
                return Err(malformed());
            }
            line.try_reserve(1).map_err(|_| allocation())?;
            line.push(byte);
        }
    }

    fn headers(&mut self) -> Result<Vec<HttpHeader>, HttpError> {
        let mut fields = Vec::new();
        loop {
            let line = self.line()?;
            if line.is_empty() {
                return Ok(fields);
            }
            if self.fields >= self.limits.fields {
                return Err(limit());
            }
            let field = syntax::header(&line)?;
            fields.try_reserve_exact(1).map_err(|_| allocation())?;
            fields.push(field);
            self.fields += 1;
        }
    }

    fn data(&mut self, count: usize, body: &mut Vec<u8>) -> Result<(), HttpError> {
        if count > self.limits.body - body.len() {
            return Err(limit());
        }
        let target = body.len() + count;
        while body.len() != target {
            if !self.ready()? {
                return Err(HttpError::new(HttpErrorKind::IncompleteResponse));
            }
            let count = (target - body.len()).min(self.end - self.start);
            body.extend_from_slice(&self.buffer[self.start..self.start + count]);
            self.start += count;
        }
        Ok(())
    }
}

pub(super) fn parse(
    source: &mut impl Source,
    method: HttpMethod,
    limits: HttpLimits,
    control: &TransportControl,
) -> Result<HttpResponse, HttpError> {
    let mut reader = Reader {
        source,
        control,
        limits,
        buffer: [0; 8192],
        start: 0,
        end: 0,
        wire: 0,
        metadata: 0,
        fields: 0,
    };
    response(&mut reader, method).map_err(|mut error| {
        error.received = reader.wire;
        error
    })
}

fn response<S: Source>(
    reader: &mut Reader<'_, S>,
    method: HttpMethod,
) -> Result<HttpResponse, HttpError> {
    let mut interim = 0;
    let (status, headers, chunked, length) = loop {
        let line = reader.line()?;
        let (status, http11) = status_line(&line)?;
        let headers = reader.headers()?;
        let content_length = content_length(&headers)?;
        let chunked = transfer_encoding(&headers, http11)?;
        if chunked && content_length.is_some() {
            return Err(malformed());
        }
        if status == 101 {
            return Err(HttpError::new(HttpErrorKind::UnsupportedProtocol));
        }
        if status < 200 {
            if chunked || content_length.is_some() {
                return Err(malformed());
            }
            interim += 1;
            if interim > 8 {
                return Err(limit());
            }
            continue;
        }
        if status == 204 && (chunked || content_length.is_some()) {
            return Err(malformed());
        }
        if method == HttpMethod::Head || matches!(status, 204 | 304) {
            return Ok(HttpResponse {
                status,
                headers,
                trailers: Vec::new(),
                body: Vec::new(),
            });
        }
        let length = content_length.map(decimal).transpose()?;
        break (status, headers, chunked, length);
    };
    identity_encoding(&headers)?;
    if !chunked && length.is_none() && reader.source.requires_body_framing() {
        return Err(HttpError::new(HttpErrorKind::UnsupportedProtocol));
    }
    let capacity = match length {
        Some(length) if length > reader.limits.body => return Err(limit()),
        Some(length) => length,
        None => reader.limits.body,
    };
    let mut body = reserve(capacity)?;
    let mut trailers = Vec::new();
    if chunked {
        loop {
            let size = chunk_size(&reader.line()?)?;
            if size == 0 {
                trailers = reader.headers()?;
                validate_trailers(&headers, &trailers)?;
                break;
            }
            reader.data(size, &mut body)?;
            if reader.required()? != b'\r' || reader.required()? != b'\n' {
                return Err(malformed());
            }
        }
    } else if let Some(length) = length {
        reader.data(length, &mut body)?;
    } else {
        while reader.ready()? {
            let count = reader.end - reader.start;
            if count > reader.limits.body - body.len() {
                return Err(limit());
            }
            body.extend_from_slice(&reader.buffer[reader.start..reader.end]);
            reader.start = reader.end;
        }
    }
    Ok(HttpResponse {
        status,
        headers,
        trailers,
        body,
    })
}

fn status_line(line: &[u8]) -> Result<(u16, bool), HttpError> {
    if line.len() < 13
        || (!line.starts_with(b"HTTP/1.1 ") && !line.starts_with(b"HTTP/1.0 "))
        || !line[9..12].iter().all(u8::is_ascii_digit)
        || line[12] != b' '
        || !line[13..].iter().copied().all(syntax::value)
    {
        return Err(malformed());
    }
    let status = u16::from(line[9] - b'0') * 100
        + u16::from(line[10] - b'0') * 10
        + u16::from(line[11] - b'0');
    if !(100..=599).contains(&status) {
        return Err(malformed());
    }
    Ok((status, line.starts_with(b"HTTP/1.1")))
}

fn content_length(headers: &[HttpHeader]) -> Result<Option<&[u8]>, HttpError> {
    let mut canonical = None;
    for header in headers
        .iter()
        .filter(|header| header.name == "content-length")
    {
        for item in header.value.split(|byte| *byte == b',') {
            let item = syntax::trim(item);
            if item.is_empty() || !item.iter().all(u8::is_ascii_digit) {
                return Err(malformed());
            }
            let offset = item
                .iter()
                .position(|byte| *byte != b'0')
                .unwrap_or(item.len() - 1);
            let item = &item[offset..];
            if canonical.is_some_and(|previous| previous != item) {
                return Err(malformed());
            }
            canonical = Some(item);
        }
    }
    Ok(canonical)
}

fn decimal(bytes: &[u8]) -> Result<usize, HttpError> {
    bytes.iter().try_fold(0usize, |value, byte| {
        value
            .checked_mul(10)
            .and_then(|value| value.checked_add(usize::from(byte - b'0')))
            .ok_or_else(limit)
    })
}

fn transfer_encoding(headers: &[HttpHeader], http11: bool) -> Result<bool, HttpError> {
    let mut chunked = false;
    for field in headers
        .iter()
        .filter(|field| field.name == "transfer-encoding")
    {
        if !http11 {
            return Err(malformed());
        }
        for item in field.value.split(|byte| *byte == b',') {
            let item = syntax::trim(item);
            if item.is_empty() || !item.iter().copied().all(syntax::token) {
                return Err(malformed());
            }
            if !item.eq_ignore_ascii_case(b"chunked") {
                return Err(HttpError::new(HttpErrorKind::UnsupportedProtocol));
            }
            if chunked {
                return Err(malformed());
            }
            chunked = true;
        }
    }
    Ok(chunked)
}

fn identity_encoding(headers: &[HttpHeader]) -> Result<(), HttpError> {
    for field in headers
        .iter()
        .filter(|field| field.name == "content-encoding")
    {
        if !syntax::trim(&field.value).eq_ignore_ascii_case(b"identity") {
            return Err(HttpError::new(HttpErrorKind::UnsupportedProtocol));
        }
    }
    Ok(())
}

fn validate_trailers(headers: &[HttpHeader], trailers: &[HttpHeader]) -> Result<(), HttpError> {
    for trailer in trailers {
        if syntax::forbidden_trailer(&trailer.name)
            || headers
                .iter()
                .filter(|field| field.name == "connection")
                .flat_map(|field| field.value.split(|byte| *byte == b','))
                .any(|name| syntax::trim(name).eq_ignore_ascii_case(trailer.name.as_bytes()))
        {
            return Err(malformed());
        }
    }
    Ok(())
}

fn chunk_size(line: &[u8]) -> Result<usize, HttpError> {
    let count = line
        .iter()
        .take_while(|byte| byte.is_ascii_hexdigit())
        .count();
    if count == 0 {
        return Err(malformed());
    }
    let size = line[..count].iter().try_fold(0usize, |value, byte| {
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            _ => byte - b'A' + 10,
        };
        value
            .checked_mul(16)
            .and_then(|value| value.checked_add(usize::from(digit)))
            .ok_or_else(limit)
    })?;
    let mut rest = &line[count..];
    while !rest.is_empty() {
        rest = syntax::trim(rest);
        if rest.is_empty() {
            break;
        }
        if rest[0] != b';' {
            return Err(malformed());
        }
        rest = trim_start(&rest[1..]);
        let name = rest.iter().take_while(|byte| syntax::token(**byte)).count();
        if name == 0 {
            return Err(malformed());
        }
        rest = trim_start(&rest[name..]);
        if rest.first() == Some(&b'=') {
            rest = trim_start(&rest[1..]);
            if rest.first() == Some(&b'"') {
                rest = quoted(&rest[1..])?;
            } else {
                let value = rest.iter().take_while(|byte| syntax::token(**byte)).count();
                if value == 0 {
                    return Err(malformed());
                }
                rest = &rest[value..];
            }
        }
    }
    Ok(size)
}
fn trim_start(mut bytes: &[u8]) -> &[u8] {
    while bytes
        .first()
        .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
    {
        bytes = &bytes[1..];
    }
    bytes
}
fn quoted(mut bytes: &[u8]) -> Result<&[u8], HttpError> {
    while let Some(byte) = bytes.first() {
        match byte {
            b'"' => return Ok(&bytes[1..]),
            b'\\' => {
                bytes = &bytes[1..];
                if !bytes.first().is_some_and(|byte| syntax::value(*byte)) {
                    return Err(malformed());
                }
            }
            byte if !syntax::value(*byte) => return Err(malformed()),
            _ => {}
        }
        bytes = &bytes[1..];
    }
    Err(malformed())
}

#[cfg(test)]
#[path = "parser_tests.rs"]
mod tests;
