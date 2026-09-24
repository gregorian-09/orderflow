//! Bounded CME instrument identity and event-time mapping.
//!
//! CME separates instrument reference data from incremental book messages.
//! This module keeps that boundary explicit: a fixed-capacity directory joins
//! a validated `SecurityID` definition to a caller-supplied symbol byte field,
//! while [`CmeMdpEventTimestamps`] keeps exchange, gateway, and local receive
//! clocks distinct. Neither API allocates on lookup or update.

use std::error::Error;
use std::fmt;

use crate::{CmeMdpInstrumentDefinition, CmeMdpInstrumentDefinitionAction};

/// Event timestamps captured from the CME exchange, gateway, and host.
///
/// `exchange_time_ns` is normally tag 60 `TransactTime`; `gateway_time_ns` is
/// the UDP technical-header sending timestamp; and `receive_time_ns` is
/// supplied by the host at datagram ingress using the same epoch and unit as
/// the other two values. The values are preserved even when clocks are not
/// ordered so replay and clock-skew diagnostics do not lose evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpEventTimestamps {
    /// Exchange event time, normally tag 60 `TransactTime`.
    pub exchange_time_ns: u64,
    /// CME gateway sending time from the UDP technical header.
    pub gateway_time_ns: u64,
    /// Host receive time captured at datagram ingress.
    pub receive_time_ns: u64,
}

impl CmeMdpEventTimestamps {
    /// Creates a three-clock event-time record without normalizing values.
    pub const fn new(exchange_time_ns: u64, gateway_time_ns: u64, receive_time_ns: u64) -> Self {
        Self {
            exchange_time_ns,
            gateway_time_ns,
            receive_time_ns,
        }
    }

    /// Returns gateway-minus-exchange latency when the clocks are ordered.
    ///
    /// `None` indicates clock skew or an invalid timestamp source ordering;
    /// returning no measurement is safer than publishing a wrapped integer.
    pub const fn gateway_latency_ns(self) -> Option<u64> {
        self.gateway_time_ns.checked_sub(self.exchange_time_ns)
    }

    /// Returns receive-minus-gateway ingress latency when the clocks are ordered.
    pub const fn ingress_latency_ns(self) -> Option<u64> {
        self.receive_time_ns.checked_sub(self.gateway_time_ns)
    }

    /// Returns receive-minus-exchange end-to-end latency when ordered.
    pub const fn end_to_end_latency_ns(self) -> Option<u64> {
        self.receive_time_ns.checked_sub(self.exchange_time_ns)
    }

    /// Returns whether exchange, gateway, and receive clocks are nondecreasing.
    pub const fn is_ordered(self) -> bool {
        self.exchange_time_ns <= self.gateway_time_ns
            && self.gateway_time_ns <= self.receive_time_ns
    }
}

/// A CME definition joined to a bounded symbol byte representation.
///
/// The symbol bytes are copied into caller-selected fixed storage because CME
/// definitions are often fixed-width, padded ASCII fields and should not keep
/// a packet receive buffer alive. The bytes remain unparsed so a venue profile
/// can apply its own trimming and symbol-encoding rules at the ownership
/// boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentDirectoryEntry<const SYMBOL_CAPACITY: usize> {
    definition: CmeMdpInstrumentDefinition,
    symbol: [u8; SYMBOL_CAPACITY],
    symbol_len: usize,
}

impl<const SYMBOL_CAPACITY: usize> CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY> {
    /// Creates an identity entry from validated reference data and symbol bytes.
    pub fn new(
        definition: CmeMdpInstrumentDefinition,
        symbol: &[u8],
    ) -> Result<Self, CmeMdpInstrumentDirectoryError> {
        validate_definition(&definition)?;
        let (symbol, symbol_len) = copy_symbol::<SYMBOL_CAPACITY>(symbol)?;
        Ok(Self {
            definition,
            symbol,
            symbol_len,
        })
    }

    /// Returns the complete scalar CME definition.
    pub const fn definition(self) -> CmeMdpInstrumentDefinition {
        self.definition
    }

    /// Returns the CME `SecurityID` key.
    pub const fn security_id(self) -> i32 {
        self.definition.security_id
    }

    /// Returns the symbol bytes without fixed-width padding.
    pub fn symbol(&self) -> &[u8] {
        &self.symbol[..self.symbol_len]
    }

    /// Returns the configured symbol storage capacity.
    pub const fn symbol_capacity(&self) -> usize {
        SYMBOL_CAPACITY
    }

    /// Returns the tag 779 timestamp associated with this identity.
    pub const fn last_update_time_ns(self) -> u64 {
        self.definition.last_update_time_ns
    }
}

/// Failure returned while constructing or updating a CME identity directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDirectoryError {
    /// The directory cannot have zero slots.
    ZeroCapacity,
    /// The symbol storage width cannot represent the configured symbol length.
    ZeroSymbolCapacity,
    /// The supplied symbol has no bytes after profile-side padding removal.
    EmptySymbol,
    /// The supplied symbol does not fit the compile-time storage width.
    SymbolTooLong {
        /// Supplied symbol length.
        length: usize,
        /// Configured symbol storage width.
        capacity: usize,
    },
    /// A symbol byte is outside the profile's printable ASCII boundary.
    NonAsciiSymbol {
        /// Zero-based byte index.
        index: usize,
        /// Rejected byte value.
        byte: u8,
    },
    /// A reference definition advertised no market depth.
    InvalidMarketDepth,
    /// No free slot remains for a new instrument.
    CapacityExceeded {
        /// Instrument that could not be inserted.
        security_id: i32,
        /// Configured table capacity.
        capacity: usize,
    },
    /// A modify or delete update has no existing identity.
    MissingDefinition {
        /// Instrument that was not found.
        security_id: i32,
    },
    /// An update moves the identity backwards in tag 779 time.
    StaleUpdate {
        /// Instrument being updated.
        security_id: i32,
        /// Existing tag 779 value.
        existing_time_ns: u64,
        /// Received tag 779 value.
        received_time_ns: u64,
    },
    /// Different identity data shares an existing tag 779 timestamp.
    AmbiguousUpdate {
        /// Instrument being updated.
        security_id: i32,
        /// Shared tag 779 value.
        update_time_ns: u64,
    },
}

impl fmt::Display for CmeMdpInstrumentDirectoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => {
                formatter.write_str("CME instrument directory capacity must be positive")
            }
            Self::ZeroSymbolCapacity => {
                formatter.write_str("CME instrument symbol capacity must be positive")
            }
            Self::EmptySymbol => formatter.write_str("CME instrument symbol must not be empty"),
            Self::SymbolTooLong { length, capacity } => write!(
                formatter,
                "CME instrument symbol length {length} exceeds capacity {capacity}"
            ),
            Self::NonAsciiSymbol { index, byte } => write!(
                formatter,
                "CME instrument symbol byte {byte} at index {index} is not printable ASCII"
            ),
            Self::InvalidMarketDepth => {
                formatter.write_str("CME instrument directory market depth must be positive")
            }
            Self::CapacityExceeded {
                security_id,
                capacity,
            } => write!(
                formatter,
                "CME instrument directory is full at capacity {capacity}; security_id={security_id}"
            ),
            Self::MissingDefinition { security_id } => write!(
                formatter,
                "CME instrument directory is missing security_id={security_id}"
            ),
            Self::StaleUpdate {
                security_id,
                existing_time_ns,
                received_time_ns,
            } => write!(
                formatter,
                "CME instrument directory update is stale for security_id={security_id}: existing={existing_time_ns}, received={received_time_ns}"
            ),
            Self::AmbiguousUpdate {
                security_id,
                update_time_ns,
            } => write!(
                formatter,
                "CME instrument directory update is ambiguous for security_id={security_id} at timestamp {update_time_ns}"
            ),
        }
    }
}

impl Error for CmeMdpInstrumentDirectoryError {}

/// Outcome of applying one identity-directory update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDirectoryApply<const SYMBOL_CAPACITY: usize> {
    /// A new identity was inserted.
    Inserted,
    /// An existing identity was replaced.
    Updated {
        /// Identity that was present before the update.
        previous: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    },
    /// The update repeated the stored definition and symbol.
    Duplicate,
    /// An identity was removed.
    Deleted {
        /// Identity that was removed.
        previous: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DirectorySlot<const SYMBOL_CAPACITY: usize> {
    entry: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
}

/// Fixed-capacity CME `SecurityID` to symbol directory.
///
/// The table owns copied symbol bytes and the scalar definition that describes
/// them. It uses open addressing and caller-selected const-generic storage,
/// so lookup, update, and removal do not allocate or lock. `symbol` is
/// optional for modify operations when the venue definition does not repeat
/// tag 55; the previous symbol is retained in that case. Delete ignores the
/// optional symbol and removes only after its timestamp is accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentDirectory<const CAPACITY: usize, const SYMBOL_CAPACITY: usize> {
    slots: [Option<DirectorySlot<SYMBOL_CAPACITY>>; CAPACITY],
    len: usize,
}

impl<const CAPACITY: usize, const SYMBOL_CAPACITY: usize>
    CmeMdpInstrumentDirectory<CAPACITY, SYMBOL_CAPACITY>
{
    /// Creates an empty fixed-capacity instrument directory.
    pub const fn new() -> Result<Self, CmeMdpInstrumentDirectoryError> {
        if CAPACITY == 0 {
            return Err(CmeMdpInstrumentDirectoryError::ZeroCapacity);
        }
        if SYMBOL_CAPACITY == 0 {
            return Err(CmeMdpInstrumentDirectoryError::ZeroSymbolCapacity);
        }
        Ok(Self {
            slots: [None; CAPACITY],
            len: 0,
        })
    }

    /// Returns the configured instrument-slot capacity.
    pub const fn capacity(&self) -> usize {
        CAPACITY
    }

    /// Returns the configured per-symbol byte capacity.
    pub const fn symbol_capacity(&self) -> usize {
        SYMBOL_CAPACITY
    }

    /// Returns the number of mapped instruments.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the directory contains no instruments.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a copied mapping for one `SecurityID`.
    pub fn get(&self, security_id: i32) -> Option<CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>> {
        self.find_index(security_id)
            .and_then(|index| self.slots[index].map(|slot| slot.entry))
    }

    /// Iterates copied mappings in deterministic table-slot order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>> + '_ {
        self.slots
            .iter()
            .filter_map(|slot| slot.map(|value| value.entry))
    }

    /// Applies an initial, modify, or delete identity update.
    ///
    /// Initial updates require `Some(symbol)`. Modify updates may pass `None`
    /// to retain the existing symbol, while delete updates ignore the symbol.
    /// The definition timestamp is checked before any slot is mutated.
    pub fn apply(
        &mut self,
        action: CmeMdpInstrumentDefinitionAction,
        definition: CmeMdpInstrumentDefinition,
        symbol: Option<&[u8]>,
    ) -> Result<CmeMdpInstrumentDirectoryApply<SYMBOL_CAPACITY>, CmeMdpInstrumentDirectoryError>
    {
        validate_definition(&definition)?;
        let existing_index = self.find_index(definition.security_id);
        match action {
            CmeMdpInstrumentDefinitionAction::Initial => {
                let symbol = symbol.ok_or(CmeMdpInstrumentDirectoryError::EmptySymbol)?;
                let candidate = CmeMdpInstrumentDirectoryEntry::new(definition, symbol)?;
                match existing_index {
                    None => {
                        self.insert(candidate)?;
                        Ok(CmeMdpInstrumentDirectoryApply::Inserted)
                    }
                    Some(index) => self.replace_existing(index, candidate),
                }
            }
            CmeMdpInstrumentDefinitionAction::Modify => {
                let index =
                    existing_index.ok_or(CmeMdpInstrumentDirectoryError::MissingDefinition {
                        security_id: definition.security_id,
                    })?;
                let previous = self.slots[index].expect("directory slot exists").entry;
                let candidate = match symbol {
                    Some(symbol) => CmeMdpInstrumentDirectoryEntry::new(definition, symbol)?,
                    None => CmeMdpInstrumentDirectoryEntry {
                        definition,
                        symbol: previous.symbol,
                        symbol_len: previous.symbol_len,
                    },
                };
                self.replace_existing(index, candidate)
            }
            CmeMdpInstrumentDefinitionAction::Delete => {
                let index =
                    existing_index.ok_or(CmeMdpInstrumentDirectoryError::MissingDefinition {
                        security_id: definition.security_id,
                    })?;
                let previous = self.slots[index].expect("directory slot exists").entry;
                ensure_timestamp_order(previous, definition)?;
                self.slots[index] = None;
                self.len -= 1;
                self.rehash_after_remove(index);
                Ok(CmeMdpInstrumentDirectoryApply::Deleted { previous })
            }
        }
    }

    /// Removes one identity without fabricating an exchange update.
    pub fn remove(
        &mut self,
        security_id: i32,
    ) -> Result<CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>, CmeMdpInstrumentDirectoryError>
    {
        let index = self
            .find_index(security_id)
            .ok_or(CmeMdpInstrumentDirectoryError::MissingDefinition { security_id })?;
        let previous = self.slots[index].expect("directory slot exists").entry;
        self.slots[index] = None;
        self.len -= 1;
        self.rehash_after_remove(index);
        Ok(previous)
    }

    /// Clears all mappings without changing fixed storage.
    pub const fn reset(&mut self) {
        self.slots = [None; CAPACITY];
        self.len = 0;
    }

    fn replace_existing(
        &mut self,
        index: usize,
        candidate: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    ) -> Result<CmeMdpInstrumentDirectoryApply<SYMBOL_CAPACITY>, CmeMdpInstrumentDirectoryError>
    {
        let previous = self.slots[index].expect("directory slot exists").entry;
        ensure_timestamp_order(previous, candidate.definition)?;
        if previous == candidate {
            return Ok(CmeMdpInstrumentDirectoryApply::Duplicate);
        }
        if previous.last_update_time_ns() == candidate.last_update_time_ns() {
            return Err(CmeMdpInstrumentDirectoryError::AmbiguousUpdate {
                security_id: candidate.security_id(),
                update_time_ns: candidate.last_update_time_ns(),
            });
        }
        self.slots[index] = Some(DirectorySlot { entry: candidate });
        Ok(CmeMdpInstrumentDirectoryApply::Updated { previous })
    }

    fn insert(
        &mut self,
        entry: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    ) -> Result<(), CmeMdpInstrumentDirectoryError> {
        let start = Self::hash(entry.security_id());
        for offset in 0..CAPACITY {
            let index = (start + offset) % CAPACITY;
            if self.slots[index].is_none() {
                self.slots[index] = Some(DirectorySlot { entry });
                self.len += 1;
                return Ok(());
            }
        }
        Err(CmeMdpInstrumentDirectoryError::CapacityExceeded {
            security_id: entry.security_id(),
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
                Some(slot) if slot.entry.security_id() == security_id => return Some(index),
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
            self.insert(slot.entry).expect("rehash has a removed slot");
            index = (index + 1) % CAPACITY;
        }
    }
}

fn validate_definition(
    definition: &CmeMdpInstrumentDefinition,
) -> Result<(), CmeMdpInstrumentDirectoryError> {
    if definition.market_depth == 0 {
        return Err(CmeMdpInstrumentDirectoryError::InvalidMarketDepth);
    }
    Ok(())
}

fn ensure_timestamp_order<const SYMBOL_CAPACITY: usize>(
    previous: CmeMdpInstrumentDirectoryEntry<SYMBOL_CAPACITY>,
    candidate: CmeMdpInstrumentDefinition,
) -> Result<(), CmeMdpInstrumentDirectoryError> {
    if candidate.last_update_time_ns < previous.last_update_time_ns() {
        return Err(CmeMdpInstrumentDirectoryError::StaleUpdate {
            security_id: candidate.security_id,
            existing_time_ns: previous.last_update_time_ns(),
            received_time_ns: candidate.last_update_time_ns,
        });
    }
    Ok(())
}

fn copy_symbol<const SYMBOL_CAPACITY: usize>(
    source: &[u8],
) -> Result<([u8; SYMBOL_CAPACITY], usize), CmeMdpInstrumentDirectoryError> {
    if SYMBOL_CAPACITY == 0 {
        return Err(CmeMdpInstrumentDirectoryError::ZeroSymbolCapacity);
    }
    let source = trim_ascii_padding(source);
    if source.is_empty() {
        return Err(CmeMdpInstrumentDirectoryError::EmptySymbol);
    }
    if source.len() > SYMBOL_CAPACITY {
        return Err(CmeMdpInstrumentDirectoryError::SymbolTooLong {
            length: source.len(),
            capacity: SYMBOL_CAPACITY,
        });
    }
    for (index, byte) in source.iter().copied().enumerate() {
        if !byte.is_ascii_graphic() {
            return Err(CmeMdpInstrumentDirectoryError::NonAsciiSymbol { index, byte });
        }
    }
    let mut symbol = [0_u8; SYMBOL_CAPACITY];
    symbol[..source.len()].copy_from_slice(source);
    Ok((symbol, source.len()))
}

fn trim_ascii_padding(value: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = value.len();
    while start < end && value[start] == b' ' {
        start += 1;
    }
    while end > start && value[end - 1] == b' ' {
        end -= 1;
    }
    &value[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definition(security_id: i32, update_time_ns: u64) -> CmeMdpInstrumentDefinition {
        CmeMdpInstrumentDefinition::new(security_id, 7, 2, 10, update_time_ns, 17).unwrap()
    }

    #[test]
    fn event_times_preserve_clock_domains_and_reject_skewed_latency() {
        let times = CmeMdpEventTimestamps::new(100, 125, 140);
        assert!(times.is_ordered());
        assert_eq!(times.gateway_latency_ns(), Some(25));
        assert_eq!(times.ingress_latency_ns(), Some(15));
        assert_eq!(times.end_to_end_latency_ns(), Some(40));

        let skewed = CmeMdpEventTimestamps::new(200, 190, 220);
        assert!(!skewed.is_ordered());
        assert_eq!(skewed.gateway_latency_ns(), None);
        assert_eq!(skewed.ingress_latency_ns(), Some(30));
    }

    #[test]
    fn maps_padded_symbols_without_allocating_on_lookup() {
        let entry = CmeMdpInstrumentDirectoryEntry::<8>::new(definition(7, 10), b" ES  ").unwrap();
        assert_eq!(entry.symbol(), b"ES");
        assert_eq!(entry.security_id(), 7);
        assert_eq!(entry.symbol_capacity(), 8);
    }

    #[test]
    fn applies_modify_without_symbol_and_rejects_ambiguous_updates() {
        let mut directory = CmeMdpInstrumentDirectory::<4, 8>::new().unwrap();
        let initial = definition(7, 10);
        assert_eq!(
            directory.apply(
                CmeMdpInstrumentDefinitionAction::Initial,
                initial,
                Some(b"ES"),
            ),
            Ok(CmeMdpInstrumentDirectoryApply::Inserted)
        );
        let modified = CmeMdpInstrumentDefinition {
            market_depth: 5,
            last_update_time_ns: 11,
            ..initial
        };
        assert!(matches!(
            directory.apply(CmeMdpInstrumentDefinitionAction::Modify, modified, None,),
            Ok(CmeMdpInstrumentDirectoryApply::Updated { .. })
        ));
        assert_eq!(directory.get(7).unwrap().symbol(), b"ES");
        assert!(matches!(
            directory.apply(
                CmeMdpInstrumentDefinitionAction::Modify,
                CmeMdpInstrumentDefinition {
                    trading_status: 18,
                    ..modified
                },
                Some(b"ESM6"),
            ),
            Err(CmeMdpInstrumentDirectoryError::AmbiguousUpdate { .. })
        ));
        assert_eq!(directory.get(7).unwrap().symbol(), b"ES");
    }

    #[test]
    fn rejects_bad_symbols_and_preserves_directory_on_stale_delete() {
        assert!(matches!(
            CmeMdpInstrumentDirectoryEntry::<4>::new(definition(1, 1), b""),
            Err(CmeMdpInstrumentDirectoryError::EmptySymbol)
        ));
        assert!(matches!(
            CmeMdpInstrumentDirectoryEntry::<4>::new(definition(1, 1), b"E\n"),
            Err(CmeMdpInstrumentDirectoryError::NonAsciiSymbol { .. })
        ));

        let mut directory = CmeMdpInstrumentDirectory::<2, 8>::new().unwrap();
        directory
            .apply(
                CmeMdpInstrumentDefinitionAction::Initial,
                definition(1, 10),
                Some(b"ES"),
            )
            .unwrap();
        assert!(matches!(
            directory.apply(
                CmeMdpInstrumentDefinitionAction::Delete,
                definition(1, 9),
                None,
            ),
            Err(CmeMdpInstrumentDirectoryError::StaleUpdate { .. })
        ));
        assert!(directory.get(1).is_some());
    }

    #[test]
    fn rehashes_collisions_after_removal() {
        let mut directory = CmeMdpInstrumentDirectory::<2, 8>::new().unwrap();
        directory
            .apply(
                CmeMdpInstrumentDefinitionAction::Initial,
                definition(0, 1),
                Some(b"A"),
            )
            .unwrap();
        directory
            .apply(
                CmeMdpInstrumentDefinitionAction::Initial,
                definition(2, 1),
                Some(b"B"),
            )
            .unwrap();
        directory.remove(0).unwrap();
        assert_eq!(directory.get(2).unwrap().symbol(), b"B");
    }
}
