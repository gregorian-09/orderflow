//! Bounded borrowed batches of datagrams for packet-oriented feed profiles.
//!
//! Key declarations and helpers are `DatagramBatchLimits`, `DatagramBatchConfigError`,
//! `DatagramBatchError`, `DatagramBatch`. The file is grouped under
//! `crates/of_adapters/src/protocols` beside `binary`, `framing`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use std::error::Error;
use std::fmt;

/// Explicit resource limits for one datagram batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatagramBatchLimits {
    max_datagrams: usize,
    max_datagram_len: usize,
    max_total_bytes: usize,
}

impl DatagramBatchLimits {
    /// Creates non-zero count, per-datagram, and aggregate byte limits.
    pub const fn new(
        max_datagrams: usize,
        max_datagram_len: usize,
        max_total_bytes: usize,
    ) -> Result<Self, DatagramBatchConfigError> {
        if max_datagrams == 0 {
            return Err(DatagramBatchConfigError::ZeroLimit {
                field: "max_datagrams",
            });
        }
        if max_datagram_len == 0 {
            return Err(DatagramBatchConfigError::ZeroLimit {
                field: "max_datagram_len",
            });
        }
        if max_total_bytes == 0 {
            return Err(DatagramBatchConfigError::ZeroLimit {
                field: "max_total_bytes",
            });
        }
        Ok(Self {
            max_datagrams,
            max_datagram_len,
            max_total_bytes,
        })
    }

    /// Returns the maximum number of datagrams in one batch.
    pub const fn max_datagrams(&self) -> usize {
        self.max_datagrams
    }

    /// Returns the maximum number of bytes in one datagram.
    pub const fn max_datagram_len(&self) -> usize {
        self.max_datagram_len
    }

    /// Returns the maximum aggregate payload bytes in one batch.
    pub const fn max_total_bytes(&self) -> usize {
        self.max_total_bytes
    }
}

/// Configuration failure for [`DatagramBatchLimits`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DatagramBatchConfigError {
    /// A resource limit was zero and would make the configuration ambiguous.
    ZeroLimit {
        /// Name of the invalid limit.
        field: &'static str,
    },
}

impl fmt::Display for DatagramBatchConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroLimit { field } => {
                write!(f, "datagram batch limit {field} must be greater than zero")
            }
        }
    }
}

impl Error for DatagramBatchConfigError {}

/// Failure returned when a datagram batch violates its admission limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DatagramBatchError {
    /// The batch contains more datagrams than allowed.
    TooManyDatagrams {
        /// Number of supplied datagrams.
        count: usize,
        /// Configured maximum count.
        max: usize,
    },
    /// One datagram exceeds the per-datagram limit.
    DatagramTooLarge {
        /// Zero-based datagram index.
        index: usize,
        /// Supplied datagram length.
        length: usize,
        /// Configured maximum length.
        max: usize,
    },
    /// Summing datagram lengths overflowed `usize`.
    TotalBytesOverflow,
    /// The aggregate batch size exceeds its configured limit.
    TotalBytesTooLarge {
        /// Aggregate supplied bytes.
        total: usize,
        /// Configured aggregate maximum.
        max: usize,
    },
}

impl fmt::Display for DatagramBatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyDatagrams { count, max } => {
                write!(
                    f,
                    "datagram batch contains {count} entries, maximum is {max}"
                )
            }
            Self::DatagramTooLarge { index, length, max } => write!(
                f,
                "datagram {index} contains {length} bytes, maximum is {max}"
            ),
            Self::TotalBytesOverflow => write!(f, "datagram batch byte total overflowed usize"),
            Self::TotalBytesTooLarge { total, max } => {
                write!(f, "datagram batch contains {total} bytes, maximum is {max}")
            }
        }
    }
}

impl Error for DatagramBatchError {}

/// Borrowed, budget-validated datagrams presented to a packet-oriented codec.
///
/// The outer slice and every datagram payload remain owned by the caller. The
/// batch stores only the slice reference and aggregate byte count; construction
/// performs no packet copies or heap allocation.
#[derive(Debug, Clone, Copy)]
pub struct DatagramBatch<'batch, 'data> {
    datagrams: &'batch [&'data [u8]],
    limits: DatagramBatchLimits,
    total_bytes: usize,
}

impl<'batch, 'data> DatagramBatch<'batch, 'data> {
    /// Validates and borrows one caller-owned datagram batch.
    pub fn new(
        datagrams: &'batch [&'data [u8]],
        limits: DatagramBatchLimits,
    ) -> Result<Self, DatagramBatchError> {
        if datagrams.len() > limits.max_datagrams {
            return Err(DatagramBatchError::TooManyDatagrams {
                count: datagrams.len(),
                max: limits.max_datagrams,
            });
        }
        let mut total_bytes = 0_usize;
        for (index, datagram) in datagrams.iter().enumerate() {
            if datagram.len() > limits.max_datagram_len {
                return Err(DatagramBatchError::DatagramTooLarge {
                    index,
                    length: datagram.len(),
                    max: limits.max_datagram_len,
                });
            }
            total_bytes = total_bytes
                .checked_add(datagram.len())
                .ok_or(DatagramBatchError::TotalBytesOverflow)?;
        }
        if total_bytes > limits.max_total_bytes {
            return Err(DatagramBatchError::TotalBytesTooLarge {
                total: total_bytes,
                max: limits.max_total_bytes,
            });
        }
        Ok(Self {
            datagrams,
            limits,
            total_bytes,
        })
    }

    /// Returns the number of validated datagrams.
    pub const fn len(&self) -> usize {
        self.datagrams.len()
    }

    /// Returns whether the batch contains no datagrams.
    pub const fn is_empty(&self) -> bool {
        self.datagrams.is_empty()
    }

    /// Returns the aggregate payload bytes across all datagrams.
    pub const fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    /// Returns the admission limits used to validate this batch.
    pub const fn limits(&self) -> DatagramBatchLimits {
        self.limits
    }

    /// Returns one borrowed datagram by zero-based index.
    pub fn get(&self, index: usize) -> Option<&'data [u8]> {
        self.datagrams.get(index).copied()
    }

    /// Iterates over borrowed datagrams in caller-supplied order.
    pub fn iter(&self) -> impl Iterator<Item = &'data [u8]> + '_ {
        self.datagrams.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> DatagramBatchLimits {
        DatagramBatchLimits::new(4, 8, 16).unwrap()
    }

    #[test]
    fn validates_and_iterates_borrowed_datagrams_without_reordering() {
        let first = [1_u8, 2];
        let second = [3_u8, 4, 5];
        let datagrams = [&first[..], &second[..]];
        let batch = DatagramBatch::new(&datagrams, limits()).unwrap();

        assert_eq!(batch.len(), 2);
        assert_eq!(batch.total_bytes(), 5);
        assert_eq!(batch.get(0), Some(&first[..]));
        assert_eq!(
            batch.iter().collect::<Vec<_>>(),
            vec![&first[..], &second[..]]
        );
    }

    #[test]
    fn rejects_count_per_datagram_and_aggregate_limits() {
        let one = [0_u8; 2];
        let two = [0_u8; 2];
        let three = [0_u8; 2];
        let too_many = [&one[..], &two[..], &three[..]];
        let count_limits = DatagramBatchLimits::new(2, 8, 16).unwrap();
        assert!(matches!(
            DatagramBatch::new(&too_many, count_limits),
            Err(DatagramBatchError::TooManyDatagrams { count: 3, max: 2 })
        ));

        let oversized = [0_u8; 9];
        let oversized_batch = [&oversized[..]];
        assert!(matches!(
            DatagramBatch::new(&oversized_batch, limits()),
            Err(DatagramBatchError::DatagramTooLarge {
                index: 0,
                length: 9,
                max: 8
            })
        ));

        let aggregate = [&one[..], &two[..], &three[..]];
        let aggregate_limits = DatagramBatchLimits::new(4, 8, 5).unwrap();
        assert!(matches!(
            DatagramBatch::new(&aggregate, aggregate_limits),
            Err(DatagramBatchError::TotalBytesTooLarge { total: 6, max: 5 })
        ));
    }

    #[test]
    fn permits_empty_batches_but_rejects_zero_limits() {
        let datagrams: [&[u8]; 0] = [];
        let batch = DatagramBatch::new(&datagrams, limits()).unwrap();
        assert!(batch.is_empty());
        assert_eq!(batch.total_bytes(), 0);
        assert_eq!(batch.get(0), None);

        assert!(matches!(
            DatagramBatchLimits::new(0, 8, 16),
            Err(DatagramBatchConfigError::ZeroLimit {
                field: "max_datagrams"
            })
        ));
        assert!(matches!(
            DatagramBatchLimits::new(4, 0, 16),
            Err(DatagramBatchConfigError::ZeroLimit {
                field: "max_datagram_len"
            })
        ));
        assert!(matches!(
            DatagramBatchLimits::new(4, 8, 0),
            Err(DatagramBatchConfigError::ZeroLimit {
                field: "max_total_bytes"
            })
        ));
    }
}
