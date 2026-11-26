//! Fixed-capacity CME MDP Market by Price state.
//!
//! This module applies already-decoded MBP level updates. It intentionally
//! does not decode SBE templates, infer instrument depth, or track `RptSeq`.
//! Those responsibilities belong to the selected CME schema/profile and the
//! [`crate::CmeMdpInstrumentSequenceTable`]. The book owns only the bounded
//! aggregate bid and offer levels for one `SecurityID`.

use std::error::Error;
use std::fmt;

/// A CME aggregate Market by Price side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpSide {
    /// Bid levels, ordered from highest price to lowest price.
    Bid,
    /// Offer levels, ordered from lowest price to highest price.
    Offer,
}

/// CME `MDUpdateAction` values used by aggregate book updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpUpdateAction {
    /// Insert a new price level and shift lower-ranked levels down.
    New,
    /// Replace quantity and order count at an existing price level.
    Change,
    /// Remove a price level and shift higher-ranked levels up.
    Delete,
    /// Replace the level at its existing position without shifting neighbors.
    Overlay,
}

impl CmeMdpMbpUpdateAction {
    /// Decodes the CME wire value for `MDUpdateAction`.
    pub const fn from_wire(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::New),
            1 => Some(Self::Change),
            2 => Some(Self::Delete),
            5 => Some(Self::Overlay),
            _ => None,
        }
    }

    /// Returns the CME wire value for this action.
    pub const fn wire_value(self) -> u8 {
        match self {
            Self::New => 0,
            Self::Change => 1,
            Self::Delete => 2,
            Self::Overlay => 5,
        }
    }
}

/// One decoded aggregate CME MBP price level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpLevel {
    /// Price represented by the level in the normalized integer scale selected
    /// by the CME instrument profile.
    pub price: i64,
    /// Aggregate quantity available at the price.
    pub quantity: u64,
    /// Number of orders represented by the aggregate quantity.
    pub order_count: u32,
}

impl CmeMdpMbpLevel {
    /// Creates one aggregate level value.
    pub const fn new(price: i64, quantity: u64, order_count: u32) -> Self {
        Self {
            price,
            quantity,
            order_count,
        }
    }
}

/// One decoded CME MBP incremental level update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpUpdate {
    /// Instrument identifier from tag 48 `SecurityID`.
    pub security_id: i32,
    /// Bid, offer, or a profile-specific aggregate side.
    pub side: CmeMdpMbpSide,
    /// The action from tag 279 `MDUpdateAction`.
    pub action: CmeMdpMbpUpdateAction,
    /// One-based level from tag 1023 `MDPriceLevel`.
    pub level: usize,
    /// The decoded level payload.
    pub value: CmeMdpMbpLevel,
}

impl CmeMdpMbpUpdate {
    /// Creates one decoded update without copying any payload.
    pub const fn new(
        security_id: i32,
        side: CmeMdpMbpSide,
        action: CmeMdpMbpUpdateAction,
        level: usize,
        value: CmeMdpMbpLevel,
    ) -> Self {
        Self {
            security_id,
            side,
            action,
            level,
            value,
        }
    }
}

/// Outcome of applying one valid CME MBP update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpApply {
    /// A level was inserted and lower levels were shifted.
    Inserted {
        /// One-based level changed.
        level: usize,
        /// A level evicted beyond the configured depth, if any.
        evicted: Option<CmeMdpMbpLevel>,
    },
    /// An existing level's aggregate values were changed.
    Changed {
        /// One-based level changed.
        level: usize,
    },
    /// A level was removed and higher levels were shifted.
    Deleted {
        /// One-based level removed.
        level: usize,
        /// The level that was removed.
        removed: CmeMdpMbpLevel,
    },
    /// An existing level was replaced in place without shifting.
    Overlaid {
        /// One-based level replaced.
        level: usize,
        /// The level before replacement.
        previous: CmeMdpMbpLevel,
    },
}

/// Configuration or state error from [`CmeMdpMbpBook`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMbpBookError {
    /// The compile-time storage capacity is zero.
    ZeroCapacity,
    /// The instrument's advertised depth is zero or exceeds storage.
    InvalidDepth {
        /// Advertised depth.
        depth: usize,
        /// Compile-time storage capacity.
        capacity: usize,
    },
    /// An update belongs to another instrument.
    SecurityMismatch {
        /// Book instrument identifier.
        expected: i32,
        /// Update instrument identifier.
        received: i32,
    },
    /// An update refers to a level outside the instrument's configured depth.
    InvalidLevel {
        /// One-based level supplied by the update.
        level: usize,
        /// Configured instrument depth.
        depth: usize,
    },
    /// An action requiring an existing level found no level.
    MissingLevel {
        /// One-based level requested.
        level: usize,
        /// Action that required the level.
        action: CmeMdpMbpUpdateAction,
    },
    /// A new level would create a hole before its one-based position.
    NonContiguousLevel {
        /// One-based level that cannot be inserted yet.
        level: usize,
    },
    /// A change or delete payload did not identify the existing price.
    PriceMismatch {
        /// One-based level requested.
        level: usize,
        /// Existing price at the level.
        expected: i64,
        /// Price supplied by the update.
        received: i64,
    },
    /// Two levels on one side would have the same price.
    DuplicatePrice {
        /// Side containing the duplicate.
        side: CmeMdpMbpSide,
        /// Duplicate price.
        price: i64,
    },
    /// An update would violate bid descending or offer ascending price order.
    PriceOrderViolation {
        /// Side whose ordering would be invalid.
        side: CmeMdpMbpSide,
        /// One-based level being changed.
        level: usize,
        /// Price supplied by the update.
        price: i64,
        /// Neighbor at the better-price side, if present.
        better: Option<i64>,
        /// Neighbor at the worse-price side, if present.
        worse: Option<i64>,
    },
    /// A snapshot is larger than the configured instrument depth.
    SnapshotTooDeep {
        /// Number of supplied levels.
        levels: usize,
        /// Configured depth.
        depth: usize,
    },
    /// Snapshot levels were not sorted in the CME side-specific order.
    SnapshotNotSorted {
        /// Side with the invalid ordering.
        side: CmeMdpMbpSide,
        /// Zero-based position of the later level.
        index: usize,
    },
}

impl fmt::Display for CmeMdpMbpBookError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("CME MBP book capacity must be positive"),
            Self::InvalidDepth { depth, capacity } => write!(
                formatter,
                "CME MBP depth {depth} is invalid for capacity {capacity}"
            ),
            Self::SecurityMismatch { expected, received } => write!(
                formatter,
                "CME MBP security mismatch: expected {expected}, received {received}"
            ),
            Self::InvalidLevel { level, depth } => {
                write!(formatter, "CME MBP level {level} is outside depth {depth}")
            }
            Self::MissingLevel { level, action } => {
                write!(formatter, "CME MBP {action:?} requires level {level}")
            }
            Self::NonContiguousLevel { level } => {
                write!(formatter, "CME MBP cannot insert non-contiguous level {level}")
            }
            Self::PriceMismatch {
                level,
                expected,
                received,
            } => write!(
                formatter,
                "CME MBP level {level} price mismatch: expected {expected}, received {received}"
            ),
            Self::DuplicatePrice { side, price } => {
                write!(formatter, "CME MBP duplicate {side:?} price {price}")
            }
            Self::PriceOrderViolation {
                side,
                level,
                price,
                better,
                worse,
            } => write!(
                formatter,
                "CME MBP {side:?} level {level} price {price} violates ordering: better={better:?}, worse={worse:?}"
            ),
            Self::SnapshotTooDeep { levels, depth } => {
                write!(
                    formatter,
                    "CME MBP snapshot has {levels} levels but depth is {depth}"
                )
            }
            Self::SnapshotNotSorted { side, index } => write!(
                formatter,
                "CME MBP {side:?} snapshot is not sorted at zero-based index {index}"
            ),
        }
    }
}

impl Error for CmeMdpMbpBookError {}

/// Fixed-capacity aggregate MBP book for one CME instrument.
///
/// The compile-time capacity bounds memory, while `depth` records tag 264
/// `MarketDepth` for this particular instrument. The book stores bid levels in
/// descending price order and offer levels in ascending price order. Updates
/// are applied atomically: all validation happens before any level moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMbpBook<const CAPACITY: usize> {
    security_id: i32,
    depth: usize,
    bids: [Option<CmeMdpMbpLevel>; CAPACITY],
    offers: [Option<CmeMdpMbpLevel>; CAPACITY],
}

impl<const CAPACITY: usize> CmeMdpMbpBook<CAPACITY> {
    /// Creates an empty book for one instrument.
    pub const fn new(security_id: i32, depth: usize) -> Result<Self, CmeMdpMbpBookError> {
        if CAPACITY == 0 {
            return Err(CmeMdpMbpBookError::ZeroCapacity);
        }
        if depth == 0 || depth > CAPACITY {
            return Err(CmeMdpMbpBookError::InvalidDepth {
                depth,
                capacity: CAPACITY,
            });
        }
        Ok(Self {
            security_id,
            depth,
            bids: [None; CAPACITY],
            offers: [None; CAPACITY],
        })
    }

    /// Returns the instrument's CME `SecurityID`.
    pub const fn security_id(&self) -> i32 {
        self.security_id
    }

    /// Returns the instrument's configured `MarketDepth`.
    pub const fn depth(&self) -> usize {
        self.depth
    }

    /// Returns all configured bid storage, including empty levels after the
    /// current book length.
    pub fn bids(&self) -> &[Option<CmeMdpMbpLevel>] {
        &self.bids
    }

    /// Returns all configured offer storage, including empty levels after the
    /// current book length.
    pub fn offers(&self) -> &[Option<CmeMdpMbpLevel>] {
        &self.offers
    }

    /// Returns one one-based bid level, if populated.
    pub fn bid(&self, level: usize) -> Result<Option<CmeMdpMbpLevel>, CmeMdpMbpBookError> {
        self.level(&self.bids, level)
    }

    /// Returns one one-based offer level, if populated.
    pub fn offer(&self, level: usize) -> Result<Option<CmeMdpMbpLevel>, CmeMdpMbpBookError> {
        self.level(&self.offers, level)
    }

    /// Returns the best bid, if present.
    pub const fn best_bid(&self) -> Option<CmeMdpMbpLevel> {
        self.bids[0]
    }

    /// Returns the best offer, if present.
    pub const fn best_offer(&self) -> Option<CmeMdpMbpLevel> {
        self.offers[0]
    }

    /// Returns whether both sides contain no levels.
    pub fn is_empty(&self) -> bool {
        self.bids[0].is_none() && self.offers[0].is_none()
    }

    /// Applies one already-decoded CME MBP update without allocating.
    pub fn apply(&mut self, update: CmeMdpMbpUpdate) -> Result<CmeMdpMbpApply, CmeMdpMbpBookError> {
        self.validate_update(update)?;
        let levels = match update.side {
            CmeMdpMbpSide::Bid => &mut self.bids,
            CmeMdpMbpSide::Offer => &mut self.offers,
        };
        let index = update.level - 1;
        match update.action {
            CmeMdpMbpUpdateAction::New => {
                let evicted = levels[self.depth - 1];
                let mut position = self.depth - 1;
                while position > index {
                    levels[position] = levels[position - 1];
                    position -= 1;
                }
                levels[index] = Some(update.value);
                Ok(CmeMdpMbpApply::Inserted {
                    level: update.level,
                    evicted,
                })
            }
            CmeMdpMbpUpdateAction::Change => {
                levels[index] = Some(update.value);
                Ok(CmeMdpMbpApply::Changed {
                    level: update.level,
                })
            }
            CmeMdpMbpUpdateAction::Delete => {
                let removed = levels[index].expect("validated populated MBP level");
                let mut position = index;
                while position + 1 < self.depth {
                    levels[position] = levels[position + 1];
                    position += 1;
                }
                levels[self.depth - 1] = None;
                Ok(CmeMdpMbpApply::Deleted {
                    level: update.level,
                    removed,
                })
            }
            CmeMdpMbpUpdateAction::Overlay => {
                let previous = levels[index].expect("validated populated MBP level");
                levels[index] = Some(update.value);
                Ok(CmeMdpMbpApply::Overlaid {
                    level: update.level,
                    previous,
                })
            }
        }
    }

    /// Installs complete bid and offer snapshots atomically.
    ///
    /// Snapshot slice order is significant: bids must be best-to-worst and
    /// offers must be worst-to-best according to CME's MBP ordering.
    pub fn install_snapshot(
        &mut self,
        bids: &[CmeMdpMbpLevel],
        offers: &[CmeMdpMbpLevel],
    ) -> Result<(), CmeMdpMbpBookError> {
        self.validate_snapshot(CmeMdpMbpSide::Bid, bids)?;
        self.validate_snapshot(CmeMdpMbpSide::Offer, offers)?;
        self.bids = [None; CAPACITY];
        self.offers = [None; CAPACITY];
        for (slot, value) in self.bids.iter_mut().zip(bids.iter().copied()) {
            *slot = Some(value);
        }
        for (slot, value) in self.offers.iter_mut().zip(offers.iter().copied()) {
            *slot = Some(value);
        }
        Ok(())
    }

    /// Clears all levels while retaining the instrument and depth.
    pub const fn reset(&mut self) {
        self.bids = [None; CAPACITY];
        self.offers = [None; CAPACITY];
    }

    fn level(
        &self,
        levels: &[Option<CmeMdpMbpLevel>],
        level: usize,
    ) -> Result<Option<CmeMdpMbpLevel>, CmeMdpMbpBookError> {
        if level == 0 || level > self.depth {
            return Err(CmeMdpMbpBookError::InvalidLevel {
                level,
                depth: self.depth,
            });
        }
        Ok(levels[level - 1])
    }

    fn validate_update(&self, update: CmeMdpMbpUpdate) -> Result<(), CmeMdpMbpBookError> {
        if update.security_id != self.security_id {
            return Err(CmeMdpMbpBookError::SecurityMismatch {
                expected: self.security_id,
                received: update.security_id,
            });
        }
        if update.level == 0 || update.level > self.depth {
            return Err(CmeMdpMbpBookError::InvalidLevel {
                level: update.level,
                depth: self.depth,
            });
        }
        let levels = match update.side {
            CmeMdpMbpSide::Bid => &self.bids,
            CmeMdpMbpSide::Offer => &self.offers,
        };
        let index = update.level - 1;
        match update.action {
            CmeMdpMbpUpdateAction::New => {
                if update.level > 1 && levels[index - 1].is_none() {
                    return Err(CmeMdpMbpBookError::NonContiguousLevel {
                        level: update.level,
                    });
                }
                if levels
                    .iter()
                    .take(self.depth)
                    .flatten()
                    .any(|level| level.price == update.value.price)
                {
                    return Err(CmeMdpMbpBookError::DuplicatePrice {
                        side: update.side,
                        price: update.value.price,
                    });
                }
                self.validate_price_order(update.side, levels, index, update.value.price)?;
            }
            CmeMdpMbpUpdateAction::Change | CmeMdpMbpUpdateAction::Delete => {
                let existing = levels[index].ok_or(CmeMdpMbpBookError::MissingLevel {
                    level: update.level,
                    action: update.action,
                })?;
                if existing.price != update.value.price {
                    return Err(CmeMdpMbpBookError::PriceMismatch {
                        level: update.level,
                        expected: existing.price,
                        received: update.value.price,
                    });
                }
            }
            CmeMdpMbpUpdateAction::Overlay => {
                if levels[index].is_none() {
                    return Err(CmeMdpMbpBookError::MissingLevel {
                        level: update.level,
                        action: update.action,
                    });
                }
                if levels
                    .iter()
                    .take(self.depth)
                    .enumerate()
                    .any(|(position, level)| {
                        position != index
                            && level.is_some_and(|level| level.price == update.value.price)
                    })
                {
                    return Err(CmeMdpMbpBookError::DuplicatePrice {
                        side: update.side,
                        price: update.value.price,
                    });
                }
                self.validate_price_order(update.side, levels, index, update.value.price)?;
            }
        }
        Ok(())
    }

    fn validate_price_order(
        &self,
        side: CmeMdpMbpSide,
        levels: &[Option<CmeMdpMbpLevel>],
        index: usize,
        price: i64,
    ) -> Result<(), CmeMdpMbpBookError> {
        let better = index
            .checked_sub(1)
            .and_then(|position| levels[position].map(|level| level.price));
        let worse = levels
            .get(index + 1)
            .and_then(|level| *level)
            .map(|level| level.price);
        let ordered = match side {
            CmeMdpMbpSide::Bid => match (better, worse) {
                (Some(better), Some(worse)) => price < better && price > worse,
                (Some(better), None) => price < better,
                (None, Some(worse)) => price > worse,
                (None, None) => true,
            },
            CmeMdpMbpSide::Offer => match (better, worse) {
                (Some(better), Some(worse)) => price > better && price < worse,
                (Some(better), None) => price > better,
                (None, Some(worse)) => price < worse,
                (None, None) => true,
            },
        };
        if ordered {
            Ok(())
        } else {
            Err(CmeMdpMbpBookError::PriceOrderViolation {
                side,
                level: index + 1,
                price,
                better,
                worse,
            })
        }
    }

    fn validate_snapshot(
        &self,
        side: CmeMdpMbpSide,
        levels: &[CmeMdpMbpLevel],
    ) -> Result<(), CmeMdpMbpBookError> {
        if levels.len() > self.depth {
            return Err(CmeMdpMbpBookError::SnapshotTooDeep {
                levels: levels.len(),
                depth: self.depth,
            });
        }
        for (index, pair) in levels.windows(2).enumerate() {
            let ordered = match side {
                CmeMdpMbpSide::Bid => pair[0].price > pair[1].price,
                CmeMdpMbpSide::Offer => pair[0].price < pair[1].price,
            };
            if !ordered {
                return Err(CmeMdpMbpBookError::SnapshotNotSorted { side, index });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(price: i64) -> CmeMdpMbpLevel {
        CmeMdpMbpLevel::new(price, price.unsigned_abs(), 1)
    }

    fn update(
        side: CmeMdpMbpSide,
        action: CmeMdpMbpUpdateAction,
        level_number: usize,
        value: CmeMdpMbpLevel,
    ) -> CmeMdpMbpUpdate {
        CmeMdpMbpUpdate::new(7, side, action, level_number, value)
    }

    #[test]
    fn wire_actions_match_cme_values() {
        assert_eq!(
            CmeMdpMbpUpdateAction::from_wire(0),
            Some(CmeMdpMbpUpdateAction::New)
        );
        assert_eq!(
            CmeMdpMbpUpdateAction::from_wire(1),
            Some(CmeMdpMbpUpdateAction::Change)
        );
        assert_eq!(
            CmeMdpMbpUpdateAction::from_wire(2),
            Some(CmeMdpMbpUpdateAction::Delete)
        );
        assert_eq!(
            CmeMdpMbpUpdateAction::from_wire(5),
            Some(CmeMdpMbpUpdateAction::Overlay)
        );
        assert_eq!(CmeMdpMbpUpdateAction::from_wire(3), None);
    }

    #[test]
    fn new_and_delete_shift_levels_in_side_order() {
        let mut book = CmeMdpMbpBook::<4>::new(7, 3).unwrap();
        book.install_snapshot(&[level(100), level(99)], &[level(101), level(102)])
            .unwrap();
        assert_eq!(
            book.apply(update(
                CmeMdpMbpSide::Bid,
                CmeMdpMbpUpdateAction::New,
                1,
                level(100),
            )),
            Err(CmeMdpMbpBookError::DuplicatePrice {
                side: CmeMdpMbpSide::Bid,
                price: 100,
            })
        );
        let inserted = book
            .apply(update(
                CmeMdpMbpSide::Bid,
                CmeMdpMbpUpdateAction::New,
                1,
                level(1001),
            ))
            .unwrap();
        assert_eq!(
            inserted,
            CmeMdpMbpApply::Inserted {
                level: 1,
                evicted: None
            }
        );
        assert_eq!(book.bid(1).unwrap(), Some(level(1001)));
        assert_eq!(book.bid(2).unwrap(), Some(level(100)));
        book.apply(update(
            CmeMdpMbpSide::Offer,
            CmeMdpMbpUpdateAction::Delete,
            1,
            level(101),
        ))
        .unwrap();
        assert_eq!(book.offer(1).unwrap(), Some(level(102)));
    }

    #[test]
    fn changes_and_overlays_validate_without_partial_mutation() {
        let mut book = CmeMdpMbpBook::<4>::new(7, 2).unwrap();
        book.install_snapshot(&[level(100)], &[level(101)]).unwrap();
        let before = book;
        assert_eq!(
            book.apply(update(
                CmeMdpMbpSide::Bid,
                CmeMdpMbpUpdateAction::Change,
                1,
                level(99),
            )),
            Err(CmeMdpMbpBookError::PriceMismatch {
                level: 1,
                expected: 100,
                received: 99
            })
        );
        assert_eq!(book, before);
        assert_eq!(
            book.apply(update(
                CmeMdpMbpSide::Bid,
                CmeMdpMbpUpdateAction::Overlay,
                1,
                CmeMdpMbpLevel::new(98, 3, 2),
            ))
            .unwrap(),
            CmeMdpMbpApply::Overlaid {
                level: 1,
                previous: level(100)
            }
        );
        assert_eq!(book.bid(1).unwrap(), Some(CmeMdpMbpLevel::new(98, 3, 2)));
    }

    #[test]
    fn snapshot_validation_is_atomic_and_ordered() {
        let mut book = CmeMdpMbpBook::<4>::new(7, 3).unwrap();
        book.install_snapshot(&[level(100)], &[level(101)]).unwrap();
        let before = book;
        assert_eq!(
            book.install_snapshot(&[level(99), level(100)], &[]),
            Err(CmeMdpMbpBookError::SnapshotNotSorted {
                side: CmeMdpMbpSide::Bid,
                index: 0
            })
        );
        assert_eq!(book, before);
        book.install_snapshot(&[level(102), level(100)], &[level(103), level(104)])
            .unwrap();
        assert_eq!(book.best_bid(), Some(level(102)));
        assert_eq!(book.best_offer(), Some(level(103)));
    }

    #[test]
    fn invalid_configuration_and_identity_are_explicit() {
        assert_eq!(
            CmeMdpMbpBook::<0>::new(7, 1),
            Err(CmeMdpMbpBookError::ZeroCapacity)
        );
        assert_eq!(
            CmeMdpMbpBook::<2>::new(7, 3),
            Err(CmeMdpMbpBookError::InvalidDepth {
                depth: 3,
                capacity: 2
            })
        );
        let mut book = CmeMdpMbpBook::<2>::new(7, 1).unwrap();
        assert_eq!(
            book.apply(CmeMdpMbpUpdate::new(
                8,
                CmeMdpMbpSide::Bid,
                CmeMdpMbpUpdateAction::New,
                1,
                level(100),
            )),
            Err(CmeMdpMbpBookError::SecurityMismatch {
                expected: 7,
                received: 8
            })
        );
    }
}
