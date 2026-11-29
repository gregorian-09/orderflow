//! Bounded control-plane registration and two-phase publication.
//!
//! Key declarations and helpers are `ReadinessRecoveryTicket`, `ReadinessPublication`,
//! `ReadinessAuthority`. The file is grouped under `crates/of_readiness/src/gate` beside
//! `contracts`, `tests`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use super::*;

/// Recovery ticket bound to one closed scope epoch and its controller.
#[derive(Clone, Debug)]
pub struct ReadinessRecoveryTicket {
    scope: ReadinessScope,
    word: u64,
}
/// Validated candidate; preparation does not permit consumer side effects.
#[derive(Clone, Debug)]
pub struct ReadinessPublication {
    ticket: ReadinessRecoveryTicket,
    evidence: ReadinessEvidence,
}
/// Trusted control-plane owner of a bounded set of consumer scopes.
/// The clock must be nondecreasing and use the metadata deadline origin.
pub struct ReadinessAuthority {
    context: Arc<()>,
    scopes: Vec<ReadinessScope>,
    capacity: usize,
    clock: Clock,
}
impl ReadinessAuthority {
    /// Reserves a positive scope bound and installs a clock without opening admission.
    ///
    /// # Errors
    /// Rejects zero capacity or storage reservation failure. Clocks run only during
    /// validation; they must not publish consumer side effects.
    pub fn new<F: Fn() -> u64 + Send + Sync + 'static>(
        capacity: usize,
        clock: F,
    ) -> Result<Self, ReadinessError> {
        if capacity == 0 {
            return Err(ReadinessError::InvalidConfiguration);
        }
        let mut scopes = Vec::new();
        scopes
            .try_reserve_exact(capacity)
            .map_err(|_| ReadinessError::AllocationFailed)?;
        Ok(Self {
            context: Arc::new(()),
            scopes,
            capacity,
            clock: Arc::new(clock),
        })
    }
    /// Registers one immutable scope, initially closed.
    ///
    /// # Errors
    /// Rejects duplicate source/partition/venue/instrument identities or capacity
    /// overflow without changing registered scopes or their admission state.
    pub fn add_scope(
        &mut self,
        definition: ReadinessScopeDefinition,
    ) -> Result<ReadinessScope, ReadinessError> {
        if self.scopes.len() == self.capacity {
            return Err(ReadinessError::Capacity);
        }
        if self.scopes.iter().any(|scope| {
            let old = scope.definition();
            old.source() == definition.source()
                && old.partition() == definition.partition()
                && old.venue() == definition.venue()
                && old.instrument() == definition.instrument()
        }) {
            return Err(ReadinessError::InvalidConfiguration);
        }
        let scope = ReadinessScope {
            inner: Arc::new(Cell {
                context: self.context.clone(),
                index: self.scopes.len(),
                definition,
                word: AtomicU64::new(2),
                exhausted: AtomicBool::new(false),
                accepted: RwLock::new(Accepted::default()),
                clock: self.clock.clone(),
            }),
        };
        self.scopes.push(scope.clone());
        Ok(scope)
    }
    fn check(&self, scope: &ReadinessScope) -> Result<(), ReadinessError> {
        if Arc::ptr_eq(&self.context, &scope.inner.context) {
            Ok(())
        } else {
            Err(ReadinessError::ForeignScope)
        }
    }
    /// Revokes admission and returns the exact fresh closed recovery epoch.
    ///
    /// # Errors
    /// Rejects foreign or exhausted scopes; exhaustion still closes admission.
    pub fn begin_recovery(
        &self,
        scope: &ReadinessScope,
    ) -> Result<ReadinessRecoveryTicket, ReadinessError> {
        self.check(scope)?;
        let word = scope.revoke_epoch()?;
        Ok(ReadinessRecoveryTicket {
            scope: scope.clone(),
            word,
        })
    }
    /// Validates trusted-host evidence without opening the scope.
    ///
    /// # Errors
    /// Rejects foreign/stale tickets or evidence, profile mismatch, expiration,
    /// metadata/anchor rollback and poisoned storage; accepted state is unchanged.
    pub fn prepare(
        &self,
        ticket: &ReadinessRecoveryTicket,
        evidence: ReadinessEvidence,
    ) -> Result<ReadinessPublication, ReadinessError> {
        self.check(&ticket.scope)?;
        self.validate(ticket, &evidence)?;
        Ok(ReadinessPublication {
            ticket: ticket.clone(),
            evidence,
        })
    }
    fn validate(
        &self,
        ticket: &ReadinessRecoveryTicket,
        evidence: &ReadinessEvidence,
    ) -> Result<(), ReadinessError> {
        let scope = &ticket.scope;
        let _fence = PanicFence(scope);
        if !Arc::ptr_eq(&evidence.context, &scope.inner.context)
            || evidence.index != scope.inner.index
        {
            return Err(ReadinessError::ForeignScope);
        }
        if scope.inner.exhausted.load(Ordering::Acquire) {
            return Err(ReadinessError::EpochExhausted);
        }
        if ticket.word & 1 != 0
            || ticket.word != scope.inner.word.load(Ordering::Acquire)
            || evidence.word != ticket.word
        {
            return Err(ReadinessError::Obsolete);
        }
        if evidence.profile != scope.definition().profile() {
            return Err(ReadinessError::ProfileMismatch);
        }
        if (self.clock)() >= evidence.deadline {
            return Err(ReadinessError::Expired);
        }
        let last = *scope
            .inner
            .accepted
            .read()
            .map_err(|_| ReadinessError::Poisoned)?;
        if evidence.generation < last.generation
            || (evidence.generation == last.generation
                && (evidence.revision < last.revision || evidence.anchor < last.anchor))
        {
            return Err(ReadinessError::EvidenceRegression);
        }
        Ok(())
    }
    /// Publishes only when owner, scope, epoch, profile and freshness still match.
    ///
    /// # Errors
    /// Validation failure preserves accepted evidence; concurrent revocation wins
    /// over stale plans. Success authorizes only the explicit consumer permissions.
    pub fn publish(&self, plan: ReadinessPublication) -> Result<(), ReadinessError> {
        self.check(&plan.ticket.scope)?;
        self.validate(&plan.ticket, &plan.evidence)?;
        let scope = &plan.ticket.scope;
        let mut accepted = scope
            .inner
            .accepted
            .write()
            .map_err(|_| ReadinessError::Poisoned)?;
        let ready_word = plan.ticket.word | 1;
        scope
            .inner
            .word
            .compare_exchange(
                plan.ticket.word,
                ready_word,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .map_err(|_| ReadinessError::Obsolete)?;
        *accepted = Accepted {
            word: ready_word,
            generation: plan.evidence.generation,
            revision: plan.evidence.revision,
            deadline: plan.evidence.deadline,
            anchor: plan.evidence.anchor,
            signals: plan.evidence.signals,
            orders: plan.evidence.orders,
        };
        Ok(())
    }
}
impl Drop for ReadinessAuthority {
    fn drop(&mut self) {
        for scope in &self.scopes {
            let _ = scope.revoke();
        }
    }
}
impl fmt::Debug for ReadinessAuthority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadinessAuthority")
            .field("scopes", &self.scopes.len())
            .field("capacity", &self.capacity)
            .finish_non_exhaustive()
    }
}
