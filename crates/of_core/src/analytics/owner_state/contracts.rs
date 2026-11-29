//! Bounded native-owner frames and transactional decode accounting.
//!
//! Key declarations and helpers are `ANALYTICS_OWNER_STATE_SCHEMA_VERSION`,
//! `AnalyticsOwnerStateError`, `AnalyticsOwnerStateLimits`, `AnalyticsOwnerStateBudget`. The file
//! is grouped under `crates/of_core/src/analytics/owner_state` beside `codec`, `configuration`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

/// Current format version for auxiliary analytics owner state.
pub const ANALYTICS_OWNER_STATE_SCHEMA_VERSION: u16 = 1;

/// Native owner checkpoint framing, budget or invariant failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnalyticsOwnerStateError {
    /// Header, field encoding or complete-frame boundary is invalid.
    InvalidFormat,
    /// The frame schema is not supported.
    UnsupportedVersion,
    /// This build does not recognize the saved owner kind.
    UnsupportedOwner,
    /// The requested concrete owner differs from the saved owner kind.
    WrongOwner,
    /// An encoded, collection, configuration or accounted allocation bound failed.
    Capacity,
    /// A fallible allocation reservation failed.
    AllocationFailed,
    /// Native parallel histories or configuration/data invariants are inconsistent.
    InvalidState,
}
impl fmt::Display for AnalyticsOwnerStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "analytics owner state: {self:?}")
    }
}
impl Error for AnalyticsOwnerStateError {}

/// Validated per-frame and aggregate native-state storage bounds.
/// Encoded bytes are bounded separately from accounted decoded/scratch storage.
/// Accounting excludes allocator bookkeeping and the caller's input frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalyticsOwnerStateLimits {
    pub(crate) bytes: usize,
    pub(crate) items: usize,
    pub(crate) heap: usize,
}
impl AnalyticsOwnerStateLimits {
    /// Validates encoded bytes, aggregate collection rows and accounted heap bytes.
    ///
    /// # Errors
    /// Rejects encoded bounds outside 16..=256 MiB, zero or more than 1,048,576
    /// rows, or heap bounds outside 1..=1 GiB. Configured windows share the row cap.
    pub fn new(bytes: usize, items: usize, heap: usize) -> Result<Self, AnalyticsOwnerStateError> {
        if !(16..=268_435_456).contains(&bytes)
            || !(1..=1_048_576).contains(&items)
            || !(1..=1_073_741_824).contains(&heap)
        {
            return Err(AnalyticsOwnerStateError::Capacity);
        }
        Ok(Self { bytes, items, heap })
    }
}
impl Default for AnalyticsOwnerStateLimits {
    fn default() -> Self {
        Self {
            bytes: 16_777_216,
            items: 1_048_576,
            heap: 67_108_864,
        }
    }
}

/// Shared accounting across multiple independently decoded native owners.
/// A failed typed restoration preserves this budget, as well as the receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalyticsOwnerStateBudget {
    pub(crate) limits: AnalyticsOwnerStateLimits,
    pub(crate) items: usize,
    pub(crate) heap: usize,
}
impl AnalyticsOwnerStateBudget {
    /// Starts unused accounting under validated bounds.
    pub const fn new(limits: AnalyticsOwnerStateLimits) -> Self {
        Self {
            limits,
            items: 0,
            heap: 0,
        }
    }
    /// Returns aggregate collection rows admitted by successful restorations.
    pub const fn used_items(&self) -> usize {
        self.items
    }
    /// Returns accounted decoded storage and temporary map-index bytes.
    pub const fn used_heap_bytes(&self) -> usize {
        self.heap
    }
    /// Charges externally composed native storage against the shared budget.
    ///
    /// Hosts can account for book rows, strings and framing scratch alongside
    /// typed owners without resetting aggregate accounting. Charges are
    /// conservative and are not refunded when temporary storage is dropped.
    ///
    /// # Errors
    /// Returns a capacity error without changing either counter on overflow or
    /// when the combined row/heap charge exceeds the configured bounds.
    pub fn try_charge(
        &mut self,
        rows: usize,
        heap_bytes: usize,
    ) -> Result<(), AnalyticsOwnerStateError> {
        let mut candidate = *self;
        candidate.claim_items(rows)?;
        candidate.claim_heap(heap_bytes)?;
        *self = candidate;
        Ok(())
    }
    pub(crate) fn claim_items(&mut self, count: usize) -> Result<(), AnalyticsOwnerStateError> {
        let next = self
            .items
            .checked_add(count)
            .ok_or(AnalyticsOwnerStateError::Capacity)?;
        if next > self.limits.items {
            return Err(AnalyticsOwnerStateError::Capacity);
        }
        self.items = next;
        Ok(())
    }
    pub(crate) fn claim_heap(&mut self, bytes: usize) -> Result<(), AnalyticsOwnerStateError> {
        let next = self
            .heap
            .checked_add(bytes)
            .ok_or(AnalyticsOwnerStateError::Capacity)?;
        if next > self.limits.heap {
            return Err(AnalyticsOwnerStateError::Capacity);
        }
        self.heap = next;
        Ok(())
    }
}
