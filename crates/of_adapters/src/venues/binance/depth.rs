//! Checked Spot depth decoding and price-keyed candidate books.
//!
//! Key declarations and helpers are `BinanceDepthError`, `Envelope`, `Snapshot`, `Delta`,
//! `snapshot`, plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/binance` beside `reconciled`, `snapshot_service`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::{borrow::Cow, error::Error, fmt};

use of_core::Side;
use serde::Deserialize;
use serde_json::value::RawValue;

use super::{parse_scaled_decimal, PRICE_DECIMAL_PLACES, SIZE_DECIMAL_PLACES};

/// Rejection from the opt-in Binance Spot depth reconciler.
///
/// Accepted book contents, sequence and queued events are preserved on error.
/// Rejected stream input additionally invalidates readiness until a fresh
/// snapshot; a rejected snapshot leaves existing readiness unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinanceDepthError {
    /// Limits must be positive and price-level capacity at most 65,536 per side.
    InvalidLimits,
    /// Configuration requires a disconnected adapter with no subscriptions or events.
    AlreadyActive,
    /// The opt-in reconciler has not been configured.
    NotConfigured,
    /// The symbol is not an active Binance subscription or has unsupported identity/depth.
    InvalidSubscription,
    /// Input exceeds the configured byte budget.
    PayloadCapacity,
    /// Input is malformed JSON or lacks required typed fields.
    InvalidPayload,
    /// A price/quantity cannot be represented exactly at the configured scales.
    InvalidLevel,
    /// One side contains the same price more than once in a single payload.
    DuplicatePrice,
    /// A complete candidate side exceeds the configured retained-price capacity.
    LevelCapacity,
    /// The final candidate has a best bid at or above its best ask.
    CrossedBook,
    /// A snapshot is required before applying further increments.
    SnapshotRequired,
    /// The first update ID exceeds the final update ID.
    InvalidRange,
    /// The update does not cover the next required identifier.
    SequenceGap,
    /// A replacement snapshot precedes the last accepted book sequence.
    StaleSnapshot,
    /// The entire projected batch does not fit the bounded pending-event queue.
    EventCapacity,
    /// The millisecond event timestamp overflows nanoseconds.
    TimestampOverflow,
    /// Snapshot recovery replay exceeds 8192 messages or 64 MiB of aggregate JSON.
    ReplayCapacity,
    /// A service-supplied recovery deadline elapsed before atomic publication.
    RecoveryDeadline,
}

impl fmt::Display for BinanceDepthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Self::InvalidLimits => "invalid depth limits",
            Self::AlreadyActive => "configure depth reconciliation before starting",
            Self::NotConfigured => "depth reconciliation is not configured",
            Self::InvalidSubscription => "invalid or missing Binance depth subscription",
            Self::PayloadCapacity => "depth payload byte budget exceeded",
            Self::InvalidPayload => "invalid depth JSON fields",
            Self::InvalidLevel => "depth price or quantity is invalid or loses precision",
            Self::DuplicatePrice => "depth payload repeats a price on one side",
            Self::LevelCapacity => "depth price-level budget exceeded",
            Self::CrossedBook => "depth candidate is crossed or locked",
            Self::SnapshotRequired => "depth snapshot required",
            Self::InvalidRange => "depth update range is reversed",
            Self::SequenceGap => "depth update skips the required sequence",
            Self::StaleSnapshot => "depth snapshot precedes accepted state",
            Self::EventCapacity => "depth batch exceeds the pending-event budget",
            Self::TimestampOverflow => "depth timestamp overflows nanoseconds",
            Self::ReplayCapacity => "depth recovery replay count or byte budget exceeded",
            Self::RecoveryDeadline => "depth recovery deadline elapsed",
        };
        write!(f, "Binance Spot {reason}")
    }
}

impl Error for BinanceDepthError {}

#[derive(Deserialize)]
struct Envelope<'a> {
    #[serde(borrow)]
    e: Option<Cow<'a, str>>,
    #[serde(borrow)]
    data: Option<&'a RawValue>,
}

#[derive(Deserialize)]
pub(super) struct Snapshot {
    #[serde(rename = "lastUpdateId")]
    pub sequence: u64,
    pub bids: Vec<[String; 2]>,
    pub asks: Vec<[String; 2]>,
}

#[derive(Deserialize)]
pub(super) struct Delta {
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "E")]
    pub timestamp_ms: u64,
    #[serde(rename = "U")]
    pub first: u64,
    #[serde(rename = "u")]
    pub last: u64,
    pub b: Vec<[String; 2]>,
    pub a: Vec<[String; 2]>,
}

pub(super) fn snapshot(raw: &str, limit: usize) -> Result<Snapshot, BinanceDepthError> {
    check_bytes(raw, limit)?;
    serde_json::from_str(raw).map_err(|_| BinanceDepthError::InvalidPayload)
}

pub(super) fn delta(raw: &str, limit: usize) -> Result<Option<Delta>, BinanceDepthError> {
    check_bytes(raw, limit)?;
    let envelope: Envelope<'_> =
        serde_json::from_str(raw).map_err(|_| BinanceDepthError::InvalidPayload)?;
    let payload = if let Some(data) = envelope.data {
        if envelope.e.is_some() {
            return Err(BinanceDepthError::InvalidPayload);
        }
        data.get()
    } else {
        raw
    };
    let event: Envelope<'_> =
        serde_json::from_str(payload).map_err(|_| BinanceDepthError::InvalidPayload)?;
    if event.data.is_some() {
        return Err(BinanceDepthError::InvalidPayload);
    }
    if event.e.as_deref() != Some("depthUpdate") {
        return Ok(None);
    }
    serde_json::from_str(payload)
        .map(Some)
        .map_err(|_| BinanceDepthError::InvalidPayload)
}

fn check_bytes(raw: &str, limit: usize) -> Result<(), BinanceDepthError> {
    if raw.len() > limit {
        Err(BinanceDepthError::PayloadCapacity)
    } else {
        Ok(())
    }
}

pub(super) type Level = (i64, i64);

/// Accepted and candidate books share this representation. Candidate cloning
/// is bounded by retained-price limits; no accepted book changes before commit.
#[derive(Debug, Clone)]
pub(super) struct DepthBook {
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
    pub sequence: u64,
    pub timestamp_ns: u64,
    pub receive_ns: u64,
    pub needs_snapshot: bool,
    pub synchronized: bool,
    pub published_depth: usize,
}

impl DepthBook {
    pub fn from_snapshot(
        snapshot: Snapshot,
        capacity: usize,
        receive_ns: u64,
    ) -> Result<Self, BinanceDepthError> {
        let book = Self {
            bids: levels(snapshot.bids, capacity, false)?,
            asks: levels(snapshot.asks, capacity, false)?,
            sequence: snapshot.sequence,
            timestamp_ns: 0, // REST depth has no exchange timestamp.
            receive_ns,
            needs_snapshot: false,
            synchronized: false,
            published_depth: 0,
        };
        book.validate_spread()?;
        Ok(book)
    }

    pub fn updated(
        &self,
        delta: Delta,
        capacity: usize,
        receive_ns: u64,
    ) -> Result<Option<Self>, BinanceDepthError> {
        if self.needs_snapshot {
            return Err(BinanceDepthError::SnapshotRequired);
        }
        if delta.first > delta.last {
            return Err(BinanceDepthError::InvalidRange);
        }
        // Validate the whole payload even when its range is already covered.
        let bids = levels(delta.b, capacity.saturating_mul(2), true)?;
        let asks = levels(delta.a, capacity.saturating_mul(2), true)?;
        let timestamp_ns = delta
            .timestamp_ms
            .checked_mul(1_000_000)
            .ok_or(BinanceDepthError::TimestampOverflow)?;
        if delta.last <= self.sequence {
            return Ok(None);
        }
        if self
            .sequence
            .checked_add(1)
            .is_none_or(|next| delta.first > next)
        {
            return Err(BinanceDepthError::SequenceGap);
        }
        let mut candidate = self.clone();
        update_side(&mut candidate.bids, &bids, capacity)?;
        update_side(&mut candidate.asks, &asks, capacity)?;
        candidate.validate_spread()?;
        candidate.sequence = delta.last;
        candidate.timestamp_ns = timestamp_ns;
        candidate.receive_ns = receive_ns;
        candidate.synchronized = true;
        Ok(Some(candidate))
    }

    pub fn at(&self, side: Side, index: usize) -> Option<Level> {
        match side {
            Side::Bid => self.bids.len().checked_sub(index + 1).map(|i| self.bids[i]),
            Side::Ask => self.asks.get(index).copied(),
        }
    }

    fn validate_spread(&self) -> Result<(), BinanceDepthError> {
        if self
            .bids
            .last()
            .zip(self.asks.first())
            .is_some_and(|(bid, ask)| bid.0 >= ask.0)
        {
            Err(BinanceDepthError::CrossedBook)
        } else {
            Ok(())
        }
    }
}

fn levels(
    raw: Vec<[String; 2]>,
    capacity: usize,
    allow_zero: bool,
) -> Result<Vec<Level>, BinanceDepthError> {
    if raw.len() > capacity {
        return Err(BinanceDepthError::LevelCapacity);
    }
    let mut parsed = Vec::with_capacity(raw.len());
    for [price, size] in raw {
        let price = parse_scaled_decimal(&price, PRICE_DECIMAL_PLACES)
            .ok_or(BinanceDepthError::InvalidLevel)?;
        let size = parse_scaled_decimal(&size, SIZE_DECIMAL_PLACES)
            .ok_or(BinanceDepthError::InvalidLevel)?;
        if price <= 0 || size < 0 || (!allow_zero && size == 0) {
            return Err(BinanceDepthError::InvalidLevel);
        }
        parsed.push((price, size));
    }
    parsed.sort_unstable_by_key(|level| level.0);
    if parsed.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err(BinanceDepthError::DuplicatePrice);
    }
    Ok(parsed)
}

fn update_side(
    side: &mut Vec<Level>,
    updates: &[Level],
    capacity: usize,
) -> Result<(), BinanceDepthError> {
    // Delete first so a full book can replace a removed price in either wire order.
    for &(price, size) in updates.iter().filter(|level| level.1 == 0) {
        if let Ok(index) = side.binary_search_by_key(&price, |level| level.0) {
            side.remove(index);
        }
        debug_assert_eq!(size, 0);
    }
    for &(price, size) in updates.iter().filter(|level| level.1 != 0) {
        match side.binary_search_by_key(&price, |level| level.0) {
            Ok(index) => side[index].1 = size,
            Err(index) => {
                if side.len() == capacity {
                    return Err(BinanceDepthError::LevelCapacity);
                }
                side.insert(index, (price, size));
            }
        }
    }
    Ok(())
}
