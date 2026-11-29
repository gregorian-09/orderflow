//! Actual stopped-WAL barriers, checkpoint restore and storage/policy failures.
//!
//! Test cases include
//! `final_checkpoint_binds_the_single_stopped_wal_barrier_and_restores_tail_analytics`,
//! `checkpoint_preflight_returns_the_unchanged_engine_and_permission`,
//! `unproven_native_prefix_cannot_be_promoted_by_shutdown`,
//! `external_wal_is_not_claimed_synced_and_host_retains_its_writer`, among related boundary cases.
//! The file is grouped under `crates/of_runtime/tests/lifecycle/shutdown_owned` beside
//! `concurrency`, `support`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::*;

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "of-shutdown-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn store(&self, sync: bool) -> FileMarketDataCheckpointStore {
        FileMarketDataCheckpointStore::open(
            MarketDataCheckpointConfig::new(self.0.join("checkpoints")).with_sync_on_save(sync),
        )
        .unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn owned_wal(engine: &mut Engine<Adapter, DeltaMomentumSignal>, temp: &Temp) {
    engine
        .configure_market_data_wal(
            SegmentedMarketDataWalConfig::new(temp.0.join("wal")),
            BoundedMarketDataWriterConfig::new().with_queue_capacity(32),
            MarketDataPersistenceFailureAction::StopMarketData,
        )
        .unwrap();
}
fn seed(engine: &mut Engine<Adapter, DeltaMomentumSignal>) {
    for (side, seq, price) in [(Side::Bid, 1, 100), (Side::Ask, 2, 102)] {
        engine
            .ingest_book(
                BookUpdate {
                    symbol: symbol(),
                    side,
                    level: 0,
                    price,
                    size: 20,
                    action: BookAction::Upsert,
                    sequence: seq,
                    ts_exchange_ns: seq,
                    ts_recv_ns: seq,
                },
                DataQualityFlags::NONE,
            )
            .unwrap();
    }
    if let RawEvent::Trade(t) = trade(1) {
        engine.ingest_trade(t, DataQualityFlags::NONE).unwrap();
    }
    engine.mark_market_data_ready().unwrap();
}

#[test]
fn final_checkpoint_binds_the_single_stopped_wal_barrier_and_restores_tail_analytics() {
    let temp = Temp::new();
    let store = temp.store(true);
    let (mut source, released, _) = engine(vec![
        Step::Events(vec![trade(2)]),
        Step::Events(vec![trade(3)]),
    ]);
    owned_wal(&mut source, &temp);
    source.start().unwrap();
    seed(&mut source);
    let mut task = source
        .shutdown_owned_with_checkpoint(policy(5, 10), store.clone())
        .unwrap();
    let report = finish(&mut task);
    assert_eq!(report.reason, RuntimeShutdownReason::Drained);
    assert_eq!(report.failure, None);
    assert!(
        report.drain_complete
            && report.worker_finished
            && report.engine_released
            && report.wal_synced
    );
    assert_eq!(
        (
            report.polls,
            report.applied_events,
            report.unconfirmed_events
        ),
        (3, 2, 0)
    );
    let metrics = report.wal_metrics.unwrap();
    assert!(metrics.stopped);
    assert_eq!(metrics.flushes, 1);
    assert_eq!(metrics.last_synced_sequence, Some(MarketDataWalSequence(5)));
    let checkpoint = report.checkpoint.unwrap();
    assert!(checkpoint.persistence_flushed);
    assert_eq!(checkpoint.wal_sequence, MarketDataWalSequence(5));
    let stored = store
        .load_checkpoint_bounded(
            "ORDERFLOW_RUNTIME",
            "default",
            checkpoint.manifest.id,
            16_777_216,
        )
        .unwrap();
    let frame =
        RuntimeStateCheckpoint::from_bytes(&stored.payload, RuntimeCheckpointLimits::default())
            .unwrap();
    assert_eq!(frame.wal_sequence(), stored.wal_sequence);
    let (mut target, _, _) = engine(vec![]);
    target.start().unwrap();
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_runtime_restore(&frame, &[], stored.wal_sequence)
        .unwrap();
    target.commit_runtime_restore(plan).unwrap();
    assert_eq!(target.analytics_snapshot(&symbol()).unwrap().buy_volume, 6);
    assert!(released.load(Ordering::SeqCst));
}

#[test]
fn checkpoint_preflight_returns_the_unchanged_engine_and_permission() {
    let temp = Temp::new();
    let store = temp.store(false);
    let (mut source, _, polls) = engine(vec![Step::Panic]);
    let (authority, gate) = gated(&mut source);
    owned_wal(&mut source, &temp);
    source.start().unwrap();
    seed(&mut source);
    open(&authority, &gate);
    let stamp = gate.admit(ReadinessAction::Order).unwrap().stamp();
    let before = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let error = source
        .shutdown_owned_with_checkpoint(policy(5, 10), store)
        .unwrap_err();
    assert_eq!(
        error.reason(),
        RuntimeShutdownStartFailure::UnsyncedCheckpointStore
    );
    let source = error.into_engine();
    assert_eq!(polls.load(Ordering::SeqCst), 0);
    assert!(gate.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
    assert_eq!(
        source
            .capture_runtime_state(MarketDataWalSequence(3))
            .unwrap()
            .as_bytes(),
        before.as_bytes()
    );
    assert_eq!(source.market_data_writer_metrics().unwrap().flushes, 0);
}

#[test]
fn unproven_native_prefix_cannot_be_promoted_by_shutdown() {
    let temp = Temp::new();
    let store = temp.store(true);
    let (mut source, released, _) = engine(vec![]);
    owned_wal(&mut source, &temp);
    source.start().unwrap();
    let report = finish(
        &mut source
            .shutdown_owned_with_checkpoint(policy(3, 10), store)
            .unwrap(),
    );
    assert_eq!(report.reason, RuntimeShutdownReason::Failed);
    assert_eq!(report.failure, Some(RuntimeShutdownFailure::Checkpoint));
    assert!(report.wal_synced && report.checkpoint.is_none() && report.engine_released);
    assert!(released.load(Ordering::SeqCst));
}

#[test]
fn external_wal_is_not_claimed_synced_and_host_retains_its_writer() {
    let temp = Temp::new();
    let writer = BoundedMarketDataWalWriter::start(
        SegmentedMarketDataWalConfig::new(temp.0.join("wal")),
        BoundedMarketDataWriterConfig::new(),
    )
    .unwrap();
    let (mut source, _, _) = engine(vec![]);
    source.set_market_data_wal_producer(
        Some(writer.producer()),
        MarketDataPersistenceFailureAction::StopMarketData,
    );
    source.start().unwrap();
    let report = finish(&mut source.shutdown_owned(policy(3, 10)).unwrap());
    assert_eq!(report.reason, RuntimeShutdownReason::Failed);
    assert_eq!(report.failure, Some(RuntimeShutdownFailure::ExternalWal));
    assert!(!report.wal_synced && report.engine_released);
    assert!(!writer.metrics().stopped);
    writer.shutdown().unwrap();
}

#[test]
fn checkpoint_storage_failure_retains_wal_proof_without_claiming_a_native_save() {
    let temp = Temp::new();
    let store = temp.store(true);
    let (mut source, released, _) = engine(vec![]);
    owned_wal(&mut source, &temp);
    source.start().unwrap();
    seed(&mut source);
    std::fs::remove_dir(store.config().root()).unwrap();
    std::fs::write(store.config().root(), b"deliberate non-directory").unwrap();
    let report = finish(
        &mut source
            .shutdown_owned_with_checkpoint(policy(3, 10), store)
            .unwrap(),
    );
    assert_eq!(report.reason, RuntimeShutdownReason::Failed);
    assert_eq!(report.failure, Some(RuntimeShutdownFailure::Checkpoint));
    assert!(report.wal_synced && report.engine_released && report.checkpoint.is_none());
    assert_eq!(
        report.wal_metrics.unwrap().last_synced_sequence,
        Some(MarketDataWalSequence(3))
    );
    assert!(released.load(Ordering::SeqCst));
}

#[test]
fn synced_wal_prefix_does_not_hide_memory_only_native_input_loss() {
    let temp = Temp::new();
    let store = temp.store(true);
    let (mut source, _, _) = engine(vec![]);
    source
        .configure_market_data_wal(
            SegmentedMarketDataWalConfig::new(temp.0.join("wal")).with_max_payload_bytes(1),
            BoundedMarketDataWriterConfig::new(),
            MarketDataPersistenceFailureAction::MemoryOnly,
        )
        .unwrap();
    source.start().unwrap();
    if let RawEvent::Trade(t) = trade(1) {
        source.ingest_trade(t, DataQualityFlags::NONE).unwrap();
    }
    source.mark_market_data_ready().unwrap();
    let report = finish(
        &mut source
            .shutdown_owned_with_checkpoint(policy(3, 10), store.clone())
            .unwrap(),
    );
    assert_eq!(report.reason, RuntimeShutdownReason::Failed);
    assert_eq!(report.failure, Some(RuntimeShutdownFailure::WalInputLoss));
    assert!(report.wal_synced && report.wal_memory_only);
    assert_eq!(report.wal_rejected_records, 1);
    let checkpoint = report.checkpoint.unwrap();
    assert_eq!(checkpoint.wal_sequence, MarketDataWalSequence(0));
    let stored = store
        .load_checkpoint_bounded(
            "ORDERFLOW_RUNTIME",
            "default",
            checkpoint.manifest.id,
            16_777_216,
        )
        .unwrap();
    let frame =
        RuntimeStateCheckpoint::from_bytes(&stored.payload, RuntimeCheckpointLimits::default())
            .unwrap();
    let (mut target, _, _) = engine(vec![]);
    target.start().unwrap();
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_runtime_restore(&frame, &[], MarketDataWalSequence(0))
        .unwrap();
    target.commit_runtime_restore(plan).unwrap();
    assert_eq!(target.analytics_snapshot(&symbol()).unwrap().buy_volume, 1);
}
