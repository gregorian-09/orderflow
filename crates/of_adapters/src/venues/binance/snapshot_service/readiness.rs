//! Immutable concrete scope bindings; loss paths call only atomic revocation.
#[cfg(feature = "source-readiness")]
use crate::MarketDataAdapter;
use crate::SymbolId;

impl super::BinanceSnapshotAdapter {
    pub(super) fn check_control_result(
        &self,
        result: crate::AdapterResult<()>,
    ) -> Result<(), super::BinanceSnapshotError> {
        #[cfg(feature = "source-readiness")]
        if result.is_err() && self.readiness.configured() && !self.health().connected {
            self.readiness.revoke_all();
        }
        result.map_err(|_| super::BinanceSnapshotError::WebSocket)
    }
}

#[derive(Default)]
pub(crate) struct SourceReadiness {
    #[cfg(feature = "source-readiness")]
    scopes: Option<Vec<of_readiness::ReadinessScope>>,
}
impl SourceReadiness {
    #[cfg(feature = "source-readiness")]
    pub(crate) fn bind<'a>(
        bindings: &[(SymbolId, of_readiness::ReadinessScope)],
        expected: impl Iterator<Item = &'a SymbolId>,
    ) -> Result<Self, of_readiness::ReadinessError> {
        use of_readiness::ReadinessError as E;
        if bindings.is_empty() || bindings.len() > 4096 {
            return Err(E::InvalidConfiguration);
        }
        let mut scopes: Vec<of_readiness::ReadinessScope> = Vec::new();
        scopes
            .try_reserve_exact(bindings.len())
            .map_err(|_| E::AllocationFailed)?;
        for (symbol, scope) in bindings {
            let definition = scope.definition();
            if definition.venue() != symbol.venue
                || definition.instrument() != symbol.symbol
                || scopes.iter().any(|old| {
                    let old = old.definition();
                    old.source() != definition.source()
                        || (old.venue() == definition.venue()
                            && old.instrument() == definition.instrument())
                })
            {
                return Err(E::InvalidConfiguration);
            }
            scopes.push(scope.clone());
        }
        let mut count = 0usize;
        for symbol in expected {
            count += 1;
            if !scopes.iter().any(|scope| matches(scope, symbol)) {
                return Err(E::InvalidConfiguration);
            }
        }
        if count != scopes.len() {
            return Err(E::InvalidConfiguration);
        }
        Ok(Self {
            scopes: Some(scopes),
        })
    }
    #[cfg(feature = "source-readiness")]
    pub(crate) fn configured(&self) -> bool {
        self.scopes.is_some()
    }
    pub(crate) fn allows(&self, symbol: &SymbolId) -> bool {
        #[cfg(feature = "source-readiness")]
        {
            self.scopes
                .as_ref()
                .is_none_or(|scopes| scopes.iter().any(|scope| matches(scope, symbol)))
        }
        #[cfg(not(feature = "source-readiness"))]
        {
            let _ = symbol;
            true
        }
    }
    pub(crate) fn revoke_symbol(&self, symbol: &SymbolId) {
        #[cfg(feature = "source-readiness")]
        if let Some(scopes) = &self.scopes {
            if let Some(scope) = scopes.iter().find(|scope| matches(scope, symbol)) {
                let _ = scope.revoke();
            }
        }
        #[cfg(not(feature = "source-readiness"))]
        let _ = symbol;
    }
    pub(crate) fn revoke_all(&self) {
        #[cfg(feature = "source-readiness")]
        if let Some(scopes) = &self.scopes {
            for scope in scopes {
                let _ = scope.revoke();
            }
        }
    }
}
impl Drop for SourceReadiness {
    fn drop(&mut self) {
        self.revoke_all();
    }
}
#[cfg(feature = "source-readiness")]
fn matches(scope: &of_readiness::ReadinessScope, symbol: &SymbolId) -> bool {
    scope.definition().venue() == symbol.venue && scope.definition().instrument() == symbol.symbol
}

#[cfg(feature = "source-readiness")]
impl super::BinanceSnapshotAdapter {
    /// Binds fixed consumer scopes to every currently registered subscription.
    /// All scopes must share a source and match their canonical instrument. After
    /// successful installation, new unbound subscriptions are rejected. Existing
    /// bindings can unsubscribe/restart with fresh source recovery and permission.
    /// Installation revokes all bound scopes; this never publishes readiness.
    /// Detected symbol gaps/failures revoke only that instrument before recovery
    /// work, while shared failure, reset and drop revoke all bound consumers.
    /// Revocation invokes no clocks, user callbacks or I/O.
    ///
    /// # Errors
    /// Rejects repeated, incomplete, duplicate, mixed-source or mismatched bindings,
    /// and reservation failure, preserving existing bindings and admission.
    pub fn configure_readiness_scopes(
        &mut self,
        bindings: &[(SymbolId, of_readiness::ReadinessScope)],
    ) -> Result<(), of_readiness::ReadinessError> {
        if self.readiness.configured() {
            return Err(of_readiness::ReadinessError::InvalidConfiguration);
        }
        let readiness = SourceReadiness::bind(bindings, self.recovery_symbols())?;
        self.readiness = readiness;
        self.readiness.revoke_all();
        Ok(())
    }
}
