//! CQG market-data adapter assembled from protocol, transport, and state modules.
//!
//! The parent module owns the provider lifecycle and coordinates logon, subscription commands,
//! incoming messages, sequence tracking, and event polling. Sibling modules isolate protobuf wire
//! values, WebSocket transport, configuration, field mapping, metrics, session transitions,
//! subscription queue bounds, and per-contract book sequencing.

mod book;
mod config;
mod mapper;
mod metrics;
mod proto;
mod session;
mod subscription_queue;
mod transport;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use book::{BookSequencer, SequenceStatus};
pub use config::CqgConfig;
use mapper::map_inbound_to_raw;
use metrics::CqgMetrics;
use proto::{
    decode_inbound, encode_inbound_for_test, encode_outbound, pb_schema_version, wire_mode,
    CqgInbound, CqgOutbound,
};
use session::{CqgSession, CqgSessionState};
use subscription_queue::{CqgSubscriptionQueue, PendingSubscriptionCommand};
use transport::{CqgTransport, MockTransport, WsProtobufTransport};

use crate::{
    AdapterConfig, AdapterConnectionState, AdapterError, AdapterHealth, AdapterOperationalStatus,
    AdapterResult, AdapterRuntimeMode, MarketDataAdapter, RawEvent, SubscribeReq,
};

const MAX_SUBSCRIPTION_COMMANDS_PER_POLL: usize = 16;

/// CQG adapter implementation with session/reconnect/heartbeat supervision.
pub struct CqgAdapter {
    cfg: CqgConfig,
    session: CqgSession,
    transport: Box<dyn CqgTransport>,
    sequencer: BookSequencer,
    metrics: CqgMetrics,
    queue: VecDeque<RawEvent>,
    /// Coalesced control commands waiting for transport admission, at most one per symbol.
    pending_subscription_commands: CqgSubscriptionQueue,
    degraded: bool,
    last_error: Option<String>,
    reconnect_attempt: u32,
    next_reconnect_at: Option<Instant>,
    last_heartbeat_at: Option<Instant>,
    last_ping_at: Option<Instant>,
    healthy_since: Option<Instant>,
}

impl CqgAdapter {
    /// Creates a CQG adapter and validates runtime-safe configuration.
    pub fn from_config(cfg: &AdapterConfig) -> AdapterResult<Self> {
        let cfg = CqgConfig::from_adapter_config(cfg)?;
        cfg.validate_runtime()?;

        let transport: Box<dyn CqgTransport> = if cfg.endpoint.starts_with("mock://") {
            Box::new(MockTransport::default())
        } else {
            Box::new(WsProtobufTransport::new(cfg.endpoint.clone()))
        };

        Ok(Self {
            cfg,
            session: CqgSession::new(),
            transport,
            sequencer: BookSequencer::default(),
            metrics: CqgMetrics::default(),
            queue: VecDeque::new(),
            pending_subscription_commands: CqgSubscriptionQueue::default(),
            degraded: false,
            last_error: None,
            reconnect_attempt: 0,
            next_reconnect_at: None,
            last_heartbeat_at: None,
            last_ping_at: None,
            healthy_since: None,
        })
    }

    fn process_inbound(&mut self, msg: CqgInbound) {
        match msg {
            CqgInbound::LogonResult { success, message } => {
                if success {
                    self.metrics.logon_success += 1;
                    self.healthy_since = None;
                    if self.session.requested_depth.is_empty() {
                        self.session.set_state(CqgSessionState::Streaming);
                        self.healthy_since = Some(Instant::now());
                    } else {
                        self.session.set_state(CqgSessionState::ResolvingSymbols);
                        self.replay_subscriptions();
                    }
                } else {
                    self.metrics.logon_reject += 1;
                    self.degraded = true;
                    self.last_error = Some(message);
                    self.session.set_state(CqgSessionState::Degraded);
                }
            }
            CqgInbound::SymbolResolution {
                request_id,
                contract_id,
                ..
            } => {
                if let Some((_symbol, depth)) =
                    self.session.on_symbol_resolved(request_id, contract_id)
                {
                    self.metrics.symbol_resolve_success += 1;
                    self.session.set_state(CqgSessionState::Subscribing);
                    if self
                        .queue_market_data_subscription(&_symbol, contract_id, depth)
                        .is_err()
                    {
                        self.metrics.md_subscribe_fail += 1;
                        self.degraded = true;
                        self.last_error = Some("cqg subscribe send failure".to_string());
                    }
                } else {
                    self.metrics.symbol_resolve_fail += 1;
                }
            }
            CqgInbound::SubscriptionAck {
                request_id,
                contract_id,
                accepted,
            } => {
                if let Some((_symbol, expected_contract)) =
                    self.session.on_subscription_ack(request_id)
                {
                    if accepted {
                        if expected_contract != contract_id {
                            self.metrics.md_subscribe_ack_mismatch += 1;
                            self.degraded = true;
                            self.healthy_since = None;
                            self.last_error =
                                Some("cqg subscription ack contract mismatch".to_string());
                            self.session.set_state(CqgSessionState::Degraded);
                            return;
                        }
                        self.metrics.md_subscribe_success += 1;
                        if !self.has_pending_work() {
                            self.session.set_state(CqgSessionState::Streaming);
                            self.healthy_since = Some(Instant::now());
                        }
                    } else {
                        self.metrics.md_subscribe_fail += 1;
                        self.degraded = true;
                        self.last_error = Some("cqg subscription rejected".to_string());
                        self.session.set_state(CqgSessionState::Degraded);
                    }
                } else {
                    self.metrics.decode_errors += 1;
                }
            }
            CqgInbound::MarketDataIncremental {
                contract_id,
                sequence,
                price,
                size,
                level,
                is_bid,
                is_delete,
                ..
            } => {
                match self.sequencer.apply_sequence(contract_id, sequence) {
                    SequenceStatus::Ok => {}
                    SequenceStatus::OutOfOrder => {
                        self.degraded = true;
                        self.healthy_since = None;
                        self.last_error = Some("cqg out-of-order update".to_string());
                    }
                    SequenceStatus::Gap { .. } => {
                        self.metrics.sequence_gaps += 1;
                        self.degraded = true;
                        self.healthy_since = None;
                        self.last_error = Some("cqg sequence gap detected".to_string());
                        self.session.set_state(CqgSessionState::Degraded);
                    }
                }
                if let Some(symbol) = self.symbol_for_contract(contract_id) {
                    if let Some(event) = map_inbound_to_raw(
                        &symbol,
                        &CqgInbound::MarketDataIncremental {
                            contract_id,
                            sequence,
                            price,
                            size,
                            level,
                            is_bid,
                            is_delete,
                        },
                    ) {
                        self.queue.push_back(event);
                    }
                }
            }
            CqgInbound::TradeUpdate { contract_id, .. } => {
                if let Some(symbol) = self.symbol_for_contract(contract_id) {
                    if let Some(event) = map_inbound_to_raw(&symbol, &msg) {
                        self.queue.push_back(event);
                    }
                }
            }
            CqgInbound::Reject { reason, .. } => {
                self.degraded = true;
                self.healthy_since = None;
                self.last_error = Some(reason);
                self.session.set_state(CqgSessionState::Degraded);
            }
            CqgInbound::Heartbeat => {
                self.last_heartbeat_at = Some(Instant::now());
            }
        }
    }

    fn drain_transport(&mut self, command_budget: &mut usize) {
        loop {
            match self.transport.recv_next_frame() {
                Ok(Some(frame)) => match decode_inbound(&frame) {
                    Ok(msg) => {
                        self.process_inbound(msg);
                        self.flush_pending_subscription_commands(command_budget);
                    }
                    Err(err) => {
                        self.metrics.decode_errors += 1;
                        self.degraded = true;
                        self.last_error = Some(format!("decode error: {err}"));
                    }
                },
                Ok(None) => break,
                Err(err) => {
                    self.degraded = true;
                    self.last_error = Some(err.to_string());
                    self.session.set_state(CqgSessionState::BackoffWait);
                    self.schedule_reconnect();
                    break;
                }
            }
        }
    }

    fn schedule_reconnect(&mut self) {
        self.reconnect_attempt = self.reconnect_attempt.saturating_add(1);
        self.metrics.reconnect_count = self.metrics.reconnect_count.saturating_add(1);
        let exp = self.reconnect_attempt.min(8);
        let base = self.cfg.reconnect_min_ms.max(1);
        let max = self.cfg.reconnect_max_ms.max(base);
        let delay_ms = (base.saturating_mul(1u64 << exp)).min(max);
        self.next_reconnect_at = Some(Instant::now() + Duration::from_millis(delay_ms));
    }

    fn should_reconnect_now(&self) -> bool {
        matches!(
            self.session.state(),
            CqgSessionState::BackoffWait | CqgSessionState::Disconnected
        ) && self
            .next_reconnect_at
            .map(|t| Instant::now() >= t)
            .unwrap_or(true)
    }

    fn reconnect_if_due(&mut self, command_budget: &mut usize) {
        if !self.should_reconnect_now() {
            return;
        }
        self.session.clear_transient();
        self.pending_subscription_commands.clear();
        self.session.set_state(CqgSessionState::Connecting);
        if self.transport.connect().is_ok() && self.transport.is_connected() {
            self.session.set_state(CqgSessionState::LogonPending);
            if let Err(error) = self
                .transport
                .send_frame(encode_outbound(&CqgOutbound::Logon))
            {
                self.degraded = true;
                self.last_error = Some(error.to_string());
                self.transport.force_disconnect();
                self.session.set_state(CqgSessionState::BackoffWait);
                self.schedule_reconnect();
                return;
            }
            if self.is_mock_mode() {
                self.transport.inject_test_frame(encode_inbound_for_test(
                    &CqgInbound::LogonResult {
                        success: true,
                        message: "reconnected".to_string(),
                    },
                ));
            }
            self.drain_transport(command_budget);
            self.reconnect_attempt = 0;
            self.next_reconnect_at = None;
            self.degraded = true;
            self.last_error = Some("cqg reconnect warming".to_string());
            self.healthy_since = None;
            self.last_heartbeat_at = Some(Instant::now());
            self.last_ping_at = None;
        } else {
            self.metrics.ws_connect_failures += 1;
            self.session.set_state(CqgSessionState::BackoffWait);
            self.schedule_reconnect();
        }
    }

    fn symbol_for_contract(&self, contract_id: i64) -> Option<of_core::SymbolId> {
        self.session
            .symbol_to_contract
            .iter()
            .find_map(|(symbol, cid)| {
                if *cid == contract_id {
                    Some(symbol.clone())
                } else {
                    None
                }
            })
    }

    fn is_mock_mode(&self) -> bool {
        self.cfg.endpoint.starts_with("mock://")
    }

    fn is_waiting_for_logon(&self) -> bool {
        matches!(
            self.session.state(),
            CqgSessionState::Connecting
                | CqgSessionState::LogonPending
                | CqgSessionState::Disconnected
                | CqgSessionState::BackoffWait
        )
    }

    fn replay_subscriptions(&mut self) {
        self.pending_subscription_commands.clear();
        let mut requested: Vec<(of_core::SymbolId, u16)> = self
            .session
            .requested_depth
            .iter()
            .map(|(s, d)| (s.clone(), *d))
            .collect();
        requested.sort_by(|(left, _), (right, _)| {
            left.venue
                .cmp(&right.venue)
                .then_with(|| left.symbol.cmp(&right.symbol))
        });

        for (symbol, depth) in requested {
            if let Err(error) = self.queue_symbol_resolution(&symbol, depth, false) {
                self.degraded = true;
                self.last_error = Some(error.to_string());
            }
        }
    }

    fn queue_symbol_resolution(
        &mut self,
        symbol: &of_core::SymbolId,
        depth: u16,
        seed_mock_trade: bool,
    ) -> AdapterResult<()> {
        let request_id = self.session.next_request_id();
        self.pending_subscription_commands.queue_symbol_resolution(
            request_id,
            symbol,
            depth,
            seed_mock_trade,
        )
    }

    fn queue_market_data_subscription(
        &mut self,
        symbol: &of_core::SymbolId,
        contract_id: i64,
        depth: u16,
    ) -> AdapterResult<()> {
        let request_id = self.session.next_request_id();
        self.pending_subscription_commands
            .queue_market_data_subscription(request_id, symbol, contract_id, depth)
    }

    fn flush_pending_subscription_commands(&mut self, command_budget: &mut usize) {
        if *command_budget == 0 || self.is_waiting_for_logon() {
            return;
        }
        while *command_budget > 0
            && self.session.in_flight_request_count() < self.cfg.max_inflight_requests as usize
        {
            let Some(frame) = self
                .pending_subscription_commands
                .front()
                .map(|command| command.frame().to_vec())
            else {
                break;
            };
            if let Err(error) = self.transport.send_frame(frame) {
                self.degraded = true;
                self.healthy_since = None;
                self.last_error = Some(error.to_string());
                if !self.transport.is_connected() {
                    self.session.set_state(CqgSessionState::BackoffWait);
                    if self.next_reconnect_at.is_none() {
                        self.schedule_reconnect();
                    }
                }
                break;
            }

            let Some(command) = self.pending_subscription_commands.pop_front() else {
                break;
            };
            match command {
                PendingSubscriptionCommand::Resolve {
                    request_id,
                    symbol,
                    depth,
                    seed_mock_trade,
                    ..
                } => {
                    self.session
                        .track_symbol_resolution(request_id, symbol.clone(), depth);
                    if self.is_mock_mode() {
                        let contract_id = request_id as i64 + 10_000;
                        self.transport.inject_test_frame(encode_inbound_for_test(
                            &CqgInbound::SymbolResolution {
                                request_id,
                                contract_id,
                                symbol: symbol.symbol.clone(),
                            },
                        ));
                        if seed_mock_trade {
                            self.transport.inject_test_frame(encode_inbound_for_test(
                                &CqgInbound::TradeUpdate {
                                    contract_id,
                                    sequence: 1,
                                    price: 500_000,
                                    size: 1,
                                    aggressor_is_buy: true,
                                },
                            ));
                        }
                    }
                }
                PendingSubscriptionCommand::MarketData {
                    request_id,
                    symbol,
                    contract_id,
                    ..
                } => {
                    self.session
                        .queue_subscription_ack(request_id, symbol.clone(), contract_id);
                    if self.is_mock_mode() {
                        self.transport.inject_test_frame(encode_inbound_for_test(
                            &CqgInbound::SubscriptionAck {
                                request_id,
                                contract_id,
                                accepted: true,
                            },
                        ));
                    }
                }
            }
            *command_budget -= 1;
        }

        if !self.has_pending_work() {
            self.session.set_state(CqgSessionState::Streaming);
            self.healthy_since.get_or_insert_with(Instant::now);
        }
    }

    fn has_pending_work(&self) -> bool {
        self.session.has_pending_work() || !self.pending_subscription_commands.is_empty()
    }

    fn maybe_send_ping(&mut self) {
        let now = Instant::now();
        let should_ping = self
            .last_ping_at
            .map(|t| now.duration_since(t) >= Duration::from_secs(self.cfg.ping_interval_secs))
            .unwrap_or(true);
        if should_ping {
            match self
                .transport
                .send_frame(encode_outbound(&CqgOutbound::Ping))
            {
                Ok(()) => self.last_ping_at = Some(now),
                Err(error) => {
                    self.degraded = true;
                    self.last_error = Some(error.to_string());
                }
            }
        }
    }

    fn check_heartbeat_timeout(&mut self) {
        if self.session.state() != CqgSessionState::Streaming {
            return;
        }
        let now = Instant::now();
        let hb = self.last_heartbeat_at.unwrap_or(now);
        if now.duration_since(hb) > Duration::from_secs(self.cfg.heartbeat_timeout_secs) {
            self.degraded = true;
            self.healthy_since = None;
            self.last_error = Some("cqg heartbeat timeout".to_string());
            self.session.set_state(CqgSessionState::BackoffWait);
            let _ = self
                .transport
                .send_frame(encode_outbound(&CqgOutbound::Logoff));
            self.transport.force_disconnect();
            if self.next_reconnect_at.is_none() {
                self.schedule_reconnect();
            }
        }
    }

    fn maybe_clear_degraded(&mut self) {
        if !self.degraded || self.session.state() != CqgSessionState::Streaming {
            return;
        }
        let now = Instant::now();
        let since = self.healthy_since.get_or_insert(now);
        if now.duration_since(*since) >= Duration::from_secs(3) {
            self.degraded = false;
            self.last_error = None;
        }
    }
}

impl std::fmt::Debug for CqgAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CqgAdapter")
            .field("cfg", &self.cfg)
            .field("session_state", &self.session.state())
            .field("metrics", &self.metrics)
            .field("degraded", &self.degraded)
            .field("last_error", &self.last_error)
            .finish()
    }
}

impl MarketDataAdapter for CqgAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        self.metrics.ws_connect_attempts += 1;
        self.session.set_state(CqgSessionState::Connecting);
        self.transport.connect()?;

        if !self.transport.is_connected() {
            self.metrics.ws_connect_failures += 1;
            self.last_error = Some("cqg transport failed to connect".to_string());
            return Err(AdapterError::Disconnected);
        }

        self.session.set_state(CqgSessionState::LogonPending);
        self.transport
            .send_frame(encode_outbound(&CqgOutbound::Logon))?;

        // Mock transport path seeds deterministic handshake frame.
        if self.is_mock_mode() {
            self.transport
                .inject_test_frame(encode_inbound_for_test(&CqgInbound::LogonResult {
                    success: true,
                    message: "ok".to_string(),
                }));
        }
        let mut command_budget = MAX_SUBSCRIPTION_COMMANDS_PER_POLL;
        self.drain_transport(&mut command_budget);
        self.reconnect_attempt = 0;
        self.next_reconnect_at = None;
        self.last_heartbeat_at = Some(Instant::now());
        self.last_ping_at = None;
        self.healthy_since = None;

        Ok(())
    }

    fn subscribe(&mut self, req: SubscribeReq) -> AdapterResult<()> {
        if !self.transport.is_connected() {
            return Err(AdapterError::Disconnected);
        }

        let mut command_budget = MAX_SUBSCRIPTION_COMMANDS_PER_POLL;
        if req.depth_levels == 0 {
            let contract_id = self.session.symbol_to_contract.get(&req.symbol).copied();
            self.pending_subscription_commands
                .remove_symbol(&req.symbol);
            self.session.remove_symbol(&req.symbol);
            if let Some(contract_id) = contract_id {
                if !self.is_waiting_for_logon() {
                    self.session.set_state(CqgSessionState::Subscribing);
                }
                self.queue_market_data_subscription(&req.symbol, contract_id, 0)?;
                self.flush_pending_subscription_commands(&mut command_budget);
            }
            self.drain_transport(&mut command_budget);
            if !self.has_pending_work() {
                self.session.set_state(CqgSessionState::Streaming);
            }
            return Ok(());
        }

        if let Some(contract_id) = self.session.symbol_to_contract.get(&req.symbol).copied() {
            self.pending_subscription_commands
                .remove_symbol(&req.symbol);
            self.session
                .upsert_requested_depth(req.symbol.clone(), req.depth_levels);
            if !self.is_waiting_for_logon() {
                self.session.set_state(CqgSessionState::Subscribing);
            }
            self.queue_market_data_subscription(&req.symbol, contract_id, req.depth_levels)?;
            self.flush_pending_subscription_commands(&mut command_budget);
            self.drain_transport(&mut command_budget);
            return Ok(());
        }

        if !self.is_waiting_for_logon() {
            self.session.set_state(CqgSessionState::ResolvingSymbols);
        }
        if !self.session.has_pending_symbol_resolution(&req.symbol) {
            self.queue_symbol_resolution(&req.symbol, req.depth_levels, true)?;
        }
        self.session
            .upsert_requested_depth(req.symbol.clone(), req.depth_levels);
        self.flush_pending_subscription_commands(&mut command_budget);
        self.drain_transport(&mut command_budget);

        Ok(())
    }

    fn unsubscribe(&mut self, symbol: of_core::SymbolId) -> AdapterResult<()> {
        self.subscribe(SubscribeReq {
            symbol,
            depth_levels: 0,
        })
    }

    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        let mut command_budget = MAX_SUBSCRIPTION_COMMANDS_PER_POLL;
        if !self.transport.is_connected() {
            self.degraded = true;
            self.last_error = Some("transport disconnected".to_string());
            self.session.set_state(CqgSessionState::BackoffWait);
            if self.next_reconnect_at.is_none() {
                self.schedule_reconnect();
            }
            self.reconnect_if_due(&mut command_budget);
            if !self.transport.is_connected() {
                return Err(AdapterError::Disconnected);
            }
        }

        self.reconnect_if_due(&mut command_budget);
        self.flush_pending_subscription_commands(&mut command_budget);
        self.maybe_send_ping();
        self.check_heartbeat_timeout();
        self.reconnect_if_due(&mut command_budget);
        self.drain_transport(&mut command_budget);
        self.maybe_clear_degraded();

        let n = self.queue.len();
        out.extend(self.queue.drain(..));
        Ok(n)
    }

    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: self.transport.is_connected(),
            degraded: self.degraded,
            last_error: self.last_error.clone(),
            protocol_info: Some(format!(
                "provider=cqg;wire={};cqg_pb_schema_version={}",
                wire_mode(),
                pb_schema_version()
            )),
        }
    }

    fn operational_status(&self) -> AdapterOperationalStatus {
        let state = match self.session.state() {
            CqgSessionState::Disconnected => AdapterConnectionState::Disconnected,
            CqgSessionState::Connecting
            | CqgSessionState::LogonPending
            | CqgSessionState::ResolvingSymbols
            | CqgSessionState::Subscribing => AdapterConnectionState::Connecting,
            CqgSessionState::Streaming => AdapterConnectionState::Streaming,
            CqgSessionState::Degraded => AdapterConnectionState::Reconnecting,
            CqgSessionState::BackoffWait => AdapterConnectionState::Backoff,
        };
        let mode = if self.is_mock_mode() {
            AdapterRuntimeMode::Mock
        } else {
            AdapterRuntimeMode::Live
        };
        let last_heartbeat_age_ms = self
            .last_heartbeat_at
            .map(|at| at.elapsed().as_millis() as u64);
        let stale = !self.is_mock_mode()
            && self.session.state() == CqgSessionState::Streaming
            && !self.session.requested_depth.is_empty()
            && last_heartbeat_age_ms
                .is_some_and(|age| age > self.cfg.heartbeat_timeout_secs.saturating_mul(1_000));

        AdapterOperationalStatus::new(mode, state)
            .with_endpoint(Some(&self.cfg.endpoint))
            .with_app_name(Some(&self.cfg.client_id))
            .with_reconnect_attempt(self.reconnect_attempt)
            .with_subscribed_symbols(self.session.requested_depth.keys().cloned())
            .with_queue(self.queue.len(), None)
            .with_loss_counters(0, self.metrics.sequence_gaps)
            .with_stale(stale)
            .with_activity_ages(last_heartbeat_age_ms, last_heartbeat_age_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdapterConfig, CredentialsRef, ProviderKind, MAX_OUTBOUND_MESSAGE_BYTES};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    #[derive(Debug)]
    struct PausableTransport {
        connected: bool,
        accepting: Arc<AtomicBool>,
        sent_frames: Arc<Mutex<Vec<Vec<u8>>>>,
        received_frames: VecDeque<Vec<u8>>,
    }

    impl CqgTransport for PausableTransport {
        fn connect(&mut self) -> AdapterResult<()> {
            self.connected = true;
            Ok(())
        }

        fn send_frame(&mut self, frame: Vec<u8>) -> AdapterResult<()> {
            if !self.accepting.load(Ordering::Acquire) {
                return Err(AdapterError::Other("test outbound queue full".to_string()));
            }
            self.sent_frames
                .lock()
                .expect("sent frame lock")
                .push(frame);
            Ok(())
        }

        fn recv_next_frame(&mut self) -> AdapterResult<Option<Vec<u8>>> {
            Ok(self.received_frames.pop_front())
        }

        fn is_connected(&self) -> bool {
            self.connected
        }

        fn inject_test_frame(&mut self, frame: Vec<u8>) {
            self.received_frames.push_back(frame);
        }

        fn force_disconnect(&mut self) {
            self.connected = false;
        }
    }

    fn cfg(endpoint: &str) -> AdapterConfig {
        std::env::set_var("CQG_TEST_USER", "demo_user");
        std::env::set_var("CQG_TEST_PASS", "demo_pass");
        AdapterConfig {
            provider: ProviderKind::Cqg,
            credentials: Some(CredentialsRef {
                key_id_env: "CQG_TEST_USER".to_string(),
                secret_env: "CQG_TEST_PASS".to_string(),
            }),
            endpoint: Some(endpoint.to_string()),
            app_name: Some("orderflow-tests".to_string()),
        }
    }

    #[test]
    fn connects_and_subscribes() {
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");

        adapter
            .subscribe(SubscribeReq {
                symbol: of_core::SymbolId {
                    venue: "CME".to_string(),
                    symbol: "ESM6".to_string(),
                },
                depth_levels: 10,
            })
            .expect("subscribe");

        let mut out = Vec::new();
        let n = adapter.poll(&mut out).expect("poll ok");
        assert!(n > 0);
        assert!(adapter.health().connected);
    }

    #[test]
    fn cqg_subscription_commands_are_retried_after_transport_backpressure() {
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        let accepting = Arc::new(AtomicBool::new(true));
        let sent_frames = Arc::new(Mutex::new(Vec::new()));
        adapter.transport = Box::new(PausableTransport {
            connected: false,
            accepting: accepting.clone(),
            sent_frames: sent_frames.clone(),
            received_frames: VecDeque::new(),
        });
        adapter.connect().expect("connect");
        adapter.last_ping_at = Some(Instant::now());
        accepting.store(false, Ordering::Release);

        let symbols: Vec<_> = (0..70)
            .map(|index| of_core::SymbolId {
                venue: "CME".to_string(),
                symbol: format!("ESM{index}"),
            })
            .collect();
        for symbol in &symbols {
            adapter
                .subscribe(SubscribeReq {
                    symbol: symbol.clone(),
                    depth_levels: 10,
                })
                .expect("subscription is retained while transport is backpressured");
        }
        adapter
            .subscribe(SubscribeReq {
                symbol: symbols[0].clone(),
                depth_levels: 5,
            })
            .expect("coalesce a queued depth change");
        assert_eq!(adapter.pending_subscription_commands.len(), symbols.len());
        assert_eq!(adapter.session.requested_depth.get(&symbols[0]), Some(&5));
        assert!(adapter.health().degraded);

        accepting.store(true, Ordering::Release);
        let mut out = Vec::new();
        for _ in 0..12 {
            let sent_before = sent_frames.lock().expect("sent frame lock").len();
            adapter.poll(&mut out).expect("poll");
            let sent_after = sent_frames.lock().expect("sent frame lock").len();
            assert!(
                sent_after - sent_before <= MAX_SUBSCRIPTION_COMMANDS_PER_POLL,
                "poll sent {} subscription commands",
                sent_after - sent_before
            );
            if adapter.pending_subscription_commands.is_empty()
                && adapter.session.in_flight_request_count() == 0
            {
                break;
            }
        }

        assert!(adapter.pending_subscription_commands.is_empty());
        assert_eq!(adapter.session.in_flight_request_count(), 0);
        assert!(symbols
            .iter()
            .all(|symbol| adapter.session.symbol_to_contract.contains_key(symbol)));
        assert_eq!(adapter.metrics.md_subscribe_success as usize, symbols.len());
        assert_eq!(sent_frames.lock().expect("sent frame lock").len(), 141);
    }

    #[test]
    fn cqg_rejects_an_oversized_symbol_without_mutating_subscription_state() {
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "S".repeat(MAX_OUTBOUND_MESSAGE_BYTES + 1),
        };

        assert!(adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .is_err());
        assert!(!adapter.session.requested_depth.contains_key(&symbol));
        assert!(adapter.pending_subscription_commands.is_empty());
    }

    #[test]
    fn cqg_defers_subscription_frames_until_logon_succeeds() {
        let mut adapter =
            CqgAdapter::from_config(&cfg("wss://cqg.example/feed")).expect("cfg valid");
        let accepting = Arc::new(AtomicBool::new(true));
        let sent_frames = Arc::new(Mutex::new(Vec::new()));
        adapter.transport = Box::new(PausableTransport {
            connected: false,
            accepting,
            sent_frames: sent_frames.clone(),
            received_frames: VecDeque::new(),
        });
        adapter.connect().expect("transport connect");
        adapter.last_ping_at = Some(Instant::now());

        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .expect("retain subscription while logon is pending");
        assert_eq!(adapter.session.state(), CqgSessionState::LogonPending);
        assert_eq!(sent_frames.lock().expect("sent frame lock").len(), 1);

        adapter
            .transport
            .inject_test_frame(encode_inbound_for_test(&CqgInbound::LogonResult {
                success: true,
                message: "accepted".to_string(),
            }));
        let mut out = Vec::new();
        adapter.poll(&mut out).expect("process logon response");

        assert_eq!(adapter.session.state(), CqgSessionState::ResolvingSymbols);
        assert!(adapter.session.has_pending_symbol_resolution(&symbol));
        assert_eq!(sent_frames.lock().expect("sent frame lock").len(), 2);
    }

    #[test]
    fn live_boundary_connects_with_wss_endpoint() {
        let mut adapter =
            CqgAdapter::from_config(&cfg("wss://demoapi.cqg.com:443")).expect("cfg valid");
        adapter.connect().expect("connect");
        assert!(adapter.health().connected);
    }

    #[test]
    fn reconnects_after_disconnect() {
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: of_core::SymbolId {
                    venue: "CME".to_string(),
                    symbol: "ESM6".to_string(),
                },
                depth_levels: 10,
            })
            .expect("subscribe");
        adapter.transport.force_disconnect();
        adapter.next_reconnect_at = Some(Instant::now());

        let mut out = Vec::new();
        let _ = adapter.poll(&mut out);
        assert!(adapter.health().connected);
        assert_eq!(adapter.session.state(), CqgSessionState::Streaming);
    }

    #[test]
    fn subscription_ack_drives_streaming() {
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: of_core::SymbolId {
                    venue: "CME".to_string(),
                    symbol: "NQM6".to_string(),
                },
                depth_levels: 10,
            })
            .expect("subscribe");
        let mut out = Vec::new();
        let _ = adapter.poll(&mut out).expect("poll");
        assert_eq!(adapter.session.state(), CqgSessionState::Streaming);
    }

    #[test]
    fn heartbeat_timeout_transitions_to_backoff() {
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter.last_heartbeat_at =
            Some(Instant::now() - Duration::from_secs(adapter.cfg.heartbeat_timeout_secs + 1));

        let mut out = Vec::new();
        let _ = adapter.poll(&mut out);
        assert!(adapter.health().degraded);
    }

    #[test]
    fn health_exposes_wire_marker() {
        let adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        let info = adapter
            .health()
            .protocol_info
            .expect("protocol info should be set");
        assert!(info.contains("provider=cqg"));
        assert!(info.contains("cqg_pb_schema_version="));
    }

    #[test]
    fn operational_status_exposes_session_without_endpoint_secrets() {
        let mut adapter = CqgAdapter::from_config(&cfg(
            "wss://user:password@demoapi.cqg.test:443/private?token=secret",
        ))
        .expect("cfg valid");
        adapter.connect().expect("connect");

        let status = adapter.operational_status();
        assert_eq!(status.mode, AdapterRuntimeMode::Live);
        assert_eq!(status.connection_state, AdapterConnectionState::Connecting);
        assert_eq!(
            status.endpoint_redacted.as_deref(),
            Some("wss://demoapi.cqg.test:443")
        );
        assert_eq!(status.app_name.as_deref(), Some("orderflow-tests"));
        assert!(!status
            .endpoint_redacted
            .unwrap_or_default()
            .contains("password"));
    }

    #[test]
    fn level_change_reuses_existing_contract() {
        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");

        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .expect("subscribe 10");
        let resolved_once = adapter.metrics.symbol_resolve_success;

        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 5,
            })
            .expect("subscribe 5");

        assert_eq!(adapter.metrics.symbol_resolve_success, resolved_once);
        assert_eq!(
            adapter.session.requested_depth.get(&symbol).copied(),
            Some(5)
        );
        assert!(adapter.metrics.md_subscribe_success >= 2);
    }

    #[test]
    fn unsubscribe_depth_zero_removes_symbol_state() {
        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "NQM6".to_string(),
        };
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .expect("subscribe 10");
        assert!(adapter.session.symbol_to_contract.contains_key(&symbol));

        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 0,
            })
            .expect("unsubscribe");

        assert!(!adapter.session.requested_depth.contains_key(&symbol));
        assert!(!adapter.session.symbol_to_contract.contains_key(&symbol));
    }

    #[test]
    fn ack_contract_mismatch_marks_degraded() {
        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .expect("subscribe");

        let req_id = adapter.session.next_request_id();
        adapter
            .session
            .queue_subscription_ack(req_id, symbol, 12345);
        adapter.transport.inject_test_frame(encode_inbound_for_test(
            &CqgInbound::SubscriptionAck {
                request_id: req_id,
                contract_id: 99999,
                accepted: true,
            },
        ));
        let mut out = Vec::new();
        let _ = adapter.poll(&mut out).expect("poll");
        assert!(adapter.health().degraded);
        assert_eq!(adapter.metrics.md_subscribe_ack_mismatch, 1);
    }

    #[test]
    fn reconnect_preserves_latest_depth_request() {
        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "NQM6".to_string(),
        };
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .expect("subscribe 10");
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 5,
            })
            .expect("subscribe 5");

        adapter.transport.force_disconnect();
        adapter.next_reconnect_at = Some(Instant::now());
        let mut out = Vec::new();
        let _ = adapter.poll(&mut out);

        assert_eq!(
            adapter.session.requested_depth.get(&symbol).copied(),
            Some(5)
        );
        assert!(adapter.session.symbol_to_contract.contains_key(&symbol));
    }

    #[test]
    fn reconnect_does_not_restore_unsubscribed_symbol() {
        let symbol = of_core::SymbolId {
            venue: "CME".to_string(),
            symbol: "RTYM6".to_string(),
        };
        let mut adapter = CqgAdapter::from_config(&cfg("mock://cqg")).expect("cfg valid");
        adapter.connect().expect("connect");
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol.clone(),
                depth_levels: 10,
            })
            .expect("subscribe");
        adapter.unsubscribe(symbol.clone()).expect("unsubscribe");
        assert!(!adapter.session.requested_depth.contains_key(&symbol));

        adapter.transport.force_disconnect();
        adapter.next_reconnect_at = Some(Instant::now());
        let mut out = Vec::new();
        let _ = adapter.poll(&mut out);

        assert!(!adapter.session.requested_depth.contains_key(&symbol));
        assert!(!adapter.session.symbol_to_contract.contains_key(&symbol));
    }
}
