//! Tests the Nasdaq ITCH market-wide circuit-breaker state model.
//!
//! The cases verify threshold-level transitions, invalid/repeated updates, and retention of state
//! for downstream market-status decisions. This metadata path is separate from ordinary order-level
//! book updates.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::{decode_itch5, ItchMessage, ItchMessageType};
use of_adapters::{ItchMwcbError, ItchMwcbLevel, ItchMwcbTracker, ItchMwcbUpdate};

fn header(kind: u8, timestamp: u64) -> [u8; 11] {
    let mut bytes = [0; 11];
    bytes[0] = kind;
    bytes[3..5].copy_from_slice(&7_u16.to_be_bytes());
    bytes[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    bytes
}

fn levels(prices: [u64; 3], timestamp: u64) -> [u8; 35] {
    let mut bytes = [0; 35];
    bytes[..11].copy_from_slice(&header(b'V', timestamp));
    bytes[11..19].copy_from_slice(&prices[0].to_be_bytes());
    bytes[19..27].copy_from_slice(&prices[1].to_be_bytes());
    bytes[27..35].copy_from_slice(&prices[2].to_be_bytes());
    bytes
}

fn status(level: u8, timestamp: u64) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[..11].copy_from_slice(&header(b'W', timestamp));
    bytes[11] = level;
    bytes
}

#[test]
fn independent_provenance_preserves_status_across_level_updates_and_unknown_codes() {
    let mut tracker = ItchMwcbTracker::new();
    assert_eq!(
        (tracker.levels(), tracker.status(), tracker.last_sequence()),
        (None, None, None)
    );
    tracker.observe_payload(7, &status(b'1', 100)).unwrap(); // A late join may see status first.
    assert_eq!(tracker.levels(), None);
    assert_eq!(tracker.status().unwrap().level(), ItchMwcbLevel::One);
    let first_status = tracker.status();
    let raw_prices = [91_234_567_890, 86_000_000_000, 80_000_000_000];
    let mut receive = levels(raw_prices, 99);
    assert!(matches!(
        tracker.observe_payload(9, &receive).unwrap(),
        ItchMwcbUpdate::LevelsApplied { previous: None, .. }
    ));
    receive.fill(0xff);
    assert_eq!(tracker.levels().unwrap().prices(), raw_prices);
    assert_eq!(tracker.levels().unwrap().sequence(), 9);
    assert_eq!(tracker.levels().unwrap().header().timestamp_ns, 99);
    assert_eq!(tracker.status(), first_status);
    for (sequence, raw, expected) in [
        (10, b'1', ItchMwcbLevel::One),
        (11, b'2', ItchMwcbLevel::Two),
        (12, b'3', ItchMwcbLevel::Three),
    ] {
        let previous = tracker.status();
        let result = tracker.observe_payload(sequence, &status(raw, 98)).unwrap();
        let current = tracker.status().unwrap();
        assert_eq!(result, ItchMwcbUpdate::StatusApplied { previous, current });
        assert_eq!(current.level(), expected);
        assert_eq!(current.header().stock_locate, 0);
    }
    let breached = tracker.status();
    tracker
        .observe_payload(13, &levels([0, u64::MAX, 1], 1))
        .unwrap();
    assert_eq!(tracker.status(), breached);
    assert_eq!(tracker.levels().unwrap().prices(), [0, u64::MAX, 1]);
    for raw in 0..=u8::MAX {
        tracker
            .observe_payload(100 + u64::from(raw), &status(raw, 0))
            .unwrap();
        let observed = tracker.status().unwrap();
        assert_eq!(observed.level().as_byte(), raw);
        if !b"123".contains(&raw) {
            assert_eq!(observed.level(), ItchMwcbLevel::Unknown(raw));
        }
        assert_eq!(tracker.levels().unwrap().sequence(), 13);
    }
}

#[test]
fn both_message_kinds_share_ordering_and_only_the_latest_sequence_can_repeat() {
    let mut tracker = ItchMwcbTracker::new();
    let prices = levels([3, 2, 1], 100);
    tracker.observe_payload(100, &prices).unwrap();
    tracker.observe_payload(101, &status(b'1', 99)).unwrap();
    let before = tracker;
    assert_eq!(
        tracker.observe_payload(101, &status(b'1', 99)),
        Ok(ItchMwcbUpdate::Duplicate { sequence: 101 })
    );
    assert_eq!(
        tracker.observe_payload(100, &prices),
        Err(ItchMwcbError::StaleSequence {
            last: 101,
            received: 100
        })
    );
    assert_eq!(
        tracker.observe_payload(101, &prices),
        Err(ItchMwcbError::ConflictingSequence { sequence: 101 })
    );
    assert_eq!(
        tracker.observe_payload(101, &status(b'2', 99)),
        Err(ItchMwcbError::ConflictingSequence { sequence: 101 })
    );
    assert_eq!(tracker, before);
    tracker.observe_payload(102, &prices).unwrap();
    let before = tracker;
    assert_eq!(
        tracker.observe_payload(102, &prices),
        Ok(ItchMwcbUpdate::Duplicate { sequence: 102 })
    );
    for offset in [4, 10, 18, 26, 34] {
        let mut conflicting = prices;
        conflicting[offset] ^= 1;
        assert_eq!(
            tracker.observe_payload(102, &conflicting),
            Err(ItchMwcbError::ConflictingSequence { sequence: 102 })
        );
        assert_eq!(tracker, before);
    }
    assert_eq!(tracker.status().unwrap().sequence(), 101);
    assert_eq!(tracker.last_sequence(), Some(102));
}

#[test]
fn raw_and_modified_typed_validation_errors_preserve_both_observations() {
    let mut tracker = ItchMwcbTracker::new();
    let v = levels([3, 2, 1], 100);
    let w = status(b'2', 99);
    tracker.observe_payload(10, &v).unwrap();
    tracker.observe_payload(11, &w).unwrap();
    let before = tracker;
    for payload in [v.as_slice(), w.as_slice()] {
        for length in [payload.len() - 1, payload.len() + 1] {
            let mut malformed = payload.to_vec();
            malformed.resize(length, 0);
            assert!(matches!(
                tracker.observe_payload(12, &malformed),
                Err(ItchMwcbError::Decode(_))
            ));
        }
        let mut invalid = payload.to_vec();
        invalid[1..3].copy_from_slice(&u16::MAX.to_be_bytes());
        assert_eq!(
            tracker.observe_payload(12, &invalid),
            Err(ItchMwcbError::InvalidStockLocate {
                stock_locate: u16::MAX
            })
        );
    }
    let mut system = [0; 12];
    system[0] = b'S';
    assert_eq!(
        tracker.observe_payload(12, &system),
        Err(ItchMwcbError::UnsupportedMessageType {
            message_type: ItchMessageType::SystemEvent
        })
    );
    for mut message in [decode_itch5(&v).unwrap(), decode_itch5(&w).unwrap()] {
        let expected = message.message_type();
        match &mut message {
            ItchMessage::MwcbDeclineLevel(levels) => {
                levels.header.message_type = ItchMessageType::MwcbStatus
            }
            ItchMessage::MwcbStatus(status) => {
                status.header.message_type = ItchMessageType::MwcbDeclineLevel
            }
            _ => panic!("expected MWCB"),
        }
        assert_eq!(
            tracker.observe_message(12, &message),
            Err(ItchMwcbError::HeaderTypeMismatch {
                expected,
                actual: message.message_type()
            })
        );
    }
    assert_eq!(tracker, before);
    tracker.observe_payload(12, &status(b'3', 1)).unwrap();
    assert_eq!(tracker.status().unwrap().level(), ItchMwcbLevel::Three);
}

#[test]
fn sequence_boundary_and_reset_do_not_infer_a_clear_breach_or_threshold_set() {
    let mut tracker = ItchMwcbTracker::default();
    let wire = levels([u64::MAX, 0, 1], 1);
    tracker.observe_payload(u64::MAX, &wire).unwrap();
    let before = tracker;
    assert_eq!(
        tracker.observe_payload(u64::MAX, &wire),
        Ok(ItchMwcbUpdate::Duplicate { sequence: u64::MAX })
    );
    assert!(matches!(
        tracker.observe_payload(0, &status(b'1', 0)),
        Err(ItchMwcbError::StaleSequence { .. })
    ));
    assert_eq!(tracker, before);
    tracker.reset();
    assert_eq!(
        (tracker.levels(), tracker.status(), tracker.last_sequence()),
        (None, None, None)
    );
    tracker.observe_payload(0, &status(b'?', 0)).unwrap();
    assert_eq!(tracker.levels(), None);
    assert_eq!(
        tracker.status().unwrap().level(),
        ItchMwcbLevel::Unknown(b'?')
    );
    tracker.observe_payload(1, &wire).unwrap();
    assert_eq!(tracker.status().unwrap().sequence(), 0);
    assert_eq!(tracker.last_sequence(), Some(1));
}

#[test]
fn fragmented_soup_updates_both_observations_without_mutating_the_displayed_book() {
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
            levels([300, 200, 100], 100).to_vec(),
        ),
        (
            SoupBinTcpPacketType::SequencedData,
            status(b'2', 99).to_vec(),
        ),
        (
            SoupBinTcpPacketType::SequencedData,
            status(b'?', 98).to_vec(),
        ),
    ];
    let mut tracker = ItchMwcbTracker::new();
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
                    tracker.observe_message(sequence, &message).unwrap();
                }
            }
        }
        receive.fill(0xff);
    }
    framer.validate_end_of_input().unwrap();
    assert_eq!(tracker.levels().unwrap().prices(), [300, 200, 100]);
    assert_eq!(tracker.levels().unwrap().sequence(), 10);
    assert_eq!(tracker.status().unwrap().sequence(), 12);
    assert_eq!(
        tracker.status().unwrap().level(),
        ItchMwcbLevel::Unknown(b'?')
    );
    assert_eq!(profile.session().next_sequence(), Some(13));
    assert_eq!(profile.order_book().get(99), Some(&order));
    assert_eq!(projected.len(), 3);
    assert!(projected.iter().all(|event| matches!(
        event,
        ItchProjectedEvent::Control {
            stock_locate: 0,
            ..
        }
    )));
}
