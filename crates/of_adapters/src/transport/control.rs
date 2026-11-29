//! Shared error, cancellation, and lifecycle controls for socket transports.
//!
//! Stream and datagram implementations use these types to expose consistent nonblocking states,
//! report transport failures, and observe caller-requested cancellation. Cancellation is
//! cooperative: it signals transport operations and does not itself close a socket or guarantee
//! interruption of arbitrary external work.

use std::{
    fmt, io,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

/// Stable categories without operating-system messages or credential content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransportErrorKind {
    /// A configuration value or caller buffer is invalid.
    InvalidInput,
    /// A configured capacity would be exceeded.
    LimitExceeded,
    /// The absolute operation deadline elapsed.
    TimedOut,
    /// The host requested cancellation.
    Cancelled,
    /// The requested operation is invalid in the current lifecycle state.
    InvalidState,
    /// The backend's optional Cargo feature is disabled.
    FeatureDisabled,
    /// Certificate material or a verified TLS handshake failed.
    Tls,
    /// A socket operation failed; inspect the optional I/O category.
    Io,
}

/// Redacted failure with the confirmed plaintext write offset for the current send.
///
/// A failed or cancelled send can have remote effects beyond the confirmed offset.
/// The offset is never a rollback guarantee or permission to retry a whole request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportError {
    kind: TransportErrorKind,
    io_kind: Option<io::ErrorKind>,
    transferred: usize,
}

impl TransportError {
    pub(super) fn new(kind: TransportErrorKind) -> Self {
        Self {
            kind,
            io_kind: None,
            transferred: 0,
        }
    }

    pub(super) fn io(error: io::Error) -> Self {
        Self {
            kind: TransportErrorKind::Io,
            io_kind: Some(error.kind()),
            transferred: 0,
        }
    }

    pub(super) fn at(mut self, transferred: usize) -> Self {
        self.transferred = transferred;
        self
    }

    /// Returns the stable failure category.
    pub fn kind(self) -> TransportErrorKind {
        self.kind
    }

    /// Returns the socket error category, without its potentially sensitive message.
    pub fn io_kind(self) -> Option<io::ErrorKind> {
        self.io_kind
    }

    /// Returns plaintext bytes positively accepted by prior writes in this send.
    pub fn transferred(self) -> usize {
        self.transferred
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "transport {:?} ({:?}, confirmed bytes: {})",
            self.kind, self.io_kind, self.transferred
        )
    }
}
impl std::error::Error for TransportError {}

/// Cloneable, one-way cancellation shared by a host and its transport operations.
#[derive(Debug, Clone, Default)]
pub struct TransportCancellation(Arc<AtomicBool>);

impl TransportCancellation {
    /// Requests cancellation; it cannot be reset to reuse an old operation.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    /// Returns whether cancellation was requested.
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

/// An absolute monotonic deadline and cancellation shared across operation stages.
#[derive(Debug, Clone)]
pub struct TransportControl {
    deadline: Instant,
    cancellation: TransportCancellation,
}

impl TransportControl {
    /// Keeps an admitted absolute deadline unchanged across internal scheduling stages.
    #[cfg(any(feature = "binance", feature = "nasdaq_itch"))]
    pub(crate) fn at_deadline(deadline: Instant, cancellation: TransportCancellation) -> Self {
        Self {
            deadline,
            cancellation,
        }
    }
    /// Starts one operation budget. Cloning retains its original deadline.
    ///
    /// # Errors
    /// Rejects zero durations or deadlines outside the monotonic clock range.
    pub fn new(
        timeout: Duration,
        cancellation: TransportCancellation,
    ) -> Result<Self, TransportError> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .filter(|_| !timeout.is_zero())
            .ok_or_else(|| TransportError::new(TransportErrorKind::InvalidInput))?;
        Ok(Self {
            deadline,
            cancellation,
        })
    }

    /// Returns the remaining budget, checking cancellation before the deadline.
    ///
    /// # Errors
    /// Returns cancellation or timeout without performing I/O.
    pub fn remaining(&self) -> Result<Duration, TransportError> {
        if self.cancellation.is_cancelled() {
            return Err(TransportError::new(TransportErrorKind::Cancelled));
        }
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|remaining| !remaining.is_zero())
            .ok_or_else(|| TransportError::new(TransportErrorKind::TimedOut))
    }

    pub(crate) fn wait(&self) -> Result<(), TransportError> {
        std::thread::sleep(self.remaining()?.min(Duration::from_millis(1)));
        self.remaining().map(|_| ())
    }
}
