//! Bounded Nasdaq ITCH displayed-order state.
//!
//! This module applies the order-lifecycle messages that change the displayed
//! book. It intentionally does not aggregate price levels or emit normalized
//! Orderflow events; those responsibilities need a symbol registry and a
//! venue-specific book policy.

use std::error::Error;
use std::fmt;

use crate::itch::{ItchHeader, ItchMessage, ItchMessageType, ItchOrderDelete, ItchOrderReplace};

/// A wire-side value accepted by Nasdaq order-add messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItchOrderSide {
    /// Buy-side displayed order (`B`).
    Buy,
    /// Sell-side displayed order (`S`).
    Sell,
}

impl ItchOrderSide {
    /// Converts a Nasdaq side byte into a typed side.
    pub const fn from_byte(value: u8) -> Option<Self> {
        match value {
            b'B' => Some(Self::Buy),
            b'S' => Some(Self::Sell),
            _ => None,
        }
    }

    /// Returns the Nasdaq wire byte for this side.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Buy => b'B',
            Self::Sell => b'S',
        }
    }
}

/// A copied displayed order held by [`ItchOrderBook`].
///
/// The record owns fixed-width wire fields so callers can reuse the packet
/// buffer immediately after applying a decoded message. `shares` is the
/// current displayed quantity, not the original add quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchOrder {
    /// Day-unique Nasdaq order reference number.
    pub order_reference_number: u64,
    /// Day-specific locate code for the security.
    pub stock_locate: u16,
    /// Raw Nasdaq buy/sell indicator.
    pub buy_sell_indicator: u8,
    /// Current displayed quantity after executions and cancellations.
    pub shares: u32,
    /// Eight-byte right-padded security symbol.
    pub stock: [u8; 8],
    /// Current displayed price with four implied decimal places.
    pub price: u32,
    /// Four-byte MPID attribution, when present on the add message.
    pub attribution: [u8; 4],
    /// Whether `attribution` contains an MPID from an attributed add message.
    pub has_attribution: bool,
}

impl ItchOrder {
    /// Returns the typed side when the stored wire byte is valid.
    pub const fn side(&self) -> Option<ItchOrderSide> {
        ItchOrderSide::from_byte(self.buy_sell_indicator)
    }

    /// Returns the symbol without right-padding spaces and without allocating.
    pub fn symbol(&self) -> &[u8] {
        trim_right_spaces(&self.stock)
    }

    /// Returns the MPID attribution when the order was added with attribution.
    pub const fn attribution(&self) -> Option<&[u8; 4]> {
        if self.has_attribution {
            Some(&self.attribution)
        } else {
            None
        }
    }
}

/// Configuration failure for [`ItchOrderBook::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchOrderBookConfigError {
    /// The table cannot be created with zero slots.
    ZeroCapacity,
    /// The table capacity must be a power of two for bounded mask probing.
    CapacityNotPowerOfTwo {
        /// Supplied table capacity.
        capacity: usize,
    },
}

impl fmt::Display for ItchOrderBookConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => f.write_str("ITCH order-book capacity cannot be zero"),
            Self::CapacityNotPowerOfTwo { capacity } => {
                write!(
                    f,
                    "ITCH order-book capacity {capacity} is not a power of two"
                )
            }
        }
    }
}

impl Error for ItchOrderBookConfigError {}

/// Failure while applying a Nasdaq ITCH order-lifecycle message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchOrderBookError {
    /// The message does not change displayed-order state.
    UnsupportedMessageType {
        /// Message type passed to [`ItchOrderBook::apply_message`].
        message_type: ItchMessageType,
    },
    /// A displayed-order message used the reserved zero stock-locate value.
    InvalidStockLocate {
        /// Message type whose locate was invalid.
        message_type: ItchMessageType,
    },
    /// An add message reused an active order reference.
    DuplicateOrder {
        /// Conflicting day-unique order reference number.
        order_reference_number: u64,
    },
    /// An execution, cancellation, deletion, or replacement referenced no order.
    MissingOrder {
        /// Unknown day-unique order reference number.
        order_reference_number: u64,
    },
    /// An update identified a different stock-locate than the stored order.
    StockLocateMismatch {
        /// Order reference under validation.
        order_reference_number: u64,
        /// Locate stored with the order.
        expected: u16,
        /// Locate carried by the update.
        actual: u16,
    },
    /// An add message used a value other than `B` or `S`.
    InvalidSide {
        /// Order reference under validation.
        order_reference_number: u64,
        /// Invalid wire value.
        value: u8,
    },
    /// An add, execution, or cancellation reported zero shares.
    InvalidShares {
        /// Message type whose quantity was invalid.
        message_type: ItchMessageType,
    },
    /// An execution or cancellation would remove more than remains displayed.
    InsufficientShares {
        /// Order reference under validation.
        order_reference_number: u64,
        /// Current displayed quantity.
        available: u32,
        /// Requested reduction.
        requested: u32,
    },
    /// A replacement reused an active order reference.
    ReplacementOrderExists {
        /// Conflicting new order reference number.
        order_reference_number: u64,
    },
    /// No empty or reusable slot was available in the fixed table.
    CapacityExceeded {
        /// Configured table capacity.
        capacity: usize,
    },
    /// A manually constructed public message had a field with the wrong width.
    InvalidFieldLength {
        /// Field name from the ITCH layout.
        field: &'static str,
        /// Required byte count.
        expected: usize,
        /// Supplied byte count.
        actual: usize,
    },
}

impl fmt::Display for ItchOrderBookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedMessageType { message_type } => {
                write!(f, "ITCH message type {message_type} does not change displayed order state")
            }
            Self::InvalidStockLocate { message_type } => {
                write!(f, "ITCH {message_type} message uses reserved stock locate 0")
            }
            Self::DuplicateOrder {
                order_reference_number,
            } => write!(f, "ITCH order {order_reference_number} is already active"),
            Self::MissingOrder {
                order_reference_number,
            } => write!(f, "ITCH order {order_reference_number} is not active"),
            Self::StockLocateMismatch {
                order_reference_number,
                expected,
                actual,
            } => write!(
                f,
                "ITCH order {order_reference_number} locate mismatch: expected {expected}, received {actual}"
            ),
            Self::InvalidSide {
                order_reference_number,
                value,
            } => write!(
                f,
                "ITCH order {order_reference_number} has invalid side byte 0x{value:02x}"
            ),
            Self::InvalidShares { message_type } => {
                write!(f, "ITCH {message_type} message contains zero shares")
            }
            Self::InsufficientShares {
                order_reference_number,
                available,
                requested,
            } => write!(
                f,
                "ITCH order {order_reference_number} has {available} shares, requested reduction {requested}"
            ),
            Self::ReplacementOrderExists {
                order_reference_number,
            } => write!(
                f,
                "ITCH replacement order {order_reference_number} is already active"
            ),
            Self::CapacityExceeded { capacity } => {
                write!(f, "ITCH order-book capacity {capacity} is exhausted")
            }
            Self::InvalidFieldLength {
                field,
                expected,
                actual,
            } => write!(
                f,
                "ITCH order-book field {field} requires {expected} bytes, received {actual}"
            ),
        }
    }
}

impl Error for ItchOrderBookError {}

/// Failure while assembling or installing a complete displayed-order snapshot.
///
/// Snapshot installation is a control-plane operation used after a feed gap,
/// reconnect, or provider snapshot response. The operation validates the
/// entire order slice before changing [`ItchOrderBook`], so an error leaves
/// the previously installed book unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchOrderBookSnapshotError {
    /// A snapshot builder cannot be created with zero capacity.
    ZeroCapacity,
    /// The snapshot contains more orders than the destination table can hold.
    CapacityExceeded {
        /// Destination or builder capacity.
        capacity: usize,
        /// Number of orders requested by the snapshot.
        required: usize,
    },
    /// A snapshot contains the same order reference more than once.
    DuplicateOrder {
        /// Zero-based position of the duplicate order.
        index: usize,
        /// Conflicting day-unique order reference number.
        order_reference_number: u64,
    },
    /// A decoded message is not an add-order message accepted by the snapshot builder.
    UnsupportedMessageType {
        /// Message type supplied to [`ItchOrderBookSnapshot::push_message`].
        message_type: ItchMessageType,
    },
    /// An order failed the same field validation used by live add messages.
    InvalidOrder {
        /// Zero-based position of the invalid order.
        index: usize,
        /// Validation failure describing the invalid field.
        error: ItchOrderBookError,
    },
}

impl fmt::Display for ItchOrderBookSnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => f.write_str("ITCH order-book snapshot capacity cannot be zero"),
            Self::CapacityExceeded { capacity, required } => write!(
                f,
                "ITCH order-book snapshot requires {required} orders but capacity is {capacity}"
            ),
            Self::DuplicateOrder {
                index,
                order_reference_number,
            } => write!(
                f,
                "ITCH order-book snapshot entry {index} duplicates order {order_reference_number}"
            ),
            Self::UnsupportedMessageType { message_type } => write!(
                f,
                "ITCH {message_type} cannot be added to an order-book snapshot"
            ),
            Self::InvalidOrder { index, error } => {
                write!(f, "invalid ITCH order-book snapshot entry {index}: {error}")
            }
        }
    }
}

impl Error for ItchOrderBookSnapshotError {}

/// State transition produced by one accepted order-lifecycle message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItchOrderBookUpdate {
    /// A new displayed order was inserted.
    Added {
        /// Copied order with its original displayed quantity.
        order: ItchOrder,
    },
    /// An order execution reduced or removed a displayed order.
    Executed {
        /// Order reference that was executed.
        order_reference_number: u64,
        /// Locate code from the execution message.
        stock_locate: u16,
        /// Executed quantity.
        executed_shares: u32,
        /// Quantity remaining in the displayed book.
        remaining_shares: u32,
        /// Execution match number.
        match_number: u64,
        /// Execution price for `C`; `None` for `E`.
        execution_price: Option<u32>,
        /// Printable flag for `C`; `None` for `E`.
        printable: Option<u8>,
    },
    /// A partial cancellation reduced or removed a displayed order.
    Canceled {
        /// Order reference that was canceled.
        order_reference_number: u64,
        /// Locate code from the cancellation message.
        stock_locate: u16,
        /// Canceled quantity.
        canceled_shares: u32,
        /// Quantity remaining in the displayed book.
        remaining_shares: u32,
    },
    /// A full deletion removed an order.
    Deleted {
        /// The complete order state immediately before deletion.
        order: ItchOrder,
    },
    /// A cancel-replace retired one reference and installed another.
    Replaced {
        /// Reference retired by the replacement.
        original_order_reference_number: u64,
        /// New copied order state.
        order: ItchOrder,
    },
}

/// Complete before-and-after evidence for one accepted order transition.
///
/// `before` and `after` are copied fixed-width order records. This additive
/// view preserves the price, side, symbol, and displayed quantity needed by a
/// downstream price-level projector even when an execution or cancellation
/// removes the order from the table. The ordinary [`ItchOrderBookUpdate`]
/// remains available for callers that only need the compact transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchOrderBookTransition {
    /// Compact transition classification returned by [`ItchOrderBook::apply_message`].
    pub update: ItchOrderBookUpdate,
    /// Copied order state immediately before the transition, when an order existed.
    pub before: Option<ItchOrder>,
    /// Copied order state immediately after the transition, when the order remains active.
    pub after: Option<ItchOrder>,
}

/// A bounded collection of copied orders received from a provider snapshot.
///
/// The builder accepts only ITCH `A` and `F` add-order messages because a
/// complete snapshot describes the orders currently displayed, rather than a
/// lifecycle stream of executions, cancels, deletes, or replacements. It is
/// intentionally independent of transport and sequence state: the provider's
/// snapshot end marker and sequence boundary belong to the corresponding
/// recovery protocol. Call [`Self::install_into`] only after that boundary has
/// been verified by the host.
#[derive(Debug, Clone)]
pub struct ItchOrderBookSnapshot {
    orders: Vec<ItchOrder>,
    max_orders: usize,
}

impl ItchOrderBookSnapshot {
    /// Creates an empty snapshot builder with caller-selected bounded capacity.
    ///
    /// The vector reserves `capacity` entries immediately. Pushing up to that
    /// capacity does not grow it, which makes allocation behavior explicit and
    /// keeps snapshot memory bounded during recovery.
    pub fn new(capacity: usize) -> Result<Self, ItchOrderBookSnapshotError> {
        if capacity == 0 {
            return Err(ItchOrderBookSnapshotError::ZeroCapacity);
        }
        Ok(Self {
            orders: Vec::with_capacity(capacity),
            max_orders: capacity,
        })
    }

    /// Returns the maximum number of orders this builder accepts.
    pub fn capacity(&self) -> usize {
        self.max_orders
    }

    /// Returns the number of copied orders currently collected.
    pub fn len(&self) -> usize {
        self.orders.len()
    }

    /// Returns whether no snapshot orders have been collected.
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

    /// Iterates copied snapshot orders without exposing the backing vector.
    pub fn iter(&self) -> impl Iterator<Item = &ItchOrder> {
        self.orders.iter()
    }

    /// Adds one already-owned order after validating its snapshot fields.
    pub fn push_order(&mut self, order: ItchOrder) -> Result<(), ItchOrderBookSnapshotError> {
        let index = self.orders.len();
        validate_snapshot_order(index, &order)?;
        self.ensure_capacity(index + 1)?;
        if self
            .orders
            .iter()
            .any(|existing| existing.order_reference_number == order.order_reference_number)
        {
            return Err(ItchOrderBookSnapshotError::DuplicateOrder {
                index,
                order_reference_number: order.order_reference_number,
            });
        }
        self.orders.push(order);
        Ok(())
    }

    /// Decodes and copies one ITCH add-order message into this snapshot.
    ///
    /// `A` and `F` are accepted. All other message types are rejected because
    /// applying lifecycle messages while assembling a snapshot would make the
    /// result depend on an unknown starting state.
    pub fn push_message<'a>(
        &mut self,
        message: &ItchMessage<'a>,
    ) -> Result<(), ItchOrderBookSnapshotError> {
        let order = match message {
            ItchMessage::AddOrder(order) => ItchOrderBook::build_add_order(AddOrderInput {
                header: order.header,
                order_reference_number: order.order_reference_number,
                buy_sell_indicator: order.buy_sell_indicator,
                shares: order.shares,
                stock: order.stock,
                price: order.price,
                attribution: None,
            }),
            ItchMessage::AddOrderWithMpid(order) => ItchOrderBook::build_add_order(AddOrderInput {
                header: order.header,
                order_reference_number: order.order_reference_number,
                buy_sell_indicator: order.buy_sell_indicator,
                shares: order.shares,
                stock: order.stock,
                price: order.price,
                attribution: Some(order.attribution),
            }),
            other => {
                return Err(ItchOrderBookSnapshotError::UnsupportedMessageType {
                    message_type: other.message_type(),
                })
            }
        }
        .map_err(|error| ItchOrderBookSnapshotError::InvalidOrder {
            index: self.orders.len(),
            error,
        })?;
        self.push_order(order)
    }

    /// Installs this verified snapshot into a fixed-capacity order book.
    ///
    /// The destination book is validated against the complete snapshot before
    /// it is reset. Directory, transport sequence, and recovery-controller
    /// state are not changed by this method.
    pub fn install_into(&self, book: &mut ItchOrderBook) -> Result<(), ItchOrderBookSnapshotError> {
        book.install_snapshot(&self.orders)
    }

    /// Borrows collected orders for atomic sequence/book recovery composition.
    pub(crate) fn as_slice(&self) -> &[ItchOrder] {
        &self.orders
    }

    /// Clears collected orders while retaining the reserved snapshot capacity.
    pub fn reset(&mut self) {
        self.orders.clear();
    }

    fn ensure_capacity(&self, required: usize) -> Result<(), ItchOrderBookSnapshotError> {
        if required <= self.max_orders {
            Ok(())
        } else {
            Err(ItchOrderBookSnapshotError::CapacityExceeded {
                capacity: self.max_orders,
                required,
            })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OrderSlot {
    Empty,
    Deleted,
    Occupied(ItchOrder),
}

enum Reduction {
    Execution {
        match_number: u64,
        execution_price: Option<u32>,
        printable: Option<u8>,
    },
    Cancellation,
}

struct AddOrderInput<'a> {
    header: ItchHeader,
    order_reference_number: u64,
    buy_sell_indicator: u8,
    shares: u32,
    stock: &'a [u8],
    price: u32,
    attribution: Option<&'a [u8]>,
}

/// A fixed-capacity, open-addressed table of active Nasdaq displayed orders.
///
/// The table allocates only in [`ItchOrderBook::new`]. Applying messages uses
/// bounded linear probing and never grows, hashes, or allocates a standard
/// library map on the feed hot path. A power-of-two capacity makes the probe
/// mask deterministic. Capacity should be selected from the venue's expected
/// maximum live order count with headroom for bursts.
#[derive(Debug)]
pub struct ItchOrderBook {
    slots: Vec<OrderSlot>,
    active_count: usize,
}

impl ItchOrderBook {
    /// Creates an empty fixed-capacity order table.
    pub fn new(capacity: usize) -> Result<Self, ItchOrderBookConfigError> {
        if capacity == 0 {
            return Err(ItchOrderBookConfigError::ZeroCapacity);
        }
        if !capacity.is_power_of_two() {
            return Err(ItchOrderBookConfigError::CapacityNotPowerOfTwo { capacity });
        }
        let mut slots = Vec::with_capacity(capacity);
        slots.resize(capacity, OrderSlot::Empty);
        Ok(Self {
            slots,
            active_count: 0,
        })
    }

    /// Returns the configured number of order slots.
    pub const fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Returns the number of active displayed orders.
    pub const fn len(&self) -> usize {
        self.active_count
    }

    /// Returns whether no displayed orders are active.
    pub const fn is_empty(&self) -> bool {
        self.active_count == 0
    }

    /// Returns an active order by its day-unique reference number.
    pub fn get(&self, order_reference_number: u64) -> Option<&ItchOrder> {
        self.find_index(order_reference_number)
            .and_then(|index| match &self.slots[index] {
                OrderSlot::Occupied(order) => Some(order),
                OrderSlot::Empty | OrderSlot::Deleted => None,
            })
    }

    /// Returns whether an order reference is active.
    pub fn contains(&self, order_reference_number: u64) -> bool {
        self.get(order_reference_number).is_some()
    }

    /// Iterates active orders without allocating an intermediate collection.
    pub fn iter(&self) -> impl Iterator<Item = &ItchOrder> {
        self.slots.iter().filter_map(|slot| match slot {
            OrderSlot::Occupied(order) => Some(order),
            OrderSlot::Empty | OrderSlot::Deleted => None,
        })
    }

    /// Applies one order-lifecycle message and returns its accepted transition.
    ///
    /// Stock Directory, trade, cross, administrative, and broken-trade
    /// messages are intentionally rejected because they do not mutate the
    /// displayed-order table. A caller should route those messages to their
    /// respective state machines.
    pub fn apply_message<'a>(
        &mut self,
        message: &ItchMessage<'a>,
    ) -> Result<ItchOrderBookUpdate, ItchOrderBookError> {
        match message {
            ItchMessage::AddOrder(order) => self.apply_add(AddOrderInput {
                header: order.header,
                order_reference_number: order.order_reference_number,
                buy_sell_indicator: order.buy_sell_indicator,
                shares: order.shares,
                stock: order.stock,
                price: order.price,
                attribution: None,
            }),
            ItchMessage::AddOrderWithMpid(order) => self.apply_add(AddOrderInput {
                header: order.header,
                order_reference_number: order.order_reference_number,
                buy_sell_indicator: order.buy_sell_indicator,
                shares: order.shares,
                stock: order.stock,
                price: order.price,
                attribution: Some(order.attribution),
            }),
            ItchMessage::OrderExecuted(order) => self.apply_execution(
                &order.header,
                order.order_reference_number,
                order.executed_shares,
                Reduction::Execution {
                    match_number: order.match_number,
                    execution_price: None,
                    printable: None,
                },
            ),
            ItchMessage::OrderExecutedWithPrice(order) => self.apply_execution(
                &order.header,
                order.order_reference_number,
                order.executed_shares,
                Reduction::Execution {
                    match_number: order.match_number,
                    execution_price: Some(order.execution_price),
                    printable: Some(order.printable),
                },
            ),
            ItchMessage::OrderCancel(order) => self.apply_execution(
                &order.header,
                order.order_reference_number,
                order.canceled_shares,
                Reduction::Cancellation,
            ),
            ItchMessage::OrderDelete(order) => self.apply_delete(order),
            ItchMessage::OrderReplace(order) => self.apply_replace(order),
            other => Err(ItchOrderBookError::UnsupportedMessageType {
                message_type: other.message_type(),
            }),
        }
    }

    /// Applies one lifecycle message and retains copied before/after order state.
    ///
    /// This method is intended for price-level aggregation and audit
    /// projection. It performs the same validation and mutation as
    /// [`ItchOrderBook::apply_message`], but also preserves the old order when
    /// a reduction reaches zero. It does not allocate on the message path.
    pub fn apply_message_detailed<'a>(
        &mut self,
        message: &ItchMessage<'a>,
    ) -> Result<ItchOrderBookTransition, ItchOrderBookError> {
        let before_reference = order_reference_number(message);
        let before = before_reference.and_then(|reference| self.get(reference).copied());
        let update = self.apply_message(message)?;
        let after_reference = match message {
            ItchMessage::OrderReplace(order) => Some(order.new_order_reference_number),
            _ => before_reference,
        };
        let after = after_reference.and_then(|reference| self.get(reference).copied());
        Ok(ItchOrderBookTransition {
            update,
            before,
            after,
        })
    }

    /// Replaces displayed-order state with a complete validated snapshot.
    ///
    /// Every order is checked for a valid stock locate, side, share count,
    /// duplicate reference, and destination capacity before the current book
    /// is reset. The normal feed path remains allocation-free; this method is
    /// intended for a provider snapshot or controlled recovery boundary and
    /// does not modify directory or transport sequence state.
    pub fn install_snapshot(
        &mut self,
        orders: &[ItchOrder],
    ) -> Result<(), ItchOrderBookSnapshotError> {
        validate_snapshot_orders(orders, self.capacity())?;
        self.reset();
        for order in orders {
            let index = self
                .find_insert_index(order.order_reference_number)
                .expect("validated snapshot must fit into an empty order table");
            self.slots[index] = OrderSlot::Occupied(*order);
        }
        self.active_count = orders.len();
        Ok(())
    }

    /// Removes an active order outside the feed stream.
    ///
    /// This is useful when a profile explicitly discards state after a
    /// session reset. It does not create an [`ItchOrderBookUpdate`] because no
    /// wire message caused the removal.
    pub fn remove(&mut self, order_reference_number: u64) -> Option<ItchOrder> {
        let index = self.find_index(order_reference_number)?;
        let order = match self.slots[index] {
            OrderSlot::Occupied(order) => order,
            OrderSlot::Empty | OrderSlot::Deleted => return None,
        };
        self.slots[index] = OrderSlot::Deleted;
        self.active_count -= 1;
        Some(order)
    }

    /// Clears all orders while retaining the fixed table allocation.
    pub fn reset(&mut self) {
        self.slots.fill(OrderSlot::Empty);
        self.active_count = 0;
    }

    fn apply_add<'a>(
        &mut self,
        input: AddOrderInput<'a>,
    ) -> Result<ItchOrderBookUpdate, ItchOrderBookError> {
        let order_reference_number = input.order_reference_number;
        let order = Self::build_add_order(input)?;
        let index = self.find_insert_index(order_reference_number)?;
        self.slots[index] = OrderSlot::Occupied(order);
        self.active_count += 1;
        Ok(ItchOrderBookUpdate::Added { order })
    }

    fn build_add_order<'a>(input: AddOrderInput<'a>) -> Result<ItchOrder, ItchOrderBookError> {
        if input.header.stock_locate == 0 {
            return Err(ItchOrderBookError::InvalidStockLocate {
                message_type: input.header.message_type,
            });
        }
        if ItchOrderSide::from_byte(input.buy_sell_indicator).is_none() {
            return Err(ItchOrderBookError::InvalidSide {
                order_reference_number: input.order_reference_number,
                value: input.buy_sell_indicator,
            });
        }
        if input.shares == 0 {
            return Err(ItchOrderBookError::InvalidShares {
                message_type: input.header.message_type,
            });
        }
        let stock = copy_field::<8>(input.stock, "stock")?;
        let (attribution, has_attribution) = match input.attribution {
            Some(value) => (copy_field::<4>(value, "attribution")?, true),
            None => ([b' '; 4], false),
        };
        Ok(ItchOrder {
            order_reference_number: input.order_reference_number,
            stock_locate: input.header.stock_locate,
            buy_sell_indicator: input.buy_sell_indicator,
            shares: input.shares,
            stock,
            price: input.price,
            attribution,
            has_attribution,
        })
    }

    fn apply_execution(
        &mut self,
        header: &ItchHeader,
        order_reference_number: u64,
        shares: u32,
        reduction: Reduction,
    ) -> Result<ItchOrderBookUpdate, ItchOrderBookError> {
        if shares == 0 {
            return Err(ItchOrderBookError::InvalidShares {
                message_type: header.message_type,
            });
        }
        let index =
            self.find_index(order_reference_number)
                .ok_or(ItchOrderBookError::MissingOrder {
                    order_reference_number,
                })?;
        let order = match self.slots[index] {
            OrderSlot::Occupied(order) => order,
            OrderSlot::Empty | OrderSlot::Deleted => {
                return Err(ItchOrderBookError::MissingOrder {
                    order_reference_number,
                })
            }
        };
        self.validate_locate(&order, header.stock_locate)?;
        if shares > order.shares {
            return Err(ItchOrderBookError::InsufficientShares {
                order_reference_number,
                available: order.shares,
                requested: shares,
            });
        }
        let remaining_shares = order.shares - shares;
        if remaining_shares == 0 {
            self.slots[index] = OrderSlot::Deleted;
            self.active_count -= 1;
        } else {
            let mut updated = order;
            updated.shares = remaining_shares;
            self.slots[index] = OrderSlot::Occupied(updated);
        }
        Ok(match reduction {
            Reduction::Execution {
                match_number,
                execution_price,
                printable,
            } => ItchOrderBookUpdate::Executed {
                order_reference_number,
                stock_locate: header.stock_locate,
                executed_shares: shares,
                remaining_shares,
                match_number,
                execution_price,
                printable,
            },
            Reduction::Cancellation => ItchOrderBookUpdate::Canceled {
                order_reference_number,
                stock_locate: header.stock_locate,
                canceled_shares: shares,
                remaining_shares,
            },
        })
    }

    fn apply_delete(
        &mut self,
        message: &ItchOrderDelete,
    ) -> Result<ItchOrderBookUpdate, ItchOrderBookError> {
        let index = self.find_index(message.order_reference_number).ok_or(
            ItchOrderBookError::MissingOrder {
                order_reference_number: message.order_reference_number,
            },
        )?;
        let order = match self.slots[index] {
            OrderSlot::Occupied(order) => order,
            OrderSlot::Empty | OrderSlot::Deleted => {
                return Err(ItchOrderBookError::MissingOrder {
                    order_reference_number: message.order_reference_number,
                })
            }
        };
        self.validate_locate(&order, message.header.stock_locate)?;
        self.slots[index] = OrderSlot::Deleted;
        self.active_count -= 1;
        Ok(ItchOrderBookUpdate::Deleted { order })
    }

    fn apply_replace(
        &mut self,
        message: &ItchOrderReplace,
    ) -> Result<ItchOrderBookUpdate, ItchOrderBookError> {
        if message.shares == 0 {
            return Err(ItchOrderBookError::InvalidShares {
                message_type: message.header.message_type,
            });
        }
        let original_index = self
            .find_index(message.original_order_reference_number)
            .ok_or(ItchOrderBookError::MissingOrder {
                order_reference_number: message.original_order_reference_number,
            })?;
        let original = match self.slots[original_index] {
            OrderSlot::Occupied(order) => order,
            OrderSlot::Empty | OrderSlot::Deleted => {
                return Err(ItchOrderBookError::MissingOrder {
                    order_reference_number: message.original_order_reference_number,
                })
            }
        };
        self.validate_locate(&original, message.header.stock_locate)?;
        if self
            .find_index(message.new_order_reference_number)
            .is_some()
        {
            return Err(ItchOrderBookError::ReplacementOrderExists {
                order_reference_number: message.new_order_reference_number,
            });
        }
        let replacement = ItchOrder {
            order_reference_number: message.new_order_reference_number,
            stock_locate: original.stock_locate,
            buy_sell_indicator: original.buy_sell_indicator,
            shares: message.shares,
            stock: original.stock,
            price: message.price,
            attribution: original.attribution,
            has_attribution: original.has_attribution,
        };
        let replacement_index = self.find_insert_index_excluding(
            message.new_order_reference_number,
            Some(original_index),
        )?;
        self.slots[original_index] = OrderSlot::Deleted;
        self.slots[replacement_index] = OrderSlot::Occupied(replacement);
        Ok(ItchOrderBookUpdate::Replaced {
            original_order_reference_number: message.original_order_reference_number,
            order: replacement,
        })
    }

    fn validate_locate(&self, order: &ItchOrder, actual: u16) -> Result<(), ItchOrderBookError> {
        if order.stock_locate == actual {
            Ok(())
        } else {
            Err(ItchOrderBookError::StockLocateMismatch {
                order_reference_number: order.order_reference_number,
                expected: order.stock_locate,
                actual,
            })
        }
    }

    fn find_index(&self, order_reference_number: u64) -> Option<usize> {
        let mask = self.slots.len() - 1;
        let mut index = hash_order_reference(order_reference_number) & mask;
        for _ in 0..self.slots.len() {
            match self.slots[index] {
                OrderSlot::Empty => return None,
                OrderSlot::Deleted => {}
                OrderSlot::Occupied(order)
                    if order.order_reference_number == order_reference_number =>
                {
                    return Some(index);
                }
                OrderSlot::Occupied(_) => {}
            }
            index = (index + 1) & mask;
        }
        None
    }

    fn find_insert_index(&self, order_reference_number: u64) -> Result<usize, ItchOrderBookError> {
        self.find_insert_index_excluding(order_reference_number, None)
    }

    fn find_insert_index_excluding(
        &self,
        order_reference_number: u64,
        excluded_index: Option<usize>,
    ) -> Result<usize, ItchOrderBookError> {
        let mask = self.slots.len() - 1;
        let mut index = hash_order_reference(order_reference_number) & mask;
        let mut first_deleted = None;
        for _ in 0..self.slots.len() {
            let slot = if excluded_index == Some(index) {
                OrderSlot::Deleted
            } else {
                self.slots[index]
            };
            match slot {
                OrderSlot::Empty => {
                    return Ok(first_deleted.unwrap_or(index));
                }
                OrderSlot::Deleted => {
                    if first_deleted.is_none() {
                        first_deleted = Some(index);
                    }
                }
                OrderSlot::Occupied(order)
                    if order.order_reference_number == order_reference_number =>
                {
                    return Err(ItchOrderBookError::DuplicateOrder {
                        order_reference_number,
                    });
                }
                OrderSlot::Occupied(_) => {}
            }
            index = (index + 1) & mask;
        }
        first_deleted.ok_or(ItchOrderBookError::CapacityExceeded {
            capacity: self.capacity(),
        })
    }
}

fn order_reference_number(message: &ItchMessage<'_>) -> Option<u64> {
    match message {
        ItchMessage::AddOrder(order) => Some(order.order_reference_number),
        ItchMessage::AddOrderWithMpid(order) => Some(order.order_reference_number),
        ItchMessage::OrderExecuted(order) => Some(order.order_reference_number),
        ItchMessage::OrderExecutedWithPrice(order) => Some(order.order_reference_number),
        ItchMessage::OrderCancel(order) => Some(order.order_reference_number),
        ItchMessage::OrderDelete(order) => Some(order.order_reference_number),
        ItchMessage::OrderReplace(order) => Some(order.original_order_reference_number),
        _ => None,
    }
}

fn hash_order_reference(value: u64) -> usize {
    value
        .wrapping_mul(11_400_714_819_323_198_485)
        .rotate_left(17) as usize
}

fn validate_snapshot_orders(
    orders: &[ItchOrder],
    capacity: usize,
) -> Result<(), ItchOrderBookSnapshotError> {
    if orders.len() > capacity {
        return Err(ItchOrderBookSnapshotError::CapacityExceeded {
            capacity,
            required: orders.len(),
        });
    }
    for (index, order) in orders.iter().enumerate() {
        validate_snapshot_order(index, order)?;
        if orders[..index]
            .iter()
            .any(|existing| existing.order_reference_number == order.order_reference_number)
        {
            return Err(ItchOrderBookSnapshotError::DuplicateOrder {
                index,
                order_reference_number: order.order_reference_number,
            });
        }
    }
    Ok(())
}

fn validate_snapshot_order(
    index: usize,
    order: &ItchOrder,
) -> Result<(), ItchOrderBookSnapshotError> {
    let error = if order.stock_locate == 0 {
        Some(ItchOrderBookError::InvalidStockLocate {
            message_type: ItchMessageType::AddOrder,
        })
    } else if ItchOrderSide::from_byte(order.buy_sell_indicator).is_none() {
        Some(ItchOrderBookError::InvalidSide {
            order_reference_number: order.order_reference_number,
            value: order.buy_sell_indicator,
        })
    } else if order.shares == 0 {
        Some(ItchOrderBookError::InvalidShares {
            message_type: ItchMessageType::AddOrder,
        })
    } else {
        None
    };
    match error {
        Some(error) => Err(ItchOrderBookSnapshotError::InvalidOrder { index, error }),
        None => Ok(()),
    }
}

fn copy_field<const N: usize>(
    value: &[u8],
    field: &'static str,
) -> Result<[u8; N], ItchOrderBookError> {
    if value.len() != N {
        return Err(ItchOrderBookError::InvalidFieldLength {
            field,
            expected: N,
            actual: value.len(),
        });
    }
    let mut copied = [0_u8; N];
    copied.copy_from_slice(value);
    Ok(copied)
}

fn trim_right_spaces(value: &[u8]) -> &[u8] {
    let mut end = value.len();
    while end > 0 && value[end - 1] == b' ' {
        end -= 1;
    }
    &value[..end]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itch::{
        ItchAddOrder, ItchOrderCancel, ItchOrderExecuted, ItchOrderExecutedWithPrice,
    };

    fn header(message_type: ItchMessageType, stock_locate: u16) -> ItchHeader {
        ItchHeader {
            message_type,
            stock_locate,
            tracking_number: 7,
            timestamp_ns: 8,
        }
    }

    fn add(reference: u64, locate: u16, side: u8, shares: u32) -> ItchMessage<'static> {
        ItchMessage::AddOrder(ItchAddOrder {
            header: header(ItchMessageType::AddOrder, locate),
            order_reference_number: reference,
            buy_sell_indicator: side,
            shares,
            stock: b"AAPL    ",
            price: 123_4500,
        })
    }

    #[test]
    fn validates_capacity_and_reuses_deleted_slots() {
        assert!(matches!(
            ItchOrderBook::new(0),
            Err(ItchOrderBookConfigError::ZeroCapacity)
        ));
        assert!(matches!(
            ItchOrderBook::new(3),
            Err(ItchOrderBookConfigError::CapacityNotPowerOfTwo { capacity: 3 })
        ));
        let mut book = ItchOrderBook::new(2).unwrap();
        book.apply_message(&add(1, 7, b'B', 10)).unwrap();
        book.apply_message(&add(2, 7, b'S', 20)).unwrap();
        assert_eq!(book.len(), 2);
        assert!(matches!(
            book.apply_message(&add(3, 7, b'B', 30)),
            Err(ItchOrderBookError::CapacityExceeded { capacity: 2 })
        ));
        assert!(book.remove(1).is_some());
        book.apply_message(&add(3, 7, b'B', 30)).unwrap();
        assert_eq!(book.len(), 2);
    }

    #[test]
    fn adds_copies_fixed_fields_and_rejects_duplicate_or_invalid_adds() {
        let mut book = ItchOrderBook::new(8).unwrap();
        let message = add(11, 42, b'B', 100);
        let update = book.apply_message(&message).unwrap();
        let ItchOrderBookUpdate::Added { order } = update else {
            panic!("expected add update");
        };
        assert_eq!(order.symbol(), b"AAPL");
        assert_eq!(order.side(), Some(ItchOrderSide::Buy));
        assert_eq!(book.get(11), Some(&order));
        assert!(matches!(
            book.apply_message(&add(11, 42, b'B', 100)),
            Err(ItchOrderBookError::DuplicateOrder {
                order_reference_number: 11
            })
        ));
        assert!(matches!(
            book.apply_message(&add(12, 42, b'?', 100)),
            Err(ItchOrderBookError::InvalidSide {
                order_reference_number: 12,
                value: b'?'
            })
        ));
        assert!(matches!(
            book.apply_message(&add(12, 42, b'B', 0)),
            Err(ItchOrderBookError::InvalidShares {
                message_type: ItchMessageType::AddOrder
            })
        ));
        assert!(matches!(
            book.apply_message(&add(12, 0, b'B', 10)),
            Err(ItchOrderBookError::InvalidStockLocate {
                message_type: ItchMessageType::AddOrder
            })
        ));
    }

    #[test]
    fn executes_and_cancels_cumulatively_until_the_order_is_removed() {
        let mut book = ItchOrderBook::new(8).unwrap();
        book.apply_message(&add(21, 9, b'S', 100)).unwrap();
        let executed = ItchMessage::OrderExecuted(ItchOrderExecuted {
            header: header(ItchMessageType::OrderExecuted, 9),
            order_reference_number: 21,
            executed_shares: 40,
            match_number: 101,
        });
        assert_eq!(
            book.apply_message(&executed).unwrap(),
            ItchOrderBookUpdate::Executed {
                order_reference_number: 21,
                stock_locate: 9,
                executed_shares: 40,
                remaining_shares: 60,
                match_number: 101,
                execution_price: None,
                printable: None,
            }
        );
        let canceled = ItchMessage::OrderCancel(ItchOrderCancel {
            header: header(ItchMessageType::OrderCancel, 9),
            order_reference_number: 21,
            canceled_shares: 60,
        });
        assert_eq!(
            book.apply_message(&canceled).unwrap(),
            ItchOrderBookUpdate::Canceled {
                order_reference_number: 21,
                stock_locate: 9,
                canceled_shares: 60,
                remaining_shares: 0,
            }
        );
        assert!(book.is_empty());
    }

    #[test]
    fn rejects_mismatched_or_excessive_reductions_without_mutating_state() {
        let mut book = ItchOrderBook::new(8).unwrap();
        book.apply_message(&add(31, 3, b'B', 50)).unwrap();
        let before = *book.get(31).unwrap();
        let message = ItchMessage::OrderExecuted(ItchOrderExecuted {
            header: header(ItchMessageType::OrderExecuted, 4),
            order_reference_number: 31,
            executed_shares: 10,
            match_number: 1,
        });
        assert!(matches!(
            book.apply_message(&message),
            Err(ItchOrderBookError::StockLocateMismatch { .. })
        ));
        assert_eq!(book.get(31), Some(&before));

        let excessive = ItchMessage::OrderCancel(ItchOrderCancel {
            header: header(ItchMessageType::OrderCancel, 3),
            order_reference_number: 31,
            canceled_shares: 51,
        });
        assert!(matches!(
            book.apply_message(&excessive),
            Err(ItchOrderBookError::InsufficientShares {
                available: 50,
                requested: 51,
                ..
            })
        ));
        assert_eq!(book.get(31), Some(&before));
    }

    #[test]
    fn replacement_retains_identity_fields_and_is_atomic() {
        let mut book = ItchOrderBook::new(8).unwrap();
        book.apply_message(&add(41, 5, b'S', 100)).unwrap();
        book.apply_message(&add(42, 5, b'B', 20)).unwrap();
        let conflict = ItchMessage::OrderReplace(ItchOrderReplace {
            header: header(ItchMessageType::OrderReplace, 5),
            original_order_reference_number: 41,
            new_order_reference_number: 42,
            shares: 70,
            price: 2_0000,
        });
        assert!(matches!(
            book.apply_message(&conflict),
            Err(ItchOrderBookError::ReplacementOrderExists {
                order_reference_number: 42
            })
        ));
        assert!(book.contains(41));
        assert_eq!(book.get(41).unwrap().shares, 100);

        let replacement = ItchMessage::OrderReplace(ItchOrderReplace {
            header: header(ItchMessageType::OrderReplace, 5),
            original_order_reference_number: 41,
            new_order_reference_number: 43,
            shares: 70,
            price: 2_0000,
        });
        let update = book.apply_message(&replacement).unwrap();
        let ItchOrderBookUpdate::Replaced { order, .. } = update else {
            panic!("expected replacement update");
        };
        assert_eq!(order.order_reference_number, 43);
        assert_eq!(order.buy_sell_indicator, b'S');
        assert_eq!(order.symbol(), b"AAPL");
        assert!(!book.contains(41));
        assert_eq!(book.get(43), Some(&order));
        assert_eq!(book.len(), 2);
    }

    #[test]
    fn rejects_non_book_messages_and_supports_explicit_reset() {
        let mut book = ItchOrderBook::new(8).unwrap();
        let message = ItchMessage::BrokenTrade(crate::itch::ItchBrokenTrade {
            header: header(ItchMessageType::BrokenTrade, 0),
            match_number: 99,
        });
        assert!(matches!(
            book.apply_message(&message),
            Err(ItchOrderBookError::UnsupportedMessageType {
                message_type: ItchMessageType::BrokenTrade
            })
        ));
        book.apply_message(&add(51, 7, b'B', 10)).unwrap();
        book.reset();
        assert!(book.is_empty());
        assert_eq!(book.capacity(), 8);
    }

    #[test]
    fn executes_with_price_preserves_execution_metadata() {
        let mut book = ItchOrderBook::new(8).unwrap();
        book.apply_message(&add(61, 7, b'B', 25)).unwrap();
        let message = ItchMessage::OrderExecutedWithPrice(ItchOrderExecutedWithPrice {
            header: header(ItchMessageType::OrderExecutedWithPrice, 7),
            order_reference_number: 61,
            executed_shares: 5,
            match_number: 77,
            printable: b'N',
            execution_price: 1_2345,
        });
        assert_eq!(
            book.apply_message(&message).unwrap(),
            ItchOrderBookUpdate::Executed {
                order_reference_number: 61,
                stock_locate: 7,
                executed_shares: 5,
                remaining_shares: 20,
                match_number: 77,
                execution_price: Some(1_2345),
                printable: Some(b'N'),
            }
        );
    }

    #[test]
    fn snapshot_builder_accepts_adds_and_installs_atomically() {
        let mut snapshot = ItchOrderBookSnapshot::new(2).unwrap();
        snapshot.push_message(&add(71, 7, b'B', 25)).unwrap();
        snapshot.push_message(&add(72, 7, b'S', 50)).unwrap();
        assert_eq!(snapshot.len(), 2);
        assert_eq!(snapshot.iter().map(|order| order.shares).sum::<u32>(), 75);

        let mut book = ItchOrderBook::new(4).unwrap();
        book.apply_message(&add(99, 7, b'B', 10)).unwrap();
        snapshot.install_into(&mut book).unwrap();

        assert_eq!(book.len(), 2);
        assert!(!book.contains(99));
        assert_eq!(book.get(71).unwrap().shares, 25);
        assert_eq!(book.get(72).unwrap().side(), Some(ItchOrderSide::Sell));
    }

    #[test]
    fn snapshot_rejects_duplicate_invalid_and_unsupported_entries_without_mutation() {
        let mut book = ItchOrderBook::new(4).unwrap();
        book.apply_message(&add(81, 7, b'B', 10)).unwrap();
        let before = *book.get(81).unwrap();

        let duplicate = [
            ItchOrder {
                order_reference_number: 90,
                stock_locate: 7,
                buy_sell_indicator: b'B',
                shares: 10,
                stock: *b"AAPL    ",
                price: 100,
                attribution: [b' '; 4],
                has_attribution: false,
            },
            ItchOrder {
                order_reference_number: 90,
                stock_locate: 7,
                buy_sell_indicator: b'S',
                shares: 20,
                stock: *b"AAPL    ",
                price: 101,
                attribution: [b' '; 4],
                has_attribution: false,
            },
        ];
        assert!(matches!(
            book.install_snapshot(&duplicate),
            Err(ItchOrderBookSnapshotError::DuplicateOrder {
                index: 1,
                order_reference_number: 90
            })
        ));
        assert_eq!(book.get(81), Some(&before));

        let invalid = [ItchOrder {
            order_reference_number: 91,
            stock_locate: 7,
            buy_sell_indicator: b'?',
            shares: 10,
            stock: *b"AAPL    ",
            price: 100,
            attribution: [b' '; 4],
            has_attribution: false,
        }];
        assert!(matches!(
            book.install_snapshot(&invalid),
            Err(ItchOrderBookSnapshotError::InvalidOrder {
                index: 0,
                error: ItchOrderBookError::InvalidSide { value: b'?', .. }
            })
        ));
        assert_eq!(book.get(81), Some(&before));

        let mut builder = ItchOrderBookSnapshot::new(2).unwrap();
        let cancel = ItchMessage::OrderCancel(ItchOrderCancel {
            header: header(ItchMessageType::OrderCancel, 7),
            order_reference_number: 81,
            canceled_shares: 1,
        });
        assert!(matches!(
            builder.push_message(&cancel),
            Err(ItchOrderBookSnapshotError::UnsupportedMessageType {
                message_type: ItchMessageType::OrderCancel
            })
        ));
    }
}
