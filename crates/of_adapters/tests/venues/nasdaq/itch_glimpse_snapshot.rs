//! Tests decoding and applying Nasdaq GLIMPSE snapshot records.
//!
//! The cases cover snapshot framing, symbol/sequence metadata, order contents, and
//! malformed/truncated records before admission to the buffered recovery path. GLIMPSE acquisition
//! itself remains an external transport responsibility.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::decode_itch5;
use of_adapters::soupbintcp::{encode_soupbintcp_packet, SoupBinTcpFramer, SoupBinTcpPacketType};
use of_adapters::{
    ItchGlimpseOrderSnapshot, ItchGlimpseSnapshotError, ItchOrderBookRecovery,
    ItchOrderBookRecoveryError, ItchOrderBookSnapshotError, RecoveryError, RecoveryOperation,
    RecoveryState, SequenceDomain,
};

#[path = "../../support/mod.rs"]
mod support;
use support::itch::{add, cancel, coordinator, order, state};

fn marker(sequence: u64) -> Vec<u8> {
    format!("G{sequence:020}").into_bytes()
}

#[test]
fn fragmented_soup_snapshot_installs_then_discards_overlap_and_replays_live_tail() {
    let mut recovery = coordinator(2);
    recovery.mark_live(10).unwrap();
    recovery
        .observe_message(11, &decode_itch5(&add(99)).unwrap())
        .unwrap();
    recovery
        .observe_message(13, &decode_itch5(&add(42)).unwrap())
        .unwrap();
    let tail = cancel(42);
    recovery
        .observe_message(14, &decode_itch5(&tail).unwrap())
        .unwrap();
    assert_eq!(recovery.state(), RecoveryState::GapDetected);

    let mut snapshot = ItchGlimpseOrderSnapshot::new(2).unwrap();
    let before = state(&recovery);
    assert_eq!(
        snapshot.install_into(&mut recovery),
        Err(ItchGlimpseSnapshotError::MissingSnapshotEnd)
    );
    assert_eq!(state(&recovery), before);

    let mut attributed = add(43);
    attributed[0] = b'F';
    attributed.extend_from_slice(b"TEST");
    let mut storage = [0; 64];
    let mut framer = SoupBinTcpFramer::new(&mut storage, 40).unwrap();
    let mut receive = [0; 64];
    for payload in [add(42), attributed, marker(13)] {
        let length =
            encode_soupbintcp_packet(SoupBinTcpPacketType::SequencedData, &payload, &mut receive)
                .unwrap();
        for chunk in receive[..length].chunks(3) {
            framer.push(chunk).unwrap();
            while let Some(packet) = framer.next_packet().unwrap() {
                snapshot
                    .push_payload(packet.sequenced_data().unwrap())
                    .unwrap();
            }
        }
        receive.fill(0xff); // Collected fields must survive receive-buffer reuse.
    }
    framer.validate_end_of_input().unwrap();
    snapshot.install_into(&mut recovery).unwrap();
    assert_eq!(recovery.state(), RecoveryState::Replaying);
    assert_eq!(recovery.last_sequence(), Some(13));
    assert_eq!(recovery.buffered_incrementals(), 2);
    assert_eq!(recovery.order_book().get(99), None);
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 100)));
    assert_eq!(
        recovery.order_book().get(43).unwrap().attribution(),
        Some(b"TEST")
    );
    recovery.discard_replayed(13).unwrap();
    assert!(recovery
        .observe_message(14, &decode_itch5(&tail).unwrap())
        .unwrap()
        .is_applied());
    recovery.complete_replay().unwrap();
    assert_eq!(recovery.state(), RecoveryState::Live);
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 75)));
    assert_eq!(snapshot.snapshot_sequence(), Some(13));
    assert_eq!(snapshot.len(), 2);
}

#[test]
fn malformed_terminal_markers_do_not_seal_or_lose_collected_orders() {
    let mut snapshot = ItchGlimpseOrderSnapshot::new(1).unwrap();
    snapshot.push_payload(&add(42)).unwrap();
    let mut non_digit = marker(13);
    non_digit[10] = b'?';
    for payload in [
        b"G".to_vec(),
        non_digit,
        b"G18446744073709551616".to_vec(),
        [marker(13), vec![0]].concat(),
    ] {
        assert!(matches!(
            snapshot.push_payload(&payload),
            Err(ItchGlimpseSnapshotError::Decode(_))
        ));
        assert_eq!(snapshot.snapshot_sequence(), None);
        assert_eq!(snapshot.len(), 1);
        let mut recovery = coordinator(1);
        assert_eq!(
            snapshot.install_into(&mut recovery),
            Err(ItchGlimpseSnapshotError::MissingSnapshotEnd)
        );
        assert_eq!(recovery.last_sequence(), None);
    }
    snapshot.push_payload(&marker(13)).unwrap();
    let mut recovery = coordinator(1);
    snapshot.install_into(&mut recovery).unwrap();
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 100)));
}

#[test]
fn invalid_duplicate_and_excess_orders_preserve_the_candidate() {
    let mut snapshot = ItchGlimpseOrderSnapshot::new(2).unwrap();
    snapshot.push_payload(&add(42)).unwrap();
    assert!(matches!(
        snapshot.push_payload(&add(42)),
        Err(ItchGlimpseSnapshotError::Snapshot(
            ItchOrderBookSnapshotError::DuplicateOrder { .. }
        ))
    ));
    assert!(matches!(
        snapshot.push_payload(&cancel(42)),
        Err(ItchGlimpseSnapshotError::Snapshot(
            ItchOrderBookSnapshotError::UnsupportedMessageType { .. }
        ))
    ));
    let mut invalid = add(43);
    invalid[19] = b'?'; // Invalid side in an otherwise decodable add.
    assert!(matches!(
        snapshot.push_payload(&invalid),
        Err(ItchGlimpseSnapshotError::Snapshot(
            ItchOrderBookSnapshotError::InvalidOrder { .. }
        ))
    ));
    assert_eq!(snapshot.len(), 1);
    snapshot.push_payload(&add(43)).unwrap();
    assert_eq!(
        snapshot.push_payload(&add(44)),
        Err(ItchGlimpseSnapshotError::Snapshot(
            ItchOrderBookSnapshotError::CapacityExceeded {
                capacity: 2,
                required: 3
            }
        ))
    );
    assert_eq!(snapshot.len(), 2);
    assert_eq!(snapshot.snapshot_sequence(), None);
    snapshot.push_payload(&marker(13)).unwrap();
    let mut recovery = coordinator(1);
    snapshot.install_into(&mut recovery).unwrap();
    assert_eq!(recovery.order_book().len(), 2);
    assert_eq!(recovery.order_book().get(42), Some(&order(42, 100)));
    assert_eq!(recovery.order_book().get(43), Some(&order(43, 100)));
}

#[test]
fn installation_errors_preserve_both_sides_and_allow_retry_into_another_book() {
    let mut snapshot = ItchGlimpseOrderSnapshot::new(2).unwrap();
    snapshot.push_payload(&add(42)).unwrap();
    snapshot.push_payload(&add(43)).unwrap();
    snapshot.push_payload(&marker(13)).unwrap();

    let mut recovery = ItchOrderBookRecovery::new(SequenceDomain::Channel, 1, 1).unwrap();
    recovery.mark_live(10).unwrap();
    recovery
        .observe_message(11, &decode_itch5(&add(99)).unwrap())
        .unwrap();
    let live = state(&recovery);
    assert_eq!(
        snapshot.install_into(&mut recovery),
        Err(ItchGlimpseSnapshotError::Recovery(
            ItchOrderBookRecoveryError::Recovery(RecoveryError::InvalidTransition {
                state: RecoveryState::Live,
                operation: RecoveryOperation::InstallSnapshot
            })
        ))
    );
    assert_eq!(state(&recovery), live);

    recovery
        .observe_message(13, &decode_itch5(&add(42)).unwrap())
        .unwrap();
    let gap = state(&recovery);
    assert_eq!(
        snapshot.install_into(&mut recovery),
        Err(ItchGlimpseSnapshotError::Recovery(
            ItchOrderBookRecoveryError::Snapshot(ItchOrderBookSnapshotError::CapacityExceeded {
                capacity: 1,
                required: 2
            })
        ))
    );
    assert_eq!(state(&recovery), gap);
    assert_eq!(snapshot.len(), 2);
    assert_eq!(snapshot.snapshot_sequence(), Some(13));

    let mut larger = coordinator(1);
    snapshot.install_into(&mut larger).unwrap();
    assert_eq!(larger.order_book().len(), 2);
    assert_eq!(larger.last_sequence(), Some(13));
}

#[test]
fn sealing_rejects_further_input_until_reset_and_allows_empty_zero_boundary() {
    let mut snapshot = ItchGlimpseOrderSnapshot::new(1).unwrap();
    snapshot.push_payload(&add(42)).unwrap();
    snapshot.push_payload(&marker(u64::MAX)).unwrap();
    for payload in [marker(u64::MAX), marker(0), add(43), Vec::new()] {
        assert_eq!(
            snapshot.push_payload(&payload),
            Err(ItchGlimpseSnapshotError::AlreadyComplete { sequence: u64::MAX })
        );
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot.snapshot_sequence(), Some(u64::MAX));
    }
    snapshot.reset();
    assert_eq!(snapshot.capacity(), 1);
    assert!(snapshot.is_empty());
    assert_eq!(snapshot.snapshot_sequence(), None);
    snapshot.push_payload(&marker(0)).unwrap();
    let mut recovery = coordinator(1);
    snapshot.install_into(&mut recovery).unwrap();
    assert!(recovery.order_book().is_empty());
    assert_eq!(recovery.last_sequence(), Some(0));
    assert_eq!(recovery.state(), RecoveryState::Replaying);
    recovery.complete_replay().unwrap();
    assert_eq!(recovery.state(), RecoveryState::Live);
    snapshot.reset();
    snapshot.push_payload(&add(43)).unwrap();
    snapshot.push_payload(&marker(10)).unwrap();
    let mut second = coordinator(1);
    snapshot.install_into(&mut second).unwrap();
    assert_eq!(second.order_book().get(43), Some(&order(43, 100)));
}
