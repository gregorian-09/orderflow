//! Custom venue composition over actual reusable stream and datagram backends.
//!
//! Test cases include
//! `custom_tcp_codec_framing_and_late_unsubscribe_input_share_reusable_transport`,
//! `custom_udp_preserves_source_and_rejects_late_sequence_gap_atomically`,
//! `custom_venue_reuses_verified_tls_without_a_separate_codec_path`. The file is grouped under
//! `crates/of_adapters/tests/sdk`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

#[path = "../support/sdk_venue.rs"]
mod venue;
use of_adapters::{
    sdk::{AdapterBuilder, AdapterState, SdkErrorKind},
    transport::{
        DatagramConfig, DatagramTransport, StreamLimits, StreamTransport, TransportCancellation,
        TransportControl,
    },
    RawEvent, SubscribeReq,
};
use std::{
    io::{Read, Write},
    net::{TcpListener, UdpSocket},
    thread,
    time::Duration,
};
fn control() -> TransportControl {
    TransportControl::new(Duration::from_secs(5), TransportCancellation::default()).unwrap()
}

#[test]
fn custom_tcp_codec_framing_and_late_unsubscribe_input_share_reusable_transport() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut startup = [0; 8];
        socket.read_exact(&mut startup).unwrap();
        assert_eq!(&startup, b"HELLOSUB");
        for bytes in venue::frame(101, 3, 1).chunks(3) {
            socket.write_all(bytes).unwrap();
        }
        let mut unsub = [0; 5];
        socket.read_exact(&mut unsub).unwrap();
        assert_eq!(&unsub, b"UNSUB");
        socket.write_all(&venue::frame(102, 4, 2)).unwrap();
        // Keep the stream open until the client has filtered the late trade.
        assert_eq!(socket.read(&mut [0]).unwrap(), 0);
    });
    let budget = control();
    let transport =
        StreamTransport::connect(address, StreamLimits::new(5, 64).unwrap(), None, &budget)
            .unwrap();
    let mut adapter = AdapterBuilder::new(transport, venue::Venue::new(None))
        .build()
        .unwrap();
    adapter.connect_with(&budget).unwrap();
    adapter
        .subscribe_with(
            SubscribeReq {
                symbol: venue::symbol(),
                depth_levels: 1,
            },
            &budget,
        )
        .unwrap();
    let mut events = Vec::new();
    while events.is_empty() {
        adapter.poll_with(&mut events, &budget).unwrap();
        thread::yield_now();
    }
    assert!(matches!(&events[0], RawEvent::Trade(trade) if trade.price == 101 && trade.size == 3));
    adapter.unsubscribe_with(&venue::symbol(), &budget).unwrap();
    while adapter.filtered_events() == 0 {
        adapter.poll_with(&mut events, &budget).unwrap();
        thread::yield_now();
    }
    assert_eq!(events.len(), 1);
    adapter.close();
    server.join().unwrap();
}

#[test]
fn custom_udp_preserves_source_and_rejects_late_sequence_gap_atomically() {
    let peer = UdpSocket::bind("127.0.0.1:0").unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let budget = control();
    let transport = DatagramTransport::bind(
        &DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 64).unwrap(),
        &budget,
    )
    .unwrap();
    let address = transport.local_address();
    let mut adapter = AdapterBuilder::new(
        transport,
        venue::Venue::new(Some(peer.local_addr().unwrap())),
    )
    .build()
    .unwrap();
    adapter.connect_with(&budget).unwrap();
    adapter
        .subscribe_with(
            SubscribeReq {
                symbol: venue::symbol(),
                depth_levels: 1,
            },
            &budget,
        )
        .unwrap();
    let mut bytes = [0; 16];
    assert_eq!(peer.recv_from(&mut bytes).unwrap().0, 5);
    assert_eq!(peer.recv_from(&mut bytes).unwrap().0, 3);
    peer.send_to(&[], address).unwrap();
    peer.send_to(&venue::frame(101, 3, 1), address).unwrap();
    let mut events = Vec::new();
    while events.is_empty() {
        adapter.poll_with(&mut events, &budget).unwrap();
        thread::yield_now();
    }
    assert!(matches!(&events[0], RawEvent::Trade(trade) if trade.price == 101 && trade.size == 3));
    assert_eq!(adapter.processor().sequence(), 1);
    let mut packet = venue::frame(102, 4, 2);
    packet.extend_from_slice(&venue::frame(103, 5, 4));
    peer.send_to(&packet, address).unwrap();
    loop {
        match adapter.poll_with(&mut events, &budget) {
            Ok(_) => thread::yield_now(),
            Err(error) => {
                assert_eq!(error.kind(), SdkErrorKind::Protocol);
                break;
            }
        }
    }
    assert_eq!(events.len(), 1);
    assert_eq!(adapter.state(), AdapterState::Failed);
    assert_eq!(adapter.processor().sequence(), 1);
}

#[cfg(feature = "transport-tls")]
#[test]
fn custom_venue_reuses_verified_tls_without_a_separate_codec_path() {
    use of_adapters::transport::TransportTlsConfig;
    let identity =
        native_tls::Identity::from_pkcs12(include_bytes!("../support/tls/server.p12"), "").unwrap();
    let acceptor = native_tls::TlsAcceptor::new(identity).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut tls = acceptor.accept(socket).unwrap();
        let mut startup = [0; 8];
        tls.read_exact(&mut startup).unwrap();
        assert_eq!(&startup, b"HELLOSUB");
        tls.write_all(&venue::frame(101, 3, 1)).unwrap();
        let _ = tls.read(&mut [0]);
    });
    let mut config = TransportTlsConfig::new("localhost").unwrap();
    config
        .add_root_pem(include_bytes!("../support/tls/ca.pem"))
        .unwrap();
    let budget = control();
    let transport = StreamTransport::connect(
        address,
        StreamLimits::new(5, 64).unwrap(),
        Some(&config),
        &budget,
    )
    .unwrap();
    let mut adapter = AdapterBuilder::new(transport, venue::Venue::new(None))
        .build()
        .unwrap();
    adapter.connect_with(&budget).unwrap();
    adapter
        .subscribe_with(
            SubscribeReq {
                symbol: venue::symbol(),
                depth_levels: 1,
            },
            &budget,
        )
        .unwrap();
    let mut events = Vec::new();
    while events.is_empty() {
        adapter.poll_with(&mut events, &budget).unwrap();
        thread::yield_now();
    }
    assert_eq!(adapter.processor().sequence(), 1);
    adapter.close();
    server.join().unwrap();
}
