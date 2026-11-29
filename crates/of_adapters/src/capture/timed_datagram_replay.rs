//! Host-clock scheduling for bounded datagram fixture replay.
//!
//! Key declarations and helpers are `TimedDatagramReplayDecision`, `TimedDatagramReplayError`,
//! `TimedDatagramFixtureReplay`. The file is grouped under `crates/of_adapters/src/capture` beside
//! `capture_container`, `datagram_capture`; the enclosing directory separates this responsibility
//! from adjacent module concerns.

use std::{error::Error, fmt, time::Duration};

use crate::{DatagramBatch, DatagramFixtureReplay, DatagramReplayBufferError};

/// Result of polling one scheduled fixture datagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimedDatagramReplayDecision {
    /// The next packet is not due; destination and cursor are unchanged.
    Waiting {
        /// Scheduled offset from the host's replay origin.
        next_offset: Duration,
    },
    /// One complete packet was copied and consumed, including empty packets.
    Delivered {
        /// Number of bytes copied, possibly zero.
        length: usize,
        /// Packet's original scheduled offset, even if polled late.
        offset: Duration,
    },
    /// Every fixture packet has been delivered.
    EndOfInput,
}

/// Invalid timing configuration, regressed clock, or undersized receive buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimedDatagramReplayError {
    /// Every datagram must have exactly one scheduled offset.
    ScheduleLength {
        /// Number of datagrams in the validated batch.
        datagrams: usize,
        /// Number of supplied offsets.
        offsets: usize,
    },
    /// Offsets must be nondecreasing so replay preserves packet order.
    ReversedSchedule {
        /// Index of the first offset earlier than its predecessor.
        index: usize,
    },
    /// A clock sample precedes the last successful poll's sample.
    ClockRegression {
        /// Last successful elapsed-time sample.
        previous: Duration,
        /// Rejected earlier sample.
        received: Duration,
    },
    /// The next due packet cannot fit the supplied receive buffer.
    Buffer(DatagramReplayBufferError),
}

impl fmt::Display for TimedDatagramReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScheduleLength { datagrams, offsets } => {
                write!(f, "replay has {datagrams} datagrams but {offsets} offsets")
            }
            Self::ReversedSchedule { index } => {
                write!(f, "replay offset at index {index} precedes its predecessor")
            }
            Self::ClockRegression { previous, received } => write!(
                f,
                "replay elapsed time regressed from {previous:?} to {received:?}"
            ),
            Self::Buffer(error) => error.fmt(f),
        }
    }
}

impl Error for TimedDatagramReplayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Buffer(error) => Some(error),
            _ => None,
        }
    }
}

/// Replays bounded caller-owned datagrams at host-supplied elapsed-time offsets.
///
/// This Rust-only scheduler composes [`DatagramFixtureReplay`]. Construction,
/// polling, cloning and rewind allocate nothing and perform no I/O or sleeping.
/// The host owns the replay origin and supplies monotonic elapsed samples;
/// there is no dependency on wall time, an async runtime, or a clock trait.
/// Both fixture bytes and schedule remain borrowed and immutable.
///
/// Offsets may be equal, including zero, to represent bursts. Each poll delivers
/// at most one due packet; repeat with the same elapsed value to drain a burst.
/// Late packets retain their scheduled offset and are never skipped or sorted.
/// Packet loss, malformed payloads, duplicates and sequence policy remain the
/// downstream profile's responsibility. Budgets come from [`DatagramBatch`].
///
/// # Example
/// ```
/// use std::time::Duration;
/// use of_adapters::{DatagramBatch, DatagramBatchLimits,
///     TimedDatagramFixtureReplay, TimedDatagramReplayDecision};
/// let packets: &[&[u8]] = &[b"tick", b""];
/// let batch = DatagramBatch::new(packets, DatagramBatchLimits::new(2, 4, 4)?)?;
/// let offsets = [Duration::from_millis(10); 2];
/// let mut replay = TimedDatagramFixtureReplay::new(batch, &offsets)?;
/// let mut receive = [0; 4];
/// assert_eq!(replay.poll_into(Duration::ZERO, &mut receive)?,
///     TimedDatagramReplayDecision::Waiting { next_offset: offsets[0] });
/// assert_eq!(replay.poll_into(offsets[0], &mut receive)?,
///     TimedDatagramReplayDecision::Delivered { length: 4, offset: offsets[0] });
/// assert_eq!(replay.poll_into(offsets[0], &mut receive)?,
///     TimedDatagramReplayDecision::Delivered { length: 0, offset: offsets[1] });
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct TimedDatagramFixtureReplay<'batch, 'data, 'schedule> {
    replay: DatagramFixtureReplay<'batch, 'data>,
    offsets: &'schedule [Duration],
    last_elapsed: Option<Duration>,
}

impl<'batch, 'data, 'schedule> TimedDatagramFixtureReplay<'batch, 'data, 'schedule> {
    /// Validates a schedule and starts before its first packet with no clock sample.
    ///
    /// Empty batches require empty schedules and are immediately exhausted.
    /// No timestamp is converted or added, so the full `Duration` range is valid.
    ///
    /// # Errors
    /// Returns [`TimedDatagramReplayError::ScheduleLength`] unless lengths match,
    /// or [`TimedDatagramReplayError::ReversedSchedule`] at the first regression.
    pub fn new(
        batch: DatagramBatch<'batch, 'data>,
        offsets: &'schedule [Duration],
    ) -> Result<Self, TimedDatagramReplayError> {
        if batch.len() != offsets.len() {
            return Err(TimedDatagramReplayError::ScheduleLength {
                datagrams: batch.len(),
                offsets: offsets.len(),
            });
        }
        if let Some(index) = offsets.windows(2).position(|pair| pair[1] < pair[0]) {
            return Err(TimedDatagramReplayError::ReversedSchedule { index: index + 1 });
        }
        Ok(Self {
            replay: DatagramFixtureReplay::new(batch),
            offsets,
            last_elapsed: None,
        })
    }

    /// Returns the remaining packet count, including empty packets.
    pub const fn remaining(&self) -> usize {
        self.replay.remaining()
    }

    /// Returns the next packet's scheduled offset, or `None` at end of input.
    pub fn next_offset(&self) -> Option<Duration> {
        self.offsets
            .get(self.offsets.len() - self.remaining())
            .copied()
    }

    /// Returns the last successful poll's elapsed sample, including waits and EOF.
    ///
    /// Errors never change this anchor. It is `None` before polling or after rewind.
    pub const fn last_elapsed(&self) -> Option<Duration> {
        self.last_elapsed
    }

    /// Restarts both fixture cursor and clock anchor without changing downstream state.
    ///
    /// The next call may begin at a new elapsed origin, including zero. Clone a
    /// replay instead when an independent cursor should retain the current position.
    pub fn rewind(&mut self) {
        self.replay.rewind();
        self.last_elapsed = None;
    }

    /// Delivers one due packet or reports a wait or end of input.
    ///
    /// Successful waits and EOF commit the elapsed sample but do not alter the
    /// destination. A delivery changes only its packet-length prefix, preserving
    /// trailing bytes. Empty packets are deliveries, distinct from waits or EOF.
    /// EOF is stable for nondecreasing samples until [`Self::rewind`].
    ///
    /// # Errors
    /// A regressed sample returns [`TimedDatagramReplayError::ClockRegression`],
    /// including at EOF. A due packet with insufficient destination space returns
    /// [`TimedDatagramReplayError::Buffer`]. Every error preserves the entire
    /// destination, fixture cursor and clock anchor, so a failed delivery does
    /// not prevent retry at an earlier sample valid against the prior anchor.
    pub fn poll_into(
        &mut self,
        elapsed: Duration,
        destination: &mut [u8],
    ) -> Result<TimedDatagramReplayDecision, TimedDatagramReplayError> {
        if let Some(previous) = self.last_elapsed {
            if elapsed < previous {
                return Err(TimedDatagramReplayError::ClockRegression {
                    previous,
                    received: elapsed,
                });
            }
        }
        let decision = match self.next_offset() {
            None => TimedDatagramReplayDecision::EndOfInput,
            Some(next_offset) if elapsed < next_offset => {
                TimedDatagramReplayDecision::Waiting { next_offset }
            }
            Some(offset) => {
                let length = self
                    .replay
                    .next_into(destination)
                    .map_err(TimedDatagramReplayError::Buffer)?
                    .expect("validated schedule and replay have the same length");
                TimedDatagramReplayDecision::Delivered { length, offset }
            }
        };
        // Commit the clock only after the fallible delivery step succeeds.
        self.last_elapsed = Some(elapsed);
        Ok(decision)
    }
}
