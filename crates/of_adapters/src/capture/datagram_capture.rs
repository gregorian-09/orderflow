//! Versioned, bounded datagram capture I/O for deterministic timed replay.
//!
//! Key declarations and helpers are `DATAGRAM_CAPTURE_MAGIC`, `DATAGRAM_CAPTURE_VERSION`,
//! `DatagramCaptureError`, `DatagramCapture`, `write_datagram_capture`. The file is grouped under
//! `crates/of_adapters/src/capture` beside `capture_container`, `datagram_replay`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::{
    collections::TryReserveError,
    error::Error,
    fmt,
    fs::File,
    io::{self, BufReader, Read, Write},
    path::Path,
    time::Duration,
};

use crate::{
    DatagramBatch, DatagramBatchError, DatagramBatchLimits, TimedDatagramFixtureReplay,
    TimedDatagramReplayError,
};

/// Eight-byte signature of the Orderflow datagram fixture container.
pub const DATAGRAM_CAPTURE_MAGIC: [u8; 8] = *b"OFDGCAP\0";
/// Supported version of the Orderflow datagram fixture container.
pub const DATAGRAM_CAPTURE_VERSION: u32 = crate::capture_container::VERSION;

/// Failure loading or writing an Orderflow datagram fixture container.
#[derive(Debug)]
#[non_exhaustive]
pub enum DatagramCaptureError {
    /// The underlying reader, file, or writer failed.
    Io(io::Error),
    /// An allocation could not satisfy the validated capture limits.
    Allocation(TryReserveError),
    /// The fixed signature does not identify this container format.
    InvalidMagic,
    /// The container version is unsupported; no version is guessed.
    UnsupportedVersion {
        /// Version found in the file header.
        version: u32,
    },
    /// A header or payload ended before its declared boundary.
    Truncated {
        /// Fixed description of the incomplete field.
        field: &'static str,
        /// Zero-based record index, or `None` for the file header.
        record: Option<usize>,
    },
    /// A count or payload length cannot be represented by this format/platform.
    LengthOverflow,
    /// A configured packet-count or payload-byte budget was exceeded.
    Limit(DatagramBatchError),
    /// A timestamp's nanosecond component is outside `0..1_000_000_000`.
    InvalidNanoseconds {
        /// Zero-based record index.
        record: usize,
        /// Rejected nanosecond component.
        nanoseconds: u32,
    },
    /// A record's elapsed offset precedes the previous record's offset.
    ReversedOffset {
        /// Zero-based index of the first reversed record.
        record: usize,
    },
    /// Writing was rejected by the existing timed replay schedule contract.
    Schedule(TimedDatagramReplayError),
    /// Data follows the last record declared by the file header.
    TrailingData,
}

impl fmt::Display for DatagramCaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "datagram capture I/O failed: {error}"),
            Self::Allocation(error) => write!(f, "datagram capture allocation failed: {error}"),
            Self::InvalidMagic => f.write_str("invalid datagram capture signature"),
            Self::UnsupportedVersion { version } => {
                write!(f, "unsupported datagram capture version {version}")
            }
            Self::Truncated { field, record } => {
                write!(f, "truncated datagram capture {field}, record {record:?}")
            }
            Self::LengthOverflow => {
                f.write_str("datagram capture count or length is not representable")
            }
            Self::Limit(error) => error.fmt(f),
            Self::InvalidNanoseconds {
                record,
                nanoseconds,
            } => write!(
                f,
                "capture record {record} has invalid nanoseconds {nanoseconds}"
            ),
            Self::ReversedOffset { record } => write!(
                f,
                "capture offset at record {record} precedes its predecessor"
            ),
            Self::Schedule(error) => error.fmt(f),
            Self::TrailingData => f.write_str("data follows the declared datagram capture records"),
        }
    }
}

impl Error for DatagramCaptureError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Allocation(error) => Some(error),
            Self::Limit(error) => Some(error),
            Self::Schedule(error) => Some(error),
            _ => None,
        }
    }
}

/// An owned, fully validated capture of packet bytes and elapsed-time offsets.
///
/// Version 1 has a 16-byte header: [`DATAGRAM_CAPTURE_MAGIC`], little-endian
/// `u32` version, and little-endian `u32` record count. Each record has a
/// 16-byte header containing little-endian `u64` elapsed seconds, `u32`
/// nanoseconds, and `u32` payload length, followed by that many payload bytes.
/// Offsets are nondecreasing, with equality representing bursts. Empty packets
/// and empty captures are valid. No trailing bytes or unknown versions are accepted.
///
/// This control-plane loader allocates owned payloads and metadata under
/// [`DatagramBatchLimits`]. Limits apply to logical packet counts and payload
/// bytes; allocator overhead and fixed I/O scratch are additional. Malformed
/// packet contents remain unchanged for downstream fault replay. The format
/// carries elapsed offsets, not a wall-clock origin, channel identity, or
/// feed A/B provenance; hosts must retain those external context records.
///
/// # Example
/// ```
/// use std::{io::Cursor, time::Duration};
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, DatagramCapture,
///     TimedDatagramFixtureReplay, write_datagram_capture};
/// let limits = DatagramBatchLimits::new(2, 8, 16)?;
/// let packets: &[&[u8]] = &[b"tick", b""];
/// let batch = DatagramBatch::new(packets, limits)?;
/// let offsets = [Duration::from_millis(10); 2];
/// let mut encoded = Vec::new();
/// write_datagram_capture(&mut encoded, batch, &offsets)?;
/// let capture = DatagramCapture::read_from(&mut Cursor::new(encoded), limits)?;
/// let packets: Vec<_> = capture.datagrams().collect();
/// let batch = DatagramBatch::new(&packets, capture.limits())?;
/// let mut replay = TimedDatagramFixtureReplay::new(batch, capture.offsets())?;
/// let mut receive = [0; 8];
/// replay.poll_into(Duration::from_millis(10), &mut receive)?;
/// assert_eq!(&receive[..4], b"tick");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct DatagramCapture {
    packets: Vec<Vec<u8>>,
    offsets: Vec<Duration>,
    limits: DatagramBatchLimits,
    total_bytes: usize,
}

impl DatagramCapture {
    /// Loads one complete capture from a file through a buffered reader.
    ///
    /// # Errors
    /// Returns file-open errors or any validation/allocation/I/O error from
    /// [`Self::read_from`]. No partially loaded capture is returned.
    pub fn open(
        path: impl AsRef<Path>,
        limits: DatagramBatchLimits,
    ) -> Result<Self, DatagramCaptureError> {
        let file = File::open(path).map_err(DatagramCaptureError::Io)?;
        Self::read_from(&mut BufReader::new(file), limits)
    }

    /// Loads a complete version-1 container with explicit count and byte limits.
    ///
    /// Count is checked before reserving metadata; each payload length and the
    /// aggregate payload total are checked before reading its body. Payloads
    /// grow in bounded read chunks rather than allocating their declared length
    /// before any bytes arrive. Every timestamp is validated before publication.
    ///
    /// This is a finite-container API: it reads through the declared records and
    /// checks EOF, which may block on an open live stream. The host controls I/O
    /// timeouts/cancellation. On error, consumed reader bytes are not rolled back;
    /// only complete validated captures are returned. Reopen/rewind the source
    /// before retrying. Capture storage is independent of the reader's buffers.
    ///
    /// # Errors
    /// Returns typed format, truncation, timestamp, budget, allocation, trailing
    /// data or underlying I/O errors; unknown versions are rejected immediately.
    pub fn read_from(
        reader: &mut impl Read,
        limits: DatagramBatchLimits,
    ) -> Result<Self, DatagramCaptureError> {
        let records =
            crate::capture_container::read_container(reader, limits, DATAGRAM_CAPTURE_MAGIC)
                .map_err(DatagramCaptureError::from)?;
        Ok(Self {
            packets: records.payloads,
            offsets: records.offsets,
            limits,
            total_bytes: records.total_bytes,
        })
    }

    /// Returns the validated packet count, including empty packets.
    pub fn len(&self) -> usize {
        self.packets.len()
    }
    /// Returns whether the capture contains no packets.
    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }
    /// Returns the aggregate retained payload bytes, excluding container headers.
    pub const fn total_bytes(&self) -> usize {
        self.total_bytes
    }
    /// Returns the budgets used during loading, suitable for constructing a replay batch.
    pub const fn limits(&self) -> DatagramBatchLimits {
        self.limits
    }
    /// Borrows elapsed offsets in packet order, including equal-offset bursts.
    pub fn offsets(&self) -> &[Duration] {
        &self.offsets
    }
    /// Iterates over owned packet storage without copying payloads.
    ///
    /// Collect references into caller-owned storage to construct [`DatagramBatch`].
    pub fn datagrams(&self) -> impl ExactSizeIterator<Item = &[u8]> + '_ {
        self.packets.iter().map(Vec::as_slice)
    }
}

/// Writes one version-1 Orderflow capture from an already bounded datagram batch.
///
/// All schedule/count/length validation completes before the writer is called.
/// Encoding itself allocates nothing and preserves packet bytes and elapsed
/// offsets. The caller owns buffering, file creation and atomic-file publication.
///
/// # Errors
/// Schedule or format-width errors leave the writer untouched. Underlying I/O
/// errors may leave a written prefix; this function cannot roll back an arbitrary
/// `Write`. Discard or atomically replace partial artifacts according to host policy.
pub fn write_datagram_capture(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    offsets: &[Duration],
) -> Result<(), DatagramCaptureError> {
    TimedDatagramFixtureReplay::new(batch, offsets).map_err(DatagramCaptureError::Schedule)?;
    crate::capture_container::write_container(writer, batch, offsets, DATAGRAM_CAPTURE_MAGIC)
        .map_err(DatagramCaptureError::from)
}

impl From<crate::CaptureContainerError> for DatagramCaptureError {
    fn from(error: crate::CaptureContainerError) -> Self {
        use crate::CaptureContainerError as E;
        match error {
            E::Io(e) => Self::Io(e),
            E::Allocation(e) => Self::Allocation(e),
            E::InvalidMagic => Self::InvalidMagic,
            E::UnsupportedVersion { version } => Self::UnsupportedVersion { version },
            E::Truncated { field, record } => Self::Truncated { field, record },
            E::LengthOverflow => Self::LengthOverflow,
            E::Limit(e) => Self::Limit(e),
            E::InvalidNanoseconds {
                record,
                nanoseconds,
            } => Self::InvalidNanoseconds {
                record,
                nanoseconds,
            },
            E::ReversedOffset { record } => Self::ReversedOffset { record },
            E::TrailingData => Self::TrailingData,
        }
    }
}
