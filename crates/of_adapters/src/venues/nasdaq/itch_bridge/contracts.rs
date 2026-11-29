//! Canonical identity, scaling, and explicit trade-classification contracts.
//!
//! Key declarations and helpers are `DAY_NS`, `ItchNormalizationError`, `ItchSymbolMapping`,
//! `ItchUnmappedPolicy`, `ItchSnapshotTradePolicy`, plus related private support code. The file is
//! grouped under `crates/of_adapters/src/venues/nasdaq/itch_bridge` beside `publication`,
//! `readiness`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use crate::{FixedPointScale, ItchOrderSide};
use of_core::{Side, SymbolId};
use std::{collections::HashSet, fmt, num::NonZeroU32};

pub(super) const DAY_NS: u64 = 86_400_000_000_000;

/// A canonical conversion or admission failure, without raw traffic or credentials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchNormalizationError {
    /// An identity, capacity, scale, subscription, or session-day setting is invalid.
    Configuration,
    /// A message/order locate has no configured canonical identity.
    UnknownLocate(u16),
    /// The wire stock disagrees with its configured day-scoped identity.
    SymbolMismatch(u16),
    /// A timestamp is outside its configured day or regressed at host admission.
    Timestamp,
    /// Checked canonical price/quantity arithmetic overflowed.
    Overflow,
    /// A requested smaller decimal scale cannot represent the wire price exactly.
    InexactScale,
    /// A decoded trade has invalid size, indicator, or required order evidence.
    InvalidTrade,
    /// A fixed staging/output/provenance budget cannot hold the complete batch.
    Capacity,
    /// Broken trades require analytics retraction, which RawEvent cannot represent.
    UnsupportedCorrection,
    /// A fresh snapshot covers missing trade history forbidden by policy.
    TradeHistoryGap,
}
impl fmt::Display for ItchNormalizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Nasdaq normalization: {self:?}")
    }
}
impl std::error::Error for ItchNormalizationError {}

/// One explicit session-day stock-locate to core SymbolId and scale mapping.
#[derive(Debug, Clone)]
pub struct ItchSymbolMapping {
    pub(super) locate: u16,
    pub(super) stock: [u8; 8],
    pub(super) symbol: SymbolId,
    pub(super) price: FixedPointScale,
    pub(super) quantity: FixedPointScale,
}
impl ItchSymbolMapping {
    /// Validates a nonzero locate, right-padded ASCII stock, and bounded core ID.
    ///
    /// Prices originate at four wire decimal places; shares originate at zero.
    /// Decimal scales specify the integer units emitted to the core. Conversion
    /// is checked and never rounds or saturates.
    ///
    /// # Errors
    /// Rejects empty/oversized core IDs, invalid stock padding, or locate zero.
    pub fn new(
        locate: u16,
        stock: [u8; 8],
        symbol: SymbolId,
        price: FixedPointScale,
        quantity: FixedPointScale,
    ) -> Result<Self, ItchNormalizationError> {
        let end = stock.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
        if locate == 0
            || end == 0
            || !stock[..end].iter().all(u8::is_ascii_graphic)
            || symbol.venue.is_empty()
            || symbol.symbol.is_empty()
            || symbol.venue.len() > 256
            || symbol.symbol.len() > 256
        {
            return Err(ItchNormalizationError::Configuration);
        }
        Ok(Self {
            locate,
            stock,
            symbol,
            price,
            quantity,
        })
    }
    /// Returns the configured canonical identity.
    pub fn symbol(&self) -> &SymbolId {
        &self.symbol
    }
    /// Returns the day-scoped wire locate.
    pub fn stock_locate(&self) -> u16 {
        self.locate
    }
}

/// Treatment of wire instruments outside the explicit canonical mapping set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchUnmappedPolicy {
    /// Fail closed instead of publishing an unresolved instrument/channel batch.
    Reject,
    /// Explicitly ignore unmapped instruments; configured stock conflicts still fail.
    Ignore,
}
/// Treatment of historical trades covered by a fresh book-only snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchSnapshotTradePolicy {
    /// Fail closed when a later snapshot skips previously unrepresented trades.
    RejectGap,
    /// Recover quotes and report the missing trade-history interval explicitly.
    AllowBookRecovery,
}

/// Immutable canonical mappings, epoch anchor, and bounded event policy.
#[derive(Debug, Clone)]
pub struct ItchNormalizationConfig {
    pub(super) mappings: Vec<ItchSymbolMapping>,
    pub(super) day_start: u64,
    pub(super) depth: u16,
    pub(super) events: usize,
    pub(super) unmapped: ItchUnmappedPolicy,
    pub(super) snapshots: ItchSnapshotTradePolicy,
}
impl ItchNormalizationConfig {
    /// Validates unique identities and an explicit source-midnight UTC epoch anchor.
    ///
    /// The host resolves the source session date/timezone into this epoch value;
    /// it need not be aligned to UTC midnight. No date/timezone is inferred from
    /// the ITCH offset. Unknown locates and later book-only trade-history gaps fail closed by
    /// default. Limits are 65,535 mapped instruments, 4,096 depth ranks per side,
    /// and 1,048,576 events/observations per accepted batch. Active subscriptions
    /// must request positive depth at or below the configured rank limit.
    ///
    /// # Errors
    /// Rejects empty/duplicate mappings, invalid limits,
    /// an unrepresentable day end, or index-allocation failure.
    pub fn new(
        mut mappings: Vec<ItchSymbolMapping>,
        day_start: u64,
        depth: u16,
        events: usize,
    ) -> Result<Self, ItchNormalizationError> {
        if mappings.is_empty()
            || mappings.len() > 65_535
            || depth == 0
            || depth > 4096
            || events == 0
            || events > 1_048_576
            || day_start.checked_add(DAY_NS - 1).is_none()
        {
            return Err(ItchNormalizationError::Configuration);
        }
        mappings.sort_unstable_by_key(|m| m.locate);
        let mut symbols = HashSet::new();
        symbols
            .try_reserve(mappings.len())
            .map_err(|_| ItchNormalizationError::Capacity)?;
        let mut stocks = HashSet::new();
        stocks
            .try_reserve(mappings.len())
            .map_err(|_| ItchNormalizationError::Capacity)?;
        for (i, mapping) in mappings.iter().enumerate() {
            if (i > 0 && mappings[i - 1].locate == mapping.locate)
                || !symbols.insert((&mapping.symbol.venue, &mapping.symbol.symbol))
                || !stocks.insert(mapping.stock)
            {
                return Err(ItchNormalizationError::Configuration);
            }
        }
        Ok(Self {
            mappings,
            day_start,
            depth,
            events,
            unmapped: ItchUnmappedPolicy::Reject,
            snapshots: ItchSnapshotTradePolicy::RejectGap,
        })
    }
    /// Selects explicit handling of unmapped instruments.
    pub fn set_unmapped_policy(&mut self, policy: ItchUnmappedPolicy) {
        self.unmapped = policy;
    }
    /// Selects explicit handling of later snapshot-covered trade-history gaps.
    pub fn set_snapshot_trade_policy(&mut self, policy: ItchSnapshotTradePolicy) {
        self.snapshots = policy;
    }
}

/// Supported trade message family; its presence alone supplies no aggressor side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchTradeKind {
    /// Displayed-order execution (`E`), priced from the accepted resting order.
    Execution,
    /// Execution with explicit price/printable indicator (`C`).
    ExecutionWithPrice,
    /// Non-cross trade (`P`), whose buy/sell indicator is preserved as evidence.
    NonCross,
    /// Cross trade (`Q`), with no invented side indicator.
    Cross,
}
/// An application-supplied core side and nonzero classifier provenance ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchAggressorClassification {
    side: Side,
    source: NonZeroU32,
}
impl ItchAggressorClassification {
    /// Records the application classifier's decision without deriving it from ITCH.
    pub const fn new(side: Side, source: NonZeroU32) -> Self {
        Self { side, source }
    }
    /// Returns the supplied core Side, unchanged.
    pub const fn side(self) -> Side {
        self.side
    }
    /// Returns the application's nonzero classification-evidence identifier.
    pub const fn source(self) -> NonZeroU32 {
        self.source
    }
}

/// Read-only, normalized evidence passed to an explicit application classifier.
#[derive(Debug)]
#[non_exhaustive]
pub struct ItchTradeEvidence<'a> {
    /// Configured core identity, validated against available stock bytes.
    pub symbol: &'a SymbolId,
    /// Wire message family.
    pub kind: ItchTradeKind,
    /// Day-scoped stock locate.
    pub stock_locate: u16,
    /// Match identity supplied by the feed.
    pub match_number: u64,
    /// Source order reference for E/C/P; zero P references are retained verbatim.
    pub order_reference_number: Option<u64>,
    /// Raw cross-type code for Q, otherwise None.
    pub cross_type: Option<u8>,
    /// Normalized integer price.
    pub price: i64,
    /// Normalized integer quantity.
    pub size: i64,
    /// Explicit `P` indicator when present, not an aggressor classification.
    pub wire_side: Option<ItchOrderSide>,
    /// Resting displayed-order side for E/C, not an inferred aggressor side.
    pub resting_side: Option<Side>,
    /// Application sequence.
    pub sequence: u64,
    /// Checked UTC epoch exchange nanoseconds.
    pub ts_exchange_ns: u64,
    /// Host receipt nanoseconds captured on first retained delivery.
    pub ts_recv_ns: u64,
}
/// Explicit application classification; the adapter never infers an aggressor.
///
/// `None` retains an unclassified observation and emits no TradePrint. Decisions
/// should be deterministic for the evidence. External effects or interior mutation
/// by an application classifier cannot be rolled back with library staging.
pub trait ItchTradeClassifier: Send {
    /// Returns a justified core-side classification, or declines publication.
    fn classify(&self, evidence: &ItchTradeEvidence<'_>) -> Option<ItchAggressorClassification>;
}
impl<F> ItchTradeClassifier for F
where
    F: for<'a> Fn(&ItchTradeEvidence<'a>) -> Option<ItchAggressorClassification> + Send,
{
    fn classify(&self, evidence: &ItchTradeEvidence<'_>) -> Option<ItchAggressorClassification> {
        self(evidence)
    }
}
/// Conservative default that records trades without fabricating a core side.
#[derive(Debug, Default, Clone, Copy)]
pub struct ItchNoAggressor;
impl ItchTradeClassifier for ItchNoAggressor {
    fn classify(&self, _: &ItchTradeEvidence<'_>) -> Option<ItchAggressorClassification> {
        None
    }
}

/// Copied trade evidence retained for the last accepted canonical batch.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ItchTradeObservation {
    /// Configured canonical identity.
    pub symbol: SymbolId,
    /// Supported wire message family.
    pub kind: ItchTradeKind,
    /// Day-scoped locate.
    pub stock_locate: u16,
    /// Feed match identity.
    pub match_number: u64,
    /// Source E/C/P order reference; no reference is invented for crosses.
    pub order_reference_number: Option<u64>,
    /// Raw cross-type code supplied by Q messages.
    pub cross_type: Option<u8>,
    /// Normalized integer price.
    pub price: i64,
    /// Normalized integer quantity.
    pub size: i64,
    /// Preserved P indicator, when supplied.
    pub wire_side: Option<ItchOrderSide>,
    /// Preserved resting E/C side, when known.
    pub resting_side: Option<Side>,
    /// Explicit application decision; None means no TradePrint was emitted.
    pub classification: Option<ItchAggressorClassification>,
    /// False for C messages explicitly marked non-printable.
    pub printable: bool,
    /// Application sequence.
    pub sequence: u64,
    /// Checked epoch exchange time.
    pub ts_exchange_ns: u64,
    /// First retained host receipt time.
    pub ts_recv_ns: u64,
    /// True when the retained message first arrived via retransmission.
    pub retransmission: bool,
}
/// Trade-history coverage of a canonical publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchTradeHistory {
    /// Cold bootstrap represents quotes at the snapshot, not prior trades.
    Bootstrap {
        /// Last sequence represented by the initial snapshot.
        snapshot: u64,
    },
    /// All accepted messages follow the previously published boundary.
    Continuous {
        /// Last previously represented application sequence.
        after: u64,
    },
    /// Explicit policy allowed book-only recovery over this missing trade interval.
    SnapshotGap {
        /// Last previously represented application sequence.
        after: u64,
        /// Snapshot boundary whose covered trades cannot be reconstructed.
        snapshot: u64,
    },
}
/// Provenance of the last accepted canonical batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchNormalizedBatch {
    /// Exact configured ten-byte source session.
    pub session: [u8; 10],
    /// Explicit recovery-service generation.
    pub generation: u64,
    /// Complete accepted channel boundary.
    pub through_sequence: u64,
    /// Snapshot or prior accepted book used as the replay baseline.
    pub snapshot_sequence: u64,
    /// Explicit quote/trade-history coverage.
    pub trade_history: ItchTradeHistory,
    /// Host time at which the complete batch was accepted.
    pub published_ns: u64,
}
/// Canonical adapter counters; failed staging never changes these values.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItchNormalizationStatus {
    /// TradePrint values accepted with explicit classifications.
    pub classified_trades: u64,
    /// Printable trades lacking a justified core side.
    pub unclassified_trades: u64,
    /// C messages that explicitly prohibited trade publication.
    pub nonprintable_trades: u64,
    /// Current accepted snapshot orders excluded by explicit unmapped policy.
    pub unmapped_orders: usize,
}
