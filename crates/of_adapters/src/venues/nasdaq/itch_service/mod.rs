//! Bounded MoldUDP64 live/retransmission and SoupBinTCP GLIMPSE service owner.
//!
//! Key declarations and helpers are `contracts`, `controller`, `glimpse`, `observer`, `pending`,
//! plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_service` beside `contracts`, `controller`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

mod contracts;
mod controller;
mod glimpse;
mod observer;
mod pending;
use crate::{
    transport::{DatagramTransport, TransportCancellation, TransportControl},
    ItchBufferedOrderBookRecovery, ItchGlimpseOrderSnapshot, ItchOrderBook, ItchOrderBookRecovery,
    SequenceDomain,
};
use contracts::transport;
pub use contracts::*;
pub(crate) use observer::{ServiceCommit, ServiceMessage, ServiceObserver};
use std::{fmt, net::SocketAddr, time::Instant};

/// Poll-driven Nasdaq book-continuity service with owned bounded transports.
///
/// One configured MoldUDP64 session is shared by live and retransmission UDP
/// sockets and the pinned GLIMPSE SoupBinTCP login. UDP source addresses are
/// filtered before decoding; session identity is checked before admission.
/// Bootstrap acquires GLIMPSE while retaining live incrementals. Later gaps
/// request missing ranges first, then fall back to a fresh GLIMPSE snapshot.
/// Sorted unique retained sequences bridge out-of-order retransmission replies.
/// Complete snapshot/replay candidates publish atomically; failures never expose
/// a tentative book through [`Self::book`].
///
/// The host must call [`Self::poll`] regularly, including while idle. Each call
/// performs bounded packet/frame work. A connection attempt may block up to its
/// configured attempt deadline; the OS connect cannot be preempted. All attempts
/// share one original generation deadline, so progress never extends recovery.
/// Cancellation is checked on each poll and immediately suppresses book access.
/// There are no background tasks, DNS lookups, or automatic session rollovers.
///
/// Memory includes three fixed order tables, two bounded capture queues, one
/// unique-message queue, a bounded snapshot-order list, and bounded UDP/framing buffers. Retention budgets apply
/// per queue, not to total process memory or kernel socket queues. Connection
/// attempts allocate bounded scratch; admission/replay does not grow storage.
/// Host-owned metadata completeness, canonical symbol mapping, trade publication,
/// signal/OMS permission, and external certification remain separate contracts.
/// Credentials and raw traffic are excluded from service debug/error formatting.
pub struct ItchRecoveryService {
    config: ItchServiceConfig,
    cancellation: TransportCancellation,
    live: Option<DatagramTransport>,
    recovery: Option<DatagramTransport>,
    live_address: SocketAddr,
    recovery_address: SocketAddr,
    current: ItchBufferedOrderBookRecovery,
    candidate: ItchBufferedOrderBookRecovery,
    scratch: ItchOrderBookRecovery,
    pending: pending::Pending,
    snapshot: ItchGlimpseOrderSnapshot,
    glimpse: Option<glimpse::Glimpse>,
    state: ItchServiceState,
    generation: u64,
    target: Option<u64>,
    minimum_snapshot: Option<u64>,
    control: Option<TransportControl>,
    deadline: Instant,
    due: Instant,
    requests: u16,
    requested: Option<(u64, u64)>,
    attempts: u16,
    receive: Vec<u8>,
}
impl fmt::Debug for ItchRecoveryService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ItchRecoveryService")
            .field("status", &self.status())
            .finish_non_exhaustive()
    }
}
impl ItchRecoveryService {
    /// Allocates bounded storage and binds both configured UDP sockets.
    ///
    /// The first poll opens GLIMPSE; readiness remains closed until snapshot
    /// provenance and all observed replay boundaries validate. Failure releases
    /// staged sockets/multicast memberships and publishes no service instance.
    ///
    /// # Errors
    /// Returns capacity, transport, cancellation, or deadline errors.
    pub fn connect(
        config: ItchServiceConfig,
        cancellation: TransportCancellation,
    ) -> Result<Self, ItchServiceError> {
        let now = Instant::now();
        let deadline = now
            .checked_add(config.limits.timeout)
            .ok_or(ItchServiceError::InvalidConfiguration)?;
        let control = TransportControl::at_deadline(deadline, cancellation.clone());
        control.remaining().map_err(transport)?;
        let limits = &config.limits;
        let make = || {
            ItchBufferedOrderBookRecovery::new(
                SequenceDomain::Channel,
                limits.orders,
                limits.messages,
                limits.bytes,
            )
            .map_err(|_| ItchServiceError::Capacity)
        };
        let current = make()?;
        let candidate = make()?;
        let scratch =
            ItchOrderBookRecovery::new(SequenceDomain::Channel, limits.orders, limits.messages)
                .map_err(|_| ItchServiceError::Capacity)?;
        let pending = pending::Pending::new(limits.messages, limits.bytes)?;
        let snapshot =
            ItchGlimpseOrderSnapshot::new(limits.orders).map_err(|_| ItchServiceError::Capacity)?;
        let mut receive = Vec::new();
        let size = config
            .live
            .max_datagram()
            .max(config.recovery.max_datagram());
        receive
            .try_reserve_exact(size)
            .map_err(|_| ItchServiceError::Capacity)?;
        receive.resize(size, 0);
        let live = DatagramTransport::bind(&config.live, &control).map_err(transport)?;
        let recovery = DatagramTransport::bind(&config.recovery, &control).map_err(transport)?;
        let live_address = live.local_address();
        let recovery_address = recovery.local_address();
        Ok(Self {
            config,
            cancellation,
            live: Some(live),
            recovery: Some(recovery),
            live_address,
            recovery_address,
            current,
            candidate,
            scratch,
            pending,
            snapshot,
            glimpse: None,
            state: ItchServiceState::Snapshot,
            generation: 1,
            target: None,
            minimum_snapshot: None,
            control: Some(control),
            deadline,
            due: now,
            requests: 0,
            requested: None,
            attempts: 0,
            receive,
        })
    }
    pub(crate) fn cancellation_token(&self) -> TransportCancellation {
        self.cancellation.clone()
    }
    /// Returns current book-continuity progress, without implying metadata readiness.
    pub fn status(&self) -> ItchServiceStatus {
        ItchServiceStatus {
            state: if self.cancellation.is_cancelled() {
                ItchServiceState::Closed
            } else {
                self.state
            },
            generation: self.generation,
            last_sequence: self.current.recovery().last_sequence(),
            target: self.target,
            retained_messages: self.pending.len(),
            retained_bytes: self.pending.bytes(),
            requests: self.requests,
            snapshot_attempts: self.attempts,
        }
    }
    /// Returns the accepted book only while continuity is live and not cancelled.
    pub fn book(&self) -> Option<&ItchOrderBook> {
        (self.state == ItchServiceState::Live && !self.cancellation.is_cancelled())
            .then(|| self.current.recovery().order_book())
    }
    /// Returns the bound live UDP address, including an OS-selected local port.
    pub fn live_address(&self) -> SocketAddr {
        self.live_address
    }
    /// Returns the bound retransmission UDP address.
    pub fn recovery_address(&self) -> SocketAddr {
        self.recovery_address
    }
    /// Releases all sockets and revokes readiness; accepted diagnostic state remains.
    pub fn close(&mut self) {
        self.glimpse = None;
        self.live = None;
        self.recovery = None;
        self.control = None;
        self.state = ItchServiceState::Closed;
    }
    /// Rebinds an explicitly restarted generation with a fresh cancellation token.
    ///
    /// Old sockets are closed before binding fixed local ports. A bind failure
    /// leaves this service closed with its accepted sequence visible in status,
    /// but never exposes a book through `book()`. Successful restart discards old
    /// retention/snapshot state and requires a fresh GLIMPSE snapshot. The last
    /// accepted anchor and observed high-water mark still constrain recovery. Session
    /// rollover requires constructing a service with a new explicit configuration.
    ///
    /// # Errors
    /// Rejects generation exhaustion or returns bind/control errors; readiness
    /// remains closed after a failed restart.
    pub fn restart(&mut self, cancellation: TransportCancellation) -> Result<(), ItchServiceError> {
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(ItchServiceError::InvalidConfiguration)?;
        let minimum = self
            .current
            .recovery()
            .last_sequence()
            .or(self.minimum_snapshot);
        let target = self.target;
        self.close();
        let mut replacement = Self::connect(self.config.clone(), cancellation)?;
        replacement.generation = generation;
        replacement.minimum_snapshot = minimum;
        replacement.target = target;
        *self = replacement;
        Ok(())
    }
    /// Advances bounded socket, retry, deadline, snapshot, and replay work.
    ///
    /// All returned errors revoke readiness and release sockets, retaining the
    /// last accepted book and pending messages for status diagnostics. Candidate
    /// books never publish on a returned error. Retryable GLIMPSE disconnects are
    /// handled internally under the original fixed deadline and attempt cap.
    ///
    /// # Errors
    /// Returns terminal wire/session/conflict/capacity/book errors, exhausted
    /// attempts, cancellation, expiry, transport failure, or an invalid lifecycle.
    pub fn poll(&mut self) -> Result<ItchServiceStatus, ItchServiceError> {
        self.poll_observed(0, &mut observer::Ignore)
    }
    pub(crate) fn poll_observed(
        &mut self,
        received_ns: u64,
        observer: &mut impl ServiceObserver,
    ) -> Result<ItchServiceStatus, ItchServiceError> {
        match self.advance(received_ns, observer) {
            Ok(()) => Ok(self.status()),
            Err(error) => {
                observer.unavailable();
                self.close();
                Err(error)
            }
        }
    }
}
