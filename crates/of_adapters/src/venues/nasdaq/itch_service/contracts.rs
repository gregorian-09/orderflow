//! Validated service configuration and redacted lifecycle contracts.
//!
//! Key declarations and helpers are `ItchServiceError`, `transport`, `ItchServiceLimits`,
//! `ItchGlimpseEndpoint`, `ItchServiceConfig`, plus related private support code. The file is
//! grouped under `crates/of_adapters/src/venues/nasdaq/itch_service` beside `controller`,
//! `glimpse`; the enclosing directory separates this responsibility from adjacent module concerns.

use crate::{soupbintcp::SoupBinTcpLoginRequest, transport::*};
use std::{fmt, net::SocketAddr, time::Duration};

/// Stable service failure categories; no credentials or payloads are included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchServiceError {
    /// A configuration or lifecycle operation is invalid.
    InvalidConfiguration,
    /// Preallocation or a configured message/byte/frame limit failed.
    Capacity,
    /// A wire message or protocol transition is invalid.
    Protocol,
    /// A trusted endpoint supplied another session identity.
    SessionMismatch,
    /// Two retained copies of a sequence have different bytes.
    ConflictingReplay,
    /// A staged snapshot or incremental failed book validation.
    Book,
    /// An internal canonical consumer rejected the tentative publication.
    ConsumerRejected,
    /// A transport operation failed without exposing its platform message.
    Transport,
    /// The fixed recovery deadline expired.
    TimedOut,
    /// The host cancelled the service; all owned sockets are released.
    Cancelled,
    /// All configured snapshot connection attempts were exhausted.
    RetryExhausted,
    /// The service is closed or failed; explicit restart is required.
    Closed,
}
impl fmt::Display for ItchServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Nasdaq recovery service: {self:?}")
    }
}
impl std::error::Error for ItchServiceError {}

pub(super) fn transport(error: TransportError) -> ItchServiceError {
    match error.kind() {
        TransportErrorKind::Cancelled => ItchServiceError::Cancelled,
        TransportErrorKind::TimedOut => ItchServiceError::TimedOut,
        TransportErrorKind::LimitExceeded => ItchServiceError::Capacity,
        TransportErrorKind::FeatureDisabled => ItchServiceError::InvalidConfiguration,
        _ => ItchServiceError::Transport,
    }
}

/// Fixed memory, retry, and per-poll work budgets for one service.
#[derive(Debug, Clone)]
pub struct ItchServiceLimits {
    pub(super) orders: usize,
    pub(super) messages: usize,
    pub(super) bytes: usize,
    pub(super) work: usize,
    pub(super) timeout: Duration,
    pub(super) attempt_timeout: Duration,
    pub(super) retry_interval: Duration,
    pub(super) requests: u16,
    pub(super) attempts: u16,
}
impl ItchServiceLimits {
    /// Validates order-table capacity and retained message/payload budgets.
    ///
    /// Defaults are 32 work units per lane per poll, a ten-second recovery deadline,
    /// two-second connection attempts, 100 ms retry spacing, three UDP requests,
    /// and three GLIMPSE attempts. Order capacity must be a nonzero power of two.
    ///
    /// # Errors
    /// Rejects zero/invalid capacities and bounds above 1,048,576 orders/messages
    /// or 256 MiB retained bytes, before allocations or sockets exist.
    pub fn new(orders: usize, messages: usize, bytes: usize) -> Result<Self, ItchServiceError> {
        if !orders.is_power_of_two()
            || orders > 1_048_576
            || messages == 0
            || messages > 1_048_576
            || bytes == 0
            || bytes > 268_435_456
        {
            return Err(ItchServiceError::InvalidConfiguration);
        }
        Ok(Self {
            orders,
            messages,
            bytes,
            work: 32,
            timeout: Duration::from_secs(10),
            attempt_timeout: Duration::from_secs(2),
            retry_interval: Duration::from_millis(100),
            requests: 3,
            attempts: 3,
        })
    }
    /// Sets positive per-poll work and fixed generation/attempt/retry budgets.
    ///
    /// # Errors
    /// Rejects zero budgets, more than 4,096 work units per poll, and attempts
    /// longer than the generation budget; failure preserves existing settings.
    pub fn set_timing(
        &mut self,
        work: usize,
        timeout: Duration,
        attempt_timeout: Duration,
        retry_interval: Duration,
    ) -> Result<(), ItchServiceError> {
        if work == 0
            || work > 4096
            || timeout.is_zero()
            || attempt_timeout.is_zero()
            || retry_interval.is_zero()
            || attempt_timeout > timeout
        {
            return Err(ItchServiceError::InvalidConfiguration);
        }
        self.work = work;
        self.timeout = timeout;
        self.attempt_timeout = attempt_timeout;
        self.retry_interval = retry_interval;
        Ok(())
    }
    /// Sets positive UDP request and GLIMPSE connection-attempt caps.
    ///
    /// # Errors
    /// Rejects zero values without changing either cap.
    pub fn set_attempts(&mut self, requests: u16, attempts: u16) -> Result<(), ItchServiceError> {
        if requests == 0 || attempts == 0 {
            return Err(ItchServiceError::InvalidConfiguration);
        }
        self.requests = requests;
        self.attempts = attempts;
        Ok(())
    }
}

/// GLIMPSE login and resolved endpoint; debug output excludes credentials.
#[derive(Clone)]
pub struct ItchGlimpseEndpoint {
    pub(super) peer: SocketAddr,
    pub(super) username: Vec<u8>,
    pub(super) password: Vec<u8>,
    pub(super) session: [u8; 10],
    pub(super) tls: Option<std::sync::Arc<TransportTlsConfig>>,
}
impl fmt::Debug for ItchGlimpseEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ItchGlimpseEndpoint")
            .field("tls", &self.tls.is_some())
            .finish_non_exhaustive()
    }
}
impl ItchGlimpseEndpoint {
    /// Validates an explicit session/login and resolved endpoint.
    ///
    /// An optional verified TLS configuration uses `transport-tls`; omitted TLS
    /// explicitly selects plaintext SoupBinTCP on a host-authorized network.
    ///
    /// # Errors
    /// Rejects invalid ASCII/field widths, blank sessions, or port zero.
    pub fn new(
        peer: SocketAddr,
        session: [u8; 10],
        username: &[u8],
        password: &[u8],
        tls: Option<TransportTlsConfig>,
    ) -> Result<Self, ItchServiceError> {
        SoupBinTcpLoginRequest::new(username, password, &session, 0)
            .map_err(|_| ItchServiceError::InvalidConfiguration)?;
        if peer.port() == 0 || session.iter().all(|b| *b == b' ') {
            return Err(ItchServiceError::InvalidConfiguration);
        }
        Ok(Self {
            peer,
            username: username.to_vec(),
            password: password.to_vec(),
            session,
            tls: tls.map(std::sync::Arc::new),
        })
    }
}

/// Explicit live source, retransmission peer, and GLIMPSE connection policy.
#[derive(Debug, Clone)]
pub struct ItchServiceConfig {
    pub(super) live: DatagramConfig,
    pub(super) live_source: SocketAddr,
    pub(super) recovery: DatagramConfig,
    pub(super) recovery_peer: SocketAddr,
    pub(super) glimpse: ItchGlimpseEndpoint,
    pub(super) limits: ItchServiceLimits,
}
impl ItchServiceConfig {
    pub(crate) fn order_capacity(&self) -> usize {
        self.limits.orders
    }
    /// Validates all resolved service endpoints before socket ownership begins.
    ///
    /// Live and retransmission sources are pinned by address and ten-byte session.
    /// Source filtering is not cryptographic authentication. Separate local UDP
    /// configurations support multicast live delivery and unicast retransmission.
    ///
    /// # Errors
    /// Rejects zero remote ports, mismatched address families, and live/recovery
    /// datagram limits too small for a MoldUDP64 header.
    pub fn new(
        live: DatagramConfig,
        live_source: SocketAddr,
        recovery: DatagramConfig,
        recovery_peer: SocketAddr,
        glimpse: ItchGlimpseEndpoint,
        limits: ItchServiceLimits,
    ) -> Result<Self, ItchServiceError> {
        if live_source.port() == 0
            || recovery_peer.port() == 0
            || live.bind_address().is_ipv4() != live_source.is_ipv4()
            || recovery.bind_address().is_ipv4() != recovery_peer.is_ipv4()
            || live.max_datagram() < 20
            || recovery.max_datagram() < 20
        {
            return Err(ItchServiceError::InvalidConfiguration);
        }
        Ok(Self {
            live,
            live_source,
            recovery,
            recovery_peer,
            glimpse,
            limits,
        })
    }
}

/// Book-continuity lifecycle of the explicitly configured service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchServiceState {
    /// A configured GLIMPSE connection/snapshot is being acquired.
    Snapshot,
    /// Missing sequences are being requested on the recovery UDP socket.
    Retransmission,
    /// The complete accepted book is available; metadata permission is separate.
    Live,
    /// Explicit close, cancellation, or terminal failure revoked readiness.
    Closed,
}

/// Bounded operational counters and current recovery progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchServiceStatus {
    /// Current book-continuity lifecycle.
    pub state: ItchServiceState,
    /// Monotonic explicit start/restart generation.
    pub generation: u64,
    /// Last atomically published application sequence, if any.
    pub last_sequence: Option<u64>,
    /// Highest observed live/recovery sequence in the current generation.
    pub target: Option<u64>,
    /// Retained unique messages awaiting a complete replay boundary.
    pub retained_messages: usize,
    /// Retained payload bytes, excluding descriptors and socket buffers.
    pub retained_bytes: usize,
    /// Sent retransmission requests in the current recovery attempt.
    pub requests: u16,
    /// Opened GLIMPSE connection attempts in the current recovery attempt.
    pub snapshot_attempts: u16,
}

impl From<crate::ItchBufferedRecoveryError> for ItchServiceError {
    fn from(_: crate::ItchBufferedRecoveryError) -> Self {
        Self::Book
    }
}
