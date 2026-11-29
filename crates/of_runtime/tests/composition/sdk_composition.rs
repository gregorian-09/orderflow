//! A custom SDK venue reaches the unchanged generic Engine contract over real TCP.
//!
//! Test cases include
//! `custom_venue_stream_reaches_runtime_analytics_without_provider_enum_changes`. The file is
//! grouped under `crates/of_runtime/tests/composition` beside `nasdaq_composition`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

#[path = "../../../of_adapters/tests/support/sdk_venue.rs"]
mod venue;
use of_adapters::{
    sdk::AdapterBuilder,
    transport::{StreamLimits, StreamTransport, TransportCancellation, TransportControl},
};
use of_core::DataQualityFlags;
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

#[test]
fn custom_venue_stream_reaches_runtime_analytics_without_provider_enum_changes() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut startup = [0; 8];
        stream.read_exact(&mut startup).unwrap();
        assert_eq!(&startup, b"HELLOSUB");
        let mut bytes = venue::frame(101, 3, 1);
        bytes.extend_from_slice(&venue::frame(102, 4, 2));
        for chunk in bytes.chunks(7) {
            stream.write_all(chunk).unwrap();
        }
        let _ = stream.read(&mut [0]);
    });
    let budget =
        TransportControl::new(Duration::from_secs(5), TransportCancellation::default()).unwrap();
    let transport =
        StreamTransport::connect(address, StreamLimits::new(5, 64).unwrap(), None, &budget)
            .unwrap();
    let adapter = AdapterBuilder::new(transport, venue::Venue::new(None))
        .build()
        .unwrap();
    assert_eq!(adapter.processor().sequence(), 0);
    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::default(),
    );
    engine.start().unwrap();
    engine.subscribe(venue::symbol(), 1).unwrap();
    loop {
        budget.remaining().unwrap();
        engine.poll_once(DataQualityFlags::NONE).unwrap();
        if engine
            .analytics_snapshot(&venue::symbol())
            .is_some_and(|snapshot| snapshot.sell_volume == 7)
        {
            break;
        }
        thread::yield_now();
    }
    let snapshot = engine.analytics_snapshot(&venue::symbol()).unwrap();
    assert_eq!(snapshot.last_price, 102);
    // The accumulator treats Side::Bid prints as bid-hit (sell) volume.
    assert_eq!(snapshot.delta, -7);
    drop(engine);
    server.join().unwrap();
}
