//! Public contracts for custom adapter transports and venue processors.
//!
//! The types here define SDK errors, resource limits, lifecycle states, input views, and the two
//! extension traits that separate byte transport from venue-specific decoding and recovery.
//! [`AdapterBuilder`](super::AdapterBuilder) composes these contracts into the existing
//! [`MarketDataAdapter`](crate::MarketDataAdapter) interface, keeping custom venue code independent
//! of built-in provider enums.

use super::{AdapterCommands, AdapterEvents};
use crate::{
    transport::{TransportControl, TransportError},
    SubscribeReq,
};
use std::{fmt, net::SocketAddr};

/// Redacted SDK failure category, independent of venue payload or credential text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SdkErrorKind {
    /// Configuration, subscription or normalized data is invalid.
    InvalidInput,
    /// A count/byte/allocation bound would be exceeded.
    Capacity,
    /// The adapter lifecycle does not permit the requested operation.
    InvalidState,
    /// A transport operation failed; optional transport details retain write offsets.
    Transport,
    /// The peer ended its stream or a consumed datagram was oversized.
    InputLost,
    /// Venue processing rejected input or violated its bounded effect contract.
    Protocol,
}

/// Copyable error excluding endpoints, symbols, payloads and arbitrary plugin text.
/// External effects may exceed confirmed writes; this error never authorizes retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SdkError {
    kind: SdkErrorKind,
    transport: Option<TransportError>,
}
impl SdkError {
    /// Creates a redacted category for a processor or custom transport failure.
    pub fn new(kind: SdkErrorKind) -> Self {
        Self {
            kind,
            transport: None,
        }
    }
    /// Returns the stable category.
    pub fn kind(self) -> SdkErrorKind {
        self.kind
    }
    /// Returns optional transport details, including a failed send's confirmed prefix.
    pub fn transport_error(self) -> Option<TransportError> {
        self.transport
    }
}
impl From<TransportError> for SdkError {
    fn from(error: TransportError) -> Self {
        Self {
            kind: SdkErrorKind::Transport,
            transport: Some(error),
        }
    }
}
impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "adapter SDK {:?} ({:?})", self.kind, self.transport)
    }
}
impl std::error::Error for SdkError {}

/// Validated per-operation effects and active-subscription budgets.
/// Transport receive/send bounds remain independently owned by the selected backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterLimits {
    pub(super) events: usize,
    pub(super) subscriptions: usize,
    pub(super) commands: usize,
    pub(super) command_bytes: usize,
}
impl AdapterLimits {
    /// Validates positive caps: events/subscriptions up to 65,536, commands up to
    /// 1024 and aggregate command bytes up to 16 MiB. Symbol components are each
    /// bounded to 256 UTF-8 bytes. Processor-private storage has its own host limits.
    ///
    /// # Errors
    /// Rejects zero/over-limit budgets before allocation or I/O.
    pub fn new(
        events: usize,
        subscriptions: usize,
        commands: usize,
        command_bytes: usize,
    ) -> Result<Self, SdkError> {
        if events == 0
            || events > 65_536
            || subscriptions == 0
            || subscriptions > 65_536
            || commands == 0
            || commands > 1024
            || command_bytes == 0
            || command_bytes > 16_777_216
        {
            return Err(SdkError::new(SdkErrorKind::InvalidInput));
        }
        Ok(Self {
            events,
            subscriptions,
            commands,
            command_bytes,
        })
    }
    /// Returns the maximum staged events per input or idle tick.
    pub fn events(self) -> usize {
        self.events
    }
    /// Returns the maximum distinct active subscriptions.
    pub fn subscriptions(self) -> usize {
        self.subscriptions
    }
    /// Returns the maximum staged commands per operation.
    pub fn commands(self) -> usize {
        self.commands
    }
    /// Returns the aggregate staged command-byte budget per operation.
    pub fn command_bytes(self) -> usize {
        self.command_bytes
    }
}
impl Default for AdapterLimits {
    fn default() -> Self {
        Self {
            events: 1024,
            subscriptions: 64,
            commands: 16,
            command_bytes: 65_536,
        }
    }
}

/// SDK lifecycle; terminal owners never reconnect implicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterState {
    /// Storage is prepared and the supplied transport is open; session startup is pending.
    Prepared,
    /// Session startup succeeded; subscription and input processing are available.
    Active,
    /// Explicit close released the transport.
    Closed,
    /// An admitted operation failed; the transport was closed and publication stopped.
    Failed,
}

/// One nonblocking input result from a transport extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterReceive {
    /// No input is ready; the processor receives an idle tick.
    Pending,
    /// Stream bytes; the count must be positive and fit the supplied output slice.
    Stream(usize),
    /// Complete datagram, including a valid empty datagram and its unauthenticated source.
    Datagram {
        /// Bytes written into the supplied output slice.
        bytes: usize,
        /// Sender address from the operating system.
        source: SocketAddr,
    },
    /// The stream ended; the SDK closes this generation without publishing staged data.
    Eof,
}

/// Borrowed complete datagram or arbitrary stream chunk, valid only during processing.
/// Stream boundaries are not message boundaries; processors own incremental framing.
#[derive(Clone, Copy)]
pub struct AdapterInput<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) source: Option<SocketAddr>,
}
impl fmt::Debug for AdapterInput<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdapterInput")
            .field("bytes", &self.bytes.len())
            .field("datagram", &self.source.is_some())
            .finish()
    }
}
impl<'a> AdapterInput<'a> {
    /// Returns the borrowed bytes explicitly, without copying.
    pub fn bytes(self) -> &'a [u8] {
        self.bytes
    }
    /// Returns datagram source provenance; `None` identifies stream input.
    pub fn datagram_source(self) -> Option<SocketAddr> {
        self.source
    }
}

/// Static transport extension, implemented for the reusable stream and UDP backends.
/// Methods must respect the supplied absolute control and never hide retries/reconnects.
/// Returned receive counts must fit output; consumed loss must return an error.
/// Implementations own resource release on Drop as well as explicit close.
pub trait AdapterTransport: Send {
    /// Returns the maximum receive size, positive and at most 16 MiB, fixed after build.
    fn receive_capacity(&self) -> usize;
    /// Reports whether I/O is open with no foreign pending send.
    fn is_open(&self) -> bool;
    /// Attempts one nonblocking receive, preserving output on non-data outcomes.
    ///
    /// # Errors
    /// Reports loss, deadline, cancellation or I/O failures without partial data.
    fn receive(
        &mut self,
        output: &mut [u8],
        control: &TransportControl,
    ) -> Result<AdapterReceive, SdkError>;
    /// Sends one command within the shared control, without replaying a failed write.
    /// Streams require no destination; datagrams require an explicit destination.
    ///
    /// # Errors
    /// Reports validation, deadline or I/O failures. Earlier commands or a confirmed
    /// prefix may already have remote effects. The SDK closes on any returned error.
    fn send(
        &mut self,
        bytes: &[u8],
        destination: Option<SocketAddr>,
        control: &TransportControl,
    ) -> Result<(), SdkError>;
    /// Releases the owned I/O resource; repeated close must be harmless.
    fn close(&mut self);
}

/// Venue-owned composition of framing, codec, session, profile and recovery policy.
///
/// Clone must produce independent logical state: mutable Arc/shared state and external
/// side effects are incompatible with rollback. `clone_from` should reuse bounded
/// storage. The SDK maintains two snapshots and commits a candidate only after all
/// checked effects and command writes succeed. Panics are not caught. Plugin-private
/// memory/work limits, schema validation, source authorization, sequence/recovery
/// readiness and timestamp/provenance semantics remain the processor's contract.
/// All network commands must use the staged sink; no direct I/O in callbacks.
pub trait AdapterProcessor: Clone + Send {
    /// Stages session startup on an already opened transport.
    ///
    /// # Errors
    /// Rejects invalid startup without publishing processor state or staged commands.
    fn on_connect(&mut self, commands: &mut AdapterCommands) -> Result<(), SdkError>;
    /// Stages an initial subscription or depth change for an existing symbol.
    ///
    /// # Errors
    /// Rejects unsupported policy/configuration. Candidate state and effects are discarded.
    fn on_subscribe(
        &mut self,
        request: &SubscribeReq,
        commands: &mut AdapterCommands,
    ) -> Result<(), SdkError>;
    /// Stages removal of an active subscription; absent symbols are SDK no-ops.
    ///
    /// # Errors
    /// Rejects policy/configuration. Candidate state and effects are discarded.
    fn on_unsubscribe(
        &mut self,
        symbol: &of_core::SymbolId,
        commands: &mut AdapterCommands,
    ) -> Result<(), SdkError>;
    /// Processes one borrowed input or idle tick (`None`) into bounded staged effects.
    /// Decoders may retain partial stream framing in their independent state.
    ///
    /// # Errors
    /// Rejects malformed/unready input or recovery failures without publication.
    /// Ignoring sink errors still poisons the operation; effects cannot exceed bounds.
    fn on_input(
        &mut self,
        input: Option<AdapterInput<'_>>,
        events: &mut AdapterEvents,
        commands: &mut AdapterCommands,
    ) -> Result<(), SdkError>;
    /// Reports venue degradation for adapter health; this does not replace venue readiness checks.
    fn degraded(&self) -> bool {
        false
    }
}
