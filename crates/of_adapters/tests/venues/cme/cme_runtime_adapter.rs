//! Public CME MarketDataAdapter bridge lifecycle and failure guarantees.
//!
//! Test cases include `recovery_snapshot_exports_exact_subscribed_baseline_with_host_receipt_time`,
//! `recovery_snapshot_rejects_out_of_range_receipt_time_without_mutating_adapter`,
//! `complete_event_flows_from_definition_and_baseline_to_polled_runtime_event`,
//! `unsorted_recovery_snapshots_remain_joined_to_their_instrument_definitions`, among related
//! boundary cases. The file is grouped under `crates/of_adapters/tests/venues/cme` beside
//! `cme_buffered`, `cme_instrument_definition`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_adapters::{
    AdapterError, CmeMdpDecimalPriceScale, CmeMdpFeed, CmeMdpMatchEventLimits, CmeMdpMbpLevel,
    CmeMdpMbpRecoverySession, CmeMdpMbpSide, CmeMdpMbpUpdate, CmeMdpMbpUpdateAction,
    CmeMdpRuntimeAdapter, CmeMdpRuntimeAdapterError, MarketDataAdapter, RawEvent, SubscribeReq,
};
use of_core::{BookAction, Side, SymbolId};

fn definition_message(security_id: i32) -> Vec<u8> {
    definition_message_with_symbol(security_id, b"ESM6", b'A', 1_000)
}

fn definition_message_with(security_id: i32, action: u8, update_time_ns: u64) -> Vec<u8> {
    definition_message_with_symbol(security_id, b"ESM6", action, update_time_ns)
}

fn definition_message_with_symbol(
    security_id: i32,
    symbol: &[u8],
    action: u8,
    update_time_ns: u64,
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(300);
    for field in [224_u16, 54, 1, 13] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    let mut root = vec![0_u8; 224];
    root[5] = action;
    root[6..14].copy_from_slice(&update_time_ns.to_le_bytes());
    root[14] = 17;
    root[15..17].copy_from_slice(&7_i16.to_le_bytes());
    root[17] = 2;
    root[35..55].fill(b' ');
    root[35..35 + symbol.len()].copy_from_slice(symbol);
    root[55..59].copy_from_slice(&security_id.to_le_bytes());
    root[91..99].copy_from_slice(&25_000_000_i64.to_le_bytes());
    root[99..107].copy_from_slice(&10_000_000_i64.to_le_bytes());
    bytes.extend_from_slice(&root);
    bytes.extend_from_slice(&[9, 0, 0]); // NoEvents.
    bytes.extend_from_slice(&[4, 0, 1]); // One NoMDFeedTypes entry.
    bytes.extend_from_slice(b"GBX\x0a");
    bytes.extend_from_slice(&[4, 0, 1]); // One InstrumentAttribute entry.
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // Nonfractional display.
    bytes.extend_from_slice(&[5, 0, 0]); // NoLotTypeRules.
    bytes
}

fn template_46(
    sequence: u32,
    security_id: i32,
    rpt_sequence: u32,
    action: u8,
    price: i64,
) -> Vec<u8> {
    let mut message = vec![0_u8; 2];
    for field in [11_u16, 46, 1, 13] {
        message.extend_from_slice(&field.to_le_bytes());
    }
    message.extend_from_slice(&(u64::from(sequence) * 1_000).to_le_bytes());
    message.extend_from_slice(&[0x80, 0, 0]); // One event ends in this message.
    message.extend_from_slice(&[32, 0, 1]); // One 32-byte MBP row.
    message.extend_from_slice(&price.to_le_bytes());
    message.extend_from_slice(&5_i32.to_le_bytes());
    message.extend_from_slice(&security_id.to_le_bytes());
    message.extend_from_slice(&rpt_sequence.to_le_bytes());
    message.extend_from_slice(&1_i32.to_le_bytes());
    message.extend_from_slice(&[1, action, b'0', 0, 0, 0, 0, 0]);
    message.extend_from_slice(&[24, 0, 0, 0, 0, 0, 0, 0]); // Empty MBO group.
    let size = u16::try_from(message.len()).unwrap();
    message[..2].copy_from_slice(&size.to_le_bytes());

    let mut packet = Vec::with_capacity(12 + message.len());
    packet.extend_from_slice(&sequence.to_le_bytes());
    packet.extend_from_slice(&(u64::from(sequence) * 10_000).to_le_bytes());
    packet.extend_from_slice(&message);
    packet
}

fn session(packet_sequence: u32, rpt_sequence: u32) -> CmeMdpMbpRecoverySession<4> {
    session_for(7, packet_sequence, rpt_sequence)
}

fn session_for(
    security_id: i32,
    packet_sequence: u32,
    rpt_sequence: u32,
) -> CmeMdpMbpRecoverySession<4> {
    let mut session = CmeMdpMbpRecoverySession::new(security_id, 2).unwrap();
    session
        .mark_live(
            packet_sequence,
            rpt_sequence,
            u64::from(rpt_sequence) * 1_000,
        )
        .unwrap();
    session
}

fn ready_adapter(output_capacity: usize) -> CmeMdpRuntimeAdapter<4, 16> {
    ready_adapter_with_session(output_capacity, session(10, 10))
}

fn ready_adapter_with_session(
    output_capacity: usize,
    baseline: CmeMdpMbpRecoverySession<4>,
) -> CmeMdpRuntimeAdapter<4, 16> {
    let mut adapter =
        CmeMdpRuntimeAdapter::new(CmeMdpDecimalPriceScale::new(2).unwrap(), output_capacity)
            .unwrap();
    adapter
        .apply_definition_message(&definition_message(7))
        .unwrap();
    adapter
        .install_baseline(
            1,
            10,
            &[baseline],
            CmeMdpMatchEventLimits::new(4096, 8192, 16, 8, 32, 4, 4, 100).unwrap(),
        )
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: SymbolId {
                venue: "CME".into(),
                symbol: "ESM6".into(),
            },
            depth_levels: 1,
        })
        .unwrap();
    adapter
}

#[test]
fn recovery_snapshot_exports_exact_subscribed_baseline_with_host_receipt_time() {
    let mut baseline = session(9, 9);
    baseline
        .observe_incremental(
            10,
            10,
            10_000,
            CmeMdpMbpUpdate::new(
                7,
                CmeMdpMbpSide::Bid,
                CmeMdpMbpUpdateAction::New,
                1,
                CmeMdpMbpLevel::new(120_000_000_000, 5, 1),
            ),
        )
        .unwrap();
    let adapter = ready_adapter_with_session(8, baseline);

    let snapshots = adapter.recovery_snapshots(2_000).unwrap();

    assert_eq!(snapshots.len(), 1);
    let snapshot = &snapshots[0];
    assert_eq!(snapshot.symbol.venue, "CME");
    assert_eq!(snapshot.symbol.symbol, "ESM6");
    assert_eq!(snapshot.last_sequence, 10);
    assert_eq!(snapshot.ts_exchange_ns, 10_000);
    assert_eq!(snapshot.ts_recv_ns, 2_000);
    assert_eq!(snapshot.bids.len(), 1);
    assert_eq!(snapshot.bids[0].level, 1);
    assert_eq!(snapshot.bids[0].price, 120);
    assert_eq!(snapshot.bids[0].size, 5);
    assert!(snapshot.asks.is_empty());
}

#[test]
fn recovery_snapshot_rejects_out_of_range_receipt_time_without_mutating_adapter() {
    let adapter = ready_adapter(8);

    assert!(matches!(
        adapter.recovery_snapshots(i64::MAX as u64 + 1),
        Err(CmeMdpRuntimeAdapterError::InvalidSnapshotTimestamp)
    ));
    assert!(adapter.is_ready());
}

#[test]
fn complete_event_flows_from_definition_and_baseline_to_polled_runtime_event() {
    let mut adapter = ready_adapter(8);
    assert_eq!(
        adapter
            .on_datagram(
                CmeMdpFeed::A,
                &template_46(11, 7, 11, 0, 120_000_000_000),
                2_000,
                2_100,
            )
            .unwrap(),
        1
    );
    assert!(adapter.is_ready());

    let mut events = Vec::new();
    assert_eq!(adapter.poll(&mut events).unwrap(), 1);
    let [RawEvent::Book(book)] = events.as_slice() else {
        panic!("one completed CME futures change must produce a book event");
    };
    assert_eq!(book.symbol.venue, "CME");
    assert_eq!(book.symbol.symbol, "ESM6");
    assert_eq!(book.price, 120);
    assert_eq!(book.size, 5);
    assert_eq!(book.side, Side::Bid);
    assert_eq!(book.action, BookAction::Upsert);
    assert_eq!(book.sequence, 11);
    assert_eq!(book.ts_exchange_ns, 11_000);
    assert_eq!(book.ts_recv_ns, 2_100);
}

#[test]
fn unsorted_recovery_snapshots_remain_joined_to_their_instrument_definitions() {
    let mut adapter =
        CmeMdpRuntimeAdapter::<4, 16>::new(CmeMdpDecimalPriceScale::new(2).unwrap(), 8).unwrap();
    adapter
        .apply_definition_message(&definition_message(7))
        .unwrap();
    adapter
        .apply_definition_message(&definition_message_with_symbol(9, b"YMZ6", b'A', 1_000))
        .unwrap();
    adapter
        .install_baseline(
            1,
            10,
            &[session_for(9, 10, 20), session_for(7, 10, 10)],
            CmeMdpMatchEventLimits::new(4096, 8192, 16, 8, 32, 4, 4, 100).unwrap(),
        )
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: SymbolId {
                venue: "CME".into(),
                symbol: "ESM6".into(),
            },
            depth_levels: 1,
        })
        .unwrap();

    assert_eq!(
        adapter
            .on_datagram(
                CmeMdpFeed::A,
                &template_46(11, 7, 11, 0, 120_000_000_000),
                2_000,
                2_100,
            )
            .unwrap(),
        1
    );
    let mut events = Vec::new();
    assert_eq!(adapter.poll(&mut events).unwrap(), 1);
    let [RawEvent::Book(book)] = events.as_slice() else {
        panic!("the ESM6 row must map to its matching subscribed identity");
    };
    assert_eq!(book.symbol.symbol, "ESM6");
}

#[test]
fn packet_gap_closes_readiness_until_a_new_complete_event_baseline_is_installed() {
    let mut adapter = ready_adapter(8);
    let gap = adapter.on_datagram(
        CmeMdpFeed::A,
        &template_46(12, 7, 11, 0, 120_000_000_000),
        2_000,
        2_100,
    );
    assert!(matches!(gap, Err(CmeMdpRuntimeAdapterError::MatchEvent(_))));
    assert!(!adapter.is_ready());

    adapter
        .restart_after_recovery(2, 12, &[session(12, 10)])
        .unwrap();
    assert!(adapter.is_ready());
    assert_eq!(
        adapter
            .on_datagram(
                CmeMdpFeed::B,
                &template_46(13, 7, 11, 0, 120_000_000_000),
                3_000,
                3_100,
            )
            .unwrap(),
        1
    );
}

#[test]
fn updated_definition_invalidates_old_books_until_a_matching_snapshot_is_installed() {
    let mut adapter = ready_adapter(8);
    adapter
        .apply_definition_message(&definition_message_with(7, b'M', 1_001))
        .unwrap();
    adapter
        .apply_definition_message(&definition_message_with_symbol(9, b"YMZ6", b'A', 1_000))
        .unwrap();
    assert!(!adapter.is_ready());

    adapter
        .restart_after_recovery(2, 10, &[session_for(9, 10, 20), session(10, 10)])
        .unwrap();
    assert!(adapter.is_ready());
    assert_eq!(
        adapter
            .on_datagram(
                CmeMdpFeed::A,
                &template_46(11, 7, 11, 0, 120_000_000_000),
                2_000,
                2_100,
            )
            .unwrap(),
        1
    );
}

#[test]
fn output_capacity_failure_keeps_accepted_output_and_fails_closed() {
    let mut adapter = ready_adapter(1);
    adapter
        .on_datagram(
            CmeMdpFeed::A,
            &template_46(11, 7, 11, 0, 120_000_000_000),
            2_000,
            2_100,
        )
        .unwrap();
    let overflow = adapter.on_datagram(
        CmeMdpFeed::A,
        &template_46(12, 7, 12, 5, 121_000_000_000),
        3_000,
        3_100,
    );
    assert!(matches!(
        overflow,
        Err(CmeMdpRuntimeAdapterError::CapacityExceeded { capacity: 1 })
    ));
    assert!(!adapter.is_ready());

    let mut events = Vec::new();
    assert_eq!(adapter.poll(&mut events).unwrap(), 1);
    let [RawEvent::Book(book)] = events.as_slice() else {
        panic!("the previously accepted event must remain pollable");
    };
    assert_eq!(book.price, 120);
}

#[test]
fn rejected_definition_and_poll_reservation_leave_owned_state_unchanged() {
    let mut adapter = ready_adapter(8);
    let malformed = adapter.apply_definition_message(&[0; 4]);
    assert!(matches!(
        malformed,
        Err(CmeMdpRuntimeAdapterError::DefinitionDecode(_))
    ));
    assert!(adapter.is_ready());

    let mut events = vec![RawEvent::Book(of_core::BookUpdate {
        symbol: SymbolId {
            venue: "TEST".into(),
            symbol: "KEEP".into(),
        },
        side: Side::Bid,
        level: 1,
        price: 1,
        size: 1,
        action: BookAction::Upsert,
        sequence: 1,
        ts_exchange_ns: 1,
        ts_recv_ns: 1,
    })];
    assert_eq!(adapter.poll(&mut events).unwrap(), 0);
    assert_eq!(events.len(), 1);
    let RawEvent::Book(book) = &events[0] else {
        panic!("existing caller output must be preserved");
    };
    assert_eq!(book.symbol.symbol, "KEEP");
}

#[test]
fn connect_requires_a_baseline_and_adapter_reports_bridge_mode() {
    let mut adapter =
        CmeMdpRuntimeAdapter::<4, 16>::new(CmeMdpDecimalPriceScale::new(2).unwrap(), 8).unwrap();
    assert!(matches!(
        adapter.connect(),
        Err(AdapterError::NotConfigured(_))
    ));
    assert_eq!(
        adapter.operational_status().mode,
        of_adapters::AdapterRuntimeMode::Bridge
    );
}
