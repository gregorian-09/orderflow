//! Borrowed validation of WebSocket Close control payloads.
//!
//! Key declarations and helpers are `WebSocketClosePayloadError`, `WebSocketFixtureClose`. The file
//! is grouped under `crates/of_adapters/src/websocket` beside `websocket`, `websocket_policy`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt, str::Utf8Error};

use crate::WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN;

/// Failure decoding a fixture's Close payload; no caller-owned bytes are changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketClosePayloadError {
    /// The complete control payload exceeds 125 bytes, including status bytes.
    TooLarge {
        /// Supplied payload bytes.
        length: usize,
        /// Protocol maximum control payload bytes.
        max: usize,
    },
    /// A nonempty payload must contain both status-code bytes.
    IncompleteCode,
    /// The status code is outside the supported wire-code set.
    UnsupportedCode {
        /// Rejected unsigned status code decoded in network byte order.
        code: u16,
    },
    /// Bytes following the status code are not valid UTF-8.
    InvalidReason(Utf8Error),
}

impl fmt::Display for WebSocketClosePayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { length, max } => write!(
                f,
                "WebSocket Close payload contains {length} bytes, maximum is {max}"
            ),
            Self::IncompleteCode => {
                f.write_str("WebSocket Close payload has an incomplete status code")
            }
            Self::UnsupportedCode { code } => {
                write!(f, "unsupported WebSocket Close wire code {code}")
            }
            Self::InvalidReason(error) => {
                write!(f, "invalid WebSocket Close UTF-8 reason: {error}")
            }
        }
    }
}

impl Error for WebSocketClosePayloadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidReason(error) => Some(error),
            _ => None,
        }
    }
}

/// Validated borrowed status and reason from one Close control payload.
///
/// An empty payload has no status code and an empty reason. Otherwise the first
/// two bytes are an unsigned network-order status code; the rest is UTF-8.
/// The complete payload, including the status bytes, is limited to 125 bytes.
/// Supported codes are `1000..=1003`, `1007..=1014` and `3000..=4999`:
/// assigned standard codes plus application/private ranges. Reserved sentinels,
/// currently unassigned standard/extension codes and out-of-range values are
/// rejected. No endpoint-role or negotiated-extension policy is inferred.
///
/// Parsing allocates nothing, performs no I/O and does not close or modify any
/// connection. The reason borrows caller-owned bytes and may contain control
/// characters; hosts decide how to present it. A Close payload is not proof of
/// a completed handshake, transport EOF or successful shutdown.
///
/// # Example
/// ```
/// use of_adapters::WebSocketFixtureClose;
/// let close = WebSocketFixtureClose::decode(b"\x03\xe8done")?;
/// assert_eq!(close.code(), Some(1000));
/// assert_eq!(close.reason(), "done");
/// assert_eq!(WebSocketFixtureClose::decode(b"")?.code(), None);
/// # Ok::<(), of_adapters::WebSocketClosePayloadError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebSocketFixtureClose<'payload> {
    code: Option<u16>,
    reason: &'payload str,
}

impl<'payload> WebSocketFixtureClose<'payload> {
    /// Validates a complete Close payload without modifying or copying its bytes.
    ///
    /// # Errors
    /// Checks total size, then code presence/support, then UTF-8 reason in that
    /// order. Returns a typed error without partially publishing a decoded view.
    pub fn decode(payload: &'payload [u8]) -> Result<Self, WebSocketClosePayloadError> {
        if payload.len() > WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN {
            return Err(WebSocketClosePayloadError::TooLarge {
                length: payload.len(),
                max: WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN,
            });
        }
        if payload.is_empty() {
            return Ok(Self {
                code: None,
                reason: "",
            });
        }
        if payload.len() == 1 {
            return Err(WebSocketClosePayloadError::IncompleteCode);
        }
        let code = u16::from_be_bytes([payload[0], payload[1]]);
        if !matches!(code, 1000..=1003 | 1007..=1014 | 3000..=4999) {
            return Err(WebSocketClosePayloadError::UnsupportedCode { code });
        }
        let reason = std::str::from_utf8(&payload[2..])
            .map_err(WebSocketClosePayloadError::InvalidReason)?;
        Ok(Self {
            code: Some(code),
            reason,
        })
    }

    /// Returns the validated wire status code, or `None` for an empty payload.
    pub const fn code(self) -> Option<u16> {
        self.code
    }

    /// Borrows the validated UTF-8 reason, empty when absent.
    pub const fn reason(self) -> &'payload str {
        self.reason
    }
}
