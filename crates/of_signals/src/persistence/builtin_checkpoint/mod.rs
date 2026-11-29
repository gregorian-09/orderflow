//! Atomic native-model restoration, independent of runtime readiness and WAL state.
//!
//! Key declarations and helpers are `independent`, `wire`, `BuiltinCheckpointError`, `capture`,
//! `unsupported_marker`, plus related private support code. The file is grouped under
//! `crates/of_signals/src/persistence/builtin_checkpoint` beside `independent`, `wire`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
mod independent;
mod wire;
pub use independent::NativeCheckpointSignal;

/// Native signal checkpoint capture failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BuiltinCheckpointError {
    /// Configuration or current analytics cannot be safely evaluated by this model.
    InvalidState,
    /// Reserving the bounded native payload failed.
    AllocationFailed,
}
impl std::fmt::Display for BuiltinCheckpointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native signal checkpoint: {self:?}")
    }
}
impl std::error::Error for BuiltinCheckpointError {}

fn capture<S: SignalModule>(
    signal: &S,
    descriptor: &SignalDescriptor,
    latest: &AnalyticsSnapshot,
    parameters: &[i64],
) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
    wire::validate_analytics(descriptor.id, latest, parameters)?;
    let payload = wire::encode(latest, parameters)?;
    let snapshot = signal.snapshot();
    Ok(
        SignalCheckpoint::from_snapshot(&snapshot, descriptor.version)
            .with_config_hash(wire::config_hash(descriptor, parameters))
            .with_payload(payload),
    )
}

fn unsupported_marker(descriptor: &SignalDescriptor, parameters: &[i64]) -> SignalCheckpoint {
    let mut checkpoint =
        SignalCheckpoint::new(descriptor.id, descriptor.version, SignalState::Blocked)
            .with_config_hash(wire::config_hash(descriptor, parameters));
    checkpoint.reason = "unsupported_builtin_checkpoint".into();
    checkpoint
}

fn restore<S: SignalModule + Clone>(
    current: &S,
    checkpoint: &SignalCheckpoint,
    descriptor: &SignalDescriptor,
    parameters: &[i64],
    assign: fn(&mut S, AnalyticsSnapshot),
) -> Result<S, SignalCheckpointRestoreError> {
    let policy = SignalCheckpointRestorePolicy::new()
        .with_signal(descriptor.id, descriptor.version)
        .with_config_hash(wire::config_hash(descriptor, parameters));
    let report = validate_signal_checkpoint_restore(checkpoint, &policy);
    if !report.valid {
        return Err(SignalCheckpointRestoreError::InvalidCheckpoint(report));
    }
    if checkpoint.calibration_id.is_some() || checkpoint.lifecycle_state.is_some() {
        return Err(SignalCheckpointRestoreError::UnsupportedPayload);
    }
    let latest = wire::decode(&checkpoint.payload, parameters)?;
    wire::validate_analytics(descriptor.id, &latest, parameters)
        .map_err(|_| SignalCheckpointRestoreError::UnsupportedPayload)?;
    let mut candidate = current.clone();
    assign(&mut candidate, latest);
    let snapshot = candidate.snapshot();
    if checkpoint.module_id != snapshot.module_id
        || checkpoint.state != snapshot.state
        || checkpoint.confidence_bps != snapshot.confidence_bps
        || checkpoint.quality_flags != snapshot.quality_flags
        || checkpoint.reason != snapshot.reason
    {
        return Err(SignalCheckpointRestoreError::UnsupportedPayload);
    }
    Ok(candidate)
}

impl DeltaMomentumSignal {
    /// Captures versioned native analytics and exact model configuration.
    /// The payload does not authenticate host symbol, timestamp or recovery metadata.
    ///
    /// # Errors
    /// Rejects negative configuration, unsafe evaluation arithmetic or payload reservation failure.
    pub fn try_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
        capture(self, self.descriptor(), &self.latest, &[self.threshold])
    }
}
impl CheckpointableSignal for DeltaMomentumSignal {
    /// Returns native state, or an empty unsupported marker when capture fails.
    /// Use the inherent `try_checkpoint` method to inspect typed capture errors.
    fn checkpoint(&self) -> SignalCheckpoint {
        self.try_checkpoint()
            .unwrap_or_else(|_| unsupported_marker(self.descriptor(), &[self.threshold]))
    }
    fn restore_checkpoint(
        &mut self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<(), SignalCheckpointRestoreError> {
        let candidate = restore(
            self,
            checkpoint,
            self.descriptor(),
            &[self.threshold],
            |signal, latest| signal.latest = latest,
        )?;
        *self = candidate;
        Ok(())
    }
}

impl VolumeImbalanceSignal {
    /// Captures versioned native analytics and exact model configuration.
    /// The payload does not authenticate host symbol, timestamp or recovery metadata.
    ///
    /// # Errors
    /// Rejects negative configuration, unsafe evaluation arithmetic or payload reservation failure.
    pub fn try_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
        capture(self, self.descriptor(), &self.latest, &[self.threshold])
    }
}
impl CheckpointableSignal for VolumeImbalanceSignal {
    /// Returns native state, or an empty unsupported marker when capture fails.
    /// Use the inherent `try_checkpoint` method to inspect typed capture errors.
    fn checkpoint(&self) -> SignalCheckpoint {
        self.try_checkpoint()
            .unwrap_or_else(|_| unsupported_marker(self.descriptor(), &[self.threshold]))
    }
    fn restore_checkpoint(
        &mut self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<(), SignalCheckpointRestoreError> {
        let candidate = restore(
            self,
            checkpoint,
            self.descriptor(),
            &[self.threshold],
            |signal, latest| signal.latest = latest,
        )?;
        *self = candidate;
        Ok(())
    }
}

impl CumulativeDeltaSignal {
    /// Captures versioned native analytics and exact model configuration.
    /// The payload does not authenticate host symbol, timestamp or recovery metadata.
    ///
    /// # Errors
    /// Rejects negative configuration, unsafe evaluation arithmetic or payload reservation failure.
    pub fn try_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
        capture(self, self.descriptor(), &self.latest, &[self.threshold])
    }
}
impl CheckpointableSignal for CumulativeDeltaSignal {
    /// Returns native state, or an empty unsupported marker when capture fails.
    /// Use the inherent `try_checkpoint` method to inspect typed capture errors.
    fn checkpoint(&self) -> SignalCheckpoint {
        self.try_checkpoint()
            .unwrap_or_else(|_| unsupported_marker(self.descriptor(), &[self.threshold]))
    }
    fn restore_checkpoint(
        &mut self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<(), SignalCheckpointRestoreError> {
        let candidate = restore(
            self,
            checkpoint,
            self.descriptor(),
            &[self.threshold],
            |signal, latest| signal.latest = latest,
        )?;
        *self = candidate;
        Ok(())
    }
}

impl AbsorptionSignal {
    /// Captures versioned native analytics and exact model configuration.
    /// The payload does not authenticate host symbol, timestamp or recovery metadata.
    ///
    /// # Errors
    /// Rejects negative configuration, unsafe evaluation arithmetic or payload reservation failure.
    pub fn try_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
        capture(
            self,
            self.descriptor(),
            &self.latest,
            &[self.threshold, self.price_band],
        )
    }
}
impl CheckpointableSignal for AbsorptionSignal {
    /// Returns native state, or an empty unsupported marker when capture fails.
    /// Use the inherent `try_checkpoint` method to inspect typed capture errors.
    fn checkpoint(&self) -> SignalCheckpoint {
        self.try_checkpoint().unwrap_or_else(|_| {
            unsupported_marker(self.descriptor(), &[self.threshold, self.price_band])
        })
    }
    fn restore_checkpoint(
        &mut self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<(), SignalCheckpointRestoreError> {
        let candidate = restore(
            self,
            checkpoint,
            self.descriptor(),
            &[self.threshold, self.price_band],
            |signal, latest| signal.latest = latest,
        )?;
        *self = candidate;
        Ok(())
    }
}

impl ExhaustionSignal {
    /// Captures versioned native analytics and exact model configuration.
    /// The payload does not authenticate host symbol, timestamp or recovery metadata.
    ///
    /// # Errors
    /// Rejects negative configuration, unsafe evaluation arithmetic or payload reservation failure.
    pub fn try_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
        capture(self, self.descriptor(), &self.latest, &[self.threshold])
    }
}
impl CheckpointableSignal for ExhaustionSignal {
    /// Returns native state, or an empty unsupported marker when capture fails.
    /// Use the inherent `try_checkpoint` method to inspect typed capture errors.
    fn checkpoint(&self) -> SignalCheckpoint {
        self.try_checkpoint()
            .unwrap_or_else(|_| unsupported_marker(self.descriptor(), &[self.threshold]))
    }
    fn restore_checkpoint(
        &mut self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<(), SignalCheckpointRestoreError> {
        let candidate = restore(
            self,
            checkpoint,
            self.descriptor(),
            &[self.threshold],
            |signal, latest| signal.latest = latest,
        )?;
        *self = candidate;
        Ok(())
    }
}

impl SweepDetectionSignal {
    /// Captures versioned native analytics and exact model configuration.
    /// The payload does not authenticate host symbol, timestamp or recovery metadata.
    ///
    /// # Errors
    /// Rejects negative configuration, unsafe evaluation arithmetic or payload reservation failure.
    pub fn try_checkpoint(&self) -> Result<SignalCheckpoint, BuiltinCheckpointError> {
        capture(
            self,
            self.descriptor(),
            &self.latest,
            &[self.threshold, self.breakout_ticks],
        )
    }
}
impl CheckpointableSignal for SweepDetectionSignal {
    /// Returns native state, or an empty unsupported marker when capture fails.
    /// Use the inherent `try_checkpoint` method to inspect typed capture errors.
    fn checkpoint(&self) -> SignalCheckpoint {
        self.try_checkpoint().unwrap_or_else(|_| {
            unsupported_marker(self.descriptor(), &[self.threshold, self.breakout_ticks])
        })
    }
    fn restore_checkpoint(
        &mut self,
        checkpoint: &SignalCheckpoint,
    ) -> Result<(), SignalCheckpointRestoreError> {
        let candidate = restore(
            self,
            checkpoint,
            self.descriptor(),
            &[self.threshold, self.breakout_ticks],
            |signal, latest| signal.latest = latest,
        )?;
        *self = candidate;
        Ok(())
    }
}
