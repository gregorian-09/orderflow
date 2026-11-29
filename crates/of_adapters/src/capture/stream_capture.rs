//! Bounded stream capture containers feeding host-timed replay.
//!
//! Key declarations and helpers are `STREAM_CAPTURE_MAGIC`, `STREAM_CAPTURE_VERSION`,
//! `StreamCaptureError`, `StreamCapture`, `write_stream_capture`. The file is grouped under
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
    CaptureContainerError, DatagramBatch, DatagramBatchLimits, TimedStreamFixtureReplay,
    TimedStreamReplayError,
};

/// Signature identifying stream chunks, distinct from datagram capture files.
pub const STREAM_CAPTURE_MAGIC: [u8; 8] = *b"OFSTCAP\0";
/// Supported version of the Orderflow stream fixture container.
pub const STREAM_CAPTURE_VERSION: u32 = capture_container::VERSION;

/// Failure loading or writing a stream capture container.
#[derive(Debug)]
#[non_exhaustive]
pub enum StreamCaptureError {
    /// The container violates its format, budgets, or underlying I/O contract.
    Container(CaptureContainerError),
    /// The writer rejected a missing or reversed chunk schedule before any I/O.
    Schedule(TimedStreamReplayError),
}

impl fmt::Display for StreamCaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Container(error) => write!(f, "stream {error}"),
            Self::Schedule(error) => error.fmt(f),
        }
    }
}

impl Error for StreamCaptureError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Container(error) => Some(error),
            Self::Schedule(error) => Some(error),
        }
    }
}

/// Owned, validated stream chunks and their nondecreasing arrival offsets.
///
/// Version 1 uses a 16-byte header: [`STREAM_CAPTURE_MAGIC`], little-endian
/// `u32` version and record count. Each record contains little-endian `u64`
/// elapsed seconds, `u32` nanoseconds and `u32` chunk length, followed by the
/// unchanged bytes. Nanoseconds must be below one billion. Empty chunks,
/// equal offsets and empty captures are valid; trailing bytes are rejected.
/// Datagram containers have a different signature and are rejected.
///
/// Chunks describe stream delivery, not protocol messages. No frame decoding,
/// wall-clock origin, connection identity, direction or WebSocket envelope is
/// stored. Hosts retain that context separately. Loading owns and allocates
/// payloads and metadata within [`DatagramBatchLimits`], interpreted as count,
/// per-chunk bytes and total payload bytes. Allocation overhead is additional.
/// Replay itself remains borrowed and allocation-free.
///
/// # Example
/// ```
/// use std::{io::Cursor, time::Duration};
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, StreamCapture,
///     TimedStreamFixtureReplay, TimedStreamReplayDecision, write_stream_capture};
/// let limits = DatagramBatchLimits::new(2, 3, 3)?;
/// let chunks: &[&[u8]] = &[b"abc", b""];
/// let batch = DatagramBatch::new(chunks, limits)?;
/// let offsets = [Duration::ZERO; 2];
/// let mut bytes = Vec::new();
/// write_stream_capture(&mut bytes, batch, &offsets)?;
/// let capture = StreamCapture::read_from(&mut Cursor::new(bytes), limits)?;
/// let chunks: Vec<_> = capture.chunks().collect();
/// let mut replay = TimedStreamFixtureReplay::new(
///     DatagramBatch::new(&chunks, capture.limits())?, capture.offsets())?;
/// let mut receive = [0; 2];
/// assert_eq!(replay.poll_into(Duration::ZERO, &mut receive)?,
///     TimedStreamReplayDecision::Delivered { length: 2, offset: Duration::ZERO });
/// assert_eq!(&receive, b"ab");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct StreamCapture {
    records: CaptureRecords,
    limits: DatagramBatchLimits,
}

impl StreamCapture {
    /// Loads one complete container from a buffered file reader.
    ///
    /// # Errors
    /// Returns file-open or [`Self::read_from`] errors without publishing partial data.
    pub fn open(
        path: impl AsRef<Path>,
        limits: DatagramBatchLimits,
    ) -> Result<Self, StreamCaptureError> {
        let file = File::open(path)
            .map_err(|error| StreamCaptureError::Container(CaptureContainerError::Io(error)))?;
        Self::read_from(&mut BufReader::new(file), limits)
    }

    /// Loads a finite container, publishing only complete validated owned data.
    ///
    /// Count is checked before metadata allocation; lengths and totals before
    /// payload reads. Payload allocation follows bounded successful reads, so a
    /// forged length does not immediately allocate its declared size. EOF is
    /// checked and may block on a live stream. Hosts own deadlines/cancellation.
    /// Consumed reader bytes are not rolled back on failure; reopen or rewind
    /// before retrying. All `Duration` offsets, including its maximum, are supported.
    ///
    /// # Errors
    /// Returns [`StreamCaptureError::Container`] for invalid identity/version,
    /// truncation, timestamps, budgets, trailing data, allocation or I/O failures.
    pub fn read_from(
        reader: &mut impl Read,
        limits: DatagramBatchLimits,
    ) -> Result<Self, StreamCaptureError> {
        let records = capture_container::read_container(reader, limits, STREAM_CAPTURE_MAGIC)
            .map_err(StreamCaptureError::Container)?;
        Ok(Self { records, limits })
    }

    /// Returns the retained chunk count, including empty chunks.
    pub fn len(&self) -> usize {
        self.records.payloads.len()
    }
    /// Returns whether there are no recorded chunks.
    pub fn is_empty(&self) -> bool {
        self.records.payloads.is_empty()
    }
    /// Returns total chunk payload bytes, excluding container headers.
    pub const fn total_bytes(&self) -> usize {
        self.records.total_bytes
    }
    /// Returns the budgets applied to loading, suitable for a replay batch.
    pub const fn limits(&self) -> DatagramBatchLimits {
        self.limits
    }
    /// Borrows arrival offsets in chunk order, including equal-offset bursts.
    pub fn offsets(&self) -> &[Duration] {
        &self.records.offsets
    }
    /// Borrows each chunk without copying; collect references to build a replay batch.
    pub fn chunks(&self) -> impl ExactSizeIterator<Item = &[u8]> + '_ {
        self.records.payloads.iter().map(Vec::as_slice)
    }
}

/// Writes a version-1 container from bounded stream chunks and arrival offsets.
///
/// Schedule and format-width validation finishes before any output. Encoding
/// allocates nothing and retains chunk boundaries, bytes and offsets. The host
/// owns file creation, buffering, flush/sync and atomic publication.
///
/// # Errors
/// Validation errors leave the writer untouched. I/O failures may leave a
/// written prefix; discard or atomically replace partial artifacts. An arbitrary
/// writer cannot be rolled back. No flush or durability guarantee is implied.
pub fn write_stream_capture(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    offsets: &[Duration],
) -> Result<(), StreamCaptureError> {
    TimedStreamFixtureReplay::new(batch, offsets).map_err(StreamCaptureError::Schedule)?;
    capture_container::write_container(writer, batch, offsets, STREAM_CAPTURE_MAGIC)
        .map_err(StreamCaptureError::Container)
}
