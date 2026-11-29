//! Accepted source evidence separates baseline quotes, replay and metadata payloads.
//!
//! Test cases include `baseline_and_replay_payloads_share_an_atomic_owner_bound_publication`,
//! `evidence_overflow_cannot_publish_a_trade_or_metadata_prefix`,
//! `subscription_reprojection_and_close_obsolete_prior_images`,
//! `identical_session_sequences_and_books_cannot_substitute_another_source_owner`, among related
//! boundary cases. The file is grouped under `crates/of_adapters/tests/venues/nasdaq` beside
//! `itch_atomic_replay`, `itch_buffered_recovery`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;
#[path = "../../support/metadata.rs"]
#[allow(dead_code)] // Reuse canonical directory/trading bytes from the full metadata fixture.
mod metadata_wire;

#[test]
fn baseline_and_replay_payloads_share_an_atomic_owner_bound_publication() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
        )],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 2);
    assert!(adapter.recovery_image(&symbol(b"AAPL    ")).is_none());
    adapter.enable_recovery_evidence(8).unwrap();
    let execution = execute(1, 1, 25, 77, 20);
    let print = trade(1, b'B', 5, 101_000, 78, 21);
    let mut system = header(b'S', 0, 22);
    system.push(b'O');
    source.send(&adapter, 11, &[&execution, &print, &system]);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let image = adapter.recovery_image(&symbol(b"AAPL    ")).unwrap();
    assert_eq!(image.batch().through_sequence, 13);
    assert_eq!(image.baseline().last_sequence, 10);
    assert_eq!(image.current().last_sequence, 13);
    assert_eq!(image.baseline().bids[0].size, 100);
    assert_eq!(image.current().bids[0].size, 75);
    assert_eq!(image.baseline_event_count(), 1);
    assert!(matches!(&out[0], RawEvent::Book(b) if b.sequence == 10));
    assert_eq!(
        out[image.baseline_event_count()..]
            .iter()
            .filter(|e| matches!(e, RawEvent::Trade(_)))
            .count(),
        2
    );
    let payloads = adapter.accepted_payloads().to_vec();
    assert_eq!(payloads.len(), 3);
    for (index, payload) in [&execution, &print, &system].into_iter().enumerate() {
        assert_eq!(payloads[index].as_bytes(), payload);
        assert_eq!(payloads[index].sequence(), 11 + index as u64);
        assert_eq!(payloads[index].received_ns(), 100);
        assert!(!payloads[index].retransmission());
    }
    assert!(adapter.validates_recovery_image(&image));
    let before = out.len();
    let next = trade(1, b'B', 2, 101_000, 79, 23);
    let mut broken = header(b'B', 1, 24);
    broken.extend_from_slice(&77u64.to_be_bytes());
    source.send(&adapter, 14, &[&next, &broken]);
    assert!(through(&mut adapter, &mut out, 200, 15).is_err());
    assert_eq!(out.len(), before);
    assert_eq!(adapter.accepted_payloads(), payloads);
    assert!(!adapter.validates_recovery_image(&image));
    assert!(adapter.recovery_image(&symbol(b"AAPL    ")).is_none());
}

#[test]
fn evidence_overflow_cannot_publish_a_trade_or_metadata_prefix() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classify,
    );
    adapter.enable_recovery_evidence(1).unwrap();
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let image = adapter.recovery_image(&symbol(b"AAPL    ")).unwrap();
    assert!(image.baseline().bids.is_empty());
    assert_eq!(image.baseline().last_sequence, 10);
    let print = trade(1, b'B', 2, 101_000, 77, 21);
    let mut system = header(b'S', 0, 22);
    system.push(b'O');
    source.send(&adapter, 11, &[&print, &system]);
    assert!(through(&mut adapter, &mut out, 200, 12).is_err());
    assert!(out.is_empty());
    assert!(adapter.accepted_payloads().is_empty());
    assert!(!adapter.validates_recovery_image(&image));
}

#[test]
fn subscription_reprojection_and_close_obsolete_prior_images() {
    let (_source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(
            10,
            vec![
                add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1),
                add(2, 1, (b'B', 10, 99_000), b"AAPL    ", 2),
            ],
        )],
        normalization(32, 4, 0),
        classify,
    );
    subscribed(&mut adapter, b"AAPL    ", 1);
    adapter.enable_recovery_evidence(8).unwrap();
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 100);
    let old = adapter.recovery_image(&symbol(b"AAPL    ")).unwrap();
    assert_eq!(old.current().bids.len(), 1);
    adapter
        .subscribe(SubscribeReq {
            symbol: symbol(b"AAPL    "),
            depth_levels: 2,
        })
        .unwrap();
    assert!(!adapter.validates_recovery_image(&old));
    adapter.poll_at(&mut out, 200).unwrap();
    let new = adapter.recovery_image(&symbol(b"AAPL    ")).unwrap();
    assert_eq!(new.current().bids.len(), 2);
    assert!(adapter.accepted_payloads().is_empty());
    assert!(!adapter.validates_recovery_image(&old));
    assert!(adapter.validates_recovery_image(&new));
    adapter.close();
    assert!(!adapter.validates_recovery_image(&new));
}

#[test]
fn identical_session_sequences_and_books_cannot_substitute_another_source_owner() {
    let mut owners = Vec::new();
    for _ in 0..2 {
        let (source, mut adapter) = Source::adapter(
            vec![Reply::Snapshot(
                10,
                vec![add(1, 1, (b'B', 100, 100_000), b"AAPL    ", 1)],
            )],
            normalization(32, 4, 0),
            classify,
        );
        subscribed(&mut adapter, b"AAPL    ", 2);
        adapter.enable_recovery_evidence(8).unwrap();
        ready(&mut adapter, &mut Vec::new(), 100);
        owners.push((source, adapter));
    }
    let first = owners[0].1.recovery_image(&symbol(b"AAPL    ")).unwrap();
    let second = owners[1].1.recovery_image(&symbol(b"AAPL    ")).unwrap();
    assert_eq!(first.batch(), second.batch());
    assert_eq!(first.current(), second.current());
    assert!(owners[0].1.validates_recovery_image(&first));
    assert!(!owners[1].1.validates_recovery_image(&first));
    assert!(owners[1].1.validates_recovery_image(&second));
}

#[test]
fn accepted_retransmission_preserves_metadata_age_despite_reversed_receipt_order() {
    let (source, mut adapter) = Source::adapter(
        vec![Reply::Snapshot(10, vec![])],
        normalization(32, 4, 0),
        classify,
    );
    adapter.enable_recovery_evidence(8).unwrap();
    subscribed(&mut adapter, b"AAPL    ", 2);
    let mut out = Vec::new();
    ready(&mut adapter, &mut out, 90);
    let trading = metadata_wire::trading(1, b"AAPL    ", b'T');
    source.send(&adapter, 12, &[&trading]);
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        adapter.poll_at(&mut out, 100).unwrap();
        if adapter.service_status().unwrap().requests != 0 {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    let directory = metadata_wire::directory(1, b"AAPL    ");
    let mut packet = [0; 128];
    let len = moldupd64::encode_moldupd64_packet(SESSION, 11, &[&directory], &mut packet).unwrap();
    source
        .recovery
        .send_to(&packet[..len], adapter.recovery_address().unwrap())
        .unwrap();
    through(&mut adapter, &mut out, 120, 12).unwrap();
    let image = adapter.recovery_image(&symbol(b"AAPL    ")).unwrap();
    let payloads = adapter.accepted_payloads();
    assert_eq!(payloads.len(), 2);
    assert_eq!(
        (
            payloads[0].sequence(),
            payloads[0].received_ns(),
            payloads[0].retransmission()
        ),
        (11, 120, true)
    );
    assert_eq!(
        (
            payloads[1].sequence(),
            payloads[1].received_ns(),
            payloads[1].retransmission()
        ),
        (12, 100, false)
    );
    let policy = ItchMetadataPolicy::new(
        &[ItchMetadataComponent::TradingAction],
        std::num::NonZeroU64::new(30),
        ItchMetadataUnknownPolicy::BlockObserved,
    );
    let mut metadata = ItchMetadataState::new(policy);
    metadata
        .begin_generation(
            ItchMetadataGeneration::new(1, *SESSION, 11, ItchMetadataOrigin::Recovery).unwrap(),
            120,
        )
        .unwrap();
    for payload in payloads {
        metadata
            .admit_observed_payload(
                payload.sequence(),
                payload.received_ns(),
                image.batch().published_ns,
                payload.as_bytes(),
            )
            .unwrap();
    }
    assert_eq!(
        metadata.snapshot(1, 120).readiness(),
        ItchMetadataReadiness::Ready
    );
    assert_eq!(metadata.snapshot(1, 120).freshness_deadline_ns(), Some(131));
    let barrier = metadata.ready_barrier(1, 120).unwrap();
    assert_eq!(barrier.metadata_revision(), Some(12));
    metadata.validate_barrier(&barrier, 130).unwrap();
    assert!(matches!(
        metadata.validate_barrier(&barrier, 131),
        Err(ItchMetadataError::NotReady(ItchMetadataReadiness::Stale(
            ItchMetadataComponent::TradingAction
        )))
    ));
    assert!(adapter.validates_recovery_image(&image));
}
