//! Fixed consumer bindings for the exclusively owned application channel.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge` beside `contracts`, `publication`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

impl<C> ItchMarketDataAdapter<C> {
    /// Binds consumer scopes to every current canonical subscription.
    ///
    /// Scopes must share a source and match the canonical venue/instrument.
    /// Successful installation closes all scopes. Missing channel input, source
    /// failure, reconnect, explicit close and drop revoke all bindings before
    /// recovery work or transport cleanup. Contiguous accepted batches preserve
    /// admission unless they contain metadata updates, which close all scopes
    /// before metadata publication. Subscription changes revoke the affected
    /// instrument; new unbound subscriptions are rejected. This never grants permission.
    /// A classifier panic propagates after revoking bound admission during unwind.
    /// Cancellation through the transport token is cooperative: its revocation
    /// is observed on the next poll. Revocation uses no clocks, callbacks or I/O.
    ///
    /// # Errors
    /// Rejects repeated, incomplete, duplicate, mixed-source or mismatched
    /// bindings and allocation failure without changing existing admission.
    pub fn configure_readiness_scopes(
        &mut self,
        bindings: &[(SymbolId, of_readiness::ReadinessScope)],
    ) -> Result<(), of_readiness::ReadinessError> {
        if self.readiness.configured() {
            return Err(of_readiness::ReadinessError::InvalidConfiguration);
        }
        let readiness = crate::source_readiness::SourceReadiness::bind(
            bindings,
            self.normalizer.symbol_refs(),
        )?;
        self.readiness = readiness;
        self.readiness.revoke_all();
        Ok(())
    }
}
