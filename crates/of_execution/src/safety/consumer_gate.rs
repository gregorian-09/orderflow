//! Admission before risk, journaling, OMS, output or adapter side effects.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_execution/src/safety`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use super::*;
use of_readiness::{ReadinessError, ReadinessScope, ReadinessStamp};

impl<A: ExecutionAdapter, R: RiskCheck, J: ExecutionJournal> ExecutionEngine<A, R, J> {
    /// Installs immutable route-to-market-scope bindings before start.
    /// Every route must be covered; subsequent submits/amends require explicit
    /// stamps, including through concurrent workers. Cancels and reconciliation
    /// remain available under their existing policies.
    ///
    /// # Errors
    /// Rejects started/already gated engines, incomplete/duplicate/unknown routes,
    /// symbol mismatches or reservation failure without changing configuration.
    pub fn configure_consumer_gate(
        &mut self,
        bindings: &[(RouteKey, ReadinessScope)],
    ) -> Result<(), ReadinessError> {
        if self.started
            || self.consumer_gates.is_some()
            || bindings.len() != self.routes.len()
            || bindings.is_empty()
        {
            return Err(ReadinessError::InvalidConfiguration);
        }
        let mut gates = HashMap::new();
        gates
            .try_reserve(bindings.len())
            .map_err(|_| ReadinessError::AllocationFailed)?;
        for (key, scope) in bindings {
            if !self.route_index.contains_key(key)
                || scope.definition().venue() != key.symbol.venue.as_str()
                || scope.definition().instrument() != key.symbol.instrument.as_str()
                || gates.insert(*key, scope.clone()).is_some()
            {
                return Err(ReadinessError::InvalidConfiguration);
            }
        }
        self.consumer_gates = Some(gates);
        Ok(())
    }
    /// Returns the latest admission failure; successful gated admission clears it.
    pub const fn last_readiness_rejection(&self) -> Option<ReadinessError> {
        self.last_readiness_rejection
    }
    /// Submits under an explicit current source/profile/metadata/recovery stamp.
    ///
    /// # Errors
    /// Missing/stale/foreign/expired/forbidden readiness rejects before journal,
    /// OMS, output or adapter mutation and increments risk diagnostics. Existing
    /// validation, risk, adapter and journal errors retain their contracts.
    pub fn submit_with_readiness(
        &mut self,
        req: OrderRequest,
        stamp: ReadinessStamp,
        out: &mut ExecutionEventBuffer,
    ) -> ExecutionResult<()> {
        self.submit_inner(req, out, Some(stamp))
    }
    /// Amends with explicit current readiness; cancellation requires no stamp.
    ///
    /// # Errors
    /// Uses the same admission and legacy failure contracts as guarded submit.
    pub fn amend_with_readiness(
        &mut self,
        req: AmendRequest,
        stamp: ReadinessStamp,
        out: &mut ExecutionEventBuffer,
    ) -> ExecutionResult<()> {
        self.amend_inner(req, out, Some(stamp))
    }
    pub(super) fn consumer_route_ready(&self, key: &RouteKey) -> bool {
        self.consumer_gates.as_ref().is_none_or(|gates| {
            gates
                .get(key)
                .is_some_and(|scope| scope.admit(of_readiness::ReadinessAction::Order).is_ok())
        })
    }
    pub(super) fn readiness_scope(
        &mut self,
        key: RouteKey,
        stamp: &Option<ReadinessStamp>,
    ) -> ExecutionResult<Option<ReadinessScope>> {
        match &self.consumer_gates {
            None if stamp.is_none() => Ok(None),
            Some(gates) => match gates.get(&key).cloned() {
                Some(scope) if stamp.is_some() => Ok(Some(scope)),
                _ => self.reject_readiness(ReadinessError::NotReady),
            },
            None => self.reject_readiness(ReadinessError::InvalidConfiguration),
        }
    }
    pub(super) fn admit_consumer_order<'a>(
        &mut self,
        scope: &'a Option<ReadinessScope>,
        stamp: &Option<ReadinessStamp>,
    ) -> ExecutionResult<Option<of_readiness::ReadinessAdmission<'a>>> {
        match (scope, stamp) {
            (None, None) => Ok(None),
            (Some(scope), Some(stamp)) => {
                match scope.admit_stamp(stamp, of_readiness::ReadinessAction::Order) {
                    Ok(admission) => {
                        self.last_readiness_rejection = None;
                        Ok(Some(admission))
                    }
                    Err(error) => self.reject_readiness(error),
                }
            }
            _ => self.reject_readiness(ReadinessError::NotReady),
        }
    }
    pub(super) fn reject_readiness<T>(&mut self, error: ReadinessError) -> ExecutionResult<T> {
        self.metrics.risk_rejected = self.metrics.risk_rejected.saturating_add(1);
        self.last_readiness_rejection = Some(error);
        Err(ExecutionError::RiskRejected(
            RiskRejectReason::SymbolDisabled,
        ))
    }
}
