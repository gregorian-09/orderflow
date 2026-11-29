//! Bounded ingress, native admission and round-robin work scheduling.
//!
//! Key declarations and helpers are `numeric`, `apply`. The file is grouped under
//! `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
use of_core::{BookAction, Side};
use std::panic::{catch_unwind, AssertUnwindSafe};

impl<S: NativeCheckpointSignal> IsolatedRuntime<S> {
    /// Routes borrowed normalized input only within the explicitly identified
    /// partition. The host must retain true source/partition provenance from its
    /// transport; venue/symbol alone cannot establish that provenance. Unknown
    /// instruments reject without allocating a queue or an event-derived label.
    ///
    /// # Errors
    /// Returns exact-scope enqueue errors or rejects an unknown instrument/parent.
    pub fn enqueue_partition(
        &mut self,
        partition: &IsolationPartition,
        event: &RawEvent,
        quality: DataQualityFlags,
    ) -> Result<(), IsolationError> {
        self.owns(&partition.context)?;
        self.partitions
            .get(partition.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        let symbol = match event {
            RawEvent::Book(book) => &book.symbol,
            RawEvent::Trade(trade) => &trade.symbol,
        };
        let slot = self
            .scopes
            .iter()
            .position(|scope| scope.partition == partition.slot && &scope.symbol == symbol)
            .ok_or(IsolationError::InvalidEvent)?;
        let handle = IsolationScope {
            slot,
            context: Arc::clone(&self.context),
        };
        self.enqueue(&handle, event, quality)
    }

    /// Returns source reservations and aggregate retained descendant work.
    ///
    /// # Errors
    /// Rejects a foreign source. Snapshot work is bounded by registered scopes.
    pub fn source_snapshot(
        &self,
        handle: &IsolationSource,
    ) -> Result<IsolationGroupSnapshot, IsolationError> {
        self.owns(&handle.context)?;
        let group = self
            .sources
            .get(handle.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        Ok(self.group_snapshot(group, |s| {
            self.partitions[s.partition].source == handle.slot
        }))
    }
    /// Returns partition reservations and retained instrument work.
    ///
    /// # Errors
    /// Rejects a foreign partition.
    pub fn partition_snapshot(
        &self,
        handle: &IsolationPartition,
    ) -> Result<IsolationGroupSnapshot, IsolationError> {
        self.owns(&handle.context)?;
        let partition = self
            .partitions
            .get(handle.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        Ok(self.group_snapshot(&partition.group, |s| s.partition == handle.slot))
    }
    fn group_snapshot(
        &self,
        group: &Group,
        matches: impl Fn(&Scope<S>) -> bool,
    ) -> IsolationGroupSnapshot {
        let mut snapshot = IsolationGroupSnapshot {
            state: if group.paused {
                IsolationState::Paused
            } else {
                IsolationState::Running
            },
            budget: group.budget,
            reserved: group.reserved,
            queued: 0,
            running_scopes: 0,
            paused_scopes: 0,
            drain_work: group.work_used,
        };
        for scope in self.scopes.iter().filter(|s| matches(s)) {
            snapshot.queued += scope.queue.len();
            if scope.state == IsolationState::Running {
                snapshot.running_scopes += 1;
            } else {
                snapshot.paused_scopes += 1;
            }
        }
        snapshot
    }
    /// Freezes registration and starts native resource admission. All consumer
    /// scopes are revoked; hosts subsequently publish fresh recovery evidence.
    /// No transport, persistence or clock callback runs during this operation.
    ///
    /// # Errors
    /// Rejects an empty or already started topology without changing it.
    pub fn start(&mut self) -> Result<(), IsolationError> {
        if self.started {
            return Err(IsolationError::Started);
        }
        if self.scopes.is_empty() {
            return Err(IsolationError::Configuration);
        }
        for scope in &mut self.scopes {
            let _ = scope.gate.revoke();
            scope.engine.started = true;
            scope.engine.consumer_gate_configuration_locked = true;
            scope.engine.readiness = RuntimeReadiness::Synchronizing;
        }
        self.started = true;
        Ok(())
    }

    /// Offers one borrowed normalized event to its exact registered instrument.
    /// Queues store only fixed-size scalar records, never incoming string capacity.
    /// Identity mistakes reject without closing the correctly bound instrument.
    /// Queue overflow, invalid quality or numeric input closes only this scope
    /// and discards its pending records; accepted input is not native state yet.
    /// Default prices lie within ±1,000,000,000 and sizes within 0..=1,000,000;
    /// [`IsolationScopeLimits::with_numeric_limits`] selects explicit instrument
    /// scales. Sequences are nonzero and exchange times fit signed nanoseconds.
    /// Offered sequence watermarks include rejected input; later recovery must
    /// cover those observations. An offer while staging makes the plan stale.
    ///
    /// # Errors
    /// Rejects unstarted/foreign/paused scopes, identity mismatch, invalid input
    /// or exhausted queue capacity. Peers and their reservations remain unchanged.
    pub fn enqueue(
        &mut self,
        handle: &IsolationScope,
        event: &RawEvent,
        quality: DataQualityFlags,
    ) -> Result<(), IsolationError> {
        self.scope(handle)?;
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        let symbol = match event {
            RawEvent::Book(b) => &b.symbol,
            RawEvent::Trade(t) => &t.symbol,
        };
        if symbol != &self.scopes[handle.slot].symbol {
            return Err(IsolationError::InvalidEvent);
        }
        let scope = &mut self.scopes[handle.slot];
        scope.observations = scope.observations.saturating_add(1);
        match event {
            RawEvent::Book(book) => scope.observed_book = scope.observed_book.max(book.sequence),
            RawEvent::Trade(trade) => {
                scope.observed_trade = scope.observed_trade.max(trade.sequence)
            }
        }
        if scope.observations == u64::MAX {
            scope.discarded = scope.discarded.saturating_add(1);
            scope.last_error = Some(IsolationError::Capacity);
            self.close_scope(handle.slot);
            return Err(IsolationError::Capacity);
        }
        if !self.parent_open(handle.slot)
            || self.scopes[handle.slot].state == IsolationState::Paused
        {
            self.scopes[handle.slot].discarded =
                self.scopes[handle.slot].discarded.saturating_add(1);
            return Err(IsolationError::Paused);
        }
        let valid = match event {
            RawEvent::Book(b) => numeric(
                b.price,
                b.size,
                b.sequence,
                b.ts_exchange_ns,
                self.scopes[handle.slot].limits,
            ),
            RawEvent::Trade(t) => numeric(
                t.price,
                t.size,
                t.sequence,
                t.ts_exchange_ns,
                self.scopes[handle.slot].limits,
            ),
        };
        let error = if quality.bits() != 0 || !valid {
            Some(IsolationError::InvalidEvent)
        } else if self.scopes[handle.slot].queue.len() == self.scopes[handle.slot].limits.queue {
            Some(IsolationError::Capacity)
        } else {
            None
        };
        if let Some(error) = error {
            self.scopes[handle.slot].last_error = Some(error);
            self.scopes[handle.slot].discarded =
                self.scopes[handle.slot].discarded.saturating_add(1);
            self.close_scope(handle.slot);
            return Err(error);
        }
        self.scopes[handle.slot]
            .queue
            .push_back(QueuedEvent::from_event(event));
        Ok(())
    }

    /// Processes at most `max_work` records under root/source/partition quotas.
    /// Each eligible instrument receives one record per turn; the cursor persists
    /// across calls. Idle scans are bounded by the frozen instrument count.
    /// Arithmetic failures and host-clock panics close their own instrument;
    /// remaining eligible peers continue in the same call. No input is retried.
    ///
    /// # Errors
    /// Rejects an unstarted runtime or work bounds above 1,000,000. Zero is a no-op.
    pub fn drain(&mut self, max_work: usize) -> Result<IsolationDrainReport, IsolationError> {
        if !self.started {
            return Err(IsolationError::NotStarted);
        }
        if max_work > 1_000_000 {
            return Err(IsolationError::Configuration);
        }
        for source in &mut self.sources {
            source.work_used = 0;
        }
        for partition in &mut self.partitions {
            partition.group.work_used = 0;
        }
        for scope in &mut self.scopes {
            scope.drain_work = 0;
        }
        let mut report = IsolationDrainReport::default();
        let mut idle = 0;
        while report.attempted < max_work.min(self.budget.work) && idle < self.scopes.len() {
            let slot = self.cursor;
            self.cursor = (self.cursor + 1) % self.scopes.len();
            let partition = self.scopes[slot].partition;
            let source = self.partitions[partition].source;
            if !self.parent_open(slot)
                || self.scopes[slot].state == IsolationState::Paused
                || self.scopes[slot].queue.is_empty()
                || self.scopes[slot].drain_work == self.scopes[slot].limits.drain_work
                || self.sources[source].work_used == self.sources[source].budget.work
                || self.partitions[partition].group.work_used
                    == self.partitions[partition].group.budget.work
            {
                idle += 1;
                continue;
            }
            idle = 0;
            report.attempted += 1;
            self.sources[source].work_used += 1;
            self.partitions[partition].group.work_used += 1;
            let scope = &mut self.scopes[slot];
            scope.drain_work += 1;
            let event = scope
                .queue
                .pop_front()
                .expect("nonempty queue checked above");
            let failure = match catch_unwind(AssertUnwindSafe(|| apply(scope, event))) {
                Ok(Ok(())) => None,
                Ok(Err(error)) => Some(error),
                Err(_) => Some(IsolationError::NativeFailure),
            };
            if let Some(error) = failure {
                scope.last_error = Some(error);
                scope.discarded = scope.discarded.saturating_add(1);
                self.close_scope(slot);
                report.paused += 1;
            } else {
                scope.epoch_events += 1;
                scope.applied = scope.applied.saturating_add(1);
                report.applied += 1;
            }
        }
        Ok(report)
    }

    /// Returns fixed-cardinality counters for one instrument, including paused work.
    ///
    /// # Errors
    /// Rejects a foreign handle.
    pub fn scope_snapshot(
        &self,
        handle: &IsolationScope,
    ) -> Result<IsolationScopeSnapshot, IsolationError> {
        let s = self.scope(handle)?;
        Ok(IsolationScopeSnapshot {
            state: s.state,
            queued: s.queue.len(),
            epoch_events: s.epoch_events,
            drain_work: s.drain_work,
            applied: s.applied,
            discarded: s.discarded,
            pauses: s.pauses,
            observed_book_sequence: s.observed_book,
            observed_trade_sequence: s.observed_trade,
            last_error: s.last_error,
        })
    }
    /// Returns native analytics for diagnostics, including the last closed prefix.
    /// This value does not authorize consumer actions.
    ///
    /// # Errors
    /// Rejects a foreign handle.
    pub fn analytics_snapshot(
        &self,
        handle: &IsolationScope,
    ) -> Result<Option<AnalyticsSnapshot>, IsolationError> {
        let s = self.scope(handle)?;
        Ok(s.engine.analytics_snapshot(&s.symbol))
    }
    /// Returns a bounded native book copy for diagnostics, without granting readiness.
    ///
    /// # Errors
    /// Rejects a foreign handle.
    pub fn book_snapshot(
        &self,
        handle: &IsolationScope,
    ) -> Result<Option<BookSnapshot>, IsolationError> {
        let s = self.scope(handle)?;
        Ok(s.engine.book_snapshot(&s.symbol))
    }
    /// Returns a signal only under fresh current scoped evidence and a cached
    /// stamp produced after that evidence. Resource-paused parents/children reject.
    ///
    /// # Errors
    /// Rejects foreign/paused scopes, stale admission, missing output or host-clock
    /// panic. A caught callback panic revokes only this consumer scope.
    pub fn signal_snapshot(
        &self,
        handle: &IsolationScope,
    ) -> Result<ReadinessSignalSnapshot, IsolationError> {
        let s = self.scope(handle)?;
        if !self.started || !self.parent_open(handle.slot) || s.state == IsolationState::Paused {
            return Err(IsolationError::NotReady);
        }
        match catch_unwind(AssertUnwindSafe(|| {
            s.engine.readiness_signal_snapshot(&s.symbol)
        })) {
            Ok(Ok(signal)) => Ok(signal),
            Ok(Err(_)) => Err(IsolationError::NotReady),
            Err(_) => {
                let _ = s.gate.revoke();
                Err(IsolationError::NotReady)
            }
        }
    }
}

pub(super) fn numeric(
    price: i64,
    size: i64,
    sequence: u64,
    time: u64,
    limits: IsolationScopeLimits,
) -> bool {
    (-limits.max_price..=limits.max_price).contains(&price)
        && (0..=limits.max_size).contains(&size)
        && sequence != 0
        && time <= i64::MAX as u64
}
fn apply<S: NativeCheckpointSignal>(
    scope: &mut Scope<S>,
    queued: QueuedEvent,
) -> Result<(), IsolationError> {
    if scope.epoch_events == scope.limits.epoch_work {
        return Err(IsolationError::Capacity);
    }
    let event = queued.into_event(scope.symbol.clone());
    match &event {
        RawEvent::Book(book) => {
            if let Some(state) = scope.engine.domain.books.get(&scope.symbol) {
                let side = if book.side == Side::Bid {
                    &state.bids
                } else {
                    &state.asks
                };
                if book.action == BookAction::Upsert
                    && !side.contains_key(&book.level)
                    && state.bids.len() + state.asks.len() == scope.limits.book
                {
                    return Err(IsolationError::Capacity);
                }
            }
        }
        RawEvent::Trade(trade) => {
            if let Some(acc) = scope.engine.domain.analytics.get(&scope.symbol) {
                if !acc.contains_profile_price(trade.price)
                    && acc.profile_level_count() == scope.limits.profile
                {
                    return Err(IsolationError::Capacity);
                }
                if let Some(interval) = scope.limits.tickbar_ns {
                    let last = acc.session_candle_snapshot().last_ts_exchange_ns;
                    if trade.ts_exchange_ns < last
                        || trade.ts_exchange_ns / interval as u64 > last / interval as u64 + 64
                    {
                        return Err(IsolationError::Capacity);
                    }
                }
            }
        }
    }
    let result = scope.engine.ingest_external_event(
        event,
        DataQualityFlags::NONE,
        scope.limits.sequences == IsolationSequencePolicy::SourceValidated,
    );
    if result.is_err() || scope.engine.last_quality_flags_bits != 0 {
        return Err(IsolationError::NativeFailure);
    }
    Ok(())
}
