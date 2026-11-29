//! Public contracts for complete native runtime checkpoint staging.
//!
//! Key declarations and helpers are `RUNTIME_CHECKPOINT_SCHEMA_VERSION`, `RuntimeRestoreError`,
//! `RuntimeCheckpointLimits`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `codec`, `domain_wire`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

/// Current complete native runtime state format.
pub const RUNTIME_CHECKPOINT_SCHEMA_VERSION: u16 = 1;

/// Checkpoint validation, bounded reconstruction or publication failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeRestoreError {
    /// Framing, field encoding or native state is invalid.
    InvalidState,
    /// The runtime checkpoint schema is unsupported.
    UnsupportedVersion,
    /// State integrity does not match its saved SHA-256 digest.
    Integrity,
    /// Exact host deployment/profile identity differs.
    Identity,
    /// Effective engine, native signal or analytics configuration differs.
    Configuration,
    /// A storage, symbol, collection or replay-work budget was exceeded.
    Capacity,
    /// A fallible allocation reservation failed.
    AllocationFailed,
    /// Checkpoint support was not configured before the first domain event.
    NotConfigured,
    /// Tickbar history cannot be retained or reconstructed under this build/policy.
    Tickbar,
    /// A WAL anchor, target or contiguous replay sequence is invalid.
    WalAnchor,
    /// A bounded WAL file snapshot failed I/O, framing or integrity validation.
    WalRead,
    /// Replay contains an unsupported, malformed or quality-blocked event.
    Replay,
    /// Native processing panicked while staging an isolated candidate.
    CandidatePanic,
    /// A prepared plan belongs to another engine or an earlier state revision.
    StalePlan,
    /// Publication requires an active engine in recovery with clean quality state.
    NotRecovering,
}
impl fmt::Display for RuntimeRestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runtime checkpoint: {self:?}")
    }
}
impl Error for RuntimeRestoreError {}

/// Bounded runtime frame, symbol, row, allocation and replay-work policy.
/// Counts cover the complete checkpoint; native owner windows share the row cap.
/// Heap accounting conservatively charges reconstructed owners, configured
/// windows, candidate scratch space and replay growth. It excludes caller-owned
/// input, encoded frames, the existing live engine and allocator overhead; it is
/// not an operating-system resident-memory limit. Conservative preflight can
/// reject work whose actual allocation would fit. Live per-scope ingress quotas
/// are a separate policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeCheckpointLimits {
    pub(super) bytes: usize,
    pub(super) symbols: usize,
    pub(super) rows: usize,
    pub(super) heap: usize,
    pub(super) replay: usize,
    pub(super) tickbar_ticks: usize,
    pub(super) wal_files: usize,
}
impl RuntimeCheckpointLimits {
    /// Validates encoded bytes, unique symbols, aggregate rows, heap and replay events.
    ///
    /// # Errors
    /// Rejects bytes outside 256..=256 MiB, symbols outside 1..=4096, rows outside
    /// 1..=1,048,576, heap outside 1..=1 GiB or replay counts above 1,048,576.
    pub fn new(
        bytes: usize,
        symbols: usize,
        rows: usize,
        heap: usize,
        replay: usize,
    ) -> Result<Self, RuntimeRestoreError> {
        if !(256..=268_435_456).contains(&bytes)
            || !(1..=4096).contains(&symbols)
            || !(1..=1_048_576).contains(&rows)
            || !(1..=1_073_741_824).contains(&heap)
            || replay > 1_048_576
        {
            return Err(RuntimeRestoreError::Capacity);
        }
        Ok(Self {
            bytes,
            symbols,
            rows,
            heap,
            replay,
            tickbar_ticks: rows.min(16_384),
            wal_files: 256,
        })
    }
    /// Bounds the number of validated WAL segment snapshots in one preparation.
    ///
    /// # Errors
    /// Rejects zero or more than 4096 files.
    pub fn with_wal_file_limit(mut self, files: usize) -> Result<Self, RuntimeRestoreError> {
        if !(1..=4096).contains(&files) {
            return Err(RuntimeRestoreError::Capacity);
        }
        self.wal_files = files;
        Ok(self)
    }
    /// Sets the retained tick limit per native tickbar owner.
    ///
    /// # Errors
    /// Rejects zero or values larger than the aggregate row limit.
    pub fn with_tickbar_tick_limit(mut self, ticks: usize) -> Result<Self, RuntimeRestoreError> {
        if ticks == 0 || ticks > self.rows {
            return Err(RuntimeRestoreError::Capacity);
        }
        self.tickbar_ticks = ticks;
        Ok(self)
    }
}
impl Default for RuntimeCheckpointLimits {
    fn default() -> Self {
        Self {
            bytes: 16_777_216,
            symbols: 1024,
            rows: 1_048_576,
            heap: 268_435_456,
            replay: 100_000,
            tickbar_ticks: 16_384,
            wal_files: 256,
        }
    }
}
