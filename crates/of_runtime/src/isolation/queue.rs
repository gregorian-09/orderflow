//! Compact queue ownership: no untrusted symbol string is retained per record.
//!
//! Key declarations and helpers are `QueuedEvent`. The file is grouped under
//! `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use of_adapters::RawEvent;
use of_core::{BookAction, BookUpdate, Side, SymbolId, TradePrint};

pub(super) enum QueuedEvent {
    Book {
        side: Side,
        level: u16,
        price: i64,
        size: i64,
        action: BookAction,
        sequence: u64,
        exchange: u64,
        received: u64,
    },
    Trade {
        price: i64,
        size: i64,
        side: Side,
        sequence: u64,
        exchange: u64,
        received: u64,
    },
}
impl QueuedEvent {
    pub(super) fn from_event(event: &RawEvent) -> Self {
        match event {
            RawEvent::Book(b) => Self::Book {
                side: b.side,
                level: b.level,
                price: b.price,
                size: b.size,
                action: b.action,
                sequence: b.sequence,
                exchange: b.ts_exchange_ns,
                received: b.ts_recv_ns,
            },
            RawEvent::Trade(t) => Self::Trade {
                price: t.price,
                size: t.size,
                side: t.aggressor_side,
                sequence: t.sequence,
                exchange: t.ts_exchange_ns,
                received: t.ts_recv_ns,
            },
        }
    }
    pub(super) fn into_event(self, symbol: SymbolId) -> RawEvent {
        match self {
            Self::Book {
                side,
                level,
                price,
                size,
                action,
                sequence,
                exchange,
                received,
            } => RawEvent::Book(BookUpdate {
                symbol,
                side,
                level,
                price,
                size,
                action,
                sequence,
                ts_exchange_ns: exchange,
                ts_recv_ns: received,
            }),
            Self::Trade {
                price,
                size,
                side,
                sequence,
                exchange,
                received,
            } => RawEvent::Trade(TradePrint {
                symbol,
                price,
                size,
                aggressor_side: side,
                sequence,
                ts_exchange_ns: exchange,
                ts_recv_ns: received,
            }),
        }
    }
}
