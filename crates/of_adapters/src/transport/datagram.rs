//! Nonblocking UDP and multicast socket operations.
//!
//! [`DatagramTransport`] applies validated [`DatagramConfig`](super::DatagramConfig) and reports
//! explicit pending, complete, closed, and failed states for bounded packet I/O. Socket creation
//! and multicast membership are established from the configuration module; venue protocol parsing
//! and sequence recovery are intentionally left to higher adapter layers.

use super::{
    datagram_config::Membership, DatagramConfig, TransportControl, TransportError,
    TransportErrorKind,
};
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    fmt, io,
    net::{SocketAddr, UdpSocket},
};

/// Lifecycle of one owned UDP socket; failures never trigger hidden rebinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatagramState {
    /// The nonblocking socket is available.
    Bound,
    /// Explicit close released the socket and its memberships.
    Closed,
    /// A fatal I/O or unexpected short send released the socket and memberships.
    Failed,
}

/// One receive attempt; datagram loss is reported without publishing partial bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DatagramReceive {
    /// No datagram was returned; caller output is unchanged.
    Pending,
    /// A complete datagram was copied. Zero bytes is valid data, not EOF.
    Data {
        /// Payload bytes copied to the start of caller output.
        bytes: usize,
        /// Source address supplied by the OS, without authentication guarantees.
        source: SocketAddr,
    },
    /// An over-limit datagram was consumed and discarded. Caller output is unchanged.
    /// Sequence/recovery policy must account for this loss; retry cannot restore it.
    Oversized {
        /// Source when available. Winsock truncation errors lose it through std I/O.
        source: Option<SocketAddr>,
        /// Known lower bound, not an assertion of the original datagram length.
        at_least: usize,
    },
}

/// One unqueued nonblocking datagram send attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatagramSend {
    /// The socket would block or was interrupted; the backend retains no payload.
    Pending,
    /// A complete payload was accepted by the local OS, without remote acknowledgement.
    Sent(usize),
}

/// Owned bounded UDP/multicast backend independent of feed framing and sequencing.
///
/// Bind stages all options and memberships in an unpublished socket. Errors drop
/// that candidate, including any groups already joined. Receive scratch has one
/// extra byte to detect truncation; no partial packet reaches caller output. OS
/// kernel queues, loss/reordering/duplicates and protocol channel authentication
/// remain host responsibilities. Debug excludes endpoint addresses and payloads.
pub struct DatagramTransport {
    socket: Option<UdpSocket>,
    state: DatagramState,
    config: DatagramConfig,
    local: SocketAddr,
    receive: Vec<u8>,
}

impl fmt::Debug for DatagramTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DatagramTransport")
            .field("state", &self.state)
            .field("max_datagram", &self.config.max_datagram)
            .field("membership_count", &self.config.memberships.len())
            .finish()
    }
}

impl DatagramTransport {
    /// Creates one nonblocking socket and atomically publishes its full configuration.
    ///
    /// IPv6 sockets are IPv6-only. Linux multicast-all delivery is disabled so
    /// globally joined groups cannot bypass this socket's selected memberships.
    /// No socket aliases, implicit retries, DNS lookup or background threads exist.
    ///
    /// # Errors
    /// Returns allocation, option, bind, join, cancellation or deadline failures.
    /// Candidate sockets/memberships are released; the input config is unchanged.
    pub fn bind(
        config: &DatagramConfig,
        control: &TransportControl,
    ) -> Result<Self, TransportError> {
        control.remaining()?;
        let config = config.clone();
        let mut receive = Vec::new();
        receive
            .try_reserve_exact(config.max_datagram + 1)
            .map_err(|_| TransportError::new(TransportErrorKind::LimitExceeded))?;
        receive.resize(config.max_datagram + 1, 0);
        let socket = configure(&config).map_err(TransportError::io)?;
        control.remaining()?;
        let socket: UdpSocket = socket.into();
        for membership in &config.memberships {
            control.remaining()?;
            match membership.0 {
                Membership::V4 { group, interface } => socket.join_multicast_v4(&group, &interface),
                Membership::V6 { group, interface } => socket.join_multicast_v6(&group, interface),
            }
            .map_err(TransportError::io)?;
        }
        let local = socket.local_addr().map_err(TransportError::io)?;
        control.remaining()?;
        Ok(Self {
            socket: Some(socket),
            state: DatagramState::Bound,
            config,
            local,
            receive,
        })
    }

    /// Returns current socket lifecycle state.
    pub fn state(&self) -> DatagramState {
        self.state
    }

    /// Returns the immutable configuration used to create this socket.
    pub fn config(&self) -> &DatagramConfig {
        &self.config
    }

    /// Returns the actual bound address, retained as provenance after close/failure.
    pub fn local_address(&self) -> SocketAddr {
        self.local
    }

    /// Attempts one datagram receive with no allocation or internal retry.
    ///
    /// # Errors
    /// Rejects terminal owners, caller output smaller than the configured maximum,
    /// cancellation or deadline before consuming data. Those admission errors
    /// preserve socket state. Fatal I/O drops the socket, potentially after OS loss.
    /// Pending, oversized and error outcomes preserve caller output. An operation
    /// admitted before a racing cancellation may still deliver a complete datagram.
    pub fn try_receive(
        &mut self,
        output: &mut [u8],
        control: &TransportControl,
    ) -> Result<DatagramReceive, TransportError> {
        self.bound()?;
        if output.len() < self.config.max_datagram {
            return Err(TransportError::new(TransportErrorKind::InvalidInput));
        }
        control.remaining()?;
        let result = self
            .socket
            .as_ref()
            .expect("bound socket")
            .recv_from(&mut self.receive);
        let result = finish_receive(&self.receive, self.config.max_datagram, result, output);
        if result.is_err() {
            self.fail();
        }
        result
    }

    /// Attempts one bounded complete-datagram send to a validated resolved target.
    ///
    /// No payload is queued or retried. Hosts own retry/sequence policy; a successful
    /// send confirms only local OS acceptance. IPv6 multicast requires a configured
    /// outgoing interface or explicit matching destination scope index.
    ///
    /// # Errors
    /// Rejects terminal state, invalid/family-mismatched destinations, excessive
    /// payloads, cancellation and deadlines before I/O, preserving state. Fatal I/O
    /// or an unexpected short send drops the socket; confirmed bytes are reported
    /// without promising absence of remote effects.
    pub fn try_send_to(
        &mut self,
        payload: &[u8],
        destination: SocketAddr,
        control: &TransportControl,
    ) -> Result<DatagramSend, TransportError> {
        self.bound()?;
        self.config.validate_destination(destination)?;
        if payload.len() > self.config.max_datagram {
            return Err(TransportError::new(TransportErrorKind::LimitExceeded));
        }
        control.remaining()?;
        let result = finish_send(
            self.socket
                .as_ref()
                .expect("bound socket")
                .send_to(payload, destination),
            payload.len(),
        );
        if result.is_err() {
            self.fail();
        }
        result
    }

    /// Releases the socket and all memberships. Repeated close is harmless.
    /// Queued kernel datagrams are abandoned; their count is not observable here.
    pub fn close(&mut self) {
        self.socket = None;
        self.state = DatagramState::Closed;
    }

    fn bound(&self) -> Result<(), TransportError> {
        if self.state == DatagramState::Bound {
            Ok(())
        } else {
            Err(TransportError::new(TransportErrorKind::InvalidState))
        }
    }

    fn fail(&mut self) {
        self.socket = None;
        self.state = DatagramState::Failed;
    }
}

fn configure(config: &DatagramConfig) -> io::Result<Socket> {
    let domain = if config.bind.is_ipv4() {
        Domain::IPV4
    } else {
        Domain::IPV6
    };
    let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(config.reuse_address)?;
    socket.set_nonblocking(true)?;
    if config.bind.is_ipv4() {
        socket.set_multicast_loop_v4(config.loopback)?;
        socket.set_multicast_ttl_v4(u32::from(config.hops))?;
        socket.set_multicast_if_v4(&config.outgoing_v4)?;
        #[cfg(target_os = "linux")]
        socket.set_multicast_all_v4(false)?;
    } else {
        socket.set_only_v6(true)?;
        socket.set_multicast_loop_v6(config.loopback)?;
        socket.set_multicast_hops_v6(u32::from(config.hops))?;
        if config.outgoing_v6 != 0 {
            socket.set_multicast_if_v6(config.outgoing_v6)?;
        }
        #[cfg(target_os = "linux")]
        socket.set_multicast_all_v6(false)?;
    }
    socket.bind(&config.bind.into())?;
    Ok(socket)
}

fn finish_receive(
    scratch: &[u8],
    limit: usize,
    result: io::Result<(usize, SocketAddr)>,
    output: &mut [u8],
) -> Result<DatagramReceive, TransportError> {
    match result {
        Ok((count, source)) if count > limit => Ok(DatagramReceive::Oversized {
            source: Some(source),
            at_least: count,
        }),
        Ok((count, source)) => {
            output[..count].copy_from_slice(&scratch[..count]);
            Ok(DatagramReceive::Data {
                bytes: count,
                source,
            })
        }
        Err(error) if pending(&error) => Ok(DatagramReceive::Pending),
        // Winsock reports consumed/truncated UDP as WSAEMSGSIZE rather than Ok(n).
        // std does not retain recvfrom's source address on that error path.
        #[cfg(windows)]
        Err(error) if error.raw_os_error() == Some(10040) => Ok(DatagramReceive::Oversized {
            source: None,
            at_least: limit + 1,
        }),
        Err(error) => Err(TransportError::io(error)),
    }
}

fn finish_send(result: io::Result<usize>, expected: usize) -> Result<DatagramSend, TransportError> {
    match result {
        Ok(count) if count == expected => Ok(DatagramSend::Sent(count)),
        Ok(count) => Err(TransportError::io(io::Error::from(io::ErrorKind::WriteZero)).at(count)),
        Err(error) if pending(&error) => Ok(DatagramSend::Pending),
        Err(error) => Err(TransportError::io(error)),
    }
}

fn pending(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

#[cfg(test)]
#[path = "datagram_tests.rs"]
mod tests;
