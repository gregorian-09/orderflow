//! Preallocated append-only capture storage with an ordered replay cursor.
//!
//! Key declarations and helpers are `Record`, `PayloadQueue`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery` beside `transaction`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::ItchBufferedRecoveryError;

#[derive(Debug)]
struct Record {
    sequence: u64,
    offset: usize,
    length: usize,
}

/// Owns one capture's packed bytes and descriptors. Appends occur only before
/// replay starts (`cursor == 0`); replay advances the cursor without moving
/// payloads. Releasing the final entry clears both vectors together so the next
/// capture can reuse every reserved slot without compaction or allocation.
#[derive(Debug)]
pub(super) struct PayloadQueue {
    records: Vec<Record>,
    bytes: Vec<u8>,
    cursor: usize,
    max_messages: usize,
    max_bytes: usize,
}

impl PayloadQueue {
    pub(super) fn new(
        max_messages: usize,
        max_bytes: usize,
    ) -> Result<Self, ItchBufferedRecoveryError> {
        if max_messages == 0 || max_bytes == 0 {
            return Err(ItchBufferedRecoveryError::ZeroCapacity);
        }
        let mut records = Vec::new();
        records
            .try_reserve_exact(max_messages)
            .map_err(|_| ItchBufferedRecoveryError::BufferAllocationFailed)?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(max_bytes)
            .map_err(|_| ItchBufferedRecoveryError::BufferAllocationFailed)?;
        Ok(Self {
            records,
            bytes,
            cursor: 0,
            max_messages,
            max_bytes,
        })
    }

    pub(super) fn max_messages(&self) -> usize {
        self.max_messages
    }

    pub(super) fn max_bytes(&self) -> usize {
        self.max_bytes
    }

    pub(super) fn len(&self) -> usize {
        self.records.len() - self.cursor
    }

    pub(super) fn byte_len(&self) -> usize {
        self.records
            .get(self.cursor)
            .map_or(0, |record| self.bytes.len() - record.offset)
    }

    pub(super) fn check_push(&self, incoming: usize) -> Result<(), ItchBufferedRecoveryError> {
        // Admission is paused during replay. No append can follow a partial drain.
        debug_assert_eq!(self.cursor, 0);
        if self.records.len() >= self.max_messages {
            return Err(ItchBufferedRecoveryError::MessageCapacityExceeded {
                capacity: self.max_messages,
            });
        }
        if incoming > self.max_bytes - self.bytes.len() {
            return Err(ItchBufferedRecoveryError::ByteCapacityExceeded {
                capacity: self.max_bytes,
                retained: self.bytes.len(),
                incoming,
            });
        }
        Ok(())
    }

    // Only call after successful preflight and coordinator admission. Neither
    // vector can grow beyond its construction-time reservation here.
    pub(super) fn push_prechecked(&mut self, sequence: u64, payload: &[u8]) {
        debug_assert!(self.check_push(payload.len()).is_ok());
        self.records.push(Record {
            sequence,
            offset: self.bytes.len(),
            length: payload.len(),
        });
        self.bytes.extend_from_slice(payload);
    }

    pub(super) fn front(&self) -> Option<(u64, &[u8])> {
        self.records.get(self.cursor).map(|record| {
            (
                record.sequence,
                &self.bytes[record.offset..record.offset + record.length],
            )
        })
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (u64, &[u8])> {
        self.records[self.cursor..].iter().map(|record| {
            (
                record.sequence,
                &self.bytes[record.offset..record.offset + record.length],
            )
        })
    }

    // Release only after the coordinator applied or discarded this exact front.
    pub(super) fn release_front(&mut self) {
        debug_assert!(self.cursor < self.records.len());
        self.cursor += 1;
        if self.cursor == self.records.len() {
            self.reset();
        }
    }

    pub(super) fn reset(&mut self) {
        self.records.clear();
        self.bytes.clear();
        self.cursor = 0;
    }
}
