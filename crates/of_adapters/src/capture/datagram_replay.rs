//! Deterministic replay of bounded, caller-owned datagram fixtures.
//!
//! Key declarations and helpers are `DatagramReplayBufferError`, `DatagramFixtureReplay`. The file
//! is grouped under `crates/of_adapters/src/capture` beside `capture_container`,
//! `datagram_capture`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use std::{error::Error, fmt};

use crate::DatagramBatch;

/// The receive buffer cannot hold the next complete fixture datagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatagramReplayBufferError {
    required: usize,
    available: usize,
}

impl DatagramReplayBufferError {
    /// Returns the number of bytes required for the next datagram.
    pub const fn required(self) -> usize {
        self.required
    }

    /// Returns the supplied receive buffer's length in bytes.
    pub const fn available(self) -> usize {
        self.available
    }
}

impl fmt::Display for DatagramReplayBufferError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "replay datagram requires {} bytes, buffer has {}",
            self.required, self.available
        )
    }
}

impl Error for DatagramReplayBufferError {}

/// Replays validated fixture datagrams into a reusable receive buffer.
///
/// The caller owns the fixture storage. Construction and replay allocate no
/// memory and perform no I/O, timing, decoding, or sequence filtering. Empty,
/// malformed, repeated, and out-of-order packets are preserved for fault tests.
/// Resource budgets are enforced by constructing a [`DatagramBatch`] first.
/// Rewinding this cursor does not reset any downstream decoder or book state.
///
/// # Example
/// ```
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, DatagramFixtureReplay};
/// let packets: &[&[u8]] = &[b"packet", b""];
/// let batch = DatagramBatch::new(packets, DatagramBatchLimits::new(2, 6, 6)?)?;
/// let mut replay = DatagramFixtureReplay::new(batch);
/// let mut receive = [0; 6];
/// assert_eq!(replay.next_into(&mut receive)?, Some(6));
/// assert_eq!(&receive, b"packet");
/// assert_eq!(replay.next_into(&mut receive)?, Some(0));
/// assert_eq!(replay.next_into(&mut receive)?, None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct DatagramFixtureReplay<'batch, 'data> {
    batch: DatagramBatch<'batch, 'data>,
    position: usize,
}

impl<'batch, 'data> DatagramFixtureReplay<'batch, 'data> {
    /// Creates a cursor at the beginning of an already budget-validated batch.
    pub const fn new(batch: DatagramBatch<'batch, 'data>) -> Self {
        Self { batch, position: 0 }
    }

    /// Returns the number of datagrams still available, including empty ones.
    pub const fn remaining(&self) -> usize {
        self.batch.len() - self.position
    }

    /// Restarts replay at the first datagram without changing the fixtures.
    pub fn rewind(&mut self) {
        self.position = 0;
    }

    /// Copies the next complete packet and advances by one datagram.
    ///
    /// Returns `Some(length)` on delivery, including `Some(0)` for an empty
    /// packet, or `None` at end of input. Bytes beyond `length` remain unchanged.
    /// End of input is stable until [`Self::rewind`] is called.
    ///
    /// # Errors
    /// Returns [`DatagramReplayBufferError`] if `destination` is too small.
    /// Both the entire destination and the cursor remain unchanged on error,
    /// so the same packet can be retried with a larger buffer. The cursor is
    /// committed only after copying; downstream decoding is a separate step
    /// and cannot roll back delivery.
    pub fn next_into(
        &mut self,
        destination: &mut [u8],
    ) -> Result<Option<usize>, DatagramReplayBufferError> {
        let Some(packet) = self.batch.get(self.position) else {
            return Ok(None);
        };
        if destination.len() < packet.len() {
            return Err(DatagramReplayBufferError {
                required: packet.len(),
                available: destination.len(),
            });
        }
        destination[..packet.len()].copy_from_slice(packet);
        self.position += 1;
        Ok(Some(packet.len()))
    }
}
