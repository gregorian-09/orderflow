#![cfg(feature = "binance-recovery")]
//! Actual REST/stream recovery drives isolated native publication and permissions.
//!
//! This test connects snapshot acquisition, websocket update sequencing, and scoped runtime
//! readiness, checking that a complete fresh baseline is needed before consumers are admitted. It
//! uses controlled local fixtures rather than Binance production services.

#[allow(dead_code)]
#[path = "../../../of_adapters/tests/support/binance_snapshot_fixture.rs"]
mod support;
use of_adapters::{MarketDataAdapter, SubscribeReq};
use of_runtime::{readiness::*, *};
use of_signals::DeltaMomentumSignal;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use support::*;

struct Fixture {
    driver: BinanceRecoveryDriver,
    runtime: IsolatedRuntime<DeltaMomentumSignal>,
    authority: ReadinessAuthority,
    scopes: Vec<IsolationScope>,
    gates: Vec<ReadinessScope>,
    totals: BinanceRecoveryPollReport,
    control_panic: Arc<AtomicBool>,
}
fn fixture(ws: &Ws, http: &Http) -> Fixture {
    fixture_with_epoch(ws, http, 100)
}
fn fixture_with_epoch(ws: &Ws, http: &Http, epoch: u64) -> Fixture {
    let mut adapter = service(ws, http.endpoint(), policy());
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol("ETHUSDT"),
            depth_levels: 1,
        })
        .unwrap();
    let limits = IsolationScopeLimits::new(16, 2, 4, 4, epoch)
        .unwrap()
        .with_work_per_drain(8)
        .unwrap()
        .with_sequence_policy(IsolationSequencePolicy::SourceValidated);
    let budget = limits.reservation().multiplied(2).unwrap();
    let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(100)).unwrap();
    let source = runtime.add_source("binance", budget).unwrap();
    let partition = runtime.add_partition(&source, "spot", budget).unwrap();
    let control_panic = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&control_panic);
    let mut authority = ReadinessAuthority::new(2, move || {
        assert!(
            !flag.swap(false, Ordering::SeqCst),
            "injected control clock panic"
        );
        100
    })
    .unwrap();
    let mut scopes = Vec::new();
    let mut gates = Vec::new();
    for name in ["BTCUSDT", "ETHUSDT"] {
        let gate = authority
            .add_scope(
                ReadinessScopeDefinition::new("binance", "spot", "BINANCE", name, "pinned")
                    .unwrap(),
            )
            .unwrap();
        scopes.push(
            runtime
                .add_scope(
                    &partition,
                    gate.clone(),
                    DeltaMomentumSignal::new(1),
                    limits,
                    [1; 32],
                )
                .unwrap(),
        );
        gates.push(gate);
    }
    runtime.start().unwrap();
    let mut driver =
        BinanceRecoveryDriver::new_resetting_analytics(adapter, &mut runtime, &scopes).unwrap();
    for scope in &scopes {
        driver
            .set_metadata(
                scope,
                BinanceRecoveryMetadata::new("pinned", 1, 1, 1_000_000, true, true).unwrap(),
            )
            .unwrap();
    }
    Fixture {
        driver,
        runtime,
        authority,
        scopes,
        gates,
        totals: BinanceRecoveryPollReport::default(),
        control_panic,
    }
}
fn poll(f: &mut Fixture) -> BinanceRecoveryPollReport {
    let report = f.driver.poll(&mut f.runtime, &f.authority, 100).unwrap();
    f.totals.resets += report.resets;
    f.totals.published += report.published;
    f.totals.discarded_trades += report.discarded_trades;
    f.totals.discarded_analytics_trades += report.discarded_analytics_trades;
    report
}
fn until(f: &mut Fixture, mut done: impl FnMut(&Fixture) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        poll(f);
        if done(f) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "recovery timeout: {:?}, {:?}",
            f.driver.last_error(&f.scopes[0]),
            f.driver.last_error(&f.scopes[1])
        );
        thread::sleep(Duration::from_millis(1));
    }
}
fn request(http: &Http, f: &mut Fixture) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        poll(f);
        if let Ok(request) = http.seen.try_recv() {
            return request;
        }
        assert!(Instant::now() < deadline, "no REST request");
        thread::sleep(Duration::from_millis(1));
    }
}
fn trade(name: &str, sequence: u64) -> String {
    format!(r#"{{"e":"aggTrade","s":"{name}","p":"100","q":"1","a":{sequence},"T":1,"m":false}}"#)
}

fn bootstrap(http: &Http, ws: &Ws, f: &mut Fixture) {
    ws.messages(vec![
        delta("BTCUSDT", 11),
        delta("BTCUSDT", 12),
        delta("ETHUSDT", 11),
        delta("ETHUSDT", 12),
    ]);
    assert!(request(http, f).contains("symbol=BTCUSDT"));
    http.respond(200, snapshot(11), "");
    assert!(request(http, f).contains("symbol=ETHUSDT"));
    http.respond(200, snapshot(11), "");
    until(f, |f| {
        f.gates
            .iter()
            .all(|g| g.admit(ReadinessAction::Signal).is_ok())
    });
}

#[test]
fn owned_recovery_resets_only_gapped_symbol_and_requires_fresh_signals() {
    let http = Http::new();
    let ws = Ws::new();
    let mut f = fixture(&ws, &http);
    ws.messages(vec![
        delta("BTCUSDT", 11),
        delta("BTCUSDT", 12),
        delta("ETHUSDT", 11),
        delta("ETHUSDT", 12),
    ]);
    let first = request(&http, &mut f);
    assert!(first.contains("symbol=BTCUSDT"));
    http.respond(200, snapshot(11), "");
    let second = request(&http, &mut f);
    assert!(second.contains("symbol=ETHUSDT"));
    http.respond(200, snapshot(11), "");
    until(&mut f, |f| {
        f.gates
            .iter()
            .all(|g| g.admit(ReadinessAction::Signal).is_ok())
    });
    for (index, name) in ["BTCUSDT", "ETHUSDT"].into_iter().enumerate() {
        assert_eq!(
            f.runtime
                .book_snapshot(&f.scopes[index])
                .unwrap()
                .unwrap()
                .last_sequence,
            12
        );
        assert!(f
            .runtime
            .analytics_snapshot(&f.scopes[index])
            .unwrap()
            .is_none());
        assert!(f.runtime.signal_snapshot(&f.scopes[index]).is_err());
        assert!(f.driver.adapter().recovery_image(&symbol(name)).is_some());
    }
    ws.messages(vec![trade("BTCUSDT", 1), trade("ETHUSDT", 1)]);
    until(&mut f, |f| {
        f.scopes
            .iter()
            .all(|s| f.runtime.signal_snapshot(s).is_ok())
    });
    let old = f.runtime.signal_snapshot(&f.scopes[0]).unwrap().stamp;
    let peer = f.runtime.signal_snapshot(&f.scopes[1]).unwrap().stamp;
    ws.messages(vec![
        delta("BTCUSDT", 14),
        trade("BTCUSDT", 2),
        trade("ETHUSDT", 2),
    ]);
    request(&http, &mut f);
    assert!(f.gates[0]
        .admit_stamp(&old, ReadinessAction::Order)
        .is_err());
    assert!(f.gates[1]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
    until(&mut f, |f| {
        f.runtime
            .analytics_snapshot(&f.scopes[1])
            .unwrap()
            .is_some_and(|a| a.buy_volume == 2000)
    });
    ws.messages(vec![delta("BTCUSDT", 15)]);
    http.respond(200, snapshot(14), "");
    until(&mut f, |f| {
        f.gates[0].admit(ReadinessAction::Signal).is_ok()
    });
    assert_eq!(
        f.runtime
            .book_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .last_sequence,
        15
    );
    assert!(f
        .runtime
        .analytics_snapshot(&f.scopes[0])
        .unwrap()
        .is_none());
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    assert!(f.gates[1]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
    ws.messages(vec![trade("BTCUSDT", 3)]);
    until(&mut f, |f| f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        1000
    );
    assert!(f.gates[0]
        .admit_stamp(&old, ReadinessAction::Order)
        .is_err());
    assert_eq!(f.totals.resets, 3);
    assert_eq!(f.totals.published, 3);
    assert_eq!(f.totals.discarded_analytics_trades, 1);
    assert_eq!(f.totals.discarded_trades, 1);
    // A missing aggregate-trade ID requires recovery even when depth is
    // consecutive. The source must not invent a local counter to conceal it.
    let recent = f.runtime.signal_snapshot(&f.scopes[0]).unwrap().stamp;
    ws.messages(vec![
        trade("BTCUSDT", 5),
        delta("BTCUSDT", 16),
        delta("BTCUSDT", 17),
        trade("ETHUSDT", 3),
    ]);
    request(&http, &mut f);
    assert!(f.gates[0]
        .admit_stamp(&recent, ReadinessAction::Order)
        .is_err());
    http.respond(200, snapshot(16), "");
    until(&mut f, |f| {
        f.gates[0].admit(ReadinessAction::Signal).is_ok()
    });
    assert!(f
        .runtime
        .analytics_snapshot(&f.scopes[0])
        .unwrap()
        .is_none());
    assert!(f.gates[1]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
    assert_eq!(f.totals.resets, 4);
    assert_eq!(f.totals.discarded_analytics_trades, 2);
    assert_eq!(f.totals.discarded_trades, 2);
    ws.messages(vec![trade("BTCUSDT", 6)]);
    until(&mut f, |f| f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    f.driver.cancel();
    assert!(f
        .gates
        .iter()
        .all(|g| g.admit(ReadinessAction::Order).is_err()));
}

#[test]
fn metadata_expiry_and_replacement_preserve_analytics_but_never_restamp_old_signals() {
    let http = Http::new();
    let ws = Ws::new();
    let mut f = fixture(&ws, &http);
    bootstrap(&http, &ws, &mut f);
    ws.messages(vec![trade("BTCUSDT", 1), trade("ETHUSDT", 1)]);
    until(&mut f, |f| {
        f.scopes
            .iter()
            .all(|s| f.runtime.signal_snapshot(s).is_ok())
    });
    let peer = f.runtime.signal_snapshot(&f.scopes[1]).unwrap().stamp;
    f.driver
        .set_metadata(
            &f.scopes[0],
            BinanceRecoveryMetadata::new("pinned", 1, 2, 100, true, true).unwrap(),
        )
        .unwrap();
    let report = poll(&mut f);
    assert_eq!(report.published, 0);
    assert_eq!(
        f.driver.last_error(&f.scopes[0]),
        Some(BinanceRuntimeRecoveryError::Readiness(
            ReadinessError::Expired
        ))
    );
    assert!(f.gates[0].admit(ReadinessAction::Signal).is_err());
    assert!(f.gates[1]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        1000
    );
    f.driver
        .set_metadata(
            &f.scopes[0],
            BinanceRecoveryMetadata::new("pinned", 1, 2, 10_000, true, true).unwrap(),
        )
        .unwrap();
    f.control_panic.store(true, Ordering::SeqCst);
    assert_eq!(poll(&mut f).published, 0);
    assert_eq!(
        f.driver.last_error(&f.scopes[0]),
        Some(BinanceRuntimeRecoveryError::CallbackPanic)
    );
    assert!(f.gates[0].admit(ReadinessAction::Signal).is_err());
    assert!(f.gates[1]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
    f.driver
        .set_metadata(
            &f.scopes[0],
            BinanceRecoveryMetadata::new("pinned", 1, 2, 10_000, true, true).unwrap(),
        )
        .unwrap();
    assert_eq!(poll(&mut f).published, 1);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    ws.messages(vec![trade("BTCUSDT", 2)]);
    until(&mut f, |f| f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        2000
    );
    assert_eq!(f.totals.resets, 2);
    drop(f.driver);
    assert!(f
        .gates
        .iter()
        .all(|g| g.admit(ReadinessAction::Order).is_err()));
}

#[test]
fn live_resource_failure_does_not_trigger_an_automatic_same_generation_reset() {
    let http = Http::new();
    let ws = Ws::new();
    let mut f = fixture_with_epoch(&ws, &http, 4);
    bootstrap(&http, &ws, &mut f);
    let generation = f
        .driver
        .adapter()
        .snapshot_status(&symbol("BTCUSDT"))
        .unwrap()
        .generation();
    for sequence in 1..=5 {
        ws.messages(vec![trade("BTCUSDT", sequence)]);
        until(&mut f, |f| {
            f.runtime
                .scope_snapshot(&f.scopes[0])
                .unwrap()
                .observed_trade_sequence
                == sequence
        });
    }
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[0]).unwrap().state,
        IsolationState::Paused
    );
    assert_eq!(
        f.driver
            .adapter()
            .snapshot_status(&symbol("BTCUSDT"))
            .unwrap()
            .generation(),
        generation
    );
    for _ in 0..3 {
        assert_eq!(poll(&mut f).resets, 0);
    }
    assert!(f.gates[0].admit(ReadinessAction::Signal).is_err());
    ws.messages(vec![trade("ETHUSDT", 1)]);
    until(&mut f, |f| f.runtime.signal_snapshot(&f.scopes[1]).is_ok());
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[0]).unwrap().state,
        IsolationState::Paused
    );
}

#[test]
fn terminal_http_failure_is_reported_for_its_scope_while_peer_trades_continue() {
    let http = Http::new();
    let ws = Ws::new();
    let mut f = fixture(&ws, &http);
    ws.messages(vec![
        delta("BTCUSDT", 11),
        delta("BTCUSDT", 12),
        delta("ETHUSDT", 11),
        delta("ETHUSDT", 12),
    ]);
    request(&http, &mut f);
    http.respond(200, snapshot(11), "");
    assert!(request(&http, &mut f).contains("symbol=ETHUSDT"));
    http.respond(400, String::new(), "");
    until(&mut f, |f| {
        f.driver
            .adapter()
            .snapshot_status(&symbol("ETHUSDT"))
            .unwrap()
            .state()
            == of_adapters::binance::BinanceSnapshotState::Failed
    });
    assert_eq!(
        f.driver.last_error(&f.scopes[1]),
        Some(BinanceRuntimeRecoveryError::Source(
            of_adapters::binance::BinanceSnapshotError::HttpStatus(400)
        ))
    );
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[1]).unwrap().state,
        IsolationState::Paused
    );
    assert!(f.gates[1].admit(ReadinessAction::Signal).is_err());
    ws.messages(vec![trade("BTCUSDT", 1)]);
    until(&mut f, |f| f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    assert_eq!(poll(&mut f).failures, 1);
    let peer = f.runtime.signal_snapshot(&f.scopes[0]).unwrap().stamp;
    f.driver
        .restart_scope(&mut f.runtime, &f.scopes[1])
        .unwrap();
    ws.messages(vec![delta("ETHUSDT", 13), delta("ETHUSDT", 14)]);
    assert!(request(&http, &mut f).contains("symbol=ETHUSDT"));
    http.respond(200, snapshot(13), "");
    until(&mut f, |f| {
        f.gates[1].admit(ReadinessAction::Signal).is_ok()
    });
    assert!(f.gates[0]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
    assert!(f.runtime.signal_snapshot(&f.scopes[1]).is_err());
    ws.messages(vec![trade("ETHUSDT", 500)]);
    until(&mut f, |f| f.runtime.signal_snapshot(&f.scopes[1]).is_ok());
    assert_eq!(poll(&mut f).failures, 0);
}
