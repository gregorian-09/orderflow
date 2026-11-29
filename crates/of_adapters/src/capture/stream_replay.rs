//! Allocation-free replay of bounded byte-stream fixture chunks.
//!
//! Key declarations and helpers are `StreamReplayBufferError`, `StreamFixtureReplay`. The file is
//! grouped under `crates/of_adapters/src/capture` beside `capture_container`, `datagram_capture`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use std::{error::Error, fmt};

use crate::DatagramBatch;

/// A nonempty fixture chunk cannot make progress through an empty buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamReplayBufferError;

impl fmt::Display for StreamReplayBufferError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("stream replay requires a nonempty receive buffer")
    }
}

impl Error for StreamReplayBufferError {}

/// Replays recorded byte-stream chunks into caller-owned receive storage.
///
/// Each call reads at most one recorded chunk, splitting it across calls when
/// necessary. Chunk boundaries describe fixture delivery, not protocol messages:
/// a chunk may contain partial or multiple frames. Empty chunks are preserved.
/// Construction and replay allocate no memory and perform no I/O or scheduling.
///
/// The validated [`DatagramBatch`] supplies shared count, per-chunk byte and
/// aggregate byte budgets; its entries are interpreted here as stream chunks.
/// The caller retains ownership of all fixture storage. Rewinding does not
/// reset downstream framing, decoding, or session state.
///
/// # Example
/// ```
/// use of_adapters::{DatagramBatch, DatagramBatchLimits, StreamFixtureReplay};
/// let chunks: &[&[u8]] = &[b"abc", b""];
/// let batch = DatagramBatch::new(chunks, DatagramBatchLimits::new(2, 3, 3)?)?;
/// let mut replay = StreamFixtureReplay::new(batch);
/// let mut receive = [0; 2];
/// assert_eq!(replay.next_into(&mut receive)?, Some(2));
/// assert_eq!(&receive, b"ab");
/// assert_eq!(replay.next_into(&mut receive)?, Some(1));
/// assert_eq!(receive[0], b'c');
/// assert_eq!(replay.next_into(&mut receive)?, Some(0));
/// assert_eq!(replay.next_into(&mut receive)?, None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct StreamFixtureReplay<'chunks, 'data> {
    batch: DatagramBatch<'chunks, 'data>,
    chunk_index: usize,
    chunk_offset: usize,
    remaining_bytes: usize,
}

impl<'chunks, 'data> StreamFixtureReplay<'chunks, 'data> {
    /// Creates a cursor at the start of already budget-validated fixture chunks.
    pub const fn new(batch: DatagramBatch<'chunks, 'data>) -> Self {
        Self {
            remaining_bytes: batch.total_bytes(),
            batch,
            chunk_index: 0,
            chunk_offset: 0,
        }
    }

    /// Returns the number of remaining chunks, including partial and empty ones.
    pub const fn remaining_chunks(&self) -> usize {
        self.batch.len() - self.chunk_index
    }

    /// Returns the number of fixture bytes still to be delivered.
    pub const fn remaining_bytes(&self) -> usize {
        self.remaining_bytes
    }

    /// Restarts at the first chunk without changing the fixture storage.
    pub fn rewind(&mut self) {
        self.chunk_index = 0;
        self.chunk_offset = 0;
        self.remaining_bytes = self.batch.total_bytes();
    }

    /// Copies the next chunk or its next fitting prefix into `destination`.
    ///
    /// Returns `Some(length)` for delivery, including `Some(0)` for a recorded
    /// empty chunk. Only `None` denotes end of input, which is stable until
    /// [`Self::rewind`]. Unlike [`std::io::Read`], zero length is not EOF.
    /// Bytes beyond the delivered prefix remain unchanged. A call never
    /// coalesces adjacent chunks. An empty buffer may consume an empty chunk
    /// or observe EOF. Replay EOF does not validate protocol completeness;
    /// the host must check its downstream framer separately.
    ///
    /// # Errors
    /// Returns [`StreamReplayBufferError`] when a nonempty chunk remains but
    /// `destination` is empty. Cursor state and destination remain unchanged
    /// on error, so the same bytes can be retried with a nonempty buffer.
    /// Successful delivery commits the cursor before downstream processing.
    pub fn next_into(
        &mut self,
        destination: &mut [u8],
    ) -> Result<Option<usize>, StreamReplayBufferError> {
        let Some(chunk) = self.batch.get(self.chunk_index) else {
            return Ok(None);
        };
        let pending = &chunk[self.chunk_offset..];
        if !pending.is_empty() && destination.is_empty() {
            return Err(StreamReplayBufferError);
        }
        let length = pending.len().min(destination.len());
        destination[..length].copy_from_slice(&pending[..length]);
        self.remaining_bytes -= length;
        self.chunk_offset += length;
        if self.chunk_offset == chunk.len() {
            self.chunk_index += 1;
            self.chunk_offset = 0;
        }
        Ok(Some(length))
    }
}
