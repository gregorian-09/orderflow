//! Borrowed-input, allocation-free Nasdaq ITCH event projection.
//!
//! The projector translates decoded ITCH messages and detailed order
//! transitions into a stable venue event vocabulary. It intentionally does
//! not fabricate `of_core::RawEvent` values: Nasdaq order messages are
//! order-level, while `RawEvent::Book` is a price-level contract and
//! `TradePrint::aggressor_side` cannot be inferred from every ITCH indicator.
//! Hosts can therefore use this exact wire-semantic projection before applying
//! an explicit price-level, symbol, and trade-classification policy.

use std::error::Error;
use std::fmt;

use crate::itch::{ItchMessage, ItchMessageType};
use crate::itch_directory::{ItchInstrument, ItchStockLocateDirectory};
use crate::itch_order_book::{
    ItchOrder, ItchOrderBookTransition, ItchOrderBookUpdate, ItchOrderSide,
};

pub(crate) fn validate_projection_context(
    message: &ItchMessage<'_>,
    directory: &ItchStockLocateDirectory,
) -> Result<(), ItchProjectionError> {
    let header = message.header();
    let requires_directory = matches!(
        message,
        ItchMessage::AddOrder(_)
            | ItchMessage::AddOrderWithMpid(_)
            | ItchMessage::OrderExecuted(_)
            | ItchMessage::OrderExecutedWithPrice(_)
            | ItchMessage::OrderCancel(_)
            | ItchMessage::OrderDelete(_)
            | ItchMessage::OrderReplace(_)
            | ItchMessage::Trade(_)
            | ItchMessage::CrossTrade(_)
    );
    if requires_directory && directory.get(header.stock_locate).is_none() {
        return Err(ItchProjectionError::MissingInstrument {
            stock_locate: header.stock_locate,
            message_type: header.message_type,
        });
    }
    if let ItchMessage::Trade(trade) = message {
        if ItchOrderSide::from_byte(trade.buy_sell_indicator).is_none() {
            return Err(ItchProjectionError::InvalidSide {
                message_type: header.message_type,
                value: trade.buy_sell_indicator,
            });
        }
    }
    Ok(())
}

/// A copied symbol key resolved from a day-specific ITCH stock locate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchProjectedSymbol {
    /// Day-specific Nasdaq stock-locate code.
    pub stock_locate: u16,
    /// Eight-byte right-padded stock symbol.
    pub stock: [u8; 8],
}

impl ItchProjectedSymbol {
    /// Returns the symbol without right-padding spaces and without allocating.
    pub fn symbol(&self) -> &[u8] {
        let mut end = self.stock.len();
        while end > 0 && self.stock[end - 1] == b' ' {
            end -= 1;
        }
        &self.stock[..end]
    }

    fn from_instrument(instrument: ItchInstrument) -> Self {
        Self {
            stock_locate: instrument.stock_locate,
            stock: instrument.stock,
        }
    }
}

/// An order-level book mutation with explicit ITCH wire price semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchProjectedBookAction {
    /// The order is present at the supplied price and displayed quantity.
    Upsert,
    /// The order is no longer displayed at the supplied price.
    Delete,
}

/// A canonical venue event emitted by [`ItchEventProjector`].
///
/// All prices retain Nasdaq's integer wire representation with four implied
/// decimal places. `Book` is an order-level mutation, not an aggregated depth
/// level. `Trade.side` is the ITCH buy/sell indicator and is deliberately not
/// named an aggressor side because the feed does not justify that inference
/// for every message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchProjectedEvent {
    /// Displayed-order mutation derived from an order lifecycle message.
    Book {
        /// Resolved instrument key.
        symbol: ItchProjectedSymbol,
        /// Buy or sell indicator copied from the displayed order.
        side: ItchOrderSide,
        /// Order-level mutation.
        action: ItchProjectedBookAction,
        /// Day-unique displayed-order reference.
        order_reference_number: u64,
        /// Integer price with Nasdaq's four implied decimal places.
        price: i64,
        /// Current displayed shares for `Upsert`, or zero for `Delete`.
        size: i64,
        /// ITCH message sequence supplied by the transport profile.
        sequence: u64,
        /// Exchange timestamp in nanoseconds since midnight.
        ts_exchange_ns: u64,
        /// Caller-supplied receive timestamp.
        ts_recv_ns: u64,
    },
    /// Non-cross trade (`P`) with the feed's explicit side indicator.
    Trade {
        /// Resolved instrument key.
        symbol: ItchProjectedSymbol,
        /// ITCH buy/sell indicator, not an inferred aggressor side.
        side: ItchOrderSide,
        /// Integer match price with four implied decimal places.
        price: i64,
        /// Matched shares.
        size: i64,
        /// Resting order reference, which may be zero for non-displayed trades.
        order_reference_number: u64,
        /// Session-unique match number.
        match_number: u64,
        /// ITCH message sequence.
        sequence: u64,
        /// Exchange timestamp in nanoseconds since midnight.
        ts_exchange_ns: u64,
        /// Caller-supplied receive timestamp.
        ts_recv_ns: u64,
    },
    /// Cross trade (`Q`) that does not represent a displayed-order mutation.
    CrossTrade {
        /// Resolved instrument key.
        symbol: ItchProjectedSymbol,
        /// Integer cross price with four implied decimal places.
        price: i64,
        /// Crossed shares.
        size: i64,
        /// Cross session code.
        cross_type: u8,
        /// Day-unique cross match number.
        match_number: u64,
        /// ITCH message sequence.
        sequence: u64,
        /// Exchange timestamp in nanoseconds since midnight.
        ts_exchange_ns: u64,
        /// Caller-supplied receive timestamp.
        ts_recv_ns: u64,
    },
    /// Broken execution history marker (`B`).
    BrokenTrade {
        /// Stock locate carried by the message header, or zero when absent.
        stock_locate: u16,
        /// Match number whose prior publication was broken.
        match_number: u64,
        /// ITCH message sequence.
        sequence: u64,
        /// Exchange timestamp in nanoseconds since midnight.
        ts_exchange_ns: u64,
        /// Caller-supplied receive timestamp.
        ts_recv_ns: u64,
    },
    /// Accepted Stock Directory update (`R`).
    Directory {
        /// Copied directory record after application.
        instrument: ItchInstrument,
        /// ITCH message sequence.
        sequence: u64,
        /// Exchange timestamp in nanoseconds since midnight.
        ts_exchange_ns: u64,
        /// Caller-supplied receive timestamp.
        ts_recv_ns: u64,
    },
    /// A valid ITCH message that has no book or trade projection.
    Control {
        /// Known ITCH message identifier.
        message_type: ItchMessageType,
        /// Stock locate from the common message header.
        stock_locate: u16,
        /// ITCH message sequence.
        sequence: u64,
        /// Exchange timestamp in nanoseconds since midnight.
        ts_exchange_ns: u64,
        /// Caller-supplied receive timestamp.
        ts_recv_ns: u64,
    },
}

/// Failure while resolving or projecting one valid ITCH message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchProjectionError {
    /// A stock-locate-dependent message arrived before its directory entry.
    MissingInstrument {
        /// Locate that was not present in the directory.
        stock_locate: u16,
        /// Message that required the mapping.
        message_type: ItchMessageType,
    },
    /// A book message was projected without its accepted detailed transition.
    MissingOrderTransition {
        /// Book message that requires before/after state.
        message_type: ItchMessageType,
    },
    /// The ITCH side indicator was not `B` or `S`.
    InvalidSide {
        /// Message that carried the invalid side.
        message_type: ItchMessageType,
        /// Wire value that failed validation.
        value: u8,
    },
}

impl fmt::Display for ItchProjectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingInstrument {
                stock_locate,
                message_type,
            } => write!(
                f,
                "ITCH locate {stock_locate} is not mapped for {message_type:?}"
            ),
            Self::MissingOrderTransition { message_type } => {
                write!(f, "ITCH {message_type:?} requires detailed order state")
            }
            Self::InvalidSide {
                message_type,
                value,
            } => write!(
                f,
                "ITCH {message_type:?} contains invalid side byte 0x{value:02X}"
            ),
        }
    }
}

impl Error for ItchProjectionError {}

/// Stateless, allocation-free projector for decoded Nasdaq ITCH messages.
#[derive(Debug, Clone, Copy, Default)]
pub struct ItchEventProjector;

impl ItchEventProjector {
    /// Creates a projector with no retained configuration or heap state.
    pub const fn new() -> Self {
        Self
    }

    /// Projects one decoded message into one or more wire-semantic events.
    ///
    /// `transition` must be the result of
    /// [`ItchOrderBook::apply_message_detailed`](crate::ItchOrderBook::apply_message_detailed)
    /// for order lifecycle messages. The callback is statically dispatched and
    /// receives copied events, so it may forward them to a bounded queue,
    /// aggregate price levels, or explicitly convert them into owned core
    /// events without an intermediate allocation here.
    pub fn project_message<F>(
        &self,
        message: &ItchMessage<'_>,
        transition: Option<&ItchOrderBookTransition>,
        directory: &ItchStockLocateDirectory,
        sequence: u64,
        ts_recv_ns: u64,
        mut emit: F,
    ) -> Result<usize, ItchProjectionError>
    where
        F: FnMut(ItchProjectedEvent),
    {
        let header = message.header();
        match message {
            ItchMessage::AddOrder(_)
            | ItchMessage::AddOrderWithMpid(_)
            | ItchMessage::OrderExecuted(_)
            | ItchMessage::OrderExecutedWithPrice(_)
            | ItchMessage::OrderCancel(_)
            | ItchMessage::OrderDelete(_)
            | ItchMessage::OrderReplace(_) => {
                let transition = transition.ok_or(ItchProjectionError::MissingOrderTransition {
                    message_type: header.message_type,
                })?;
                self.emit_order_events(
                    message, transition, directory, sequence, ts_recv_ns, &mut emit,
                )
            }
            ItchMessage::StockDirectory(_) => {
                let instrument = directory.get(header.stock_locate).ok_or(
                    ItchProjectionError::MissingInstrument {
                        stock_locate: header.stock_locate,
                        message_type: header.message_type,
                    },
                )?;
                emit(ItchProjectedEvent::Directory {
                    instrument: *instrument,
                    sequence,
                    ts_exchange_ns: header.timestamp_ns,
                    ts_recv_ns,
                });
                Ok(1)
            }
            ItchMessage::Trade(trade) => {
                let symbol = self.symbol(directory, header)?;
                let side = ItchOrderSide::from_byte(trade.buy_sell_indicator).ok_or(
                    ItchProjectionError::InvalidSide {
                        message_type: header.message_type,
                        value: trade.buy_sell_indicator,
                    },
                )?;
                emit(ItchProjectedEvent::Trade {
                    symbol,
                    side,
                    price: i64::from(trade.price),
                    size: i64::from(trade.shares),
                    order_reference_number: trade.order_reference_number,
                    match_number: trade.match_number,
                    sequence,
                    ts_exchange_ns: header.timestamp_ns,
                    ts_recv_ns,
                });
                Ok(1)
            }
            ItchMessage::CrossTrade(trade) => {
                let symbol = self.symbol(directory, header)?;
                emit(ItchProjectedEvent::CrossTrade {
                    symbol,
                    price: i64::from(trade.cross_price),
                    size: i64::try_from(trade.shares).unwrap_or(i64::MAX),
                    cross_type: trade.cross_type,
                    match_number: trade.match_number,
                    sequence,
                    ts_exchange_ns: header.timestamp_ns,
                    ts_recv_ns,
                });
                Ok(1)
            }
            ItchMessage::BrokenTrade(trade) => {
                emit(ItchProjectedEvent::BrokenTrade {
                    stock_locate: header.stock_locate,
                    match_number: trade.match_number,
                    sequence,
                    ts_exchange_ns: header.timestamp_ns,
                    ts_recv_ns,
                });
                Ok(1)
            }
            _ => {
                emit(ItchProjectedEvent::Control {
                    message_type: header.message_type,
                    stock_locate: header.stock_locate,
                    sequence,
                    ts_exchange_ns: header.timestamp_ns,
                    ts_recv_ns,
                });
                Ok(1)
            }
        }
    }

    fn symbol(
        &self,
        directory: &ItchStockLocateDirectory,
        header: &crate::itch::ItchHeader,
    ) -> Result<ItchProjectedSymbol, ItchProjectionError> {
        directory
            .get(header.stock_locate)
            .copied()
            .map(ItchProjectedSymbol::from_instrument)
            .ok_or(ItchProjectionError::MissingInstrument {
                stock_locate: header.stock_locate,
                message_type: header.message_type,
            })
    }

    fn emit_order_events<F>(
        &self,
        message: &ItchMessage<'_>,
        transition: &ItchOrderBookTransition,
        directory: &ItchStockLocateDirectory,
        sequence: u64,
        ts_recv_ns: u64,
        emit: &mut F,
    ) -> Result<usize, ItchProjectionError>
    where
        F: FnMut(ItchProjectedEvent),
    {
        let header = message.header();
        let symbol = self.symbol(directory, header)?;
        match transition.update {
            ItchOrderBookUpdate::Added { .. } => {
                emit(book_event(
                    transition.after.as_ref(),
                    symbol,
                    header.message_type,
                    ItchProjectedBookAction::Upsert,
                    sequence,
                    header.timestamp_ns,
                    ts_recv_ns,
                )?);
                Ok(1)
            }
            ItchOrderBookUpdate::Executed { .. } | ItchOrderBookUpdate::Canceled { .. } => {
                if let Some(after) = transition.after.as_ref() {
                    emit(book_event(
                        Some(after),
                        symbol,
                        header.message_type,
                        ItchProjectedBookAction::Upsert,
                        sequence,
                        header.timestamp_ns,
                        ts_recv_ns,
                    )?);
                } else {
                    emit(book_event(
                        transition.before.as_ref(),
                        symbol,
                        header.message_type,
                        ItchProjectedBookAction::Delete,
                        sequence,
                        header.timestamp_ns,
                        ts_recv_ns,
                    )?);
                }
                Ok(1)
            }
            ItchOrderBookUpdate::Deleted { .. } => {
                emit(book_event(
                    transition.before.as_ref(),
                    symbol,
                    header.message_type,
                    ItchProjectedBookAction::Delete,
                    sequence,
                    header.timestamp_ns,
                    ts_recv_ns,
                )?);
                Ok(1)
            }
            ItchOrderBookUpdate::Replaced { .. } => {
                emit(book_event(
                    transition.before.as_ref(),
                    symbol,
                    header.message_type,
                    ItchProjectedBookAction::Delete,
                    sequence,
                    header.timestamp_ns,
                    ts_recv_ns,
                )?);
                emit(book_event(
                    transition.after.as_ref(),
                    symbol,
                    header.message_type,
                    ItchProjectedBookAction::Upsert,
                    sequence,
                    header.timestamp_ns,
                    ts_recv_ns,
                )?);
                Ok(2)
            }
        }
    }
}

fn book_event(
    order: Option<&ItchOrder>,
    symbol: ItchProjectedSymbol,
    message_type: ItchMessageType,
    action: ItchProjectedBookAction,
    sequence: u64,
    ts_exchange_ns: u64,
    ts_recv_ns: u64,
) -> Result<ItchProjectedEvent, ItchProjectionError> {
    let order = order.ok_or(ItchProjectionError::MissingOrderTransition { message_type })?;
    let side = order.side().ok_or(ItchProjectionError::InvalidSide {
        message_type,
        value: order.buy_sell_indicator,
    })?;
    Ok(ItchProjectedEvent::Book {
        symbol,
        side,
        action,
        order_reference_number: order.order_reference_number,
        price: i64::from(order.price),
        size: if matches!(action, ItchProjectedBookAction::Delete) {
            0
        } else {
            i64::from(order.shares)
        },
        sequence,
        ts_exchange_ns,
        ts_recv_ns,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itch::{
        ItchAddOrder, ItchHeader, ItchOrderCancel, ItchOrderExecuted, ItchOrderReplace,
        ItchStockDirectory, ItchTrade,
    };
    use crate::ItchOrderBook;

    fn header(message_type: ItchMessageType, stock_locate: u16) -> ItchHeader {
        ItchHeader {
            message_type,
            stock_locate,
            tracking_number: 7,
            timestamp_ns: 8,
        }
    }

    fn directory_message() -> ItchMessage<'static> {
        ItchMessage::StockDirectory(ItchStockDirectory {
            header: header(ItchMessageType::StockDirectory, 42),
            stock: b"AAPL    ",
            market_category: b'Q',
            financial_status: b'N',
            round_lot_size: 100,
            round_lots_only: b'Y',
            issue_classification: b'A',
            issue_sub_type: b"  ",
            authenticity: b'P',
            short_sale_threshold_indicator: b'Y',
            ipo_flag: b'N',
            luld_reference_price_tier: b'1',
            etp_flag: b'Y',
            etp_leverage_factor: 2,
            inverse_indicator: b'N',
        })
    }

    fn add_message() -> ItchMessage<'static> {
        ItchMessage::AddOrder(ItchAddOrder {
            header: header(ItchMessageType::AddOrder, 42),
            order_reference_number: 101,
            buy_sell_indicator: b'B',
            shares: 100,
            stock: b"AAPL    ",
            price: 123_4500,
        })
    }

    fn directory() -> ItchStockLocateDirectory {
        let mut directory = ItchStockLocateDirectory::new();
        directory.apply_message(&directory_message()).unwrap();
        directory
    }

    #[test]
    fn projects_add_execution_cancel_and_replace_without_allocating_events() {
        let directory = directory();
        let projector = ItchEventProjector::new();
        let add = add_message();
        let mut book = ItchOrderBook::new(8).unwrap();
        let added = book.apply_message_detailed(&add).unwrap();
        let mut events = [None; 2];
        let count = projector
            .project_message(&add, Some(&added), &directory, 11, 99, |event| {
                events[0] = Some(event);
            })
            .unwrap();
        assert_eq!(count, 1);
        assert!(matches!(
            events[0],
            Some(ItchProjectedEvent::Book {
                action: ItchProjectedBookAction::Upsert,
                size: 100,
                side: ItchOrderSide::Buy,
                ..
            })
        ));

        let execute = ItchMessage::OrderExecuted(ItchOrderExecuted {
            header: header(ItchMessageType::OrderExecuted, 42),
            order_reference_number: 101,
            executed_shares: 40,
            match_number: 500,
        });
        let executed = book.apply_message_detailed(&execute).unwrap();
        projector
            .project_message(&execute, Some(&executed), &directory, 12, 100, |event| {
                events[0] = Some(event);
            })
            .unwrap();
        assert!(matches!(
            events[0],
            Some(ItchProjectedEvent::Book {
                action: ItchProjectedBookAction::Upsert,
                size: 60,
                ..
            })
        ));

        let cancel = ItchMessage::OrderCancel(ItchOrderCancel {
            header: header(ItchMessageType::OrderCancel, 42),
            order_reference_number: 101,
            canceled_shares: 60,
        });
        let canceled = book.apply_message_detailed(&cancel).unwrap();
        projector
            .project_message(&cancel, Some(&canceled), &directory, 13, 101, |event| {
                events[0] = Some(event);
            })
            .unwrap();
        assert!(matches!(
            events[0],
            Some(ItchProjectedEvent::Book {
                action: ItchProjectedBookAction::Delete,
                size: 0,
                ..
            })
        ));

        book.apply_message(&add).unwrap();
        let replace = ItchMessage::OrderReplace(ItchOrderReplace {
            header: header(ItchMessageType::OrderReplace, 42),
            original_order_reference_number: 101,
            new_order_reference_number: 202,
            shares: 70,
            price: 123_4600,
        });
        let replaced = book.apply_message_detailed(&replace).unwrap();
        let mut replace_events = [None; 2];
        let count = projector
            .project_message(&replace, Some(&replaced), &directory, 14, 102, |event| {
                let index = replace_events.iter().position(Option::is_none).unwrap();
                replace_events[index] = Some(event);
            })
            .unwrap();
        assert_eq!(count, 2);
        assert!(matches!(
            replace_events[0],
            Some(ItchProjectedEvent::Book {
                action: ItchProjectedBookAction::Delete,
                order_reference_number: 101,
                ..
            })
        ));
        assert!(matches!(
            replace_events[1],
            Some(ItchProjectedEvent::Book {
                action: ItchProjectedBookAction::Upsert,
                order_reference_number: 202,
                size: 70,
                ..
            })
        ));
    }

    #[test]
    fn projects_trade_with_directory_symbol_and_preserves_feed_side() {
        let directory = directory();
        let trade = ItchMessage::Trade(ItchTrade {
            header: header(ItchMessageType::Trade, 42),
            order_reference_number: 101,
            buy_sell_indicator: b'S',
            shares: 25,
            stock: b"AAPL    ",
            price: 123_4500,
            match_number: 901,
        });
        let mut output = None;
        let count = ItchEventProjector::new()
            .project_message(&trade, None, &directory, 22, 333, |event| {
                output = Some(event)
            })
            .unwrap();
        assert_eq!(count, 1);
        assert!(matches!(
            output,
            Some(ItchProjectedEvent::Trade {
                symbol: ItchProjectedSymbol {
                    stock_locate: 42,
                    ..
                },
                side: ItchOrderSide::Sell,
                price: 123_4500,
                size: 25,
                ..
            })
        ));
    }

    #[test]
    fn rejects_missing_context_and_invalid_trade_side() {
        let empty_directory = ItchStockLocateDirectory::new();
        let add = add_message();
        let transition = ItchOrderBookTransition {
            update: ItchOrderBookUpdate::Added {
                order: ItchOrder {
                    order_reference_number: 101,
                    stock_locate: 42,
                    buy_sell_indicator: b'B',
                    shares: 100,
                    stock: *b"AAPL    ",
                    price: 123_4500,
                    attribution: [0; 4],
                    has_attribution: false,
                },
            },
            before: None,
            after: None,
        };
        assert!(matches!(
            ItchEventProjector::new().project_message(
                &add,
                Some(&transition),
                &empty_directory,
                1,
                2,
                |_| {},
            ),
            Err(ItchProjectionError::MissingInstrument { .. })
        ));

        let trade = ItchMessage::Trade(ItchTrade {
            header: header(ItchMessageType::Trade, 42),
            order_reference_number: 0,
            buy_sell_indicator: b'?',
            shares: 1,
            stock: b"AAPL    ",
            price: 1,
            match_number: 1,
        });
        let directory = directory();
        assert!(matches!(
            ItchEventProjector::new().project_message(&trade, None, &directory, 1, 2, |_| {}),
            Err(ItchProjectionError::InvalidSide {
                message_type: ItchMessageType::Trade,
                value: b'?',
            })
        ));
    }

    #[test]
    fn administrative_messages_project_as_control_events() {
        let message = ItchMessage::SystemEvent(crate::itch::ItchSystemEvent {
            header: header(ItchMessageType::SystemEvent, 0),
            event_code: b'O',
        });
        let mut output = None;
        let count = ItchEventProjector::new()
            .project_message(
                &message,
                None,
                &ItchStockLocateDirectory::new(),
                7,
                8,
                |event| output = Some(event),
            )
            .unwrap();
        assert_eq!(count, 1);
        assert!(matches!(
            output,
            Some(ItchProjectedEvent::Control {
                message_type: ItchMessageType::SystemEvent,
                stock_locate: 0,
                ..
            })
        ));
    }
}
