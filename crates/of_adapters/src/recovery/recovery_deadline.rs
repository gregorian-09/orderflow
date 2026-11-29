//! Immutable monotonic deadlines for one host-owned recovery attempt.
//!
//! Key declarations and helpers are `RecoveryDeadlineError`, `RecoveryDeadline`. The file is
//! grouped under `crates/of_adapters/src/recovery` beside `recovery`, `rest_snapshot`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::{
    error::Error,
    fmt,
    time::{Duration, Instant},
};

/// Failure configuring or checking a recovery deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecoveryDeadlineError {
    /// A recovery attempt must have a positive time budget.
    ZeroTimeout,
    /// The supplied clock sample precedes the attempt's start.
    ClockBeforeStart,
    /// The attempt reached or exceeded its time budget.
    Expired {
        /// Elapsed monotonic time since the attempt began.
        elapsed: Duration,
        /// Configured maximum duration, inclusive at expiry.
        timeout: Duration,
    },
}

impl fmt::Display for RecoveryDeadlineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroTimeout => formatter.write_str("recovery timeout must be positive"),
            Self::ClockBeforeStart => {
                formatter.write_str("recovery clock sample precedes attempt start")
            }
            Self::Expired { elapsed, timeout } => write!(
                formatter,
                "recovery deadline expired after {elapsed:?} (budget {timeout:?})"
            ),
        }
    }
}

impl Error for RecoveryDeadlineError {}

/// Fixed monotonic time budget for one recovery generation.
///
/// The host supplies the start and subsequent samples from the same monotonic
/// clock. Checks do not reset or extend the deadline on message traffic or
/// snapshot/replay progress. No wall clock, sleeping, timer task, or allocation
/// is involved. Checking a deadline does not schedule future checks; the host
/// must check while idle and before opening readiness. Construct a fresh value
/// when deliberately starting a new recovery attempt.
///
/// # Example
/// ```
/// use std::time::{Duration, Instant};
/// use of_adapters::{RecoveryDeadline, RecoveryDeadlineError};
/// let start = Instant::now();
/// let deadline = RecoveryDeadline::new(start, Duration::from_secs(2))?;
/// deadline.check(start + Duration::from_secs(1))?;
/// assert!(matches!(deadline.check(start + Duration::from_secs(2)),
///     Err(RecoveryDeadlineError::Expired { .. })));
/// # Ok::<(), RecoveryDeadlineError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryDeadline {
    started_at: Instant,
    timeout: Duration,
}

impl RecoveryDeadline {
    /// Starts a deadline with a fixed positive duration budget.
    ///
    /// No absolute end-time addition is performed, so even a very large
    /// duration does not overflow the platform's `Instant` representation.
    ///
    /// # Errors
    /// Returns [`RecoveryDeadlineError::ZeroTimeout`] for a zero budget.
    pub const fn new(
        started_at: Instant,
        timeout: Duration,
    ) -> Result<Self, RecoveryDeadlineError> {
        if timeout.is_zero() {
            return Err(RecoveryDeadlineError::ZeroTimeout);
        }
        Ok(Self {
            started_at,
            timeout,
        })
    }

    /// Returns the monotonic start of this recovery attempt.
    pub const fn started_at(self) -> Instant {
        self.started_at
    }

    /// Returns the configured duration budget.
    pub const fn timeout(self) -> Duration {
        self.timeout
    }

    /// Checks the fixed deadline without mutating it.
    ///
    /// # Errors
    /// Returns [`RecoveryDeadlineError::ClockBeforeStart`] for a sample before
    /// the start, or [`RecoveryDeadlineError::Expired`] when elapsed time is
    /// greater than or equal to the budget. Samples need not arrive in order,
    /// but must not precede the start. No previous clock sample is retained.
    pub fn check(&self, now: Instant) -> Result<(), RecoveryDeadlineError> {
        let elapsed = now
            .checked_duration_since(self.started_at)
            .ok_or(RecoveryDeadlineError::ClockBeforeStart)?;
        if elapsed >= self.timeout {
            return Err(RecoveryDeadlineError::Expired {
                elapsed,
                timeout: self.timeout,
            });
        }
        Ok(())
    }
}
