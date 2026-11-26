//! Preallocated Nasdaq ITCH stock-locate and instrument directory.
//!
//! TotalView-ITCH assigns stock-locate codes for the trading day. The code is
//! carried by order messages while the symbol and instrument metadata arrive
//! through `R` Stock Directory messages. This module keeps that mapping
//! explicit and bounded without allocating when a directory entry is updated.

use std::error::Error;
use std::fmt;

use crate::itch::{ItchMessage, ItchMessageType, ItchStockDirectory};

/// Number of addressable `u16` stock-locate values, including zero.
pub const ITCH_STOCK_LOCATE_CAPACITY: usize = u16::MAX as usize + 1;

/// A copied instrument record associated with one day-specific locate code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchInstrument {
    /// Day-specific stock-locate code.
    pub stock_locate: u16,
    /// Eight-byte right-padded Nasdaq security symbol.
    pub stock: [u8; 8],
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
    pub issue_sub_type: [u8; 2],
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

impl ItchInstrument {
    /// Returns the complete fixed-width stock field, including padding.
    pub const fn stock(&self) -> &[u8; 8] {
        &self.stock
    }

    /// Returns the symbol with right-padding spaces removed without allocating.
    pub fn symbol(&self) -> &[u8] {
        trim_right_spaces(&self.stock)
    }

    /// Returns the complete two-byte issue subtype field.
    pub const fn issue_sub_type(&self) -> &[u8; 2] {
        &self.issue_sub_type
    }

    fn from_directory(directory: &ItchStockDirectory<'_>) -> Result<Self, ItchDirectoryError> {
        let stock = copy_field(directory.stock, "stock")?;
        let issue_sub_type = copy_field(directory.issue_sub_type, "issue_sub_type")?;
        Ok(Self {
            stock_locate: directory.header.stock_locate,
            stock,
            market_category: directory.market_category,
            financial_status: directory.financial_status,
            round_lot_size: directory.round_lot_size,
            round_lots_only: directory.round_lots_only,
            issue_classification: directory.issue_classification,
            issue_sub_type,
            authenticity: directory.authenticity,
            short_sale_threshold_indicator: directory.short_sale_threshold_indicator,
            ipo_flag: directory.ipo_flag,
            luld_reference_price_tier: directory.luld_reference_price_tier,
            etp_flag: directory.etp_flag,
            etp_leverage_factor: directory.etp_leverage_factor,
            inverse_indicator: directory.inverse_indicator,
        })
    }
}

/// A directory update failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchDirectoryError {
    /// Locate code zero is reserved and cannot identify an instrument.
    InvalidStockLocate {
        /// Invalid locate code.
        stock_locate: u16,
    },
    /// The supplied ITCH message is not a Stock Directory message.
    UnsupportedMessageType {
        /// Message type received by `apply_message`.
        message_type: ItchMessageType,
    },
    /// A borrowed fixed-width field has an invalid length.
    ///
    /// This can occur when a caller modifies a decoded view or supplies a
    /// directory record from its own decoder.
    InvalidFieldLength {
        /// Name of the invalid fixed-width field.
        field: &'static str,
        /// Required number of bytes.
        expected: usize,
        /// Number of bytes supplied by the caller.
        actual: usize,
    },
}

impl fmt::Display for ItchDirectoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStockLocate { stock_locate } => {
                write!(f, "ITCH stock locate {stock_locate} is reserved")
            }
            Self::UnsupportedMessageType { message_type } => write!(
                f,
                "ITCH directory accepts StockDirectory messages, received {message_type}"
            ),
            Self::InvalidFieldLength {
                field,
                expected,
                actual,
            } => write!(
                f,
                "ITCH directory field {field} requires {expected} bytes, received {actual}"
            ),
        }
    }
}

impl Error for ItchDirectoryError {}

/// Preallocated day-specific stock-locate directory.
///
/// Construction allocates one fixed table with 65,536 slots. Updates replace
/// entries in place and do not allocate. Call [`reset`](Self::reset) at the
/// day/session boundary before applying the next day's Stock Directory stream;
/// a locate code must never be treated as globally stable across sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItchStockLocateDirectory {
    entries: Vec<Option<ItchInstrument>>,
    known_count: usize,
}

impl Default for ItchStockLocateDirectory {
    fn default() -> Self {
        Self::new()
    }
}

impl ItchStockLocateDirectory {
    /// Creates an empty directory with one slot for every `u16` locate value.
    pub fn new() -> Self {
        Self {
            entries: vec![None; ITCH_STOCK_LOCATE_CAPACITY],
            known_count: 0,
        }
    }

    /// Returns the fixed number of addressable locate slots.
    pub const fn capacity(&self) -> usize {
        ITCH_STOCK_LOCATE_CAPACITY
    }

    /// Returns the number of currently populated locate entries.
    pub const fn len(&self) -> usize {
        self.known_count
    }

    /// Returns whether no locate entry has been populated.
    pub const fn is_empty(&self) -> bool {
        self.known_count == 0
    }

    /// Returns the instrument currently mapped to `stock_locate`.
    pub fn get(&self, stock_locate: u16) -> Option<&ItchInstrument> {
        self.entries[stock_locate as usize].as_ref()
    }

    /// Returns whether a locate code is currently populated.
    pub fn contains(&self, stock_locate: u16) -> bool {
        self.get(stock_locate).is_some()
    }

    /// Iterates populated locate codes and copied instrument records.
    ///
    /// The scan is bounded by the fixed `u16` locate domain. It allocates no
    /// intermediate collection and is intended for diagnostics, snapshots,
    /// and readiness reporting rather than every-message processing.
    pub fn iter(&self) -> impl Iterator<Item = (u16, &ItchInstrument)> {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                entry.as_ref().map(|instrument| (index as u16, instrument))
            })
    }

    /// Applies one decoded Stock Directory message in place.
    ///
    /// Both borrowed fixed-width fields are validated and copied before any
    /// entry or count changes. Successful updates retain existing replacement
    /// behavior and perform no allocation.
    ///
    /// # Errors
    /// Returns [`ItchDirectoryError::InvalidStockLocate`] for zero locate,
    /// or [`ItchDirectoryError::InvalidFieldLength`] unless `stock` has eight
    /// bytes and `issue_sub_type` has two. Every error preserves all entries
    /// and the populated count, including for manually modified decoded views.
    pub fn apply(&mut self, directory: &ItchStockDirectory<'_>) -> Result<(), ItchDirectoryError> {
        let stock_locate = directory.header.stock_locate;
        if stock_locate == 0 {
            return Err(ItchDirectoryError::InvalidStockLocate { stock_locate });
        }
        let candidate = ItchInstrument::from_directory(directory)?;
        let slot = &mut self.entries[stock_locate as usize];
        if slot.is_none() {
            self.known_count += 1;
        }
        *slot = Some(candidate);
        Ok(())
    }

    /// Applies a decoded message when it is a Stock Directory message.
    ///
    /// # Errors
    /// Returns [`ItchDirectoryError::UnsupportedMessageType`] for another
    /// variant, or the same validation errors as [`Self::apply`]. Rejection
    /// preserves every entry and the populated count.
    pub fn apply_message(&mut self, message: &ItchMessage<'_>) -> Result<(), ItchDirectoryError> {
        match message {
            ItchMessage::StockDirectory(directory) => self.apply(directory),
            other => Err(ItchDirectoryError::UnsupportedMessageType {
                message_type: other.message_type(),
            }),
        }
    }

    /// Removes one locate entry and returns its copied record, if present.
    pub fn remove(&mut self, stock_locate: u16) -> Option<ItchInstrument> {
        let removed = self.entries[stock_locate as usize].take();
        if removed.is_some() {
            self.known_count -= 1;
        }
        removed
    }

    /// Clears all mappings without changing the fixed allocation.
    pub fn reset(&mut self) {
        self.entries.fill(None);
        self.known_count = 0;
    }
}

// Shape checks occur before table mutation; no dynamic field can reach a
// fixed-size copy that panics after the populated count has advanced.
fn copy_field<const N: usize>(
    value: &[u8],
    field: &'static str,
) -> Result<[u8; N], ItchDirectoryError> {
    value
        .try_into()
        .map_err(|_| ItchDirectoryError::InvalidFieldLength {
            field,
            expected: N,
            actual: value.len(),
        })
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

    fn directory(stock_locate: u16, stock: &'static [u8]) -> ItchStockDirectory<'static> {
        ItchStockDirectory {
            header: crate::itch::ItchHeader {
                message_type: ItchMessageType::StockDirectory,
                stock_locate,
                tracking_number: 7,
                timestamp_ns: 8,
            },
            stock,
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
        }
    }

    #[test]
    fn applies_and_replaces_day_specific_locates_without_growth() {
        let mut directory_map = ItchStockLocateDirectory::new();
        directory_map.apply(&directory(42, b"AAPL    ")).unwrap();
        assert_eq!(directory_map.len(), 1);
        assert_eq!(directory_map.get(42).unwrap().symbol(), b"AAPL");
        assert_eq!(directory_map.get(42).unwrap().round_lot_size, 100);

        directory_map.apply(&directory(42, b"MSFT    ")).unwrap();
        assert_eq!(directory_map.len(), 1);
        assert_eq!(directory_map.get(42).unwrap().symbol(), b"MSFT");
    }

    #[test]
    fn rejects_reserved_locates_and_non_directory_messages() {
        let mut directory_map = ItchStockLocateDirectory::new();
        assert_eq!(
            directory_map.apply(&directory(0, b"AAPL    ")),
            Err(ItchDirectoryError::InvalidStockLocate { stock_locate: 0 })
        );
        let message = ItchMessage::SystemEvent(crate::itch::ItchSystemEvent {
            header: crate::itch::ItchHeader {
                message_type: ItchMessageType::SystemEvent,
                stock_locate: 0,
                tracking_number: 0,
                timestamp_ns: 0,
            },
            event_code: b'O',
        });
        assert!(matches!(
            directory_map.apply_message(&message),
            Err(ItchDirectoryError::UnsupportedMessageType {
                message_type: ItchMessageType::SystemEvent
            })
        ));
    }

    #[test]
    fn removes_iterates_and_resets_without_reallocating() {
        let mut directory_map = ItchStockLocateDirectory::new();
        directory_map.apply(&directory(1, b"AAPL    ")).unwrap();
        directory_map
            .apply(&directory(u16::MAX, b"MSFT    "))
            .unwrap();
        assert_eq!(directory_map.iter().count(), 2);
        assert!(directory_map.remove(1).is_some());
        assert_eq!(directory_map.len(), 1);
        directory_map.reset();
        assert!(directory_map.is_empty());
        assert_eq!(directory_map.capacity(), ITCH_STOCK_LOCATE_CAPACITY);
    }
}
