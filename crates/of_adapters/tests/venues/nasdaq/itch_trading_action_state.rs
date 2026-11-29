//! Tests stateful application of Nasdaq ITCH trading-action messages.
//!
//! The suite verifies accepted status transitions, stale/repeated message handling, and
//! preservation of prior state after invalid updates. It complements `itch_trading_action`, which
//! focuses on wire decoding rather than the state owner.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::{decode_itch5, ItchMessage, ItchMessageType};
use of_adapters::{
    ItchTradingActionError, ItchTradingActionTable, ItchTradingActionUpdate, ItchTradingState,
};

fn action(locate: u16, stock: &[u8; 8], state: u8, timestamp: u64) -> [u8; 25] {
    let mut wire = [0; 25];
    wire[0] = b'H';
    wire[1..3].copy_from_slice(&locate.to_be_bytes());
    wire[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    wire[11..19].copy_from_slice(stock);
    wire[19] = state;
    wire[20] = b' ';
    wire[21..25].copy_from_slice(b"T1  ");
    wire
}

#[test]
fn transitions_use_feed_sequence_and_unknown_bytes_never_report_trading() {
    let mut table = ItchTradingActionTable::new();
    assert_eq!(table.get(7), None);
    assert!(table.is_empty());
    let mut previous = None;
    for (sequence, raw, expected, timestamp) in [
        (10, b'H', ItchTradingState::Halted, 400),
        (11, b'P', ItchTradingState::Paused, 300),
        (12, b'Q', ItchTradingState::QuotationOnly, 200),
        (13, b'T', ItchTradingState::Trading, 100),
        (14, b'?', ItchTradingState::Unknown(b'?'), 99),
    ] {
        let mut receive = action(7, b"AAPL    ", raw, timestamp);
        let update = table.observe_payload(sequence, &receive).unwrap();
        let current = *table.get(7).unwrap();
        assert_eq!(
            update,
            ItchTradingActionUpdate::Applied { previous, current }
        );
        receive.fill(0xff);
        assert_eq!(current.stock(), b"AAPL    ");
        assert_eq!(current.reason(), b"T1  ");
        assert_eq!(current.reserved(), b' ');
        assert_eq!(current.header().timestamp_ns, timestamp);
        assert_eq!(current.state(), expected);
        assert_eq!(current.state().as_byte(), raw);
        assert_eq!(current.state().is_trading(), raw == b'T');
        previous = Some(current);
    }
    assert_eq!(table.len(), 1);
    // Exhaust all raw byte values through actual admission, including non-ASCII flags.
    for raw in 0..=u8::MAX {
        table
            .observe_payload(100 + u64::from(raw), &action(7, b"AAPL    ", raw, 1))
            .unwrap();
        let state = table.get(7).unwrap().state();
        assert_eq!(state.as_byte(), raw);
        assert_eq!(state.is_trading(), raw == b'T');
    }
}

#[test]
fn repeats_are_idempotent_and_all_conflicts_leave_accepted_entries_unchanged() {
    let mut table = ItchTradingActionTable::new();
    let wire = action(7, b"AAPL    ", b'T', 100);
    table.observe_payload(10, &wire).unwrap();
    table
        .observe_payload(1, &action(8, b"MSFT    ", b'H', 1))
        .unwrap();
    let accepted = *table.get(7).unwrap();
    let other = *table.get(8).unwrap();
    let mut legacy = wire.to_vec();
    legacy.push(0xff);
    for payload in [wire.as_slice(), legacy.as_slice()] {
        assert_eq!(
            table.observe_payload(10, payload),
            Ok(ItchTradingActionUpdate::Duplicate { current: accepted })
        );
    }
    for offset in [4, 10, 11, 19, 20, 21] {
        let mut conflict = wire;
        conflict[offset] = b'X';
        assert_eq!(
            table.observe_payload(10, &conflict),
            Err(ItchTradingActionError::ConflictingSequence {
                stock_locate: 7,
                sequence: 10
            })
        );
        assert_eq!(table.get(7), Some(&accepted));
        assert_eq!(table.get(8), Some(&other));
        assert_eq!(table.len(), 2);
    }
    assert_eq!(
        table.observe_payload(9, &wire),
        Err(ItchTradingActionError::StaleSequence {
            stock_locate: 7,
            last: 10,
            received: 9
        })
    );
    assert_eq!(
        table.observe_payload(11, &action(7, b"MSFT    ", b'T', 101)),
        Err(ItchTradingActionError::SymbolMismatch { stock_locate: 7 })
    );
    assert_eq!(table.get(7), Some(&accepted));
    table
        .observe_payload(11, &action(7, b"AAPL    ", b'H', 1))
        .unwrap();
    assert_eq!(table.get(7).unwrap().state(), ItchTradingState::Halted);
    assert_eq!(table.get(8), Some(&other));
}

#[test]
fn malformed_payloads_and_mutated_decoded_views_are_atomic_without_panics() {
    let mut table = ItchTradingActionTable::new();
    let wire = action(7, b"AAPL    ", b'T', 100);
    table.observe_payload(10, &wire).unwrap();
    let accepted = *table.get(7).unwrap();
    assert!(matches!(
        table.observe_payload(11, &wire[..24]),
        Err(ItchTradingActionError::Decode(_))
    ));
    assert!(matches!(
        table.observe_payload(11, b"?"),
        Err(ItchTradingActionError::Decode(_))
    ));
    let mut system = [0; 12];
    system[0] = b'S';
    assert_eq!(
        table.observe_payload(11, &system),
        Err(ItchTradingActionError::UnsupportedMessageType {
            message_type: ItchMessageType::SystemEvent
        })
    );
    assert_eq!(
        table.observe_payload(11, &action(0, b"AAPL    ", b'H', 101)),
        Err(ItchTradingActionError::InvalidStockLocate)
    );
    let ItchMessage::StockTradingAction(original) = decode_itch5(&wire).unwrap() else {
        panic!("expected H");
    };
    for field in ["stock", "reason"] {
        for bytes in [&b""[..], &[0xff; 8][..]] {
            let mut modified = original;
            if field == "stock" {
                modified.stock = bytes;
            } else {
                modified.reason = bytes;
            }
            assert_eq!(
                table.observe(11, &modified),
                Err(ItchTradingActionError::InvalidAlphaField { field })
            );
        }
    }
    let mut modified = original;
    modified.header.message_type = ItchMessageType::SystemEvent;
    assert_eq!(
        table.observe(11, &modified),
        Err(ItchTradingActionError::UnsupportedMessageType {
            message_type: ItchMessageType::SystemEvent
        })
    );
    assert_eq!(table.get(0), None);
    assert_eq!(table.get(7), Some(&accepted));
    assert_eq!(table.len(), 1);
    table.observe(11, &original).unwrap();
    assert_eq!(table.get(7).unwrap().sequence(), 11);
}

#[test]
fn locate_and_sequence_boundaries_are_independent_and_reset_allows_day_reuse() {
    let mut table = ItchTradingActionTable::default();
    table
        .observe_payload(u64::MAX, &action(1, b"AAPL    ", b'T', 100))
        .unwrap();
    table
        .observe_payload(0, &action(u16::MAX, b"MSFT    ", b'H', 1))
        .unwrap();
    let last = *table.get(1).unwrap();
    assert_eq!(
        table.observe_payload(u64::MAX, &action(1, b"AAPL    ", b'T', 100)),
        Ok(ItchTradingActionUpdate::Duplicate { current: last })
    );
    assert!(matches!(
        table.observe_payload(u64::MAX - 1, &action(1, b"AAPL    ", b'H', 99)),
        Err(ItchTradingActionError::StaleSequence { .. })
    ));
    assert_eq!(table.len(), 2);
    assert_eq!(table.capacity(), 65_536);
    table.reset();
    assert!(table.is_empty());
    assert_eq!(table.get(1), None);
    assert_eq!(table.get(u16::MAX), None);
    table
        .observe_payload(0, &action(1, b"MSFT    ", b'Q', 0))
        .unwrap();
    assert_eq!(table.get(1).unwrap().stock(), b"MSFT    ");
    assert_eq!(table.get(1).unwrap().sequence(), 0);
}

#[test]
fn fragmented_soup_profile_events_update_the_table_without_mutating_the_book() {
    use of_adapters::soupbintcp::{
        encode_soupbintcp_packet, SoupBinTcpFramer, SoupBinTcpPacketType,
    };
    use of_adapters::{ItchOrder, ItchSoupBinTcpEvent, NasdaqItchSoupBinTcpProfile};

    let mut profile = NasdaqItchSoupBinTcpProfile::new(8).unwrap();
    let order = ItchOrder {
        order_reference_number: 99,
        stock_locate: 7,
        buy_sell_indicator: b'B',
        shares: 100,
        stock: *b"AAPL    ",
        price: 100_000,
        attribution: [b' '; 4],
        has_attribution: false,
    };
    profile.install_order_book_snapshot(&[order]).unwrap();
    profile.begin_login().unwrap();
    let mut table = ItchTradingActionTable::new();
    let mut login = b"SESSION123".to_vec();
    login.extend_from_slice(b"00000000000000000010");
    let mut phases = vec![(SoupBinTcpPacketType::LoginAccepted, login)];
    phases.extend((*b"HPQT?").map(|state| {
        (
            SoupBinTcpPacketType::SequencedData,
            action(7, b"AAPL    ", state, 100).to_vec(),
        )
    }));
    let mut receive = [0; 64];
    let mut storage = [0; 64];
    let mut framer = SoupBinTcpFramer::new(&mut storage, 40).unwrap();
    for (kind, payload) in phases {
        let length = encode_soupbintcp_packet(kind, &payload, &mut receive).unwrap();
        for chunk in receive[..length].chunks(2) {
            framer.push(chunk).unwrap();
            while let Some(packet) = framer.next_packet().unwrap() {
                if let ItchSoupBinTcpEvent::SequencedMessage {
                    sequence,
                    message: ItchMessage::StockTradingAction(action),
                    ..
                } = profile.on_server_packet(packet).unwrap()
                {
                    table.observe(sequence, &action).unwrap();
                    assert_eq!(
                        table.get(7).unwrap().state().as_byte(),
                        action.trading_state
                    );
                }
            }
        }
        receive.fill(0xff);
    }
    framer.validate_end_of_input().unwrap();
    let observed = table.get(7).unwrap();
    assert_eq!(observed.sequence(), 14);
    assert_eq!(observed.state(), ItchTradingState::Unknown(b'?'));
    assert!(!observed.state().is_trading());
    assert_eq!(observed.stock(), b"AAPL    ");
    assert_eq!(observed.reason(), b"T1  ");
    assert_eq!(profile.session().next_sequence(), Some(15));
    assert_eq!(profile.order_book().get(99), Some(&order));
    assert!(profile.directory().is_empty());
}
