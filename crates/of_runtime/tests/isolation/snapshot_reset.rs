//! Book-only recovery deliberately resets analytics while preserving scope fences.
//!
//! Test cases include `snapshot_reset_discards_history_replays_tail_and_requires_fresh_admission`,
//! `reset_requires_both_observed_boundaries_and_empty_image_keeps_sequence`,
//! `malformed_images_and_replay_preserve_paused_domain`,
//! `rejected_late_input_and_parent_closure_invalidate_reset_plans`, among related boundary cases.
//! The file is grouped under `crates/of_runtime/tests/isolation` beside `runtime_isolation`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use of_core::{BookLevel, BookSnapshot};

fn image(sequence: u64) -> BookSnapshot {
    BookSnapshot {
        symbol: symbol(0),
        bids: vec![BookLevel {
            level: 0,
            price: 99,
            size: 3,
        }],
        asks: vec![BookLevel {
            level: 0,
            price: 101,
            size: 2,
        }],
        last_sequence: sequence,
        ts_exchange_ns: 0,
        ts_recv_ns: 100,
    }
}
fn boundary(trades: u64) -> IsolationSnapshotResetBoundary {
    IsolationSnapshotResetBoundary::new(MarketDataWalSequence(10), trades).unwrap()
}

#[test]
fn snapshot_reset_discards_history_replays_tail_and_requires_fresh_admission() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    let peer_stamp = f.runtime.signal_snapshot(&f.scopes[1]).unwrap().stamp;
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let records = [normalized_wal(11, trade(0, 2, 102))];
    let plan = f
        .runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &image(5),
            boundary(1),
            &records,
            MarketDataWalSequence(11),
        )
        .unwrap();
    // Preparation and dropping candidates do not replace old analytics.
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        1
    );
    let report = f.runtime.commit_scope_snapshot_reset(plan).unwrap();
    assert_eq!(report.discarded_analytics_trades, 1);
    assert_eq!(report.snapshot_sequence, 5);
    assert_eq!(report.snapshot_levels, 2);
    assert_eq!(report.trade_history_reset_through, 1);
    assert_eq!(report.native.replayed_events, 1);
    assert_eq!(
        f.runtime.book_snapshot(&f.scopes[0]).unwrap().unwrap(),
        image(5)
    );
    let analytics = f.runtime.analytics_snapshot(&f.scopes[0]).unwrap().unwrap();
    assert_eq!(analytics.buy_volume, 1);
    assert_eq!(analytics.last_price, 102);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    publish(&f.authority, &f.gates[0], 2);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
    offer(&mut f, 0, 3);
    assert_eq!(f.runtime.drain(1).unwrap().applied, 1);
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_ok());
    assert!(f.gates[1]
        .admit_stamp(&peer_stamp, ReadinessAction::Order)
        .is_ok());
}

#[test]
fn reset_requires_both_observed_boundaries_and_empty_image_keeps_sequence() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    f.runtime
        .enqueue(&f.scopes[0], &book(0, 5, 0), DataQualityFlags::NONE)
        .unwrap();
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    for (sequence, trades) in [(4, 1), (5, 0)] {
        assert!(matches!(
            f.runtime.prepare_scope_snapshot_reset(
                &ticket,
                &image(sequence),
                boundary(trades),
                &[],
                MarketDataWalSequence(10),
            ),
            Err(IsolationError::UncoveredInput)
        ));
    }
    let mut empty = image(5);
    empty.bids.clear();
    empty.asks.clear();
    let plan = f
        .runtime
        .prepare_scope_snapshot_reset(&ticket, &empty, boundary(1), &[], MarketDataWalSequence(10))
        .unwrap();
    f.runtime.commit_scope_snapshot_reset(plan).unwrap();
    assert_eq!(
        f.runtime.book_snapshot(&f.scopes[0]).unwrap().unwrap(),
        empty
    );
    assert!(f
        .runtime
        .analytics_snapshot(&f.scopes[0])
        .unwrap()
        .is_none());
    assert!(f.runtime.signal_snapshot(&f.scopes[0]).is_err());
}

#[test]
fn malformed_images_and_replay_preserve_paused_domain() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let original = f.runtime.scope_snapshot(&f.scopes[0]).unwrap();
    for case in 0..7 {
        let mut bad = image(5);
        match case {
            0 => bad.symbol = symbol(1),
            1 => bad.bids[0].size = -1,
            2 => bad.asks[0].price = i64::MAX,
            3 => bad.ts_exchange_ns = u64::MAX,
            4 => {
                bad.asks.clear();
                bad.bids.push(bad.bids[0].clone());
            }
            5 => {
                bad.bids.push(BookLevel {
                    level: 1,
                    price: 98,
                    size: 1,
                });
            }
            _ => {
                bad.asks.clear();
                bad.bids[0].level = 1;
                bad.bids.push(BookLevel {
                    level: 0,
                    price: 98,
                    size: 1,
                });
            }
        }
        assert!(
            f.runtime
                .prepare_scope_snapshot_reset(
                    &ticket,
                    &bad,
                    boundary(1),
                    &[],
                    MarketDataWalSequence(10),
                )
                .is_err(),
            "accepted malformed image {case}"
        );
        assert_eq!(f.runtime.scope_snapshot(&f.scopes[0]).unwrap(), original);
    }
    assert!(f
        .runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &image(5),
            boundary(1),
            &[normalized_wal(12, trade(0, 2, 100))],
            MarketDataWalSequence(12),
        )
        .is_err());
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        1
    );
    assert!(IsolationSnapshotResetBoundary::new(MarketDataWalSequence(u64::MAX), 0).is_err());
}

#[test]
fn rejected_late_input_and_parent_closure_invalidate_reset_plans() {
    let mut f = fixture(limits(), ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    seed(&mut f);
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let plan = f
        .runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &image(5),
            boundary(1),
            &[],
            MarketDataWalSequence(10),
        )
        .unwrap();
    assert!(f
        .runtime
        .enqueue(&f.scopes[0], &trade(0, 2, 100), DataQualityFlags::NONE)
        .is_err());
    assert_eq!(
        f.runtime.commit_scope_snapshot_reset(plan).unwrap_err(),
        IsolationError::StaleRecovery
    );
    let plan = f
        .runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &image(5),
            boundary(2),
            &[],
            MarketDataWalSequence(10),
        )
        .unwrap();
    f.runtime.pause_partition(&f.partitions[0]).unwrap();
    assert_eq!(
        f.runtime.commit_scope_snapshot_reset(plan).unwrap_err(),
        IsolationError::StaleRecovery
    );
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        1
    );
}

#[test]
fn staging_and_dropping_reset_plans_invoke_no_live_clock() {
    use std::sync::atomic::AtomicUsize;
    struct CountingClock(Arc<AtomicUsize>);
    impl RuntimeClock for CountingClock {
        fn now_ns(&self) -> u64 {
            self.0.fetch_add(1, Ordering::SeqCst);
            10_000
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    let mut f = fixture(limits(), CountingClock(Arc::clone(&calls)), true);
    start(&mut f);
    seed(&mut f);
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let peer = f.runtime.signal_snapshot(&f.scopes[1]).unwrap().stamp;
    let count = calls.load(Ordering::SeqCst);
    let plan = f
        .runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &image(5),
            boundary(1),
            &[normalized_wal(11, trade(0, 2, 100))],
            MarketDataWalSequence(11),
        )
        .unwrap();
    drop(plan);
    assert_eq!(calls.load(Ordering::SeqCst), count);
    assert_eq!(
        f.runtime
            .analytics_snapshot(&f.scopes[0])
            .unwrap()
            .unwrap()
            .buy_volume,
        1
    );
    assert!(f.gates[1]
        .admit_stamp(&peer, ReadinessAction::Order)
        .is_ok());
}

#[cfg(feature = "tickbar")]
#[test]
fn reset_discards_pending_bars_and_post_snapshot_history_starts_fresh() {
    let limits = limits().with_tickbar(1_000_000_000).unwrap();
    let mut f = fixture(limits, ManualRuntimeClock::new(10_000), true);
    start(&mut f);
    offer(&mut f, 0, 1);
    offer(&mut f, 0, 2);
    assert_eq!(f.runtime.drain(10).unwrap().applied, 2);
    let ticket = f.runtime.pause_scope(&f.scopes[0]).unwrap();
    let plan = f
        .runtime
        .prepare_scope_snapshot_reset(
            &ticket,
            &image(5),
            boundary(2),
            &[],
            MarketDataWalSequence(10),
        )
        .unwrap();
    f.runtime.commit_scope_snapshot_reset(plan).unwrap();
    assert!(f.runtime.bar_series(&f.scopes[0]).unwrap().is_none());
    offer(&mut f, 0, 3);
    offer(&mut f, 0, 4);
    assert_eq!(f.runtime.drain(10).unwrap().applied, 2);
    assert!(!f
        .runtime
        .bar_series(&f.scopes[0])
        .unwrap()
        .unwrap()
        .is_empty());
}
