#![cfg(feature = "binance")]
//! Snapshot/replay publication is one transaction, including late validation errors.
//!
//! The cases stage a REST-style depth snapshot with buffered websocket deltas, then verify that
//! valid replay publishes together and late malformed updates leave the prior book visible. They
//! exercise the Binance depth reconciler without contacting production endpoints.

use of_adapters::{
    binance::{BinanceAdapter, BinanceDepthError, BinanceDepthReplayMessage},
    AdapterConfig, MarketDataAdapter, ProviderKind, RawEvent, SubscribeReq,
};
use of_core::SymbolId;

const SNAPSHOT: &str = r#"{"lastUpdateId":10,"bids":[["99","1"]],"asks":[["101","1"]]}"#;
const FIRST: &str =
    r#"{"e":"depthUpdate","s":"BTCUSDT","E":1,"U":11,"u":11,"b":[["99","2"]],"a":[]}"#;
const SECOND: &str =
    r#"{"e":"depthUpdate","s":"BTCUSDT","E":2,"U":12,"u":12,"b":[["100","3"]],"a":[]}"#;
fn symbol() -> SymbolId {
    SymbolId {
        venue: "BINANCE".into(),
        symbol: "BTCUSDT".into(),
    }
}
fn adapter(events: usize) -> BinanceAdapter {
    let mut adapter = BinanceAdapter::from_config(&AdapterConfig {
        provider: ProviderKind::Binance,
        endpoint: Some("mock://binance".into()),
        credentials: None,
        app_name: None,
    })
    .unwrap();
    adapter
        .configure_depth_reconciliation(16, 4096, events)
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 2,
        })
        .unwrap();
    adapter
}
fn message(payload: &str, timestamp: u64) -> BinanceDepthReplayMessage<'_> {
    BinanceDepthReplayMessage::new(payload, timestamp)
}

#[test]
fn complete_replay_publishes_only_the_final_projection_and_original_times() {
    let mut adapter = adapter(3);
    assert!(adapter
        .install_depth_snapshot_with_replay(
            &symbol(),
            SNAPSHOT,
            100,
            &[message(FIRST, 200), message(SECOND, 300)]
        )
        .unwrap());
    let book = adapter.reconciled_depth_snapshot(&symbol()).unwrap();
    assert_eq!(book.last_sequence, 12);
    assert_eq!(book.bids[0].price, 100_000_000);
    assert_eq!(book.ts_recv_ns, 300);
    assert_eq!(book.ts_exchange_ns, 2_000_000);
    assert!(adapter.depth_reconciliation_ready(&symbol()));
    let mut events = Vec::new();
    assert_eq!(adapter.poll(&mut events).unwrap(), 3);
    assert!(events.iter().all(|event| matches!(event, RawEvent::Book(book) if book.sequence == 12 && book.ts_recv_ns == 300)));
}

#[test]
fn absent_or_covered_bridge_does_not_publish_an_intermediate_snapshot() {
    let mut adapter = adapter(3);
    let covered = FIRST.replace("\"U\":11,\"u\":11", "\"U\":9,\"u\":10");
    for messages in [vec![], vec![message(&covered, 200)]] {
        assert!(!adapter
            .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &messages)
            .unwrap());
        assert!(adapter.reconciled_depth_snapshot(&symbol()).is_none());
        assert!(!adapter.depth_reconciliation_ready(&symbol()));
        assert_eq!(adapter.poll(&mut Vec::new()).unwrap(), 0);
    }
    assert!(adapter
        .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &[message(FIRST, 200)])
        .unwrap());
}

#[test]
fn late_gap_foreign_symbol_malformed_and_covered_invalid_levels_preserve_the_old_book_and_queue() {
    for (last, expected) in [
        (
            SECOND.replace("\"U\":12,\"u\":12", "\"U\":14,\"u\":14"),
            BinanceDepthError::SequenceGap,
        ),
        (
            SECOND.replace("BTCUSDT", "ETHUSDT"),
            BinanceDepthError::InvalidSubscription,
        ),
        ("{bad".to_owned(), BinanceDepthError::InvalidPayload),
        (
            SECOND.replace("\"E\":2", "\"E\":18446744073709551615"),
            BinanceDepthError::TimestampOverflow,
        ),
        (
            SECOND
                .replace("\"100\"", "\"102\"")
                .replace("\"U\":12,\"u\":12", "\"U\":13,\"u\":13"),
            BinanceDepthError::CrossedBook,
        ),
        (
            FIRST.replace("\"99\",\"2\"", "\"99\",\"-2\""),
            BinanceDepthError::InvalidLevel,
        ),
    ] {
        let mut adapter = adapter(16);
        adapter
            .install_depth_snapshot(&symbol(), SNAPSHOT, 10)
            .unwrap();
        adapter.reconcile_depth_message(FIRST, 20).unwrap();
        let before = adapter.reconciled_depth_snapshot(&symbol()).unwrap();
        assert_eq!(
            adapter
                .install_depth_snapshot_with_replay(
                    &symbol(),
                    &SNAPSHOT.replace(":10", ":11"),
                    100,
                    &[message(SECOND, 200), message(&last, 300)]
                )
                .unwrap_err(),
            expected
        );
        assert_eq!(
            adapter.reconciled_depth_snapshot(&symbol()).unwrap(),
            before
        );
        assert!(adapter.depth_reconciliation_ready(&symbol()));
        let mut queued = Vec::new();
        assert_eq!(adapter.poll(&mut queued).unwrap(), 3);
    }
}

#[test]
fn stale_snapshot_and_exhausted_replay_count_preserve_the_accepted_anchor() {
    let mut adapter = adapter(16);
    adapter
        .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &[message(FIRST, 200)])
        .unwrap();
    let before = adapter.reconciled_depth_snapshot(&symbol()).unwrap();
    assert_eq!(
        adapter
            .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &[message(SECOND, 300)])
            .unwrap_err(),
        BinanceDepthError::StaleSnapshot
    );
    assert_eq!(
        adapter
            .install_depth_snapshot_with_replay(
                &symbol(),
                SNAPSHOT,
                100,
                &vec![message(SECOND, 300); 8193]
            )
            .unwrap_err(),
        BinanceDepthError::ReplayCapacity
    );
    let oversized_total = "x".repeat(8192);
    assert_eq!(
        adapter
            .install_depth_snapshot_with_replay(
                &symbol(),
                SNAPSHOT,
                100,
                &vec![message(&oversized_total, 300); 8192]
            )
            .unwrap_err(),
        BinanceDepthError::ReplayCapacity
    );
    assert_eq!(
        adapter.reconciled_depth_snapshot(&symbol()).unwrap(),
        before
    );
}

#[test]
fn final_output_budget_failure_is_retryable_without_queued_prefixes() {
    let mut adapter = adapter(2);
    let messages = [message(FIRST, 200), message(SECOND, 300)];
    assert_eq!(
        adapter
            .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &messages)
            .unwrap_err(),
        BinanceDepthError::EventCapacity
    );
    assert!(adapter.reconciled_depth_snapshot(&symbol()).is_none());
    assert_eq!(adapter.poll(&mut Vec::new()).unwrap(), 0);
    // A corrected subscription reduces the final projection without discarding input.
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(),
            depth_levels: 1,
        })
        .unwrap();
    assert!(adapter
        .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &messages)
        .unwrap());
    assert_eq!(adapter.poll(&mut Vec::new()).unwrap(), 2);
}

#[test]
fn combined_messages_and_redaction_use_the_same_checked_replay_path() {
    let first = format!(r#"{{"stream":"secret","data":{FIRST}}}"#);
    let mut adapter = adapter(16);
    let input = message(&first, 200);
    assert!(!format!("{input:?}").contains("secret"));
    assert!(adapter
        .install_depth_snapshot_with_replay(&symbol(), SNAPSHOT, 100, &[input])
        .unwrap());
    assert!(adapter.depth_reconciliation_ready(&symbol()));
}
