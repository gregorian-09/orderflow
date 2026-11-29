//! Immutable concrete scope bindings; loss paths call only atomic revocation.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/binance/snapshot_service` beside `capture`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

#[cfg(feature = "source-readiness")]
use crate::{MarketDataAdapter, SymbolId};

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

pub(crate) use crate::source_readiness::SourceReadiness;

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
