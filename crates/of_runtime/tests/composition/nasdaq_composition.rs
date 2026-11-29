//! End-to-end composition test for the owned Nasdaq ITCH runtime path.
//!
//! The test connects decoded Nasdaq messages through the adapter bridge into runtime books,
//! analytics, and signal evaluation, asserting that the composed path produces canonical results.
//! It uses deterministic fixtures rather than a live Nasdaq feed or vendor certification
//! environment.
//!
//! Test cases include `owned_nasdaq_bridge_reaches_runtime_books_analytics_and_signals`. The file
//! is grouped under `crates/of_runtime/tests/composition` beside `sdk_composition`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

#![cfg(feature = "nasdaq-itch")]
#[allow(dead_code, unexpected_cfgs)] // Shared adapter fixture has adapter-only TLS gates; this composition uses plain TCP.
#[path = "../../../of_adapters/tests/support/nasdaq_bridge.rs"]
mod wire;
use of_adapters::*;
use of_core::{DataQualityFlags, Side};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;
use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};
fn classify(e: &ItchTradeEvidence<'_>) -> Option<ItchAggressorClassification> {
    Some(ItchAggressorClassification::new(
        if e.match_number == 77 {
            Side::Ask
        } else {
            Side::Bid
        },
        NonZeroU32::new(1).unwrap(),
    ))
}
#[test]
fn owned_nasdaq_bridge_reaches_runtime_books_analytics_and_signals() {
    let (source, mut adapter) = wire::Source::adapter(
        vec![wire::Reply::Snapshot(
            10,
            vec![wire::add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
        )],
        wire::normalization(64, 4, 0),
        classify,
    );
    adapter.connect().unwrap();
    let live = adapter.live_address().unwrap();
    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::default(),
    );
    engine.start().unwrap();
    engine.subscribe(wire::symbol(b"AAPL    "), 2).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while engine
        .book_snapshot(&wire::symbol(b"AAPL    "))
        .is_none_or(|book| book.bids.is_empty())
    {
        engine.poll_once(DataQualityFlags::NONE).unwrap();
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    let execution = wire::execute(1, 1, 25, 77, 20);
    let trade = wire::trade(1, b'B', 5, 101_000, 78, 21);
    let mut bytes = vec![0; 1024];
    let count =
        moldupd64::encode_moldupd64_packet(wire::SESSION, 11, &[&execution, &trade], &mut bytes)
            .unwrap();
    source.live.send_to(&bytes[..count], live).unwrap();
    loop {
        engine.poll_once(DataQualityFlags::NONE).unwrap();
        if engine
            .analytics_snapshot(&wire::symbol(b"AAPL    "))
            .is_some_and(|s| s.buy_volume == 25 && s.sell_volume == 5)
        {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    let book = engine.book_snapshot(&wire::symbol(b"AAPL    ")).unwrap();
    assert_eq!(book.bids[0].price, 100_000);
    assert_eq!(book.bids[0].size, 75);
    let analytics = engine
        .analytics_snapshot(&wire::symbol(b"AAPL    "))
        .unwrap();
    assert_eq!(analytics.delta, 20);
    assert_eq!(analytics.last_price, 101_000);
    assert!(engine.signal_snapshot(&wire::symbol(b"AAPL    ")).is_some());
}
