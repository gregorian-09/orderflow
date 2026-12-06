//! Bounded synchronous WebSocket transport shared by live market-data adapters.
//!
//! Key declarations and helpers are `OUTBOUND_QUEUE_CAPACITY`, `INBOUND_QUEUE_CAPACITY`,
//! `MAX_MESSAGE_BYTES`, `MAX_OUTBOUND_MESSAGE_BYTES`, `CONNECT_TIMEOUT`, plus related private
//! support code. The file is grouped under `crates/of_adapters/src/websocket` beside
//! `websocket_close`, `websocket_policy`; the enclosing directory separates this responsibility
//! from adjacent module concerns.

use std::io;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use native_tls::{Certificate, Identity, TlsConnector};
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Request;
use tungstenite::protocol::{Message, WebSocket, WebSocketConfig};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{client_tls_with_config, Connector, Error as WebSocketError};

use crate::{AdapterError, AdapterResult, TlsFileConfig};

pub(crate) const OUTBOUND_QUEUE_CAPACITY: usize = 64;
pub(crate) const INBOUND_QUEUE_CAPACITY: usize = 16;
const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
pub(crate) const MAX_OUTBOUND_MESSAGE_BYTES: usize = MAX_MESSAGE_BYTES;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(15);
const READ_POLL_TIMEOUT: Duration = Duration::from_millis(10);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

type WebSocketStream = WebSocket<MaybeTlsStream<TcpStream>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WebSocketPayloadKind {
    Text,
    Binary,
}

impl WebSocketPayloadKind {
    fn default_path(self) -> &'static str {
        match self {
            Self::Text => "/ws",
            Self::Binary => "/",
        }
    }
}

#[derive(Debug)]
enum WebSocketPayload {
    Text(String),
    Binary(Vec<u8>),
}

impl WebSocketPayload {
    fn kind(&self) -> WebSocketPayloadKind {
        match self {
            Self::Text(_) => WebSocketPayloadKind::Text,
            Self::Binary(_) => WebSocketPayloadKind::Binary,
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Text(text) => text.len(),
            Self::Binary(bytes) => bytes.len(),
        }
    }

    fn into_message(self) -> Message {
        match self {
            Self::Text(text) => Message::text(text),
            Self::Binary(bytes) => Message::binary(bytes),
        }
    }
}

#[derive(Debug)]
struct WebSocketConnection {
    endpoint: String,
    connected: bool,
    payload_kind: Option<WebSocketPayloadKind>,
    connection_state: Option<Arc<AtomicBool>>,
    socket_interrupt: Mutex<Option<TcpStream>>,
    outbound_tx: Option<SyncSender<WebSocketPayload>>,
    inbound_rx: Option<Receiver<WebSocketPayload>>,
    #[cfg(all(test, any(feature = "binance", feature = "rithmic")))]
    inbound_tx: Option<SyncSender<WebSocketPayload>>,
    workers: Mutex<Vec<JoinHandle<()>>>,
}

impl WebSocketConnection {
    pub(crate) fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            connected: false,
            payload_kind: None,
            connection_state: None,
            socket_interrupt: Mutex::new(None),
            outbound_tx: None,
            inbound_rx: None,
            #[cfg(all(test, any(feature = "binance", feature = "rithmic")))]
            inbound_tx: None,
            workers: Mutex::new(Vec::new()),
        }
    }

    fn connect(&mut self, provider: &str, payload_kind: WebSocketPayloadKind) -> AdapterResult<()> {
        self.stop_workers();

        let mut request = self
            .endpoint
            .as_str()
            .into_client_request()
            .map_err(|_| AdapterError::NotConfigured("invalid websocket endpoint URI"))?;
        preserve_default_path(&self.endpoint, &mut request, payload_kind.default_path())?;
        let uri = request.uri();
        let scheme = uri.scheme_str().ok_or(AdapterError::NotConfigured(
            "websocket endpoint has no scheme",
        ))?;
        let (secure, default_port) = match scheme {
            "ws" => (false, 80),
            "wss" => (true, 443),
            _ => {
                return Err(AdapterError::NotConfigured(
                    "websocket endpoint must use ws:// or wss://",
                ));
            }
        };
        let uri_host = uri.host().ok_or(AdapterError::NotConfigured(
            "websocket endpoint has no host",
        ))?;
        let host = uri_host
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
            .unwrap_or(uri_host);
        let port = uri.port_u16().unwrap_or(default_port);

        #[cfg(all(test, any(feature = "binance", feature = "rithmic", feature = "cqg")))]
        if host == "test.live" {
            return self.connect_test_transport(payload_kind);
        }

        let stream = connect_tcp(host, port).map_err(|error| {
            AdapterError::Other(format!("{provider} websocket TCP connect failed: {error}"))
        })?;
        stream
            .set_nodelay(true)
            .map_err(|error| AdapterError::Other(format!("TCP_NODELAY setup failed: {error}")))?;
        stream
            .set_read_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|error| {
                AdapterError::Other(format!("websocket read timeout setup failed: {error}"))
            })?;
        stream
            .set_write_timeout(Some(HANDSHAKE_TIMEOUT))
            .map_err(|error| {
                AdapterError::Other(format!("websocket write timeout setup failed: {error}"))
            })?;
        let timeout_handle = stream.try_clone().map_err(|error| {
            AdapterError::Other(format!("websocket timeout handle failed: {error}"))
        })?;

        let connector = if secure {
            Connector::NativeTls(build_tls_connector(provider)?)
        } else {
            Connector::Plain
        };
        let config = WebSocketConfig::default()
            .read_buffer_size(16 * 1024)
            .write_buffer_size(0)
            .max_write_buffer_size(MAX_MESSAGE_BYTES + 16 * 1024)
            .max_message_size(Some(MAX_MESSAGE_BYTES))
            .max_frame_size(Some(MAX_MESSAGE_BYTES));
        let (socket, _) = client_tls_with_config(request, stream, Some(config), Some(connector))
            .map_err(|_| {
                AdapterError::Other(format!(
                    "{provider} websocket handshake failed; verify the TLS trust, endpoint, and server response"
                ))
            })?;

        timeout_handle
            .set_read_timeout(Some(READ_POLL_TIMEOUT))
            .map_err(|error| {
                AdapterError::Other(format!("websocket poll timeout setup failed: {error}"))
            })?;
        timeout_handle
            .set_write_timeout(Some(WRITE_TIMEOUT))
            .map_err(|error| {
                AdapterError::Other(format!("websocket write timeout setup failed: {error}"))
            })?;

        let (outbound_tx, outbound_rx) = mpsc::sync_channel(OUTBOUND_QUEUE_CAPACITY);
        let (inbound_tx, inbound_rx) = mpsc::sync_channel(INBOUND_QUEUE_CAPACITY);
        let connection_state = Arc::new(AtomicBool::new(true));
        let workers = spawn_websocket_workers(
            socket,
            outbound_rx,
            inbound_tx,
            connection_state.clone(),
            payload_kind,
        );

        self.connected = true;
        self.payload_kind = Some(payload_kind);
        self.connection_state = Some(connection_state);
        *self
            .socket_interrupt
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(timeout_handle);
        self.outbound_tx = Some(outbound_tx);
        self.inbound_rx = Some(inbound_rx);
        *self
            .workers
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = workers;
        Ok(())
    }

    fn send(&mut self, provider: &str, payload: WebSocketPayload) -> AdapterResult<()> {
        if !self.is_connected() {
            return Err(AdapterError::Disconnected);
        }
        if Some(payload.kind()) != self.payload_kind {
            return Err(AdapterError::NotConfigured(
                "websocket payload kind does not match the connection",
            ));
        }
        if payload.len() > MAX_OUTBOUND_MESSAGE_BYTES {
            return Err(AdapterError::Other(format!(
                "{provider} websocket outbound message exceeds the {} byte limit",
                MAX_OUTBOUND_MESSAGE_BYTES
            )));
        }
        let tx = self
            .outbound_tx
            .as_ref()
            .ok_or(AdapterError::Disconnected)?;
        tx.try_send(payload).map_err(|error| match error {
            TrySendError::Full(_) => AdapterError::Other(format!(
                "{provider} websocket outbound control queue is full"
            )),
            TrySendError::Disconnected(_) => AdapterError::Disconnected,
        })
    }

    fn recv(&mut self) -> AdapterResult<Option<WebSocketPayload>> {
        let rx = self.inbound_rx.as_ref().ok_or(AdapterError::Disconnected)?;
        match rx.try_recv() {
            Ok(message) => Ok(Some(message)),
            Err(TryRecvError::Empty) if self.is_connected() => Ok(None),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => {
                self.connected = false;
                Err(AdapterError::Disconnected)
            }
        }
    }

    pub(crate) fn is_connected(&self) -> bool {
        self.connection_state
            .as_ref()
            .map_or(self.connected, |state| state.load(Ordering::Acquire))
    }

    #[cfg(all(test, any(feature = "binance", feature = "rithmic")))]
    pub(crate) fn inject_text(&mut self, text: &str) {
        if let Some(tx) = &self.inbound_tx {
            let _ = tx.try_send(WebSocketPayload::Text(text.to_string()));
        }
    }

    #[cfg(all(test, any(feature = "binance", feature = "rithmic")))]
    pub(crate) fn force_disconnect(&mut self) {
        self.connected = false;
        if let Some(state) = &self.connection_state {
            state.store(false, Ordering::Release);
        }
    }

    #[cfg(all(test, any(feature = "binance", feature = "rithmic", feature = "cqg")))]
    fn connect_test_transport(&mut self, payload_kind: WebSocketPayloadKind) -> AdapterResult<()> {
        let (outbound_tx, outbound_rx) = mpsc::sync_channel(OUTBOUND_QUEUE_CAPACITY);
        let (_inbound_tx, inbound_rx) = mpsc::sync_channel(INBOUND_QUEUE_CAPACITY);
        let worker = thread::spawn(move || while outbound_rx.recv().is_ok() {});

        self.connected = true;
        self.payload_kind = Some(payload_kind);
        self.connection_state = None;
        *self
            .socket_interrupt
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.outbound_tx = Some(outbound_tx);
        self.inbound_rx = Some(inbound_rx);
        #[cfg(all(test, any(feature = "binance", feature = "rithmic")))]
        {
            self.inbound_tx = Some(_inbound_tx);
        }
        self.workers
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(worker);
        Ok(())
    }

    fn stop_workers(&mut self) {
        if let Some(state) = self.connection_state.take() {
            state.store(false, Ordering::Release);
        }
        self.connected = false;
        self.payload_kind = None;
        let interrupt = self
            .socket_interrupt
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(stream) = interrupt {
            let _ = stream.shutdown(Shutdown::Both);
        }
        self.outbound_tx.take();
        self.inbound_rx.take();
        #[cfg(all(test, any(feature = "binance", feature = "rithmic")))]
        self.inbound_tx.take();
        let workers = self
            .workers
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for worker in workers.drain(..) {
            let _ = worker.join();
        }
    }
}

impl Drop for WebSocketConnection {
    fn drop(&mut self) {
        self.stop_workers();
    }
}

#[cfg(any(feature = "binance", feature = "rithmic"))]
#[derive(Debug)]
pub(crate) struct TextWebSocket(WebSocketConnection);

#[cfg(any(feature = "binance", feature = "rithmic"))]
impl TextWebSocket {
    pub(crate) fn new(endpoint: String) -> Self {
        Self(WebSocketConnection::new(endpoint))
    }

    pub(crate) fn connect(&mut self, provider: &str) -> AdapterResult<()> {
        self.0.connect(provider, WebSocketPayloadKind::Text)
    }

    pub(crate) fn send_text(&mut self, provider: &str, text: String) -> AdapterResult<()> {
        self.0.send(provider, WebSocketPayload::Text(text))
    }

    pub(crate) fn recv_text(&mut self) -> AdapterResult<Option<String>> {
        match self.0.recv()? {
            Some(WebSocketPayload::Text(text)) => Ok(Some(text)),
            Some(WebSocketPayload::Binary(_)) => {
                self.0.stop_workers();
                Err(AdapterError::Other(
                    "text websocket received a binary data message".to_string(),
                ))
            }
            None => Ok(None),
        }
    }

    pub(crate) fn is_connected(&self) -> bool {
        self.0.is_connected()
    }

    #[cfg(test)]
    pub(crate) fn inject_text(&mut self, text: &str) {
        self.0.inject_text(text);
    }

    #[cfg(test)]
    pub(crate) fn force_disconnect(&mut self) {
        self.0.force_disconnect();
    }
}

#[cfg(feature = "cqg")]
#[derive(Debug)]
pub(crate) struct BinaryWebSocket(WebSocketConnection);

#[cfg(feature = "cqg")]
impl BinaryWebSocket {
    pub(crate) fn new(endpoint: String) -> Self {
        Self(WebSocketConnection::new(endpoint))
    }

    pub(crate) fn connect(&mut self, provider: &str) -> AdapterResult<()> {
        self.0.connect(provider, WebSocketPayloadKind::Binary)
    }

    pub(crate) fn send_binary(&mut self, provider: &str, bytes: Vec<u8>) -> AdapterResult<()> {
        self.0.send(provider, WebSocketPayload::Binary(bytes))
    }

    pub(crate) fn recv_binary(&mut self) -> AdapterResult<Option<Vec<u8>>> {
        match self.0.recv()? {
            Some(WebSocketPayload::Binary(bytes)) => Ok(Some(bytes)),
            Some(WebSocketPayload::Text(_)) => {
                self.0.stop_workers();
                Err(AdapterError::Other(
                    "binary websocket received a text data message".to_string(),
                ))
            }
            None => Ok(None),
        }
    }

    pub(crate) fn is_connected(&self) -> bool {
        self.0.is_connected()
    }
}

fn connect_tcp(host: &str, port: u16) -> io::Result<TcpStream> {
    let mut last_error = None;
    let mut found_address = false;
    for address in (host, port).to_socket_addrs()? {
        found_address = true;
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = Some(error),
        }
    }
    if found_address {
        Err(last_error.unwrap_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "no websocket address connected",
            )
        }))
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "websocket hostname resolved to no addresses",
        ))
    }
}

fn preserve_default_path(
    endpoint: &str,
    request: &mut Request,
    default_path: &str,
) -> AdapterResult<()> {
    let (_, remainder) = endpoint
        .split_once("://")
        .ok_or(AdapterError::NotConfigured(
            "invalid websocket endpoint URI",
        ))?;
    let authority_end = remainder.find(['/', '?', '#']).unwrap_or(remainder.len());
    if remainder.as_bytes().get(authority_end) == Some(&b'/') {
        return Ok(());
    }

    let uri = request.uri();
    let scheme = uri.scheme_str().ok_or(AdapterError::NotConfigured(
        "websocket endpoint has no scheme",
    ))?;
    let authority = uri.authority().ok_or(AdapterError::NotConfigured(
        "websocket endpoint has no host",
    ))?;
    let query = uri
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    let compatible_uri = format!("{scheme}://{authority}{default_path}{query}");
    *request.uri_mut() = compatible_uri
        .parse()
        .map_err(|_| AdapterError::NotConfigured("invalid websocket endpoint URI"))?;
    Ok(())
}

fn build_tls_connector(provider: &str) -> AdapterResult<TlsConnector> {
    let config = TlsFileConfig::from_env(provider)?;
    let mut builder = TlsConnector::builder();

    if let Some(path) = config.ca_file {
        let pem = std::fs::read(&path)
            .map_err(|_| AdapterError::Other("could not read configured TLS CA file".into()))?;
        let certificates = Certificate::stack_from_pem(&pem)
            .map_err(|_| AdapterError::Other("configured TLS CA file is not valid PEM".into()))?;
        if certificates.is_empty() {
            return Err(AdapterError::Other(
                "configured TLS CA file contains no certificates".into(),
            ));
        }
        builder.disable_built_in_roots(true);
        for certificate in certificates {
            builder.add_root_certificate(certificate);
        }
    }

    match (config.client_cert_file, config.client_key_file) {
        (Some(certificate_path), Some(key_path)) => {
            let mut certificate_chain = std::fs::read(&certificate_path).map_err(|_| {
                AdapterError::Other("could not read configured TLS client certificate".into())
            })?;
            if let Some(chain_path) = config.client_chain_file {
                certificate_chain.push(b'\n');
                certificate_chain.extend(std::fs::read(chain_path).map_err(|_| {
                    AdapterError::Other("could not read configured TLS client chain".into())
                })?);
            }
            let mut command = Command::new("openssl");
            command
                .arg("pkey")
                .arg("-in")
                .arg(key_path)
                .arg("-outform")
                .arg("PEM")
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            if let Some(password_env) = config.client_key_password_env {
                command.arg("-passin").arg(format!("env:{password_env}"));
            }
            let output = command.output().map_err(|_| {
                AdapterError::Other(
                    "OpenSSL is required to load the configured TLS client key".into(),
                )
            })?;
            if !output.status.success() {
                return Err(AdapterError::Other(
                    "OpenSSL could not load the configured TLS client key".into(),
                ));
            }
            let mut private_key = output.stdout;
            let identity_result = Identity::from_pkcs8(&certificate_chain, &private_key);
            private_key.fill(0);
            let identity = identity_result.map_err(|_| {
                AdapterError::Other(
                    "configured TLS client certificate and key must form a valid PKCS#8 identity"
                        .into(),
                )
            })?;
            builder.identity(identity);
        }
        (None, None) if config.client_chain_file.is_none() => {}
        _ => {
            return Err(AdapterError::NotConfigured(
                "TLS client chain requires both client certificate and private key",
            ));
        }
    }

    builder
        .build()
        .map_err(|_| AdapterError::Other("could not construct the configured TLS connector".into()))
}

fn spawn_websocket_workers(
    socket: WebSocketStream,
    outbound_rx: Receiver<WebSocketPayload>,
    inbound_tx: SyncSender<WebSocketPayload>,
    connection_state: Arc<AtomicBool>,
    payload_kind: WebSocketPayloadKind,
) -> Vec<JoinHandle<()>> {
    let socket = Arc::new(Mutex::new(socket));
    let writer_socket = socket.clone();
    let writer_state = connection_state.clone();
    let writer_pending = Arc::new(AtomicBool::new(false));
    let writer_pending_flag = writer_pending.clone();
    let writer = thread::spawn(move || loop {
        if !writer_state.load(Ordering::Acquire) {
            break;
        }
        let message = match outbound_rx.recv_timeout(READ_POLL_TIMEOUT) {
            Ok(message) => message,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        writer_pending_flag.store(true, Ordering::Release);
        let result = writer_socket
            .lock()
            .map_err(|_| ())
            .and_then(|mut socket| socket.send(message.into_message()).map_err(|_| ()));
        writer_pending_flag.store(false, Ordering::Release);
        if result.is_err() {
            writer_state.store(false, Ordering::Release);
            break;
        }
    });

    let reader_state = connection_state;
    let reader = thread::spawn(move || loop {
        if !reader_state.load(Ordering::Acquire) {
            break;
        }
        // A live stream must not starve queued subscription or heartbeat writes.
        if writer_pending.load(Ordering::Acquire) {
            thread::sleep(Duration::from_micros(100));
            continue;
        }
        let mut socket = match socket.lock() {
            Ok(socket) => socket,
            Err(_) => {
                reader_state.store(false, Ordering::Release);
                break;
            }
        };
        match socket.read() {
            Ok(Message::Text(message)) if payload_kind == WebSocketPayloadKind::Text => {
                if inbound_tx
                    .try_send(WebSocketPayload::Text(message.to_string()))
                    .is_err()
                {
                    reader_state.store(false, Ordering::Release);
                    break;
                }
            }
            Ok(Message::Binary(message)) if payload_kind == WebSocketPayloadKind::Binary => {
                if inbound_tx
                    .try_send(WebSocketPayload::Binary(message.to_vec()))
                    .is_err()
                {
                    reader_state.store(false, Ordering::Release);
                    break;
                }
            }
            Ok(Message::Text(_) | Message::Binary(_)) => {
                reader_state.store(false, Ordering::Release);
                break;
            }
            Ok(Message::Ping(_)) => {
                if socket.flush().is_err() {
                    reader_state.store(false, Ordering::Release);
                    break;
                }
            }
            Ok(Message::Close(_)) => {
                let _ = socket.flush();
                reader_state.store(false, Ordering::Release);
                break;
            }
            Ok(Message::Pong(_) | Message::Frame(_)) => {}
            Err(WebSocketError::Io(error))
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(_) => {
                reader_state.store(false, Ordering::Release);
                break;
            }
        }
    });

    vec![writer, reader]
}

#[cfg(all(test, any(feature = "binance", feature = "rithmic", feature = "cqg")))]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Instant;
    use tungstenite::accept;
    use tungstenite::client::IntoClientRequest;

    fn local_endpoint(listener: &TcpListener) -> String {
        format!("ws://{}/stream", listener.local_addr().unwrap())
    }

    #[test]
    fn endpoint_without_path_keeps_legacy_ws_default_and_query() {
        let mut request = "wss://feed.example.test?token=redacted"
            .into_client_request()
            .unwrap();
        preserve_default_path(
            "wss://feed.example.test?token=redacted",
            &mut request,
            "/ws",
        )
        .unwrap();
        assert_eq!(
            request.uri().path_and_query().unwrap().as_str(),
            "/ws?token=redacted"
        );
    }

    #[test]
    fn endpoint_with_explicit_path_is_unchanged() {
        let mut request = "ws://feed.example.test/custom?stream=trades"
            .into_client_request()
            .unwrap();
        preserve_default_path(
            "ws://feed.example.test/custom?stream=trades",
            &mut request,
            "/ws",
        )
        .unwrap();
        assert_eq!(
            request.uri().path_and_query().unwrap().as_str(),
            "/custom?stream=trades"
        );
    }

    #[test]
    fn pathless_binary_endpoint_keeps_cqg_root_path_and_query() {
        let mut request = "wss://feed.example.test?token=redacted"
            .into_client_request()
            .unwrap();
        preserve_default_path("wss://feed.example.test?token=redacted", &mut request, "/").unwrap();
        assert_eq!(
            request.uri().path_and_query().unwrap().as_str(),
            "/?token=redacted"
        );
    }

    #[test]
    fn payload_kind_selects_its_legacy_default_path() {
        assert_eq!(WebSocketPayloadKind::Text.default_path(), "/ws");
        assert_eq!(WebSocketPayloadKind::Binary.default_path(), "/");
    }

    #[test]
    fn websocket_connection_preserves_unwind_safety_auto_traits() {
        fn assert_traits<T: std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}

        assert_traits::<WebSocketConnection>();
    }

    #[test]
    #[cfg(any(feature = "binance", feature = "rithmic"))]
    fn mock_worker_preserves_text_contract() {
        let mut ws = TextWebSocket::new("ws://test.live/ws".to_string());
        ws.connect("test").unwrap();
        assert!(ws.is_connected());
        ws.inject_text("hello");
        assert_eq!(ws.recv_text().unwrap().as_deref(), Some("hello"));
        assert!(ws
            .send_text("test", "x".repeat(MAX_OUTBOUND_MESSAGE_BYTES))
            .is_ok());
        assert!(ws
            .send_text("test", "x".repeat(MAX_OUTBOUND_MESSAGE_BYTES + 1))
            .is_err());
        ws.force_disconnect();
        assert!(!ws.is_connected());
        assert!(matches!(ws.recv_text(), Err(AdapterError::Disconnected)));
    }

    #[test]
    fn binary_payload_obeys_its_outbound_byte_limit() {
        let mut connection = WebSocketConnection::new("ws://test.live/ws".to_string());
        connection
            .connect("test", WebSocketPayloadKind::Binary)
            .unwrap();

        assert!(connection
            .send(
                "test",
                WebSocketPayload::Binary(vec![0; MAX_OUTBOUND_MESSAGE_BYTES])
            )
            .is_ok());
        assert!(connection
            .send(
                "test",
                WebSocketPayload::Binary(vec![0; MAX_OUTBOUND_MESSAGE_BYTES + 1])
            )
            .is_err());
    }

    #[test]
    fn text_payload_retains_the_existing_one_mebibyte_limit() {
        let mut connection = WebSocketConnection::new("ws://test.live/ws".to_string());
        connection
            .connect("test", WebSocketPayloadKind::Text)
            .unwrap();

        assert!(connection
            .send(
                "test",
                WebSocketPayload::Text("x".repeat(MAX_OUTBOUND_MESSAGE_BYTES))
            )
            .is_ok());
        assert!(connection
            .send(
                "test",
                WebSocketPayload::Text("x".repeat(MAX_OUTBOUND_MESSAGE_BYTES + 1))
            )
            .is_err());
    }

    #[test]
    fn live_client_validates_handshake_and_uses_standard_masked_frames() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = local_endpoint(&listener);
        let (received_tx, received_rx) = mpsc::sync_channel(1);
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = accept(stream).unwrap();
            socket
                .send(Message::binary(b"market-data".to_vec()))
                .unwrap();
            assert_eq!(
                socket.read().unwrap(),
                Message::binary(b"subscribe".to_vec())
            );
            assert_eq!(
                socket.read().unwrap(),
                Message::binary(b"received-market-data".to_vec())
            );
            received_tx.send(()).unwrap();
        });

        let mut client = WebSocketConnection::new(endpoint);
        client
            .connect("test", WebSocketPayloadKind::Binary)
            .unwrap();
        client
            .send("test", WebSocketPayload::Binary(b"subscribe".to_vec()))
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        let message = loop {
            match client.recv() {
                Ok(Some(WebSocketPayload::Binary(message))) => break message,
                Ok(None) if Instant::now() < deadline => thread::yield_now(),
                other => panic!("unexpected websocket result: {other:?}"),
            }
        };
        assert_eq!(message, b"market-data");
        client
            .send(
                "test",
                WebSocketPayload::Binary(b"received-market-data".to_vec()),
            )
            .unwrap();
        received_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("server should receive the queued subscription");
        drop(client);
        server.join().unwrap();
    }

    #[test]
    fn invalid_server_accept_header_is_rejected() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = local_endpoint(&listener);
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut byte = [0u8; 1];
            while !request.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
                assert!(request.len() < 8192);
            }
            stream
                .write_all(
                    b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: invalid\r\n\r\n",
                )
                .unwrap();
        });

        let mut client = WebSocketConnection::new(endpoint);
        assert!(client
            .connect("test", WebSocketPayloadKind::Binary)
            .is_err());
        server.join().unwrap();
    }

    #[test]
    fn inbound_overload_disconnects_without_silently_dropping_and_continuing() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = local_endpoint(&listener);
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = accept(stream).unwrap();
            for _ in 0..(INBOUND_QUEUE_CAPACITY + 2) {
                if socket.send(Message::binary(b"x".to_vec())).is_err() {
                    break;
                }
            }
        });

        let mut client = WebSocketConnection::new(endpoint);
        client
            .connect("test", WebSocketPayloadKind::Binary)
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        while client.is_connected() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(1));
        }
        assert!(!client.is_connected());
        let mut received = 0;
        while matches!(client.recv(), Ok(Some(_))) {
            received += 1;
        }
        assert_eq!(received, INBOUND_QUEUE_CAPACITY);
        assert!(matches!(client.recv(), Err(AdapterError::Disconnected)));
        server.join().unwrap();
    }
}
