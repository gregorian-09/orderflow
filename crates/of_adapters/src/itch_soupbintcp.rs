//! Composed Nasdaq TotalView-ITCH over SoupBinTCP profile.
//!
//! The profile owns protocol state and the bounded ITCH market state, but it
//! does not own a socket or a framer. A host can therefore reuse the existing
//! caller-buffered [`crate::soupbintcp::SoupBinTcpFramer`] with a synchronous socket, a replay
//! file, or another transport while keeping session and application handling
//! identical.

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
use crate::soupbintcp::{
    SoupBinTcpPacket, SoupBinTcpPacketType, SoupBinTcpRejectReason, SoupBinTcpSession,
    SoupBinTcpSessionError, SoupBinTcpSessionEvent, SoupBinTcpSessionPhase,
};

/// A failure while composing SoupBinTCP session and ITCH application state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItchSoupBinTcpProfileError {
    /// SoupBinTCP login, lifecycle, or implicit-sequence failure.
    Session(SoupBinTcpSessionError),
    /// ITCH payload validation failure.
    ItchDecode(ItchDecodeError),
    /// Stock Directory state rejected the update.
    Directory(ItchDirectoryError),
    /// Displayed-order state rejected the update.
    OrderBook(ItchOrderBookError),
    /// Wire-semantic event projection rejected the decoded message.
    Projection(ItchProjectionError),
}

impl fmt::Display for ItchSoupBinTcpProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Session(error) => write!(f, "ITCH SoupBinTCP session failed: {error}"),
            Self::ItchDecode(error) => write!(f, "ITCH SoupBinTCP payload failed: {error}"),
            Self::Directory(error) => write!(f, "ITCH directory update failed: {error}"),
            Self::OrderBook(error) => write!(f, "ITCH order-book update failed: {error}"),
            Self::Projection(error) => write!(f, "ITCH event projection failed: {error}"),
        }
    }
}

impl Error for ItchSoupBinTcpProfileError {}

impl From<SoupBinTcpSessionError> for ItchSoupBinTcpProfileError {
    fn from(error: SoupBinTcpSessionError) -> Self {
        Self::Session(error)
    }
}

impl From<ItchDecodeError> for ItchSoupBinTcpProfileError {
    fn from(error: ItchDecodeError) -> Self {
        Self::ItchDecode(error)
    }
}

impl From<ItchDirectoryError> for ItchSoupBinTcpProfileError {
    fn from(error: ItchDirectoryError) -> Self {
        Self::Directory(error)
    }
}

impl From<ItchOrderBookError> for ItchSoupBinTcpProfileError {
    fn from(error: ItchOrderBookError) -> Self {
        Self::OrderBook(error)
    }
}

impl From<ItchProjectionError> for ItchSoupBinTcpProfileError {
    fn from(error: ItchProjectionError) -> Self {
        Self::Projection(error)
    }
}

/// One accepted server result from the composed Nasdaq profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItchSoupBinTcpEvent<'a> {
    /// A debug packet that carries no market-data message.
    Debug {
        /// Borrowed diagnostic bytes.
        payload: &'a [u8],
    },
    /// Login was accepted and application sequence starts at the reported value.
    LoginAccepted {
        /// Server session identifier.
        session: &'a [u8],
        /// First ITCH sequence assigned to the next sequenced packet.
        next_sequence: u64,
    },
    /// Login was rejected by the server.
    LoginRejected {
        /// Server rejection reason.
        reason: SoupBinTcpRejectReason,
    },
    /// One validated ITCH message and any state transition it caused.
    SequencedMessage {
        /// Sequence assigned by SoupBinTCP's implicit sequenced-data stream.
        sequence: u64,
        /// Borrowed typed ITCH message view.
        message: ItchMessage<'a>,
        /// Whether the message updated the day-scoped stock directory.
        directory_updated: bool,
        /// Displayed-order transition, when the message was an order-lifecycle message.
        order_update: Option<ItchOrderBookUpdate>,
    },
    /// A server heartbeat was received.
    ServerHeartbeat,
    /// The server ended the session and profile market state was reset.
    EndOfSession,
}

/// A bounded Nasdaq TotalView-ITCH 5.0 application profile over SoupBinTCP 3.0.
///
/// The profile composes the existing SoupBinTCP session with the borrowed
/// ITCH decoder, the preallocated stock-locate directory, and the fixed
/// displayed-order table. It owns no network resource and performs no heap
/// allocation after construction. The host still owns the framer storage and
/// decides when to reconnect or request a fresh market snapshot.
#[derive(Debug)]
pub struct NasdaqItchSoupBinTcpProfile {
    session: SoupBinTcpSession,
    directory: ItchStockLocateDirectory,
    order_book: ItchOrderBook,
}

impl NasdaqItchSoupBinTcpProfile {
    /// Creates an empty profile with a fixed displayed-order capacity.
    pub fn new(order_capacity: usize) -> Result<Self, ItchOrderBookConfigError> {
        Ok(Self {
            session: SoupBinTcpSession::new(),
            directory: ItchStockLocateDirectory::new(),
            order_book: ItchOrderBook::new(order_capacity)?,
        })
    }

    /// Returns the composed SoupBinTCP session state.
    pub const fn session(&self) -> &SoupBinTcpSession {
        &self.session
    }

    /// Returns the current day-scoped stock-locate directory.
    pub const fn directory(&self) -> &ItchStockLocateDirectory {
        &self.directory
    }

    /// Returns the current displayed-order state.
    pub const fn order_book(&self) -> &ItchOrderBook {
        &self.order_book
    }

    /// Installs a complete displayed-order snapshot without changing session
    /// or directory state.
    ///
    /// The host should call this only after its provider-specific snapshot end
    /// marker and sequence boundary have been verified. The operation is
    /// validated before replacing the current book, so malformed or oversized
    /// input leaves the existing displayed-order state intact. Callers must
    /// coordinate the sequence boundary with [`crate::RecoveryController`].
    pub fn install_order_book_snapshot(
        &mut self,
        orders: &[ItchOrder],
    ) -> Result<(), ItchOrderBookSnapshotError> {
        self.order_book.install_snapshot(orders)
    }

    /// Marks that a caller has sent a SoupBinTCP login request.
    pub fn begin_login(&mut self) -> Result<(), ItchSoupBinTcpProfileError> {
        self.session.begin_login()?;
        Ok(())
    }

    /// Applies one server packet and projects a sequenced payload into ITCH state.
    ///
    /// When the session is active, the ITCH payload is decoded before the
    /// session counter advances. A malformed application payload therefore
    /// cannot silently consume a valid sequence boundary. Semantic state
    /// failures after decoding are returned as errors and require the host to
    /// reset or discard the profile rather than continuing with an uncertain
    /// displayed book.
    pub fn on_server_packet<'a>(
        &mut self,
        packet: SoupBinTcpPacket<'a>,
    ) -> Result<ItchSoupBinTcpEvent<'a>, ItchSoupBinTcpProfileError> {
        self.on_server_packet_with_projection(packet, 0, None)
    }

    /// Applies one server packet and emits copied wire-semantic ITCH events.
    ///
    /// This additive convenience path preserves [`Self::on_server_packet`]
    /// unchanged while composing the detailed order transition and
    /// [`ItchEventProjector`] in the profile. The callback receives no event
    /// for login, heartbeat, debug, rejected, or end-of-session packets. It is
    /// invoked only for an ITCH message accepted by the SoupBinTCP session and
    /// profile state machine. `ts_recv_ns` is supplied by the host so the
    /// profile never reads a clock on the feed path.
    pub fn on_server_packet_projected<'a, F>(
        &mut self,
        packet: SoupBinTcpPacket<'a>,
        ts_recv_ns: u64,
        mut emit: F,
    ) -> Result<ItchSoupBinTcpEvent<'a>, ItchSoupBinTcpProfileError>
    where
        F: FnMut(ItchProjectedEvent),
    {
        self.on_server_packet_with_projection(packet, ts_recv_ns, Some(&mut emit))
    }

    fn on_server_packet_with_projection<'a>(
        &mut self,
        packet: SoupBinTcpPacket<'a>,
        ts_recv_ns: u64,
        mut projected: Option<&mut dyn FnMut(ItchProjectedEvent)>,
    ) -> Result<ItchSoupBinTcpEvent<'a>, ItchSoupBinTcpProfileError> {
        let decoded = if self.session.phase() == SoupBinTcpSessionPhase::Active
            && packet.packet_type() == SoupBinTcpPacketType::SequencedData
        {
            Some(decode_itch5(
                packet
                    .sequenced_data()
                    .map_err(SoupBinTcpSessionError::from)?,
            )?)
        } else {
            None
        };

        if let (Some(message), Some(_)) = (decoded.as_ref(), projected.as_ref()) {
            validate_projection_context(message, &self.directory)?;
        }

        let event = self.session.on_server_packet(packet)?;
        match event {
            SoupBinTcpSessionEvent::Debug { payload } => Ok(ItchSoupBinTcpEvent::Debug { payload }),
            SoupBinTcpSessionEvent::LoginAccepted {
                session,
                next_sequence,
            } => Ok(ItchSoupBinTcpEvent::LoginAccepted {
                session,
                next_sequence,
            }),
            SoupBinTcpSessionEvent::LoginRejected { reason } => {
                Ok(ItchSoupBinTcpEvent::LoginRejected { reason })
            }
            SoupBinTcpSessionEvent::SequencedData { sequence, payload } => {
                let message = match decoded {
                    Some(message) => message,
                    None => decode_itch5(payload)?,
                };
                let directory_updated = match &message {
                    ItchMessage::StockDirectory(directory) => {
                        self.directory.apply(directory)?;
                        true
                    }
                    _ => false,
                };
                let transition = match self.order_book.apply_message_detailed(&message) {
                    Ok(transition) => Some(transition),
                    Err(ItchOrderBookError::UnsupportedMessageType { .. }) => None,
                    Err(error) => return Err(error.into()),
                };
                if let Some(projected) = projected.as_mut() {
                    ItchEventProjector::new().project_message(
                        &message,
                        transition.as_ref(),
                        &self.directory,
                        sequence,
                        ts_recv_ns,
                        &mut **projected,
                    )?;
                }
                let order_update = transition.map(|transition| transition.update);
                Ok(ItchSoupBinTcpEvent::SequencedMessage {
                    sequence,
                    message,
                    directory_updated,
                    order_update,
                })
            }
            SoupBinTcpSessionEvent::ServerHeartbeat => Ok(ItchSoupBinTcpEvent::ServerHeartbeat),
            SoupBinTcpSessionEvent::EndOfSession => {
                self.reset_market_state();
                Ok(ItchSoupBinTcpEvent::EndOfSession)
            }
        }
    }

    /// Resets directory and displayed-order state while retaining allocations.
    pub fn reset_market_state(&mut self) {
        self.directory.reset();
        self.order_book.reset();
    }

    /// Disconnects the session and clears all day-specific market state.
    pub fn disconnect(&mut self) {
        self.session.disconnect();
        self.reset_market_state();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itch::ItchMessageType;
    use crate::soupbintcp::{encode_soupbintcp_packet, SoupBinTcpFramer};
    use crate::ItchProjectedBookAction;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestEvent {
        LoginAccepted {
            next_sequence: u64,
        },
        SequencedMessage {
            sequence: u64,
            message_type: ItchMessageType,
            directory_updated: bool,
            order_update: Option<ItchOrderBookUpdate>,
        },
    }

    fn login_accepted_packet() -> Vec<u8> {
        let mut payload = [b' '; 30];
        payload[..10].copy_from_slice(b"SESSION123");
        payload[10..].copy_from_slice(b"00000000000000000001");
        let mut packet = vec![0_u8; 33];
        let length =
            encode_soupbintcp_packet(SoupBinTcpPacketType::LoginAccepted, &payload, &mut packet)
                .unwrap();
        packet.truncate(length);
        packet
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

    fn server_packet_bytes(payload: &[u8]) -> Vec<u8> {
        let mut packet = vec![0_u8; payload.len() + 3];
        let length =
            encode_soupbintcp_packet(SoupBinTcpPacketType::SequencedData, payload, &mut packet)
                .unwrap();
        packet.truncate(length);
        packet
    }

    fn apply_packet(
        profile: &mut NasdaqItchSoupBinTcpProfile,
        encoded: &[u8],
        storage: &mut [u8],
    ) -> Result<TestEvent, ItchSoupBinTcpProfileError> {
        let mut framer = SoupBinTcpFramer::new(storage, 64).unwrap();
        framer.push(encoded).unwrap();
        let packet = framer.next_packet().unwrap().unwrap();
        match profile.on_server_packet(packet)? {
            ItchSoupBinTcpEvent::LoginAccepted { next_sequence, .. } => {
                Ok(TestEvent::LoginAccepted { next_sequence })
            }
            ItchSoupBinTcpEvent::SequencedMessage {
                sequence,
                message,
                directory_updated,
                order_update,
            } => Ok(TestEvent::SequencedMessage {
                sequence,
                message_type: message.message_type(),
                directory_updated,
                order_update,
            }),
            other => panic!("unexpected test event: {other:?}"),
        }
    }

    #[test]
    fn composes_login_decode_and_order_state_without_transport_ownership() {
        let mut profile = NasdaqItchSoupBinTcpProfile::new(8).unwrap();
        profile.begin_login().unwrap();
        let login = login_accepted_packet();
        let mut storage = [0_u8; 128];
        let event = apply_packet(&mut profile, &login, &mut storage).unwrap();
        assert!(matches!(
            event,
            TestEvent::LoginAccepted { next_sequence: 1 }
        ));

        let add = server_packet_bytes(&add_payload());
        let event = apply_packet(&mut profile, &add, &mut storage).unwrap();
        let TestEvent::SequencedMessage {
            sequence,
            message_type,
            order_update,
            directory_updated,
        } = event
        else {
            panic!("expected sequenced ITCH message");
        };
        assert_eq!(sequence, 1);
        assert_eq!(message_type, ItchMessageType::AddOrder);
        assert!(!directory_updated);
        assert!(matches!(
            order_update,
            Some(ItchOrderBookUpdate::Added { .. })
        ));
        assert_eq!(profile.order_book().get(42).unwrap().shares, 100);
        assert_eq!(profile.session().next_sequence(), Some(2));
    }

    #[test]
    fn malformed_itch_payload_does_not_advance_soup_sequence() {
        let mut profile = NasdaqItchSoupBinTcpProfile::new(8).unwrap();
        profile.begin_login().unwrap();
        let login = login_accepted_packet();
        let mut storage = [0_u8; 128];
        apply_packet(&mut profile, &login, &mut storage).unwrap();

        let malformed = server_packet_bytes(b"?");
        assert!(matches!(
            apply_packet(&mut profile, &malformed, &mut storage),
            Err(ItchSoupBinTcpProfileError::ItchDecode(
                ItchDecodeError::UnknownMessageType { message_type: b'?' }
            ))
        ));
        assert_eq!(profile.session().next_sequence(), Some(1));
        assert!(profile.order_book().is_empty());
    }

    #[test]
    fn unsupported_trade_payload_is_valid_but_does_not_mutate_order_book() {
        let mut profile = NasdaqItchSoupBinTcpProfile::new(8).unwrap();
        profile.begin_login().unwrap();
        let login = login_accepted_packet();
        let mut storage = [0_u8; 128];
        apply_packet(&mut profile, &login, &mut storage).unwrap();

        let mut trade = vec![b'P', 0, 7, 0, 8, 0, 0, 0, 1, 2, 3];
        trade.extend_from_slice(&0_u64.to_be_bytes());
        trade.push(b'B');
        trade.extend_from_slice(&10_u32.to_be_bytes());
        trade.extend_from_slice(b"AAPL    ");
        trade.extend_from_slice(&1_234_500_u32.to_be_bytes());
        trade.extend_from_slice(&99_u64.to_be_bytes());
        let encoded = server_packet_bytes(&trade);
        let event = apply_packet(&mut profile, &encoded, &mut storage).unwrap();
        let TestEvent::SequencedMessage { order_update, .. } = event else {
            panic!("expected sequenced trade");
        };
        assert!(order_update.is_none());
        assert!(profile.order_book().is_empty());
    }

    #[test]
    fn projected_path_emits_directory_and_order_events_after_session_admission() {
        let mut profile = NasdaqItchSoupBinTcpProfile::new(8).unwrap();
        profile.begin_login().unwrap();
        let login = login_accepted_packet();
        let mut storage = [0_u8; 256];
        apply_packet(&mut profile, &login, &mut storage).unwrap();

        let directory = server_packet_bytes(&directory_payload());
        let mut directory_events = Vec::new();
        let mut framer = SoupBinTcpFramer::new(&mut storage, 128).unwrap();
        framer.push(&directory).unwrap();
        let packet = framer.next_packet().unwrap().unwrap();
        let event = profile
            .on_server_packet_projected(packet, 100, |event| directory_events.push(event))
            .unwrap();
        assert!(matches!(
            event,
            ItchSoupBinTcpEvent::SequencedMessage {
                directory_updated: true,
                order_update: None,
                ..
            }
        ));
        let _ = event;
        assert!(matches!(
            directory_events.as_slice(),
            [ItchProjectedEvent::Directory { .. }]
        ));

        let add = server_packet_bytes(&add_payload());
        let mut order_events = Vec::new();
        let mut framer = SoupBinTcpFramer::new(&mut storage, 128).unwrap();
        framer.push(&add).unwrap();
        let packet = framer.next_packet().unwrap().unwrap();
        let event = profile
            .on_server_packet_projected(packet, 101, |event| order_events.push(event))
            .unwrap();
        assert!(matches!(
            event,
            ItchSoupBinTcpEvent::SequencedMessage {
                sequence: 2,
                order_update: Some(ItchOrderBookUpdate::Added { .. }),
                ..
            }
        ));
        assert!(matches!(
            order_events.as_slice(),
            [ItchProjectedEvent::Book {
                action: ItchProjectedBookAction::Upsert,
                order_reference_number: 42,
                size: 100,
                ..
            }]
        ));
    }
}
