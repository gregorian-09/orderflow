//! Fixed-capacity instrument-level sequence tracking for CME MDP 3.0.
//!
//! CME packet sequence establishes channel continuity, while `RptSeq` inside
//! incremental market-data entries establishes continuity for one instrument.
//! This module keeps those scopes separate. It provides a bounded open-address
//! table with no heap allocation or locks after construction. It does not
//! decode SBE templates or apply book updates.

use std::error::Error;
use std::fmt;

/// Configuration failure for a fixed-capacity instrument sequence table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmeMdpInstrumentSequenceError {
    /// A zero-capacity table cannot admit an instrument boundary.
    ZeroCapacity,
    /// The table has no free slot for a new instrument.
    CapacityExceeded {
        /// Instrument identifier that could not be admitted.
        security_id: i32,
        /// Configured slot count.
        capacity: usize,
    },
}

impl fmt::Display for CmeMdpInstrumentSequenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => write!(f, "CME MDP instrument sequence capacity must be positive"),
            Self::CapacityExceeded {
                security_id,
                capacity,
            } => write!(
                f,
                "CME MDP instrument sequence table is full at capacity {capacity}; security_id={security_id}"
            ),
        }
    }
}

impl Error for CmeMdpInstrumentSequenceError {}

/// Result of observing one CME instrument-level `RptSeq` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentSequenceObservation {
    /// The first sequence established this instrument's boundary.
    First {
        /// CME `SecurityID` value.
        security_id: i32,
        /// First observed `RptSeq` value.
        rpt_seq: u32,
    },
    /// The next contiguous instrument update may be applied.
    Applied {
        /// CME `SecurityID` value.
        security_id: i32,
        /// Accepted `RptSeq` value.
        rpt_seq: u32,
    },
    /// The update is already represented by the instrument state.
    Duplicate {
        /// CME `SecurityID` value.
        security_id: i32,
        /// Last accepted sequence.
        last_sequence: u32,
        /// Repeated or older sequence.
        observed: u32,
    },
    /// The instrument has a missing update range and must be recovered.
    Gap {
        /// CME `SecurityID` value.
        security_id: i32,
        /// First missing sequence.
        expected: u32,
        /// Sequence observed after the missing range.
        observed: u32,
        /// Number of missing sequence values.
        missing: u64,
    },
    /// A gap was already detected for this instrument, so the update remains
    /// fail-closed until the host installs a recovery boundary.
    AwaitingRecovery {
        /// CME `SecurityID` value.
        security_id: i32,
        /// Sequence that recovery must cover next.
        expected: u32,
        /// Sequence offered while recovery is pending.
        observed: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InstrumentSlot {
    security_id: i32,
    last_sequence: u32,
    recovery_required: bool,
}

/// Fixed-capacity instrument-level `RptSeq` table.
///
/// `CAPACITY` is part of the type so storage is owned by the caller and the
/// table performs no heap allocation. A linear-probe lookup makes the normal
/// path deterministic and bounded by the configured capacity. Hosts should
/// choose a capacity that leaves headroom for all active instruments on one
/// channel and reset it at the documented session boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentSequenceTable<const CAPACITY: usize> {
    slots: [Option<InstrumentSlot>; CAPACITY],
    len: usize,
}

impl<const CAPACITY: usize> CmeMdpInstrumentSequenceTable<CAPACITY> {
    /// Creates an empty table.
    pub const fn new() -> Result<Self, CmeMdpInstrumentSequenceError> {
        if CAPACITY == 0 {
            return Err(CmeMdpInstrumentSequenceError::ZeroCapacity);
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

    /// Returns the number of admitted instrument boundaries.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether no instrument boundary is admitted.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Observes one instrument-level `RptSeq` value.
    pub fn observe(
        &mut self,
        security_id: i32,
        rpt_seq: u32,
    ) -> Result<CmeMdpInstrumentSequenceObservation, CmeMdpInstrumentSequenceError> {
        let (index, first_observation) = match self.find_index(security_id) {
            Some(index) => (index, false),
            None => (self.insert_index(security_id)?, true),
        };
        let slot = self.slots[index].as_mut().expect("sequence slot exists");
        if first_observation {
            slot.last_sequence = rpt_seq;
            return Ok(CmeMdpInstrumentSequenceObservation::First {
                security_id,
                rpt_seq,
            });
        }
        if slot.recovery_required {
            return Ok(CmeMdpInstrumentSequenceObservation::AwaitingRecovery {
                security_id,
                expected: slot.last_sequence.saturating_add(1),
                observed: rpt_seq,
            });
        }
        if rpt_seq <= slot.last_sequence {
            return Ok(CmeMdpInstrumentSequenceObservation::Duplicate {
                security_id,
                last_sequence: slot.last_sequence,
                observed: rpt_seq,
            });
        }
        let expected = slot.last_sequence.saturating_add(1);
        if rpt_seq != expected {
            slot.recovery_required = true;
            return Ok(CmeMdpInstrumentSequenceObservation::Gap {
                security_id,
                expected,
                observed: rpt_seq,
                missing: u64::from(rpt_seq - expected),
            });
        }
        slot.last_sequence = rpt_seq;
        Ok(CmeMdpInstrumentSequenceObservation::Applied {
            security_id,
            rpt_seq,
        })
    }

    /// Installs a trusted instrument sequence boundary after recovery.
    pub fn reset_after_recovery(
        &mut self,
        security_id: i32,
        last_sequence: u32,
    ) -> Result<(), CmeMdpInstrumentSequenceError> {
        let index = match self.find_index(security_id) {
            Some(index) => index,
            None => self.insert_index(security_id)?,
        };
        let slot = self.slots[index].as_mut().expect("sequence slot exists");
        slot.last_sequence = last_sequence;
        slot.recovery_required = false;
        Ok(())
    }

    /// Returns the last accepted sequence for one instrument.
    pub fn last_sequence(&self, security_id: i32) -> Option<u32> {
        self.find_index(security_id)
            .and_then(|index| self.slots[index].map(|slot| slot.last_sequence))
    }

    /// Returns whether one instrument is waiting for recovery.
    pub fn recovery_required(&self, security_id: i32) -> bool {
        self.find_index(security_id)
            .and_then(|index| self.slots[index].map(|slot| slot.recovery_required))
            .unwrap_or(false)
    }

    /// Removes one instrument boundary, returning whether it was present.
    pub fn remove(&mut self, security_id: i32) -> bool {
        let Some(index) = self.find_index(security_id) else {
            return false;
        };
        self.slots[index] = None;
        self.len -= 1;
        self.rehash_after_remove(index);
        true
    }

    /// Clears all session instrument state without reallocating.
    pub const fn reset(&mut self) {
        self.slots = [None; CAPACITY];
        self.len = 0;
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
                Some(slot) if slot.security_id == security_id => return Some(index),
                None => return None,
                Some(_) => {}
            }
        }
        None
    }

    fn insert_index(&mut self, security_id: i32) -> Result<usize, CmeMdpInstrumentSequenceError> {
        if CAPACITY == 0 {
            return Err(CmeMdpInstrumentSequenceError::ZeroCapacity);
        }
        let start = Self::hash(security_id);
        for offset in 0..CAPACITY {
            let index = (start + offset) % CAPACITY;
            if self.slots[index].is_none() {
                self.slots[index] = Some(InstrumentSlot {
                    security_id,
                    last_sequence: 0,
                    recovery_required: false,
                });
                self.len += 1;
                return Ok(index);
            }
        }
        Err(CmeMdpInstrumentSequenceError::CapacityExceeded {
            security_id,
            capacity: CAPACITY,
        })
    }

    fn rehash_after_remove(&mut self, removed: usize) {
        if CAPACITY == 0 {
            return;
        }
        let mut index = (removed + 1) % CAPACITY;
        while let Some(slot) = self.slots[index].take() {
            self.len -= 1;
            let target = self
                .insert_index(slot.security_id)
                .expect("rehash has a removed slot");
            self.slots[target] = Some(slot);
            index = (index + 1) % CAPACITY;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_contiguous_and_duplicate_instrument_updates() {
        let mut table = CmeMdpInstrumentSequenceTable::<8>::new().unwrap();
        assert_eq!(table.capacity(), 8);
        assert_eq!(
            table.observe(123, 10).unwrap(),
            CmeMdpInstrumentSequenceObservation::First {
                security_id: 123,
                rpt_seq: 10
            }
        );
        assert_eq!(
            table.observe(123, 11).unwrap(),
            CmeMdpInstrumentSequenceObservation::Applied {
                security_id: 123,
                rpt_seq: 11
            }
        );
        assert_eq!(
            table.observe(123, 11).unwrap(),
            CmeMdpInstrumentSequenceObservation::Duplicate {
                security_id: 123,
                last_sequence: 11,
                observed: 11
            }
        );
    }

    #[test]
    fn gaps_are_fail_closed_until_recovery_boundary() {
        let mut table = CmeMdpInstrumentSequenceTable::<8>::new().unwrap();
        table.observe(77, 5).unwrap();
        assert_eq!(
            table.observe(77, 8).unwrap(),
            CmeMdpInstrumentSequenceObservation::Gap {
                security_id: 77,
                expected: 6,
                observed: 8,
                missing: 2
            }
        );
        assert!(table.recovery_required(77));
        assert!(matches!(
            table.observe(77, 6).unwrap(),
            CmeMdpInstrumentSequenceObservation::AwaitingRecovery { .. }
        ));
        table.reset_after_recovery(77, 8).unwrap();
        assert!(!table.recovery_required(77));
        assert!(matches!(
            table.observe(77, 9).unwrap(),
            CmeMdpInstrumentSequenceObservation::Applied { .. }
        ));
    }

    #[test]
    fn fixed_capacity_and_remove_rehash_collisions() {
        let mut table = CmeMdpInstrumentSequenceTable::<2>::new().unwrap();
        table.observe(0, 1).unwrap();
        table.observe(2, 1).unwrap();
        assert!(matches!(
            table.observe(4, 1),
            Err(CmeMdpInstrumentSequenceError::CapacityExceeded { .. })
        ));
        assert!(table.remove(0));
        assert_eq!(table.last_sequence(2), Some(1));
        assert!(table.observe(4, 1).is_ok());
        assert!(!table.remove(999));
    }

    #[test]
    fn zero_capacity_is_rejected() {
        assert_eq!(
            CmeMdpInstrumentSequenceTable::<0>::new(),
            Err(CmeMdpInstrumentSequenceError::ZeroCapacity)
        );
    }
}
