//! Explicit signal admission independent of strategy quality policy.
//!
//! Key declarations and helpers are `ReadinessSignalSnapshot`, `ConsumerGates`, `blocked_signal`.
//! The file is grouped under `crates/of_runtime/src/safety`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;
use of_readiness::{ReadinessAction, ReadinessError, ReadinessScope, ReadinessStamp};

/// Signal output with its owner/scope/epoch stamp for final execution admission.
/// The stamp proves readiness, not strategy correctness or venue entitlement.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ReadinessSignalSnapshot {
    /// Signal evaluated under the stamped readiness epoch.
    pub signal: SignalSnapshot,
    /// Pass this stamp to execution's guarded submit/amend API.
    pub stamp: ReadinessStamp,
}
// The owned field closes consumers when an Engine is dropped without adding a
// generic Engine destructor, which would tighten downstream adapter drop checking.
pub(super) struct ConsumerGates(HashMap<SymbolId, ReadinessScope>);
impl std::ops::Deref for ConsumerGates {
    type Target = HashMap<SymbolId, ReadinessScope>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Drop for ConsumerGates {
    fn drop(&mut self) {
        for scope in self.0.values() {
            let _ = scope.revoke();
        }
    }
}

pub(super) fn blocked_signal(flags: DataQualityFlags) -> SignalSnapshot {
    SignalSnapshot {
        module_id: "runtime.readiness",
        state: SignalState::Blocked,
        confidence_bps: 0,
        quality_flags: combine_quality_flags(flags, DataQualityFlags::ADAPTER_DEGRADED).bits(),
        reason: "consumer_readiness_required".into(),
    }
}
impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    /// Installs immutable per-symbol admission before first start.
    /// Unknown symbols fail closed. Legacy global ready calls cannot open scopes;
    /// the controller must publish fresh profile/metadata/recovery evidence.
    ///
    /// # Errors
    /// Rejects started/already gated engines, empty/duplicate/mismatched bindings
    /// or reservation failure without changing configuration.
    pub fn configure_consumer_gate(
        &mut self,
        bindings: &[(SymbolId, ReadinessScope)],
    ) -> Result<(), ReadinessError> {
        if self.consumer_gate_configuration_locked
            || self.consumer_gates.is_some()
            || bindings.is_empty()
        {
            return Err(ReadinessError::InvalidConfiguration);
        }
        let mut gates = HashMap::new();
        gates
            .try_reserve(bindings.len())
            .map_err(|_| ReadinessError::AllocationFailed)?;
        for (symbol, scope) in bindings {
            if scope.definition().venue() != symbol.venue
                || scope.definition().instrument() != symbol.symbol
                || gates.insert(symbol.clone(), scope.clone()).is_some()
            {
                return Err(ReadinessError::InvalidConfiguration);
            }
        }
        self.consumer_gates = Some(ConsumerGates(gates));
        self.signal_stamps.clear();
        Ok(())
    }
    /// Returns a signal only when both its cached epoch and current scope are ready.
    ///
    /// # Errors
    /// Rejects unconfigured/unknown scopes, closed/expired metadata and stale
    /// pre-recovery signals. A new barrier alone does not refresh cached signals.
    pub fn readiness_signal_snapshot(
        &self,
        symbol: &SymbolId,
    ) -> Result<ReadinessSignalSnapshot, ReadinessError> {
        self.check_consumer_health();
        let scope = self
            .consumer_gates
            .as_ref()
            .and_then(|g| g.get(symbol))
            .ok_or(ReadinessError::NotReady)?;
        let stamp = self
            .signal_stamps
            .get(symbol)
            .ok_or(ReadinessError::NotReady)?;
        let _admission = scope.admit_stamp(stamp, ReadinessAction::Signal)?;
        let signal = self
            .domain
            .latest_signals
            .get(symbol)
            .cloned()
            .ok_or(ReadinessError::NotReady)?;
        Ok(ReadinessSignalSnapshot {
            signal,
            stamp: stamp.clone(),
        })
    }
    pub(super) fn check_consumer_health(&self) {
        if self.consumer_gates.is_some() {
            let health = self.adapter.health();
            if !health.connected || health.degraded || self.external_quality_flags().bits() != 0 {
                self.revoke_consumer_scopes();
            }
        }
    }
    pub(super) fn revoke_consumer_symbol(&self, symbol: &SymbolId) {
        if let Some(scope) = self.consumer_gates.as_ref().and_then(|g| g.get(symbol)) {
            let _ = scope.revoke();
        }
    }
    pub(super) fn revoke_consumer_scopes(&self) {
        if let Some(gates) = &self.consumer_gates {
            for scope in gates.values() {
                let _ = scope.revoke();
            }
        }
    }
    pub(super) fn evaluate_consumer_signal(
        &mut self,
        symbol: &SymbolId,
        snapshot: &AnalyticsSnapshot,
        flags: DataQualityFlags,
    ) -> Result<SignalSnapshot, RuntimeError> {
        let scope = self
            .consumer_gates
            .as_ref()
            .and_then(|g| g.get(symbol))
            .cloned();
        if self.consumer_gates.is_some() {
            let Some(scope) = &scope else {
                return Ok(blocked_signal(flags));
            };
            if flags.bits() != 0 {
                let _ = scope.revoke();
            }
        }
        let admission = match &scope {
            Some(scope) => match scope.admit(ReadinessAction::Signal) {
                Ok(admitted) => Some(admitted),
                Err(_) => {
                    self.signal_stamps.remove(symbol);
                    return Ok(blocked_signal(flags));
                }
            },
            None => None,
        };
        self.domain.signal_module.on_analytics(snapshot);
        let mut signal = self.domain.signal_module.snapshot();
        if self.domain.signal_module.quality_gate(flags) == SignalGateDecision::Block {
            signal.state = SignalState::Blocked;
            signal.quality_flags = flags.bits();
            signal.reason = "blocked_by_quality_gate".into();
            self.audit_event(
                "signal_blocked",
                &format!(
                    "{{\"venue\":\"{}\",\"symbol\":\"{}\",\"quality_flags\":{}}}",
                    symbol.venue,
                    symbol.symbol,
                    flags.bits()
                ),
            )?;
        }
        if let Some(admission) = admission {
            let stamp = admission.stamp();
            if scope
                .as_ref()
                .unwrap()
                .admit_stamp(&stamp, ReadinessAction::Signal)
                .is_err()
            {
                self.signal_stamps.remove(symbol);
                return Ok(blocked_signal(flags));
            }
            self.signal_stamps.insert(symbol.clone(), stamp);
        }
        Ok(signal)
    }
}
