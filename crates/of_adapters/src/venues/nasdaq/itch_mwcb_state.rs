//! Fixed-size observations of ITCH market-wide circuit-breaker metadata.
//!
//! Key declarations and helpers are `ItchMwcbLevel`, `ItchMwcbLevelsObservation`,
//! `ItchMwcbStatusObservation`, `ItchMwcbUpdate`, `ItchMwcbError`, plus related private support
//! code. The file is grouped under `crates/of_adapters/src/venues/nasdaq` beside `itch`,
//! `itch_directory`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use crate::itch::{decode_itch5, ItchDecodeError, ItchHeader, ItchMessage, ItchMessageType};
use std::{error::Error, fmt};

/// Breach-level byte reported by an ITCH MWCB Status (`W`) message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMwcbLevel {
    /// Level one, encoded as ASCII `1`.
    One,
    /// Level two, encoded as ASCII `2`.
    Two,
    /// Level three, encoded as ASCII `3`.
    Three,
    /// Unrecognized raw byte, preserved without assigning breach meaning.
    Unknown(u8),
}

impl ItchMwcbLevel {
    /// Interprets the three ASCII codes and preserves every other raw byte.
    pub const fn from_byte(value: u8) -> Self {
        match value {
            b'1' => Self::One,
            b'2' => Self::Two,
            b'3' => Self::Three,
            other => Self::Unknown(other),
        }
    }

    /// Returns the original wire byte, including unknown values.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::One => b'1',
            Self::Two => b'2',
            Self::Three => b'3',
            Self::Unknown(value) => value,
        }
    }
}

/// Copied MWCB decline levels with their own feed-sequence provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMwcbLevelsObservation {
    header: ItchHeader,
    sequence: u64,
    prices: [u64; 3],
}

impl ItchMwcbLevelsObservation {
    /// Returns the header, including zero locate and nanoseconds since midnight.
    pub const fn header(self) -> ItchHeader {
        self.header
    }

    /// Returns the application sequence of this decline-level message.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    /// Returns level-one, level-two, and level-three raw prices, in that order.
    /// Each integer has eight implied decimal places; no ordering or economic
    /// plausibility is inferred or validated from these numbers.
    pub const fn prices(self) -> [u64; 3] {
        self.prices
    }
}

/// Copied MWCB breach status with its own feed-sequence provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMwcbStatusObservation {
    header: ItchHeader,
    sequence: u64,
    level: ItchMwcbLevel,
}

impl ItchMwcbStatusObservation {
    /// Returns the header, including zero locate and nanoseconds since midnight.
    pub const fn header(self) -> ItchHeader {
        self.header
    }

    /// Returns the application sequence of this breach-status message.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    /// Returns the reported breach level without deriving trading permission.
    pub const fn level(self) -> ItchMwcbLevel {
        self.level
    }
}

/// Result of observing one accepted MWCB metadata message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMwcbUpdate {
    /// A newer decline-level observation was accepted without clearing status.
    LevelsApplied {
        /// Previous decline-level observation, if present.
        previous: Option<ItchMwcbLevelsObservation>,
        /// Newly accepted decline levels.
        current: ItchMwcbLevelsObservation,
    },
    /// A newer status observation was accepted without changing decline levels.
    StatusApplied {
        /// Previous status observation, if present.
        previous: Option<ItchMwcbStatusObservation>,
        /// Newly accepted status.
        current: ItchMwcbStatusObservation,
    },
    /// The latest sequence and all retained fields repeat exactly.
    Duplicate {
        /// Unchanged latest feed sequence.
        sequence: u64,
    },
}

/// Failure validating or ordering an MWCB observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMwcbError {
    /// Raw input failed the existing ITCH codec.
    Decode(ItchDecodeError),
    /// The message is neither decline levels (`V`) nor breach status (`W`).
    UnsupportedMessageType {
        /// Rejected message type.
        message_type: ItchMessageType,
    },
    /// A manually modified decoded view has a header inconsistent with its variant.
    HeaderTypeMismatch {
        /// Type required by the decoded variant.
        expected: ItchMessageType,
        /// Type found in the supplied header.
        actual: ItchMessageType,
    },
    /// Both session-wide message types require locate zero.
    InvalidStockLocate {
        /// Rejected nonzero stock locate.
        stock_locate: u16,
    },
    /// A sequence older than either accepted observation would reorder metadata.
    StaleSequence {
        /// Latest accepted sequence across both message kinds.
        last: u64,
        /// Rejected sequence.
        received: u64,
    },
    /// A repeated latest sequence has a different kind or retained fields.
    ConflictingSequence {
        /// Repeated sequence.
        sequence: u64,
    },
}

impl fmt::Display for ItchMwcbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "ITCH MWCB decode failed: {error}"),
            Self::UnsupportedMessageType { message_type } => write!(
                f,
                "ITCH MWCB tracker requires V or W, received {message_type}"
            ),
            Self::HeaderTypeMismatch { expected, actual } => {
                write!(f, "ITCH MWCB header requires {expected}, received {actual}")
            }
            Self::InvalidStockLocate { stock_locate } => {
                write!(f, "ITCH MWCB locate must be zero, received {stock_locate}")
            }
            Self::StaleSequence { last, received } => {
                write!(f, "ITCH MWCB sequence {received} precedes accepted {last}")
            }
            Self::ConflictingSequence { sequence } => {
                write!(f, "ITCH MWCB observation conflicts at sequence {sequence}")
            }
        }
    }
}

impl Error for ItchMwcbError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

/// Allocation-free decline-level and breach-status observations for one session.
///
/// Enabled by `nasdaq_itch`. Both kinds share one host-supplied admitted feed
/// sequence domain. Their independent sequence/header evidence is retained;
/// a levels update does not clear a previous breach or imply which thresholds
/// applied to it. Status may arrive before levels on a late join. Missing
/// observations are `None`, not inferred clear/unbreached states.
///
/// This is not a trading-permission gate, threshold calculator, or feed
/// continuity validator. Gaps may contain unrelated messages. The host owns
/// freshness, metadata recovery, publication, and explicit generation reset.
/// No System Event or message type implicitly resets this tracker or a book.
///
/// # Example
/// ```
/// use of_adapters::{ItchMwcbTracker, ItchMwcbLevel};
/// let mut tracker = ItchMwcbTracker::new();
/// let payload = b"W\x00\x00\x00\x00\x00\x00\x00\x00\x00\x001";
/// tracker.observe_payload(100, payload)?;
/// assert_eq!(tracker.status().unwrap().level(), ItchMwcbLevel::One);
/// assert_eq!(tracker.levels(), None); // A status does not imply threshold data.
/// tracker.reset();
/// assert_eq!(tracker.status(), None);
/// # Ok::<(), of_adapters::ItchMwcbError>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItchMwcbTracker {
    levels: Option<ItchMwcbLevelsObservation>,
    status: Option<ItchMwcbStatusObservation>,
}

impl ItchMwcbTracker {
    /// Creates empty observations without allocating.
    pub const fn new() -> Self {
        Self {
            levels: None,
            status: None,
        }
    }

    /// Returns the last decline levels with their independent provenance.
    pub const fn levels(&self) -> Option<ItchMwcbLevelsObservation> {
        self.levels
    }

    /// Returns the last breach status with its independent provenance.
    pub const fn status(&self) -> Option<ItchMwcbStatusObservation> {
        self.status
    }

    /// Returns the most recent accepted sequence across both message kinds.
    pub const fn last_sequence(&self) -> Option<u64> {
        match (self.levels, self.status) {
            (Some(levels), Some(status)) => Some(if levels.sequence > status.sequence {
                levels.sequence
            } else {
                status.sequence
            }),
            (Some(levels), None) => Some(levels.sequence),
            (None, Some(status)) => Some(status.sequence),
            (None, None) => None,
        }
    }

    /// Decodes and observes one complete `V` or `W` payload.
    ///
    /// # Errors
    /// Returns a decode, type, locate, or ordering error without changing
    /// either observation. External readiness is not automatically managed.
    pub fn observe_payload(
        &mut self,
        sequence: u64,
        payload: &[u8],
    ) -> Result<ItchMwcbUpdate, ItchMwcbError> {
        let message = decode_itch5(payload).map_err(ItchMwcbError::Decode)?;
        self.observe_message(sequence, &message)
    }

    /// Observes a decoded MWCB message from an admitted feed.
    ///
    /// Sequences are ordered across both kinds, not by exchange timestamp.
    /// Only the latest accepted sequence may repeat idempotently, and its
    /// kind and every retained field must match. Raw prices and unknown breach
    /// bytes remain uninterpreted; newer levels never silently clear status.
    ///
    /// # Errors
    /// Unsupported variants, inconsistent headers, nonzero locates, stale
    /// sequences, and conflicting repeats preserve both accepted observations.
    pub fn observe_message(
        &mut self,
        sequence: u64,
        message: &ItchMessage<'_>,
    ) -> Result<ItchMwcbUpdate, ItchMwcbError> {
        let candidate = Candidate::from_message(sequence, message)?;
        if let Some(last) = self.last_sequence() {
            if sequence < last {
                return Err(ItchMwcbError::StaleSequence {
                    last,
                    received: sequence,
                });
            }
            if sequence == last {
                return if candidate.matches_current(self) {
                    Ok(ItchMwcbUpdate::Duplicate { sequence })
                } else {
                    Err(ItchMwcbError::ConflictingSequence { sequence })
                };
            }
        }
        Ok(match candidate {
            Candidate::Levels(current) => ItchMwcbUpdate::LevelsApplied {
                previous: self.levels.replace(current),
                current,
            },
            Candidate::Status(current) => ItchMwcbUpdate::StatusApplied {
                previous: self.status.replace(current),
                current,
            },
        })
    }

    /// Clears both observations for an explicit day/session/recovery generation.
    pub fn reset(&mut self) {
        self.levels = None;
        self.status = None;
    }
}

enum Candidate {
    Levels(ItchMwcbLevelsObservation),
    Status(ItchMwcbStatusObservation),
}

impl Candidate {
    fn from_message(sequence: u64, message: &ItchMessage<'_>) -> Result<Self, ItchMwcbError> {
        match message {
            ItchMessage::MwcbDeclineLevel(levels) => {
                validate_header(levels.header, ItchMessageType::MwcbDeclineLevel)?;
                Ok(Self::Levels(ItchMwcbLevelsObservation {
                    header: levels.header,
                    sequence,
                    prices: [
                        levels.level_one_price,
                        levels.level_two_price,
                        levels.level_three_price,
                    ],
                }))
            }
            ItchMessage::MwcbStatus(status) => {
                validate_header(status.header, ItchMessageType::MwcbStatus)?;
                Ok(Self::Status(ItchMwcbStatusObservation {
                    header: status.header,
                    sequence,
                    level: ItchMwcbLevel::from_byte(status.breached_level),
                }))
            }
            other => Err(ItchMwcbError::UnsupportedMessageType {
                message_type: other.message_type(),
            }),
        }
    }

    fn matches_current(&self, tracker: &ItchMwcbTracker) -> bool {
        match self {
            Self::Levels(levels) => tracker.levels == Some(*levels),
            Self::Status(status) => tracker.status == Some(*status),
        }
    }
}

fn validate_header(header: ItchHeader, expected: ItchMessageType) -> Result<(), ItchMwcbError> {
    if header.message_type != expected {
        return Err(ItchMwcbError::HeaderTypeMismatch {
            expected,
            actual: header.message_type,
        });
    }
    if header.stock_locate != 0 {
        return Err(ItchMwcbError::InvalidStockLocate {
            stock_locate: header.stock_locate,
        });
    }
    Ok(())
}
