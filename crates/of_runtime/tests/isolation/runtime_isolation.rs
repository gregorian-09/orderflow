//! Public hierarchical resource, fair processing and consumer-recovery journeys.
//!
//! Test cases include `validated_source_rows_preserve_packet_sequences_and_sparse_scope_replay`,
//! `static_reservations_and_foreign_handles_fail_without_affecting_existing_scopes`,
//! `one_event_turns_and_parent_work_quotas_prevent_borrowing_and_starvation`,
//! `one_symbol_flood_closes_only_its_queue_and_full_replay_requires_fresh_signal_admission`, among
//! related boundary cases. The file is grouped under `crates/of_runtime/tests/isolation` beside
//! `snapshot_reset`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use of_adapters::RawEvent;
use of_core::{BookAction, BookUpdate, DataQualityFlags, Side, SymbolId, TradePrint};
use of_persist::{
    MarketDataWalRecord, MarketDataWalRecordKind, MarketDataWalSequence,
    NormalizedMarketDataRecordInput,
};
use of_runtime::{readiness::*, *};
use of_signals::DeltaMomentumSignal;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

const SYMBOLS: [&str; 4] = ["A", "B", "C", "A"];
mod snapshot_reset;
struct Fixture {
    runtime: IsolatedRuntime<DeltaMomentumSignal>,
    authority: ReadinessAuthority,
    gates: Vec<ReadinessScope>,
    scopes: Vec<IsolationScope>,
    sources: Vec<IsolationSource>,
    partitions: Vec<IsolationPartition>,
}
fn limits() -> IsolationScopeLimits {
    IsolationScopeLimits::new(4, 2, 2, 4, 100).unwrap()
}
fn fixture<C: RuntimeClock + 'static>(
    limits: IsolationScopeLimits,
    clock: C,
    wide_work: bool,
) -> Fixture {
    let limits = if wide_work {
        limits.with_work_per_drain(16).unwrap()
    } else {
        limits
    };
    let reservation = limits.reservation();
    let budget = |count, work| {
        let b = reservation.multiplied(count).unwrap();
        if wide_work {
            b.with_work_per_drain(work).unwrap()
        } else {
            b
        }
    };
    let mut runtime = IsolatedRuntime::new(2, 3, budget(4, 64), clock).unwrap();
    let one = runtime.add_source("one", budget(3, 48)).unwrap();
    let two = runtime.add_source("two", budget(1, 16)).unwrap();
    let p1 = runtime.add_partition(&one, "p1", budget(2, 32)).unwrap();
    let p2 = runtime.add_partition(&one, "p2", budget(1, 16)).unwrap();
    let p3 = runtime.add_partition(&two, "p3", budget(1, 16)).unwrap();
    let mut authority = ReadinessAuthority::new(4, || 100).unwrap();
    let mut scopes = Vec::new();
    let mut gates = Vec::new();
    for (index, (source, part, parent)) in [
        ("one", "p1", &p1),
        ("one", "p1", &p1),
        ("one", "p2", &p2),
        ("two", "p3", &p3),
    ]
    .into_iter()
    .enumerate()
    {
        let gate = authority
            .add_scope(
                ReadinessScopeDefinition::new(source, part, "TEST", SYMBOLS[index], "pinned")
                    .unwrap(),
            )
            .unwrap();
        scopes.push(
            runtime
                .add_scope(
                    parent,
                    gate.clone(),
                    DeltaMomentumSignal::new(1),
                    limits,
                    [index as u8 + 1; 32],
                )
                .unwrap(),
        );
        gates.push(gate);
    }
    Fixture {
        runtime,
        authority,
        gates,
        scopes,
        sources: vec![one, two],
        partitions: vec![p1, p2, p3],
    }
}
fn start(f: &mut Fixture) {
    f.runtime.start().unwrap();
    for gate in &f.gates {
        publish(&f.authority, gate, 1);
    }
}
fn publish(authority: &ReadinessAuthority, gate: &ReadinessScope, revision: u64) {
    let ticket = authority.begin_recovery(gate).unwrap();
    let evidence = ReadinessEvidence::new(
        gate,
        "pinned",
        1,
        revision,
        1_000_000_000_000,
        revision,
        true,
        true,
    )
    .unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence).unwrap())
        .unwrap();
}
fn symbol(index: usize) -> SymbolId {
    SymbolId {
        venue: "TEST".into(),
        symbol: SYMBOLS[index].into(),
    }
}
fn trade(index: usize, sequence: u64, price: i64) -> RawEvent {
    RawEvent::Trade(TradePrint {
        symbol: symbol(index),
        price,
        size: 1,
        aggressor_side: Side::Ask,
        sequence,
        ts_exchange_ns: sequence * 1_000_000_000,
        ts_recv_ns: sequence * 1_000_000_000 + 1,
    })
}
fn book(index: usize, sequence: u64, level: u16) -> RawEvent {
    RawEvent::Book(BookUpdate {
        symbol: symbol(index),
        side: Side::Bid,
        level,
        price: 100 - i64::from(level),
        size: 1,
        action: BookAction::Upsert,
        sequence,
        ts_exchange_ns: sequence * 1_000_000_000,
        ts_recv_ns: sequence * 1_000_000_000 + 1,
    })
}
fn offer(f: &mut Fixture, index: usize, sequence: u64) {
    f.runtime
        .enqueue(
            &f.scopes[index],
            &trade(index, sequence, 100),
            DataQualityFlags::NONE,
        )
        .unwrap();
}
fn seed(f: &mut Fixture) {
    for index in 0..4 {
        offer(f, index, 1);
    }
    assert_eq!(f.runtime.drain(100).unwrap().applied, 4);
}
fn wal(index: usize, sequence: u64) -> MarketDataWalRecord {
    let RawEvent::Trade(event) = trade(index, sequence, 100) else {
        unreachable!()
    };
    let mut bytes = Vec::new();
    NormalizedMarketDataRecordInput::trade(event.clone())
        .encode_into(&mut bytes)
        .unwrap();
    MarketDataWalRecord::new(
        MarketDataWalSequence(sequence),
        MarketDataWalRecordKind::TradePrint,
        sequence,
        sequence,
        event.ts_exchange_ns,
        event.ts_recv_ns,
        bytes,
    )
}

fn normalized_wal(sequence: u64, event: RawEvent) -> MarketDataWalRecord {
    let (input, kind, native_sequence, exchange, received) = match event {
        RawEvent::Book(book) => {
            let fields = (book.sequence, book.ts_exchange_ns, book.ts_recv_ns);
            (
                NormalizedMarketDataRecordInput::book(book),
                MarketDataWalRecordKind::BookUpdate,
                fields.0,
                fields.1,
                fields.2,
            )
        }
        RawEvent::Trade(trade) => {
            let fields = (trade.sequence, trade.ts_exchange_ns, trade.ts_recv_ns);
            (
                NormalizedMarketDataRecordInput::trade(trade),
                MarketDataWalRecordKind::TradePrint,
                fields.0,
                fields.1,
                fields.2,
            )
        }
    };
    let mut bytes = Vec::new();
    input.encode_into(&mut bytes).unwrap();
    MarketDataWalRecord::new(
        MarketDataWalSequence(sequence),
        kind,
        native_sequence,
        native_sequence,
        exchange,
        received,
        bytes,
    )
}

#[test]
fn validated_source_rows_preserve_packet_sequences_and_sparse_scope_replay() {
    let validated_limits = limits().with_sequence_policy(IsolationSequencePolicy::SourceValidated);
    let mut f = fixture(validated_limits, ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    // One validated packet produces two ranked book rows and a trade. The
    // provider counter is shared; it is not a per-book-row sequence generator.
    for event in [
        book(0, 10, 0),
        book(0, 10, 1),
        trade(0, 10, 100),
        trade(1, 100, 100),
    ] {
        f.runtime
            .enqueue_partition(&f.partitions[0], &event, DataQualityFlags::NONE)
            .unwrap();
    }
    assert_eq!(f.runtime.drain(100).unwrap().applied, 4);
    assert_eq!(
        f.runtime
            .book_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .bids
            .len(),
        2
    );
    let checkpoint = f
        .runtime
        .capture_scope_checkpoint(&f.scopes[0], MarketDataWalSequence(3))
        .unwrap();
    for event in [book(0, 12, 0), trade(0, 12, 101)] {
        f.runtime
            .enqueue(&f.scopes[0], &event, DataQualityFlags::NONE)
            .unwrap();
    }
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let records = [
        normalized_wal(4, book(0, 12, 0)),
        normalized_wal(5, trade(0, 12, 101)),
    ];
    let plan = f
        .runtime
        .prepare_scope_restore(&ticket, &checkpoint, &records, MarketDataWalSequence(5))
        .unwrap();
    f.runtime.commit_scope_restore(plan).unwrap();
    assert_eq!(
        f.runtime
            .capture_scope_checkpoint(&f.scopes[0], MarketDataWalSequence(5))
            .unwrap()
            .wal_sequence(),
        MarketDataWalSequence(5)
    );
    publish(&f.authority, &f.gates[0], 2);
    f.runtime
        .enqueue(&f.scopes[0], &trade(0, 15, 101), DataQualityFlags::NONE)
        .unwrap();
    assert_eq!(f.runtime.drain(100).unwrap().applied, 1);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    assert!(f.runtime.signal_snapshot(&f.scopes[1]).is_ok());

    // The default mode keeps the existing stricter external-ingest contract.
    let mut strict = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut strict);
    for event in [book(0, 10, 0), book(0, 10, 1)] {
        strict
            .runtime
            .enqueue(&strict.scopes[0], &event, DataQualityFlags::NONE)
            .unwrap();
    }
    assert_eq!(strict.runtime.drain(100).unwrap().paused, 1);
}

#[test]
fn static_reservations_and_foreign_handles_fail_without_affecting_existing_scopes() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    let before = f.runtime.source_snapshot(&f.sources[0]).unwrap();
    assert_eq!(
        f.runtime
            .add_partition(&f.sources[0], "extra", limits().reservation())
            .unwrap_err(),
        IsolationError::Capacity
    );
    assert_eq!(f.runtime.source_snapshot(&f.sources[0]).unwrap(), before);
    publish(&f.authority, &f.gates[0], 1);
    let stamp = f.gates[0].admit(ReadinessAction::Order).unwrap().stamp();
    assert_eq!(
        f.runtime
            .add_scope(
                &f.partitions[0],
                f.gates[0].clone(),
                DeltaMomentumSignal::new(1),
                limits(),
                [1; 32]
            )
            .unwrap_err(),
        IsolationError::Configuration
    );
    assert!(f.gates[0]
        .admit_stamp(&stamp, ReadinessAction::Order)
        .is_ok());
    let other = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    assert_eq!(
        f.runtime
            .enqueue(&other.scopes[0], &trade(0, 1, 100), DataQualityFlags::NONE),
        Err(IsolationError::ForeignHandle)
    );
    assert_eq!(
        f.runtime.scope_snapshot(&other.scopes[0]),
        Err(IsolationError::ForeignHandle)
    );
    start(&mut f);
    assert_eq!(
        f.runtime
            .add_source("late", limits().reservation())
            .unwrap_err(),
        IsolationError::Started
    );
    assert_eq!(
        f.runtime
            .enqueue(&f.scopes[0], &trade(1, 1, 100), DataQualityFlags::NONE),
        Err(IsolationError::InvalidEvent)
    );
    assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap().pauses, 0);
}

#[test]
fn one_event_turns_and_parent_work_quotas_prevent_borrowing_and_starvation() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), false);
    start(&mut f);
    for index in 0..4 {
        for sequence in 1..=4 {
            offer(&mut f, index, sequence);
        }
    }
    let report = f.runtime.drain(100).unwrap();
    assert_eq!((report.attempted, report.applied, report.paused), (4, 4, 0));
    for scope in &f.scopes {
        assert_eq!(f.runtime.scope_snapshot(scope).unwrap().queued, 3);
    }
    assert_eq!(
        f.runtime.source_snapshot(&f.sources[0]).unwrap().drain_work,
        3
    );
    assert_eq!(
        f.runtime.source_snapshot(&f.sources[1]).unwrap().drain_work,
        1
    );
    assert_eq!(
        f.runtime
            .partition_snapshot(&f.partitions[0])
            .unwrap()
            .drain_work,
        2
    );
    for index in 0..4 {
        assert_eq!(f.runtime.drain(1).unwrap().applied, 1);
        assert_eq!(
            f.runtime.scope_snapshot(&f.scopes[index]).unwrap().applied,
            2
        );
    }
    for index in 0..4 {
        assert!(f.runtime.signal_snapshot(&f.scopes[index]).is_ok());
    }
    // An idle peer's source/partition allowance cannot enlarge a leaf quota.
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), false);
    start(&mut f);
    for sequence in 1..=4 {
        offer(&mut f, 0, sequence);
    }
    assert_eq!(f.runtime.drain(100).unwrap().applied, 1);
    assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap().queued, 3);
    assert_eq!(
        f.runtime
            .partition_snapshot(&f.partitions[0])
            .unwrap()
            .drain_work,
        1
    );
}

#[test]
fn one_symbol_flood_closes_only_its_queue_and_full_replay_requires_fresh_signal_admission() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    let checkpoint = f
        .runtime
        .capture_scope_checkpoint(&f.scopes[0], MarketDataWalSequence(1))
        .unwrap();
    let peer_stamp = f.runtime.signal_snapshot(&f.scopes[1]).unwrap().stamp;
    let same_symbol_peer_stamp = f.runtime.signal_snapshot(&f.scopes[3]).unwrap().stamp;
    for sequence in 2..=5 {
        offer(&mut f, 0, sequence);
    }
    assert_eq!(
        f.runtime
            .enqueue(&f.scopes[0], &trade(0, 6, 100), DataQualityFlags::NONE),
        Err(IsolationError::Capacity)
    );
    let closed = f.runtime.scope_snapshot(&f.scopes[0]).unwrap();
    assert_eq!(closed.last_error, Some(IsolationError::Capacity));
    assert_eq!(
        (
            closed.state,
            closed.queued,
            closed.discarded,
            closed.applied
        ),
        (IsolationState::Paused, 0, 5, 1)
    );
    for index in 1..4 {
        offer(&mut f, index, 2);
    }
    assert_eq!(f.runtime.drain(100).unwrap().applied, 3);
    assert!(f.gates[1]
        .admit_stamp(&peer_stamp, ReadinessAction::Order)
        .is_ok());
    assert!(f.gates[3]
        .admit_stamp(&same_symbol_peer_stamp, ReadinessAction::Order)
        .is_ok());
    let ticket = f.runtime.recovery_ticket(&f.scopes[0]).unwrap();
    let mut records: Vec<_> = (2..=6).map(|s| wal(0, s)).collect();
    let plan = f
        .runtime
        .prepare_scope_restore(&ticket, &checkpoint, &records, MarketDataWalSequence(6))
        .unwrap();
    assert_eq!(
        f.runtime
            .enqueue(&f.scopes[0], &trade(0, 7, 100), DataQualityFlags::NONE),
        Err(IsolationError::Paused)
    );
    assert_eq!(
        f.runtime.commit_scope_restore(plan).unwrap_err(),
        IsolationError::StaleRecovery
    );
    assert!(matches!(
        f.runtime
            .prepare_scope_restore(&ticket, &checkpoint, &records, MarketDataWalSequence(6)),
        Err(IsolationError::UncoveredInput)
    ));
    records.push(wal(0, 7));
    let plan = f
        .runtime
        .prepare_scope_restore(&ticket, &checkpoint, &records, MarketDataWalSequence(7))
        .unwrap();
    assert_eq!(
        f.runtime
            .commit_scope_restore(plan)
            .unwrap()
            .replayed_events,
        6
    );
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        7
    );
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    publish(&f.authority, &f.gates[0], 2);
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[0]).unwrap().last_error,
        None
    );
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    offer(&mut f, 0, 8);
    assert_eq!(f.runtime.drain(1).unwrap().applied, 1);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    assert!(f.gates[1]
        .admit_stamp(&peer_stamp, ReadinessAction::Order)
        .is_ok());
}

#[test]
fn parent_closures_invalidate_old_plans_and_never_reopen_siblings() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    let saved = f
        .runtime
        .capture_scope_checkpoint(&f.scopes[0], MarketDataWalSequence(1))
        .unwrap();
    let old = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let plan = f
        .runtime
        .prepare_scope_restore(&old, &saved, &[], MarketDataWalSequence(1))
        .unwrap();
    let c = f.runtime.signal_snapshot(&f.scopes[2]).unwrap().stamp;
    let d = f.runtime.signal_snapshot(&f.scopes[3]).unwrap().stamp;
    f.runtime.pause_partition(&f.partitions[0]).unwrap();
    f.runtime.resume_partition(&f.partitions[0]).unwrap();
    assert_eq!(
        f.runtime.commit_scope_restore(plan).unwrap_err(),
        IsolationError::StaleRecovery
    );
    assert!(f.gates[2].admit_stamp(&c, ReadinessAction::Order).is_ok());
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[1]).unwrap().state,
        IsolationState::Paused
    );
    f.runtime.pause_source(&f.sources[0]).unwrap();
    f.runtime.resume_source(&f.sources[0]).unwrap();
    assert!(f.gates[2].admit_stamp(&c, ReadinessAction::Order).is_err());
    assert!(f.gates[3].admit_stamp(&d, ReadinessAction::Order).is_ok());
    let ticket = f.runtime.recovery_ticket(&f.scopes[0]).unwrap();
    let plan = f
        .runtime
        .prepare_scope_restore(&ticket, &saved, &[], MarketDataWalSequence(1))
        .unwrap();
    f.runtime.commit_scope_restore(plan).unwrap();
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[0]).unwrap().state,
        IsolationState::Running
    );
    for index in [1, 2] {
        assert_eq!(
            f.runtime.scope_snapshot(&f.scopes[index]).unwrap().state,
            IsolationState::Paused
        );
    }
    let d_ticket = f.runtime.pause_scope(&f.scopes[3]).unwrap();
    assert!(matches!(
        f.runtime
            .prepare_scope_restore(&d_ticket, &saved, &[], MarketDataWalSequence(1)),
        Err(IsolationError::Restore(RuntimeRestoreError::Identity))
    ));
}

#[test]
fn book_profile_and_epoch_work_caps_preserve_the_prefix_and_peer_progress() {
    for mode in 0..3 {
        let limits =
            IsolationScopeLimits::new(4, 2, 2, 4, if mode == 2 { 2 } else { 100 }).unwrap();
        let mut f = fixture(limits, ManualRuntimeClock::new(10_000), true);
        start(&mut f);
        for sequence in 1..=3 {
            let event = match mode {
                0 => book(0, sequence, sequence as u16 - 1),
                1 => trade(0, sequence, 99 + sequence as i64),
                _ => trade(0, sequence, 100),
            };
            f.runtime
                .enqueue(&f.scopes[0], &event, DataQualityFlags::NONE)
                .unwrap();
        }
        offer(&mut f, 1, 1);
        let report = f.runtime.drain(100).unwrap();
        assert_eq!((report.applied, report.paused), (3, 1));
        assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap().applied, 2);
        assert!(f.runtime.signal_snapshot(&f.scopes[1]).is_ok());
        if mode == 0 {
            assert_eq!(
                f.runtime
                    .book_snapshot(&f.scopes[0])
                    .unwrap()
                    .unwrap()
                    .bids
                    .len(),
                2
            );
        } else {
            assert_eq!(
                f.runtime
                    .analytics_snapshot(&f.scopes[0])
                    .unwrap()
                    .unwrap()
                    .buy_volume,
                2
            );
        }
    }
}

#[test]
fn quality_and_numeric_rejections_close_only_the_identified_scope() {
    for invalid in 0..3 {
        let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
        start(&mut f);
        seed(&mut f);
        let mut event = trade(0, 2, 100);
        if let RawEvent::Trade(t) = &mut event {
            if invalid == 0 {
                t.size = i64::MAX;
            }
            if invalid == 1 {
                t.ts_exchange_ns = u64::MAX;
            }
        }
        let quality = if invalid == 2 {
            DataQualityFlags::ADAPTER_DEGRADED
        } else {
            DataQualityFlags::NONE
        };
        assert_eq!(
            f.runtime
                .enqueue_partition(&f.partitions[0], &event, quality),
            Err(IsolationError::InvalidEvent)
        );
        assert_eq!(
            f.runtime.scope_snapshot(&f.scopes[0]).unwrap().state,
            IsolationState::Paused
        );
        for index in 1..4 {
            assert!(f.runtime.signal_snapshot(&f.scopes[index]).is_ok());
        }
    }
}

struct PanicOnceClock(Arc<AtomicBool>);
impl RuntimeClock for PanicOnceClock {
    fn now_ns(&self) -> u64 {
        assert!(
            !self.0.swap(false, Ordering::Relaxed),
            "injected clock panic"
        );
        10_000
    }
}
#[test]
fn a_host_callback_panic_cannot_interrupt_other_queued_instruments() {
    let panic = Arc::new(AtomicBool::new(false));
    let mut f = fixture(limits(), PanicOnceClock(Arc::clone(&panic)), true);
    start(&mut f);
    offer(&mut f, 0, 1);
    offer(&mut f, 1, 1);
    panic.store(true, Ordering::Relaxed);
    let result = f.runtime.drain(100).unwrap();
    assert_eq!((result.attempted, result.applied, result.paused), (2, 1, 1));
    assert_eq!(
        f.runtime.scope_snapshot(&f.scopes[0]).unwrap().state,
        IsolationState::Paused
    );
    assert!(f.runtime.signal_snapshot(&f.scopes[1]).is_ok());
}

#[test]
fn normalized_numeric_envelopes_are_explicit_and_checkpoint_identity_binds_leaf_policy() {
    assert!(limits()
        .with_numeric_limits(1_000_000_000_000, 1_000_000_000)
        .is_err());
    let configured = limits()
        .with_numeric_limits(10_000_000_000, 100_000)
        .unwrap();
    let mut f = fixture(configured, ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    f.runtime
        .enqueue(
            &f.scopes[0],
            &trade(0, 1, 6_000_000_000),
            DataQualityFlags::NONE,
        )
        .unwrap();
    assert_eq!(f.runtime.drain(1).unwrap().applied, 1);
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .last_price,
        6_000_000_000
    );
    let frame = f
        .runtime
        .capture_scope_checkpoint(&f.scopes[0], MarketDataWalSequence(1))
        .unwrap();
    let changed = IsolationScopeLimits::new(8, 2, 2, 4, 100)
        .unwrap()
        .with_numeric_limits(10_000_000_000, 100_000)
        .unwrap();
    let mut target = fixture(changed, ManualRuntimeClock::new(10_000), true);
    start(&mut target);
    let ticket = target.runtime.pause_scope(&target.scopes[0]).unwrap();
    assert!(matches!(
        target
            .runtime
            .prepare_scope_restore(&ticket, &frame, &[], MarketDataWalSequence(1)),
        Err(IsolationError::Restore(RuntimeRestoreError::Identity))
    ));
}

#[cfg(feature = "tickbar")]
#[test]
fn tickbar_gap_work_is_bounded_independently_of_a_peer() {
    let mut f = fixture(
        limits().with_tickbar(1_000_000_000).unwrap(),
        ManualRuntimeClock::new(10_000),
        true,
    );
    start(&mut f);
    seed(&mut f);
    let mut distant = trade(0, 2, 100);
    if let RawEvent::Trade(t) = &mut distant {
        t.ts_exchange_ns = 1_000_000_000_000;
    }
    f.runtime
        .enqueue(&f.scopes[0], &distant, DataQualityFlags::NONE)
        .unwrap();
    offer(&mut f, 1, 2);
    let report = f.runtime.drain(100).unwrap();
    assert_eq!((report.applied, report.paused), (1, 1));
    assert!(f.runtime.bar_series(&f.scopes[1]).unwrap().is_some());
    assert!(f.runtime.signal_snapshot(&f.scopes[1]).is_ok());
}

#[test]
fn closing_one_resource_scope_blocks_its_orders_while_peer_dispatch_continues() {
    use of_execution::{
        AllowAllRiskGate, ExecutionEngine, ExecutionEventBuffer, InMemoryJournal, RouteConfig,
        RouteKey, SimExecutionAdapter,
    };
    use of_execution_core::{
        ExecutionSymbol, FixedAscii, OrderPrice, OrderQty, OrderRequest, OrderSide, OrderType,
        RiskLimits, TimeInForce,
    };
    fn id<const N: usize>(value: &str) -> FixedAscii<N> {
        FixedAscii::new(value).unwrap()
    }
    fn route(instrument: &str) -> RouteConfig {
        RouteConfig {
            route_id: id("SIM"),
            account_id: id("ACC"),
            symbol: ExecutionSymbol::new("TEST", instrument).unwrap(),
            enabled: true,
            risk_limits: RiskLimits {
                kill_switch: false,
                max_order_qty: 100,
                max_order_notional: 1_000_000,
                max_open_orders: 10,
                max_open_notional: 10_000_000,
                price_band_ticks: 0,
            },
        }
    }
    fn order(instrument: &str, client: &str) -> OrderRequest {
        OrderRequest {
            client_order_id: id(client),
            account_id: id("ACC"),
            route_id: id("SIM"),
            strategy_id: id("STRAT"),
            symbol: ExecutionSymbol::new("TEST", instrument).unwrap(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            time_in_force: TimeInForce::Day,
            quantity: OrderQty(1),
            limit_price: OrderPrice(100),
            stop_price: OrderPrice(0),
            ts_exchange_ns: 1,
            ts_recv_ns: 2,
        }
    }
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    let a = f.runtime.signal_snapshot(&f.scopes[0]).unwrap();
    let b = f.runtime.signal_snapshot(&f.scopes[1]).unwrap();
    let routes = vec![route("A"), route("B")];
    let bindings: Vec<_> = routes
        .iter()
        .zip(f.gates.iter())
        .map(|(r, gate)| {
            (
                RouteKey::new(r.route_id, r.account_id, r.symbol),
                gate.clone(),
            )
        })
        .collect();
    let mut exec = ExecutionEngine::new(
        SimExecutionAdapter::default(),
        AllowAllRiskGate,
        InMemoryJournal::default(),
        routes,
    );
    exec.configure_consumer_gate(&bindings).unwrap();
    exec.start().unwrap();
    f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let mut out = ExecutionEventBuffer::with_capacity(16);
    assert!(exec
        .submit_with_readiness(order("A", "closed"), a.stamp, &mut out)
        .is_err());
    assert!(exec.journal().records().is_empty());
    assert!(out.is_empty());
    assert!(exec.order_state(&id("closed")).is_none());
    exec.submit_with_readiness(order("B", "peer"), b.stamp, &mut out)
        .unwrap();
    assert!(!exec.journal().records().is_empty());
    assert!(!out.is_empty());
    assert!(exec.order_state(&id("peer")).is_some());
    assert_eq!(exec.runbook_snapshot().available_route_count, 1);
}
