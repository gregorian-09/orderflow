//! Deterministic service state-machine coverage; no socket or HTTP worker starts here.
//!
//! Key declarations and helpers are `readiness`, `strict_trades`, `symbol`, `snapshot`, `delta`,
//! plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
#[cfg(feature = "source-readiness")]
#[path = "testing/readiness.rs"]
mod readiness;
#[path = "testing/strict_trades.rs"]
mod strict_trades;

fn symbol(name: &str) -> SymbolId {
    SymbolId {
        venue: "BINANCE".into(),
        symbol: name.into(),
    }
}
fn snapshot(sequence: u64) -> String {
    format!(r#"{{"lastUpdateId":{sequence},"bids":[["99","1"]],"asks":[["101","1"]]}}"#)
}
fn delta(name: &str, sequence: u64, size: u64) -> String {
    format!(
        r#"{{"e":"depthUpdate","s":"{name}","E":1,"U":{sequence},"u":{sequence},"b":[["99","{size}"]],"a":[]}}"#
    )
}
fn service(messages: usize, bytes: usize) -> BinanceSnapshotAdapter {
    let endpoint = HttpEndpoint::http("127.0.0.1:1".parse().unwrap(), "localhost", 80).unwrap();
    let config = AdapterConfig {
        provider: crate::ProviderKind::Binance,
        endpoint: Some("mock://binance".into()),
        ..AdapterConfig::default()
    };
    let policy = BinanceSnapshotPolicy::new(16, 4096, 32, messages, bytes, 2).unwrap();
    let mut service = BinanceSnapshotAdapter::from_config(&config, endpoint, policy).unwrap();
    service.connect_service().unwrap();
    for name in ["BTCUSDT", "ETHUSDT"] {
        service
            .subscribe_depth(SubscribeReq {
                symbol: symbol(name),
                depth_levels: 1,
            })
            .unwrap();
    }
    // Represent externally controlled outstanding requests without doing network I/O.
    for slot in &mut service.slots {
        slot.state = BinanceSnapshotState::Fetching;
        slot.attempts = 1;
    }
    service
}
fn bootstrap(service: &mut BinanceSnapshotAdapter, name: &str) {
    let index = service
        .slots
        .iter()
        .position(|slot| slot.symbol.symbol == name)
        .unwrap();
    service.process_text(&delta(name, 11, 1), 100).unwrap();
    service.accept_snapshot(index, &snapshot(11), 150);
    service.process_text(&delta(name, 12, 2), 200).unwrap();
    service.advance().unwrap();
    assert!(service.depth_ready(&symbol(name)));
    service.inner.queue.clear();
}

#[test]
fn recovery_images_bind_owner_generation_and_exact_current_projected_book() {
    let mut service = service(16, 16_384);
    assert!(service.recovery_image(&symbol("BTCUSDT")).is_none());
    bootstrap(&mut service, "BTCUSDT");
    let initial = service.recovery_image(&symbol("BTCUSDT")).unwrap();
    assert!(service.validates_recovery_image(&initial));
    assert_eq!(initial.book().last_sequence, 12);
    assert_eq!(
        initial.generation(),
        service
            .snapshot_status(&symbol("BTCUSDT"))
            .unwrap()
            .generation()
    );
    // A different service can reproduce identical counters/books but not ownership.
    let mut foreign = self::service(16, 16_384);
    bootstrap(&mut foreign, "BTCUSDT");
    assert!(!foreign.validates_recovery_image(&initial));
    service.process_text(&delta("BTCUSDT", 13, 3), 300).unwrap();
    // Unpublished candidate work has not changed the accepted image.
    assert!(service.validates_recovery_image(&initial));
    service.advance().unwrap();
    assert!(!service.validates_recovery_image(&initial));
    let updated = service.recovery_image(&symbol("BTCUSDT")).unwrap();
    assert_eq!(updated.generation(), initial.generation());
    service.process_text(&delta("BTCUSDT", 15, 5), 500).unwrap();
    assert!(!service.validates_recovery_image(&updated));
    assert!(service.recovery_image(&symbol("BTCUSDT")).is_none());
    service.accept_snapshot(0, &snapshot(15), 600);
    service.process_text(&delta("BTCUSDT", 16, 6), 700).unwrap();
    service.advance().unwrap();
    let recovered = service.recovery_image(&symbol("BTCUSDT")).unwrap();
    assert!(recovered.generation() > updated.generation());
    assert!(!service.validates_recovery_image(&updated));
    service.cancel();
    assert!(!service.validates_recovery_image(&recovered));
}

#[test]
fn recovery_image_projects_subscription_ranks_without_copying_hidden_levels() {
    let mut service = service(16, 16_384);
    service.process_text(&delta("BTCUSDT", 11, 1), 100).unwrap();
    service.accept_snapshot(
        0,
        r#"{"lastUpdateId":11,"bids":[["99","1"],["98","1"]],"asks":[["101","1"],["102","1"]]}"#,
        150,
    );
    service.process_text(&delta("BTCUSDT", 12, 2), 200).unwrap();
    service.advance().unwrap();
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .bids
            .len(),
        2
    );
    let image = service.recovery_image(&symbol("BTCUSDT")).unwrap();
    assert_eq!(image.book().bids.len(), 1);
    assert_eq!(image.book().asks.len(), 1);
    assert!(service.validates_recovery_image(&image));
}

#[test]
fn first_capture_guard_refetches_stale_snapshot_and_waits_for_a_real_bridge() {
    let mut service = service(16, 16_384);
    service.process_text(&delta("BTCUSDT", 11, 1), 100).unwrap();
    service.accept_snapshot(0, &snapshot(10), 150);
    assert_eq!(service.slots[0].state, BinanceSnapshotState::Retrying);
    assert!(service.depth_snapshot(&symbol("BTCUSDT")).is_none());
    assert_eq!(service.retained_messages(), 1);
    service.accept_snapshot(0, &snapshot(11), 150);
    service.advance().unwrap();
    assert_eq!(service.slots[0].state, BinanceSnapshotState::AwaitingBridge);
    assert!(service.inner.queue.is_empty());
    service.process_text(&delta("BTCUSDT", 12, 2), 200).unwrap();
    service.advance().unwrap();
    assert!(service.depth_ready(&symbol("BTCUSDT")));
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        12
    );
    assert_eq!(service.retained_bytes(), 0);
}

#[test]
fn late_live_batch_gap_rolls_back_unemitted_prefix_and_recovers_without_losing_ranks() {
    let mut service = service(16, 16_384);
    bootstrap(&mut service, "BTCUSDT");
    let before = service.depth_snapshot(&symbol("BTCUSDT")).unwrap();
    service.process_text(&delta("BTCUSDT", 13, 3), 300).unwrap();
    service.process_text(&delta("BTCUSDT", 15, 5), 500).unwrap();
    assert_eq!(service.depth_snapshot(&symbol("BTCUSDT")).unwrap(), before);
    assert!(!service.depth_ready(&symbol("BTCUSDT")));
    assert!(service.inner.queue.is_empty());
    assert_eq!(service.retained_messages(), 2);
    service.accept_snapshot(0, &snapshot(14), 400);
    service.advance().unwrap();
    let after = service.depth_snapshot(&symbol("BTCUSDT")).unwrap();
    assert_eq!(after.last_sequence, 15);
    assert_eq!(after.bids[0].size, 5000);
    assert_eq!(service.inner.queue.len(), 1);
}

#[test]
fn replay_failure_and_recovery_deadline_are_scoped_to_the_affected_symbol() {
    let mut service = service(16, 16_384);
    bootstrap(&mut service, "BTCUSDT");
    bootstrap(&mut service, "ETHUSDT");
    service.process_text(&delta("BTCUSDT", 14, 4), 400).unwrap();
    service.slots[0].deadline = Instant::now();
    service.advance().unwrap();
    assert_eq!(service.slots[0].state, BinanceSnapshotState::Failed);
    assert_eq!(
        service.slots[0].last_error,
        Some(BinanceSnapshotError::TimedOut)
    );
    assert!(service.depth_ready(&symbol("ETHUSDT")));
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        12
    );
}

#[test]
fn retained_overflow_preserves_published_books_and_reports_loss_before_more_capture() {
    let mut service = service(1, 16_384);
    service.process_text(&delta("BTCUSDT", 11, 1), 100).unwrap();
    let bytes = service.retained_bytes();
    assert_eq!(
        service
            .process_text(&delta("BTCUSDT", 12, 2), 200)
            .unwrap_err(),
        BinanceSnapshotError::Capacity
    );
    assert_eq!(service.retained_messages(), 1);
    assert_eq!(service.retained_bytes(), bytes);
    assert!(service.depth_snapshot(&symbol("BTCUSDT")).is_none());
}

#[test]
fn resubscription_and_unsubscribe_revoke_prior_generation_and_retained_payloads() {
    let mut service = service(16, 16_384);
    service.process_text(&delta("BTCUSDT", 11, 1), 100).unwrap();
    let old = service.slots[0].id;
    service
        .subscribe_depth(SubscribeReq {
            symbol: symbol("BTCUSDT"),
            depth_levels: 2,
        })
        .unwrap();
    assert_ne!(service.slots[0].id, old);
    assert_eq!(service.retained_bytes(), 0);
    service.unsubscribe_depth(&symbol("BTCUSDT")).unwrap();
    service.process_text(&delta("BTCUSDT", 12, 2), 200).unwrap();
    assert!(service.snapshot_status(&symbol("BTCUSDT")).is_none());
    assert_eq!(service.retained_messages(), 0);
}

#[test]
fn retry_after_and_query_encoding_reject_ambiguity_without_early_retry() {
    assert_eq!(
        worker::target("币/&?", 7500),
        "/api/v3/depth?symbol=%E5%B8%81%2F%26%3F&limit=7500"
    );
    assert_eq!(recovery::retry_after(b"2").unwrap(), Duration::from_secs(2));
    for value in [
        &b""[..],
        &b"-1"[..],
        &b"Wed, 01 Jan 2025"[..],
        &b"301"[..],
        &b"18446744073709551616"[..],
    ] {
        assert_eq!(
            recovery::retry_after(value).unwrap_err(),
            BinanceSnapshotError::RetryAfter
        );
    }
    let mut service = service(16, 16_384);
    service.retry(
        0,
        BinanceSnapshotError::HttpStatus(429),
        Duration::from_secs(301),
    );
    assert_eq!(service.slots[0].state, BinanceSnapshotState::Failed);
    assert_eq!(
        service.slots[0].last_error,
        Some(BinanceSnapshotError::RetryAfter)
    );
}

#[test]
fn cancellation_and_expired_replay_close_readiness_without_replacing_the_last_book() {
    let mut service = service(16, 16_384);
    bootstrap(&mut service, "BTCUSDT");
    let before = service.depth_snapshot(&symbol("BTCUSDT")).unwrap();
    assert_eq!(
        service
            .inner
            .install_depth_replay_before(
                &symbol("BTCUSDT"),
                &snapshot(12),
                300,
                &[BinanceDepthReplayMessage::new(
                    &delta("BTCUSDT", 13, 3),
                    400
                )],
                Some(Instant::now())
            )
            .unwrap_err(),
        BinanceDepthError::RecoveryDeadline
    );
    service.cancel();
    assert!(!service.depth_ready(&symbol("BTCUSDT")));
    assert_eq!(service.depth_snapshot(&symbol("BTCUSDT")).unwrap(), before);
    assert_eq!(
        service.poll_service(&mut Vec::new()).unwrap_err(),
        BinanceSnapshotError::Cancelled
    );
}

#[cfg(not(feature = "transport-tls"))]
#[test]
fn missing_https_feature_is_rejected_before_websocket_or_rest_io() {
    let endpoint = HttpEndpoint::https(
        "127.0.0.1:1".parse().unwrap(),
        443,
        crate::transport::TransportTlsConfig::new("localhost").unwrap(),
    )
    .unwrap();
    let config = AdapterConfig {
        provider: crate::ProviderKind::Binance,
        endpoint: Some("ws://127.0.0.1:1".into()),
        ..AdapterConfig::default()
    };
    let policy = BinanceSnapshotPolicy::new(16, 4096, 32, 16, 16_384, 2).unwrap();
    assert_eq!(
        BinanceSnapshotAdapter::from_config(&config, endpoint, policy).unwrap_err(),
        BinanceSnapshotError::TlsFeatureDisabled
    );
}

#[test]
fn invalid_configuration_and_control_injection_are_rejected_without_subscription_changes() {
    assert!(BinanceSnapshotPolicy::new(0, 4096, 32, 16, 16_384, 2).is_err());
    assert!(BinanceSnapshotPolicy::new(16, 4096, 32, 8193, 16_384, 2).is_err());
    let policy = BinanceSnapshotPolicy::new(7500, 4096, 32, 16, 16_384, 2).unwrap();
    assert!(policy.with_snapshot_limit(7500).is_ok());
    assert!(policy.with_snapshot_limit(7501).is_err());
    assert!(policy
        .with_timing(
            Duration::ZERO,
            Duration::from_secs(1),
            Duration::from_millis(1),
            1
        )
        .is_err());
    let mut service = service(16, 16_384);
    let before = service.operational_status().subscribed_symbols;
    for invalid in ["BTC\"USDT", "BTC\\USDT", "BTC\nUSDT"] {
        assert_eq!(
            service
                .subscribe_depth(SubscribeReq {
                    symbol: symbol(invalid),
                    depth_levels: 1
                })
                .unwrap_err(),
            BinanceSnapshotError::InvalidConfig
        );
        assert_eq!(
            service.unsubscribe_depth(&symbol(invalid)).unwrap_err(),
            BinanceSnapshotError::InvalidConfig
        );
    }
    assert_eq!(service.operational_status().subscribed_symbols, before);
    let request = SubscribeReq {
        symbol: symbol("BTCUSDT"),
        depth_levels: 17,
    };
    assert_eq!(
        service.subscribe_depth(request).unwrap_err(),
        BinanceSnapshotError::InvalidConfig
    );
}

#[test]
fn expiry_between_selection_and_admission_keeps_the_endpoint_and_other_symbol_live() {
    let mut service = service(16, 16_384);
    bootstrap(&mut service, "ETHUSDT");
    service.process_text(&delta("BTCUSDT", 11, 1), 100).unwrap();
    service.slots[0].state = BinanceSnapshotState::WaitingForStream;
    service.slots[0].deadline = Instant::now();
    service.schedule_fetch().unwrap();
    assert_eq!(service.slots[0].state, BinanceSnapshotState::Failed);
    assert_eq!(
        service.slots[0].last_error,
        Some(BinanceSnapshotError::TimedOut)
    );
    assert!(service.endpoint.is_some());
    assert!(service.fetch.is_none());
    assert!(service.depth_ready(&symbol("ETHUSDT")));
    assert!(!service.stopped);
}
