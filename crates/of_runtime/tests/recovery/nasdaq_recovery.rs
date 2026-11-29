#![cfg(feature = "nasdaq-recovery")]
//! Actual GLIMPSE/UDP recovery owns metadata and publishes native permission.
//!
//! The integration journey composes Nasdaq snapshot and incremental evidence, metadata admission,
//! generation fencing, and runtime consumer readiness. It verifies that a recovered native book is
//! published only after the accepted baseline/replay boundary; network acquisition remains
//! host-controlled.

#[allow(dead_code)]
#[path = "../../../of_adapters/tests/support/metadata.rs"]
mod admin;
#[allow(dead_code, unexpected_cfgs)] // Shared adapter fixture; plain TCP here.
#[path = "../../../of_adapters/tests/support/nasdaq_bridge.rs"]
mod wire;
use of_adapters::*;
use of_core::Side;
use of_runtime::{readiness::*, *};
use of_signals::DeltaMomentumSignal;
use std::{
    num::{NonZeroU32, NonZeroU64},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use wire::*;
type Classifier =
    Box<dyn for<'a> Fn(&ItchTradeEvidence<'a>) -> Option<ItchAggressorClassification> + Send>;
// The blanket classifier implementation applies to this boxed closure too.
struct Fixture {
    source: Source,
    driver: NasdaqRecoveryDriver<Classifier>,
    runtime: IsolatedRuntime<DeltaMomentumSignal>,
    authority: ReadinessAuthority,
    scopes: Vec<IsolationScope>,
    gates: Vec<ReadinessScope>,
    partition: IsolationPartition,
    clock: Arc<AtomicU64>,
    panic_clock: Arc<AtomicBool>,
    panic_classifier: Arc<AtomicBool>,
    resets: usize,
    discarded: u64,
}
fn policy() -> ItchMetadataPolicy {
    ItchMetadataPolicy::new(
        &[ItchMetadataComponent::TradingAction],
        NonZeroU64::new(500),
        ItchMetadataUnknownPolicy::BlockObserved,
    )
}
fn books(size: u32) -> Vec<Vec<u8>> {
    vec![
        add(1, 1, (b'B', size, 100_000), b"AAPL    ", 1),
        add(2, 2, (b'B', size, 100_000), b"MSFT    ", 2),
    ]
}
fn metadata_messages() -> Vec<Vec<u8>> {
    vec![
        admin::directory(1, b"AAPL    "),
        admin::trading(1, b"AAPL    ", b'T'),
        admin::directory(2, b"MSFT    "),
        admin::trading(2, b"MSFT    ", b'T'),
    ]
}
fn fixture(replies: Vec<Reply>, queue: usize) -> Fixture {
    fixture_with_metadata(replies, queue, ItchMetadataState::new(policy()))
}
fn fixture_with_metadata(
    replies: Vec<Reply>,
    queue: usize,
    metadata: ItchMetadataState,
) -> Fixture {
    let mut normalization = normalization(64, 4, 0);
    normalization.set_snapshot_trade_policy(ItchSnapshotTradePolicy::AllowBookRecovery);
    let panic_classifier = Arc::new(AtomicBool::new(false));
    let flag = panic_classifier.clone();
    let classifier: Classifier = Box::new(move |_| {
        assert!(!flag.load(Ordering::SeqCst), "injected classifier panic");
        Some(ItchAggressorClassification::new(
            Side::Ask,
            NonZeroU32::new(1).unwrap(),
        ))
    });
    let (source, mut adapter) = Source::adapter(replies, normalization, classifier);
    adapter.connect().unwrap();
    for stock in [b"AAPL    ", b"MSFT    "] {
        adapter
            .subscribe(SubscribeReq {
                symbol: symbol(stock),
                depth_levels: 2,
            })
            .unwrap();
    }
    let limits = IsolationScopeLimits::new(queue, 4, 16, 4, 1000)
        .unwrap()
        .with_sequence_policy(IsolationSequencePolicy::SourceValidated);
    let budget = limits.reservation().multiplied(2).unwrap();
    let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(100)).unwrap();
    let source_handle = runtime.add_source("nasdaq", budget).unwrap();
    let partition = runtime
        .add_partition(&source_handle, "channel", budget)
        .unwrap();
    let clock = Arc::new(AtomicU64::new(100));
    let panic_clock = Arc::new(AtomicBool::new(false));
    let time = clock.clone();
    let flag = panic_clock.clone();
    let mut authority = ReadinessAuthority::new(2, move || {
        assert!(
            !flag.swap(false, Ordering::SeqCst),
            "injected permission clock panic"
        );
        time.load(Ordering::SeqCst)
    })
    .unwrap();
    let mut scopes = Vec::new();
    let mut gates = Vec::new();
    for stock in [b"AAPL    ", b"MSFT    "] {
        let id = symbol(stock);
        let gate = authority
            .add_scope(
                ReadinessScopeDefinition::new("nasdaq", "channel", "NASDAQ", &id.symbol, "pinned")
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
    let mut driver = NasdaqRecoveryDriver::new_resetting_at_snapshots(
        adapter,
        metadata,
        &mut runtime,
        &scopes,
        32,
    )
    .unwrap();
    for handle in &scopes {
        driver
            .set_permissions(
                handle,
                NasdaqRecoveryPermissions::new("pinned", 10_000, true, true).unwrap(),
            )
            .unwrap();
    }
    Fixture {
        source,
        driver,
        runtime,
        authority,
        scopes,
        gates,
        partition,
        clock,
        panic_clock,
        panic_classifier,
        resets: 0,
        discarded: 0,
    }
}
fn poll(f: &mut Fixture, work: usize) -> NasdaqRecoveryPollReport {
    let now = f.clock.load(Ordering::SeqCst);
    let report = f
        .driver
        .poll_at(&mut f.runtime, &f.authority, now, work)
        .unwrap();
    f.resets += report.resets;
    f.discarded += report.discarded_analytics_trades;
    report
}
fn until(f: &mut Fixture, work: usize, done: impl Fn(&Fixture) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        poll(f, work);
        if done(f) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "driver timeout: {:?}, {:?}, {:?}",
            f.driver.adapter().service_status(),
            f.driver.last_error(&f.scopes[0]),
            f.driver.last_error(&f.scopes[1])
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn send(f: &Fixture, sequence: u64, messages: &[Vec<u8>]) {
    let payloads: Vec<_> = messages.iter().map(Vec::as_slice).collect();
    f.source.send(f.driver.adapter(), sequence, &payloads);
}
fn anchor(f: &Fixture) -> u64 {
    f.driver
        .adapter()
        .last_batch()
        .map_or(0, |b| b.through_sequence)
}
fn open(f: &Fixture) -> bool {
    f.gates
        .iter()
        .all(|s| s.admit(ReadinessAction::Order).is_ok())
}
fn volume(f: &Fixture, i: usize) -> i64 {
    f.runtime
        .analytics_snapshot(&f.scopes[i])
        .unwrap()
        .map_or(0, |a| a.buy_volume)
}
fn bootstrap(f: &mut Fixture) {
    let mut messages = metadata_messages();
    messages.extend([
        trade(1, b'B', 5, 100_000, 77, 20),
        trade(2, b'B', 7, 100_000, 78, 21),
    ]);
    send(f, 11, &messages);
    until(f, 100, open);
    assert_eq!(f.resets, 2);
    assert_eq!((volume(f, 0), volume(f, 1)), (5, 7));
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    assert_eq!(
        f.driver.metadata().snapshot(1, 100).freshness_deadline_ns(),
        Some(601)
    );
}

#[test]
fn cold_tail_and_queued_continuous_retransmission_preserve_native_history() {
    let mut f = fixture(vec![Reply::Snapshot(10, books(100))], 16);
    bootstrap(&mut f);
    send(
        &f,
        17,
        &[
            trade(1, b'B', 3, 100_000, 79, 22),
            trade(2, b'B', 4, 100_000, 80, 23),
        ],
    );
    until(&mut f, 0, |f| anchor(f) == 18);
    assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap().queued, 1);
    assert_eq!(volume(&f, 0), 5);
    let stamp = f.gates[0].admit(ReadinessAction::Order).unwrap().stamp();
    f.clock.store(140, Ordering::SeqCst);
    send(&f, 20, &[trade(1, b'B', 9, 100_000, 82, 25)]);
    until(&mut f, 0, |f| {
        f.driver.adapter().service_status().unwrap().requests != 0
    });
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_err());
    assert!(f
        .gates
        .iter()
        .all(|g| g.admit(ReadinessAction::Order).is_err()));
    assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap().queued, 1);
    let missing = trade(2, b'B', 6, 100_000, 81, 24);
    let mut bytes = [0; 128];
    let len = moldupd64::encode_moldupd64_packet(SESSION, 19, &[&missing], &mut bytes).unwrap();
    f.source
        .recovery
        .send_to(
            &bytes[..len],
            f.driver.adapter().recovery_address().unwrap(),
        )
        .unwrap();
    until(&mut f, 0, |f| anchor(f) == 20);
    assert_eq!(f.resets, 2);
    assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap().queued, 2);
    assert!(!open(&f));
    until(&mut f, 100, open);
    assert_eq!((volume(&f, 0), volume(&f, 1)), (17, 17));
    assert_eq!(f.resets, 2);
    assert_eq!(
        f.driver.metadata().snapshot(1, 140).freshness_deadline_ns(),
        Some(601)
    );
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    send(&f, 21, &[trade(1, b'B', 1, 100_000, 83, 26)]);
    until(&mut f, 100, |f| volume(f, 0) == 18);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    let stamp = f.gates[0].admit(ReadinessAction::Order).unwrap().stamp();
    // The hole can disappear within one source poll, with no externally
    // observable Retransmission state. Its old consumer epoch must still die.
    send(&f, 23, &[trade(1, b'B', 1, 100_000, 85, 28)]);
    send(&f, 22, &[trade(2, b'B', 1, 100_000, 84, 27)]);
    until(&mut f, 100, |f| anchor(f) == 23 && open(f));
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_err());
    assert_eq!(f.resets, 2);
    assert_eq!((volume(&f, 0), volume(&f, 1)), (19, 18));
}

#[test]
fn snapshot_gap_resets_only_at_baseline_and_replays_available_tail() {
    let mut f = fixture(
        vec![
            Reply::Snapshot(10, books(100)),
            Reply::Snapshot(30, books(70)),
        ],
        16,
    );
    bootstrap(&mut f);
    f.clock.store(200, Ordering::SeqCst);
    let mut messages = metadata_messages();
    messages.extend([
        trade(1, b'B', 2, 100_000, 88, 30),
        trade(2, b'B', 4, 100_000, 89, 31),
    ]);
    send(&f, 31, &messages);
    until(&mut f, 100, |f| anchor(f) == 36 && open(f));
    assert_eq!(f.resets, 4);
    assert_eq!(f.discarded, 2);
    assert_eq!((volume(&f, 0), volume(&f, 1)), (2, 4));
    assert_eq!(
        f.runtime.book_snapshot(&f.scopes[0]).unwrap().unwrap().bids[0].size,
        70
    );
    assert_eq!(f.driver.metadata().generation().unwrap().id(), 2);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
}

#[test]
fn missing_snapshot_metadata_stays_closed_until_exact_owned_replacement() {
    let mut f = fixture(
        vec![
            Reply::Snapshot(10, books(100)),
            Reply::Snapshot(30, books(70)),
        ],
        16,
    );
    bootstrap(&mut f);
    f.clock.store(200, Ordering::SeqCst);
    let trades = [
        trade(1, b'B', 2, 100_000, 88, 30),
        trade(2, b'B', 4, 100_000, 89, 31),
    ];
    send(&f, 31, &trades);
    until(&mut f, 100, |f| anchor(f) == 32 && f.resets == 4);
    assert!(!open(&f));
    assert_eq!((volume(&f, 0), volume(&f, 1)), (2, 4));
    let mut metadata = ItchMetadataState::new(policy());
    metadata
        .begin_generation(
            ItchMetadataGeneration::new(3, *SESSION, 27, ItchMetadataOrigin::Recovery).unwrap(),
            200,
        )
        .unwrap();
    for (index, payload) in metadata_messages().iter().chain(trades.iter()).enumerate() {
        metadata
            .admit_payload(27 + index as u64, 200, payload)
            .unwrap();
    }
    f.driver.replace_metadata(metadata, 200).unwrap();
    until(&mut f, 100, open);
    assert_eq!(f.resets, 4);
    let stamp = f.gates[0].admit(ReadinessAction::Order).unwrap().stamp();
    assert!(f
        .driver
        .replace_metadata(ItchMetadataState::new(policy()), 200)
        .is_err());
    let mut wrong_stock = ItchMetadataState::new(policy());
    wrong_stock
        .begin_generation(
            ItchMetadataGeneration::new(4, *SESSION, 27, ItchMetadataOrigin::Recovery).unwrap(),
            200,
        )
        .unwrap();
    let mut controls = metadata_messages();
    controls[0] = admin::directory(1, b"FAKE    ");
    controls[1] = admin::trading(1, b"FAKE    ", b'T');
    for (index, payload) in controls.iter().chain(trades.iter()).enumerate() {
        wrong_stock
            .admit_payload(27 + index as u64, 200, payload)
            .unwrap();
    }
    assert_eq!(
        wrong_stock.snapshot(1, 200).readiness(),
        ItchMetadataReadiness::Ready
    );
    assert!(f.driver.replace_metadata(wrong_stock, 200).is_err());
    assert_eq!(f.driver.metadata().generation().unwrap().id(), 3);
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_ok());
}

#[test]
fn native_queue_fault_does_not_reset_around_limits_or_block_peer() {
    let mut f = fixture(vec![Reply::Snapshot(10, books(100))], 2);
    bootstrap(&mut f);
    let stamp = f.gates[1].admit(ReadinessAction::Order).unwrap().stamp();
    send(
        &f,
        17,
        &[
            trade(1, b'B', 1, 100_000, 80, 22),
            trade(1, b'B', 1, 100_000, 81, 23),
            trade(1, b'B', 1, 100_000, 82, 24),
            trade(2, b'B', 3, 100_000, 83, 25),
        ],
    );
    until(&mut f, 100, |f| anchor(f) == 20 && volume(f, 1) == 10);
    assert_eq!(volume(&f, 0), 5);
    assert_eq!(f.resets, 2);
    assert!(f.gates[0].admit(ReadinessAction::Order).is_err());
    assert!(f.gates[1]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_ok());
    send(
        &f,
        21,
        &[
            trade(1, b'B', 1, 100_000, 84, 26),
            trade(2, b'B', 2, 100_000, 85, 27),
        ],
    );
    until(&mut f, 100, |f| anchor(f) == 22 && volume(f, 1) == 12);
    assert_eq!(volume(&f, 0), 5);
    assert_eq!(f.resets, 2);
    assert!(f.runtime.signal_snapshot(&f.scopes[1]).is_ok());
}

#[test]
fn metadata_expiry_and_clock_panic_close_consumers_without_resetting_history() {
    let mut f = fixture(vec![Reply::Snapshot(10, books(100))], 16);
    bootstrap(&mut f);
    f.panic_clock.store(true, Ordering::SeqCst);
    poll(&mut f, 100);
    assert_eq!(
        f.driver.last_error(&f.scopes[0]),
        Some(NasdaqRuntimeRecoveryError::CallbackPanic)
    );
    assert!(f.gates[0].admit(ReadinessAction::Order).is_err());
    assert!(f.gates[1].admit(ReadinessAction::Order).is_ok());
    f.driver
        .set_permissions(
            &f.scopes[0],
            NasdaqRecoveryPermissions::new("pinned", 10_000, true, true).unwrap(),
        )
        .unwrap();
    until(&mut f, 100, open);
    f.clock.store(601, Ordering::SeqCst);
    poll(&mut f, 100);
    assert!(!open(&f));
    assert_eq!((volume(&f, 0), volume(&f, 1)), (5, 7));
    assert_eq!(f.resets, 2);
    send(&f, 17, &metadata_messages());
    until(&mut f, 100, |f| anchor(f) == 20 && open(f));
    assert_eq!(f.resets, 2);
    f.driver
        .set_permissions(
            &f.scopes[0],
            NasdaqRecoveryPermissions::new("pinned", 650, true, true).unwrap(),
        )
        .unwrap();
    until(&mut f, 100, open);
    f.clock.store(650, Ordering::SeqCst);
    poll(&mut f, 100);
    assert!(f.gates[0].admit(ReadinessAction::Order).is_err());
    assert!(f.gates[1].admit(ReadinessAction::Order).is_ok());
    assert_eq!(f.resets, 2);
}

#[test]
fn classifier_failure_and_parent_fences_require_explicit_recovery() {
    let mut f = fixture(
        vec![
            Reply::Snapshot(10, books(100)),
            Reply::Snapshot(30, books(70)),
            Reply::Snapshot(34, books(70)),
        ],
        16,
    );
    bootstrap(&mut f);
    f.panic_classifier.store(true, Ordering::SeqCst);
    send(&f, 17, &[trade(1, b'B', 2, 100_000, 80, 22)]);
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match f.driver.poll_at(&mut f.runtime, &f.authority, 100, 100) {
            Err(NasdaqRuntimeRecoveryError::CallbackPanic) => break,
            Ok(_) => {}
            other => panic!("unexpected result: {other:?}"),
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(!open(&f));
    assert_eq!(volume(&f, 0), 5);
    f.panic_classifier.store(false, Ordering::SeqCst);
    f.runtime.pause_partition(&f.partition).unwrap();
    f.driver
        .restart_resetting_analytics(&mut f.runtime)
        .unwrap();
    send(&f, 31, &metadata_messages());
    until(&mut f, 100, |f| anchor(f) == 34);
    assert!(!open(&f));
    assert_eq!(volume(&f, 0), 5);
    f.runtime.resume_partition(&f.partition).unwrap();
    poll(&mut f, 100);
    assert!(!open(&f));
    assert_eq!(volume(&f, 0), 5);
    f.driver
        .restart_resetting_analytics(&mut f.runtime)
        .unwrap();
    until(&mut f, 100, open);
    assert_eq!(volume(&f, 0), 0);
}

#[test]
fn seeded_metadata_must_match_the_real_bootstrap_anchor_and_mapping() {
    let mut metadata = ItchMetadataState::new(policy());
    metadata
        .begin_generation(
            ItchMetadataGeneration::new(7, *SESSION, 7, ItchMetadataOrigin::Recovery).unwrap(),
            90,
        )
        .unwrap();
    for (index, payload) in metadata_messages().iter().enumerate() {
        metadata
            .admit_payload(7 + index as u64, 90, payload)
            .unwrap();
    }
    let mut f = fixture_with_metadata(vec![Reply::Snapshot(10, books(100))], 16, metadata);
    send(
        &f,
        11,
        &[
            trade(1, b'B', 5, 100_000, 77, 20),
            trade(2, b'B', 7, 100_000, 78, 21),
        ],
    );
    until(&mut f, 100, open);
    assert_eq!((volume(&f, 0), volume(&f, 1)), (5, 7));
    assert_eq!(f.driver.metadata().generation().unwrap().id(), 7);
    assert_eq!(
        f.driver.metadata().snapshot(1, 100).freshness_deadline_ns(),
        Some(591)
    );
    let stamp = f.gates[0].admit(ReadinessAction::Order).unwrap().stamp();
    assert!(f
        .driver
        .set_permissions(
            &f.scopes[0],
            NasdaqRecoveryPermissions::new("wrong", 10_000, true, true).unwrap()
        )
        .is_err());
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_ok());
    let before = f.runtime.scope_snapshot(&f.scopes[0]).unwrap();
    assert_eq!(
        f.driver
            .poll_at(&mut f.runtime, &f.authority, 100, 1_000_001),
        Err(NasdaqRuntimeRecoveryError::Configuration)
    );
    assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap(), before);
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_ok());
}

#[test]
fn explicit_cancel_restart_and_permission_disable_preserve_epoch_fences() {
    let mut f = fixture(
        vec![
            Reply::Snapshot(10, books(100)),
            Reply::Snapshot(30, books(70)),
        ],
        16,
    );
    bootstrap(&mut f);
    let stamp = f.gates[0].admit(ReadinessAction::Order).unwrap().stamp();
    f.driver.cancel();
    assert!(!open(&f));
    f.driver
        .restart_resetting_analytics(&mut f.runtime)
        .unwrap();
    f.clock.store(200, Ordering::SeqCst);
    let mut messages = metadata_messages();
    messages.extend([
        trade(1, b'B', 2, 100_000, 88, 30),
        trade(2, b'B', 4, 100_000, 89, 31),
    ]);
    send(&f, 31, &messages);
    until(&mut f, 100, open);
    assert_eq!(f.resets, 4);
    assert_eq!((volume(&f, 0), volume(&f, 1)), (2, 4));
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_err());
    f.driver
        .set_permissions(
            &f.scopes[0],
            NasdaqRecoveryPermissions::new("pinned", 10_000, false, false).unwrap(),
        )
        .unwrap();
    poll(&mut f, 100);
    assert!(f.gates[0].admit(ReadinessAction::Order).is_err());
    assert!(f.gates[1].admit(ReadinessAction::Order).is_ok());
    drop(f.driver);
    assert!(f
        .gates
        .iter()
        .all(|s| s.admit(ReadinessAction::Order).is_err()));
}
