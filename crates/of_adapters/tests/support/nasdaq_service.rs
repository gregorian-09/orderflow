//! Controlled local SoupBinTCP snapshots and independent UDP endpoints.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `binance_snapshot_fixture`, `cme`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_adapters::{
    soupbintcp::{encode_soupbintcp_packet, SoupBinTcpPacketType as Kind},
    transport::{DatagramConfig, TransportCancellation},
    ItchGlimpseEndpoint, ItchRecoveryService, ItchServiceConfig, ItchServiceError,
    ItchServiceLimits, ItchServiceState,
};
use std::{
    collections::VecDeque,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, UdpSocket},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
pub const SESSION: &[u8; 10] = b"SESSION001";

pub enum Reply {
    Snapshot(u64, Vec<Vec<u8>>),
    WrongSession,
    Disconnect,
    PartialDisconnect,
    Split(u64, mpsc::Sender<()>, mpsc::Receiver<()>),
    Hold,
}
pub struct Server {
    pub address: SocketAddr,
    pub logins: mpsc::Receiver<Vec<u8>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}
impl Server {
    pub fn new(replies: Vec<Reply>) -> Self {
        Self::start(replies, false)
    }
    pub fn start(replies: Vec<Reply>, tls: bool) -> Self {
        #[cfg(feature = "transport-tls")]
        let acceptor = tls.then(|| {
            native_tls::TlsAcceptor::new(
                native_tls::Identity::from_pkcs12(include_bytes!("tls/server.p12"), "").unwrap(),
            )
            .unwrap()
        });
        #[cfg(not(feature = "transport-tls"))]
        assert!(!tls);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let (tx, logins) = mpsc::channel();
        let handle = thread::spawn(move || {
            let mut replies: VecDeque<_> = replies.into();
            while !stopping.load(Ordering::Acquire) {
                let (stream, _) = match listener.accept() {
                    Ok(pair) => pair,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::yield_now();
                        continue;
                    }
                    Err(e) => panic!("fixture accept: {e}"),
                };
                stream
                    .set_read_timeout(Some(Duration::from_millis(100)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                trait Connection: Read + Write {}
                impl<T: Read + Write> Connection for T {}
                #[cfg(feature = "transport-tls")]
                let mut stream: Box<dyn Connection> = if let Some(acceptor) = &acceptor {
                    match acceptor.accept(stream) {
                        Ok(stream) => Box::new(stream),
                        Err(_) => continue,
                    }
                } else {
                    Box::new(stream)
                };
                #[cfg(not(feature = "transport-tls"))]
                let mut stream: Box<dyn Connection> = Box::new(stream);
                let mut prefix = [0; 2];
                if stream.read_exact(&mut prefix).is_err() {
                    continue;
                }
                let mut login = vec![0; u16::from_be_bytes(prefix) as usize];
                if stream.read_exact(&mut login).is_err() {
                    continue;
                }
                if tx.send(login).is_err() {
                    break;
                }
                let reply = replies.pop_front().unwrap_or(Reply::Hold);
                match reply {
                    Reply::Disconnect => continue,
                    Reply::PartialDisconnect => {
                        stream.write_all(&[0]).unwrap();
                        continue;
                    }
                    Reply::Split(anchor, started, release) => {
                        let wire = snapshot_wire(anchor, vec![]);
                        stream.write_all(&wire[..1]).unwrap();
                        started.send(()).unwrap();
                        release.recv_timeout(Duration::from_secs(1)).unwrap();
                        stream.write_all(&wire[1..]).unwrap();
                    }
                    Reply::Hold => {
                        let mut byte = [0];
                        while !stopping.load(Ordering::Acquire) {
                            match stream.read(&mut byte) {
                                Ok(0) => break,
                                Ok(_) => {}
                                Err(e)
                                    if matches!(
                                        e.kind(),
                                        std::io::ErrorKind::WouldBlock
                                            | std::io::ErrorKind::TimedOut
                                    ) => {}
                                Err(_) => break,
                            }
                        }
                    }
                    Reply::WrongSession => {
                        let mut payload = b"OTHER00001".to_vec();
                        payload.extend_from_slice(b"00000000000000000001");
                        stream
                            .write_all(&frame(Kind::LoginAccepted, &payload))
                            .unwrap();
                    }
                    Reply::Snapshot(anchor, payloads) => {
                        let wire = snapshot_wire(anchor, payloads);
                        stream.write_all(&wire).unwrap();
                    }
                }
            }
        });
        Self {
            address,
            logins,
            stop,
            handle: Some(handle),
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.handle.take().unwrap().join().unwrap();
    }
}
fn snapshot_wire(anchor: u64, payloads: Vec<Vec<u8>>) -> Vec<u8> {
    let mut login = SESSION.to_vec();
    login.extend_from_slice(b"00000000000000000001");
    let mut wire = frame(Kind::LoginAccepted, &login);
    for payload in payloads {
        wire.extend_from_slice(&frame(Kind::SequencedData, &payload));
    }
    wire.extend_from_slice(&frame(
        Kind::SequencedData,
        format!("G{anchor:020}").as_bytes(),
    ));
    wire
}
fn frame(kind: Kind, payload: &[u8]) -> Vec<u8> {
    let mut wire = vec![0; payload.len() + 3];
    let n = encode_soupbintcp_packet(kind, payload, &mut wire).unwrap();
    wire.truncate(n);
    wire
}
pub fn limits() -> ItchServiceLimits {
    let mut limits = ItchServiceLimits::new(8, 16, 2048).unwrap();
    limits
        .set_timing(
            8,
            Duration::from_secs(2),
            Duration::from_millis(300),
            Duration::from_millis(5),
        )
        .unwrap();
    limits
}
pub struct Fixture {
    pub server: Server,
    pub live: UdpSocket,
    pub recovery: UdpSocket,
    pub service: ItchRecoveryService,
    pub cancellation: TransportCancellation,
}
impl Fixture {
    pub fn new(replies: Vec<Reply>, limits: ItchServiceLimits) -> Self {
        Self::build(Server::new(replies), limits, None)
    }
    pub fn build(
        server: Server,
        limits: ItchServiceLimits,
        tls: Option<of_adapters::transport::TransportTlsConfig>,
    ) -> Self {
        let live = UdpSocket::bind("127.0.0.1:0").unwrap();
        let recovery = UdpSocket::bind("127.0.0.1:0").unwrap();
        recovery.set_nonblocking(true).unwrap();
        let config = ItchServiceConfig::new(
            DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap(),
            live.local_addr().unwrap(),
            DatagramConfig::new("127.0.0.1:0".parse().unwrap(), 8192).unwrap(),
            recovery.local_addr().unwrap(),
            ItchGlimpseEndpoint::new(server.address, *SESSION, b"reader", b"secret", tls).unwrap(),
            limits,
        )
        .unwrap();
        let cancellation = TransportCancellation::default();
        let service = ItchRecoveryService::connect(config, cancellation.clone()).unwrap();
        Self {
            server,
            live,
            recovery,
            service,
            cancellation,
        }
    }
    pub fn send(&self, sequence: u64, payloads: &[&[u8]]) {
        let bytes = packet(SESSION, sequence, payloads);
        self.live
            .send_to(&bytes, self.service.live_address())
            .unwrap();
    }
    pub fn ready(&mut self) {
        until(&mut self.service, |s| {
            s.status().state == ItchServiceState::Live
        })
        .unwrap();
    }
    pub fn request(&mut self) -> (u64, u16) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut bytes = [0u8; 64];
        loop {
            self.service.poll().unwrap();
            match self.recovery.recv_from(&mut bytes) {
                Ok((20, address)) => {
                    assert_eq!(address, self.service.recovery_address());
                    assert_eq!(&bytes[..10], SESSION);
                    return (
                        u64::from_be_bytes(bytes[10..18].try_into().unwrap()),
                        u16::from_be_bytes(bytes[18..20].try_into().unwrap()),
                    );
                }
                Ok(other) => panic!("unexpected request: {other:?}"),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => panic!("fixture request: {e}"),
            }
            assert!(
                Instant::now() < deadline,
                "retransmission was not requested"
            );
            thread::yield_now();
        }
    }
}
pub fn packet(session: &[u8; 10], seq: u64, payloads: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![0; 8192];
    let n = of_adapters::moldupd64::encode_moldupd64_packet(session, seq, payloads, &mut bytes)
        .unwrap();
    bytes.truncate(n);
    bytes
}
pub fn until(
    service: &mut ItchRecoveryService,
    predicate: impl Fn(&ItchRecoveryService) -> bool,
) -> Result<(), ItchServiceError> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        service.poll()?;
        if predicate(service) {
            return Ok(());
        }
        assert!(
            Instant::now() < deadline,
            "service did not reach expected state: {:?}",
            service.status()
        );
        thread::yield_now();
    }
}
