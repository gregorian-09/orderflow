//! Independent construction for staging native signal restoration.
//!
//! Key declarations and helpers are `sealed`, `NativeCheckpointSignal`. The file is grouped under
//! `crates/of_signals/src/persistence/builtin_checkpoint` beside `wire`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;
mod sealed {
    pub trait Sealed {}
}

/// Native models whose checkpoint candidates own independent mutable state.
///
/// This sealed contract supports the six threshold models. It deliberately does
/// not assume that an arbitrary signal's `Clone` implementation is independent.
/// Reconstructing a candidate reads the receiver's exact configuration and never
/// evaluates or changes its current analytics. Transport, calibration and runtime
/// readiness remain outside the native model contract.
pub trait NativeCheckpointSignal: CheckpointableSignal + sealed::Sealed + Sized {
    /// Returns native identity/version metadata without evaluating current state.
    fn native_descriptor(&self) -> &'static SignalDescriptor;

    /// Constructs independent initial state with the receiver's exact parameters.
    /// Existing observations are neither evaluated nor copied, including unsafe
    /// current analytics. This performs no allocation and grants no readiness.
    /// Parameter validity remains the responsibility of fallible capture/restore.
    fn fresh_configured(&self) -> Self;

    /// Captures a native checkpoint with explicit capture failures.
    ///
    /// # Errors
    /// Rejects invalid configuration/evaluation arithmetic or payload reservation failure.
    fn try_native_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError>;

    /// Constructs and validates an independent candidate under the receiver's configuration.
    ///
    /// # Errors
    /// Rejects incompatible schema, module, exact parameters, unsafe payload or
    /// output metadata without changing the receiver or any other native model.
    fn independent_from_checkpoint(
        &self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<Self, SignalCheckpointRestoreError>;
}
macro_rules! native {
    ($type:ty, $($parameter:ident),+) => {
        impl sealed::Sealed for $type {}
        impl NativeCheckpointSignal for $type {
            fn native_descriptor(&self) -> &'static SignalDescriptor { self.descriptor() }
            fn try_native_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
                self.try_checkpoint()
            }
            fn fresh_configured(&self) -> Self {
                // Exhaustive destructuring makes every new native field require
                // a deliberate reconstruction/schema decision.
                let Self { latest: _, $($parameter,)+ } = self;
                Self::new($(*$parameter),+)
            }
            fn independent_from_checkpoint(&self, checkpoint: &SignalCheckpoint) -> Result<Self, SignalCheckpointRestoreError> {
                let mut candidate = self.fresh_configured();
                candidate.restore_checkpoint(checkpoint)?;
                Ok(candidate)
            }
        }
    };
}
native!(DeltaMomentumSignal, threshold);
native!(VolumeImbalanceSignal, threshold);
native!(CumulativeDeltaSignal, threshold);
native!(AbsorptionSignal, threshold, price_band);
native!(ExhaustionSignal, threshold);
native!(SweepDetectionSignal, threshold, breakout_ticks);
