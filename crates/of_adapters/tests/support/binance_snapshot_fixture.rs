//! Bounded local HTTP and controllable WebSocket servers for snapshot service journeys.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `cme`, `itch`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_adapters::{
    binance::{BinanceSnapshotAdapter, BinanceSnapshotPolicy},
    transport::HttpEndpoint,
    AdapterConfig, MarketDataAdapter, ProviderKind, RawEvent, SubscribeReq,
};
use of_core::SymbolId;
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub(super) fn symbol(name: &str) -> SymbolId {
    SymbolId {
        venue: "BINANCE".into(),
        symbol: name.into(),
    }
}
pub(super) fn snapshot(sequence: u64) -> String {
    format!(r#"{{"lastUpdateId":{sequence},"bids":[["99","1"]],"asks":[["101","1"]]}}"#)
}
pub(super) fn delta(name: &str, sequence: u64) -> String {
    format!(
        r#"{{"e":"depthUpdate","s":"{name}","E":1,"U":{sequence},"u":{sequence},"b":[["99","{sequence}"]],"a":[]}}"#
    )
}
pub(super) fn policy() -> BinanceSnapshotPolicy {
    BinanceSnapshotPolicy::new(16, 4096, 64, 128, 32_768, 4)
        .unwrap()
        .with_timing(
            Duration::from_secs(2),
            Duration::from_secs(8),
            Duration::from_millis(5),
            4,
        )
        .unwrap()
}
pub(super) fn accept(listener: &TcpListener, stop: &AtomicBool) -> Option<TcpStream> {
    listener.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if stop.load(Ordering::Acquire) {
            return None;
        }
        match listener.accept() {
            Ok((socket, _)) => {
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                socket
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                return Some(socket);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < deadline, "client did not connect");
                thread::sleep(Duration::from_millis(1));
            }
            Err(error) => panic!("accept: {error}"),
        }
    }
}
pub(super) fn request(socket: &mut impl Read) -> std::io::Result<String> {
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        socket.read_exact(&mut byte)?;
        bytes.push(byte[0]);
        assert!(bytes.len() < 8192);
    }
    Ok(String::from_utf8(bytes).unwrap())
}
pub(super) enum Reply {
    Response(u16, String, &'static str),
    Probe(mpsc::Sender<()>),
}
pub(super) struct Http {
    address: SocketAddr,
    pub(super) seen: mpsc::Receiver<String>,
    pub(super) reply: Option<mpsc::SyncSender<Reply>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Http {
    pub(super) fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let (seen_tx, seen) = mpsc::channel();
        let (reply, replies) = mpsc::sync_channel(1);
        let thread = thread::spawn(move || {
            while let Some(mut socket) = accept(&listener, &stopped) {
                let wire = match request(&mut socket) {
                    Ok(wire) => wire,
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::ConnectionReset
                        ) =>
                    {
                        continue
                    }
                    Err(error) => panic!("HTTP request did not complete: {error}"),
                };
                if seen_tx.send(wire).is_err() {
                    break;
                }
                match replies.recv_timeout(Duration::from_secs(10)) {
                    Ok(Reply::Response(code, body, headers)) => {
                        let wire = format!("HTTP/1.1 {code} Response\r\nContent-Length: {}\r\n{headers}Connection: close\r\n\r\n{body}", body.len());
                        let _ = socket.write_all(wire.as_bytes());
                    }
                    Ok(Reply::Probe(done)) => {
                        match socket.read(&mut [0]) {
                            Ok(0) => {}
                            Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => {}
                            result => {
                                panic!("cancelled client retained its HTTP socket: {result:?}")
                            }
                        }
                        let _ = done.send(());
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(error) => panic!("test did not supply HTTP reply: {error}"),
                }
            }
        });
        Self {
            address,
            seen,
            reply: Some(reply),
            stop,
            thread: Some(thread),
        }
    }
    pub(super) fn endpoint(&self) -> HttpEndpoint {
        HttpEndpoint::http(self.address, "localhost", self.address.port()).unwrap()
    }
    pub(super) fn respond(&self, code: u16, body: String, headers: &'static str) {
        self.reply
            .as_ref()
            .unwrap()
            .send(Reply::Response(code, body, headers))
            .unwrap();
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.reply.take();
        self.thread.take().unwrap().join().unwrap();
    }
}
pub(super) struct Ws {
    endpoint: String,
    send: Option<mpsc::Sender<Vec<String>>>,
    thread: Option<JoinHandle<()>>,
}
impl Ws {
    pub(super) fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("ws://{}", listener.local_addr().unwrap());
        let (send, commands) = mpsc::channel::<Vec<String>>();
        let thread = thread::spawn(move || {
            let socket = accept(&listener, &AtomicBool::new(false)).unwrap();
            let mut ws = tungstenite::accept(socket).unwrap();
            assert!(ws.read().unwrap().is_text()); // Initial subscription control.
            while let Ok(messages) = commands.recv_timeout(Duration::from_secs(10)) {
                for message in messages {
                    if ws.send(tungstenite::Message::text(message)).is_err() {
                        return;
                    }
                }
            }
        });
        Self {
            endpoint,
            send: Some(send),
            thread: Some(thread),
        }
    }
    pub(super) fn messages(&self, messages: Vec<String>) {
        self.send.as_ref().unwrap().send(messages).unwrap();
    }
}
impl Drop for Ws {
    fn drop(&mut self) {
        self.send.take();
        self.thread.take().unwrap().join().unwrap();
    }
}
pub(super) fn service(
    ws: &Ws,
    endpoint: HttpEndpoint,
    policy: BinanceSnapshotPolicy,
) -> BinanceSnapshotAdapter {
    let config = AdapterConfig {
        provider: ProviderKind::Binance,
        endpoint: Some(ws.endpoint.clone()),
        credentials: None,
        app_name: None,
    };
    let mut service = BinanceSnapshotAdapter::from_config(&config, endpoint, policy).unwrap();
    service.connect().unwrap();
    service
        .subscribe(SubscribeReq {
            symbol: symbol("BTCUSDT"),
            depth_levels: 1,
        })
        .unwrap();
    service
}
pub(super) fn drive(
    service: &mut BinanceSnapshotAdapter,
    output: &mut Vec<RawEvent>,
    mut until: impl FnMut(&BinanceSnapshotAdapter) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        service.poll(output).unwrap();
        if until(service) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "service did not reach expected state: {service:?}"
        );
        thread::sleep(Duration::from_millis(1));
    }
}
pub(super) fn next_request(
    http: &Http,
    service: &mut BinanceSnapshotAdapter,
    output: &mut Vec<RawEvent>,
) -> String {
    let mut wire = None;
    drive(service, output, |_| {
        wire = http.seen.try_recv().ok();
        wire.is_some()
    });
    wire.unwrap()
}
