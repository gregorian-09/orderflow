//! Bounded synchronous WebSocket transport shared by live text-stream adapters.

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

const OUTBOUND_QUEUE_CAPACITY: usize = 64;
const INBOUND_QUEUE_CAPACITY: usize = 16;
const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(15);
const READ_POLL_TIMEOUT: Duration = Duration::from_millis(10);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

type WebSocketStream = WebSocket<MaybeTlsStream<TcpStream>>;

#[derive(Debug)]
pub(crate) struct TextWebSocket {
    endpoint: String,
    connected: bool,
    connection_state: Option<Arc<AtomicBool>>,
    socket_interrupt: Mutex<Option<TcpStream>>,
    outbound_tx: Option<SyncSender<String>>,
    inbound_rx: Option<Receiver<String>>,
    #[cfg(test)]
    inbound_tx: Option<SyncSender<String>>,
    workers: Mutex<Vec<JoinHandle<()>>>,
}

impl TextWebSocket {
    pub(crate) fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            connected: false,
            connection_state: None,
            socket_interrupt: Mutex::new(None),
            outbound_tx: None,
            inbound_rx: None,
            #[cfg(test)]
            inbound_tx: None,
            workers: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn connect(&mut self, provider: &str) -> AdapterResult<()> {
        self.stop_workers();

        let mut request = self
            .endpoint
            .as_str()
            .into_client_request()
            .map_err(|_| AdapterError::NotConfigured("invalid websocket endpoint URI"))?;
        preserve_default_path(&self.endpoint, &mut request)?;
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

        #[cfg(test)]
        if host == "test.live" {
            return self.connect_test_transport();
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
        let workers =
            spawn_text_ws_workers(socket, outbound_rx, inbound_tx, connection_state.clone());

        self.connected = true;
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

    pub(crate) fn send_text(&mut self, provider: &str, text: String) -> AdapterResult<()> {
        if !self.is_connected() {
            return Err(AdapterError::Disconnected);
        }
        if text.len() > MAX_MESSAGE_BYTES {
            return Err(AdapterError::Other(format!(
                "{provider} websocket outbound message exceeds the 1 MiB limit"
            )));
        }
        let tx = self
            .outbound_tx
            .as_ref()
            .ok_or(AdapterError::Disconnected)?;
        tx.try_send(text).map_err(|error| match error {
            TrySendError::Full(_) => AdapterError::Other(format!(
                "{provider} websocket outbound control queue is full"
            )),
            TrySendError::Disconnected(_) => AdapterError::Disconnected,
        })
    }

    pub(crate) fn recv_text(&mut self) -> AdapterResult<Option<String>> {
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

    #[cfg(test)]
    pub(crate) fn inject_text(&mut self, text: &str) {
        if let Some(tx) = &self.inbound_tx {
            let _ = tx.try_send(text.to_string());
        }
    }

    #[cfg(test)]
    pub(crate) fn force_disconnect(&mut self) {
        self.connected = false;
        if let Some(state) = &self.connection_state {
            state.store(false, Ordering::Release);
        }
    }

    #[cfg(test)]
    fn connect_test_transport(&mut self) -> AdapterResult<()> {
        let (outbound_tx, outbound_rx) = mpsc::sync_channel(OUTBOUND_QUEUE_CAPACITY);
        let (inbound_tx, inbound_rx) = mpsc::sync_channel(INBOUND_QUEUE_CAPACITY);
        let worker = thread::spawn(move || while outbound_rx.recv().is_ok() {});

        self.connected = true;
        self.connection_state = None;
        *self
            .socket_interrupt
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.outbound_tx = Some(outbound_tx);
        self.inbound_rx = Some(inbound_rx);
        self.inbound_tx = Some(inbound_tx);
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
        #[cfg(test)]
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

impl Drop for TextWebSocket {
    fn drop(&mut self) {
        self.stop_workers();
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

fn preserve_default_path(endpoint: &str, request: &mut Request) -> AdapterResult<()> {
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
    let compatible_uri = format!("{scheme}://{authority}/ws{query}");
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

fn spawn_text_ws_workers(
    socket: WebSocketStream,
    outbound_rx: Receiver<String>,
    inbound_tx: SyncSender<String>,
    connection_state: Arc<AtomicBool>,
) -> Vec<JoinHandle<()>> {
    let socket = Arc::new(Mutex::new(socket));
    let writer_socket = socket.clone();
    let writer_state = connection_state.clone();
    let writer = thread::spawn(move || loop {
        if !writer_state.load(Ordering::Acquire) {
            break;
        }
        let message = match outbound_rx.recv_timeout(READ_POLL_TIMEOUT) {
            Ok(message) => message,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let result = writer_socket
            .lock()
            .map_err(|_| ())
            .and_then(|mut socket| socket.send(Message::text(message)).map_err(|_| ()));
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
        let result = match socket.lock() {
            Ok(mut socket) => socket.read(),
            Err(_) => {
                reader_state.store(false, Ordering::Release);
                break;
            }
        };
        match result {
            Ok(Message::Text(message)) => {
                if inbound_tx.try_send(message.to_string()).is_err() {
                    reader_state.store(false, Ordering::Release);
                    break;
                }
            }
            Ok(Message::Ping(_)) => {
                let flush_result = socket
                    .lock()
                    .map_err(|_| ())
                    .and_then(|mut socket| socket.flush().map_err(|_| ()));
                if flush_result.is_err() {
                    reader_state.store(false, Ordering::Release);
                    break;
                }
            }
            Ok(Message::Close(_)) => {
                if let Ok(mut socket) = socket.lock() {
                    let _ = socket.flush();
                }
                reader_state.store(false, Ordering::Release);
                break;
            }
            Ok(Message::Binary(_) | Message::Pong(_) | Message::Frame(_)) => {}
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

#[cfg(test)]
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
        preserve_default_path("wss://feed.example.test?token=redacted", &mut request).unwrap();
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
        preserve_default_path("ws://feed.example.test/custom?stream=trades", &mut request).unwrap();
        assert_eq!(
            request.uri().path_and_query().unwrap().as_str(),
            "/custom?stream=trades"
        );
    }

    #[test]
    fn text_websocket_preserves_unwind_safety_auto_traits() {
        fn assert_traits<T: std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}

        assert_traits::<TextWebSocket>();
    }

    #[test]
    fn mock_worker_preserves_text_contract() {
        let mut ws = TextWebSocket::new("ws://test.live/ws".to_string());
        ws.connect("test").unwrap();
        assert!(ws.is_connected());
        ws.inject_text("hello");
        assert_eq!(ws.recv_text().unwrap().as_deref(), Some("hello"));
        assert!(ws
            .send_text("test", "x".repeat(MAX_MESSAGE_BYTES + 1))
            .is_err());
        ws.force_disconnect();
        assert!(!ws.is_connected());
        assert!(matches!(ws.recv_text(), Err(AdapterError::Disconnected)));
    }

    #[test]
    fn live_client_validates_handshake_and_uses_standard_masked_frames() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = local_endpoint(&listener);
        let (received_tx, received_rx) = mpsc::sync_channel(1);
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = accept(stream).unwrap();
            socket.send(Message::text("market-data")).unwrap();
            assert_eq!(socket.read().unwrap(), Message::text("subscribe"));
            received_tx.send(()).unwrap();
        });

        let mut client = TextWebSocket::new(endpoint);
        client.connect("test").unwrap();
        client.send_text("test", "subscribe".to_string()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        let message = loop {
            match client.recv_text() {
                Ok(Some(message)) => break message,
                Ok(None) if Instant::now() < deadline => thread::yield_now(),
                other => panic!("unexpected websocket result: {other:?}"),
            }
        };
        assert_eq!(message, "market-data");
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

        let mut client = TextWebSocket::new(endpoint);
        assert!(client.connect("test").is_err());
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
                if socket.send(Message::text("x")).is_err() {
                    break;
                }
            }
        });

        let mut client = TextWebSocket::new(endpoint);
        client.connect("test").unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        while client.is_connected() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(1));
        }
        assert!(!client.is_connected());
        let mut received = 0;
        while matches!(client.recv_text(), Ok(Some(_))) {
            received += 1;
        }
        assert_eq!(received, INBOUND_QUEUE_CAPACITY);
        assert!(matches!(
            client.recv_text(),
            Err(AdapterError::Disconnected)
        ));
        server.join().unwrap();
    }
}
