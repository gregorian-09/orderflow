//! Borrowed Nasdaq TotalView-ITCH 5.0 payload decoding.
//!
//! This module deliberately stops at the ITCH payload boundary. SoupBinTCP,
//! MoldUDP64, session recovery, stock-locate mapping, and order-book
//! reconstruction are separate contracts and must not be inferred from a
//! successfully decoded payload.

use std::error::Error;
use std::fmt;

use crate::{BinaryByteOrder, BinaryDecodeError, ByteCursor};

/// Official specification identifier implemented by [`NasdaqItch5Codec`].
pub const NASDAQ_TOTALVIEW_ITCH_5_SPECIFICATION: &str = "Nasdaq TotalView-ITCH 5.0 (2015-03-06)";

const BIG_ENDIAN: BinaryByteOrder = BinaryByteOrder::BigEndian;

/// Message identifier defined by the Nasdaq TotalView-ITCH 5.0 payload
/// specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMessageType {
    /// System event (`S`).
    SystemEvent,
    /// Stock directory (`R`).
    StockDirectory,
    /// Stock trading action (`H`).
    StockTradingAction,
    /// Reg SHO restriction (`Y`).
    RegShoRestriction,
    /// Market participant position (`L`).
    MarketParticipantPosition,
    /// Market-wide circuit-breaker decline levels (`V`).
    MwcbDeclineLevel,
    /// Market-wide circuit-breaker status (`W`).
    MwcbStatus,
    /// IPO quoting-period update (`K`).
    IpoQuotingPeriodUpdate,
    /// Add order without MPID attribution (`A`).
    AddOrder,
    /// Add order with MPID attribution (`F`).
    AddOrderWithMpid,
    /// Order executed at the displayed price (`E`).
    OrderExecuted,
    /// Order executed with an execution price (`C`).
    OrderExecutedWithPrice,
    /// Partial order cancel (`X`).
    OrderCancel,
    /// Full order delete (`D`).
    OrderDelete,
    /// Order replacement (`U`).
    OrderReplace,
    /// Non-cross trade (`P`).
    Trade,
    /// Cross trade (`Q`).
    CrossTrade,
    /// Broken trade or order execution (`B`).
    BrokenTrade,
    /// Net order imbalance indicator (`I`).
    Noii,
    /// Retail price improvement indicator (`N`).
    Rpii,
}

impl ItchMessageType {
    /// Converts a wire message-type byte to a known ITCH message type.
    pub const fn from_byte(value: u8) -> Option<Self> {
        Some(match value {
            b'S' => Self::SystemEvent,
            b'R' => Self::StockDirectory,
            b'H' => Self::StockTradingAction,
            b'Y' => Self::RegShoRestriction,
            b'L' => Self::MarketParticipantPosition,
            b'V' => Self::MwcbDeclineLevel,
            b'W' => Self::MwcbStatus,
            b'K' => Self::IpoQuotingPeriodUpdate,
            b'A' => Self::AddOrder,
            b'F' => Self::AddOrderWithMpid,
            b'E' => Self::OrderExecuted,
            b'C' => Self::OrderExecutedWithPrice,
            b'X' => Self::OrderCancel,
            b'D' => Self::OrderDelete,
            b'U' => Self::OrderReplace,
            b'P' => Self::Trade,
            b'Q' => Self::CrossTrade,
            b'B' => Self::BrokenTrade,
            b'I' => Self::Noii,
            b'N' => Self::Rpii,
            _ => return None,
        })
    }

    /// Returns the one-byte wire identifier for this message type.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::SystemEvent => b'S',
            Self::StockDirectory => b'R',
            Self::StockTradingAction => b'H',
            Self::RegShoRestriction => b'Y',
            Self::MarketParticipantPosition => b'L',
            Self::MwcbDeclineLevel => b'V',
            Self::MwcbStatus => b'W',
            Self::IpoQuotingPeriodUpdate => b'K',
            Self::AddOrder => b'A',
            Self::AddOrderWithMpid => b'F',
            Self::OrderExecuted => b'E',
            Self::OrderExecutedWithPrice => b'C',
            Self::OrderCancel => b'X',
            Self::OrderDelete => b'D',
            Self::OrderReplace => b'U',
            Self::Trade => b'P',
            Self::CrossTrade => b'Q',
            Self::BrokenTrade => b'B',
            Self::Noii => b'I',
            Self::Rpii => b'N',
        }
    }

    /// Returns the legacy decoder length for this message type.
    ///
    /// Stock Trading Action (`H`) retains the historical value 26 for API
    /// compatibility; the protocol payload is 25 bytes. Use [`Self::wire_length`]
    /// for canonical wire lengths. The decoder accepts both `H` forms.
    pub const fn expected_length(self) -> usize {
        match self {
            Self::SystemEvent => 12,
            Self::StockDirectory => 39,
            Self::StockTradingAction => 26,
            Self::RegShoRestriction => 20,
            Self::MarketParticipantPosition => 26,
            Self::MwcbDeclineLevel => 35,
            Self::MwcbStatus => 12,
            Self::IpoQuotingPeriodUpdate => 28,
            Self::AddOrder => 36,
            Self::AddOrderWithMpid => 40,
            Self::OrderExecuted => 31,
            Self::OrderExecutedWithPrice => 36,
            Self::OrderCancel => 23,
            Self::OrderDelete => 19,
            Self::OrderReplace => 35,
            Self::Trade => 44,
            Self::CrossTrade => 40,
            Self::BrokenTrade => 19,
            Self::Noii => 50,
            Self::Rpii => 20,
        }
    }

    /// Returns the canonical payload length in the pinned ITCH 5.0 specification.
    ///
    /// Stock Trading Action is 25 bytes, including the common header and all
    /// four reason bytes. This differs from its legacy [`Self::expected_length`]
    /// result; all other supported message types have the same length in both.
    pub const fn wire_length(self) -> usize {
        match self {
            Self::StockTradingAction => 25,
            _ => self.expected_length(),
        }
    }
}

impl fmt::Display for ItchMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SystemEvent => "system event",
            Self::StockDirectory => "stock directory",
            Self::StockTradingAction => "stock trading action",
            Self::RegShoRestriction => "Reg SHO restriction",
            Self::MarketParticipantPosition => "market participant position",
            Self::MwcbDeclineLevel => "MWCB decline level",
            Self::MwcbStatus => "MWCB status",
            Self::IpoQuotingPeriodUpdate => "IPO quoting-period update",
            Self::AddOrder => "add order",
            Self::AddOrderWithMpid => "add order with MPID",
            Self::OrderExecuted => "order executed",
            Self::OrderExecutedWithPrice => "order executed with price",
            Self::OrderCancel => "order cancel",
            Self::OrderDelete => "order delete",
            Self::OrderReplace => "order replace",
            Self::Trade => "trade",
            Self::CrossTrade => "cross trade",
            Self::BrokenTrade => "broken trade",
            Self::Noii => "NOII",
            Self::Rpii => "RPII",
        })
    }
}

/// Failure returned when an ITCH payload violates the pinned message contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchDecodeError {
    /// The binary cursor could not read a complete field.
    Binary(BinaryDecodeError),
    /// The first byte is not one of the message types in ITCH 5.0.
    UnknownMessageType {
        /// Unrecognized wire identifier.
        message_type: u8,
    },
    /// The frame length matches neither the canonical length nor a supported
    /// compatibility length for the selected message type.
    InvalidLength {
        /// Known message type whose length was checked.
        message_type: ItchMessageType,
        /// Legacy expected length in bytes, retained for diagnostic compatibility.
        expected: usize,
        /// Supplied frame length in bytes.
        actual: usize,
    },
    /// A fixed-width alpha field contains a non-ASCII byte.
    NonAscii {
        /// Field name from the ITCH specification.
        field: &'static str,
        /// Zero-based byte offset of the invalid byte.
        offset: usize,
        /// Invalid byte value.
        value: u8,
    },
}

impl fmt::Display for ItchDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => error.fmt(f),
            Self::UnknownMessageType { message_type } => {
                write!(f, "unknown ITCH message type 0x{message_type:02x}")
            }
            Self::InvalidLength {
                message_type,
                expected,
                actual,
            } => write!(
                f,
                "invalid {message_type} length: expected {expected} bytes, received {actual}"
            ),
            Self::NonAscii {
                field,
                offset,
                value,
            } => write!(
                f,
                "non-ASCII byte 0x{value:02x} in ITCH {field} at offset {offset}"
            ),
        }
    }
}

impl Error for ItchDecodeError {}

impl From<BinaryDecodeError> for ItchDecodeError {
    fn from(error: BinaryDecodeError) -> Self {
        Self::Binary(error)
    }
}

/// Common fields present at the beginning of every stock-related ITCH message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchHeader {
    /// Decoded message type.
    pub message_type: ItchMessageType,
    /// Day-specific stock locate code; zero for non-stock messages.
    pub stock_locate: u16,
    /// Nasdaq internal tracking number.
    pub tracking_number: u16,
    /// Nanoseconds since midnight in the feed's exchange clock domain.
    pub timestamp_ns: u64,
}

/// System event message (`S`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchSystemEvent {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// System event code, such as `O`, `S`, `Q`, `M`, `E`, or `C`.
    pub event_code: u8,
}

/// Stock directory message (`R`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchStockDirectory<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Listing market or market-tier code.
    pub market_category: u8,
    /// Financial status indicator.
    pub financial_status: u8,
    /// Number of shares in one round lot.
    pub round_lot_size: u32,
    /// Whether the issue accepts round lots only.
    pub round_lots_only: u8,
    /// Nasdaq issue classification code.
    pub issue_classification: u8,
    /// Two-byte issue subtype code.
    pub issue_sub_type: &'a [u8],
    /// Live, test, or demo authenticity code.
    pub authenticity: u8,
    /// Regulation SHO threshold indicator.
    pub short_sale_threshold_indicator: u8,
    /// IPO flag.
    pub ipo_flag: u8,
    /// Limit-up/limit-down reference price tier.
    pub luld_reference_price_tier: u8,
    /// Exchange-traded-product flag.
    pub etp_flag: u8,
    /// Integral ETP leverage factor.
    pub etp_leverage_factor: u32,
    /// Inverse ETP indicator.
    pub inverse_indicator: u8,
}

/// Stock trading action message (`H`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchStockTradingAction<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Trading state, such as halted, quotation-only, or trading.
    pub trading_state: u8,
    /// Reserved field carried by the wire message.
    pub reserved: u8,
    /// Four-byte trading-action reason code.
    pub reason: &'a [u8],
}

/// Regulation SHO restriction message (`Y`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchRegShoRestriction<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Restriction action: `0`, `1`, or `2`.
    pub reg_sho_action: u8,
}

/// Market participant position message (`L`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchMarketParticipantPosition<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Four-byte market participant identifier.
    pub mpid: &'a [u8],
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Primary market maker indicator.
    pub primary_market_maker: u8,
    /// Market maker mode.
    pub market_maker_mode: u8,
    /// Market participant state.
    pub market_participant_state: u8,
}

/// Market-wide circuit-breaker decline-level message (`V`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchMwcbDeclineLevel {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Level-one price encoded with eight implied decimal places.
    pub level_one_price: u64,
    /// Level-two price encoded with eight implied decimal places.
    pub level_two_price: u64,
    /// Level-three price encoded with eight implied decimal places.
    pub level_three_price: u64,
}

/// Market-wide circuit-breaker status message (`W`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchMwcbStatus {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Breached level: `1`, `2`, or `3`.
    pub breached_level: u8,
}

/// IPO quoting-period update message (`K`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchIpoQuotingPeriodUpdate<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Release time in seconds since midnight.
    pub ipo_quotation_release_time: u32,
    /// `A` for anticipated release or `C` for canceled/postponed release.
    pub ipo_quotation_release_qualifier: u8,
    /// IPO price encoded with four implied decimal places.
    pub ipo_price: u32,
}

/// Add-order message (`A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchAddOrder<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Day-unique order reference number.
    pub order_reference_number: u64,
    /// Buy/sell indicator, normally `B` or `S`.
    pub buy_sell_indicator: u8,
    /// Displayed share quantity.
    pub shares: u32,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Display price encoded with four implied decimal places.
    pub price: u32,
}

/// Add-order message with MPID attribution (`F`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchAddOrderWithMpid<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Day-unique order reference number.
    pub order_reference_number: u64,
    /// Buy/sell indicator, normally `B` or `S`.
    pub buy_sell_indicator: u8,
    /// Displayed share quantity.
    pub shares: u32,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Display price encoded with four implied decimal places.
    pub price: u32,
    /// Four-byte Nasdaq market participant identifier.
    pub attribution: &'a [u8],
}

/// Order-executed message (`E`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchOrderExecuted {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Reference number of the executed order.
    pub order_reference_number: u64,
    /// Number of shares executed.
    pub executed_shares: u32,
    /// Day-unique execution match number.
    pub match_number: u64,
}

/// Order-executed-with-price message (`C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchOrderExecutedWithPrice {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Reference number of the executed order.
    pub order_reference_number: u64,
    /// Number of shares executed.
    pub executed_shares: u32,
    /// Day-unique execution match number.
    pub match_number: u64,
    /// `Y` when included in time-and-sales calculations, otherwise `N`.
    pub printable: u8,
    /// Execution price encoded with four implied decimal places.
    pub execution_price: u32,
}

/// Partial order-cancel message (`X`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchOrderCancel {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Reference number of the reduced order.
    pub order_reference_number: u64,
    /// Number of shares removed from display quantity.
    pub canceled_shares: u32,
}

/// Full order-delete message (`D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchOrderDelete {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Reference number of the canceled order.
    pub order_reference_number: u64,
}

/// Order-replace message (`U`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchOrderReplace {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Reference number of the replaced order.
    pub original_order_reference_number: u64,
    /// New reference number used after replacement.
    pub new_order_reference_number: u64,
    /// New total displayed quantity.
    pub shares: u32,
    /// New display price encoded with four implied decimal places.
    pub price: u32,
}

/// Non-cross trade message (`P`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchTrade<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Reference number of the resting order, often zero for non-displayed orders.
    pub order_reference_number: u64,
    /// Buy/sell indicator supplied by the feed.
    pub buy_sell_indicator: u8,
    /// Number of shares matched.
    pub shares: u32,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Match price encoded with four implied decimal places.
    pub price: u32,
    /// Session-unique match number.
    pub match_number: u64,
}

/// Cross-trade message (`Q`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchCrossTrade<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Number of shares matched in the cross.
    pub shares: u64,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Cross price encoded with four implied decimal places.
    pub cross_price: u32,
    /// Day-unique cross match number.
    pub match_number: u64,
    /// Cross session code, such as opening, closing, or halted/IPO.
    pub cross_type: u8,
}

/// Broken-trade message (`B`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchBrokenTrade {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Match number of the previously published execution that was broken.
    pub match_number: u64,
}

/// Net order imbalance indicator message (`I`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchNoii<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Shares eligible to match at the current reference price.
    pub paired_shares: u64,
    /// Shares not paired at the current reference price.
    pub imbalance_shares: u64,
    /// Imbalance direction: buy, sell, none, or insufficient data.
    pub imbalance_direction: u8,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Hypothetical cross-only clearing price, four implied decimals.
    pub far_price: u32,
    /// Hypothetical continuous-and-cross clearing price, four implied decimals.
    pub near_price: u32,
    /// Reference price used to calculate the NOII values, four implied decimals.
    pub current_reference_price: u32,
    /// Cross session code.
    pub cross_type: u8,
    /// Absolute near-price variation bucket.
    pub price_variation_indicator: u8,
}

/// Retail price improvement indicator message (`N`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchRpii<'a> {
    /// Common ITCH message header.
    pub header: ItchHeader,
    /// Eight-byte right-padded security symbol.
    pub stock: &'a [u8],
    /// Retail interest flag: buy, sell, both, or none.
    pub interest_flag: u8,
}

/// Borrowed typed view of one complete TotalView-ITCH 5.0 payload message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMessage<'a> {
    /// System event message.
    SystemEvent(ItchSystemEvent),
    /// Stock directory message.
    StockDirectory(ItchStockDirectory<'a>),
    /// Stock trading action message.
    StockTradingAction(ItchStockTradingAction<'a>),
    /// Reg SHO restriction message.
    RegShoRestriction(ItchRegShoRestriction<'a>),
    /// Market participant position message.
    MarketParticipantPosition(ItchMarketParticipantPosition<'a>),
    /// MWCB decline-level message.
    MwcbDeclineLevel(ItchMwcbDeclineLevel),
    /// MWCB status message.
    MwcbStatus(ItchMwcbStatus),
    /// IPO quoting-period update message.
    IpoQuotingPeriodUpdate(ItchIpoQuotingPeriodUpdate<'a>),
    /// Add order without attribution.
    AddOrder(ItchAddOrder<'a>),
    /// Add order with MPID attribution.
    AddOrderWithMpid(ItchAddOrderWithMpid<'a>),
    /// Order executed at displayed price.
    OrderExecuted(ItchOrderExecuted),
    /// Order executed with a different execution price.
    OrderExecutedWithPrice(ItchOrderExecutedWithPrice),
    /// Partial order cancel.
    OrderCancel(ItchOrderCancel),
    /// Full order delete.
    OrderDelete(ItchOrderDelete),
    /// Order replacement.
    OrderReplace(ItchOrderReplace),
    /// Non-cross trade.
    Trade(ItchTrade<'a>),
    /// Cross trade.
    CrossTrade(ItchCrossTrade<'a>),
    /// Broken trade.
    BrokenTrade(ItchBrokenTrade),
    /// NOII message.
    Noii(ItchNoii<'a>),
    /// RPII message.
    Rpii(ItchRpii<'a>),
}

impl<'a> ItchMessage<'a> {
    /// Returns the common header for the decoded message.
    pub const fn header(&self) -> &ItchHeader {
        match self {
            Self::SystemEvent(message) => &message.header,
            Self::StockDirectory(message) => &message.header,
            Self::StockTradingAction(message) => &message.header,
            Self::RegShoRestriction(message) => &message.header,
            Self::MarketParticipantPosition(message) => &message.header,
            Self::MwcbDeclineLevel(message) => &message.header,
            Self::MwcbStatus(message) => &message.header,
            Self::IpoQuotingPeriodUpdate(message) => &message.header,
            Self::AddOrder(message) => &message.header,
            Self::AddOrderWithMpid(message) => &message.header,
            Self::OrderExecuted(message) => &message.header,
            Self::OrderExecutedWithPrice(message) => &message.header,
            Self::OrderCancel(message) => &message.header,
            Self::OrderDelete(message) => &message.header,
            Self::OrderReplace(message) => &message.header,
            Self::Trade(message) => &message.header,
            Self::CrossTrade(message) => &message.header,
            Self::BrokenTrade(message) => &message.header,
            Self::Noii(message) => &message.header,
            Self::Rpii(message) => &message.header,
        }
    }

    /// Returns the message type without inspecting the borrowed payload again.
    pub const fn message_type(&self) -> ItchMessageType {
        self.header().message_type
    }
}

/// Zero-sized decoder for the pinned Nasdaq TotalView-ITCH 5.0 payload format.
#[derive(Debug, Clone, Copy, Default)]
pub struct NasdaqItch5Codec;

impl NasdaqItch5Codec {
    /// Creates the payload decoder.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes one complete ITCH message without allocating or copying alpha fields.
    pub fn decode<'a>(&self, frame: &'a [u8]) -> Result<ItchMessage<'a>, ItchDecodeError> {
        decode_itch5(frame)
    }
}

/// Returns the legacy decoder length for a known ITCH message-type byte.
///
/// `H` retains the historical value 26. Use [`itch5_wire_message_length`] for
/// the canonical wire length (25 for `H`). Unknown message types return `None`.
pub const fn itch5_message_length(message_type: u8) -> Option<usize> {
    match ItchMessageType::from_byte(message_type) {
        Some(message_type) => Some(message_type.expected_length()),
        None => None,
    }
}

/// Returns the canonical wire payload length for a supported ITCH type byte.
///
/// Lengths exclude transport framing. Unknown message types return `None`.
///
/// # Example
/// ```
/// use of_adapters::itch::{itch5_message_length, itch5_wire_message_length};
/// assert_eq!(itch5_wire_message_length(b'H'), Some(25));
/// assert_eq!(itch5_message_length(b'H'), Some(26)); // Legacy compatibility.
/// ```
pub const fn itch5_wire_message_length(message_type: u8) -> Option<usize> {
    match ItchMessageType::from_byte(message_type) {
        Some(message_type) => Some(message_type.wire_length()),
        None => None,
    }
}

/// Decodes one complete Nasdaq TotalView-ITCH 5.0 payload message.
///
/// Stock Trading Action (`H`) accepts the canonical 25-byte payload and the
/// legacy 26-byte form. The latter's extra final byte is ignored, preserving
/// previous behavior. Other known types require their canonical length exactly.
/// Invalid-length diagnostics retain the legacy expected-length value.
pub fn decode_itch5<'a>(frame: &'a [u8]) -> Result<ItchMessage<'a>, ItchDecodeError> {
    let mut cursor = ByteCursor::new(frame);
    let raw_type = cursor.peek_u8()?;
    let message_type =
        ItchMessageType::from_byte(raw_type).ok_or(ItchDecodeError::UnknownMessageType {
            message_type: raw_type,
        })?;
    let expected = message_type.expected_length();
    if frame.len() != expected && frame.len() != message_type.wire_length() {
        return Err(ItchDecodeError::InvalidLength {
            message_type,
            expected,
            actual: frame.len(),
        });
    }

    let _ = cursor.read_u8()?;
    let header = read_header(&mut cursor, message_type)?;
    Ok(match message_type {
        ItchMessageType::SystemEvent => ItchMessage::SystemEvent(ItchSystemEvent {
            header,
            event_code: cursor.read_u8()?,
        }),
        ItchMessageType::StockDirectory => ItchMessage::StockDirectory(ItchStockDirectory {
            header,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            market_category: cursor.read_u8()?,
            financial_status: cursor.read_u8()?,
            round_lot_size: cursor.read_u32(BIG_ENDIAN)?,
            round_lots_only: cursor.read_u8()?,
            issue_classification: cursor.read_u8()?,
            issue_sub_type: read_ascii(&mut cursor, 2, "issue subtype")?,
            authenticity: cursor.read_u8()?,
            short_sale_threshold_indicator: cursor.read_u8()?,
            ipo_flag: cursor.read_u8()?,
            luld_reference_price_tier: cursor.read_u8()?,
            etp_flag: cursor.read_u8()?,
            etp_leverage_factor: cursor.read_u32(BIG_ENDIAN)?,
            inverse_indicator: cursor.read_u8()?,
        }),
        ItchMessageType::StockTradingAction => {
            ItchMessage::StockTradingAction(ItchStockTradingAction {
                header,
                stock: read_ascii(&mut cursor, 8, "stock")?,
                trading_state: cursor.read_u8()?,
                reserved: cursor.read_u8()?,
                reason: read_ascii(&mut cursor, 4, "trading action reason")?,
            })
        }
        ItchMessageType::RegShoRestriction => {
            ItchMessage::RegShoRestriction(ItchRegShoRestriction {
                header,
                stock: read_ascii(&mut cursor, 8, "stock")?,
                reg_sho_action: cursor.read_u8()?,
            })
        }
        ItchMessageType::MarketParticipantPosition => {
            ItchMessage::MarketParticipantPosition(ItchMarketParticipantPosition {
                header,
                mpid: read_ascii(&mut cursor, 4, "MPID")?,
                stock: read_ascii(&mut cursor, 8, "stock")?,
                primary_market_maker: cursor.read_u8()?,
                market_maker_mode: cursor.read_u8()?,
                market_participant_state: cursor.read_u8()?,
            })
        }
        ItchMessageType::MwcbDeclineLevel => ItchMessage::MwcbDeclineLevel(ItchMwcbDeclineLevel {
            header,
            level_one_price: cursor.read_u64(BIG_ENDIAN)?,
            level_two_price: cursor.read_u64(BIG_ENDIAN)?,
            level_three_price: cursor.read_u64(BIG_ENDIAN)?,
        }),
        ItchMessageType::MwcbStatus => ItchMessage::MwcbStatus(ItchMwcbStatus {
            header,
            breached_level: cursor.read_u8()?,
        }),
        ItchMessageType::IpoQuotingPeriodUpdate => {
            ItchMessage::IpoQuotingPeriodUpdate(ItchIpoQuotingPeriodUpdate {
                header,
                stock: read_ascii(&mut cursor, 8, "stock")?,
                ipo_quotation_release_time: cursor.read_u32(BIG_ENDIAN)?,
                ipo_quotation_release_qualifier: cursor.read_u8()?,
                ipo_price: cursor.read_u32(BIG_ENDIAN)?,
            })
        }
        ItchMessageType::AddOrder => ItchMessage::AddOrder(ItchAddOrder {
            header,
            order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            buy_sell_indicator: cursor.read_u8()?,
            shares: cursor.read_u32(BIG_ENDIAN)?,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            price: cursor.read_u32(BIG_ENDIAN)?,
        }),
        ItchMessageType::AddOrderWithMpid => ItchMessage::AddOrderWithMpid(ItchAddOrderWithMpid {
            header,
            order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            buy_sell_indicator: cursor.read_u8()?,
            shares: cursor.read_u32(BIG_ENDIAN)?,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            price: cursor.read_u32(BIG_ENDIAN)?,
            attribution: read_ascii(&mut cursor, 4, "attribution")?,
        }),
        ItchMessageType::OrderExecuted => ItchMessage::OrderExecuted(ItchOrderExecuted {
            header,
            order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            executed_shares: cursor.read_u32(BIG_ENDIAN)?,
            match_number: cursor.read_u64(BIG_ENDIAN)?,
        }),
        ItchMessageType::OrderExecutedWithPrice => {
            ItchMessage::OrderExecutedWithPrice(ItchOrderExecutedWithPrice {
                header,
                order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
                executed_shares: cursor.read_u32(BIG_ENDIAN)?,
                match_number: cursor.read_u64(BIG_ENDIAN)?,
                printable: cursor.read_u8()?,
                execution_price: cursor.read_u32(BIG_ENDIAN)?,
            })
        }
        ItchMessageType::OrderCancel => ItchMessage::OrderCancel(ItchOrderCancel {
            header,
            order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            canceled_shares: cursor.read_u32(BIG_ENDIAN)?,
        }),
        ItchMessageType::OrderDelete => ItchMessage::OrderDelete(ItchOrderDelete {
            header,
            order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
        }),
        ItchMessageType::OrderReplace => ItchMessage::OrderReplace(ItchOrderReplace {
            header,
            original_order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            new_order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            shares: cursor.read_u32(BIG_ENDIAN)?,
            price: cursor.read_u32(BIG_ENDIAN)?,
        }),
        ItchMessageType::Trade => ItchMessage::Trade(ItchTrade {
            header,
            order_reference_number: cursor.read_u64(BIG_ENDIAN)?,
            buy_sell_indicator: cursor.read_u8()?,
            shares: cursor.read_u32(BIG_ENDIAN)?,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            price: cursor.read_u32(BIG_ENDIAN)?,
            match_number: cursor.read_u64(BIG_ENDIAN)?,
        }),
        ItchMessageType::CrossTrade => ItchMessage::CrossTrade(ItchCrossTrade {
            header,
            shares: cursor.read_u64(BIG_ENDIAN)?,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            cross_price: cursor.read_u32(BIG_ENDIAN)?,
            match_number: cursor.read_u64(BIG_ENDIAN)?,
            cross_type: cursor.read_u8()?,
        }),
        ItchMessageType::BrokenTrade => ItchMessage::BrokenTrade(ItchBrokenTrade {
            header,
            match_number: cursor.read_u64(BIG_ENDIAN)?,
        }),
        ItchMessageType::Noii => ItchMessage::Noii(ItchNoii {
            header,
            paired_shares: cursor.read_u64(BIG_ENDIAN)?,
            imbalance_shares: cursor.read_u64(BIG_ENDIAN)?,
            imbalance_direction: cursor.read_u8()?,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            far_price: cursor.read_u32(BIG_ENDIAN)?,
            near_price: cursor.read_u32(BIG_ENDIAN)?,
            current_reference_price: cursor.read_u32(BIG_ENDIAN)?,
            cross_type: cursor.read_u8()?,
            price_variation_indicator: cursor.read_u8()?,
        }),
        ItchMessageType::Rpii => ItchMessage::Rpii(ItchRpii {
            header,
            stock: read_ascii(&mut cursor, 8, "stock")?,
            interest_flag: cursor.read_u8()?,
        }),
    })
}

fn read_header(
    cursor: &mut ByteCursor<'_>,
    message_type: ItchMessageType,
) -> Result<ItchHeader, ItchDecodeError> {
    Ok(ItchHeader {
        message_type,
        stock_locate: cursor.read_u16(BIG_ENDIAN)?,
        tracking_number: cursor.read_u16(BIG_ENDIAN)?,
        timestamp_ns: read_six_byte_integer(cursor)?,
    })
}

fn read_six_byte_integer(cursor: &mut ByteCursor<'_>) -> Result<u64, ItchDecodeError> {
    let bytes = cursor.read_bytes(6)?;
    let mut padded = [0_u8; 8];
    padded[2..].copy_from_slice(bytes);
    Ok(u64::from_be_bytes(padded))
}

fn read_ascii<'a>(
    cursor: &mut ByteCursor<'a>,
    length: usize,
    field: &'static str,
) -> Result<&'a [u8], ItchDecodeError> {
    let offset = cursor.position();
    let bytes = cursor.read_bytes(length)?;
    if let Some((index, value)) = bytes
        .iter()
        .copied()
        .enumerate()
        .find(|(_, value)| !value.is_ascii())
    {
        return Err(ItchDecodeError::NonAscii {
            field,
            offset: offset + index,
            value,
        });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(message_type: u8) -> Vec<u8> {
        let mut bytes = vec![message_type, 0, 7, 0, 8];
        bytes.extend_from_slice(&[0, 0, 0, 1, 2, 3]);
        bytes
    }

    #[test]
    fn message_type_lengths_match_the_pinned_wire_contract() {
        assert_eq!(itch5_message_length(b'S'), Some(12));
        assert_eq!(itch5_message_length(b'R'), Some(39));
        assert_eq!(itch5_message_length(b'K'), Some(28));
        assert_eq!(itch5_message_length(b'A'), Some(36));
        assert_eq!(itch5_message_length(b'F'), Some(40));
        assert_eq!(itch5_message_length(b'I'), Some(50));
        assert_eq!(itch5_message_length(b'N'), Some(20));
        assert_eq!(itch5_message_length(b'?'), None);
    }

    #[test]
    fn decodes_add_order_without_copying_ascii_fields() {
        let mut bytes = header(b'A');
        bytes.extend_from_slice(&42_u64.to_be_bytes());
        bytes.push(b'B');
        bytes.extend_from_slice(&100_u32.to_be_bytes());
        bytes.extend_from_slice(b"AAPL    ");
        bytes.extend_from_slice(&123_4500_u32.to_be_bytes());

        let decoded = decode_itch5(&bytes).expect("valid add order");
        let ItchMessage::AddOrder(message) = decoded else {
            panic!("wrong message variant");
        };
        assert_eq!(message.header.stock_locate, 7);
        assert_eq!(message.header.timestamp_ns, 0x0001_0203);
        assert_eq!(message.order_reference_number, 42);
        assert_eq!(message.shares, 100);
        assert_eq!(message.stock, b"AAPL    ");
        assert_eq!(message.price, 1_234_500);
    }

    #[test]
    fn decodes_six_byte_timestamps_and_big_endian_prices() {
        let mut bytes = header(b'V');
        bytes.extend_from_slice(&1_0000_0000_u64.to_be_bytes());
        bytes.extend_from_slice(&2_0000_0000_u64.to_be_bytes());
        bytes.extend_from_slice(&3_0000_0000_u64.to_be_bytes());
        let decoded = decode_itch5(&bytes).expect("valid MWCB decline message");
        let ItchMessage::MwcbDeclineLevel(message) = decoded else {
            panic!("wrong message variant");
        };
        assert_eq!(message.header.timestamp_ns, 0x0001_0203);
        assert_eq!(message.level_one_price, 1_0000_0000);
        assert_eq!(message.level_three_price, 3_0000_0000);
    }

    #[test]
    fn every_known_message_type_decodes_at_its_pinned_length() {
        let message_types = *b"SRHYLVWKAFECXDUPQBIN";
        for message_type in message_types {
            let kind = ItchMessageType::from_byte(message_type).expect("known type");
            let mut frame = vec![b' '; kind.expected_length()];
            frame[0] = message_type;
            frame[1..5].copy_from_slice(&[0, 7, 0, 8]);
            frame[5..11].copy_from_slice(&[0, 0, 0, 1, 2, 3]);
            let decoded = decode_itch5(&frame).expect("message length and fields are valid");
            assert_eq!(decoded.message_type(), kind);
            assert_eq!(decoded.header().timestamp_ns, 0x0001_0203);
        }
    }

    #[test]
    fn rejects_unknown_types_lengths_and_non_ascii_fields() {
        assert!(matches!(
            decode_itch5(b"?"),
            Err(ItchDecodeError::UnknownMessageType { message_type: b'?' })
        ));

        let short = header(b'A');
        assert!(matches!(
            decode_itch5(&short),
            Err(ItchDecodeError::InvalidLength {
                message_type: ItchMessageType::AddOrder,
                expected: 36,
                actual: 11
            })
        ));

        let mut invalid = header(b'A');
        invalid.extend_from_slice(&42_u64.to_be_bytes());
        invalid.push(b'B');
        invalid.extend_from_slice(&100_u32.to_be_bytes());
        invalid.extend_from_slice(&[0xff; 8]);
        invalid.extend_from_slice(&123_4500_u32.to_be_bytes());
        assert!(matches!(
            decode_itch5(&invalid),
            Err(ItchDecodeError::NonAscii {
                field: "stock",
                offset: 24,
                value: 0xff
            })
        ));
    }

    #[test]
    fn codec_wrapper_is_stateless_and_reports_message_type() {
        let mut bytes = header(b'S');
        bytes.push(b'O');
        let message = NasdaqItch5Codec::new()
            .decode(&bytes)
            .expect("valid system event");
        assert_eq!(message.message_type(), ItchMessageType::SystemEvent);
        assert_eq!(message.header().timestamp_ns, 0x0001_0203);
    }
}
