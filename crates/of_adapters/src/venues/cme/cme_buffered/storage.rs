//! Preallocated packed bytes with sorted packet descriptors and A/B provenance.
//!
//! Key declarations and helpers are `Record`, `PacketStore`. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_buffered` beside `application`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::{
    contracts::source_bit, CmeMdpBufferedError as Error, CmeMdpFeed, CmeMdpRetainedPacket,
    CmeMdpRetentionFailure, CmeMdpRetentionLimits, CmeMdpUdpPacket,
};

#[derive(Debug)]
struct Record {
    sequence: u32,
    offset: usize,
    length: usize,
    first_source: CmeMdpFeed,
    sources: u8,
}

pub(super) struct PacketStore {
    records: Vec<Record>,
    bytes: Vec<u8>,
    limits: CmeMdpRetentionLimits,
}
impl PacketStore {
    pub(super) fn new(limits: CmeMdpRetentionLimits) -> Result<Self, Error> {
        let mut records = Vec::new();
        records
            .try_reserve_exact(limits.packets())
            .map_err(|_| Error::AllocationFailed)?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(limits.bytes())
            .map_err(|_| Error::AllocationFailed)?;
        Ok(Self {
            records,
            bytes,
            limits,
        })
    }
    pub(super) fn len(&self) -> usize {
        self.records.len()
    }
    pub(super) fn byte_len(&self) -> usize {
        self.bytes.len()
    }
    pub(super) fn last_sequence(&self) -> Option<u32> {
        self.records.last().map(|r| r.sequence)
    }
    pub(super) fn view(&self, index: usize) -> Option<CmeMdpRetainedPacket<'_>> {
        let r = self.records.get(index)?;
        let bytes = &self.bytes[r.offset..r.offset + r.length];
        Some(CmeMdpRetainedPacket {
            bytes,
            packet: CmeMdpUdpPacket::decode(bytes)
                .expect("owned packets are validated before storage"),
            first_source: r.first_source,
            sources: r.sources,
        })
    }
    pub(super) fn insert(
        &mut self,
        source: CmeMdpFeed,
        packet: CmeMdpUdpPacket<'_>,
        bytes: &[u8],
    ) -> Result<bool, CmeMdpRetentionFailure> {
        let index = match self
            .records
            .binary_search_by_key(&packet.sequence(), |r| r.sequence)
        {
            Ok(index) => {
                let r = &mut self.records[index];
                if self.bytes[r.offset..r.offset + r.length] != *bytes {
                    return Err(CmeMdpRetentionFailure::ConflictingCopy);
                }
                r.sources |= source_bit(source);
                return Ok(false);
            }
            Err(index) => index,
        };
        if self.records.len() == self.limits.packets() {
            return Err(CmeMdpRetentionFailure::PacketCapacity);
        }
        if bytes.len() > self.limits.bytes() - self.bytes.len() {
            return Err(CmeMdpRetentionFailure::ByteCapacity);
        }
        let record = Record {
            sequence: packet.sequence(),
            offset: self.bytes.len(),
            length: bytes.len(),
            first_source: source,
            sources: source_bit(source),
        };
        self.bytes.extend_from_slice(bytes);
        self.records.insert(index, record);
        Ok(true)
    }
    pub(super) fn clear(&mut self) {
        self.records.clear();
        self.bytes.clear();
    }
}
