//! Owner-bound accepted-book images for downstream atomic recovery publication.
//!
//! Key declarations and helpers are `BinanceRecoveryImage`. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_core::BookSnapshot;
use std::sync::Arc;

/// Immutable accepted book bound to one service and symbol recovery generation.
/// This is a book-only image, not recovered trade history or metadata permission.
/// Revalidate immediately before downstream publication while exclusively owning
/// the service. Any intervening committed book update makes the image obsolete.
#[derive(Debug, Clone)]
pub struct BinanceRecoveryImage {
    context: Arc<()>,
    generation: u64,
    book: BookSnapshot,
}
impl BinanceRecoveryImage {
    /// Returns the actual accepted provider book, including its sequence and times.
    pub fn book(&self) -> &BookSnapshot {
        &self.book
    }
    /// Returns the service's symbol recovery generation represented by this image.
    pub fn generation(&self) -> u64 {
        self.generation
    }
}
impl BinanceSnapshotAdapter {
    /// Iterates fixed active subscription identities without allocating or polling.
    pub fn recovery_symbols(&self) -> impl ExactSizeIterator<Item = &SymbolId> {
        self.slots.iter().map(|slot| &slot.symbol)
    }
    /// Copies a current registered symbol/depth request for scoped recovery restart.
    /// Returns none for unregistered or already removed subscriptions.
    pub fn recovery_subscription(&self, symbol: &SymbolId) -> Option<SubscribeReq> {
        self.snapshot_status(symbol)?;
        Some(SubscribeReq {
            symbol: symbol.clone(),
            depth_levels: *self.inner.subscribed.get(symbol)?,
        })
    }
    /// Captures the complete current projected book only after REST/stream recovery.
    /// The image retains exact owner identity and generation; stale diagnostic
    /// books cannot be captured as live recovery evidence. Allocation is bounded
    /// by the configured subscription depth. No HTTP or polling is performed.
    pub fn recovery_image(&self, symbol: &SymbolId) -> Option<BinanceRecoveryImage> {
        if !self.depth_ready(symbol) || !self.health().connected {
            return None;
        }
        Some(BinanceRecoveryImage {
            context: Arc::clone(&self.context),
            generation: self.snapshot_status(symbol)?.generation(),
            book: self.projected_image(symbol)?,
        })
    }
    /// Checks exact owner, symbol generation, ready transport and accepted book.
    /// This grants no consumer permission. Keep exclusive service ownership from
    /// this check through downstream publication; polling can obsolete the image.
    pub fn validates_recovery_image(&self, image: &BinanceRecoveryImage) -> bool {
        Arc::ptr_eq(&self.context, &image.context)
            && self.depth_ready(&image.book.symbol)
            && self.health().connected
            && self
                .snapshot_status(&image.book.symbol)
                .is_some_and(|s| s.generation() == image.generation)
            && self.projected_image(&image.book.symbol).as_ref() == Some(&image.book)
    }
    fn projected_image(&self, symbol: &SymbolId) -> Option<BookSnapshot> {
        self.inner
            .reconciled_depth_image(symbol, usize::from(*self.inner.subscribed.get(symbol)?))
    }
}
