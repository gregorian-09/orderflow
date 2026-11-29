//! Pure control-plane failure guarantees; actual wire journeys live in integration tests.
//!
//! Key declarations and helpers are `setup`, `evidence`, `open`,
//! `invalid_constructor_preserves_live_resources_and_admission`,
//! `underlying_source_cancellation_revokes_without_a_driver_poll`, plus related private support
//! code. The file is grouped under `crates/of_runtime/src/isolation/binance_recovery` beside
//! `contracts`, `polling`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::*;
use of_adapters::{transport::HttpEndpoint, AdapterConfig, ProviderKind};
use of_readiness::{ReadinessAction, ReadinessScopeDefinition};
use of_signals::DeltaMomentumSignal;

fn setup(
    validated: bool,
) -> (
    BinanceSnapshotAdapter,
    IsolatedRuntime<DeltaMomentumSignal>,
    IsolationScope,
    ReadinessAuthority,
    ReadinessScope,
) {
    let mut limits = IsolationScopeLimits::new(4, 2, 2, 4, 100).unwrap();
    if validated {
        limits = limits.with_sequence_policy(IsolationSequencePolicy::SourceValidated);
    }
    let budget = limits.reservation();
    let mut runtime = IsolatedRuntime::new(1, 1, budget, ManualRuntimeClock::new(100)).unwrap();
    let source = runtime.add_source("binance", budget).unwrap();
    let partition = runtime.add_partition(&source, "spot", budget).unwrap();
    let mut authority = ReadinessAuthority::new(1, || 100).unwrap();
    let gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("binance", "spot", "BINANCE", "BTCUSDT", "pinned")
                .unwrap(),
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
    let config = AdapterConfig {
        provider: ProviderKind::Binance,
        endpoint: Some("mock://binance".into()),
        ..Default::default()
    };
    let endpoint = HttpEndpoint::http("127.0.0.1:1".parse().unwrap(), "localhost", 80).unwrap();
    let policy = of_adapters::binance::BinanceSnapshotPolicy::new(2, 4096, 4, 4, 8192, 1).unwrap();
    let mut adapter = BinanceSnapshotAdapter::from_config(&config, endpoint, policy).unwrap();
    adapter.connect_service().unwrap();
    adapter
        .subscribe_depth(SubscribeReq {
            symbol: runtime.scopes[0].symbol.clone(),
            depth_levels: 1,
        })
        .unwrap();
    (adapter, runtime, handle, authority, gate)
}
fn evidence(gate: &ReadinessScope) -> ReadinessEvidence {
    ReadinessEvidence::new(gate, "pinned", 1, 1, 10_000, 0, true, true).unwrap()
}
fn open(authority: &ReadinessAuthority, gate: &ReadinessScope) {
    let ticket = authority.begin_recovery(gate).unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence(gate)).unwrap())
        .unwrap();
}

#[test]
fn invalid_constructor_preserves_live_resources_and_admission() {
    let (adapter, mut runtime, handle, authority, gate) = setup(false);
    open(&authority, &gate);
    let stamp = gate.admit(ReadinessAction::Order).unwrap().stamp();
    let before = runtime.scope_snapshot(&handle).unwrap();
    assert!(matches!(
        BinanceRecoveryDriver::new_resetting_analytics(
            adapter,
            &mut runtime,
            std::slice::from_ref(&handle)
        ),
        Err(BinanceRuntimeRecoveryError::Configuration)
    ));
    assert_eq!(runtime.scope_snapshot(&handle).unwrap(), before);
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
}

#[test]
fn underlying_source_cancellation_revokes_without_a_driver_poll() {
    let (adapter, mut runtime, handle, authority, gate) = setup(true);
    let mut driver =
        BinanceRecoveryDriver::new_resetting_analytics(adapter, &mut runtime, &[handle]).unwrap();
    open(&authority, &gate);
    let stamp = gate.admit(ReadinessAction::Order).unwrap().stamp();
    // Bypass the driver's cancel/synchronization paths to exercise the binding
    // installed on the actual source owner during construction.
    driver.adapter.cancel();
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_err());
}

#[test]
fn unavailable_polls_do_not_consume_epochs_and_invalid_work_precedes_source_effects() {
    let (adapter, mut runtime, handle, authority, gate) = setup(true);
    let mut driver = BinanceRecoveryDriver::new_resetting_analytics(
        adapter,
        &mut runtime,
        std::slice::from_ref(&handle),
    )
    .unwrap();
    let ticket = authority.begin_recovery(&gate).unwrap();
    let generation = driver
        .adapter()
        .snapshot_status(&runtime.scopes[0].symbol)
        .unwrap()
        .generation();
    for _ in 0..3 {
        assert_eq!(
            driver.poll(&mut runtime, &authority, 1).unwrap().published,
            0
        );
    }
    assert!(authority.prepare(&ticket, evidence(&gate)).is_ok());
    let before = runtime.scope_snapshot(&handle).unwrap();
    assert_eq!(
        driver.poll(&mut runtime, &authority, 1_000_001),
        Err(BinanceRuntimeRecoveryError::Configuration)
    );
    assert_eq!(runtime.scope_snapshot(&handle).unwrap(), before);
    assert_eq!(
        driver
            .adapter()
            .snapshot_status(&runtime.scopes[0].symbol)
            .unwrap()
            .generation(),
        generation
    );
    assert!(gate.admit(ReadinessAction::Signal).is_err());
}

#[test]
fn foreign_runtime_and_metadata_profile_errors_preserve_existing_admission() {
    let (adapter, mut runtime, handle, authority, gate) = setup(true);
    let mut driver = BinanceRecoveryDriver::new_resetting_analytics(
        adapter,
        &mut runtime,
        std::slice::from_ref(&handle),
    )
    .unwrap();
    open(&authority, &gate);
    let stamp = gate.admit(ReadinessAction::Order).unwrap().stamp();
    let (_, mut foreign, foreign_handle, _, _) = setup(true);
    let before = foreign.scope_snapshot(&foreign_handle).unwrap();
    assert_eq!(
        driver.poll(&mut foreign, &authority, 1),
        Err(BinanceRuntimeRecoveryError::Native(
            IsolationError::ForeignHandle
        ))
    );
    assert_eq!(foreign.scope_snapshot(&foreign_handle).unwrap(), before);
    assert_eq!(
        driver.restart_scope(&mut foreign, &foreign_handle),
        Err(BinanceRuntimeRecoveryError::Configuration)
    );
    assert_eq!(foreign.scope_snapshot(&foreign_handle).unwrap(), before);
    assert_eq!(
        driver.set_metadata(
            &handle,
            BinanceRecoveryMetadata::new("foreign", 1, 1, 10_000, true, true).unwrap()
        ),
        Err(BinanceRuntimeRecoveryError::Readiness(
            ReadinessError::ProfileMismatch
        ))
    );
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
    drop(driver);
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_err());
}

#[test]
fn new_source_generation_invalidates_closed_native_tickets_without_blocking_exhausted_scopes() {
    let (adapter, mut runtime, handle, authority, _) = setup(true);
    let mut driver = BinanceRecoveryDriver::new_resetting_analytics(
        adapter,
        &mut runtime,
        std::slice::from_ref(&handle),
    )
    .unwrap();
    let ticket = runtime.recovery_ticket(&handle).unwrap();
    let request = SubscribeReq {
        symbol: runtime.scopes[0].symbol.clone(),
        depth_levels: 1,
    };
    driver.adapter.subscribe_depth(request.clone()).unwrap();
    assert!(driver.poll(&mut runtime, &authority, 1).is_ok());
    assert_eq!(
        runtime.check_ticket(&ticket),
        Err(IsolationError::StaleRecovery)
    );
    runtime.scopes[0].epoch = u64::MAX - 1;
    driver.adapter.subscribe_depth(request).unwrap();
    let report = driver.poll(&mut runtime, &authority, 1).unwrap();
    assert_eq!(report.failures, 1);
    assert_eq!(runtime.scopes[0].epoch, u64::MAX);
    assert_eq!(runtime.scopes[0].state, IsolationState::Paused);
    assert_eq!(
        driver.restart_scope(&mut runtime, &handle),
        Err(BinanceRuntimeRecoveryError::Native(
            IsolationError::StaleRecovery
        ))
    );
    assert_eq!(
        driver.last_error(&handle),
        Some(BinanceRuntimeRecoveryError::Native(
            IsolationError::StaleRecovery
        ))
    );
}
