//! Deterministic replay of WebSocket messages and transport lifecycle observations.
//!
//! Key declarations and helpers are `WebSocketSessionEventKind`, `WebSocketSessionReplayDecision`,
//! `WebSocketSessionReplayError`, `validate_session_event`, `TimedWebSocketSessionReplay`. The file
//! is grouped under `crates/of_adapters/src/capture` beside `capture_container`,
//! `datagram_capture`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use std::{error::Error, fmt, str::Utf8Error, time::Duration};

use crate::{
    websocket_replay::validate_websocket_fixture_payload, DatagramBatch,
    TimedDatagramFixtureReplay, TimedDatagramReplayDecision, TimedDatagramReplayError,
    WebSocketFixtureMessageKind, WebSocketFixtureReplayError,
};

/// A recorded message or transport observation in a single host-defined session trace.
///
/// These are fixture events, not wire opcodes. No transition order is imposed:
/// repeated and out-of-order observations remain available for host fault tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketSessionEventKind {
    /// A complete data/control message, validated using the existing message contract.
    Message(WebSocketFixtureMessageKind),
    /// The host observed connection establishment; payload must be empty.
    Connected,
    /// The host observed transport disconnection, with an optional UTF-8 diagnostic.
    ///
    /// This is distinct from a Close message and does not claim an orderly handshake.
    Disconnected,
    /// A connection attempt failed, with an optional UTF-8 diagnostic.
    ///
    /// This event does not imply that a connection was previously established.
    ConnectFailed,
}

/// One timed session replay outcome; event delivery never applies host policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketSessionReplayDecision {
    /// The next event is not due; destination and event cursor remain unchanged.
    Waiting {
        /// Next event's elapsed offset from the host's replay origin.
        next_offset: Duration,
    },
    /// One complete event payload was delivered, including empty lifecycle markers.
    Delivered {
        /// Payload bytes copied; the unused destination tail is unchanged.
        length: usize,
        /// Message or lifecycle observation retained independently of payload bytes.
        kind: WebSocketSessionEventKind,
        /// Recorded offset, retained during late delivery.
        offset: Duration,
    },
    /// Every recorded event was delivered; disconnection alone does not mean EOF.
    EndOfInput,
}

/// Invalid event metadata/payloads or a timing/receive-buffer failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebSocketSessionReplayError {
    /// Each bounded payload must have exactly one event kind.
    KindsLength {
        /// Number of validated event payloads.
        events: usize,
        /// Number of supplied event kinds.
        kinds: usize,
    },
    /// A Connected marker contains bytes, which this format does not interpret.
    ConnectedPayload {
        /// Zero-based event index.
        index: usize,
        /// Rejected payload bytes.
        length: usize,
    },
    /// A disconnected/failed-connect diagnostic is not valid UTF-8.
    InvalidDiagnostic {
        /// Zero-based event index.
        index: usize,
        /// UTF-8 validation failure.
        error: Utf8Error,
    },
    /// A message violates the existing data/control payload contract.
    Message(WebSocketFixtureReplayError),
    /// The existing scheduler rejected a schedule, clock sample or receive buffer.
    Timing(TimedDatagramReplayError),
}

impl fmt::Display for WebSocketSessionReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KindsLength { events, kinds } => {
                write!(f, "WebSocket trace has {events} events but {kinds} kinds")
            }
            Self::ConnectedPayload { index, length } => write!(
                f,
                "WebSocket Connected event {index} has {length} unexpected bytes"
            ),
            Self::InvalidDiagnostic { index, error } => {
                write!(f, "invalid WebSocket diagnostic at event {index}: {error}")
            }
            Self::Message(error) => error.fmt(f),
            Self::Timing(error) => error.fmt(f),
        }
    }
}

impl Error for WebSocketSessionReplayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidDiagnostic { error, .. } => Some(error),
            Self::Message(error) => Some(error),
            Self::Timing(error) => Some(error),
            _ => None,
        }
    }
}

/// Validates event payload structure without imposing lifecycle transition policy.
pub(crate) fn validate_session_event(
    bytes: &[u8],
    kind: WebSocketSessionEventKind,
    index: usize,
) -> Result<(), WebSocketSessionReplayError> {
    match kind {
        WebSocketSessionEventKind::Message(kind) => {
            validate_websocket_fixture_payload(bytes, kind, index)
                .map_err(WebSocketSessionReplayError::Message)
        }
        WebSocketSessionEventKind::Connected if !bytes.is_empty() => {
            Err(WebSocketSessionReplayError::ConnectedPayload {
                index,
                length: bytes.len(),
            })
        }
        WebSocketSessionEventKind::Connected => Ok(()),
        WebSocketSessionEventKind::Disconnected | WebSocketSessionEventKind::ConnectFailed => {
            std::str::from_utf8(bytes)
                .map_err(|error| WebSocketSessionReplayError::InvalidDiagnostic { index, error })?;
            Ok(())
        }
    }
}

/// Replays a borrowed trace of complete messages and connection observations.
///
/// [`DatagramBatch`] enforces count, per-event and total payload budgets; entries
/// are interpreted as complete event payloads. Kinds, payload bytes and monotonic
/// elapsed offsets remain caller-owned. This cursor reuses the existing timed
/// datagram scheduler and allocates nothing, performs no I/O and never sleeps.
/// Equal offsets allow bursts and late events retain order and original offsets.
///
/// Connected markers require empty payloads. Disconnected and ConnectFailed
/// carry optional UTF-8 diagnostics under the same byte budgets as messages.
/// No connection state, automatic retry, handshake, heartbeat response or parser
/// reset is applied. Hosts dispatch events and own transition/session policy.
/// Close messages and disconnection observations are independent; records after
/// either remain available for fault replay. Only trace exhaustion denotes EOF.
/// Rewind resets this cursor and clock anchor, without changing downstream state.
///
/// # Example
/// ```
/// use std::time::Duration;
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, TimedWebSocketSessionReplay,
///     WebSocketSessionEventKind as Kind, WebSocketSessionReplayDecision};
/// let payloads: &[&[u8]] = &[b"", b"peer reset"];
/// let batch = DatagramBatch::new(payloads, DatagramBatchLimits::new(2, 10, 10)?)?;
/// let kinds = [Kind::Connected, Kind::Disconnected];
/// let offsets = [Duration::ZERO; 2];
/// let mut replay = TimedWebSocketSessionReplay::new(batch, &kinds, &offsets)?;
/// assert_eq!(replay.poll_into(Duration::ZERO, &mut [])?,
///     WebSocketSessionReplayDecision::Delivered {
///         length: 0, kind: Kind::Connected, offset: Duration::ZERO });
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct TimedWebSocketSessionReplay<'batch, 'data, 'kinds, 'schedule> {
    replay: TimedDatagramFixtureReplay<'batch, 'data, 'schedule>,
    kinds: &'kinds [WebSocketSessionEventKind],
}

impl<'batch, 'data, 'kinds, 'schedule>
    TimedWebSocketSessionReplay<'batch, 'data, 'kinds, 'schedule>
{
    /// Validates kinds, event payloads in fixture order, then the arrival schedule.
    ///
    /// Empty batches require empty kind and offset slices. All `Duration` offsets
    /// are supported without timestamp arithmetic or conversion.
    ///
    /// # Errors
    /// Returns typed metadata, event/message validation or schedule failures.
    /// No caller-owned input is modified and no partial cursor is returned.
    pub fn new(
        batch: DatagramBatch<'batch, 'data>,
        kinds: &'kinds [WebSocketSessionEventKind],
        offsets: &'schedule [Duration],
    ) -> Result<Self, WebSocketSessionReplayError> {
        if batch.len() != kinds.len() {
            return Err(WebSocketSessionReplayError::KindsLength {
                events: batch.len(),
                kinds: kinds.len(),
            });
        }
        for (index, (bytes, kind)) in batch.iter().zip(kinds).enumerate() {
            validate_session_event(bytes, *kind, index)?;
        }
        let replay = TimedDatagramFixtureReplay::new(batch, offsets)
            .map_err(WebSocketSessionReplayError::Timing)?;
        Ok(Self { replay, kinds })
    }

    /// Returns undelivered event count, including empty lifecycle markers/messages.
    pub const fn remaining(&self) -> usize {
        self.replay.remaining()
    }
    /// Returns the next event's scheduled offset, or `None` at EOF.
    pub fn next_offset(&self) -> Option<Duration> {
        self.replay.next_offset()
    }
    /// Returns the last successful sample, including waits/EOF; errors preserve it.
    pub const fn last_elapsed(&self) -> Option<Duration> {
        self.replay.last_elapsed()
    }
    /// Restarts event delivery and clears the clock anchor without host-state changes.
    ///
    /// Clone instead to retain an independent copy of position and clock anchor.
    pub fn rewind(&mut self) {
        self.replay.rewind();
    }

    /// Delivers one due event in full, reports a wait, or reports stable EOF.
    ///
    /// Empty events are deliveries distinct from waits/EOF. Successful waits and
    /// EOF update only the clock anchor. Delivery changes only its payload-length
    /// destination prefix; the host applies event policy after delivery commits.
    ///
    /// # Errors
    /// Regressed clocks (including at EOF) and insufficient receive buffers return
    /// [`WebSocketSessionReplayError::Timing`] with the entire destination, cursor
    /// and prior successful clock anchor unchanged. Retrying at an earlier sample
    /// valid against the unchanged anchor is permitted. No event is partially copied.
    pub fn poll_into(
        &mut self,
        elapsed: Duration,
        destination: &mut [u8],
    ) -> Result<WebSocketSessionReplayDecision, WebSocketSessionReplayError> {
        let index = self.kinds.len() - self.remaining();
        Ok(
            match self
                .replay
                .poll_into(elapsed, destination)
                .map_err(WebSocketSessionReplayError::Timing)?
            {
                TimedDatagramReplayDecision::Waiting { next_offset } => {
                    WebSocketSessionReplayDecision::Waiting { next_offset }
                }
                TimedDatagramReplayDecision::Delivered { length, offset } => {
                    WebSocketSessionReplayDecision::Delivered {
                        length,
                        offset,
                        kind: self.kinds[index],
                    }
                }
                TimedDatagramReplayDecision::EndOfInput => {
                    WebSocketSessionReplayDecision::EndOfInput
                }
            },
        )
    }
}
