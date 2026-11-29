//! Sparse-instrument recovery against an independently advancing channel.
//!
//! Test cases include
//! `quiet_instrument_reaches_channel_snapshot_without_fabricated_instrument_evidence`,
//! `two_instruments_share_channel_progress_without_sharing_rptseq_or_time`,
//! `channel_progress_preserves_known_same_packet_timestamp_validation`,
//! `uninitialized_regressing_and_late_instrument_input_reject_without_mutation`, among related
//! boundary cases. The file is grouped under `crates/of_adapters/tests/venues/cme` beside
//! `cme_buffered`, `cme_instrument_definition`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_adapters::{
    CmeMdpMbpLevel as Level, CmeMdpMbpRecoveryCoordinator as Coordinator,
    CmeMdpMbpRecoveryDecision as Decision, CmeMdpMbpRecoveryError as Error,
    CmeMdpMbpRecoverySession as Session, CmeMdpMbpRecoverySnapshot as Snapshot,
    CmeMdpMbpRecoveryState as State, CmeMdpMbpSide as Side, CmeMdpMbpUpdate as Update,
    CmeMdpMbpUpdateAction as Action,
};

#[test]
fn quiet_instrument_reaches_channel_snapshot_without_fabricated_instrument_evidence() {
    let mut session = Session::<4>::new(7, 4).unwrap();
    session.mark_live(10, 100, 1000).unwrap();
    session.mark_recovery_required().unwrap();
    let before = *session.book();
    session.observe_channel_progress(13).unwrap();
    assert_eq!(*session.book(), before);
    assert_eq!(session.recovery().last_channel_sequence(), Some(13));
    assert_eq!(session.recovery().last_packet_sequence(), Some(10));
    assert_eq!(session.recovery().last_rpt_seq(), Some(100));
    assert_eq!(session.recovery().last_transact_time_ns(), Some(1000));
    assert!(!session.is_ready());
    let snapshot = Snapshot::new(7, 13, 101, 1100); // A missing update is covered by recovery.
    let bids = [Level::new(100, 20, 1)];
    assert_eq!(
        session
            .observe_snapshot(snapshot, &bids, &[])
            .unwrap()
            .recovery_decision(),
        Decision::SnapshotAccepted {
            snapshot_sequence: 13,
            rpt_seq: 101
        }
    );
    session.complete_snapshot_installation().unwrap();
    assert_eq!(session.state(), State::Ready);
    assert!(!session.is_ready());
    session.complete_recovery(13, 101, 1100).unwrap();
    assert!(session.is_ready());
}

#[test]
fn two_instruments_share_channel_progress_without_sharing_rptseq_or_time() {
    let mut quiet = Coordinator::new(7);
    let mut busy = Coordinator::new(9);
    quiet.mark_live(10, 100, 1000).unwrap();
    busy.mark_live(10, 500, 900).unwrap();
    quiet.mark_recovery_required().unwrap();
    busy.mark_recovery_required().unwrap();
    busy.observe_incremental(12, 502, 1200).unwrap();
    for owner in [&mut quiet, &mut busy] {
        owner.observe_channel_progress(13).unwrap();
    }
    assert_eq!(quiet.last_rpt_seq(), Some(100));
    assert_eq!(busy.last_rpt_seq(), Some(502));
    assert_eq!(quiet.last_packet_sequence(), Some(10));
    assert_eq!(busy.last_packet_sequence(), Some(12));
    assert!(matches!(
        quiet
            .observe_snapshot(Snapshot::new(7, 13, 101, 1100))
            .unwrap(),
        Decision::SnapshotAccepted { .. }
    ));
    assert!(matches!(
        busy.observe_snapshot(Snapshot::new(9, 13, 502, 1200))
            .unwrap(),
        Decision::SnapshotAccepted { .. }
    ));
    quiet.complete_snapshot_installation().unwrap();
    busy.complete_snapshot_installation().unwrap();
    quiet.complete_recovery(13, 101, 1100).unwrap();
    busy.complete_recovery(13, 502, 1200).unwrap();
    assert_eq!((quiet.state(), busy.state()), (State::Live, State::Live));
}

#[test]
fn channel_progress_preserves_known_same_packet_timestamp_validation() {
    let mut owner = Coordinator::new(7);
    owner.mark_live(10, 100, 1000).unwrap();
    owner.mark_recovery_required().unwrap();
    owner.observe_incremental(12, 102, 1200).unwrap();
    owner.observe_channel_progress(13).unwrap();
    assert_eq!(
        owner
            .observe_snapshot(Snapshot::new(7, 12, 102, 999))
            .unwrap(),
        Decision::SnapshotNeedsNextCycle {
            snapshot_time_ns: 999,
            incremental_time_ns: 1200
        }
    );
    assert_eq!(owner.state(), State::RecoveryRequired);
    assert_eq!(owner.snapshot(), None);
}

#[test]
fn uninitialized_regressing_and_late_instrument_input_reject_without_mutation() {
    let mut owner = Coordinator::new(7);
    let before = owner;
    assert!(matches!(
        owner.observe_channel_progress(1),
        Err(Error::InvalidTransition { .. })
    ));
    assert_eq!(owner, before);
    owner.mark_live(10, 100, 1000).unwrap();
    owner.observe_channel_progress(20).unwrap();
    let before = owner;
    assert_eq!(
        owner.observe_channel_progress(19),
        Err(Error::PacketRegression {
            last: 20,
            received: 19
        })
    );
    assert_eq!(
        owner.observe_incremental(19, 101, 1100),
        Err(Error::PacketRegression {
            last: 20,
            received: 19
        })
    );
    assert_eq!(owner, before);
    owner.observe_channel_progress(20).unwrap();
    assert_eq!(owner, before);
    owner.observe_incremental(20, 101, 1100).unwrap();
    assert_eq!(
        (owner.last_channel_sequence(), owner.last_packet_sequence()),
        (Some(20), Some(20))
    );
    owner.reset();
    assert_eq!(owner, Coordinator::new(7));
}

#[test]
fn channel_progress_during_replay_requires_completion_through_the_new_boundary() {
    let mut owner = Coordinator::new(7);
    owner.mark_live(10, 100, 1000).unwrap();
    owner.mark_recovery_required().unwrap();
    owner.observe_channel_progress(20).unwrap();
    assert!(matches!(
        owner
            .observe_snapshot(Snapshot::new(7, 21, 102, 1200))
            .unwrap(),
        Decision::SnapshotPending {
            snapshot_sequence: 21,
            latest_sequence: 20
        }
    ));
    owner
        .observe_snapshot(Snapshot::new(7, 20, 101, 1100))
        .unwrap();
    owner.complete_snapshot_installation().unwrap();
    owner.observe_channel_progress(21).unwrap();
    let before = owner;
    assert_eq!(
        owner.complete_recovery(20, 101, 1100),
        Err(Error::ReplayBehind {
            expected: 21,
            received: 20
        })
    );
    assert_eq!(owner, before);
    owner.complete_recovery(21, 101, 1100).unwrap();
    assert_eq!(owner.state(), State::Live);
}

#[test]
fn regressing_channel_boundary_does_not_commit_a_valid_candidate_book_update() {
    let mut session = Session::<4>::new(7, 4).unwrap();
    session.mark_live(10, 100, 1000).unwrap();
    session.observe_channel_progress(20).unwrap();
    let before = session;
    let update = Update::new(7, Side::Bid, Action::New, 1, Level::new(100, 10, 1));
    assert!(session.observe_incremental(19, 101, 1100, update).is_err());
    assert_eq!(session, before);
    assert!(session
        .observe_incremental(20, 101, 1100, update)
        .unwrap()
        .is_applied());
}
