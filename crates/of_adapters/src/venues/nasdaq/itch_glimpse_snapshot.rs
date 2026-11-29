//! Bounded displayed-order collection sealed by a GLIMPSE snapshot boundary.
//!
//! Key declarations and helpers are `ItchGlimpseSnapshotError`, `ItchGlimpseOrderSnapshot`. The
//! file is grouped under `crates/of_adapters/src/venues/nasdaq` beside `itch`, `itch_directory`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

use crate::{
    decode_glimpse5, ItchGlimpseDecodeError, ItchGlimpseMessage, ItchOrderBookRecovery,
    ItchOrderBookRecoveryError, ItchOrderBookSnapshot, ItchOrderBookSnapshotError,
};

/// Failure while collecting or installing a GLIMPSE order snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchGlimpseSnapshotError {
    /// The raw payload failed the pinned GLIMPSE/ITCH decoder.
    Decode(ItchGlimpseDecodeError),
    /// Order validation, duplicate detection, or bounded collection failed.
    Snapshot(ItchOrderBookSnapshotError),
    /// The destination rejected the snapshot before changing its book or state.
    Recovery(ItchOrderBookRecoveryError),
    /// Installation was requested before a valid terminal `G` was accepted.
    MissingSnapshotEnd,
    /// Input arrived after the snapshot was sealed; reset before collecting anew.
    AlreadyComplete {
        /// Sequence represented by the accepted terminal marker.
        sequence: u64,
    },
}

impl fmt::Display for ItchGlimpseSnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(formatter, "GLIMPSE snapshot decode failed: {error}"),
            Self::Snapshot(error) => write!(formatter, "GLIMPSE order collection failed: {error}"),
            Self::Recovery(error) => {
                write!(formatter, "GLIMPSE snapshot installation failed: {error}")
            }
            Self::MissingSnapshotEnd => {
                formatter.write_str("GLIMPSE order snapshot has no terminal G marker")
            }
            Self::AlreadyComplete { sequence } => write!(
                formatter,
                "GLIMPSE order snapshot is already complete at sequence {sequence}"
            ),
        }
    }
}

impl Error for ItchGlimpseSnapshotError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            Self::Snapshot(error) => Some(error),
            Self::Recovery(error) => Some(error),
            Self::MissingSnapshotEnd | Self::AlreadyComplete { .. } => None,
        }
    }
}

/// Bounded `A`/`F` order collector requiring a terminal GLIMPSE `G` marker.
///
/// Enabled by `nasdaq_itch`. Construction reserves order storage once; payload
/// admission, sealing, reset, and installation perform no heap allocation.
/// Orders are copied, so the host may reuse each receive buffer immediately.
/// Only complete raw `A`, `F`, and `G` payloads are accepted. Route directory
/// and administrative messages to their separate owners before calling this
/// collector; other ITCH message types are rejected without mutation.
///
/// A valid `G` seals the collector, including an empty snapshot. Further input
/// is rejected until reset. Installation atomically replaces the destination
/// book and sequence boundary but leaves it in `Replaying`, not `Live`.
/// The host still verifies snapshot provenance, transport/session continuity,
/// and metadata completeness, retains incrementals, and manages publication.
/// A terminal marker alone cannot establish those properties.
///
/// # Example
/// ```
/// use of_adapters::{ItchGlimpseOrderSnapshot, ItchOrderBookRecovery,
///     RecoveryState, SequenceDomain};
/// let mut snapshot = ItchGlimpseOrderSnapshot::new(8)?;
/// // An empty order snapshot, sealed at the provider's reported sequence 10.
/// snapshot.push_payload(b"G00000000000000000010")?;
/// let mut recovery = ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, 4)?;
/// snapshot.install_into(&mut recovery)?;
/// assert_eq!(recovery.state(), RecoveryState::Replaying);
/// assert_eq!(recovery.last_sequence(), Some(10));
/// // No retained incrementals in this example; otherwise replay/discard them first.
/// recovery.complete_replay()?;
/// assert_eq!(recovery.state(), RecoveryState::Live);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ItchGlimpseOrderSnapshot {
    orders: ItchOrderBookSnapshot,
    sequence: Option<u64>,
}

impl ItchGlimpseOrderSnapshot {
    // A service may use its own accepted book as the retransmission anchor.
    // This is scratch construction, never evidence from an untrusted terminal.
    pub(crate) fn capture_book(
        &mut self,
        sequence: u64,
        book: &crate::ItchOrderBook,
    ) -> Result<(), ItchGlimpseSnapshotError> {
        self.orders.reset();
        self.sequence = None;
        for order in book.iter() {
            self.orders
                .push_order(*order)
                .map_err(ItchGlimpseSnapshotError::Snapshot)?;
        }
        self.sequence = Some(sequence);
        Ok(())
    }
    /// Reserves storage for at most `capacity` displayed orders.
    ///
    /// # Errors
    /// Returns [`ItchGlimpseSnapshotError::Snapshot`] for zero capacity.
    pub fn new(capacity: usize) -> Result<Self, ItchGlimpseSnapshotError> {
        Ok(Self {
            orders: ItchOrderBookSnapshot::new(capacity)
                .map_err(ItchGlimpseSnapshotError::Snapshot)?,
            sequence: None,
        })
    }

    /// Returns the configured maximum order count.
    pub fn capacity(&self) -> usize {
        self.orders.capacity()
    }

    /// Returns the number of copied displayed orders.
    pub fn len(&self) -> usize {
        self.orders.len()
    }

    /// Returns whether no displayed orders have been collected.
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

    /// Returns the last represented ITCH sequence after a valid terminal marker.
    ///
    /// `None` means collection is incomplete; `Some(0)` is a valid boundary.
    pub const fn snapshot_sequence(&self) -> Option<u64> {
        self.sequence
    }

    /// Decodes and copies one order payload, or seals at a valid `G` marker.
    ///
    /// # Errors
    /// Returns [`ItchGlimpseSnapshotError::AlreadyComplete`] for any input after
    /// sealing, before decoding that input. Otherwise returns a wrapped decode
    /// or snapshot error for malformed payloads, unsupported ITCH types,
    /// invalid orders, duplicates, or capacity exhaustion. Every error leaves
    /// collected orders and the terminal boundary unchanged. The caller must
    /// decide whether a rejected message invalidates the entire capture;
    /// rejection does not automatically reset or poison the collector.
    pub fn push_payload(&mut self, payload: &[u8]) -> Result<(), ItchGlimpseSnapshotError> {
        if let Some(sequence) = self.sequence {
            return Err(ItchGlimpseSnapshotError::AlreadyComplete { sequence });
        }
        match decode_glimpse5(payload).map_err(ItchGlimpseSnapshotError::Decode)? {
            ItchGlimpseMessage::Itch(message) => self
                .orders
                .push_message(&message)
                .map_err(ItchGlimpseSnapshotError::Snapshot),
            ItchGlimpseMessage::SnapshotEnd { sequence } => {
                self.sequence = Some(sequence);
                Ok(())
            }
        }
    }

    /// Installs a sealed snapshot into the sequence/book recovery boundary.
    ///
    /// On success the destination is `Replaying`; account for retained entries
    /// through its replay/discard APIs before completing recovery. This
    /// collector remains sealed and unchanged, allowing installation into
    /// another destination or retry after a rejected destination is reset.
    ///
    /// # Errors
    /// Returns [`ItchGlimpseSnapshotError::MissingSnapshotEnd`] before `G`.
    /// Returns [`ItchGlimpseSnapshotError::Recovery`] for invalid destination
    /// lifecycle or insufficient book capacity. All errors preserve both the
    /// collector and the destination book, boundary, readiness, and replay count.
    pub fn install_into(
        &self,
        recovery: &mut ItchOrderBookRecovery,
    ) -> Result<(), ItchGlimpseSnapshotError> {
        let sequence = self
            .sequence
            .ok_or(ItchGlimpseSnapshotError::MissingSnapshotEnd)?;
        recovery
            .install_snapshot(sequence, self.orders.as_slice())
            .map_err(ItchGlimpseSnapshotError::Recovery)
    }

    /// Clears orders and the terminal boundary while retaining reserved capacity.
    pub fn reset(&mut self) {
        self.orders.reset();
        self.sequence = None;
    }
}
