//! Atomic snapshot-plus-increment recovery, without a visible intermediate snapshot.
//!
//! Key declarations and helpers are `MAX_REPLAY_MESSAGES`, `MAX_REPLAY_BYTES`,
//! `BinanceDepthReplayMessage`, `check_deadline`. The file is grouped under
//! `crates/of_adapters/src/venues/binance/reconciled`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;

const MAX_REPLAY_MESSAGES: usize = 8192;
const MAX_REPLAY_BYTES: usize = 64 * 1024 * 1024;

/// Borrowed retained Spot diff-depth message with its original receive timestamp.
/// Construction does not parse input; the recovery transaction validates the whole batch.
/// Debug reports only length/timestamp, excluding payload text and symbol identifiers.
#[derive(Clone, Copy)]
pub struct BinanceDepthReplayMessage<'a> {
    payload: &'a str,
    ts_recv_ns: u64,
}
impl std::fmt::Debug for BinanceDepthReplayMessage<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BinanceDepthReplayMessage")
            .field("payload_bytes", &self.payload.len())
            .field("ts_recv_ns", &self.ts_recv_ns)
            .finish()
    }
}
impl<'a> BinanceDepthReplayMessage<'a> {
    /// Borrows an unchanged payload and its original receive time for later validation.
    pub fn new(payload: &'a str, ts_recv_ns: u64) -> Self {
        Self {
            payload,
            ts_recv_ns,
        }
    }
    /// Returns raw payload explicitly, without copying.
    pub fn payload(self) -> &'a str {
        self.payload
    }
    /// Returns the receive timestamp retained with this message.
    pub fn ts_recv_ns(self) -> u64 {
        self.ts_recv_ns
    }
}

impl BinanceAdapter {
    /// Atomically installs a supplied snapshot and replays retained diff-depth input.
    ///
    /// Messages belong to one active symbol and are supplied in original receive order.
    /// Covered updates are validated and skipped; every newer range must contain the
    /// next required ID. Raw and combined depth messages are accepted. Trades and
    /// foreign symbols are rejected. Original increment receive/exchange times are
    /// preserved; the snapshot receive time is used only while preparing its candidate.
    ///
    /// Returns `true` only after at least one bridging increment and complete replay
    /// have succeeded. Exactly one final rank projection publishes with the resulting
    /// book/sequence/readiness. `false` means the snapshot is valid but no bridging
    /// increment was present; nothing is published, including the snapshot itself.
    /// The host can retry with more retained input. Snapshot sequence cannot precede
    /// an already accepted book. The existing supplied-snapshot API is unchanged.
    ///
    /// Replay is capped at 8192 messages and 64 MiB aggregate JSON, including the
    /// snapshot; each payload also obeys the configured reconciliation byte cap.
    /// This transaction does not fetch HTTP, retain payloads or schedule recovery.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{AdapterConfig, MarketDataAdapter, ProviderKind, SubscribeReq};
    /// use of_adapters::binance::{BinanceAdapter, BinanceDepthReplayMessage};
    /// use of_core::SymbolId;
    /// let config = AdapterConfig { provider: ProviderKind::Binance,
    ///     endpoint: Some("mock://binance".into()), ..AdapterConfig::default() };
    /// let mut adapter = BinanceAdapter::from_config(&config)?;
    /// adapter.configure_depth_reconciliation(16, 4096, 64)?;
    /// adapter.connect()?;
    /// let symbol = SymbolId { venue: "BINANCE".into(), symbol: "BTCUSDT".into() };
    /// adapter.subscribe(SubscribeReq { symbol: symbol.clone(), depth_levels: 1 })?;
    /// let snapshot = r#"{"lastUpdateId":10,"bids":[["99","1"]],"asks":[["101","1"]]}"#;
    /// let delta = r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":11,"u":11,"b":[["99","2"]],"a":[]}"#;
    /// assert!(adapter.install_depth_snapshot_with_replay(&symbol, snapshot, 100,
    ///     &[BinanceDepthReplayMessage::new(delta, 200)])?);
    /// assert!(adapter.depth_reconciliation_ready(&symbol));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Configuration/subscription, byte/count, malformed/foreign input, snapshot,
    /// gap, level, timestamp or final queue-budget rejection preserves accepted
    /// book contents, readiness, sequence and queued events. No partial replay or
    /// intermediate snapshot is published. A corrected retry remains possible.
    pub fn install_depth_snapshot_with_replay(
        &mut self,
        symbol: &SymbolId,
        snapshot_payload: &str,
        snapshot_ts_recv_ns: u64,
        messages: &[BinanceDepthReplayMessage<'_>],
    ) -> Result<bool, BinanceDepthError> {
        self.install_depth_replay_before(
            symbol,
            snapshot_payload,
            snapshot_ts_recv_ns,
            messages,
            None,
        )
    }

    pub(in crate::binance) fn install_depth_replay_before(
        &mut self,
        symbol: &SymbolId,
        snapshot_payload: &str,
        snapshot_ts_recv_ns: u64,
        messages: &[BinanceDepthReplayMessage<'_>],
        deadline: Option<Instant>,
    ) -> Result<bool, BinanceDepthError> {
        check_deadline(deadline)?;
        let config = self
            .reconciled_depth
            .as_ref()
            .ok_or(BinanceDepthError::NotConfigured)?;
        let depth = *self
            .subscribed
            .get(symbol)
            .ok_or(BinanceDepthError::InvalidSubscription)? as usize;
        if messages.len() > MAX_REPLAY_MESSAGES || snapshot_payload.len() > MAX_REPLAY_BYTES {
            return Err(BinanceDepthError::ReplayCapacity);
        }
        messages
            .iter()
            .try_fold(snapshot_payload.len(), |total, message| {
                total
                    .checked_add(message.payload.len())
                    .filter(|total| *total <= MAX_REPLAY_BYTES)
                    .ok_or(BinanceDepthError::ReplayCapacity)
            })?;
        let snapshot = depth::snapshot(snapshot_payload, config.payload_capacity)?;
        if config
            .books
            .get(symbol)
            .is_some_and(|old| snapshot.sequence < old.sequence)
        {
            return Err(BinanceDepthError::StaleSnapshot);
        }
        let mut candidate =
            DepthBook::from_snapshot(snapshot, config.level_capacity, snapshot_ts_recv_ns)?;
        for message in messages {
            check_deadline(deadline)?;
            let delta = depth::delta(message.payload, config.payload_capacity)?
                .ok_or(BinanceDepthError::InvalidPayload)?;
            if delta.symbol != symbol.symbol {
                return Err(BinanceDepthError::InvalidSubscription);
            }
            if let Some(updated) =
                candidate.updated(delta, config.level_capacity, message.ts_recv_ns)?
            {
                candidate = updated;
            }
        }
        check_deadline(deadline)?;
        if !candidate.synchronized {
            return Ok(false);
        }
        self.commit_depth_book(symbol, candidate, depth)?;
        self.last_market_data_at = Some(Instant::now());
        self.healthy_since.get_or_insert_with(Instant::now);
        Ok(true)
    }
}

fn check_deadline(deadline: Option<Instant>) -> Result<(), BinanceDepthError> {
    if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
        Err(BinanceDepthError::RecoveryDeadline)
    } else {
        Ok(())
    }
}
