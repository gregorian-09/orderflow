//! Owned bounded CME packets and atomic multi-instrument recovery application.
//!
//! Key declarations and helpers are `application`, `contracts`, `replay`, `storage`,
//! `CmeMdpBufferedRecovery`, plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/cme` beside `cme_channel`, `cme_conformance`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use crate::{
    decode_cme_mdp_channel_reset, CmeMdpChannelAdmission, CmeMdpChannelError,
    CmeMdpChannelSequencer, CmeMdpFeed, CmeMdpMbpLevel, CmeMdpMbpRecoverySession,
    CmeMdpMbpRecoverySnapshot, CmeMdpRecoverySnapshotMessage, CmeMdpUdpPacket,
};
use std::{fmt, sync::Arc};

#[path = "cme_buffered/application.rs"]
mod application;
#[path = "cme_buffered/contracts.rs"]
mod contracts;
#[path = "cme_buffered/replay.rs"]
mod replay;
#[path = "cme_buffered/storage.rs"]
mod storage;
pub use application::CmeMdpPacketApplication;
use application::{Mode, Progress};
pub use contracts::*;
use storage::PacketStore;

/// Bounded raw-packet owner with registered MBP books and atomic recovery commits.
///
/// One instance belongs to one configured channel/generation. The host supplies
/// trusted initial live books and a statically dispatched exact-profile decoder.
/// Every applicable row must pass through the candidate transaction; callbacks
/// must not publish externally. Live packet application and complete snapshot/replay
/// batches commit all registered books together. Errors preserve published state
/// and retained data; capacity/integrity failure is an explicit fail-closed outcome.
/// Sockets, schema acquisition and normalization are separate owners.
pub struct CmeMdpBufferedRecovery<const CAPACITY: usize> {
    channel_id: u16,
    generation: u64,
    context: Arc<()>,
    limits: CmeMdpRetentionLimits,
    phase: CmeMdpBufferedState,
    channel: CmeMdpChannelSequencer,
    sessions: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    scratch: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    progress: Vec<Progress>,
    store: PacketStore,
    channel_reset_sequence: Option<u32>,
}

impl<const CAPACITY: usize> fmt::Debug for CmeMdpBufferedRecovery<CAPACITY> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CmeMdpBufferedRecovery")
            .field("channel_id", &self.channel_id)
            .field("generation", &self.generation)
            .field("state", &self.phase)
            .field("books", &self.sessions.len())
            .field("retained_packets", &self.store.len())
            .field("retained_bytes", &self.store.byte_len())
            .finish_non_exhaustive()
    }
}

fn reserved<T>(capacity: usize) -> Result<Vec<T>, CmeMdpBufferedError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(capacity)
        .map_err(|_| CmeMdpBufferedError::AllocationFailed)?;
    Ok(values)
}

fn validate_initial<const CAPACITY: usize>(
    sessions: &mut [CmeMdpMbpRecoverySession<CAPACITY>],
    through_packet: u32,
) -> Result<(), CmeMdpBufferedError> {
    if sessions.is_empty() {
        return Err(CmeMdpBufferedError::InvalidConfiguration("no live books"));
    }
    sessions.sort_unstable_by_key(|s| s.security_id());
    if sessions
        .windows(2)
        .any(|pair| pair[0].security_id() == pair[1].security_id())
    {
        return Err(CmeMdpBufferedError::InvalidConfiguration(
            "duplicate instrument",
        ));
    }
    for session in sessions {
        let recovery = session.recovery();
        if !session.is_ready()
            || recovery.last_rpt_seq().is_none()
            || recovery.last_transact_time_ns().is_none()
            || recovery
                .last_channel_sequence()
                .is_none_or(|last| last > through_packet)
        {
            return Err(CmeMdpBufferedError::InvalidConfiguration(
                "book lacks a compatible trusted live boundary",
            ));
        }
        session.observe_channel_progress(through_packet)?;
    }
    Ok(())
}

impl<const CAPACITY: usize> CmeMdpBufferedRecovery<CAPACITY> {
    /// Reserves all byte/descriptor/book candidates and copies a trusted live baseline.
    ///
    /// # Errors
    /// Rejects zero channel/generation, empty/duplicate/non-live/incompatible books,
    /// instrument-budget overflow or failed reservations. Caller input is unchanged.
    pub fn new(
        channel_id: u16,
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
        limits: CmeMdpRetentionLimits,
    ) -> Result<Self, CmeMdpBufferedError> {
        if channel_id == 0 || generation == 0 || initial.len() > limits.instruments() {
            return Err(CmeMdpBufferedError::InvalidConfiguration(
                "channel, generation or instrument count",
            ));
        }
        let mut sessions = reserved(limits.instruments())?;
        sessions.extend_from_slice(initial);
        validate_initial(&mut sessions, through_packet)?;
        let mut scratch = reserved(limits.instruments())?;
        scratch.extend_from_slice(&sessions);
        let mut progress = reserved(limits.instruments())?;
        progress.resize(sessions.len(), Progress::default());
        let mut channel = CmeMdpChannelSequencer::new();
        channel.reset_after_recovery(through_packet);
        Ok(Self {
            channel_id,
            generation,
            context: Arc::new(()),
            limits,
            phase: CmeMdpBufferedState::Live,
            channel,
            sessions,
            scratch,
            progress,
            store: PacketStore::new(limits)?,
            channel_reset_sequence: None,
        })
    }

    /// Returns the configured channel identity.
    pub const fn channel_id(&self) -> u16 {
        self.channel_id
    }
    /// Returns the current nonzero recovery generation.
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    /// Returns the aggregate publication gate.
    pub const fn state(&self) -> CmeMdpBufferedState {
        self.phase
    }
    /// Returns the immutable construction-time budgets.
    pub const fn limits(&self) -> CmeMdpRetentionLimits {
        self.limits
    }
    /// Returns the channel anchor represented by committed books, even during capture.
    pub fn committed_packet_sequence(&self) -> u32 {
        self.channel
            .last_sequence()
            .expect("a trusted channel baseline is always installed")
    }
    /// Returns registered immutable book/recovery owners in SecurityID order.
    /// Use the aggregate state, not an individual book alone, to authorize publication.
    pub fn sessions(&self) -> &[CmeMdpMbpRecoverySession<CAPACITY>] {
        &self.sessions
    }
    /// Returns the number of distinct retained packets.
    pub fn retained_packets(&self) -> usize {
        self.store.len()
    }
    /// Returns retained complete-packet bytes, excluding descriptors and book candidates.
    pub fn retained_bytes(&self) -> usize {
        self.store.byte_len()
    }
    /// Borrows one retained packet in channel-sequence order with source provenance.
    pub fn retained_packet(&self, index: usize) -> Option<CmeMdpRetainedPacket<'_>> {
        self.store.view(index)
    }
    /// Returns the most recent reset packet that the current baseline must cover.
    pub const fn channel_reset_sequence(&self) -> Option<u32> {
        self.channel_reset_sequence
    }

    fn stage_current(&mut self) {
        self.scratch.clear();
        self.scratch.extend_from_slice(&self.sessions);
    }

    fn stage_recovery(&mut self) -> Result<(), CmeMdpBufferedError> {
        self.stage_current();
        for candidate in &mut self.scratch {
            candidate.mark_recovery_required()?;
        }
        Ok(())
    }

    /// Closes all registered books for an externally detected loss/recovery event.
    /// Existing capture is idempotent; no data is discarded or snapshot fabricated.
    ///
    /// # Errors
    /// Failed generations require explicit reset. Any staging error preserves state.
    pub fn begin_recovery(&mut self) -> Result<(), CmeMdpBufferedError> {
        match self.phase {
            CmeMdpBufferedState::Failed(_) => Err(CmeMdpBufferedError::InvalidPhase),
            CmeMdpBufferedState::Capturing => Ok(()),
            CmeMdpBufferedState::Live => {
                self.stage_recovery()?;
                self.sessions.copy_from_slice(&self.scratch);
                self.phase = CmeMdpBufferedState::Capturing;
                Ok(())
            }
        }
    }

    /// Decodes and applies a one-message channel-reset datagram atomically.
    ///
    /// A reset for this owner's channel immediately closes aggregate readiness,
    /// empties every registered MBP book, discards packets from the invalidated
    /// epoch, and records the packet boundary that a replacement baseline must
    /// cover. The host still obtains and validates current CME recovery data;
    /// [`Self::reset_from_live`] reopens only after that complete live baseline
    /// is supplied. Daily statistics are not owned or cleared here.
    ///
    /// Reset datagrams must contain exactly one schema-13 template-4 message.
    /// A malformed frame or failed candidate transition leaves published books,
    /// channel admission, and retained data unchanged.
    ///
    /// # Errors
    /// Rejects oversized/malformed datagrams, another template, a multi-message
    /// reset packet, invalid feed sequencing, a failed recovery transition, or
    /// an owner already in a terminal failed phase.
    pub fn on_channel_reset_packet(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
    ) -> Result<CmeMdpBufferedChannelResetOutcome, CmeMdpBufferedError> {
        if matches!(self.phase, CmeMdpBufferedState::Failed(_)) {
            return Err(CmeMdpBufferedError::InvalidPhase);
        }
        if bytes.len() > self.limits.packet_bytes() {
            return Err(CmeMdpBufferedError::PacketTooLarge);
        }

        let packet = CmeMdpUdpPacket::decode(bytes)?;
        crate::cme_channel::validate_wire_packet(packet)?;
        let mut messages = packet.wire_messages();
        let message = messages
            .next()
            .ok_or(CmeMdpBufferedError::ProtocolRejected("empty reset packet"))??;
        if messages.next().is_some() {
            return Err(CmeMdpBufferedError::ProtocolRejected(
                "reset packet must contain one message",
            ));
        }
        let reset = decode_cme_mdp_channel_reset(message)?;
        let mut channel = self.channel;
        let admission = channel.admit_packet(source, packet)?;
        let sequence = packet.sequence();
        if matches!(admission, CmeMdpChannelAdmission::Duplicate { .. }) {
            return Ok(CmeMdpBufferedChannelResetOutcome::Duplicate(sequence));
        }

        let affects_owner = reset
            .application_ids()
            .any(|id| i32::from(id) == i32::from(self.channel_id));
        if !affects_owner {
            match admission {
                CmeMdpChannelAdmission::First { .. } | CmeMdpChannelAdmission::Applied { .. } => {
                    self.channel = channel;
                    return Ok(CmeMdpBufferedChannelResetOutcome::NotAffected(sequence));
                }
                CmeMdpChannelAdmission::Gap { .. }
                | CmeMdpChannelAdmission::AwaitingRecovery { .. } => {
                    self.begin_recovery()?;
                    self.channel = channel;
                    return Ok(CmeMdpBufferedChannelResetOutcome::GapRecoveryStarted(
                        sequence,
                    ));
                }
                CmeMdpChannelAdmission::Duplicate { .. } => {
                    unreachable!("duplicate returned above")
                }
            }
        }

        self.stage_current();
        for session in &mut self.scratch {
            session.invalidate_for_channel_reset()?;
        }
        self.sessions.copy_from_slice(&self.scratch);
        self.channel = channel;
        self.phase = CmeMdpBufferedState::Capturing;
        self.store.clear();
        self.channel_reset_sequence = Some(sequence);
        Ok(CmeMdpBufferedChannelResetOutcome::ResetStarted(sequence))
    }

    fn retain(
        &mut self,
        source: CmeMdpFeed,
        packet: CmeMdpUdpPacket<'_>,
        bytes: &[u8],
    ) -> Result<CmeMdpBufferedAdmission, CmeMdpBufferedError> {
        let was_live = self.phase == CmeMdpBufferedState::Live;
        if was_live {
            self.stage_recovery()?;
        }
        let result = self.store.insert(source, packet, bytes);
        if was_live {
            self.sessions.copy_from_slice(&self.scratch);
        }
        self.phase = CmeMdpBufferedState::Capturing;
        Ok(match result {
            Ok(true) => CmeMdpBufferedAdmission::Retained(packet.sequence()),
            Ok(false) => CmeMdpBufferedAdmission::Duplicate(packet.sequence()),
            Err(reason) => {
                self.phase = CmeMdpBufferedState::Failed(reason);
                CmeMdpBufferedAdmission::Failed(reason)
            }
        })
    }

    /// Validates/owns a packet or applies a complete live candidate transaction.
    ///
    /// Gap packets, including the first one, are retained with A/B provenance.
    /// Capture accepts bounded out-of-order backfill. Equal retained bytes merge
    /// source evidence; differing complete copies fail closed. Live instrument
    /// gaps roll back every candidate and retain the entire offending packet.
    /// `decode` must process all applicable rows through its transaction and
    /// propagate errors; returning success asserts complete application acceptance.
    /// Callbacks must not publish externally or rely on exactly-once invocation.
    ///
    /// # Errors
    /// Bad framing, oversized input, failed phase or decoder/book rejection leaves
    /// committed state and retained bytes unchanged. Capacity/integrity failures
    /// instead return explicit `Failed` outcomes and preserve previous retained data.
    pub fn on_packet_with<F>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
        mut decode: F,
    ) -> Result<CmeMdpBufferedAdmission, CmeMdpBufferedError>
    where
        F: FnMut(
            CmeMdpRetainedPacket<'_>,
            &mut CmeMdpPacketApplication<'_, CAPACITY>,
        ) -> Result<(), CmeMdpBufferedError>,
    {
        if matches!(self.phase, CmeMdpBufferedState::Failed(_)) {
            return Err(CmeMdpBufferedError::InvalidPhase);
        }
        if bytes.len() > self.limits.packet_bytes() {
            return Err(CmeMdpBufferedError::PacketTooLarge);
        }
        let packet = CmeMdpUdpPacket::decode(bytes)?;
        if self.phase == CmeMdpBufferedState::Capturing {
            crate::cme_channel::validate_wire_packet(packet)?;
            if self
                .channel_reset_sequence
                .is_some_and(|reset| packet.sequence() <= reset)
            {
                return Ok(CmeMdpBufferedAdmission::Duplicate(packet.sequence()));
            }
            if packet.sequence() <= self.committed_packet_sequence() {
                return Ok(CmeMdpBufferedAdmission::Duplicate(packet.sequence()));
            }
            return self.retain(source, packet, bytes);
        }
        let mut channel = self.channel;
        let admission = match channel.admit_wire_packet(source, packet) {
            Ok(admission) => admission,
            Err(CmeMdpChannelError::Sequence(_)) => {
                self.begin_recovery()?;
                let reason = CmeMdpRetentionFailure::SequenceExhausted;
                self.phase = CmeMdpBufferedState::Failed(reason);
                return Ok(CmeMdpBufferedAdmission::Failed(reason));
            }
            Err(error) => return Err(error.into()),
        };
        if matches!(admission, CmeMdpChannelAdmission::Duplicate { .. }) {
            return Ok(CmeMdpBufferedAdmission::Duplicate(packet.sequence()));
        }
        if !admission.is_admitted() {
            return self.retain(source, packet, bytes);
        }
        self.stage_current();
        for (progress, session) in self.progress.iter_mut().zip(&self.sessions) {
            *progress = Progress {
                rpt_seq: session
                    .recovery()
                    .last_rpt_seq()
                    .expect("trusted live RptSeq"),
                time: session
                    .recovery()
                    .last_transact_time_ns()
                    .expect("trusted live event time"),
                ..Progress::default()
            };
        }
        let view = CmeMdpRetainedPacket {
            bytes,
            packet,
            first_source: source,
            sources: contracts::source_bit(source),
        };
        let mut transaction = CmeMdpPacketApplication {
            sessions: &mut self.scratch,
            progress: &mut self.progress,
            sequence: packet.sequence(),
            mode: Mode::Live,
            error: None,
        };
        match decode(view, &mut transaction).and_then(|()| transaction.finish()) {
            Ok(()) => {
                self.sessions.copy_from_slice(&self.scratch);
                self.channel = channel;
                Ok(CmeMdpBufferedAdmission::Applied(packet.sequence()))
            }
            Err(CmeMdpBufferedError::InstrumentGap { .. }) => self.retain(source, packet, bytes),
            Err(error) => Err(error),
        }
    }

    /// Validates and binds decoded snapshot levels to this owner/generation.
    ///
    /// # Errors
    /// Requires capture phase, a registered SecurityID and valid book levels.
    /// Preparation performs no writes, packet releases or state changes.
    pub fn prepare_snapshot<'a>(
        &self,
        boundary: CmeMdpMbpRecoverySnapshot,
        bids: &'a [CmeMdpMbpLevel],
        offers: &'a [CmeMdpMbpLevel],
    ) -> Result<CmeMdpPreparedBookSnapshot<'a>, CmeMdpBufferedError> {
        if self.phase != CmeMdpBufferedState::Capturing {
            return Err(CmeMdpBufferedError::InvalidPhase);
        }
        let index = self
            .sessions
            .binary_search_by_key(&boundary.security_id(), |s| s.security_id())
            .map_err(|_| CmeMdpBufferedError::UnknownInstrument(boundary.security_id()))?;
        let mut book = *self.sessions[index].book();
        book.install_snapshot(bids, offers)?;
        Ok(CmeMdpPreparedBookSnapshot {
            context: Arc::clone(&self.context),
            boundary,
            bids,
            offers,
        })
    }

    /// Decodes a wire recovery snapshot into caller-owned level buffers and
    /// binds the resulting snapshot to this owner and generation.
    ///
    /// The owner validates phase, instrument identity and configured depth
    /// before either output buffer is written. CME statistics rows are excluded
    /// from the MBP levels and remain available from the borrowed message.
    ///
    /// # Errors
    /// Rejects invalid owner state, an unregistered instrument, malformed
    /// snapshot rows, insufficient buffers or invalid candidate book levels.
    pub fn prepare_wire_snapshot<'a>(
        &self,
        message: CmeMdpRecoverySnapshotMessage<'_>,
        bids: &'a mut [CmeMdpMbpLevel],
        offers: &'a mut [CmeMdpMbpLevel],
    ) -> Result<CmeMdpPreparedBookSnapshot<'a>, CmeMdpBufferedError> {
        if self.phase != CmeMdpBufferedState::Capturing {
            return Err(CmeMdpBufferedError::InvalidPhase);
        }
        let boundary = message.boundary();
        let index = self
            .sessions
            .binary_search_by_key(&boundary.security_id(), |session| session.security_id())
            .map_err(|_| CmeMdpBufferedError::UnknownInstrument(boundary.security_id()))?;
        let depth = self.sessions[index].book().depth();
        let (bid_count, offer_count) = message.validate_book_levels(depth, depth)?;
        message.copy_book_levels(bids, offers)?;
        self.prepare_snapshot(boundary, &bids[..bid_count], &offers[..offer_count])
    }

    /// Explicitly replaces a failed/captured generation with trusted live state.
    /// This discards retained data only after all new baseline validation succeeds.
    ///
    /// # Errors
    /// Non-increasing generation, excessive/invalid books or channel regression
    /// within a supplied book rejects without changing committed state/storage.
    pub fn reset_from_live(
        &mut self,
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
    ) -> Result<(), CmeMdpBufferedError> {
        if generation <= self.generation || initial.len() > self.limits.instruments() {
            return Err(CmeMdpBufferedError::InvalidConfiguration(
                "generation or instrument count",
            ));
        }
        if self
            .channel_reset_sequence
            .is_some_and(|reset| through_packet <= reset)
        {
            return Err(CmeMdpBufferedError::InvalidConfiguration(
                "live baseline does not advance beyond CME channel reset",
            ));
        }
        self.scratch.clear();
        self.scratch.extend_from_slice(initial);
        validate_initial(&mut self.scratch, through_packet)?;
        if self.channel_reset_sequence.is_some()
            && (self.scratch.len() != self.sessions.len()
                || self
                    .scratch
                    .iter()
                    .zip(&self.sessions)
                    .any(|(candidate, current)| candidate.security_id() != current.security_id()))
        {
            return Err(CmeMdpBufferedError::IncompleteSnapshots);
        }
        let context = Arc::new(());
        self.sessions.clear();
        self.sessions.extend_from_slice(&self.scratch);
        self.progress
            .resize(self.sessions.len(), Progress::default());
        self.channel.reset_after_recovery(through_packet);
        self.store.clear();
        self.generation = generation;
        self.context = context;
        self.phase = CmeMdpBufferedState::Live;
        self.channel_reset_sequence = None;
        Ok(())
    }
}
