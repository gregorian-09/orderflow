//! Single-request HTTP/1.0/1.1 with bounded framing and verified optional HTTPS.
//!
//! RFC 9110/9112 govern response framing. This strict profile rejects ambiguous framing, upgrades,
//! unsupported codings and prohibited trailer fields. It does not follow redirects, retry, pool
//! connections, decompress, resolve DNS or use proxy environment variables. Status codes, including
//! errors/redirects, are data.

mod client;
mod contracts;
mod parser;
mod request;
mod syntax;

pub use client::HttpTransport;
pub use contracts::{
    HttpEndpoint, HttpError, HttpErrorKind, HttpHeader, HttpLimits, HttpMethod, HttpResponse,
};
pub use request::HttpRequest;

use super::TransportError;

fn invalid() -> HttpError {
    HttpError::new(HttpErrorKind::InvalidInput)
}
fn limit() -> HttpError {
    HttpError::new(HttpErrorKind::LimitExceeded)
}
fn malformed() -> HttpError {
    HttpError::new(HttpErrorKind::MalformedResponse)
}
fn allocation() -> HttpError {
    limit()
}
fn transport(error: TransportError) -> HttpError {
    HttpError {
        kind: HttpErrorKind::Transport,
        transport: Some(error),
        sent: 0,
        received: 0,
    }
}

fn reserve(bytes: usize) -> Result<Vec<u8>, HttpError> {
    let mut output = Vec::new();
    output.try_reserve_exact(bytes).map_err(|_| allocation())?;
    Ok(output)
}

#[cfg(not(feature = "transport-tls"))]
fn disabled_tls() -> HttpError {
    transport(TransportError::new(
        super::TransportErrorKind::FeatureDisabled,
    ))
}
