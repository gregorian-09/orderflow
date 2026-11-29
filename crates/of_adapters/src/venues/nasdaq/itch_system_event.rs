//! Allocation-free observations of session-wide ITCH System Event messages.
//!
//! Key declarations and helpers are `ItchSystemEventKind`, `ItchSystemEventObservation`,
//! `ItchSystemEventUpdate`, `ItchSystemEventError`, `ItchSystemEventTracker`. The file is grouped
//! under `crates/of_adapters/src/venues/nasdaq` beside `itch`, `itch_directory`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

use crate::itch::{
    decode_itch5, ItchDecodeError, ItchHeader, ItchMessage, ItchMessageType, ItchSystemEvent,
};

/// Event code reported by a pinned ITCH System Event (`S`) message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchSystemEventKind {
    /// Start of messages (`O`).
    StartMessages,
    /// Start of system hours (`S`).
    StartSystemHours,
    /// Start of market hours (`Q`).
    StartMarketHours,
    /// End of market hours (`M`).
    EndMarketHours,
    /// End of system hours (`E`).
    EndSystemHours,
    /// End of messages (`C`).
    EndMessages,
    /// Unrecognized raw byte, preserved without assigning lifecycle meaning.
    Unknown(u8),
}

impl ItchSystemEventKind {
    /// Interprets the six pinned codes and preserves all other raw bytes.
    pub const fn from_byte(value: u8) -> Self {
        match value {
            b'O' => Self::StartMessages,
            b'S' => Self::StartSystemHours,
            b'Q' => Self::StartMarketHours,
            b'M' => Self::EndMarketHours,
            b'E' => Self::EndSystemHours,
            b'C' => Self::EndMessages,
            other => Self::Unknown(other),
        }
    }

    /// Returns the original event-code byte.
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::StartMessages => b'O',
            Self::StartSystemHours => b'S',
            Self::StartMarketHours => b'Q',
            Self::EndMarketHours => b'M',
            Self::EndSystemHours => b'E',
            Self::EndMessages => b'C',
            Self::Unknown(value) => value,
        }
    }
}

/// Copied evidence for one accepted System Event observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchSystemEventObservation {
    header: ItchHeader,
    sequence: u64,
    kind: ItchSystemEventKind,
}

impl ItchSystemEventObservation {
    /// Returns the header, including zero locate and nanoseconds since midnight.
    pub const fn header(self) -> ItchHeader {
        self.header
    }

    /// Returns the caller-supplied application feed sequence.
    pub const fn sequence(self) -> u64 {
        self.sequence
    }

    /// Returns the observed event kind, preserving unknown bytes.
    pub const fn kind(self) -> ItchSystemEventKind {
        self.kind
    }
}

/// Result of observing one valid System Event at its application sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchSystemEventUpdate {
    /// A first or newer event replaced the previous observation.
    Applied {
        /// Previous observation, if present.
        previous: Option<ItchSystemEventObservation>,
        /// Newly accepted observation.
        current: ItchSystemEventObservation,
    },
    /// The sequence and every retained field exactly repeat the accepted event.
    Duplicate {
        /// Unchanged accepted observation.
        current: ItchSystemEventObservation,
    },
}

/// Failure validating or ordering a System Event observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchSystemEventError {
    /// The raw payload failed the existing ITCH decoder.
    Decode(ItchDecodeError),
    /// The message variant or supplied header does not identify System Event.
    UnsupportedMessageType {
        /// Received message/header type.
        message_type: ItchMessageType,
    },
    /// A session-wide System Event must have stock locate zero.
    InvalidStockLocate {
        /// Rejected nonzero locate.
        stock_locate: u16,
    },
    /// An older application sequence cannot replace the accepted event.
    StaleSequence {
        /// Last accepted sequence.
        last: u64,
        /// Rejected older sequence.
        received: u64,
    },
    /// A repeated application sequence carries different retained fields.
    ConflictingSequence {
        /// Repeated sequence whose fields conflict.
        sequence: u64,
    },
}

impl fmt::Display for ItchSystemEventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "ITCH system-event decode failed: {error}"),
            Self::UnsupportedMessageType { message_type } => write!(
                f,
                "ITCH system-event tracker requires S, received {message_type}"
            ),
            Self::InvalidStockLocate { stock_locate } => write!(
                f,
                "ITCH system-event locate must be zero, received {stock_locate}"
            ),
            Self::StaleSequence { last, received } => write!(
                f,
                "ITCH system event has stale sequence {received}, accepted {last}"
            ),
            Self::ConflictingSequence { sequence } => {
                write!(f, "ITCH system event conflicts at sequence {sequence}")
            }
        }
    }
}

impl Error for ItchSystemEventError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

/// Latest accepted System Event for one host-owned ITCH session generation.
///
/// Enabled by `nasdaq_itch`. This observer performs no allocation, I/O, or
/// callbacks. It accepts a late join at any event and orders observations by
/// the host's admitted application sequence, not timestamps. Sequence gaps may
/// contain other messages; this tracker does not establish feed continuity.
/// Unknown event bytes replace the previous observation without guessing a
/// market phase. An unseen session returns `None`.
///
/// This is not a phase-transition validator or a market-open/trading-permission
/// gate. Neither start nor end events clear books, trading-action tables, or
/// readiness. The host owns generation reset, freshness, recovery, and ordered
/// metadata publication. Reset explicitly before accepting a restarted sequence.
///
/// # Example
/// ```
/// use of_adapters::{ItchSystemEventTracker, ItchSystemEventKind};
/// let mut tracker = ItchSystemEventTracker::new();
/// let payload = b"S\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00Q";
/// tracker.observe_payload(100, payload)?;
/// assert_eq!(tracker.last().unwrap().kind(), ItchSystemEventKind::StartMarketHours);
/// tracker.reset();
/// assert_eq!(tracker.last(), None);
/// # Ok::<(), of_adapters::ItchSystemEventError>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItchSystemEventTracker {
    last: Option<ItchSystemEventObservation>,
}

impl ItchSystemEventTracker {
    /// Creates an empty tracker without allocating.
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// Returns copied evidence for the last accepted event, if observed.
    pub const fn last(&self) -> Option<ItchSystemEventObservation> {
        self.last
    }

    /// Decodes and observes one complete System Event payload.
    ///
    /// # Errors
    /// Returns a decode, unsupported-type, locate, or ordering error without
    /// changing the tracker. Rejection does not manage external readiness.
    pub fn observe_payload(
        &mut self,
        sequence: u64,
        payload: &[u8],
    ) -> Result<ItchSystemEventUpdate, ItchSystemEventError> {
        match decode_itch5(payload).map_err(ItchSystemEventError::Decode)? {
            ItchMessage::SystemEvent(event) => self.observe(sequence, &event),
            message => Err(ItchSystemEventError::UnsupportedMessageType {
                message_type: message.message_type(),
            }),
        }
    }

    /// Observes a decoded System Event from an already-admitted feed message.
    ///
    /// Identical sequence/header/code repeats are idempotent. A higher
    /// sequence may repeat the same code and is still a new observation.
    /// Start-of-messages does not bypass ordering or implicitly reset state.
    ///
    /// # Errors
    /// Returns an error for a non-System-Event header, nonzero locate, stale
    /// sequence, or conflicting repeat. Every error preserves the full prior
    /// observation, including when the caller modified the decoded view.
    pub fn observe(
        &mut self,
        sequence: u64,
        event: &ItchSystemEvent,
    ) -> Result<ItchSystemEventUpdate, ItchSystemEventError> {
        if event.header.message_type != ItchMessageType::SystemEvent {
            return Err(ItchSystemEventError::UnsupportedMessageType {
                message_type: event.header.message_type,
            });
        }
        if event.header.stock_locate != 0 {
            return Err(ItchSystemEventError::InvalidStockLocate {
                stock_locate: event.header.stock_locate,
            });
        }
        let current = ItchSystemEventObservation {
            header: event.header,
            sequence,
            kind: ItchSystemEventKind::from_byte(event.event_code),
        };
        if let Some(previous) = self.last {
            if sequence < previous.sequence {
                return Err(ItchSystemEventError::StaleSequence {
                    last: previous.sequence,
                    received: sequence,
                });
            }
            if sequence == previous.sequence {
                return if previous == current {
                    Ok(ItchSystemEventUpdate::Duplicate { current: previous })
                } else {
                    Err(ItchSystemEventError::ConflictingSequence { sequence })
                };
            }
        }
        let previous = self.last.replace(current);
        Ok(ItchSystemEventUpdate::Applied { previous, current })
    }

    /// Clears the observation for an explicit new session/recovery generation.
    pub fn reset(&mut self) {
        self.last = None;
    }
}
