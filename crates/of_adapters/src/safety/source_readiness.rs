//! Fixed source bindings; revocation performs only existing atomic operations.
//!
//! Key declarations and helpers are `SourceReadiness`, `RevokeOnUnwind`, `matches`. The file is
//! grouped under `crates/of_adapters/src/safety`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use crate::SymbolId;

#[derive(Default)]
pub(crate) struct SourceReadiness {
    #[cfg(feature = "source-readiness")]
    scopes: Option<Vec<of_readiness::ReadinessScope>>,
}
impl SourceReadiness {
    #[cfg(all(feature = "source-readiness", feature = "nasdaq_itch"))]
    pub(crate) fn revoke_on_unwind(&self) -> RevokeOnUnwind<'_> {
        RevokeOnUnwind(self)
    }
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
#[cfg(all(feature = "source-readiness", feature = "nasdaq_itch"))]
pub(crate) struct RevokeOnUnwind<'a>(&'a SourceReadiness);
#[cfg(all(feature = "source-readiness", feature = "nasdaq_itch"))]
impl Drop for RevokeOnUnwind<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.revoke_all();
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

#[cfg(all(test, feature = "source-readiness", feature = "nasdaq_itch"))]
mod tests {
    use super::*;
    use of_readiness::{
        ReadinessAction, ReadinessAuthority, ReadinessEvidence, ReadinessScopeDefinition,
    };

    #[test]
    fn unwind_guard_preserves_success_and_revokes_before_panic_returns() {
        let mut authority = ReadinessAuthority::new(1, || 100).unwrap();
        let scope = authority
            .add_scope(
                ReadinessScopeDefinition::new("source", "channel", "NASDAQ", "AAPL", "pinned")
                    .unwrap(),
            )
            .unwrap();
        let symbol = SymbolId {
            venue: "NASDAQ".into(),
            symbol: "AAPL".into(),
        };
        let readiness =
            SourceReadiness::bind(&[(symbol.clone(), scope.clone())], std::iter::once(&symbol))
                .unwrap();
        let ticket = authority.begin_recovery(&scope).unwrap();
        let evidence =
            ReadinessEvidence::new(&scope, "pinned", 1, 1, 10_000, 10, true, true).unwrap();
        authority
            .publish(authority.prepare(&ticket, evidence).unwrap())
            .unwrap();
        let stamp = scope.admit(ReadinessAction::Order).unwrap().stamp();
        {
            let _guard = readiness.revoke_on_unwind();
        }
        assert!(scope.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = readiness.revoke_on_unwind();
            panic!("classifier failed");
        }))
        .is_err());
        assert!(scope.admit_stamp(&stamp, ReadinessAction::Order).is_err());
    }
}
