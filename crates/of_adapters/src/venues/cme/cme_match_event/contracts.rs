//! Match-event profile inputs, bounds, evidence and failures.
//!
//! Key declarations and helpers are `CmeMdpMatchEventTemplate`, `CmeMdpMatchEventLimits`,
//! `CmeMdpMatchEventEvidence`, `CmeMdpMatchEventAdmission`, `CmeMdpMatchEventError`. The file is
//! grouped under `crates/of_adapters/src/venues/cme/cme_match_event` beside `application`,
//! `decoder`; the enclosing directory separates this responsibility from adjacent module concerns.

use crate::{CmeMdpBufferedError, CmeMdpDecodeError, SbeDecodeError};
use std::{error::Error, fmt};

/// One template's event-boundary field in the exact deployment schema.
///
/// The host must derive this binding and its complete semantic decoder from
/// the same schema artifact. This is not artifact authentication. Unknown
/// templates are rejected, never skipped. `None` is only for messages outside
/// match events, such as a validated administrative heartbeat; those messages
/// cannot apply book rows. Control/reset messages must be rejected by the
/// decoder until their recovery workflow is supported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMatchEventTemplate {
    pub(super) template_id: u16,
    pub(super) minimum_root: u16,
    pub(super) indicator_offset: Option<u16>,
    pub(super) exchange_time_offset: Option<u16>,
}
impl CmeMdpMatchEventTemplate {
    /// Validates a template binding without allocating.
    ///
    /// # Errors
    /// Rejects zero identifiers and indicator offsets outside the minimum root.
    /// A non-event template may have a zero-length root.
    pub fn new(
        template_id: u16,
        minimum_root: u16,
        indicator_offset: Option<u16>,
    ) -> Result<Self, CmeMdpMatchEventError> {
        if template_id == 0 || indicator_offset.is_some_and(|offset| offset >= minimum_root) {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "template binding",
            ));
        }
        Ok(Self {
            template_id,
            minimum_root,
            indicator_offset,
            exchange_time_offset: None,
        })
    }

    /// Configures an optional schema-derived exchange timestamp field.
    ///
    /// The field is an unsigned little-endian UTC nanosecond timestamp from the
    /// template's fixed root block. Event evidence stores it with the packet's
    /// gateway timestamp; `started_ns` separately records monotonic receive time.
    ///
    /// # Errors
    /// Rejects an offset whose eight-byte field does not fit in the minimum root.
    pub fn with_exchange_time_offset(mut self, offset: u16) -> Result<Self, CmeMdpMatchEventError> {
        let end = usize::from(offset) + std::mem::size_of::<u64>();
        if end > usize::from(self.minimum_root) {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "exchange time offset",
            ));
        }
        self.exchange_time_offset = Some(offset);
        Ok(self)
    }
}

/// Positive, construction-time bounds on input, staging and completed output.
///
/// No packet-path allocation is performed by the owner. The semantic decoder
/// has its own entry/group limits and must avoid unbounded allocation or work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpMatchEventLimits {
    pub(super) packet_bytes: usize,
    pub(super) event_bytes: usize,
    pub(super) event_messages: usize,
    pub(super) event_packets: usize,
    pub(super) event_updates: usize,
    pub(super) packet_events: usize,
    pub(super) instruments: usize,
    pub(super) timeout_ns: u64,
}
impl CmeMdpMatchEventLimits {
    /// Validates datagram bytes, event frame bytes/messages/packets/rows,
    /// completed events per datagram, registered instruments and timeout.
    ///
    /// Event bytes include canonical size prefixes and SBE headers, excluding
    /// UDP technical headers and non-event messages. Event packet counts also
    /// include heartbeat-only packets received while an event is open.
    /// `timeout_ns` uses caller-supplied monotonic receive time, not exchange time.
    ///
    /// # Errors
    /// Rejects zero bounds. Constructor reservations check storage-size overflow.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        packet_bytes: usize,
        event_bytes: usize,
        event_messages: usize,
        event_packets: usize,
        event_updates: usize,
        packet_events: usize,
        instruments: usize,
        timeout_ns: u64,
    ) -> Result<Self, CmeMdpMatchEventError> {
        if [
            packet_bytes,
            event_bytes,
            event_messages,
            event_packets,
            event_updates,
            packet_events,
            instruments,
        ]
        .contains(&0)
            || timeout_ns == 0
        {
            return Err(CmeMdpMatchEventError::InvalidConfiguration("zero budget"));
        }
        Ok(Self {
            packet_bytes,
            event_bytes,
            event_messages,
            event_packets,
            event_updates,
            packet_events,
            instruments,
            timeout_ns,
        })
    }
}

/// Evidence for one fully validated match event, not an open candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct CmeMdpMatchEventEvidence {
    /// First channel packet contributing an event message.
    pub first_packet: u32,
    /// Packet containing the bit-7 end marker.
    pub last_packet: u32,
    /// Event messages, including its final marker-bearing message.
    pub messages: usize,
    /// Accepted MBP rows in this complete event.
    pub updates: usize,
    /// Accepted MBO order rows in this complete event.
    pub mbo_updates: usize,
    /// Event frame bytes, including size prefixes and SBE headers.
    pub bytes: usize,
    /// Distinct channel packets spanned by the event, including intervening heartbeats.
    pub packets: usize,
    /// Feed evidence: bit 0 means A, bit 1 means B contributed or duplicated a packet.
    pub sources: u8,
    /// Monotonic receive time at which the first event message arrived.
    pub started_ns: u64,
    /// Exchange UTC time from the first event message, when its template binding
    /// identifies a timestamp field.
    pub exchange_time_ns: Option<u64>,
    /// Gateway UTC time from the packet carrying the first event message, when
    /// its template binding identifies a timestamp field.
    pub gateway_time_ns: Option<u64>,
    /// Host receive UTC time for the first event message when supplied separately
    /// from the monotonic deadline clock.
    pub receive_time_ns: Option<u64>,
}

/// Result of accepting a datagram into the event owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMatchEventAdmission {
    /// An already accepted channel sequence; no rows were reapplied.
    Duplicate,
    /// The complete datagram validated and its complete-event output is available.
    Accepted {
        /// Number of snapshots available through `completed_event` in event order.
        completed: usize,
        /// Whether a subsequent incomplete event remains staged privately.
        pending: bool,
    },
}

/// Event-owner failure. Ingest failures close readiness and preserve published books.
/// A new generation and trusted complete-event baseline are required to restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpMatchEventError {
    /// Invalid schema binding, baseline or budget.
    InvalidConfiguration(&'static str),
    /// Construction-time storage reservation failed or its size overflowed.
    AllocationFailed,
    /// The owner has already failed closed.
    Failed,
    /// Restart generation or baseline would reuse an unproven/stale boundary.
    StaleRestart,
    /// Wire packet or canonical message framing failed.
    Decode(CmeMdpDecodeError),
    /// Fixed-body bounds failed.
    Sbe(SbeDecodeError),
    /// Message identity/version/template does not match the configured schema-13 bindings.
    UnsupportedHeader,
    /// A template-46 MBO row uses an unrecognized order update action.
    UnsupportedMboAction(u8),
    /// A valid template-46 MBO action could not be applied to retained state.
    Mbo(crate::CmeMdpMboBookError),
    /// A reserved or recovery-resend indicator was offered on the live path.
    UnsupportedIndicator(u8),
    /// A finite sequence cannot advance, or a packet was skipped.
    ChannelGap,
    /// Two copies of the latest accepted packet differ.
    ConflictingCopy,
    /// A configured event/input/output budget was exceeded.
    BudgetExceeded(&'static str),
    /// Monotonic receive time moved backwards.
    ClockRegression,
    /// An incomplete event exceeded its original receive-time deadline.
    Timeout,
    /// The semantic decoder or checked book application rejected a candidate.
    Application(CmeMdpBufferedError),
}
impl fmt::Display for CmeMdpMatchEventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CME match-event rejected: {self:?}")
    }
}
impl Error for CmeMdpMatchEventError {}
impl From<CmeMdpDecodeError> for CmeMdpMatchEventError {
    fn from(value: CmeMdpDecodeError) -> Self {
        Self::Decode(value)
    }
}
impl From<SbeDecodeError> for CmeMdpMatchEventError {
    fn from(value: SbeDecodeError) -> Self {
        Self::Sbe(value)
    }
}
impl From<CmeMdpBufferedError> for CmeMdpMatchEventError {
    fn from(value: CmeMdpBufferedError) -> Self {
        Self::Application(value)
    }
}
