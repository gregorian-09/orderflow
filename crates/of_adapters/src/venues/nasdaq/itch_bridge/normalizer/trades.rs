//! Trade evidence is distinct from the required core-side classification.
//!
//! Key declarations and helpers are `Trade`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer` beside `book`, `publication`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::itch::ItchMessage;
struct Trade {
    kind: ItchTradeKind,
    price: u32,
    shares: u64,
    matched: u64,
    reference: Option<u64>,
    cross_type: Option<u8>,
    wire: Option<ItchOrderSide>,
    resting: Option<Side>,
    printable: bool,
}
impl Normalizer {
    pub(super) fn trade(
        &mut self,
        index: usize,
        message: &ItchMessage<'_>,
        transition: Option<&ItchOrderBookTransition>,
        wire: ServiceMessage,
        exchange: u64,
        classifier: &impl ItchTradeClassifier,
    ) -> Result<(), ItchNormalizationError> {
        let resting = || -> Result<_, ItchNormalizationError> {
            let order = transition
                .and_then(|t| t.before)
                .ok_or(ItchNormalizationError::InvalidTrade)?;
            let side = match order.side() {
                Some(ItchOrderSide::Buy) => Side::Bid,
                Some(ItchOrderSide::Sell) => Side::Ask,
                _ => return Err(ItchNormalizationError::InvalidTrade),
            };
            Ok((order.price, side))
        };
        let value = match message {
            ItchMessage::OrderExecuted(value) => {
                let (price, side) = resting()?;
                Trade {
                    kind: ItchTradeKind::Execution,
                    price,
                    shares: u64::from(value.executed_shares),
                    matched: value.match_number,
                    reference: Some(value.order_reference_number),
                    cross_type: None,
                    wire: None,
                    resting: Some(side),
                    printable: true,
                }
            }
            ItchMessage::OrderExecutedWithPrice(value) => {
                let (_, side) = resting()?;
                if !matches!(value.printable, b'Y' | b'N') {
                    return Err(ItchNormalizationError::InvalidTrade);
                }
                Trade {
                    kind: ItchTradeKind::ExecutionWithPrice,
                    price: value.execution_price,
                    shares: u64::from(value.executed_shares),
                    matched: value.match_number,
                    reference: Some(value.order_reference_number),
                    cross_type: None,
                    wire: None,
                    resting: Some(side),
                    printable: value.printable == b'Y',
                }
            }
            ItchMessage::Trade(value) => Trade {
                kind: ItchTradeKind::NonCross,
                price: value.price,
                shares: u64::from(value.shares),
                matched: value.match_number,
                reference: Some(value.order_reference_number),
                cross_type: None,
                wire: Some(
                    ItchOrderSide::from_byte(value.buy_sell_indicator)
                        .ok_or(ItchNormalizationError::InvalidTrade)?,
                ),
                resting: None,
                printable: true,
            },
            ItchMessage::CrossTrade(value) => Trade {
                kind: ItchTradeKind::Cross,
                price: value.cross_price,
                shares: value.shares,
                matched: value.match_number,
                reference: None,
                cross_type: Some(value.cross_type),
                wire: None,
                resting: None,
                printable: true,
            },
            _ => return Ok(()),
        };
        if value.shares == 0 {
            return Err(ItchNormalizationError::InvalidTrade);
        }
        if self.observations.len() == self.config.events {
            return Err(ItchNormalizationError::Capacity);
        }
        let mapping = &self.config.mappings[index];
        let price = Self::scaled(u64::from(value.price), 10_000, mapping.price)?;
        let size = Self::scaled(value.shares, 1, mapping.quantity)?;
        let evidence = ItchTradeEvidence {
            symbol: &mapping.symbol,
            stock_locate: mapping.locate,
            kind: value.kind,
            match_number: value.matched,
            order_reference_number: value.reference,
            cross_type: value.cross_type,
            price,
            size,
            wire_side: value.wire,
            resting_side: value.resting,
            sequence: wire.sequence,
            ts_exchange_ns: exchange,
            ts_recv_ns: wire.received_ns,
        };
        let classification = if value.printable {
            classifier.classify(&evidence)
        } else {
            None
        };
        let observation = ItchTradeObservation {
            symbol: mapping.symbol.clone(),
            kind: value.kind,
            stock_locate: mapping.locate,
            match_number: value.matched,
            order_reference_number: value.reference,
            cross_type: value.cross_type,
            price,
            size,
            wire_side: value.wire,
            resting_side: value.resting,
            classification,
            printable: value.printable,
            sequence: wire.sequence,
            ts_exchange_ns: exchange,
            ts_recv_ns: wire.received_ns,
            retransmission: wire.retransmission,
        };
        if let Some(classification) = classification {
            self.event(RawEvent::Trade(TradePrint {
                symbol: observation.symbol.clone(),
                price,
                size,
                aggressor_side: classification.side(),
                sequence: wire.sequence,
                ts_exchange_ns: exchange,
                ts_recv_ns: wire.received_ns,
            }))?;
            self.staged_status.classified_trades = self
                .staged_status
                .classified_trades
                .checked_add(1)
                .ok_or(ItchNormalizationError::Overflow)?;
        } else if value.printable {
            self.staged_status.unclassified_trades = self
                .staged_status
                .unclassified_trades
                .checked_add(1)
                .ok_or(ItchNormalizationError::Overflow)?;
        } else {
            self.staged_status.nonprintable_trades = self
                .staged_status
                .nonprintable_trades
                .checked_add(1)
                .ok_or(ItchNormalizationError::Overflow)?;
        }
        self.observations.push(observation);
        Ok(())
    }
}
