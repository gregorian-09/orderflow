//! Read-only bounded snapshots reject corrupt and untrusted WAL prefixes.
//!
//! Test cases include `complete_chain_limits_and_retained_segment_anchors`,
//! `all_bytes_and_incomplete_frames_are_verified_before_returning_records`,
//! `empty_selection_still_checks_integrity_and_missing_paths_are_not_created`,
//! `checkpoint_payload_lengths_are_bounded_before_allocation_and_checksum_copying`, among related
//! boundary cases. The file is grouped under `crates/of_persist/tests/recovery`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_persist::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "of-bounded-read-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn fixture(path: &PathBuf) -> Vec<u8> {
    let mut wal = MarketDataWal::open(MarketDataWalConfig::new(path)).unwrap();
    for seq in 1..=3 {
        wal.append_record(
            MarketDataWalRecordKind::TradePrint,
            seq,
            seq,
            seq * 10,
            seq * 10 + 1,
            &[seq as u8; 5],
        )
        .unwrap();
    }
    drop(wal);
    fs::read(path).unwrap()
}
fn limits(bytes: usize, records: usize, payload: usize) -> MarketDataWalReadLimits {
    MarketDataWalReadLimits::new(bytes, records, payload).unwrap()
}
#[test]
fn complete_chain_limits_and_retained_segment_anchors() {
    let temp = Temp::new();
    let path = temp.0.join("events.wal");
    let raw = fixture(&path);
    let read = read_market_data_wal_bounded(
        &path,
        MarketDataWalReadAnchor::default(),
        MarketDataWalReplayFilter::new(),
        limits(raw.len(), 3, 15),
    )
    .unwrap();
    assert_eq!(read.records().len(), 3);
    assert_eq!(read.scanned_bytes(), raw.len());
    assert_eq!(read.scanned_records(), 3);
    assert_eq!(read.next_anchor().next_sequence(), MarketDataWalSequence(4));
    for l in [
        limits(raw.len() - 1, 3, 15),
        limits(raw.len(), 2, 15),
        limits(raw.len(), 3, 14),
    ] {
        assert!(read_market_data_wal_bounded(
            &path,
            MarketDataWalReadAnchor::default(),
            MarketDataWalReplayFilter::new(),
            l
        )
        .is_err());
    }
    let first = temp.0.join("first.wal");
    let second = temp.0.join("second.wal");
    fs::write(&first, &raw[..138]).unwrap();
    fs::write(&second, &raw[138..]).unwrap();
    let first = read_market_data_wal_bounded(
        first,
        MarketDataWalReadAnchor::default(),
        MarketDataWalReplayFilter::new(),
        limits(raw.len(), 3, 15),
    )
    .unwrap();
    let second_read = read_market_data_wal_bounded(
        &second,
        first.next_anchor(),
        MarketDataWalReplayFilter::new(),
        limits(raw.len(), 3, 15),
    )
    .unwrap();
    assert_eq!(second_read.records()[0].sequence, MarketDataWalSequence(3));
    assert_eq!(second_read.next_anchor(), read.next_anchor());
    assert!(read_market_data_wal_bounded(
        &second,
        MarketDataWalReadAnchor::default(),
        MarketDataWalReplayFilter::new(),
        limits(raw.len(), 3, 15)
    )
    .is_err());
    assert!(MarketDataWalReadAnchor::new(MarketDataWalSequence(0), 0).is_err());
    assert_eq!(fs::read(&path).unwrap(), raw);
}
#[test]
fn all_bytes_and_incomplete_frames_are_verified_before_returning_records() {
    let temp = Temp::new();
    let path = temp.0.join("events.wal");
    let raw = fixture(&path);
    let filter = MarketDataWalReplayFilter::new().with_sequence_range(
        Some(MarketDataWalSequence(1)),
        Some(MarketDataWalSequence(1)),
    );
    for index in 0..raw.len() {
        let mut bad = raw.clone();
        bad[index] ^= 1;
        fs::write(&path, bad).unwrap();
        assert!(
            read_market_data_wal_bounded(
                &path,
                MarketDataWalReadAnchor::default(),
                filter,
                limits(raw.len(), 3, 15)
            )
            .is_err(),
            "accepted mutation at {index}"
        );
    }
    for end in 1..raw.len() {
        if end % 69 == 0 {
            continue;
        }
        fs::write(&path, &raw[..end]).unwrap();
        assert!(
            read_market_data_wal_bounded(
                &path,
                MarketDataWalReadAnchor::default(),
                filter,
                limits(raw.len(), 3, 15)
            )
            .is_err(),
            "accepted truncated frame ending at {end}"
        );
    }
    let mut huge = raw[..69].to_vec();
    huge[48..52].copy_from_slice(&u32::MAX.to_le_bytes());
    fs::write(&path, huge).unwrap();
    assert!(read_market_data_wal_bounded(
        &path,
        MarketDataWalReadAnchor::default(),
        filter,
        limits(raw.len(), 3, 15)
    )
    .is_err());
}
#[test]
fn empty_selection_still_checks_integrity_and_missing_paths_are_not_created() {
    let temp = Temp::new();
    let path = temp.0.join("events.wal");
    let raw = fixture(&path);
    let filter =
        MarketDataWalReplayFilter::new().with_sequence_range(Some(MarketDataWalSequence(10)), None);
    let read = read_market_data_wal_bounded(
        &path,
        MarketDataWalReadAnchor::default(),
        filter,
        limits(raw.len(), 0, 0),
    )
    .unwrap();
    assert!(read.records().is_empty());
    assert_eq!(read.scanned_records(), 3);
    let mut bad = raw.clone();
    bad[raw.len() - 1] ^= 1;
    fs::write(&path, bad).unwrap();
    assert!(read_market_data_wal_bounded(
        &path,
        MarketDataWalReadAnchor::default(),
        filter,
        limits(raw.len(), 0, 0)
    )
    .is_err());
    let missing = temp.0.join("missing.wal");
    assert!(read_market_data_wal_bounded(
        &missing,
        MarketDataWalReadAnchor::default(),
        filter,
        limits(raw.len(), 0, 0)
    )
    .is_err());
    assert!(!missing.exists());
}

#[test]
fn checkpoint_payload_lengths_are_bounded_before_allocation_and_checksum_copying() {
    let temp = Temp::new();
    let store =
        FileMarketDataCheckpointStore::open(MarketDataCheckpointConfig::new(&temp.0)).unwrap();
    let checkpoint = MarketDataCheckpoint::new(
        MarketDataCheckpointKind::RuntimeState,
        "TEST",
        "ABC",
        MarketDataWalSequence(3),
        b"native-state".to_vec(),
    );
    let manifest = store.save_checkpoint(&checkpoint).unwrap();
    let raw = fs::read(&manifest.path).unwrap();
    assert_eq!(
        store
            .load_checkpoint_bounded("TEST", "ABC", manifest.id, checkpoint.payload.len())
            .unwrap()
            .payload,
        checkpoint.payload
    );
    assert!(store
        .load_checkpoint_bounded("TEST", "ABC", manifest.id, checkpoint.payload.len() - 1)
        .is_err());
    for end in 0..raw.len() {
        fs::write(&manifest.path, &raw[..end]).unwrap();
        assert!(store
            .load_checkpoint_bounded("TEST", "ABC", manifest.id, 1024)
            .is_err());
    }
    let mut huge = raw.clone();
    huge[52..60].copy_from_slice(&u64::MAX.to_le_bytes());
    fs::write(&manifest.path, huge).unwrap();
    assert!(store
        .load_checkpoint_bounded("TEST", "ABC", manifest.id, 1024)
        .is_err());
    assert!(store.load_checkpoint("TEST", "ABC", manifest.id).is_err());
    let mut trailing = raw.clone();
    trailing.push(0);
    fs::write(&manifest.path, trailing).unwrap();
    assert!(store
        .load_checkpoint_bounded("TEST", "ABC", manifest.id, 1024)
        .is_err());
    let mut corrupt = raw.clone();
    corrupt[64] ^= 1;
    fs::write(&manifest.path, corrupt).unwrap();
    assert!(store
        .load_checkpoint_bounded("TEST", "ABC", manifest.id, 1024)
        .is_err());
    fs::write(&manifest.path, &raw).unwrap();
    assert_eq!(
        store
            .load_checkpoint("TEST", "ABC", manifest.id)
            .unwrap()
            .payload,
        checkpoint.payload
    );
}
#[test]
fn normalized_component_bounds_apply_before_identifier_copies() {
    let event = of_core::TradePrint {
        symbol: of_core::SymbolId {
            venue: "TEST".into(),
            symbol: "ABCDE".into(),
        },
        price: 100,
        size: 1,
        aggressor_side: of_core::Side::Ask,
        sequence: 1,
        ts_exchange_ns: 2,
        ts_recv_ns: 3,
    };
    let mut payload = Vec::new();
    NormalizedMarketDataRecordInput::trade(event)
        .encode_into(&mut payload)
        .unwrap();
    let record = MarketDataWalRecord::new(
        MarketDataWalSequence(1),
        MarketDataWalRecordKind::TradePrint,
        1,
        1,
        2,
        3,
        payload,
    );
    assert!(decode_normalized_market_data_record_bounded(&record, 5).is_ok());
    assert_eq!(
        decode_normalized_market_data_record_bounded(&record, 4).unwrap_err(),
        NormalizedMarketDataCodecError::SymbolTooLong
    );
    assert_eq!(
        decode_normalized_market_data_record_bounded(&record, 3).unwrap_err(),
        NormalizedMarketDataCodecError::VenueTooLong
    );
    assert!(decode_normalized_market_data_record(&record).is_ok());
}
