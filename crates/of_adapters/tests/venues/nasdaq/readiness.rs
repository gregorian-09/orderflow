//! Real channel loss closes shared consumer admission without a runtime callback.
//!
//! Test cases include `channel_gap_revokes_both_instruments_and_replay_does_not_reopen_permission`,
//! `bindings_validate_atomically_and_subscription_changes_are_scoped`,
//! `source_drop_and_cooperative_cancellation_revoke_without_a_driver`,
//! `detected_gap_closes_consumers_before_replay_classifier_runs`, among related boundary cases. The
//! file is grouped under `crates/of_adapters/tests/venues/nasdaq` beside `itch_atomic_replay`,
//! `itch_buffered_recovery`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::*;
use of_readiness::{
    ReadinessAction as Action, ReadinessAuthority, ReadinessEvidence, ReadinessScope,
    ReadinessScopeDefinition,
};

fn scopes() -> (ReadinessAuthority, Vec<ReadinessScope>) {
    let mut authority = ReadinessAuthority::new(2, || 100).unwrap();
    let scopes = ["AAPL", "MSFT"]
        .into_iter()
        .map(|name| {
            authority
                .add_scope(
                    ReadinessScopeDefinition::new("source", "channel", "NASDAQ", name, "pinned")
                        .unwrap(),
                )
                .unwrap()
        })
        .collect();
    (authority, scopes)
}
fn publish(authority: &ReadinessAuthority, scope: &ReadinessScope) {
    let ticket = authority.begin_recovery(scope).unwrap();
    let evidence = ReadinessEvidence::new(scope, "pinned", 1, 1, 10_000, 10, true, true).unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence).unwrap())
        .unwrap();
}
fn bindings(scopes: &[ReadinessScope]) -> Vec<(of_core::SymbolId, ReadinessScope)> {
    [b"AAPL    ", b"MSFT    "]
        .into_iter()
        .zip(scopes)
        .map(|(stock, scope)| (symbol(stock), scope.clone()))
        .collect()
}

#[test]
fn channel_gap_revokes_both_instruments_and_replay_does_not_reopen_permission() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    subscribed(&mut adapter, b"MSFT    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let (authority, scopes) = scopes();
    adapter
        .configure_readiness_scopes(&bindings(&scopes))
        .unwrap();
    for scope in &scopes {
        publish(&authority, scope);
    }
    let stamps: Vec<_> = scopes
        .iter()
        .map(|s| s.admit(Action::Order).unwrap().stamp())
        .collect();
    let first = trade(1, b'B', 5, 100_000, 77, 20);
    source.send(&adapter, 11, &[&first]);
    through(&mut adapter, &mut out, 110, 11).unwrap();
    for (scope, stamp) in scopes.iter().zip(&stamps) {
        assert!(scope.admit_stamp(stamp, Action::Order).is_ok());
    }
    let late = trade(1, b'B', 5, 100_000, 79, 22);
    source.send(&adapter, 13, &[&late]);
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        adapter.poll_at(&mut out, 120).unwrap();
        if adapter.service_status().unwrap().requests != 0 {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    // No runtime driver/post-poll synchronization exists in this test.
    for (scope, stamp) in scopes.iter().zip(&stamps) {
        assert!(scope.admit_stamp(stamp, Action::Order).is_err());
    }
    let missing = trade(2, b'S', 4, 100_000, 78, 21);
    let mut packet = [0; 128];
    let len = moldupd64::encode_moldupd64_packet(SESSION, 12, &[&missing], &mut packet).unwrap();
    source
        .recovery
        .send_to(&packet[..len], adapter.recovery_address().unwrap())
        .unwrap();
    through(&mut adapter, &mut out, 130, 13).unwrap();
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_err()));
    for scope in &scopes {
        publish(&authority, scope);
    }
    let fresh: Vec<_> = scopes
        .iter()
        .map(|s| s.admit(Action::Order).unwrap().stamp())
        .collect();
    // An actual wire/session error closes both, even with no missing payload.
    source
        .live
        .send_to(b"malformed", adapter.live_address().unwrap())
        .unwrap();
    loop {
        if adapter.poll_at(&mut out, 140).is_err() {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    for (scope, stamp) in scopes.iter().zip(&fresh) {
        assert!(scope.admit_stamp(stamp, Action::Order).is_err());
    }
}

#[test]
fn bindings_validate_atomically_and_subscription_changes_are_scoped() {
    let (_source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    subscribed(&mut adapter, b"MSFT    ", 2);
    let (authority, scopes) = scopes();
    for scope in &scopes {
        publish(&authority, scope);
    }
    let stamps: Vec<_> = scopes
        .iter()
        .map(|s| s.admit(Action::Order).unwrap().stamp())
        .collect();
    let valid = bindings(&scopes);
    for invalid in [
        vec![valid[0].clone()],
        vec![valid[0].clone(), valid[0].clone()],
        vec![
            (valid[0].0.clone(), scopes[1].clone()),
            (valid[1].0.clone(), scopes[0].clone()),
        ],
    ] {
        assert!(adapter.configure_readiness_scopes(&invalid).is_err());
        for (scope, stamp) in scopes.iter().zip(&stamps) {
            assert!(scope.admit_stamp(stamp, Action::Order).is_ok());
        }
    }
    adapter.configure_readiness_scopes(&valid).unwrap();
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_err()));
    for scope in &scopes {
        publish(&authority, scope);
    }
    assert!(adapter.configure_readiness_scopes(&valid).is_err());
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_ok()));
    adapter.unsubscribe(symbol(b"AAPL    ")).unwrap();
    assert!(scopes[0].admit(Action::Order).is_err());
    assert!(scopes[1].admit(Action::Order).is_ok());
    adapter.close();
    assert!(scopes[1].admit(Action::Order).is_err());
}

#[test]
fn source_drop_and_cooperative_cancellation_revoke_without_a_driver() {
    let (_source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    subscribed(&mut adapter, b"MSFT    ", 2);
    ready(&mut adapter, &mut Vec::new(), 100);
    let (authority, scopes) = scopes();
    adapter
        .configure_readiness_scopes(&bindings(&scopes))
        .unwrap();
    for scope in &scopes {
        publish(&authority, scope);
    }
    adapter.cancellation_token().unwrap().cancel();
    assert!(adapter.poll_at(&mut Vec::new(), 110).is_err());
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_err()));
    for scope in &scopes {
        publish(&authority, scope);
    }
    drop(adapter);
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_err()));
}

#[test]
fn detected_gap_closes_consumers_before_replay_classifier_runs() {
    let (authority, scopes) = scopes();
    let observed = scopes.clone();
    let classifier = move |evidence: &ItchTradeEvidence<'_>| {
        assert!(observed.iter().all(|s| s.admit(Action::Order).is_err()));
        classify(evidence)
    };
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classifier,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    subscribed(&mut adapter, b"MSFT    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    adapter
        .configure_readiness_scopes(&bindings(&scopes))
        .unwrap();
    for scope in &scopes {
        publish(&authority, scope);
    }
    // Both messages can be collected in one poll. The first packet reveals a
    // hole, so subsequent contiguous replay must already see closed consumers.
    let late = trade(1, b'B', 5, 100_000, 79, 22);
    let missing = trade(2, b'S', 4, 100_000, 78, 21);
    source.send(&adapter, 12, &[&late]);
    source.send(&adapter, 11, &[&missing]);
    through(&mut adapter, &mut out, 120, 12).unwrap();
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, RawEvent::Trade(_)))
            .count(),
        2
    );
}

#[test]
fn fixed_bindings_reject_new_mapped_subscriptions() {
    let (_source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        ItchNoAggressor,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let (authority, scopes) = scopes();
    adapter
        .configure_readiness_scopes(&bindings(&scopes)[..1])
        .unwrap();
    publish(&authority, &scopes[0]);
    let stamp = scopes[0].admit(Action::Order).unwrap().stamp();
    assert!(adapter
        .subscribe(SubscribeReq {
            symbol: symbol(b"MSFT    "),
            depth_levels: 2,
        })
        .is_err());
    assert!(scopes[0].admit_stamp(&stamp, Action::Order).is_ok());
    assert!(adapter
        .recovery_subscription(&symbol(b"MSFT    "))
        .is_none());
}

#[test]
fn classifier_unwind_closes_admission_and_preserves_accepted_output() {
    let classifier = |_: &ItchTradeEvidence<'_>| -> Option<ItchAggressorClassification> {
        panic!("classifier failed")
    };
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classifier,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let (authority, scopes) = scopes();
    adapter
        .configure_readiness_scopes(&bindings(&scopes)[..1])
        .unwrap();
    publish(&authority, &scopes[0]);
    let batch = adapter.last_batch();
    source.send(&adapter, 11, &[&trade(1, b'B', 5, 100_000, 77, 20)]);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        through(&mut adapter, &mut out, 110, 11).unwrap();
    }))
    .is_err());
    assert!(out.is_empty());
    assert_eq!(adapter.last_batch(), batch);
    assert!(scopes[0].admit(Action::Order).is_err());
}

#[test]
fn contiguous_metadata_update_closes_consumers_before_following_trade() {
    let (authority, scopes) = scopes();
    let observed = scopes.clone();
    let classifier = move |evidence: &ItchTradeEvidence<'_>| {
        assert!(observed.iter().all(|s| s.admit(Action::Order).is_err()));
        classify(evidence)
    };
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classifier,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    subscribed(&mut adapter, b"MSFT    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    adapter
        .configure_readiness_scopes(&bindings(&scopes))
        .unwrap();
    for scope in &scopes {
        publish(&authority, scope);
    }
    let mut trading = header(b'H', 1, 20);
    trading.extend_from_slice(b"AAPL    T     ");
    source.send(
        &adapter,
        11,
        &[&trading, &trade(1, b'B', 5, 100_000, 77, 21)],
    );
    through(&mut adapter, &mut out, 110, 12).unwrap();
    assert!(adapter.health().connected);
    assert!(matches!(&out[..], [RawEvent::Trade(_)]));
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_err()));
}
