//! Bounded REST/stream orchestration, opt-in through a separate runtime adapter.
//!
//! Key declarations and helpers are `capture`, `contracts`, `controller`, `publication`,
//! `readiness`, plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/binance` beside `depth`, `reconciled`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

mod capture;
mod contracts;
mod controller;
mod publication;
mod readiness;
mod recovery;
mod trades;
mod worker;
use super::*;
use crate::transport::HttpEndpoint;
pub use contracts::{
    BinanceSnapshotError, BinanceSnapshotPolicy, BinanceSnapshotState, BinanceSnapshotStatus,
};
use depth::DepthBook;
pub use publication::BinanceRecoveryImage;

struct Retained {
    id: u64,
    payload: String,
    first: u64,
    received: u64,
}
struct StoredSnapshot {
    payload: String,
    received: u64,
}
struct Inbound {
    payload: String,
    received: u64,
}
struct Slot {
    last_trade: Option<TradePrint>,
    symbol: SymbolId,
    id: u64,
    state: BinanceSnapshotState,
    attempts: u32,
    deadline: Instant,
    next_attempt: Instant,
    first: Option<u64>,
    snapshot: Option<StoredSnapshot>,
    candidate: Option<DepthBook>,
    needs_replay: bool,
    last_error: Option<BinanceSnapshotError>,
    last_attempt_error: Option<BinanceSnapshotError>,
}
impl Slot {
    fn new(symbol: SymbolId, id: u64, now: Instant, policy: BinanceSnapshotPolicy) -> Self {
        Self {
            last_trade: None,
            symbol,
            id,
            state: BinanceSnapshotState::WaitingForStream,
            attempts: 0,
            deadline: now + policy.recovery_timeout,
            next_attempt: now,
            first: None,
            snapshot: None,
            candidate: None,
            needs_replay: false,
            last_error: None,
            last_attempt_error: None,
        }
    }
}

/// Opt-in Binance Spot REST bootstrap and live gap-recovery runtime adapter.
///
/// One owned HTTP worker fetches snapshots while bounded WebSocket input continues
/// to be collected. Per-symbol generation identities, first-capture stale guards,
/// retained replay and complete candidate publication govern readiness. HTTP and
/// symbol validation failures stay scoped; connection/global-budget failures close
/// or reset the shared session. Legacy Binance adapters/factories are unchanged.
///
/// SDK storage, inbound batches, retained raw JSON/snapshots and HTTP responses have
/// explicit independent budgets. JSON decoding/book candidates allocate within those
/// limits; this is not an allocation-free binary path. Hosts own resolved endpoint
/// authorization and polling cadence. Drop/cancel joins at most one bounded request;
/// an OS connect can take the remaining request timeout before observing cancellation.
pub struct BinanceSnapshotAdapter {
    readiness: readiness::SourceReadiness,
    strict_trades: bool,
    context: std::sync::Arc<()>,
    inner: BinanceAdapter,
    endpoint: Option<HttpEndpoint>,
    fetch: Option<worker::Fetch>,
    policy: BinanceSnapshotPolicy,
    slots: Vec<Slot>,
    records: Vec<Retained>,
    bytes: usize,
    inbound: Vec<Inbound>,
    generation: u64,
    stopped: bool,
    rest_not_before: Option<Instant>,
    rest_blocked: bool,
    last_error: Option<BinanceSnapshotError>,
}
impl std::fmt::Debug for BinanceSnapshotAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BinanceSnapshotAdapter")
            .field("policy", &self.policy)
            .field("symbols", &self.slots.len())
            .field("retained_messages", &self.records.len())
            .field("retained_bytes", &self.bytes)
            .field("fetching", &self.fetch.is_some())
            .field("stopped", &self.stopped)
            .field("last_error", &self.last_error)
            .finish()
    }
}
impl BinanceSnapshotAdapter {
    /// Creates a disconnected service with a resolved REST authority and bounded policy.
    /// REST path/query is generated internally; symbol UTF-8 is percent-encoded.
    /// HTTPS requires the additive `transport-tls` feature; no plaintext fallback,
    /// redirect, proxy, hidden DNS or unbounded HTTP retry is performed.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{AdapterConfig, ProviderKind, MarketDataAdapter};
    /// use of_adapters::binance::{BinanceSnapshotAdapter, BinanceSnapshotPolicy};
    /// use of_adapters::transport::HttpEndpoint;
    /// // Local snapshot/WebSocket gateways; construction performs no network I/O.
    /// let endpoint = HttpEndpoint::http("127.0.0.1:8080".parse()?, "localhost", 8080)?;
    /// let config = AdapterConfig { provider: ProviderKind::Binance,
    ///     endpoint: Some("ws://127.0.0.1:9000/ws".into()), ..AdapterConfig::default() };
    /// let policy = BinanceSnapshotPolicy::new(1000, 1024 * 1024, 8192,
    ///     2048, 8 * 1024 * 1024, 16)?;
    /// let adapter = BinanceSnapshotAdapter::from_config(&config, endpoint, policy)?;
    /// // Pass directly to a generic runtime, or use the existing boxed contract.
    /// let _: Box<dyn MarketDataAdapter> = Box::new(adapter);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Rejects adapter/reconciler configuration or storage allocation failure before
    /// connection. The owned REST endpoint is released on rejection.
    pub fn from_config(
        config: &AdapterConfig,
        endpoint: HttpEndpoint,
        policy: BinanceSnapshotPolicy,
    ) -> Result<Self, BinanceSnapshotError> {
        if endpoint.requires_tls() && !cfg!(feature = "transport-tls") {
            return Err(BinanceSnapshotError::TlsFeatureDisabled);
        }
        let mut inner =
            BinanceAdapter::from_config(config).map_err(|_| BinanceSnapshotError::InvalidConfig)?;
        inner.configure_depth_reconciliation(policy.levels, policy.payload, policy.events)?;
        inner
            .queue
            .try_reserve(policy.events)
            .map_err(|_| BinanceSnapshotError::Capacity)?;
        inner
            .subscribed
            .try_reserve(policy.symbols)
            .map_err(|_| BinanceSnapshotError::Capacity)?;
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(policy.symbols)
            .map_err(|_| BinanceSnapshotError::Capacity)?;
        let mut records = Vec::new();
        records
            .try_reserve_exact(policy.messages)
            .map_err(|_| BinanceSnapshotError::Capacity)?;
        let mut inbound = Vec::new();
        inbound
            .try_reserve_exact(policy.ingress)
            .map_err(|_| BinanceSnapshotError::Capacity)?;
        Ok(Self {
            readiness: readiness::SourceReadiness::default(),
            strict_trades: false,
            context: std::sync::Arc::new(()),
            inner,
            endpoint: Some(endpoint),
            fetch: None,
            policy,
            slots,
            records,
            bytes: 0,
            inbound,
            generation: 0,
            stopped: false,
            rest_not_before: None,
            rest_blocked: false,
            last_error: None,
        })
    }
    /// Returns per-symbol state/attempts/retained count and its last redacted error.
    pub fn snapshot_status(&self, symbol: &SymbolId) -> Option<BinanceSnapshotStatus> {
        let slot = self.slots.iter().find(|slot| &slot.symbol == symbol)?;
        Some(BinanceSnapshotStatus {
            generation: slot.id,
            state: slot.state,
            attempts: slot.attempts,
            retained: self
                .records
                .iter()
                .filter(|record| record.id == slot.id)
                .count(),
            last_error: slot.last_error,
            last_attempt_error: slot.last_attempt_error,
        })
    }
    /// Reports a fully bridged live book, independently of transport connectivity.
    pub fn depth_ready(&self, symbol: &SymbolId) -> bool {
        self.snapshot_status(symbol)
            .is_some_and(|status| status.state == BinanceSnapshotState::Ready)
            && self.inner.depth_reconciliation_ready(symbol)
    }
    /// Returns the last accepted book, including when currently unready. Inspect
    /// `depth_ready` before treating this diagnostic snapshot as live market data.
    pub fn depth_snapshot(&self, symbol: &SymbolId) -> Option<of_core::BookSnapshot> {
        self.inner.reconciled_depth_snapshot(symbol)
    }
    /// Returns global retained raw/snapshot JSON bytes, excluding bounded transient HTTP/inbound data.
    pub fn retained_bytes(&self) -> usize {
        self.bytes
    }
    /// Returns global retained incremental-message count.
    pub fn retained_messages(&self) -> usize {
        self.records.len()
    }
    /// Reports a permanent REST scheduling block after an unusable server backoff
    /// directive. Existing ready streams may continue; fresh recovery requires a
    /// new service after the host resolves the IP-wide REST budget/ban condition.
    pub fn rest_blocked(&self) -> bool {
        self.rest_blocked
    }
    /// Cancels/joins the current bounded HTTP request and releases WebSocket I/O.
    /// The owner is terminal; explicit reconstruction is required. Accepted books
    /// remain diagnostic data, and all readiness closes before returning.
    pub fn cancel(&mut self) {
        self.fail_service(BinanceSnapshotError::Cancelled);
    }
    /// Connects the WebSocket session. REST begins only after first stream capture.
    ///
    /// # Errors
    /// Reports a terminal owner or WebSocket failure. Existing subscriptions survive
    /// a successful explicit reconnect, with new recovery generations/readiness.
    pub fn connect_service(&mut self) -> Result<(), BinanceSnapshotError> {
        if self.stopped {
            return Err(self
                .last_error
                .unwrap_or(BinanceSnapshotError::NotConnected));
        }
        if self.inner.connected {
            return Ok(());
        }
        self.reset_all(Instant::now())?;
        self.inner
            .connect()
            .map_err(|_| BinanceSnapshotError::WebSocket)
    }
    /// Admits a bounded subscription/depth change and starts a fresh symbol generation.
    /// A zero-depth request delegates to unsubscribe. Prior accepted book remains
    /// diagnostic but cannot become ready without a newly proven REST/stream bridge.
    ///
    /// # Errors
    /// Preflight rejects disconnected, invalid or over-capacity requests before a
    /// control command is sent. Later control/worker failures never publish a new book.
    pub fn subscribe_depth(&mut self, request: SubscribeReq) -> Result<(), BinanceSnapshotError> {
        if request.depth_levels == 0 {
            return self.unsubscribe_depth(&request.symbol);
        }
        self.admit()?;
        if !self.readiness.allows(&request.symbol) {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        if usize::from(request.depth_levels) > self.policy.snapshot_limit {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        if !valid_service_symbol(&request.symbol) {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        self.inner
            .validate_reconciled_subscription(&request)
            .map_err(|_| BinanceSnapshotError::InvalidConfig)?;
        let index = self
            .slots
            .iter()
            .position(|slot| slot.symbol == request.symbol);
        if index.is_none() && self.slots.len() == self.policy.symbols {
            return Err(BinanceSnapshotError::Capacity);
        }
        let id = self.next_generation()?;
        let replacement = Slot::new(request.symbol.clone(), id, Instant::now(), self.policy);
        self.readiness.revoke_symbol(&request.symbol);
        let result = self.inner.subscribe(request);
        self.check_control_result(result)?;
        if let Some(index) = index {
            self.cancel_for(self.slots[index].id)?;
            self.clear_capture(index);
            self.slots[index] = replacement;
        } else {
            self.slots.push(replacement);
        }
        Ok(())
    }
    /// Removes a symbol and revokes its HTTP generation, retaining only the underlying
    /// adapter's explicit level-clear output. Late responses/input cannot recreate it.
    ///
    /// # Errors
    /// Reports disconnected/control/worker failures; no REST book is installed.
    pub fn unsubscribe_depth(&mut self, symbol: &SymbolId) -> Result<(), BinanceSnapshotError> {
        self.admit()?;
        if !valid_service_symbol(symbol) {
            return Err(BinanceSnapshotError::InvalidConfig);
        }
        self.readiness.revoke_symbol(symbol);
        let result = self.inner.unsubscribe(symbol.clone());
        self.check_control_result(result)?;
        if let Some(index) = self.slots.iter().position(|slot| &slot.symbol == symbol) {
            self.cancel_for(self.slots[index].id)?;
            self.clear_capture(index);
            self.slots.remove(index);
        }
        Ok(())
    }
    /// Collects a bounded inbound batch, advances HTTP/recovery, then drains complete output.
    /// Live book candidates stage across the entire collected batch, so a late gap
    /// cannot lose an earlier un-emitted rank change. Each symbol commits independently;
    /// failed symbols publish no new book, while other symbols/trades may continue.
    ///
    /// # Errors
    /// Returns global connection/budget/worker failures with caller output unchanged.
    /// Per-symbol snapshot/replay/deadline errors appear in `snapshot_status` and
    /// degraded health. Earlier successful polls remain committed. Polling is required
    /// to observe retries/deadlines. Accepted book contents do not advance on a failed poll.
    pub fn poll_service(&mut self, out: &mut Vec<RawEvent>) -> Result<usize, BinanceSnapshotError> {
        if self.stopped {
            return Err(self
                .last_error
                .unwrap_or(BinanceSnapshotError::NotConnected));
        }
        out.try_reserve(self.policy.events)
            .map_err(|_| BinanceSnapshotError::Capacity)?;
        if !self.inner.connected {
            self.expire_slots()?;
            self.inner
                .reconnect_if_due()
                .map_err(|_| BinanceSnapshotError::WebSocket)?;
            if !self.inner.connected {
                return Err(BinanceSnapshotError::NotConnected);
            }
        }
        self.inner.check_connection_policy();
        self.inner.check_market_data_timeout();
        if !self.inner.connected {
            self.connection_lost()?;
            return Err(BinanceSnapshotError::WebSocket);
        }
        let queued = self.inner.queue.len();
        let result = self.advance();
        if let Err(error) = result {
            self.readiness.revoke_all();
            self.inner.queue.truncate(queued);
            for slot in &mut self.slots {
                slot.candidate = None;
            }
            self.inbound.clear();
            if error != BinanceSnapshotError::WebSocket {
                self.fail_service(error);
            }
            return Err(error);
        }
        let count = self.inner.queue.len();
        out.extend(self.inner.queue.drain(..));
        self.inbound.clear();
        Ok(count)
    }
    fn admit(&self) -> Result<(), BinanceSnapshotError> {
        if self.stopped || !self.inner.connected {
            Err(BinanceSnapshotError::NotConnected)
        } else {
            Ok(())
        }
    }
}
impl Drop for BinanceSnapshotAdapter {
    fn drop(&mut self) {
        self.readiness.revoke_all();
        if let Some(fetch) = self.fetch.take() {
            let _ = fetch.cancel();
        }
    }
}
fn copy_text(input: &str) -> Result<String, BinanceSnapshotError> {
    let mut output = String::new();
    output
        .try_reserve_exact(input.len())
        .map_err(|_| BinanceSnapshotError::Capacity)?;
    output.push_str(input);
    Ok(output)
}
fn valid_service_symbol(symbol: &SymbolId) -> bool {
    symbol.venue == "BINANCE"
        && !symbol.symbol.trim().is_empty()
        && symbol.symbol.len() <= 128
        && !symbol.symbol.chars().any(char::is_control)
        && !symbol.symbol.contains(['"', '\\'])
}
fn legacy(error: BinanceSnapshotError) -> AdapterError {
    AdapterError::Other(error.to_string())
}
impl MarketDataAdapter for BinanceSnapshotAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        self.connect_service().map_err(legacy)
    }
    fn subscribe(&mut self, request: SubscribeReq) -> AdapterResult<()> {
        self.subscribe_depth(request).map_err(legacy)
    }
    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        self.unsubscribe_depth(&symbol).map_err(legacy)
    }
    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        self.poll_service(out).map_err(legacy)
    }
    fn health(&self) -> AdapterHealth {
        let socket_open = match &self.inner.transport {
            BinanceTransport::Mock => true,
            BinanceTransport::Live(socket) => socket.is_connected(),
        };
        AdapterHealth {
            connected: self.inner.connected && !self.stopped && socket_open,
            degraded: self.stopped
                || self.rest_blocked
                || (self.inner.connected && !socket_open)
                || self
                    .slots
                    .iter()
                    .any(|slot| slot.state != BinanceSnapshotState::Ready),
            last_error: self
                .last_error
                .or_else(|| self.slots.iter().find_map(|slot| slot.last_error))
                .map(|error| error.to_string()),
            protocol_info: Some("binance_spot_snapshot_service".into()),
        }
    }
    fn operational_status(&self) -> AdapterOperationalStatus {
        let mut status = self.inner.operational_status();
        status.mode = if self.inner.cfg.endpoint.starts_with("mock://") {
            AdapterRuntimeMode::Mock
        } else {
            AdapterRuntimeMode::Live
        };
        status.queue_depth = self.inner.queue.len();
        status.queue_capacity = Some(self.policy.events);
        if self.stopped {
            status.connection_state = AdapterConnectionState::Disconnected;
        }
        status
    }
}

#[cfg(test)]
mod tests;
