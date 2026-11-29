//! Wire-to-book bounded retention, multi-instrument snapshots and atomic replay.
//!
//! Test cases include `canonical_message_sizes_and_whole_packet_validation_preserve_legacy_api`,
//! `live_multi_instrument_application_is_atomic_and_keeps_quiet_channel_progress`,
//! `channel_reset_invalidates_books_and_requires_a_newer_complete_baseline`,
//! `channel_reset_itself_closes_books_when_its_packet_follows_a_gap`, among related boundary cases.
//! The file is grouped under `crates/of_adapters/tests/venues/cme` beside
//! `cme_instrument_definition`, `cme_match_event`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_adapters::{
    CmeMdpBufferedAdmission as Admission, CmeMdpBufferedChannelResetOutcome as ResetOutcome,
    CmeMdpBufferedError as Error, CmeMdpBufferedRecovery as Owner, CmeMdpBufferedReplay as Replay,
    CmeMdpBufferedState as State, CmeMdpChannelSequencer, CmeMdpFeed as Feed,
    CmeMdpMbpLevel as Level, CmeMdpMbpRecoverySession as Session,
    CmeMdpMbpRecoverySnapshot as Snapshot, CmeMdpRetentionFailure as Failure,
    CmeMdpRetentionLimits as Limits,
};
#[path = "../../support/cme.rs"]
mod wire;
use wire::*;

fn baseline() -> [Session<4>; 2] {
    let mut first = Session::new(7, 2).unwrap();
    let mut second = Session::new(9, 2).unwrap();
    first.mark_live(10, 10, 1000).unwrap();
    second.mark_live(10, 20, 1000).unwrap();
    [first, second]
}
fn limits() -> Limits {
    Limits::new(8, 4096, 1024, 2).unwrap()
}
fn channel_reset_packet(sequence: u32, applications: &[i16]) -> Vec<u8> {
    let mut message = vec![0, 0];
    for field in [9_u16, 4, 1, 13] {
        message.extend_from_slice(&field.to_le_bytes());
    }
    message.extend_from_slice(&(u64::from(sequence) * 100).to_le_bytes());
    message.push(0);
    message.extend_from_slice(&2_u16.to_le_bytes());
    message.push(u8::try_from(applications.len()).unwrap());
    for application in applications {
        message.extend_from_slice(&application.to_le_bytes());
    }
    let size = u16::try_from(message.len()).unwrap();
    message[..2].copy_from_slice(&size.to_le_bytes());
    packet(sequence, &[message])
}
fn seed_packet(sequence: u32) -> Vec<u8> {
    packet(
        sequence,
        &[message(
            u64::from(sequence) * 100,
            &[
                Row {
                    action: 0,
                    ..row(7, sequence, 3)
                },
                Row {
                    action: 0,
                    ..row(9, sequence + 10, 4)
                },
            ],
        )],
    )
}
fn owner() -> Owner<4> {
    Owner::new(310, 1, 10, &baseline(), limits()).unwrap()
}
#[derive(Debug, PartialEq, Eq)]
struct PacketEvidence {
    bytes: Vec<u8>,
    seen_a: bool,
    seen_b: bool,
}
#[derive(Debug, PartialEq, Eq)]
struct Published {
    phase: State,
    generation: u64,
    through: u32,
    books: Vec<Session<4>>,
    packets: Vec<PacketEvidence>,
}
fn published(owner: &Owner<4>) -> Published {
    Published {
        phase: owner.state(),
        generation: owner.generation(),
        through: owner.committed_packet_sequence(),
        books: owner.sessions().to_vec(),
        packets: (0..owner.retained_packets())
            .map(|i| {
                let packet = owner.retained_packet(i).unwrap();
                PacketEvidence {
                    bytes: packet.bytes().to_vec(),
                    seen_a: packet.seen_on(Feed::A),
                    seen_b: packet.seen_on(Feed::B),
                }
            })
            .collect(),
    }
}

#[test]
fn canonical_message_sizes_and_whole_packet_validation_preserve_legacy_api() {
    let good = packet(11, &[message(1100, &[]), message(1101, &[])]);
    let mut channel = CmeMdpChannelSequencer::new();
    let admitted = channel
        .admit_wire_bytes(Feed::A, &good)
        .unwrap()
        .packet()
        .unwrap();
    assert_eq!(admitted.wire_messages().count(), 2);
    let snapshot = (
        channel.last_sequence(),
        channel.next_sequence(),
        channel.gap_count(),
    );
    for length in 13..good.len() {
        // Exactly one complete canonical message is a valid shorter packet.
        if length == 12 + message(1100, &[]).len() {
            continue;
        }
        let mut bad = good[..length].to_vec();
        bad[..4].copy_from_slice(&12_u32.to_le_bytes());
        assert!(channel.admit_wire_bytes(Feed::B, &bad).is_err());
        assert_eq!(
            (
                channel.last_sequence(),
                channel.next_sequence(),
                channel.gap_count()
            ),
            snapshot
        );
    }
    let mut bad_root = good.clone();
    bad_root[14..16].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(channel.admit_wire_bytes(Feed::B, &bad_root).is_err());
    let mut legacy = packet(1, &[]);
    // Legacy iterator's size excludes its own two bytes; behavior stays unchanged.
    legacy.extend_from_slice(&[10, 0, 2, 0, 7, 0, 9, 0, 1, 0, 42, 43]);
    let raw = of_adapters::CmeMdpUdpPacket::decode(&legacy).unwrap();
    assert_eq!(raw.messages().next().unwrap().unwrap().body(), &[42, 43]);
    assert!(raw.wire_messages().any(|item| item.is_err()));
}

#[test]
fn live_multi_instrument_application_is_atomic_and_keeps_quiet_channel_progress() {
    let mut owner = owner();
    let bytes = packet(
        11,
        &[message(
            1100,
            &[
                Row {
                    action: 0,
                    ..row(7, 11, 3)
                },
                Row {
                    action: 0,
                    ..row(9, 21, 4)
                },
            ],
        )],
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &bytes, decode).unwrap(),
        Admission::Applied(11)
    );
    assert_eq!(owner.sessions()[0].book().bids()[0].unwrap().quantity, 3);
    assert_eq!(owner.sessions()[1].book().bids()[0].unwrap().quantity, 4);
    let quiet_packet = packet(12, &[message(1200, &[row(7, 12, 5)])]);
    owner
        .on_packet_with(Feed::B, &quiet_packet, decode)
        .unwrap();
    assert_eq!(
        owner.sessions()[1].recovery().last_channel_sequence(),
        Some(12)
    );
    assert_eq!(owner.sessions()[1].recovery().last_rpt_seq(), Some(21));
    let before = published(&owner);
    assert_eq!(
        owner
            .on_packet_with(Feed::B, &bytes, |_, _| panic!("duplicate must not reapply"))
            .unwrap(),
        Admission::Duplicate(11)
    );
    assert_eq!(published(&owner), before);
}

#[test]
fn channel_reset_invalidates_books_and_requires_a_newer_complete_baseline() {
    let mut owner = owner();
    owner
        .on_packet_with(Feed::A, &seed_packet(11), decode)
        .unwrap();
    assert!(!owner.sessions()[0].book().is_empty());
    assert!(!owner.sessions()[1].book().is_empty());

    let reset = channel_reset_packet(12, &[310]);
    assert_eq!(
        owner.on_channel_reset_packet(Feed::B, &reset).unwrap(),
        ResetOutcome::ResetStarted(12)
    );
    assert_eq!(
        owner.on_channel_reset_packet(Feed::A, &reset).unwrap(),
        ResetOutcome::Duplicate(12)
    );
    assert_eq!(owner.state(), State::Capturing);
    assert_eq!(owner.channel_reset_sequence(), Some(12));
    assert_eq!(owner.retained_packets(), 0);
    assert!(owner
        .sessions()
        .iter()
        .all(|session| !session.is_ready() && session.book().is_empty()));

    let stale_epoch = update(12);
    assert_eq!(
        owner.on_packet_with(Feed::A, &stale_epoch, decode).unwrap(),
        Admission::Duplicate(12)
    );
    let post_reset = update(13);
    assert_eq!(
        owner.on_packet_with(Feed::A, &post_reset, decode).unwrap(),
        Admission::Retained(13)
    );
    let before = published(&owner);
    assert!(owner.reset_from_live(2, 11, &baseline()).is_err());
    assert_eq!(published(&owner), before);
    assert!(owner.reset_from_live(2, 12, &baseline()).is_err());
    assert!(owner.reset_from_live(2, 13, &baseline()[..1]).is_err());
    assert_eq!(published(&owner), before);
    assert_eq!(owner.channel_reset_sequence(), Some(12));

    let mut recovered_first = Session::new(7, 2).unwrap();
    let mut recovered_second = Session::new(9, 2).unwrap();
    recovered_first.mark_live(13, 1, 2_000).unwrap();
    recovered_second.mark_live(13, 1, 2_000).unwrap();
    owner
        .reset_from_live(2, 13, &[recovered_first, recovered_second])
        .unwrap();
    assert_eq!(owner.state(), State::Live);
    assert_eq!(owner.generation(), 2);
    assert_eq!(owner.committed_packet_sequence(), 13);
    assert_eq!(owner.channel_reset_sequence(), None);
    assert_eq!(owner.retained_packets(), 0);
}

#[test]
fn channel_reset_itself_closes_books_when_its_packet_follows_a_gap() {
    let mut owner = owner();
    owner
        .on_packet_with(Feed::A, &seed_packet(11), decode)
        .unwrap();
    let reset = channel_reset_packet(13, &[310]);
    assert_eq!(
        owner.on_channel_reset_packet(Feed::B, &reset).unwrap(),
        ResetOutcome::ResetStarted(13)
    );
    assert_eq!(owner.state(), State::Capturing);
    assert_eq!(owner.channel_reset_sequence(), Some(13));
    assert!(owner
        .sessions()
        .iter()
        .all(|session| !session.is_ready() && session.book().is_empty()));
}

#[test]
fn reset_for_another_application_preserves_books_and_advances_channel() {
    let mut owner = owner();
    owner
        .on_packet_with(Feed::A, &seed_packet(11), decode)
        .unwrap();
    let before_books = owner.sessions().to_vec();
    assert_eq!(
        owner
            .on_channel_reset_packet(Feed::B, &channel_reset_packet(12, &[320]))
            .unwrap(),
        ResetOutcome::NotAffected(12)
    );
    assert_eq!(owner.state(), State::Live);
    assert_eq!(owner.sessions(), before_books);
    assert_eq!(owner.committed_packet_sequence(), 12);
}

#[test]
fn channel_reset_parse_failure_preserves_the_published_owner() {
    let mut owner = owner();
    owner
        .on_packet_with(Feed::A, &seed_packet(11), decode)
        .unwrap();
    let before = published(&owner);
    let wrong_template = packet(12, &[message(1, &[])]);
    assert!(owner
        .on_channel_reset_packet(Feed::B, &wrong_template)
        .is_err());
    assert_eq!(published(&owner), before);
    assert_eq!(owner.channel_reset_sequence(), None);
}

#[test]
fn live_late_book_failure_rolls_back_all_books_and_ignored_checked_errors_stay_poisoned() {
    let mut owner = owner();
    let bad = packet(
        11,
        &[message(
            1100,
            &[
                Row {
                    action: 0,
                    ..row(7, 11, 3)
                },
                Row {
                    action: 0,
                    level: 3,
                    ..row(9, 21, 4)
                },
            ],
        )],
    );
    let before = published(&owner);
    assert!(owner.on_packet_with(Feed::A, &bad, decode).is_err());
    assert_eq!(published(&owner), before);
    let error = owner.on_packet_with(Feed::A, &bad, |view, application| {
        // Swallow the decoder's error deliberately: the transaction must refuse commit.
        let _ = decode(view, application);
        Ok(())
    });
    assert!(error.is_err());
    assert_eq!(published(&owner), before);
    let good = packet(
        11,
        &[message(
            1100,
            &[
                Row {
                    action: 0,
                    ..row(7, 11, 3)
                },
                Row {
                    action: 0,
                    ..row(9, 21, 4)
                },
            ],
        )],
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &good, decode).unwrap(),
        Admission::Applied(11)
    );
}

#[test]
fn retained_backfill_owns_bytes_merges_sources_and_replays_different_snapshot_anchors() {
    let mut owner = owner();
    let mut gap = update(13);
    let original = gap.clone();
    assert_eq!(
        owner.on_packet_with(Feed::B, &gap, decode).unwrap(),
        Admission::Retained(13)
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &gap, decode).unwrap(),
        Admission::Duplicate(13)
    );
    gap.fill(0xff);
    owner.on_packet_with(Feed::A, &update(12), decode).unwrap();
    owner.on_packet_with(Feed::B, &update(14), decode).unwrap();
    assert_eq!(owner.state(), State::Capturing);
    assert!(owner.sessions().iter().all(|s| !s.is_ready()));
    let packet = owner.retained_packet(1).unwrap();
    assert_eq!(packet.bytes(), original);
    assert_eq!(packet.first_source(), Feed::B);
    assert!(packet.seen_on(Feed::A) && packet.seen_on(Feed::B));
    let bids7 = [Level::new(100, 12, 1)];
    let bids9 = [Level::new(200, 13, 1)];
    let snapshots = [
        owner
            .prepare_snapshot(Snapshot::new(7, 12, 12, 1200), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 13, 23, 1300), &bids9, &[])
            .unwrap(),
    ];
    assert_eq!(
        owner.recover_with_snapshots(&snapshots, decode).unwrap(),
        Replay::Complete {
            through_packet: 14,
            covered_packets: 1,
            replayed_packets: 2
        }
    );
    assert_eq!(owner.state(), State::Live);
    assert_eq!((owner.retained_packets(), owner.retained_bytes()), (0, 0));
    assert_eq!(owner.sessions()[0].recovery().last_rpt_seq(), Some(14));
    assert_eq!(owner.sessions()[1].recovery().last_rpt_seq(), Some(24));
    assert!(owner
        .sessions()
        .iter()
        .all(|s| s.book().bids()[0].unwrap().quantity == 14));
    assert_eq!(
        owner.on_packet_with(Feed::A, &update(15), decode).unwrap(),
        Admission::Applied(15)
    );
}

#[test]
fn late_replay_rejection_retains_every_packet_and_all_published_books_for_retry() {
    let mut owner = owner();
    for sequence in [13, 12, 14] {
        owner
            .on_packet_with(Feed::A, &update(sequence), decode)
            .unwrap();
    }
    let bids7 = [Level::new(100, 12, 1)];
    let bids9 = [Level::new(200, 12, 1)];
    let snapshots = [
        owner
            .prepare_snapshot(Snapshot::new(7, 12, 12, 1200), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 12, 22, 1200), &bids9, &[])
            .unwrap(),
    ];
    let before = published(&owner);
    let mut calls = 0;
    let result = owner.recover_with_snapshots(&snapshots, |packet, application| {
        decode(packet, application)?;
        calls += 1;
        if calls == 5 {
            Err(Error::ProtocolRejected("late replay fault"))
        } else {
            Ok(())
        }
    });
    assert_eq!(result, Err(Error::ProtocolRejected("late replay fault")));
    assert_eq!(calls, 5); // Three capture passes, then two mutated replay candidates.
    assert_eq!(published(&owner), before);
    assert!(matches!(
        owner.recover_with_snapshots(&snapshots, decode).unwrap(),
        Replay::Complete { .. }
    ));
    assert!(owner.sessions().iter().all(|s| s.is_ready()));
}

#[test]
fn missing_post_snapshot_packet_rejects_until_bounded_backfill_arrives() {
    let mut owner = owner();
    owner.on_packet_with(Feed::A, &update(13), decode).unwrap();
    let bids7 = [Level::new(100, 11, 1)];
    let bids9 = [Level::new(200, 11, 1)];
    let snapshots = [
        owner
            .prepare_snapshot(Snapshot::new(7, 11, 11, 1100), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 11, 21, 1100), &bids9, &[])
            .unwrap(),
    ];
    let before = published(&owner);
    assert!(matches!(
        owner.recover_with_snapshots(&snapshots, decode),
        Err(Error::ReplayGap {
            expected: Some(12),
            received: 13
        })
    ));
    assert_eq!(published(&owner), before);
    owner.on_packet_with(Feed::B, &update(12), decode).unwrap();
    assert!(matches!(
        owner.recover_with_snapshots(&snapshots, decode).unwrap(),
        Replay::Complete {
            through_packet: 13,
            ..
        }
    ));
}

#[test]
fn capacity_and_conflicting_copies_fail_closed_preserving_prior_payloads() {
    let packet = update(13);
    for (budget, incoming, expected) in [
        (
            Limits::new(1, 4096, 1024, 2).unwrap(),
            update(14),
            Failure::PacketCapacity,
        ),
        (
            Limits::new(8, packet.len() * 2 - 1, 1024, 2).unwrap(),
            update(14),
            Failure::ByteCapacity,
        ),
        (
            limits(),
            {
                let mut changed = packet.clone();
                changed[4] ^= 1;
                changed
            },
            Failure::ConflictingCopy,
        ),
    ] {
        let mut owner = Owner::new(310, 1, 10, &baseline(), budget).unwrap();
        owner.on_packet_with(Feed::A, &packet, decode).unwrap();
        owner.on_packet_with(Feed::B, &packet, decode).unwrap(); // Merge at full count budget.
        assert_eq!(
            owner.on_packet_with(Feed::B, &incoming, decode).unwrap(),
            Admission::Failed(expected)
        );
        assert_eq!(owner.state(), State::Failed(expected));
        assert_eq!(
            (owner.retained_packets(), owner.retained_bytes()),
            (1, packet.len())
        );
        assert_eq!(owner.retained_packet(0).unwrap().bytes(), packet);
        assert!(owner.on_packet_with(Feed::A, &update(15), decode).is_err());
        let before = published(&owner);
        assert!(owner.reset_from_live(1, 10, &baseline()).is_err());
        assert_eq!(published(&owner), before);
        owner.reset_from_live(2, 10, &baseline()).unwrap();
        assert_eq!(owner.state(), State::Live);
        assert_eq!(owner.retained_bytes(), 0);
    }
}

#[test]
fn packet_framing_and_decoder_errors_do_not_advance_books_or_retained_storage() {
    let mut owner = owner();
    let good = update(11);
    let before = published(&owner);
    for length in 0..good.len() {
        assert!(owner
            .on_packet_with(Feed::A, &good[..length], decode)
            .is_err());
        assert_eq!(published(&owner), before);
    }
    assert!(matches!(
        owner.on_packet_with(Feed::A, &[0; 1025], decode),
        Err(Error::PacketTooLarge)
    ));
    owner.on_packet_with(Feed::A, &update(13), decode).unwrap();
    let before = published(&owner);
    assert!(owner
        .on_packet_with(Feed::A, &good[..good.len() - 1], decode)
        .is_err());
    assert_eq!(published(&owner), before);
}

#[test]
fn snapshot_boundary_time_uses_last_row_and_quiet_instruments_use_channel_progress() {
    let mut owner = owner();
    let bytes = packet(
        13,
        &[
            message(1100, &[row(7, 11, 1)]),
            message(1200, &[row(7, 12, 2)]),
        ],
    );
    owner.on_packet_with(Feed::A, &bytes, decode).unwrap();
    let bids7 = [Level::new(100, 2, 1)];
    let bids9 = [Level::new(200, 1, 1)];
    let wrong = [
        owner
            .prepare_snapshot(Snapshot::new(7, 13, 12, 1100), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 12, 20, 1000), &bids9, &[])
            .unwrap(),
    ];
    let before = published(&owner);
    assert_eq!(
        owner.recover_with_snapshots(&wrong, decode),
        Err(Error::SnapshotTimeConflict(7))
    );
    assert_eq!(published(&owner), before);
    let correct = [
        owner
            .prepare_snapshot(Snapshot::new(7, 13, 12, 1200), &bids7, &[])
            .unwrap(),
        wrong[1].clone(),
    ];
    assert!(matches!(
        owner.recover_with_snapshots(&correct, decode).unwrap(),
        Replay::Complete {
            through_packet: 13,
            ..
        }
    ));
    assert_eq!(owner.sessions()[1].recovery().last_rpt_seq(), Some(20));
    assert_eq!(
        owner.sessions()[1].recovery().last_channel_sequence(),
        Some(13)
    );
}

#[test]
fn pending_foreign_duplicate_and_obsolete_snapshot_plans_never_release_packets() {
    let mut owner = owner();
    owner.on_packet_with(Feed::A, &update(13), decode).unwrap();
    let bids7 = [Level::new(100, 1, 1)];
    let bids9 = [Level::new(200, 1, 1)];
    let pending = [
        owner
            .prepare_snapshot(Snapshot::new(7, 20, 20, 2000), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 20, 30, 2000), &bids9, &[])
            .unwrap(),
    ];
    let before = published(&owner);
    assert_eq!(
        owner.recover_with_snapshots(&pending, decode).unwrap(),
        Replay::Pending {
            security_id: 7,
            required: 20,
            reached: 13
        }
    );
    assert_eq!(published(&owner), before);
    assert_eq!(
        owner.recover_with_snapshots(&pending[..1], decode),
        Err(Error::IncompleteSnapshots)
    );
    assert_eq!(
        owner.recover_with_snapshots(&[pending[0].clone(), pending[0].clone()], decode),
        Err(Error::IncompleteSnapshots)
    );
    let mut foreign = self::owner();
    foreign.begin_recovery().unwrap();
    let foreign_plan = foreign
        .prepare_snapshot(Snapshot::new(7, 20, 20, 2000), &bids7, &[])
        .unwrap();
    assert_eq!(
        owner.recover_with_snapshots(&[foreign_plan, pending[1].clone()], decode),
        Err(Error::ForeignSnapshot)
    );
    assert_eq!(published(&owner), before);
    owner.reset_from_live(2, 10, &baseline()).unwrap();
    owner.begin_recovery().unwrap();
    assert_eq!(
        owner.recover_with_snapshots(&pending, decode),
        Err(Error::ForeignSnapshot)
    );
}

#[test]
fn invalid_reset_does_not_damage_scratch_lengths_or_subsequent_application() {
    let mut owner = owner();
    let before = published(&owner);
    assert!(owner.reset_from_live(2, 10, &[]).is_err());
    assert_eq!(published(&owner), before);
    let bytes = packet(
        11,
        &[message(
            1100,
            &[
                Row {
                    action: 0,
                    ..row(7, 11, 3)
                },
                Row {
                    action: 0,
                    ..row(9, 21, 4)
                },
            ],
        )],
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &bytes, decode).unwrap(),
        Admission::Applied(11)
    );
    owner.begin_recovery().unwrap();
    assert!(owner.reset_from_live(2, 10, &baseline()[..1]).is_ok());
    assert_eq!(owner.sessions().len(), 1);
}

#[test]
fn configuration_reservation_and_exhausted_channel_bounds_are_explicit() {
    assert!(Limits::new(0, 1, 1, 1).is_err());
    assert!(Owner::new(0, 1, 10, &baseline(), limits()).is_err());
    assert!(Owner::<4>::new(310, 1, 10, &[], limits()).is_err());
    assert!(Owner::new(310, 1, 10, &[baseline()[0], baseline()[0]], limits()).is_err());
    assert!(Owner::new(310, 1, 9, &baseline(), limits()).is_err());
    assert!(matches!(
        Owner::new(
            310,
            1,
            10,
            &baseline(),
            Limits::new(usize::MAX, 1024, 1024, 2).unwrap()
        ),
        Err(Error::AllocationFailed)
    ));
    let mut owner = Owner::new(310, 1, u32::MAX, &baseline(), limits()).unwrap();
    let valid = packet(0, &[message(1, &[])]);
    assert_eq!(
        owner.on_packet_with(Feed::A, &valid, decode).unwrap(),
        Admission::Failed(Failure::SequenceExhausted)
    );
    assert_eq!(owner.state(), State::Failed(Failure::SequenceExhausted));
}

#[test]
fn instrument_gap_retains_the_whole_contiguous_packet_and_rolls_back_other_instruments() {
    let mut owner = owner();
    let bytes = packet(
        11,
        &[message(
            1100,
            &[
                Row {
                    action: 0,
                    ..row(7, 11, 3)
                },
                Row {
                    action: 0,
                    ..row(9, 23, 4)
                },
            ],
        )],
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &bytes, decode).unwrap(),
        Admission::Retained(11)
    );
    assert_eq!(owner.committed_packet_sequence(), 10);
    assert!(owner
        .sessions()
        .iter()
        .all(|s| s.book().bids()[0].is_none() && !s.is_ready()));
    assert_eq!(owner.retained_packet(0).unwrap().bytes(), bytes);
    let bids7 = [Level::new(100, 3, 1)];
    let bids9 = [Level::new(200, 4, 1)];
    let plans = [
        owner
            .prepare_snapshot(Snapshot::new(7, 11, 11, 1100), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 11, 23, 1100), &bids9, &[])
            .unwrap(),
    ];
    assert_eq!(
        owner.recover_with_snapshots(&plans, decode).unwrap(),
        Replay::Complete {
            through_packet: 11,
            covered_packets: 1,
            replayed_packets: 0
        }
    );
}

#[test]
fn post_snapshot_instrument_gap_retains_all_data_until_newer_authoritative_snapshots() {
    let mut owner = owner();
    let bytes = packet(13, &[message(1300, &[row(7, 15, 3), row(9, 23, 4)])]);
    owner.on_packet_with(Feed::A, &bytes, decode).unwrap();
    let bids7 = [Level::new(100, 2, 1)];
    let bids9 = [Level::new(200, 2, 1)];
    let plans = [
        owner
            .prepare_snapshot(Snapshot::new(7, 12, 12, 1200), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 12, 22, 1200), &bids9, &[])
            .unwrap(),
    ];
    let before = published(&owner);
    assert!(matches!(
        owner.recover_with_snapshots(&plans, decode),
        Err(Error::InstrumentGap {
            security_id: 7,
            expected: Some(13),
            received: 15
        })
    ));
    assert_eq!(published(&owner), before);
    let newer = [
        owner
            .prepare_snapshot(Snapshot::new(7, 13, 15, 1300), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 13, 23, 1300), &bids9, &[])
            .unwrap(),
    ];
    assert!(matches!(
        owner.recover_with_snapshots(&newer, decode).unwrap(),
        Replay::Complete {
            covered_packets: 1,
            ..
        }
    ));
}

#[test]
fn rejected_reset_keeps_existing_snapshot_plans_usable_for_capture_replay() {
    let mut owner = owner();
    owner.on_packet_with(Feed::A, &update(13), decode).unwrap();
    let bids7 = [Level::new(100, 13, 1)];
    let bids9 = [Level::new(200, 13, 1)];
    let plans = [
        owner
            .prepare_snapshot(Snapshot::new(7, 13, 13, 1300), &bids7, &[])
            .unwrap(),
        owner
            .prepare_snapshot(Snapshot::new(9, 13, 23, 1300), &bids9, &[])
            .unwrap(),
    ];
    let before = published(&owner);
    assert!(owner.reset_from_live(2, 10, &[]).is_err());
    assert_eq!(published(&owner), before);
    assert!(matches!(
        owner.recover_with_snapshots(&plans, decode).unwrap(),
        Replay::Complete { .. }
    ));
}

#[test]
fn unknown_instrument_or_invalid_snapshot_never_changes_registered_books() {
    let mut owner = owner();
    let before = published(&owner);
    let bytes = packet(
        11,
        &[message(
            1100,
            &[Row {
                action: 0,
                ..row(999, 1, 3)
            }],
        )],
    );
    assert_eq!(
        owner.on_packet_with(Feed::A, &bytes, decode),
        Err(Error::UnknownInstrument(999))
    );
    assert_eq!(published(&owner), before);
    owner.begin_recovery().unwrap();
    let before = published(&owner);
    let invalid_bids = [Level::new(100, 1, 1), Level::new(101, 1, 1)];
    assert!(matches!(
        owner.prepare_snapshot(Snapshot::new(7, 10, 10, 1000), &invalid_bids, &[]),
        Err(Error::Book(_))
    ));
    assert_eq!(published(&owner), before);
}

#[test]
fn full_channel_decoder_can_explicitly_scope_rows_without_blocking_quiet_books() {
    let mut owner = owner();
    let bytes = packet(
        11,
        &[message(
            1100,
            &[
                Row {
                    action: 0,
                    ..row(7, 11, 3)
                },
                Row {
                    action: 0,
                    ..row(999, 1, 4)
                },
            ],
        )],
    );
    owner
        .on_packet_with(Feed::A, &bytes, decode_scoped)
        .unwrap();
    assert_eq!(owner.committed_packet_sequence(), 11);
    assert_eq!(owner.sessions()[0].book().bids()[0].unwrap().quantity, 3);
    assert_eq!(
        owner.sessions()[1].recovery().last_channel_sequence(),
        Some(11)
    );
    assert_eq!(owner.sessions()[1].recovery().last_rpt_seq(), Some(20));
}
