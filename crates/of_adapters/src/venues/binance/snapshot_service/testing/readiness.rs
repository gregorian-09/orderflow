//! Source-local loss detection closes real consumer stamps before scheduling.
//!
//! Test cases include `gap_revokes_target_before_http_scheduling_and_keeps_peer_stamp_available`,
//! `invalid_binding_and_new_symbols_preserve_existing_scope_state`,
//! `malformed_trade_and_shared_cancellation_revoke_at_the_source`,
//! `source_drop_revokes_owned_scopes_without_a_runtime_controller`. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service/testing` beside `strict_trades`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_readiness::{
    ReadinessAction as Action, ReadinessAuthority, ReadinessEvidence, ReadinessScope,
    ReadinessScopeDefinition,
};

fn gates() -> (ReadinessAuthority, Vec<ReadinessScope>) {
    let mut authority = ReadinessAuthority::new(2, || 100).unwrap();
    let scopes = ["BTCUSDT", "ETHUSDT"]
        .into_iter()
        .map(|name| {
            authority
                .add_scope(
                    ReadinessScopeDefinition::new("source", "spot", "BINANCE", name, "pinned")
                        .unwrap(),
                )
                .unwrap()
        })
        .collect();
    (authority, scopes)
}
fn publish(authority: &ReadinessAuthority, scope: &ReadinessScope) {
    let ticket = authority.begin_recovery(scope).unwrap();
    let evidence = ReadinessEvidence::new(scope, "pinned", 1, 1, 10_000, 12, true, true).unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence).unwrap())
        .unwrap();
}
fn bind(adapter: &mut BinanceSnapshotAdapter, scopes: &[ReadinessScope]) {
    let bindings: Vec<_> = ["BTCUSDT", "ETHUSDT"]
        .into_iter()
        .zip(scopes)
        .map(|(name, scope)| (symbol(name), scope.clone()))
        .collect();
    adapter.configure_readiness_scopes(&bindings).unwrap();
}

#[test]
fn gap_revokes_target_before_http_scheduling_and_keeps_peer_stamp_available() {
    let mut adapter = service(16, 16_384);
    bootstrap(&mut adapter, "BTCUSDT");
    bootstrap(&mut adapter, "ETHUSDT");
    let (authority, scopes) = gates();
    bind(&mut adapter, &scopes);
    for scope in &scopes {
        publish(&authority, scope);
    }
    let target = scopes[0].admit(Action::Order).unwrap().stamp();
    let peer = scopes[1].admit(Action::Order).unwrap().stamp();
    // This is the input-processing phase inside poll_service. No controller
    // post-poll sync, HTTP scheduling or adapter output drain has happened.
    adapter.process_text(&delta("BTCUSDT", 14, 4), 300).unwrap();
    assert!(adapter.fetch.is_none());
    let target_scope = scopes[0].clone();
    let peer_scope = scopes[1].clone();
    std::thread::spawn(move || {
        assert!(target_scope.admit_stamp(&target, Action::Order).is_err());
        assert!(peer_scope.admit_stamp(&peer, Action::Order).is_ok());
    })
    .join()
    .unwrap();
    assert!(!adapter.depth_ready(&symbol("BTCUSDT")));
    assert!(adapter.depth_ready(&symbol("ETHUSDT")));
}

#[test]
fn invalid_binding_and_new_symbols_preserve_existing_scope_state() {
    let mut adapter = service(16, 16_384);
    let (authority, scopes) = gates();
    for scope in &scopes {
        publish(&authority, scope);
    }
    let peer = scopes[1].admit(Action::Order).unwrap().stamp();
    let mut foreign = ReadinessAuthority::new(1, || 100).unwrap();
    let foreign_scope = foreign
        .add_scope(
            ReadinessScopeDefinition::new("other", "spot", "BINANCE", "ETHUSDT", "pinned").unwrap(),
        )
        .unwrap();
    publish(&foreign, &foreign_scope);
    let foreign_stamp = foreign_scope.admit(Action::Order).unwrap().stamp();
    for bindings in [
        vec![(symbol("BTCUSDT"), scopes[0].clone())],
        vec![
            (symbol("BTCUSDT"), scopes[0].clone()),
            (symbol("BTCUSDT"), scopes[0].clone()),
        ],
        vec![
            (symbol("BTCUSDT"), scopes[1].clone()),
            (symbol("ETHUSDT"), scopes[0].clone()),
        ],
        vec![
            (symbol("BTCUSDT"), scopes[0].clone()),
            (symbol("ETHUSDT"), foreign_scope.clone()),
        ],
    ] {
        assert!(adapter.configure_readiness_scopes(&bindings).is_err());
        assert!(scopes[1].admit_stamp(&peer, Action::Order).is_ok());
        assert!(foreign_scope
            .admit_stamp(&foreign_stamp, Action::Order)
            .is_ok());
    }
    assert!(scopes[1].admit_stamp(&peer, Action::Order).is_ok());
    bind(&mut adapter, &scopes);
    assert!(scopes.iter().all(|s| s.admit(Action::Order).is_err()));
    for scope in &scopes {
        publish(&authority, scope);
    }
    let peer = scopes[1].admit(Action::Order).unwrap().stamp();
    assert!(adapter
        .subscribe_depth(SubscribeReq {
            symbol: symbol("NEW"),
            depth_levels: 1
        })
        .is_err());
    assert!(scopes[1].admit_stamp(&peer, Action::Order).is_ok());
    assert!(adapter.configure_readiness_scopes(&[]).is_err());
    assert!(scopes[1].admit_stamp(&peer, Action::Order).is_ok());
}

#[test]
fn malformed_trade_and_shared_cancellation_revoke_at_the_source() {
    let mut adapter = service(16, 16_384);
    adapter.enable_strict_trade_ingress().unwrap();
    bootstrap(&mut adapter, "BTCUSDT");
    bootstrap(&mut adapter, "ETHUSDT");
    let (authority, scopes) = gates();
    bind(&mut adapter, &scopes);
    for scope in &scopes {
        publish(&authority, scope);
    }
    adapter
        .process_text(
            r#"{"e":"aggTrade","s":"BTCUSDT","a":1,"p":"100","q":"bad","T":1,"m":false}"#,
            300,
        )
        .unwrap();
    assert!(scopes[0].admit(Action::Order).is_err());
    assert!(scopes[1].admit(Action::Order).is_ok());
    adapter.cancel();
    assert!(scopes[1].admit(Action::Order).is_err());
}

#[test]
fn source_drop_revokes_owned_scopes_without_a_runtime_controller() {
    let mut adapter = service(16, 16_384);
    let (authority, scopes) = gates();
    bind(&mut adapter, &scopes);
    for scope in &scopes {
        publish(&authority, scope);
    }
    let target = scopes[0].admit(Action::Order).unwrap().stamp();
    let peer = scopes[1].admit(Action::Order).unwrap().stamp();
    drop(adapter);
    assert!(scopes[0].admit_stamp(&target, Action::Order).is_err());
    assert!(scopes[1].admit_stamp(&peer, Action::Order).is_err());
}
