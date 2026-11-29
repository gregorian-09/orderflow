//! Price aggregation and rank replacement, including hidden-level promotion.
//!
//! Key declarations and helpers are `compare`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer` beside `publication`, `tests`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::ItchOrder;
use std::cmp::Ordering;
fn compare(a: &Level, b: &Level) -> Ordering {
    a.mapping
        .cmp(&b.mapping)
        .then(a.side.cmp(&b.side))
        .then_with(|| {
            if a.side == 0 {
                b.quote.price.cmp(&a.quote.price)
            } else {
                a.quote.price.cmp(&b.quote.price)
            }
        })
}
impl Normalizer {
    pub(in crate::itch_bridge) fn baseline(
        &mut self,
        book: &ItchOrderBook,
    ) -> Result<(), ItchNormalizationError> {
        self.levels.clear();
        for order in book.iter() {
            let Some(index) = self.mapping(order.stock_locate)? else {
                self.staged_status.unmapped_orders += 1;
                continue;
            };
            self.stock(index, &order.stock)?;
            if self.instruments[index].depth == 0 {
                continue;
            }
            let level = self.level(index, order)?;
            if self.levels.len() == self.levels.capacity() {
                return Err(ItchNormalizationError::Capacity);
            }
            self.levels.push(level);
        }
        self.levels.sort_unstable_by(compare);
        let mut write = 0usize;
        for read in 0..self.levels.len() {
            let value = self.levels[read];
            if write != 0 && compare(&self.levels[write - 1], &value) == Ordering::Equal {
                self.levels[write - 1].quote.size = self.levels[write - 1]
                    .quote
                    .size
                    .checked_add(value.quote.size)
                    .ok_or(ItchNormalizationError::Overflow)?;
            } else {
                self.levels[write] = value;
                write += 1;
            }
        }
        self.levels.truncate(write);
        let commit = self.commit.ok_or(ItchNormalizationError::Configuration)?;
        for index in 0..self.instruments.len() {
            self.emit_quotes(index, commit.snapshot, 0, commit.received_ns)?;
            if let Some(evidence) = &mut self.evidence {
                let instrument = &self.instruments[index];
                for side in 0..2 {
                    evidence.books[index].candidate[side].clone_from(&instrument.staged[side]);
                }
            }
        }
        if let Some(evidence) = &mut self.evidence {
            evidence.candidate_baseline_events = self.events.len();
        }
        Ok(())
    }
    fn level(&self, index: usize, order: &ItchOrder) -> Result<Level, ItchNormalizationError> {
        self.stock(index, &order.stock)?;
        if order.stock_locate != self.config.mappings[index].locate {
            return Err(ItchNormalizationError::SymbolMismatch(order.stock_locate));
        }
        let side = match order.side() {
            Some(crate::ItchOrderSide::Buy) => 0,
            Some(crate::ItchOrderSide::Sell) => 1,
            _ => return Err(ItchNormalizationError::InvalidTrade),
        };
        let mapping = &self.config.mappings[index];
        Ok(Level {
            mapping: index,
            side,
            quote: Quote {
                price: Self::scaled(u64::from(order.price), 10_000, mapping.price)?,
                size: Self::scaled(u64::from(order.shares), 1, mapping.quantity)?,
            },
        })
    }
    pub(super) fn change_order(
        &mut self,
        index: usize,
        order: &ItchOrder,
        add: bool,
    ) -> Result<(), ItchNormalizationError> {
        let level = self.level(index, order)?;
        match self
            .levels
            .binary_search_by(|existing| compare(existing, &level))
        {
            Ok(position) => {
                let old = self.levels[position].quote.size;
                let size = if add {
                    old.checked_add(level.quote.size)
                } else {
                    old.checked_sub(level.quote.size)
                }
                .filter(|size| *size >= 0)
                .ok_or(ItchNormalizationError::Overflow)?;
                if size == 0 {
                    self.levels.remove(position);
                } else {
                    self.levels[position].quote.size = size;
                }
            }
            Err(position) if add => {
                if self.levels.len() == self.levels.capacity() {
                    return Err(ItchNormalizationError::Capacity);
                }
                self.levels.insert(position, level);
            }
            Err(_) => return Err(ItchNormalizationError::InvalidTrade),
        }
        Ok(())
    }
    pub(super) fn emit_quotes(
        &mut self,
        index: usize,
        sequence: u64,
        exchange: u64,
        receive: u64,
    ) -> Result<(), ItchNormalizationError> {
        let depth = usize::from(self.instruments[index].depth);
        for side in 0..2 {
            self.quote_scratch.clear();
            self.quote_scratch.extend(
                self.levels
                    .iter()
                    .filter(|level| level.mapping == index && level.side == side)
                    .take(depth)
                    .map(|level| level.quote),
            );
            let old_len = self.instruments[index].staged[side].len();
            let new_len = self.quote_scratch.len();
            for rank in 0..old_len.max(new_len) {
                let old = self.instruments[index].staged[side].get(rank).copied();
                let new = self.quote_scratch.get(rank).copied();
                if old == new {
                    continue;
                }
                let (quote, action) = match new {
                    Some(quote) => (quote, BookAction::Upsert),
                    None => (
                        Quote {
                            price: old.ok_or(ItchNormalizationError::InvalidTrade)?.price,
                            size: 0,
                        },
                        BookAction::Delete,
                    ),
                };
                self.event(RawEvent::Book(BookUpdate {
                    symbol: self.config.mappings[index].symbol.clone(),
                    side: if side == 0 { Side::Bid } else { Side::Ask },
                    level: rank as u16,
                    price: quote.price,
                    size: quote.size,
                    action,
                    sequence,
                    ts_exchange_ns: exchange,
                    ts_recv_ns: receive,
                }))?;
            }
            self.instruments[index].staged[side].clear();
            self.instruments[index].staged[side].extend_from_slice(&self.quote_scratch);
        }
        Ok(())
    }
}
