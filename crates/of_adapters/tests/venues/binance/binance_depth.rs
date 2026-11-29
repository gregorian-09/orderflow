//! Tests Binance Spot depth synchronization and snapshot/update sequencing.
//!
//! The cases cover buffering before a snapshot, bridging update identifiers, rejecting gaps and
//! stale updates, and preserving visible depth on failed synchronization. REST snapshot acquisition
//! is supplied through test inputs; these tests do not contact Binance.

#![cfg(feature = "binance")]

use std::collections::BTreeMap;

use of_adapters::binance::{BinanceAdapter, BinanceDepthError};
use of_adapters::{AdapterConfig, MarketDataAdapter, ProviderKind, RawEvent, SubscribeReq};
use of_core::{BookAction, Side, SymbolId};
use serde_json::json;

fn symbol() -> SymbolId {
    SymbolId {
        venue: "BINANCE".into(),
        symbol: "BTCUSDT".into(),
    }
}

fn adapter(capacity: usize, events: usize) -> BinanceAdapter {
    let mut adapter = BinanceAdapter::from_config(&AdapterConfig {
        provider: ProviderKind::Binance,
        credentials: None,
        endpoint: Some("mock://binance".into()),
        app_name: None,
    })
    .unwrap();
    adapter
        .configure_depth_reconciliation(capacity, 8192, events)
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: capacity.min(5) as u16,
        })
        .unwrap();
    adapter
}

fn snapshot(sequence: u64, bids: &[(u64, u64)], asks: &[(u64, u64)]) -> String {
    let levels = |rows: &[(u64, u64)]| {
        rows.iter()
            .map(|(p, q)| [p.to_string(), q.to_string()])
            .collect::<Vec<_>>()
    };
    json!({"lastUpdateId": sequence, "bids": levels(bids), "asks": levels(asks)}).to_string()
}

fn delta(sequence: u64, bids: &[(u64, u64)], asks: &[(u64, u64)]) -> String {
    let levels = |rows: &[(u64, u64)]| {
        rows.iter()
            .map(|(p, q)| [p.to_string(), q.to_string()])
            .collect::<Vec<_>>()
    };
    json!({"e": "depthUpdate", "s": "BTCUSDT", "E": 123,
        "U": sequence, "u": sequence, "b": levels(bids), "a": levels(asks)})
    .to_string()
}

#[derive(Default)]
struct Consumer {
    bids: BTreeMap<u16, (i64, i64)>,
    asks: BTreeMap<u16, (i64, i64)>,
}

impl Consumer {
    fn poll(&mut self, adapter: &mut BinanceAdapter) -> Vec<of_core::BookUpdate> {
        let mut events = Vec::new();
        adapter.poll(&mut events).unwrap();
        self.apply(events)
    }

    fn apply(&mut self, events: Vec<RawEvent>) -> Vec<of_core::BookUpdate> {
        events
            .into_iter()
            .map(|event| {
                let RawEvent::Book(book) = event else {
                    panic!("unexpected synthetic/trade event")
                };
                let side = match book.side {
                    Side::Bid => &mut self.bids,
                    Side::Ask => &mut self.asks,
                };
                match book.action {
                    BookAction::Upsert => {
                        side.insert(book.level, (book.price, book.size));
                    }
                    BookAction::Delete => {
                        side.remove(&book.level);
                    }
                }
                book
            })
            .collect()
    }
}

#[test]
fn sparse_price_updates_promote_hidden_levels_and_remove_obsolete_ranks() {
    let mut adapter = adapter(3, 32);
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 2,
        })
        .unwrap();
    let mut consumer = Consumer::default();
    assert!(consumer.poll(&mut adapter).is_empty());
    adapter
        .install_depth_snapshot(
            &symbol(),
            &snapshot(
                100,
                &[(97, 1), (99, 1), (98, 1)],
                &[(103, 1), (101, 1), (102, 1)],
            ),
            7,
        )
        .unwrap();
    assert!(!adapter.depth_reconciliation_ready(&symbol()));
    let initial = consumer.poll(&mut adapter);
    assert_eq!(initial.len(), 4);
    assert!(initial
        .iter()
        .all(|book| book.ts_exchange_ns == 0 && book.ts_recv_ns == 7));
    for (sequence, bids, asks, expected_bids, expected_asks) in [
        (
            101,
            vec![(98, 4)],
            vec![],
            vec![(99, 1), (98, 4)],
            vec![(101, 1), (102, 1)],
        ),
        (
            102,
            vec![(99, 0)],
            vec![(101, 0)],
            vec![(98, 4), (97, 1)],
            vec![(102, 1), (103, 1)],
        ),
        (
            103,
            vec![(100, 2), (97, 0)],
            vec![(102, 0), (103, 0)],
            vec![(100, 2), (98, 4)],
            vec![],
        ),
    ] {
        let raw = delta(sequence, &bids, &asks);
        // Use the existing raw replay route, including a combined stream wrapper.
        let wrapped = format!("{{\"stream\":\"btcusdt@depth\",\"data\":{raw}}}");
        let mut out = Vec::new();
        adapter.replay_raw_messages(&[&wrapped], &mut out);
        let events = consumer.apply(out);
        assert!(events.iter().all(|book| book.sequence == sequence
            && book.ts_exchange_ns == 123_000_000
            && book.ts_recv_ns == 0));
        let scaled = |rows: Vec<(i64, i64)>| {
            rows.into_iter()
                .map(|(p, q)| (p * 1_000_000, q * 1000))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            consumer.bids.values().copied().collect::<Vec<_>>(),
            scaled(expected_bids)
        );
        assert_eq!(
            consumer.asks.values().copied().collect::<Vec<_>>(),
            scaled(expected_asks)
        );
        assert!(adapter.depth_reconciliation_ready(&symbol()));
    }
    let accepted = adapter.reconciled_depth_snapshot(&symbol()).unwrap();
    assert_eq!(accepted.last_sequence, 103);
    assert!(adapter
        .reconcile_depth_message(&delta(103, &[(100, 99)], &[]), 42)
        .unwrap());
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), Some(accepted));
    assert!(consumer.poll(&mut adapter).is_empty());
}

#[test]
fn generated_update_journey_matches_an_independent_price_map_and_rank_consumer() {
    let mut adapter = adapter(16, 64);
    let mut bids: BTreeMap<u64, u64> = (1..=8).map(|p| (p, 1)).collect();
    let mut asks: BTreeMap<u64, u64> = (101..=108).map(|p| (p, 1)).collect();
    adapter
        .install_depth_snapshot(
            &symbol(),
            &snapshot(
                10,
                &bids.iter().map(|(&p, &q)| (p, q)).collect::<Vec<_>>(),
                &asks.iter().map(|(&p, &q)| (p, q)).collect::<Vec<_>>(),
            ),
            0,
        )
        .unwrap();
    let mut consumer = Consumer::default();
    consumer.poll(&mut adapter);
    let mut seed = 42_u64;
    for sequence in 11..=210 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let price = 1 + ((seed >> 12) % 16);
        let size = (seed >> 24) % 6;
        let bid = seed & 1 == 0;
        let (map, price) = if bid {
            (&mut bids, price)
        } else {
            (&mut asks, price + 100)
        };
        if size == 0 {
            map.remove(&price);
        } else {
            map.insert(price, size);
        }
        let change = [(price, size)];
        let raw = if bid {
            delta(sequence, &change, &[])
        } else {
            delta(sequence, &[], &change)
        };
        adapter.reconcile_depth_message(&raw, sequence).unwrap();
        consumer.poll(&mut adapter);
        let expected_bids = bids
            .iter()
            .rev()
            .map(|(&p, &q)| (p as i64 * 1_000_000, q as i64 * 1000))
            .collect::<Vec<_>>();
        let expected_asks = asks
            .iter()
            .map(|(&p, &q)| (p as i64 * 1_000_000, q as i64 * 1000))
            .collect::<Vec<_>>();
        let current = adapter.reconciled_depth_snapshot(&symbol()).unwrap();
        assert_eq!(
            current
                .bids
                .iter()
                .map(|v| (v.price, v.size))
                .collect::<Vec<_>>(),
            expected_bids
        );
        assert_eq!(
            current
                .asks
                .iter()
                .map(|v| (v.price, v.size))
                .collect::<Vec<_>>(),
            expected_asks
        );
        assert_eq!(
            consumer.bids.values().copied().collect::<Vec<_>>(),
            expected_bids.into_iter().take(5).collect::<Vec<_>>()
        );
        assert_eq!(
            consumer.asks.values().copied().collect::<Vec<_>>(),
            expected_asks.into_iter().take(5).collect::<Vec<_>>()
        );
        assert_eq!(current.last_sequence, sequence);
    }
}

#[test]
fn rejected_snapshots_preserve_books_readiness_and_pending_events() {
    let mut adapter = adapter(2, 8);
    let initial = snapshot(10, &[(99, 1)], &[(101, 1)]);
    adapter
        .install_depth_snapshot(&symbol(), &initial, 9)
        .unwrap();
    adapter
        .reconcile_depth_message(&delta(11, &[], &[]), 10)
        .unwrap();
    let before = adapter.reconciled_depth_snapshot(&symbol());
    let pending = adapter.operational_status().queue_depth;
    for (raw, error) in [
        (
            snapshot(12, &[(99, 1), (99, 2)], &[]),
            BinanceDepthError::DuplicatePrice,
        ),
        (
            snapshot(12, &[(99, 1), (98, 1), (97, 1)], &[]),
            BinanceDepthError::LevelCapacity,
        ),
        (
            snapshot(12, &[(102, 1)], &[(101, 1)]),
            BinanceDepthError::CrossedBook,
        ),
        (
            snapshot(12, &[(99, 0)], &[]),
            BinanceDepthError::InvalidLevel,
        ),
        (
            snapshot(10, &[(99, 1)], &[]),
            BinanceDepthError::StaleSnapshot,
        ),
        (
            r#"{"lastUpdateId":12,"bids":[["99","1"]],"asks":[["101","-1"]]}"#.into(),
            BinanceDepthError::InvalidLevel,
        ),
        (
            r#"{"lastUpdateId":12,"bids":[],"asks":[["101","0.0001"]]}"#.into(),
            BinanceDepthError::InvalidLevel,
        ),
        (
            r#"{"lastUpdateId":12,"lastUpdateId":13,"bids":[],"asks":[]}"#.into(),
            BinanceDepthError::InvalidPayload,
        ),
        (" ".repeat(8193), BinanceDepthError::PayloadCapacity),
    ] {
        assert_eq!(
            adapter.install_depth_snapshot(&symbol(), &raw, 99),
            Err(error)
        );
        assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
        assert_eq!(adapter.operational_status().queue_depth, pending);
        assert!(adapter.depth_reconciliation_ready(&symbol()));
    }
}

#[test]
fn stream_rejections_preserve_accepted_data_and_fail_closed_until_corrected_snapshot() {
    let cases = [
        (delta(13, &[], &[]), BinanceDepthError::SequenceGap),
        (delta(12, &[(99, 1), (98, 1), (97, 1)], &[]), BinanceDepthError::LevelCapacity),
        (delta(12, &[(99, 1), (99, 2)], &[]), BinanceDepthError::DuplicatePrice),
        (delta(12, &[(102, 1)], &[]), BinanceDepthError::CrossedBook),
        (r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":13,"u":12,"b":[],"a":[]}"#.into(), BinanceDepthError::InvalidRange),
        (r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":12,"u":12,"b":[["99","2"]],"a":[["101","-1"]]}"#.into(), BinanceDepthError::InvalidLevel),
        (r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":12,"u":12,"b":[["0.0000001","1"]],"a":[]}"#.into(), BinanceDepthError::InvalidLevel),
        (r#"{"e":"depthUpdate","s":"BTCUSDT","E":18446744073709551615,"U":12,"u":12,"b":[],"a":[]}"#.into(), BinanceDepthError::TimestampOverflow),
        (r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":12,"u":12,"u":13,"b":[],"a":[]}"#.into(), BinanceDepthError::InvalidPayload),
        (r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":12,"u":12,"b":[[99,"1"]],"a":[]}"#.into(), BinanceDepthError::InvalidPayload),
        (" ".repeat(8193), BinanceDepthError::PayloadCapacity),
    ];
    for (raw, error) in cases {
        let mut adapter = adapter(2, 8);
        adapter
            .install_depth_snapshot(&symbol(), &snapshot(10, &[(99, 1)], &[(101, 1)]), 0)
            .unwrap();
        adapter
            .reconcile_depth_message(&delta(11, &[], &[]), 1)
            .unwrap();
        let before = adapter.reconciled_depth_snapshot(&symbol());
        let pending = adapter.operational_status().queue_depth;
        assert_eq!(adapter.reconcile_depth_message(&raw, 2), Err(error));
        assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
        assert_eq!(adapter.operational_status().queue_depth, pending);
        assert!(!adapter.depth_reconciliation_ready(&symbol()));
        assert_eq!(
            adapter.reconcile_depth_message(&delta(12, &[], &[]), 3),
            Err(BinanceDepthError::SnapshotRequired)
        );
        adapter
            .install_depth_snapshot(&symbol(), &snapshot(11, &[(99, 1)], &[(101, 1)]), 4)
            .unwrap();
        adapter
            .reconcile_depth_message(&delta(12, &[], &[]), 5)
            .unwrap();
        assert!(adapter.depth_reconciliation_ready(&symbol()));
    }
}

#[test]
fn queue_overflow_never_partially_publishes_a_rank_shift_and_retry_is_safe() {
    let mut adapter = adapter(3, 3);
    adapter
        .install_depth_snapshot(&symbol(), &snapshot(10, &[(99, 1), (98, 1)], &[]), 0)
        .unwrap();
    let mut consumer = Consumer::default();
    consumer.poll(&mut adapter);
    adapter
        .reconcile_depth_message(&delta(11, &[], &[]), 0)
        .unwrap();
    adapter
        .install_depth_snapshot(&symbol(), &snapshot(11, &[(99, 2), (98, 1)], &[]), 0)
        .unwrap();
    let before = adapter.reconciled_depth_snapshot(&symbol());
    assert_eq!(adapter.operational_status().queue_depth, 1);
    let raw = delta(12, &[(100, 1)], &[]); // Three ranks change, but only two queue slots remain.
    assert_eq!(
        adapter.reconcile_depth_message(&raw, 1),
        Err(BinanceDepthError::EventCapacity)
    );
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    assert_eq!(adapter.operational_status().queue_depth, 1);
    assert_eq!(consumer.poll(&mut adapter).len(), 1);
    adapter
        .install_depth_snapshot(&symbol(), &snapshot(11, &[(99, 2), (98, 1)], &[]), 2)
        .unwrap();
    adapter.reconcile_depth_message(&raw, 3).unwrap();
    assert_eq!(consumer.poll(&mut adapter).len(), 3);
    assert_eq!(
        consumer.bids.values().copied().collect::<Vec<_>>(),
        vec![(100_000_000, 1000), (99_000_000, 2000), (98_000_000, 1000)]
    );
}

#[test]
fn snapshot_and_sequence_boundaries_subscription_reuse_and_reconnect_require_new_evidence() {
    let mut adapter = adapter(2, 8);
    assert_eq!(
        adapter.reconcile_depth_message(&delta(1, &[], &[]), 0),
        Err(BinanceDepthError::SnapshotRequired)
    );
    adapter
        .install_depth_snapshot(
            &symbol(),
            &snapshot(u64::MAX - 1, &[(99, 1), (98, 1)], &[]),
            1,
        )
        .unwrap();
    // Delete first in candidate state: insertion before deletion in wire order still fits capacity.
    adapter
        .reconcile_depth_message(&delta(u64::MAX, &[(100, 1), (98, 0)], &[]), 2)
        .unwrap();
    assert!(adapter.depth_reconciliation_ready(&symbol()));
    let before = adapter.reconciled_depth_snapshot(&symbol());
    adapter
        .reconcile_depth_message(&delta(0, &[], &[]), 0)
        .unwrap();
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    adapter.connect().unwrap();
    assert!(!adapter.depth_reconciliation_ready(&symbol()));
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    assert_eq!(
        adapter.reconcile_depth_message(&delta(u64::MAX, &[], &[]), 3),
        Err(BinanceDepthError::SnapshotRequired)
    );
    adapter.unsubscribe(symbol()).unwrap();
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), None);
    assert_eq!(
        adapter.install_depth_snapshot(&symbol(), &snapshot(1, &[], &[]), 1),
        Err(BinanceDepthError::InvalidSubscription)
    );
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 1,
        })
        .unwrap();
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), None);
    assert_eq!(
        adapter.configure_depth_reconciliation(2, 8192, 8),
        Err(BinanceDepthError::AlreadyActive)
    );
}

#[test]
fn configuration_and_subscription_budgets_preserve_existing_state_on_rejection() {
    use of_adapters::WebSocketPolicy;
    use std::time::Duration;
    let cfg = AdapterConfig {
        provider: ProviderKind::Binance,
        credentials: None,
        endpoint: Some("mock://binance".into()),
        app_name: None,
    };
    let mut adapter = BinanceAdapter::from_config(&cfg).unwrap();
    for limits in [(0, 100, 10), (65_537, 100, 10), (1, 0, 10), (1, 100, 0)] {
        assert_eq!(
            adapter.configure_depth_reconciliation(limits.0, limits.1, limits.2),
            Err(BinanceDepthError::InvalidLimits)
        );
    }
    assert_eq!(
        adapter.install_depth_snapshot(&symbol(), &snapshot(1, &[], &[]), 0),
        Err(BinanceDepthError::NotConfigured)
    );
    adapter.configure_depth_reconciliation(2, 8192, 8).unwrap();
    adapter.set_websocket_policy(WebSocketPolicy::new(Duration::from_secs(10), 4, 2).unwrap());
    adapter.set_max_queue_depth(3);
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 1,
        })
        .unwrap();
    adapter
        .install_depth_snapshot(&symbol(), &snapshot(10, &[(99, 1)], &[]), 0)
        .unwrap();
    let before = adapter.reconciled_depth_snapshot(&symbol());
    assert!(adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 3
        })
        .is_err());
    assert!(adapter
        .subscribe(SubscribeReq {
            symbol: SymbolId {
                venue: "BINANCE".into(),
                symbol: "ETHUSDT".into()
            },
            depth_levels: 1
        })
        .is_err());
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    assert_eq!(adapter.operational_status().queue_depth, 1);
    assert_eq!(adapter.operational_status().queue_capacity, Some(3));
    let mut consumer = Consumer::default();
    consumer.poll(&mut adapter);
    adapter.set_max_queue_depth(1);
    assert_eq!(
        adapter.install_depth_snapshot(&symbol(), &snapshot(11, &[(99, 2)], &[(101, 1)]), 0),
        Err(BinanceDepthError::EventCapacity)
    );
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    assert_eq!(adapter.operational_status().queue_depth, 0);
}

#[test]
fn resubscribe_shrinks_published_depth_and_unsubscribe_clears_consumer_ranks_atomically() {
    let mut adapter = adapter(3, 8);
    let mut consumer = Consumer::default();
    adapter
        .install_depth_snapshot(
            &symbol(),
            &snapshot(10, &[(99, 1), (98, 1), (97, 1)], &[(101, 1), (102, 1)]),
            0,
        )
        .unwrap();
    consumer.poll(&mut adapter);
    adapter
        .reconcile_depth_message(&delta(11, &[], &[]), 0)
        .unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 1,
        })
        .unwrap();
    assert!(!adapter.depth_reconciliation_ready(&symbol()));
    adapter
        .install_depth_snapshot(
            &symbol(),
            &snapshot(11, &[(99, 1), (98, 1)], &[(101, 1)]),
            1,
        )
        .unwrap();
    let changed = consumer.poll(&mut adapter);
    assert_eq!(changed.len(), 3); // Two obsolete bid ranks and one ask rank.
    assert!(changed
        .iter()
        .all(|book| matches!(book.action, BookAction::Delete)));
    assert_eq!(consumer.bids.len(), 1);
    assert_eq!(consumer.asks.len(), 1);
    adapter.set_max_queue_depth(1);
    let before = adapter.reconciled_depth_snapshot(&symbol());
    assert!(adapter.unsubscribe(symbol()).is_err()); // Both deletes must fit together.
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    assert!(consumer.poll(&mut adapter).is_empty());
    adapter.set_max_queue_depth(8);
    adapter.unsubscribe(symbol()).unwrap();
    assert_eq!(consumer.poll(&mut adapter).len(), 2);
    assert!(consumer.bids.is_empty() && consumer.asks.is_empty());
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 1,
        })
        .unwrap();
    adapter
        .install_depth_snapshot(&symbol(), &snapshot(1, &[(90, 1)], &[]), 2)
        .unwrap();
    consumer.poll(&mut adapter);
    assert_eq!(
        consumer.bids.values().copied().collect::<Vec<_>>(),
        vec![(90_000_000, 1000)]
    );
    assert!(consumer.asks.is_empty());
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 0,
        })
        .unwrap();
    consumer.poll(&mut adapter);
    assert!(consumer.bids.is_empty());
}

#[test]
fn json_escapes_are_decoded_and_oversized_raw_capture_is_rejected_before_cloning() {
    let mut adapter = adapter(2, 8);
    adapter.set_raw_capture_capacity(2);
    adapter
        .install_depth_snapshot(&symbol(), &snapshot(10, &[(99, 1)], &[]), 0)
        .unwrap();
    let raw = r#"{ "e": "depth\u0055pdate", "s": "BTC\u0055SDT", "E": 1, "U": 11, "u": 11, "b": [["99", "2"]], "a": [] }"#;
    let mut out = Vec::new();
    adapter.replay_raw_messages(&[raw], &mut out);
    assert_eq!(out.len(), 1);
    assert!(adapter.depth_reconciliation_ready(&symbol()));
    assert_eq!(
        adapter.reconciled_depth_snapshot(&symbol()).unwrap().bids[0].size,
        2000
    );
    assert_eq!(adapter.raw_capture_len(), 1);
    let before = adapter.reconciled_depth_snapshot(&symbol());
    adapter.replay_raw_messages(&[&" ".repeat(8193)], &mut out);
    assert_eq!(adapter.raw_capture_len(), 1);
    assert_eq!(adapter.reconciled_depth_snapshot(&symbol()), before);
    assert!(!adapter.depth_reconciliation_ready(&symbol()));
    let mut captured = Vec::new();
    adapter.drain_raw_messages(&mut captured);
    assert_eq!(captured, vec![raw.to_string()]);
}
