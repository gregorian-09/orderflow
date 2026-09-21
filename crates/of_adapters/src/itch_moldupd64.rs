//! Composed Nasdaq TotalView-ITCH over MoldUDP64 profile.
//!
//! The profile owns MoldUDP64 session/sequence state, the borrowed ITCH
//! decoder, and bounded directory/order state. It does not own a multicast
//! socket, a re-request socket, packet storage, or a retransmission scheduler.
//! A caller can therefore use the same profile with multicast, unicast
//! retransmissions, replay files, or a deterministic certification harness.

use std::error::Error;
use std::fmt;

use crate::itch::{decode_itch5, ItchDecodeError, ItchMessage};
use crate::itch_directory::{ItchDirectoryError, ItchStockLocateDirectory};
use crate::itch_order_book::{
    ItchOrder, ItchOrderBook, ItchOrderBookConfigError, ItchOrderBookError,
    ItchOrderBookSnapshotError, ItchOrderBookUpdate,
};
use crate::itch_projection::{
    validate_projection_context, ItchEventProjector, ItchProjectedEvent, ItchProjectionError,
};
use crate::moldupd64::{
    MoldUdp64DecodeError, MoldUdp64Packet, MoldUdp64PacketKind, MoldUdp64Receiver,
    MoldUdp64ReceiverError, MoldUdp64SequenceObservation,
};

/// A failure while composing MoldUDP64 delivery and ITCH application state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMoldUdp64ProfileError {
    /// MoldUDP64 packet validation or bounded datagram failure.
    Datagram(MoldUdp64DecodeError),
    /// MoldUDP64 session, sequence, or end-of-session failure.
    Receiver(MoldUdp64ReceiverError),
    /// ITCH payload validation failure.
    ItchDecode(ItchDecodeError),
    /// Stock Directory state rejected the update.
    Directory(ItchDirectoryError),
    /// Displayed-order state rejected the update.
    OrderBook(ItchOrderBookError),
    /// The fixed displayed-order capacity is invalid.
    Configuration(ItchOrderBookConfigError),
    /// Wire-semantic event projection rejected a decoded message.
    Projection(ItchProjectionError),
}

impl fmt::Display for ItchMoldUdp64ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Datagram(error) => write!(f, "MoldUDP64 datagram failed: {error}"),
            Self::Receiver(error) => write!(f, "MoldUDP64 receiver failed: {error}"),
            Self::ItchDecode(error) => write!(f, "MoldUDP64 ITCH payload failed: {error}"),
            Self::Directory(error) => write!(f, "ITCH directory update failed: {error}"),
            Self::OrderBook(error) => write!(f, "ITCH order-book update failed: {error}"),
            Self::Configuration(error) => write!(f, "ITCH profile configuration failed: {error}"),
            Self::Projection(error) => write!(f, "ITCH event projection failed: {error}"),
        }
    }
}

impl Error for ItchMoldUdp64ProfileError {}

impl From<MoldUdp64DecodeError> for ItchMoldUdp64ProfileError {
    fn from(error: MoldUdp64DecodeError) -> Self {
        Self::Datagram(error)
    }
}

impl From<MoldUdp64ReceiverError> for ItchMoldUdp64ProfileError {
    fn from(error: MoldUdp64ReceiverError) -> Self {
        Self::Receiver(error)
    }
}

impl From<ItchDecodeError> for ItchMoldUdp64ProfileError {
    fn from(error: ItchDecodeError) -> Self {
        Self::ItchDecode(error)
    }
}

impl From<ItchDirectoryError> for ItchMoldUdp64ProfileError {
    fn from(error: ItchDirectoryError) -> Self {
        Self::Directory(error)
    }
}

impl From<ItchOrderBookError> for ItchMoldUdp64ProfileError {
    fn from(error: ItchOrderBookError) -> Self {
        Self::OrderBook(error)
    }
}

impl From<ItchOrderBookConfigError> for ItchMoldUdp64ProfileError {
    fn from(error: ItchOrderBookConfigError) -> Self {
        Self::Configuration(error)
    }
}

impl From<ItchProjectionError> for ItchMoldUdp64ProfileError {
    fn from(error: ItchProjectionError) -> Self {
        Self::Projection(error)
    }
}

/// A bounded message projection emitted while a MoldUDP64 packet is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMoldUdp64MessageEvent<'a> {
    /// Implicit MoldUDP64 sequence assigned to this message block.
    pub sequence: u64,
    /// Borrowed typed ITCH message view.
    pub message: ItchMessage<'a>,
    /// Whether the message updated the day-scoped stock directory.
    pub directory_updated: bool,
    /// Displayed-order transition, when the message changed order state.
    pub order_update: Option<ItchOrderBookUpdate>,
}

/// A packet-level result from the composed MoldUDP64 profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchMoldUdp64Event {
    /// A contiguous data packet was admitted and every ITCH message was
    /// applied in wire order.
    Data {
        /// Sequence classification for the admitted packet.
        observation: MoldUdp64SequenceObservation,
    },
    /// A heartbeat advertised the next expected message sequence.
    Heartbeat {
        /// Sequence classification for the heartbeat.
        observation: MoldUdp64SequenceObservation,
    },
    /// An end marker was admitted and market state was cleared.
    EndOfSession {
        /// Sequence classification for the end marker.
        observation: MoldUdp64SequenceObservation,
    },
    /// A packet begins after a missing range and requires re-request recovery.
    Gap {
        /// Sequence classification containing the missing range boundary.
        observation: MoldUdp64SequenceObservation,
    },
    /// A packet is entirely older than the next expected sequence.
    Duplicate {
        /// Sequence classification for the ignored packet.
        observation: MoldUdp64SequenceObservation,
    },
    /// A packet overlaps the expected range without being contiguous.
    OutOfOrder {
        /// Sequence classification for the ignored packet.
        observation: MoldUdp64SequenceObservation,
    },
}

impl ItchMoldUdp64Event {
    /// Returns the underlying MoldUDP64 sequence classification.
    pub const fn observation(self) -> MoldUdp64SequenceObservation {
        match self {
            Self::Data { observation }
            | Self::Heartbeat { observation }
            | Self::EndOfSession { observation }
            | Self::Gap { observation }
            | Self::Duplicate { observation }
            | Self::OutOfOrder { observation } => observation,
        }
    }

    /// Returns whether the packet was admitted as contiguous application data.
    pub const fn is_data(self) -> bool {
        matches!(self, Self::Data { .. })
    }

    /// Returns whether the host should issue a MoldUDP64 re-request.
    pub const fn requires_recovery(self) -> bool {
        matches!(self, Self::Gap { .. })
    }
}

/// A bounded Nasdaq TotalView-ITCH 5.0 profile over MoldUDP64 1.00.
///
/// The profile composes the existing MoldUDP64 decoder and sequence receiver
/// with the borrowed ITCH codec, preallocated stock-locate directory, and
/// fixed-capacity displayed-order table. It performs no socket I/O and does
/// not allocate while applying a packet. The callback receives each decoded
/// message in wire order, allowing a host to project trades, directory
/// changes, and order transitions without an intermediate event vector.
#[derive(Debug)]
pub struct NasdaqItchMoldUdp64Profile {
    receiver: MoldUdp64Receiver,
    directory: ItchStockLocateDirectory,
    order_book: ItchOrderBook,
}

impl NasdaqItchMoldUdp64Profile {
    /// Creates a profile that learns the MoldUDP64 session from its first
    /// packet and uses a fixed displayed-order capacity.
    pub fn new(order_capacity: usize) -> Result<Self, ItchOrderBookConfigError> {
        Ok(Self {
            receiver: MoldUdp64Receiver::new(),
            directory: ItchStockLocateDirectory::new(),
            order_book: ItchOrderBook::new(order_capacity)?,
        })
    }

    /// Creates a profile pinned to a known ten-byte ASCII MoldUDP64 session.
    pub fn for_session(
        session: &[u8],
        order_capacity: usize,
    ) -> Result<Self, ItchMoldUdp64ProfileError> {
        Ok(Self {
            receiver: MoldUdp64Receiver::for_session(session)?,
            directory: ItchStockLocateDirectory::new(),
            order_book: ItchOrderBook::new(order_capacity)?,
        })
    }

    /// Returns the read-only MoldUDP64 receiver state.
    pub const fn receiver(&self) -> &MoldUdp64Receiver {
        &self.receiver
    }

    /// Returns the current day-scoped stock-locate directory.
    pub const fn directory(&self) -> &ItchStockLocateDirectory {
        &self.directory
    }

    /// Returns the current displayed-order state.
    pub const fn order_book(&self) -> &ItchOrderBook {
        &self.order_book
    }

    /// Installs a complete displayed-order snapshot without changing receiver
    /// sequence or directory state.
    ///
    /// The host must verify the provider-specific snapshot end marker and
    /// sequence boundary before calling this method. Validation happens before
    /// replacement, so malformed or oversized input leaves the current book
    /// intact. Coordinate the sequence boundary with
    /// [`crate::RecoveryController`] before replaying incrementals.
    pub fn install_order_book_snapshot(
        &mut self,
        orders: &[ItchOrder],
    ) -> Result<(), ItchOrderBookSnapshotError> {
        self.order_book.install_snapshot(orders)
    }

    /// Decodes and applies one complete MoldUDP64 datagram.
    ///
    /// `max_message_len` bounds each variable-length MoldUDP64 message before
    /// any ITCH decoding occurs. `on_message` is called once for each
    /// contiguous ITCH message after the complete packet has been decoded and
    /// sequence-validated. Gap, duplicate, and overlapping packets do not
    /// invoke the callback.
    pub fn on_datagram<'a, F>(
        &mut self,
        datagram: &'a [u8],
        max_message_len: usize,
        on_message: F,
    ) -> Result<ItchMoldUdp64Event, ItchMoldUdp64ProfileError>
    where
        F: FnMut(ItchMoldUdp64MessageEvent<'a>),
    {
        let packet = MoldUdp64Packet::decode(datagram, max_message_len)?;
        self.on_packet(packet, on_message)
    }

    /// Decodes one datagram and emits copied wire-semantic ITCH events.
    ///
    /// This additive convenience path uses the same bounded datagram and
    /// sequence admission as [`Self::on_datagram`]. Only contiguous data
    /// messages invoke `emit`; gap, duplicate, out-of-order, heartbeat, and
    /// end-of-session packets do not produce market events. The host supplies
    /// `ts_recv_ns`, so no clock or allocation is introduced by the profile.
    pub fn on_datagram_projected<F>(
        &mut self,
        datagram: &[u8],
        max_message_len: usize,
        ts_recv_ns: u64,
        mut emit: F,
    ) -> Result<ItchMoldUdp64Event, ItchMoldUdp64ProfileError>
    where
        F: FnMut(ItchProjectedEvent),
    {
        let packet = MoldUdp64Packet::decode(datagram, max_message_len)?;
        self.on_packet_with_projection(packet, |_| {}, Some(&mut emit), ts_recv_ns)
    }

    /// Applies one already-decoded MoldUDP64 packet without copying it.
    ///
    /// The receiver is cloned into a fixed-size candidate before sequence
    /// admission. Every ITCH payload in a contiguous data packet is decoded
    /// before that candidate replaces the live receiver, so a malformed later
    /// message cannot consume the packet's sequence range. A directory or
    /// order-state failure after admission is a readiness failure; the host
    /// must stop normalized output and reset or discard this profile.
    pub fn on_packet<'a, F>(
        &mut self,
        packet: MoldUdp64Packet<'a>,
        on_message: F,
    ) -> Result<ItchMoldUdp64Event, ItchMoldUdp64ProfileError>
    where
        F: FnMut(ItchMoldUdp64MessageEvent<'a>),
    {
        self.on_packet_with_projection(packet, on_message, None, 0)
    }

    /// Applies one decoded datagram and emits copied wire-semantic ITCH events.
    ///
    /// The packet is fully decoded before the receiver candidate is committed,
    /// exactly as in [`Self::on_packet`]. The callback is then invoked in
    /// packet message order while the profile applies directory and detailed
    /// order state. The event values own their fixed-width fields and do not
    /// borrow the datagram after this call returns.
    pub fn on_packet_projected<'a, F>(
        &mut self,
        packet: MoldUdp64Packet<'a>,
        ts_recv_ns: u64,
        mut emit: F,
    ) -> Result<ItchMoldUdp64Event, ItchMoldUdp64ProfileError>
    where
        F: FnMut(ItchProjectedEvent),
    {
        self.on_packet_with_projection(packet, |_| {}, Some(&mut emit), ts_recv_ns)
    }

    fn on_packet_with_projection<'a, F>(
        &mut self,
        packet: MoldUdp64Packet<'a>,
        mut on_message: F,
        mut projected: Option<&mut dyn FnMut(ItchProjectedEvent)>,
        ts_recv_ns: u64,
    ) -> Result<ItchMoldUdp64Event, ItchMoldUdp64ProfileError>
    where
        F: FnMut(ItchMoldUdp64MessageEvent<'a>),
    {
        let mut candidate = self.receiver.clone();
        let observation = candidate.observe_packet(&packet)?;

        if packet.kind() == MoldUdp64PacketKind::Data && observation.is_contiguous() {
            for message in packet.messages() {
                decode_itch5(message.payload())?;
            }
        }

        self.receiver = candidate;

        if packet.kind() == MoldUdp64PacketKind::Data && observation.is_contiguous() {
            for message in packet.messages() {
                let decoded = decode_itch5(message.payload())?;
                let directory_updated = match &decoded {
                    ItchMessage::StockDirectory(directory) => {
                        self.directory.apply(directory)?;
                        true
                    }
                    _ => false,
                };
                if projected.is_some() {
                    validate_projection_context(&decoded, &self.directory)?;
                }
                let transition = match self.order_book.apply_message_detailed(&decoded) {
                    Ok(transition) => Some(transition),
                    Err(ItchOrderBookError::UnsupportedMessageType { .. }) => None,
                    Err(error) => return Err(error.into()),
                };
                if let Some(projected) = projected.as_mut() {
                    ItchEventProjector::new().project_message(
                        &decoded,
                        transition.as_ref(),
                        &self.directory,
                        message.sequence(),
                        ts_recv_ns,
                        &mut **projected,
                    )?;
                }
                let order_update = transition.map(|transition| transition.update);
                on_message(ItchMoldUdp64MessageEvent {
                    sequence: message.sequence(),
                    message: decoded,
                    directory_updated,
                    order_update,
                });
            }
        }

        if packet.kind() == MoldUdp64PacketKind::EndOfSession {
            self.reset_market_state();
        }

        Ok(match observation {
            MoldUdp64SequenceObservation::FirstData { .. }
            | MoldUdp64SequenceObservation::NextData { .. } => {
                ItchMoldUdp64Event::Data { observation }
            }
            MoldUdp64SequenceObservation::Heartbeat { .. } => {
                ItchMoldUdp64Event::Heartbeat { observation }
            }
            MoldUdp64SequenceObservation::EndOfSession { .. } => {
                ItchMoldUdp64Event::EndOfSession { observation }
            }
            MoldUdp64SequenceObservation::Gap { .. } => ItchMoldUdp64Event::Gap { observation },
            MoldUdp64SequenceObservation::Duplicate { .. } => {
                ItchMoldUdp64Event::Duplicate { observation }
            }
            MoldUdp64SequenceObservation::OutOfOrder { .. } => {
                ItchMoldUdp64Event::OutOfOrder { observation }
            }
        })
    }

    /// Clears the directory and displayed-order state while retaining the
    /// current MoldUDP64 receiver sequence.
    pub fn reset_market_state(&mut self) {
        self.directory.reset();
        self.order_book.reset();
    }

    /// Resets the receiver and all market state for a new session or day.
    pub fn reset_session(&mut self) {
        self.receiver = MoldUdp64Receiver::new();
        self.reset_market_state();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itch::ItchMessageType;
    use crate::moldupd64::{
        encode_moldupd64_control, encode_moldupd64_packet, MoldUdp64ReceiverState,
    };
    use crate::ItchProjectedBookAction;

    fn session() -> &'static [u8] {
        b"SESSION   "
    }

    fn add_payload() -> Vec<u8> {
        let mut payload = vec![b'A', 0, 7, 0, 8, 0, 0, 0, 1, 2, 3];
        payload.extend_from_slice(&42_u64.to_be_bytes());
        payload.push(b'B');
        payload.extend_from_slice(&100_u32.to_be_bytes());
        payload.extend_from_slice(b"AAPL    ");
        payload.extend_from_slice(&1_234_500_u32.to_be_bytes());
        payload
    }

    fn directory_payload() -> Vec<u8> {
        let mut payload = vec![b'R', 0, 7, 0, 7, 0, 0, 0, 1, 2, 3];
        payload.extend_from_slice(b"AAPL    ");
        payload.push(b'Q');
        payload.push(b'N');
        payload.extend_from_slice(&100_u32.to_be_bytes());
        payload.push(b'Y');
        payload.push(b'A');
        payload.extend_from_slice(b"  ");
        payload.push(b'P');
        payload.push(b'Y');
        payload.push(b'N');
        payload.push(b'1');
        payload.push(b'Y');
        payload.extend_from_slice(&2_u32.to_be_bytes());
        payload.push(b'N');
        payload
    }

    fn trade_payload() -> Vec<u8> {
        let mut payload = vec![b'P', 0, 7, 0, 8, 0, 0, 0, 1, 2, 3];
        payload.extend_from_slice(&0_u64.to_be_bytes());
        payload.push(b'B');
        payload.extend_from_slice(&10_u32.to_be_bytes());
        payload.extend_from_slice(b"AAPL    ");
        payload.extend_from_slice(&1_234_500_u32.to_be_bytes());
        payload.extend_from_slice(&99_u64.to_be_bytes());
        payload
    }

    fn data_packet(sequence: u64, messages: &[Vec<u8>]) -> Vec<u8> {
        let capacity = 20
            + messages
                .iter()
                .map(|message| 2 + message.len())
                .sum::<usize>();
        let mut output = vec![0_u8; capacity];
        let references: Vec<&[u8]> = messages.iter().map(Vec::as_slice).collect();
        let length =
            encode_moldupd64_packet(session(), sequence, &references, &mut output).unwrap();
        output.truncate(length);
        output
    }

    fn control_packet(sequence: u64, kind: MoldUdp64PacketKind) -> Vec<u8> {
        let mut output = [0_u8; 20];
        let length = encode_moldupd64_control(session(), sequence, kind, &mut output).unwrap();
        output[..length].to_vec()
    }

    #[test]
    fn applies_multiple_itch_messages_in_sequence_order() {
        let mut profile = NasdaqItchMoldUdp64Profile::new(8).unwrap();
        let wire = data_packet(10, &[add_payload(), trade_payload()]);
        let mut seen = Vec::new();
        let event = profile
            .on_datagram(&wire, 128, |message| {
                seen.push((message.sequence, message.message.message_type()));
            })
            .unwrap();

        assert!(matches!(event, ItchMoldUdp64Event::Data { .. }));
        assert_eq!(
            seen,
            vec![
                (10, ItchMessageType::AddOrder),
                (11, ItchMessageType::Trade)
            ]
        );
        assert_eq!(profile.receiver().next_expected_sequence(), Some(12));
        assert_eq!(profile.order_book().get(42).unwrap().shares, 100);
    }

    #[test]
    fn malformed_later_message_does_not_advance_or_apply_packet() {
        let mut profile = NasdaqItchMoldUdp64Profile::new(8).unwrap();
        let wire = data_packet(10, &[add_payload(), vec![b'?']]);
        let mut callback_count = 0;
        assert!(matches!(
            profile.on_datagram(&wire, 128, |_| callback_count += 1),
            Err(ItchMoldUdp64ProfileError::ItchDecode(
                ItchDecodeError::UnknownMessageType { message_type: b'?' }
            ))
        ));
        assert_eq!(callback_count, 0);
        assert_eq!(profile.receiver().next_expected_sequence(), None);
        assert!(profile.order_book().is_empty());
    }

    #[test]
    fn gap_is_reported_without_callback_and_recovered_packet_applies() {
        let mut profile = NasdaqItchMoldUdp64Profile::for_session(session(), 8).unwrap();
        let first = data_packet(10, &[add_payload()]);
        profile.on_datagram(&first, 128, |_| {}).unwrap();
        let gap = data_packet(12, &[trade_payload()]);
        let mut callback_count = 0;
        let event = profile
            .on_datagram(&gap, 128, |_| callback_count += 1)
            .unwrap();
        assert!(event.requires_recovery());
        assert_eq!(callback_count, 0);
        assert_eq!(profile.receiver().next_expected_sequence(), Some(11));

        let recovered = data_packet(11, &[trade_payload()]);
        profile
            .on_datagram(&recovered, 128, |_| callback_count += 1)
            .unwrap();
        assert_eq!(callback_count, 1);
        assert_eq!(profile.receiver().next_expected_sequence(), Some(12));
    }

    #[test]
    fn end_of_session_clears_market_state_and_requires_reset_for_reuse() {
        let mut profile = NasdaqItchMoldUdp64Profile::new(8).unwrap();
        let first = data_packet(10, &[add_payload()]);
        profile.on_datagram(&first, 128, |_| {}).unwrap();
        let end = control_packet(11, MoldUdp64PacketKind::EndOfSession);
        let event = profile.on_datagram(&end, 128, |_| {}).unwrap();

        assert!(matches!(event, ItchMoldUdp64Event::EndOfSession { .. }));
        assert!(profile.order_book().is_empty());
        assert_eq!(profile.receiver().state(), MoldUdp64ReceiverState::Ended);
        assert!(matches!(
            profile.on_datagram(&first, 128, |_| {}),
            Err(ItchMoldUdp64ProfileError::Receiver(
                MoldUdp64ReceiverError::AfterEndOfSession
            ))
        ));
        profile.reset_session();
        profile.on_datagram(&first, 128, |_| {}).unwrap();
        assert!(profile.order_book().contains(42));
    }

    #[test]
    fn projected_path_emits_messages_in_datagram_order() {
        let mut profile = NasdaqItchMoldUdp64Profile::new(8).unwrap();
        let wire = data_packet(10, &[directory_payload(), add_payload()]);
        let mut seen = Vec::new();
        let event = profile
            .on_datagram_projected(&wire, 128, 500, |event| seen.push(event))
            .unwrap();

        assert!(matches!(event, ItchMoldUdp64Event::Data { .. }));
        assert!(matches!(
            seen.as_slice(),
            [
                ItchProjectedEvent::Directory { sequence: 10, .. },
                ItchProjectedEvent::Book {
                    sequence: 11,
                    action: ItchProjectedBookAction::Upsert,
                    order_reference_number: 42,
                    size: 100,
                    ..
                }
            ]
        ));
        assert_eq!(profile.receiver().next_expected_sequence(), Some(12));
    }

    #[test]
    fn projected_gap_does_not_invoke_callback() {
        let mut profile = NasdaqItchMoldUdp64Profile::new(8).unwrap();
        let first = data_packet(10, &[directory_payload()]);
        profile
            .on_datagram_projected(&first, 128, 500, |_| {})
            .unwrap();
        let gap = data_packet(12, &[add_payload()]);
        let mut count = 0;
        let event = profile
            .on_datagram_projected(&gap, 128, 501, |_| count += 1)
            .unwrap();
        assert!(event.requires_recovery());
        assert_eq!(count, 0);
        assert_eq!(profile.receiver().next_expected_sequence(), Some(11));
    }
}
