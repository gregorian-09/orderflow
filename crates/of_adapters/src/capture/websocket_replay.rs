//! Scheduled replay of complete, typed WebSocket application messages.
//!
//! Key declarations and helpers are `WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN`,
//! `WebSocketFixtureMessageKind`, `TimedWebSocketReplayDecision`, `WebSocketFixtureReplayError`,
//! `validate_websocket_fixture_payload`, plus related private support code. The file is grouped
//! under `crates/of_adapters/src/capture` beside `capture_container`, `datagram_capture`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt, str::Utf8Error, time::Duration};

use crate::{
    DatagramBatch, TimedDatagramFixtureReplay, TimedDatagramReplayDecision,
    TimedDatagramReplayError, WebSocketClosePayloadError, WebSocketFixtureClose,
};

/// Maximum control payload bytes accepted by fixture validation (RFC 6455 §5.5).
pub const WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN: usize = 125;

/// Type of a complete WebSocket data or control message in a fixture.
///
/// These tags describe messages after transport reassembly, without wire-frame
/// masking, fragmentation or connection lifecycle events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketFixtureMessageKind {
    /// A complete UTF-8 text message, validated before replay begins.
    Text,
    /// A complete binary message whose bytes remain opaque.
    Binary,
    /// An opaque Ping payload, at most 125 bytes, with no automatic Pong response.
    Ping,
    /// An opaque Pong payload, at most 125 bytes, with no correlation filtering.
    Pong,
    /// A validated Close payload, without automatic handshake or socket shutdown.
    Close,
}

/// Outcome of polling a scheduled WebSocket data or control message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimedWebSocketReplayDecision {
    /// The next message is not due; destination and message cursor are unchanged.
    Waiting {
        /// Next message's offset relative to the host's replay origin.
        next_offset: Duration,
    },
    /// One complete message was copied, including an empty message.
    Delivered {
        /// Copied payload bytes; the destination's remaining tail is unchanged.
        length: usize,
        /// Application message type retained independently of its payload.
        kind: WebSocketFixtureMessageKind,
        /// Original scheduled offset, retained when delivery is late.
        offset: Duration,
    },
    /// All fixture messages have been delivered.
    EndOfInput,
}

/// Invalid message tags, invalid text, or an underlying timing/buffer failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketFixtureReplayError {
    /// There must be exactly one type tag per complete message.
    KindsLength {
        /// Count of budget-validated payloads.
        messages: usize,
        /// Count of supplied type tags.
        kinds: usize,
    },
    /// A text-tagged payload is not UTF-8; binary payloads are not inspected.
    InvalidText {
        /// Zero-based index of the first invalid text message.
        index: usize,
        /// UTF-8 failure location and invalid sequence length.
        error: Utf8Error,
    },
    /// A Ping/Pong payload exceeds the protocol's control-message byte limit.
    ControlPayloadTooLarge {
        /// Zero-based index of the rejected control message.
        index: usize,
        /// Supplied payload bytes.
        length: usize,
        /// Maximum allowed control payload bytes.
        max: usize,
    },
    /// A Close payload has an unsupported status, invalid reason, length or size.
    InvalidClose {
        /// Zero-based index of the rejected Close message.
        index: usize,
        /// Structural Close payload validation failure.
        error: WebSocketClosePayloadError,
    },
    /// Schedule validation, a regressed sample, or an undersized receive buffer failed.
    Timing(TimedDatagramReplayError),
}

impl fmt::Display for WebSocketFixtureReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KindsLength { messages, kinds } => {
                write!(
                    f,
                    "WebSocket fixture has {messages} messages but {kinds} type tags"
                )
            }
            Self::InvalidText { index, error } => {
                write!(
                    f,
                    "WebSocket fixture text at index {index} is invalid: {error}"
                )
            }
            Self::ControlPayloadTooLarge { index, length, max } => write!(
                f,
                "WebSocket control message {index} contains {length} bytes, maximum is {max}"
            ),
            Self::InvalidClose { index, error } => {
                write!(f, "WebSocket Close at index {index} is invalid: {error}")
            }
            Self::Timing(error) => error.fmt(f),
        }
    }
}

impl Error for WebSocketFixtureReplayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidText { error, .. } => Some(error),
            Self::InvalidClose { error, .. } => Some(error),
            Self::Timing(error) => Some(error),
            Self::KindsLength { .. } | Self::ControlPayloadTooLarge { .. } => None,
        }
    }
}

/// Checks text/control payload structure without interpreting application syntax.
pub(crate) fn validate_websocket_fixture_payload(
    bytes: &[u8],
    kind: WebSocketFixtureMessageKind,
    index: usize,
) -> Result<(), WebSocketFixtureReplayError> {
    if kind == WebSocketFixtureMessageKind::Text {
        std::str::from_utf8(bytes)
            .map_err(|error| WebSocketFixtureReplayError::InvalidText { index, error })?;
    }
    if kind == WebSocketFixtureMessageKind::Close {
        WebSocketFixtureClose::decode(bytes)
            .map_err(|error| WebSocketFixtureReplayError::InvalidClose { index, error })?;
    }
    if matches!(
        kind,
        WebSocketFixtureMessageKind::Ping | WebSocketFixtureMessageKind::Pong
    ) && bytes.len() > WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN
    {
        return Err(WebSocketFixtureReplayError::ControlPayloadTooLarge {
            index,
            length: bytes.len(),
            max: WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN,
        });
    }
    Ok(())
}

/// Replays complete data/control messages using host-supplied elapsed samples.
///
/// The caller owns immutable payloads, type tags, offsets and the clock origin.
/// [`DatagramBatch`] supplies shared count/per-message/aggregate byte budgets;
/// its entries are interpreted as complete application messages. The existing
/// [`TimedDatagramFixtureReplay`] provides scheduling and whole-message copying.
/// Construction, polling, cloning and rewind allocate nothing and perform no I/O
/// or sleeping. Equal offsets represent bursts; late messages are never skipped.
///
/// This models the application-message boundary exposed by a WebSocket transport,
/// not raw frames. Text is validated as UTF-8 before any delivery; malformed JSON
/// remains valid fixture text for downstream parser fault tests. Binary is opaque.
/// Ping/Pong payloads are opaque and limited to 125 bytes; replay never generates
/// responses or filters unsolicited/repeated controls. Close payloads are validated
/// by [`WebSocketFixtureClose`]; they neither end replay nor close a connection.
/// Later fixture records are retained for host fault tests. No wire framing,
/// reconnect policy or handshake state is implied.
/// The host dispatches delivered bytes by tag and owns downstream parser/session
/// state. Rewind restarts only this cursor and its clock anchor.
///
/// # Example
/// ```
/// use std::time::Duration;
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, TimedWebSocketFixtureReplay,
///     TimedWebSocketReplayDecision, WebSocketFixtureMessageKind as Kind};
/// let payloads: &[&[u8]] = &[b"{}", b"\xff"];
/// let batch = DatagramBatch::new(payloads, DatagramBatchLimits::new(2, 2, 3)?)?;
/// let kinds = [Kind::Text, Kind::Binary];
/// let offsets = [Duration::ZERO; 2];
/// let mut replay = TimedWebSocketFixtureReplay::new(batch, &kinds, &offsets)?;
/// let mut receive = [0; 2];
/// assert_eq!(replay.poll_into(Duration::ZERO, &mut receive)?,
///     TimedWebSocketReplayDecision::Delivered {
///         length: 2, kind: Kind::Text, offset: Duration::ZERO });
/// assert_eq!(&receive, b"{}");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct TimedWebSocketFixtureReplay<'batch, 'data, 'kinds, 'schedule> {
    replay: TimedDatagramFixtureReplay<'batch, 'data, 'schedule>,
    kinds: &'kinds [WebSocketFixtureMessageKind],
}

impl<'batch, 'data, 'kinds, 'schedule>
    TimedWebSocketFixtureReplay<'batch, 'data, 'kinds, 'schedule>
{
    /// Validates type tags, text bytes and schedule before creating a cursor.
    ///
    /// Empty batches require empty tag and offset slices. Full `Duration`
    /// offsets are supported; no timestamp arithmetic or conversion is used.
    ///
    /// # Errors
    /// Checks tag count, then data/control payload validity in fixture order, then the
    /// underlying schedule. Returns typed failures without changing caller-owned input.
    pub fn new(
        batch: DatagramBatch<'batch, 'data>,
        kinds: &'kinds [WebSocketFixtureMessageKind],
        offsets: &'schedule [Duration],
    ) -> Result<Self, WebSocketFixtureReplayError> {
        if kinds.len() != batch.len() {
            return Err(WebSocketFixtureReplayError::KindsLength {
                messages: batch.len(),
                kinds: kinds.len(),
            });
        }
        for (index, (bytes, kind)) in batch.iter().zip(kinds).enumerate() {
            validate_websocket_fixture_payload(bytes, *kind, index)?;
        }
        let replay = TimedDatagramFixtureReplay::new(batch, offsets)
            .map_err(WebSocketFixtureReplayError::Timing)?;
        Ok(Self { replay, kinds })
    }

    /// Returns undelivered message count, including empty messages.
    pub const fn remaining(&self) -> usize {
        self.replay.remaining()
    }

    /// Returns the next message's scheduled offset, or `None` at EOF.
    pub fn next_offset(&self) -> Option<Duration> {
        self.replay.next_offset()
    }

    /// Returns the last successful sample, including waits/EOF; errors preserve it.
    pub const fn last_elapsed(&self) -> Option<Duration> {
        self.replay.last_elapsed()
    }

    /// Restarts messages and clears the clock anchor without resetting downstream state.
    ///
    /// Clone instead to independently retain current position and clock sample.
    pub fn rewind(&mut self) {
        self.replay.rewind();
    }

    /// Copies one due message in full, reports a wait, or reports stable EOF.
    ///
    /// Empty messages are deliveries and may use empty buffers. Successful waits
    /// and EOF change only the clock anchor. Late deliveries retain recorded
    /// offsets. Repeated polls at the same sample drain a burst in fixture order.
    ///
    /// # Errors
    /// [`WebSocketFixtureReplayError::Timing`] preserves the entire destination,
    /// cursor and prior clock anchor for clock regressions or undersized buffers.
    /// Messages are never partially copied. Clock validation applies at EOF too.
    /// A failed call may be retried at an earlier sample valid against the prior
    /// anchor. Downstream parser failures cannot roll back a successful delivery.
    pub fn poll_into(
        &mut self,
        elapsed: Duration,
        destination: &mut [u8],
    ) -> Result<TimedWebSocketReplayDecision, WebSocketFixtureReplayError> {
        let index = self.kinds.len() - self.remaining();
        let decision = self
            .replay
            .poll_into(elapsed, destination)
            .map_err(WebSocketFixtureReplayError::Timing)?;
        Ok(match decision {
            TimedDatagramReplayDecision::Waiting { next_offset } => {
                TimedWebSocketReplayDecision::Waiting { next_offset }
            }
            TimedDatagramReplayDecision::Delivered { length, offset } => {
                TimedWebSocketReplayDecision::Delivered {
                    length,
                    kind: self.kinds[index],
                    offset,
                }
            }
            TimedDatagramReplayDecision::EndOfInput => TimedWebSocketReplayDecision::EndOfInput,
        })
    }
}
