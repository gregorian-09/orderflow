//! Transactional static topology registration and parent reservations.
//!
//! Key declarations and helpers are `valid_id`, `group`. The file is grouped under
//! `crates/of_runtime/src/isolation` beside `contracts`, `handles`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;

fn valid_id(id: &str) -> bool {
    !id.trim().is_empty() && id.len() <= 128
}
fn group(id: &str, budget: IsolationBudget) -> Result<Group, IsolationError> {
    if !valid_id(id) || budget.scopes == 0 {
        return Err(IsolationError::Configuration);
    }
    let mut owned = String::new();
    owned
        .try_reserve_exact(id.len())
        .map_err(|_| IsolationError::AllocationFailed)?;
    owned.push_str(id);
    Ok(Group {
        id: owned,
        budget,
        reserved: IsolationBudget::default(),
        paused: false,
        epoch: 0,
        work_used: 0,
    })
}
impl<S: NativeCheckpointSignal> IsolatedRuntime<S> {
    /// Registers a source and reserves its entire declared budget at the root.
    ///
    /// # Errors
    /// Rejects late/duplicate/invalid registration, exhausted root capacity or
    /// reservation failure without changing any existing registration.
    pub fn add_source(
        &mut self,
        id: &str,
        budget: IsolationBudget,
    ) -> Result<IsolationSource, IsolationError> {
        if self.started {
            return Err(IsolationError::Started);
        }
        if self.sources.len() >= self.max_sources {
            return Err(IsolationError::Capacity);
        }
        if self.sources.iter().any(|g| g.id == id) {
            return Err(IsolationError::Configuration);
        }
        let next = self.reserved.checked_reserve(budget, self.budget)?;
        let group = group(id, budget)?;
        self.sources
            .try_reserve(1)
            .map_err(|_| IsolationError::AllocationFailed)?;
        let slot = self.sources.len();
        self.sources.push(group);
        self.reserved = next;
        Ok(IsolationSource {
            slot,
            context: Arc::clone(&self.context),
        })
    }
    /// Registers one partition below its exact source and reserves its maxima.
    ///
    /// # Errors
    /// Rejects foreign/late/duplicate/invalid registration, parent exhaustion or
    /// allocation failure atomically. Partition IDs are unique within a source.
    pub fn add_partition(
        &mut self,
        source: &IsolationSource,
        id: &str,
        budget: IsolationBudget,
    ) -> Result<IsolationPartition, IsolationError> {
        self.owns(&source.context)?;
        if self.started {
            return Err(IsolationError::Started);
        }
        if self.partitions.len() >= self.max_partitions {
            return Err(IsolationError::Capacity);
        }
        let parent = self
            .sources
            .get(source.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        if self
            .partitions
            .iter()
            .any(|p| p.source == source.slot && p.group.id == id)
        {
            return Err(IsolationError::Configuration);
        }
        let next = parent.reserved.checked_reserve(budget, parent.budget)?;
        let group = group(id, budget)?;
        self.partitions
            .try_reserve(1)
            .map_err(|_| IsolationError::AllocationFailed)?;
        let slot = self.partitions.len();
        self.partitions.push(Partition {
            group,
            source: source.slot,
        });
        self.sources[source.slot].reserved = next;
        Ok(IsolationPartition {
            slot,
            context: Arc::clone(&self.context),
        })
    }
    /// Registers an exact instrument with independent native state and a fixed
    /// compact queue. The gate must bind this source/partition/venue/instrument.
    /// `deployment_identity` is the host-validated pinned-owner identity used by
    /// complete runtime checkpoints; it must be nonzero.
    ///
    /// # Errors
    /// Rejects mismatched/reused consumer scopes, duplicate instrument bindings,
    /// invalid native configuration, exhausted parent capacity or allocations.
    /// Existing registrations and reservations remain unchanged on failure.
    pub fn add_scope(
        &mut self,
        partition: &IsolationPartition,
        gate: ReadinessScope,
        signal: S,
        limits: IsolationScopeLimits,
        deployment_identity: [u8; 32],
    ) -> Result<IsolationScope, IsolationError> {
        self.owns(&partition.context)?;
        if self.started {
            return Err(IsolationError::Started);
        }
        let parent = self
            .partitions
            .get(partition.slot)
            .ok_or(IsolationError::ForeignHandle)?;
        let definition = gate.definition();
        if definition.source() != self.sources[parent.source].id
            || definition.partition() != parent.group.id
            || definition.venue().is_empty()
            || definition.instrument().is_empty()
            || definition.venue().len() > 256
            || definition.instrument().len() > 256
            || self.scopes.iter().any(|s| {
                s.partition == partition.slot
                    && s.symbol.venue == definition.venue()
                    && s.symbol.symbol == definition.instrument()
            })
        {
            return Err(IsolationError::Configuration);
        }
        let next = parent
            .group
            .reserved
            .checked_reserve(limits.reservation(), parent.group.budget)?;
        let symbol = SymbolId {
            venue: definition.venue().into(),
            symbol: definition.instrument().into(),
        };
        let mut queue = VecDeque::new();
        queue
            .try_reserve_exact(limits.queue)
            .map_err(|_| IsolationError::AllocationFailed)?;
        // Account actual queue capacity rather than assuming allocator rounding.
        if queue.capacity() * std::mem::size_of::<QueuedEvent>() > limits.reservation().queue_bytes
        {
            return Err(IsolationError::Capacity);
        }
        self.scopes
            .try_reserve(1)
            .map_err(|_| IsolationError::AllocationFailed)?;
        // Install the revoking gate only after every other fallible reservation.
        let engine = native::build(
            signal,
            &gate,
            &symbol,
            limits,
            deployment_identity,
            Arc::clone(&self.clock),
        )?;
        let slot = self.scopes.len();
        self.scopes.push(Scope {
            partition: partition.slot,
            symbol,
            gate,
            limits,
            engine,
            queue,
            state: IsolationState::Running,
            epoch: 0,
            epoch_events: 0,
            drain_work: 0,
            applied: 0,
            discarded: 0,
            pauses: 0,
            observations: 0,
            observed_book: 0,
            observed_trade: 0,
            last_error: None,
        });
        self.partitions[partition.slot].group.reserved = next;
        Ok(IsolationScope {
            slot,
            context: Arc::clone(&self.context),
        })
    }
}
