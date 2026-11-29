//! Contracts for Binance depth snapshot acquisition and synchronization status.
//!
//! The policy, state, and error types describe how the depth reconciler requests a REST snapshot,
//! observes retries, and reports terminal or pending outcomes. The adapter consumes these contracts
//! to synchronize buffered websocket updates; actual HTTP transport and credentials are supplied by
//! the host.

use super::super::BinanceDepthError;
use crate::transport::HttpError;
use std::{fmt, time::Duration};

/// Redacted failure from the bounded Binance snapshot service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinanceSnapshotError {
    /// A configuration, subscription or endpoint cannot be admitted.
    InvalidConfig,
    /// An HTTPS REST endpoint requires the additive transport-tls Cargo feature.
    TlsFeatureDisabled,
    /// The service is not connected or has been explicitly terminated.
    NotConnected,
    /// A retained count/byte, ingress, symbol or allocation budget was exceeded.
    Capacity,
    /// A monotonic request generation could not advance without wrapping.
    GenerationExhausted,
    /// Snapshot/depth validation or final publication failed.
    Depth(BinanceDepthError),
    /// A required canonical trade field, exact scale or provider counter is invalid.
    InvalidTrade,
    /// A bounded HTTP request failed without exposing request or response content.
    Http(HttpError),
    /// The REST response status is not accepted by this service.
    HttpStatus(u16),
    /// Retry-After was malformed, unsupported or cannot fit the recovery deadline.
    RetryAfter,
    /// The per-generation HTTP attempt limit was exhausted.
    AttemptsExhausted,
    /// The complete symbol recovery deadline elapsed.
    TimedOut,
    /// Explicit cancellation terminated the service.
    Cancelled,
    /// The WebSocket session failed or could not reconnect.
    WebSocket,
    /// A worker could not start/complete or return its owned endpoint.
    Worker,
}
impl fmt::Display for BinanceSnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Binance snapshot {self:?}")
    }
}
impl std::error::Error for BinanceSnapshotError {}
impl From<BinanceDepthError> for BinanceSnapshotError {
    fn from(error: BinanceDepthError) -> Self {
        Self::Depth(error)
    }
}

/// Per-symbol lifecycle, independent of socket connectivity and other symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinanceSnapshotState {
    /// Waiting for the first captured stream range before requesting REST data.
    WaitingForStream,
    /// Buffered stream input is retained while a single HTTP request is in flight.
    Fetching,
    /// A valid snapshot is retained but a complete bridging replay has not committed.
    AwaitingBridge,
    /// An initial bridge/replay committed and live increments are being applied.
    Ready,
    /// Another bounded HTTP attempt is scheduled; retained input remains private.
    Retrying,
    /// This symbol failed closed; other symbol generations may continue.
    Failed,
}

/// Diagnostics without symbols, endpoints, request targets or payload content.
#[derive(Debug, Clone, Copy)]
pub struct BinanceSnapshotStatus {
    pub(super) generation: u64,
    pub(super) state: BinanceSnapshotState,
    pub(super) attempts: u32,
    pub(super) retained: usize,
    pub(super) last_error: Option<BinanceSnapshotError>,
    pub(super) last_attempt_error: Option<BinanceSnapshotError>,
}
impl BinanceSnapshotStatus {
    /// Returns the owner's monotonic symbol recovery generation. Reconnect,
    /// subscription replacement and a depth gap each invalidate older generations.
    /// This number alone does not identify or authenticate a service owner.
    pub fn generation(self) -> u64 {
        self.generation
    }
    /// Returns the symbol's current lifecycle state.
    pub fn state(self) -> BinanceSnapshotState {
        self.state
    }
    /// Returns HTTP attempts started in this symbol generation.
    pub fn attempts(self) -> u32 {
        self.attempts
    }
    /// Returns retained increments belonging to this symbol generation.
    pub fn retained_messages(self) -> usize {
        self.retained
    }
    /// Returns its most recent redacted failure, including a scheduled retry reason.
    pub fn last_error(self) -> Option<BinanceSnapshotError> {
        self.last_error
    }
    /// Returns the redacted validation/HTTP failure preceding attempt/deadline
    /// exhaustion, so a budget error does not hide TLS, status or framing evidence.
    pub fn last_attempt_error(self) -> Option<BinanceSnapshotError> {
        self.last_attempt_error
    }
}

/// Validated memory, input, HTTP and recovery-scheduling budgets.
#[derive(Debug, Clone, Copy)]
pub struct BinanceSnapshotPolicy {
    pub(super) levels: usize,
    pub(super) payload: usize,
    pub(super) events: usize,
    pub(super) messages: usize,
    pub(super) bytes: usize,
    pub(super) symbols: usize,
    pub(super) ingress: usize,
    pub(super) snapshot_limit: usize,
    pub(super) request_timeout: Duration,
    pub(super) recovery_timeout: Duration,
    pub(super) retry_delay: Duration,
    pub(super) attempts: u32,
}
impl BinanceSnapshotPolicy {
    /// Sets positive bounds: retained levels per side <=65,536, per-message/HTTP
    /// body bytes <=16 MiB, queued events <=65,536, retained increments <=8192,
    /// aggregate retained JSON (increments plus stored snapshots) <=64 MiB and
    /// active symbols <=512. The WebSocket transport additionally caps frame bytes.
    /// Defaults: min(32,messages) input messages/poll, REST limit min(levels,1000), five attempts,
    /// five-second requests, 30-second complete recovery and 250ms retry delay.
    ///
    /// # Errors
    /// Rejects zero/over-limit budgets before allocating or opening connections.
    pub fn new(
        levels: usize,
        payload: usize,
        events: usize,
        messages: usize,
        bytes: usize,
        symbols: usize,
    ) -> Result<Self, BinanceSnapshotError> {
        if levels == 0
            || levels > 65_536
            || payload == 0
            || payload > 16_777_216
            || events == 0
            || events > 65_536
            || messages == 0
            || messages > 8192
            || bytes == 0
            || bytes > 67_108_864
            || symbols == 0
            || symbols > 512
        {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        Ok(Self {
            levels,
            payload,
            events,
            messages,
            bytes,
            symbols,
            ingress: 32.min(messages),
            snapshot_limit: levels.min(1000),
            request_timeout: Duration::from_secs(5),
            recovery_timeout: Duration::from_secs(30),
            retry_delay: Duration::from_millis(250),
            attempts: 5,
        })
    }
    /// Selects the bounded REST depth limit for new snapshot requests.
    /// The limit is 1..=7500 and cannot exceed retained level capacity. REST
    /// default/weights and maximum follow Binance's documented depth endpoint.
    ///
    /// # Errors
    /// Rejects invalid limits without changing the original policy.
    pub fn with_snapshot_limit(mut self, limit: usize) -> Result<Self, BinanceSnapshotError> {
        if limit == 0 || limit > 7500 || limit > self.levels {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        self.snapshot_limit = limit;
        Ok(self)
    }
    /// Sets the bounded count of input messages admitted per poll.
    /// The count is 1..=min(1024,retained messages), avoiding an unbounded batch.
    ///
    /// # Errors
    /// Rejects invalid bounds without changing the original policy.
    pub fn with_ingress_messages(mut self, messages: usize) -> Result<Self, BinanceSnapshotError> {
        if messages == 0 || messages > 1024 || messages > self.messages {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        self.ingress = messages;
        Ok(self)
    }
    /// Sets positive request (<=30s), whole-generation recovery (<=300s), retry
    /// delay (<=30s) and attempt (1..=32) bounds. Request/retry duration must fit
    /// the recovery budget. Polling must continue to drive deadline transitions.
    ///
    /// # Errors
    /// Rejects invalid or inconsistent bounds without changing the original policy.
    pub fn with_timing(
        mut self,
        request: Duration,
        recovery: Duration,
        retry: Duration,
        attempts: u32,
    ) -> Result<Self, BinanceSnapshotError> {
        if request.is_zero()
            || request > Duration::from_secs(30)
            || recovery.is_zero()
            || recovery > Duration::from_secs(300)
            || retry.is_zero()
            || retry > Duration::from_secs(30)
            || request > recovery
            || retry > recovery
            || attempts == 0
            || attempts > 32
        {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        self.request_timeout = request;
        self.recovery_timeout = recovery;
        self.retry_delay = retry;
        self.attempts = attempts;
        Ok(self)
    }
}
