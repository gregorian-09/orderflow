//! Runtime clock sources used for supervision and deterministic tests.
//!
//! Key declarations and helpers are `RuntimeClock`, `SystemRuntimeClock`, `ManualRuntimeClock`. The
//! file is grouped under `crates/of_runtime/src/engine` beside `engine`, `engine_core`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Clock source used by [`crate::Engine`] for runtime timing decisions.
///
/// Implementations must return a nondecreasing nanosecond value. The default
/// [`SystemRuntimeClock`] returns Unix-epoch nanoseconds for compatibility with
/// existing health and stale-feed payloads. A host can inject a monotonic or
/// virtual source when it owns the surrounding time model.
pub trait RuntimeClock: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe {
    /// Returns the current runtime time in nanoseconds.
    fn now_ns(&self) -> u64;
}

/// Production clock backed by the operating system wall clock.
#[derive(Debug)]
pub struct SystemRuntimeClock {
    last_ns: AtomicU64,
}

impl Default for SystemRuntimeClock {
    fn default() -> Self {
        Self {
            last_ns: AtomicU64::new(0),
        }
    }
}

impl SystemRuntimeClock {
    /// Creates a production clock with no prior observation.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RuntimeClock for SystemRuntimeClock {
    fn now_ns(&self) -> u64 {
        let observed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos().min(u128::from(u64::MAX)) as u64)
            .unwrap_or(0);
        self.last_ns.fetch_max(observed, Ordering::AcqRel);
        self.last_ns.load(Ordering::Acquire)
    }
}

/// Atomic virtual clock for deterministic replay and supervision tests.
///
/// Clones share the same counter, so a test harness can advance time while the
/// engine retains its own clock handle. Advancing the clock never sleeps and
/// does not take a mutex.
#[derive(Debug, Clone)]
pub struct ManualRuntimeClock {
    now_ns: Arc<AtomicU64>,
}

impl ManualRuntimeClock {
    /// Creates a virtual clock at `now_ns`.
    pub fn new(now_ns: u64) -> Self {
        Self {
            now_ns: Arc::new(AtomicU64::new(now_ns)),
        }
    }

    /// Advances the virtual clock to at least an absolute nanosecond value.
    pub fn set_now_ns(&self, now_ns: u64) {
        self.now_ns.fetch_max(now_ns, Ordering::AcqRel);
    }

    /// Advances the virtual clock and returns its new value.
    #[allow(
        deprecated,
        reason = "try_update requires Rust 1.95, above the crate's Rust 1.88 MSRV"
    )]
    pub fn advance_ns(&self, delta_ns: u64) -> u64 {
        self.now_ns
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |current| {
                Some(current.saturating_add(delta_ns))
            })
            .map(|previous| previous.saturating_add(delta_ns))
            .unwrap_or(u64::MAX)
    }
}

impl RuntimeClock for ManualRuntimeClock {
    fn now_ns(&self) -> u64 {
        self.now_ns.load(Ordering::Acquire)
    }
}
