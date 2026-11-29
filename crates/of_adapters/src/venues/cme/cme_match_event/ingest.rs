//! Complete-packet candidate validation and event-boundary staging.
//!
//! Key declarations and helpers are `bounded_add`. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_match_event` beside `application`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

impl<const CAPACITY: usize> CmeMdpMatchEventPublisher<CAPACITY> {
    pub(super) fn ingest<F>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
        now: u64,
        receive_time_ns: Option<u64>,
        decode: &mut F,
    ) -> Result<CmeMdpMatchEventAdmission, CmeMdpMatchEventError>
    where
        F: FnMut(
            SbeMessage<'_>,
            &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
        ) -> Result<(), CmeMdpMatchEventError>,
    {
        self.time(now)?;
        if bytes.len() > self.limits.packet_bytes {
            return Err(CmeMdpMatchEventError::BudgetExceeded("packet bytes"));
        }
        let packet = CmeMdpUdpPacket::decode(bytes)?;
        let sequence = packet.sequence();
        self.highest_seen = self.highest_seen.max(sequence);
        crate::cme_channel::validate_wire_packet(packet)
            .map_err(crate::CmeMdpBufferedError::from)?;
        if self.last_sequence == u32::MAX && sequence != u32::MAX {
            return Err(CmeMdpMatchEventError::ChannelGap);
        }
        let source_bit = match source {
            CmeMdpFeed::A => 1,
            CmeMdpFeed::B => 2,
        };
        if sequence <= self.last_sequence {
            if sequence == self.last_sequence && !self.last_packet.is_empty() {
                if self.last_packet != bytes {
                    return Err(CmeMdpMatchEventError::ConflictingCopy);
                }
                if let Some(event) = &mut self.open {
                    event.sources |= source_bit;
                }
            }
            return Ok(CmeMdpMatchEventAdmission::Duplicate);
        }
        if self.last_sequence.checked_add(1) != Some(sequence) {
            return Err(CmeMdpMatchEventError::ChannelGap);
        }
        self.working.copy_from_slice(&self.pending);
        if let Some(working_mbo) = self.working_mbo.as_deref_mut() {
            working_mbo.clone_from_slice(
                self.pending_mbo
                    .as_deref()
                    .expect("MBO staging arrays are enabled together"),
            );
        }
        let mut event = self.open;
        if let Some(event) = &mut event {
            event.packets =
                bounded_add(event.packets, 1, self.limits.event_packets, "event packets")?;
            event.last_packet = sequence;
            event.sources |= source_bit;
        }
        let mut message_count = 0;
        for message in packet.wire_messages() {
            let message = message?;
            message_count += 1;
            let header = message.header();
            let binding = self
                .templates
                .binary_search_by_key(&header.template_id(), |t| t.template_id)
                .ok()
                .map(|index| self.templates[index])
                .ok_or(CmeMdpMatchEventError::UnsupportedHeader)?;
            if header.schema_id() != CME_MDP_CORE_SCHEMA_ID
                || header.version() != CME_MDP_CHANNEL_310_SCHEMA_VERSION
                || header.block_length() < binding.minimum_root
            {
                return Err(CmeMdpMatchEventError::UnsupportedHeader);
            }
            let root = message.fixed_body()?;
            let indicator = binding
                .indicator_offset
                .map(|offset| root[usize::from(offset)]);
            let exchange_time_ns = binding
                .exchange_time_offset
                .map(|offset| {
                    let start = usize::from(offset);
                    let end = start + std::mem::size_of::<u64>();
                    let field = root
                        .get(start..end)
                        .ok_or(CmeMdpMatchEventError::UnsupportedHeader)?;
                    field
                        .try_into()
                        .map(u64::from_le_bytes)
                        .map_err(|_| CmeMdpMatchEventError::UnsupportedHeader)
                })
                .transpose()?;
            let gateway_time_ns = binding
                .exchange_time_offset
                .map(|_| packet.sending_time_ns());
            if indicator.is_some_and(|value| value & 0x60 != 0) {
                return Err(CmeMdpMatchEventError::UnsupportedIndicator(
                    indicator.unwrap(),
                ));
            }
            if indicator.is_some() {
                let current = event.get_or_insert(CmeMdpMatchEventEvidence {
                    first_packet: sequence,
                    last_packet: sequence,
                    messages: 0,
                    updates: 0,
                    mbo_updates: 0,
                    bytes: 0,
                    packets: 1,
                    sources: source_bit,
                    started_ns: now,
                    exchange_time_ns,
                    gateway_time_ns,
                    receive_time_ns,
                });
                current.messages = bounded_add(
                    current.messages,
                    1,
                    self.limits.event_messages,
                    "event messages",
                )?;
                current.bytes = bounded_add(
                    current.bytes,
                    message.body().len() + 10,
                    self.limits.event_bytes,
                    "event bytes",
                )?;
            }
            let mut outside_updates = 0;
            let mut outside_mbo_updates = 0;
            let (updates, mbo_updates) = if indicator.is_some() {
                let current = event.as_mut().unwrap();
                (&mut current.updates, &mut current.mbo_updates)
            } else {
                (&mut outside_updates, &mut outside_mbo_updates)
            };
            let mut app = CmeMdpMatchEventApplication {
                sessions: &mut self.working,
                mbo_books: self.working_mbo.as_deref_mut(),
                sequence,
                updates,
                mbo_updates,
                maximum: self.limits.event_updates,
                permits_rows: indicator.is_some(),
                error: None,
            };
            decode(message, &mut app)?;
            if let Some(error) = app.error {
                return Err(error);
            }
            for session in &mut self.working {
                session
                    .observe_channel_progress(sequence)
                    .map_err(crate::CmeMdpBufferedError::from)?;
            }
            if indicator.is_some_and(|value| value & 0x80 != 0) {
                if self.reports.len() == self.limits.packet_events {
                    return Err(CmeMdpMatchEventError::BudgetExceeded("packet events"));
                }
                self.reports.push(event.take().unwrap());
                self.event_books.extend_from_slice(&self.working);
                if let Some(event_mbo_books) = self.event_mbo_books.as_mut() {
                    event_mbo_books.extend_from_slice(
                        self.working_mbo
                            .as_deref()
                            .expect("MBO event and working states are enabled together"),
                    );
                }
            }
        }
        if message_count == 0 {
            return Err(crate::CmeMdpBufferedError::ProtocolRejected("empty CME packet").into());
        }
        if let Some(last) = self.reports.last() {
            let start = self.event_books.len() - self.published.len();
            self.published.copy_from_slice(&self.event_books[start..]);
            self.published_sequence = last.last_packet;
            if let Some(published_mbo) = self.published_mbo.as_deref_mut() {
                let event_mbo_books = self
                    .event_mbo_books
                    .as_deref()
                    .expect("MBO event and published states are enabled together");
                let start = event_mbo_books.len() - published_mbo.len();
                published_mbo.clone_from_slice(&event_mbo_books[start..]);
            }
        }
        self.pending.copy_from_slice(&self.working);
        if let Some(pending_mbo) = self.pending_mbo.as_deref_mut() {
            pending_mbo.clone_from_slice(
                self.working_mbo
                    .as_deref()
                    .expect("MBO pending and working states are enabled together"),
            );
        }
        self.open = event;
        self.last_sequence = sequence;
        self.last_packet.clear();
        self.last_packet.extend_from_slice(bytes);
        Ok(CmeMdpMatchEventAdmission::Accepted {
            completed: self.reports.len(),
            pending: self.open.is_some(),
        })
    }
}

fn bounded_add(
    value: usize,
    add: usize,
    limit: usize,
    name: &'static str,
) -> Result<usize, CmeMdpMatchEventError> {
    value
        .checked_add(add)
        .filter(|value| *value <= limit)
        .ok_or(CmeMdpMatchEventError::BudgetExceeded(name))
}
