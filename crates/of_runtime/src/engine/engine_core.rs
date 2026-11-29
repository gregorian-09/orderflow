//! Implements the runtime engine's event-processing and lifecycle behavior.
//!
//! [`Engine`] owns the composed adapter and signal module, processes bounded event batches, updates
//! analytics, and exposes runtime operations and inventories. Recovery, configuration, safety, and
//! diagnostics are delegated to adjacent runtime modules so the main orchestration path remains
//! explicit.
//!
//! Key declarations and helpers are `domain`, `isolation`, `domain_checkpoint`, `shutdown`,
//! `config_reload`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/engine` beside `clock`, `engine`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;
use of_core::{BookAction, Side};
use std::sync::Arc;

#[path = "../state/domain.rs"]
mod domain;
#[path = "../isolation/mod.rs"]
mod isolation;
pub use isolation::*;
#[path = "../persistence/domain_checkpoint/mod.rs"]
mod domain_checkpoint;
#[path = "../lifecycle/shutdown/mod.rs"]
mod shutdown;
pub use domain_checkpoint::{
    RuntimeCheckpointLimits, RuntimeRestoreError, RuntimeRestorePlan, RuntimeRestoreReport,
    RuntimeStateCheckpoint, RUNTIME_CHECKPOINT_SCHEMA_VERSION,
};
pub use shutdown::*;

#[path = "../config/config_reload.rs"]
mod config_reload;
#[path = "../safety/consumer_gate.rs"]
mod consumer_gate;
pub use consumer_gate::ReadinessSignalSnapshot;
#[path = "engine_poll.rs"]
mod poll;
#[path = "../observability/source_metrics/engine.rs"]
mod source_diagnostics;
#[path = "subscriptions.rs"]
mod subscriptions;
pub use config_reload::*;
pub use subscriptions::*;

/// Runtime engine over a market-data adapter and signal module.
pub struct Engine<A: MarketDataAdapter, S: SignalModule> {
    cfg: EngineConfig,
    reload_context: Arc<()>,
    reload_revision: u64,
    subscription_context: Arc<()>,
    adapter: A,
    domain: domain::DomainState<S>,
    checkpoint_control: Option<domain_checkpoint::Control>,
    started: bool,
    consumer_gates: Option<consumer_gate::ConsumerGates>,
    consumer_gate_configuration_locked: bool,
    signal_stamps: HashMap<SymbolId, of_readiness::ReadinessStamp>,
    runtime_metrics: RuntimeMetrics,
    source_telemetry: SourceTelemetry,
    fault_injection: RuntimeFaultController,
    readiness: RuntimeReadiness,
    clock: Arc<dyn RuntimeClock>,
    persistence: Option<RollingStore>,
    market_data_persistence: Option<RuntimeMarketDataPersistence>,
    audit: Option<AuditLog>,
    health_seq: u64,
    last_health_fingerprint: String,
    last_quality_flags_bits: u32,
    poll_events: poll::PollEventBuffer,
    external: ExternalFeedState,
    max_events_per_poll: Option<usize>,
    ingress_policy: IngressPolicy,
    backpressure_dropped_events: u64,
    circuit_breaker: CircuitBreakerState,
    last_checkpoint: Option<RuntimeCheckpointReport>,
}

/// Default engine type used by C ABI and high-level bindings.
pub type DefaultEngine = Engine<Box<dyn MarketDataAdapter>, of_signals::DeltaMomentumSignal>;

/// Returns all known adapter descriptors as compact JSON.
pub fn adapter_inventory_json() -> String {
    format_adapter_inventory_json(None)
}

/// Returns built-in signal descriptors as compact JSON.
pub fn signal_descriptor_inventory_json() -> String {
    let signals = of_signals::built_in_signal_descriptors_json();
    format!("{{\"schema_version\":1,\"signals\":{signals}}}")
}

impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    /// Creates an engine with explicit adapter and signal module.
    pub fn new(cfg: EngineConfig, adapter: A, signal_module: S) -> Self {
        Self {
            cfg,
            reload_context: Arc::new(()),
            reload_revision: 0,
            subscription_context: Arc::new(()),
            adapter,
            domain: domain::DomainState::new(signal_module),
            checkpoint_control: None,
            started: false,
            consumer_gates: None,
            consumer_gate_configuration_locked: false,
            signal_stamps: HashMap::new(),
            runtime_metrics: RuntimeMetrics::default(),
            source_telemetry: SourceTelemetry::default(),
            fault_injection: RuntimeFaultController::new(RuntimeFaultPlan::default()),
            readiness: RuntimeReadiness::Stopped,
            clock: Arc::new(SystemRuntimeClock::default()),
            persistence: None,
            market_data_persistence: None,
            audit: None,
            health_seq: 0,
            last_health_fingerprint: String::new(),
            last_quality_flags_bits: 0,
            poll_events: poll::PollEventBuffer::default(),
            external: ExternalFeedState::default(),
            max_events_per_poll: max_events_per_poll_from_env(),
            ingress_policy: IngressPolicy::LegacyDrop,
            backpressure_dropped_events: 0,
            circuit_breaker: CircuitBreakerState::from_env(),
            last_checkpoint: None,
        }
    }

    /// Override analytics thresholds and buffer sizes.
    pub fn set_analytics_config(&mut self, config: AnalyticsConfig) {
        self.checkpoint_domain_mutated();
        self.domain.analytics_config = sanitize_analytics_config(config);
    }

    /// Replaces the runtime clock used for stale-feed and supervision timing.
    ///
    /// The default engine uses [`SystemRuntimeClock`]. Injecting a clock is
    /// additive and does not change the `Engine<A, S>` type shape, allowing
    /// deterministic replay and tests without adding a third generic parameter.
    /// Replacing the clock cancels an active telemetry recovery span to avoid
    /// comparing timestamps from different clock origins.
    pub fn with_clock<C: RuntimeClock + 'static>(mut self, clock: C) -> Self {
        self.source_telemetry.cancel_recovery();
        self.clock = Arc::new(clock);
        self
    }

    /// Installs an opt-in deterministic fault plan for poll-boundary testing.
    ///
    /// The default plan is empty. Fault injection is intended for replay,
    /// recovery drills, and integration tests; it does not alter adapter
    /// implementations or the default live path.
    pub fn with_fault_plan(mut self, plan: RuntimeFaultPlan) -> Self {
        self.fault_injection.replace_plan(plan);
        self
    }

    /// Replaces the deterministic fault plan and resets its report.
    pub fn set_fault_plan(&mut self, plan: RuntimeFaultPlan) {
        self.fault_injection.replace_plan(plan);
    }

    /// Returns the currently configured deterministic fault plan.
    pub fn fault_plan(&self) -> &RuntimeFaultPlan {
        self.fault_injection.plan()
    }

    /// Returns cumulative fault-injection counters for the current plan.
    pub fn fault_injection_report(&self) -> RuntimeFaultReport {
        self.fault_injection.report()
    }

    /// Injects optional persistence backend.
    ///
    /// Replacing backend ownership invalidates previously prepared reload plans.
    pub fn with_persistence(mut self, persistence: Option<RollingStore>) -> Self {
        self.reload_context = Arc::new(());
        self.persistence = persistence;
        self
    }

    /// Attaches an additive bounded normalized market-data WAL producer.
    ///
    /// The caller retains the writer handle and owns explicit flush/shutdown.
    /// Existing JSONL persistence and engine defaults are unchanged. Accepted
    /// canonical events are encoded on the writer thread rather than this
    /// runtime thread.
    pub fn with_market_data_wal_producer(
        mut self,
        producer: MarketDataWalProducer,
        failure_action: MarketDataPersistenceFailureAction,
    ) -> Self {
        self.set_market_data_wal_producer(Some(producer), failure_action);
        self
    }

    /// Replaces or clears the bounded normalized market-data WAL producer.
    pub fn set_market_data_wal_producer(
        &mut self,
        producer: Option<MarketDataWalProducer>,
        failure_action: MarketDataPersistenceFailureAction,
    ) {
        self.market_data_persistence = producer.map(|producer| RuntimeMarketDataPersistence {
            producer,
            owned_writer: None,
            failure_action,
            rejected_records: 0,
            last_error: None,
            memory_only: false,
        });
        self.update_health_state(DataQualityFlags::from_bits_truncate(
            self.last_quality_flags_bits,
        ));
    }

    /// Starts and owns a bounded normalized market-data WAL writer.
    ///
    /// This is a blocking control-plane operation because it validates and
    /// opens the WAL before returning. The engine shuts the writer down during
    /// drop, while [`Self::shutdown_market_data_persistence`] provides an
    /// explicit durability barrier and final metrics.
    ///
    /// # Errors
    /// Returns an error when persistence is already configured or the WAL
    /// cannot be opened.
    pub fn configure_market_data_wal(
        &mut self,
        wal_config: SegmentedMarketDataWalConfig,
        writer_config: BoundedMarketDataWriterConfig,
        failure_action: MarketDataPersistenceFailureAction,
    ) -> Result<(), RuntimeError> {
        if self.market_data_persistence.is_some() {
            return Err(RuntimeError::Config(
                "market-data persistence is already configured".to_owned(),
            ));
        }
        let writer = BoundedMarketDataWalWriter::start(wal_config, writer_config)
            .map_err(|error| RuntimeError::Io(error.to_string()))?;
        self.market_data_persistence = Some(RuntimeMarketDataPersistence {
            producer: writer.producer(),
            owned_writer: Some(writer),
            failure_action,
            rejected_records: 0,
            last_error: None,
            memory_only: false,
        });
        self.update_health_state(DataQualityFlags::from_bits_truncate(
            self.last_quality_flags_bits,
        ));
        Ok(())
    }

    /// Flushes an engine-owned market-data WAL through a durability barrier.
    ///
    /// # Errors
    /// Returns an error when persistence is disabled, the producer is
    /// externally owned, or the writer fails its barrier.
    pub fn flush_market_data_persistence(&self) -> Result<(), RuntimeError> {
        let persistence = self.market_data_persistence.as_ref().ok_or_else(|| {
            RuntimeError::Config("market-data persistence is not configured".to_owned())
        })?;
        let writer = persistence.owned_writer.as_ref().ok_or_else(|| {
            RuntimeError::Config(
                "market-data WAL producer is externally owned; flush it through its writer"
                    .to_owned(),
            )
        })?;
        writer
            .flush()
            .map_err(|error| RuntimeError::Io(error.to_string()))
    }

    /// Stops an engine-owned writer and disables production persistence.
    ///
    /// For an externally owned producer this only detaches the producer; its
    /// caller remains responsible for shutdown.
    ///
    /// # Errors
    /// Returns an error when the owned writer cannot drain, sync, or join.
    pub fn shutdown_market_data_persistence(
        &mut self,
    ) -> Result<Option<BoundedMarketDataWriterMetrics>, RuntimeError> {
        let Some(mut persistence) = self.market_data_persistence.take() else {
            return Ok(None);
        };
        let metrics = match persistence.owned_writer.take() {
            Some(writer) => writer
                .shutdown()
                .map_err(|error| RuntimeError::Io(error.to_string()))?,
            None => persistence.producer.metrics(),
        };
        self.update_health_state(DataQualityFlags::from_bits_truncate(
            self.last_quality_flags_bits,
        ));
        Ok(Some(metrics))
    }

    /// Saves a caller-provided checkpoint after establishing a runtime WAL barrier.
    ///
    /// When the engine owns a normalized market-data WAL, this method blocks
    /// until all records admitted before the call are written and synchronized.
    /// The checkpoint's WAL sequence is then replaced with the actual last
    /// synchronized sequence before [`FileMarketDataCheckpointStore`] saves it
    /// atomically. This prevents a caller-supplied sequence from claiming a
    /// durability boundary that the runtime has not established.
    ///
    /// When no normalized WAL is configured, the checkpoint is saved using its
    /// caller-provided WAL sequence and the returned report marks
    /// `persistence_flushed` as false. A host-owned WAL producer is rejected
    /// because the runtime cannot establish its flush barrier without owning
    /// the writer handle; the host should flush that writer and use
    /// [`FileMarketDataCheckpointStore::save_checkpoint`] directly.
    ///
    /// The opaque payload is intentionally supplied by the caller. The runtime
    /// does not invent a serialization format for books, analytics, or custom
    /// signal state, so providers and hosts can version those payloads without
    /// changing the runtime API.
    ///
    /// # Errors
    /// Returns an error when the owned WAL flush fails, a host-owned WAL is
    /// configured, or the checkpoint store cannot save the checkpoint.
    pub fn save_market_data_checkpoint(
        &mut self,
        store: &FileMarketDataCheckpointStore,
        checkpoint: &MarketDataCheckpoint,
    ) -> Result<RuntimeCheckpointReport, RuntimeError> {
        let (wal_sequence, persistence_flushed) = self.checkpoint_wal_barrier()?;
        let mut durable_checkpoint = checkpoint.clone();
        if let Some(sequence) = wal_sequence {
            durable_checkpoint.wal_sequence = sequence;
        }
        let manifest = store
            .save_checkpoint(&durable_checkpoint)
            .map_err(|error| RuntimeError::Io(error.to_string()))?;
        let report = RuntimeCheckpointReport::new(manifest, persistence_flushed);
        self.last_checkpoint = Some(report.clone());
        self.audit_event(
            "market_data_checkpoint_saved",
            &format!(
                "{{\"checkpoint_id\":{},\"wal_sequence\":{},\"persistence_flushed\":{}}}",
                report.manifest.id.0, report.wal_sequence.0, report.persistence_flushed
            ),
        )?;
        Ok(report)
    }

    /// Returns the most recent checkpoint saved through the runtime barrier.
    pub fn last_checkpoint(&self) -> Option<&RuntimeCheckpointReport> {
        self.last_checkpoint.as_ref()
    }

    fn checkpoint_wal_barrier(
        &self,
    ) -> Result<(Option<MarketDataWalSequence>, bool), RuntimeError> {
        let Some(persistence) = self.market_data_persistence.as_ref() else {
            return Ok((None, false));
        };
        let Some(writer) = persistence.owned_writer.as_ref() else {
            return Err(RuntimeError::Config(
                "runtime checkpoint requires an engine-owned market-data WAL; flush a host-owned writer and save through of_persist".to_owned(),
            ));
        };
        writer
            .flush()
            .map_err(|error| RuntimeError::Io(error.to_string()))?;
        Ok((
            Some(
                writer
                    .metrics()
                    .last_synced_sequence
                    .unwrap_or(MarketDataWalSequence(0)),
            ),
            true,
        ))
    }

    /// Returns bounded normalized market-data writer metrics when configured.
    pub fn market_data_writer_metrics(&self) -> Option<BoundedMarketDataWriterMetrics> {
        self.market_data_persistence
            .as_ref()
            .map(|persistence| persistence.producer.metrics())
    }

    /// Returns production normalized market-data persistence health.
    pub fn market_data_persistence_health(&self) -> MarketDataPersistenceHealth {
        self.market_data_persistence
            .as_ref()
            .map(RuntimeMarketDataPersistence::health)
            .unwrap_or_default()
    }

    /// Returns configured production persistence policy.
    pub fn market_data_persistence_policy(&self) -> MarketDataPersistencePolicy {
        self.market_data_persistence
            .as_ref()
            .map(RuntimeMarketDataPersistence::policy)
            .unwrap_or_default()
    }

    /// Returns whether persistence safety policy currently blocks trading.
    pub fn market_data_persistence_blocks_trading(&self) -> bool {
        self.market_data_persistence
            .as_ref()
            .is_some_and(RuntimeMarketDataPersistence::blocks_trading)
    }

    /// Returns production persistence health as stable compact JSON.
    pub fn market_data_persistence_health_json(&self) -> String {
        format_runtime_market_data_persistence_json(self.market_data_persistence.as_ref())
    }

    fn with_audit(mut self, audit: Option<AuditLog>) -> Self {
        self.reload_context = Arc::new(());
        self.audit = audit;
        self
    }

    /// Sets an optional per-poll event drain limit.
    ///
    /// `None` preserves the default unbounded drain behavior. `Some(0)` is
    /// treated as disabled. When a poll exceeds the configured limit, the
    /// runtime processes up to the limit, drops the remainder from that drain,
    /// sets the `ADAPTER_DEGRADED` quality flag, and returns a backpressure error.
    pub fn with_max_events_per_poll(mut self, max: Option<usize>) -> Self {
        self.max_events_per_poll = max.filter(|value| *value > 0);
        self
    }

    /// Selects the action used when a poll exceeds `max_events_per_poll`.
    ///
    /// The default [`IngressPolicy::LegacyDrop`] preserves historical behavior.
    /// [`IngressPolicy::FailClosed`] processes no event from an over-limit batch,
    /// enters [`RuntimeReadiness::FailedClosed`], and rejects future polling and
    /// external ingestion until a fresh [`Self::start`] call.
    pub fn with_ingress_policy(mut self, policy: IngressPolicy) -> Self {
        self.ingress_policy = policy;
        self
    }

    /// Returns the configured overload policy for adapter ingress.
    pub fn ingress_policy(&self) -> IngressPolicy {
        self.ingress_policy
    }

    /// Sets adapter circuit-breaker policy for repeated poll failures.
    ///
    /// A `failure_threshold` of `0` disables the breaker and preserves legacy
    /// adapter polling behavior. When enabled, consecutive adapter poll errors
    /// open the circuit for `cooldown_ms` and surface a `circuit_open` adapter
    /// error on polls attempted during that window.
    pub fn with_circuit_breaker(mut self, failure_threshold: u32, cooldown_ms: u64) -> Self {
        self.circuit_breaker = CircuitBreakerState::configured(failure_threshold, cooldown_ms);
        self
    }

    /// Connects adapter and marks runtime as started.
    pub fn start(&mut self) -> Result<(), RuntimeError> {
        self.checkpoint_domain_mutated();
        self.consumer_gate_configuration_locked = true;
        self.revoke_consumer_scopes();
        self.invalidate_subscription_plans();
        self.adapter
            .connect()
            .map_err(|e| RuntimeError::Adapter(e.to_string()))?;
        self.source_telemetry.cancel_recovery();
        self.started = true;
        self.readiness = RuntimeReadiness::Synchronizing;
        self.update_health_state(DataQualityFlags::NONE);
        self.audit_event(
            "engine_started",
            &format!(
                "{{\"instance_id\":\"{}\",\"config_hash\":\"{}\"}}",
                self.cfg.instance_id,
                config_hash(&self.cfg)
            ),
        )?;
        Ok(())
    }

    /// Drains ready adapter events, then stops runtime state and emits a health transition.
    ///
    /// Events already available from the adapter are routed through the normal ingestion
    /// path before new ingestion is disabled. The operation remains best effort because the
    /// existing public signature does not return an error.
    pub fn stop(&mut self) {
        self.checkpoint_domain_mutated();
        self.revoke_consumer_scopes();
        self.invalidate_subscription_plans();
        let _ = self.audit_event("engine_stopping", "{\"draining\":true}");
        // Drain while started so the normal ingestion path can process the
        // final adapter events before the runtime rejects new input.
        let mut drain_buf = Vec::new();
        let polled_at = self.clock.now_ns();
        let drained = self.adapter.poll(&mut drain_buf);
        let ready_at = self.clock.now_ns();
        self.source_telemetry
            .observe(RuntimeLatencyStage::AdapterPoll, polled_at, ready_at);
        if drained.is_err() {
            self.source_telemetry.poll_error();
        }
        self.source_telemetry.queue_begin(drain_buf.len());
        for event in drain_buf {
            self.source_telemetry.dequeue();
            self.source_telemetry.observe(
                RuntimeLatencyStage::IngressQueue,
                ready_at,
                self.clock.now_ns(),
            );
            let result = match event {
                RawEvent::Trade(t) => self.ingest_trade(t, DataQualityFlags::NONE),
                RawEvent::Book(b) => self.ingest_book(b, DataQualityFlags::NONE),
            };
            if matches!(result, Err(RuntimeError::NotStarted)) {
                self.source_telemetry.discard(1);
            }
        }
        self.source_telemetry.queue_clear();
        self.source_telemetry.cancel_recovery();
        self.started = false;
        self.readiness = RuntimeReadiness::Stopped;
        self.update_health_state(DataQualityFlags::NONE);
        let details = format!("{{\"processed_events\":{}}}", self.domain.processed_events);
        let _ = self.audit_event("engine_stopped", &details);
    }

    /// Graceful shutdown with signal handler.
    pub fn shutdown_gracefully(&mut self) {
        let _ = self.audit_event("shutdown_initiated", "{}");
        self.stop();
        let _ = self.audit_event("shutdown_complete", "{}");
    }

    /// Returns the typed readiness state used by signal and execution consumers.
    pub fn readiness(&self) -> RuntimeReadiness {
        self.readiness
    }

    /// Marks the runtime as recovering before a snapshot and incremental replay.
    ///
    /// This transition does not mutate books or analytics. The adapter or bridge
    /// remains responsible for obtaining a snapshot, replaying buffered updates,
    /// and validating sequence continuity before calling [`Self::mark_market_data_ready`].
    pub fn begin_recovery(&mut self) -> Result<(), RuntimeError> {
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        self.source_telemetry
            .begin_recovery(RuntimeLatencyStage::MarketDataRecovery, self.clock.now_ns());
        self.revoke_consumer_scopes();
        self.readiness = RuntimeReadiness::Recovering;
        self.audit_event("market_data_recovery_started", "{}")?;
        self.update_health_state(DataQualityFlags::from_bits_truncate(
            self.last_quality_flags_bits,
        ));
        Ok(())
    }

    /// Publishes a clean snapshot/incremental continuity barrier.
    ///
    /// A caller must invoke this only after it has established that the current
    /// book and sequence state are complete. Active quality flags reject the
    /// transition so degraded data cannot be promoted accidentally.
    pub fn mark_market_data_ready(&mut self) -> Result<(), RuntimeError> {
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        if self
            .checkpoint_control
            .as_ref()
            .is_some_and(|control| control.poisoned)
        {
            return Err(RuntimeError::Config(
                "poisoned checkpoint domain requires verified restoration".into(),
            ));
        }
        if self.last_quality_flags_bits != 0 {
            return Err(RuntimeError::Config(
                "cannot mark market data ready while quality flags are active".to_owned(),
            ));
        }
        if matches!(self.readiness, RuntimeReadiness::FailedClosed) {
            return Err(RuntimeError::Config(
                "failed-closed runtime requires a fresh start".to_owned(),
            ));
        }
        self.source_telemetry.complete_recovery(self.clock.now_ns());
        self.readiness = RuntimeReadiness::MarketDataReady;
        self.audit_event("market_data_ready", "{}")?;
        self.update_health_state(DataQualityFlags::NONE);
        if let Some(control) = &mut self.checkpoint_control {
            if !control.poisoned {
                control.data_valid = true;
            }
        }
        Ok(())
    }

    /// Fails the runtime closed until a fresh [`Self::start`] call is made.
    ///
    /// This method does not disconnect the adapter because the existing adapter
    /// trait has no disconnect operation. It prevents runtime polling and
    /// external ingestion by transitioning the engine out of the started state.
    pub fn fail_closed(&mut self) -> Result<(), RuntimeError> {
        self.revoke_consumer_scopes();
        self.started = false;
        self.source_telemetry.cancel_recovery();
        self.readiness = RuntimeReadiness::FailedClosed;
        self.audit_event("runtime_failed_closed", "{}")?;
        self.update_health_state(DataQualityFlags::ADAPTER_DEGRADED);
        Ok(())
    }

    /// Subscribes to symbol stream through adapter.
    pub fn subscribe(&mut self, symbol: SymbolId, depth_levels: u16) -> Result<(), RuntimeError> {
        self.invalidate_subscription_plans();
        self.apply_subscription_change(&SubscriptionChange::Subscribe(SubscribeReq {
            symbol,
            depth_levels,
        }))
        .map_err(subscriptions::AttemptError::into_runtime)
    }

    /// Unsubscribes symbol from adapter stream.
    pub fn unsubscribe(&mut self, symbol: SymbolId) -> Result<(), RuntimeError> {
        self.invalidate_subscription_plans();
        self.apply_subscription_change(&SubscriptionChange::Unsubscribe(symbol))
            .map_err(subscriptions::AttemptError::into_runtime)
    }

    /// Resets per-symbol analytics/session state.
    pub fn reset_symbol_session(&mut self, symbol: SymbolId) -> Result<(), RuntimeError> {
        self.checkpoint_domain_mutated();
        self.revoke_consumer_symbol(&symbol);
        if let Some(acc) = self.domain.analytics.get_mut(&symbol) {
            acc.reset_session();
            let snap = acc.snapshot();
            let signal = if self.consumer_gates.is_none() {
                self.domain.signal_module.on_analytics(&snap);
                self.domain.signal_module.snapshot()
            } else {
                self.evaluate_consumer_signal(&symbol, &snap, DataQualityFlags::NONE)?
            };
            self.domain.latest_signals.insert(symbol.clone(), signal);
            self.cache_signal_explanation(&symbol, None);
        }
        self.audit_event(
            "session_reset",
            &format!(
                "{{\"venue\":\"{}\",\"symbol\":\"{}\"}}",
                symbol.venue, symbol.symbol
            ),
        )?;
        self.update_health_state(DataQualityFlags::NONE);
        Ok(())
    }

    /// Configures external-feed quality supervisor policy.
    pub fn configure_external_feed(
        &mut self,
        policy: ExternalFeedPolicy,
    ) -> Result<(), RuntimeError> {
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        self.external.enabled = true;
        self.external.policy = policy;
        self.check_consumer_health();
        self.audit_event(
            "external_feed_configured",
            &format!(
                "{{\"stale_after_ms\":{},\"enforce_sequence\":{}}}",
                self.external.policy.stale_after_ms, self.external.policy.enforce_sequence
            ),
        )?;
        self.update_health_state(self.external_quality_flags());
        Ok(())
    }

    /// Marks external feed reconnecting/degraded state.
    pub fn set_external_reconnecting(&mut self, reconnecting: bool) -> Result<(), RuntimeError> {
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        self.external.enabled = true;
        self.external.reconnecting = reconnecting;
        self.check_consumer_health();
        self.audit_event(
            "external_feed_reconnecting",
            &format!("{{\"reconnecting\":{reconnecting}}}"),
        )?;
        self.update_health_state(self.external_quality_flags());
        Ok(())
    }

    /// Re-evaluates health for external-feed stale policy without ingesting data.
    pub fn external_health_tick(&mut self) -> Result<(), RuntimeError> {
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        self.external.enabled = true;
        self.check_consumer_health();
        self.update_health_state(self.external_quality_flags());
        Ok(())
    }

    /// Ingests a single external trade event.
    pub fn ingest_trade(
        &mut self,
        trade: TradePrint,
        quality_flags: DataQualityFlags,
    ) -> Result<(), RuntimeError> {
        self.ingest_external_event(RawEvent::Trade(trade), quality_flags, false)
    }

    /// Ingests a single external book event.
    pub fn ingest_book(
        &mut self,
        book: BookUpdate,
        quality_flags: DataQualityFlags,
    ) -> Result<(), RuntimeError> {
        self.ingest_external_event(RawEvent::Book(book), quality_flags, false)
    }

    // Shared external admission preserves legacy quality/callback ordering.
    // Scoped source-validated input records high-water marks without inventing
    // per-kind continuity for multi-row packets or sparse provider sequences.
    fn ingest_external_event(
        &mut self,
        event: RawEvent,
        quality_flags: DataQualityFlags,
        source_validated: bool,
    ) -> Result<(), RuntimeError> {
        self.checkpoint_domain_mutated();
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        let checkpoint_prior = self.checkpoint_begin_event();
        self.external.enabled = true;
        self.check_consumer_health();
        let mut effective_quality =
            combine_quality_flags(quality_flags, self.external_quality_flags());
        let (symbol, sequence, is_trade) = match &event {
            RawEvent::Book(book) => (&book.symbol, book.sequence, false),
            RawEvent::Trade(trade) => (&trade.symbol, trade.sequence, true),
        };
        let seq_flags = if source_validated {
            let cache = if is_trade {
                &mut self.external.trade_seq
            } else {
                &mut self.external.book_seq
            };
            let prior = cache.entry(symbol.clone()).or_insert(0);
            *prior = (*prior).max(sequence);
            DataQualityFlags::NONE
        } else {
            self.external_sequence_flags(symbol, sequence, is_trade)
        };
        effective_quality = combine_quality_flags(effective_quality, seq_flags);
        self.external.last_ingest_ns = Some(self.clock.now_ns());
        self.domain.last_events = vec![event.clone()];
        self.process_event(event, effective_quality, true)?;
        self.update_health_state(effective_quality);
        self.checkpoint_finish_event(checkpoint_prior, effective_quality);
        Ok(())
    }

    /// Returns analytics snapshot for symbol if available.
    pub fn analytics_snapshot(&self, symbol: &SymbolId) -> Option<AnalyticsSnapshot> {
        self.domain
            .analytics
            .get(symbol)
            .map(AnalyticsAccumulator::snapshot)
    }

    /// Returns additive derived analytics snapshot for symbol if available.
    pub fn derived_analytics_snapshot(
        &self,
        symbol: &SymbolId,
    ) -> Option<DerivedAnalyticsSnapshot> {
        self.domain
            .analytics
            .get(symbol)
            .map(AnalyticsAccumulator::derived_snapshot)
    }

    /// Returns session candle snapshot for symbol if available.
    pub fn session_candle_snapshot(&self, symbol: &SymbolId) -> Option<SessionCandleSnapshot> {
        self.domain
            .analytics
            .get(symbol)
            .map(AnalyticsAccumulator::session_candle_snapshot)
    }

    /// Returns rolling interval candle snapshot for symbol if available.
    pub fn interval_candle_snapshot(
        &self,
        symbol: &SymbolId,
        window_ns: u64,
    ) -> Option<IntervalCandleSnapshot> {
        self.domain
            .analytics
            .get(symbol)
            .map(|acc| acc.interval_candle_snapshot(window_ns))
    }

    /// Sets the tickbar aggregation interval. New per-symbol accumulators will use this interval.
    /// Existing accumulators are not affected. Pass `None` to disable tickbar for new symbols.
    #[cfg(feature = "tickbar")]
    pub fn set_tickbar_interval(&mut self, interval_ns: Option<i64>) {
        self.checkpoint_domain_mutated();
        self.domain.tickbar_interval_ns = interval_ns;
    }

    /// Returns the configured tickbar interval, if any.
    #[cfg(feature = "tickbar")]
    pub fn tickbar_interval(&self) -> Option<i64> {
        self.domain.tickbar_interval_ns
    }

    /// Returns completed tickbar series for symbol if a tickbar aggregator is configured.
    #[cfg(feature = "tickbar")]
    pub fn bar_series(&mut self, symbol: &SymbolId) -> Option<Vec<CompletedBar>> {
        self.checkpoint_domain_mutated();
        self.domain
            .analytics
            .get_mut(symbol)
            .and_then(AnalyticsAccumulator::bar_series)
    }

    /// Returns the current materialized book snapshot for symbol if available.
    pub fn book_snapshot(&self, symbol: &SymbolId) -> Option<BookSnapshot> {
        self.domain
            .books
            .get(symbol)
            .map(|book| book.snapshot(symbol))
    }

    /// Returns book-derived analytics (spread, depth, imbalance, microprice) for symbol if available.
    pub fn book_analytics_snapshot(&self, symbol: &SymbolId) -> Option<BookAnalyticsSnapshot> {
        self.domain
            .books
            .get(symbol)
            .map(|book| compute_book_analytics(&book.snapshot(symbol)))
    }

    /// Returns the weighted average price for an order of `qty` shares by walking the book.
    ///
    /// Positive `qty` walks asks (buy), negative walks bids (sell).
    /// Returns `None` if the symbol has no book or liquidity is insufficient.
    pub fn weighted_average_price(&self, symbol: &SymbolId, qty: i64) -> Option<i64> {
        self.domain
            .books
            .get(symbol)
            .and_then(|book| compute_weighted_average_price(&book.snapshot(symbol), qty))
    }

    /// Returns average volume decay per level for this symbol's book.
    ///
    /// Positive value indicates liquidity decreases with depth (typical).
    /// Returns `0.0` if the book has fewer than 2 levels or no data.
    pub fn depth_slope(&self, symbol: &SymbolId, levels: usize) -> f64 {
        self.domain
            .books
            .get(symbol)
            .map(|book| compute_depth_slope(&book.snapshot(symbol), levels))
            .unwrap_or(0.0)
    }

    /// Returns mid price for symbol if the book has both sides.
    pub fn mid_price(&self, symbol: &SymbolId) -> Option<i64> {
        self.domain
            .books
            .get(symbol)
            .and_then(|book| compute_mid_price(&book.snapshot(symbol)))
    }

    /// Returns the effective spread in bps for the most recent trade.
    pub fn effective_spread_bps(&self, symbol: &SymbolId) -> i64 {
        self.domain
            .spread_trackers
            .get(symbol)
            .map(|st| st.last_effective_spread_bps())
            .unwrap_or(0)
    }

    /// Returns average half-spread cost in bps over the last `window` trades.
    pub fn half_spread_cost_bps(&self, symbol: &SymbolId, window: usize) -> i64 {
        self.domain
            .spread_trackers
            .get(symbol)
            .map(|st| st.average_half_spread_cost_bps(window))
            .unwrap_or(0)
    }

    /// Returns realised spread in bps for the trade `hold_ticks` ago.
    pub fn realised_spread_bps(&self, symbol: &SymbolId, hold_ticks: usize) -> i64 {
        self.domain
            .spread_trackers
            .get(symbol)
            .map(|st| st.realised_spread_bps(hold_ticks))
            .unwrap_or(0)
    }

    /// Returns book-event analytics snapshot for symbol over `window_ns`.
    pub fn book_event_analytics(
        &self,
        symbol: &SymbolId,
        window_ns: u64,
    ) -> BookEventAnalyticsSnapshot {
        self.domain
            .event_trackers
            .get(symbol)
            .map(|bet| {
                let (bid_arr, ask_arr) = bet.arrival_rate_per_sec(window_ns);
                let (bid_can, ask_can) = bet.cancel_rate_per_sec(window_ns);
                let (bid_vol, ask_vol) = bet.event_volume_in_window(window_ns);
                let (bid_count, ask_count) = bet.event_count_in_window(window_ns, None);
                let total_count = bid_count + ask_count;
                let secs = (window_ns as f64) / 1_000_000_000.0;
                let change_intensity = if secs > 0.0 {
                    total_count as f64 / secs
                } else {
                    0.0
                };
                BookEventAnalyticsSnapshot {
                    bid_arrival_rate: bid_arr,
                    ask_arrival_rate: ask_arr,
                    bid_cancel_rate: bid_can,
                    ask_cancel_rate: ask_can,
                    change_intensity,
                    bid_event_volume: bid_vol,
                    ask_event_volume: ask_vol,
                }
            })
            .unwrap_or_default()
    }

    /// Returns resiliency snapshot for symbol.
    pub fn resiliency_snapshot(&self, symbol: &SymbolId) -> ResiliencySnapshot {
        self.domain
            .resiliency_trackers
            .get(symbol)
            .map(|rt| ResiliencySnapshot {
                recovery_time_ms: rt.latest_recovery_time_ms().unwrap_or(0.0),
                depth_elasticity: rt.latest_depth_elasticity().unwrap_or(0.0),
            })
            .unwrap_or_default()
    }

    /// Returns the VPIN snapshot for symbol.
    pub fn vpin_snapshot(&self, symbol: &SymbolId) -> VpinSnapshot {
        self.domain
            .vpin_trackers
            .get(symbol)
            .map(|v| v.snapshot())
            .unwrap_or_default()
    }

    /// Returns the Kyle's Lambda snapshot for symbol.
    pub fn kyle_lambda_snapshot(&self, symbol: &SymbolId) -> KyleLambdaSnapshot {
        self.domain
            .kyle_lambda_trackers
            .get(symbol)
            .map(|k| k.snapshot())
            .unwrap_or_default()
    }

    /// Returns the Amihud illiquidity snapshot for symbol.
    pub fn amihud_snapshot(&self, symbol: &SymbolId) -> AmihudSnapshot {
        self.domain
            .amihud_trackers
            .get(symbol)
            .map(|a| a.snapshot())
            .unwrap_or_default()
    }

    /// Returns the CVD enhancement snapshot for symbol.
    pub fn cvd_enhancement_snapshot(&self, symbol: &SymbolId) -> CvdEnhancementSnapshot {
        self.domain
            .cvd_enhancements
            .get(symbol)
            .map(|c| c.snapshot())
            .unwrap_or_default()
    }

    /// Returns the pattern detection snapshot for symbol.
    pub fn pattern_snapshot(&self, symbol: &SymbolId) -> PatternSnapshot {
        self.domain
            .pattern_detectors
            .get(symbol)
            .map(|pd| {
                let empty_book = BookSnapshot {
                    symbol: symbol.clone(),
                    bids: vec![],
                    asks: vec![],
                    last_sequence: 0,
                    ts_exchange_ns: 0,
                    ts_recv_ns: 0,
                };
                let book = self
                    .domain
                    .books
                    .get(symbol)
                    .map(|b| b.snapshot(symbol))
                    .unwrap_or(empty_book);
                if self.checkpoint_control.is_some() {
                    pd.snapshot_at(
                        &book,
                        self.domain
                            .pattern_observation_times
                            .get(symbol)
                            .copied()
                            .unwrap_or(0),
                    )
                } else {
                    pd.snapshot(&book, 0, 0.0, 0.0)
                }
            })
            .unwrap_or_default()
    }

    /// Returns volatility snapshot for symbol.
    pub fn volatility_snapshot(&self, symbol: &SymbolId) -> VolatilitySnapshot {
        self.domain
            .volatility_estimators
            .get(symbol)
            .map(|v| v.snapshot())
            .unwrap_or_default()
    }

    /// Returns microstructure noise snapshot for symbol.
    pub fn noise_snapshot(&self, symbol: &SymbolId) -> NoiseSnapshot {
        self.domain
            .noise_trackers
            .get(symbol)
            .map(|n| n.snapshot())
            .unwrap_or_default()
    }

    /// Returns Hasbrouck VAR snapshot for symbol.
    pub fn hasbrouck_snapshot(&self, symbol: &SymbolId) -> HasbrouckSnapshot {
        self.domain
            .hasbrouck_vars
            .get(symbol)
            .map(|h| h.snapshot())
            .unwrap_or_default()
    }

    /// Returns Almgren-Chriss snapshot for symbol.
    pub fn almgren_chriss_snapshot(&self, symbol: &SymbolId) -> AlmgrenChrissSnapshot {
        self.domain
            .almgren_chriss
            .get(symbol)
            .map(|a| a.snapshot())
            .unwrap_or_default()
    }

    /// Returns spread decomposition snapshot for symbol.
    pub fn spread_decomp_snapshot(&self, symbol: &SymbolId) -> SpreadDecompositionSnapshot {
        self.domain
            .spread_decomps
            .get(symbol)
            .map(|s| s.snapshot())
            .unwrap_or_default()
    }

    /// Returns ACD snapshot for symbol.
    pub fn acd_snapshot(&self, symbol: &SymbolId) -> ACDSnapshot {
        self.domain
            .acd_models
            .get(symbol)
            .map(|a| a.snapshot())
            .unwrap_or_default()
    }

    /// Returns regime snapshot for symbol.
    pub fn regime_snapshot(&self, symbol: &SymbolId) -> RegimeSnapshot {
        self.domain
            .regime_detectors
            .get(symbol)
            .map(|r| r.snapshot())
            .unwrap_or_default()
    }

    /// Returns kinetic-energy snapshot for symbol.
    pub fn kinetic_energy_snapshot(&self, symbol: &SymbolId) -> KineticEnergySnapshot {
        self.domain
            .kinetic_trackers
            .get(symbol)
            .map(|k| k.snapshot())
            .unwrap_or_default()
    }

    /// Returns dark-pool analytics snapshot for symbol.
    pub fn dark_pool_snapshot(&self, symbol: &SymbolId) -> DarkPoolSnapshot {
        self.domain
            .dark_pool_trackers
            .get(symbol)
            .map(|d| d.snapshot())
            .unwrap_or_default()
    }

    /// Returns options-flow analytics snapshot for symbol.
    pub fn options_flow_snapshot(&self, symbol: &SymbolId) -> OptionsFlowSnapshot {
        self.domain
            .options_trackers
            .get(symbol)
            .map(|o| o.snapshot())
            .unwrap_or_default()
    }

    /// Returns futures basis and roll snapshot for symbol.
    pub fn futures_snapshot(&self, symbol: &SymbolId) -> FuturesSnapshot {
        self.domain
            .futures_trackers
            .get(symbol)
            .map(|f| f.snapshot())
            .unwrap_or_default()
    }

    /// Returns volatility signature snapshot for symbol.
    pub fn vol_signature_snapshot(&self, symbol: &SymbolId) -> VolatilitySignatureSnapshot {
        self.domain
            .vol_signature_trackers
            .get(symbol)
            .map(|v| v.snapshot())
            .unwrap_or_default()
    }

    /// Returns agent-type snapshot for symbol.
    pub fn agent_type_snapshot(&self, symbol: &SymbolId) -> AgentTypeSnapshot {
        self.domain
            .agent_type_detectors
            .get(symbol)
            .map(|a| a.snapshot())
            .unwrap_or_default()
    }

    /// Returns dark-lit correlation snapshot for symbol.
    pub fn dark_lit_correlation_snapshot(&self, symbol: &SymbolId) -> DarkLitCorrelationSnapshot {
        self.domain
            .dark_lit_correlators
            .get(symbol)
            .map(|d| d.snapshot())
            .unwrap_or_default()
    }

    /// Returns institutional flow snapshot for symbol.
    pub fn institutional_flow_snapshot(&self, symbol: &SymbolId) -> InstitutionalFlowSnapshot {
        self.domain
            .institutional_flow
            .get(symbol)
            .map(|i| i.snapshot())
            .unwrap_or_default()
    }

    /// Returns OI analysis snapshot for symbol.
    pub fn oi_analysis_snapshot(&self, symbol: &SymbolId) -> OIAnalysisSnapshot {
        self.domain
            .oi_analyzers
            .get(symbol)
            .map(|o| o.snapshot())
            .unwrap_or_default()
    }

    /// Computes LOB feature snapshot from internal book state for a symbol.
    pub fn lob_features(
        &self,
        symbol: &SymbolId,
        trade_imbalance: f64,
        cancel_rate: f64,
        arrival_rate: f64,
    ) -> LOBFeatureSnapshot {
        match self.domain.books.get(symbol) {
            Some(book) => {
                let snap = book.snapshot(symbol);
                compute_lob_features(&snap, trade_imbalance, cancel_rate, arrival_rate)
            }
            None => LOBFeatureSnapshot::default(),
        }
    }

    /// Returns the last classification vote for symbol.
    pub fn last_classification(&self, symbol: &SymbolId) -> Option<ClassificationVote> {
        self.domain.classifiers.get(symbol).map(|c| {
            let votes = c.last_votes();
            votes[0] // Return consensus (first element after classify())
        })
    }

    /// Returns latest signal snapshot for symbol if available.
    pub fn signal_snapshot(&self, symbol: &SymbolId) -> Option<SignalSnapshot> {
        if self.consumer_gates.is_some() {
            return Some(
                self.readiness_signal_snapshot(symbol)
                    .map(|v| v.signal)
                    .unwrap_or_else(|_| consumer_gate::blocked_signal(DataQualityFlags::NONE)),
            );
        }
        self.domain.latest_signals.get(symbol).cloned()
    }

    /// Returns latest signal explanation JSON for symbol if available.
    pub fn signal_explanation_json(&self, symbol: &SymbolId) -> Option<String> {
        if self.consumer_gates.is_some() && self.readiness_signal_snapshot(symbol).is_err() {
            return None;
        }
        self.domain.latest_signal_explanations.get(symbol).cloned()
    }

    /// Returns static descriptor for the configured adapter provider.
    pub fn adapter_descriptor(&self) -> AdapterDescriptor {
        describe_adapter(self.cfg.adapter.provider.clone())
    }

    /// Returns latest active-adapter status.
    pub fn adapter_status(&self) -> RuntimeAdapterStatus {
        let health = self.adapter.health();
        RuntimeAdapterStatus {
            descriptor: self.adapter_descriptor(),
            operational: self.resolved_adapter_operational_status(&health),
            health,
            health_seq: self.health_seq,
            started: self.started,
            circuit_breaker_open: self.circuit_breaker.is_open_at(self.clock.now_ns()),
        }
    }

    fn resolved_adapter_operational_status(
        &self,
        health: &AdapterHealth,
    ) -> AdapterOperationalStatus {
        let mut operational = self.adapter.operational_status();
        if operational.mode == AdapterRuntimeMode::Unknown {
            operational.mode = if self.cfg.adapter.provider == ProviderKind::Mock
                || self
                    .cfg
                    .adapter
                    .endpoint
                    .as_deref()
                    .is_some_and(|endpoint| endpoint.starts_with("mock://"))
            {
                AdapterRuntimeMode::Mock
            } else if self.cfg.adapter.endpoint.is_some() {
                AdapterRuntimeMode::Live
            } else {
                AdapterRuntimeMode::Unknown
            };
        }
        if operational.connection_state == AdapterConnectionState::Unknown {
            operational.connection_state = if health.connected && !health.degraded {
                AdapterConnectionState::Streaming
            } else if health.connected {
                AdapterConnectionState::Reconnecting
            } else {
                AdapterConnectionState::Disconnected
            };
        }
        if operational.endpoint_redacted.is_none() {
            operational = operational.with_endpoint(self.cfg.adapter.endpoint.as_deref());
        }
        if operational.app_name.is_none() {
            operational = operational.with_app_name(self.cfg.adapter.app_name.as_deref());
        }
        operational
    }

    /// Returns adapter inventory as compact JSON.
    pub fn adapter_inventory_json(&self) -> String {
        format_adapter_inventory_json(Some(&self.cfg.adapter.provider))
    }

    /// Returns active adapter status as compact JSON.
    pub fn active_adapter_status_json(&self) -> String {
        format_adapter_status_json(&self.adapter_status())
    }

    /// Returns built-in signal descriptors as compact JSON.
    pub fn signal_descriptor_inventory_json(&self) -> String {
        signal_descriptor_inventory_json()
    }

    /// Returns signal metrics as compact JSON payload.
    pub fn signal_metrics_json(&self) -> String {
        let mut neutral = 0_u64;
        let mut long_bias = 0_u64;
        let mut short_bias = 0_u64;
        let mut blocked = 0_u64;
        let mut quality_flagged = 0_u64;
        let mut confidence_sum = 0_u64;

        for (symbol, cached) in &self.domain.latest_signals {
            let guarded = self
                .consumer_gates
                .as_ref()
                .and_then(|_| self.signal_snapshot(symbol));
            let snapshot = guarded.as_ref().unwrap_or(cached);
            match snapshot.state {
                SignalState::Neutral => neutral += 1,
                SignalState::LongBias => long_bias += 1,
                SignalState::ShortBias => short_bias += 1,
                SignalState::Blocked => blocked += 1,
            }
            if snapshot.quality_flags != 0 {
                quality_flagged += 1;
            }
            confidence_sum += u64::from(snapshot.confidence_bps);
        }

        let total = self.domain.latest_signals.len() as u64;
        let average_confidence_bps = confidence_sum.checked_div(total).unwrap_or(0);
        let latest_explanation_coverage_bps = (self.domain.latest_signal_explanations.len() as u64)
            .saturating_mul(10_000)
            .checked_div(total)
            .unwrap_or(0);

        format!(
            "{{\"schema_version\":1,\"signal_symbols\":{},\"explanation_symbols\":{},\"neutral\":{},\"long_bias\":{},\"short_bias\":{},\"blocked\":{},\"directional\":{},\"quality_flagged\":{},\"average_confidence_bps\":{},\"last_quality_flags\":{},\"latest_explanation_coverage_bps\":{}}}",
            total,
            self.domain.latest_signal_explanations.len(),
            neutral,
            long_bias,
            short_bias,
            blocked,
            long_bias + short_bias,
            quality_flagged,
            average_confidence_bps,
            self.last_quality_flags_bits,
            latest_explanation_coverage_bps
        )
    }

    /// Returns runtime metrics as compact JSON payload.
    pub fn metrics_json(&self) -> String {
        let adapter_health = self.adapter.health();
        let last_error_json = adapter_health
            .last_error
            .as_ref()
            .map(|s| format!("\"{}\"", escape_json(s)))
            .unwrap_or_else(|| "null".to_string());
        let protocol_info_json = adapter_health
            .protocol_info
            .as_ref()
            .map(|s| format!("\"{}\"", escape_json(s)))
            .unwrap_or_else(|| "null".to_string());
        let quality_flags_detail = quality_flags_detail_json(self.last_quality_flags_bits);
        let external_last_ingest = optional_u64_json(self.external.last_ingest_ns);
        let max_events_per_poll = optional_usize_json(self.max_events_per_poll);
        let circuit_open = self.circuit_breaker.is_open_at(self.clock.now_ns());
        let adapter_healthy =
            self.started && adapter_health.connected && !adapter_health.degraded && !circuit_open;
        let adapter_status_json = format_adapter_status_json(&RuntimeAdapterStatus {
            descriptor: self.adapter_descriptor(),
            operational: self.resolved_adapter_operational_status(&adapter_health),
            health: adapter_health.clone(),
            health_seq: self.health_seq,
            started: self.started,
            circuit_breaker_open: circuit_open,
        });
        let market_data_persistence = self.market_data_persistence_health();
        let market_data_persistence_json = self.market_data_persistence_health_json();
        let runtime_health_status = if !self.started || !adapter_health.connected {
            "disconnected"
        } else if adapter_health.degraded
            || circuit_open
            || self.external.reconnecting
            || self.last_quality_flags_bits != 0
            || market_data_persistence.degraded
        {
            "degraded"
        } else {
            "healthy"
        };

        format!(
            "{{\"instance_id\":\"{}\",\"started\":{},\"processed_events\":{},\"symbols\":{},\"book_symbols\":{},\"analytics_symbols\":{},\"signal_symbols\":{},\"persistence\":{},\"market_data_persistence\":{},\"health_seq\":{},\"quality_flags\":{},\"quality_flags_detail\":{},\"adapter_connected\":{},\"adapter_degraded\":{},\"adapter_last_error\":{},\"adapter_protocol_info\":{},\"adapter_total_count\":1,\"adapter_healthy_count\":{},\"runtime_health_status\":\"{}\",\"runtime_readiness\":\"{}\",\"external_feed_enabled\":{},\"external_feed_reconnecting\":{},\"external_sequence_enforced\":{},\"external_stale_after_ms\":{},\"external_last_ingest_ns\":{},\"external_trade_sequence_symbols\":{},\"external_book_sequence_symbols\":{},\"max_events_per_poll\":{},\"backpressure_dropped_events\":{},\"circuit_breaker_enabled\":{},\"circuit_breaker_open\":{},\"circuit_breaker_consecutive_failures\":{},\"circuit_breaker_opened_count\":{},\"circuit_breaker_cooldown_ms\":{},\"adapters\":[{}]}}",
            escape_json(&self.cfg.instance_id),
            self.started,
            self.domain.processed_events,
            self.tracked_symbol_count(),
            self.domain.books.len(),
            self.domain.analytics.len(),
            self.domain.latest_signals.len(),
            self.persistence.is_some(),
            market_data_persistence_json,
            self.health_seq,
            self.last_quality_flags_bits,
            quality_flags_detail,
            adapter_health.connected,
            adapter_health.degraded,
            last_error_json,
            protocol_info_json,
            if adapter_healthy { 1 } else { 0 },
            runtime_health_status,
            self.readiness.id(),
            self.external.enabled,
            self.external.reconnecting,
            self.external.policy.enforce_sequence,
            self.external.policy.stale_after_ms,
            external_last_ingest,
            self.external.trade_seq.len(),
            self.external.book_seq.len(),
            max_events_per_poll,
            self.backpressure_dropped_events,
            self.circuit_breaker.enabled(),
            circuit_open,
            self.circuit_breaker.consecutive_failures,
            self.circuit_breaker.opened_count,
            self.circuit_breaker.cooldown_ms,
            adapter_status_json
        )
    }

    /// Returns a typed snapshot of runtime counters and fixed-bucket latencies.
    ///
    /// Snapshot creation is intended for control-plane polling, dashboards, or
    /// exporters. It does not expose symbol, order, sequence, or provider
    /// identifiers as metric dimensions.
    pub fn runtime_metrics(&self) -> RuntimeMetricsSnapshot {
        self.runtime_metrics.snapshot(
            self.domain.processed_events,
            self.backpressure_dropped_events,
        )
    }

    /// Exports the current runtime metrics through a caller-selected exporter.
    pub fn export_metrics<E: RuntimeMetricsExporter>(&self, exporter: &E) -> String {
        exporter.export(&self.runtime_metrics())
    }

    /// Exports current runtime metrics in Prometheus text exposition format.
    pub fn metrics_prometheus(&self) -> String {
        self.runtime_metrics().prometheus_text()
    }

    /// Computes a deterministic digest of canonical replay state.
    ///
    /// The digest includes readiness, quality, event counters, external
    /// sequence continuity, books, canonical analytics, session candles,
    /// signals, explanations, and the last normalized event batch. It excludes
    /// clocks, latency metrics, adapter identity, persistence queues, and other
    /// operational observations that legitimately differ between runs.
    pub fn state_hash(&self) -> RuntimeStateHash {
        let mut hasher = RuntimeStateHasher::new();
        hasher.tag(b"orderflow-runtime-state");
        hasher.u32(RuntimeStateHash::schema_version());
        hasher.bool(self.started);
        hasher.string(self.readiness.id());
        hasher.u32(self.last_quality_flags_bits);
        hasher.u64(self.domain.processed_events);
        hasher.u64(self.backpressure_dropped_events);
        hasher.bool(self.external.enabled);
        hasher.bool(self.external.reconnecting);
        hasher.u64(self.external.policy.stale_after_ms);
        hasher.bool(self.external.policy.enforce_sequence);
        hasher.u64(
            self.max_events_per_poll
                .map(|value| value as u64)
                .unwrap_or(u64::MAX),
        );
        hasher.string(self.ingress_policy.id());
        hash_sequence_map(&mut hasher, &self.external.trade_seq);
        hash_sequence_map(&mut hasher, &self.external.book_seq);

        let mut symbols = self
            .domain
            .books
            .keys()
            .chain(self.domain.analytics.keys())
            .chain(self.domain.latest_signals.keys())
            .chain(self.domain.latest_signal_explanations.keys())
            .cloned()
            .collect::<Vec<_>>();
        symbols.sort_by(|left, right| {
            left.venue
                .cmp(&right.venue)
                .then_with(|| left.symbol.cmp(&right.symbol))
        });
        symbols.dedup();
        hasher.u64(symbols.len() as u64);
        for symbol in &symbols {
            hasher.tag(b"symbol");
            hash_symbol(&mut hasher, symbol);
            hash_optional_book(&mut hasher, self.domain.books.get(symbol), symbol);
            hash_optional_analytics(&mut hasher, self.domain.analytics.get(symbol));
            hash_optional_signal(&mut hasher, self.domain.latest_signals.get(symbol));
            match self.domain.latest_signal_explanations.get(symbol) {
                Some(explanation) => {
                    hasher.bool(true);
                    hasher.string(explanation);
                }
                None => hasher.bool(false),
            }
        }
        hasher.u64(self.domain.last_events.len() as u64);
        for event in &self.domain.last_events {
            hash_event(&mut hasher, event);
        }
        hasher.finish()
    }

    /// Computes the canonical state digest as lowercase hexadecimal.
    pub fn state_hash_hex(&self) -> String {
        self.state_hash().to_hex()
    }

    /// Returns monotonic health sequence number.
    pub fn health_seq(&self) -> u64 {
        self.health_seq
    }

    /// Returns health snapshot as compact JSON payload.
    pub fn health_json(&self) -> String {
        let adapter_health = self.adapter.health();
        let circuit_open = self.circuit_breaker.is_open_at(self.clock.now_ns());
        let reconnect_state = if !adapter_health.connected {
            "disconnected"
        } else if adapter_health.degraded || self.external.reconnecting || circuit_open {
            "degraded"
        } else {
            "streaming"
        };
        let last_error_json = adapter_health
            .last_error
            .as_ref()
            .map(|s| format!("\"{}\"", escape_json(s)))
            .unwrap_or_else(|| "null".to_string());
        let protocol_info_json = adapter_health
            .protocol_info
            .as_ref()
            .map(|s| format!("\"{}\"", escape_json(s)))
            .unwrap_or_else(|| "null".to_string());
        let quality_flags_detail = quality_flags_detail_json(self.last_quality_flags_bits);
        let external_last_ingest = optional_u64_json(self.external.last_ingest_ns);
        let max_events_per_poll = optional_usize_json(self.max_events_per_poll);
        let adapter_healthy =
            self.started && adapter_health.connected && !adapter_health.degraded && !circuit_open;
        let market_data_persistence = self.market_data_persistence_health();
        let market_data_persistence_json = self.market_data_persistence_health_json();
        let runtime_health_status = if !self.started || !adapter_health.connected {
            "disconnected"
        } else if adapter_health.degraded
            || circuit_open
            || self.external.reconnecting
            || self.last_quality_flags_bits != 0
            || market_data_persistence.degraded
        {
            "degraded"
        } else {
            "healthy"
        };
        format!(
            "{{\"health_seq\":{},\"started\":{},\"connected\":{},\"degraded\":{},\"reconnect_state\":\"{}\",\"quality_flags\":{},\"quality_flags_detail\":{},\"last_error\":{},\"protocol_info\":{},\"tracked_symbols\":{},\"processed_events\":{},\"adapter_total_count\":1,\"adapter_healthy_count\":{},\"runtime_health_status\":\"{}\",\"runtime_readiness\":\"{}\",\"external_feed_enabled\":{},\"external_feed_reconnecting\":{},\"external_sequence_enforced\":{},\"external_last_ingest_ns\":{},\"max_events_per_poll\":{},\"backpressure_dropped_events\":{},\"circuit_breaker_enabled\":{},\"circuit_breaker_open\":{},\"circuit_breaker_consecutive_failures\":{},\"circuit_breaker_opened_count\":{},\"circuit_breaker_cooldown_ms\":{},\"market_data_persistence\":{}}}",
            self.health_seq,
            self.started,
            adapter_health.connected,
            adapter_health.degraded,
            reconnect_state,
            self.last_quality_flags_bits,
            quality_flags_detail,
            last_error_json,
            protocol_info_json,
            self.tracked_symbol_count(),
            self.domain.processed_events,
            if adapter_healthy { 1 } else { 0 },
            runtime_health_status,
            self.readiness.id(),
            self.external.enabled,
            self.external.reconnecting,
            self.external.policy.enforce_sequence,
            external_last_ingest,
            max_events_per_poll,
            self.backpressure_dropped_events,
            self.circuit_breaker.enabled(),
            circuit_open,
            self.circuit_breaker.consecutive_failures,
            self.circuit_breaker.opened_count,
            self.circuit_breaker.cooldown_ms,
            market_data_persistence_json
        )
    }

    /// Returns events processed in the last poll/ingest cycle.
    pub fn last_events(&self) -> &[RawEvent] {
        &self.domain.last_events
    }

    /// Replays one versioned normalized WAL record without writing it again.
    ///
    /// The event's persisted quality flags are applied to signal gating. The
    /// engine must be started. Non-book/trade records and malformed payloads
    /// fail closed.
    pub fn replay_normalized_wal_record(
        &mut self,
        record: &MarketDataWalRecord,
    ) -> Result<(), RuntimeError> {
        self.checkpoint_domain_mutated();
        if !self.started {
            return Err(RuntimeError::NotStarted);
        }
        let input = decode_normalized_market_data_record(record)
            .map_err(|error| RuntimeError::Io(format!("normalized WAL decode failed: {error}")))?;
        let (event, quality_flags) = match input {
            NormalizedMarketDataRecordInput::Book {
                event,
                quality_flags_bits,
            } => (
                RawEvent::Book(event),
                DataQualityFlags::from_bits_truncate(quality_flags_bits),
            ),
            NormalizedMarketDataRecordInput::Trade {
                event,
                quality_flags_bits,
            } => (
                RawEvent::Trade(event),
                DataQualityFlags::from_bits_truncate(quality_flags_bits),
            ),
            _ => {
                return Err(RuntimeError::Io(
                    "normalized WAL record kind is unsupported by this runtime".to_owned(),
                ));
            }
        };
        let checkpoint_prior = self.checkpoint_begin_event();
        self.domain.last_events.clear();
        self.domain.last_events.push(event.clone());
        self.process_event(event, quality_flags, false)?;
        self.update_health_state(quality_flags);
        self.checkpoint_finish_event(checkpoint_prior, quality_flags);
        Ok(())
    }

    /// Returns currently-active quality flags as raw bits.
    pub fn current_quality_flags_bits(&self) -> u32 {
        self.last_quality_flags_bits
    }

    fn tracked_symbol_count(&self) -> usize {
        let mut symbols = HashSet::new();
        symbols.extend(self.domain.books.keys().cloned());
        symbols.extend(self.domain.analytics.keys().cloned());
        symbols.extend(self.domain.latest_signals.keys().cloned());
        symbols.len()
    }

    fn external_quality_flags(&self) -> DataQualityFlags {
        if !self.external.enabled {
            return DataQualityFlags::NONE;
        }

        let mut flags = DataQualityFlags::NONE;
        if self.external.reconnecting {
            flags = combine_quality_flags(flags, DataQualityFlags::ADAPTER_DEGRADED);
        }

        if self.external.policy.stale_after_ms > 0 {
            if let Some(last_ingest) = self.external.last_ingest_ns {
                let stale_after_ns = self
                    .external
                    .policy
                    .stale_after_ms
                    .saturating_mul(1_000_000);
                let age_ns = self.clock.now_ns().saturating_sub(last_ingest);
                if age_ns > stale_after_ns {
                    flags = combine_quality_flags(flags, DataQualityFlags::STALE_FEED);
                }
            }
        }

        flags
    }

    fn external_sequence_flags(
        &mut self,
        symbol: &SymbolId,
        sequence: u64,
        is_trade: bool,
    ) -> DataQualityFlags {
        if !self.external.policy.enforce_sequence || sequence == 0 {
            return DataQualityFlags::NONE;
        }

        let cache = if is_trade {
            &mut self.external.trade_seq
        } else {
            &mut self.external.book_seq
        };
        let mut flags = DataQualityFlags::NONE;

        if let Some(last) = cache.get(symbol).copied() {
            if sequence <= last {
                flags = combine_quality_flags(flags, DataQualityFlags::OUT_OF_ORDER);
            } else if sequence > last.saturating_add(1) {
                flags = combine_quality_flags(flags, DataQualityFlags::SEQUENCE_GAP);
            }
            if sequence > last {
                cache.insert(symbol.clone(), sequence);
            }
        } else {
            cache.insert(symbol.clone(), sequence);
        }

        flags
    }

    fn process_event(
        &mut self,
        event: RawEvent,
        quality_flags: DataQualityFlags,
        persist_to_wal: bool,
    ) -> Result<(), RuntimeError> {
        self.checkpoint_domain_mutated();
        if self.checkpoint_control.as_ref().is_some_and(|c| c.poisoned) {
            self.revoke_consumer_scopes();
            self.readiness = RuntimeReadiness::Recovering;
            return Err(RuntimeError::Config(
                "checkpoint domain requires validated restoration".into(),
            ));
        }
        let checkpoint_prior = self.checkpoint_begin_event();
        self.check_consumer_health();
        let started_ns = self.clock.now_ns();
        let symbol = match &event {
            RawEvent::Trade(t) => &t.symbol,
            RawEvent::Book(b) => &b.symbol,
        };
        let event_scope = self
            .consumer_gates
            .as_ref()
            .and_then(|g| g.get(symbol))
            .cloned();
        if quality_flags.bits() != 0 {
            if let Some(scope) = &event_scope {
                let _ = scope.revoke();
            }
        }
        self.source_telemetry.attempt();
        self.source_telemetry.receive(&event, started_ns);
        let result = if self.checkpoint_control.is_some() {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.process_event_inner(event, quality_flags, persist_to_wal)
            })) {
                Ok(result) => result,
                Err(_) => {
                    if let Some(control) = &mut self.checkpoint_control {
                        control.candidate_panic = true;
                    }
                    Err(RuntimeError::Config(
                        "native checkpoint ingestion panicked".into(),
                    ))
                }
            }
        } else {
            self.process_event_inner(event, quality_flags, persist_to_wal)
        };
        let finished_ns = self.clock.now_ns();
        self.runtime_metrics
            .record_event_processing_latency(finished_ns.saturating_sub(started_ns));
        self.source_telemetry.observe(
            RuntimeLatencyStage::EventProcessing,
            started_ns,
            finished_ns,
        );
        if result.is_ok() {
            self.source_telemetry.success();
        } else {
            if let Some(scope) = &event_scope {
                let _ = scope.revoke();
            }
            self.source_telemetry.error();
            if let Some(control) = &mut self.checkpoint_control {
                control.poisoned = true;
                control.data_valid = false;
            }
            if self.checkpoint_control.is_some() {
                self.domain.latest_signals.clear();
                self.domain.latest_signal_explanations.clear();
                self.signal_stamps.clear();
                self.revoke_consumer_scopes();
                self.source_telemetry
                    .begin_recovery(RuntimeLatencyStage::MarketDataRecovery, finished_ns);
                self.readiness = RuntimeReadiness::Recovering;
            }
        }
        if result.is_ok() {
            self.checkpoint_finish_event(checkpoint_prior, quality_flags);
        }
        result
    }

    fn process_event_inner(
        &mut self,
        event: RawEvent,
        quality_flags: DataQualityFlags,
        persist_to_wal: bool,
    ) -> Result<(), RuntimeError> {
        if self.checkpoint_control.is_some() && self.domain.processed_events == u64::MAX {
            return Err(RuntimeError::Config(
                "checkpoint event counter exhausted".into(),
            ));
        }
        if persist_to_wal && self.fault_injection.persistence_failure_active() {
            return Err(RuntimeError::Io(
                "deterministic fault: persistence failure".to_owned(),
            ));
        }
        if persist_to_wal
            && self
                .market_data_persistence
                .as_ref()
                .is_some_and(RuntimeMarketDataPersistence::blocks_market_data)
        {
            return Err(RuntimeError::Io(
                "market-data persistence safety policy blocks event processing".to_owned(),
            ));
        }
        if self.checkpoint_control.is_some() {
            let symbol = match &event {
                RawEvent::Book(book) => &book.symbol,
                RawEvent::Trade(trade) => &trade.symbol,
            };
            if symbol.venue.is_empty()
                || symbol.symbol.is_empty()
                || symbol.venue.len() > 256
                || symbol.symbol.len() > 256
            {
                return Err(RuntimeError::Config(
                    "invalid checkpoint symbol identity".into(),
                ));
            }
            match &event {
                RawEvent::Book(book) => {
                    let empty = BookState::default();
                    domain_checkpoint::validation::validate_book_math(
                        self.domain.books.get(&book.symbol).unwrap_or(&empty),
                        Some(book),
                    )
                    .map_err(|e| RuntimeError::Config(e.to_string()))?;
                }
                RawEvent::Trade(trade) if trade.size < 0 => {
                    return Err(RuntimeError::Config(
                        "negative checkpoint trade volume".into(),
                    ))
                }
                RawEvent::Trade(_) => {}
            }
        }
        if self.checkpoint_control.is_some() {
            let (symbol, observed) = match &event {
                RawEvent::Book(b) => (&b.symbol, b.ts_recv_ns),
                RawEvent::Trade(t) => (&t.symbol, t.ts_recv_ns),
            };
            self.domain
                .pattern_observation_times
                .insert(symbol.clone(), observed);
        }
        match event {
            RawEvent::Book(book) => {
                self.domain
                    .books
                    .entry(book.symbol.clone())
                    .or_default()
                    .on_book(&book);
                if let Some(store) = &self.persistence {
                    let _ = store.append_book(&book);
                }
                self.domain
                    .event_trackers
                    .entry(book.symbol.clone())
                    .or_insert_with(|| {
                        BookEventTracker::new(
                            self.domain.analytics_config.event_tracker_max_len as usize,
                        )
                    })
                    .on_book_update(book.side, book.action, book.size, book.ts_exchange_ns);
                if let Some(rt) = self.domain.resiliency_trackers.get_mut(&book.symbol) {
                    let snapshot = self
                        .domain
                        .books
                        .get(&book.symbol)
                        .map(|b| b.snapshot(&book.symbol));
                    if let Some(snap) = snapshot {
                        let bid_depth: i64 = snap.bids.iter().map(|l| l.size).sum();
                        let ask_depth: i64 = snap.asks.iter().map(|l| l.size).sum();
                        rt.on_trade_post(bid_depth, ask_depth, book.ts_exchange_ns);
                    }
                }
                if let Some(pd) = self.domain.pattern_detectors.get_mut(&book.symbol) {
                    if self.checkpoint_control.is_some() {
                        pd.try_on_book_update_at(book.side, book.price, book.size, book.ts_recv_ns)
                            .map_err(|e| RuntimeError::Config(e.to_string()))?;
                    } else {
                        pd.on_book_update(book.side, book.price, book.size);
                    }
                }
                self.domain.processed_events += 1;
                if persist_to_wal {
                    self.persist_normalized_event(
                        NormalizedMarketDataRecordInput::book_with_quality(
                            book,
                            quality_flags.bits(),
                        ),
                    )?;
                }
            }
            RawEvent::Trade(trade) => {
                if let Some(store) = &self.persistence {
                    let _ = store.append_trade(&trade);
                }

                let symbol = trade.symbol.clone();

                // Feed spread tracker with mid price at trade time
                if let Some(book_state) = self.domain.books.get(&symbol) {
                    let snapshot = book_state.snapshot(&symbol);
                    let bid = snapshot.bids.first().map(|l| l.price).unwrap_or(0);
                    let ask = snapshot.asks.first().map(|l| l.price).unwrap_or(0);
                    let mid = if bid > 0 && ask > 0 {
                        Some((bid + ask) / 2)
                    } else {
                        None
                    };
                    if let Some(mid) = mid {
                        self.domain
                            .spread_trackers
                            .entry(symbol.clone())
                            .or_insert_with(|| {
                                SpreadTracker::new(
                                    self.domain.analytics_config.spread_tracker_max_len as usize,
                                )
                            })
                            .on_trade(trade.price, mid, trade.ts_exchange_ns);
                    }

                    // Classify trade and feed VPIN, Kyle's Lambda, CVD
                    let classifier = self.domain.classifiers.entry(symbol.clone()).or_default();
                    let classification = classifier.classify(trade.price, trade.size, bid, ask);

                    // Determine classified buy/sell volume
                    let (buy_vol, sell_vol) = match classification {
                        ClassificationVote::Buy => (trade.size, 0),
                        ClassificationVote::Sell => (0, trade.size),
                        ClassificationVote::Neutral => {
                            // Split evenly at mid
                            (trade.size / 2, trade.size / 2)
                        }
                    };

                    // Feed VPIN
                    self.domain
                        .vpin_trackers
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            VpinTracker::new(
                                self.domain.analytics_config.vpin_volume_bucket,
                                self.domain.analytics_config.vpin_max_buckets as usize,
                            )
                        })
                        .on_trade(buy_vol, sell_vol);

                    // Feed Kyle's Lambda with signed volume and price change
                    let prev_price = self
                        .domain
                        .analytics
                        .get(&symbol)
                        .map(|a| a.snapshot().last_price)
                        .unwrap_or(trade.price);
                    let signed_vol = if buy_vol > 0 { trade.size } else { -trade.size };
                    let price_change = if self.checkpoint_control.is_some() {
                        trade.price.checked_sub(prev_price).ok_or_else(|| {
                            RuntimeError::Config("checkpoint price change overflow".into())
                        })?
                    } else {
                        trade.price - prev_price
                    };
                    self.domain
                        .kyle_lambda_trackers
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            KyleLambdaTracker::new(
                                self.domain.analytics_config.kyle_lambda_max_len as usize,
                            )
                        })
                        .on_trade(signed_vol, price_change);

                    // Feed CVD enhancements with per-trade delta
                    let net_delta = buy_vol - sell_vol;
                    self.domain
                        .cvd_enhancements
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            CvdEnhancements::new(self.domain.analytics_config.cvd_max_len as usize)
                        })
                        .on_bar(net_delta, trade.size, trade.price);

                    // Feed pattern detector (compute cumulative delta from prior state)
                    let prior_cumulative_delta = self
                        .domain
                        .analytics
                        .get(&symbol)
                        .map(|a| a.snapshot().cumulative_delta)
                        .unwrap_or(0);
                    let new_cumulative_delta = if self.checkpoint_control.is_some() {
                        prior_cumulative_delta
                            .checked_add(net_delta)
                            .ok_or_else(|| {
                                RuntimeError::Config("checkpoint cumulative delta overflow".into())
                            })?
                    } else {
                        prior_cumulative_delta + net_delta
                    };
                    let pd = self
                        .domain
                        .pattern_detectors
                        .entry(symbol.clone())
                        .or_default();
                    if self.checkpoint_control.is_some() {
                        pd.try_on_trade_replay(
                            trade.price,
                            trade.size,
                            trade.ts_exchange_ns,
                            new_cumulative_delta,
                        )
                        .map_err(|e| RuntimeError::Config(e.to_string()))?;
                    } else {
                        pd.on_trade(
                            trade.price,
                            trade.size,
                            trade.aggressor_side,
                            trade.ts_exchange_ns,
                            new_cumulative_delta,
                            buy_vol,
                            sell_vol,
                        );
                    }

                    // Volatility estimator: per-trade OHLC
                    let prev_price_vol = self
                        .domain
                        .analytics
                        .get(&symbol)
                        .map(|a| a.snapshot().last_price)
                        .unwrap_or(trade.price);
                    let vol_est = self
                        .domain
                        .volatility_estimators
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            VolatilityEstimator::new(
                                self.domain.analytics_config.vol_estimator_max_len as usize,
                            )
                        });
                    let high = trade.price.max(prev_price_vol) as f64;
                    let low = trade.price.min(prev_price_vol) as f64;
                    let close = trade.price as f64;
                    let open = prev_price_vol as f64;
                    vol_est.on_bar(open, high, low, close);

                    // Microstructure noise
                    self.domain
                        .noise_trackers
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            MicrostructureNoise::new(
                                self.domain.analytics_config.noise_max_len as usize,
                            )
                        })
                        .on_trade(trade.price, trade.size);

                    // Hasbrouck VAR
                    let ret = (trade.price as f64 / prev_price_vol.max(1) as f64).ln();
                    let signed_vol_f = if buy_vol > 0 {
                        trade.size as f64
                    } else {
                        -(trade.size as f64)
                    };
                    self.domain
                        .hasbrouck_vars
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            HasbrouckVAR::new(
                                self.domain.analytics_config.hasbrouck_max_len as usize,
                            )
                        })
                        .on_trade(ret, signed_vol_f);

                    // Almgren-Chriss
                    let pc = if self.checkpoint_control.is_some() {
                        trade.price.checked_sub(prev_price_vol).ok_or_else(|| {
                            RuntimeError::Config("checkpoint price change overflow".into())
                        })?
                    } else {
                        trade.price - prev_price_vol
                    } as f64;
                    self.domain
                        .almgren_chriss
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            AlmgrenChriss::new(
                                self.domain.analytics_config.almgren_chriss_max_len as usize,
                            )
                        })
                        .on_trade(pc, signed_vol_f);

                    // ACD model (trade duration)
                    let prev_ts_acd = self.domain.prev_trade_ts.get(&symbol).copied().unwrap_or(0);
                    self.domain
                        .acd_models
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            ACDModel::new(self.domain.analytics_config.acd_max_len as usize)
                        })
                        .on_trade(trade.ts_exchange_ns, prev_ts_acd);
                    self.domain
                        .prev_trade_ts
                        .insert(symbol.clone(), trade.ts_exchange_ns);

                    // Volatility signature
                    self.domain
                        .vol_signature_trackers
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            VolatilitySignature::new(
                                self.domain.analytics_config.vol_signature_max_len as usize,
                            )
                        })
                        .on_return(ret);

                    // Agent-type identification
                    let cr = self
                        .domain
                        .event_trackers
                        .get(&symbol)
                        .map(|et| {
                            et.cancel_rate_per_sec(
                                self.domain.analytics_config.cancel_arrival_window_ns,
                            )
                            .0
                        })
                        .unwrap_or(0.0);
                    let ar = self
                        .domain
                        .event_trackers
                        .get(&symbol)
                        .map(|et| {
                            et.arrival_rate_per_sec(
                                self.domain.analytics_config.cancel_arrival_window_ns,
                            )
                            .0
                        })
                        .unwrap_or(0.0);
                    self.domain
                        .agent_type_detectors
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            AgentTypeDetector::new(
                                self.domain.analytics_config.agent_max_len as usize,
                            )
                        })
                        .on_event(trade.size, cr, ar);

                    // Institutional flow (large trades only)
                    if trade.size > self.domain.analytics_config.institutional_trade_threshold {
                        let is_buy = buy_vol > sell_vol;
                        self.domain
                            .institutional_flow
                            .entry(symbol.clone())
                            .or_insert_with(|| {
                                InstitutionalFlowTracker::new(
                                    self.domain.analytics_config.institutional_max_len as usize,
                                )
                            })
                            .on_trade(trade.size, is_buy);
                    }

                    // Feed resiliency tracker with pre-trade depth
                    let bid_depth: i64 = snapshot.bids.iter().map(|l| l.size).sum();
                    let ask_depth: i64 = snapshot.asks.iter().map(|l| l.size).sum();
                    self.domain
                        .resiliency_trackers
                        .entry(symbol.clone())
                        .or_insert_with(|| {
                            ResiliencyTracker::new(
                                self.domain.analytics_config.resiliency_max_len as usize,
                            )
                        })
                        .on_trade_pre(bid_depth, ask_depth);
                }
                #[cfg(feature = "tickbar")]
                let tickbar_ns = self.domain.tickbar_interval_ns;
                let acc = match self.domain.analytics.entry(symbol.clone()) {
                    std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::hash_map::Entry::Vacant(entry) => {
                        #[cfg(feature = "tickbar")]
                        let mut new_acc = if let Some(ns) = tickbar_ns {
                            AnalyticsAccumulator::with_tickbar(ns)
                        } else {
                            AnalyticsAccumulator::default()
                        };
                        #[cfg(not(feature = "tickbar"))]
                        let new_acc = AnalyticsAccumulator::default();
                        #[cfg(feature = "tickbar")]
                        if tickbar_ns.is_some() {
                            if let Some(control) = &self.checkpoint_control {
                                new_acc
                                    .enable_tickbar_state_retention(
                                        control
                                            .accumulator_limits()
                                            .map_err(|e| RuntimeError::Config(e.to_string()))?,
                                    )
                                    .map_err(|e| RuntimeError::Config(e.to_string()))?;
                            }
                        }
                        entry.insert(new_acc)
                    }
                };
                if self.checkpoint_control.is_some() {
                    acc.try_on_trade_checkpointed(&trade)
                        .map_err(|e| RuntimeError::Config(e.to_string()))?;
                } else {
                    acc.on_trade(&trade);
                }
                let snap = acc.snapshot();
                let signal = self.evaluate_consumer_signal(&symbol, &snap, quality_flags)?;
                self.cache_signal_explanation(&symbol, Some(&signal));
                self.domain.latest_signals.insert(symbol.clone(), signal);

                // Spread decomposition
                if let Some(st) = self.domain.spread_trackers.get(&symbol) {
                    let eff = st.last_effective_spread_bps() as f64;
                    let real = st.realised_spread_bps(10) as f64;
                    if eff > 0.0 || real > 0.0 {
                        let quoted = if let Some(book_state) = self.domain.books.get(&symbol) {
                            let bs = book_state.snapshot(&symbol);
                            let bid = bs.bids.first().map(|l| l.price).unwrap_or(0);
                            let ask = bs.asks.first().map(|l| l.price).unwrap_or(0);
                            if bid > 0 && ask > 0 {
                                compute_effective_spread_bps(ask, bid) as f64
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };
                        self.domain
                            .spread_decomps
                            .entry(symbol.clone())
                            .or_insert_with(|| {
                                SpreadDecomposition::new(
                                    self.domain.analytics_config.spread_decomp_max_len as usize,
                                )
                            })
                            .on_spread(eff, real, quoted);
                    }
                }

                // Regime detector
                let vpin_s = self.domain.vpin_trackers.get(&symbol).map(|v| v.snapshot());
                let vol_s = self
                    .domain
                    .volatility_estimators
                    .get(&symbol)
                    .map(|v| v.snapshot());
                let spread_val = self
                    .domain
                    .spread_trackers
                    .get(&symbol)
                    .map(|s| s.last_effective_spread_bps() as f64)
                    .unwrap_or(0.0);
                let vol_val = vol_s.map(|v| v.classic_rv).unwrap_or(0.0);
                let vpin_val = vpin_s.map(|v| v.vpin).unwrap_or(0.0);
                self.domain
                    .regime_detectors
                    .entry(symbol.clone())
                    .or_insert_with(|| {
                        RegimeDetector::new(self.domain.analytics_config.regime_max_len as usize)
                    })
                    .on_metrics(spread_val, vol_val, vpin_val);

                self.domain.processed_events += 1;
                if persist_to_wal {
                    self.persist_normalized_event(
                        NormalizedMarketDataRecordInput::trade_with_quality(
                            trade,
                            quality_flags.bits(),
                        ),
                    )?;
                }
            }
        }

        Ok(())
    }

    fn persist_normalized_event(
        &mut self,
        input: NormalizedMarketDataRecordInput,
    ) -> Result<(), RuntimeError> {
        let Some(persistence) = self.market_data_persistence.as_mut() else {
            return Ok(());
        };
        if persistence.memory_only {
            return Ok(());
        }
        if let Err(error) = persistence.producer.try_append_normalized_owned(input) {
            persistence.rejected_records = persistence.rejected_records.saturating_add(1);
            persistence.last_error = Some(error.to_string());
            return match persistence.failure_action {
                MarketDataPersistenceFailureAction::MarkDegraded
                | MarketDataPersistenceFailureAction::StopTrading => Ok(()),
                MarketDataPersistenceFailureAction::MemoryOnly => {
                    persistence.memory_only = true;
                    Ok(())
                }
                MarketDataPersistenceFailureAction::StopMarketData => Err(RuntimeError::Io(
                    format!("market-data persistence stopped event processing: {error}"),
                )),
                MarketDataPersistenceFailureAction::FailProcess => Err(RuntimeError::Io(format!(
                    "market-data persistence fail-closed policy triggered: {error}"
                ))),
                _ => Err(RuntimeError::Io(format!(
                    "unknown market-data persistence failure action triggered: {error}"
                ))),
            };
        }
        Ok(())
    }

    fn cache_signal_explanation(&mut self, symbol: &SymbolId, emitted: Option<&SignalSnapshot>) {
        let scope = self
            .consumer_gates
            .as_ref()
            .and_then(|g| g.get(symbol))
            .cloned();
        let _admission = if self.consumer_gates.is_some() {
            match scope.as_ref().and_then(|scope| {
                self.signal_stamps.get(symbol).and_then(|stamp| {
                    scope
                        .admit_stamp(stamp, of_readiness::ReadinessAction::Signal)
                        .ok()
                })
            }) {
                Some(admission) => Some(admission),
                None => {
                    self.domain.latest_signal_explanations.remove(symbol);
                    return;
                }
            }
        } else {
            None
        };
        let explanation = match emitted {
            Some(snapshot) if snapshot.state == SignalState::Blocked => Some(
                SignalExplanation::from_snapshot(snapshot, SignalReasonCode::QualityBlocked),
            ),
            _ => self.domain.signal_module.latest_explanation(),
        };

        match explanation {
            Some(explanation) => {
                self.domain
                    .latest_signal_explanations
                    .insert(symbol.clone(), explanation.to_json());
            }
            None => {
                self.domain.latest_signal_explanations.remove(symbol);
            }
        }
    }

    fn audit_event(&self, event: &str, details_json: &str) -> Result<(), RuntimeError> {
        if let Some(audit) = &self.audit {
            audit.append(event, details_json)?;
        }
        Ok(())
    }

    fn update_health_state(&mut self, quality_flags: DataQualityFlags) {
        self.last_quality_flags_bits = quality_flags.bits();
        if self.started
            && quality_flags.bits() != 0
            && matches!(
                self.readiness,
                RuntimeReadiness::Synchronizing | RuntimeReadiness::MarketDataReady
            )
        {
            self.readiness = RuntimeReadiness::Degraded;
        }
        let adapter_health = self.adapter.health();
        if !adapter_health.connected || adapter_health.degraded {
            self.revoke_consumer_scopes();
        }
        let persistence_health = self.market_data_persistence_health();
        let fingerprint = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.started,
            self.readiness.id(),
            adapter_health.connected,
            adapter_health.degraded,
            self.last_quality_flags_bits,
            adapter_health.last_error.as_deref().unwrap_or(""),
            adapter_health.protocol_info.as_deref().unwrap_or(""),
            self.backpressure_dropped_events,
            self.circuit_breaker.is_open_at(self.clock.now_ns()),
            self.circuit_breaker.consecutive_failures,
            self.circuit_breaker.opened_count,
            persistence_health.enabled,
            persistence_health.degraded,
            persistence_health.dropped_records,
            persistence_health.last_error.as_deref().unwrap_or("")
        );
        if fingerprint != self.last_health_fingerprint {
            self.health_seq = self.health_seq.saturating_add(1);
            self.last_health_fingerprint = fingerprint;
        }
    }
}

fn hash_symbol(hasher: &mut RuntimeStateHasher, symbol: &SymbolId) {
    hasher.string(&symbol.venue);
    hasher.string(&symbol.symbol);
}

fn hash_sequence_map(hasher: &mut RuntimeStateHasher, values: &HashMap<SymbolId, u64>) {
    let mut entries = values.iter().collect::<Vec<_>>();
    entries.sort_by(|(left, _), (right, _)| {
        left.venue
            .cmp(&right.venue)
            .then_with(|| left.symbol.cmp(&right.symbol))
    });
    hasher.u64(entries.len() as u64);
    for (symbol, sequence) in entries {
        hash_symbol(hasher, symbol);
        hasher.u64(*sequence);
    }
}

fn hash_optional_book(
    hasher: &mut RuntimeStateHasher,
    book: Option<&BookState>,
    symbol: &SymbolId,
) {
    match book {
        Some(book) => {
            hasher.bool(true);
            let snapshot = book.snapshot(symbol);
            hasher.u64(snapshot.bids.len() as u64);
            for level in snapshot.bids {
                hasher.u64(level.level as u64);
                hasher.i64(level.price);
                hasher.i64(level.size);
            }
            hasher.u64(snapshot.asks.len() as u64);
            for level in snapshot.asks {
                hasher.u64(level.level as u64);
                hasher.i64(level.price);
                hasher.i64(level.size);
            }
            hasher.u64(snapshot.last_sequence);
            hasher.u64(snapshot.ts_exchange_ns);
            hasher.u64(snapshot.ts_recv_ns);
        }
        None => hasher.bool(false),
    }
}

fn hash_optional_analytics(
    hasher: &mut RuntimeStateHasher,
    analytics: Option<&AnalyticsAccumulator>,
) {
    match analytics {
        Some(analytics) => {
            hasher.bool(true);
            let snapshot = analytics.snapshot();
            hasher.i64(snapshot.delta);
            hasher.i64(snapshot.cumulative_delta);
            hasher.i64(snapshot.buy_volume);
            hasher.i64(snapshot.sell_volume);
            hasher.i64(snapshot.last_price);
            hasher.i64(snapshot.point_of_control);
            hasher.i64(snapshot.value_area_low);
            hasher.i64(snapshot.value_area_high);

            let derived = analytics.derived_snapshot();
            hasher.i64(derived.total_volume);
            hasher.u64(derived.trade_count);
            hasher.i64(derived.vwap);
            hasher.i64(derived.average_trade_size);
            hasher.i64(derived.imbalance_bps);

            let session = analytics.session_candle_snapshot();
            hasher.i64(session.open);
            hasher.i64(session.high);
            hasher.i64(session.low);
            hasher.i64(session.close);
            hasher.u64(session.trade_count);
            hasher.u64(session.first_ts_exchange_ns);
            hasher.u64(session.last_ts_exchange_ns);
        }
        None => hasher.bool(false),
    }
}

fn hash_optional_signal(hasher: &mut RuntimeStateHasher, signal: Option<&SignalSnapshot>) {
    match signal {
        Some(signal) => {
            hasher.bool(true);
            hasher.string(signal.module_id);
            hasher.u32(match signal.state {
                SignalState::Neutral => 0,
                SignalState::LongBias => 1,
                SignalState::ShortBias => 2,
                SignalState::Blocked => 3,
            });
            hasher.u64(u64::from(signal.confidence_bps));
            hasher.u32(signal.quality_flags);
            hasher.string(&signal.reason);
        }
        None => hasher.bool(false),
    }
}

fn hash_event(hasher: &mut RuntimeStateHasher, event: &RawEvent) {
    match event {
        RawEvent::Trade(trade) => {
            hasher.tag(b"trade");
            hash_symbol(hasher, &trade.symbol);
            hasher.i64(trade.price);
            hasher.i64(trade.size);
            hasher.u32(match trade.aggressor_side {
                Side::Bid => 0,
                Side::Ask => 1,
            });
            hasher.u64(trade.sequence);
            hasher.u64(trade.ts_exchange_ns);
            hasher.u64(trade.ts_recv_ns);
        }
        RawEvent::Book(book) => {
            hasher.tag(b"book");
            hash_symbol(hasher, &book.symbol);
            hasher.u32(match book.side {
                Side::Bid => 0,
                Side::Ask => 1,
            });
            hasher.u32(book.level as u32);
            hasher.i64(book.price);
            hasher.i64(book.size);
            hasher.u32(match book.action {
                BookAction::Upsert => 0,
                BookAction::Delete => 1,
            });
            hasher.u64(book.sequence);
            hasher.u64(book.ts_exchange_ns);
            hasher.u64(book.ts_recv_ns);
        }
    }
}

/// Builds the default runtime engine using configured provider and signal module.
pub fn build_default_engine(cfg: EngineConfig) -> Result<DefaultEngine, RuntimeError> {
    validate_startup_config(&cfg)?;
    let signal_threshold = cfg.signal_threshold;
    let persistence = if cfg.enable_persistence {
        Some(
            RollingStore::new(&cfg.data_root)
                .map_err(|e| RuntimeError::Io(format!("{e:?}")))?
                .with_retention(Some(RetentionPolicy {
                    max_total_bytes: cfg.data_retention_max_bytes,
                    max_age_secs: cfg.data_retention_max_age_secs,
                })),
        )
    } else {
        None
    };

    let audit = Some(AuditLog::new(
        &cfg.audit_log_path,
        cfg.audit_max_bytes,
        cfg.audit_max_files,
        cfg.audit_redact_tokens.clone(),
    )?);

    let adapter = create_adapter(&cfg.adapter).map_err(|e| RuntimeError::Adapter(e.to_string()))?;
    Ok(Engine::new(
        cfg,
        adapter,
        of_signals::DeltaMomentumSignal::new(signal_threshold),
    )
    .with_persistence(persistence)
    .with_audit(audit))
}
