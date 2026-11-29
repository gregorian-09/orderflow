//! Bounded evidence buffers and materialization from accepted quote projections.
//!
//! Key declarations and helpers are `Quotes`, `Evidence`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer` beside `book`, `tests`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_core::{BookLevel, BookSnapshot};

pub(super) struct Quotes {
    pub(super) baseline: [Vec<Quote>; 2],
    pub(super) candidate: [Vec<Quote>; 2],
}
pub(super) struct Evidence {
    pub(super) context: std::sync::Arc<()>,
    pub(super) capacity: usize,
    pub(super) revision: u64,
    pub(super) baseline_events: usize,
    pub(super) candidate_baseline_events: usize,
    pub(super) books: Vec<Quotes>,
    pub(super) payloads: Vec<ItchAcceptedPayload>,
    pub(super) candidate_payloads: Vec<ItchAcceptedPayload>,
}

impl Normalizer {
    pub(in crate::itch_bridge) fn enable_evidence(
        &mut self,
        capacity: usize,
    ) -> Result<(), ItchNormalizationError> {
        if self.evidence.is_some() || capacity == 0 || capacity > 65_536 {
            return Err(ItchNormalizationError::Configuration);
        }
        let payloads = reserve(capacity)?;
        let candidate = reserve(capacity)?;
        let mut books = reserve(self.instruments.len())?;
        for instrument in &self.instruments {
            let depth = usize::from(instrument.depth);
            books.push(Quotes {
                baseline: [reserve(depth)?, reserve(depth)?],
                candidate: [reserve(depth)?, reserve(depth)?],
            });
        }
        self.evidence = Some(Evidence {
            context: std::sync::Arc::new(()),
            capacity,
            revision: 0,
            baseline_events: 0,
            candidate_baseline_events: 0,
            books,
            payloads,
            candidate_payloads: candidate,
        });
        self.dirty = true;
        Ok(())
    }
    pub(in crate::itch_bridge) fn publication_revision(&self) -> Option<u64> {
        let evidence = self.evidence.as_ref()?;
        (evidence.revision != 0 && self.batch.is_some() && !self.dirty && !self.staged)
            .then_some(evidence.revision)
    }
    pub(in crate::itch_bridge) fn evidence_context(&self) -> Option<&std::sync::Arc<()>> {
        self.evidence.as_ref().map(|e| &e.context)
    }
    pub(in crate::itch_bridge) fn subscription_depth(&self, symbol: &SymbolId) -> Option<u16> {
        self.config
            .mappings
            .iter()
            .zip(&self.instruments)
            .find(|(m, i)| &m.symbol == symbol && i.depth != 0)
            .map(|(_, i)| i.depth)
    }
    pub(in crate::itch_bridge) fn payloads(&self) -> &[ItchAcceptedPayload] {
        self.evidence.as_ref().map_or(&[], |e| &e.payloads)
    }
    pub(in crate::itch_bridge) fn baseline_event_count(&self) -> usize {
        self.evidence.as_ref().map_or(0, |e| e.baseline_events)
    }
    pub(in crate::itch_bridge) fn evidence_books(
        &self,
        symbol: &SymbolId,
    ) -> Option<(BookSnapshot, BookSnapshot)> {
        self.publication_revision()?;
        let batch = self.batch?;
        let (index, (_, instrument)) = self
            .config
            .mappings
            .iter()
            .zip(&self.instruments)
            .enumerate()
            .find(|(_, (m, i))| &m.symbol == symbol && i.depth != 0)?;
        let levels = |quotes: &[Quote]| {
            quotes
                .iter()
                .enumerate()
                .map(|(index, quote)| BookLevel {
                    level: index as u16,
                    price: quote.price,
                    size: quote.size,
                })
                .collect()
        };
        let book = |sides: &[Vec<Quote>; 2], sequence| BookSnapshot {
            symbol: symbol.clone(),
            bids: levels(&sides[0]),
            asks: levels(&sides[1]),
            last_sequence: sequence,
            ts_exchange_ns: 0,
            ts_recv_ns: batch.published_ns,
        };
        Some((
            book(
                &self.evidence.as_ref()?.books[index].baseline,
                batch.snapshot_sequence,
            ),
            book(&instrument.published, batch.through_sequence),
        ))
    }
}
