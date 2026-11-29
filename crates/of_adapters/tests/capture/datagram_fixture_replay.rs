//! Tests deterministic venue-workflow replay from captured datagram fixtures.
//!
//! The integration cases verify atomic delivery failures and drive a CME duplicate/gap/recovery
//! admission journey using saved packet boundaries. Fixtures make the workflow reproducible without
//! a multicast socket or live exchange feed; they do not substitute for independent licensed wire
//! evidence.

use of_adapters::{
    CmeMdpChannelAdmission, CmeMdpChannelError, CmeMdpChannelSequencer, CmeMdpFeed, DatagramBatch,
    DatagramBatchLimits, DatagramFixtureReplay,
};

#[test]
fn failed_delivery_is_atomic_and_retry_preserves_packet_boundaries() {
    let packets: &[&[u8]] = &[b"abc", b"", b"d"];
    let batch = DatagramBatch::new(packets, DatagramBatchLimits::new(3, 3, 4).unwrap()).unwrap();
    let mut replay = DatagramFixtureReplay::new(batch);
    for available in 0..3 {
        let mut short = [0xa5; 2];
        for _ in 0..2 {
            let error = replay.next_into(&mut short[..available]).unwrap_err();
            assert_eq!((error.required(), error.available()), (3, available));
            assert_eq!(short, [0xa5; 2]);
            assert_eq!(replay.remaining(), 3);
        }
    }
    let mut receive = [0xa5; 4];
    assert_eq!(replay.next_into(&mut receive).unwrap(), Some(3));
    assert_eq!(receive, [b'a', b'b', b'c', 0xa5]);
    assert_eq!(replay.next_into(&mut []).unwrap(), Some(0));
    assert_eq!(replay.next_into(&mut receive).unwrap(), Some(1));
    assert_eq!(receive, [b'd', b'b', b'c', 0xa5]);
    for _ in 0..2 {
        assert_eq!(replay.next_into(&mut receive).unwrap(), None);
        assert_eq!(receive, [b'd', b'b', b'c', 0xa5]);
    }
    replay.rewind();
    assert_eq!(replay.remaining(), 3);
    assert_eq!(replay.next_into(&mut receive).unwrap(), Some(3));
    assert_eq!(&receive[..3], b"abc");
}

#[test]
fn empty_fixture_is_stably_exhausted() {
    let batch = DatagramBatch::new(&[], DatagramBatchLimits::new(1, 1, 1).unwrap()).unwrap();
    let mut replay = DatagramFixtureReplay::new(batch);
    replay.rewind();
    assert_eq!(replay.remaining(), 0);
    assert_eq!(replay.next_into(&mut []).unwrap(), None);
}

#[test]
fn replay_drives_cme_duplicate_gap_and_recovery_admission_deterministically() {
    // CME technical header followed by one size-prefixed SBE message.
    let mut first = vec![100, 0, 0, 0];
    first.extend_from_slice(&1_000_u64.to_le_bytes());
    first.extend_from_slice(&[11, 0, 2, 0, 7, 0, 9, 0, 1, 2, 3]);
    let mut after_gap = first.clone();
    after_gap[..4].copy_from_slice(&102_u32.to_le_bytes());
    let mut late = first.clone();
    late[..4].copy_from_slice(&101_u32.to_le_bytes());
    let packets: &[&[u8]] = &[&first, &first, b"bad", &after_gap, &late];
    let batch = DatagramBatch::new(packets, DatagramBatchLimits::new(5, 23, 95).unwrap()).unwrap();
    let mut replay = DatagramFixtureReplay::new(batch);
    let mut receive = [0; 23];

    for _ in 0..2 {
        let mut channel = CmeMdpChannelSequencer::new();
        let mut outcomes = Vec::new();
        while let Some(length) = replay.next_into(&mut receive).unwrap() {
            let outcome = match channel.admit_bytes(CmeMdpFeed::A, &receive[..length]) {
                Ok(CmeMdpChannelAdmission::First { packet }) => {
                    assert_eq!(packet.sequence(), 100);
                    "first"
                }
                Ok(CmeMdpChannelAdmission::Duplicate {
                    sequence: 100,
                    expected: 101,
                    ..
                }) => "duplicate",
                Err(CmeMdpChannelError::Decode(_)) => {
                    assert_eq!(channel.next_sequence(), Some(101));
                    assert!(!channel.recovery_required());
                    "malformed"
                }
                Ok(CmeMdpChannelAdmission::Gap {
                    expected: 101,
                    received: 102,
                    missing: 1,
                    ..
                }) => "gap",
                Ok(CmeMdpChannelAdmission::AwaitingRecovery {
                    expected: 101,
                    received: 101,
                    ..
                }) => "blocked",
                other => panic!("unexpected channel admission: {other:?}"),
            };
            outcomes.push(outcome);
        }
        assert_eq!(
            outcomes,
            ["first", "duplicate", "malformed", "gap", "blocked"]
        );
        assert!(channel.recovery_required());
        assert_eq!(replay.remaining(), 0);
        replay.rewind();
    }
}
