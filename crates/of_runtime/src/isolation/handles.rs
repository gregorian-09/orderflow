//! Opaque topology handles retain their runtime owner identity when cloned.
//!
//! Key declarations and helpers are `IsolationSource`, `IsolationPartition`, `IsolationScope`. The
//! file is grouped under `crates/of_runtime/src/isolation` beside `contracts`, `native`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::sync::Arc;

/// A registered source bound to exactly one isolated runtime owner.
/// Clones identify the same source; a numeric diagnostic index cannot reconstruct it.
#[derive(Debug, Clone)]
pub struct IsolationSource {
    pub(super) slot: usize,
    pub(super) context: Arc<()>,
}
impl IsolationSource {
    /// Returns the stable source slot for diagnostics, not reconstruction.
    pub const fn index(&self) -> usize {
        self.slot
    }
}

/// A registered partition bound to one source and runtime owner.
/// An identically named partition in another source is a distinct resource owner.
#[derive(Debug, Clone)]
pub struct IsolationPartition {
    pub(super) slot: usize,
    pub(super) context: Arc<()>,
}
impl IsolationPartition {
    /// Returns the stable partition slot for diagnostics, not reconstruction.
    pub const fn index(&self) -> usize {
        self.slot
    }
}

/// An exact instrument binding below one source and partition.
/// Identical venue/instrument names in another source retain independent state.
#[derive(Debug, Clone)]
pub struct IsolationScope {
    pub(super) slot: usize,
    pub(super) context: Arc<()>,
}
impl IsolationScope {
    /// Returns the stable instrument slot for diagnostics, not reconstruction.
    pub const fn index(&self) -> usize {
        self.slot
    }
}
