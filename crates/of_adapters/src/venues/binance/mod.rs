//! Binance Spot adapter, including depth snapshot synchronization.
//!
//! This module owns provider configuration, transport/session state, trade normalization, and the
//! incremental-depth state machine. The `depth` and `snapshot_service` submodules provide bounded
//! update buffering and REST snapshot acquisition contracts used to bridge Binance's
//! snapshot/update sequence; the shared factory and runtime consume the resulting adapter via
//! `MarketDataAdapter`.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod depth;
mod reconciled;
mod snapshot_service;
pub use depth::BinanceDepthError;
pub use reconciled::BinanceDepthReplayMessage;
use reconciled::ReconciledDepth;
pub use snapshot_service::{
    BinanceRecoveryImage, BinanceSnapshotAdapter, BinanceSnapshotError, BinanceSnapshotPolicy,
    BinanceSnapshotState, BinanceSnapshotStatus,
};

use of_core::{BookAction, BookUpdate, Side, SymbolId, TradePrint};

use crate::{
    parse_fixed_point, redact_adapter_endpoint, AdapterConfig, AdapterConnectionState,
    AdapterError, AdapterHealth, AdapterOperationalStatus, AdapterResult, AdapterRuntimeMode,
    FixedPointScale, MarketDataAdapter, RawEvent, RestSnapshotRecovery,
    RestSnapshotRecoveryDecision, SequenceDomain, SubscribeReq, TextWebSocket, TimestampUnit,
    UpdateRange, WebSocketPolicy, WebSocketPolicyError, WebSocketPolicyState,
};

const PRICE_SCALE: i64 = 1_000_000;
const PRICE_DECIMAL_PLACES: u8 = 6;
const SIZE_DECIMAL_PLACES: u8 = 3;
const REPLAY_RECV_TS_NS: u64 = 0;

#[derive(Debug, Clone, Copy)]
struct BinanceDepthState {
    recovery: RestSnapshotRecovery,
}

impl BinanceDepthState {
    fn last_update_id(&self) -> Option<u64> {
        self.recovery.last_sequence()
    }

    fn classify(
        &mut self,
        first_update_id: u64,
        final_update_id: u64,
        previous_update_id: Option<u64>,
    ) -> BinanceDepthDecision {
        let range = match UpdateRange::new(first_update_id, final_update_id) {
            Ok(range) => range,
            Err(_) => return BinanceDepthDecision::InvalidRange,
        };
        let last = self.last_update_id();
        if let Some(last_update_id) = last {
            if final_update_id <= last_update_id {
                return BinanceDepthDecision::Duplicate;
            }
            if let Some(previous_update_id) = previous_update_id {
                if previous_update_id != last_update_id {
                    return BinanceDepthDecision::Gap;
                }
            }
        }
        match self.recovery.observe_live_range(range) {
            Ok(RestSnapshotRecoveryDecision::Applied { .. })
                if last.is_some_and(|last| first_update_id < last.saturating_add(1)) =>
            {
                BinanceDepthDecision::ApplyOutOfOrder
            }
            Ok(RestSnapshotRecoveryDecision::Applied { .. }) => BinanceDepthDecision::Apply,
            Ok(RestSnapshotRecoveryDecision::Duplicate { .. })
            | Ok(RestSnapshotRecoveryDecision::Discarded { .. }) => BinanceDepthDecision::Duplicate,
            Ok(RestSnapshotRecoveryDecision::OutOfOrder { .. }) => {
                BinanceDepthDecision::ApplyOutOfOrder
            }
            Ok(RestSnapshotRecoveryDecision::Gap { .. })
            | Ok(RestSnapshotRecoveryDecision::Exhausted { .. })
            | Ok(RestSnapshotRecoveryDecision::Buffered { .. })
            | Err(_) => BinanceDepthDecision::Gap,
        }
    }
}

impl Default for BinanceDepthState {
    fn default() -> Self {
        Self {
            recovery: RestSnapshotRecovery::new(SequenceDomain::Instrument, 1)
                .expect("non-zero Binance depth recovery capacity"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinanceDepthDecision {
    Apply,
    ApplyOutOfOrder,
    Duplicate,
    Gap,
    InvalidRange,
}

/// Resolved Binance adapter configuration.
#[derive(Debug, Clone)]
pub struct BinanceConfig {
    endpoint: String,
}

impl BinanceConfig {
    /// Builds Binance config from generic adapter config with default mock endpoint.
    pub fn from_adapter_config(cfg: &AdapterConfig) -> AdapterResult<Self> {
        let endpoint = cfg
            .endpoint
            .clone()
            .unwrap_or_else(|| "mock://binance".to_string());
        if !endpoint.starts_with("wss://")
            && !endpoint.starts_with("ws://")
            && !endpoint.starts_with("mock://")
        {
            return Err(AdapterError::NotConfigured(
                "binance endpoint must use wss://, ws://, or mock://",
            ));
        }
        Ok(Self { endpoint })
    }
}

#[derive(Debug)]
enum BinanceTransport {
    Mock,
    Live(TextWebSocket),
}

#[derive(Debug, Clone, Copy)]
enum BinanceStreamChange {
    Reserve,
    Release,
    ControlOnly,
}

/// Binance websocket adapter with mock/live transport support.
#[derive(Debug)]
pub struct BinanceAdapter {
    cfg: BinanceConfig,
    transport: BinanceTransport,
    connected: bool,
    degraded: bool,
    last_error: Option<String>,
    subscribed: HashMap<SymbolId, u16>,
    depth_state: HashMap<SymbolId, BinanceDepthState>,
    reconciled_depth: Option<ReconciledDepth>,
    queue: VecDeque<RawEvent>,
    max_queue_depth: usize,
    raw_capture_capacity: usize,
    raw_capture: VecDeque<String>,
    seq: u64,
    request_id: u64,
    messages_received: u64,
    normalized_events: u64,
    parse_errors: u64,
    dropped_events: u64,
    backpressure_events: u64,
    raw_capture_dropped: u64,
    parse_latency_samples: u64,
    parse_latency_total_ns: u64,
    parse_latency_max_ns: u64,
    normalization_latency_samples: u64,
    normalization_latency_total_ns: u64,
    normalization_latency_max_ns: u64,
    duplicate_depth_updates: u64,
    out_of_order_depth_updates: u64,
    gap_count: u64,
    snapshot_rebuild_count: u64,
    reconnect_attempt: u32,
    last_reconnect_delay_ms: u64,
    next_reconnect_at: Option<Instant>,
    websocket_policy: WebSocketPolicyState,
    last_message_at: Option<Instant>,
    last_market_data_at: Option<Instant>,
    healthy_since: Option<Instant>,
}

impl BinanceAdapter {
    /// Creates a Binance adapter from generic adapter configuration.
    pub fn from_config(cfg: &AdapterConfig) -> AdapterResult<Self> {
        let cfg = BinanceConfig::from_adapter_config(cfg)?;
        let transport = if cfg.endpoint.starts_with("mock://") {
            BinanceTransport::Mock
        } else {
            BinanceTransport::Live(TextWebSocket::new(cfg.endpoint.clone()))
        };
        Ok(Self {
            cfg,
            transport,
            connected: false,
            degraded: false,
            last_error: None,
            subscribed: HashMap::new(),
            depth_state: HashMap::new(),
            reconciled_depth: None,
            queue: VecDeque::new(),
            max_queue_depth: 0,
            raw_capture_capacity: 0,
            raw_capture: VecDeque::new(),
            seq: 0,
            request_id: 0,
            messages_received: 0,
            normalized_events: 0,
            parse_errors: 0,
            dropped_events: 0,
            backpressure_events: 0,
            raw_capture_dropped: 0,
            parse_latency_samples: 0,
            parse_latency_total_ns: 0,
            parse_latency_max_ns: 0,
            normalization_latency_samples: 0,
            normalization_latency_total_ns: 0,
            normalization_latency_max_ns: 0,
            duplicate_depth_updates: 0,
            out_of_order_depth_updates: 0,
            gap_count: 0,
            snapshot_rebuild_count: 0,
            reconnect_attempt: 0,
            last_reconnect_delay_ms: 0,
            next_reconnect_at: None,
            websocket_policy: WebSocketPolicyState::new(WebSocketPolicy::binance_spot()),
            last_message_at: None,
            last_market_data_at: None,
            healthy_since: None,
        })
    }

    /// Returns a copy of this adapter using `policy` for future live sessions.
    ///
    /// The policy controls connection rotation, application control-message
    /// admission, and provider stream limits. It does not change the
    /// `MarketDataAdapter` contract or create an HTTP/TLS client.
    pub fn with_websocket_policy(mut self, policy: WebSocketPolicy) -> Self {
        self.websocket_policy.set_policy(policy);
        self
    }

    /// Applies a WebSocket policy to this adapter.
    ///
    /// The policy is evaluated on the next connection and on subsequent
    /// control-plane operations. Calling this while connected is safe; it does
    /// not mutate the normalized event queue or book sequence state.
    pub fn set_websocket_policy(&mut self, policy: WebSocketPolicy) {
        self.websocket_policy.set_policy(policy);
    }

    /// Returns the currently configured WebSocket policy.
    pub const fn websocket_policy(&self) -> WebSocketPolicy {
        self.websocket_policy.policy()
    }

    /// Returns a copy of this adapter with a maximum pending event queue depth.
    ///
    /// A depth of `0` keeps the default unbounded queue behavior for backward
    /// compatibility. Non-zero values cap the internal pending event queue; when
    /// the queue is full, the candidate event is shed, backpressure counters are
    /// incremented, and health is marked degraded.
    pub fn with_max_queue_depth(mut self, max_queue_depth: usize) -> Self {
        self.max_queue_depth = max_queue_depth;
        self
    }

    /// Sets the maximum pending event queue depth.
    ///
    /// A depth of `0` disables the bound. This does not drop events already in
    /// the queue; the bound is enforced on subsequent event normalization.
    pub fn set_max_queue_depth(&mut self, max_queue_depth: usize) {
        self.max_queue_depth = max_queue_depth;
    }

    /// Returns the configured maximum pending event queue depth.
    ///
    /// A value of `0` means the queue is unbounded, which preserves historical
    /// adapter behavior.
    pub fn max_queue_depth(&self) -> usize {
        self.max_queue_depth
    }

    /// Returns a copy of this adapter with raw inbound message capture enabled.
    ///
    /// A capacity of `0` keeps capture disabled. Non-zero capacity stores the
    /// most recent raw inbound provider messages in a bounded ring buffer for
    /// incident analysis and fixture generation.
    pub fn with_raw_capture_capacity(mut self, capacity: usize) -> Self {
        self.set_raw_capture_capacity(capacity);
        self
    }

    /// Sets the raw inbound message capture capacity.
    ///
    /// A capacity of `0` disables capture and clears buffered raw messages.
    /// Lowering capacity prunes oldest buffered messages first.
    pub fn set_raw_capture_capacity(&mut self, capacity: usize) {
        self.raw_capture_capacity = capacity;
        if capacity == 0 {
            self.raw_capture.clear();
            return;
        }
        while self.raw_capture.len() > capacity {
            self.raw_capture.pop_front();
            self.raw_capture_dropped = self.raw_capture_dropped.saturating_add(1);
        }
    }

    /// Returns the configured raw inbound message capture capacity.
    ///
    /// A value of `0` means raw capture is disabled.
    pub fn raw_capture_capacity(&self) -> usize {
        self.raw_capture_capacity
    }

    /// Returns the number of raw inbound messages currently buffered.
    pub fn raw_capture_len(&self) -> usize {
        self.raw_capture.len()
    }

    /// Returns the number of raw inbound messages dropped from the capture ring.
    pub fn raw_capture_dropped(&self) -> u64 {
        self.raw_capture_dropped
    }

    /// Drains captured raw inbound messages into `out`.
    ///
    /// Messages are appended in capture order. The return value is the number of
    /// messages appended.
    pub fn drain_raw_messages(&mut self, out: &mut Vec<String>) -> usize {
        let n = self.raw_capture.len();
        out.extend(self.raw_capture.drain(..));
        n
    }

    /// Replays raw Binance JSON messages into normalized events.
    ///
    /// This helper is intended for fixture tests and incident reproduction. It
    /// uses the same parser and normalizer as the live path, records the same
    /// parse/normalization counters, honors raw capture and queue bounds, and
    /// appends newly produced events to `out`. Fixture replay sets local receive
    /// timestamps to `0` so repeated fixture runs are deterministic.
    pub fn replay_raw_messages(&mut self, messages: &[&str], out: &mut Vec<RawEvent>) -> usize {
        let queue_start = self.queue.len();
        for msg in messages {
            self.process_raw_message(msg, REPLAY_RECV_TS_NS);
        }
        let produced = self.queue.len().saturating_sub(queue_start);
        out.extend(self.queue.drain(queue_start..));
        produced
    }

    fn is_mock_mode(&self) -> bool {
        matches!(self.transport, BinanceTransport::Mock)
    }

    fn next_request_id(&mut self) -> u64 {
        self.request_id = self.request_id.saturating_add(1);
        self.request_id
    }

    fn now_ns() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0)
    }

    fn synth_trade(&mut self, symbol: &SymbolId) {
        self.seq = self.seq.saturating_add(1);
        let base = if symbol.symbol.to_ascii_uppercase().contains("BTC") {
            66_000 * PRICE_SCALE
        } else {
            300 * PRICE_SCALE
        };
        self.push_event(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price: base + (self.seq % 25) as i64 * 10_000,
            size: 1 + (self.seq % 3) as i64,
            aggressor_side: if self.seq.is_multiple_of(2) {
                Side::Ask
            } else {
                Side::Bid
            },
            sequence: self.seq,
            ts_exchange_ns: Self::now_ns(),
            ts_recv_ns: Self::now_ns(),
        }));
    }

    fn push_event(&mut self, event: RawEvent) -> bool {
        let bound = self.effective_event_capacity();
        if bound != 0 && self.queue.len() >= bound {
            self.dropped_events = self.dropped_events.saturating_add(1);
            self.backpressure_events = self.backpressure_events.saturating_add(1);
            self.degraded = true;
            self.healthy_since = None;
            self.last_error = Some(format!(
                "binance queue backpressure queue_depth={} max_queue_depth={}",
                self.queue.len(),
                self.max_queue_depth
            ));
            return false;
        }

        self.queue.push_back(event);
        self.normalized_events = self.normalized_events.saturating_add(1);
        true
    }

    fn capture_raw_message(&mut self, msg: &str) {
        if self.raw_capture_capacity == 0 {
            return;
        }
        if self.raw_capture.len() >= self.raw_capture_capacity {
            self.raw_capture.pop_front();
            self.raw_capture_dropped = self.raw_capture_dropped.saturating_add(1);
        }
        self.raw_capture.push_back(msg.to_string());
    }

    fn record_parse_latency(&mut self, elapsed: Duration) {
        let elapsed_ns = duration_ns(elapsed);
        self.parse_latency_samples = self.parse_latency_samples.saturating_add(1);
        self.parse_latency_total_ns = self.parse_latency_total_ns.saturating_add(elapsed_ns);
        self.parse_latency_max_ns = self.parse_latency_max_ns.max(elapsed_ns);
    }

    fn record_normalization_latency(&mut self, elapsed: Duration) {
        let elapsed_ns = duration_ns(elapsed);
        self.normalization_latency_samples = self.normalization_latency_samples.saturating_add(1);
        self.normalization_latency_total_ns = self
            .normalization_latency_total_ns
            .saturating_add(elapsed_ns);
        self.normalization_latency_max_ns = self.normalization_latency_max_ns.max(elapsed_ns);
    }

    fn process_raw_message(&mut self, msg: &str, ts_recv_ns: u64) {
        if self.reconciled_payload_fits(msg) {
            self.capture_raw_message(msg);
        }
        let parse_started = Instant::now();
        self.parse_live_message(msg, ts_recv_ns);
        self.record_parse_latency(parse_started.elapsed());
    }

    fn send_binance_subscription(&mut self, symbol: &SymbolId, method: &str) -> AdapterResult<()> {
        let stream_change = match method {
            "SUBSCRIBE" => BinanceStreamChange::Reserve,
            "UNSUBSCRIBE" => BinanceStreamChange::Release,
            _ => BinanceStreamChange::ControlOnly,
        };
        self.send_binance_subscriptions(std::slice::from_ref(symbol), method, stream_change)
    }

    fn send_binance_subscription_control_only(
        &mut self,
        symbol: &SymbolId,
        method: &str,
    ) -> AdapterResult<()> {
        self.send_binance_subscriptions(
            std::slice::from_ref(symbol),
            method,
            BinanceStreamChange::ControlOnly,
        )
    }

    fn send_binance_subscriptions(
        &mut self,
        symbols: &[SymbolId],
        method: &str,
        stream_change: BinanceStreamChange,
    ) -> AdapterResult<()> {
        if self.is_mock_mode() || symbols.is_empty() {
            return Ok(());
        }
        let now = Instant::now();
        let stream_count = symbols.len().saturating_mul(2);
        let policy_result = match stream_change {
            BinanceStreamChange::Reserve => {
                self.websocket_policy.reserve_streams(now, stream_count)
            }
            BinanceStreamChange::Release => {
                self.websocket_policy.release_streams(now, stream_count)
            }
            BinanceStreamChange::ControlOnly => self.websocket_policy.admit_control(now),
        };
        policy_result.map_err(binance_policy_error)?;
        let mut params = String::new();
        for symbol in symbols {
            let sym = symbol.symbol.to_ascii_lowercase();
            if !params.is_empty() {
                params.push(',');
            }
            params.push_str(&format!("\"{}@aggTrade\",\"{}@depth@100ms\"", sym, sym));
        }
        let payload = format!(
            "{{\"method\":\"{}\",\"params\":[{}],\"id\":{}}}",
            method,
            params,
            self.next_request_id()
        );
        match &mut self.transport {
            BinanceTransport::Live(ws) => ws.send_text("binance", payload),
            BinanceTransport::Mock => unreachable!("mock transport returned above"),
        }
    }

    fn send_binance_subscribe(&mut self, symbol: &SymbolId) -> AdapterResult<()> {
        self.send_binance_subscription(symbol, "SUBSCRIBE")
    }

    fn send_binance_unsubscribe(&mut self, symbol: &SymbolId) -> AdapterResult<()> {
        self.send_binance_subscription(symbol, "UNSUBSCRIBE")
    }

    fn subscribed_symbols(&self) -> Vec<SymbolId> {
        let mut symbols: Vec<_> = self.subscribed.keys().cloned().collect();
        symbols.sort_unstable_by(|left, right| {
            left.venue
                .cmp(&right.venue)
                .then_with(|| left.symbol.cmp(&right.symbol))
        });
        symbols
    }

    fn parse_live_message(&mut self, msg: &str, ts_recv_ns: u64) {
        self.last_message_at = Some(Instant::now());
        self.messages_received = self.messages_received.saturating_add(1);
        if self.reconciled_depth.is_some() && self.process_reconciled_message(msg, ts_recv_ns) {
            return;
        }
        let payload = extract_data_object(msg).unwrap_or(msg);
        if payload.contains("\"result\":null") || payload.contains("\"type\":\"subscribed\"") {
            self.healthy_since.get_or_insert_with(Instant::now);
            return;
        }
        if payload.contains("\"error\"") || payload.contains("\"code\"") {
            self.degraded = true;
            self.healthy_since = None;
            self.last_error = extract_string_field(payload, "msg")
                .or_else(|| extract_string_field(payload, "error"))
                .map(str::to_string)
                .or_else(|| Some("binance live error".to_string()));
            return;
        }
        if payload.contains("\"e\":\"aggTrade\"") {
            let normalization_started = Instant::now();
            if let Some(trade) = parse_agg_trade(payload, &mut self.seq, ts_recv_ns) {
                self.push_event(RawEvent::Trade(trade));
                self.record_normalization_latency(normalization_started.elapsed());
                self.last_market_data_at = Some(Instant::now());
                self.healthy_since.get_or_insert_with(Instant::now);
            } else {
                self.parse_errors = self.parse_errors.saturating_add(1);
            }
            return;
        }

        if payload.contains("\"e\":\"depthUpdate\"") {
            let symbol = match extract_string_field(payload, "s") {
                Some(s) => s.to_string(),
                None => {
                    self.parse_errors = self.parse_errors.saturating_add(1);
                    return;
                }
            };
            let sym_id = SymbolId {
                venue: "BINANCE".to_string(),
                symbol,
            };
            let depth_limit = self.subscribed.get(&sym_id).copied().unwrap_or(10) as usize;
            let first_update_id = extract_u64_field(payload, "U");
            let final_update_id = extract_u64_field(payload, "u");
            let Some(final_update_id) = final_update_id else {
                self.parse_errors = self.parse_errors.saturating_add(1);
                return;
            };
            let first_update_id = first_update_id.unwrap_or(final_update_id);
            let previous_update_id = extract_u64_field(payload, "pu");
            match self
                .depth_state
                .entry(sym_id.clone())
                .or_default()
                .classify(first_update_id, final_update_id, previous_update_id)
            {
                BinanceDepthDecision::Apply => {}
                BinanceDepthDecision::ApplyOutOfOrder => {
                    self.out_of_order_depth_updates =
                        self.out_of_order_depth_updates.saturating_add(1);
                }
                BinanceDepthDecision::Duplicate => {
                    self.duplicate_depth_updates = self.duplicate_depth_updates.saturating_add(1);
                    return;
                }
                BinanceDepthDecision::Gap | BinanceDepthDecision::InvalidRange => {
                    self.gap_count = self.gap_count.saturating_add(1);
                    self.snapshot_rebuild_count = self.snapshot_rebuild_count.saturating_add(1);
                    self.degraded = true;
                    self.healthy_since = None;
                    self.last_error = Some(format!(
                        "binance depth gap symbol={} first_update_id={} final_update_id={} previous_update_id={:?}",
                        sym_id.symbol, first_update_id, final_update_id, previous_update_id
                    ));
                    self.depth_state.remove(&sym_id);
                    if self.next_reconnect_at.is_none() {
                        self.schedule_reconnect();
                    }
                    return;
                }
            }
            let sequence = final_update_id;
            let ts_exchange_ns = extract_u64_field(payload, "E")
                .map(|ms| ms.saturating_mul(1_000_000))
                .unwrap_or_else(Self::now_ns);
            let mut accepted_depth_event = false;
            let mut candidate_depth_events = 0u64;
            let normalization_started = Instant::now();

            for (level, (price, size)) in extract_depth_pairs(payload, "b")
                .into_iter()
                .take(depth_limit)
                .enumerate()
            {
                candidate_depth_events = candidate_depth_events.saturating_add(1);
                accepted_depth_event |= self.push_event(RawEvent::Book(BookUpdate {
                    symbol: sym_id.clone(),
                    side: Side::Bid,
                    level: level as u16,
                    price,
                    size,
                    action: if size == 0 {
                        BookAction::Delete
                    } else {
                        BookAction::Upsert
                    },
                    sequence,
                    ts_exchange_ns,
                    ts_recv_ns,
                }));
            }
            for (level, (price, size)) in extract_depth_pairs(payload, "a")
                .into_iter()
                .take(depth_limit)
                .enumerate()
            {
                candidate_depth_events = candidate_depth_events.saturating_add(1);
                accepted_depth_event |= self.push_event(RawEvent::Book(BookUpdate {
                    symbol: sym_id.clone(),
                    side: Side::Ask,
                    level: level as u16,
                    price,
                    size,
                    action: if size == 0 {
                        BookAction::Delete
                    } else {
                        BookAction::Upsert
                    },
                    sequence,
                    ts_exchange_ns,
                    ts_recv_ns,
                }));
            }
            if candidate_depth_events != 0 {
                self.record_normalization_latency(normalization_started.elapsed());
            }
            self.last_market_data_at = Some(Instant::now());
            if accepted_depth_event {
                self.healthy_since.get_or_insert_with(Instant::now);
            }
        }
    }

    fn schedule_reconnect(&mut self) {
        self.reconnect_attempt = self.reconnect_attempt.saturating_add(1);
        let delay_ms = reconnect_delay_ms(self.reconnect_attempt, self.reconnect_jitter_salt());
        self.last_reconnect_delay_ms = delay_ms;
        self.next_reconnect_at = Some(Instant::now() + Duration::from_millis(delay_ms));
    }

    fn reconnect_jitter_salt(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in self.cfg.endpoint.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= (self.subscribed.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        hash ^ self.seq ^ self.messages_received
    }

    fn reconnect_if_due(&mut self) -> AdapterResult<()> {
        if self.is_mock_mode() {
            return Ok(());
        }
        let due = self
            .next_reconnect_at
            .map(|t| Instant::now() >= t)
            .unwrap_or(false);
        if !due {
            return Ok(());
        }

        match &mut self.transport {
            BinanceTransport::Live(ws) => ws.connect("binance")?,
            BinanceTransport::Mock => return Ok(()),
        }
        self.connected = true;
        self.websocket_policy.connected(Instant::now());
        let existing = self.subscribed_symbols();
        self.depth_state.clear();
        self.invalidate_depth_reconciliation();
        if let Err(err) =
            self.send_binance_subscriptions(&existing, "SUBSCRIBE", BinanceStreamChange::Reserve)
        {
            self.connected = false;
            self.websocket_policy.disconnected();
            return Err(err);
        }
        self.next_reconnect_at = None;
        self.last_message_at = Some(Instant::now());
        self.last_market_data_at = None;
        self.healthy_since = None;
        self.degraded = true;
        self.last_error = Some("binance reconnect warming".to_string());
        Ok(())
    }

    fn check_market_data_timeout(&mut self) {
        if self.is_mock_mode() || !self.connected || self.subscribed.is_empty() {
            return;
        }
        let now = Instant::now();
        let last = self
            .last_market_data_at
            .or(self.last_message_at)
            .unwrap_or(now);
        if now.duration_since(last) > Duration::from_secs(15) {
            self.invalidate_depth_reconciliation();
            self.connected = false;
            self.websocket_policy.disconnected();
            self.degraded = true;
            self.healthy_since = None;
            self.last_error = Some("binance market data timeout".to_string());
            if self.next_reconnect_at.is_none() {
                self.schedule_reconnect();
            }
        }
    }

    fn check_connection_policy(&mut self) {
        if self.is_mock_mode() || !self.connected {
            return;
        }
        let now = Instant::now();
        if self.websocket_policy.rotation_due(now) {
            self.invalidate_depth_reconciliation();
            self.connected = false;
            self.websocket_policy.disconnected();
            self.degraded = true;
            self.healthy_since = None;
            self.last_error = Some("binance websocket connection rotation due".to_string());
            if self.next_reconnect_at.is_none() {
                self.schedule_reconnect();
            }
        }
    }

    fn maybe_clear_degraded(&mut self) {
        if !self.reconciled_books_ready() {
            return;
        }
        if !self.degraded || !self.connected {
            return;
        }
        let now = Instant::now();
        let since = self.healthy_since.get_or_insert(now);
        if now.duration_since(*since) >= Duration::from_secs(2) {
            self.degraded = false;
            self.last_error = None;
        }
    }
}

impl MarketDataAdapter for BinanceAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        self.invalidate_depth_reconciliation();
        self.degraded = false;
        self.last_error = None;
        self.next_reconnect_at = None;
        self.reconnect_attempt = 0;
        self.last_reconnect_delay_ms = 0;
        match &mut self.transport {
            BinanceTransport::Mock => {
                self.connected = true;
                self.websocket_policy.connected(Instant::now());
            }
            BinanceTransport::Live(ws) => {
                if let Err(err) = ws.connect("binance") {
                    self.connected = false;
                    self.degraded = true;
                    self.last_error = Some(err.to_string());
                    return Err(err);
                }
                self.connected = true;
                self.websocket_policy.connected(Instant::now());
                let existing = self.subscribed_symbols();
                if let Err(err) = self.send_binance_subscriptions(
                    &existing,
                    "SUBSCRIBE",
                    BinanceStreamChange::Reserve,
                ) {
                    self.connected = false;
                    self.websocket_policy.disconnected();
                    self.degraded = true;
                    self.last_error = Some(err.to_string());
                    return Err(err);
                }
            }
        }
        self.last_message_at = Some(Instant::now());
        self.last_market_data_at = None;
        self.healthy_since = None;
        Ok(())
    }

    fn subscribe(&mut self, req: SubscribeReq) -> AdapterResult<()> {
        if !self.connected {
            return Err(AdapterError::Disconnected);
        }
        self.validate_reconciled_subscription(&req)?;
        if req.depth_levels == 0 {
            let cleared = self.reconciled_unsubscribe_events(&req.symbol)?;
            let was_subscribed = self.subscribed.contains_key(&req.symbol);
            if was_subscribed {
                self.send_binance_unsubscribe(&req.symbol)?;
            } else {
                self.send_binance_subscription_control_only(&req.symbol, "UNSUBSCRIBE")?;
            }
            self.subscribed.remove(&req.symbol);
            self.depth_state.remove(&req.symbol);
            self.remove_reconciled_book(&req.symbol);
            self.publish_unsubscribe_events(cleared);
            return Ok(());
        }

        let already_subscribed = self.subscribed.contains_key(&req.symbol);
        if self.is_mock_mode() {
            self.subscribed.insert(req.symbol.clone(), req.depth_levels);
            self.depth_state.remove(&req.symbol);
            self.invalidate_reconciled_book(&req.symbol);
            if self.reconciled_depth.is_some() {
                return Ok(());
            }
            self.synth_trade(&req.symbol);
            return Ok(());
        }

        if already_subscribed {
            self.send_binance_subscription_control_only(&req.symbol, "SUBSCRIBE")?
        } else {
            self.send_binance_subscribe(&req.symbol)?
        }
        self.subscribed.insert(req.symbol.clone(), req.depth_levels);
        self.depth_state.remove(&req.symbol);
        self.invalidate_reconciled_book(&req.symbol);
        Ok(())
    }

    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        if !self.connected {
            return Err(AdapterError::Disconnected);
        }
        let cleared = self.reconciled_unsubscribe_events(&symbol)?;
        let was_subscribed = self.subscribed.contains_key(&symbol);
        if was_subscribed {
            self.send_binance_unsubscribe(&symbol)?;
        } else {
            self.send_binance_subscription_control_only(&symbol, "UNSUBSCRIBE")?;
        }
        self.subscribed.remove(&symbol);
        self.depth_state.remove(&symbol);
        self.remove_reconciled_book(&symbol);
        self.publish_unsubscribe_events(cleared);
        Ok(())
    }

    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        if !self.connected {
            self.reconnect_if_due()?;
            if !self.connected {
                return Err(AdapterError::Disconnected);
            }
        }

        if self.is_mock_mode() {
            if self.reconciled_depth.is_none() {
                let symbols: Vec<SymbolId> = self.subscribed.keys().cloned().collect();
                for s in symbols {
                    self.synth_trade(&s);
                }
            }
            self.last_market_data_at = Some(Instant::now());
        } else {
            self.check_connection_policy();
            if !self.connected {
                self.reconnect_if_due()?;
                if !self.connected {
                    return Err(AdapterError::Disconnected);
                }
            }
            self.check_market_data_timeout();
            if !self.connected {
                self.reconnect_if_due()?;
                if !self.connected {
                    return Err(AdapterError::Disconnected);
                }
            }
            let mut inbound = Vec::new();
            if let BinanceTransport::Live(ws) = &mut self.transport {
                loop {
                    match ws.recv_text() {
                        Ok(Some(msg)) => inbound.push(msg),
                        Ok(None) => break,
                        Err(e) => {
                            self.invalidate_depth_reconciliation();
                            self.connected = false;
                            self.websocket_policy.disconnected();
                            self.degraded = true;
                            self.healthy_since = None;
                            self.last_error = Some(e.to_string());
                            if self.next_reconnect_at.is_none() {
                                self.schedule_reconnect();
                            }
                            return Err(e);
                        }
                    }
                }
            }
            for msg in inbound {
                self.process_raw_message(&msg, Self::now_ns());
            }
            self.maybe_clear_degraded();
        }

        let n = self.queue.len();
        out.extend(self.queue.drain(..));
        Ok(n)
    }

    fn health(&self) -> AdapterHealth {
        let mode = if self.is_mock_mode() {
            "mock"
        } else {
            "live_ws"
        };
        let last_message_age_ms = self
            .last_message_at
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0);
        let last_market_data_age_ms = self
            .last_market_data_at
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0);
        let queue_depth = self.queue.len();
        let raw_capture_depth = self.raw_capture.len();
        let endpoint =
            redact_adapter_endpoint(&self.cfg.endpoint).unwrap_or_else(|| "<redacted>".to_string());
        let depth_update_ids = format_depth_update_ids(&self.depth_state);
        let connection_age_ms = self
            .websocket_policy
            .connection_age(Instant::now())
            .map(duration_ms)
            .unwrap_or(0);
        let websocket_policy = self.websocket_policy.policy();
        let parse_latency_avg_ns =
            average_ns(self.parse_latency_total_ns, self.parse_latency_samples);
        let normalization_latency_avg_ns = average_ns(
            self.normalization_latency_total_ns,
            self.normalization_latency_samples,
        );
        AdapterHealth {
            connected: self.connected
                && match &self.transport {
                    BinanceTransport::Mock => true,
                    BinanceTransport::Live(ws) => ws.is_connected(),
                },
            degraded: self.degraded,
            last_error: self.last_error.clone(),
            protocol_info: Some(format!(
                "provider=binance;market=crypto;mode={mode};endpoint={endpoint};reconnect_attempt={};reconnect_delay_ms={};connection_age_ms={connection_age_ms};max_connection_age_ms={};control_rate_per_second={};active_streams={};max_streams={};subscribed={};messages_received={};normalized_events={};parse_errors={};dropped_events={};backpressure_events={};raw_capture_depth={raw_capture_depth};raw_capture_capacity={};raw_capture_dropped={};parse_latency_samples={};parse_latency_avg_ns={parse_latency_avg_ns};parse_latency_max_ns={};normalization_latency_samples={};normalization_latency_avg_ns={normalization_latency_avg_ns};normalization_latency_max_ns={};duplicate_depth_updates={};out_of_order_depth_updates={};gap_count={};snapshot_rebuild_count={};queue_depth={queue_depth};max_queue_depth={};last_update_ids={depth_update_ids};last_message_age_ms={last_message_age_ms};last_market_data_age_ms={last_market_data_age_ms}",
                self.reconnect_attempt,
                self.last_reconnect_delay_ms,
                duration_ms(websocket_policy.max_connection_age()),
                websocket_policy.max_control_messages_per_second(),
                self.websocket_policy.active_streams(),
                websocket_policy.max_streams(),
                self.subscribed.len(),
                self.messages_received,
                self.normalized_events,
                self.parse_errors,
                self.dropped_events,
                self.backpressure_events,
                self.raw_capture_capacity,
                self.raw_capture_dropped,
                self.parse_latency_samples,
                self.parse_latency_max_ns,
                self.normalization_latency_samples,
                self.normalization_latency_max_ns,
                self.duplicate_depth_updates,
                self.out_of_order_depth_updates,
                self.gap_count,
                self.snapshot_rebuild_count,
                self.effective_event_capacity()
            )),
        }
    }

    fn operational_status(&self) -> AdapterOperationalStatus {
        let connected = self.connected
            && match &self.transport {
                BinanceTransport::Mock => true,
                BinanceTransport::Live(ws) => ws.is_connected(),
            };
        let state = if connected && !self.degraded {
            AdapterConnectionState::Streaming
        } else if connected {
            AdapterConnectionState::Reconnecting
        } else if self.next_reconnect_at.is_some() {
            AdapterConnectionState::Backoff
        } else {
            AdapterConnectionState::Disconnected
        };
        let mode = if self.is_mock_mode() {
            AdapterRuntimeMode::Mock
        } else {
            AdapterRuntimeMode::Live
        };
        let last_message_age_ms = self
            .last_message_at
            .map(|at| at.elapsed().as_millis() as u64);
        let last_market_data_age_ms = self
            .last_market_data_at
            .map(|at| at.elapsed().as_millis() as u64);
        let stale = !self.is_mock_mode()
            && connected
            && !self.subscribed.is_empty()
            && last_market_data_age_ms
                .or(last_message_age_ms)
                .is_some_and(|age| age > 15_000);

        AdapterOperationalStatus::new(mode, state)
            .with_endpoint(Some(&self.cfg.endpoint))
            .with_reconnect_attempt(self.reconnect_attempt)
            .with_subscribed_symbols(self.subscribed.keys().cloned())
            .with_queue(
                self.queue.len(),
                (self.effective_event_capacity() > 0).then_some(self.effective_event_capacity()),
            )
            .with_loss_counters(self.dropped_events, self.gap_count)
            .with_stale(stale)
            .with_raw_capture(self.raw_capture.len(), self.raw_capture_capacity)
            .with_activity_ages(last_message_age_ms, last_market_data_age_ms)
    }
}

fn extract_data_object(raw: &str) -> Option<&str> {
    let key_pos = raw.find("\"data\"")?;
    let colon = raw[key_pos..].find(':')? + key_pos;
    let start_rel = raw[colon + 1..].find('{')?;
    let start = colon + 1 + start_rel;
    find_matching_brace_slice(raw, start)
}

fn find_matching_brace_slice(raw: &str, start: usize) -> Option<&str> {
    let bytes = raw.as_bytes();
    if bytes.get(start).copied()? != b'{' {
        return None;
    }
    let mut depth = 0i32;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return raw.get(start..=i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn extract_field_value<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\"");
    let key_pos = raw.find(&pat)?;
    let after_key = &raw[key_pos + pat.len()..];
    let colon = after_key.find(':')?;
    let mut v = after_key[colon + 1..].trim_start();
    if let Some(stripped) = v.strip_prefix('"') {
        let end = stripped.find('"')?;
        return Some(&stripped[..end]);
    }
    if v.starts_with('[') {
        let mut depth = 0i32;
        let bytes = v.as_bytes();
        for (i, byte) in bytes.iter().enumerate() {
            match *byte {
                b'[' => depth += 1,
                b']' => {
                    depth -= 1;
                    if depth == 0 {
                        return v.get(..=i);
                    }
                }
                _ => {}
            }
        }
        return None;
    }
    let end = v
        .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
        .unwrap_or(v.len());
    v = &v[..end];
    Some(v.trim())
}

fn extract_string_field<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    extract_field_value(raw, key)
}

fn extract_u64_field(raw: &str, key: &str) -> Option<u64> {
    extract_field_value(raw, key)?.trim().parse::<u64>().ok()
}

fn extract_bool_field(raw: &str, key: &str) -> Option<bool> {
    match extract_field_value(raw, key)?.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_scaled_decimal(v: &str, decimal_places: u8) -> Option<i64> {
    let scale = FixedPointScale::new(decimal_places).ok()?;
    parse_fixed_point(v.trim().as_bytes(), scale).ok()
}

fn extract_depth_pairs(raw: &str, key: &str) -> Vec<(i64, i64)> {
    let arr = match extract_field_value(raw, key) {
        Some(v) => v,
        None => return Vec::new(),
    };
    let mut tokens = Vec::new();
    let bytes = arr.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            if j < bytes.len() {
                if let Some(tok) = arr.get(i + 1..j) {
                    tokens.push(tok.to_string());
                }
                i = j + 1;
                continue;
            }
            break;
        }
        i += 1;
    }
    let mut out = Vec::new();
    let mut idx = 0usize;
    while idx + 1 < tokens.len() {
        let price = parse_scaled_decimal(&tokens[idx], PRICE_DECIMAL_PLACES).unwrap_or(0);
        let size = parse_scaled_decimal(&tokens[idx + 1], SIZE_DECIMAL_PLACES).unwrap_or(0);
        out.push((price, size));
        idx += 2;
    }
    out
}

fn parse_agg_trade(raw: &str, seq: &mut u64, ts_recv_ns: u64) -> Option<TradePrint> {
    let symbol = extract_string_field(raw, "s")?.to_string();
    let price = parse_scaled_decimal(extract_string_field(raw, "p")?, PRICE_DECIMAL_PLACES)?;
    let size =
        parse_scaled_decimal(extract_string_field(raw, "q")?, SIZE_DECIMAL_PLACES).unwrap_or(1);
    let ts_exchange_ns = extract_u64_field(raw, "T")
        .and_then(|ms| TimestampUnit::Milliseconds.to_nanoseconds(ms).ok())
        .unwrap_or_else(BinanceAdapter::now_ns);
    let is_buyer_maker = extract_bool_field(raw, "m").unwrap_or(false);
    let aggressor_side = if is_buyer_maker { Side::Bid } else { Side::Ask };

    *seq = seq.saturating_add(1);
    Some(TradePrint {
        symbol: SymbolId {
            venue: "BINANCE".to_string(),
            symbol,
        },
        price,
        size: size.max(1),
        aggressor_side,
        sequence: *seq,
        ts_exchange_ns,
        ts_recv_ns,
    })
}

fn duration_ns(elapsed: Duration) -> u64 {
    u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX)
}

fn duration_ms(elapsed: Duration) -> u64 {
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

fn average_ns(total_ns: u64, samples: u64) -> u64 {
    total_ns.checked_div(samples).unwrap_or(0)
}

fn binance_policy_error(error: WebSocketPolicyError) -> AdapterError {
    AdapterError::Other(format!(
        "binance websocket policy rejected operation: {error}"
    ))
}

fn reconnect_delay_ms(attempt: u32, salt: u64) -> u64 {
    const BASE_MS: u64 = 250;
    const MAX_MS: u64 = 5_000;
    const JITTER_WINDOW_MS: u64 = 125;

    let exponent = attempt.min(5);
    let backoff_ms = BASE_MS.saturating_mul(1u64 << exponent);
    let jitter_seed =
        salt ^ (u64::from(attempt).wrapping_mul(0x9e37_79b9_7f4a_7c15)) ^ (salt >> 33);
    let jitter_ms = jitter_seed % JITTER_WINDOW_MS;
    backoff_ms.saturating_add(jitter_ms).min(MAX_MS)
}

fn format_depth_update_ids(depth_state: &HashMap<SymbolId, BinanceDepthState>) -> String {
    if depth_state.is_empty() {
        return "-".to_string();
    }
    let mut entries = depth_state
        .iter()
        .filter_map(|(symbol, state)| {
            state
                .last_update_id()
                .map(|last| format!("{}:{last}", symbol.symbol))
        })
        .collect::<Vec<_>>();
    entries.sort_unstable();
    entries.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdapterConfig, ProviderKind};

    fn cfg(endpoint: &str) -> AdapterConfig {
        AdapterConfig {
            provider: ProviderKind::Binance,
            credentials: None,
            endpoint: Some(endpoint.to_string()),
            app_name: Some("orderflow-tests".to_string()),
        }
    }

    #[test]
    fn connects_and_streams_mock_crypto() {
        let mut adapter = BinanceAdapter::from_config(&cfg("mock://binance")).expect("cfg");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: SymbolId {
                    venue: "BINANCE".to_string(),
                    symbol: "BTCUSDT".to_string(),
                },
                depth_levels: 20,
            })
            .expect("sub");
        let mut out = Vec::new();
        let n = adapter.poll(&mut out).expect("poll");
        assert!(n > 0);
    }

    #[test]
    fn parses_agg_trade_payload() {
        let raw = r#"{"e":"aggTrade","E":1710000000123,"s":"BTCUSDT","a":1,"p":"66107.98000000","q":"0.01200000","f":1,"l":1,"T":1710000000001,"m":true,"M":true}"#;
        let mut seq = 0;
        let trade = parse_agg_trade(raw, &mut seq, 123).expect("trade");
        assert_eq!(trade.symbol.symbol, "BTCUSDT");
        assert_eq!(trade.price, 66_107_980_000);
        assert_eq!(trade.size, 12);
        assert_eq!(trade.aggressor_side, Side::Bid);
        assert_eq!(trade.ts_recv_ns, 123);
    }

    #[test]
    fn parses_depth_pairs() {
        let raw = r#"{"e":"depthUpdate","E":1710000000123,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.97","1.99161"],["66107.96","0.10000"]],"a":[["66107.98","1.83166"]]}"#;
        let bids = extract_depth_pairs(raw, "b");
        let asks = extract_depth_pairs(raw, "a");
        assert_eq!(bids.len(), 2);
        assert_eq!(asks.len(), 1);
        assert_eq!(bids[0].0, 66_107_970_000);
        assert_eq!(asks[0].0, 66_107_980_000);
    }

    #[test]
    fn extracts_combined_stream_data_object() {
        let wrapped = r#"{"stream":"btcusdt@aggTrade","data":{"e":"aggTrade","s":"BTCUSDT","p":"1.00","q":"2.00","T":1,"m":false}}"#;
        let data = extract_data_object(wrapped).expect("data");
        assert!(data.contains("\"e\":\"aggTrade\""));
    }

    #[test]
    fn redacts_endpoint_userinfo_and_query_from_health() {
        let endpoint = "wss://user:secret-token@test.live/ws?listenKey=super-secret#frag";
        let adapter = BinanceAdapter::from_config(&cfg(endpoint)).expect("cfg");

        let protocol = adapter.health().protocol_info.unwrap_or_default();

        assert!(protocol.contains("endpoint=wss://test.live"));
        assert!(!protocol.contains("secret-token"));
        assert!(!protocol.contains("listenKey"));
        assert!(!protocol.contains("super-secret"));
        assert_eq!(
            redact_adapter_endpoint(
                "wss://user:secret-token@test.live/ws?listenKey=super-secret#frag"
            ),
            Some("wss://test.live".to_string())
        );
    }

    #[test]
    fn operational_status_reports_bounded_adapter_state() {
        let mut adapter = BinanceAdapter::from_config(&cfg("mock://binance/private")).expect("cfg");
        adapter.set_max_queue_depth(8);
        adapter.set_raw_capture_capacity(4);
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: SymbolId {
                    venue: "BINANCE".to_string(),
                    symbol: "BTCUSDT".to_string(),
                },
                depth_levels: 20,
            })
            .expect("subscribe");

        let status = adapter.operational_status();
        assert_eq!(status.mode, AdapterRuntimeMode::Mock);
        assert_eq!(status.connection_state, AdapterConnectionState::Streaming);
        assert_eq!(status.endpoint_redacted.as_deref(), Some("mock://binance"));
        assert_eq!(status.subscription_count, 1);
        assert_eq!(status.queue_capacity, Some(8));
        assert!(status.raw_capture_enabled);
        assert_eq!(status.raw_capture_capacity, 4);
    }

    #[test]
    fn websocket_policy_limits_live_control_messages_without_changing_adapter_api() {
        let policy = WebSocketPolicy::new(Duration::from_secs(60), 1, 4).expect("policy");
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws"))
            .expect("cfg")
            .with_websocket_policy(policy);
        adapter.connect().expect("connect");

        let symbol = SymbolId {
            venue: "BINANCE".to_string(),
            symbol: "BTCUSDT".to_string(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 5,
            })
            .expect("first control message");
        let error = adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 5,
            })
            .expect_err("second immediate control message must be rate limited");
        assert!(error.to_string().contains("control-message rate"));
        assert_eq!(adapter.websocket_policy.active_streams(), 2);
        assert_eq!(adapter.subscribed.get(&symbol), Some(&5));
    }

    #[test]
    fn websocket_policy_rotates_an_aged_live_connection() {
        let policy = WebSocketPolicy::new(Duration::from_secs(1), 4, 4).expect("policy");
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws"))
            .expect("cfg")
            .with_websocket_policy(policy);
        adapter.connect().expect("connect");
        adapter
            .websocket_policy
            .connected(Instant::now() - Duration::from_secs(2));

        let mut out = Vec::new();
        assert!(matches!(
            adapter.poll(&mut out),
            Err(AdapterError::Disconnected)
        ));
        assert!(adapter
            .last_error
            .as_deref()
            .unwrap_or_default()
            .contains("connection rotation"));
    }

    #[test]
    fn reconnect_resubscribes_multiple_symbols_in_one_control_message() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).expect("cfg");
        adapter.connect().expect("connect");
        for symbol in ["BTCUSDT", "ETHUSDT"] {
            adapter
                .subscribe(SubscribeReq {
                    symbol: SymbolId {
                        venue: "BINANCE".to_string(),
                        symbol: symbol.to_string(),
                    },
                    depth_levels: 5,
                })
                .expect("subscribe");
        }
        adapter.connected = false;
        adapter.next_reconnect_at = Some(Instant::now());
        let mut out = Vec::new();
        adapter.poll(&mut out).expect("reconnect");
        assert_eq!(adapter.websocket_policy.active_streams(), 4);
        assert!(adapter.connected);
    }

    #[test]
    fn formats_depth_update_ids_deterministically() {
        let mut depth_state = HashMap::new();
        let mut eth_state = BinanceDepthState::default();
        assert_eq!(
            eth_state.classify(42, 42, None),
            BinanceDepthDecision::Apply
        );
        depth_state.insert(
            SymbolId {
                venue: "BINANCE".to_string(),
                symbol: "ETHUSDT".to_string(),
            },
            eth_state,
        );
        let mut btc_state = BinanceDepthState::default();
        assert_eq!(btc_state.classify(7, 7, None), BinanceDepthDecision::Apply);
        depth_state.insert(
            SymbolId {
                venue: "BINANCE".to_string(),
                symbol: "BTCUSDT".to_string(),
            },
            btc_state,
        );

        assert_eq!(
            format_depth_update_ids(&depth_state),
            "BTCUSDT:7,ETHUSDT:42"
        );
    }

    #[test]
    fn live_mode_parses_trade_depth_and_ack_messages() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).expect("cfg");
        adapter.connect().expect("connect");
        let symbol = SymbolId {
            venue: "BINANCE".to_string(),
            symbol: "BTCUSDT".to_string(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 5,
            })
            .expect("sub");

        adapter.degraded = true;
        adapter.last_error = Some("warming".to_string());
        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"result":null,"id":1}"#);
            ws.inject_text(r#"{"e":"aggTrade","E":1710000000123,"s":"BTCUSDT","a":1,"p":"66107.98000000","q":"0.01200000","f":1,"l":1,"T":1710000000001,"m":true,"M":true}"#);
            ws.inject_text(r#"{"e":"depthUpdate","E":1710000000123,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.97","1.99161"]],"a":[["66107.98","1.83166"]]}"#);
        }

        let mut out = Vec::new();
        let n = adapter.poll(&mut out).expect("poll");
        assert!(n >= 3);
        assert!(out.iter().any(|ev| matches!(ev, RawEvent::Trade(_))));
        assert!(out.iter().any(|ev| matches!(ev, RawEvent::Book(_))));
        assert!(adapter
            .health()
            .protocol_info
            .unwrap_or_default()
            .contains("subscribed=1"));
        assert!(adapter
            .health()
            .protocol_info
            .unwrap_or_default()
            .contains("last_update_ids=BTCUSDT:160"));
        let protocol = adapter.health().protocol_info.unwrap_or_default();
        assert!(protocol.contains("parse_latency_samples=3"));
        assert!(protocol.contains("parse_latency_avg_ns="));
        assert!(protocol.contains("parse_latency_max_ns="));
        assert!(protocol.contains("normalization_latency_samples=2"));
        assert!(protocol.contains("normalization_latency_avg_ns="));
        assert!(protocol.contains("normalization_latency_max_ns="));
    }

    #[test]
    fn reconciled_live_poll_publishes_sparse_ranks_and_invalidates_on_disconnect() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).unwrap();
        adapter.configure_depth_reconciliation(3, 4096, 16).unwrap();
        adapter.connect().unwrap();
        let symbol = SymbolId {
            venue: "BINANCE".into(),
            symbol: "BTCUSDT".into(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 2,
            })
            .unwrap();
        adapter.install_depth_snapshot(&symbol,
            r#"{"lastUpdateId":10,"bids":[["99","1"],["98","1"],["97","1"]],"asks":[["101","1"]]}"#, 1).unwrap();
        let mut out = Vec::new();
        adapter.poll(&mut out).unwrap();
        out.clear();
        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"stream":"btcusdt@depth","data":{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":11,"u":11,"b":[["99","0"]],"a":[]}}"#);
        }
        adapter.poll(&mut out).unwrap();
        assert_eq!(out.len(), 2);
        for (event, (level, price)) in out.iter().zip([(0, 98_000_000), (1, 97_000_000)]) {
            let RawEvent::Book(book) = event else {
                panic!("expected book event")
            };
            assert_eq!((book.level, book.price, book.size), (level, price, 1000));
            assert_eq!(book.ts_exchange_ns, 1_000_000);
            assert!(book.ts_recv_ns > 0);
        }
        assert!(adapter.depth_reconciliation_ready(&symbol));
        let accepted = adapter.reconciled_depth_snapshot(&symbol);
        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.force_disconnect();
        }
        out.clear();
        assert!(adapter.poll(&mut out).is_err());
        assert!(out.is_empty());
        assert!(!adapter.depth_reconciliation_ready(&symbol));
        assert_eq!(adapter.reconciled_depth_snapshot(&symbol), accepted);
    }

    #[test]
    fn live_mode_sheds_events_when_queue_bound_is_reached() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws"))
            .expect("cfg")
            .with_max_queue_depth(1);
        assert_eq!(adapter.max_queue_depth(), 1);
        adapter.set_max_queue_depth(1);

        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: SymbolId {
                    venue: "BINANCE".to_string(),
                    symbol: "BTCUSDT".to_string(),
                },
                depth_levels: 5,
            })
            .expect("sub");

        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"e":"aggTrade","E":1710000000123,"s":"BTCUSDT","a":1,"p":"66107.98000000","q":"0.01200000","f":1,"l":1,"T":1710000000001,"m":true,"M":true}"#);
            ws.inject_text(r#"{"e":"depthUpdate","E":1710000000124,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.97","1.99161"]],"a":[["66107.98","1.83166"]]}"#);
        }

        let mut out = Vec::new();
        let n = adapter.poll(&mut out).expect("poll");
        let health = adapter.health();
        let protocol = health.protocol_info.unwrap_or_default();

        assert_eq!(n, 1);
        assert_eq!(out.len(), 1);
        assert!(matches!(out[0], RawEvent::Trade(_)));
        assert!(health.degraded);
        assert!(protocol.contains("normalized_events=1"));
        assert!(protocol.contains("dropped_events=2"));
        assert!(protocol.contains("backpressure_events=2"));
        assert!(protocol.contains("queue_depth=0"));
        assert!(protocol.contains("max_queue_depth=1"));
        assert!(adapter
            .last_error
            .as_deref()
            .unwrap_or_default()
            .contains("binance queue backpressure"));
    }

    #[test]
    fn live_mode_captures_raw_messages_with_bounded_capacity() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws"))
            .expect("cfg")
            .with_raw_capture_capacity(2);
        assert_eq!(adapter.raw_capture_capacity(), 2);
        adapter.set_raw_capture_capacity(2);

        adapter.connect().expect("connect");
        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"result":null,"id":1}"#);
            ws.inject_text(r#"{"result":null,"id":2}"#);
            ws.inject_text(r#"{"result":null,"id":3}"#);
        }

        let mut out = Vec::new();
        let n = adapter.poll(&mut out).expect("poll");
        let protocol = adapter.health().protocol_info.unwrap_or_default();

        assert_eq!(n, 0);
        assert_eq!(adapter.raw_capture_len(), 2);
        assert_eq!(adapter.raw_capture_dropped(), 1);
        assert!(protocol.contains("raw_capture_depth=2"));
        assert!(protocol.contains("raw_capture_capacity=2"));
        assert!(protocol.contains("raw_capture_dropped=1"));

        let mut raw = Vec::new();
        assert_eq!(adapter.drain_raw_messages(&mut raw), 2);
        assert_eq!(adapter.raw_capture_len(), 0);
        assert!(raw[0].contains("\"id\":2"));
        assert!(raw[1].contains("\"id\":3"));

        adapter.set_raw_capture_capacity(0);
        assert_eq!(adapter.raw_capture_capacity(), 0);
    }

    #[test]
    fn fixture_replay_uses_live_parser_with_deterministic_receive_time() {
        let fixtures = [
            r#"{"e":"aggTrade","E":1710000000123,"s":"BTCUSDT","a":1,"p":"66107.98000000","q":"0.01200000","f":1,"l":1,"T":1710000000001,"m":true,"M":true}"#,
            r#"{"e":"depthUpdate","E":1710000000124,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.97","1.99161"]],"a":[["66107.98","1.83166"]]}"#,
        ];
        let mut first = BinanceAdapter::from_config(&cfg("mock://binance"))
            .expect("cfg")
            .with_raw_capture_capacity(4);
        let mut second = BinanceAdapter::from_config(&cfg("mock://binance")).expect("cfg");
        let mut out_first = Vec::new();
        let mut out_second = Vec::new();

        assert_eq!(first.replay_raw_messages(&fixtures, &mut out_first), 3);
        assert_eq!(second.replay_raw_messages(&fixtures, &mut out_second), 3);

        assert_eq!(format!("{out_first:?}"), format!("{out_second:?}"));
        assert!(matches!(out_first[0], RawEvent::Trade(_)));
        assert!(out_first[1..]
            .iter()
            .all(|event| matches!(event, RawEvent::Book(_))));
        for event in &out_first {
            match event {
                RawEvent::Trade(trade) => assert_eq!(trade.ts_recv_ns, REPLAY_RECV_TS_NS),
                RawEvent::Book(book) => assert_eq!(book.ts_recv_ns, REPLAY_RECV_TS_NS),
            }
        }
        assert_eq!(first.raw_capture_len(), 2);
        assert_eq!(first.raw_capture_dropped(), 0);
        assert!(first
            .health()
            .protocol_info
            .unwrap_or_default()
            .contains("parse_latency_samples=2"));
    }

    #[test]
    fn live_mode_drops_duplicate_depth_updates() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).expect("cfg");
        adapter.connect().expect("connect");
        let symbol = SymbolId {
            venue: "BINANCE".to_string(),
            symbol: "BTCUSDT".to_string(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol,
                depth_levels: 5,
            })
            .expect("sub");

        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"e":"depthUpdate","E":1710000000123,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.97","1.99161"]],"a":[]}"#);
            ws.inject_text(r#"{"e":"depthUpdate","E":1710000000124,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.96","2.00000"]],"a":[]}"#);
        }

        let mut out = Vec::new();
        adapter.poll(&mut out).expect("poll");
        let protocol = adapter.health().protocol_info.unwrap_or_default();

        assert_eq!(
            out.iter()
                .filter(|event| matches!(event, RawEvent::Book(_)))
                .count(),
            1
        );
        assert!(protocol.contains("duplicate_depth_updates=1"));
        assert!(protocol.contains("gap_count=0"));
    }

    #[test]
    fn live_mode_detects_depth_update_gap_from_previous_update_id() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).expect("cfg");
        adapter.connect().expect("connect");
        let symbol = SymbolId {
            venue: "BINANCE".to_string(),
            symbol: "BTCUSDT".to_string(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol,
                depth_levels: 5,
            })
            .expect("sub");

        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"e":"depthUpdate","E":1710000000123,"s":"BTCUSDT","U":157,"u":160,"b":[["66107.97","1.99161"]],"a":[]}"#);
            ws.inject_text(r#"{"e":"depthUpdate","E":1710000000124,"s":"BTCUSDT","U":170,"u":175,"pu":169,"b":[["66107.96","2.00000"]],"a":[]}"#);
        }

        let mut out = Vec::new();
        adapter.poll(&mut out).expect("poll");
        let health = adapter.health();
        let protocol = health.protocol_info.unwrap_or_default();

        assert!(health.degraded);
        assert!(adapter.next_reconnect_at.is_some());
        assert!(protocol.contains("gap_count=1"));
        assert!(protocol.contains("snapshot_rebuild_count=1"));
        assert!(adapter
            .last_error
            .as_deref()
            .unwrap_or_default()
            .contains("binance depth gap"));
        assert_eq!(
            out.iter()
                .filter(|event| matches!(event, RawEvent::Book(_)))
                .count(),
            1
        );
    }

    #[test]
    fn depth_state_accepts_contiguous_previous_update_id() {
        let mut state = BinanceDepthState::default();

        assert_eq!(state.classify(157, 160, None), BinanceDepthDecision::Apply);
        assert_eq!(
            state.classify(161, 165, Some(160)),
            BinanceDepthDecision::Apply
        );
        assert_eq!(
            state.classify(164, 166, None),
            BinanceDepthDecision::ApplyOutOfOrder
        );
        assert_eq!(
            state.classify(161, 165, Some(160)),
            BinanceDepthDecision::Duplicate
        );
        assert_eq!(
            state.classify(180, 185, Some(179)),
            BinanceDepthDecision::Gap
        );
    }

    #[test]
    fn market_data_timeout_marks_live_path_degraded() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).expect("cfg");
        adapter.connect().expect("connect");
        adapter.subscribed.insert(
            SymbolId {
                venue: "BINANCE".to_string(),
                symbol: "BTCUSDT".to_string(),
            },
            5,
        );
        adapter.last_market_data_at = Some(Instant::now() - Duration::from_secs(20));
        adapter.last_message_at = adapter.last_market_data_at;

        let mut out = Vec::new();
        let err = adapter
            .poll(&mut out)
            .expect_err("timeout should disconnect");
        assert!(matches!(err, AdapterError::Disconnected));
        assert!(adapter.health().degraded);
        assert!(adapter.next_reconnect_at.is_some());
        assert!(adapter
            .health()
            .protocol_info
            .unwrap_or_default()
            .contains("reconnect_delay_ms="));
    }

    #[test]
    fn reconnect_delay_uses_bounded_deterministic_jitter() {
        let first = reconnect_delay_ms(1, 42);
        let again = reconnect_delay_ms(1, 42);
        let different_salt = reconnect_delay_ms(1, 43);
        let capped = reconnect_delay_ms(99, 42);

        assert_eq!(first, again);
        assert!((500..=624).contains(&first));
        assert!((500..=624).contains(&different_salt));
        assert_eq!(capped, 5_000);
    }

    #[test]
    fn live_disconnect_schedules_and_recovers_with_reconnect() {
        let mut adapter = BinanceAdapter::from_config(&cfg("ws://test.live/ws")).expect("cfg");
        adapter.connect().expect("connect");
        let symbol = SymbolId {
            venue: "BINANCE".to_string(),
            symbol: "BTCUSDT".to_string(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 5,
            })
            .expect("sub");

        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.force_disconnect();
        }
        let mut out = Vec::new();
        let err = adapter
            .poll(&mut out)
            .expect_err("disconnect should surface");
        assert!(matches!(err, AdapterError::Disconnected));
        assert!(adapter.next_reconnect_at.is_some());

        adapter.next_reconnect_at = Some(Instant::now());
        adapter.poll(&mut out).expect("reconnect poll");
        assert!(adapter.health().connected);

        if let BinanceTransport::Live(ws) = &mut adapter.transport {
            ws.inject_text(r#"{"e":"aggTrade","E":1710000000123,"s":"BTCUSDT","a":1,"p":"66107.98000000","q":"0.01200000","f":1,"l":1,"T":1710000000001,"m":true,"M":true}"#);
        }
        let mut recovered = Vec::new();
        let n = adapter.poll(&mut recovered).expect("post reconnect poll");
        assert!(n > 0);
        assert!(recovered.iter().any(|ev| matches!(ev, RawEvent::Trade(_))));
    }
}
