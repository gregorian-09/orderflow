#![cfg(feature = "binance")]
//! Real HTTP/WebSocket lifecycle journeys; no production endpoints are contacted.
//!
//! Local controllable servers exercise snapshot request retries, websocket sequencing,
//! cancellation, and service lifecycle transitions. The tests compose the Binance snapshot-service
//! contract with bounded HTTP and socket transports while keeping credentials and external
//! endpoints out of scope.

#[path = "../../support/binance_snapshot_fixture.rs"]
mod support;
#[cfg(feature = "transport-tls")]
use of_adapters::transport::HttpEndpoint;
use of_adapters::{
    binance::{
        BinanceSnapshotAdapter, BinanceSnapshotError, BinanceSnapshotPolicy, BinanceSnapshotState,
    },
    AdapterConfig, MarketDataAdapter, ProviderKind, RawEvent, SubscribeReq,
};
#[cfg(feature = "transport-tls")]
use std::io::{Read, Write};
use std::{
    net::TcpListener,
    sync::{atomic::AtomicBool, mpsc},
    thread,
    time::{Duration, Instant},
};
use support::*;

#[test]
fn delayed_snapshot_stale_retry_bootstrap_and_later_gap_recovery_are_end_to_end() {
    let http = Http::new();
    let ws = Ws::new();
    let mut service = service(&ws, http.endpoint(), policy());
    let mut output = Vec::new();
    ws.messages(vec![delta("BTCUSDT", 11)]);
    let first = next_request(&http, &mut service, &mut output);
    assert!(first.starts_with("GET /api/v3/depth?symbol=BTCUSDT&limit=16 HTTP/1.1\r\n"));
    ws.messages(vec![delta("BTCUSDT", 12)]);
    drive(&mut service, &mut output, |service| {
        service.retained_messages() == 2
    });
    assert!(output.is_empty());
    assert!(service.depth_snapshot(&symbol("BTCUSDT")).is_none());
    http.respond(200, snapshot(10), ""); // Behind first captured U: must refetch.
    next_request(&http, &mut service, &mut output);
    assert!(output.is_empty());
    http.respond(200, snapshot(11), "");
    drive(&mut service, &mut output, |service| {
        service.depth_ready(&symbol("BTCUSDT"))
    });
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        12
    );
    assert_eq!(output.len(), 2);
    output.clear();
    ws.messages(vec![delta("BTCUSDT", 14)]);
    next_request(&http, &mut service, &mut output);
    assert!(!service.depth_ready(&symbol("BTCUSDT")));
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        12
    );
    assert!(output.is_empty());
    ws.messages(vec![delta("BTCUSDT", 15)]);
    drive(&mut service, &mut output, |service| {
        service.retained_messages() == 2
    });
    http.respond(200, snapshot(14), "");
    drive(&mut service, &mut output, |service| {
        service.depth_ready(&symbol("BTCUSDT"))
    });
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        15
    );
    assert_eq!(output.len(), 1);
    assert_eq!(service.retained_bytes(), 0);
}

#[test]
fn unsubscribe_cancels_http_and_late_completion_cannot_resurrect_a_new_subscription() {
    let http = Http::new();
    let ws = Ws::new();
    let mut service = service(&ws, http.endpoint(), policy());
    let mut output = Vec::new();
    ws.messages(vec![delta("BTCUSDT", 11)]);
    next_request(&http, &mut service, &mut output);
    service.unsubscribe_depth(&symbol("BTCUSDT")).unwrap();
    assert!(service.snapshot_status(&symbol("BTCUSDT")).is_none());
    assert_eq!(service.retained_messages(), 0);
    http.respond(200, snapshot(99), ""); // Response belongs to the closed old HTTP socket.
    service
        .subscribe_depth(SubscribeReq {
            symbol: symbol("BTCUSDT"),
            depth_levels: 1,
        })
        .unwrap();
    ws.messages(vec![delta("BTCUSDT", 20), delta("BTCUSDT", 21)]);
    next_request(&http, &mut service, &mut output);
    http.respond(200, snapshot(20), "");
    drive(&mut service, &mut output, |service| {
        service.depth_ready(&symbol("BTCUSDT"))
    });
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        21
    );
    assert!(output
        .iter()
        .all(|event| matches!(event, RawEvent::Book(book) if book.sequence == 21)));
}

#[test]
fn explicit_cancellation_joins_the_fetch_and_releases_its_socket() {
    let http = Http::new();
    let ws = Ws::new();
    let mut service = service(&ws, http.endpoint(), policy());
    let mut output = Vec::new();
    ws.messages(vec![delta("BTCUSDT", 11)]);
    next_request(&http, &mut service, &mut output);
    let (done, closed) = mpsc::channel();
    http.reply
        .as_ref()
        .unwrap()
        .send(Reply::Probe(done))
        .unwrap();
    service.cancel();
    closed.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(
        service.poll_service(&mut output).unwrap_err(),
        BinanceSnapshotError::Cancelled
    );
    assert!(output.is_empty());
    assert_eq!(service.retained_bytes(), 0);
    assert!(!service.health().connected);
}

#[test]
fn transient_symbol_failure_does_not_starve_a_second_symbol_or_publish_a_stale_book() {
    let http = Http::new();
    let ws = Ws::new();
    let mut service = service(&ws, http.endpoint(), policy());
    service
        .subscribe_depth(SubscribeReq {
            symbol: symbol("ETHUSDT"),
            depth_levels: 1,
        })
        .unwrap();
    let mut output = Vec::new();
    ws.messages(vec![
        delta("BTCUSDT", 11),
        delta("ETHUSDT", 11),
        delta("ETHUSDT", 12),
    ]);
    assert!(next_request(&http, &mut service, &mut output).contains("symbol=BTCUSDT"));
    drive(&mut service, &mut output, |service| {
        service
            .snapshot_status(&symbol("ETHUSDT"))
            .unwrap()
            .retained_messages()
            == 2
    });
    http.respond(503, "{}".into(), "");
    assert!(next_request(&http, &mut service, &mut output).contains("symbol=ETHUSDT"));
    http.respond(200, snapshot(11), "");
    drive(&mut service, &mut output, |service| {
        service.depth_ready(&symbol("ETHUSDT"))
    });
    assert!(!service.depth_ready(&symbol("BTCUSDT")));
    assert!(output
        .iter()
        .all(|event| matches!(event, RawEvent::Book(book) if book.symbol.symbol == "ETHUSDT")));
    service.unsubscribe_depth(&symbol("BTCUSDT")).unwrap();
    assert!(service.depth_ready(&symbol("ETHUSDT")));
}

#[test]
fn ip_wide_retry_after_blocks_other_rest_symbols_until_the_server_deadline() {
    let http = Http::new();
    let ws = Ws::new();
    let mut service = service(&ws, http.endpoint(), policy());
    service
        .subscribe_depth(SubscribeReq {
            symbol: symbol("ETHUSDT"),
            depth_levels: 1,
        })
        .unwrap();
    let mut output = Vec::new();
    ws.messages(vec![
        delta("BTCUSDT", 11),
        delta("ETHUSDT", 11),
        delta("ETHUSDT", 12),
    ]);
    assert!(next_request(&http, &mut service, &mut output).contains("symbol=BTCUSDT"));
    let start = Instant::now();
    http.respond(429, "{}".into(), "Retry-After: 1\r\n");
    assert!(next_request(&http, &mut service, &mut output).contains("symbol=ETHUSDT"));
    assert!(start.elapsed() >= Duration::from_secs(1));
    http.respond(200, snapshot(11), "");
    drive(&mut service, &mut output, |service| {
        service.depth_ready(&symbol("ETHUSDT"))
    });
    assert!(!service.rest_blocked());
    service.unsubscribe_depth(&symbol("BTCUSDT")).unwrap();
}

#[test]
fn request_timeout_exhaustion_and_missing_retry_after_fail_closed() {
    for timeout in [true, false] {
        let http = Http::new();
        let ws = Ws::new();
        let policy = policy()
            .with_timing(
                Duration::from_millis(100),
                Duration::from_secs(2),
                Duration::from_millis(5),
                1,
            )
            .unwrap();
        let mut service = service(&ws, http.endpoint(), policy);
        let mut output = Vec::new();
        ws.messages(vec![delta("BTCUSDT", 11)]);
        next_request(&http, &mut service, &mut output);
        if !timeout {
            http.respond(429, "{}".into(), "");
        }
        drive(&mut service, &mut output, |service| {
            service.snapshot_status(&symbol("BTCUSDT")).unwrap().state()
                == BinanceSnapshotState::Failed
        });
        let expected = if timeout {
            BinanceSnapshotError::AttemptsExhausted
        } else {
            BinanceSnapshotError::RetryAfter
        };
        assert_eq!(
            service
                .snapshot_status(&symbol("BTCUSDT"))
                .unwrap()
                .last_error(),
            Some(expected)
        );
        assert!(output.is_empty());
        assert!(service.depth_snapshot(&symbol("BTCUSDT")).is_none());
        if timeout {
            assert!(
                matches!(service.snapshot_status(&symbol("BTCUSDT")).unwrap().last_attempt_error(),
                Some(BinanceSnapshotError::Http(error)) if error.transport_error().is_some_and(|error|
                    error.kind() == of_adapters::transport::TransportErrorKind::TimedOut))
            );
        } else {
            assert!(service.rest_blocked());
            service
                .subscribe_depth(SubscribeReq {
                    symbol: symbol("ETHUSDT"),
                    depth_levels: 1,
                })
                .unwrap();
            ws.messages(vec![delta("ETHUSDT", 11)]);
            drive(&mut service, &mut output, |service| {
                service.snapshot_status(&symbol("ETHUSDT")).unwrap().state()
                    == BinanceSnapshotState::Failed
            });
            assert_eq!(
                service
                    .snapshot_status(&symbol("ETHUSDT"))
                    .unwrap()
                    .last_error(),
                Some(BinanceSnapshotError::RetryAfter)
            );
            assert!(http.seen.try_recv().is_err());
        }
    }
}

#[test]
fn global_retention_overflow_preserves_caller_output_and_closes_the_http_socket() {
    let http = Http::new();
    let ws = Ws::new();
    let policy = BinanceSnapshotPolicy::new(16, 4096, 64, 1, 32_768, 1).unwrap();
    let mut service = service(&ws, http.endpoint(), policy);
    let sentinel = RawEvent::Trade(of_core::TradePrint {
        symbol: symbol("SENTINEL"),
        price: 1,
        size: 1,
        aggressor_side: of_core::Side::Ask,
        sequence: 1,
        ts_exchange_ns: 1,
        ts_recv_ns: 1,
    });
    let mut output = vec![sentinel];
    ws.messages(vec![delta("BTCUSDT", 11)]);
    next_request(&http, &mut service, &mut output);
    let (done, closed) = mpsc::channel();
    http.reply
        .as_ref()
        .unwrap()
        .send(Reply::Probe(done))
        .unwrap();
    ws.messages(vec![delta("BTCUSDT", 12)]);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match service.poll_service(&mut output) {
            Ok(_) => {
                assert!(Instant::now() < deadline);
                thread::sleep(Duration::from_millis(1));
            }
            Err(error) => {
                assert_eq!(error, BinanceSnapshotError::Capacity);
                break;
            }
        }
    }
    assert_eq!(output.len(), 1);
    assert!(matches!(&output[0], RawEvent::Trade(trade) if trade.symbol.symbol == "SENTINEL"));
    assert!(service.depth_snapshot(&symbol("BTCUSDT")).is_none());
    assert!(!service.health().connected);
    closed.recv_timeout(Duration::from_secs(3)).unwrap();
}

#[test]
fn insufficient_final_output_budget_fails_the_symbol_without_partial_snapshot_events() {
    let http = Http::new();
    let ws = Ws::new();
    let policy = BinanceSnapshotPolicy::new(16, 4096, 1, 128, 32_768, 1).unwrap();
    let mut service = service(&ws, http.endpoint(), policy);
    let mut output = Vec::new();
    ws.messages(vec![delta("BTCUSDT", 11), delta("BTCUSDT", 12)]);
    next_request(&http, &mut service, &mut output);
    http.respond(200, snapshot(11), "");
    drive(&mut service, &mut output, |service| {
        service.snapshot_status(&symbol("BTCUSDT")).unwrap().state() == BinanceSnapshotState::Failed
    });
    assert_eq!(
        service
            .snapshot_status(&symbol("BTCUSDT"))
            .unwrap()
            .last_error(),
        Some(BinanceSnapshotError::Depth(
            of_adapters::binance::BinanceDepthError::EventCapacity
        ))
    );
    assert!(output.is_empty());
    assert!(service.depth_snapshot(&symbol("BTCUSDT")).is_none());
}

#[test]
fn websocket_reconnect_revokes_old_http_capture_and_bootstraps_a_fresh_generation() {
    let http = Http::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("ws://{}", listener.local_addr().unwrap());
    let (close, closed) = mpsc::channel();
    let server = thread::spawn(move || {
        for first in [11, 20] {
            let socket = accept(&listener, &AtomicBool::new(false)).unwrap();
            let mut ws = tungstenite::accept(socket).unwrap();
            assert!(ws.read().unwrap().is_text());
            ws.send(tungstenite::Message::text(delta("BTCUSDT", first)))
                .unwrap();
            if first == 20 {
                ws.send(tungstenite::Message::text(delta("BTCUSDT", 21)))
                    .unwrap();
            }
            let _ = closed.recv_timeout(Duration::from_secs(10));
            let _ = ws.get_mut().shutdown(std::net::Shutdown::Both);
        }
    });
    let config = AdapterConfig {
        provider: ProviderKind::Binance,
        endpoint: Some(endpoint),
        credentials: None,
        app_name: None,
    };
    let mut service =
        BinanceSnapshotAdapter::from_config(&config, http.endpoint(), policy()).unwrap();
    service.connect_service().unwrap();
    service
        .subscribe_depth(SubscribeReq {
            symbol: symbol("BTCUSDT"),
            depth_levels: 1,
        })
        .unwrap();
    let mut output = Vec::new();
    next_request(&http, &mut service, &mut output);
    let (done, old_closed) = mpsc::channel();
    http.reply
        .as_ref()
        .unwrap()
        .send(Reply::Probe(done))
        .unwrap();
    close.send(()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut saw_disconnect = false;
    loop {
        match service.poll_service(&mut output) {
            Ok(_) => {}
            Err(BinanceSnapshotError::WebSocket | BinanceSnapshotError::NotConnected) => {
                saw_disconnect = true
            }
            Err(error) => panic!("reconnect failed: {error}"),
        }
        if http.seen.try_recv().is_ok() {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    old_closed.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(saw_disconnect);
    assert!(output.is_empty());
    http.respond(200, snapshot(20), "");
    drive(&mut service, &mut output, |service| {
        service.depth_ready(&symbol("BTCUSDT"))
    });
    assert_eq!(
        service
            .depth_snapshot(&symbol("BTCUSDT"))
            .unwrap()
            .last_sequence,
        21
    );
    assert!(output
        .iter()
        .all(|event| matches!(event, RawEvent::Book(book) if book.sequence == 21)));
    drop(service);
    close.send(()).unwrap();
    server.join().unwrap();
}

#[cfg(feature = "transport-tls")]
#[test]
fn https_snapshot_fetch_verifies_the_configured_identity_and_never_sends_after_mismatch() {
    use of_adapters::transport::TransportTlsConfig;
    for trusted_name in [true, false] {
        let identity =
            native_tls::Identity::from_pkcs12(include_bytes!("../../support/tls/server.p12"), "")
                .unwrap();
        let acceptor = native_tls::TlsAcceptor::new(identity).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let socket = accept(&listener, &AtomicBool::new(false)).unwrap();
            match acceptor.accept(socket) {
                Ok(mut tls) if trusted_name => {
                    let wire = request(&mut tls).unwrap();
                    assert!(wire.contains("Host: localhost:443\r\n"));
                    let body = snapshot(11);
                    tls.write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .unwrap();
                    let _ = tls.read(&mut [0]);
                }
                Ok(mut tls) => {
                    assert!(!matches!(tls.read(&mut [0]), Ok(1)));
                }
                Err(_) if !trusted_name => {}
                Err(error) => panic!("trusted test TLS failed: {error}"),
            }
        });
        let ws = Ws::new();
        let mut tls = TransportTlsConfig::new(if trusted_name {
            "localhost"
        } else {
            "wrong.example"
        })
        .unwrap();
        tls.add_root_pem(include_bytes!("../../support/tls/ca.pem"))
            .unwrap();
        let policy = policy()
            .with_timing(
                Duration::from_secs(2),
                Duration::from_secs(8),
                Duration::from_millis(5),
                1,
            )
            .unwrap();
        let mut service = service(&ws, HttpEndpoint::https(address, 443, tls).unwrap(), policy);
        let mut output = Vec::new();
        ws.messages(vec![delta("BTCUSDT", 11), delta("BTCUSDT", 12)]);
        drive(&mut service, &mut output, |service| {
            let state = service.snapshot_status(&symbol("BTCUSDT")).unwrap().state();
            state == BinanceSnapshotState::Ready || state == BinanceSnapshotState::Failed
        });
        assert_eq!(service.depth_ready(&symbol("BTCUSDT")), trusted_name);
        if !trusted_name {
            assert!(output.is_empty());
            assert!(
                matches!(service.snapshot_status(&symbol("BTCUSDT")).unwrap().last_attempt_error(),
                Some(BinanceSnapshotError::Http(error)) if error.transport_error().is_some_and(|error|
                    error.kind() == of_adapters::transport::TransportErrorKind::Tls))
            );
        }
        drop(service);
        server.join().unwrap();
    }
}
