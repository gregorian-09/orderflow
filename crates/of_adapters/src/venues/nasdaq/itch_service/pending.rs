//! Sorted descriptors over append-only payload storage; no arrival reordering loss.
//!
//! Key declarations and helpers are `Record`, `Pending`, `receipt_tests`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_service` beside `contracts`, `controller`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::ItchServiceError as Error;
use crate::{itch::decode_itch5, moldupd64::MoldUdp64Packet};

#[derive(Debug)]
struct Record {
    sequence: u64,
    offset: usize,
    length: usize,
    received_ns: u64,
    retransmission: bool,
}
#[derive(Debug)]
pub(super) struct Pending {
    records: Vec<Record>,
    bytes: Vec<u8>,
    max_messages: usize,
    max_bytes: usize,
}
impl Pending {
    pub(super) fn new(max_messages: usize, max_bytes: usize) -> Result<Self, Error> {
        let mut records = Vec::new();
        let mut bytes = Vec::new();
        records
            .try_reserve_exact(max_messages)
            .map_err(|_| Error::Capacity)?;
        bytes
            .try_reserve_exact(max_bytes)
            .map_err(|_| Error::Capacity)?;
        Ok(Self {
            records,
            bytes,
            max_messages,
            max_bytes,
        })
    }
    pub(super) fn len(&self) -> usize {
        self.records.len()
    }
    pub(super) fn bytes(&self) -> usize {
        self.bytes.len()
    }
    pub(super) fn reset(&mut self) {
        self.records.clear();
        self.bytes.clear();
    }
    pub(super) fn iter(&self) -> impl Iterator<Item = (u64, &[u8])> {
        self.records
            .iter()
            .map(|r| (r.sequence, &self.bytes[r.offset..r.offset + r.length]))
    }
    // The entire packet is validated and budgeted before changing any descriptor.
    pub(super) fn admit(
        &mut self,
        packet: &MoldUdp64Packet<'_>,
        anchor: Option<u64>,
        received_ns: u64,
        retransmission: bool,
    ) -> Result<(), Error> {
        let mut added = 0usize;
        let mut bytes = 0usize;
        for message in packet.messages() {
            let seq = message.sequence();
            let payload = message.payload();
            if seq == 0 || seq == u64::MAX {
                return Err(Error::Protocol);
            }
            decode_itch5(payload).map_err(|_| Error::Protocol)?;
            if anchor.is_some_and(|anchor| seq <= anchor) {
                continue;
            }
            match self.records.binary_search_by_key(&seq, |r| r.sequence) {
                Ok(index) => {
                    let r = &self.records[index];
                    if payload != &self.bytes[r.offset..r.offset + r.length] {
                        return Err(Error::ConflictingReplay);
                    }
                }
                Err(_) => {
                    added = added.checked_add(1).ok_or(Error::Capacity)?;
                    bytes = bytes.checked_add(payload.len()).ok_or(Error::Capacity)?;
                }
            }
        }
        if added > self.max_messages - self.records.len()
            || bytes > self.max_bytes - self.bytes.len()
        {
            return Err(Error::Capacity);
        }
        for message in packet.messages() {
            let sequence = message.sequence();
            if anchor.is_some_and(|anchor| sequence <= anchor) {
                continue;
            }
            if let Err(index) = self.records.binary_search_by_key(&sequence, |r| r.sequence) {
                let offset = self.bytes.len();
                let payload = message.payload();
                self.bytes.extend_from_slice(payload);
                self.records.insert(
                    index,
                    Record {
                        sequence,
                        offset,
                        length: payload.len(),
                        received_ns,
                        retransmission,
                    },
                );
            }
        }
        Ok(())
    }
    pub(super) fn provenance(&self, sequence: u64) -> Option<super::ServiceMessage> {
        self.records
            .binary_search_by_key(&sequence, |record| record.sequence)
            .ok()
            .map(|index| {
                let record = &self.records[index];
                super::ServiceMessage {
                    sequence,
                    received_ns: record.received_ns,
                    retransmission: record.retransmission,
                }
            })
    }
    pub(super) fn missing(&self, anchor: u64, target: u64) -> Option<(u64, u16)> {
        if anchor >= target {
            return None;
        }
        let mut expected = anchor.checked_add(1)?;
        for record in &self.records {
            if record.sequence < expected {
                continue;
            }
            if record.sequence > expected {
                return Some((expected, (record.sequence - expected).min(65_534) as u16));
            }
            if expected == target {
                return None;
            }
            expected = expected.checked_add(1)?;
        }
        (expected <= target).then(|| (expected, (target - expected + 1).min(65_534) as u16))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moldupd64::encode_moldupd64_packet;
    fn packet(seq: u64, payloads: &[&[u8]]) -> Vec<u8> {
        let mut bytes = vec![0; 1024];
        let n = encode_moldupd64_packet(b"SESSION001", seq, payloads, &mut bytes).unwrap();
        bytes.truncate(n);
        bytes
    }
    fn admit(pending: &mut Pending, seq: u64, payloads: &[&[u8]]) -> Result<(), Error> {
        let bytes = packet(seq, payloads);
        pending.admit(
            &MoldUdp64Packet::decode(&bytes, 128).unwrap(),
            Some(10),
            0,
            false,
        )
    }
    fn event(code: u8) -> [u8; 12] {
        let mut bytes = [0; 12];
        bytes[0] = b'S';
        bytes[11] = code;
        bytes
    }
    #[test]
    fn reorder_duplicates_and_conflicts_preserve_unique_wire_evidence() {
        let mut pending = Pending::new(3, 36).unwrap();
        let wire = event(b'Q');
        admit(&mut pending, 13, &[&wire]).unwrap();
        assert_eq!(pending.missing(10, 13), Some((11, 2)));
        admit(&mut pending, 11, &[&wire]).unwrap();
        assert_eq!(pending.missing(10, 13), Some((12, 1)));
        admit(&mut pending, 12, &[&wire]).unwrap();
        admit(&mut pending, 12, &[&wire]).unwrap();
        assert_eq!(
            pending.iter().map(|(s, _)| s).collect::<Vec<_>>(),
            [11, 12, 13]
        );
        assert_eq!((pending.len(), pending.bytes()), (3, 36));
        assert_eq!(pending.missing(10, 13), None);
        assert_eq!(
            admit(&mut pending, 12, &[&event(b'C')]),
            Err(Error::ConflictingReplay)
        );
        assert!(pending.iter().all(|(_, payload)| payload == wire));
    }
    #[test]
    fn whole_packet_capacity_and_late_decode_errors_preserve_prior_storage() {
        let mut pending = Pending::new(2, 24).unwrap();
        let wire = event(b'Q');
        admit(&mut pending, 11, &[&wire]).unwrap();
        assert_eq!(
            admit(&mut pending, 12, &[&wire, b"bad"]),
            Err(Error::Protocol)
        );
        assert_eq!(
            admit(&mut pending, 12, &[&wire, &wire]),
            Err(Error::Capacity)
        );
        assert_eq!((pending.len(), pending.bytes()), (1, 12));
        assert_eq!(pending.iter().next(), Some((11, wire.as_slice())));
        admit(&mut pending, 12, &[&wire]).unwrap();
        assert_eq!(pending.missing(10, 12), None);
    }
    #[test]
    fn requests_are_bounded_and_snapshot_coverage_never_overflows_sequence_math() {
        let pending = Pending::new(1, 12).unwrap();
        assert_eq!(pending.missing(0, u64::MAX), Some((1, 65_534)));
        assert_eq!(pending.missing(u64::MAX - 1, u64::MAX), Some((u64::MAX, 1)));
        assert_eq!(pending.missing(u64::MAX, u64::MAX), None);
        assert_eq!(pending.missing(20, 10), None);
    }
}

#[cfg(test)]
mod receipt_tests {
    use super::*;
    #[test]
    fn retained_duplicates_do_not_rewrite_first_delivery_evidence() {
        let mut wire = [0u8; 12];
        wire[0] = b'S';
        wire[11] = b'Q';
        let mut bytes = [0u8; 64];
        let count =
            crate::moldupd64::encode_moldupd64_packet(b"SESSION001", 11, &[&wire], &mut bytes)
                .unwrap();
        let packet = MoldUdp64Packet::decode(&bytes[..count], 128).unwrap();
        let mut pending = Pending::new(2, 64).unwrap();
        pending.admit(&packet, Some(10), 100, false).unwrap();
        pending.admit(&packet, Some(10), 200, true).unwrap();
        let evidence = pending.provenance(11).unwrap();
        assert_eq!(evidence.received_ns, 100);
        assert!(!evidence.retransmission);
        assert_eq!(pending.len(), 1);
    }
}
