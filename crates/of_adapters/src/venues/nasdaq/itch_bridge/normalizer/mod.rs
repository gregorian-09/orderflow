//! Two-phase canonical state; all mutations here remain private until finish.
//!
//! Key declarations and helpers are `book`, `publication`, `trades`, `Quote`, `Instrument`, plus
//! related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer` beside `book`, `publication`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

mod book;
mod publication;
use publication::Evidence;
#[cfg(test)]
mod tests;
mod trades;
use super::*;
use crate::itch_service::{ServiceCommit, ServiceMessage};
use crate::{itch::decode_itch5, ItchOrderBook, ItchOrderBookTransition, ItchOrderSide};
use of_core::{BookAction, BookUpdate, Side, TradePrint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Quote {
    price: i64,
    size: i64,
}
struct Instrument {
    depth: u16,
    published: [Vec<Quote>; 2],
    staged: [Vec<Quote>; 2],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Level {
    mapping: usize,
    side: usize,
    quote: Quote,
}
pub(super) struct Normalizer {
    evidence: Option<Evidence>,
    config: ItchNormalizationConfig,
    instruments: Vec<Instrument>,
    levels: Vec<Level>,
    quote_scratch: Vec<Quote>,
    events: Vec<RawEvent>,
    observations: Vec<ItchTradeObservation>,
    published_observations: Vec<ItchTradeObservation>,
    status: ItchNormalizationStatus,
    staged_status: ItchNormalizationStatus,
    commit: Option<ServiceCommit>,
    batch: Option<ItchNormalizedBatch>,
    staged_batch: Option<ItchNormalizedBatch>,
    dirty: bool,
    staged: bool,
    error: Option<ItchNormalizationError>,
}
fn reserve<T>(capacity: usize) -> Result<Vec<T>, ItchNormalizationError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(capacity)
        .map_err(|_| ItchNormalizationError::Capacity)?;
    Ok(values)
}
impl Normalizer {
    pub(super) fn new(
        config: ItchNormalizationConfig,
        orders: usize,
    ) -> Result<Self, ItchNormalizationError> {
        let mut instruments = reserve(config.mappings.len())?;
        for _ in &config.mappings {
            instruments.push(Instrument {
                depth: 0,
                published: [Vec::new(), Vec::new()],
                staged: [Vec::new(), Vec::new()],
            });
        }
        Ok(Self {
            evidence: None,
            instruments,
            levels: reserve(orders)?,
            quote_scratch: reserve(usize::from(config.depth))?,
            events: reserve(config.events)?,
            observations: reserve(config.events)?,
            published_observations: reserve(config.events)?,
            status: Default::default(),
            staged_status: Default::default(),
            commit: None,
            batch: None,
            staged_batch: None,
            dirty: false,
            staged: false,
            error: None,
            config,
        })
    }
    pub(super) fn subscription(
        &mut self,
        symbol: &SymbolId,
        depth: u16,
    ) -> Result<(), ItchNormalizationError> {
        let index = self
            .config
            .mappings
            .iter()
            .position(|m| &m.symbol == symbol)
            .ok_or(ItchNormalizationError::Configuration)?;
        if depth > self.config.depth {
            return Err(ItchNormalizationError::Configuration);
        }
        let instrument = &mut self.instruments[index];
        for side in 0..2 {
            for values in [
                &mut instrument.published[side],
                &mut instrument.staged[side],
            ] {
                if values.capacity() < usize::from(depth) {
                    values
                        .try_reserve_exact(usize::from(depth).saturating_sub(values.len()))
                        .map_err(|_| ItchNormalizationError::Capacity)?;
                }
            }
            if let Some(evidence) = &mut self.evidence {
                let quotes = &mut evidence.books[index];
                for values in [&mut quotes.baseline[side], &mut quotes.candidate[side]] {
                    if values.capacity() < usize::from(depth) {
                        values
                            .try_reserve_exact(usize::from(depth).saturating_sub(values.len()))
                            .map_err(|_| ItchNormalizationError::Capacity)?;
                    }
                }
            }
        }
        instrument.depth = depth;
        self.dirty = true;
        Ok(())
    }
    pub(super) fn symbols(&self) -> impl Iterator<Item = SymbolId> + '_ {
        self.symbol_refs().cloned()
    }
    pub(super) fn recovery_identity(&self, symbol: &SymbolId) -> Option<(u16, [u8; 8])> {
        self.config
            .mappings
            .iter()
            .zip(&self.instruments)
            .find(|(mapping, instrument)| &mapping.symbol == symbol && instrument.depth != 0)
            .map(|(mapping, _)| (mapping.locate, mapping.stock))
    }
    pub(super) fn symbol_refs(&self) -> impl Iterator<Item = &SymbolId> + '_ {
        self.config
            .mappings
            .iter()
            .zip(&self.instruments)
            .filter(|(_, i)| i.depth != 0)
            .map(|(m, _)| &m.symbol)
    }
    /// Starts disposable staging from published counters/ranks; history rejection precedes quote work.
    pub(super) fn begin(&mut self, commit: ServiceCommit) -> Result<(), ItchNormalizationError> {
        if let Some(evidence) = &mut self.evidence {
            if evidence.revision == u64::MAX {
                return Err(ItchNormalizationError::Capacity);
            }
            evidence.candidate_baseline_events = 0;
            evidence.candidate_payloads.clear();
        }
        self.events.clear();
        self.observations.clear();
        self.levels.clear();
        self.error = None;
        self.staged = false;
        self.staged_batch = None;
        self.staged_status = self.status;
        self.staged_status.unmapped_orders = 0;
        if commit
            .previous
            .is_some_and(|previous| commit.snapshot > previous)
            && self.config.snapshots == ItchSnapshotTradePolicy::RejectGap
        {
            return Err(ItchNormalizationError::TradeHistoryGap);
        }
        for instrument in &mut self.instruments {
            for side in 0..2 {
                instrument.staged[side].clear();
                instrument.staged[side].extend_from_slice(&instrument.published[side]);
            }
        }
        self.commit = Some(commit);
        Ok(())
    }
    fn mapping(&self, locate: u16) -> Result<Option<usize>, ItchNormalizationError> {
        match self
            .config
            .mappings
            .binary_search_by_key(&locate, |m| m.locate)
        {
            Ok(index) => Ok(Some(index)),
            Err(_) if self.config.unmapped == ItchUnmappedPolicy::Ignore => Ok(None),
            Err(_) => Err(ItchNormalizationError::UnknownLocate(locate)),
        }
    }
    fn stock(&self, index: usize, stock: &[u8]) -> Result<(), ItchNormalizationError> {
        if stock != self.config.mappings[index].stock {
            return Err(ItchNormalizationError::SymbolMismatch(
                self.config.mappings[index].locate,
            ));
        }
        Ok(())
    }
    fn exchange(&self, nanos: u64) -> Result<u64, ItchNormalizationError> {
        if nanos >= contracts::DAY_NS {
            return Err(ItchNormalizationError::Timestamp);
        }
        self.config
            .day_start
            .checked_add(nanos)
            .ok_or(ItchNormalizationError::Timestamp)
    }
    fn scaled(
        value: u64,
        source: u64,
        target: FixedPointScale,
    ) -> Result<i64, ItchNormalizationError> {
        let product = u128::from(value) * u128::from(target.factor());
        if !product.is_multiple_of(u128::from(source)) {
            return Err(ItchNormalizationError::InexactScale);
        }
        i64::try_from(product / u128::from(source)).map_err(|_| ItchNormalizationError::Overflow)
    }
    fn event(&mut self, event: RawEvent) -> Result<(), ItchNormalizationError> {
        if self.events.len() == self.config.events {
            return Err(ItchNormalizationError::Capacity);
        }
        self.events.push(event);
        Ok(())
    }
    /// Stages quote mutations before their trade at one sequence; errors never touch published state.
    pub(super) fn message(
        &mut self,
        wire: ServiceMessage,
        payload: &[u8],
        transition: Option<ItchOrderBookTransition>,
        classifier: &impl ItchTradeClassifier,
    ) -> Result<(), ItchNormalizationError> {
        let message = decode_itch5(payload).map_err(|_| ItchNormalizationError::InvalidTrade)?;
        if let Some(evidence) = &mut self.evidence {
            if evidence.candidate_payloads.len() == evidence.capacity {
                return Err(ItchNormalizationError::Capacity);
            }
            evidence
                .candidate_payloads
                .push(ItchAcceptedPayload::new(wire, payload)?);
        }
        let header = message.header();
        let exchange = self.exchange(header.timestamp_ns)?;
        if let crate::itch::ItchMessage::BrokenTrade(_) = message {
            return Err(ItchNormalizationError::UnsupportedCorrection);
        }
        let mapped = if header.stock_locate == 0 {
            None
        } else {
            self.mapping(header.stock_locate)?
        };
        if let Some(index) = mapped {
            use crate::itch::ItchMessage;
            match &message {
                ItchMessage::StockDirectory(value) => self.stock(index, value.stock)?,
                ItchMessage::AddOrder(value) => self.stock(index, value.stock)?,
                ItchMessage::AddOrderWithMpid(value) => self.stock(index, value.stock)?,
                ItchMessage::Trade(value) => self.stock(index, value.stock)?,
                ItchMessage::CrossTrade(value) => self.stock(index, value.stock)?,
                _ => {}
            }
            if self.instruments[index].depth != 0 {
                if let Some(transition) = transition {
                    if let Some(before) = transition.before {
                        self.change_order(index, &before, false)?;
                    }
                    if let Some(after) = transition.after {
                        self.change_order(index, &after, true)?;
                    }
                    self.emit_quotes(index, wire.sequence, exchange, wire.received_ns)?;
                }
                self.trade(
                    index,
                    &message,
                    transition.as_ref(),
                    wire,
                    exchange,
                    classifier,
                )?;
            }
        }
        Ok(())
    }
    /// Reserves output capacity and freezes provenance without appending events or publishing state.
    pub(super) fn finalize(
        &mut self,
        sequence: u64,
        out: &mut Vec<RawEvent>,
    ) -> Result<(), ItchNormalizationError> {
        out.try_reserve(self.events.len())
            .map_err(|_| ItchNormalizationError::Capacity)?;
        let commit = self.commit.ok_or(ItchNormalizationError::Configuration)?;
        let trade_history = match commit.previous {
            None => ItchTradeHistory::Bootstrap {
                snapshot: commit.snapshot,
            },
            Some(after) if commit.snapshot > after => ItchTradeHistory::SnapshotGap {
                after,
                snapshot: commit.snapshot,
            },
            Some(after) => ItchTradeHistory::Continuous { after },
        };
        self.staged_batch = Some(ItchNormalizedBatch {
            session: commit.session,
            generation: commit.generation,
            snapshot_sequence: commit.snapshot,
            through_sequence: sequence,
            trade_history,
            published_ns: commit.received_ns,
        });
        self.staged = true;
        Ok(())
    }
    /// Commits only after service acceptance; swapping and draining reserved storage cannot return an error.
    pub(super) fn finish(&mut self, out: &mut Vec<RawEvent>) -> usize {
        if !self.staged {
            return 0;
        }
        for instrument in &mut self.instruments {
            for side in 0..2 {
                std::mem::swap(
                    &mut instrument.published[side],
                    &mut instrument.staged[side],
                );
            }
        }
        std::mem::swap(&mut self.published_observations, &mut self.observations);
        self.status = self.staged_status;
        if let Some(evidence) = &mut self.evidence {
            for quotes in &mut evidence.books {
                for side in 0..2 {
                    std::mem::swap(&mut quotes.baseline[side], &mut quotes.candidate[side]);
                }
            }
            std::mem::swap(&mut evidence.payloads, &mut evidence.candidate_payloads);
            evidence.baseline_events = evidence.candidate_baseline_events;
            evidence.revision += 1; // Exhaustion was rejected before staging.
        }
        self.batch = self.staged_batch.take();
        self.dirty = false;
        self.staged = false;
        let count = self.events.len();
        out.append(&mut self.events);
        count
    }
    /// Discards every uncommitted suffix, including finalized work rejected by a late service cancellation.
    pub(super) fn abort(&mut self) {
        self.staged = false;
        self.error = None;
        self.events.clear();
        self.observations.clear();
        self.commit = None;
    }
    pub(super) fn final_book(
        &mut self,
        book: &ItchOrderBook,
    ) -> Result<(), ItchNormalizationError> {
        let mut unmapped = 0usize;
        for order in book.iter() {
            match self.mapping(order.stock_locate)? {
                Some(index) => self.stock(index, &order.stock)?,
                None => unmapped += 1,
            }
        }
        self.staged_status.unmapped_orders = unmapped;
        Ok(())
    }
    pub(super) fn status(&self) -> ItchNormalizationStatus {
        self.status
    }
    pub(super) fn batch(&self) -> Option<ItchNormalizedBatch> {
        self.batch
    }
    pub(super) fn published_observations(&self) -> &[ItchTradeObservation] {
        &self.published_observations
    }
    pub(super) fn dirty(&self) -> bool {
        self.dirty
    }
    pub(super) fn staged(&self) -> bool {
        self.staged
    }
    pub(super) fn reject(&mut self, error: ItchNormalizationError) -> crate::ItchServiceError {
        self.error = Some(error);
        self.staged = false;
        crate::ItchServiceError::ConsumerRejected
    }
    pub(super) fn error(&self) -> Option<ItchNormalizationError> {
        self.error
    }
}
