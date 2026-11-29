//! Tests decoding and state transitions for Nasdaq ITCH system events.
//!
//! The suite checks session-start, market-hours, and end-of-system-hours messages, including
//! invalid codes and ordering constraints. The decoded lifecycle state gates whether downstream
//! ITCH messages can be admitted.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::{decode_itch5, ItchMessage, ItchMessageType};
use of_adapters::{
    ItchSystemEventError, ItchSystemEventKind, ItchSystemEventTracker, ItchSystemEventUpdate,
};

fn payload(code: u8, timestamp: u64) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[0] = b'S';
    bytes[3..5].copy_from_slice(&7_u16.to_be_bytes());
    bytes[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    bytes[11] = code;
    bytes
}

#[test]
fn known_and_unknown_events_are_owned_observations_ordered_by_feed_sequence() {
    let mut tracker = ItchSystemEventTracker::default();
    assert_eq!(tracker.last(), None);
    let mut previous = None;
    for (index, (code, kind)) in [
        (b'O', ItchSystemEventKind::StartMessages),
        (b'S', ItchSystemEventKind::StartSystemHours),
        (b'Q', ItchSystemEventKind::StartMarketHours),
        (b'M', ItchSystemEventKind::EndMarketHours),
        (b'E', ItchSystemEventKind::EndSystemHours),
        (b'C', ItchSystemEventKind::EndMessages),
    ]
    .into_iter()
    .enumerate()
    {
        let sequence = 10 * index as u64;
        let timestamp = 100 - index as u64;
        let mut receive = payload(code, timestamp);
        let result = tracker.observe_payload(sequence, &receive).unwrap();
        receive.fill(0xff);
        let current = tracker.last().unwrap();
        assert_eq!(result, ItchSystemEventUpdate::Applied { previous, current });
        assert_eq!(current.kind(), kind);
        assert_eq!(current.kind().as_byte(), code);
        assert_eq!(current.sequence(), sequence);
        assert_eq!(current.header().timestamp_ns, timestamp);
        assert_eq!(current.header().stock_locate, 0);
        assert_eq!(current.header().tracking_number, 7);
        previous = Some(current);
    }
    // A later unknown code supersedes the known observation without guessing a phase.
    for code in 0..=u8::MAX {
        tracker
            .observe_payload(100 + u64::from(code), &payload(code, 1))
            .unwrap();
        let kind = tracker.last().unwrap().kind();
        assert_eq!(kind.as_byte(), code);
        if !b"OSQMEC".contains(&code) {
            assert_eq!(kind, ItchSystemEventKind::Unknown(code));
        }
    }
    let mut late_join = ItchSystemEventTracker::new();
    late_join.observe_payload(100, &payload(b'Q', 1)).unwrap();
    assert_eq!(
        late_join.last().unwrap().kind(),
        ItchSystemEventKind::StartMarketHours
    );
}

#[test]
fn duplicate_and_conflicting_sequences_never_overwrite_accepted_evidence() {
    let mut tracker = ItchSystemEventTracker::new();
    let original = payload(b'Q', 100);
    tracker.observe_payload(100, &original).unwrap();
    let before = tracker;
    let accepted = tracker.last().unwrap();
    for _ in 0..2 {
        assert_eq!(
            tracker.observe_payload(100, &original),
            Ok(ItchSystemEventUpdate::Duplicate { current: accepted })
        );
        assert_eq!(tracker, before);
    }
    for offset in [4, 10, 11] {
        let mut conflicting = original;
        conflicting[offset] = b'X';
        assert_eq!(
            tracker.observe_payload(100, &conflicting),
            Err(ItchSystemEventError::ConflictingSequence { sequence: 100 })
        );
        assert_eq!(tracker, before);
    }
    assert_eq!(
        tracker.observe_payload(99, &payload(b'O', 101)),
        Err(ItchSystemEventError::StaleSequence {
            last: 100,
            received: 99
        })
    );
    assert_eq!(tracker, before);
    tracker.observe_payload(101, &original).unwrap();
    assert_eq!(tracker.last().unwrap().sequence(), 101); // Same code at a new sequence is new evidence.
}

#[test]
fn malformed_raw_and_modified_typed_events_reject_atomically() {
    let mut tracker = ItchSystemEventTracker::new();
    let original = payload(b'Q', 100);
    tracker.observe_payload(100, &original).unwrap();
    let before = tracker;
    for length in 1..=14 {
        if length == 12 {
            continue;
        }
        let mut invalid = original.to_vec();
        invalid.resize(length, 0);
        assert!(matches!(
            tracker.observe_payload(101, &invalid),
            Err(ItchSystemEventError::Decode(_))
        ));
        assert_eq!(tracker, before);
    }
    assert!(matches!(
        tracker.observe_payload(101, b"?"),
        Err(ItchSystemEventError::Decode(_))
    ));
    let mut wrong_type = original;
    wrong_type[0] = b'W';
    assert_eq!(
        tracker.observe_payload(101, &wrong_type),
        Err(ItchSystemEventError::UnsupportedMessageType {
            message_type: ItchMessageType::MwcbStatus
        })
    );
    let mut nonzero = original;
    nonzero[1..3].copy_from_slice(&u16::MAX.to_be_bytes());
    assert_eq!(
        tracker.observe_payload(101, &nonzero),
        Err(ItchSystemEventError::InvalidStockLocate {
            stock_locate: u16::MAX
        })
    );
    let ItchMessage::SystemEvent(mut event) = decode_itch5(&original).unwrap() else {
        panic!("expected S");
    };
    event.header.message_type = ItchMessageType::StockTradingAction;
    assert_eq!(
        tracker.observe(101, &event),
        Err(ItchSystemEventError::UnsupportedMessageType {
            message_type: ItchMessageType::StockTradingAction
        })
    );
    event.header.message_type = ItchMessageType::SystemEvent;
    event.header.stock_locate = 7;
    assert_eq!(
        tracker.observe(101, &event),
        Err(ItchSystemEventError::InvalidStockLocate { stock_locate: 7 })
    );
    assert_eq!(tracker, before);
    tracker.observe_payload(101, &payload(b'M', 99)).unwrap();
    assert_eq!(
        tracker.last().unwrap().kind(),
        ItchSystemEventKind::EndMarketHours
    );
}

#[test]
fn sequence_exhaustion_and_day_restart_require_an_explicit_reset() {
    let mut tracker = ItchSystemEventTracker::new();
    let terminal = payload(b'C', 100);
    tracker.observe_payload(u64::MAX, &terminal).unwrap();
    let before = tracker;
    assert_eq!(
        tracker.observe_payload(u64::MAX, &terminal),
        Ok(ItchSystemEventUpdate::Duplicate {
            current: before.last().unwrap()
        })
    );
    assert!(matches!(
        tracker.observe_payload(0, &payload(b'O', 0)),
        Err(ItchSystemEventError::StaleSequence { .. })
    ));
    assert_eq!(tracker, before);
    tracker.reset();
    assert_eq!(tracker.last(), None);
    assert!(matches!(
        tracker.observe_payload(0, &payload(b'O', 0)).unwrap(),
        ItchSystemEventUpdate::Applied { previous: None, .. }
    ));
    assert_eq!(
        tracker.last().unwrap().kind(),
        ItchSystemEventKind::StartMessages
    );
    assert_eq!(tracker.last().unwrap().sequence(), 0);
}

#[test]
fn moldudp_system_events_update_observations_without_implicitly_resetting_the_book() {
    use of_adapters::{ItchOrder, NasdaqItchMoldUdp64Profile};
    let mut profile = NasdaqItchMoldUdp64Profile::for_session(b"SESSION123", 8).unwrap();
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
    let mut datagram = b"SESSION123".to_vec();
    datagram.extend_from_slice(&100_u64.to_be_bytes());
    datagram.extend_from_slice(&6_u16.to_be_bytes());
    for code in *b"OSQMEC" {
        datagram.extend_from_slice(&12_u16.to_be_bytes());
        datagram.extend_from_slice(&payload(code, 100));
    }
    let mut tracker = ItchSystemEventTracker::new();
    let mut observed = Vec::new();
    profile
        .on_datagram(&datagram, 12, |event| {
            let ItchMessage::SystemEvent(message) = event.message else {
                panic!("expected S");
            };
            observed.push(tracker.observe(event.sequence, &message).unwrap());
        })
        .unwrap();
    datagram.fill(0xff);
    assert_eq!(observed.len(), 6);
    assert_eq!(
        tracker.last().unwrap().kind(),
        ItchSystemEventKind::EndMessages
    );
    assert_eq!(tracker.last().unwrap().sequence(), 105);
    assert_eq!(profile.receiver().next_expected_sequence(), Some(106));
    assert_eq!(profile.order_book().get(99), Some(&order));
    assert!(profile.directory().is_empty());
}
