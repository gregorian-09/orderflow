//! Explicit strict aggregate-trade decoding and per-symbol continuity.
//!
//! Key declarations and helpers are `Envelope`, `Trade`, `decode`, `same_trade`. The file is
//! grouped under `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`,
//! `contracts`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use super::*;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Envelope<'a> {
    #[serde(borrow)]
    data: Option<&'a RawValue>,
    e: Option<String>,
    code: Option<i64>,
    #[serde(borrow)]
    error: Option<&'a RawValue>,
}
#[derive(Deserialize)]
struct Trade {
    s: String,
    p: String,
    q: String,
    a: u64,
    #[serde(rename = "T")]
    timestamp: u64,
    m: bool,
}

impl BinanceSnapshotAdapter {
    /// Enables mandatory typed aggregate-trade fields and positive per-symbol IDs.
    /// This irreversible opt-in discards queued legacy output and starts fresh
    /// book recovery generations, acknowledging the changed trade-history domain.
    /// Identical duplicate trades are ignored; conflicts/regressions fail only
    /// their symbol. A missing ID during ready operation starts bounded book
    /// recovery, whose downstream consumer must explicitly reset analytics.
    /// The legacy adapter and default snapshot-service parsing remain unchanged.
    ///
    /// # Errors
    /// Rejects a stopped owner or failed generation/worker reset. Source network
    /// effects cannot be rolled back; runtime publication remains separate.
    pub fn enable_strict_trade_ingress(&mut self) -> Result<(), BinanceSnapshotError> {
        if self.stopped {
            return Err(BinanceSnapshotError::NotConnected);
        }
        if self.strict_trades {
            return Ok(());
        }
        if let Err(error) = self.reset_all(Instant::now()) {
            self.fail_service(error);
            return Err(error);
        }
        self.inner.queue.clear();
        self.strict_trades = true;
        Ok(())
    }

    pub(super) fn process_strict_trade(
        &mut self,
        payload: &str,
        received: u64,
    ) -> Result<(), BinanceSnapshotError> {
        let envelope: Envelope<'_> =
            serde_json::from_str(payload).map_err(|_| BinanceSnapshotError::InvalidTrade)?;
        if envelope.data.is_some() && envelope.e.is_some() {
            return Err(BinanceSnapshotError::InvalidTrade);
        }
        let payload = envelope.data.map_or(payload, RawValue::get);
        let event: Envelope<'_> =
            serde_json::from_str(payload).map_err(|_| BinanceSnapshotError::InvalidTrade)?;
        if event.data.is_some()
            || envelope.code.is_some()
            || envelope.error.is_some()
            || event.code.is_some()
            || event.error.is_some()
        {
            return Err(BinanceSnapshotError::InvalidTrade);
        }
        self.inner.last_message_at = Some(Instant::now());
        self.inner.messages_received = self.inner.messages_received.saturating_add(1);
        if event.e.as_deref() != Some("aggTrade") {
            return Ok(());
        }
        // Resolve identity separately so malformed trades close only a known scope.
        #[derive(Deserialize)]
        struct Identity {
            s: String,
        }
        let identity: Identity =
            serde_json::from_str(payload).map_err(|_| BinanceSnapshotError::InvalidTrade)?;
        let Some(index) = self
            .slots
            .iter()
            .position(|slot| slot.symbol.symbol == identity.s)
        else {
            return Ok(());
        };
        if self.slots[index].state == BinanceSnapshotState::Failed {
            return Ok(());
        }
        let trade = match decode(payload, &self.slots[index].symbol, received) {
            Ok(trade) => trade,
            Err(error) => {
                self.fail_symbol(index, error);
                return Ok(());
            }
        };
        if let Some(last) = &self.slots[index].last_trade {
            if trade.sequence == last.sequence && same_trade(&trade, last) {
                return Ok(());
            }
            if trade.sequence <= last.sequence {
                self.fail_symbol(index, BinanceSnapshotError::InvalidTrade);
                return Ok(());
            }
            if last.sequence.checked_add(1) != Some(trade.sequence)
                && self.slots[index].state == BinanceSnapshotState::Ready
            {
                self.begin_gap(index)?;
            }
        }
        // Capacity failure cannot advance a provider trade boundary without output.
        let before = self.inner.dropped_events;
        self.inner.push_event(RawEvent::Trade(trade.clone()));
        if self.inner.dropped_events != before {
            return Err(BinanceSnapshotError::Capacity);
        }
        self.slots[index].last_trade = Some(trade);
        self.inner.last_market_data_at = Some(Instant::now());
        Ok(())
    }
}

fn decode(
    payload: &str,
    symbol: &SymbolId,
    received: u64,
) -> Result<TradePrint, BinanceSnapshotError> {
    let raw: Trade =
        serde_json::from_str(payload).map_err(|_| BinanceSnapshotError::InvalidTrade)?;
    let price = parse_scaled_decimal(&raw.p, PRICE_DECIMAL_PLACES)
        .filter(|p| *p > 0)
        .ok_or(BinanceSnapshotError::InvalidTrade)?;
    let size = parse_scaled_decimal(&raw.q, SIZE_DECIMAL_PLACES)
        .filter(|q| *q > 0)
        .ok_or(BinanceSnapshotError::InvalidTrade)?;
    if raw.a == 0 || raw.s != symbol.symbol {
        return Err(BinanceSnapshotError::InvalidTrade);
    }
    let timestamp = TimestampUnit::Milliseconds
        .to_nanoseconds(raw.timestamp)
        .map_err(|_| BinanceSnapshotError::InvalidTrade)?;
    Ok(TradePrint {
        symbol: symbol.clone(),
        price,
        size,
        sequence: raw.a,
        aggressor_side: if raw.m { Side::Bid } else { Side::Ask },
        ts_exchange_ns: timestamp,
        ts_recv_ns: received,
    })
}
fn same_trade(left: &TradePrint, right: &TradePrint) -> bool {
    left.price == right.price
        && left.size == right.size
        && left.aggressor_side == right.aggressor_side
        && left.ts_exchange_ns == right.ts_exchange_ns
}
