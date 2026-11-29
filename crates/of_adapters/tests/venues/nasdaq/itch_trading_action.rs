//! Tests decoding and validating Nasdaq ITCH trading-action messages.
//!
//! The cases pin action/reason interpretation, fixed-width symbol handling, malformed input
//! rejection, and the decoded metadata consumed by directory and runtime admission logic. They do
//! not mutate the order book directly.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::{
    decode_itch5, itch5_message_length, itch5_wire_message_length, ItchDecodeError, ItchMessage,
    ItchMessageType,
};
use of_adapters::soupbintcp::{encode_soupbintcp_packet, SoupBinTcpFramer, SoupBinTcpPacketType};
use of_adapters::{
    ItchProjectedEvent, ItchSoupBinTcpEvent, ItchSoupBinTcpProfileError,
    NasdaqItchSoupBinTcpProfile,
};

// Pinned 2015-03-06 specification, section 4.2.2: four reason bytes end at 25.
const ACTION: &[u8; 25] = b"H\x00\x07\x00\x09\x00\x00\x00\x01\x02\x03AAPL    H T1  ";

#[test]
fn canonical_and_legacy_lengths_preserve_the_same_borrowed_trading_action() {
    let mut legacy = ACTION.to_vec();
    legacy.push(0xff); // The legacy trailing byte remains ignored.
    assert_eq!(itch5_wire_message_length(b'H'), Some(25));
    assert_eq!(itch5_message_length(b'H'), Some(26));
    assert_eq!(ItchMessageType::StockTradingAction.expected_length(), 26);
    assert_eq!(
        decode_itch5(ACTION).unwrap(),
        decode_itch5(&legacy).unwrap()
    );
    for payload in [ACTION.as_slice(), legacy.as_slice()] {
        let ItchMessage::StockTradingAction(action) = decode_itch5(payload).unwrap() else {
            panic!("wrong payload type");
        };
        assert_eq!(action.header.stock_locate, 7);
        assert_eq!(action.header.tracking_number, 9);
        assert_eq!(action.header.timestamp_ns, 0x0001_0203);
        assert_eq!(action.stock, b"AAPL    ");
        assert_eq!(action.trading_state, b'H');
        assert_eq!(action.reserved, b' ');
        assert_eq!(action.reason, b"T1  ");
        assert_eq!(action.stock.as_ptr(), payload[11..].as_ptr());
        assert_eq!(action.reason.as_ptr(), payload[21..].as_ptr());
    }
}

#[test]
fn truncation_extensions_and_non_ascii_fields_keep_legacy_error_contracts() {
    for length in 1..=29 {
        if [25, 26].contains(&length) {
            continue;
        }
        let mut payload = ACTION.to_vec();
        payload.resize(length, 0);
        assert_eq!(
            decode_itch5(&payload),
            Err(ItchDecodeError::InvalidLength {
                message_type: ItchMessageType::StockTradingAction,
                expected: 26,
                actual: length,
            })
        );
    }
    for length in [25, 26] {
        for (offset, field) in [(11, "stock"), (24, "trading action reason")] {
            let mut payload = ACTION.to_vec();
            payload.resize(length, 0);
            payload[offset] = 0xff;
            assert!(
                matches!(decode_itch5(&payload), Err(ItchDecodeError::NonAscii { field: actual, offset: actual_offset, value: 0xff }) if actual == field && actual_offset == offset)
            );
        }
    }
    // Raw enum-like bytes remain observable rather than silently reinterpreted.
    let mut future = *ACTION;
    future[19] = b'?';
    assert!(
        matches!(decode_itch5(&future), Ok(ItchMessage::StockTradingAction(action)) if action.trading_state == b'?')
    );
}

#[test]
fn canonical_length_inventory_decodes_all_pinned_message_types() {
    for (message_type, length) in [
        (b'S', 12),
        (b'R', 39),
        (b'H', 25),
        (b'Y', 20),
        (b'L', 26),
        (b'V', 35),
        (b'W', 12),
        (b'K', 28),
        (b'A', 36),
        (b'F', 40),
        (b'E', 31),
        (b'C', 36),
        (b'X', 23),
        (b'D', 19),
        (b'U', 35),
        (b'P', 44),
        (b'Q', 40),
        (b'B', 19),
        (b'I', 50),
        (b'N', 20),
    ] {
        assert_eq!(itch5_wire_message_length(message_type), Some(length));
        let mut payload = vec![b' '; length];
        payload[0] = message_type;
        let message = decode_itch5(&payload).unwrap();
        assert_eq!(message.message_type().as_byte(), message_type);
        assert_eq!(message.message_type().wire_length(), length);
        if message_type != b'H' {
            assert_eq!(itch5_message_length(message_type), Some(length));
        }
    }
    assert_eq!(itch5_wire_message_length(b'?'), None);
}

fn feed_soup(
    profile: &mut NasdaqItchSoupBinTcpProfile,
    kind: SoupBinTcpPacketType,
    payload: &[u8],
    events: &mut Vec<ItchProjectedEvent>,
) -> Result<Option<(u64, u8)>, ItchSoupBinTcpProfileError> {
    let mut wire = [0; 128];
    let length = encode_soupbintcp_packet(kind, payload, &mut wire).unwrap();
    let mut storage = [0; 128];
    let mut framer = SoupBinTcpFramer::new(&mut storage, 64).unwrap();
    let mut accepted = None;
    for chunk in wire[..length].chunks(2) {
        framer.push(chunk).unwrap();
        while let Some(packet) = framer.next_packet().unwrap() {
            if let ItchSoupBinTcpEvent::SequencedMessage {
                sequence,
                message: ItchMessage::StockTradingAction(action),
                ..
            } = profile.on_server_packet_projected(packet, 999, |event| events.push(event))?
            {
                accepted = Some((sequence, action.trading_state));
            }
        }
    }
    framer.validate_end_of_input().unwrap();
    Ok(accepted)
}

#[test]
fn fragmented_soup_trading_action_validation_preserves_sequence_on_rejection() {
    let mut profile = NasdaqItchSoupBinTcpProfile::new(8).unwrap();
    profile.begin_login().unwrap();
    let mut login = b"SESSION123".to_vec();
    login.extend_from_slice(b"00000000000000000100");
    let mut events = Vec::new();
    feed_soup(
        &mut profile,
        SoupBinTcpPacketType::LoginAccepted,
        &login,
        &mut events,
    )
    .unwrap();
    assert_eq!(profile.session().next_sequence(), Some(100));
    assert!(matches!(
        feed_soup(
            &mut profile,
            SoupBinTcpPacketType::SequencedData,
            &ACTION[..24],
            &mut events
        ),
        Err(ItchSoupBinTcpProfileError::ItchDecode(
            ItchDecodeError::InvalidLength {
                expected: 26,
                actual: 24,
                ..
            }
        ))
    ));
    assert_eq!(profile.session().next_sequence(), Some(100));
    assert!(events.is_empty());
    assert_eq!(
        feed_soup(
            &mut profile,
            SoupBinTcpPacketType::SequencedData,
            ACTION,
            &mut events
        )
        .unwrap(),
        Some((100, b'H'))
    );
    let mut legacy = ACTION.to_vec();
    legacy.push(0xff);
    assert_eq!(
        feed_soup(
            &mut profile,
            SoupBinTcpPacketType::SequencedData,
            &legacy,
            &mut events
        )
        .unwrap(),
        Some((101, b'H'))
    );
    let mut invalid = *ACTION;
    invalid[21] = 0xff;
    assert!(feed_soup(
        &mut profile,
        SoupBinTcpPacketType::SequencedData,
        &invalid,
        &mut events
    )
    .is_err());
    assert_eq!(profile.session().next_sequence(), Some(102));
    assert_eq!(events.len(), 2);
    let mut resumed = *ACTION;
    resumed[19] = b'T';
    assert_eq!(
        feed_soup(
            &mut profile,
            SoupBinTcpPacketType::SequencedData,
            &resumed,
            &mut events
        )
        .unwrap(),
        Some((102, b'T'))
    );
    assert_eq!(profile.session().next_sequence(), Some(103));
    for (event, sequence) in events.iter().zip(100..103) {
        assert!(
            matches!(event, ItchProjectedEvent::Control { message_type: ItchMessageType::StockTradingAction, stock_locate: 7, sequence: actual, ts_exchange_ns: 0x0001_0203, ts_recv_ns: 999 } if *actual == sequence)
        );
    }
    assert!(profile.order_book().is_empty());
    assert!(profile.directory().is_empty());
}

#[test]
fn moldudp_rejects_bad_action_before_admitting_sequence_then_accepts_canonical_retry() {
    use of_adapters::{ItchMoldUdp64ProfileError, NasdaqItchMoldUdp64Profile};
    let packet = |payload: &[u8]| {
        let mut wire = b"SESSION123".to_vec();
        wire.extend_from_slice(&100_u64.to_be_bytes());
        wire.extend_from_slice(&1_u16.to_be_bytes());
        wire.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        wire.extend_from_slice(payload);
        wire
    };
    let mut profile = NasdaqItchMoldUdp64Profile::for_session(b"SESSION123", 8).unwrap();
    let mut events = Vec::new();
    assert!(matches!(
        profile.on_datagram_projected(&packet(&ACTION[..24]), 26, 999, |event| events.push(event)),
        Err(ItchMoldUdp64ProfileError::ItchDecode(_))
    ));
    assert_eq!(profile.receiver().next_expected_sequence(), None);
    assert!(events.is_empty());
    profile
        .on_datagram_projected(&packet(ACTION), 25, 999, |event| events.push(event))
        .unwrap();
    assert_eq!(profile.receiver().next_expected_sequence(), Some(101));
    assert_eq!(events.len(), 1);
    assert!(matches!(
        events[0],
        ItchProjectedEvent::Control {
            sequence: 100,
            message_type: ItchMessageType::StockTradingAction,
            ..
        }
    ));
    assert!(profile.order_book().is_empty());
}
