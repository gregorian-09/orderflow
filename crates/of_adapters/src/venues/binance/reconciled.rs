//! Opt-in adapter integration for atomic price-keyed depth publication.
//!
//! Key declarations and helpers are `replay`, `ReconciledDepth`. The file is grouped under
//! `crates/of_adapters/src/venues/binance` beside `depth`, `snapshot_service`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::collections::HashMap;

use of_core::{BookLevel, BookSnapshot};

use super::depth::{self, Delta, DepthBook};
use super::*;

mod replay;
pub use replay::BinanceDepthReplayMessage;

#[derive(Debug)]
pub(super) struct ReconciledDepth {
    level_capacity: usize,
    payload_capacity: usize,
    event_capacity: usize,
    books: HashMap<SymbolId, DepthBook>,
}

impl BinanceAdapter {
    /// Enables bounded price-keyed Binance Spot depth reconciliation.
    ///
    /// Call before connecting. Each subscribed symbol requires a supplied REST
    /// depth snapshot via [`Self::install_depth_snapshot`]. Diff-depth messages
    /// then replace quantities by price, preserve untouched prices, and project
    /// changed top-of-book ranks into the existing normalized event queue.
    /// Zero quantity deletes a price; output removes obsolete trailing ranks.
    /// Atomicity covers candidate/queue admission, not downstream event-by-event
    /// processing: the existing `RawEvent` API supplies no transaction marker.
    /// Each update may contain at most twice `level_capacity` changes per side;
    /// deleted prices are removed before new prices consume retained capacity.
    ///
    /// All three limits are positive. `level_capacity` is per side (at most
    /// 65,536); `payload_capacity` bounds JSON bytes before decoding; and
    /// `event_capacity` bounds all pending events, including trades. A nonzero
    /// legacy queue limit additionally constrains this bound. JSON/candidate
    /// decoding allocates within these input/state limits; it is not an
    /// allocation-free binary hot path. Subscriptions must fit the WebSocket
    /// policy's stream budget, including mock mode.
    ///
    /// This mode accepts millisecond Spot streams only. It supplies no HTTP
    /// client or pre-snapshot incremental buffer; the host must supply snapshots
    /// and replay any buffered contiguous messages. Readiness requires a first
    /// bridging delta and is separate from socket connectivity. Mock mode uses
    /// supplied messages instead of synthetic events. Existing default behavior
    /// is unchanged until this method is called.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{AdapterConfig, MarketDataAdapter, ProviderKind, SubscribeReq};
    /// use of_adapters::binance::BinanceAdapter;
    /// use of_core::SymbolId;
    /// let config = AdapterConfig {
    ///     provider: ProviderKind::Binance, credentials: None,
    ///     endpoint: Some("mock://binance".into()), app_name: None,
    /// };
    /// let mut adapter = BinanceAdapter::from_config(&config)?;
    /// adapter.configure_depth_reconciliation(100, 65_536, 1000)?;
    /// adapter.connect()?;
    /// let symbol = SymbolId { venue: "BINANCE".into(), symbol: "BTCUSDT".into() };
    /// adapter.subscribe(SubscribeReq { symbol: symbol.clone(), depth_levels: 5 })?;
    /// adapter.install_depth_snapshot(&symbol,
    ///     r#"{"lastUpdateId":10,"bids":[["99","1"]],"asks":[["101","1"]]}"#, 0)?;
    /// adapter.reconcile_depth_message(
    ///     r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":11,"u":11,"b":[["99","2"]],"a":[]}"#, 0)?;
    /// assert!(adapter.depth_reconciliation_ready(&symbol));
    /// let mut events = Vec::new();
    /// adapter.poll(&mut events)?;
    /// assert_eq!(events.len(), 3); // Two snapshot ranks and the changed bid.
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns [`BinanceDepthError::InvalidLimits`] for invalid limits or a
    /// `timeUnit` endpoint override, or [`BinanceDepthError::AlreadyActive`]
    /// after connection/subscription/event admission. Errors preserve config.
    pub fn configure_depth_reconciliation(
        &mut self,
        level_capacity: usize,
        payload_capacity: usize,
        event_capacity: usize,
    ) -> Result<(), BinanceDepthError> {
        if level_capacity == 0
            || level_capacity > 65_536
            || payload_capacity == 0
            || event_capacity == 0
            || self.cfg.endpoint.contains("timeUnit=")
        {
            return Err(BinanceDepthError::InvalidLimits);
        }
        if self.connected || !self.subscribed.is_empty() || !self.queue.is_empty() {
            return Err(BinanceDepthError::AlreadyActive);
        }
        self.reconciled_depth = Some(ReconciledDepth {
            level_capacity,
            payload_capacity,
            event_capacity,
            books: HashMap::new(),
        });
        Ok(())
    }

    /// Installs a caller-fetched Spot REST depth JSON snapshot for a subscription.
    ///
    /// The input contains `lastUpdateId`, `bids` and `asks`. Prices use six
    /// decimal places and sizes three, matching the existing adapter. Nonzero
    /// excess precision is rejected. Snapshot sides must contain unique positive
    /// prices and quantities and form an uncrossed book. All supplied levels are
    /// retained; capacity overflow is rejected rather than silently truncating.
    ///
    /// Changed subscribed ranks are queued atomically with book installation.
    /// The REST format has no exchange timestamp, so snapshot events use zero
    /// for that field and the caller's `ts_recv_ns` as receive time. A snapshot
    /// alone is not stream readiness; [`Self::depth_reconciliation_ready`]
    /// becomes true only after a bridging increment. Reinstalling a snapshot
    /// clears a prior stream failure but cannot move behind accepted sequence.
    ///
    /// # Errors
    /// Returns configuration/subscription, payload, level, stale-snapshot, or
    /// queue-capacity errors. Every rejection preserves accepted book contents,
    /// sequence, queued events and existing readiness; a corrected retry is safe.
    pub fn install_depth_snapshot(
        &mut self,
        symbol: &SymbolId,
        payload: &str,
        ts_recv_ns: u64,
    ) -> Result<(), BinanceDepthError> {
        let config = self
            .reconciled_depth
            .as_ref()
            .ok_or(BinanceDepthError::NotConfigured)?;
        let depth = *self
            .subscribed
            .get(symbol)
            .ok_or(BinanceDepthError::InvalidSubscription)? as usize;
        let snapshot = depth::snapshot(payload, config.payload_capacity)?;
        if config
            .books
            .get(symbol)
            .is_some_and(|old| snapshot.sequence < old.sequence)
        {
            return Err(BinanceDepthError::StaleSnapshot);
        }
        let candidate = DepthBook::from_snapshot(snapshot, config.level_capacity, ts_recv_ns)?;
        self.commit_depth_book(symbol, candidate, depth)
    }

    /// Admits one raw or combined Spot diff-depth JSON message.
    ///
    /// Returns `true` for a recognized depth message (including a covered
    /// duplicate), or `false` for another valid event type. Sequence continuity
    /// requires the next accepted ID to be covered by `[U, u]`. Unknown-price
    /// deletions are harmless. Repeated prices within one side are rejected as
    /// ambiguous; both sides and timestamp conversion are validated before commit.
    ///
    /// This is also the path used by live input and [`Self::replay_raw_messages`]
    /// in reconciled mode. Direct calls only reconcile depth and do not process
    /// trades or add raw-capture/parser-latency samples. The host serializes calls
    /// with snapshot installation and polls the usual normalized event queue.
    ///
    /// # Errors
    /// Returns configuration/subscription, decode/field, snapshot-required,
    /// sequence, book-capacity or output-capacity errors. Rejection preserves
    /// accepted books/sequences and queued events, invalidates all reconciled
    /// books' readiness, and requires fresh snapshots. Diagnostic flags/counters
    /// may change. No partial normalized batch is published.
    pub fn reconcile_depth_message(
        &mut self,
        payload: &str,
        ts_recv_ns: u64,
    ) -> Result<bool, BinanceDepthError> {
        let config = self
            .reconciled_depth
            .as_ref()
            .ok_or(BinanceDepthError::NotConfigured)?;
        let result =
            depth::delta(payload, config.payload_capacity).and_then(|message| match message {
                Some(message) => self.apply_depth_delta(message, ts_recv_ns).map(|()| true),
                None => Ok(false),
            });
        if let Err(error) = result {
            self.invalidate_depth_reconciliation();
            self.degraded = true;
            self.healthy_since = None;
            self.last_error = Some(error.to_string());
            self.parse_errors = self.parse_errors.saturating_add(1);
            if error == BinanceDepthError::SequenceGap {
                self.gap_count = self.gap_count.saturating_add(1);
            }
            if error == BinanceDepthError::EventCapacity {
                self.backpressure_events = self.backpressure_events.saturating_add(1);
            }
        }
        result
    }

    /// Returns whether a supplied snapshot and subsequent contiguous delta are accepted.
    ///
    /// False means unconfigured, unsubscribed, unseen, snapshot-only, or failed.
    /// This proves local depth continuity, not complete venue visibility, feed
    /// freshness or trading permission. Snapshots omit prices outside their
    /// supplied range until those prices change; overflow requires a new snapshot.
    pub fn depth_reconciliation_ready(&self, symbol: &SymbolId) -> bool {
        self.connected
            && self
                .reconciled_depth
                .as_ref()
                .and_then(|state| state.books.get(symbol))
                .is_some_and(|book| book.synchronized && !book.needs_snapshot)
    }

    /// Copies all retained price levels, including levels outside subscribed output depth.
    ///
    /// Returns `None` before a snapshot or when unconfigured. A failed book is
    /// retained for diagnostics; check [`Self::depth_reconciliation_ready`]
    /// separately. The copy allocates and carries the last accepted sequence
    /// and timestamps even when the update affected no visible output rank.
    pub fn reconciled_depth_snapshot(&self, symbol: &SymbolId) -> Option<BookSnapshot> {
        self.reconciled_depth_image(symbol, usize::MAX)
    }

    pub(super) fn reconciled_depth_image(
        &self,
        symbol: &SymbolId,
        depth: usize,
    ) -> Option<BookSnapshot> {
        let book = self.reconciled_depth.as_ref()?.books.get(symbol)?;
        let levels = |side| {
            (0..depth.min(match side {
                Side::Bid => book.bids.len(),
                Side::Ask => book.asks.len(),
            }))
                .map(|index| {
                    let (price, size) = book.at(side, index).expect("index within retained side");
                    BookLevel {
                        level: index as u16,
                        price,
                        size,
                    }
                })
                .collect()
        };
        Some(BookSnapshot {
            symbol: symbol.clone(),
            bids: levels(Side::Bid),
            asks: levels(Side::Ask),
            last_sequence: book.sequence,
            ts_exchange_ns: book.timestamp_ns,
            ts_recv_ns: book.receive_ns,
        })
    }

    pub(super) fn apply_depth_delta(
        &mut self,
        delta: Delta,
        ts_recv_ns: u64,
    ) -> Result<(), BinanceDepthError> {
        let symbol = SymbolId {
            venue: "BINANCE".to_owned(),
            symbol: delta.symbol.clone(),
        };
        let depth = *self
            .subscribed
            .get(&symbol)
            .ok_or(BinanceDepthError::InvalidSubscription)? as usize;
        let config = self
            .reconciled_depth
            .as_ref()
            .ok_or(BinanceDepthError::NotConfigured)?;
        let book = config
            .books
            .get(&symbol)
            .ok_or(BinanceDepthError::SnapshotRequired)?;
        if let Some(candidate) = book.updated(delta, config.level_capacity, ts_recv_ns)? {
            self.commit_depth_book(&symbol, candidate, depth)?;
            self.last_market_data_at = Some(Instant::now());
            self.healthy_since.get_or_insert_with(Instant::now);
        }
        Ok(())
    }

    pub(super) fn commit_depth_book(
        &mut self,
        symbol: &SymbolId,
        mut candidate: DepthBook,
        depth: usize,
    ) -> Result<(), BinanceDepthError> {
        let config = self
            .reconciled_depth
            .as_ref()
            .ok_or(BinanceDepthError::NotConfigured)?;
        let previous = config.books.get(symbol);
        let previous_depth = previous.map_or(0, |book| book.published_depth);
        let projected_depth = previous_depth.max(depth);
        let changed = |side, index| {
            let old = previous
                .filter(|_| index < previous_depth)
                .and_then(|book| book.at(side, index));
            let new = (index < depth).then(|| candidate.at(side, index)).flatten();
            (old != new).then_some((old, new))
        };
        let count = [Side::Bid, Side::Ask]
            .into_iter()
            .flat_map(|side| (0..projected_depth).filter_map(move |index| changed(side, index)))
            .count();
        let bound = self.effective_event_capacity();
        if count > bound.saturating_sub(self.queue.len()) {
            return Err(BinanceDepthError::EventCapacity);
        }
        let mut events = Vec::with_capacity(count);
        for side in [Side::Bid, Side::Ask] {
            for index in 0..projected_depth {
                if let Some((old, new)) = changed(side, index) {
                    let (price, size) = new.or(old).expect("a changed rank has a value");
                    events.push(RawEvent::Book(BookUpdate {
                        symbol: symbol.clone(),
                        side,
                        level: index as u16,
                        price,
                        size: if new.is_some() { size } else { 0 },
                        action: if new.is_some() {
                            BookAction::Upsert
                        } else {
                            BookAction::Delete
                        },
                        sequence: candidate.sequence,
                        ts_exchange_ns: candidate.timestamp_ns,
                        ts_recv_ns: candidate.receive_ns,
                    }));
                }
            }
        }
        self.queue
            .try_reserve(count)
            .map_err(|_| BinanceDepthError::EventCapacity)?;
        candidate.published_depth = depth;
        // No fallible validation remains. Queue capacity and the full candidate
        // have been checked before either externally observable state changes.
        self.reconciled_depth
            .as_mut()
            .expect("configured above")
            .books
            .insert(symbol.clone(), candidate);
        self.queue.extend(events);
        self.normalized_events = self.normalized_events.saturating_add(count as u64);
        Ok(())
    }

    pub(super) fn effective_event_capacity(&self) -> usize {
        match &self.reconciled_depth {
            Some(config) if self.max_queue_depth == 0 => config.event_capacity,
            Some(config) => config.event_capacity.min(self.max_queue_depth),
            None => self.max_queue_depth,
        }
    }

    pub(super) fn depth_recovery_candidate(&self, symbol: &SymbolId) -> Option<DepthBook> {
        self.reconciled_depth.as_ref()?.books.get(symbol).cloned()
    }

    pub(super) fn process_reconciled_message(&mut self, payload: &str, ts_recv_ns: u64) -> bool {
        !matches!(self.reconcile_depth_message(payload, ts_recv_ns), Ok(false))
    }

    pub(super) fn reconciled_payload_fits(&self, payload: &str) -> bool {
        self.reconciled_depth
            .as_ref()
            .is_none_or(|config| payload.len() <= config.payload_capacity)
    }

    pub(super) fn invalidate_depth_reconciliation(&mut self) {
        if let Some(config) = &mut self.reconciled_depth {
            for book in config.books.values_mut() {
                book.needs_snapshot = true;
                book.synchronized = false;
            }
        }
    }

    pub(super) fn remove_reconciled_book(&mut self, symbol: &SymbolId) {
        if let Some(config) = &mut self.reconciled_depth {
            config.books.remove(symbol);
        }
    }

    pub(super) fn invalidate_reconciled_book(&mut self, symbol: &SymbolId) {
        if let Some(book) = self
            .reconciled_depth
            .as_mut()
            .and_then(|config| config.books.get_mut(symbol))
        {
            book.needs_snapshot = true;
            book.synchronized = false;
        }
    }

    pub(super) fn reconciled_unsubscribe_events(
        &mut self,
        symbol: &SymbolId,
    ) -> AdapterResult<Vec<RawEvent>> {
        let Some(book) = self
            .reconciled_depth
            .as_ref()
            .and_then(|config| config.books.get(symbol))
        else {
            return Ok(Vec::new());
        };
        let count =
            book.bids.len().min(book.published_depth) + book.asks.len().min(book.published_depth);
        if count
            > self
                .effective_event_capacity()
                .saturating_sub(self.queue.len())
        {
            return Err(AdapterError::Other(
                BinanceDepthError::EventCapacity.to_string(),
            ));
        }
        let mut events = Vec::with_capacity(count);
        for side in [Side::Bid, Side::Ask] {
            for index in 0..book.published_depth {
                if let Some((price, _)) = book.at(side, index) {
                    events.push(RawEvent::Book(BookUpdate {
                        symbol: symbol.clone(),
                        side,
                        level: index as u16,
                        price,
                        size: 0,
                        action: BookAction::Delete,
                        sequence: book.sequence,
                        ts_exchange_ns: book.timestamp_ns,
                        ts_recv_ns: book.receive_ns,
                    }));
                }
            }
        }
        self.queue
            .try_reserve(count)
            .map_err(|_| AdapterError::Other(BinanceDepthError::EventCapacity.to_string()))?;
        Ok(events)
    }

    pub(super) fn publish_unsubscribe_events(&mut self, events: Vec<RawEvent>) {
        self.normalized_events = self.normalized_events.saturating_add(events.len() as u64);
        self.queue.extend(events);
    }

    pub(super) fn reconciled_books_ready(&self) -> bool {
        self.reconciled_depth.is_none()
            || self
                .subscribed
                .keys()
                .all(|symbol| self.depth_reconciliation_ready(symbol))
    }

    pub(super) fn validate_reconciled_subscription(&self, req: &SubscribeReq) -> AdapterResult<()> {
        if let Some(config) = &self.reconciled_depth {
            let new_symbol = !self.subscribed.contains_key(&req.symbol);
            if req.symbol.venue != "BINANCE"
                || req.symbol.symbol.is_empty()
                || req.symbol.symbol.len() > 128
                || req.depth_levels as usize > config.level_capacity
                || (req.depth_levels > 0
                    && new_symbol
                    && self.subscribed.len().saturating_add(1).saturating_mul(2)
                        > self.websocket_policy().max_streams())
            {
                return Err(AdapterError::Other(
                    BinanceDepthError::InvalidSubscription.to_string(),
                ));
            }
        }
        Ok(())
    }
}
