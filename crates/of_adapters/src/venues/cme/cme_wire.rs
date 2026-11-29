//! Canonical CME MsgSize framing, explicitly separate from legacy generic prefixes.
//!
//! Key declarations and helpers are `CmeMdpWireMessageIter`. The file is grouped under
//! `crates/of_adapters/src/venues/cme` beside `cme_buffered`, `cme_channel`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use crate::{
    ByteCursor, CmeMdpChannelAdmission, CmeMdpChannelError, CmeMdpChannelSequencer,
    CmeMdpDecodeError, CmeMdpFeed, CmeMdpUdpPacket, SbeDecodeError, SbeMessage, CME_MDP_BYTE_ORDER,
    SBE_MESSAGE_HEADER_LEN,
};

impl<'a> crate::CmeMdpAdmittedPacket<'a> {
    /// Iterates canonical CME messages on this admitted packet.
    /// `messages()` retains its legacy generic-prefix convention.
    pub const fn wire_messages(self) -> CmeMdpWireMessageIter<'a> {
        self.packet().wire_messages()
    }
}

/// Borrowed canonical CME messages whose `MsgSize` includes its own two bytes.
///
/// Each yielded message has a complete SBE header and declared fixed body.
/// Failure yields one error and ends iteration. This is distinct from the
/// legacy [`crate::CmeMdpMessageIter`], whose generic prefix excludes itself.
#[derive(Debug, Clone, Copy)]
pub struct CmeMdpWireMessageIter<'a> {
    remaining: &'a [u8],
    failed: bool,
}
impl<'a> CmeMdpWireMessageIter<'a> {
    /// Returns unvisited canonical message bytes.
    pub const fn remaining_bytes(&self) -> &'a [u8] {
        self.remaining
    }
    /// Returns whether no unvisited message bytes remain.
    pub const fn is_empty(&self) -> bool {
        self.remaining.is_empty()
    }
    fn decode_next(&self) -> Result<(SbeMessage<'a>, &'a [u8]), CmeMdpDecodeError> {
        let mut cursor = ByteCursor::new(self.remaining);
        let size = usize::from(cursor.read_u16(CME_MDP_BYTE_ORDER)?);
        let minimum = 2 + SBE_MESSAGE_HEADER_LEN;
        if size < minimum {
            return Err(SbeDecodeError::DeclaredLengthTooSmall {
                declared: size,
                minimum,
            }
            .into());
        }
        if size > self.remaining.len() {
            return Err(SbeDecodeError::DeclaredLengthExceedsFrame {
                declared: size,
                available: self.remaining.len(),
            }
            .into());
        }
        let message = SbeMessage::decode(&self.remaining[2..size], CME_MDP_BYTE_ORDER)?;
        message.fixed_body()?;
        Ok((message, &self.remaining[size..]))
    }
}
impl<'a> Iterator for CmeMdpWireMessageIter<'a> {
    type Item = Result<SbeMessage<'a>, CmeMdpDecodeError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.remaining.is_empty() {
            return None;
        }
        match self.decode_next() {
            Ok((message, remaining)) => {
                self.remaining = remaining;
                Some(Ok(message))
            }
            Err(error) => {
                self.failed = true;
                self.remaining = &[];
                Some(Err(error))
            }
        }
    }
}

impl<'a> CmeMdpUdpPacket<'a> {
    /// Iterates canonical CME message sizes, including each size field itself.
    ///
    /// Unlike the legacy [`Self::messages`] generic-prefix convention, a CME
    /// `MsgSize` of 12 covers two size bytes, eight SBE-header bytes and two body
    /// bytes. The iterator validates fixed-body bounds and borrows all data.
    pub const fn wire_messages(self) -> CmeMdpWireMessageIter<'a> {
        CmeMdpWireMessageIter {
            remaining: self.message_bytes(),
            failed: false,
        }
    }
}

impl CmeMdpChannelSequencer {
    /// Validates all canonical CME message framing before admitting a datagram.
    ///
    /// # Errors
    /// Technical-header, complete-message/fixed-body or sequence failure preserves
    /// channel state. Use this explicit wire API for canonical CME `MsgSize`;
    /// existing legacy admission/iteration methods retain their old behavior.
    pub fn admit_wire_bytes<'a>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &'a [u8],
    ) -> Result<CmeMdpChannelAdmission<'a>, CmeMdpChannelError> {
        self.admit_wire_packet(source, CmeMdpUdpPacket::decode(bytes)?)
    }
    /// Validates canonical messages in an already decoded packet before admission.
    ///
    /// # Errors
    /// Any malformed message/root body or sequence error leaves the sequencer unchanged.
    pub fn admit_wire_packet<'a>(
        &mut self,
        source: CmeMdpFeed,
        packet: CmeMdpUdpPacket<'a>,
    ) -> Result<CmeMdpChannelAdmission<'a>, CmeMdpChannelError> {
        crate::cme_channel::validate_wire_packet(packet)?;
        self.admit_packet(source, packet)
    }
}
