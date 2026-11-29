//! One bounded SoupBinTCP snapshot connection; owner schedules retries.
//!
//! Key declarations and helpers are `CHUNK`, `FRAME`, `Glimpse`. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_service` beside `contracts`, `controller`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::{contracts::transport, ItchServiceError as Error};
use crate::{
    soupbintcp::{
        encode_soupbintcp_packet, SoupBinTcpFramer, SoupBinTcpLoginRequest, SoupBinTcpPacketType,
        SoupBinTcpSession, SoupBinTcpSessionEvent,
    },
    transport::{StreamLimits, StreamReceive, StreamSend, StreamTransport, TransportControl},
    ItchGlimpseOrderSnapshot,
};
use std::time::Instant;

const CHUNK: usize = 8192;
const FRAME: usize = 65_537;

pub(super) struct Glimpse {
    stream: StreamTransport,
    session: SoupBinTcpSession,
    control: TransportControl,
    raw: Vec<u8>,
    framing: Vec<u8>,
    receive: Vec<u8>,
    session_id: [u8; 10],
    deadline: Instant,
    last_send: Instant,
}
impl Glimpse {
    pub(super) fn connect(
        endpoint: &super::ItchGlimpseEndpoint,
        control: TransportControl,
        deadline: Instant,
    ) -> Result<Self, Error> {
        let mut raw = Vec::new();
        raw.try_reserve_exact(FRAME + CHUNK)
            .map_err(|_| Error::Capacity)?;
        let mut framing = Vec::new();
        framing
            .try_reserve_exact(FRAME)
            .map_err(|_| Error::Capacity)?;
        framing.resize(FRAME, 0);
        let mut receive = Vec::new();
        receive
            .try_reserve_exact(CHUNK)
            .map_err(|_| Error::Capacity)?;
        receive.resize(CHUNK, 0);
        let mut login = [0u8; 128];
        let count = SoupBinTcpLoginRequest::new(
            &endpoint.username,
            &endpoint.password,
            &endpoint.session,
            0,
        )
        .and_then(|request| request.encode_into(&mut login))
        .map_err(|_| Error::InvalidConfiguration)?;
        let mut stream = StreamTransport::connect(
            endpoint.peer,
            StreamLimits::new(CHUNK, 128).map_err(transport)?,
            endpoint.tls.as_deref(),
            &control,
        )
        .map_err(transport)?;
        stream
            .begin_send(&login[..count], &control)
            .map_err(transport)?;
        let mut session = SoupBinTcpSession::new();
        session.begin_login().map_err(|_| Error::Protocol)?;
        Ok(Self {
            stream,
            session,
            control,
            raw,
            framing,
            receive,
            session_id: endpoint.session,
            deadline,
            last_send: Instant::now(),
        })
    }
    pub(super) fn poll(
        &mut self,
        snapshot: &mut ItchGlimpseOrderSnapshot,
        work: usize,
    ) -> Result<(), Error> {
        self.control.remaining().map_err(transport)?;
        if self.stream.pending_bytes() != 0
            && self.stream.poll_send().map_err(transport)? == StreamSend::Pending
        {
            return Ok(());
        }
        let mut consumed = 0usize;
        for _ in 0..work {
            if self.raw.len() - consumed < 2 {
                break;
            }
            let body = u16::from_be_bytes([self.raw[consumed], self.raw[consumed + 1]]) as usize;
            if body == 0 {
                return Err(Error::Protocol);
            }
            let length = body + 2;
            if self.raw.len() - consumed < length {
                break;
            }
            let mut framer =
                SoupBinTcpFramer::new(&mut self.framing, 65_534).map_err(|_| Error::Protocol)?;
            framer
                .push(&self.raw[consumed..consumed + length])
                .map_err(|_| Error::Protocol)?;
            let packet = framer
                .next_packet()
                .map_err(|_| Error::Protocol)?
                .ok_or(Error::Protocol)?;
            match self
                .session
                .on_server_packet(packet)
                .map_err(|_| Error::Protocol)?
            {
                SoupBinTcpSessionEvent::LoginAccepted { session, .. }
                    if session != self.session_id =>
                {
                    return Err(Error::SessionMismatch)
                }
                SoupBinTcpSessionEvent::SequencedData { payload, .. } => snapshot
                    .push_payload(payload)
                    .map_err(|_| Error::Protocol)?,
                SoupBinTcpSessionEvent::LoginRejected { .. }
                | SoupBinTcpSessionEvent::EndOfSession => return Err(Error::Transport),
                _ => {}
            }
            consumed += length;
            if snapshot.snapshot_sequence().is_some() {
                break;
            }
        }
        if consumed != 0 {
            self.raw.copy_within(consumed.., 0);
            self.raw.truncate(self.raw.len() - consumed);
        }
        if snapshot.snapshot_sequence().is_some() {
            return Ok(());
        }
        if self.raw.len() >= 2 {
            let next = u16::from_be_bytes([self.raw[0], self.raw[1]]) as usize + 2;
            if self.raw.len() >= next {
                return Ok(());
            }
        }
        if self.last_send.elapsed() >= std::time::Duration::from_secs(1) {
            let mut heartbeat = [0u8; 3];
            let len = encode_soupbintcp_packet(
                SoupBinTcpPacketType::ClientHeartbeat,
                &[],
                &mut heartbeat,
            )
            .map_err(|_| Error::Protocol)?;
            self.stream
                .begin_send(&heartbeat[..len], &self.control)
                .map_err(transport)?;
            self.last_send = Instant::now();
        }
        // Do not consume socket bytes when the bounded framing buffer is full.
        if self.raw.len() > FRAME {
            return Err(Error::Capacity);
        }
        match self
            .stream
            .try_receive(&mut self.receive, &self.control)
            .map_err(transport)?
        {
            StreamReceive::Data(count) => self.raw.extend_from_slice(&self.receive[..count]),
            StreamReceive::Eof => return Err(Error::Transport),
            StreamReceive::Pending => {}
        }
        Ok(())
    }
    pub(super) fn deadline(&self) -> Instant {
        self.deadline
    }
}
