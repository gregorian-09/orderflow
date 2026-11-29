//! Incremental, bounded framing for length-prefixed byte streams.
//!
//! Key declarations and helpers are `FramingError`, `LengthPrefixedFrame`, `LengthPrefixedFramer`.
//! The file is grouped under `crates/of_adapters/src/protocols` beside `binary`, `datagram`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::error::Error;
use std::fmt;

use crate::BinaryByteOrder;

/// Failure returned when a length-prefixed framer cannot be configured or fed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FramingError {
    /// The length prefix width is not one of the supported integer widths.
    InvalidPrefixWidth {
        /// Requested prefix width in bytes.
        width: usize,
    },
    /// The caller supplied no scratch capacity.
    ZeroCapacity,
    /// The scratch buffer cannot hold the configured maximum frame.
    MaxFrameTooLarge {
        /// Configured maximum payload length.
        max_payload_len: usize,
        /// Available scratch capacity.
        capacity: usize,
        /// Prefix width in bytes.
        prefix_width: usize,
    },
    /// The decoded prefix cannot be represented by `usize` on this target.
    LengthOverflow {
        /// Decoded wire length.
        length: u64,
    },
    /// The decoded payload exceeds the configured safety limit.
    FrameTooLarge {
        /// Payload length decoded from the wire.
        length: usize,
        /// Configured maximum payload length.
        max_payload_len: usize,
    },
    /// The input chunk cannot fit in the bounded scratch buffer.
    BufferFull {
        /// Number of bytes already buffered.
        buffered: usize,
        /// Number of bytes the caller attempted to append.
        incoming: usize,
        /// Total scratch capacity.
        capacity: usize,
    },
    /// End of input split a length prefix before its payload length was known.
    TruncatedPrefix {
        /// Byte offset from the first currently buffered, unconsumed byte.
        offset: usize,
        /// Number of prefix bytes available at this offset.
        available: usize,
        /// Configured prefix width in bytes.
        required: usize,
    },
    /// End of input split a payload after a valid, complete length prefix.
    TruncatedPayload {
        /// Byte offset from the first currently buffered, unconsumed byte.
        offset: usize,
        /// Number of payload bytes available, excluding the prefix.
        available: usize,
        /// Number of payload bytes declared by the prefix.
        required: usize,
    },
}

impl fmt::Display for FramingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPrefixWidth { width } => {
                write!(f, "unsupported length-prefix width {width}; expected 1, 2, 4, or 8")
            }
            Self::ZeroCapacity => write!(f, "length-prefixed framer requires scratch capacity"),
            Self::MaxFrameTooLarge {
                max_payload_len,
                capacity,
                prefix_width,
            } => write!(
                f,
                "maximum payload {max_payload_len} plus prefix {prefix_width} exceeds scratch capacity {capacity}"
            ),
            Self::LengthOverflow { length } => {
                write!(f, "wire frame length {length} does not fit this target")
            }
            Self::FrameTooLarge {
                length,
                max_payload_len,
            } => write!(
                f,
                "wire payload length {length} exceeds configured maximum {max_payload_len}"
            ),
            Self::BufferFull {
                buffered,
                incoming,
                capacity,
            } => write!(
                f,
                "framer buffer cannot accept {incoming} bytes with {buffered} of {capacity} bytes occupied"
            ),
            Self::TruncatedPrefix { offset, available, required } => write!(
                f, "truncated frame prefix at buffered offset {offset}: {available} of {required} bytes available"
            ),
            Self::TruncatedPayload { offset, available, required } => write!(
                f, "truncated frame payload at buffered offset {offset}: {available} of {required} bytes available"
            ),
        }
    }
}

impl Error for FramingError {}

/// A borrowed payload returned by [`LengthPrefixedFramer::next_frame`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LengthPrefixedFrame<'a> {
    payload: &'a [u8],
}

impl<'a> LengthPrefixedFrame<'a> {
    /// Returns the frame payload without its length prefix.
    pub const fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// Returns the payload length in bytes.
    pub const fn len(&self) -> usize {
        self.payload.len()
    }

    /// Returns whether the payload contains no bytes.
    pub const fn is_empty(&self) -> bool {
        self.payload.is_empty()
    }
}

/// Bounded incremental framer for a stream whose prefix counts payload bytes.
///
/// The framer borrows caller-owned scratch storage. `push` copies bytes into
/// that storage, while `next_frame` returns a borrowed payload and performs no
/// allocation. A complete frame may be split across any number of input
/// chunks. The caller must finish using the returned frame before calling a
/// mutating method again.
pub struct LengthPrefixedFramer<'a> {
    storage: &'a mut [u8],
    start: usize,
    end: usize,
    prefix_width: usize,
    byte_order: BinaryByteOrder,
    max_payload_len: usize,
}

impl<'a> LengthPrefixedFramer<'a> {
    /// Creates a framer over caller-owned scratch storage.
    ///
    /// `prefix_width` must be 1, 2, 4, or 8 bytes. The prefix represents the
    /// payload length, not the total prefix-plus-payload frame length.
    pub fn new(
        storage: &'a mut [u8],
        prefix_width: usize,
        byte_order: BinaryByteOrder,
        max_payload_len: usize,
    ) -> Result<Self, FramingError> {
        if storage.is_empty() {
            return Err(FramingError::ZeroCapacity);
        }
        if !matches!(prefix_width, 1 | 2 | 4 | 8) {
            return Err(FramingError::InvalidPrefixWidth {
                width: prefix_width,
            });
        }
        if prefix_width > storage.len() {
            return Err(FramingError::MaxFrameTooLarge {
                max_payload_len,
                capacity: storage.len(),
                prefix_width,
            });
        }
        let max_frame_len = prefix_width.saturating_add(max_payload_len);
        if max_frame_len > storage.len() {
            return Err(FramingError::MaxFrameTooLarge {
                max_payload_len,
                capacity: storage.len(),
                prefix_width,
            });
        }
        Ok(Self {
            storage,
            start: 0,
            end: 0,
            prefix_width,
            byte_order,
            max_payload_len,
        })
    }

    /// Returns the configured length-prefix width.
    pub const fn prefix_width(&self) -> usize {
        self.prefix_width
    }

    /// Returns the configured maximum payload length.
    pub const fn max_payload_len(&self) -> usize {
        self.max_payload_len
    }

    /// Returns the number of bytes currently buffered.
    pub const fn buffered_len(&self) -> usize {
        self.end - self.start
    }

    /// Returns the total caller-provided scratch capacity.
    pub const fn capacity(&self) -> usize {
        self.storage.len()
    }

    /// Returns whether at least one complete frame is currently buffered.
    pub fn has_complete_frame(&self) -> bool {
        if self.buffered_len() < self.prefix_width {
            return false;
        }
        let payload_len = self.decode_length();
        payload_len
            .ok()
            .and_then(|length| self.prefix_width.checked_add(length))
            .is_some_and(|total| total <= self.buffered_len())
    }

    /// Verifies that buffered input ends on a complete frame boundary.
    ///
    /// Call this when a replay file or transport reaches EOF. Empty input and
    /// complete, unconsumed frames are valid. Every buffered frame is checked,
    /// including frames after the next one. This performs no allocation and
    /// takes time proportional to the buffered prefixes. It does not consume,
    /// compact, reset, or close the framer, on success or failure. Additional
    /// bytes may be pushed to complete a truncated frame and retry validation.
    ///
    /// This checks framing only, not payload semantics, protocol session end
    /// markers, or missing whole frames. Continue using [`Self::next_frame`]
    /// and the protocol decoder to process complete packets.
    ///
    /// # Errors
    /// Returns [`FramingError::TruncatedPrefix`] or
    /// [`FramingError::TruncatedPayload`] at the first incomplete frame.
    /// Complete prefixes exceeding the configured maximum or target integer
    /// width return the same length errors as [`Self::next_frame`], even when
    /// their payload is incomplete. Error offsets are relative to the first
    /// currently unconsumed byte, not the beginning of the original stream.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{BinaryByteOrder, FramingError, LengthPrefixedFramer};
    /// let mut storage = [0; 16];
    /// let mut framer = LengthPrefixedFramer::new(
    ///     &mut storage, 2, BinaryByteOrder::BigEndian, 8,
    /// )?;
    /// framer.push(&[0, 3, b'A'])?;
    /// assert!(matches!(framer.validate_end_of_input(),
    ///     Err(FramingError::TruncatedPayload { available: 1, required: 3, .. })));
    /// framer.push(b"BC")?;
    /// framer.validate_end_of_input()?;
    /// assert_eq!(framer.next_frame()?.unwrap().payload(), b"ABC");
    /// # Ok::<(), FramingError>(())
    /// ```
    pub fn validate_end_of_input(&self) -> Result<(), FramingError> {
        let mut cursor = self.start;
        while cursor < self.end {
            let available = self.end - cursor;
            let offset = cursor - self.start;
            if available < self.prefix_width {
                return Err(FramingError::TruncatedPrefix {
                    offset,
                    available,
                    required: self.prefix_width,
                });
            }
            let frame_len = self.validated_frame_len_at(cursor)?;
            if available < frame_len {
                return Err(FramingError::TruncatedPayload {
                    offset,
                    available: available - self.prefix_width,
                    required: frame_len - self.prefix_width,
                });
            }
            cursor += frame_len;
        }
        Ok(())
    }

    /// Appends one input chunk, returning the number of bytes accepted.
    ///
    /// The operation is all-or-nothing. If the chunk does not fit after
    /// compacting consumed bytes, the buffer is unchanged and `BufferFull` is
    /// returned. Callers should use bounded network reads sized for the scratch
    /// capacity or process a frame before retrying.
    pub fn push(&mut self, input: &[u8]) -> Result<usize, FramingError> {
        if input.is_empty() {
            return Ok(0);
        }
        self.compact();
        let available = self.storage.len() - self.end;
        if input.len() > available {
            return Err(FramingError::BufferFull {
                buffered: self.buffered_len(),
                incoming: input.len(),
                capacity: self.storage.len(),
            });
        }
        let end = self.end + input.len();
        self.storage[self.end..end].copy_from_slice(input);
        self.end = end;
        Ok(input.len())
    }

    /// Returns the next complete borrowed frame, or `None` when more bytes are needed.
    pub fn next_frame(&mut self) -> Result<Option<LengthPrefixedFrame<'_>>, FramingError> {
        if self.buffered_len() < self.prefix_width {
            return Ok(None);
        }
        let frame_len = self.validated_frame_len_at(self.start)?;
        if self.buffered_len() < frame_len {
            return Ok(None);
        }
        let payload_start = self.start + self.prefix_width;
        let payload_end = self.start + frame_len;
        self.start += frame_len;
        Ok(Some(LengthPrefixedFrame {
            payload: &self.storage[payload_start..payload_end],
        }))
    }

    /// Clears all buffered bytes without changing framing configuration.
    pub fn reset(&mut self) {
        self.start = 0;
        self.end = 0;
    }

    fn compact(&mut self) {
        if self.start == 0 {
            return;
        }
        let remaining = self.end - self.start;
        self.storage.copy_within(self.start..self.end, 0);
        self.start = 0;
        self.end = remaining;
    }

    fn decode_length(&self) -> Result<usize, FramingError> {
        self.decode_length_at(self.start)
    }

    // Call only after proving a complete prefix exists at `offset`.
    fn validated_frame_len_at(&self, offset: usize) -> Result<usize, FramingError> {
        let payload_len = self.decode_length_at(offset)?;
        if payload_len > self.max_payload_len {
            return Err(FramingError::FrameTooLarge {
                length: payload_len,
                max_payload_len: self.max_payload_len,
            });
        }
        self.prefix_width
            .checked_add(payload_len)
            .ok_or(FramingError::LengthOverflow {
                length: payload_len as u64,
            })
    }

    fn decode_length_at(&self, offset: usize) -> Result<usize, FramingError> {
        let prefix = &self.storage[offset..offset + self.prefix_width];
        let length = match self.byte_order {
            BinaryByteOrder::BigEndian => prefix
                .iter()
                .fold(0_u64, |value, byte| (value << 8) | u64::from(*byte)),
            BinaryByteOrder::LittleEndian => prefix
                .iter()
                .enumerate()
                .fold(0_u64, |value, (index, byte)| {
                    value | (u64::from(*byte) << (index * 8))
                }),
        };
        usize::try_from(length).map_err(|_| FramingError::LengthOverflow { length })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_fragmented_frames_and_compacts_consumed_bytes() {
        let mut storage = [0_u8; 16];
        let mut framer =
            LengthPrefixedFramer::new(&mut storage, 2, BinaryByteOrder::BigEndian, 8).unwrap();

        framer.push(&[0, 3, b'E']).unwrap();
        assert!(!framer.has_complete_frame());
        assert!(framer.next_frame().unwrap().is_none());
        framer.push(b"SM").unwrap();
        let frame = framer.next_frame().unwrap().unwrap();
        assert_eq!(frame.payload(), b"ESM");

        framer.push(&[0, 1, b'X']).unwrap();
        let frame = framer.next_frame().unwrap().unwrap();
        assert_eq!(frame.payload(), b"X");
    }

    #[test]
    fn supports_little_endian_and_empty_payloads() {
        let mut storage = [0_u8; 8];
        let mut framer =
            LengthPrefixedFramer::new(&mut storage, 2, BinaryByteOrder::LittleEndian, 6).unwrap();
        framer.push(&[2, 0, b'O', b'K', 0, 0]).unwrap();
        assert_eq!(framer.next_frame().unwrap().unwrap().payload(), b"OK");
        assert_eq!(framer.next_frame().unwrap().unwrap().payload(), b"");
    }

    #[test]
    fn rejects_unsafe_lengths_and_oversized_input_without_mutating_state() {
        let mut storage = [0_u8; 6];
        let mut framer =
            LengthPrefixedFramer::new(&mut storage, 2, BinaryByteOrder::BigEndian, 4).unwrap();
        assert!(matches!(framer.push(&[0, 5]), Ok(2)));
        assert!(matches!(
            framer.next_frame(),
            Err(FramingError::FrameTooLarge {
                length: 5,
                max_payload_len: 4
            })
        ));
        framer.reset();
        assert!(matches!(
            framer.push(&[0, 1, b'A', b'B', b'C', b'D', b'E']),
            Err(FramingError::BufferFull {
                buffered: 0,
                incoming: 7,
                capacity: 6
            })
        ));
        assert_eq!(framer.buffered_len(), 0);
    }

    #[test]
    fn validates_configuration_before_borrowing_storage() {
        let mut storage = [0_u8; 4];
        assert!(matches!(
            LengthPrefixedFramer::new(&mut storage, 3, BinaryByteOrder::BigEndian, 1),
            Err(FramingError::InvalidPrefixWidth { width: 3 })
        ));
        assert!(matches!(
            LengthPrefixedFramer::new(&mut storage, 2, BinaryByteOrder::BigEndian, 3),
            Err(FramingError::MaxFrameTooLarge {
                max_payload_len: 3,
                capacity: 4,
                prefix_width: 2
            })
        ));
    }
}
