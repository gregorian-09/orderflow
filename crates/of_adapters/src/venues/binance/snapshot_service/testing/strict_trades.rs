//! Mandatory trade semantics and continuity for the runtime driver's explicit path.
//!
//! Test cases include `actual_trade_ids_are_per_symbol_and_duplicates_never_inflate_volume`,
//! `missing_trade_ids_start_scoped_book_recovery_without_extending_existing_deadlines`,
//! `mandatory_fields_and_exact_values_fail_only_the_resolved_symbol`,
//! `enabling_strict_ingress_invalidates_old_images_and_reset_failure_is_terminal`. The file is
//! grouped under `crates/of_adapters/src/venues/binance/snapshot_service/testing` beside
//! `readiness`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use super::*;

fn trade(name: &str, sequence: u64) -> String {
    format!(
        r#"{{ "e": "aggTrade", "s": "{name}", "p": "100", "q": "1", "a": {sequence}, "T": 1, "m": false }}"#
    )
}
fn ready() -> BinanceSnapshotAdapter {
    let mut adapter = service(16, 16_384);
    adapter.enable_strict_trade_ingress().unwrap();
    bootstrap(&mut adapter, "BTCUSDT");
    bootstrap(&mut adapter, "ETHUSDT");
    adapter
}

#[test]
fn actual_trade_ids_are_per_symbol_and_duplicates_never_inflate_volume() {
    let mut adapter = ready();
    for (name, sequence) in [
        ("BTCUSDT", 10),
        ("ETHUSDT", 500),
        ("BTCUSDT", 10),
        ("BTCUSDT", 11),
    ] {
        adapter.process_text(&trade(name, sequence), 300).unwrap();
    }
    let sequences: Vec<_> = adapter
        .inner
        .queue
        .iter()
        .map(|event| match event {
            RawEvent::Trade(t) => t.sequence,
            _ => panic!("unexpected book event"),
        })
        .collect();
    assert_eq!(sequences, [10, 500, 11]);
    assert!(adapter.depth_ready(&symbol("BTCUSDT")));
    assert!(adapter.depth_ready(&symbol("ETHUSDT")));
}

#[test]
fn missing_trade_ids_start_scoped_book_recovery_without_extending_existing_deadlines() {
    let mut adapter = ready();
    adapter.process_text(&trade("BTCUSDT", 10), 300).unwrap();
    let old = adapter
        .snapshot_status(&symbol("BTCUSDT"))
        .unwrap()
        .generation();
    adapter.process_text(&trade("BTCUSDT", 12), 400).unwrap();
    let generation = adapter
        .snapshot_status(&symbol("BTCUSDT"))
        .unwrap()
        .generation();
    assert!(generation > old);
    assert!(!adapter.depth_ready(&symbol("BTCUSDT")));
    assert!(adapter.depth_ready(&symbol("ETHUSDT")));
    let deadline = adapter.slots[0].deadline;
    adapter.process_text(&trade("BTCUSDT", 20), 500).unwrap();
    assert_eq!(adapter.slots[0].deadline, deadline);
    assert_eq!(adapter.slots[0].id, generation);
    adapter.process_text(&delta("BTCUSDT", 13, 3), 600).unwrap();
    adapter.accept_snapshot(0, &snapshot(13), 700);
    adapter.process_text(&delta("BTCUSDT", 14, 4), 800).unwrap();
    adapter.advance().unwrap();
    assert!(adapter.depth_ready(&symbol("BTCUSDT")));
    adapter.process_text(&trade("BTCUSDT", 21), 900).unwrap();
    assert_eq!(adapter.slots[0].id, generation);
    // A same-ID conflict cannot be treated as a harmless retransmission.
    adapter
        .process_text(&trade("BTCUSDT", 21).replace("\"100\"", "\"101\""), 1000)
        .unwrap();
    assert_eq!(adapter.slots[0].state, BinanceSnapshotState::Failed);
    assert!(adapter.depth_ready(&symbol("ETHUSDT")));
}

#[test]
fn mandatory_fields_and_exact_values_fail_only_the_resolved_symbol() {
    let good: serde_json::Value = serde_json::from_str(&trade("BTCUSDT", 10)).unwrap();
    let mut malformed = Vec::new();
    for field in ["a", "T", "m", "p", "q"] {
        let mut bad = good.clone();
        bad.as_object_mut().unwrap().remove(field);
        malformed.push(bad);
    }
    for (field, value) in [
        ("a", serde_json::json!(0)),
        ("T", serde_json::json!(u64::MAX)),
        ("p", serde_json::json!("0")),
        ("q", serde_json::json!("0")),
        ("q", serde_json::json!("-1")),
        ("q", serde_json::json!("1.0001")),
    ] {
        let mut bad = good.clone();
        bad[field] = value;
        malformed.push(bad);
    }
    for bad in malformed {
        let mut adapter = ready();
        let before = adapter.depth_snapshot(&symbol("BTCUSDT")).unwrap();
        adapter.process_text(&bad.to_string(), 300).unwrap();
        assert_eq!(
            adapter.slots[0].state,
            BinanceSnapshotState::Failed,
            "accepted {bad}"
        );
        assert_eq!(adapter.depth_snapshot(&symbol("BTCUSDT")).unwrap(), before);
        assert!(adapter.inner.queue.is_empty());
        assert!(adapter.depth_ready(&symbol("ETHUSDT")));
        adapter.process_text(&trade("ETHUSDT", 300), 400).unwrap();
        assert!(
            matches!(adapter.inner.queue.front(), Some(RawEvent::Trade(t)) if t.sequence == 300)
        );
    }
}

#[test]
fn enabling_strict_ingress_invalidates_old_images_and_reset_failure_is_terminal() {
    let mut adapter = service(16, 16_384);
    bootstrap(&mut adapter, "BTCUSDT");
    let image = adapter.recovery_image(&symbol("BTCUSDT")).unwrap();
    adapter.enable_strict_trade_ingress().unwrap();
    assert!(!adapter.validates_recovery_image(&image));
    assert!(adapter.inner.queue.is_empty());
    let generation = adapter.slots[0].id;
    adapter.enable_strict_trade_ingress().unwrap();
    assert_eq!(adapter.slots[0].id, generation);
    let mut failed = service(16, 16_384);
    failed.generation = u64::MAX;
    assert_eq!(
        failed.enable_strict_trade_ingress(),
        Err(BinanceSnapshotError::GenerationExhausted)
    );
    assert!(failed.stopped);
    assert!(failed.recovery_image(&symbol("BTCUSDT")).is_none());
}
