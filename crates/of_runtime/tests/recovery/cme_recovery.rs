//! CME baseline, scoped recovery, bounded replay and readiness handoff.
//!
//! Test cases include `cme_gap_closes_scope_and_trusted_restart_republishes_after_native_reset`.
//! The file is grouped under `crates/of_runtime/tests/recovery` beside `binance_recovery`,
//! `nasdaq_recovery`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use of_adapters::{
    CmeMdpDecimalPriceScale, CmeMdpFeed, CmeMdpMatchEventLimits, CmeMdpMbpRecoverySession,
    CmeMdpRuntimeAdapter, MarketDataAdapter, SubscribeReq,
};
use of_core::SymbolId;
use of_readiness::{
    ReadinessAction, ReadinessAuthority, ReadinessEvidence, ReadinessScopeDefinition,
};
use of_runtime::{
    CmeMdpRecoveryDriver, CmeRecoveryMetadata, IsolatedRuntime, IsolationScopeLimits,
    IsolationSequencePolicy, ManualRuntimeClock,
};
use of_signals::DeltaMomentumSignal;

fn definition_message() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(300);
    for field in [224_u16, 54, 1, 13] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    let mut root = vec![0_u8; 224];
    root[5] = b'A';
    root[6..14].copy_from_slice(&1_000_u64.to_le_bytes());
    root[14] = 17;
    root[15..17].copy_from_slice(&7_i16.to_le_bytes());
    root[17] = 2;
    root[35..55].fill(b' ');
    root[35..39].copy_from_slice(b"ESM6");
    root[55..59].copy_from_slice(&7_i32.to_le_bytes());
    root[91..99].copy_from_slice(&25_000_000_i64.to_le_bytes());
    root[99..107].copy_from_slice(&10_000_000_i64.to_le_bytes());
    bytes.extend_from_slice(&root);
    bytes.extend_from_slice(&[9, 0, 0]);
    bytes.extend_from_slice(&[4, 0, 1]);
    bytes.extend_from_slice(b"GBX\x0a");
    bytes.extend_from_slice(&[4, 0, 1]);
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    bytes.extend_from_slice(&[5, 0, 0]);
    bytes
}

fn packet(sequence: u32, rpt_sequence: u32) -> Vec<u8> {
    let mut message = vec![0_u8; 2];
    for field in [11_u16, 46, 1, 13] {
        message.extend_from_slice(&field.to_le_bytes());
    }
    message.extend_from_slice(&(u64::from(sequence) * 1_000).to_le_bytes());
    message.extend_from_slice(&[0x80, 0, 0]);
    message.extend_from_slice(&[32, 0, 1]);
    message.extend_from_slice(&120_000_000_000_i64.to_le_bytes());
    message.extend_from_slice(&5_i32.to_le_bytes());
    message.extend_from_slice(&7_i32.to_le_bytes());
    message.extend_from_slice(&rpt_sequence.to_le_bytes());
    message.extend_from_slice(&1_i32.to_le_bytes());
    message.extend_from_slice(&[1, 0, b'0', 0, 0, 0, 0, 0]);
    message.extend_from_slice(&[24, 0, 0, 0, 0, 0, 0, 0]);
    let size = u16::try_from(message.len()).unwrap();
    message[..2].copy_from_slice(&size.to_le_bytes());
    let mut packet = Vec::with_capacity(12 + message.len());
    packet.extend_from_slice(&sequence.to_le_bytes());
    packet.extend_from_slice(&(u64::from(sequence) * 10_000).to_le_bytes());
    packet.extend_from_slice(&message);
    packet
}

fn adapter(through_packet: u32, rpt_sequence: u32) -> CmeMdpRuntimeAdapter<4, 16> {
    let mut adapter =
        CmeMdpRuntimeAdapter::new(CmeMdpDecimalPriceScale::new(2).unwrap(), 8).unwrap();
    adapter
        .apply_definition_message(&definition_message())
        .unwrap();
    let mut session = CmeMdpMbpRecoverySession::new(7, 2).unwrap();
    session
        .mark_live(
            through_packet,
            rpt_sequence,
            u64::from(rpt_sequence) * 1_000,
        )
        .unwrap();
    adapter
        .install_baseline(
            1,
            through_packet,
            &[session],
            CmeMdpMatchEventLimits::new(4096, 8192, 16, 8, 32, 4, 4, 100).unwrap(),
        )
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: SymbolId {
                venue: "CME".into(),
                symbol: "ESM6".into(),
            },
            depth_levels: 1,
        })
        .unwrap();
    adapter
}

#[test]
fn cme_gap_closes_scope_and_trusted_restart_republishes_after_native_reset() {
    let limits = IsolationScopeLimits::new(16, 4, 4, 8, 100)
        .unwrap()
        .with_work_per_drain(8)
        .unwrap()
        .with_sequence_policy(IsolationSequencePolicy::SourceValidated);
    let budget = limits.reservation();
    let mut runtime = IsolatedRuntime::new(
        2,
        2,
        budget.multiplied(2).unwrap(),
        ManualRuntimeClock::new(100),
    )
    .unwrap();
    let source = runtime.add_source("cme", budget).unwrap();
    let partition = runtime
        .add_partition(&source, "channel-310", budget)
        .unwrap();
    let peer_source = runtime.add_source("peer", budget).unwrap();
    let peer_partition = runtime
        .add_partition(&peer_source, "independent", budget)
        .unwrap();
    let mut authority = ReadinessAuthority::new(2, || 100).unwrap();
    let gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("cme", "channel-310", "CME", "ESM6", "pinned").unwrap(),
        )
        .unwrap();
    let peer_gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("peer", "independent", "TEST", "PEER", "pinned").unwrap(),
        )
        .unwrap();
    let scope = runtime
        .add_scope(
            &partition,
            gate.clone(),
            DeltaMomentumSignal::new(1),
            limits,
            [7; 32],
        )
        .unwrap();
    let peer_scope = runtime
        .add_scope(
            &peer_partition,
            peer_gate.clone(),
            DeltaMomentumSignal::new(1),
            limits,
            [8; 32],
        )
        .unwrap();
    runtime.start().unwrap();
    let peer_ticket = authority.begin_recovery(&peer_gate).unwrap();
    let peer_evidence =
        ReadinessEvidence::new(&peer_gate, "pinned", 1, 1, 1_000, 0, true, true).unwrap();
    authority
        .publish(authority.prepare(&peer_ticket, peer_evidence).unwrap())
        .unwrap();
    let mut driver = CmeMdpRecoveryDriver::new_resetting_analytics(
        adapter(10, 10),
        &mut runtime,
        std::slice::from_ref(&scope),
        8,
        20_000,
    )
    .unwrap();
    assert!(driver
        .set_metadata(
            &scope,
            CmeRecoveryMetadata::new("pinned", 1, 999, 1_000, true, true).unwrap(),
        )
        .is_err());
    driver
        .set_metadata(
            &scope,
            CmeRecoveryMetadata::new("pinned", 1, 1_000, 1_000, true, true).unwrap(),
        )
        .unwrap();
    assert_eq!(
        driver.poll(&mut runtime, &authority, 8).unwrap().published,
        1
    );
    assert!(gate.admit(ReadinessAction::Signal).is_ok());

    driver
        .on_datagram(&mut runtime, CmeMdpFeed::A, &packet(11, 11), 21_000, 21_100)
        .unwrap();
    assert_eq!(driver.poll(&mut runtime, &authority, 8).unwrap().applied, 1);
    let book = runtime.book_snapshot(&scope).unwrap().unwrap();
    assert_eq!(book.last_sequence, 11);
    assert_eq!(book.bids[0].level, 1);
    assert_eq!(book.bids[0].price, 120);
    assert_eq!(book.bids[0].size, 5);

    assert!(driver
        .on_datagram(&mut runtime, CmeMdpFeed::A, &packet(13, 13), 22_000, 22_100)
        .is_err());
    assert!(gate.admit(ReadinessAction::Signal).is_err());
    assert_eq!(
        runtime.scope_snapshot(&scope).unwrap().state,
        of_runtime::IsolationState::Paused
    );
    assert_eq!(
        runtime.scope_snapshot(&peer_scope).unwrap().state,
        of_runtime::IsolationState::Running
    );
    assert!(peer_gate.admit(ReadinessAction::Signal).is_ok());

    let baseline = || {
        let mut session = CmeMdpMbpRecoverySession::new(7, 2).unwrap();
        session.mark_live(13, 13, 13_000).unwrap();
        session
    };
    assert!(driver
        .restart_after_recovery(&mut runtime, 2, 12, &[baseline()], 23_000)
        .is_err());
    assert_eq!(
        runtime.scope_snapshot(&scope).unwrap().state,
        of_runtime::IsolationState::Paused
    );
    let reset_count = driver
        .restart_after_recovery(&mut runtime, 2, 13, &[baseline()], 23_000)
        .unwrap();
    assert_eq!(reset_count, 1);
    assert_eq!(
        runtime
            .book_snapshot(&scope)
            .unwrap()
            .unwrap()
            .last_sequence,
        13
    );
    assert!(gate.admit(ReadinessAction::Signal).is_err());

    driver
        .set_metadata(
            &scope,
            CmeRecoveryMetadata::new("pinned", 2, 1_000, 1_000, true, true).unwrap(),
        )
        .unwrap();
    assert_eq!(
        driver.poll(&mut runtime, &authority, 8).unwrap().published,
        1
    );
    assert!(gate.admit(ReadinessAction::Signal).is_ok());

    driver
        .on_datagram(&mut runtime, CmeMdpFeed::A, &packet(14, 14), 24_000, 24_100)
        .unwrap();
    assert_eq!(driver.poll(&mut runtime, &authority, 8).unwrap().applied, 1);
    assert_eq!(
        runtime
            .book_snapshot(&scope)
            .unwrap()
            .unwrap()
            .last_sequence,
        14
    );
}
