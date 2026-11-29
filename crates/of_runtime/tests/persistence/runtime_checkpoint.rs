//! Complete native checkpoint continuation and failure isolation through public APIs.
//!
//! Test cases include `all_six_native_models_restore_full_runtime_state_and_continue`,
//! `malformed_frames_identity_and_wal_fail_without_touching_live_state`,
//! `prepared_plans_are_engine_bound_and_stale_after_mutation`,
//! `bounded_file_and_segment_replay_verify_checksum_chain_and_exact_tail`, among related boundary
//! cases. The file is grouped under `crates/of_runtime/tests/persistence`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use of_adapters::*;
use of_core::*;
use of_persist::*;
use of_runtime::*;
use of_signals::*;
use sha2::{Digest, Sha256};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

struct CountingAdapter(Arc<AtomicUsize>);
impl MarketDataAdapter for CountingAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
    fn subscribe(&mut self, _: SubscribeReq) -> AdapterResult<()> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
    fn unsubscribe(&mut self, _: SymbolId) -> AdapterResult<()> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
    fn poll(&mut self, _: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(0)
    }
    fn health(&self) -> AdapterHealth {
        self.0.fetch_add(1, Ordering::Relaxed);
        AdapterHealth {
            connected: true,
            degraded: false,
            last_error: None,
            protocol_info: None,
        }
    }
}
fn symbol() -> SymbolId {
    SymbolId {
        venue: "TEST".into(),
        symbol: "ABC".into(),
    }
}
fn book(side: Side, seq: u64) -> BookUpdate {
    BookUpdate {
        symbol: symbol(),
        side,
        level: 0,
        price: if side == Side::Bid { 100 } else { 102 },
        size: 20,
        action: BookAction::Upsert,
        sequence: seq,
        ts_exchange_ns: seq * 1_000,
        ts_recv_ns: seq * 1_000 + 1,
    }
}
fn trade(seq: u64) -> TradePrint {
    TradePrint {
        symbol: symbol(),
        price: 101,
        size: 10,
        aggressor_side: Side::Bid,
        sequence: seq,
        ts_exchange_ns: seq * 1_000 + 3_000,
        ts_recv_ns: seq * 1_000 + 3_001,
    }
}
fn engine<S: NativeCheckpointSignal>(signal: S) -> (Engine<CountingAdapter, S>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut engine = Engine::new(
        EngineConfig::default(),
        CountingAdapter(Arc::clone(&calls)),
        signal,
    )
    .with_clock(ManualRuntimeClock::new(10_000));
    engine
        .configure_runtime_checkpoints([7; 32], RuntimeCheckpointLimits::default())
        .unwrap();
    engine.start().unwrap();
    (engine, calls)
}
fn seed<S: NativeCheckpointSignal>(engine: &mut Engine<CountingAdapter, S>) {
    engine
        .ingest_book(book(Side::Bid, 1), DataQualityFlags::NONE)
        .unwrap();
    engine
        .ingest_book(book(Side::Ask, 2), DataQualityFlags::NONE)
        .unwrap();
    engine
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    engine.mark_market_data_ready().unwrap();
}
fn wal_trade(wal: u64, seq: u64) -> MarketDataWalRecord {
    let trade = trade(seq);
    let mut payload = Vec::new();
    NormalizedMarketDataRecordInput::trade(trade.clone())
        .encode_into(&mut payload)
        .unwrap();
    MarketDataWalRecord::new(
        MarketDataWalSequence(wal),
        MarketDataWalRecordKind::TradePrint,
        seq,
        seq,
        trade.ts_exchange_ns,
        trade.ts_recv_ns,
        payload,
    )
}
fn journey<S: NativeCheckpointSignal>(source_signal: S, target_signal: S) {
    let (mut source, _) = engine(source_signal);
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let (mut target, calls) = engine(target_signal);
    target.begin_recovery().unwrap();
    let before = target.state_hash_hex();
    let call_count = calls.load(Ordering::Relaxed);
    let record = wal_trade(4, 2);
    let plan = target
        .prepare_runtime_restore(&saved, &[record], MarketDataWalSequence(4))
        .unwrap();
    assert_eq!(target.state_hash_hex(), before);
    assert_eq!(calls.load(Ordering::Relaxed), call_count);
    assert_eq!(plan.replayed_events(), 1);
    let report = target.commit_runtime_restore(plan).unwrap();
    assert_eq!(report.wal_sequence, MarketDataWalSequence(4));
    source
        .ingest_trade(trade(2), DataQualityFlags::NONE)
        .unwrap();
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(4))
            .unwrap()
            .as_bytes(),
        source
            .capture_runtime_state(MarketDataWalSequence(4))
            .unwrap()
            .as_bytes()
    );
    // Future book/trade work continues from the reconstructed owners.
    for e in [&mut source, &mut target] {
        e.ingest_book(book(Side::Bid, 3), DataQualityFlags::NONE)
            .unwrap();
        e.ingest_trade(trade(3), DataQualityFlags::NONE).unwrap();
    }
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(6))
            .unwrap()
            .as_bytes(),
        source
            .capture_runtime_state(MarketDataWalSequence(6))
            .unwrap()
            .as_bytes()
    );
}
#[test]
fn all_six_native_models_restore_full_runtime_state_and_continue() {
    journey(DeltaMomentumSignal::new(100), DeltaMomentumSignal::new(100));
    journey(
        VolumeImbalanceSignal::new(100),
        VolumeImbalanceSignal::new(100),
    );
    journey(
        CumulativeDeltaSignal::new(100),
        CumulativeDeltaSignal::new(100),
    );
    journey(AbsorptionSignal::new(100, 2), AbsorptionSignal::new(100, 2));
    journey(ExhaustionSignal::new(100), ExhaustionSignal::new(100));
    journey(
        SweepDetectionSignal::new(100, 1),
        SweepDetectionSignal::new(100, 1),
    );
}
#[test]
fn malformed_frames_identity_and_wal_fail_without_touching_live_state() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let (mut target, calls) = engine(DeltaMomentumSignal::new(100));
    seed(&mut target);
    target.begin_recovery().unwrap();
    let before = target
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let call_count = calls.load(Ordering::Relaxed);
    for end in 0..saved.as_bytes().len() {
        assert!(RuntimeStateCheckpoint::from_bytes(
            &saved.as_bytes()[..end],
            RuntimeCheckpointLimits::default()
        )
        .is_err());
    }
    let mut corrupt = saved.as_bytes().to_vec();
    corrupt[100] ^= 1;
    assert!(matches!(
        RuntimeStateCheckpoint::from_bytes(&corrupt, RuntimeCheckpointLimits::default()),
        Err(RuntimeRestoreError::Integrity)
    ));
    for (offset, error) in [
        (16, RuntimeRestoreError::Identity),
        (48, RuntimeRestoreError::Configuration),
    ] {
        let mut changed = saved.as_bytes().to_vec();
        changed[offset] ^= 1;
        let end = changed.len() - 32;
        let checksum = Sha256::digest(&changed[..end]);
        changed[end..].copy_from_slice(&checksum);
        let frame =
            RuntimeStateCheckpoint::from_bytes(&changed, RuntimeCheckpointLimits::default())
                .unwrap();
        assert!(
            matches!(target.prepare_runtime_restore(&frame,&[],MarketDataWalSequence(3)),Err(e) if e==error)
        );
    }
    for records in [
        vec![wal_trade(5, 2)],
        vec![wal_trade(4, 2), wal_trade(4, 3)],
    ] {
        let end = MarketDataWalSequence(3 + records.len() as u64);
        assert!(target
            .prepare_runtime_restore(&saved, &records, end)
            .is_err());
    }
    let mut malformed = wal_trade(4, 2);
    malformed.payload.clear();
    assert!(target
        .prepare_runtime_restore(&saved, &[malformed], MarketDataWalSequence(4))
        .is_err());
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(3))
            .unwrap()
            .as_bytes(),
        before.as_bytes()
    );
    assert_eq!(calls.load(Ordering::Relaxed), call_count);
}
#[test]
fn prepared_plans_are_engine_bound_and_stale_after_mutation() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let (mut target, _) = engine(DeltaMomentumSignal::new(100));
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(3))
        .unwrap();
    target
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    assert_eq!(
        target.commit_runtime_restore(plan).unwrap_err(),
        RuntimeRestoreError::StalePlan
    );
    let (mut other, _) = engine(DeltaMomentumSignal::new(100));
    other.begin_recovery().unwrap();
    let plan = target
        .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(3))
        .unwrap();
    assert_eq!(
        other.commit_runtime_restore(plan).unwrap_err(),
        RuntimeRestoreError::StalePlan
    );
}

static NEXT_WAL: AtomicUsize = AtomicUsize::new(0);
struct TempWal(std::path::PathBuf);
impl TempWal {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "of-runtime-state-{}-{}",
            std::process::id(),
            NEXT_WAL.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempWal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn append_input(wal: &mut MarketDataWal, input: NormalizedMarketDataRecordInput) {
    let (kind, sequence, exchange, receive) = match &input {
        NormalizedMarketDataRecordInput::Book { event, .. } => (
            MarketDataWalRecordKind::BookUpdate,
            event.sequence,
            event.ts_exchange_ns,
            event.ts_recv_ns,
        ),
        NormalizedMarketDataRecordInput::Trade { event, .. } => (
            MarketDataWalRecordKind::TradePrint,
            event.sequence,
            event.ts_exchange_ns,
            event.ts_recv_ns,
        ),
        _ => panic!("test fixture only supports native events"),
    };
    let mut payload = Vec::new();
    input.encode_into(&mut payload).unwrap();
    wal.append_record(kind, sequence, sequence, exchange, receive, &payload)
        .unwrap();
}
#[test]
fn bounded_file_and_segment_replay_verify_checksum_chain_and_exact_tail() {
    let temp = TempWal::new();
    let path = temp.0.join("source.wal");
    let mut wal = MarketDataWal::open(MarketDataWalConfig::new(&path)).unwrap();
    append_input(
        &mut wal,
        NormalizedMarketDataRecordInput::book(book(Side::Bid, 1)),
    );
    append_input(
        &mut wal,
        NormalizedMarketDataRecordInput::book(book(Side::Ask, 2)),
    );
    append_input(&mut wal, NormalizedMarketDataRecordInput::trade(trade(1)));
    let split = std::fs::metadata(&path).unwrap().len() as usize;
    append_input(&mut wal, NormalizedMarketDataRecordInput::trade(trade(2)));
    drop(wal);
    let bytes = std::fs::read(&path).unwrap();
    let first = temp.0.join("first.wal");
    let second = temp.0.join("second.wal");
    std::fs::write(&first, &bytes[..split]).unwrap();
    std::fs::write(&second, &bytes[split..]).unwrap();
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let (mut target, calls) = engine(DeltaMomentumSignal::new(100));
    target.begin_recovery().unwrap();
    let before = calls.load(Ordering::Relaxed);
    let plan = target
        .prepare_runtime_restore_from_wal_segments(
            &saved,
            &[first.clone(), second.clone()],
            MarketDataWalReadAnchor::default(),
            MarketDataWalSequence(4),
        )
        .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), before);
    target.commit_runtime_restore(plan).unwrap();
    source
        .ingest_trade(trade(2), DataQualityFlags::NONE)
        .unwrap();
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(4))
            .unwrap()
            .as_bytes(),
        source
            .capture_runtime_state(MarketDataWalSequence(4))
            .unwrap()
            .as_bytes()
    );
    target.begin_recovery().unwrap();
    let old = target
        .capture_runtime_state(MarketDataWalSequence(4))
        .unwrap();
    let count = calls.load(Ordering::Relaxed);
    // A corrupt prefix outside the selected post-checkpoint range is still rejected.
    let mut bad = bytes.clone();
    bad[64] ^= 1;
    std::fs::write(&path, bad).unwrap();
    assert_eq!(
        target
            .prepare_runtime_restore_from_wal_segments(
                &saved,
                std::slice::from_ref(&path),
                MarketDataWalReadAnchor::default(),
                MarketDataWalSequence(4)
            )
            .unwrap_err(),
        RuntimeRestoreError::WalRead
    );
    // A fully valid, but incomplete, tail cannot publish readiness.
    std::fs::write(&path, &bytes[..split]).unwrap();
    assert_eq!(
        target
            .prepare_runtime_restore_from_wal_segments(
                &saved,
                &[path],
                MarketDataWalReadAnchor::default(),
                MarketDataWalSequence(4)
            )
            .unwrap_err(),
        RuntimeRestoreError::WalAnchor
    );
    assert!(target
        .prepare_runtime_restore_from_wal_segments(
            &saved,
            &[second, first],
            MarketDataWalReadAnchor::default(),
            MarketDataWalSequence(4)
        )
        .is_err());
    assert_eq!(calls.load(Ordering::Relaxed), count);
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(4))
            .unwrap()
            .as_bytes(),
        old.as_bytes()
    );
}

#[test]
fn failed_native_ingress_cannot_be_checkpointed_or_reopened_without_restoration() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    assert!(source
        .capture_runtime_state(MarketDataWalSequence(0))
        .is_err());
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let mut bad = book(Side::Bid, 3);
    bad.level = 1;
    bad.size = i64::MAX;
    assert!(source.ingest_book(bad, DataQualityFlags::NONE).is_err());
    assert!(source
        .capture_runtime_state(MarketDataWalSequence(3))
        .is_err());
    assert!(source.mark_market_data_ready().is_err());
    assert!(source.signal_snapshot(&symbol()).is_none());
    let plan = source
        .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(3))
        .unwrap();
    source.commit_runtime_restore(plan).unwrap();
    assert_eq!(
        source
            .capture_runtime_state(MarketDataWalSequence(3))
            .unwrap()
            .as_bytes(),
        saved.as_bytes()
    );
    source
        .ingest_book(book(Side::Bid, 3), DataQualityFlags::NONE)
        .unwrap();
    assert!(source
        .capture_runtime_state(MarketDataWalSequence(4))
        .is_ok());
}
#[test]
fn invalid_native_replay_does_not_poison_or_change_the_live_target() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let (mut target, calls) = engine(DeltaMomentumSignal::new(100));
    seed(&mut target);
    target.begin_recovery().unwrap();
    let before = target
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let count = calls.load(Ordering::Relaxed);
    let mut bad = book(Side::Bid, 3);
    bad.level = 1;
    bad.size = i64::MAX;
    let mut payload = Vec::new();
    NormalizedMarketDataRecordInput::book(bad.clone())
        .encode_into(&mut payload)
        .unwrap();
    let record = MarketDataWalRecord::new(
        MarketDataWalSequence(4),
        MarketDataWalRecordKind::BookUpdate,
        3,
        3,
        bad.ts_exchange_ns,
        bad.ts_recv_ns,
        payload,
    );
    assert_eq!(
        target
            .prepare_runtime_restore(&saved, &[record], MarketDataWalSequence(4))
            .unwrap_err(),
        RuntimeRestoreError::Replay
    );
    assert_eq!(calls.load(Ordering::Relaxed), count);
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(3))
            .unwrap()
            .as_bytes(),
        before.as_bytes()
    );
}

#[cfg(feature = "tickbar")]
#[test]
fn runtime_tickbar_pending_output_and_destructive_query_fences_survive_restore() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    source.set_tickbar_interval(Some(1_000));
    seed(&mut source);
    source
        .ingest_trade(trade(2), DataQualityFlags::NONE)
        .unwrap();
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(4))
        .unwrap();
    let (mut target, _) = engine(DeltaMomentumSignal::new(100));
    target.set_tickbar_interval(Some(1_000));
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_runtime_restore(&saved, &[wal_trade(5, 3)], MarketDataWalSequence(5))
        .unwrap();
    target.commit_runtime_restore(plan).unwrap();
    source
        .ingest_trade(trade(3), DataQualityFlags::NONE)
        .unwrap();
    let current = source
        .capture_runtime_state(MarketDataWalSequence(5))
        .unwrap();
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(5))
            .unwrap()
            .as_bytes(),
        current.as_bytes()
    );
    target.begin_recovery().unwrap();
    let stale = target
        .prepare_runtime_restore(&current, &[], MarketDataWalSequence(5))
        .unwrap();
    assert_eq!(target.bar_series(&symbol()), source.bar_series(&symbol()));
    assert_eq!(
        target.commit_runtime_restore(stale).unwrap_err(),
        RuntimeRestoreError::StalePlan
    );
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(5))
            .unwrap()
            .as_bytes(),
        source
            .capture_runtime_state(MarketDataWalSequence(5))
            .unwrap()
            .as_bytes()
    );
}
#[test]
fn owned_wal_save_binds_inner_outer_anchor_and_stored_state() {
    let temp = TempWal::new();
    let store = FileMarketDataCheckpointStore::open(
        MarketDataCheckpointConfig::new(temp.0.join("checkpoints")).with_sync_on_save(true),
    )
    .unwrap();
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    source
        .configure_market_data_wal(
            SegmentedMarketDataWalConfig::new(temp.0.join("wal")),
            BoundedMarketDataWriterConfig::new().with_queue_capacity(32),
            MarketDataPersistenceFailureAction::StopMarketData,
        )
        .unwrap();
    seed(&mut source);
    let report = source.save_runtime_state_checkpoint(&store).unwrap();
    assert!(report.persistence_flushed);
    assert_eq!(report.wal_sequence, MarketDataWalSequence(3));
    let loaded = store
        .load_checkpoint_bounded(
            "ORDERFLOW_RUNTIME",
            "default",
            report.manifest.id,
            16_777_216,
        )
        .unwrap();
    assert_eq!(loaded.wal_sequence, report.wal_sequence);
    let (mut target, _) = engine(DeltaMomentumSignal::new(100));
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_stored_runtime_restore(&loaded, &[], MarketDataWalSequence(3))
        .unwrap();
    target.commit_runtime_restore(plan).unwrap();
    assert_eq!(
        target
            .capture_runtime_state(MarketDataWalSequence(3))
            .unwrap()
            .as_bytes(),
        loaded.payload
    );
    let mut wrong = loaded.clone();
    wrong.wal_sequence = MarketDataWalSequence(4);
    assert_eq!(
        target
            .prepare_stored_runtime_restore(&wrong, &[], MarketDataWalSequence(3))
            .unwrap_err(),
        RuntimeRestoreError::WalAnchor
    );
    let mut wrong = loaded;
    wrong.event_sequence += 1;
    assert_eq!(
        target
            .prepare_stored_runtime_restore(&wrong, &[], MarketDataWalSequence(3))
            .unwrap_err(),
        RuntimeRestoreError::WalAnchor
    );
    source.shutdown_market_data_persistence().unwrap();
}

#[test]
fn restore_consumes_rotating_owned_wal_seals_without_treating_them_as_market_events() {
    let temp = TempWal::new();
    let root = temp.0.join("rotating");
    let store = FileMarketDataCheckpointStore::open(MarketDataCheckpointConfig::new(
        temp.0.join("checkpoints"),
    ))
    .unwrap();
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    source
        .configure_market_data_wal(
            SegmentedMarketDataWalConfig::new(&root).with_max_segment_bytes(220),
            BoundedMarketDataWriterConfig::new(),
            MarketDataPersistenceFailureAction::StopMarketData,
        )
        .unwrap();
    seed(&mut source);
    let report = source.save_runtime_state_checkpoint(&store).unwrap();
    assert!(report.wal_sequence.0 > 3);
    let saved = store
        .load_checkpoint_bounded(
            "ORDERFLOW_RUNTIME",
            "default",
            report.manifest.id,
            16_777_216,
        )
        .unwrap();
    assert_eq!(saved.event_sequence, 3);
    source
        .ingest_trade(trade(2), DataQualityFlags::NONE)
        .unwrap();
    source.shutdown_market_data_persistence().unwrap();
    let manifest = SegmentedMarketDataWal::inspect_root(&root).unwrap();
    let target_sequence = manifest.segments.last().unwrap().last_sequence.unwrap();
    let paths: Vec<_> = manifest.segments.iter().map(|s| s.path.clone()).collect();
    let (mut target, _) = engine(DeltaMomentumSignal::new(100));
    target.begin_recovery().unwrap();
    let plan = target
        .prepare_stored_runtime_restore_from_wal_segments(
            &saved,
            &paths,
            MarketDataWalReadAnchor::default(),
            target_sequence,
        )
        .unwrap();
    assert_eq!(plan.replayed_events(), 1);
    assert!(plan.validated_wal_records() > plan.replayed_events());
    let done = target.commit_runtime_restore(plan).unwrap();
    assert_eq!(done.replayed_events, 1);
    assert!(done.validated_wal_records > 1);
    assert_eq!(
        target
            .capture_runtime_state(target_sequence)
            .unwrap()
            .as_bytes(),
        source
            .capture_runtime_state(target_sequence)
            .unwrap()
            .as_bytes()
    );
}
#[test]
fn restored_cached_signals_never_restore_admission_or_reuse_pre_recovery_stamps() {
    use of_runtime::readiness::*;
    let mut authority = ReadinessAuthority::new(1, || 100).unwrap();
    let scope = authority
        .add_scope(ReadinessScopeDefinition::new("feed", "p", "TEST", "ABC", "v1").unwrap())
        .unwrap();
    let publish = |revision| {
        let ticket = authority.begin_recovery(&scope).unwrap();
        let evidence = ReadinessEvidence::new(
            &scope,
            "v1",
            1,
            revision,
            1_000_000_000,
            revision,
            true,
            true,
        )
        .unwrap();
        authority
            .publish(authority.prepare(&ticket, evidence).unwrap())
            .unwrap();
    };
    let calls = Arc::new(AtomicUsize::new(0));
    let mut target = Engine::new(
        EngineConfig::default(),
        CountingAdapter(calls),
        DeltaMomentumSignal::new(100),
    )
    .with_clock(ManualRuntimeClock::new(10_000));
    target
        .configure_runtime_checkpoints([7; 32], RuntimeCheckpointLimits::default())
        .unwrap();
    target
        .configure_consumer_gate(&[(symbol(), scope.clone())])
        .unwrap();
    target.start().unwrap();
    target.begin_recovery().unwrap();
    publish(1);
    target
        .ingest_trade(trade(1), DataQualityFlags::NONE)
        .unwrap();
    let old = target.readiness_signal_snapshot(&symbol()).unwrap();
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    let plan = target
        .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(3))
        .unwrap();
    assert!(target.readiness_signal_snapshot(&symbol()).is_ok());
    assert_eq!(target.readiness(), RuntimeReadiness::Recovering);
    target.commit_runtime_restore(plan).unwrap();
    assert!(scope
        .admit_stamp(&old.stamp, ReadinessAction::Signal)
        .is_err());
    assert!(target.readiness_signal_snapshot(&symbol()).is_err());
    publish(2);
    assert!(target.readiness_signal_snapshot(&symbol()).is_err());
    target
        .ingest_trade(trade(2), DataQualityFlags::NONE)
        .unwrap();
    assert!(target.readiness_signal_snapshot(&symbol()).is_ok());
}

#[test]
fn restoration_quotas_and_quality_rejections_preserve_live_owners() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    for limits in [
        RuntimeCheckpointLimits::new(256, 1024, 1_048_576, 268_435_456, 100).unwrap(),
        RuntimeCheckpointLimits::new(16_777_216, 1024, 100, 268_435_456, 100).unwrap(),
        RuntimeCheckpointLimits::new(16_777_216, 1024, 1_048_576, 1024, 100).unwrap(),
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut target = Engine::new(
            EngineConfig::default(),
            CountingAdapter(Arc::clone(&calls)),
            DeltaMomentumSignal::new(100),
        )
        .with_clock(ManualRuntimeClock::new(10_000));
        target
            .configure_runtime_checkpoints([7; 32], limits)
            .unwrap();
        target.start().unwrap();
        target.begin_recovery().unwrap();
        let old = target.state_hash_hex();
        let count = calls.load(Ordering::Relaxed);
        assert_eq!(
            target
                .prepare_runtime_restore(&saved, &[], MarketDataWalSequence(3))
                .unwrap_err(),
            RuntimeRestoreError::Capacity
        );
        assert_eq!(target.state_hash_hex(), old);
        assert_eq!(calls.load(Ordering::Relaxed), count);
    }
    let (mut target, calls) = engine(DeltaMomentumSignal::new(100));
    target.begin_recovery().unwrap();
    let old = target.state_hash_hex();
    let count = calls.load(Ordering::Relaxed);
    let event = trade(2);
    let mut payload = Vec::new();
    NormalizedMarketDataRecordInput::trade_with_quality(
        event.clone(),
        DataQualityFlags::SEQUENCE_GAP.bits(),
    )
    .encode_into(&mut payload)
    .unwrap();
    let bad = MarketDataWalRecord::new(
        MarketDataWalSequence(4),
        MarketDataWalRecordKind::TradePrint,
        2,
        2,
        event.ts_exchange_ns,
        event.ts_recv_ns,
        payload,
    );
    assert_eq!(
        target
            .prepare_runtime_restore(&saved, &[bad], MarketDataWalSequence(4))
            .unwrap_err(),
        RuntimeRestoreError::Replay
    );
    let seal = MarketDataWalRecord::new(
        MarketDataWalSequence(4),
        MarketDataWalRecordKind::SegmentSeal,
        0,
        0,
        0,
        0,
        vec![],
    );
    let plan = target
        .prepare_runtime_restore(
            &saved,
            std::slice::from_ref(&seal),
            MarketDataWalSequence(4),
        )
        .unwrap();
    assert_eq!(plan.replayed_events(), 0);
    assert_eq!(plan.validated_wal_records(), 1);
    let mut invalid = seal;
    invalid.provider_sequence = 1;
    assert_eq!(
        target
            .prepare_runtime_restore(&saved, &[invalid], MarketDataWalSequence(4))
            .unwrap_err(),
        RuntimeRestoreError::Replay
    );
    assert_eq!(target.state_hash_hex(), old);
    assert_eq!(calls.load(Ordering::Relaxed), count);
}

#[test]
fn replay_byte_limit_includes_complete_frame_overhead() {
    let (mut source, _) = engine(DeltaMomentumSignal::new(100));
    seed(&mut source);
    let saved = source
        .capture_runtime_state(MarketDataWalSequence(3))
        .unwrap();
    source
        .ingest_trade(trade(2), DataQualityFlags::NONE)
        .unwrap();
    let continued = source
        .capture_runtime_state(MarketDataWalSequence(4))
        .unwrap();
    assert!(continued.as_bytes().len() > saved.as_bytes().len());
    for (bytes, succeeds) in [
        (continued.as_bytes().len() - 1, false),
        (continued.as_bytes().len(), true),
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut target = Engine::new(
            EngineConfig::default(),
            CountingAdapter(Arc::clone(&calls)),
            DeltaMomentumSignal::new(100),
        )
        .with_clock(ManualRuntimeClock::new(10_000));
        target
            .configure_runtime_checkpoints(
                [7; 32],
                RuntimeCheckpointLimits::new(bytes, 1024, 1_048_576, 268_435_456, 100).unwrap(),
            )
            .unwrap();
        target.start().unwrap();
        target.begin_recovery().unwrap();
        let before = target.state_hash_hex();
        let count = calls.load(Ordering::Relaxed);
        let plan =
            target.prepare_runtime_restore(&saved, &[wal_trade(4, 2)], MarketDataWalSequence(4));
        assert_eq!(calls.load(Ordering::Relaxed), count);
        assert_eq!(target.state_hash_hex(), before);
        if succeeds {
            target.commit_runtime_restore(plan.unwrap()).unwrap();
            assert_eq!(
                target
                    .capture_runtime_state(MarketDataWalSequence(4))
                    .unwrap()
                    .as_bytes(),
                continued.as_bytes()
            );
        } else {
            assert_eq!(plan.unwrap_err(), RuntimeRestoreError::Capacity);
        }
    }
}
