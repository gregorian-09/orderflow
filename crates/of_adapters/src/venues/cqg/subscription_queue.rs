//! Bounded queue and validation for CQG subscription protocol commands.
//!
//! The queue stages subscribe/unsubscribe work until the adapter can emit it through the CQG
//! transport, applying frame and capacity checks before publication. It mediates between caller
//! subscription requests and session state, preventing unbounded pending command growth.

use std::collections::VecDeque;

use of_core::SymbolId;

use super::proto::{encode_outbound, CqgOutbound};
use crate::{AdapterError, AdapterResult, MAX_OUTBOUND_MESSAGE_BYTES};

/// One encoded CQG subscription operation waiting for transport admission.
///
/// Request IDs are assigned before enqueue, but session correlation is recorded
/// by the adapter only after the transport accepts the frame.
#[derive(Debug, Clone)]
pub(super) enum PendingSubscriptionCommand {
    Resolve {
        request_id: u64,
        symbol: SymbolId,
        depth: u16,
        frame: Vec<u8>,
        seed_mock_trade: bool,
    },
    MarketData {
        request_id: u64,
        symbol: SymbolId,
        contract_id: i64,
        frame: Vec<u8>,
    },
}

impl PendingSubscriptionCommand {
    pub(super) fn symbol(&self) -> &SymbolId {
        match self {
            Self::Resolve { symbol, .. } | Self::MarketData { symbol, .. } => symbol,
        }
    }

    pub(super) fn frame(&self) -> &[u8] {
        match self {
            Self::Resolve { frame, .. } | Self::MarketData { frame, .. } => frame,
        }
    }
}

/// Coalesces pending control operations to one entry per desired symbol.
/// Resolved market-data requests take FIFO priority over unresolved lookups.
#[derive(Debug, Default)]
pub(super) struct CqgSubscriptionQueue {
    ready: VecDeque<PendingSubscriptionCommand>,
    resolutions: VecDeque<PendingSubscriptionCommand>,
}

impl CqgSubscriptionQueue {
    pub(super) fn clear(&mut self) {
        self.ready.clear();
        self.resolutions.clear();
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.ready.len() + self.resolutions.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.ready.is_empty() && self.resolutions.is_empty()
    }

    pub(super) fn front(&self) -> Option<&PendingSubscriptionCommand> {
        self.ready.front().or_else(|| self.resolutions.front())
    }

    pub(super) fn pop_front(&mut self) -> Option<PendingSubscriptionCommand> {
        self.ready
            .pop_front()
            .or_else(|| self.resolutions.pop_front())
    }

    pub(super) fn remove_symbol(&mut self, symbol: &SymbolId) {
        self.ready.retain(|command| command.symbol() != symbol);
        self.resolutions
            .retain(|command| command.symbol() != symbol);
    }

    pub(super) fn queue_symbol_resolution(
        &mut self,
        request_id: u64,
        symbol: &SymbolId,
        depth: u16,
        seed_mock_trade: bool,
    ) -> AdapterResult<()> {
        let frame = encode_outbound(&CqgOutbound::InformationRequest {
            request_id,
            symbol: symbol.symbol.clone(),
        });
        validate_frame(&frame)?;
        self.remove_symbol(symbol);
        self.resolutions
            .push_back(PendingSubscriptionCommand::Resolve {
                request_id,
                symbol: symbol.clone(),
                depth,
                frame,
                seed_mock_trade,
            });
        Ok(())
    }

    pub(super) fn queue_market_data_subscription(
        &mut self,
        request_id: u64,
        symbol: &SymbolId,
        contract_id: i64,
        depth: u16,
    ) -> AdapterResult<()> {
        let frame = encode_outbound(&CqgOutbound::MarketDataSubscription {
            request_id,
            contract_id,
            level: depth,
        });
        validate_frame(&frame)?;
        self.remove_symbol(symbol);
        self.ready
            .push_back(PendingSubscriptionCommand::MarketData {
                request_id,
                symbol: symbol.clone(),
                contract_id,
                frame,
            });
        Ok(())
    }
}

fn validate_frame(frame: &[u8]) -> AdapterResult<()> {
    if frame.len() > MAX_OUTBOUND_MESSAGE_BYTES {
        return Err(AdapterError::Other(format!(
            "CQG outbound message exceeds the {MAX_OUTBOUND_MESSAGE_BYTES} byte limit"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symbol(name: &str) -> SymbolId {
        SymbolId {
            venue: "CME".to_string(),
            symbol: name.to_string(),
        }
    }

    #[test]
    fn ready_market_data_commands_precede_queued_symbol_resolutions() {
        let first = symbol("ESM6");
        let second = symbol("NQM6");
        let third = symbol("YMM6");
        let mut queue = CqgSubscriptionQueue::default();
        queue.queue_symbol_resolution(1, &first, 10, false).unwrap();
        queue.queue_symbol_resolution(2, &second, 5, false).unwrap();
        queue.queue_symbol_resolution(5, &third, 2, false).unwrap();
        queue
            .queue_market_data_subscription(3, &first, 101, 10)
            .unwrap();
        queue
            .queue_market_data_subscription(4, &second, 102, 5)
            .unwrap();

        assert!(matches!(
            queue.front(),
            Some(PendingSubscriptionCommand::MarketData {
                request_id: 3,
                symbol,
                ..
            }) if symbol == &first
        ));
        assert!(matches!(
            queue.pop_front(),
            Some(PendingSubscriptionCommand::MarketData { request_id: 3, .. })
        ));
        assert!(matches!(
            queue.front(),
            Some(PendingSubscriptionCommand::MarketData {
                request_id: 4,
                symbol,
                ..
            }) if symbol == &second
        ));
        assert_eq!(queue.len(), 2);
        assert!(matches!(
            queue.pop_front(),
            Some(PendingSubscriptionCommand::MarketData { request_id: 4, .. })
        ));
        assert!(matches!(
            queue.front(),
            Some(PendingSubscriptionCommand::Resolve { request_id: 5, .. })
        ));
    }

    #[test]
    fn updated_symbol_command_replaces_stale_queued_depth() {
        let symbol = symbol("ESM6");
        let mut queue = CqgSubscriptionQueue::default();
        queue
            .queue_market_data_subscription(1, &symbol, 101, 10)
            .unwrap();
        queue
            .queue_market_data_subscription(2, &symbol, 101, 5)
            .unwrap();

        assert!(matches!(
            queue.front(),
            Some(PendingSubscriptionCommand::MarketData { request_id: 2, .. })
        ));
        assert_eq!(queue.len(), 1);
    }
}
