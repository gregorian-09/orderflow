//! Tests decoding and state handling for Nasdaq ITCH Reg SHO messages.
//!
//! The cases cover all supported action codes, locate-number ordering, repeated and stale updates,
//! and symbol changes. They protect the decoded market metadata path without coupling it to
//! order-book replay or runtime bridging.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::{decode_itch5, ItchMessage, ItchMessageType, ItchRegShoRestriction};
use of_adapters::{ItchRegShoAction, ItchRegShoError, ItchRegShoTable, ItchRegShoUpdate};

fn payload(locate: u16, stock: &[u8; 8], action: u8, timestamp: u64) -> [u8; 20] {
    let mut bytes = [0; 20];
    bytes[0] = b'Y';
    bytes[1..3].copy_from_slice(&locate.to_be_bytes());
    bytes[3..5].copy_from_slice(&17_u16.to_be_bytes());
    bytes[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    bytes[11..19].copy_from_slice(stock);
    bytes[19] = action;
    bytes
}

fn decoded(bytes: &[u8]) -> ItchRegShoRestriction<'_> {
    let ItchMessage::RegShoRestriction(record) = decode_itch5(bytes).unwrap() else {
        panic!("expected Y");
    };
    record
}

#[test]
fn copied_observations_preserve_all_action_codes_and_independent_locate_sequences() {
    let mut table = ItchRegShoTable::new();
    assert!(table.is_empty());
    assert_eq!(table.get(0), None);
    assert_eq!(table.get(7), None);
    assert_eq!(table.capacity(), 65_536);
    let mut receive = payload(7, b"AAPL    ", b'2', 100);
    assert!(matches!(
        table.observe_payload(40, &receive).unwrap(),
        ItchRegShoUpdate::Applied { previous: None, .. }
    ));
    receive.fill(0xff);
    let accepted = *table.get(7).unwrap();
    assert_eq!(accepted.stock(), b"AAPL    ");
    assert_eq!(accepted.header().tracking_number, 17);
    assert_eq!(accepted.header().timestamp_ns, 100);
    assert_eq!(accepted.sequence(), 40);
    assert_eq!(accepted.action(), ItchRegShoAction::RestrictionContinues);
    // A later observation of another symbol may have a lower feed sequence.
    table
        .observe_payload(1, &payload(u16::MAX, b"MSFT    ", b'0', 99))
        .unwrap();
    assert_eq!(table.len(), 2);
    for raw in 0..=u8::MAX {
        let previous = table.get(7).copied();
        let wire = payload(7, b"AAPL    ", raw, 1);
        let result = table.observe_payload(100 + u64::from(raw), &wire).unwrap();
        let current = *table.get(7).unwrap();
        assert_eq!(result, ItchRegShoUpdate::Applied { previous, current });
        let expected = match raw {
            b'0' => ItchRegShoAction::NoPriceTest,
            b'1' => ItchRegShoAction::IntradayRestriction,
            b'2' => ItchRegShoAction::RestrictionContinues,
            other => ItchRegShoAction::Unknown(other),
        };
        assert_eq!(current.action(), expected);
        assert_eq!(current.action().as_byte(), raw);
        assert_eq!(table.get(u16::MAX).unwrap().sequence(), 1);
        assert_eq!(table.len(), 2);
    }
}

#[test]
fn repeats_stale_updates_and_symbol_changes_preserve_accepted_state() {
    let mut table = ItchRegShoTable::new();
    let wire = payload(7, b"AAPL    ", b'1', 99);
    table.observe_payload(10, &wire).unwrap();
    let accepted = *table.get(7).unwrap();
    assert_eq!(
        table.observe_payload(10, &wire).unwrap(),
        ItchRegShoUpdate::Duplicate { current: accepted }
    );
    assert_eq!(
        table.observe_payload(9, &wire),
        Err(ItchRegShoError::StaleSequence {
            stock_locate: 7,
            last: 10,
            received: 9
        })
    );
    // Every retained field participates in same-sequence conflict detection.
    for offset in [3, 5, 11, 19] {
        let mut conflicting = wire;
        conflicting[offset] ^= 1;
        assert_eq!(
            table.observe_payload(10, &conflicting),
            Err(ItchRegShoError::ConflictingSequence {
                stock_locate: 7,
                sequence: 10
            })
        );
        assert_eq!(table.get(7), Some(&accepted));
    }
    assert_eq!(
        table.observe_payload(11, &payload(7, b"MSFT    ", b'0', 100)),
        Err(ItchRegShoError::SymbolMismatch { stock_locate: 7 })
    );
    assert_eq!(table.get(7), Some(&accepted));
    assert_eq!(table.len(), 1);
    table
        .observe_payload(11, &payload(7, b"AAPL    ", b'0', 1))
        .unwrap();
    assert_eq!(
        table.get(7).unwrap().action(),
        ItchRegShoAction::NoPriceTest
    );
    assert_eq!(table.get(7).unwrap().header().timestamp_ns, 1);
}

#[test]
fn malformed_raw_and_typed_inputs_cannot_partially_populate_or_replace() {
    let mut table = ItchRegShoTable::new();
    let wire = payload(7, b"AAPL    ", b'1', 99);
    table.observe_payload(10, &wire).unwrap();
    table
        .observe_payload(1, &payload(9, b"NVDA    ", b'2', 1))
        .unwrap();
    let accepted = *table.get(7).unwrap();
    let unrelated = *table.get(9).unwrap();
    for locate in [7, u16::MAX] {
        for stock in [&b""[..], b"ABCDEFG", b"ABCDEFGHI", b"AAPL   \xff"] {
            let mut candidate = decoded(&wire);
            candidate.header.stock_locate = locate;
            candidate.stock = stock;
            assert_eq!(
                table.observe(11, &candidate),
                Err(ItchRegShoError::InvalidStock)
            );
            assert_eq!(
                table.observe_message(11, &ItchMessage::RegShoRestriction(candidate)),
                Err(ItchRegShoError::InvalidStock)
            );
            assert_eq!(table.get(7), Some(&accepted));
            assert_eq!(table.get(9), Some(&unrelated));
            assert_eq!(table.get(u16::MAX), None);
            assert_eq!(table.len(), 2);
        }
    }
    let mut candidate = decoded(&wire);
    candidate.header.message_type = ItchMessageType::SystemEvent;
    assert_eq!(
        table.observe(11, &candidate),
        Err(ItchRegShoError::UnsupportedMessageType {
            message_type: ItchMessageType::SystemEvent
        })
    );
    candidate.header.message_type = ItchMessageType::RegShoRestriction;
    candidate.header.stock_locate = 0;
    assert_eq!(
        table.observe(11, &candidate),
        Err(ItchRegShoError::InvalidStockLocate)
    );
    let mut system = [0; 12];
    system[0] = b'S';
    system[11] = b'O';
    assert_eq!(
        table.observe_payload(11, &system),
        Err(ItchRegShoError::UnsupportedMessageType {
            message_type: ItchMessageType::SystemEvent
        })
    );
    assert!(matches!(
        table.observe_payload(11, &wire[..19]),
        Err(ItchRegShoError::Decode(_))
    ));
    let mut invalid = wire;
    invalid[11] = 0xff;
    assert!(matches!(
        table.observe_payload(11, &invalid),
        Err(ItchRegShoError::Decode(_))
    ));
    assert_eq!(table.get(7), Some(&accepted));
    assert_eq!(table.get(9), Some(&unrelated));
    assert_eq!(table.len(), 2);
    table
        .observe_payload(11, &payload(u16::MAX, b"MSFT    ", b'0', 1))
        .unwrap();
    assert_eq!(table.len(), 3);
}

#[test]
fn maximum_sequences_do_not_wrap_and_reset_allows_next_day_symbol_reuse() {
    let mut table = ItchRegShoTable::new();
    let wire = payload(u16::MAX, b"AAPL    ", b'1', 1);
    table.observe_payload(u64::MAX, &wire).unwrap();
    assert!(matches!(
        table.observe_payload(u64::MAX, &wire).unwrap(),
        ItchRegShoUpdate::Duplicate { .. }
    ));
    assert!(matches!(
        table.observe_payload(0, &wire),
        Err(ItchRegShoError::StaleSequence {
            last: u64::MAX,
            received: 0,
            ..
        })
    ));
    table.reset();
    assert!(table.is_empty());
    assert_eq!(table.get(u16::MAX), None);
    assert_eq!(table.capacity(), 65_536);
    table
        .observe_payload(0, &payload(u16::MAX, b"MSFT    ", b'?', 0))
        .unwrap();
    assert_eq!(table.len(), 1);
    assert_eq!(table.get(u16::MAX).unwrap().stock(), b"MSFT    ");
    assert_eq!(
        table.get(u16::MAX).unwrap().action(),
        ItchRegShoAction::Unknown(b'?')
    );
}

#[test]
fn fragmented_soup_events_route_into_owned_metadata_without_changing_the_book() {
    use of_adapters::soupbintcp::{
        encode_soupbintcp_packet, SoupBinTcpFramer, SoupBinTcpPacketType,
    };
    use of_adapters::{
        ItchOrder, ItchProjectedEvent, ItchSoupBinTcpEvent, NasdaqItchSoupBinTcpProfile,
    };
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
    let mut login = b"SESSION123".to_vec();
    login.extend_from_slice(b"00000000000000000010");
    let phases = [
        (SoupBinTcpPacketType::LoginAccepted, login),
        (
            SoupBinTcpPacketType::SequencedData,
            payload(7, b"AAPL    ", b'1', 100).to_vec(),
        ),
        (
            SoupBinTcpPacketType::SequencedData,
            payload(9, b"MSFT    ", b'2', 99).to_vec(),
        ),
        (
            SoupBinTcpPacketType::SequencedData,
            payload(7, b"AAPL    ", b'?', 98).to_vec(),
        ),
    ];
    let mut table = ItchRegShoTable::new();
    let mut projected = Vec::new();
    let mut receive = [0; 64];
    let mut storage = [0; 64];
    let mut framer = SoupBinTcpFramer::new(&mut storage, 40).unwrap();
    for (kind, payload) in phases {
        let length = encode_soupbintcp_packet(kind, &payload, &mut receive).unwrap();
        for chunk in receive[..length].chunks(3) {
            framer.push(chunk).unwrap();
            while let Some(packet) = framer.next_packet().unwrap() {
                if let ItchSoupBinTcpEvent::SequencedMessage {
                    sequence, message, ..
                } = profile
                    .on_server_packet_projected(packet, 999, |event| projected.push(event))
                    .unwrap()
                {
                    table.observe_message(sequence, &message).unwrap();
                }
            }
        }
        receive.fill(0xff);
    }
    framer.validate_end_of_input().unwrap();
    assert_eq!(table.len(), 2);
    assert_eq!(table.get(7).unwrap().stock(), b"AAPL    ");
    assert_eq!(table.get(7).unwrap().sequence(), 12);
    assert_eq!(
        table.get(7).unwrap().action(),
        ItchRegShoAction::Unknown(b'?')
    );
    assert_eq!(table.get(9).unwrap().sequence(), 11);
    assert_eq!(
        table.get(9).unwrap().action(),
        ItchRegShoAction::RestrictionContinues
    );
    assert_eq!(profile.session().next_sequence(), Some(13));
    assert_eq!(profile.order_book().get(99), Some(&order));
    assert_eq!(projected.len(), 3);
    assert!(projected
        .iter()
        .all(|event| matches!(event, ItchProjectedEvent::Control { .. })));
}
