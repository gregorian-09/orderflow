#![cfg(feature = "nasdaq_itch")]
//! Composed stream/generation/policy and handoff journeys through the public API.
//!
//! The tests combine metadata messages, channel generation, origin policy, and readiness handoff,
//! then assert behavior through the public ITCH API. They protect stale-update rejection and
//! consumer admission without requiring a live Nasdaq feed.

use of_adapters::{
    ItchMetadataComponent as C, ItchMetadataError as Error, ItchMetadataGeneration as Generation,
    ItchMetadataInvalidation as Invalid, ItchMetadataOrigin as Origin,
    ItchMetadataPolicy as Policy, ItchMetadataReadiness as Ready, ItchMetadataState as State,
    ItchMetadataUnknownPolicy as Unknown, ItchMetadataUpdate as Update, ItchMwcbLevel,
    ItchRegShoAction, ItchSystemEventKind, ItchTradingState,
};
use std::num::NonZeroU64;
#[path = "../../support/metadata.rs"]
mod wire;
use wire::*;
mod metadata_replay_time;

fn generation(id: u64, first: u64) -> Generation {
    Generation::new(id, *b"SESSION001", first, Origin::Replay).unwrap()
}
fn state(policy: Policy) -> State {
    let mut owner = State::new(policy);
    owner.begin_generation(generation(1, 1), 0).unwrap();
    owner
}
fn complete(owner: &mut State, first: u64, stock: &[u8; 8]) {
    for (offset, payload) in [
        system(b'O'),
        directory(1, stock),
        trading(1, stock, b'H'),
        reg_sho(1, stock, b'1'),
        levels(),
        status(b'1'),
    ]
    .into_iter()
    .enumerate()
    {
        let seq = first + offset as u64;
        assert!(matches!(
            owner.admit_payload(seq, seq * 10, &payload).unwrap(),
            Update::Applied(_)
        ));
    }
}

#[test]
fn composed_wire_snapshot_carries_independent_provenance_and_checked_barrier() {
    let mut owner = state(Policy::default());
    complete(&mut owner, 1, b"AAPL    ");
    let snap = owner.snapshot(1, 60);
    assert_eq!(snap.readiness(), Ready::Ready);
    assert_eq!(snap.generation(), Some(generation(1, 1)));
    assert_eq!(snap.directory().unwrap().value().symbol(), b"AAPL");
    assert_eq!(snap.directory().unwrap().value().round_lot_size, 100);
    assert_eq!(
        snap.trading_action().unwrap().value().state(),
        ItchTradingState::Halted
    );
    assert_eq!(
        snap.reg_sho().unwrap().value().action(),
        ItchRegShoAction::IntradayRestriction
    );
    assert_eq!(
        snap.mwcb_status().unwrap().value().level(),
        ItchMwcbLevel::One
    );
    assert_eq!(
        snap.mwcb_levels().unwrap().value().prices()[0],
        91_234_567_890
    );
    for (evidence, sequence) in [
        (snap.system_event().unwrap().provenance(), 1),
        (snap.directory().unwrap().provenance(), 2),
        (snap.trading_action().unwrap().provenance(), 3),
        (snap.reg_sho().unwrap().provenance(), 4),
        (snap.mwcb_levels().unwrap().provenance(), 5),
        (snap.mwcb_status().unwrap().provenance(), 6),
    ] {
        assert_eq!(
            (
                evidence.generation_id(),
                evidence.sequence(),
                evidence.received_ns()
            ),
            (1, sequence, sequence * 10)
        );
    }
    let barrier = owner.ready_barrier(1, 60).unwrap();
    assert_eq!((barrier.stock_locate(), barrier.through_sequence()), (1, 6));
    assert_eq!(
        owner.admit_payload(7, 70, &nonmetadata()).unwrap(),
        Update::Ignored
    );
    owner.validate_barrier(&barrier, 70).unwrap();
    assert_eq!(owner.snapshot(1, 70).through_sequence(), Some(7));
    assert_eq!(
        owner.snapshot(2, 70).readiness(),
        Ready::Missing(C::Directory)
    );
    owner
        .admit_payload(8, 80, &directory(2, b"MSFT    "))
        .unwrap();
    assert!(matches!(
        owner.validate_barrier(&barrier, 80),
        Err(Error::ObsoleteBarrier)
    ));
    assert_eq!(owner.snapshot(1, 80).readiness(), Ready::Ready);
    assert_eq!(
        owner.snapshot(2, 80).readiness(),
        Ready::Missing(C::TradingAction)
    );
}

#[test]
fn reset_rebuilds_all_tables_and_rejects_foreign_or_old_generation_barriers() {
    let mut owner = state(Policy::default());
    complete(&mut owner, 1, b"AAPL    ");
    let old = owner.ready_barrier(1, 60).unwrap();
    let mut foreign = state(Policy::default());
    complete(&mut foreign, 1, b"AAPL    ");
    assert!(matches!(
        foreign.validate_barrier(&old, 60),
        Err(Error::ObsoleteBarrier)
    ));
    drop(foreign);
    let before = owner.snapshot(1, 60);
    assert!(matches!(
        owner.begin_generation(generation(1, 100), 0),
        Err(Error::InvalidGeneration)
    ));
    assert_eq!(owner.snapshot(1, 60), before);
    owner.validate_barrier(&old, 60).unwrap();
    let rebuilt = Generation::new(2, *b"SESSION002", 100, Origin::Recovery).unwrap();
    owner.begin_generation(rebuilt, 0).unwrap();
    let empty = owner.snapshot(1, 0);
    assert_eq!(empty.readiness(), Ready::Missing(C::Directory));
    assert!(
        empty.directory().is_none()
            && empty.trading_action().is_none()
            && empty.reg_sho().is_none()
    );
    assert!(
        empty.system_event().is_none()
            && empty.mwcb_levels().is_none()
            && empty.mwcb_status().is_none()
    );
    assert!(matches!(
        owner.validate_barrier(&old, 0),
        Err(Error::ObsoleteBarrier)
    ));
    complete(&mut owner, 100, b"MSFT    ");
    let now = owner.snapshot(1, 1050);
    assert_eq!(now.readiness(), Ready::Ready);
    assert_eq!(now.generation(), Some(rebuilt));
    assert_eq!(now.directory().unwrap().value().symbol(), b"MSFT");
    assert_eq!(now.reg_sho().unwrap().provenance().generation_id(), 2);
}

#[test]
fn malformed_component_and_ordering_errors_preserve_every_snapshot_and_barrier() {
    let mut owner = state(Policy::default());
    complete(&mut owner, 1, b"AAPL    ");
    let barrier = owner.ready_barrier(1, 60).unwrap();
    let before = owner.snapshot(1, 60);
    for mut payload in [
        directory(0, b"AAPL    "),
        trading(0, b"AAPL    ", b'T'),
        reg_sho(0, b"AAPL    ", b'0'),
        system(b'Q'),
        levels(),
        status(b'2'),
    ] {
        if matches!(payload[0], b'S' | b'V' | b'W') {
            payload[2] = 1;
        }
        assert!(owner.admit_payload(7, 70, &payload).is_err());
        assert_eq!(owner.snapshot(1, 60), before);
    }
    let valid = directory(2, b"MSFT    ");
    for length in 0..valid.len() {
        assert!(owner.admit_payload(7, 70, &valid[..length]).is_err());
        assert_eq!(owner.snapshot(1, 60), before);
    }
    assert!(matches!(
        owner.admit_payload(7, 70, &[0; 51]),
        Err(Error::PayloadTooLong)
    ));
    assert!(matches!(
        owner.admit_payload(5, 70, &valid),
        Err(Error::StaleSequence)
    ));
    assert!(matches!(
        owner.admit_payload(7, 59, &valid),
        Err(Error::ClockRegressed)
    ));
    assert!(matches!(
        owner.admit_payload(7, 70, &directory(2, b"        ")),
        Err(Error::EmptyDirectorySymbol)
    ));
    assert_eq!(owner.snapshot(1, 60), before);
    owner.validate_barrier(&barrier, 60).unwrap();
    owner.admit_payload(7, 70, &valid).unwrap();
}

#[test]
fn gaps_conflicting_repeats_and_explicit_invalidation_require_rebuild() {
    for reason in 0..3 {
        let mut owner = state(Policy::default());
        complete(&mut owner, 1, b"AAPL    ");
        let barrier = owner.ready_barrier(1, 60).unwrap();
        let before = owner.snapshot(1, 60);
        let expected = match reason {
            0 => {
                let result = owner.admit_payload(8, 80, &nonmetadata()).unwrap();
                assert_eq!(
                    result,
                    Update::Invalidated(Invalid::SequenceGap {
                        expected: 7,
                        received: 8
                    })
                );
                Invalid::SequenceGap {
                    expected: 7,
                    received: 8,
                }
            }
            1 => {
                assert_eq!(
                    owner.admit_payload(6, 80, &status(b'2')).unwrap(),
                    Update::Invalidated(Invalid::ConflictingRepeat)
                );
                Invalid::ConflictingRepeat
            }
            _ => {
                owner.invalidate();
                Invalid::ExternalDiscontinuity
            }
        };
        assert_eq!(
            owner.snapshot(1, 80).readiness(),
            Ready::Invalidated(expected)
        );
        assert_eq!(owner.snapshot(1, 80).mwcb_status(), before.mwcb_status());
        assert!(owner.validate_barrier(&barrier, 80).is_err());
        assert!(matches!(
            owner.admit_payload(7, 90, &nonmetadata()),
            Err(Error::GenerationUnavailable)
        ));
        owner.begin_generation(generation(2, 100), 0).unwrap();
        complete(&mut owner, 100, b"AAPL    ");
        owner.ready_barrier(1, 1050).unwrap();
    }
}

#[test]
fn duplicate_and_nonmetadata_traffic_do_not_refresh_required_evidence() {
    let policy = Policy::new(&[], NonZeroU64::new(10), Unknown::BlockObserved);
    let mut owner = state(policy);
    let payload = directory(1, b"AAPL    ");
    owner.admit_payload(1, 10, &payload).unwrap();
    let barrier = owner.ready_barrier(1, 20).unwrap(); // Inclusive maximum age.
    assert_eq!(
        owner.admit_payload(1, 20, &payload).unwrap(),
        Update::Duplicate
    );
    assert_eq!(
        owner
            .snapshot(1, 20)
            .directory()
            .unwrap()
            .provenance()
            .received_ns(),
        10
    );
    owner.admit_payload(2, 20, &nonmetadata()).unwrap();
    owner.validate_barrier(&barrier, 20).unwrap();
    assert_eq!(owner.snapshot(1, 19).readiness(), Ready::ClockRegressed);
    assert_eq!(
        owner.snapshot(1, 21).readiness(),
        Ready::Stale(C::Directory)
    );
    assert!(matches!(
        owner.validate_barrier(&barrier, 21),
        Err(Error::NotReady(Ready::Stale(C::Directory)))
    ));
}

#[test]
fn unknown_optional_controls_follow_policy_and_required_unknowns_always_block() {
    for (required, unknown, expected) in [
        (false, Unknown::BlockObserved, Ready::Unknown(C::RegSho)),
        (false, Unknown::AllowOptional, Ready::Ready),
        (true, Unknown::AllowOptional, Ready::Unknown(C::RegSho)),
    ] {
        let required = if required { &[C::RegSho][..] } else { &[][..] };
        let mut owner = state(Policy::new(required, None, unknown));
        owner
            .admit_payload(1, 1, &directory(1, b"AAPL    "))
            .unwrap();
        owner
            .admit_payload(2, 2, &reg_sho(1, b"AAPL    ", b'?'))
            .unwrap();
        assert_eq!(owner.snapshot(1, 2).readiness(), expected);
        assert_eq!(
            owner.snapshot(1, 2).reg_sho().unwrap().value().action(),
            ItchRegShoAction::Unknown(b'?')
        );
        owner
            .admit_payload(3, 3, &reg_sho(1, b"AAPL    ", b'0'))
            .unwrap();
        assert_eq!(owner.snapshot(1, 3).readiness(), Ready::Ready);
        assert!(owner.snapshot(1, 3).mwcb_status().is_none());
    }
}

#[test]
fn unknown_global_and_trading_controls_remain_raw_and_recover_on_known_updates() {
    let mut owner = state(Policy::default());
    complete(&mut owner, 1, b"AAPL    ");
    for (offset, (unknown, known, component)) in [
        (
            trading(1, b"AAPL    ", b'?'),
            trading(1, b"AAPL    ", b'T'),
            C::TradingAction,
        ),
        (system(b'?'), system(b'Q'), C::SystemEvent),
        (status(b'?'), status(b'2'), C::MwcbStatus),
    ]
    .into_iter()
    .enumerate()
    {
        let seq = 7 + offset as u64 * 2;
        owner.admit_payload(seq, seq, &unknown).unwrap_err(); // Receive clock may not regress.
        owner.admit_payload(seq, seq * 10, &unknown).unwrap();
        assert_eq!(
            owner.snapshot(1, seq * 10).readiness(),
            Ready::Unknown(component)
        );
        owner
            .admit_payload(seq + 1, (seq + 1) * 10, &known)
            .unwrap();
        assert_eq!(owner.snapshot(1, (seq + 1) * 10).readiness(), Ready::Ready);
    }
}

#[test]
fn stock_mismatch_and_intraday_directory_remap_cannot_establish_readiness() {
    let mut owner = state(Policy::new(
        &[C::TradingAction],
        None,
        Unknown::BlockObserved,
    ));
    owner
        .admit_payload(1, 1, &trading(1, b"AAPL    ", b'T'))
        .unwrap();
    owner
        .admit_payload(2, 2, &directory(1, b"MSFT    "))
        .unwrap();
    assert_eq!(
        owner.snapshot(1, 2).readiness(),
        Ready::SymbolMismatch(C::TradingAction)
    );
    let before = owner.snapshot(1, 2);
    assert!(matches!(
        owner.admit_payload(3, 3, &trading(1, b"MSFT    ", b'T')),
        Err(Error::TradingAction(_))
    ));
    assert_eq!(owner.snapshot(1, 2), before);
    assert_eq!(
        owner
            .admit_payload(3, 3, &directory(1, b"AAPL    "))
            .unwrap(),
        Update::Invalidated(Invalid::DirectoryRemap)
    );
    assert_eq!(
        owner.snapshot(1, 3).directory().unwrap().value().symbol(),
        b"MSFT"
    );
}

#[test]
fn lifecycle_boundaries_are_retained_and_require_a_new_generation() {
    for (code, reason, kind) in [
        (
            b'O',
            Invalid::RestartObserved,
            ItchSystemEventKind::StartMessages,
        ),
        (b'C', Invalid::EndMessages, ItchSystemEventKind::EndMessages),
    ] {
        let mut owner = state(Policy::default());
        complete(&mut owner, 1, b"AAPL    ");
        assert_eq!(
            owner.admit_payload(7, 70, &system(code)).unwrap(),
            Update::Invalidated(reason)
        );
        assert_eq!(
            owner.snapshot(1, 70).system_event().unwrap().value().kind(),
            kind
        );
        assert_eq!(
            owner.snapshot(1, 70).readiness(),
            Ready::Invalidated(reason)
        );
        assert!(owner
            .admit_payload(8, 80, &directory(2, b"MSFT    "))
            .is_err());
    }
}

#[test]
fn absent_generation_and_exhausted_sequence_domains_never_wrap_or_bypass_readiness() {
    let mut owner = State::new(Policy::new(&[], None, Unknown::BlockObserved));
    assert_eq!(owner.snapshot(1, 0).readiness(), Ready::AwaitingGeneration);
    assert!(matches!(
        owner.admit_payload(1, 0, &directory(1, b"AAPL    ")),
        Err(Error::GenerationUnavailable)
    ));
    assert!(Generation::new(0, *b"SESSION001", 1, Origin::Live).is_err());
    assert!(Generation::new(1, *b"SESSION001", 0, Origin::Live).is_err());
    assert!(Generation::new(1, *b"SESSION001", u64::MAX, Origin::Live).is_err());
    owner
        .begin_generation(generation(1, u64::MAX - 1), 0)
        .unwrap();
    owner
        .admit_payload(u64::MAX - 1, 1, &directory(1, b"AAPL    "))
        .unwrap();
    let barrier = owner.ready_barrier(1, 1).unwrap();
    assert_eq!(
        owner.admit_payload(u64::MAX, 2, &nonmetadata()).unwrap(),
        Update::Invalidated(Invalid::SequenceExhausted)
    );
    assert!(owner.validate_barrier(&barrier, 2).is_err());
    assert!(owner.admit_payload(0, 3, &nonmetadata()).is_err());
}

#[test]
fn maximum_locate_and_canonical_or_legacy_trading_payloads_preserve_identity() {
    let mut owner = state(Policy::new(
        &[C::TradingAction, C::RegSho],
        None,
        Unknown::BlockObserved,
    ));
    let locate = u16::MAX;
    owner
        .admit_payload(1, 1, &directory(locate, b"MSFT    "))
        .unwrap();
    let mut action = trading(locate, b"MSFT    ", b'T');
    owner.admit_payload(2, 2, &action).unwrap(); // Canonical 25-byte H.
    action.push(7);
    owner.admit_payload(3, 3, &action).unwrap(); // Retained legacy 26-byte H.
    owner
        .admit_payload(4, 4, &reg_sho(locate, b"MSFT    ", b'0'))
        .unwrap();
    let snapshot = owner.snapshot(locate, 4);
    assert_eq!(snapshot.readiness(), Ready::Ready);
    assert_eq!(
        snapshot.trading_action().unwrap().provenance().sequence(),
        3
    );
    assert_eq!(
        owner.snapshot(0, 4).readiness(),
        Ready::Missing(C::Directory)
    );
    assert_eq!(
        owner.snapshot(1, 4).readiness(),
        Ready::Missing(C::Directory)
    );
    let barrier = owner.ready_barrier(locate, 4).unwrap();
    assert!(barrier.policy().requires(C::RegSho));
    assert_eq!(snapshot.policy(), barrier.policy());
}

#[test]
fn refreshed_directory_cannot_mask_stale_required_session_controls() {
    let mut owner = state(Policy::new(
        &[C::SystemEvent],
        NonZeroU64::new(10),
        Unknown::BlockObserved,
    ));
    owner.admit_payload(1, 0, &system(b'O')).unwrap();
    owner
        .admit_payload(2, 10, &directory(1, b"AAPL    "))
        .unwrap();
    let barrier = owner.ready_barrier(1, 10).unwrap();
    assert_eq!(
        owner.snapshot(1, 11).readiness(),
        Ready::Stale(C::SystemEvent)
    );
    assert!(matches!(
        owner.validate_barrier(&barrier, 11),
        Err(Error::NotReady(Ready::Stale(C::SystemEvent)))
    ));
    owner.admit_payload(3, 11, &system(b'Q')).unwrap();
    assert_eq!(owner.snapshot(1, 11).readiness(), Ready::Ready);
    assert!(matches!(
        owner.validate_barrier(&barrier, 11),
        Err(Error::ObsoleteBarrier)
    ));
}
