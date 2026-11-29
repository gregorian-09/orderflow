//! Schema-bound match-event staging and packet-atomic publication.
//!
//! Key declarations and helpers are `application`, `contracts`, `decoder`, `ingest`, `reserve`,
//! plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_match_event` beside `application`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

mod application;
mod contracts;
mod decoder;
mod ingest;
pub use application::CmeMdpMatchEventApplication;
pub use contracts::*;
pub use decoder::decode_cme_channel_310_template_46;

use crate::{
    CmeMdpFeed, CmeMdpMboBook, CmeMdpMbpRecoverySession, CmeMdpUdpPacket, SbeMessage,
    CME_MDP_CHANNEL_310_SCHEMA_VERSION, CME_MDP_CORE_SCHEMA_ID,
};
use std::fmt;

fn reserve<T>(capacity: usize) -> Result<Vec<T>, CmeMdpMatchEventError> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(capacity)
        .map_err(|_| CmeMdpMatchEventError::AllocationFailed)?;
    Ok(result)
}

fn validate_baseline<const CAPACITY: usize>(
    sessions: &mut [CmeMdpMbpRecoverySession<CAPACITY>],
    through: u32,
) -> Result<(), CmeMdpMatchEventError> {
    sessions.sort_unstable_by_key(|s| s.security_id());
    if sessions.is_empty()
        || sessions
            .windows(2)
            .any(|p| p[0].security_id() == p[1].security_id())
    {
        return Err(CmeMdpMatchEventError::InvalidConfiguration(
            "empty/duplicate books",
        ));
    }
    for session in sessions {
        let recovery = session.recovery();
        if !session.is_ready()
            || recovery.last_rpt_seq().is_none()
            || recovery.last_transact_time_ns().is_none()
            || recovery
                .last_channel_sequence()
                .is_none_or(|seq| seq > through)
        {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "untrusted book boundary",
            ));
        }
        session
            .observe_channel_progress(through)
            .map_err(crate::CmeMdpBufferedError::from)?;
    }
    Ok(())
}

fn validate_mbo_baseline<const CAPACITY: usize>(
    books: &[CmeMdpMboBook<128>],
    sessions: &[CmeMdpMbpRecoverySession<CAPACITY>],
) -> Result<(), CmeMdpMatchEventError> {
    if books.len() != sessions.len()
        || books
            .iter()
            .zip(sessions)
            .any(|(book, session)| book.security_id() != session.security_id())
    {
        return Err(CmeMdpMatchEventError::InvalidConfiguration(
            "MBO baseline instrument set/order",
        ));
    }
    Ok(())
}

/// Bounded multi-instrument publication at CME MatchEventIndicator bit-7 boundaries.
///
/// This owner fixes channel 310's schema identity/version (1/13), validates
/// canonical UDP/SBE framing, and reads indicators through exact-schema host
/// template bindings. The supplied semantic decoder must validate each complete
/// message, including untracked rows and following groups, without external
/// publication. Unknown/unbound messages fail closed. This owner does not fetch
/// schemas, open sockets, implement reset controls, or certify a deployment.
///
/// Initial/restart books must represent a trusted **complete-event boundary at
/// the end of the entire anchor packet**, including every message in it.
/// A mid-packet event boundary would silently lose its later message suffix.
/// A packet anchor alone cannot prove that a snapshot ends between events;
/// the recovery service must establish that evidence before constructing it.
/// Bit 2 never publishes an event. Live recovery-resend/reserved bits fail closed.
/// A gap, decode/application error, timeout, panic or budget failure preserves
/// the last published books and requires a fresh proven baseline/generation.
///
/// Construction reserves three instrument arrays, one snapshot per possible
/// completed event in a packet, reports, template bindings and one datagram.
/// Ingest and restart perform no owner allocations. Packet validation precedes
/// any publication, including events completed before a later bad message.
pub struct CmeMdpMatchEventPublisher<const CAPACITY: usize> {
    generation: u64,
    limits: CmeMdpMatchEventLimits,
    templates: Vec<CmeMdpMatchEventTemplate>,
    published: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    pending: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    working: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    event_books: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    published_mbo: Option<Vec<CmeMdpMboBook<128>>>,
    pending_mbo: Option<Vec<CmeMdpMboBook<128>>>,
    working_mbo: Option<Vec<CmeMdpMboBook<128>>>,
    event_mbo_books: Option<Vec<CmeMdpMboBook<128>>>,
    reports: Vec<CmeMdpMatchEventEvidence>,
    open: Option<CmeMdpMatchEventEvidence>,
    last_sequence: u32,
    published_sequence: u32,
    highest_seen: u32,
    last_packet: Vec<u8>,
    last_now: Option<u64>,
    failed: bool,
}
impl<const CAPACITY: usize> fmt::Debug for CmeMdpMatchEventPublisher<CAPACITY> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CmeMdpMatchEventPublisher")
            .field("generation", &self.generation)
            .field("last_sequence", &self.last_sequence)
            .field("open", &self.open)
            .field("mbo_enabled", &self.published_mbo.is_some())
            .field("failed", &self.failed)
            .finish_non_exhaustive()
    }
}
impl<const CAPACITY: usize> CmeMdpMatchEventPublisher<CAPACITY> {
    /// Reserves storage and copies a trusted complete-event baseline at packet end.
    ///
    /// # Errors
    /// Rejects zero generation, empty/duplicate templates or books, incompatible
    /// book boundaries, instrument-budget overflow and failed reservations.
    /// The host must obtain template offsets from its exact schema artifact.
    pub fn new(
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
        templates: &[CmeMdpMatchEventTemplate],
        limits: CmeMdpMatchEventLimits,
    ) -> Result<Self, CmeMdpMatchEventError> {
        if generation == 0
            || initial.len() > limits.instruments
            || templates.is_empty()
            || templates.len() > usize::from(u16::MAX)
        {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "generation/books/templates",
            ));
        }
        let mut bindings = reserve(templates.len())?;
        bindings.extend_from_slice(templates);
        bindings.sort_unstable_by_key(|t| t.template_id);
        if bindings
            .windows(2)
            .any(|p| p[0].template_id == p[1].template_id)
        {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "duplicate template",
            ));
        }
        let mut published = reserve(initial.len())?;
        published.extend_from_slice(initial);
        validate_baseline(&mut published, through_packet)?;
        let mut pending = reserve(initial.len())?;
        pending.extend_from_slice(&published);
        let mut working = reserve(initial.len())?;
        working.extend_from_slice(&published);
        let snapshots = limits
            .packet_events
            .checked_mul(initial.len())
            .ok_or(CmeMdpMatchEventError::AllocationFailed)?;
        Ok(Self {
            generation,
            limits,
            templates: bindings,
            published,
            pending,
            working,
            event_books: reserve(snapshots)?,
            published_mbo: None,
            pending_mbo: None,
            working_mbo: None,
            event_mbo_books: None,
            reports: reserve(limits.packet_events)?,
            open: None,
            last_sequence: through_packet,
            published_sequence: through_packet,
            highest_seen: through_packet,
            last_packet: reserve(limits.packet_bytes)?,
            last_now: None,
            failed: false,
        })
    }

    /// Constructs an event publisher with an MBO baseline for every instrument.
    ///
    /// MBO state is opt-in because the existing constructor accepts only MBP
    /// snapshots. Each order book must use the same SecurityID ordering as the
    /// MBP baseline. MBO books retain up to 128 orders each.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::new`], or rejects an MBO baseline whose
    /// instrument set or ordering differs from the MBP baseline.
    pub fn new_with_mbo_baseline(
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
        initial_mbo: &[CmeMdpMboBook<128>],
        templates: &[CmeMdpMatchEventTemplate],
        limits: CmeMdpMatchEventLimits,
    ) -> Result<Self, CmeMdpMatchEventError> {
        let mut publisher = Self::new(generation, through_packet, initial, templates, limits)?;
        validate_mbo_baseline(initial_mbo, &publisher.published)?;
        let mut published_mbo = reserve(initial_mbo.len())?;
        published_mbo.extend_from_slice(initial_mbo);
        let mut pending_mbo = reserve(initial_mbo.len())?;
        pending_mbo.extend_from_slice(initial_mbo);
        let mut working_mbo = reserve(initial_mbo.len())?;
        working_mbo.extend_from_slice(initial_mbo);
        let snapshot_count = publisher
            .limits
            .packet_events
            .checked_mul(initial_mbo.len())
            .ok_or(CmeMdpMatchEventError::AllocationFailed)?;
        publisher.published_mbo = Some(published_mbo);
        publisher.pending_mbo = Some(pending_mbo);
        publisher.working_mbo = Some(working_mbo);
        publisher.event_mbo_books = Some(reserve(snapshot_count)?);
        Ok(publisher)
    }

    /// Returns the nonzero baseline/recovery generation.
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    /// Reports whether ingest failed and requires a fresh proven baseline.
    pub const fn is_failed(&self) -> bool {
        self.failed
    }
    /// Reports whether all accepted event messages have reached a complete boundary.
    pub fn is_ready(&self) -> bool {
        !self.failed && self.open.is_none()
    }
    /// Returns whether an incomplete event is staged, including after failure.
    pub const fn has_pending_event(&self) -> bool {
        self.open.is_some()
    }
    /// Returns the last complete-event packet represented by published books.
    /// Later messages in that packet may belong to an unpublished next event.
    pub const fn published_packet_sequence(&self) -> u32 {
        self.published_sequence
    }
    /// Returns immutable last-published books in SecurityID order for diagnostics.
    /// Use readiness or completed-event evidence to authorize consumer publication.
    pub fn published_sessions(&self) -> &[CmeMdpMbpRecoverySession<CAPACITY>] {
        &self.published
    }

    /// Reports whether this publisher has an order-level MBO baseline.
    pub const fn has_mbo_baseline(&self) -> bool {
        self.published_mbo.is_some()
    }

    /// Returns the last published order books when an MBO baseline is enabled.
    pub fn published_mbo_books(&self) -> Option<&[CmeMdpMboBook<128>]> {
        self.published_mbo.as_deref()
    }

    /// Returns one completed event's order books in registered instrument order.
    ///
    /// Output follows the same lifetime as [`Self::completed_event`]. It is
    /// unavailable when the publisher was constructed without an MBO baseline.
    pub fn completed_event_mbo(
        &self,
        index: usize,
    ) -> Option<(&CmeMdpMatchEventEvidence, &[CmeMdpMboBook<128>])> {
        if self.failed {
            return None;
        }
        let reports = &self.reports;
        let report = reports.get(index)?;
        let books = self.event_mbo_books.as_deref()?;
        let per_event = self.published.len();
        let start = index.checked_mul(per_event)?;
        Some((report, books.get(start..start.checked_add(per_event)?)?))
    }

    /// Borrows one accepted complete event and its book snapshots in event order.
    ///
    /// Output remains valid until the next ingest/restart/check call. It is empty
    /// after a failed packet, so no successful prefix of that packet can escape.
    /// A later open event does not invalidate earlier fully accepted output.
    pub fn completed_event(
        &self,
        index: usize,
    ) -> Option<(
        &CmeMdpMatchEventEvidence,
        &[CmeMdpMbpRecoverySession<CAPACITY>],
    )> {
        if self.failed {
            return None;
        }
        let report = self.reports.get(index)?;
        let start = index.checked_mul(self.published.len())?;
        Some((
            report,
            &self.event_books[start..start + self.published.len()],
        ))
    }

    fn time(&mut self, now: u64) -> Result<(), CmeMdpMatchEventError> {
        if self.last_now.is_some_and(|last| now < last) {
            return Err(CmeMdpMatchEventError::ClockRegression);
        }
        self.last_now = Some(now);
        if self
            .open
            .is_some_and(|event| now - event.started_ns >= self.limits.timeout_ns)
        {
            return Err(CmeMdpMatchEventError::Timeout);
        }
        Ok(())
    }

    /// Checks an idle or busy incomplete event against its original deadline.
    /// Duplicate traffic does not extend the deadline. Clears prior output.
    ///
    /// # Errors
    /// A timeout, clock regression or existing failure closes readiness.
    pub fn check_deadline(&mut self, now_ns: u64) -> Result<(), CmeMdpMatchEventError> {
        self.reports.clear();
        self.event_books.clear();
        if let Some(books) = &mut self.event_mbo_books {
            books.clear();
        }
        if self.failed {
            return Err(CmeMdpMatchEventError::Failed);
        }
        if let Err(error) = self.time(now_ns) {
            self.failed = true;
            return Err(error);
        }
        Ok(())
    }

    /// Closes publication for externally detected loss, reset or cancellation.
    /// Last published books and private staging remain available for diagnostics;
    /// completed output is revoked. Only a proven new baseline can reopen it.
    pub fn invalidate(&mut self) {
        self.failed = true;
        self.reports.clear();
        self.event_books.clear();
        if let Some(books) = &mut self.event_mbo_books {
            books.clear();
        }
    }

    /// Accepts one canonical datagram using a statically dispatched full decoder.
    ///
    /// Feed A/B share a packet sequence space. Exact copies of the latest packet
    /// are deduplicated; older sequences are discarded without semantic decoding.
    /// Older duplicate bytes are not retained or compared. Weekly/session reset
    /// detection belongs to the control workflow; it must trigger a proven restart.
    /// The receive clock is monotonic nanoseconds, supplied even for duplicates.
    /// The callback must return errors for unsupported semantics and validate all
    /// message bytes. Its external side effects cannot be rolled back.
    ///
    /// # Errors
    /// Any wire/profile/semantic/budget/sequence/time error closes readiness and
    /// publishes no part of the offered packet. A callback panic also leaves the
    /// gate closed when caught by the host. Prior published books are preserved.
    pub fn on_packet_with<F>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
        now_ns: u64,
        decode: F,
    ) -> Result<CmeMdpMatchEventAdmission, CmeMdpMatchEventError>
    where
        F: FnMut(
            SbeMessage<'_>,
            &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
        ) -> Result<(), CmeMdpMatchEventError>,
    {
        self.on_packet_inner(source, bytes, now_ns, None, decode)
    }

    /// Accepts a canonical datagram while retaining host UTC receive provenance.
    ///
    /// `now_monotonic_ns` drives deadlines and regression checks. The separate
    /// `receive_time_ns` must be UTC nanoseconds in the same epoch as CME's
    /// exchange and gateway timestamps. It is retained only as event evidence;
    /// it never affects timeout decisions.
    ///
    /// # Errors
    /// Returns the same packet, decoder, sequence, timeout, and budget errors as
    /// [`Self::on_packet_with`]. Any such failure closes readiness and preserves
    /// prior published books and caller-owned output.
    pub fn on_packet_with_receive_time<F>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
        now_monotonic_ns: u64,
        receive_time_ns: u64,
        decode: F,
    ) -> Result<CmeMdpMatchEventAdmission, CmeMdpMatchEventError>
    where
        F: FnMut(
            SbeMessage<'_>,
            &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
        ) -> Result<(), CmeMdpMatchEventError>,
    {
        self.on_packet_inner(
            source,
            bytes,
            now_monotonic_ns,
            Some(receive_time_ns),
            decode,
        )
    }

    fn on_packet_inner<F>(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
        now_monotonic_ns: u64,
        receive_time_ns: Option<u64>,
        mut decode: F,
    ) -> Result<CmeMdpMatchEventAdmission, CmeMdpMatchEventError>
    where
        F: FnMut(
            SbeMessage<'_>,
            &mut CmeMdpMatchEventApplication<'_, CAPACITY>,
        ) -> Result<(), CmeMdpMatchEventError>,
    {
        if self.failed {
            return Err(CmeMdpMatchEventError::Failed);
        }
        self.failed = true; // Unwinding cannot accidentally leave publication enabled.
        self.reports.clear();
        self.event_books.clear();
        if let Some(books) = &mut self.event_mbo_books {
            books.clear();
        }
        let result = self.ingest(
            source,
            bytes,
            now_monotonic_ns,
            receive_time_ns,
            &mut decode,
        );
        if result.is_ok() {
            self.failed = false;
        } else {
            self.reports.clear();
            self.event_books.clear();
            if let Some(books) = &mut self.event_mbo_books {
                books.clear();
            }
        }
        result
    }

    /// Installs a new trusted complete-event baseline and discards private staging.
    ///
    /// # Errors
    /// Requires a strictly newer nonzero generation, an anchor at/after all
    /// observed decoded UDP headers (including packets with malformed messages),
    /// and the same live instrument IDs/depths. Books must cover the whole anchor
    /// packet ending between events; a known unfinished anchor cannot be reused.
    /// Invalid restart input preserves published books, gate and existing staging.
    /// The monotonic clock domain is retained. A new process uses a new owner.
    pub fn restart(
        &mut self,
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
    ) -> Result<(), CmeMdpMatchEventError> {
        self.restart_inner(generation, through_packet, initial, None)
    }

    /// Restarts an MBO-enabled publisher from matching MBP and MBO snapshots.
    ///
    /// The MBO baseline must use the registered SecurityID order and preserve
    /// the same instrument set as the MBP baseline.
    ///
    /// # Errors
    /// Returns the same boundary errors as [`Self::restart`] and rejects an MBO
    /// baseline with a different instrument set or ordering.
    pub fn restart_with_mbo_baseline(
        &mut self,
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
        initial_mbo: &[CmeMdpMboBook<128>],
    ) -> Result<(), CmeMdpMatchEventError> {
        self.restart_inner(generation, through_packet, initial, Some(initial_mbo))
    }

    fn restart_inner(
        &mut self,
        generation: u64,
        through_packet: u32,
        initial: &[CmeMdpMbpRecoverySession<CAPACITY>],
        initial_mbo: Option<&[CmeMdpMboBook<128>]>,
    ) -> Result<(), CmeMdpMatchEventError> {
        if self.published_mbo.is_some() != initial_mbo.is_some() {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "MBO baseline required for restart",
            ));
        }
        if generation <= self.generation
            || through_packet < self.highest_seen
            || (self.open.is_some() && through_packet == self.last_sequence)
        {
            return Err(CmeMdpMatchEventError::StaleRestart);
        }
        if initial.len() != self.published.len() {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "changed instrument set",
            ));
        }
        self.working.copy_from_slice(initial);
        validate_baseline(&mut self.working, through_packet)?;
        if self
            .working
            .iter()
            .zip(&self.published)
            .any(|(new, old)| new.security_id() != old.security_id() || new.depth() != old.depth())
        {
            return Err(CmeMdpMatchEventError::InvalidConfiguration(
                "changed instrument/depth",
            ));
        }
        if let Some(initial_mbo) = initial_mbo {
            validate_mbo_baseline(initial_mbo, &self.working)?;
        }
        if let Some(initial_mbo) = initial_mbo {
            self.working_mbo
                .as_deref_mut()
                .expect("MBO baseline mode was checked")
                .clone_from_slice(initial_mbo);
            self.published_mbo
                .as_deref_mut()
                .expect("MBO baseline mode was checked")
                .clone_from_slice(initial_mbo);
            self.pending_mbo
                .as_deref_mut()
                .expect("MBO baseline mode was checked")
                .clone_from_slice(initial_mbo);
        }
        self.published.copy_from_slice(&self.working);
        self.pending.copy_from_slice(&self.working);
        self.generation = generation;
        self.last_sequence = through_packet;
        self.published_sequence = through_packet;
        self.highest_seen = through_packet;
        self.open = None;
        self.failed = false;
        self.last_packet.clear();
        self.reports.clear();
        self.event_books.clear();
        if let Some(books) = &mut self.event_mbo_books {
            books.clear();
        }
        Ok(())
    }
}
