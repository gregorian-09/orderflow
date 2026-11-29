//! Day-scoped, allocation-free updates of accepted ITCH trading-action observations.
//!
//! Key declarations and helpers are `ItchTradingState`, `ItchTradingActionObservation`,
//! `ItchTradingActionUpdate`, `ItchTradingActionError`, `ItchTradingActionTable`, plus related
//! private support code. The file is grouped under `crates/of_adapters/src/venues/nasdaq` beside
//! `itch`, `itch_directory`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use std::{error::Error, fmt};

use crate::itch::{
    decode_itch5, ItchDecodeError, ItchHeader, ItchMessage, ItchMessageType, ItchStockTradingAction,
};
use crate::ITCH_STOCK_LOCATE_CAPACITY;

/// Trading-state byte observed in an ITCH Stock Trading Action (`H`) message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchTradingState {
    /// The message reports a halt (`H`).
    Halted,
    /// The message reports a pause (`P`).
    Paused,
    /// The message reports quotation-only status (`Q`).
    QuotationOnly,
    /// The message reports trading on Nasdaq (`T`).
    Trading,
    /// An unrecognized raw byte, preserved without assigning trading meaning.
    Unknown(u8),
}

impl ItchTradingState {
    /// Interprets the four pinned codes and preserves every other raw byte.
    pub const fn from_byte(value: u8) -> Self {
        match value {
            b'H' => Self::Halted,
            b'P' => Self::Paused,
            b'Q' => Self::QuotationOnly,
            b'T' => Self::Trading,
            other => Self::Unknown(other),
        }
    }

    /// Returns the original wire byte.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Halted => b'H',
            Self::Paused => b'P',
            Self::QuotationOnly => b'Q',
            Self::Trading => b'T',
            Self::Unknown(value) => value,
        }
    }

    /// Returns whether this observation reports `T`; this is not order permission
    /// or proof of feed freshness, global market state, or book readiness.
    pub const fn is_trading(self) -> bool {
        matches!(self, Self::Trading)
    }
}

/// Owned evidence for one accepted day-specific trading-action observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchTradingActionObservation {
    header: ItchHeader,
    sequence: u64,
    stock: [u8; 8],
    state: ItchTradingState,
    reserved: u8,
    reason: [u8; 4],
}

impl ItchTradingActionObservation {
    /// Returns the common header, including locate and nanoseconds since midnight.
    pub const fn header(self) -> ItchHeader {
        self.header
    }

    /// Returns the host-supplied application feed sequence.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    /// Borrows the copied eight-byte symbol, including right-padding spaces.
    pub const fn stock(&self) -> &[u8; 8] {
        &self.stock
    }

    /// Returns the interpreted state, preserving unknown wire values.
    pub const fn state(self) -> ItchTradingState {
        self.state
    }

    /// Returns the uninterpreted reserved byte.
    pub const fn reserved(self) -> u8 {
        self.reserved
    }

    /// Borrows the copied four-byte reason, including spaces.
    pub const fn reason(&self) -> &[u8; 4] {
        &self.reason
    }
}

/// Result of observing one valid trading action at its feed sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchTradingActionUpdate {
    /// A first or newer observation replaced the locate's previous value.
    Applied {
        /// Previous accepted observation, if any.
        previous: Option<ItchTradingActionObservation>,
        /// Newly accepted observation.
        current: ItchTradingActionObservation,
    },
    /// The sequence and every retained field exactly repeat the current value.
    Duplicate {
        /// Unchanged accepted observation.
        current: ItchTradingActionObservation,
    },
}

/// Failure validating or ordering one trading-action update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchTradingActionError {
    /// The raw payload failed the existing ITCH codec.
    Decode(ItchDecodeError),
    /// The message variant or supplied header does not identify `H`.
    UnsupportedMessageType {
        /// Received message/header type.
        message_type: ItchMessageType,
    },
    /// Stock locate zero cannot identify a security.
    InvalidStockLocate,
    /// A manually modified borrowed view has an invalid fixed-width alpha field.
    InvalidAlphaField {
        /// Field requiring exactly its documented ASCII width.
        field: &'static str,
    },
    /// An older sequence cannot replace accepted state for this locate.
    StaleSequence {
        /// Locate whose observation would be overwritten.
        stock_locate: u16,
        /// Current accepted sequence.
        last: u64,
        /// Rejected older sequence.
        received: u64,
    },
    /// A repeated sequence carries conflicting retained fields.
    ConflictingSequence {
        /// Locate whose repeated update conflicts.
        stock_locate: u16,
        /// Repeated feed sequence.
        sequence: u64,
    },
    /// A newer update changes a locate's symbol without a day/session reset.
    SymbolMismatch {
        /// Locate whose accepted symbol would change.
        stock_locate: u16,
    },
}

impl fmt::Display for ItchTradingActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "ITCH trading-action decode failed: {error}"),
            Self::UnsupportedMessageType { message_type } => write!(f, "ITCH trading-action table requires H, received {message_type}"),
            Self::InvalidStockLocate => f.write_str("ITCH trading action requires a nonzero stock locate"),
            Self::InvalidAlphaField { field } => write!(f, "ITCH trading action has invalid {field} width or non-ASCII data"),
            Self::StaleSequence { stock_locate, last, received } => write!(f, "ITCH trading action for locate {stock_locate} has stale sequence {received}, accepted {last}"),
            Self::ConflictingSequence { stock_locate, sequence } => write!(f, "ITCH trading action for locate {stock_locate} conflicts at sequence {sequence}"),
            Self::SymbolMismatch { stock_locate } => write!(f, "ITCH trading action changes the symbol for locate {stock_locate}"),
        }
    }
}

impl Error for ItchTradingActionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

/// Fixed stock-locate table for one day's accepted trading-action observations.
///
/// Enabled by `nasdaq_itch`. Construction reserves all 65,536 locate slots;
/// updates and reset perform no allocation. An unseen locate returns `None`,
/// not an inferred trading state. Unknown bytes are preserved and never report trading.
/// Fields are copied so packet storage may be reused immediately.
///
/// Sequence ordering is per locate. The host supplies admitted application
/// sequences from one feed domain and owns global continuity, freshness,
/// directory validation, recovery, and publication. Interleaved symbols may
/// have different last sequences; gaps are not detected here. This table never
/// changes the order book or grants trading permission. Reset at day/session
/// boundaries, and when rebuilding metadata after feed discontinuity.
///
/// # Example
/// ```
/// use of_adapters::{ItchTradingActionTable, ItchTradingState};
/// let mut table = ItchTradingActionTable::new();
/// assert_eq!(table.get(1), None); // No inferred trading state.
/// let payload = b"H\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00AAPL    H T1  ";
/// table.observe_payload(100, payload)?;
/// assert_eq!(table.get(1).unwrap().state(), ItchTradingState::Halted);
/// assert_eq!(table.get(1).unwrap().reason(), b"T1  ");
/// table.reset();
/// assert_eq!(table.get(1), None);
/// # Ok::<(), of_adapters::ItchTradingActionError>(())
/// ```
#[derive(Debug)]
pub struct ItchTradingActionTable {
    entries: Vec<Option<ItchTradingActionObservation>>,
    known_count: usize,
}

impl Default for ItchTradingActionTable {
    fn default() -> Self {
        Self::new()
    }
}

impl ItchTradingActionTable {
    /// Allocates an empty table covering the full `u16` locate domain.
    pub fn new() -> Self {
        Self {
            entries: vec![None; ITCH_STOCK_LOCATE_CAPACITY],
            known_count: 0,
        }
    }

    /// Returns the fixed number of addressable locate slots, including zero.
    pub const fn capacity(&self) -> usize {
        ITCH_STOCK_LOCATE_CAPACITY
    }

    /// Returns the number of populated nonzero locates.
    pub const fn len(&self) -> usize {
        self.known_count
    }

    /// Returns whether no observations have been accepted.
    pub const fn is_empty(&self) -> bool {
        self.known_count == 0
    }

    /// Borrows the last accepted observation; zero and unseen locates return `None`.
    pub fn get(&self, stock_locate: u16) -> Option<&ItchTradingActionObservation> {
        self.entries[stock_locate as usize].as_ref()
    }

    /// Decodes and observes a complete canonical or legacy `H` payload.
    ///
    /// # Errors
    /// Returns a decode, unsupported-type, field, or ordering error. Every
    /// error preserves all table entries and the populated count. Errors do
    /// not automatically close external readiness; the host owns that policy.
    pub fn observe_payload(
        &mut self,
        sequence: u64,
        payload: &[u8],
    ) -> Result<ItchTradingActionUpdate, ItchTradingActionError> {
        match decode_itch5(payload).map_err(ItchTradingActionError::Decode)? {
            ItchMessage::StockTradingAction(action) => self.observe(sequence, &action),
            message => Err(ItchTradingActionError::UnsupportedMessageType {
                message_type: message.message_type(),
            }),
        }
    }

    /// Observes a borrowed trading action from an already-admitted feed message.
    ///
    /// Exact repeated sequences are idempotent only when all retained fields,
    /// including header metadata, agree. Sequence comparisons do not use the
    /// exchange timestamp. A newer same-symbol observation may carry an unknown
    /// state byte; it replaces the previous state without inventing semantics.
    ///
    /// # Errors
    /// Returns an error for a non-`H` header, zero locate, malformed stock/reason
    /// field, stale sequence, conflicting repeat, or symbol change. Validation
    /// completes before mutation; even manually modified decoded views cannot
    /// cause a short-field copy panic or partially update this table.
    pub fn observe(
        &mut self,
        sequence: u64,
        action: &ItchStockTradingAction<'_>,
    ) -> Result<ItchTradingActionUpdate, ItchTradingActionError> {
        if action.header.message_type != ItchMessageType::StockTradingAction {
            return Err(ItchTradingActionError::UnsupportedMessageType {
                message_type: action.header.message_type,
            });
        }
        let stock_locate = action.header.stock_locate;
        if stock_locate == 0 {
            return Err(ItchTradingActionError::InvalidStockLocate);
        }
        let current = ItchTradingActionObservation {
            header: action.header,
            sequence,
            stock: copy_alpha(action.stock, "stock")?,
            state: ItchTradingState::from_byte(action.trading_state),
            reserved: action.reserved,
            reason: copy_alpha(action.reason, "reason")?,
        };
        let previous = self.entries[stock_locate as usize];
        if let Some(previous) = previous {
            if sequence < previous.sequence {
                return Err(ItchTradingActionError::StaleSequence {
                    stock_locate,
                    last: previous.sequence,
                    received: sequence,
                });
            }
            if sequence == previous.sequence {
                return if previous == current {
                    Ok(ItchTradingActionUpdate::Duplicate { current: previous })
                } else {
                    Err(ItchTradingActionError::ConflictingSequence {
                        stock_locate,
                        sequence,
                    })
                };
            }
            if previous.stock != current.stock {
                return Err(ItchTradingActionError::SymbolMismatch { stock_locate });
            }
        }
        self.entries[stock_locate as usize] = Some(current);
        if previous.is_none() {
            self.known_count += 1;
        }
        Ok(ItchTradingActionUpdate::Applied { previous, current })
    }

    /// Clears all observations without reallocating the fixed table.
    pub fn reset(&mut self) {
        self.entries.fill(None);
        self.known_count = 0;
    }
}

fn copy_alpha<const N: usize>(
    bytes: &[u8],
    field: &'static str,
) -> Result<[u8; N], ItchTradingActionError> {
    let copied: [u8; N] = bytes
        .try_into()
        .map_err(|_| ItchTradingActionError::InvalidAlphaField { field })?;
    if !copied.is_ascii() {
        return Err(ItchTradingActionError::InvalidAlphaField { field });
    }
    Ok(copied)
}
