//! Opt-in deterministic inputs, eviction and reductions for native pattern replay.
//!
//! Key declarations and helpers are `PatternReplayError`, `prune`, `reserve_entry`, `reserve_push`.
//! The file is grouped under `crates/of_core/src/analytics/patterns`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
use std::{collections::HashMap, error::Error, fmt, hash::Hash};

/// A guarded pattern update could not be admitted; semantic state is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PatternReplayError {
    /// A trade has negative volume.
    NegativeVolume,
    /// A native counter, level volume or delta difference would overflow.
    ArithmeticOverflow,
    /// Reserving storage needed for the update failed.
    AllocationFailed,
}
impl fmt::Display for PatternReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pattern replay: {self:?}")
    }
}
impl Error for PatternReplayError {}

impl PatternDetector {
    /// Applies a trade with deterministic price-level eviction and guarded arithmetic.
    ///
    /// At capacity, the smallest price key is removed. This opt-in policy differs
    /// from the legacy arbitrary hash eviction. Exchange timestamps keep their
    /// existing meaning; replay book and snapshot times must use the same clock
    /// domain as the original recording. This method saves no readiness evidence.
    ///
    /// # Errors
    /// Rejects negative volume, native update overflow or reservation failure
    /// before changing semantic state. Reservations may grow private capacity.
    pub fn try_on_trade_replay(
        &mut self,
        price: i64,
        size: i64,
        ts_exchange_ns: u64,
        cumulative_delta: i64,
    ) -> Result<(), PatternReplayError> {
        if size < 0 {
            return Err(PatternReplayError::NegativeVolume);
        }
        cumulative_delta
            .checked_sub(self.last_significant_delta_value)
            .and_then(i64::checked_abs)
            .ok_or(PatternReplayError::ArithmeticOverflow)?;
        for map in [&self.level_volume, &self.composite_level_volume] {
            map.get(&price)
                .copied()
                .unwrap_or(0)
                .checked_add(size)
                .ok_or(PatternReplayError::ArithmeticOverflow)?;
        }
        if price == self.prior_price {
            self.price_stall_count
                .checked_add(1)
                .ok_or(PatternReplayError::ArithmeticOverflow)?;
        }
        reserve_entry(&mut self.level_volume, &price)?;
        reserve_entry(&mut self.composite_level_volume, &price)?;
        let start = if self.session_start_ns == 0 {
            ts_exchange_ns
        } else {
            self.session_start_ns
        };
        if ts_exchange_ns.saturating_sub(start) <= 30 * 60 * 1_000_000_000 {
            reserve_push(&mut self.ib_trades, DEFAULT_PATTERN_HISTORY_CAP)?;
        }
        // Reserving unused push slots is conservative and keeps all reservations
        // before the first state mutation; these vectors are bounded to 20 rows.
        reserve_push(&mut self.push_highs, 20)?;
        reserve_push(&mut self.push_lows, 20)?;
        reserve_push(&mut self.push_deltas, 20)?;
        reserve_push(&mut self.push_volumes, 20)?;
        self.on_trade_inner::<true>(price, size, ts_exchange_ns, cumulative_delta);
        Ok(())
    }

    /// Applies a book update using the supplied recorded observation timestamp.
    ///
    /// No wall clock is read. At capacity, each map removes its smallest key
    /// (side then price for side-qualified keys). History age uses the existing
    /// saturating ten-second cutoff. Mixing legacy updates with this path cannot
    /// retroactively make earlier random eviction or wall-clock observations
    /// reproducible; use this path for the complete recording and replay.
    ///
    /// # Errors
    /// Reservation failure preserves semantic state. Private capacity may grow.
    pub fn try_on_book_update_at(
        &mut self,
        side: Side,
        price: i64,
        size: i64,
        observed_at_ns: u64,
    ) -> Result<(), PatternReplayError> {
        if size > 0 {
            let side_key = if side == Side::Bid { 0 } else { 1 };
            let key = (side_key, price);
            let (levels, timestamps, previous) = match side {
                Side::Bid => (
                    &mut self.bid_level_sizes,
                    &mut self.bid_level_timestamps,
                    &mut self.bid_prev_sizes,
                ),
                Side::Ask => (
                    &mut self.ask_level_sizes,
                    &mut self.ask_level_timestamps,
                    &mut self.ask_prev_sizes,
                ),
            };
            if levels.contains_key(&price) {
                reserve_entry(previous, &price)?;
            }
            reserve_entry(levels, &price)?;
            reserve_entry(timestamps, &price)?;
            reserve_entry(&mut self.level_first_seen, &key)?;
            reserve_entry(&mut self.level_last_seen, &key)?;
            reserve_entry(&mut self.level_max_size, &key)?;
            if size > 50_000 {
                match side {
                    Side::Bid => {
                        reserve_push(&mut self.large_bid_prices, DEFAULT_PATTERN_HISTORY_CAP)?
                    }
                    Side::Ask => {
                        reserve_push(&mut self.large_ask_prices, DEFAULT_PATTERN_HISTORY_CAP)?
                    }
                }
            }
            reserve_push(&mut self.recent_levels, DEFAULT_PATTERN_HISTORY_CAP)?;
        }
        self.on_book_update_inner::<true>(side, price, size, observed_at_ns);
        Ok(())
    }

    /// Computes native patterns using an explicit observation time and stable reductions.
    ///
    /// Profile floating-point reductions run in ascending price order, making
    /// results independent of map hash seeds on the same floating-point platform.
    /// No wall clock is read. As with [`Self::snapshot`], callers provide valid
    /// native state and book arithmetic; this does not validate untrusted books.
    /// Timestamps earlier than the last delta observation produce a zero age.
    ///
    /// # Example
    /// ```
    /// use of_core::{BookSnapshot, PatternDetector, Side, SymbolId};
    /// let mut detector = PatternDetector::new();
    /// detector.try_on_trade_replay(100, 10, 1_000, 2_000)?;
    /// detector.try_on_book_update_at(Side::Bid, 100, 20, 1_500)?;
    /// let book = BookSnapshot { symbol: SymbolId { venue: "TEST".into(), symbol: "ABC".into() }, bids: vec![],
    ///     asks: vec![], last_sequence: 1, ts_exchange_ns: 1_000, ts_recv_ns: 1_500 };
    /// assert_eq!(detector.snapshot_at(&book, 1_800).delta_clock_ns, 800);
    /// # Ok::<(), of_core::PatternReplayError>(())
    /// ```
    pub fn snapshot_at(&self, book: &BookSnapshot, observed_at_ns: u64) -> PatternSnapshot {
        let mut prices: Vec<_> = self.level_volume.keys().copied().collect();
        prices.sort_unstable();
        self.snapshot_inner(
            book,
            observed_at_ns,
            prices.into_iter().map(|price| self.level_volume[&price]),
        )
    }
}

pub(super) fn prune<const DETERMINISTIC: bool, K: Eq + Hash + Clone + Ord, V>(
    map: &mut HashMap<K, V>,
    capacity: usize,
) {
    if !DETERMINISTIC {
        prune_hash_map(map, capacity);
        return;
    }
    while map.len() > capacity {
        let Some(key) = map.keys().min().cloned() else {
            break;
        };
        map.remove(&key);
    }
}
fn reserve_entry<K: Eq + Hash, V>(
    map: &mut HashMap<K, V>,
    key: &K,
) -> Result<(), PatternReplayError> {
    if !map.contains_key(key) {
        map.try_reserve(1)
            .map_err(|_| PatternReplayError::AllocationFailed)?;
    }
    Ok(())
}
fn reserve_push<T>(values: &mut Vec<T>, capacity: usize) -> Result<(), PatternReplayError> {
    if values.len() < capacity {
        values
            .try_reserve(1)
            .map_err(|_| PatternReplayError::AllocationFailed)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "testing/replay.rs"]
mod tests;
