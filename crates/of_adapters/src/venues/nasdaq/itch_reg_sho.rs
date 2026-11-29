//! Day-scoped observations of ITCH Reg SHO price-test restriction messages.
//!
//! Key declarations and helpers are `ItchRegShoAction`, `ItchRegShoObservation`,
//! `ItchRegShoUpdate`, `ItchRegShoError`, `ItchRegShoTable`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq` beside `itch`, `itch_directory`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

use crate::itch::{
    decode_itch5, ItchDecodeError, ItchHeader, ItchMessage, ItchMessageType, ItchRegShoRestriction,
};
use crate::ITCH_STOCK_LOCATE_CAPACITY;

/// Price-test status reported by the pinned ITCH `Y` message (§4.2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchRegShoAction {
    /// The feed reports no price test in place (`0`).
    NoPriceTest,
    /// The feed reports a restriction caused by an intraday price drop (`1`).
    IntradayRestriction,
    /// The feed reports that the restriction remains in effect (`2`).
    RestrictionContinues,
    /// Unrecognized byte retained without assigning restriction semantics.
    Unknown(u8),
}

impl ItchRegShoAction {
    /// Interprets the pinned ASCII codes and preserves every other byte.
    pub const fn from_byte(value: u8) -> Self {
        match value {
            b'0' => Self::NoPriceTest,
            b'1' => Self::IntradayRestriction,
            b'2' => Self::RestrictionContinues,
            other => Self::Unknown(other),
        }
    }

    /// Returns the original wire byte.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::NoPriceTest => b'0',
            Self::IntradayRestriction => b'1',
            Self::RestrictionContinues => b'2',
            Self::Unknown(value) => value,
        }
    }
}

/// Copied evidence for one accepted per-security Reg SHO observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchRegShoObservation {
    header: ItchHeader,
    sequence: u64,
    stock: [u8; 8],
    action: ItchRegShoAction,
}

impl ItchRegShoObservation {
    /// Returns the header, including locate and nanoseconds since midnight.
    pub const fn header(self) -> ItchHeader {
        self.header
    }

    /// Returns the host-supplied admitted application feed sequence.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    /// Borrows the copied eight-byte symbol, including padding spaces.
    pub const fn stock(&self) -> &[u8; 8] {
        &self.stock
    }

    /// Returns the reported action, preserving unknown wire values.
    pub const fn action(self) -> ItchRegShoAction {
        self.action
    }
}

/// Result of admitting one Reg SHO observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchRegShoUpdate {
    /// A first or newer observation replaced the locate's previous value.
    Applied {
        /// Previous observation, if present.
        previous: Option<ItchRegShoObservation>,
        /// Newly accepted observation.
        current: ItchRegShoObservation,
    },
    /// The sequence and all retained fields exactly repeat the accepted value.
    Duplicate {
        /// Unchanged accepted observation.
        current: ItchRegShoObservation,
    },
}

/// Failure validating or ordering a Reg SHO observation; state is preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchRegShoError {
    /// The raw payload failed the existing ITCH decoder.
    Decode(ItchDecodeError),
    /// The message variant or supplied header does not identify `Y`.
    UnsupportedMessageType {
        /// Received message/header type.
        message_type: ItchMessageType,
    },
    /// Stock locate zero cannot identify a security.
    InvalidStockLocate,
    /// The symbol does not contain exactly eight ASCII bytes.
    InvalidStock,
    /// An older sequence cannot replace this locate's observation.
    StaleSequence {
        /// Locate whose observation would be overwritten.
        stock_locate: u16,
        /// Last accepted sequence for the locate.
        last: u64,
        /// Rejected older sequence.
        received: u64,
    },
    /// A repeated sequence carries different retained fields.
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

impl fmt::Display for ItchRegShoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "ITCH Reg SHO decode failed: {error}"),
            Self::UnsupportedMessageType { message_type } => write!(f, "ITCH Reg SHO table requires Y, received {message_type}"),
            Self::InvalidStockLocate => f.write_str("ITCH Reg SHO requires a nonzero stock locate"),
            Self::InvalidStock => f.write_str("ITCH Reg SHO stock requires eight ASCII bytes"),
            Self::StaleSequence { stock_locate, last, received } => write!(f, "ITCH Reg SHO for locate {stock_locate} has stale sequence {received}, accepted {last}"),
            Self::ConflictingSequence { stock_locate, sequence } => write!(f, "ITCH Reg SHO for locate {stock_locate} conflicts at sequence {sequence}"),
            Self::SymbolMismatch { stock_locate } => write!(f, "ITCH Reg SHO changes the symbol for locate {stock_locate}"),
        }
    }
}

impl Error for ItchRegShoError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

/// Fixed per-locate table of day-scoped Reg SHO price-test observations.
///
/// Enabled by `nasdaq_itch`. Construction allocates all 65,536 locate slots;
/// admission and reset allocate nothing. Observations own their symbol bytes,
/// allowing immediate reuse of packet buffers. Unseen locates return `None`;
/// unknown actions replace prior values without inferring a restriction state.
///
/// The host supplies admitted sequences from one application feed domain.
/// Ordering is per locate, never by exchange timestamp. Gaps can contain other
/// messages and are not diagnosed here. Reset at day/session boundaries and
/// rebuild metadata after discontinuities according to host recovery policy.
/// This table does not establish freshness, directory agreement, book readiness,
/// or trading permission. Profiles do not own or automatically reset the table.
///
/// # Example
/// ```
/// use of_adapters::{ItchRegShoAction, ItchRegShoTable};
/// let mut table = ItchRegShoTable::new();
/// assert_eq!(table.get(1), None);
/// let payload = b"Y\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00AAPL    1";
/// table.observe_payload(10, payload)?;
/// assert_eq!(table.get(1).unwrap().action(), ItchRegShoAction::IntradayRestriction);
/// table.reset();
/// assert_eq!(table.get(1), None);
/// # Ok::<(), of_adapters::ItchRegShoError>(())
/// ```
#[derive(Debug)]
pub struct ItchRegShoTable {
    entries: Vec<Option<ItchRegShoObservation>>,
    known_count: usize,
}

impl Default for ItchRegShoTable {
    fn default() -> Self {
        Self::new()
    }
}

impl ItchRegShoTable {
    /// Allocates an empty table covering the full `u16` locate domain.
    pub fn new() -> Self {
        Self {
            entries: vec![None; ITCH_STOCK_LOCATE_CAPACITY],
            known_count: 0,
        }
    }

    /// Returns the fixed number of addressable slots, including reserved zero.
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
    pub fn get(&self, stock_locate: u16) -> Option<&ItchRegShoObservation> {
        self.entries[stock_locate as usize].as_ref()
    }

    /// Decodes and observes one complete `Y` payload.
    ///
    /// # Errors
    /// Returns a decode error or an admission error from [`Self::observe_message`].
    /// Every error preserves all observations and the populated count.
    pub fn observe_payload(
        &mut self,
        sequence: u64,
        payload: &[u8],
    ) -> Result<ItchRegShoUpdate, ItchRegShoError> {
        self.observe_message(
            sequence,
            &decode_itch5(payload).map_err(ItchRegShoError::Decode)?,
        )
    }

    /// Observes a decoded `Y` variant from an already-admitted profile event.
    ///
    /// # Errors
    /// Returns [`ItchRegShoError::UnsupportedMessageType`] for another variant,
    /// or the validation/ordering errors from [`Self::observe`]. Every error
    /// preserves state; rejection does not roll back an external feed session.
    pub fn observe_message(
        &mut self,
        sequence: u64,
        message: &ItchMessage<'_>,
    ) -> Result<ItchRegShoUpdate, ItchRegShoError> {
        match message {
            ItchMessage::RegShoRestriction(restriction) => self.observe(sequence, restriction),
            other => Err(ItchRegShoError::UnsupportedMessageType {
                message_type: other.message_type(),
            }),
        }
    }

    /// Validates and observes a borrowed Reg SHO record without allocation.
    ///
    /// Exact repeats require the sequence and every retained field to match,
    /// including header metadata. Newer unknown action bytes are retained.
    ///
    /// # Errors
    /// Returns an error for a non-`Y` header, zero locate, a stock field without
    /// exactly eight ASCII bytes, a stale sequence, conflicting repeat, or
    /// changed symbol. Validation completes before mutation, including for
    /// manually modified decoded views. All errors preserve entries and count.
    pub fn observe(
        &mut self,
        sequence: u64,
        restriction: &ItchRegShoRestriction<'_>,
    ) -> Result<ItchRegShoUpdate, ItchRegShoError> {
        if restriction.header.message_type != ItchMessageType::RegShoRestriction {
            return Err(ItchRegShoError::UnsupportedMessageType {
                message_type: restriction.header.message_type,
            });
        }
        let stock_locate = restriction.header.stock_locate;
        if stock_locate == 0 {
            return Err(ItchRegShoError::InvalidStockLocate);
        }
        let stock: [u8; 8] = restriction
            .stock
            .try_into()
            .map_err(|_| ItchRegShoError::InvalidStock)?;
        if !stock.is_ascii() {
            return Err(ItchRegShoError::InvalidStock);
        }
        let current = ItchRegShoObservation {
            header: restriction.header,
            sequence,
            stock,
            action: ItchRegShoAction::from_byte(restriction.reg_sho_action),
        };
        let previous = self.entries[stock_locate as usize];
        if let Some(previous) = previous {
            if sequence < previous.sequence {
                return Err(ItchRegShoError::StaleSequence {
                    stock_locate,
                    last: previous.sequence,
                    received: sequence,
                });
            }
            if sequence == previous.sequence {
                return if previous == current {
                    Ok(ItchRegShoUpdate::Duplicate { current: previous })
                } else {
                    Err(ItchRegShoError::ConflictingSequence {
                        stock_locate,
                        sequence,
                    })
                };
            }
            if previous.stock != current.stock {
                return Err(ItchRegShoError::SymbolMismatch { stock_locate });
            }
        }
        // Commit only after all fallible validation and ordering checks.
        self.entries[stock_locate as usize] = Some(current);
        if previous.is_none() {
            self.known_count += 1;
        }
        Ok(ItchRegShoUpdate::Applied { previous, current })
    }

    /// Clears every observation without reallocating; the next update may use a new symbol.
    pub fn reset(&mut self) {
        self.entries.fill(None);
        self.known_count = 0;
    }
}
