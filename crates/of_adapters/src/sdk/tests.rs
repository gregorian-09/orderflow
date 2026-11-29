//! Tests the custom adapter SDK's composition and failure guarantees.
//!
//! Test transports and processors drive the public builder through the `MarketDataAdapter`
//! contract, checking bounded sinks, state publication, subscription ordering, and rejection
//! behavior. The fixtures are synthetic and deterministic; venue wire compatibility belongs to the
//! corresponding venue integration tests.

use super::*;
use crate::{
    transport::{TransportCancellation, TransportControl},
    MarketDataAdapter, RawEvent, SubscribeReq,
};
use of_core::{Side, SymbolId, TradePrint};
use std::{
    collections::VecDeque,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
struct Audit {
    reads: usize,
    writes: Vec<Vec<u8>>,
    closed: bool,
    fail_write: Option<usize>,
}
struct Source {
    audit: Arc<Mutex<Audit>>,
    input: VecDeque<Vec<u8>>,
    invalid_count: bool,
}
impl AdapterTransport for Source {
    fn receive_capacity(&self) -> usize {
        4
    }
    fn is_open(&self) -> bool {
        !self.audit.lock().unwrap().closed
    }
    fn receive(
        &mut self,
        out: &mut [u8],
        _: &TransportControl,
    ) -> Result<AdapterReceive, SdkError> {
        self.audit.lock().unwrap().reads += 1;
        if self.invalid_count {
            return Ok(AdapterReceive::Stream(out.len() + 1));
        }
        let Some(bytes) = self.input.pop_front() else {
            return Ok(AdapterReceive::Pending);
        };
        if bytes.is_empty() {
            return Ok(AdapterReceive::Eof);
        }
        out[..bytes.len()].copy_from_slice(&bytes);
        Ok(AdapterReceive::Stream(bytes.len()))
    }
    fn send(
        &mut self,
        bytes: &[u8],
        _: Option<SocketAddr>,
        _: &TransportControl,
    ) -> Result<(), SdkError> {
        let mut audit = self.audit.lock().unwrap();
        if audit.fail_write == Some(audit.writes.len()) {
            return Err(SdkError::new(SdkErrorKind::Transport));
        }
        audit.writes.push(bytes.to_vec());
        Ok(())
    }
    fn close(&mut self) {
        self.audit.lock().unwrap().closed = true;
    }
}
#[derive(Clone, Default)]
struct Policy {
    count: usize,
    symbols: Vec<SymbolId>,
    reject: bool,
    overflow: bool,
    commands_overflow: bool,
    multi_send: bool,
    book_levels: bool,
}
impl AdapterProcessor for Policy {
    fn on_connect(&mut self, commands: &mut AdapterCommands) -> Result<(), SdkError> {
        self.count += 1;
        commands.send(b"secret")
    }
    fn on_subscribe(
        &mut self,
        request: &SubscribeReq,
        _: &mut AdapterCommands,
    ) -> Result<(), SdkError> {
        if !self.symbols.contains(&request.symbol) {
            self.symbols.push(request.symbol.clone());
        }
        Ok(())
    }
    fn on_unsubscribe(&mut self, _: &SymbolId, _: &mut AdapterCommands) -> Result<(), SdkError> {
        // Keep symbol decoding enabled to exercise delayed provider input filtering.
        Ok(())
    }
    fn on_input(
        &mut self,
        input: Option<AdapterInput<'_>>,
        events: &mut AdapterEvents,
        commands: &mut AdapterCommands,
    ) -> Result<(), SdkError> {
        let Some(input) = input else {
            return Ok(());
        };
        self.count += input.bytes().len();
        for byte in input.bytes() {
            if self.book_levels {
                events.push(RawEvent::Book(of_core::BookUpdate {
                    symbol: self.symbols[0].clone(),
                    side: Side::Bid,
                    level: u16::from(*byte - 1),
                    price: 10,
                    size: 1,
                    action: of_core::BookAction::Upsert,
                    sequence: 1,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 2,
                }))?;
            } else {
                events.push(trade(self.symbols[0].clone(), i64::from(*byte)))?;
            }
        }
        if self.overflow {
            let _ = events.push(trade(self.symbols[0].clone(), 7));
        }
        if self.commands_overflow {
            let _ = commands.send(&[0; 65]);
        }
        if self.multi_send {
            commands.send(b"first")?;
            commands.send(b"second")?;
        }
        if self.reject {
            commands.send(b"discard")?;
            return Err(SdkError::new(SdkErrorKind::Protocol));
        }
        Ok(())
    }
}
fn symbol(name: &str) -> SymbolId {
    SymbolId {
        venue: "CUSTOM".into(),
        symbol: name.into(),
    }
}
fn trade(symbol: SymbolId, size: i64) -> RawEvent {
    RawEvent::Trade(TradePrint {
        symbol,
        size,
        price: -10,
        aggressor_side: Side::Bid,
        sequence: 1,
        ts_exchange_ns: 1,
        ts_recv_ns: 2,
    })
}
fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(5), TransportCancellation::default()).unwrap()
}
fn build(
    policy: Policy,
    input: &[u8],
    events: usize,
) -> (ComposedAdapter<Source, Policy>, Arc<Mutex<Audit>>) {
    let audit = Arc::new(Mutex::new(Audit::default()));
    let source = Source {
        audit: audit.clone(),
        input: VecDeque::from([input.to_vec()]),
        invalid_count: false,
    };
    let mut adapter = AdapterBuilder::new(source, policy)
        .with_limits(AdapterLimits::new(events, 1, 2, 64).unwrap())
        .build()
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol("A"),
            depth_levels: 1,
        })
        .unwrap();
    (adapter, audit)
}

#[test]
fn callback_rejection_publishes_no_events_commands_or_candidate_state() {
    let (mut adapter, audit) = build(
        Policy {
            reject: true,
            ..Policy::default()
        },
        &[2, 3],
        2,
    );
    let mut out = vec![trade(symbol("sentinel"), 9)];
    let before = adapter.processor().count;
    assert_eq!(
        adapter.poll_with(&mut out, &control()).unwrap_err().kind(),
        SdkErrorKind::Protocol
    );
    assert_eq!(adapter.processor().count, before);
    assert_eq!(out.len(), 1);
    let audit = audit.lock().unwrap();
    assert_eq!(audit.writes, [b"secret".to_vec()]);
    assert!(audit.closed);
    assert_eq!(adapter.state(), AdapterState::Failed);
    assert!(!format!("{adapter:?} {:?}", adapter.health()).contains("secret"));
    assert_eq!(adapter.operational_status().subscription_count, 1);
}

#[test]
fn ignored_event_and_command_sink_errors_still_fail_the_whole_operation() {
    for policy in [
        Policy {
            overflow: true,
            ..Policy::default()
        },
        Policy {
            commands_overflow: true,
            ..Policy::default()
        },
    ] {
        let (mut adapter, audit) = build(policy, &[2], 1);
        let mut out = Vec::new();
        assert_eq!(
            adapter.poll_with(&mut out, &control()).unwrap_err().kind(),
            SdkErrorKind::Capacity
        );
        assert!(out.is_empty());
        assert_eq!(adapter.processor().count, 1);
        assert!(audit.lock().unwrap().closed);
        assert_eq!(audit.lock().unwrap().writes.len(), 1);
    }
}

#[test]
fn late_command_failure_preserves_local_state_and_reports_irreversible_earlier_writes() {
    let (mut adapter, audit) = build(
        Policy {
            multi_send: true,
            ..Policy::default()
        },
        &[2],
        2,
    );
    audit.lock().unwrap().fail_write = Some(2);
    let mut out = Vec::new();
    assert_eq!(
        adapter.poll_with(&mut out, &control()).unwrap_err().kind(),
        SdkErrorKind::Transport
    );
    assert!(out.is_empty());
    assert_eq!(adapter.processor().count, 1);
    assert_eq!(
        audit.lock().unwrap().writes,
        [b"secret".to_vec(), b"first".to_vec()]
    );
    assert!(audit.lock().unwrap().closed);
    assert!(adapter.connect().is_err());
}

#[test]
fn cancelled_and_exhausted_preflight_leave_transport_and_published_state_usable() {
    let (mut adapter, audit) = build(Policy::default(), &[2, 3], 2);
    let token = TransportCancellation::default();
    let cancelled = TransportControl::new(Duration::from_secs(5), token.clone()).unwrap();
    token.cancel();
    let mut out = Vec::new();
    assert!(adapter.poll_with(&mut out, &cancelled).is_err());
    assert_eq!(audit.lock().unwrap().reads, 0);
    assert_eq!(adapter.state(), AdapterState::Active);
    assert!(adapter
        .subscribe(SubscribeReq {
            symbol: symbol("B"),
            depth_levels: 1
        })
        .is_err());
    assert!(adapter
        .subscribe(SubscribeReq {
            symbol: symbol("A"),
            depth_levels: 0
        })
        .is_err());
    assert_eq!(adapter.poll(&mut out).unwrap(), 2);
    assert_eq!(adapter.processor().count, 3);
    assert_eq!(adapter.state(), AdapterState::Active);
}

#[test]
fn unsubscribe_filters_late_input_without_breaking_processor_sequence_continuity() {
    let (mut adapter, audit) = build(Policy::default(), &[2, 3], 2);
    adapter.unsubscribe(symbol("A")).unwrap();
    adapter.unsubscribe(symbol("A")).unwrap();
    let mut out = Vec::new();
    assert_eq!(adapter.poll(&mut out).unwrap(), 0);
    assert_eq!(adapter.processor().count, 3);
    assert_eq!(adapter.filtered_events(), 2);
    assert_eq!(adapter.operational_status().subscription_count, 0);
    assert!(!audit.lock().unwrap().closed);
    adapter.close();
    adapter.close();
    assert!(audit.lock().unwrap().closed);
}

#[test]
fn invalid_custom_transport_count_fails_closed_without_slicing_out_of_bounds() {
    let audit = Arc::new(Mutex::new(Audit::default()));
    let source = Source {
        audit: audit.clone(),
        input: VecDeque::new(),
        invalid_count: true,
    };
    let mut adapter = AdapterBuilder::new(source, Policy::default())
        .build()
        .unwrap();
    adapter.connect().unwrap();
    let mut out = Vec::new();
    assert_eq!(
        adapter.poll_with(&mut out, &control()).unwrap_err().kind(),
        SdkErrorKind::Protocol
    );
    assert!(out.is_empty());
    assert!(audit.lock().unwrap().closed);
}

#[test]
fn rejected_build_and_drop_release_owned_resources_without_session_commands() {
    for timeout in [Duration::ZERO, Duration::from_secs(5)] {
        let audit = Arc::new(Mutex::new(Audit::default()));
        let source = Source {
            audit: audit.clone(),
            input: VecDeque::new(),
            invalid_count: false,
        };
        let result = AdapterBuilder::new(source, Policy::default())
            .with_timeout(timeout)
            .build();
        if timeout.is_zero() {
            assert!(result.is_err());
        } else {
            drop(result.unwrap());
        }
        assert!(audit.lock().unwrap().closed);
        assert!(audit.lock().unwrap().writes.is_empty());
    }
}

#[test]
fn eof_and_invalid_normalized_content_preserve_previous_caller_output_and_close() {
    for (input, kind) in [
        (&[][..], SdkErrorKind::InputLost),
        (&[0][..], SdkErrorKind::InvalidInput),
    ] {
        let (mut adapter, audit) = build(Policy::default(), input, 2);
        let mut output = vec![trade(symbol("sentinel"), 1)];
        assert_eq!(
            adapter
                .poll_with(&mut output, &control())
                .unwrap_err()
                .kind(),
            kind
        );
        assert_eq!(output.len(), 1);
        assert_eq!(adapter.processor().count, 1);
        assert!(audit.lock().unwrap().closed);
    }
}

#[test]
fn depth_change_is_committed_before_book_level_filtering() {
    for depth in [1, 2] {
        let (mut adapter, _) = build(
            Policy {
                book_levels: true,
                ..Policy::default()
            },
            &[1, 2],
            2,
        );
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol("A"),
                depth_levels: depth,
            })
            .unwrap();
        let mut output = Vec::new();
        assert_eq!(adapter.poll(&mut output).unwrap(), usize::from(depth));
        assert_eq!(adapter.filtered_events(), u64::from(2 - depth));
        assert_eq!(adapter.operational_status().subscription_count, 1);
    }
}

#[test]
fn out_of_order_subscriptions_updates_and_removals_preserve_symbol_lookup() {
    let audit = Arc::new(Mutex::new(Audit::default()));
    let source = Source {
        audit,
        input: VecDeque::from([vec![2]]),
        invalid_count: false,
    };
    let mut adapter = AdapterBuilder::new(source, Policy::default())
        .with_limits(AdapterLimits::new(2, 3, 2, 64).unwrap())
        .build()
        .unwrap();
    adapter.connect().unwrap();
    for name in ["C", "A", "B"] {
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol(name),
                depth_levels: 1,
            })
            .unwrap();
    }
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol("A"),
            depth_levels: 2,
        })
        .unwrap();
    adapter.unsubscribe(symbol("B")).unwrap();
    assert_eq!(
        adapter.operational_status().subscribed_symbols,
        [symbol("A"), symbol("C")]
    );
    let mut events = Vec::new();
    assert_eq!(adapter.poll(&mut events).unwrap(), 1);
    assert!(matches!(&events[0], RawEvent::Trade(trade) if trade.symbol == symbol("C")));
    adapter.unsubscribe(symbol("C")).unwrap();
    assert_eq!(
        adapter.operational_status().subscribed_symbols,
        [symbol("A")]
    );
}
