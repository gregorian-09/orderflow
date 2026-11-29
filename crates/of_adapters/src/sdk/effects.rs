//! Bounded command and event buffers shared with SDK processors.
//!
//! This module validates symbols, sizes bounded storage, and implements the sinks processors use to
//! propose subscriptions and publish normalized events. The adapter builder stages these effects
//! before exposing them to the runtime, so rejected input cannot partially mutate caller-visible
//! output or accepted adapter state.

use super::{AdapterLimits, SdkError, SdkErrorKind};
use crate::{RawEvent, SymbolId};
use std::{fmt, net::SocketAddr, ops::Range};

pub(super) fn capacity() -> SdkError {
    SdkError::new(SdkErrorKind::Capacity)
}
pub(super) fn invalid() -> SdkError {
    SdkError::new(SdkErrorKind::InvalidInput)
}
pub(super) fn storage<T>(count: usize) -> Result<Vec<T>, SdkError> {
    let mut vector = Vec::new();
    vector.try_reserve_exact(count).map_err(|_| capacity())?;
    Ok(vector)
}
pub(super) fn valid_symbol(symbol: &SymbolId) -> bool {
    [&symbol.venue, &symbol.symbol].iter().all(|part| {
        !part.trim().is_empty() && part.len() <= 256 && !part.chars().any(char::is_control)
    })
}
pub(super) fn event_symbol(event: &RawEvent) -> &SymbolId {
    match event {
        RawEvent::Book(book) => &book.symbol,
        RawEvent::Trade(trade) => &trade.symbol,
    }
}

/// Checked event sink, preallocated once and cleared after each operation.
/// Only complete accepted operations publish these events. Ignored push errors
/// poison the operation, preventing partial or unbounded output publication.
pub struct AdapterEvents {
    pub(super) events: Vec<RawEvent>,
    maximum: usize,
    pub(super) failure: Option<SdkError>,
}
impl fmt::Debug for AdapterEvents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdapterEvents")
            .field("count", &self.events.len())
            .field("maximum", &self.maximum)
            .field("failure", &self.failure)
            .finish()
    }
}
impl AdapterEvents {
    pub(super) fn new(limits: AdapterLimits) -> Result<Self, SdkError> {
        Ok(Self {
            events: storage(limits.events)?,
            maximum: limits.events,
            failure: None,
        })
    }
    /// Stages a normalized event with bounded symbol identifiers and nonnegative
    /// book size or positive trade size. Prices may be negative. Venue-specific
    /// sequence, price scaling, side semantics and readiness must already be checked.
    ///
    /// # Errors
    /// Rejects invalid data or an exceeded event cap; poisons the whole operation
    /// even if a processor ignores the error. Existing staged events remain private.
    pub fn push(&mut self, event: RawEvent) -> Result<(), SdkError> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        let error = if self.events.len() >= self.maximum {
            Some(capacity())
        } else if !valid_symbol(event_symbol(&event))
            || match &event {
                RawEvent::Trade(trade) => trade.size <= 0,
                RawEvent::Book(book) => book.size < 0,
            }
        {
            Some(invalid())
        } else {
            None
        };
        if let Some(error) = error {
            self.failure = Some(error);
            return Err(error);
        }
        self.events.push(event);
        Ok(())
    }
    /// Returns the number of currently staged events.
    pub fn len(&self) -> usize {
        self.events.len()
    }
    /// Returns whether this operation has staged no events.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
    pub(super) fn clear(&mut self) {
        self.events.clear();
        self.failure = None;
    }
}

pub(super) struct Command {
    pub(super) range: Range<usize>,
    pub(super) destination: Option<SocketAddr>,
}

/// Checked command sink with fixed aggregate count/byte limits and owned payloads.
/// Commands send in order only after the callback and all effect checks succeed.
/// A later write failure cannot undo earlier remote effects; the SDK fails closed.
pub struct AdapterCommands {
    pub(super) commands: Vec<Command>,
    pub(super) bytes: Vec<u8>,
    limits: AdapterLimits,
    pub(super) failure: Option<SdkError>,
}
impl fmt::Debug for AdapterCommands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdapterCommands")
            .field("count", &self.commands.len())
            .field("bytes", &self.bytes.len())
            .field("failure", &self.failure)
            .finish()
    }
}
impl AdapterCommands {
    pub(super) fn new(limits: AdapterLimits) -> Result<Self, SdkError> {
        Ok(Self {
            commands: storage(limits.commands)?,
            bytes: storage(limits.command_bytes)?,
            limits,
            failure: None,
        })
    }
    /// Stages an owned stream command. The transport requires no destination.
    ///
    /// # Errors
    /// Rejects exceeded count/byte caps and poisons the operation without sending.
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), SdkError> {
        self.push(bytes, None)
    }
    /// Stages an owned datagram with an explicit target, including empty payloads.
    /// The backend validates destination family and multicast configuration on send.
    ///
    /// # Errors
    /// Rejects exceeded count/byte caps and poisons the operation without sending.
    pub fn send_to(&mut self, bytes: &[u8], destination: SocketAddr) -> Result<(), SdkError> {
        self.push(bytes, Some(destination))
    }
    /// Returns staged command count, without exposing credential-bearing payloads.
    pub fn len(&self) -> usize {
        self.commands.len()
    }
    /// Returns whether there are no staged commands.
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
    fn push(&mut self, bytes: &[u8], destination: Option<SocketAddr>) -> Result<(), SdkError> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        if self.commands.len() >= self.limits.commands
            || bytes.len() > self.limits.command_bytes - self.bytes.len()
        {
            let error = capacity();
            self.failure = Some(error);
            return Err(error);
        }
        let start = self.bytes.len();
        self.bytes.extend_from_slice(bytes);
        self.commands.push(Command {
            range: start..self.bytes.len(),
            destination,
        });
        Ok(())
    }
    pub(super) fn clear(&mut self) {
        self.commands.clear();
        self.bytes.clear();
        self.failure = None;
    }
}
