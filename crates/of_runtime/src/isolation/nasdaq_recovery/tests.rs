//! Control transactions and a deterministic interrupted source-handoff regression.
//!
//! Key declarations and helpers are `network`, `wire`, `metadata`, `topology`,
//! `rejected_control_preflight_preserves_native_state_and_admission`, plus related private support
//! code. The file is grouped under `crates/of_runtime/src/isolation/nasdaq_recovery` beside
//! `contracts`, `metadata`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::*;
use of_adapters::{
    transport::DatagramConfig, FixedPointScale, ItchGlimpseEndpoint, ItchNoAggressor,
    ItchNormalizationConfig, ItchServiceConfig, ItchServiceLimits, ItchSymbolMapping,
};
use of_readiness::ReadinessScopeDefinition;
use of_signals::DeltaMomentumSignal;
#[cfg(not(miri))]
#[allow(dead_code, unexpected_cfgs)] // Plain TCP fixture; no sockets in Miri.
#[path = "../../../../of_adapters/tests/support/nasdaq_bridge.rs"]
mod network;
#[allow(dead_code)]
#[path = "../../../../of_adapters/tests/support/metadata.rs"]
mod wire;

fn metadata(id: u64, stock: &[u8; 8]) -> ItchMetadataState {
    let mut owner = ItchMetadataState::new(of_adapters::ItchMetadataPolicy::new(
        &[],
        None,
        of_adapters::ItchMetadataUnknownPolicy::BlockObserved,
    ));
    owner
        .begin_generation(
            ItchMetadataGeneration::new(id, *b"SESSION001", 10, ItchMetadataOrigin::Recovery)
                .unwrap(),
            100,
        )
        .unwrap();
    owner
        .admit_payload(10, 100, &wire::directory(1, stock))
        .unwrap();
    owner
}

fn topology() -> (
    IsolatedRuntime<DeltaMomentumSignal>,
    IsolationScope,
    ReadinessAuthority,
    ReadinessScope,
) {
    let limits = IsolationScopeLimits::new(4, 2, 4, 4, 100)
        .unwrap()
        .with_sequence_policy(IsolationSequencePolicy::SourceValidated);
    let budget = limits.reservation();
    let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(100)).unwrap();
    let source = runtime.add_source("nasdaq", budget).unwrap();
    let partition = runtime.add_partition(&source, "channel", budget).unwrap();
    let mut authority = ReadinessAuthority::new(1, || 100).unwrap();
    let gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("nasdaq", "channel", "NASDAQ", "AAPL", "pinned").unwrap(),
        )
        .unwrap();
    let handle = runtime
        .add_scope(
            &partition,
            gate.clone(),
            DeltaMomentumSignal::new(1),
            limits,
            [1; 32],
        )
        .unwrap();
    runtime.start().unwrap();
    (runtime, handle, authority, gate)
}

#[test]
fn rejected_control_preflight_preserves_native_state_and_admission() {
    let (mut runtime, handle, authority, gate) = topology();
    let budget = runtime.budget;
    let symbol = runtime.scope(&handle).unwrap().symbol.clone();
    // No sockets or source proof: this fixture exercises the private control
    // state before a source anchor, not the public construction/publication path.
    let config = ItchServiceConfig::new(
        DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap(),
        "127.0.0.1:1".parse().unwrap(),
        DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap(),
        "127.0.0.1:2".parse().unwrap(),
        ItchGlimpseEndpoint::new(
            "127.0.0.1:3".parse().unwrap(),
            *b"SESSION001",
            b"reader",
            b"secret",
            None,
        )
        .unwrap(),
        ItchServiceLimits::new(8, 16, 2048).unwrap(),
    )
    .unwrap();
    let mapping = ItchSymbolMapping::new(
        1,
        *b"AAPL    ",
        symbol.clone(),
        FixedPointScale::new(4).unwrap(),
        FixedPointScale::new(0).unwrap(),
    )
    .unwrap();
    let adapter = ItchMarketDataAdapter::new(
        config,
        ItchNormalizationConfig::new(vec![mapping], 0, 2, 16).unwrap(),
        ItchNoAggressor,
    )
    .unwrap();
    let mut driver = NasdaqRecoveryDriver {
        adapter,
        metadata: metadata(1, b"AAPL    "),
        bindings: vec![Binding {
            handle: handle.clone(),
            symbol,
            locate: 1,
            stock: *b"AAPL    ",
            gate: gate.clone(),
            permissions: None,
            published: false,
            attempted: false,
            fault: None,
            last_error: None,
        }],
        output: Vec::new(),
        batch: None,
        reset_next: false,
        terminal: None,
    };
    let ticket = authority.begin_recovery(&gate).unwrap();
    let evidence = ReadinessEvidence::new(&gate, "pinned", 1, 10, 10_000, 10, true, true).unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence).unwrap())
        .unwrap();
    let stamp = gate.admit(ReadinessAction::Order).unwrap().stamp();
    let before = runtime.scope_snapshot(&handle).unwrap();
    assert_eq!(
        driver.set_permissions(
            &handle,
            NasdaqRecoveryPermissions::new("wrong", 10_000, true, true).unwrap()
        ),
        Err(Error::Readiness(ReadinessError::ProfileMismatch))
    );
    assert_eq!(
        driver.replace_metadata(metadata(2, b"MSFT    "), 100),
        Err(Error::Metadata)
    );
    assert_eq!(driver.metadata.generation().unwrap().id(), 1);
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
    assert_eq!(
        driver.poll_at(&mut runtime, &authority, 100, 1_000_001),
        Err(Error::Configuration)
    );
    let mut foreign: IsolatedRuntime<DeltaMomentumSignal> =
        IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(100)).unwrap();
    assert_eq!(
        driver.poll_at(&mut foreign, &authority, 100, 1),
        Err(Error::Native(IsolationError::ForeignHandle))
    );
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
    assert_eq!(runtime.scope_snapshot(&handle).unwrap(), before);
    driver
        .set_permissions(
            &handle,
            NasdaqRecoveryPermissions::new("pinned", 10_000, false, false).unwrap(),
        )
        .unwrap();
    assert_eq!(driver.metadata.generation().unwrap().id(), 1);
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_err());
    assert_eq!(runtime.scope_snapshot(&handle).unwrap(), before);
}

#[cfg(not(miri))]
fn drive_until(
    driver: &mut NasdaqRecoveryDriver<ItchNoAggressor>,
    runtime: &mut IsolatedRuntime<DeltaMomentumSignal>,
    authority: &ReadinessAuthority,
    gate: &ReadinessScope,
    target: u64,
    ready: bool,
) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        driver.poll_at(runtime, authority, 120, 100).unwrap();
        if driver.batch.is_some_and(|b| b.through_sequence == target)
            && (!ready || gate.admit(ReadinessAction::Order).is_ok())
        {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "handoff recovery timed out"
        );
        std::thread::yield_now();
    }
}

#[cfg(not(miri))]
#[test]
fn restart_covers_source_acceptance_interrupted_before_driver_handoff() {
    let (mut runtime, handle, authority, gate) = topology();
    let book = || vec![network::add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)];
    let (source, mut adapter) = network::Source::adapter(
        vec![
            network::Reply::Snapshot(10, book()),
            network::Reply::Snapshot(11, book()),
        ],
        network::normalization(32, 4, 0),
        ItchNoAggressor,
    );
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: runtime.scope(&handle).unwrap().symbol.clone(),
            depth_levels: 2,
        })
        .unwrap();
    let mut driver = NasdaqRecoveryDriver::new_resetting_at_snapshots(
        adapter,
        metadata(1, b"AAPL    "),
        &mut runtime,
        std::slice::from_ref(&handle),
        16,
    )
    .unwrap();
    driver
        .set_permissions(
            &handle,
            NasdaqRecoveryPermissions::new("pinned", 10_000, true, true).unwrap(),
        )
        .unwrap();
    drive_until(&mut driver, &mut runtime, &authority, &gate, 10, true);
    // Deterministically simulate interruption after source acceptance, before
    // the owner consumes its payload evidence. This is private test access,
    // never an extra mutation/callback hook in the production API.
    source.send(&driver.adapter, 11, &[&wire::directory(1, b"AAPL    ")]);
    network::through(&mut driver.adapter, &mut Vec::new(), 120, 11).unwrap();
    assert_eq!(driver.batch.unwrap().through_sequence, 10);
    assert_eq!(
        driver.metadata.snapshot(1, 120).through_sequence(),
        Some(10)
    );
    driver.restart_resetting_analytics(&mut runtime).unwrap();
    drive_until(&mut driver, &mut runtime, &authority, &gate, 11, false);
    assert_eq!(driver.metadata.generation().unwrap().id(), 2);
    assert!(gate.admit(ReadinessAction::Order).is_err());
    source.send(&driver.adapter, 12, &[&wire::directory(1, b"AAPL    ")]);
    drive_until(&mut driver, &mut runtime, &authority, &gate, 12, true);
    assert_eq!(
        driver
            .metadata
            .snapshot(1, 120)
            .directory()
            .unwrap()
            .provenance()
            .sequence(),
        12
    );
}
