//! Shared bounded record codec for distinct datagram and stream containers.
//!
//! Key declarations and helpers are `VERSION`, `CaptureContainerError`, `CaptureRecords`,
//! `read_container`, `read_tagged_container`, plus related private support code. The file is
//! grouped under `crates/of_adapters/src/capture` beside `datagram_capture`, `datagram_replay`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use crate::{DatagramBatch, DatagramBatchError, DatagramBatchLimits};
use std::{
    collections::TryReserveError,
    error::Error,
    fmt,
    io::{self, Read, Write},
    time::Duration,
};

pub(crate) const VERSION: u32 = 1;

/// Failure loading or writing an Orderflow fixture container.
///
/// Used by the stream capture facade. The datagram facade maps these variants
/// to its existing error type for compatibility. Limit errors use the shared
/// datagram batch vocabulary, interpreted as record count and payload bytes.
/// Reader consumption and I/O output prefixes cannot be rolled back.
#[derive(Debug)]
#[non_exhaustive]
pub enum CaptureContainerError {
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
    /// A configured record-count or payload-byte budget was exceeded.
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
    /// Data follows the last record declared by the file header.
    TrailingData,
}

impl fmt::Display for CaptureContainerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "capture container I/O failed: {error}"),
            Self::Allocation(error) => write!(f, "capture container allocation failed: {error}"),
            Self::InvalidMagic => f.write_str("invalid capture container signature"),
            Self::UnsupportedVersion { version } => {
                write!(f, "unsupported capture container version {version}")
            }
            Self::Truncated { field, record } => {
                write!(f, "truncated capture container {field}, record {record:?}")
            }
            Self::LengthOverflow => {
                f.write_str("capture container count or length is not representable")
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
            Self::TrailingData => {
                f.write_str("data follows the declared capture container records")
            }
        }
    }
}

impl Error for CaptureContainerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Allocation(error) => Some(error),
            Self::Limit(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug)]
/// Owned records published only after complete header, budget and EOF validation.
pub(crate) struct CaptureRecords {
    pub(crate) payloads: Vec<Vec<u8>>,
    pub(crate) offsets: Vec<Duration>,
    pub(crate) total_bytes: usize,
}

/// Reads one finite container; rejects transport identity before allocating records.
/// No partial result escapes, while consumed input remains consumed on failure.
pub(crate) fn read_container(
    reader: &mut impl Read,
    limits: DatagramBatchLimits,
    magic: [u8; 8],
) -> Result<CaptureRecords, CaptureContainerError> {
    read_records(reader, limits, magic, false).map(|(records, _)| records)
}

/// Reads the tagged envelope; tags are retained for facade-specific validation.
pub(crate) fn read_tagged_container(
    reader: &mut impl Read,
    limits: DatagramBatchLimits,
    magic: [u8; 8],
) -> Result<(CaptureRecords, Vec<u8>), CaptureContainerError> {
    read_records(reader, limits, magic, true)
}

fn read_records(
    reader: &mut impl Read,
    limits: DatagramBatchLimits,
    magic: [u8; 8],
    tagged: bool,
) -> Result<(CaptureRecords, Vec<u8>), CaptureContainerError> {
    let mut header = [0; 16];
    read_exact(reader, &mut header, "file header", None)?;
    if header[..8] != magic {
        return Err(CaptureContainerError::InvalidMagic);
    }
    let version = u32_at(&header[8..12]);
    if version != VERSION {
        return Err(CaptureContainerError::UnsupportedVersion { version });
    }
    let count = usize::try_from(u32_at(&header[12..16]))
        .map_err(|_| CaptureContainerError::LengthOverflow)?;
    if count > limits.max_datagrams() {
        return Err(CaptureContainerError::Limit(
            DatagramBatchError::TooManyDatagrams {
                count,
                max: limits.max_datagrams(),
            },
        ));
    }
    let mut payloads = Vec::new();
    let mut offsets = Vec::new();
    let mut tags = Vec::new();
    if tagged {
        tags.try_reserve_exact(count)
            .map_err(CaptureContainerError::Allocation)?;
    }
    payloads
        .try_reserve_exact(count)
        .map_err(CaptureContainerError::Allocation)?;
    offsets
        .try_reserve_exact(count)
        .map_err(CaptureContainerError::Allocation)?;
    let mut total_bytes = 0usize;
    for index in 0..count {
        let mut record = [0; 16];
        read_exact(reader, &mut record, "record header", Some(index))?;
        let nanoseconds = u32_at(&record[8..12]);
        if nanoseconds >= 1_000_000_000 {
            return Err(CaptureContainerError::InvalidNanoseconds {
                record: index,
                nanoseconds,
            });
        }
        let seconds = u64::from_le_bytes(record[..8].try_into().expect("fixed header width"));
        let offset = Duration::new(seconds, nanoseconds);
        if offsets.last().is_some_and(|previous| offset < *previous) {
            return Err(CaptureContainerError::ReversedOffset { record: index });
        }
        let length = usize::try_from(u32_at(&record[12..16]))
            .map_err(|_| CaptureContainerError::LengthOverflow)?;
        if length > limits.max_datagram_len() {
            return Err(CaptureContainerError::Limit(
                DatagramBatchError::DatagramTooLarge {
                    index,
                    length,
                    max: limits.max_datagram_len(),
                },
            ));
        }
        total_bytes = total_bytes
            .checked_add(length)
            .ok_or(CaptureContainerError::Limit(
                DatagramBatchError::TotalBytesOverflow,
            ))?;
        if total_bytes > limits.max_total_bytes() {
            return Err(CaptureContainerError::Limit(
                DatagramBatchError::TotalBytesTooLarge {
                    total: total_bytes,
                    max: limits.max_total_bytes(),
                },
            ));
        }
        if tagged {
            let mut tag = [0];
            read_exact(reader, &mut tag, "message kind", Some(index))?;
            tags.push(tag[0]);
        }
        payloads.push(read_payload(reader, length, index)?);
        offsets.push(offset);
    }
    require_eof(reader)?;
    Ok((
        CaptureRecords {
            payloads,
            offsets,
            total_bytes,
        },
        tags,
    ))
}

// The facade validates its schedule before entering this allocation-free writer.
pub(crate) fn write_container(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    offsets: &[Duration],
    magic: [u8; 8],
) -> Result<(), CaptureContainerError> {
    write_records(writer, batch, offsets, magic, |_| None)
}

/// Writes one tag per record. The facade validates tags and schedules first.
pub(crate) fn write_tagged_container(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    offsets: &[Duration],
    magic: [u8; 8],
    tag_for: impl Fn(usize) -> u8,
) -> Result<(), CaptureContainerError> {
    write_records(writer, batch, offsets, magic, |index| Some(tag_for(index)))
}

fn write_records(
    writer: &mut impl Write,
    batch: DatagramBatch<'_, '_>,
    offsets: &[Duration],
    magic: [u8; 8],
    tag_for: impl Fn(usize) -> Option<u8>,
) -> Result<(), CaptureContainerError> {
    let count = u32::try_from(batch.len()).map_err(|_| CaptureContainerError::LengthOverflow)?;
    for record in batch.iter() {
        u32::try_from(record.len()).map_err(|_| CaptureContainerError::LengthOverflow)?;
    }
    let mut header = [0; 16];
    header[..8].copy_from_slice(&magic);
    header[8..12].copy_from_slice(&VERSION.to_le_bytes());
    header[12..].copy_from_slice(&count.to_le_bytes());
    writer
        .write_all(&header)
        .map_err(CaptureContainerError::Io)?;
    for (index, (record, offset)) in batch.iter().zip(offsets).enumerate() {
        let mut header = [0; 16];
        header[..8].copy_from_slice(&offset.as_secs().to_le_bytes());
        header[8..12].copy_from_slice(&offset.subsec_nanos().to_le_bytes());
        header[12..].copy_from_slice(
            &u32::try_from(record.len())
                .expect("prevalidated payload length")
                .to_le_bytes(),
        );
        writer
            .write_all(&header)
            .map_err(CaptureContainerError::Io)?;
        if let Some(tag) = tag_for(index) {
            writer
                .write_all(&[tag])
                .map_err(CaptureContainerError::Io)?;
        }
        writer
            .write_all(record)
            .map_err(CaptureContainerError::Io)?;
    }
    Ok(())
}

fn u32_at(field: &[u8]) -> u32 {
    u32::from_le_bytes(field.try_into().expect("fixed header width"))
}

fn read_exact(
    reader: &mut impl Read,
    out: &mut [u8],
    field: &'static str,
    record: Option<usize>,
) -> Result<(), CaptureContainerError> {
    reader.read_exact(out).map_err(|error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            CaptureContainerError::Truncated { field, record }
        } else {
            CaptureContainerError::Io(error)
        }
    })
}

fn read_payload(
    reader: &mut impl Read,
    length: usize,
    index: usize,
) -> Result<Vec<u8>, CaptureContainerError> {
    let mut payload = Vec::new();
    let mut scratch = [0; 8192];
    let mut remaining = length;
    while remaining > 0 {
        let count = remaining.min(scratch.len());
        read_exact(reader, &mut scratch[..count], "payload", Some(index))?;
        payload
            .try_reserve_exact(count)
            .map_err(CaptureContainerError::Allocation)?;
        payload.extend_from_slice(&scratch[..count]);
        remaining -= count;
    }
    Ok(payload)
}

fn require_eof(reader: &mut impl Read) -> Result<(), CaptureContainerError> {
    loop {
        match reader.read(&mut [0]) {
            Ok(0) => return Ok(()),
            Ok(_) => return Err(CaptureContainerError::TrailingData),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(CaptureContainerError::Io(error)),
        }
    }
}
