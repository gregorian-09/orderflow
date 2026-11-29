//! Explicit book-only snapshot recovery with fresh native analytics and models.
//!
//! Key declarations and helpers are `IsolationSnapshotResetBoundary`, `IsolationSnapshotResetPlan`,
//! `IsolationSnapshotResetReport`, `validate_image`. The file is grouped under
//! `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;

/// Explicit acknowledgement of an analytics reset at a trusted snapshot boundary.
/// Native book coverage comes from `BookSnapshot::last_sequence`. Trade coverage
/// acknowledges discarding history through a separate native trade sequence;
/// the WAL anchor belongs to the coordinated normalized journal, not the venue
/// sequence domain. This value authenticates no source and opens no permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsolationSnapshotResetBoundary {
    wal: MarketDataWalSequence,
    trades: u64,
}
impl IsolationSnapshotResetBoundary {
    /// Acknowledges discarded trade history and a trusted journal snapshot anchor.
    /// Zero trade coverage is appropriate only when no higher trade was observed.
    ///
    /// # Errors
    /// Rejects the exhausted WAL sequence, which cannot be continued.
    pub fn new(
        wal_anchor: MarketDataWalSequence,
        trade_history_reset_through: u64,
    ) -> Result<Self, IsolationError> {
        if wal_anchor.0 == u64::MAX {
            return Err(IsolationError::Restore(RuntimeRestoreError::WalAnchor));
        }
        Ok(Self {
            wal: wal_anchor,
            trades: trade_history_reset_through,
        })
    }
    /// Returns the trusted normalized journal boundary represented by the snapshot.
    pub const fn wal_sequence(self) -> MarketDataWalSequence {
        self.wal
    }
    /// Returns the acknowledged discarded native trade-history boundary.
    pub const fn trade_history_reset_through(self) -> u64 {
        self.trades
    }
}

/// Independently staged book replacement with deliberately reset native analytics.
/// Original configuration, admission, clocks and live resources are not copied
/// from the snapshot. Dropping a plan has no effect on its paused instrument.
pub struct IsolationSnapshotResetPlan<S: NativeCheckpointSignal> {
    inner: IsolationRestorePlan<S>,
    snapshot_sequence: u64,
    trade_reset_through: u64,
    discarded_analytics_trades: u64,
    levels: usize,
}
impl<S: NativeCheckpointSignal> std::fmt::Debug for IsolationSnapshotResetPlan<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IsolationSnapshotResetPlan")
            .field("native", &self.inner)
            .field("snapshot_sequence", &self.snapshot_sequence)
            .field("trade_reset_through", &self.trade_reset_through)
            .field(
                "discarded_analytics_trades",
                &self.discarded_analytics_trades,
            )
            .finish_non_exhaustive()
    }
}

/// Published snapshot-reset coverage. Analytics begin at the snapshot baseline;
/// post-snapshot replay is reported separately and never restores admission stamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct IsolationSnapshotResetReport {
    /// Complete native publication and post-snapshot replay counts.
    pub native: RuntimeRestoreReport,
    /// Native book boundary represented by the initial snapshot image.
    pub snapshot_sequence: u64,
    /// Explicitly acknowledged discarded native trade-history boundary.
    pub trade_history_reset_through: u64,
    /// Prior accumulator trades discarded by this complete analytics reset.
    pub discarded_analytics_trades: u64,
    /// Total bid and ask levels loaded from the initial snapshot image.
    pub snapshot_levels: usize,
}

impl<S: NativeCheckpointSignal> IsolatedRuntime<S> {
    /// Stages an explicit book-only snapshot baseline and bounded post-snapshot replay.
    ///
    /// The host must derive the complete image and coverage from the actual pinned
    /// source owner. Every accumulator, auxiliary owner, cached output and model
    /// observation is reset; exact native model parameters are retained. This
    /// deliberately discards analytics history rather than presenting a book-only
    /// snapshot as complete trade recovery. Use `prepare_scope_restore` to preserve
    /// complete history instead. Source readiness and permission remain closed.
    ///
    /// Preparation invokes no live adapter/clock/permission callbacks and changes
    /// no live domain, queue or admission epoch. The existing scope/parent/input
    /// fences and current numeric/configuration/shape limits apply to the complete
    /// candidate and replay. Empty books retain their actual snapshot sequence;
    /// sequence zero can bootstrap only when no higher input needs coverage.
    ///
    /// # Errors
    /// Rejects foreign/stale tickets, wrong instruments, oversized/unsorted/duplicate
    /// levels, invalid numeric state, inadequate book/trade coverage and malformed
    /// or noncontiguous replay. A returned failure preserves the paused scope.
    pub fn prepare_scope_snapshot_reset(
        &self,
        ticket: &IsolationRecoveryTicket,
        snapshot: &BookSnapshot,
        boundary: IsolationSnapshotResetBoundary,
        records: &[MarketDataWalRecord],
        target: MarketDataWalSequence,
    ) -> Result<IsolationSnapshotResetPlan<S>, IsolationError> {
        self.check_ticket(ticket)?;
        let scope = &self.scopes[ticket.slot];
        validate_image(snapshot, scope)?;
        let original = &scope.engine;
        let control = original
            .checkpoint_control
            .as_ref()
            .ok_or(IsolationError::Configuration)?;
        // Fresh construction reads only native parameters. It must not capture or
        // evaluate potentially poisoned current signal observations.
        let mut stage = Engine::new(
            original.cfg.clone(),
            native::ScopeAdapter,
            original.domain.signal_module.fresh_configured(),
        )
        .with_clock(ManualRuntimeClock::new(0));
        stage
            .configure_runtime_checkpoints(control.identity, control.limits)
            .map_err(IsolationError::Restore)?;
        stage.domain.analytics_config = original.domain.analytics_config;
        #[cfg(feature = "tickbar")]
        {
            stage.domain.tickbar_interval_ns = original.domain.tickbar_interval_ns;
        }
        stage.external.policy = original.external.policy.clone();
        stage.external.enabled = true;
        stage.ingress_policy = original.ingress_policy;
        stage.max_events_per_poll = original.max_events_per_poll;
        stage.circuit_breaker = original.circuit_breaker.clone();
        let mut book = BookState {
            last_sequence: snapshot.last_sequence,
            ts_exchange_ns: snapshot.ts_exchange_ns,
            ts_recv_ns: snapshot.ts_recv_ns,
            ..BookState::default()
        };
        for level in &snapshot.bids {
            book.bids.insert(level.level, level.clone());
        }
        for level in &snapshot.asks {
            book.asks.insert(level.level, level.clone());
        }
        stage.domain.books.insert(scope.symbol.clone(), book);
        stage
            .external
            .book_seq
            .insert(scope.symbol.clone(), snapshot.last_sequence);
        stage
            .external
            .trade_seq
            .insert(scope.symbol.clone(), boundary.trades);
        stage.started = true;
        stage
            .checkpoint_control
            .as_mut()
            .ok_or(IsolationError::Configuration)?
            .data_valid = true;
        let frame = stage
            .capture_runtime_state(boundary.wal)
            .map_err(IsolationError::Restore)?;
        let inner = self.prepare_scope_restore(ticket, &frame, records, target)?;
        Ok(IsolationSnapshotResetPlan {
            inner,
            snapshot_sequence: snapshot.last_sequence,
            trade_reset_through: boundary.trades,
            discarded_analytics_trades: original
                .domain
                .analytics
                .get(&scope.symbol)
                .map_or(0, |a| a.session_candle_snapshot().trade_count),
            levels: snapshot.bids.len() + snapshot.asks.len(),
        })
    }

    /// Atomically publishes a staged snapshot reset under the existing exact-scope
    /// recovery fences. Fresh evidence and a fresh signal remain required before
    /// consumer actions. Peer scopes and their stamped outputs remain unchanged.
    ///
    /// # Errors
    /// Rejects stale/foreign plans, closed parents and native publication failure
    /// without changing the live native domain or resource counters.
    pub fn commit_scope_snapshot_reset(
        &mut self,
        plan: IsolationSnapshotResetPlan<S>,
    ) -> Result<IsolationSnapshotResetReport, IsolationError> {
        let native = self.commit_scope_restore(plan.inner)?;
        Ok(IsolationSnapshotResetReport {
            native,
            snapshot_sequence: plan.snapshot_sequence,
            trade_history_reset_through: plan.trade_reset_through,
            discarded_analytics_trades: plan.discarded_analytics_trades,
            snapshot_levels: plan.levels,
        })
    }
}

fn validate_image<S: NativeCheckpointSignal>(
    snapshot: &BookSnapshot,
    scope: &Scope<S>,
) -> Result<(), IsolationError> {
    if snapshot.symbol != scope.symbol {
        return Err(IsolationError::InvalidEvent);
    }
    if snapshot
        .bids
        .len()
        .checked_add(snapshot.asks.len())
        .is_none_or(|n| n > scope.limits.book)
    {
        return Err(IsolationError::Capacity);
    }
    if snapshot.ts_exchange_ns > i64::MAX as u64 {
        return Err(IsolationError::InvalidEvent);
    }
    for levels in [&snapshot.bids, &snapshot.asks] {
        if levels.windows(2).any(|rows| rows[0].level >= rows[1].level)
            || levels.iter().any(|row| {
                !(-scope.limits.max_price..=scope.limits.max_price).contains(&row.price)
                    || !(0..=scope.limits.max_size).contains(&row.size)
            })
        {
            return Err(IsolationError::InvalidEvent);
        }
    }
    Ok(())
}
