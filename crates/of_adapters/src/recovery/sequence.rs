//! Explicit sequence-domain classification for market-data delivery.
//!
//! Key declarations and helpers are `SequenceDomain`, `SequenceObservation`, `SequenceTracker`. The
//! file is grouped under `crates/of_adapters/src/recovery` beside `recovery`, `recovery_deadline`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

/// Sequence domain used by a feed or recovery channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceDomain {
    /// One sequence covers transport packets or datagrams.
    Packet,
    /// One sequence covers decoded application messages.
    Message,
    /// One sequence covers a provider channel.
    Channel,
    /// One sequence covers a feed partition or shard.
    Partition,
    /// One sequence covers updates for one instrument.
    Instrument,
}

/// Classification returned when a sequence tracker observes a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SequenceObservation {
    /// The first value observed in a fresh sequence domain.
    First {
        /// The accepted first value.
        received: u64,
    },
    /// The value immediately followed the last accepted value.
    Next {
        /// The accepted value.
        received: u64,
    },
    /// The value is equal to the last accepted value.
    Duplicate {
        /// The last accepted value.
        last: u64,
    },
    /// The value skipped one or more expected values.
    Gap {
        /// The next value required for continuity.
        expected: u64,
        /// The value that was observed.
        received: u64,
    },
    /// The value is older than the last accepted value.
    OutOfOrder {
        /// The last accepted value.
        last: u64,
        /// The value that was observed.
        received: u64,
    },
    /// The sequence reached its maximum representable value.
    Exhausted {
        /// The final accepted value.
        last: u64,
        /// The value observed after exhaustion.
        received: u64,
    },
}

impl SequenceObservation {
    /// Returns whether the observation preserves strict continuity.
    pub const fn is_contiguous(self) -> bool {
        matches!(self, Self::First { .. } | Self::Next { .. })
    }

    /// Returns whether the observation requires recovery before mutation.
    pub const fn requires_recovery(self) -> bool {
        matches!(self, Self::Gap { .. } | Self::Exhausted { .. })
    }
}

/// Allocation-free tracker for one explicit sequence domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceTracker {
    domain: SequenceDomain,
    last: Option<u64>,
}

impl SequenceTracker {
    /// Creates an empty tracker for `domain`.
    pub const fn new(domain: SequenceDomain) -> Self {
        Self { domain, last: None }
    }

    /// Creates a tracker whose last accepted value is already known.
    pub const fn with_last(domain: SequenceDomain, last: u64) -> Self {
        Self {
            domain,
            last: Some(last),
        }
    }

    /// Returns the sequence domain owned by this tracker.
    pub const fn domain(&self) -> SequenceDomain {
        self.domain
    }

    /// Returns the last value accepted by the tracker.
    pub const fn last(&self) -> Option<u64> {
        self.last
    }

    /// Returns the next contiguous value when it is representable.
    pub const fn next_expected(&self) -> Option<u64> {
        match self.last {
            Some(last) => last.checked_add(1),
            None => None,
        }
    }

    /// Clears the accepted value while retaining the sequence domain.
    pub const fn reset(&mut self) {
        self.last = None;
    }

    /// Classifies and, only for first or contiguous values, accepts `received`.
    ///
    /// Gaps and out-of-order values do not advance the tracker. A caller can
    /// therefore stop mutating a book, recover the missing range, and retry the
    /// same value after the recovery barrier without losing the boundary.
    pub fn observe(&mut self, received: u64) -> SequenceObservation {
        let observation = match self.last {
            None => SequenceObservation::First { received },
            Some(last) if last == u64::MAX => SequenceObservation::Exhausted { last, received },
            Some(last) => {
                let expected = last + 1;
                if received == expected {
                    SequenceObservation::Next { received }
                } else if received == last {
                    SequenceObservation::Duplicate { last }
                } else if received > expected {
                    SequenceObservation::Gap { expected, received }
                } else {
                    SequenceObservation::OutOfOrder { last, received }
                }
            }
        };
        if observation.is_contiguous() {
            self.last = Some(received);
        }
        observation
    }

    pub(crate) fn observe_range(&mut self, first: u64, last: u64) -> SequenceObservation {
        let observation = match self.last {
            None => SequenceObservation::First { received: last },
            Some(previous) if previous == u64::MAX => SequenceObservation::Exhausted {
                last: previous,
                received: last,
            },
            Some(previous) if last <= previous => {
                if last == previous {
                    SequenceObservation::Duplicate { last: previous }
                } else {
                    SequenceObservation::OutOfOrder {
                        last: previous,
                        received: last,
                    }
                }
            }
            Some(previous) => {
                let expected = previous + 1;
                if first <= expected {
                    SequenceObservation::Next { received: last }
                } else {
                    SequenceObservation::Gap {
                        expected,
                        received: first,
                    }
                }
            }
        };
        if observation.is_contiguous() {
            self.last = Some(last);
        }
        observation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_first_and_contiguous_values() {
        let mut tracker = SequenceTracker::new(SequenceDomain::Channel);
        assert_eq!(
            tracker.observe(10),
            SequenceObservation::First { received: 10 }
        );
        assert_eq!(
            tracker.observe(11),
            SequenceObservation::Next { received: 11 }
        );
        assert_eq!(
            tracker.observe(13),
            SequenceObservation::Gap {
                expected: 12,
                received: 13
            }
        );
        assert_eq!(tracker.last(), Some(11));
        assert_eq!(
            tracker.observe(11),
            SequenceObservation::Duplicate { last: 11 }
        );
        assert_eq!(
            tracker.observe(10),
            SequenceObservation::OutOfOrder {
                last: 11,
                received: 10
            }
        );
        assert!(SequenceObservation::Gap {
            expected: 12,
            received: 13
        }
        .requires_recovery());
    }

    #[test]
    fn sequence_overflow_is_explicit() {
        let mut tracker = SequenceTracker::with_last(SequenceDomain::Packet, u64::MAX);
        assert_eq!(tracker.next_expected(), None);
        assert_eq!(
            tracker.observe(0),
            SequenceObservation::Exhausted {
                last: u64::MAX,
                received: 0
            }
        );
        assert_eq!(tracker.last(), Some(u64::MAX));
    }
}
