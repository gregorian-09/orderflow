//! Tests host-driven Nasdaq recovery service coordination.
//!
//! The cases cover recovery request lifecycle, bounded retained evidence, snapshot/retransmission
//! ordering, and fail-closed behavior when recovery cannot establish a valid book. Network
//! acquisition remains host-owned; this target validates the adapter's recovery coordination
//! contracts.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::{ItchServiceError as Error, ItchServiceLimits, ItchServiceState as State};
use std::{
    net::UdpSocket,
    time::{Duration, Instant},
};
#[path = "../../support/nasdaq_service.rs"]
mod fixture;
#[allow(dead_code)] // Each service journey uses only part of the shared wire fixture.
#[path = "../../support/mod.rs"]
mod support;
use fixture::{limits, packet, until, Fixture, Reply, SESSION};
use support::itch::{add, cancel, order};

#[test]
fn bootstrap_validates_login_and_replays_buffered_live_tail() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![add(1)])], limits());
    f.send(11, &[&cancel(1), &add(2)]);
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(12));
    let book = f.service.book().unwrap();
    assert_eq!(book.get(1), Some(&order(1, 75)));
    assert_eq!(book.get(2), Some(&order(2, 100)));
    let login = f.server.logins.try_recv().unwrap();
    assert_eq!(login[0], b'L');
    assert_eq!(&login[1..7], b"reader");
    assert_eq!(&login[7..17], b"secret    ");
    assert_eq!(&login[17..27], SESSION);
    assert_eq!(&login[27..], b"                   0");
    let debug = format!("{:?}", f.service);
    assert!(!debug.contains("secret"));
    assert!(!debug.contains("reader"));
}

#[test]
fn gap_requests_missing_range_and_reordered_responses_publish_one_complete_book() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![])], limits());
    f.ready();
    f.send(13, &[&add(3)]);
    assert_eq!(f.request(), (11, 2));
    assert!(f.service.book().is_none());
    let address = f.service.recovery_address();
    f.recovery
        .send_to(&packet(SESSION, 12, &[&add(2)]), address)
        .unwrap();
    f.recovery
        .send_to(&packet(SESSION, 11, &[&add(1)]), address)
        .unwrap();
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(13));
    assert_eq!(f.service.book().unwrap().len(), 3);
    for id in 1..=3 {
        assert_eq!(f.service.book().unwrap().get(id), Some(&order(id, 100)));
    }
    assert_eq!(f.service.status().snapshot_attempts, 0);
}

#[test]
fn retransmission_exhaustion_falls_back_to_glimpse_without_reopening_a_partial_book() {
    let mut policy = limits();
    policy.set_attempts(1, 3).unwrap();
    let mut f = Fixture::new(
        vec![
            Reply::Snapshot(10, vec![add(1)]),
            Reply::Snapshot(12, vec![add(2)]),
        ],
        policy,
    );
    f.ready();
    f.send(13, &[&add(3)]);
    assert_eq!(f.request(), (11, 2));
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(13));
    assert_eq!(f.service.book().unwrap().len(), 2);
    assert!(f.service.book().unwrap().get(1).is_none());
    assert_eq!(f.service.book().unwrap().get(2), Some(&order(2, 100)));
    assert_eq!(f.service.status().snapshot_attempts, 1);
}

#[test]
fn glimpse_disconnect_retries_with_retention_and_a_fixed_generation() {
    let mut f = Fixture::new(
        vec![Reply::Disconnect, Reply::Snapshot(10, vec![])],
        limits(),
    );
    f.send(11, &[&add(1)]);
    f.ready();
    assert_eq!(f.service.status().snapshot_attempts, 2);
    assert_eq!(f.service.status().generation, 1);
    assert_eq!(f.service.book().unwrap().get(1), Some(&order(1, 100)));
}

#[test]
fn wrong_snapshot_session_never_publishes_and_closes_both_udp_sockets() {
    let mut f = Fixture::new(vec![Reply::WrongSession], limits());
    assert_eq!(
        until(&mut f.service, |_| false),
        Err(Error::SessionMismatch)
    );
    assert!(f.service.book().is_none());
    assert_eq!(f.service.status().state, State::Closed);
    let live = UdpSocket::bind(f.service.live_address()).unwrap();
    let recovery = UdpSocket::bind(f.service.recovery_address()).unwrap();
    drop((live, recovery));
}

#[test]
fn malformed_late_message_and_book_failure_preserve_published_sequence() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![])], limits());
    f.ready();
    f.send(11, &[&add(1), b"bad"]);
    assert_eq!(f.service.poll(), Err(Error::Protocol));
    assert_eq!(f.service.status().last_sequence, Some(10));
    assert!(f.service.book().is_none());
    f.service.restart(Default::default()).unwrap();
    // A fresh explicit generation requires GLIMPSE rather than trusting old data.
    assert_eq!(f.service.status().state, State::Snapshot);
    assert_eq!(f.service.status().generation, 2);
    assert_eq!(f.service.status().last_sequence, None);
}

#[test]
fn late_order_error_does_not_publish_a_successful_prefix() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![])], limits());
    f.ready();
    f.send(11, &[&add(1), &cancel(999)]);
    assert_eq!(f.service.poll(), Err(Error::Book));
    assert_eq!(f.service.status().last_sequence, Some(10));
    assert!(f.service.book().is_none());
    assert_eq!(f.service.status().retained_messages, 2);
}

#[test]
fn retention_overflow_rejects_entire_packet_without_losing_earlier_bytes() {
    let mut policy = ItchServiceLimits::new(8, 2, 128).unwrap();
    policy
        .set_timing(
            8,
            Duration::from_secs(2),
            Duration::from_millis(300),
            Duration::from_millis(5),
        )
        .unwrap();
    let mut f = Fixture::new(vec![Reply::Hold], policy);
    f.send(11, &[&add(1)]);
    f.service.poll().unwrap();
    let bytes = f.service.status().retained_bytes;
    f.send(12, &[&add(2), &add(3)]);
    assert_eq!(f.service.poll(), Err(Error::Capacity));
    assert_eq!(
        (
            f.service.status().retained_messages,
            f.service.status().retained_bytes
        ),
        (1, bytes)
    );
}

#[test]
fn cancellation_revokes_live_access_immediately_and_poll_releases_sockets() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![])], limits());
    f.ready();
    f.cancellation.cancel();
    assert!(f.service.book().is_none());
    assert_eq!(f.service.poll(), Err(Error::Cancelled));
    UdpSocket::bind(f.service.live_address()).unwrap();
    UdpSocket::bind(f.service.recovery_address()).unwrap();
}

#[test]
fn snapshot_attempt_limit_and_idle_generation_deadline_are_enforced() {
    let mut policy = limits();
    policy.set_attempts(1, 2).unwrap();
    let mut f = Fixture::new(vec![Reply::Disconnect, Reply::Disconnect], policy);
    assert_eq!(until(&mut f.service, |_| false), Err(Error::RetryExhausted));
    assert_eq!(f.service.status().snapshot_attempts, 2);
    let mut policy = limits();
    policy
        .set_timing(
            8,
            Duration::from_millis(60),
            Duration::from_millis(60),
            Duration::from_millis(5),
        )
        .unwrap();
    let mut f = Fixture::new(vec![Reply::Hold], policy);
    let start = Instant::now();
    assert_eq!(until(&mut f.service, |_| false), Err(Error::TimedOut));
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn untrusted_source_and_unsolicited_retransmissions_cannot_advance_the_book() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![])], limits());
    f.ready();
    let other = UdpSocket::bind("127.0.0.1:0").unwrap();
    other.send_to(b"bad", f.service.live_address()).unwrap();
    f.recovery
        .send_to(
            &packet(SESSION, 11, &[&add(9)]),
            f.service.recovery_address(),
        )
        .unwrap();
    f.service.poll().unwrap();
    assert_eq!(f.service.status().last_sequence, Some(10));
    assert!(f.service.book().unwrap().is_empty());
    f.send(11, &[&add(1)]);
    f.service.poll().unwrap();
    assert_eq!(f.service.status().last_sequence, Some(11));
    assert_eq!(f.service.book().unwrap().get(1), Some(&order(1, 100)));
}

#[test]
fn conflicting_retained_copy_is_terminal_without_releasing_the_original() {
    let mut f = Fixture::new(vec![Reply::Hold], limits());
    f.send(11, &[&add(1)]);
    f.service.poll().unwrap();
    let bytes = f.service.status().retained_bytes;
    f.send(11, &[&add(2)]);
    assert_eq!(f.service.poll(), Err(Error::ConflictingReplay));
    assert_eq!(f.service.status().retained_messages, 1);
    assert_eq!(f.service.status().retained_bytes, bytes);
}

#[test]
fn heartbeat_watermark_detects_missing_data_without_a_later_data_packet() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![])], limits());
    f.ready();
    let mut heartbeat = SESSION.to_vec();
    heartbeat.extend_from_slice(&13u64.to_be_bytes());
    heartbeat.extend_from_slice(&0u16.to_be_bytes());
    f.live
        .send_to(&heartbeat, f.service.live_address())
        .unwrap();
    assert_eq!(f.request(), (11, 2));
    f.recovery
        .send_to(
            &packet(SESSION, 11, &[&add(1), &add(2)]),
            f.service.recovery_address(),
        )
        .unwrap();
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(12));
    assert_eq!(f.service.book().unwrap().len(), 2);
}

#[test]
fn first_prefix_byte_cannot_open_readiness_and_fragmented_login_resumes() {
    let (started_tx, started) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel();
    let mut f = Fixture::new(vec![Reply::Split(10, started_tx, release_rx)], limits());
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        f.service.poll().unwrap();
        if started.try_recv().is_ok() {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    f.service.poll().unwrap();
    assert!(f.service.book().is_none());
    assert_eq!(f.service.status().state, State::Snapshot);
    release.send(()).unwrap();
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(10));
}

#[test]
fn truncated_connection_retries_without_reusing_a_partial_prefix() {
    let mut f = Fixture::new(
        vec![Reply::PartialDisconnect, Reply::Snapshot(10, vec![add(1)])],
        limits(),
    );
    f.ready();
    assert_eq!(f.service.status().snapshot_attempts, 2);
    assert_eq!(f.service.book().unwrap().get(1), Some(&order(1, 100)));
}

#[test]
fn one_frame_per_poll_retains_coalesced_frames_until_the_terminal_marker() {
    let mut policy = limits();
    policy
        .set_timing(
            1,
            Duration::from_secs(2),
            Duration::from_millis(300),
            Duration::from_millis(5),
        )
        .unwrap();
    let mut f = Fixture::new(
        vec![Reply::Snapshot(10, (1..=8).map(add).collect())],
        policy,
    );
    f.ready();
    assert_eq!(f.service.book().unwrap().len(), 8);
}

#[test]
fn configured_live_session_mismatch_revokes_readiness_without_advancing_sequence() {
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![add(1)])], limits());
    f.ready();
    f.live
        .send_to(
            &packet(b"OTHER00001", 11, &[&add(2)]),
            f.service.live_address(),
        )
        .unwrap();
    assert_eq!(f.service.poll(), Err(Error::SessionMismatch));
    assert_eq!(f.service.status().last_sequence, Some(10));
    assert!(f.service.book().is_none());
}

#[test]
fn stale_fallback_snapshot_cannot_roll_back_the_published_anchor() {
    let mut policy = limits();
    policy.set_attempts(1, 2).unwrap();
    let mut f = Fixture::new(
        vec![Reply::Snapshot(10, vec![]), Reply::Snapshot(9, vec![])],
        policy,
    );
    f.ready();
    f.send(13, &[&add(3)]);
    f.request();
    assert_eq!(until(&mut f.service, |_| false), Err(Error::Protocol));
    assert_eq!(f.service.status().last_sequence, Some(10));
    assert!(f.service.book().is_none());
}

#[cfg(feature = "transport-tls")]
#[test]
fn verified_tls_glimpse_bootstraps_and_wrong_hostname_never_opens_readiness() {
    use of_adapters::transport::TransportTlsConfig;
    for (name, succeeds) in [("localhost", true), ("wrong.invalid", false)] {
        let server = fixture::Server::start(vec![Reply::Snapshot(10, vec![add(1)])], true);
        let mut tls = TransportTlsConfig::new(name).unwrap();
        tls.add_root_pem(include_bytes!("../../support/tls/ca.pem"))
            .unwrap();
        let mut policy = limits();
        policy.set_attempts(1, 1).unwrap();
        let mut f = Fixture::build(server, policy, Some(tls));
        if succeeds {
            f.ready();
            assert_eq!(f.service.book().unwrap().get(1), Some(&order(1, 100)));
        } else {
            assert_eq!(until(&mut f.service, |_| false), Err(Error::RetryExhausted));
            assert!(f.service.book().is_none());
        }
    }
}

#[test]
fn explicit_restart_requires_a_new_snapshot_and_clears_old_generation_messages() {
    let mut f = Fixture::new(
        vec![
            Reply::Snapshot(10, vec![add(1)]),
            Reply::Snapshot(20, vec![add(2)]),
        ],
        limits(),
    );
    f.ready();
    f.send(13, &[&add(3)]);
    f.request();
    f.service.restart(Default::default()).unwrap();
    assert!(f.service.book().is_none());
    assert_eq!(f.service.status().retained_messages, 0);
    assert_eq!(f.service.status().generation, 2);
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(20));
    assert_eq!(f.service.book().unwrap().len(), 1);
    assert_eq!(f.service.book().unwrap().get(2), Some(&order(2, 100)));
}

#[test]
fn exhausted_udp_requests_and_snapshot_retries_share_one_original_deadline() {
    // Bootstrap has instrumentation headroom; the post-gap generation still
    // expires after one fixed second despite its much larger retry-attempt cap.
    let mut policy = limits();
    policy.set_attempts(1, 100).unwrap();
    policy
        .set_timing(
            8,
            Duration::from_secs(1),
            Duration::from_millis(200),
            Duration::from_millis(5),
        )
        .unwrap();
    let mut f = Fixture::new(vec![Reply::Snapshot(10, vec![]), Reply::Hold], policy);
    f.ready();
    f.send(13, &[&add(3)]);
    f.request();
    let started = Instant::now();
    assert_eq!(until(&mut f.service, |_| false), Err(Error::TimedOut));
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(f.service.status().last_sequence, Some(10));
    assert!(f.service.status().snapshot_attempts < 100);
    assert!(f.service.book().is_none());
}

#[test]
fn restarted_session_keeps_its_accepted_anchor_and_prior_observed_watermark() {
    let mut f = Fixture::new(
        vec![Reply::Snapshot(10, vec![]), Reply::Snapshot(10, vec![])],
        limits(),
    );
    f.ready();
    f.send(13, &[&add(3)]);
    f.request();
    f.service.restart(Default::default()).unwrap();
    assert_eq!(f.request(), (11, 3));
    assert!(f.service.book().is_none());
    f.recovery
        .send_to(
            &packet(SESSION, 11, &[&add(1), &add(2), &add(3)]),
            f.service.recovery_address(),
        )
        .unwrap();
    f.ready();
    assert_eq!(f.service.status().last_sequence, Some(13));
    assert_eq!(f.service.book().unwrap().len(), 3);
}

#[test]
fn exhausted_snapshot_sequence_never_grants_live_readiness() {
    let mut f = Fixture::new(vec![Reply::Snapshot(u64::MAX, vec![])], limits());
    assert_eq!(until(&mut f.service, |_| false), Err(Error::Protocol));
    assert!(f.service.book().is_none());
    assert_eq!(f.service.status().last_sequence, None);
}

#[test]
fn restart_cannot_accept_a_snapshot_older_than_the_pre_restart_book() {
    let mut f = Fixture::new(
        vec![Reply::Snapshot(10, vec![]), Reply::Snapshot(9, vec![])],
        limits(),
    );
    f.ready();
    f.service.restart(Default::default()).unwrap();
    assert_eq!(until(&mut f.service, |_| false), Err(Error::Protocol));
    assert!(f.service.book().is_none());
}

#[test]
fn cancelling_an_active_glimpse_socket_allows_a_fresh_login_on_restart() {
    let mut f = Fixture::new(
        vec![Reply::Hold, Reply::Snapshot(10, vec![add(1)])],
        limits(),
    );
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        f.service.poll().unwrap();
        if f.server.logins.try_recv().is_ok() {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(f.service.status().state, State::Snapshot);
    f.cancellation.cancel();
    assert_eq!(f.service.poll(), Err(Error::Cancelled));
    f.service.restart(Default::default()).unwrap();
    // The sequential server can accept this login only after its held socket
    // observes EOF from the cancelled generation.
    f.ready();
    assert_eq!(f.service.status().generation, 2);
    assert_eq!(f.service.book().unwrap().get(1), Some(&order(1, 100)));
}
