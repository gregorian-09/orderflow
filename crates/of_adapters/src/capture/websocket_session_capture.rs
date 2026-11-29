//! Bounded WebSocket session-event files for deterministic lifecycle replay.
//!
//! Key declarations and helpers are `WEBSOCKET_SESSION_CAPTURE_MAGIC`,
//! `WEBSOCKET_SESSION_CAPTURE_VERSION`, `WebSocketSessionCaptureError`, `WebSocketSessionCapture`,
//! `write_websocket_session_capture`, plus related private support code. The file is grouped under
//! `crates/of_adapters/src/capture` beside `capture_container`, `datagram_capture`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::{
    error::Error,
    fmt,
    fs::File,
    io::{BufReader, Read, Write},
    path::Path,
    time::Duration,
};

use crate::{
    capture_container::{self, CaptureRecords},
    websocket_capture::{decode_message_kind, encode_message_kind},
    websocket_session_replay::validate_session_event,
    CaptureContainerError, DatagramBatch, DatagramBatchLimits, TimedWebSocketSessionReplay,
    WebSocketSessionEventKind, WebSocketSessionReplayError,
};

/// Signature identifying the Orderflow WebSocket session-event container.
pub const WEBSOCKET_SESSION_CAPTURE_MAGIC: [u8; 8] = *b"OFWSEVT\0";
/// Supported version of the WebSocket session-event capture container.
pub const WEBSOCKET_SESSION_CAPTURE_VERSION: u32 = capture_container::VERSION;

/// Failure loading or writing a WebSocket session-event capture.
#[derive(Debug)]
#[non_exhaustive]
pub enum WebSocketSessionCaptureError {
    /// Container format, budget, allocation or underlying I/O failure.
    Container(CaptureContainerError),
    /// Event-kind count, event payload or replay schedule validation failed.
    Replay(WebSocketSessionReplayError),
    /// A file record's type tag is unsupported; no type is guessed.
    UnknownKind {
        /// Zero-based record index.
        index: usize,
        /// Rejected byte stored in the record header.
        tag: u8,
    },
}

impl fmt::Display for WebSocketSessionCaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Container(error) => write!(f, "WebSocket {error}"),
            Self::Replay(error) => error.fmt(f),
            Self::UnknownKind { index, tag } => {
                write!(f, "WebSocket capture record {index} has unknown kind {tag}")
            }
        }
    }
}

impl Error for WebSocketSessionCaptureError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Container(error) => Some(error),
            Self::Replay(error) => Some(error),
            Self::UnknownKind { .. } => None,
        }
    }
}

/// Owned complete WebSocket messages and transport lifecycle observations.
///
/// Version 1 uses a distinct [`WEBSOCKET_SESSION_CAPTURE_MAGIC`] signature and
/// the shared tagged record layout: little-endian `u32` version/count, then
/// records of `u64` elapsed seconds, `u32` nanoseconds, `u32` payload length,
/// one kind byte and unchanged payload bytes. All container integers are
/// little-endian. Message tags remain `1..=5`; `16` is Connected,
/// `17` Disconnected and `18` ConnectFailed. Length excludes
/// the tag. Unknown versions/tags and trailing bytes are rejected.
///
/// Payloads follow [`WebSocketSessionEventKind`]: Connected must be empty,
/// diagnostics are UTF-8 and messages reuse existing data/control validation.
/// Offsets are nondecreasing, including equal-offset bursts. Empty captures and
/// the full `Duration` range are supported. Loading owns payload/metadata
/// allocations within [`DatagramBatchLimits`], interpreted as event count and
/// payload byte budgets; allocator overhead is additional. No lifecycle order,
/// direction, connection identity or wall-clock origin is inferred.
///
/// # Example
/// ```
/// use std::{io::Cursor, time::Duration};
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, WebSocketSessionCapture,
///     WebSocketSessionEventKind as Kind, TimedWebSocketSessionReplay,
///     write_websocket_session_capture};
/// let limits = DatagramBatchLimits::new(2, 8, 8)?;
/// let payloads: &[&[u8]] = &[b"", b"reset"];
/// let kinds = [Kind::Connected, Kind::Disconnected];
/// let mut bytes = Vec::new();
/// write_websocket_session_capture(&mut bytes, DatagramBatch::new(payloads, limits)?,
///     &kinds, &[Duration::ZERO; 2])?;
/// let capture = WebSocketSessionCapture::read_from(&mut Cursor::new(bytes), limits)?;
/// let payloads: Vec<_> = capture.payloads().collect();
/// let mut replay = TimedWebSocketSessionReplay::new(
///     DatagramBatch::new(&payloads, capture.limits())?, capture.kinds(), capture.offsets())?;
/// replay.poll_into(Duration::ZERO, &mut [])?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct WebSocketSessionCapture {
    records: CaptureRecords,
    kinds: Vec<WebSocketSessionEventKind>,
    limits: DatagramBatchLimits,
}

impl WebSocketSessionCapture {
    /// Loads one complete capture through a buffered file reader.
    ///
    /// # Errors
    /// Returns file-open or [`Self::read_from`] errors without publishing partial data.
    pub fn open(
        path: impl AsRef<Path>,
        limits: DatagramBatchLimits,
    ) -> Result<Self, WebSocketSessionCaptureError> {
        let file = File::open(path).map_err(|error| {
            WebSocketSessionCaptureError::Container(CaptureContainerError::Io(error))
        })?;
        Self::read_from(&mut BufReader::new(file), limits)
    }

    /// Loads a finite container and validates all event kinds/payloads before publication.
    ///
    /// The shared codec checks identity, counts, lengths, timestamps and EOF with
    /// bounded allocations. Count precedes metadata allocation, and payloads grow
    /// only after successful bounded reads. Tag and event-payload checks follow container
    /// validation. Storage is owned independently of the reader. The EOF check may
    /// block on a live stream; hosts own deadlines/cancellation. Consumed input is
    /// not rolled back on failure. Reopen or rewind the reader before retrying.
    ///
    /// # Errors
    /// Returns typed container/I/O, unsupported-tag or event-payload failures.
    /// Only complete validated captures are returned.
    pub fn read_from(
        reader: &mut impl Read,
        limits: DatagramBatchLimits,
    ) -> Result<Self, WebSocketSessionCaptureError> {
        let (records, tags) = capture_container::read_tagged_container(
            reader,
            limits,
            WEBSOCKET_SESSION_CAPTURE_MAGIC,
        )
        .map_err(WebSocketSessionCaptureError::Container)?;
        let mut kinds = Vec::new();
        kinds.try_reserve_exact(tags.len()).map_err(|error| {
            WebSocketSessionCaptureError::Container(CaptureContainerError::Allocation(error))
        })?;
        for (index, (tag, payload)) in tags.into_iter().zip(&records.payloads).enumerate() {
            let kind = decode_session_kind(tag)
                .ok_or(WebSocketSessionCaptureError::UnknownKind { index, tag })?;
            validate_session_event(payload, kind, index)
                .map_err(WebSocketSessionCaptureError::Replay)?;
            kinds.push(kind);
        }
        Ok(Self {
            records,
            kinds,
            limits,
        })
    }

    /// Returns the complete event count, including empty markers/messages.
    pub fn len(&self) -> usize {
        self.records.payloads.len()
    }
    /// Returns whether no events were recorded.
    pub fn is_empty(&self) -> bool {
        self.records.payloads.is_empty()
    }
    /// Returns payload bytes retained, excluding type tags and container headers.
    pub const fn total_bytes(&self) -> usize {
        self.records.total_bytes
    }
    /// Returns the count and payload budgets applied during loading.
    pub const fn limits(&self) -> DatagramBatchLimits {
        self.limits
    }
    /// Borrows the validated type tags in event order.
    pub fn kinds(&self) -> &[WebSocketSessionEventKind] {
        &self.kinds
    }
    /// Borrows nondecreasing elapsed offsets in event order.
    pub fn offsets(&self) -> &[Duration] {
        &self.records.offsets
    }
    /// Borrows unchanged payloads; collect references to construct a replay batch.
    pub fn payloads(&self) -> impl ExactSizeIterator<Item = &[u8]> + '_ {
        self.records.payloads.iter().map(Vec::as_slice)
    }
}

/// Writes a typed version-1 capture from bounded payloads, kinds and elapsed offsets.
///
/// All kind/payload/schedule/format-width validation finishes before output.
/// Encoding allocates nothing. Hosts own file creation, buffering, flush/sync,
/// deadlines and atomic-file publication; this function never flushes implicitly.
///
/// # Errors
/// Validation errors leave the writer untouched. I/O errors may leave a written
/// prefix, which an arbitrary writer cannot roll back. Discard or atomically
/// replace partial artifacts according to host policy.
pub fn write_websocket_session_capture(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    kinds: &[WebSocketSessionEventKind],
    offsets: &[Duration],
) -> Result<(), WebSocketSessionCaptureError> {
    TimedWebSocketSessionReplay::new(batch, kinds, offsets)
        .map_err(WebSocketSessionCaptureError::Replay)?;
    capture_container::write_tagged_container(
        writer,
        batch,
        offsets,
        WEBSOCKET_SESSION_CAPTURE_MAGIC,
        |index| encode_session_kind(kinds[index]),
    )
    .map_err(WebSocketSessionCaptureError::Container)
}

// Message tags share one mapping with the existing message-only container.
fn decode_session_kind(tag: u8) -> Option<WebSocketSessionEventKind> {
    match tag {
        16 => Some(WebSocketSessionEventKind::Connected),
        17 => Some(WebSocketSessionEventKind::Disconnected),
        18 => Some(WebSocketSessionEventKind::ConnectFailed),
        _ => decode_message_kind(tag).map(WebSocketSessionEventKind::Message),
    }
}

fn encode_session_kind(kind: WebSocketSessionEventKind) -> u8 {
    match kind {
        WebSocketSessionEventKind::Connected => 16,
        WebSocketSessionEventKind::Disconnected => 17,
        WebSocketSessionEventKind::ConnectFailed => 18,
        WebSocketSessionEventKind::Message(kind) => encode_message_kind(kind),
    }
}
