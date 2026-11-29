//! Fixed-capacity scalar Security Definition storage and lifecycle ordering.
//!
//! Key declarations and helpers are `CmeMdpInstrumentDefinition`,
//! `CmeMdpInstrumentDefinitionApply`, `CmeMdpInstrumentDefinitionError`,
//! `InstrumentDefinitionSlot`, `CmeMdpInstrumentDefinitionTable`. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_instrument_definition` beside `contracts`, `decoder`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use std::{error::Error, fmt};

/// One profile-decoded CME Security Definition boundary.
///
/// The fields are intentionally scalar and copyable so a definition can be
/// passed through a fixed-capacity table without allocating. `trading_status`
/// preserves the raw tag 1682 value because products and delivery profiles can
/// expose different status subsets; callers should apply their documented
/// venue policy instead of treating this value as a universal tradability
/// decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentDefinition {
    /// Tag 48 `SecurityID` identifying the instrument on this channel.
    pub security_id: i32,
    /// Tag 1180 `ApplID` identifying the channel/application.
    pub appl_id: i16,
    /// Tag 1300 `MarketSegmentID` identifying the market segment.
    pub market_segment_id: u8,
    /// Tag 264 `MarketDepth` advertised for the instrument.
    pub market_depth: u16,
    /// Tag 779 `LastUpdateTime` in UTC nanoseconds since the Unix epoch.
    pub last_update_time_ns: u64,
    /// Raw tag 1682 `MDSecurityTradingStatus` value.
    pub trading_status: i32,
}

impl CmeMdpInstrumentDefinition {
    /// Creates a validated scalar instrument definition.
    ///
    /// # Errors
    /// Returns [`CmeMdpInstrumentDefinitionError::InvalidMarketDepth`] when
    /// `market_depth` is zero. The compile-time capacity of an eventual book
    /// is validated by [`crate::CmeMdpMbpBook`], not by this reference-data
    /// value object.
    pub const fn new(
        security_id: i32,
        appl_id: i16,
        market_segment_id: u8,
        market_depth: u16,
        last_update_time_ns: u64,
        trading_status: i32,
    ) -> Result<Self, CmeMdpInstrumentDefinitionError> {
        if market_depth == 0 {
            return Err(CmeMdpInstrumentDefinitionError::InvalidMarketDepth);
        }
        Ok(Self {
            security_id,
            appl_id,
            market_segment_id,
            market_depth,
            last_update_time_ns,
            trading_status,
        })
    }
}

/// Outcome of applying one CME instrument-definition update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionApply {
    /// A new instrument definition was inserted.
    Inserted,
    /// An existing definition was replaced.
    Updated {
        /// Definition that was present before the update.
        previous: CmeMdpInstrumentDefinition,
    },
    /// The update repeated the already stored definition at the same timestamp.
    Duplicate,
    /// An existing definition was removed.
    Deleted {
        /// Definition that was removed.
        previous: CmeMdpInstrumentDefinition,
    },
}

/// Configuration or ordering error from the CME definition table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionError {
    /// A zero-capacity table cannot admit an instrument.
    ZeroCapacity,
    /// No free slot remains for a new instrument.
    CapacityExceeded {
        /// Instrument that could not be inserted.
        security_id: i32,
        /// Configured table capacity.
        capacity: usize,
    },
    /// A definition advertised no market depth.
    InvalidMarketDepth,
    /// An incremental update was supplied for an unknown instrument.
    MissingDefinition {
        /// Instrument that was not found.
        security_id: i32,
    },
    /// An update would move reference data backwards in time.
    StaleUpdate {
        /// Instrument being updated.
        security_id: i32,
        /// Existing tag 779 value.
        existing_time_ns: u64,
        /// Received tag 779 value.
        received_time_ns: u64,
    },
    /// Two different definitions arrived with the same tag 779 timestamp.
    AmbiguousUpdate {
        /// Instrument being updated.
        security_id: i32,
        /// Shared tag 779 value.
        update_time_ns: u64,
    },
}

impl fmt::Display for CmeMdpInstrumentDefinitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => {
                formatter.write_str("CME instrument definition capacity must be positive")
            }
            Self::CapacityExceeded {
                security_id,
                capacity,
            } => write!(
                formatter,
                "CME instrument definition table is full at capacity {capacity}; security_id={security_id}"
            ),
            Self::InvalidMarketDepth => {
                formatter.write_str("CME instrument definition market depth must be positive")
            }
            Self::MissingDefinition { security_id } => write!(
                formatter,
                "CME instrument definition is missing for security_id={security_id}"
            ),
            Self::StaleUpdate {
                security_id,
                existing_time_ns,
                received_time_ns,
            } => write!(
                formatter,
                "CME instrument definition update is stale for security_id={security_id}: existing={existing_time_ns}, received={received_time_ns}"
            ),
            Self::AmbiguousUpdate {
                security_id,
                update_time_ns,
            } => write!(
                formatter,
                "CME instrument definition update is ambiguous for security_id={security_id} at timestamp {update_time_ns}"
            ),
        }
    }
}

impl Error for CmeMdpInstrumentDefinitionError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InstrumentDefinitionSlot {
    definition: CmeMdpInstrumentDefinition,
}

/// Fixed-capacity reference-data table keyed by CME `SecurityID`.
///
/// The table uses caller-owned open-addressed storage. It performs no heap
/// allocation or locking after construction, and every lookup is bounded by
/// `CAPACITY`. A definition's tag 779 timestamp must not move backwards. This
/// prevents a delayed replay or duplicate feed from replacing newer reference
/// data while leaving the choice of channel/session boundary to the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentDefinitionTable<const CAPACITY: usize> {
    slots: [Option<InstrumentDefinitionSlot>; CAPACITY],
    len: usize,
}

impl<const CAPACITY: usize> CmeMdpInstrumentDefinitionTable<CAPACITY> {
    /// Creates an empty definition table.
    pub const fn new() -> Result<Self, CmeMdpInstrumentDefinitionError> {
        if CAPACITY == 0 {
            return Err(CmeMdpInstrumentDefinitionError::ZeroCapacity);
        }
        Ok(Self {
            slots: [None; CAPACITY],
            len: 0,
        })
    }

    /// Returns the configured instrument-definition capacity.
    pub const fn capacity(&self) -> usize {
        CAPACITY
    }

    /// Returns the number of definitions currently stored.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the table has no definitions.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a copied definition for one `SecurityID`.
    pub fn get(&self, security_id: i32) -> Option<CmeMdpInstrumentDefinition> {
        self.find_index(security_id)
            .and_then(|index| self.slots[index].map(|slot| slot.definition))
    }

    /// Returns whether a definition exists for one `SecurityID`.
    pub fn contains(&self, security_id: i32) -> bool {
        self.find_index(security_id).is_some()
    }

    /// Iterates copied definitions in table-slot order.
    ///
    /// Slot order is deterministic for a fixed capacity and insertion history,
    /// but callers must not treat it as exchange order. Sort or index by
    /// `security_id` outside the hot path when presentation order is required.
    pub fn iter(&self) -> impl Iterator<Item = CmeMdpInstrumentDefinition> + '_ {
        self.slots
            .iter()
            .filter_map(|slot| slot.map(|value| value.definition))
    }

    /// Applies an initial, modify, or delete definition update.
    ///
    /// The timestamp check occurs before mutation. A duplicate update at the
    /// same timestamp is harmless and returns `Duplicate`; a changed payload at
    /// that timestamp is rejected as stale because the feed does not provide a
    /// deterministic ordering between the two values.
    pub fn apply(
        &mut self,
        action: CmeMdpInstrumentDefinitionAction,
        definition: CmeMdpInstrumentDefinition,
    ) -> Result<CmeMdpInstrumentDefinitionApply, CmeMdpInstrumentDefinitionError> {
        if definition.market_depth == 0 {
            return Err(CmeMdpInstrumentDefinitionError::InvalidMarketDepth);
        }
        let existing_index = self.find_index(definition.security_id);
        match action {
            CmeMdpInstrumentDefinitionAction::Initial => match existing_index {
                None => {
                    self.insert(definition)?;
                    Ok(CmeMdpInstrumentDefinitionApply::Inserted)
                }
                Some(index) => self.replace_existing(index, definition),
            },
            CmeMdpInstrumentDefinitionAction::Modify => {
                let index =
                    existing_index.ok_or(CmeMdpInstrumentDefinitionError::MissingDefinition {
                        security_id: definition.security_id,
                    })?;
                self.replace_existing(index, definition)
            }
            CmeMdpInstrumentDefinitionAction::Delete => {
                let index =
                    existing_index.ok_or(CmeMdpInstrumentDefinitionError::MissingDefinition {
                        security_id: definition.security_id,
                    })?;
                let previous = self.slots[index]
                    .expect("definition slot exists")
                    .definition;
                if definition.last_update_time_ns < previous.last_update_time_ns {
                    return Err(CmeMdpInstrumentDefinitionError::StaleUpdate {
                        security_id: definition.security_id,
                        existing_time_ns: previous.last_update_time_ns,
                        received_time_ns: definition.last_update_time_ns,
                    });
                }
                self.slots[index] = None;
                self.len -= 1;
                self.rehash_after_remove(index);
                Ok(CmeMdpInstrumentDefinitionApply::Deleted { previous })
            }
        }
    }

    /// Removes a definition without fabricating a wire update.
    pub fn remove(
        &mut self,
        security_id: i32,
    ) -> Result<CmeMdpInstrumentDefinition, CmeMdpInstrumentDefinitionError> {
        let index = self
            .find_index(security_id)
            .ok_or(CmeMdpInstrumentDefinitionError::MissingDefinition { security_id })?;
        let previous = self.slots[index]
            .expect("definition slot exists")
            .definition;
        self.slots[index] = None;
        self.len -= 1;
        self.rehash_after_remove(index);
        Ok(previous)
    }

    /// Clears all definitions without reallocating.
    pub const fn reset(&mut self) {
        self.slots = [None; CAPACITY];
        self.len = 0;
    }

    fn replace_existing(
        &mut self,
        index: usize,
        definition: CmeMdpInstrumentDefinition,
    ) -> Result<CmeMdpInstrumentDefinitionApply, CmeMdpInstrumentDefinitionError> {
        let previous = self.slots[index]
            .expect("definition slot exists")
            .definition;
        if definition.last_update_time_ns < previous.last_update_time_ns {
            return Err(CmeMdpInstrumentDefinitionError::StaleUpdate {
                security_id: definition.security_id,
                existing_time_ns: previous.last_update_time_ns,
                received_time_ns: definition.last_update_time_ns,
            });
        }
        if definition == previous {
            return Ok(CmeMdpInstrumentDefinitionApply::Duplicate);
        }
        if definition.last_update_time_ns == previous.last_update_time_ns {
            return Err(CmeMdpInstrumentDefinitionError::AmbiguousUpdate {
                security_id: definition.security_id,
                update_time_ns: definition.last_update_time_ns,
            });
        }
        self.slots[index] = Some(InstrumentDefinitionSlot { definition });
        Ok(CmeMdpInstrumentDefinitionApply::Updated { previous })
    }

    fn insert(
        &mut self,
        definition: CmeMdpInstrumentDefinition,
    ) -> Result<(), CmeMdpInstrumentDefinitionError> {
        let start = Self::hash(definition.security_id);
        for offset in 0..CAPACITY {
            let index = (start + offset) % CAPACITY;
            if self.slots[index].is_none() {
                self.slots[index] = Some(InstrumentDefinitionSlot { definition });
                self.len += 1;
                return Ok(());
            }
        }
        Err(CmeMdpInstrumentDefinitionError::CapacityExceeded {
            security_id: definition.security_id,
            capacity: CAPACITY,
        })
    }

    fn hash(security_id: i32) -> usize {
        let value = (security_id as u32).wrapping_mul(0x9e37_79b9);
        value as usize % CAPACITY
    }

    fn find_index(&self, security_id: i32) -> Option<usize> {
        if CAPACITY == 0 {
            return None;
        }
        let start = Self::hash(security_id);
        for offset in 0..CAPACITY {
            let index = (start + offset) % CAPACITY;
            match self.slots[index] {
                Some(slot) if slot.definition.security_id == security_id => return Some(index),
                None => return None,
                Some(_) => {}
            }
        }
        None
    }

    fn rehash_after_remove(&mut self, removed: usize) {
        if CAPACITY == 0 {
            return;
        }
        let mut index = (removed + 1) % CAPACITY;
        while let Some(slot) = self.slots[index].take() {
            self.len -= 1;
            self.insert(slot.definition)
                .expect("rehash has a removed slot");
            index = (index + 1) % CAPACITY;
        }
    }
}
