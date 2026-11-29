//! Host-clock scheduling for bounded byte-stream fixture replay.
//!
//! Key declarations and helpers are `TimedStreamReplayDecision`, `TimedStreamReplayError`,
//! `TimedStreamFixtureReplay`. The file is grouped under `crates/of_adapters/src/capture` beside
//! `capture_container`, `datagram_capture`; the enclosing directory separates this responsibility
//! from adjacent module concerns.

use std::{error::Error, fmt, time::Duration};

use crate::{DatagramBatch, StreamFixtureReplay, StreamReplayBufferError};

/// Outcome of polling one scheduled stream chunk or its next fitting prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimedStreamReplayDecision {
    /// The next chunk is not due; destination and byte cursor are unchanged.
    Waiting {
        /// Next chunk's offset from the host's replay origin.
        next_offset: Duration,
    },
    /// A due chunk or its next fitting prefix was copied.
    Delivered {
        /// Bytes copied; zero consumes a recorded empty chunk.
        length: usize,
        /// Original chunk offset, retained across partial and late reads.
        offset: Duration,
    },
    /// Every chunk, including empty ones, has been consumed.
    EndOfInput,
}

/// Invalid stream schedule, regressed host clock, or empty receive buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimedStreamReplayError {
    /// Every recorded chunk must have exactly one offset.
    ScheduleLength {
        /// Number of budget-validated chunks.
        chunks: usize,
        /// Number of supplied offsets.
        offsets: usize,
    },
    /// Chunk offsets must be nondecreasing to preserve stream order.
    ReversedSchedule {
        /// Index of the first offset earlier than its predecessor.
        index: usize,
    },
    /// The supplied elapsed sample precedes the last successful poll's sample.
    ClockRegression {
        /// Last successfully accepted elapsed sample.
        previous: Duration,
        /// Rejected earlier elapsed sample.
        received: Duration,
    },
    /// A nonempty due chunk cannot progress through an empty receive buffer.
    Buffer(StreamReplayBufferError),
}

impl fmt::Display for TimedStreamReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScheduleLength { chunks, offsets } => {
                write!(f, "stream replay has {chunks} chunks but {offsets} offsets")
            }
            Self::ReversedSchedule { index } => {
                write!(
                    f,
                    "stream replay offset at index {index} precedes its predecessor"
                )
            }
            Self::ClockRegression { previous, received } => write!(
                f,
                "stream replay elapsed time regressed from {previous:?} to {received:?}"
            ),
            Self::Buffer(error) => error.fmt(f),
        }
    }
}

impl Error for TimedStreamReplayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Buffer(error) => Some(error),
            _ => None,
        }
    }
}

/// Replays borrowed stream chunks at host-supplied elapsed-time offsets.
///
/// This Rust-only scheduler composes [`StreamFixtureReplay`]. Its construction,
/// polls, clone and rewind allocate nothing and perform no I/O or sleeping.
/// The caller owns immutable fixture bytes, schedule and replay clock origin.
/// A [`DatagramBatch`] supplies count, per-chunk and aggregate byte budgets;
/// each entry is interpreted as an arbitrary byte-stream chunk.
///
/// Each poll delivers at most one chunk or its next fitting prefix. Partial
/// reads retain the original chunk offset until it is fully consumed. Equal
/// offsets represent bursts; repeated polls at the same elapsed time drain
/// partial reads and bursts in fixture order. Late chunks are never skipped.
/// Empty chunks are deliveries, distinct from waits and EOF. Downstream framing
/// and session state, including validation at EOF, remain the host's concern.
///
/// # Example
/// ```
/// use std::time::Duration;
/// use of_adapters::{DatagramBatch, DatagramBatchLimits,
///     TimedStreamFixtureReplay, TimedStreamReplayDecision};
/// let chunks: &[&[u8]] = &[b"abc"];
/// let batch = DatagramBatch::new(chunks, DatagramBatchLimits::new(1, 3, 3)?)?;
/// let offsets = [Duration::from_millis(10)];
/// let mut replay = TimedStreamFixtureReplay::new(batch, &offsets)?;
/// let mut receive = [0; 2];
/// assert_eq!(replay.poll_into(Duration::ZERO, &mut receive)?,
///     TimedStreamReplayDecision::Waiting { next_offset: offsets[0] });
/// for length in [2, 1] {
///     assert_eq!(replay.poll_into(offsets[0], &mut receive)?,
///         TimedStreamReplayDecision::Delivered { length, offset: offsets[0] });
/// }
/// assert_eq!(replay.poll_into(offsets[0], &mut receive)?,
///     TimedStreamReplayDecision::EndOfInput);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct TimedStreamFixtureReplay<'chunks, 'data, 'schedule> {
    replay: StreamFixtureReplay<'chunks, 'data>,
    offsets: &'schedule [Duration],
    last_elapsed: Option<Duration>,
}

impl<'chunks, 'data, 'schedule> TimedStreamFixtureReplay<'chunks, 'data, 'schedule> {
    /// Validates a schedule and starts before its first chunk with no clock anchor.
    ///
    /// Empty input requires an empty schedule. All `Duration` values are valid:
    /// offsets are compared directly without timestamp conversion or addition.
    ///
    /// # Errors
    /// Returns [`TimedStreamReplayError::ScheduleLength`] unless lengths match,
    /// or [`TimedStreamReplayError::ReversedSchedule`] at the first regression.
    pub fn new(
        batch: DatagramBatch<'chunks, 'data>,
        offsets: &'schedule [Duration],
    ) -> Result<Self, TimedStreamReplayError> {
        if batch.len() != offsets.len() {
            return Err(TimedStreamReplayError::ScheduleLength {
                chunks: batch.len(),
                offsets: offsets.len(),
            });
        }
        if let Some(index) = offsets.windows(2).position(|pair| pair[1] < pair[0]) {
            return Err(TimedStreamReplayError::ReversedSchedule { index: index + 1 });
        }
        Ok(Self {
            replay: StreamFixtureReplay::new(batch),
            offsets,
            last_elapsed: None,
        })
    }

    /// Returns remaining chunks, including partially delivered and empty chunks.
    pub const fn remaining_chunks(&self) -> usize {
        self.replay.remaining_chunks()
    }

    /// Returns bytes still to be delivered, independent of their due times.
    pub const fn remaining_bytes(&self) -> usize {
        self.replay.remaining_bytes()
    }

    /// Returns the current chunk's offset, unchanged by partial delivery, or EOF.
    pub fn next_offset(&self) -> Option<Duration> {
        self.offsets
            .get(self.offsets.len() - self.remaining_chunks())
            .copied()
    }

    /// Returns the last successful poll's sample, including waits and EOF.
    ///
    /// Errors never change this anchor; construction and rewind leave it `None`.
    pub const fn last_elapsed(&self) -> Option<Duration> {
        self.last_elapsed
    }

    /// Restarts chunk delivery and clears the clock anchor for a new replay origin.
    ///
    /// Downstream framing/session state is unchanged. Clone instead to retain
    /// an independent copy of the current byte position and clock anchor.
    pub fn rewind(&mut self) {
        self.replay.rewind();
        self.last_elapsed = None;
    }

    /// Delivers one due chunk prefix or reports a wait or end of input.
    ///
    /// Successful waits and EOF update the clock anchor without touching the
    /// destination. Delivery changes only its returned-length prefix, retaining
    /// the chunk's scheduled offset. EOF is stable for nondecreasing samples.
    ///
    /// # Errors
    /// Returns [`TimedStreamReplayError::ClockRegression`] for a sample earlier
    /// than the last successful poll, even at EOF. Returns
    /// [`TimedStreamReplayError::Buffer`] if a nonempty chunk is due and the
    /// receive buffer is empty. Every error preserves the entire destination,
    /// byte cursor and clock anchor. Retry may use an earlier sample valid
    /// against the unchanged prior anchor. Clock validation precedes delivery.
    pub fn poll_into(
        &mut self,
        elapsed: Duration,
        destination: &mut [u8],
    ) -> Result<TimedStreamReplayDecision, TimedStreamReplayError> {
        if let Some(previous) = self.last_elapsed {
            if elapsed < previous {
                return Err(TimedStreamReplayError::ClockRegression {
                    previous,
                    received: elapsed,
                });
            }
        }
        let decision = match self.next_offset() {
            None => TimedStreamReplayDecision::EndOfInput,
            Some(next_offset) if elapsed < next_offset => {
                TimedStreamReplayDecision::Waiting { next_offset }
            }
            Some(offset) => {
                let length = self
                    .replay
                    .next_into(destination)
                    .map_err(TimedStreamReplayError::Buffer)?
                    .expect("validated schedule and stream cursor have the same chunk count");
                TimedStreamReplayDecision::Delivered { length, offset }
            }
        };
        // Delivery is the only fallible mutation; commit the clock after it.
        self.last_elapsed = Some(elapsed);
        Ok(decision)
    }
}
