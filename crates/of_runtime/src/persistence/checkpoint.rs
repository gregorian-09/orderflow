//! Runtime coordination types for durable market-data checkpoints.
//!
//! Key declarations and helpers are `RuntimeCheckpointReport`. The file is grouped under
//! `crates/of_runtime/src/persistence`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use of_persist::{MarketDataCheckpointManifest, MarketDataWalSequence};

/// Result of saving a runtime-coordinated market-data checkpoint.
///
/// The report identifies the checkpoint manifest written by
/// [`of_persist::FileMarketDataCheckpointStore`] and records whether an
/// engine-owned normalized WAL was flushed before the checkpoint was saved.
/// A report with `persistence_flushed == false` is valid when the engine has no
/// runtime-owned normalized WAL; in that case the caller-provided WAL anchor
/// is preserved and the checkpoint is still atomically stored.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RuntimeCheckpointReport {
    /// Persisted checkpoint manifest, including its assigned id and path.
    pub manifest: MarketDataCheckpointManifest,
    /// WAL sequence represented by the persisted checkpoint.
    pub wal_sequence: MarketDataWalSequence,
    /// True when an engine-owned normalized WAL was flushed before saving.
    pub persistence_flushed: bool,
}

impl RuntimeCheckpointReport {
    /// Creates a report from a persisted manifest and durability result.
    pub(crate) fn new(manifest: MarketDataCheckpointManifest, persistence_flushed: bool) -> Self {
        Self {
            wal_sequence: manifest.wal_sequence,
            manifest,
            persistence_flushed,
        }
    }
}
