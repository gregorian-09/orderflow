//! Synthetic test venue: u16 BE payload length, T/B-or-A/i64 price/u16 size/u32 seq. This
//! deliberately local schema proves SDK reuse, not any exchange certification.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `binance_snapshot_fixture`, `cme`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_adapters::{
    sdk::{AdapterCommands, AdapterEvents, AdapterInput, AdapterProcessor, SdkError, SdkErrorKind},
    BinaryByteOrder, LengthPrefixedFramer, RawEvent, SubscribeReq,
};
use of_core::{Side, SymbolId, TradePrint};
use std::net::SocketAddr;

#[derive(Clone)]
pub struct Venue {
    symbol: Option<SymbolId>,
    peer: Option<SocketAddr>,
    pending: [u8; 128],
    buffered: usize,
    sequence: u32,
}
impl Venue {
    pub fn sequence(&self) -> u32 {
        self.sequence
    }
    pub fn new(peer: Option<SocketAddr>) -> Self {
        Self {
            symbol: None,
            peer,
            pending: [0; 128],
            buffered: 0,
            sequence: 0,
        }
    }
    fn command(&self, commands: &mut AdapterCommands, bytes: &[u8]) -> Result<(), SdkError> {
        match self.peer {
            Some(peer) => commands.send_to(bytes, peer),
            None => commands.send(bytes),
        }
    }
    fn normalize(&mut self, payload: &[u8]) -> Result<RawEvent, SdkError> {
        let (side, price, size, sequence) = decode(payload)?;
        if self.sequence.checked_add(1) != Some(sequence) {
            return Err(protocol());
        }
        self.sequence = sequence;
        Ok(RawEvent::Trade(TradePrint {
            symbol: self.symbol.clone().ok_or_else(protocol)?,
            price,
            size: i64::from(size),
            aggressor_side: side,
            sequence: u64::from(sequence),
            ts_exchange_ns: u64::from(sequence) * 1000,
            ts_recv_ns: u64::from(sequence) * 1000 + 1,
        }))
    }
}
fn protocol() -> SdkError {
    SdkError::new(SdkErrorKind::Protocol)
}
fn decode(payload: &[u8]) -> Result<(Side, i64, u16, u32), SdkError> {
    if payload.len() != 16 || payload[0] != b'T' {
        return Err(protocol());
    }
    let side = match payload[1] {
        b'B' => Side::Bid,
        b'A' => Side::Ask,
        _ => return Err(protocol()),
    };
    let price = i64::from_be_bytes(payload[2..10].try_into().map_err(|_| protocol())?);
    let size = u16::from_be_bytes(payload[10..12].try_into().map_err(|_| protocol())?);
    let sequence = u32::from_be_bytes(payload[12..16].try_into().map_err(|_| protocol())?);
    if size == 0 {
        return Err(protocol());
    }
    Ok((side, price, size, sequence))
}
impl AdapterProcessor for Venue {
    fn on_connect(&mut self, commands: &mut AdapterCommands) -> Result<(), SdkError> {
        self.command(commands, b"HELLO")
    }
    fn on_subscribe(
        &mut self,
        request: &SubscribeReq,
        commands: &mut AdapterCommands,
    ) -> Result<(), SdkError> {
        if self
            .symbol
            .as_ref()
            .is_some_and(|symbol| symbol != &request.symbol)
        {
            return Err(protocol());
        }
        self.symbol = Some(request.symbol.clone());
        self.command(commands, b"SUB")
    }
    fn on_unsubscribe(
        &mut self,
        _: &SymbolId,
        commands: &mut AdapterCommands,
    ) -> Result<(), SdkError> {
        // Keep mapping/sequence history for late provider messages.
        self.command(commands, b"UNSUB")
    }
    fn on_input(
        &mut self,
        input: Option<AdapterInput<'_>>,
        events: &mut AdapterEvents,
        _: &mut AdapterCommands,
    ) -> Result<(), SdkError> {
        let Some(input) = input else {
            return Ok(());
        };
        if input.datagram_source() != self.peer {
            return Err(protocol());
        }
        let total = self
            .buffered
            .checked_add(input.bytes().len())
            .filter(|total| *total <= 128)
            .ok_or_else(protocol)?;
        let mut combined = [0; 128];
        combined[..self.buffered].copy_from_slice(&self.pending[..self.buffered]);
        combined[self.buffered..total].copy_from_slice(input.bytes());
        let mut storage = [0; 128];
        let mut framer = LengthPrefixedFramer::new(&mut storage, 2, BinaryByteOrder::BigEndian, 16)
            .map_err(|_| protocol())?;
        framer.push(&combined[..total]).map_err(|_| protocol())?;
        let mut consumed = 0;
        while let Some(frame) = framer.next_frame().map_err(|_| protocol())? {
            consumed += 2 + frame.len();
            events.push(self.normalize(frame.payload())?)?;
        }
        self.buffered = total - consumed;
        if self.peer.is_some() && self.buffered != 0 {
            return Err(protocol());
        }
        self.pending[..self.buffered].copy_from_slice(&combined[consumed..total]);
        Ok(())
    }
}
pub fn frame(price: i64, size: u16, sequence: u32) -> Vec<u8> {
    let mut bytes = vec![0, 16, b'T', b'B'];
    bytes.extend_from_slice(&price.to_be_bytes());
    bytes.extend_from_slice(&size.to_be_bytes());
    bytes.extend_from_slice(&sequence.to_be_bytes());
    bytes
}
pub fn symbol() -> SymbolId {
    SymbolId {
        venue: "CUSTOM".into(),
        symbol: "TEST".into(),
    }
}
