//! Checkpoint continuation with recorded time and deterministic map policy.
//!
//! Test cases include `recorded_book_time_checkpoint_and_future_patterns_match`,
//! `arithmetic_rejections_preserve_all_checkpointed_state`,
//! `canonical_reductions_survive_distinct_hash_seeds`,
//! `saturated_trade_maps_have_identical_post_checkpoint_eviction`, among related boundary cases.
//! The file is grouped under `crates/of_core/tests/persistence` beside `accumulator_state`,
//! `owner_state`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use of_core::*;

fn book() -> BookSnapshot {
    BookSnapshot {
        symbol: SymbolId {
            venue: "TEST".into(),
            symbol: "ABC".into(),
        },
        bids: vec![BookLevel {
            level: 0,
            price: 100,
            size: 20,
        }],
        asks: vec![BookLevel {
            level: 0,
            price: 101,
            size: 30,
        }],
        last_sequence: 1,
        ts_exchange_ns: 1,
        ts_recv_ns: 2,
    }
}
fn restore(detector: &PatternDetector) -> PatternDetector {
    let mut other = PatternDetector::new();
    other.restore(&detector.checkpoint().unwrap()).unwrap();
    other
}
fn assert_snapshot_eq(a: PatternSnapshot, b: PatternSnapshot) {
    assert_eq!(a.volume_entropy.to_bits(), b.volume_entropy.to_bits());
    assert_eq!(a.volume_skew.to_bits(), b.volume_skew.to_bits());
    // A single price bin legitimately retains the legacy NaN entropy result.
    let a = PatternSnapshot {
        volume_entropy: 0.0,
        volume_skew: 0.0,
        ..a
    };
    let b = PatternSnapshot {
        volume_entropy: 0.0,
        volume_skew: 0.0,
        ..b
    };
    assert_eq!(a, b);
}
#[test]
fn recorded_book_time_checkpoint_and_future_patterns_match() {
    let mut live = PatternDetector::new();
    live.try_on_trade_replay(100, 10, 1_000, 2_000).unwrap();
    live.try_on_trade_replay(101, 30, 1_100, 2_100).unwrap();
    live.try_on_book_update_at(Side::Bid, 100, 60_000, 2_000)
        .unwrap();
    let mut replay = restore(&live);
    for (side, price, size, ts) in [
        (Side::Bid, 100, 60_000, 200_002_000),
        (Side::Ask, 101, 60_000, 300_002_000),
        (Side::Bid, 100, 0, 400_002_000),
        (Side::Ask, 101, 0, 10_300_002_000),
    ] {
        live.try_on_book_update_at(side, price, size, ts).unwrap();
        replay.try_on_book_update_at(side, price, size, ts).unwrap();
        assert_eq!(live.checkpoint().unwrap(), replay.checkpoint().unwrap());
        assert_snapshot_eq(
            live.snapshot_at(&book(), ts),
            replay.snapshot_at(&book(), ts),
        );
    }
    assert_eq!(live.snapshot_at(&book(), 1_800).delta_clock_ns, 800);
    assert_eq!(live.snapshot_at(&book(), 900).delta_clock_ns, 0);
    let before = live.checkpoint().unwrap();
    let snapshot = live.snapshot_at(&book(), 20_000_000_000);
    assert!(!snapshot.flip_detected); // Both large observations expired.
    assert_eq!(live.checkpoint().unwrap(), before); // Queries do not prune/mutate.
}
#[test]
fn arithmetic_rejections_preserve_all_checkpointed_state() {
    let mut detector = PatternDetector::new();
    let saved = detector.checkpoint().unwrap();
    for (size, delta, expected) in [
        (-1, 0, PatternReplayError::NegativeVolume),
        (1, i64::MIN, PatternReplayError::ArithmeticOverflow),
    ] {
        assert_eq!(
            detector.try_on_trade_replay(100, size, 1, delta),
            Err(expected)
        );
        assert_eq!(detector.checkpoint().unwrap(), saved);
    }
    detector.try_on_trade_replay(100, i64::MAX, 1, 0).unwrap();
    let saved = detector.checkpoint().unwrap();
    assert_eq!(
        detector.try_on_trade_replay(100, 1, 2, 0),
        Err(PatternReplayError::ArithmeticOverflow)
    );
    assert_eq!(detector.checkpoint().unwrap(), saved);
}
#[test]
fn canonical_reductions_survive_distinct_hash_seeds() {
    let mut live = PatternDetector::new();
    for (price, volume) in [(99, 1), (100, 10_000), (101, 3), (102, 50), (103, 7)] {
        live.try_on_trade_replay(price, volume, 1_000, 2_000)
            .unwrap();
    }
    for _ in 0..4 {
        let restored = restore(&live);
        assert_snapshot_eq(
            live.snapshot_at(&book(), 2_000),
            restored.snapshot_at(&book(), 2_000),
        );
    }
}
#[test]
fn saturated_trade_maps_have_identical_post_checkpoint_eviction() {
    let mut live = PatternDetector::new();
    // Native public capacity: cross it both before and after reconstruction.
    for price in 0..8_193 {
        live.try_on_trade_replay(price, 1, 1, 0).unwrap();
    }
    let mut restored = restore(&live);
    for price in [-1, 8_194, 100, 8_195] {
        live.try_on_trade_replay(price, 3, 2, 0).unwrap();
        restored.try_on_trade_replay(price, 3, 2, 0).unwrap();
    }
    assert_eq!(live.checkpoint().unwrap(), restored.checkpoint().unwrap());
    assert_snapshot_eq(
        live.snapshot_at(&book(), 3),
        restored.snapshot_at(&book(), 3),
    );
}
#[test]
fn saturated_book_maps_have_identical_post_checkpoint_eviction() {
    let mut live = PatternDetector::new();
    for price in 0..8_193 {
        live.try_on_book_update_at(Side::Bid, price, 10, 1).unwrap();
        live.try_on_book_update_at(Side::Ask, price, 20, 1).unwrap();
    }
    let mut restored = restore(&live);
    for side in [Side::Bid, Side::Ask] {
        for price in [-1, 8_194, 100] {
            live.try_on_book_update_at(side, price, 20, 2).unwrap();
            restored.try_on_book_update_at(side, price, 20, 2).unwrap();
        }
        live.try_on_book_update_at(side, 100, 0, 3).unwrap();
        restored.try_on_book_update_at(side, 100, 0, 3).unwrap();
    }
    assert_eq!(live.checkpoint().unwrap(), restored.checkpoint().unwrap());
    assert_snapshot_eq(
        live.snapshot_at(&book(), 4),
        restored.snapshot_at(&book(), 4),
    );
}
