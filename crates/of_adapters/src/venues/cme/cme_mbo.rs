//! Fixed-capacity CME Market by Order state.
//!
//! Key declarations and helpers are `CmeMdpMboOrder`, `CmeMdpMboUpdateAction`, `CmeMdpMboUpdate`,
//! `CmeMdpMboApply`, `CmeMdpMboBookError`, plus related private support code. The file is grouped
//! under `crates/of_adapters/src/venues/cme` beside `cme_buffered`, `cme_channel`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use crate::CmeMdpMbpSide;
use std::{error::Error, fmt};

/// One CME full-depth order retained in price and priority order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMboOrder {
    /// Instrument identifier associated through the template's reference row.
    pub security_id: i32,
    /// CME order identifier from tag 37.
    pub order_id: u64,
    /// Optional CME order priority from tag 37707.
    pub priority: Option<u64>,
    /// Optional visible quantity from tag 37706.
    pub display_quantity: Option<u32>,
    /// Bid or offer side associated with the referenced MBP row.
    pub side: CmeMdpMbpSide,
    /// Price from the referenced MBP row in the selected normalized scale.
    pub price: i64,
}

/// CME MBO order update action from tag 37708.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMboUpdateAction {
    /// Add a previously unseen order.
    New,
    /// Replace the retained values for an existing order.
    Change,
    /// Remove an existing order.
    Delete,
}

impl CmeMdpMboUpdateAction {
    /// Decodes the CME wire value for tag 37708.
    pub const fn from_wire(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::New),
            1 => Some(Self::Change),
            2 => Some(Self::Delete),
            _ => None,
        }
    }
}

/// One normalized CME MBO update linked to its MBP reference row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMboUpdate {
    /// Instrument identifier from the referenced MBP entry.
    pub security_id: i32,
    /// CME order identifier from tag 37.
    pub order_id: u64,
    /// Optional order priority from tag 37707; null clears the retained value.
    pub priority: Option<u64>,
    /// Optional visible order quantity from tag 37706; null is preserved.
    pub display_quantity: Option<i32>,
    /// Side from the referenced MBP entry.
    pub side: CmeMdpMbpSide,
    /// Price from the referenced MBP entry in the selected normalized scale.
    pub price: i64,
    /// Action from tag 37708.
    pub action: CmeMdpMboUpdateAction,
}

/// Result of applying one CME MBO update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMboApply {
    /// A new order was inserted.
    Added,
    /// An existing order was updated and reordered by price/priority.
    Changed,
    /// An existing order was removed.
    Deleted,
}

/// Failure while applying an update to a bounded CME MBO book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMboBookError {
    /// The update belongs to a different instrument.
    WrongInstrument {
        /// Instrument configured for this book.
        expected: i32,
        /// Instrument present in the update.
        received: i32,
    },
    /// A new action reused an order identifier already in the book.
    DuplicateOrder {
        /// Reused order identifier.
        order_id: u64,
    },
    /// A change or delete action referenced an order absent from the book.
    UnknownOrder {
        /// Missing order identifier.
        order_id: u64,
    },
    /// Adding an order would exceed the fixed book capacity.
    CapacityExceeded {
        /// Maximum orders retained by this book.
        capacity: usize,
    },
    /// A visible quantity cannot be negative.
    NegativeDisplayQuantity {
        /// Invalid quantity from the update.
        quantity: i32,
    },
}

impl fmt::Display for CmeMdpMboBookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongInstrument { expected, received } => write!(
                f,
                "CME MBO update instrument {received} does not match book {expected}"
            ),
            Self::DuplicateOrder { order_id } => {
                write!(f, "CME MBO order {order_id} already exists")
            }
            Self::UnknownOrder { order_id } => {
                write!(f, "CME MBO order {order_id} does not exist")
            }
            Self::CapacityExceeded { capacity } => {
                write!(f, "CME MBO book capacity {capacity} is exhausted")
            }
            Self::NegativeDisplayQuantity { quantity } => {
                write!(f, "CME MBO display quantity {quantity} cannot be negative")
            }
        }
    }
}

impl Error for CmeMdpMboBookError {}

/// Fixed-capacity, allocation-free CME full-depth order book for one instrument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmeMdpMboBook<const CAPACITY: usize> {
    security_id: i32,
    orders: [Option<CmeMdpMboOrder>; CAPACITY],
    len: usize,
}

impl<const CAPACITY: usize> CmeMdpMboBook<CAPACITY> {
    /// Creates an empty full-depth order book for one instrument.
    pub fn new(security_id: i32) -> Self {
        Self {
            security_id,
            orders: [None; CAPACITY],
            len: 0,
        }
    }

    /// Returns the instrument identifier owned by this book.
    pub const fn security_id(&self) -> i32 {
        self.security_id
    }

    /// Returns the number of retained orders.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the book has no retained orders.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the maximum number of orders retained by this book.
    pub const fn capacity(&self) -> usize {
        CAPACITY
    }

    /// Returns retained orders in best-price then exchange-priority order.
    pub fn orders(&self) -> impl ExactSizeIterator<Item = &CmeMdpMboOrder> {
        self.orders[..self.len].iter().map(|order| {
            order
                .as_ref()
                .expect("active CME MBO prefix contains only orders")
        })
    }

    /// Returns one retained order by its zero-based sorted position.
    pub fn get(&self, index: usize) -> Option<&CmeMdpMboOrder> {
        self.orders.get(index)?.as_ref()
    }

    /// Finds one retained order by its CME order identifier.
    pub fn get_by_order_id(&self, order_id: u64) -> Option<&CmeMdpMboOrder> {
        self.orders().find(|order| order.order_id == order_id)
    }

    /// Applies one update without allocation or partial mutation on failure.
    ///
    /// `New` rejects duplicate identifiers and a full book. `Change` and
    /// `Delete` reject unknown identifiers. A successful change replaces all
    /// optional wire values, including null values, then restores price and
    /// priority ordering.
    ///
    /// # Errors
    /// Returns an error for a different instrument, an invalid action/order
    /// relationship, negative visible quantity, or exhausted capacity. Every
    /// error preserves the book exactly.
    pub fn apply(&mut self, update: CmeMdpMboUpdate) -> Result<CmeMdpMboApply, CmeMdpMboBookError> {
        if update.security_id != self.security_id {
            return Err(CmeMdpMboBookError::WrongInstrument {
                expected: self.security_id,
                received: update.security_id,
            });
        }
        let existing = self
            .orders()
            .position(|order| order.order_id == update.order_id);
        match update.action {
            CmeMdpMboUpdateAction::New => {
                if existing.is_some() {
                    return Err(CmeMdpMboBookError::DuplicateOrder {
                        order_id: update.order_id,
                    });
                }
                if self.len == CAPACITY {
                    return Err(CmeMdpMboBookError::CapacityExceeded { capacity: CAPACITY });
                }
                let order = CmeMdpMboOrder::try_from(update)?;
                self.insert(order);
                Ok(CmeMdpMboApply::Added)
            }
            CmeMdpMboUpdateAction::Change => {
                let index = existing.ok_or(CmeMdpMboBookError::UnknownOrder {
                    order_id: update.order_id,
                })?;
                let order = CmeMdpMboOrder::try_from(update)?;
                self.remove(index);
                self.insert(order);
                Ok(CmeMdpMboApply::Changed)
            }
            CmeMdpMboUpdateAction::Delete => {
                let index = existing.ok_or(CmeMdpMboBookError::UnknownOrder {
                    order_id: update.order_id,
                })?;
                self.remove(index);
                Ok(CmeMdpMboApply::Deleted)
            }
        }
    }

    /// Removes every order while retaining the configured instrument.
    pub fn clear(&mut self) {
        self.orders[..self.len].fill(None);
        self.len = 0;
    }

    fn insert(&mut self, order: CmeMdpMboOrder) {
        let index = self.orders().position(|current| precedes(&order, current));
        let index = index.unwrap_or(self.len);
        self.orders.copy_within(index..self.len, index + 1);
        self.orders[index] = Some(order);
        self.len += 1;
    }

    fn remove(&mut self, index: usize) {
        self.orders.copy_within(index + 1..self.len, index);
        self.len -= 1;
        self.orders[self.len] = None;
    }
}

impl CmeMdpMboOrder {
    fn try_from(update: CmeMdpMboUpdate) -> Result<Self, CmeMdpMboBookError> {
        let display_quantity = match update.display_quantity {
            Some(quantity) => Some(
                u32::try_from(quantity)
                    .map_err(|_| CmeMdpMboBookError::NegativeDisplayQuantity { quantity })?,
            ),
            None => None,
        };
        Ok(Self {
            security_id: update.security_id,
            order_id: update.order_id,
            priority: update.priority,
            display_quantity,
            side: update.side,
            price: update.price,
        })
    }
}

fn precedes(left: &CmeMdpMboOrder, right: &CmeMdpMboOrder) -> bool {
    side_rank(left.side)
        .cmp(&side_rank(right.side))
        .then_with(|| match left.side {
            CmeMdpMbpSide::Bid => right.price.cmp(&left.price),
            CmeMdpMbpSide::Offer => left.price.cmp(&right.price),
        })
        .then_with(|| match (left.priority, right.priority) {
            (Some(left), Some(right)) => left.cmp(&right),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        })
        .then_with(|| left.order_id.cmp(&right.order_id))
        .is_lt()
}

fn side_rank(side: CmeMdpMbpSide) -> u8 {
    match side {
        CmeMdpMbpSide::Bid => 0,
        CmeMdpMbpSide::Offer => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(
        order_id: u64,
        priority: Option<u64>,
        quantity: Option<i32>,
        side: CmeMdpMbpSide,
        price: i64,
        action: CmeMdpMboUpdateAction,
    ) -> CmeMdpMboUpdate {
        CmeMdpMboUpdate {
            security_id: 42,
            order_id,
            priority,
            display_quantity: quantity,
            side,
            price,
            action,
        }
    }

    #[test]
    fn inserts_orders_in_exchange_book_order() {
        let mut book = CmeMdpMboBook::<4>::new(42);
        for (id, priority, side, price) in [
            (2, 20, CmeMdpMbpSide::Bid, 100),
            (3, 30, CmeMdpMbpSide::Offer, 101),
            (1, 10, CmeMdpMbpSide::Bid, 100),
            (4, 40, CmeMdpMbpSide::Bid, 102),
        ] {
            assert_eq!(
                book.apply(update(
                    id,
                    Some(priority),
                    Some(5),
                    side,
                    price,
                    CmeMdpMboUpdateAction::New,
                )),
                Ok(CmeMdpMboApply::Added)
            );
        }
        assert_eq!(
            book.orders()
                .map(|order| order.order_id)
                .collect::<Vec<_>>(),
            [4, 1, 2, 3]
        );
    }

    #[test]
    fn change_reorders_and_delete_removes_only_the_selected_order() {
        let mut book = CmeMdpMboBook::<3>::new(42);
        book.apply(update(
            1,
            Some(1),
            Some(5),
            CmeMdpMbpSide::Bid,
            100,
            CmeMdpMboUpdateAction::New,
        ))
        .unwrap();
        book.apply(update(
            2,
            Some(2),
            None,
            CmeMdpMbpSide::Bid,
            99,
            CmeMdpMboUpdateAction::New,
        ))
        .unwrap();
        assert_eq!(
            book.apply(update(
                2,
                Some(0),
                Some(0),
                CmeMdpMbpSide::Bid,
                101,
                CmeMdpMboUpdateAction::Change,
            )),
            Ok(CmeMdpMboApply::Changed)
        );
        assert_eq!(book.get(0).unwrap().order_id, 2);
        assert_eq!(book.get_by_order_id(2).unwrap().display_quantity, Some(0));
        assert_eq!(
            book.apply(update(
                1,
                None,
                None,
                CmeMdpMbpSide::Bid,
                100,
                CmeMdpMboUpdateAction::Delete,
            )),
            Ok(CmeMdpMboApply::Deleted)
        );
        assert_eq!(
            book.orders()
                .map(|order| order.order_id)
                .collect::<Vec<_>>(),
            [2]
        );
    }

    #[test]
    fn rejected_updates_preserve_the_book_and_zero_capacity_is_safe() {
        let mut book = CmeMdpMboBook::<1>::new(42);
        book.apply(update(
            1,
            Some(1),
            Some(5),
            CmeMdpMbpSide::Bid,
            100,
            CmeMdpMboUpdateAction::New,
        ))
        .unwrap();
        let before = book.clone();
        assert!(matches!(
            book.apply(update(
                1,
                Some(1),
                Some(4),
                CmeMdpMbpSide::Bid,
                100,
                CmeMdpMboUpdateAction::New,
            )),
            Err(CmeMdpMboBookError::DuplicateOrder { order_id: 1 })
        ));
        assert!(matches!(
            book.apply(update(
                2,
                Some(2),
                Some(4),
                CmeMdpMbpSide::Bid,
                99,
                CmeMdpMboUpdateAction::New,
            )),
            Err(CmeMdpMboBookError::CapacityExceeded { capacity: 1 })
        ));
        assert!(matches!(
            book.apply(update(
                1,
                Some(1),
                Some(-1),
                CmeMdpMbpSide::Bid,
                100,
                CmeMdpMboUpdateAction::Change,
            )),
            Err(CmeMdpMboBookError::NegativeDisplayQuantity { quantity: -1 })
        ));
        assert!(matches!(
            book.apply(CmeMdpMboUpdate {
                security_id: 7,
                ..update(
                    1,
                    None,
                    None,
                    CmeMdpMbpSide::Bid,
                    100,
                    CmeMdpMboUpdateAction::Delete,
                )
            }),
            Err(CmeMdpMboBookError::WrongInstrument {
                expected: 42,
                received: 7
            })
        ));
        assert!(matches!(
            book.apply(update(
                9,
                None,
                None,
                CmeMdpMbpSide::Bid,
                100,
                CmeMdpMboUpdateAction::Delete,
            )),
            Err(CmeMdpMboBookError::UnknownOrder { order_id: 9 })
        ));
        assert_eq!(book, before);

        let mut empty = CmeMdpMboBook::<0>::new(42);
        assert!(matches!(
            empty.apply(update(
                1,
                None,
                Some(1),
                CmeMdpMbpSide::Bid,
                100,
                CmeMdpMboUpdateAction::New,
            )),
            Err(CmeMdpMboBookError::CapacityExceeded { capacity: 0 })
        ));
    }

    #[test]
    fn clear_retains_instrument_and_wire_actions_are_checked() {
        assert_eq!(
            CmeMdpMboUpdateAction::from_wire(0),
            Some(CmeMdpMboUpdateAction::New)
        );
        assert_eq!(
            CmeMdpMboUpdateAction::from_wire(1),
            Some(CmeMdpMboUpdateAction::Change)
        );
        assert_eq!(
            CmeMdpMboUpdateAction::from_wire(2),
            Some(CmeMdpMboUpdateAction::Delete)
        );
        assert_eq!(CmeMdpMboUpdateAction::from_wire(3), None);
        let mut book = CmeMdpMboBook::<1>::new(42);
        book.apply(update(
            1,
            None,
            None,
            CmeMdpMbpSide::Offer,
            101,
            CmeMdpMboUpdateAction::New,
        ))
        .unwrap();
        book.clear();
        assert_eq!(book.security_id(), 42);
        assert!(book.is_empty());
    }
}
