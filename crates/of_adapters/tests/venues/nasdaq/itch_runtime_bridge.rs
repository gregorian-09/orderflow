//! End-to-end tests for the Nasdaq ITCH adapter-to-runtime event bridge.
//!
//! The tests combine decoded ITCH updates, subscription/readiness evidence, and recovery metadata,
//! then verify canonical event aggregation and book-level effects such as hidden-level promotion.
//! Supporting wire and recovery fixtures are split into child modules so this target focuses on
//! composed behavior.

#![cfg(feature = "nasdaq_itch")]
#[allow(dead_code)] // Some wire builders are shared with runtime composition tests.
#[path = "../../support/nasdaq_bridge.rs"]
mod wire;
use of_adapters::*;
use of_core::{BookAction, Side};
use std::{
    collections::BTreeMap,
    num::NonZeroU32,
    time::{Duration, Instant},
};
use wire::*;
#[cfg(feature = "source-readiness")]
mod readiness;
mod recovery_evidence;
fn subscribed<C: ItchTradeClassifier>(
    adapter: &mut ItchMarketDataAdapter<C>,
    stock: &[u8; 8],
    depth: u16,
) {
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(stock),
            depth_levels: depth,
        })
        .unwrap();
}
fn classify(_: &ItchTradeEvidence<'_>) -> Option<ItchAggressorClassification> {
    Some(ItchAggressorClassification::new(
        Side::Ask,
        NonZeroU32::new(7).unwrap(),
    ))
}
fn book(out: &[RawEvent]) -> BTreeMap<(String, u8, u16), (i64, i64)> {
    let mut result = BTreeMap::new();
    for event in out {
        if let RawEvent::Book(b) = event {
            let key = (
                b.symbol.symbol.clone(),
                if b.side == Side::Bid { 0 } else { 1 },
                b.level,
            );
            if b.action == BookAction::Delete {
                result.remove(&key);
            } else {
                result.insert(key, (b.price, b.size));
            }
        }
    }
    result
}
#[test]
fn aggregated_ranks_scale_and_hidden_level_promotion_reach_canonical_events() {
    let messages = vec![
        add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1),
        add(2, 1, (b'B', 50, 100_000), b"AAPL    ", 2),
        add(3, 1, (b'B', 75, 99_000), b"AAPL    ", 3),
        add(4, 1, (b'B', 80, 98_000), b"AAPL    ", 4),
        add(5, 1, (b'S', 90, 101_000), b"AAPL    ", 5),
    ];
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, messages)],
        normalization(64, 6, 2),
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    assert_eq!(
        book(&out).get(&("AAPL".into(), 0, 0)),
        Some(&(10_000_000, 15_000))
    );
    assert_eq!(
        book(&out).get(&("AAPL".into(), 0, 1)),
        Some(&(9_900_000, 7_500))
    );
    source.send(&adapter, 11, &[&delete(1, 1, 11), &delete(2, 1, 12)]);
    through(&mut adapter, &mut out, 200, 12).unwrap();
    let levels = book(&out);
    assert_eq!(
        levels.get(&("AAPL".into(), 0, 0)),
        Some(&(9_900_000, 7_500))
    );
    assert_eq!(
        levels.get(&("AAPL".into(), 0, 1)),
        Some(&(9_800_000, 8_000))
    );
    assert_eq!(adapter.last_batch().unwrap().through_sequence, 12);
}
#[test]
fn execution_quotes_precede_explicitly_classified_trades_at_the_same_sequence() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
        )],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    out.clear();
    source.send(
        &adapter,
        11,
        &[
            &execute(1, 1, 25, 77, 20),
            &trade(1, b'B', 5, 101_000, 78, 21),
        ],
    );
    assert_eq!(through(&mut adapter, &mut out, 200, 12).unwrap(), 3);
    assert!(matches!(&out[0],RawEvent::Book(b) if b.sequence==11 && b.size==75));
    assert!(
        matches!(&out[1],RawEvent::Trade(t) if t.sequence==11 && t.size==25 && t.aggressor_side==Side::Ask)
    );
    assert!(matches!(&out[2],RawEvent::Trade(t) if t.sequence==12 && t.aggressor_side==Side::Ask));
    let observations = adapter.trade_observations();
    assert_eq!(observations[0].resting_side, Some(Side::Bid));
    assert_eq!(observations[1].wire_side, Some(ItchOrderSide::Buy));
    assert_eq!(observations[1].classification.unwrap().source().get(), 7);
    assert_eq!(observations[0].ts_recv_ns, 200);
    assert_eq!(adapter.normalization_status().classified_trades, 2);
}
#[test]
fn conservative_default_and_nonprintable_executions_never_fabricate_trade_sides() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
        )],
        normalization(32, 4, 0),
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    out.clear();
    source.send(
        &adapter,
        11,
        &[
            &trade(1, b'S', 5, 101_000, 77, 20),
            &priced_execution(1, 25, 78, 100_500, b'N'),
        ],
    );
    through(&mut adapter, &mut out, 200, 12).unwrap();
    assert!(out.iter().all(|e| matches!(e, RawEvent::Book(_))));
    assert_eq!(adapter.trade_observations().len(), 2);
    assert!(adapter
        .trade_observations()
        .iter()
        .all(|e| e.classification.is_none()));
    assert_eq!(adapter.normalization_status().unclassified_trades, 1);
    assert_eq!(adapter.normalization_status().nonprintable_trades, 1);
}
#[test]
fn later_conversion_error_preserves_output_counters_and_the_service_anchor() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
        )],
        normalization(32, 2, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let before = format!("{out:?}");
    let batch = adapter.last_batch();
    let counts = adapter.normalization_status();
    source.send(
        &adapter,
        11,
        &[
            &trade(1, b'B', 5, 100_000, 1, 20),
            &trade(1, b'S', 5, 100_001, 2, 21),
        ],
    );
    assert!(through(&mut adapter, &mut out, 200, 12)
        .unwrap_err()
        .to_string()
        .contains("InexactScale"));
    assert_eq!(format!("{out:?}"), before);
    assert_eq!(adapter.last_batch(), batch);
    assert_eq!(adapter.normalization_status(), counts);
    assert!(adapter.trade_observations().is_empty());
    assert_eq!(adapter.service_status().unwrap().last_sequence, Some(10));
    assert!(!adapter.health().connected);
}
#[test]
fn unknown_mapping_conflicting_stock_and_event_overflow_fail_before_publication() {
    for (events, message, error) in [
        (
            32,
            add(1, 3, (b'B', 1, 100_000), b"OTHER   ", 1),
            "UnknownLocate",
        ),
        (
            32,
            add(1, 1, (b'B', 1, 100_000), b"WRONG   ", 1),
            "SymbolMismatch",
        ),
    ] {
        let (source, mut adapter) = Source::adapter(
            vec![Reply::Snapshot(10, vec![])],
            normalization(events, 4, 0),
            ItchNoAggressor,
        );
        subscribed(&mut adapter, b"AAPL    ", 2);
        let mut out = Vec::new();
        ready(&mut adapter, &mut out, 100);
        source.send(&adapter, 11, &[&message]);
        assert!(through(&mut adapter, &mut out, 200, 11)
            .unwrap_err()
            .to_string()
            .contains(error));
        assert!(out.is_empty());
        assert_eq!(adapter.service_status().unwrap().last_sequence, Some(10));
    }
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(1, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    source.send(
        &adapter,
        11,
        &[
            &add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1),
            &execute(1, 1, 25, 5, 2),
        ],
    );
    assert!(through(&mut adapter, &mut out, 200, 12)
        .unwrap_err()
        .to_string()
        .contains("Capacity"));
    assert!(out.is_empty());
    assert_eq!(adapter.service_status().unwrap().last_sequence, Some(10));
}
#[test]
fn idle_subscription_depth_changes_and_unsubscribe_clear_stale_ranks() {
    let (_source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![
                add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1),
                add(2, 1, (b'B', 50, 99_000), b"AAPL    ", 2),
            ],
        )],
        normalization(32, 4, 0),
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(b"AAPL    "),
            depth_levels: 1,
        })
        .unwrap();
    adapter.poll_at(&mut out, 200).unwrap();
    assert_eq!(book(&out).len(), 1);
    adapter.unsubscribe(symbol(b"AAPL    ")).unwrap();
    adapter.poll_at(&mut out, 300).unwrap();
    assert!(book(&out).is_empty());
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(b"AAPL    "),
            depth_levels: 2,
        })
        .unwrap();
    adapter.poll_at(&mut out, 400).unwrap();
    assert_eq!(book(&out).len(), 2);
}
#[test]
fn unknown_instruments_are_ignored_only_under_explicit_policy() {
    let mut config = normalization(32, 4, 0);
    config.set_unmapped_policy(ItchUnmappedPolicy::Ignore);
    let (_source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![
                add(1, 3, (b'B', 100, 100_000), b"OTHER   ", 1),
                add(2, 1, (b'B', 5, 100_000), b"AAPL    ", 2),
            ],
        )],
        config,
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    assert_eq!(book(&out).len(), 1);
    assert_eq!(adapter.normalization_status().unmapped_orders, 1);
}
#[test]
fn regressing_receipt_time_does_not_consume_a_waiting_packet() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    source.send(&adapter, 11, &[&trade(1, b'B', 5, 100_000, 77, 20)]);
    assert!(adapter.poll_at(&mut out, 99).is_err());
    assert!(out.is_empty());
    through(&mut adapter, &mut out, 101, 11).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(adapter.trade_observations()[0].ts_recv_ns, 101);
}
#[test]
fn snapshot_trade_history_gap_is_rejected_unless_explicitly_authorized() {
    for allow in [false, true] {
        let mut config = normalization(32, 4, 0);
        if allow {
            config.set_snapshot_trade_policy(ItchSnapshotTradePolicy::AllowBookRecovery);
        }
        let (source, mut adapter) = Source::adapter(
            vec![
                Reply::Snapshot(10, vec![]),
                Reply::Snapshot(12, vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)]),
            ],
            config,
            classify,
        );
        subscribed(&mut adapter, b"AAPL    ", 2);
        let mut out = Vec::new();
        ready(&mut adapter, &mut out, 100);
        source.send(&adapter, 13, &[&trade(1, b'B', 5, 100_000, 77, 20)]);
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match adapter.poll_at(&mut out, 200) {
                Err(e) => {
                    assert!(!allow);
                    assert!(e.to_string().contains("TradeHistoryGap"));
                    break;
                }
                Ok(_) if adapter.service_status().unwrap().last_sequence == Some(13) => {
                    assert!(allow);
                    assert!(matches!(
                        adapter.last_batch().unwrap().trade_history,
                        ItchTradeHistory::SnapshotGap {
                            after: 10,
                            snapshot: 12
                        }
                    ));
                    break;
                }
                _ => {}
            }
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        if !allow {
            assert!(out.is_empty());
            assert_eq!(adapter.service_status().unwrap().last_sequence, Some(10));
        } else {
            assert_eq!(adapter.trade_observations().len(), 1);
            assert_eq!(adapter.trade_observations()[0].sequence, 13);
        }
    }
}

#[test]
fn cancellation_after_consumer_staging_never_resurrects_a_rejected_batch() {
    use std::sync::{Arc, Mutex};
    let token: Arc<Mutex<Option<transport::TransportCancellation>>> = Arc::new(Mutex::new(None));
    let cancel = token.clone();
    let classifier = move |e: &ItchTradeEvidence<'_>| {
        if let Some(token) = cancel.lock().unwrap().as_ref() {
            token.cancel();
        }
        classify(e)
    };
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![]), Reply::Hold],
        normalization(32, 4, 0),
        classifier,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let previous = adapter.last_batch();
    *token.lock().unwrap() = adapter.cancellation_token();
    source.send(&adapter, 11, &[&trade(1, b'B', 5, 100_000, 1, 20)]);
    assert!(through(&mut adapter, &mut out, 200, 11)
        .unwrap_err()
        .to_string()
        .contains("Cancelled"));
    assert!(out.is_empty());
    assert_eq!(adapter.last_batch(), previous);
    assert_eq!(adapter.service_status().unwrap().last_sequence, Some(10));
    *token.lock().unwrap() = None;
    adapter.connect().unwrap();
    adapter.poll_at(&mut out, 300).unwrap();
    assert!(out.is_empty());
    assert_eq!(adapter.last_batch(), previous);
    assert!(adapter.trade_observations().is_empty());
}

#[test]
fn overflow_day_bounds_and_broken_trade_corrections_fail_closed() {
    let cases = [
        (18, trade(1, b'B', 10, 100_000, 1, 20), "Overflow"),
        (
            0,
            trade(1, b'B', 5, 100_000, 1, 86_400_000_000_000),
            "Timestamp",
        ),
        (
            0,
            {
                let mut b = header(b'B', 0, 20);
                b.extend_from_slice(&1u64.to_be_bytes());
                b
            },
            "UnsupportedCorrection",
        ),
    ];
    for (quantity, payload, expected) in cases {
        let (source, mut adapter) = Source::adapter(
            vec![Reply::Snapshot(10, vec![])],
            normalization(32, 4, quantity),
            classify,
        );
        subscribed(&mut adapter, b"AAPL    ", 2);
        let mut out = Vec::new();
        ready(&mut adapter, &mut out, 100);
        source.send(&adapter, 11, &[&payload]);
        assert!(through(&mut adapter, &mut out, 200, 11)
            .unwrap_err()
            .to_string()
            .contains(expected));
        assert!(out.is_empty());
        assert_eq!(adapter.service_status().unwrap().last_sequence, Some(10));
    }
}

#[test]
fn two_mapped_symbols_keep_independent_rank_and_trade_identity() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![
                add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1),
                add(2, 2, (b'S', 80, 200_000), b"MSFT    ", 2),
            ],
        )],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    subscribed(&mut adapter, b"MSFT    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    source.send(
        &adapter,
        11,
        &[
            &execute(2, 2, 25, 77, 20),
            &trade(1, b'S', 5, 100_000, 78, 21),
        ],
    );
    through(&mut adapter, &mut out, 200, 12).unwrap();
    let books = book(&out);
    assert_eq!(books.get(&("AAPL".into(), 0, 0)), Some(&(100_000, 100)));
    assert_eq!(books.get(&("MSFT".into(), 1, 0)), Some(&(200_000, 55)));
    assert_eq!(adapter.trade_observations()[0].symbol, symbol(b"MSFT    "));
    assert_eq!(adapter.trade_observations()[1].symbol, symbol(b"AAPL    "));
}

#[test]
fn reordered_retransmission_preserves_original_receipts_and_wire_provenance() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    source.send(&adapter, 13, &[&trade(1, b'B', 5, 100_000, 13, 13)]);
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut request = [0; 20];
    loop {
        adapter.poll_at(&mut out, 200).unwrap();
        if source.recovery.recv_from(&mut request).is_ok() {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(u64::from_be_bytes(request[10..18].try_into().unwrap()), 11);
    let p11 = trade(1, b'S', 2, 100_000, 11, 11);
    let p12 = trade(1, b'B', 3, 100_000, 12, 12);
    let mut bytes = vec![0; 1024];
    let count = moldupd64::encode_moldupd64_packet(SESSION, 11, &[&p11, &p12], &mut bytes).unwrap();
    source
        .recovery
        .send_to(&bytes[..count], adapter.recovery_address().unwrap())
        .unwrap();
    ready(&mut adapter, &mut out, 300);
    let records = adapter.trade_observations();
    assert_eq!(records.len(), 3);
    assert_eq!(
        records
            .iter()
            .map(|r| (r.sequence, r.ts_recv_ns, r.retransmission))
            .collect::<Vec<_>>(),
        [(11, 300, true), (12, 300, true), (13, 200, false)]
    );
    assert_eq!(
        out.iter()
            .filter_map(|e| if let RawEvent::Trade(t) = e {
                Some(t.sequence)
            } else {
                None
            })
            .collect::<Vec<_>>(),
        [11, 12, 13]
    );
}

#[test]
fn priced_execution_and_cross_keep_independent_explicit_classifications() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
        )],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    out.clear();
    let mut cross = header(b'Q', 1, 21);
    cross.extend_from_slice(&30u64.to_be_bytes());
    cross.extend_from_slice(b"AAPL    ");
    cross.extend_from_slice(&101_000u32.to_be_bytes());
    cross.extend_from_slice(&78u64.to_be_bytes());
    cross.push(b'O');
    source.send(
        &adapter,
        11,
        &[&priced_execution(1, 10, 77, 100_500, b'Y'), &cross],
    );
    through(&mut adapter, &mut out, 200, 12).unwrap();
    assert!(matches!(&out[0],RawEvent::Book(b) if b.size==90));
    assert!(
        matches!(&out[1],RawEvent::Trade(t) if t.price==100_500 && t.size==10 && t.aggressor_side==Side::Ask)
    );
    assert!(
        matches!(&out[2],RawEvent::Trade(t) if t.price==101_000 && t.size==30 && t.aggressor_side==Side::Ask)
    );
    assert_eq!(
        adapter.trade_observations()[0].kind,
        ItchTradeKind::ExecutionWithPrice
    );
    assert_eq!(adapter.trade_observations()[1].kind, ItchTradeKind::Cross);
    assert_eq!(adapter.trade_observations()[1].wire_side, None);
    assert_eq!(adapter.trade_observations()[1].resting_side, None);
}

#[test]
fn host_resolved_source_midnight_can_differ_from_utc_midnight() {
    let mapping = ItchSymbolMapping::new(
        1,
        *b"AAPL    ",
        symbol(b"AAPL    "),
        FixedPointScale::new(4).unwrap(),
        FixedPointScale::new(0).unwrap(),
    )
    .unwrap();
    let epoch = 18_000_000_000_000;
    let config = ItchNormalizationConfig::new(vec![mapping], epoch, 2, 32).unwrap();
    let (source, mut adapter) =
        Source::adapter(vec![Reply::Snapshot(10, vec![])], config, classify);
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, epoch + 100);
    source.send(&adapter, 11, &[&trade(1, b'B', 5, 100_000, 77, 20)]);
    through(&mut adapter, &mut out, epoch + 200, 11).unwrap();
    assert!(matches!(&out[0],RawEvent::Trade(t) if t.ts_exchange_ns==epoch+20));
    assert_eq!(
        adapter.trade_observations()[0].order_reference_number,
        Some(0)
    );
}

#[test]
fn reconnect_preserves_trade_history_policy_across_a_new_snapshot_generation() {
    for allow in [false, true] {
        let mut config = normalization(32, 4, 0);
        if allow {
            config.set_snapshot_trade_policy(ItchSnapshotTradePolicy::AllowBookRecovery);
        }
        let (_source, mut adapter) = Source::adapter(
            vec![
                Reply::Snapshot(10, vec![]),
                Reply::Snapshot(12, vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)]),
            ],
            config,
            ItchNoAggressor,
        );
        subscribed(&mut adapter, b"AAPL    ", 2);
        let mut out = Vec::new();
        ready(&mut adapter, &mut out, 100);
        adapter.close();
        adapter.connect().unwrap();
        let result = through(&mut adapter, &mut out, 200, 12);
        if allow {
            result.unwrap();
            let batch = adapter.last_batch().unwrap();
            assert_eq!(batch.generation, 2);
            assert!(matches!(
                batch.trade_history,
                ItchTradeHistory::SnapshotGap {
                    after: 10,
                    snapshot: 12
                }
            ));
            assert_eq!(book(&out).len(), 1);
        } else {
            assert!(result.unwrap_err().to_string().contains("TradeHistoryGap"));
            assert!(out.is_empty());
            assert_eq!(adapter.last_batch().unwrap().through_sequence, 10);
        }
    }
}
