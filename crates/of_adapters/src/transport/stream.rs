//! Bounded nonblocking TCP and verified-TLS stream operations.
//!
//! [`StreamTransport`] manages connection state, partial reads and writes, cancellation, peer
//! validation, and configured byte limits. Callers retain responsibility for framing and protocol
//! state, typically through the adapter SDK or protocol modules. A pending operation preserves its
//! cursor so a later poll can continue without losing already-buffered stream data.

use super::{TransportControl, TransportError, TransportErrorKind, TransportTlsConfig};
use std::{
    fmt,
    io::{self, Read, Write},
    net::{SocketAddr, TcpStream},
};

/// Validated limits for receive chunks and a single owned pending send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamLimits {
    receive: usize,
    send: usize,
}

impl StreamLimits {
    /// Sets positive receive/send caps, each at most 16 MiB.
    ///
    /// # Errors
    /// Rejects zero or over-limit sizes before allocating or opening sockets.
    pub fn new(receive: usize, send: usize) -> Result<Self, TransportError> {
        if receive == 0 || send == 0 || receive > 16_777_216 || send > 16_777_216 {
            return Err(TransportError::new(TransportErrorKind::InvalidInput));
        }
        Ok(Self { receive, send })
    }

    /// Returns the required caller receive-buffer size.
    pub fn receive(self) -> usize {
        self.receive
    }

    /// Returns the maximum admitted send-message size.
    pub fn send(self) -> usize {
        self.send
    }
}

/// Lifecycle of an owned connection; terminal instances never reconnect implicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamState {
    /// Socket I/O is available. Read EOF can coexist with an open write direction.
    Open,
    /// The host explicitly released the socket.
    Closed,
    /// A socket error or interrupted active send made the session unusable.
    Failed,
}

/// Result of one nonblocking receive attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamReceive {
    /// No plaintext is available yet. Caller output is unchanged.
    Pending,
    /// This many bytes were copied to the start of the caller buffer.
    Data(usize),
    /// The peer ended its write direction. Caller output is unchanged.
    Eof,
}

/// Result of one nonblocking pending-send attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamSend {
    /// A prefix may be written; the remaining owned bytes must stay queued.
    Pending,
    /// All plaintext bytes in the admitted message were accepted by writes.
    /// This does not acknowledge remote application receipt.
    Complete(usize),
}

enum Socket {
    Plain(TcpStream),
    #[cfg(feature = "transport-tls")]
    Tls(Box<native_tls::TlsStream<TcpStream>>),
}

impl Read for Socket {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(socket) => socket.read(bytes),
            #[cfg(feature = "transport-tls")]
            Self::Tls(socket) => socket.read(bytes),
        }
    }
}
impl Write for Socket {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(socket) => socket.write(bytes),
            #[cfg(feature = "transport-tls")]
            Self::Tls(socket) => socket.write(bytes),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(socket) => socket.flush(),
            #[cfg(feature = "transport-tls")]
            Self::Tls(socket) => socket.flush(),
        }
    }
}

struct PendingSend {
    bytes: Vec<u8>,
    offset: usize,
    control: Option<TransportControl>,
}

impl PendingSend {
    fn poll(&mut self, writer: &mut impl Write) -> Result<StreamSend, TransportError> {
        let control = self
            .control
            .as_ref()
            .ok_or_else(|| TransportError::new(TransportErrorKind::InvalidState))?;
        control.remaining().map_err(|error| error.at(self.offset))?;
        if self.offset != self.bytes.len() {
            match writer.write(&self.bytes[self.offset..]) {
                Ok(0) => {
                    return Err(
                        TransportError::io(io::Error::from(io::ErrorKind::WriteZero))
                            .at(self.offset),
                    )
                }
                Ok(count) => self.offset += count,
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) =>
                {
                    return Ok(StreamSend::Pending);
                }
                Err(error) => return Err(TransportError::io(error).at(self.offset)),
            }
        }
        if self.offset == self.bytes.len() {
            let count = self.offset;
            self.bytes.clear();
            self.offset = 0;
            self.control = None;
            Ok(StreamSend::Complete(count))
        } else {
            Ok(StreamSend::Pending)
        }
    }
}

/// A bounded nonblocking binary TCP or verified TLS connection.
///
/// Each send owns stable plaintext until completion, including across TLS
/// `WouldBlock` retries. Admission errors preserve the queue and socket; an active
/// send timeout, cancellation or fatal I/O error drops the socket and marks failure.
/// Reads can run between send polls. Read EOF leaves the write direction available.
/// Debug excludes peer addresses, plaintext, certificates and identity material.
pub struct StreamTransport {
    socket: Option<Socket>,
    state: StreamState,
    eof: bool,
    limits: StreamLimits,
    receive: Vec<u8>,
    send: PendingSend,
}

impl fmt::Debug for StreamTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamTransport")
            .field("state", &self.state)
            .field("read_eof", &self.eof)
            .field("limits", &self.limits)
            .field("pending_bytes", &self.pending_bytes())
            .finish()
    }
}

impl StreamTransport {
    /// Connects to a resolved unicast peer, optionally negotiating verified TLS.
    ///
    /// Preallocates application buffers and validates TLS before socket effects.
    /// No DNS lookup, fallback to plaintext, proxy lookup or reconnection occurs.
    /// TLS handshakes poll nonblocking I/O against the same absolute deadline.
    ///
    /// # Errors
    /// Rejects unspecified/multicast/IPv4 limited-broadcast peers, port zero, disabled TLS,
    /// allocation failure, cancellation, deadlines, socket or TLS verification errors.
    /// Any unpublished socket is dropped on failure.
    pub fn connect(
        peer: SocketAddr,
        limits: StreamLimits,
        tls: Option<&TransportTlsConfig>,
        control: &TransportControl,
    ) -> Result<Self, TransportError> {
        validate_peer(peer)?;
        control.remaining()?;
        #[cfg(not(feature = "transport-tls"))]
        if tls.is_some() {
            return Err(TransportError::new(TransportErrorKind::FeatureDisabled));
        }
        #[cfg(feature = "transport-tls")]
        let connector = tls
            .map(|config| config.connector.build())
            .transpose()
            .map_err(|_| TransportError::new(TransportErrorKind::Tls))?;
        let mut receive = Vec::new();
        receive
            .try_reserve_exact(limits.receive)
            .map_err(|_| TransportError::new(TransportErrorKind::LimitExceeded))?;
        receive.resize(limits.receive, 0);
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(limits.send)
            .map_err(|_| TransportError::new(TransportErrorKind::LimitExceeded))?;
        let socket =
            TcpStream::connect_timeout(&peer, control.remaining()?).map_err(TransportError::io)?;
        control.remaining()?;
        socket.set_nonblocking(true).map_err(TransportError::io)?;
        socket.set_nodelay(true).map_err(TransportError::io)?;
        #[cfg(feature = "transport-tls")]
        let socket = match (tls, connector) {
            (Some(config), Some(connector)) => {
                Socket::Tls(Box::new(handshake(socket, config, &connector, control)?))
            }
            _ => Socket::Plain(socket),
        };
        #[cfg(not(feature = "transport-tls"))]
        let socket = Socket::Plain(socket);
        control.remaining()?;
        Ok(Self {
            socket: Some(socket),
            state: StreamState::Open,
            eof: false,
            limits,
            receive,
            send: PendingSend {
                bytes,
                offset: 0,
                control: None,
            },
        })
    }

    /// Returns the current connection lifecycle.
    pub fn state(&self) -> StreamState {
        self.state
    }

    /// Returns configured buffer bounds.
    pub fn limits(&self) -> StreamLimits {
        self.limits
    }

    /// Returns the number of queued plaintext bytes not yet confirmed by writes.
    pub fn pending_bytes(&self) -> usize {
        self.send.bytes.len() - self.send.offset
    }

    /// Copies a complete bounded message into the owned send queue without I/O.
    ///
    /// The supplied control's original deadline also governs later send polls.
    ///
    /// # Errors
    /// Rejects a terminal connection, an existing pending send, excessive size,
    /// cancellation or elapsed deadline. Rejection preserves all connection state.
    pub fn begin_send(
        &mut self,
        bytes: &[u8],
        control: &TransportControl,
    ) -> Result<(), TransportError> {
        self.open()?;
        if self.send.control.is_some() {
            return Err(TransportError::new(TransportErrorKind::InvalidState));
        }
        if bytes.len() > self.limits.send {
            return Err(TransportError::new(TransportErrorKind::LimitExceeded));
        }
        control.remaining()?;
        self.send.bytes.extend_from_slice(bytes);
        self.send.control = Some(control.clone());
        Ok(())
    }

    /// Attempts one write of the current message, retaining identical retry bytes.
    ///
    /// # Errors
    /// No queued message or a terminal connection is an admission error. Timeout,
    /// cancellation and fatal active-send I/O errors drop the socket, retain the
    /// confirmed offset for diagnostics and require an explicit new connection.
    pub fn poll_send(&mut self) -> Result<StreamSend, TransportError> {
        self.open()?;
        if self.send.control.is_none() {
            return Err(TransportError::new(TransportErrorKind::InvalidState));
        }
        let result = self.send.poll(self.socket.as_mut().expect("open socket"));
        if result.is_err() {
            self.fail();
        }
        result
    }

    /// Attempts one read into a fixed internal buffer, copying only successful data.
    ///
    /// # Errors
    /// Caller output must fit the full configured receive chunk. Admission failure,
    /// pending I/O and EOF preserve caller output. A fatal read drops the socket;
    /// cancellation/deadline before reading leaves the connection and queue intact.
    /// An operation admitted before cancellation may still return received data.
    pub fn try_receive(
        &mut self,
        output: &mut [u8],
        control: &TransportControl,
    ) -> Result<StreamReceive, TransportError> {
        self.try_receive_max(output, self.limits.receive, control)
    }

    /// Attempts a read of at most `maximum` bytes using the owned receive scratch.
    /// This lets framed consumers honor remaining byte budgets without overreading
    /// a full configured chunk. Outcomes preserve the same output/state guarantees
    /// as `try_receive`; only successful data is copied.
    ///
    /// # Errors
    /// Rejects zero or over-configured maxima, output smaller than the maximum,
    /// terminal state, cancellation or timeout before reading. Fatal I/O fails the
    /// connection. All errors preserve caller output.
    pub fn try_receive_max(
        &mut self,
        output: &mut [u8],
        maximum: usize,
        control: &TransportControl,
    ) -> Result<StreamReceive, TransportError> {
        self.open()?;
        if maximum == 0 || maximum > self.limits.receive || output.len() < maximum {
            return Err(TransportError::new(TransportErrorKind::InvalidInput));
        }
        control.remaining()?;
        if self.eof {
            return Ok(StreamReceive::Eof);
        }
        match self
            .socket
            .as_mut()
            .expect("open socket")
            .read(&mut self.receive[..maximum])
        {
            Ok(0) => {
                self.eof = true;
                Ok(StreamReceive::Eof)
            }
            Ok(count) => {
                output[..count].copy_from_slice(&self.receive[..count]);
                Ok(StreamReceive::Data(count))
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                Ok(StreamReceive::Pending)
            }
            Err(error) => {
                let error = TransportError::io(error).at(self.send.offset);
                self.fail();
                Err(error)
            }
        }
    }

    /// Releases the socket and queue; returns unconfirmed plaintext bytes abandoned.
    ///
    /// This immediate local close is idempotent. It does not promise a protocol
    /// logout, TLS close-notify exchange, remote delivery or remote rollback.
    pub fn close(&mut self) -> usize {
        let abandoned = self.pending_bytes();
        self.socket = None;
        self.send.bytes.clear();
        self.send.offset = 0;
        self.send.control = None;
        self.state = StreamState::Closed;
        abandoned
    }

    fn open(&self) -> Result<(), TransportError> {
        if self.state == StreamState::Open {
            Ok(())
        } else {
            Err(TransportError::new(TransportErrorKind::InvalidState))
        }
    }

    fn fail(&mut self) {
        self.socket = None;
        self.state = StreamState::Failed;
    }
}

pub(super) fn validate_peer(peer: SocketAddr) -> Result<(), TransportError> {
    let effective_ip = match peer.ip() {
        std::net::IpAddr::V6(ip) => ip
            .to_ipv4_mapped()
            .map(std::net::IpAddr::V4)
            .unwrap_or(peer.ip()),
        ip => ip,
    };
    if peer.port() == 0
        || effective_ip.is_unspecified()
        || effective_ip.is_multicast()
        || matches!(effective_ip, std::net::IpAddr::V4(ip) if ip.is_broadcast())
    {
        return Err(TransportError::new(TransportErrorKind::InvalidInput));
    }
    Ok(())
}

#[cfg(feature = "transport-tls")]
fn handshake(
    socket: TcpStream,
    config: &TransportTlsConfig,
    connector: &native_tls::TlsConnector,
    control: &TransportControl,
) -> Result<native_tls::TlsStream<TcpStream>, TransportError> {
    let mut result = connector.connect(&config.server_name, socket);
    loop {
        match result {
            Ok(socket) => return Ok(socket),
            Err(native_tls::HandshakeError::Failure(_)) => {
                return Err(TransportError::new(TransportErrorKind::Tls))
            }
            Err(native_tls::HandshakeError::WouldBlock(pending)) => {
                control.wait()?;
                result = pending.handshake();
            }
        }
    }
}

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;
