//! Canonical test wire construction and controlled network bridge ownership.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `binance_snapshot_fixture`, `cme`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

#[allow(dead_code)] // Reuse only server ownership from the broader service fixture.
#[path = "nasdaq_service.rs"]
mod server;
use of_adapters::{transport::DatagramConfig, *};
use of_core::SymbolId;
pub use server::{Reply, Server};
use std::{
    net::UdpSocket,
    time::{Duration, Instant},
};
pub const SESSION: &[u8; 10] = b"SESSION001";
pub fn symbol(stock: &[u8; 8]) -> SymbolId {
    SymbolId {
        venue: "NASDAQ".into(),
        symbol: std::str::from_utf8(stock).unwrap().trim_end().into(),
    }
}
pub fn normalization(events: usize, price: u8, quantity: u8) -> ItchNormalizationConfig {
    let mappings = [(1, *b"AAPL    "), (2, *b"MSFT    ")]
        .map(|(locate, stock)| {
            ItchSymbolMapping::new(
                locate,
                stock,
                symbol(&stock),
                FixedPointScale::new(price).unwrap(),
                FixedPointScale::new(quantity).unwrap(),
            )
            .unwrap()
        })
        .to_vec();
    ItchNormalizationConfig::new(mappings, 0, 8, events).unwrap()
}
pub struct Source {
    pub server: Server,
    pub live: UdpSocket,
    pub recovery: UdpSocket,
}
impl Source {
    pub fn adapter<C>(
        replies: Vec<Reply>,
        normalization: ItchNormalizationConfig,
        classifier: C,
    ) -> (Self, ItchMarketDataAdapter<C>) {
        let server = Server::new(replies);
        let live = UdpSocket::bind("127.0.0.1:0").unwrap();
        let recovery = UdpSocket::bind("127.0.0.1:0").unwrap();
        recovery.set_nonblocking(true).unwrap();
        let config = ItchServiceConfig::new(
            DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap(),
            live.local_addr().unwrap(),
            DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap(),
            recovery.local_addr().unwrap(),
            ItchGlimpseEndpoint::new(server.address, *SESSION, b"reader", b"secret", None).unwrap(),
            ItchServiceLimits::new(16, 32, 4096).unwrap(),
        )
        .unwrap();
        let adapter = ItchMarketDataAdapter::new(config, normalization, classifier).unwrap();
        (
            Self {
                server,
                live,
                recovery,
            },
            adapter,
        )
    }
    pub fn send<C>(&self, adapter: &ItchMarketDataAdapter<C>, sequence: u64, messages: &[&[u8]]) {
        let mut bytes = vec![0; 8192];
        let count =
            moldupd64::encode_moldupd64_packet(SESSION, sequence, messages, &mut bytes).unwrap();
        self.live
            .send_to(&bytes[..count], adapter.live_address().unwrap())
            .unwrap();
    }
}
pub fn ready<C: ItchTradeClassifier>(
    adapter: &mut ItchMarketDataAdapter<C>,
    out: &mut Vec<RawEvent>,
    time: u64,
) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        adapter.poll_at(out, time).unwrap();
        if adapter.health().connected {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "adapter did not become ready: {:?}",
            adapter.health()
        );
        std::thread::yield_now();
    }
}
pub fn header(kind: u8, locate: u16, timestamp: u64) -> Vec<u8> {
    let mut wire = vec![0; 11];
    wire[0] = kind;
    wire[1..3].copy_from_slice(&locate.to_be_bytes());
    wire[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    wire
}
pub fn add(
    reference: u64,
    locate: u16,
    quote: (u8, u32, u32),
    stock: &[u8; 8],
    timestamp: u64,
) -> Vec<u8> {
    let mut wire = header(b'A', locate, timestamp);
    wire.extend_from_slice(&reference.to_be_bytes());
    wire.push(quote.0);
    wire.extend_from_slice(&quote.1.to_be_bytes());
    wire.extend_from_slice(stock);
    wire.extend_from_slice(&quote.2.to_be_bytes());
    wire
}
pub fn execute(reference: u64, locate: u16, shares: u32, matched: u64, timestamp: u64) -> Vec<u8> {
    let mut wire = header(b'E', locate, timestamp);
    wire.extend_from_slice(&reference.to_be_bytes());
    wire.extend_from_slice(&shares.to_be_bytes());
    wire.extend_from_slice(&matched.to_be_bytes());
    wire
}
pub fn priced_execution(
    reference: u64,
    shares: u32,
    matched: u64,
    price: u32,
    printable: u8,
) -> Vec<u8> {
    let mut wire = execute(reference, 1, shares, matched, 20);
    wire[0] = b'C';
    wire.push(printable);
    wire.extend_from_slice(&price.to_be_bytes());
    wire
}
pub fn trade(
    locate: u16,
    side: u8,
    shares: u32,
    price: u32,
    matched: u64,
    timestamp: u64,
) -> Vec<u8> {
    let stock = if locate == 1 {
        b"AAPL    "
    } else {
        b"MSFT    "
    };
    let mut wire = header(b'P', locate, timestamp);
    wire.extend_from_slice(&0u64.to_be_bytes());
    wire.push(side);
    wire.extend_from_slice(&shares.to_be_bytes());
    wire.extend_from_slice(stock);
    wire.extend_from_slice(&price.to_be_bytes());
    wire.extend_from_slice(&matched.to_be_bytes());
    wire
}
pub fn delete(reference: u64, locate: u16, timestamp: u64) -> Vec<u8> {
    let mut wire = header(b'D', locate, timestamp);
    wire.extend_from_slice(&reference.to_be_bytes());
    wire
}

pub fn through<C: ItchTradeClassifier>(
    adapter: &mut ItchMarketDataAdapter<C>,
    out: &mut Vec<RawEvent>,
    time: u64,
    sequence: u64,
) -> AdapterResult<usize> {
    let before = out.len();
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        adapter.poll_at(out, time)?;
        if adapter
            .service_status()
            .and_then(|status| status.last_sequence)
            .is_some_and(|last| last >= sequence)
        {
            return Ok(out.len() - before);
        }
        assert!(
            Instant::now() < deadline,
            "wire batch did not reach sequence {sequence}"
        );
        std::thread::yield_now();
    }
}
