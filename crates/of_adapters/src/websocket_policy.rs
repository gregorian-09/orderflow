//! Bounded WebSocket connection-lifetime and control-plane policy.
//!
//! This module intentionally does not own a socket. It provides the small
//! deterministic state machine that a synchronous or asynchronous transport
//! can use to avoid provider connection-lifetime, control-message, and stream
//! limits. Network I/O, ping-frame handling, credentials, and reconnect
//! scheduling remain transport or adapter responsibilities.

use std::error::Error;
use std::fmt;
use std::time::{Duration, Instant};

/// Provider limits applied to one WebSocket session.
///
/// `max_control_messages_per_second` counts application control messages such
/// as subscribe and unsubscribe commands. It is deliberately separate from
/// normalized market-data messages. A host should choose a limit below the
/// provider's documented ceiling when the provider also counts protocol
/// ping/pong traffic in the same budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebSocketPolicy {
    max_connection_age: Duration,
    max_control_messages_per_second: u32,
    max_streams: usize,
}

impl WebSocketPolicy {
    /// Creates a policy after validating all limits.
    ///
    /// # Errors
    /// Returns [`WebSocketPolicyError::ZeroConnectionAge`],
    /// [`WebSocketPolicyError::ZeroControlRate`], or
    /// [`WebSocketPolicyError::ZeroStreamLimit`] when a limit is zero.
    pub const fn new(
        max_connection_age: Duration,
        max_control_messages_per_second: u32,
        max_streams: usize,
    ) -> Result<Self, WebSocketPolicyError> {
        if max_connection_age.is_zero() {
            return Err(WebSocketPolicyError::ZeroConnectionAge);
        }
        if max_control_messages_per_second == 0 {
            return Err(WebSocketPolicyError::ZeroControlRate);
        }
        if max_streams == 0 {
            return Err(WebSocketPolicyError::ZeroStreamLimit);
        }
        Ok(Self {
            max_connection_age,
            max_control_messages_per_second,
            max_streams,
        })
    }

    /// Returns a conservative policy for Binance Spot market streams.
    ///
    /// The connection is rotated ten minutes before the documented 24-hour
    /// lifetime. Four application control messages per second leave headroom
    /// below the documented five incoming messages per second, and the stream
    /// limit matches the documented 1,024-stream ceiling.
    pub const fn binance_spot() -> Self {
        Self {
            max_connection_age: Duration::from_secs(23 * 60 * 60 + 50 * 60),
            max_control_messages_per_second: 4,
            max_streams: 1024,
        }
    }

    /// Returns the maximum age of one connection.
    pub const fn max_connection_age(self) -> Duration {
        self.max_connection_age
    }

    /// Returns the maximum number of admitted application control messages in
    /// one rolling one-second window.
    pub const fn max_control_messages_per_second(self) -> u32 {
        self.max_control_messages_per_second
    }

    /// Returns the maximum number of provider streams on one connection.
    pub const fn max_streams(self) -> usize {
        self.max_streams
    }
}

/// Configuration failure for [`WebSocketPolicy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketPolicyError {
    /// A connection lifetime must be positive.
    ZeroConnectionAge,
    /// A control-message rate must be positive.
    ZeroControlRate,
    /// A provider stream limit must be positive.
    ZeroStreamLimit,
    /// The session must be connected before a control message can be admitted.
    NotConnected,
    /// The connection has reached its planned rotation age.
    ConnectionRotationDue {
        /// Current connection age in milliseconds.
        age_ms: u64,
        /// Configured maximum age in milliseconds.
        max_age_ms: u64,
    },
    /// The control-message window is full.
    ControlRateLimited {
        /// Milliseconds until a new control message can be admitted.
        retry_after_ms: u64,
    },
    /// Adding the requested streams would exceed the provider limit.
    StreamLimitExceeded {
        /// Current active stream count.
        active: usize,
        /// Requested additional streams.
        requested: usize,
        /// Configured maximum stream count.
        max: usize,
    },
}

impl fmt::Display for WebSocketPolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroConnectionAge => write!(f, "websocket connection age must be positive"),
            Self::ZeroControlRate => {
                write!(f, "websocket control-message rate must be positive")
            }
            Self::ZeroStreamLimit => write!(f, "websocket stream limit must be positive"),
            Self::NotConnected => write!(f, "websocket policy session is not connected"),
            Self::ConnectionRotationDue { age_ms, max_age_ms } => write!(
                f,
                "websocket connection rotation is due at age {age_ms}ms (limit {max_age_ms}ms)"
            ),
            Self::ControlRateLimited { retry_after_ms } => write!(
                f,
                "websocket control-message rate is limited; retry after {retry_after_ms}ms"
            ),
            Self::StreamLimitExceeded {
                active,
                requested,
                max,
            } => write!(
                f,
                "websocket stream limit exceeded: active={active}, requested={requested}, max={max}"
            ),
        }
    }
}

impl Error for WebSocketPolicyError {}

/// Runtime state for one [`WebSocketPolicy`] session.
///
/// The state uses caller-supplied [`Instant`] values so tests and synchronous
/// poll loops can make time decisions without sleeping. It stores counters and
/// timestamps only; it never allocates, locks, or performs I/O.
#[derive(Debug, Clone, Copy)]
pub struct WebSocketPolicyState {
    policy: WebSocketPolicy,
    connected_at: Option<Instant>,
    control_window_started_at: Option<Instant>,
    control_messages_in_window: u32,
    active_streams: usize,
}

impl WebSocketPolicyState {
    /// Creates disconnected policy state.
    pub const fn new(policy: WebSocketPolicy) -> Self {
        Self {
            policy,
            connected_at: None,
            control_window_started_at: None,
            control_messages_in_window: 0,
            active_streams: 0,
        }
    }

    /// Returns the configured policy.
    pub const fn policy(&self) -> WebSocketPolicy {
        self.policy
    }

    /// Replaces the policy without changing connection or stream state.
    pub const fn set_policy(&mut self, policy: WebSocketPolicy) {
        self.policy = policy;
    }

    /// Marks the start of a new connection and clears its control budget.
    pub const fn connected(&mut self, at: Instant) {
        self.connected_at = Some(at);
        self.control_window_started_at = Some(at);
        self.control_messages_in_window = 0;
        self.active_streams = 0;
    }

    /// Marks the session disconnected and clears active stream accounting.
    pub const fn disconnected(&mut self) {
        self.connected_at = None;
        self.control_window_started_at = None;
        self.control_messages_in_window = 0;
        self.active_streams = 0;
    }

    /// Returns the connection age at `now`, when connected.
    pub fn connection_age(&self, now: Instant) -> Option<Duration> {
        self.connected_at
            .map(|started| now.saturating_duration_since(started))
    }

    /// Returns whether the connection should be rotated before the provider's
    /// hard lifetime is reached.
    pub fn rotation_due(&self, now: Instant) -> bool {
        self.connection_age(now)
            .is_some_and(|age| age >= self.policy.max_connection_age)
    }

    /// Returns the current active provider stream count.
    pub const fn active_streams(&self) -> usize {
        self.active_streams
    }

    /// Admits one application control message into the current rate window.
    pub fn admit_control(&mut self, now: Instant) -> Result<(), WebSocketPolicyError> {
        self.ensure_admissible(now)?;
        self.control_messages_in_window = self.control_messages_in_window.saturating_add(1);
        Ok(())
    }

    /// Admits a control message and reserves `additional` provider streams.
    pub fn reserve_streams(
        &mut self,
        now: Instant,
        additional: usize,
    ) -> Result<(), WebSocketPolicyError> {
        self.ensure_admissible(now)?;
        if self.active_streams.saturating_add(additional) > self.policy.max_streams {
            return Err(WebSocketPolicyError::StreamLimitExceeded {
                active: self.active_streams,
                requested: additional,
                max: self.policy.max_streams,
            });
        }
        self.control_messages_in_window = self.control_messages_in_window.saturating_add(1);
        self.active_streams = self.active_streams.saturating_add(additional);
        Ok(())
    }

    /// Admits a control message and releases up to `released` streams.
    pub fn release_streams(
        &mut self,
        now: Instant,
        released: usize,
    ) -> Result<(), WebSocketPolicyError> {
        self.ensure_admissible(now)?;
        self.control_messages_in_window = self.control_messages_in_window.saturating_add(1);
        self.active_streams = self.active_streams.saturating_sub(released);
        Ok(())
    }

    fn ensure_admissible(&mut self, now: Instant) -> Result<(), WebSocketPolicyError> {
        let Some(connected_at) = self.connected_at else {
            return Err(WebSocketPolicyError::NotConnected);
        };
        let age = now.saturating_duration_since(connected_at);
        if age >= self.policy.max_connection_age {
            return Err(WebSocketPolicyError::ConnectionRotationDue {
                age_ms: duration_ms(age),
                max_age_ms: duration_ms(self.policy.max_connection_age),
            });
        }

        let window_started = self.control_window_started_at.get_or_insert(now);
        let elapsed = now.saturating_duration_since(*window_started);
        if elapsed >= Duration::from_secs(1) {
            *window_started = now;
            self.control_messages_in_window = 0;
        }
        if self.control_messages_in_window >= self.policy.max_control_messages_per_second {
            let retry_after = Duration::from_secs(1).saturating_sub(elapsed);
            return Err(WebSocketPolicyError::ControlRateLimited {
                retry_after_ms: duration_ms(retry_after),
            });
        }
        Ok(())
    }
}

fn duration_ms(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_limits() {
        let age = Duration::from_secs(1);
        assert_eq!(
            WebSocketPolicy::new(Duration::ZERO, 1, 1),
            Err(WebSocketPolicyError::ZeroConnectionAge)
        );
        assert_eq!(
            WebSocketPolicy::new(age, 0, 1),
            Err(WebSocketPolicyError::ZeroControlRate)
        );
        assert_eq!(
            WebSocketPolicy::new(age, 1, 0),
            Err(WebSocketPolicyError::ZeroStreamLimit)
        );
    }

    #[test]
    fn enforces_control_rate_and_resets_window() {
        let policy = WebSocketPolicy::new(Duration::from_secs(60), 2, 4).unwrap();
        let start = Instant::now();
        let mut state = WebSocketPolicyState::new(policy);
        state.connected(start);
        state.admit_control(start).unwrap();
        state.admit_control(start).unwrap();
        assert!(matches!(
            state.admit_control(start),
            Err(WebSocketPolicyError::ControlRateLimited { .. })
        ));
        state.admit_control(start + Duration::from_secs(1)).unwrap();
    }

    #[test]
    fn rotates_before_connection_lifetime_and_bounds_streams() {
        let policy = WebSocketPolicy::new(Duration::from_secs(10), 4, 2).unwrap();
        let start = Instant::now();
        let mut state = WebSocketPolicyState::new(policy);
        state.connected(start);
        state.reserve_streams(start, 2).unwrap();
        assert_eq!(state.active_streams(), 2);
        assert!(matches!(
            state.reserve_streams(start, 1),
            Err(WebSocketPolicyError::StreamLimitExceeded { .. })
        ));
        assert!(state.rotation_due(start + Duration::from_secs(10)));
        assert!(matches!(
            state.admit_control(start + Duration::from_secs(10)),
            Err(WebSocketPolicyError::ConnectionRotationDue { .. })
        ));
    }

    #[test]
    fn disconnect_clears_session_accounting() {
        let policy = WebSocketPolicy::binance_spot();
        let start = Instant::now();
        let mut state = WebSocketPolicyState::new(policy);
        state.connected(start);
        state.reserve_streams(start, 2).unwrap();
        state.disconnected();
        assert_eq!(state.active_streams(), 0);
        assert_eq!(state.connection_age(start), None);
        assert!(matches!(
            state.admit_control(start),
            Err(WebSocketPolicyError::NotConnected)
        ));
    }
}
