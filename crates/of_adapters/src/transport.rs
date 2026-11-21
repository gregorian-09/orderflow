//! Bounded socket backends independent of venue framing and normalization.
//!
//! Endpoints are resolved addresses: hosts own DNS policy and resolution deadlines.
//! A single [`TransportControl`](crate::transport::TransportControl) can bound
//! connection, TLS handshake and later I/O.
//! Cancellation during an OS connect is observed when that bounded call returns.
//! Sockets are nonblocking after connection. No operation retries a failed session.

mod control;
mod stream;
mod tls;

pub use control::{TransportCancellation, TransportControl, TransportError, TransportErrorKind};
pub use stream::{StreamLimits, StreamReceive, StreamSend, StreamState, StreamTransport};
pub use tls::TransportTlsConfig;
