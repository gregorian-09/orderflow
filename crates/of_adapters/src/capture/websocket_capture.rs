//! Bounded, typed WebSocket application-message capture files.
//!
//! Key declarations and helpers are `decode_message_kind`, `encode_message_kind`,
//! `WEBSOCKET_CAPTURE_MAGIC`, `WEBSOCKET_CAPTURE_VERSION`, `WebSocketCaptureError`, plus related
//! private support code. The file is grouped under `crates/of_adapters/src/capture` beside
//! `capture_container`, `datagram_capture`; the enclosing directory separates this responsibility
//! from adjacent module concerns.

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
    websocket_replay::validate_websocket_fixture_payload,
    CaptureContainerError, DatagramBatch, DatagramBatchLimits, TimedWebSocketFixtureReplay,
    WebSocketFixtureMessageKind, WebSocketFixtureReplayError,
};

/// Decodes the stable message tags shared by message-only and session containers.
pub(crate) fn decode_message_kind(tag: u8) -> Option<WebSocketFixtureMessageKind> {
    match tag {
        1 => Some(WebSocketFixtureMessageKind::Text),
        2 => Some(WebSocketFixtureMessageKind::Binary),
        3 => Some(WebSocketFixtureMessageKind::Ping),
        4 => Some(WebSocketFixtureMessageKind::Pong),
        5 => Some(WebSocketFixtureMessageKind::Close),
        _ => None,
    }
}

/// Encodes existing message tags without depending on enum representation.
pub(crate) fn encode_message_kind(kind: WebSocketFixtureMessageKind) -> u8 {
    match kind {
        WebSocketFixtureMessageKind::Text => 1,
        WebSocketFixtureMessageKind::Binary => 2,
        WebSocketFixtureMessageKind::Ping => 3,
        WebSocketFixtureMessageKind::Pong => 4,
        WebSocketFixtureMessageKind::Close => 5,
    }
}

/// Signature identifying the Orderflow WebSocket application-message container.
pub const WEBSOCKET_CAPTURE_MAGIC: [u8; 8] = *b"OFWSCAP\0";
/// Supported version of the WebSocket application-message capture container.
pub const WEBSOCKET_CAPTURE_VERSION: u32 = capture_container::VERSION;

/// Failure loading or writing a typed WebSocket capture.
#[derive(Debug)]
#[non_exhaustive]
pub enum WebSocketCaptureError {
    /// Container format, budget, allocation or underlying I/O failure.
    Container(CaptureContainerError),
    /// Type-tag count, text UTF-8 or replay schedule validation failed.
    Replay(WebSocketFixtureReplayError),
    /// A file record's type tag is unsupported; no type is guessed.
    UnknownKind {
        /// Zero-based record index.
        index: usize,
        /// Rejected byte stored in the record header.
        tag: u8,
    },
}

impl fmt::Display for WebSocketCaptureError {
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

impl Error for WebSocketCaptureError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Container(error) => Some(error),
            Self::Replay(error) => Some(error),
            Self::UnknownKind { .. } => None,
        }
    }
}

/// Owned, validated complete data/control messages and their arrival offsets.
///
/// Version 1 begins with [`WEBSOCKET_CAPTURE_MAGIC`], little-endian `u32`
/// version and `u32` record count. Each record stores little-endian `u64`
/// elapsed seconds, `u32` nanoseconds, `u32` payload length, one type byte
/// (`1` text, `2` binary, `3` Ping, `4` Pong, `5` Close), then the unchanged payload.
/// Length excludes the type byte. Offsets are nondecreasing; nanoseconds must
/// be below one billion.
/// Empty messages, equal-offset bursts and empty captures are valid. Unknown
/// tags/versions, invalid text UTF-8 and trailing bytes are rejected.
///
/// This container describes complete application messages after transport
/// reassembly, including control payloads of at most 125 bytes. Close payloads
/// include optional network-order status bytes and a UTF-8 reason. It stores no
/// wire frames, transport disconnect/reconnect events, direction, connection
/// identity or wall-clock origin. Hosts retain that context separately.
/// Malformed application syntax is preserved for parser
/// fault replay. Payload and metadata allocations are bounded by count and
/// payload budgets in [`DatagramBatchLimits`]; allocator overhead is additional.
///
/// # Example
/// ```
/// use std::{io::Cursor, time::Duration};
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, WebSocketCapture,
///     WebSocketFixtureMessageKind as Kind, TimedWebSocketFixtureReplay,
///     write_websocket_capture};
/// let limits = DatagramBatchLimits::new(2, 2, 3)?;
/// let payloads: &[&[u8]] = &[b"{}", b"\xff"];
/// let kinds = [Kind::Text, Kind::Binary];
/// let mut bytes = Vec::new();
/// write_websocket_capture(&mut bytes, DatagramBatch::new(payloads, limits)?,
///     &kinds, &[Duration::ZERO; 2])?;
/// let capture = WebSocketCapture::read_from(&mut Cursor::new(bytes), limits)?;
/// let payloads: Vec<_> = capture.payloads().collect();
/// let mut replay = TimedWebSocketFixtureReplay::new(
///     DatagramBatch::new(&payloads, capture.limits())?, capture.kinds(), capture.offsets())?;
/// replay.poll_into(Duration::ZERO, &mut [0; 2])?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct WebSocketCapture {
    records: CaptureRecords,
    kinds: Vec<WebSocketFixtureMessageKind>,
    limits: DatagramBatchLimits,
}

impl WebSocketCapture {
    /// Loads one complete capture through a buffered file reader.
    ///
    /// # Errors
    /// Returns file-open or [`Self::read_from`] errors without publishing partial data.
    pub fn open(
        path: impl AsRef<Path>,
        limits: DatagramBatchLimits,
    ) -> Result<Self, WebSocketCaptureError> {
        let file = File::open(path)
            .map_err(|error| WebSocketCaptureError::Container(CaptureContainerError::Io(error)))?;
        Self::read_from(&mut BufReader::new(file), limits)
    }

    /// Loads a finite container and validates all message types/text before publication.
    ///
    /// The shared codec checks identity, counts, lengths, timestamps and EOF with
    /// bounded allocations. Count precedes metadata allocation, and payloads grow
    /// only after successful bounded reads. Tag and UTF-8 checks follow container
    /// validation. Storage is owned independently of the reader. The EOF check may
    /// block on a live stream; hosts own deadlines/cancellation. Consumed input is
    /// not rolled back on failure. Reopen or rewind the reader before retrying.
    ///
    /// # Errors
    /// Returns typed container/I/O, unsupported-tag or invalid-text failures.
    /// Only complete validated captures are returned.
    pub fn read_from(
        reader: &mut impl Read,
        limits: DatagramBatchLimits,
    ) -> Result<Self, WebSocketCaptureError> {
        let (records, tags) =
            capture_container::read_tagged_container(reader, limits, WEBSOCKET_CAPTURE_MAGIC)
                .map_err(WebSocketCaptureError::Container)?;
        let mut kinds = Vec::new();
        kinds.try_reserve_exact(tags.len()).map_err(|error| {
            WebSocketCaptureError::Container(CaptureContainerError::Allocation(error))
        })?;
        for (index, (tag, payload)) in tags.into_iter().zip(&records.payloads).enumerate() {
            let kind = decode_message_kind(tag)
                .ok_or(WebSocketCaptureError::UnknownKind { index, tag })?;
            validate_websocket_fixture_payload(payload, kind, index)
                .map_err(WebSocketCaptureError::Replay)?;
            kinds.push(kind);
        }
        Ok(Self {
            records,
            kinds,
            limits,
        })
    }

    /// Returns the complete message count, including empty messages.
    pub fn len(&self) -> usize {
        self.records.payloads.len()
    }
    /// Returns whether no messages were recorded.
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
    /// Borrows the validated type tags in message order.
    pub fn kinds(&self) -> &[WebSocketFixtureMessageKind] {
        &self.kinds
    }
    /// Borrows nondecreasing elapsed offsets in message order.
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
/// All type/text/schedule/format-width validation finishes before output.
/// Encoding allocates nothing. Hosts own file creation, buffering, flush/sync,
/// deadlines and atomic-file publication; this function never flushes implicitly.
///
/// # Errors
/// Validation errors leave the writer untouched. I/O errors may leave a written
/// prefix, which an arbitrary writer cannot roll back. Discard or atomically
/// replace partial artifacts according to host policy.
pub fn write_websocket_capture(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    kinds: &[WebSocketFixtureMessageKind],
    offsets: &[Duration],
) -> Result<(), WebSocketCaptureError> {
    TimedWebSocketFixtureReplay::new(batch, kinds, offsets)
        .map_err(WebSocketCaptureError::Replay)?;
    capture_container::write_tagged_container(
        writer,
        batch,
        offsets,
        WEBSOCKET_CAPTURE_MAGIC,
        |index| encode_message_kind(kinds[index]),
    )
    .map_err(WebSocketCaptureError::Container)
}
