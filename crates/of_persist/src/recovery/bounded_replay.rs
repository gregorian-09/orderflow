//! Read-only bounded WAL snapshots with strict checksum-chain validation.
//!
//! Key declarations and helpers are `MarketDataWalReadAnchor`, `MarketDataWalReadLimits`,
//! `BoundedMarketDataWalRead`, `read_market_data_wal_bounded`, `invalid`, plus related private
//! support code. The file is grouped under `crates/of_persist/src/recovery` beside `checkpoint`,
//! `wal`; the enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::wal::{market_data_wal_checksum, MarketDataWalRecordHeader};

/// Trusted starting point for a WAL file or retained segment.
/// Hosts must obtain retained-segment anchors from a validated manifest; this
/// value must never be inferred from an untrusted first frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarketDataWalReadAnchor {
    next: MarketDataWalSequence,
    previous_checksum: u32,
}
impl MarketDataWalReadAnchor {
    /// Creates a trusted nonzero next sequence and preceding frame checksum.
    ///
    /// # Errors
    /// Rejects a zero sequence, which the WAL writer never emits.
    pub fn new(next: MarketDataWalSequence, previous_checksum: u32) -> PersistResult<Self> {
        if next.0 == 0 {
            return Err(invalid("WAL read anchor sequence must be nonzero"));
        }
        Ok(Self {
            next,
            previous_checksum,
        })
    }
    /// Returns the next frame sequence required by this anchor.
    pub const fn next_sequence(self) -> MarketDataWalSequence {
        self.next
    }
    /// Returns the preceding checksum required by this anchor.
    pub const fn previous_checksum(self) -> u32 {
        self.previous_checksum
    }
}
impl Default for MarketDataWalReadAnchor {
    fn default() -> Self {
        Self {
            next: MarketDataWalSequence(1),
            previous_checksum: 0,
        }
    }
}

/// Validated file-snapshot and materialization limits.
/// Memory includes the bounded raw snapshot, a pre-reserved record-slot vector,
/// and at most `payload_bytes` of copied matched payloads, excluding allocator
/// bookkeeping. Unmatched frames still undergo complete integrity validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarketDataWalReadLimits {
    scan_bytes: usize,
    records: usize,
    payload_bytes: usize,
}
impl MarketDataWalReadLimits {
    /// Validates scan bytes, matched record count and total copied payload bytes.
    ///
    /// # Errors
    /// Rejects scan bytes outside 1..=256 MiB, counts above 1,048,576 or copied
    /// payload bounds larger than the scan bound. Zero materialization is valid.
    pub fn new(scan_bytes: usize, records: usize, payload_bytes: usize) -> PersistResult<Self> {
        if !(1..=268_435_456).contains(&scan_bytes)
            || records > 1_048_576
            || payload_bytes > scan_bytes
        {
            return Err(invalid("invalid bounded WAL read limits"));
        }
        Ok(Self {
            scan_bytes,
            records,
            payload_bytes,
        })
    }
}

/// A fully validated WAL snapshot and its bounded selected records.
/// No partial result is returned on any I/O, framing, sequence or integrity error.
#[derive(Debug)]
pub struct BoundedMarketDataWalRead {
    records: Vec<MarketDataWalRecord>,
    next_anchor: MarketDataWalReadAnchor,
    bytes: usize,
    scanned_records: usize,
}
impl BoundedMarketDataWalRead {
    /// Borrows selected records in verified global sequence order.
    pub fn records(&self) -> &[MarketDataWalRecord] {
        &self.records
    }
    /// Transfers selected records without cloning payloads.
    pub fn into_records(self) -> Vec<MarketDataWalRecord> {
        self.records
    }
    /// Returns the verified anchor for the next segment.
    pub const fn next_anchor(&self) -> MarketDataWalReadAnchor {
        self.next_anchor
    }
    /// Returns bytes scanned, including unmatched frames.
    pub const fn scanned_bytes(&self) -> usize {
        self.bytes
    }
    /// Returns frames scanned, including unmatched frames.
    pub const fn scanned_records(&self) -> usize {
        self.scanned_records
    }
}

/// Reads a regular WAL file without creating it or opening it for append.
///
/// The bounded metadata-sized snapshot is read completely, followed by a one-byte
/// growth probe. Every frame must have valid magic/version/reserved bytes, known
/// kind, exact sequence, preceding checksum and checksum, including frames outside
/// the filter. Lengths are checked against remaining snapshot bytes before any
/// payload allocation. For a coherent live source, the host must supply an immutable
/// durable snapshot or coordinate the writer's flush/read boundary.
///
/// # Errors
/// Rejects missing/nonregular/growing/truncated/corrupt files, untrusted-anchor
/// discontinuity, exceeded bounds and allocation/I/O failures. No partial output
/// or filesystem write is performed; a successful result owns its copied records.
pub fn read_market_data_wal_bounded(
    path: impl AsRef<Path>,
    anchor: MarketDataWalReadAnchor,
    filter: MarketDataWalReplayFilter,
    limits: MarketDataWalReadLimits,
) -> PersistResult<BoundedMarketDataWalRead> {
    let mut file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(invalid("bounded WAL replay requires a regular file"));
    }
    let len = usize::try_from(metadata.len())
        .map_err(|_| invalid("WAL snapshot exceeds addressable storage"))?;
    if len > limits.scan_bytes {
        return Err(invalid("WAL snapshot exceeds scan budget"));
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(len)
        .map_err(|_| invalid("WAL snapshot allocation failed"))?;
    bytes.resize(len, 0);
    file.read_exact(&mut bytes)?;
    let mut extra = [0u8; 1];
    if file.read(&mut extra)? != 0 {
        return Err(invalid("WAL changed during bounded snapshot read"));
    }
    let mut records = Vec::new();
    records
        .try_reserve_exact(limits.records.min(bytes.len() / MARKET_DATA_WAL_HEADER_LEN))
        .map_err(|_| invalid("WAL record-slot reservation failed"))?;
    let mut next = anchor;
    let mut at = 0usize;
    let mut scanned = 0usize;
    let mut copied = 0usize;
    while at < bytes.len() {
        let header_end = at
            .checked_add(MARKET_DATA_WAL_HEADER_LEN)
            .ok_or_else(|| invalid("WAL frame length overflow"))?;
        let header = bytes
            .get(at..header_end)
            .ok_or_else(|| invalid("truncated WAL header"))?;
        if header[..4] != MARKET_DATA_WAL_MAGIC
            || word(header, 4) != MARKET_DATA_WAL_VERSION
            || header[60..64] != [0; 4]
        {
            return Err(invalid("unsupported WAL frame header"));
        }
        let kind = MarketDataWalRecordKind::from_u16(word(header, 6))
            .ok_or_else(|| invalid("unsupported WAL frame kind"))?;
        let sequence = MarketDataWalSequence(long(header, 8));
        if sequence != next.next
            || sequence.0 == u64::MAX
            || quad(header, 56) != next.previous_checksum
        {
            return Err(invalid("WAL sequence/checksum anchor discontinuity"));
        }
        let length = quad(header, 48) as usize;
        let end = header_end
            .checked_add(length)
            .ok_or_else(|| invalid("WAL payload length overflow"))?;
        let frame = bytes
            .get(at..end)
            .ok_or_else(|| invalid("truncated WAL payload"))?;
        let checksum = quad(header, 52);
        if market_data_wal_checksum(frame) != checksum {
            return Err(invalid("WAL frame checksum mismatch"));
        }
        let fields = MarketDataWalRecordHeader {
            sequence,
            kind,
            provider_sequence: long(header, 16),
            event_sequence: long(header, 24),
            ts_exchange_ns: long(header, 32),
            ts_recv_ns: long(header, 40),
        };
        if filter.matches(&fields) {
            copied = copied
                .checked_add(length)
                .ok_or_else(|| invalid("WAL copied-byte count overflow"))?;
            if records.len() == limits.records || copied > limits.payload_bytes {
                return Err(invalid("WAL materialization budget exceeded"));
            }
            let mut payload = Vec::new();
            payload
                .try_reserve_exact(length)
                .map_err(|_| invalid("WAL payload reservation failed"))?;
            payload.extend_from_slice(&bytes[header_end..end]);
            records.push(MarketDataWalRecord {
                sequence,
                kind,
                provider_sequence: fields.provider_sequence,
                event_sequence: fields.event_sequence,
                ts_exchange_ns: fields.ts_exchange_ns,
                ts_recv_ns: fields.ts_recv_ns,
                payload,
            });
        }
        next = MarketDataWalReadAnchor {
            next: MarketDataWalSequence(sequence.0 + 1),
            previous_checksum: checksum,
        };
        at = end;
        scanned += 1;
    }
    Ok(BoundedMarketDataWalRead {
        records,
        next_anchor: next,
        bytes: bytes.len(),
        scanned_records: scanned,
    })
}
fn invalid(message: &'static str) -> PersistError {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message).into()
}
fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}
fn quad(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}
fn long(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes([
        bytes[at],
        bytes[at + 1],
        bytes[at + 2],
        bytes[at + 3],
        bytes[at + 4],
        bytes[at + 5],
        bytes[at + 6],
        bytes[at + 7],
    ])
}
