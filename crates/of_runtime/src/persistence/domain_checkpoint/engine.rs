//! Engine opt-in, isolated construction/replay and final publication.
//!
//! Key declarations and helpers are `DetachedAdapter`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `codec`, `contracts`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::validation::{preflight_replay, validate_candidate, validate_encoded_candidate};
use super::*;
use of_persist::{MarketDataCheckpointKind, MarketDataWalRecordKind};
use std::panic::{catch_unwind, AssertUnwindSafe};

impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    pub(crate) fn checkpoint_domain_mutated(&mut self) {
        if let Some(control) = &mut self.checkpoint_control {
            control.revision = control.revision.saturating_add(1);
        }
    }
    pub(crate) fn checkpoint_begin_event(&mut self) -> Option<bool> {
        self.checkpoint_control
            .as_mut()
            .map(|control| std::mem::replace(&mut control.data_valid, false))
    }
    pub(crate) fn checkpoint_finish_event(
        &mut self,
        prior: Option<bool>,
        quality: DataQualityFlags,
    ) {
        if let (Some(valid), Some(control)) = (prior, self.checkpoint_control.as_mut()) {
            if !control.poisoned && quality.bits() == 0 {
                control.data_valid = valid;
            }
        }
    }
}
impl<A: MarketDataAdapter, S: NativeCheckpointSignal> Engine<A, S> {
    /// Enables complete native checkpoints before the first event while stopped.
    ///
    /// `deployment_identity` is a nonzero host-attested SHA-256 identity of the
    /// exact source/partition/profile owners and symbol bindings. The host must
    /// derive it from validated pinned owners; the runtime compares it exactly
    /// but does not authenticate artifacts. Native pattern recording becomes
    /// deterministic and new tickbar owners retain bounded reconstruction input.
    /// No transport or consumer readiness is granted by enabling this option.
    ///
    /// # Errors
    /// Rejects repeated/late configuration, zero identity or nonempty domain state
    /// without changing the existing engine.
    pub fn configure_runtime_checkpoints(
        &mut self,
        deployment_identity: [u8; 32],
        limits: RuntimeCheckpointLimits,
    ) -> Result<(), RuntimeRestoreError> {
        if self.started
            || self.checkpoint_control.is_some()
            || self.domain.processed_events != 0
            || !self.domain.last_events.is_empty()
            || !self.domain.books.is_empty()
            || !self.domain.analytics.is_empty()
        {
            return Err(RuntimeRestoreError::NotConfigured);
        }
        if deployment_identity == [0; 32] {
            return Err(RuntimeRestoreError::Identity);
        }
        self.checkpoint_control = Some(Control {
            identity: deployment_identity,
            limits,
            revision: 0,
            context: Arc::new(()),
            accounted_heap: 0,
            data_valid: false,
            poisoned: false,
            candidate_panic: false,
        });
        Ok(())
    }

    /// Captures and independently verifies a complete versioned native domain.
    ///
    /// The caller supplies a trusted WAL anchor. For an engine-owned writer use
    /// [`Self::save_runtime_state_checkpoint`] to establish its actual durability
    /// barrier. Effective configuration and deployment identity are bound into
    /// the frame, including all native auxiliary owners and cached outputs.
    /// Frames contain no readiness authority, transport or persistence handles.
    /// A successful explicit `mark_market_data_ready` must first attest a complete
    /// native prefix. Failed/quality-blocked ingestion invalidates that prefix;
    /// failed native processing requires validated restoration before reuse.
    ///
    /// # Errors
    /// Rejects unavailable/lost native state, budgets, unsafe query state or
    /// reservation failure without modifying the engine or draining bars.
    pub fn capture_runtime_state(
        &self,
        wal_sequence: MarketDataWalSequence,
    ) -> Result<RuntimeStateCheckpoint, RuntimeRestoreError> {
        let control = self
            .checkpoint_control
            .as_ref()
            .ok_or(RuntimeRestoreError::NotConfigured)?;
        if !control.data_valid || control.poisoned {
            return Err(RuntimeRestoreError::InvalidState);
        }
        if wal_sequence.0 == u64::MAX {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        if control.revision == u64::MAX {
            return Err(RuntimeRestoreError::StalePlan);
        }
        catch_unwind(AssertUnwindSafe(|| {
            let config = fingerprint(self, control.limits)?;
            let mut out = Writer::new(control.limits);
            out.put(MAGIC)?;
            RUNTIME_CHECKPOINT_SCHEMA_VERSION.write(&mut out)?;
            1u16.write(&mut out)?;
            0u32.write(&mut out)?;
            out.put(&control.identity)?;
            out.put(&config)?;
            wal_sequence.0.write(&mut out)?;
            domain_wire::write(&self.domain, &mut out)?;
            self.external.trade_seq.write(&mut out)?;
            self.external.book_seq.write(&mut out)?;
            self.external.enabled.write(&mut out)?;
            let size = u32::try_from(out.bytes.len() - HEADER)
                .map_err(|_| RuntimeRestoreError::Capacity)?;
            out.bytes[12..16].copy_from_slice(&size.to_le_bytes());
            let digest = Sha256::digest(&out.bytes);
            out.put(&digest)?;
            let frame = RuntimeStateCheckpoint { bytes: out.bytes };
            // Reject captures that cannot be reconstructed under the same policy.
            let candidate = self.decode_checkpoint(&frame)?;
            validate_candidate(&candidate)?;
            Ok(frame)
        }))
        .map_err(|_| RuntimeRestoreError::CandidatePanic)?
    }

    /// Saves complete native state after flushing an engine-owned normalized WAL.
    ///
    /// The inner and persisted outer anchors use the same synchronized sequence.
    /// No audit or second barrier can advance it after capture. A host-owned WAL
    /// uses explicit trusted capture plus its own durability/store coordination.
    ///
    /// # Errors
    /// Rejects a missing/externally owned WAL, flush/state validation failure or
    /// checkpoint-store I/O failure. Filesystem effects are not rolled back.
    pub fn save_runtime_state_checkpoint(
        &mut self,
        store: &FileMarketDataCheckpointStore,
    ) -> Result<RuntimeCheckpointReport, RuntimeError> {
        let (anchor, flushed) = self.checkpoint_wal_barrier()?;
        let anchor = anchor.ok_or_else(|| {
            RuntimeError::Config(
                "complete runtime save requires an engine-owned normalized WAL".into(),
            )
        })?;
        self.save_runtime_state_checkpoint_at_barrier(store, anchor, flushed)
    }

    // The second caller owns and has joined the WAL worker during shutdown.
    // Keep this private so public callers cannot manufacture durability proof.
    pub(in super::super) fn save_runtime_state_checkpoint_at_barrier(
        &mut self,
        store: &FileMarketDataCheckpointStore,
        anchor: MarketDataWalSequence,
        flushed: bool,
    ) -> Result<RuntimeCheckpointReport, RuntimeError> {
        let frame = self
            .capture_runtime_state(anchor)
            .map_err(|e| RuntimeError::Config(e.to_string()))?;
        let mut checkpoint = MarketDataCheckpoint::new(
            MarketDataCheckpointKind::RuntimeState,
            "ORDERFLOW_RUNTIME",
            self.cfg.instance_id.clone(),
            anchor,
            frame.bytes,
        );
        checkpoint.payload_version = u32::from(RUNTIME_CHECKPOINT_SCHEMA_VERSION);
        checkpoint.event_sequence = self.domain.processed_events;
        let manifest = store
            .save_checkpoint(&checkpoint)
            .map_err(|e| RuntimeError::Io(e.to_string()))?;
        let report = RuntimeCheckpointReport::new(manifest, flushed);
        self.last_checkpoint = Some(report.clone());
        Ok(report)
    }

    /// Reconstructs and replays a complete candidate without touching live owners.
    ///
    /// `records` must be checksum-validated records from the trusted WAL owner.
    /// Their global sequences must cover exactly checkpoint+1 through `target`;
    /// no filtering, skipping, duplicate, gap or quality-blocked event is allowed.
    /// Empty zero-metadata segment seals consume WAL sequence but no native event.
    /// `last_events` keeps the checkpoint batch when no native event is replayed,
    /// otherwise it contains the final native record, as in single-record replay;
    /// original physical poll batch boundaries are not present in normalized WAL.
    /// Checkpoint integrity/configuration and native arithmetic are revalidated.
    /// Replay has no adapter callbacks, persistence writes or readiness authority.
    /// The resulting plan is bound to this engine's exact domain revision.
    ///
    /// # Errors
    /// Any returned failure leaves live domain, readiness, metrics, persistence and
    /// admission unchanged. Panics in native candidate processing are contained.
    pub fn prepare_runtime_restore(
        &self,
        checkpoint: &RuntimeStateCheckpoint,
        records: &[MarketDataWalRecord],
        target: MarketDataWalSequence,
    ) -> Result<RuntimeRestorePlan<S>, RuntimeRestoreError> {
        self.prepare_runtime_restore_checked(checkpoint, records, target, |_| Ok(()))
    }

    // Immutable scoped hosts validate native effective settings before replay,
    // because a saved owner's configuration can differ from global settings.
    pub(in super::super) fn prepare_runtime_restore_checked(
        &self,
        checkpoint: &RuntimeStateCheckpoint,
        records: &[MarketDataWalRecord],
        target: MarketDataWalSequence,
        check_domain: impl Fn(&DomainState<S>) -> Result<(), RuntimeRestoreError>,
    ) -> Result<RuntimeRestorePlan<S>, RuntimeRestoreError> {
        let control = self
            .checkpoint_control
            .as_ref()
            .ok_or(RuntimeRestoreError::NotConfigured)?;
        if control.revision == u64::MAX {
            return Err(RuntimeRestoreError::StalePlan);
        }
        if target.0 == u64::MAX {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        let difference = target
            .0
            .checked_sub(checkpoint.wal_sequence().0)
            .ok_or(RuntimeRestoreError::WalAnchor)?;
        if difference != records.len() as u64 {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        if records.len() > control.limits.replay {
            return Err(RuntimeRestoreError::Capacity);
        }
        let mut payload_bytes = 0usize;
        for (index, record) in records.iter().enumerate() {
            let expected = checkpoint
                .wal_sequence()
                .0
                .checked_add(index as u64 + 1)
                .ok_or(RuntimeRestoreError::WalAnchor)?;
            if record.sequence.0 != expected {
                return Err(RuntimeRestoreError::WalAnchor);
            }
            if record.kind == MarketDataWalRecordKind::SegmentSeal {
                if !record.payload.is_empty()
                    || record.provider_sequence != 0
                    || record.event_sequence != 0
                    || record.ts_exchange_ns != 0
                    || record.ts_recv_ns != 0
                {
                    return Err(RuntimeRestoreError::Replay);
                }
            } else if !matches!(
                record.kind,
                MarketDataWalRecordKind::BookUpdate | MarketDataWalRecordKind::TradePrint
            ) {
                return Err(RuntimeRestoreError::Replay);
            }
            payload_bytes = payload_bytes
                .checked_add(record.payload.len())
                .ok_or(RuntimeRestoreError::Capacity)?;
            if payload_bytes > control.limits.bytes {
                return Err(RuntimeRestoreError::Capacity);
            }
        }
        catch_unwind(AssertUnwindSafe(|| {
            let mut candidate = self.decode_checkpoint(checkpoint)?;
            check_domain(&candidate.domain)?;
            preflight_replay(&candidate, records, control.limits)?;
            let checkpoint_events = candidate.domain.processed_events;
            let mut applied = 0usize;
            for record in records {
                if record.kind == MarketDataWalRecordKind::SegmentSeal {
                    continue;
                }

                let decoded = of_persist::decode_normalized_market_data_record_bounded(record, 256)
                    .map_err(|_| RuntimeRestoreError::Replay)?;
                let (event, quality) = match decoded {
                    NormalizedMarketDataRecordInput::Book {
                        event,
                        quality_flags_bits,
                    } => (RawEvent::Book(event), quality_flags_bits),
                    NormalizedMarketDataRecordInput::Trade {
                        event,
                        quality_flags_bits,
                    } => (RawEvent::Trade(event), quality_flags_bits),
                    _ => return Err(RuntimeRestoreError::Replay),
                };
                if quality != 0 {
                    return Err(RuntimeRestoreError::Replay);
                }
                let (symbol, sequence, is_trade) = match &event {
                    RawEvent::Book(b) => (&b.symbol, b.sequence, false),
                    RawEvent::Trade(t) => (&t.symbol, t.sequence, true),
                };
                if candidate
                    .external_sequence_flags(symbol, sequence, is_trade)
                    .bits()
                    != 0
                {
                    return Err(RuntimeRestoreError::Replay);
                }
                candidate.domain.last_events.clear();
                candidate.domain.last_events.push(event.clone());
                if candidate
                    .process_event(event, DataQualityFlags::NONE, false)
                    .is_err()
                {
                    if candidate
                        .checkpoint_control
                        .as_ref()
                        .is_some_and(|c| c.candidate_panic)
                    {
                        return Err(RuntimeRestoreError::CandidatePanic);
                    }
                    return Err(RuntimeRestoreError::Replay);
                }
                applied += 1;
            }
            validate_candidate(&candidate)?;
            check_domain(&candidate.domain)?;
            // Final capture enforces aggregate native retention/storage budgets
            // after replay without changing live state or draining tickbar output.
            let accounted_heap = validate_encoded_candidate(&candidate, control.limits)?;
            Ok(RuntimeRestorePlan {
                domain: candidate.domain,
                trade_seq: candidate.external.trade_seq,
                book_seq: candidate.external.book_seq,
                external_enabled: candidate.external.enabled,
                context: Arc::clone(&control.context),
                revision: control.revision,
                fingerprint: fingerprint(self, control.limits)?,
                wal_sequence: target,
                replayed_events: applied,
                validated_wal_records: records.len(),
                checkpoint_events,
                accounted_heap,
            })
        }))
        .map_err(|_| RuntimeRestoreError::CandidatePanic)?
    }

    /// Reads a bounded immutable WAL segment chain and prepares its verified tail.
    ///
    /// The first anchor must come from a trusted validated manifest for the same
    /// deployment identity; subsequent anchors are derived from verified bytes.
    /// Paths are read in the supplied order, never created/opened for append.
    /// All frames, including those preceding the checkpoint, undergo checksum and
    /// sequence validation. The requested target must equal the verified tail.
    /// Scan bytes, file count, selected records and copied bytes are bounded.
    ///
    /// # Errors
    /// Rejects invalid/missing/corrupt/discontinuous/growing snapshots, exceeded
    /// budgets or incomplete targets without modifying any live runtime owner.
    pub fn prepare_runtime_restore_from_wal_segments(
        &self,
        checkpoint: &RuntimeStateCheckpoint,
        paths: &[PathBuf],
        initial_anchor: of_persist::MarketDataWalReadAnchor,
        target: MarketDataWalSequence,
    ) -> Result<RuntimeRestorePlan<S>, RuntimeRestoreError> {
        let control = self
            .checkpoint_control
            .as_ref()
            .ok_or(RuntimeRestoreError::NotConfigured)?;
        if paths.is_empty() || paths.len() > control.limits.wal_files {
            return Err(RuntimeRestoreError::Capacity);
        }
        let count = target
            .0
            .checked_sub(checkpoint.wal_sequence().0)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or(RuntimeRestoreError::WalAnchor)?;
        if count > control.limits.replay || target.0 == u64::MAX {
            return Err(RuntimeRestoreError::Capacity);
        }
        let from = checkpoint
            .wal_sequence()
            .0
            .checked_add(1)
            .ok_or(RuntimeRestoreError::WalAnchor)?;
        if initial_anchor.next_sequence().0 > from {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        let filter = of_persist::MarketDataWalReplayFilter::new()
            .with_sequence_range(Some(MarketDataWalSequence(from)), Some(target));
        let mut records = Vec::new();
        records
            .try_reserve_exact(count)
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        let mut anchor = initial_anchor;
        let mut scanned = 0usize;
        let mut copied = 0usize;
        for path in paths {
            let scan_left = control
                .limits
                .bytes
                .checked_sub(scanned)
                .filter(|n| *n > 0)
                .ok_or(RuntimeRestoreError::Capacity)?;
            let limits = of_persist::MarketDataWalReadLimits::new(
                scan_left,
                count - records.len(),
                (control.limits.bytes - copied).min(scan_left),
            )
            .map_err(|_| RuntimeRestoreError::Capacity)?;
            let read = of_persist::read_market_data_wal_bounded(path, anchor, filter, limits)
                .map_err(|_| RuntimeRestoreError::WalRead)?;
            scanned = scanned
                .checked_add(read.scanned_bytes())
                .ok_or(RuntimeRestoreError::Capacity)?;
            anchor = read.next_anchor();
            let mut selected = read.into_records();
            for record in &selected {
                copied = copied
                    .checked_add(record.payload.len())
                    .ok_or(RuntimeRestoreError::Capacity)?;
            }
            records.append(&mut selected);
        }
        if anchor.next_sequence().0 != target.0 + 1 {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        self.prepare_runtime_restore(checkpoint, &records, target)
    }

    /// Prepares a stored runtime payload after checking outer category and anchors.
    /// The store reader must first validate its file checksum; the native frame
    /// also independently verifies SHA-256 before allocation/reconstruction.
    ///
    /// # Errors
    /// Returns the same isolated validation errors as [`Self::prepare_runtime_restore`],
    /// or an anchor/identity error when persisted outer metadata disagrees.
    pub fn prepare_stored_runtime_restore(
        &self,
        checkpoint: &MarketDataCheckpoint,
        records: &[MarketDataWalRecord],
        target: MarketDataWalSequence,
    ) -> Result<RuntimeRestorePlan<S>, RuntimeRestoreError> {
        let frame = self.checked_stored_frame(checkpoint)?;
        let plan = self.prepare_runtime_restore(&frame, records, target)?;
        if plan.checkpoint_events != checkpoint.event_sequence {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        Ok(plan)
    }

    /// Prepares an integrity-checked stored checkpoint and bounded WAL segment tail.
    ///
    /// This combines outer metadata validation with the read-only segment-chain
    /// validation of [`Self::prepare_runtime_restore_from_wal_segments`]. The host
    /// supplies an immutable snapshot and trusted initial manifest anchor for the
    /// exact configured deployment. No live owner is replaced during preparation.
    ///
    /// # Errors
    /// Rejects incompatible outer metadata, frame integrity/configuration, invalid
    /// WAL snapshots, incomplete tails, native state or storage/work budgets.
    pub fn prepare_stored_runtime_restore_from_wal_segments(
        &self,
        checkpoint: &MarketDataCheckpoint,
        paths: &[PathBuf],
        initial_anchor: of_persist::MarketDataWalReadAnchor,
        target: MarketDataWalSequence,
    ) -> Result<RuntimeRestorePlan<S>, RuntimeRestoreError> {
        let frame = self.checked_stored_frame(checkpoint)?;
        let plan =
            self.prepare_runtime_restore_from_wal_segments(&frame, paths, initial_anchor, target)?;
        if plan.checkpoint_events != checkpoint.event_sequence {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        Ok(plan)
    }

    fn checked_stored_frame(
        &self,
        checkpoint: &MarketDataCheckpoint,
    ) -> Result<RuntimeStateCheckpoint, RuntimeRestoreError> {
        let control = self
            .checkpoint_control
            .as_ref()
            .ok_or(RuntimeRestoreError::NotConfigured)?;
        if checkpoint.kind != MarketDataCheckpointKind::RuntimeState
            || checkpoint.payload_version != u32::from(RUNTIME_CHECKPOINT_SCHEMA_VERSION)
        {
            return Err(RuntimeRestoreError::UnsupportedVersion);
        }
        if checkpoint.venue != "ORDERFLOW_RUNTIME" || checkpoint.symbol != self.cfg.instance_id {
            return Err(RuntimeRestoreError::Identity);
        }
        let frame = RuntimeStateCheckpoint::from_bytes(&checkpoint.payload, control.limits)?;
        if frame.wal_sequence() != checkpoint.wal_sequence {
            return Err(RuntimeRestoreError::WalAnchor);
        }
        Ok(frame)
    }

    /// Publishes an isolated candidate only while active transport is in recovery.
    ///
    /// All fallible checks occur before replacement. Publication retains live
    /// adapters, persistence, clocks and telemetry; it revokes consumer scopes and
    /// clears every cached admission stamp. Local market-data readiness reflects
    /// validated reconstruction/replay, while hosts must publish fresh scoped
    /// profile/metadata/recovery evidence before signals or orders are admitted.
    ///
    /// # Errors
    /// Rejects stale/wrong-engine plans, changed configuration, unhealthy transport,
    /// reconnecting/stopped/non-recovering state or callback panic without changing
    /// the live domain or existing admission. No I/O is performed after publication.
    pub fn commit_runtime_restore(
        &mut self,
        plan: RuntimeRestorePlan<S>,
    ) -> Result<RuntimeRestoreReport, RuntimeRestoreError> {
        let control = self
            .checkpoint_control
            .as_ref()
            .ok_or(RuntimeRestoreError::NotConfigured)?;
        if control.revision == u64::MAX
            || !Arc::ptr_eq(&control.context, &plan.context)
            || control.revision != plan.revision
        {
            return Err(RuntimeRestoreError::StalePlan);
        }
        if fingerprint(self, control.limits)? != plan.fingerprint {
            return Err(RuntimeRestoreError::Configuration);
        }
        if !self.started
            || self.readiness != RuntimeReadiness::Recovering
            || self.external.reconnecting
        {
            return Err(RuntimeRestoreError::NotRecovering);
        }
        let observed = catch_unwind(AssertUnwindSafe(|| {
            (self.adapter.health(), self.clock.now_ns())
        }))
        .map_err(|_| RuntimeRestoreError::CandidatePanic)?;
        if !observed.0.connected || observed.0.degraded {
            return Err(RuntimeRestoreError::NotRecovering);
        }
        self.revoke_consumer_scopes();
        self.signal_stamps.clear();
        let old = std::mem::replace(&mut self.domain, plan.domain);
        self.external.trade_seq = plan.trade_seq;
        self.external.book_seq = plan.book_seq;
        self.external.enabled = plan.external_enabled;
        self.external.last_ingest_ns = Some(observed.1);
        self.last_quality_flags_bits = 0;
        self.source_telemetry.complete_recovery(observed.1);
        self.readiness = RuntimeReadiness::MarketDataReady;
        self.checkpoint_domain_mutated();
        if let Some(control) = &mut self.checkpoint_control {
            control.data_valid = true;
            control.poisoned = false;
            control.candidate_panic = false;
        }
        drop(old); // Only sealed native models are supported; no user-defined destructor runs.
        Ok(RuntimeRestoreReport {
            wal_sequence: plan.wal_sequence,
            replayed_events: plan.replayed_events,
            validated_wal_records: plan.validated_wal_records,
        })
    }

    fn decode_checkpoint(
        &self,
        checkpoint: &RuntimeStateCheckpoint,
    ) -> Result<Engine<DetachedAdapter, S>, RuntimeRestoreError> {
        let control = self
            .checkpoint_control
            .as_ref()
            .ok_or(RuntimeRestoreError::NotConfigured)?;
        if checkpoint.bytes.len() > control.limits.bytes {
            return Err(RuntimeRestoreError::Capacity);
        }
        if checkpoint.deployment_identity() != control.identity {
            return Err(RuntimeRestoreError::Identity);
        }
        if checkpoint.bytes[48..80] != fingerprint(self, control.limits)? {
            return Err(RuntimeRestoreError::Configuration);
        }
        let mut input = Reader::new(
            &checkpoint.bytes[HEADER..checkpoint.bytes.len() - DIGEST],
            control.limits,
            self.domain.signal_module.native_descriptor().id,
        )?;
        let domain = domain_wire::read(&self.domain.signal_module, &mut input)?;
        let trade_seq = Field::read(&mut input)?;
        let book_seq = Field::read(&mut input)?;
        let external_enabled = bool::read(&mut input)?;
        if input.at != input.bytes.len() {
            return Err(RuntimeRestoreError::InvalidState);
        }
        let saved = domain
            .signal_module
            .try_native_checkpoint()
            .map_err(|_| RuntimeRestoreError::InvalidState)?;
        let signal = self
            .domain
            .signal_module
            .independent_from_checkpoint(&saved)
            .map_err(native_restore_error)?;
        let config_bytes = configuration_digest(self, control.limits)?.1;
        input.claim(
            0,
            config_bytes
                .checked_mul(8)
                .and_then(|n| n.checked_add(1024))
                .ok_or(RuntimeRestoreError::Capacity)?,
        )?;
        let accounted_heap = input.budget.used_heap_bytes();
        let mut candidate = Engine::new(self.cfg.clone(), DetachedAdapter, signal);
        candidate.domain = domain;
        candidate.started = true;
        candidate.external.enabled = external_enabled;
        candidate.external.policy = self.external.policy.clone();
        candidate.external.trade_seq = trade_seq;
        candidate.external.book_seq = book_seq;
        candidate.ingress_policy = self.ingress_policy;
        candidate.max_events_per_poll = self.max_events_per_poll;
        candidate.circuit_breaker = self.circuit_breaker.clone();
        candidate.clock = Arc::new(ManualRuntimeClock::new(0));
        if fingerprint(&candidate, control.limits)? != checkpoint.bytes[48..80] {
            return Err(RuntimeRestoreError::Configuration);
        }
        candidate.checkpoint_control = Some(Control {
            identity: control.identity,
            limits: control.limits,
            revision: 0,
            context: Arc::new(()),
            accounted_heap,
            data_valid: true,
            poisoned: false,
            candidate_panic: false,
        });
        Ok(candidate)
    }
}

pub(super) struct DetachedAdapter;
impl MarketDataAdapter for DetachedAdapter {
    fn connect(&mut self) -> of_adapters::AdapterResult<()> {
        Err(of_adapters::AdapterError::NotConfigured(
            "isolated checkpoint candidate",
        ))
    }
    fn subscribe(&mut self, _: SubscribeReq) -> of_adapters::AdapterResult<()> {
        self.connect()
    }
    fn unsubscribe(&mut self, _: SymbolId) -> of_adapters::AdapterResult<()> {
        self.connect()
    }
    fn poll(&mut self, _: &mut Vec<RawEvent>) -> of_adapters::AdapterResult<usize> {
        Err(of_adapters::AdapterError::NotConfigured(
            "isolated checkpoint candidate",
        ))
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: true,
            degraded: false,
            last_error: None,
            protocol_info: None,
        }
    }
}

#[cfg(test)]
#[path = "testing/domain.rs"]
mod tests;
