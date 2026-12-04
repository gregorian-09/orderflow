# `of_signals`

[![Crates.io](https://img.shields.io/crates/v/of_signals.svg)](https://crates.io/crates/of_signals)
[![Docs.rs](https://docs.rs/of_signals/badge.svg)](https://docs.rs/of_signals)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

`of_signals` contains strategy modules that transform analytics snapshots into stable directional state.
It is intentionally separated from ingestion/runtime plumbing so strategy logic remains easy to test and evolve.

## Core API

- Trait: [`SignalModule`](src/contracts/foundation.rs#L24)
- Contextual trait: [`ContextualSignalModule`](src/contracts/foundation.rs#L139)
- Gate result: [`SignalGateDecision`](src/contracts/foundation.rs#L16)
- Descriptor inventory: [`built_in_signal_descriptors`](src/models/builtin.rs#L1007) and [`describe_signal`](src/models/builtin.rs#L1017)
- Registry/config: [`SignalRegistry`](src/models/registry.rs#L388), [`SignalConfig`](src/models/registry.rs#L214), and
  [`built_in_signal_descriptors_json`](src/models/builtin.rs#L1024)
- Validation: [`SignalValidationHarness`](src/evaluation/validation.rs#L409), [`SignalValidationConfig`](src/evaluation/validation.rs#L84), and
  [`validate_signal_replay`](src/evaluation/validation.rs#L460)
- Lifecycle helper: [`SignalLifecycle`](src/contracts/foundation.rs#L392)
- Stabilizer: [`SignalStabilizer`](src/evaluation/stabilizer.rs#L15)
- Explainability: [`ExplainableSignalModule`](src/evaluation/explanation.rs#L405), [`SignalExplanation`](src/evaluation/explanation.rs#L281), and
  [`SignalReasonCode`](src/evaluation/explanation.rs#L68)
- Calibration/outcomes: [`SignalOutcomeTracker`](src/evaluation/calibration.rs#L421), [`SignalCalibrationReport`](src/evaluation/calibration.rs#L267),
  and [`SignalConfidenceCalibrator`](src/evaluation/calibration.rs#L61)
- Ensemble framework: [`SignalEnsemblePolicy`](src/models/ensemble.rs#L62), [`SignalEnsembleVote`](src/models/ensemble.rs#L131), and
  [`evaluate_signal_ensemble`](src/models/ensemble.rs#L313)
- Persistence/shadow: [`SignalCheckpoint`](src/persistence/checkpoint.rs#L25), [`SignalRunMode`](src/evaluation/shadow.rs#L18),
  [`SignalShadowRecorder`](src/evaluation/shadow.rs#L290), and [`SignalShadowComparisonReport`](src/evaluation/shadow.rs#L199)
- Feature/model support: [`FeatureSchema`](src/contracts/features.rs#L182), [`FeatureVectorView`](src/contracts/features.rs#L236),
  [`SignalModelMetadata`](src/models/models.rs#L49), and [`ModelBackedSignal`](src/models/models.rs#L199)
- Legacy adapter: [`LegacySignalAdapter`](src/contracts/foundation.rs#L164)
- Built-in modules:
  - [`DeltaMomentumSignal`](src/models/builtin.rs#L19)
  - [`VolumeImbalanceSignal`](src/models/builtin.rs#L106)
  - [`CumulativeDeltaSignal`](src/models/builtin.rs#L206)
  - [`AbsorptionSignal`](src/models/builtin.rs#L296)
  - [`ExhaustionSignal`](src/models/builtin.rs#L403)
  - [`SweepDetectionSignal`](src/models/builtin.rs#L502)
  - [`CompositeSignal`](src/models/builtin.rs#L610)

## What's New in the 0.6.0 Candidate

Built-in threshold signals now support native checkpoints. The additive
checkpoint implementation captures exact constructor parameters and signal
state, validates the payload before restore, and builds an independent model
before replacing live state. This covers the six threshold signals; custom
signals and `CompositeSignal` retain their own state contracts. See
[Restoring native threshold signals](#restoring-native-threshold-signals).

What changes for signal authors:

- signal modules still consume analytics and quality state; they do not submit
  orders directly;
- execution is an application-level decision made after signal and risk gating;
- the [signal guide](../../docs_v1/guides/evaluate-a-signal.md) explains signal evaluation, and the [language integration guide](../../docs_v1/guides/integrate-with-c-python-or-java.md) covers C, Python, and Java hosts;
- replay parity remains the recommended validation path before a signal is
  allowed to drive an execution adapter;
- custom signal modules remain source-compatible with the existing trait.

Version policy:

- `of_signals` is part of the coordinated `0.6.0` candidate;
- execution crates retain independent package versions because they evolve on
  separate compatibility lines.

See the [release notes](../../RELEASE_NOTES.md) for the candidate package
matrix and status.

## Metadata, Lifecycle, And Context APIs

These additive APIs were introduced in 0.5.0. They expose production-oriented
signal metadata, lifecycle helpers, and contextual signal evaluation without
changing the existing [`SignalModule`](src/contracts/foundation.rs#L24) contract.

New additive APIs:

- [`SignalDescriptor`](src/models/registry.rs#L125) describes a signal id, version, input requirements,
  warmup policy, parameters, output semantics, determinism, and checkpoint
  support.
- [`SignalInputMask`](src/contracts/foundation.rs#L240) declares whether a signal needs analytics, data quality,
  book state, advanced analytics, market-regime, position, or risk context.
- [`SignalWarmupRequirement`](src/contracts/foundation.rs#L361) and [`SignalWarmupProgress`](src/contracts/foundation.rs#L329) define when a signal
  has enough observed data to become active.
- [`SignalLifecycle`](src/contracts/foundation.rs#L392) tracks warmup progress and explicit lifecycle states such
  as [`SignalLifecycleState::WarmingUp`](src/contracts/foundation.rs#L313), [`SignalLifecycleState::Active`](src/contracts/foundation.rs#L315), [`SignalLifecycleState::Degraded`](src/contracts/foundation.rs#L317), [`SignalLifecycleState::Blocked`](src/contracts/foundation.rs#L319), [`SignalLifecycleState::CoolingDown`](src/contracts/foundation.rs#L321), and
  [`SignalLifecycleState::Disabled`](src/contracts/foundation.rs#L323).
- [`SignalOutputSemantics`](src/models/registry.rs#L17) lets dashboards and strategy hosts distinguish
  directional, composite, informational, and veto-style outputs.
- [`SignalParameterDescriptor`](src/models/registry.rs#L59) and [`SignalParameterValue`](src/models/registry.rs#L31) document built-in
  signal constructor parameters.
- [`built_in_signal_descriptors()`](src/models/builtin.rs#L1007) returns metadata for every built-in signal.
- [`describe_signal`](src/models/builtin.rs#L1017) looks up one built-in descriptor by stable signal id.
- [`SignalContext`](src/contracts/foundation.rs#L65) carries analytics, quality flags, optional symbol/book
  references, timestamps, lifecycle state, and host extension tags.
- [`ContextualSignalModule`](src/contracts/foundation.rs#L139) is a richer additive trait for hosts that evaluate
  signals with more than an analytics snapshot.
- [`LegacySignalAdapter`](src/contracts/foundation.rs#L164) lets existing [`SignalModule`](src/contracts/foundation.rs#L24) implementations run in
  contextual hosts without being rewritten.
- [`SignalStabilizer`](src/evaluation/stabilizer.rs#L15) applies opt-in hysteresis, debounce, and cooldown
  policies to reduce signal flapping without changing built-in signal behavior.
- [`ExplainableSignalModule`](src/evaluation/explanation.rs#L405) exposes opt-in structured explanations for
  built-in signals without requiring existing [`SignalModule`](src/contracts/foundation.rs#L24) implementations
  to do anything. [`SignalModule::latest_explanation`](src/contracts/foundation.rs#L36) returns `None` by
  default, and built-ins that support explanations override it.
- [`SignalExplanation::to_json`](src/evaluation/explanation.rs#L360) exports compact dependency-free JSON for
  bindings, dashboards, replay audit, and diagnostics.
- [`SignalReasonCode`](src/evaluation/explanation.rs#L68) adds stable machine-readable rationale codes beside the
  existing human-readable snapshot reason strings.
- [`SignalExplanationMode`](src/evaluation/explanation.rs#L370) lets hosts emit explanations for every evaluation
  or only when signal state transitions occur.
- [`SignalRegistry`](src/models/registry.rs#L388) supports config-time discovery, validation, construction,
  input filtering, and descriptor JSON export for bindings/dashboards.
- [`SignalValidationHarness`](src/evaluation/validation.rs#L409) supports replay-based signal validation with
  event-horizon markout labels, monotonic timestamp warnings, confidence
  filters, retained samples, and compact JSON summaries.
- [`SignalOutcomeTracker`](src/evaluation/calibration.rs#L421) records realized signal outcomes for calibration
  review, per-regime summaries, and baseline/current drift checks.
- [`SignalCalibrationReport`](src/evaluation/calibration.rs#L267) calculates confidence-bin accuracy and expected
  calibration error without adding serialization or ML dependencies.
- [`SignalConfidenceCalibrator`](src/evaluation/calibration.rs#L61) and [`SignalCalibrationCurve`](src/evaluation/calibration.rs#L98) let hosts map
  raw heuristic confidence into calibrated basis-point confidence before
  reporting or gating.
- [`SignalEnsemblePolicy`](src/models/ensemble.rs#L62) evaluates reusable weighted, quorum, majority, and
  veto-aware ensemble decisions over child snapshots without changing
  [`CompositeSignal`](src/models/builtin.rs#L610).
- [`SignalEnsembleMetrics`](src/models/ensemble.rs#L218) exposes vote counts, weighted scores, veto counts,
  and aggregate quality flags for dashboards, replay review, and monitoring.
- [`SignalEnsembleExplanation`](src/models/ensemble.rs#L262) aggregates child explanations into one
  top-level ensemble explanation for audit and UI paths.
- [`SignalCheckpoint`](src/persistence/checkpoint.rs#L25) and [`validate_signal_checkpoint_restore`](src/persistence/checkpoint.rs#L325) provide
  versioned restore validation metadata without requiring a serialization
  dependency in the signal core.
- [`SignalRunMode`](src/evaluation/shadow.rs#L18) and [`SignalRunModeDecision`](src/evaluation/shadow.rs#L33) define active, shadow,
  record-only, and disabled behavior for production hosts.
- [`SignalShadowRecorder`](src/evaluation/shadow.rs#L290) and [`SignalShadowComparisonReport`](src/evaluation/shadow.rs#L199) compare
  production and candidate signal output for shadow deployments and A/B-style
  replay review.
- [`FeatureSchema`](src/contracts/features.rs#L182) and [`FeatureVectorView`](src/contracts/features.rs#L236) define a standard borrowed
  feature-vector contract for advanced analytics and optional model-backed
  signals.
- [`validate_feature_vector`](src/contracts/features.rs#L349) validates vector length, missing values, value
  ranges, freshness, and aggregate feature quality flags.
- [`SignalModelMetadata`](src/models/models.rs#L49) and [`ModelBackedSignal`](src/models/models.rs#L199) let optional model-backed
  signal crates describe models and implement inference without adding heavy ML
  dependencies to `of_signals`.

This is intentionally metadata-first. Built-in signal behavior is unchanged:
existing users still call `on_analytics`, `quality_gate`, and `snapshot` exactly
as before.

Custom signal authors can construct descriptors with [`SignalDescriptor::new`](src/models/models.rs#L215)
and parameter metadata with [`SignalParameterDescriptor::new`](src/models/registry.rs#L76) or
[`SignalParameterDescriptor::integer`](src/models/registry.rs#L95). Those constructors keep the public
structs future-compatible while still allowing downstream crates to describe
their own modules.

## Public API Inventory

Public types:

- [`SignalGateDecision`](src/contracts/foundation.rs#L16)
- [`SignalModule`](src/contracts/foundation.rs#L24)
- [`SignalContext`](src/contracts/foundation.rs#L65)
- [`ContextualSignalModule`](src/contracts/foundation.rs#L139)
- [`LegacySignalAdapter`](src/contracts/foundation.rs#L164)
- [`SignalInputMask`](src/contracts/foundation.rs#L240)
- [`SignalLifecycleState`](src/contracts/foundation.rs#L309)
- [`SignalWarmupProgress`](src/contracts/foundation.rs#L329)
- [`SignalWarmupRequirement`](src/contracts/foundation.rs#L361)
- [`SignalLifecycle`](src/contracts/foundation.rs#L392)
- [`SignalOutputSemantics`](src/models/registry.rs#L17)
- [`HysteresisPolicy`](src/contracts/foundation.rs#L510)
- [`DebouncePolicy`](src/contracts/foundation.rs#L566)
- [`CooldownPolicy`](src/contracts/foundation.rs#L602)
- [`SignalTransitionKind`](src/evaluation/explanation.rs#L17)
- [`SignalSuppressionReason`](src/evaluation/explanation.rs#L33)
- [`StabilizedSignal`](src/evaluation/explanation.rs#L47)
- [`SignalStabilizer`](src/evaluation/stabilizer.rs#L15)
- [`SignalReasonCode`](src/evaluation/explanation.rs#L68)
- [`SignalInputValue`](src/evaluation/explanation.rs#L186)
- [`SignalThreshold`](src/evaluation/explanation.rs#L223)
- [`SignalConfidenceComponent`](src/evaluation/explanation.rs#L260)
- [`SignalExplanation`](src/evaluation/explanation.rs#L281)
- [`SignalExplanationMode`](src/evaluation/explanation.rs#L370)
- [`ExplainableSignalModule`](src/evaluation/explanation.rs#L405)
- [`SignalParameterKind`](src/models/registry.rs#L45)
- [`SignalParameterValue`](src/models/registry.rs#L31)
- [`SignalParameterDescriptor`](src/models/registry.rs#L59)
- [`SignalDescriptor`](src/models/registry.rs#L125)
- [`SignalConfigValue`](src/models/registry.rs#L151)
- [`SignalConfigParameter`](src/models/registry.rs#L177)
- [`SignalConfig`](src/models/registry.rs#L214)
- [`SignalRegistryError`](src/models/registry.rs#L247)
- [`SignalRegistryResult`](src/models/registry.rs#L354)
- [`SignalFactory`](src/models/registry.rs#L357)
- [`SignalRegistration`](src/models/registry.rs#L362)
- [`SignalRegistry`](src/models/registry.rs#L388)
- [`SignalMarkoutDirection`](src/evaluation/validation.rs#L18)
- [`SignalReplayEvent`](src/evaluation/validation.rs#L53)
- [`SignalValidationConfig`](src/evaluation/validation.rs#L84)
- [`SignalValidationWarning`](src/evaluation/validation.rs#L150)
- [`SignalValidationSample`](src/evaluation/validation.rs#L176)
- [`SignalValidationReport`](src/evaluation/validation.rs#L200)
- [`SignalValidationHarness`](src/evaluation/validation.rs#L409)
- [`SignalCalibrationConfig`](src/evaluation/calibration.rs#L18)
- [`SignalConfidenceCalibrator`](src/evaluation/calibration.rs#L61)
- [`IdentitySignalCalibrator`](src/evaluation/calibration.rs#L68)
- [`SignalCalibrationPoint`](src/evaluation/calibration.rs#L79)
- [`SignalCalibrationCurve`](src/evaluation/calibration.rs#L98)
- [`SignalOutcomeRecord`](src/evaluation/calibration.rs#L157)
- [`SignalCalibrationBin`](src/evaluation/calibration.rs#L231)
- [`SignalRegimeSummary`](src/evaluation/calibration.rs#L251)
- [`SignalCalibrationReport`](src/evaluation/calibration.rs#L267)
- [`SignalCalibrationBinDrift`](src/evaluation/calibration.rs#L341)
- [`SignalCalibrationDriftReport`](src/evaluation/calibration.rs#L361)
- [`SignalOutcomeTracker`](src/evaluation/calibration.rs#L421)
- [`SignalEnsembleDecisionRule`](src/models/ensemble.rs#L17)
- [`SignalEnsembleConflictPolicy`](src/models/ensemble.rs#L36)
- [`SignalEnsembleVetoPolicy`](src/models/ensemble.rs#L49)
- [`SignalEnsemblePolicy`](src/models/ensemble.rs#L62)
- [`SignalEnsembleVote`](src/models/ensemble.rs#L131)
- [`SignalEnsembleConflict`](src/models/ensemble.rs#L205)
- [`SignalEnsembleMetrics`](src/models/ensemble.rs#L218)
- [`SignalEnsembleDecision`](src/models/ensemble.rs#L248)
- [`SignalEnsembleExplanation`](src/models/ensemble.rs#L262)
- [`SignalCheckpoint`](src/persistence/checkpoint.rs#L25)
- [`SignalCheckpointRestorePolicy`](src/persistence/checkpoint.rs#L142)
- [`SignalCheckpointValidationIssue`](src/persistence/checkpoint.rs#L228)
- [`SignalCheckpointValidationReport`](src/persistence/checkpoint.rs#L285)
- [`SignalCheckpointRestoreError`](src/persistence/checkpoint.rs#L302)
- [`CheckpointableSignal`](src/persistence/checkpoint.rs#L313)
- [`SignalRunMode`](src/evaluation/shadow.rs#L18)
- [`SignalRunModeDecision`](src/evaluation/shadow.rs#L33)
- [`SignalShadowSample`](src/evaluation/shadow.rs#L85)
- [`SignalShadowComparisonConfig`](src/evaluation/shadow.rs#L170)
- [`SignalShadowComparisonReport`](src/evaluation/shadow.rs#L199)
- [`SignalShadowRecorder`](src/evaluation/shadow.rs#L290)
- [`FeatureQualityFlags`](src/contracts/features.rs#L16)
- [`FeatureValueKind`](src/contracts/features.rs#L79)
- [`FeatureMissingPolicy`](src/contracts/features.rs#L98)
- [`FeatureDescriptor`](src/contracts/features.rs#L113)
- [`FeatureSchema`](src/contracts/features.rs#L182)
- [`FeatureVectorView`](src/contracts/features.rs#L236)
- [`FeatureVectorValidationIssue`](src/contracts/features.rs#L286)
- [`FeatureVectorValidationReport`](src/contracts/features.rs#L332)
- [`SignalModelKind`](src/models/models.rs#L17)
- [`SignalModelOutputKind`](src/models/models.rs#L36)
- [`SignalModelMetadata`](src/models/models.rs#L49)
- [`SignalModelInputBinding`](src/models/models.rs#L132)
- [`SignalModelOutput`](src/models/models.rs#L159)
- [`ModelBackedSignal`](src/models/models.rs#L199)
- [`DeltaMomentumSignal`](src/models/builtin.rs#L19)
- [`VolumeImbalanceSignal`](src/models/builtin.rs#L106)
- [`CumulativeDeltaSignal`](src/models/builtin.rs#L206)
- [`AbsorptionSignal`](src/models/builtin.rs#L296)
- [`ExhaustionSignal`](src/models/builtin.rs#L403)
- [`SweepDetectionSignal`](src/models/builtin.rs#L502)
- [`CompositeSignal`](src/models/builtin.rs#L610)

Public descriptor constants and functions:

- [`DELTA_MOMENTUM_DESCRIPTOR`](src/models/builtin.rs#L877)
- [`VOLUME_IMBALANCE_DESCRIPTOR`](src/models/builtin.rs#L891)
- [`CUMULATIVE_DELTA_DESCRIPTOR`](src/models/builtin.rs#L905)
- [`ABSORPTION_DESCRIPTOR`](src/models/builtin.rs#L919)
- [`EXHAUSTION_DESCRIPTOR`](src/models/builtin.rs#L933)
- [`SWEEP_DETECTION_DESCRIPTOR`](src/models/builtin.rs#L947)
- [`COMPOSITE_DESCRIPTOR`](src/models/builtin.rs#L961)
- [`built_in_signal_descriptors`](src/models/builtin.rs#L1007)
- [`built_in_signal_registrations`](src/models/builtin.rs#L1012)
- [`built_in_signal_descriptors_json`](src/models/builtin.rs#L1024)
- [`describe_signal`](src/models/builtin.rs#L1017)
- [`validate_signal_replay`](src/evaluation/validation.rs#L460)
- [`validate_signal_replay_events`](src/evaluation/validation.rs#L471)
- [`evaluate_signal_ensemble`](src/models/ensemble.rs#L313)
- [`evaluate_signal_ensemble_explanations`](src/models/ensemble.rs#L374)
- [`validate_signal_checkpoint_restore`](src/persistence/checkpoint.rs#L325)
- [`validate_feature_vector`](src/contracts/features.rs#L349)

Public constructors:

- [`DeltaMomentumSignal::new`](src/models/builtin.rs#L26)
- [`VolumeImbalanceSignal::new`](src/models/builtin.rs#L113)
- [`CumulativeDeltaSignal::new`](src/models/builtin.rs#L213)
- [`AbsorptionSignal::new`](src/models/builtin.rs#L304)
- [`ExhaustionSignal::new`](src/models/builtin.rs#L410)
- [`SweepDetectionSignal::new`](src/models/builtin.rs#L510)
- [`CompositeSignal::new`](src/models/builtin.rs#L616)
- [`SignalCalibrationConfig::new`](src/evaluation/calibration.rs#L29)
- [`SignalCalibrationPoint::new`](src/evaluation/calibration.rs#L88)
- [`SignalCalibrationCurve::new`](src/evaluation/calibration.rs#L104)
- [`SignalOutcomeRecord::new`](src/evaluation/calibration.rs#L182)
- [`SignalOutcomeTracker::new`](src/evaluation/calibration.rs#L428)

[`SignalModule`](src/contracts/foundation.rs#L24) trait methods:

- [`SignalModule::on_analytics`](src/contracts/foundation.rs#L26) consumes an analytics snapshot.
- [`SignalModule::snapshot`](src/contracts/foundation.rs#L28) returns the current signal snapshot.
- [`SignalModule::quality_gate`](src/contracts/foundation.rs#L30) evaluates current data-quality flags.

Signal output uses [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28), with [`SignalState::LongBias`](../of_core/src/analytics/quality.rs#L19), [`SignalState::ShortBias`](../of_core/src/analytics/quality.rs#L21), [`SignalState::Neutral`](../of_core/src/analytics/quality.rs#L17), and [`SignalState::Blocked`](../of_core/src/analytics/quality.rs#L23) as possible states.

### What the public signal surface means

[`SignalModule`](src/contracts/foundation.rs#L24) is the minimal compatibility trait: it receives an analytics
snapshot, maintains only its own deterministic state, returns a
[`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28), and decides whether current [`DataQualityFlags`](../of_core/src/analytics/quality.rs#L43) permit output.
[`ContextualSignalModule`](src/contracts/foundation.rs#L139) adds optional book, timestamp, lifecycle, and host
context without changing existing implementations; [`LegacySignalAdapter`](src/contracts/foundation.rs#L164)
bridges old modules into that richer host.

Descriptors and registry types ([`SignalDescriptor`](src/models/registry.rs#L125), parameter descriptors,
[`SignalRegistry`](src/models/registry.rs#L388), and [`SignalConfig`](src/models/registry.rs#L214)) describe and construct modules from
stable identifiers. They belong to configuration/startup, not the per-event
hot path. Lifecycle, warmup, stabilizer, hysteresis, debounce, and cooldown
types control when a signal may become active and how state flapping is reduced.

Explanation, calibration, validation, ensemble, checkpoint, shadow, feature,
and model types are separate control-plane contracts. They make decisions
inspectable, replayable, calibratable, composable, restorable, or model-backed;
they do not turn a signal into an order and do not bypass quality or risk
controls. The built-in signal structs are deterministic implementations of the
same module contract, and their constructors define the parameters exposed by
descriptors and configuration validation.

## SignalModule Contract

[`SignalModule`](src/contracts/foundation.rs#L24) is the extension point for strategy logic.

- [`SignalModule::on_analytics`](src/contracts/foundation.rs#L26) consumes the latest analytics state and updates internal signal state.
- [`SignalModule::snapshot`](src/contracts/foundation.rs#L28) returns the last computed [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28).
- [`SignalModule::quality_gate`](src/contracts/foundation.rs#L30) tells the runtime whether the signal should be blocked under the current feed-quality conditions.

Recommended implementation rules:

- keep updates deterministic so replay and live runs match
- include human-readable `reason` text in the snapshot when practical
- use `confidence` consistently so downstream hosts can compare modules
- block aggressively on stale, gap, or degraded feed conditions when a strategy should not trade through uncertainty

## Signal Explainability

[`SignalExplanation`](src/evaluation/explanation.rs#L281) is an optional diagnostic payload for audit logs,
dashboards, replay review, and strategy debugging. It preserves the existing
low-latency path: consumers that only need state still call [`SignalModule::snapshot`](src/contracts/foundation.rs#L28), while
hosts that need structured rationale call [`ExplainableSignalModule::explanation`](src/evaluation/explanation.rs#L407)
on modules that implement the extension trait.

An explanation includes:

- [`SignalExplanation::module_id`](src/evaluation/explanation.rs#L283), [`SignalExplanation::state`](src/evaluation/explanation.rs#L285), [`SignalExplanation::confidence_bps`](src/evaluation/explanation.rs#L287), and [`SignalExplanation::quality_flags`](src/evaluation/explanation.rs#L289) copied from the
  explained snapshot;
- a stable [`SignalReasonCode`](src/evaluation/explanation.rs#L68) such as [`SignalReasonCode::DeltaMomentumPositive`](src/evaluation/explanation.rs#L72) or
  [`SignalReasonCode::CompositeNoMajority`](src/evaluation/explanation.rs#L112);
- the existing human-readable [`SignalExplanation::reason`](src/evaluation/explanation.rs#L293) string;
- observed [`SignalInputValue`](src/evaluation/explanation.rs#L186) entries;
- configured [`SignalThreshold`](src/evaluation/explanation.rs#L223) entries;
- optional [`SignalConfidenceComponent`](src/evaluation/explanation.rs#L260) entries.

The built-in modules implement [`ExplainableSignalModule`](src/evaluation/explanation.rs#L405). Custom signal
authors can implement it beside [`SignalModule`](src/contracts/foundation.rs#L24) when they want structured
diagnostics without changing their runtime-facing trait contract.

Example:

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{
    DeltaMomentumSignal, ExplainableSignalModule, SignalModule, SignalReasonCode,
};

let mut signal = DeltaMomentumSignal::new(100);
signal.on_analytics(&AnalyticsSnapshot {
    delta: 125,
    ..Default::default()
});

let explanation = signal.explanation();
assert_eq!(explanation.state, SignalState::LongBias);
assert_eq!(
    explanation.reason_code,
    SignalReasonCode::DeltaMomentumPositive
);
```

For high-volume audit streams, use [`SignalExplanationMode::TransitionsOnly`](src/evaluation/explanation.rs#L375)
to emit explanations only when the signal state changes:

```rust
use of_core::{SignalSnapshot, SignalState};
use of_signals::SignalExplanationMode;

let previous = SignalSnapshot {
    module_id: "delta_momentum_v1",
    state: SignalState::Neutral,
    confidence_bps: 500,
    quality_flags: 0,
    reason: "delta_inside_band".to_string(),
};
let current = SignalSnapshot {
    state: SignalState::LongBias,
    reason: "delta_above_threshold".to_string(),
    ..previous.clone()
};

assert!(SignalExplanationMode::TransitionsOnly
    .should_emit_snapshot(Some(&previous), &current));
```

## Stabilization Policies

[`SignalStabilizer`](src/evaluation/stabilizer.rs#L15) is an opt-in helper for hosts that need to reduce noisy
state transitions before a signal reaches strategy/risk/OMS code.

It does not change built-in signal behavior. A host explicitly creates a
stabilizer, feeds requested [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28) values
into it, and uses the returned emitted snapshot.

Policies:

- [`HysteresisPolicy`](src/contracts/foundation.rs#L510) requires stronger confidence for entries, exits, or
  direct long/short reversals.
- [`DebouncePolicy`](src/contracts/foundation.rs#L566) requires the same candidate state to repeat for a number
  of events and/or remain stable for a time window.
- [`CooldownPolicy`](src/contracts/foundation.rs#L602) suppresses new transitions for configured durations after
  accepted entries, exits, or reversals.

Fail-safe rule:

- `SignalState::Blocked` is accepted immediately. Stabilization must not delay
  a quality/risk block.

Example:

```rust
use of_core::{SignalSnapshot, SignalState};
use of_signals::{
    CooldownPolicy, DebouncePolicy, HysteresisPolicy, SignalStabilizer,
    SignalSuppressionReason,
};

let mut stabilizer = SignalStabilizer::with_policies(
    HysteresisPolicy::new(700, 0, 900),
    DebouncePolicy::new(2, 0),
    CooldownPolicy::new(1_000_000, 0, 2_000_000),
);

let requested = SignalSnapshot {
    module_id: "delta_momentum_v1",
    state: SignalState::LongBias,
    confidence_bps: 800,
    quality_flags: 0,
    reason: "delta_above_threshold".to_string(),
};

let first = stabilizer.stabilize(requested.clone(), 1_000);
assert!(!first.accepted);
assert_eq!(first.suppression_reason, SignalSuppressionReason::DebouncePending);

let second = stabilizer.stabilize(requested, 1_001);
assert!(second.accepted);
assert_eq!(second.emitted.state, SignalState::LongBias);
```

Recommended use:

- keep raw signal modules deterministic and simple;
- apply stabilization in the host, runtime, or strategy layer that owns timing
  policy;
- log both `requested` and `emitted` from [`StabilizedSignal`](src/evaluation/explanation.rs#L47) when reviewing
  suppressed transitions;
- keep policy thresholds explicit per strategy and symbol.

## Contextual Signal Contract

[`ContextualSignalModule`](src/contracts/foundation.rs#L139) is the additive extension point for hosts that have
more context than a single analytics snapshot.

It does not replace [`SignalModule`](src/contracts/foundation.rs#L24). Use it when a signal host needs to pass
symbol identity, book state, data-quality state, timestamps, lifecycle state, or
opaque host tags through one evaluation object.

[`SignalContext`](src/contracts/foundation.rs#L65) is borrowed. This keeps the hot path allocation-light and
avoids cloning book snapshots just to evaluate a signal.

Context fields:

- [`SignalContext::analytics`](src/contracts/foundation.rs#L67): required latest [`AnalyticsSnapshot`](../of_core/src/domain/domain.rs#L112)
- [`SignalContext::data_quality`](src/contracts/foundation.rs#L69): current [`DataQualityFlags`](../of_core/src/analytics/quality.rs#L43)
- [`SignalContext::symbol`](src/contracts/foundation.rs#L71): optional [`SymbolId`](../of_core/src/domain/domain.rs#L15)
- [`SignalContext::book`](src/contracts/foundation.rs#L73): optional [`BookSnapshot`](../of_core/src/domain/domain.rs#L76)
- [`SignalContext::ts_exchange_ns`](src/contracts/foundation.rs#L75): optional exchange timestamp
- [`SignalContext::ts_recv_ns`](src/contracts/foundation.rs#L77): optional local receive/evaluation timestamp
- [`SignalContext::lifecycle_state`](src/contracts/foundation.rs#L79): optional host lifecycle state
- [`SignalContext::extension_tags`](src/contracts/foundation.rs#L81): optional borrowed host-specific key/value tags

Context example:

```rust
use of_core::{AnalyticsSnapshot, DataQualityFlags, SymbolId};
use of_signals::{SignalContext, SignalLifecycleState};

let analytics = AnalyticsSnapshot {
    delta: 150,
    ..Default::default()
};
let symbol = SymbolId {
    venue: "SIM".to_string(),
    symbol: "ES".to_string(),
};

let ctx = SignalContext::new(&analytics, DataQualityFlags::NONE)
    .with_symbol(&symbol)
    .with_timestamps(Some(1_000), Some(1_010))
    .with_lifecycle_state(SignalLifecycleState::Active);

assert_eq!(ctx.symbol.unwrap().symbol, "ES");
```

Legacy adapter example:

```rust
use of_core::{AnalyticsSnapshot, DataQualityFlags, SignalState};
use of_signals::{
    ContextualSignalModule, DeltaMomentumSignal, LegacySignalAdapter,
    SignalContext, DELTA_MOMENTUM_DESCRIPTOR,
};

let mut signal = LegacySignalAdapter::with_descriptor(
    DeltaMomentumSignal::new(100),
    &DELTA_MOMENTUM_DESCRIPTOR,
);

let analytics = AnalyticsSnapshot {
    delta: 150,
    ..Default::default()
};
let ctx = SignalContext::new(&analytics, DataQualityFlags::NONE);

signal.on_context(&ctx);
assert_eq!(signal.snapshot().state, SignalState::LongBias);
assert_eq!(signal.descriptor().unwrap().id, "delta_momentum_v1");
```

Migration rule:

- keep existing [`SignalModule`](src/contracts/foundation.rs#L24) implementations as-is;
- wrap them with [`LegacySignalAdapter`](src/contracts/foundation.rs#L164) when a contextual host requires
  [`ContextualSignalModule`](src/contracts/foundation.rs#L139);
- implement [`ContextualSignalModule`](src/contracts/foundation.rs#L139) directly only when the signal actually
  needs symbol, book, lifecycle, timestamp, or host-extension context.

## Signal Metadata Contract

[`SignalDescriptor`](src/models/registry.rs#L125) is a read-only description of a signal module. It does not
construct or mutate a signal. Use it when an application needs to show users
which signals are compiled in, validate configuration, build dashboard labels,
or document strategy requirements.

Important fields:

- `id` should match the `SignalSnapshot::module_id` emitted by the signal.
- `version` is the descriptor/schema version for the signal definition.
- `required_inputs` declares the context needed by the signal.
- `warmup` declares when output should be considered production-ready.
- `parameters` describes constructor/configuration inputs.
- `output_semantics` tells consumers how to interpret the output.
- `deterministic` records whether replay should match live behavior for the
  same ordered inputs.
- `checkpointable` records whether the current signal implementation exposes
  restorable state.

Descriptor lookup example:

```rust
use of_signals::{
    built_in_signal_descriptors, describe_signal, SignalInputMask,
    SignalParameterValue,
};

let descriptors = built_in_signal_descriptors();
assert!(descriptors.len() >= 7);

let delta = describe_signal("delta_momentum_v1").unwrap();
assert!(delta.required_inputs.contains(SignalInputMask::ANALYTICS));

let threshold = delta.parameter("threshold").unwrap();
assert_eq!(threshold.default, Some(SignalParameterValue::Integer(100)));
```

## Signal Registry And Config Validation

[`SignalRegistry`](src/models/registry.rs#L388) is a startup/configuration helper for hosts that need to
discover signals, validate strategy config, construct built-ins, filter by
available inputs, or export metadata to bindings and dashboards.

It is not part of the per-tick hot path. Signal evaluation still happens through
concrete modules and [`SignalModule`](src/contracts/foundation.rs#L24).

Example:

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{
    SignalConfig, SignalConfigParameter, SignalModule, SignalRegistry,
};

let registry = SignalRegistry::with_built_ins();
let params = [SignalConfigParameter::integer("threshold", 25)];
let config = SignalConfig::with_parameters("delta_momentum_v1", &params);

registry.validate_config(&config)?;
let mut signal = registry.create_signal(&config)?;

signal.on_analytics(&AnalyticsSnapshot {
    delta: 30,
    ..Default::default()
});

assert_eq!(signal.snapshot().state, SignalState::LongBias);
# Ok::<(), of_signals::SignalRegistryError>(())
```

Common registry operations:

- [`SignalRegistry::with_built_ins`](src/models/registry.rs#L401) creates a registry with all bundled
  signals and factories.
- [`SignalRegistry::register`](src/models/registry.rs#L408) adds custom descriptor/factory pairs.
- [`SignalRegistry::descriptor`](src/models/registry.rs#L431) looks up one descriptor by stable id.
- [`SignalRegistry::descriptors_matching_inputs`](src/models/registry.rs#L437) filters descriptors by
  available context.
- [`SignalRegistry::validate_config`](src/models/registry.rs#L452) checks unknown signals, duplicate
  parameters, unknown parameters, type mismatches, and descriptor ranges.
- [`SignalRegistry::validate_config_json`](src/models/registry.rs#L466) preserves the same validation result
  and diagnostic in a stable binding-oriented JSON document.
- [`SignalRegistry::create_signal`](src/models/registry.rs#L482) constructs a boxed [`SignalModule`](src/contracts/foundation.rs#L24) from a
  valid config.
- [`SignalRegistry::descriptors_json`](src/models/registry.rs#L501) exports compact descriptor metadata.

The crate intentionally avoids adding `serde` to the signal core for this
feature. JSON export is generated from static descriptor metadata so binding
layers can expose inventory data without forcing serialization dependencies into
every Rust user.

## Replay Signal Validation

[`SignalValidationHarness`](src/evaluation/validation.rs#L409) validates a signal against ordered analytics
snapshots. It is designed for research, replay review, CI checks, and notebook
workflows, not for the live per-tick decision path.

The harness sequence is explicit:

1. feed the current [`AnalyticsSnapshot`](../of_core/src/domain/domain.rs#L112) into the
   signal;
2. capture the current [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28);
3. compute a future event-horizon markout label only for scoring.

That keeps future prices out of signal evaluation and reduces lookahead-bias
risk in validation code. When timestamp metadata is available, use
[`SignalReplayEvent`](src/evaluation/validation.rs#L53) and [`validate_signal_replay_events`](src/evaluation/validation.rs#L471) to warn on
non-monotonic replay ordering.

Example:

```rust
use of_core::AnalyticsSnapshot;
use of_signals::{
    validate_signal_replay, DeltaMomentumSignal, SignalValidationConfig,
};

let mut signal = DeltaMomentumSignal::new(10);
let events = vec![
    AnalyticsSnapshot {
        delta: 20,
        last_price: 100,
        ..Default::default()
    },
    AnalyticsSnapshot {
        delta: 20,
        last_price: 110,
        ..Default::default()
    },
];

let config = SignalValidationConfig::new(1).with_store_samples(true);
let report = validate_signal_replay(&mut signal, &events, config);

assert_eq!(report.labeled_events, 1);
assert_eq!(report.directional_accuracy_bps(), Some(10_000));
assert!(report.json_summary().contains("\"evaluated_events\":2"));
```

Validation concepts:

- [`SignalMarkoutDirection`](src/evaluation/validation.rs#L18) labels future price movement as `Up`, `Down`, or
  `Flat`.
- [`SignalValidationConfig::markout_horizon_events`](src/evaluation/validation.rs#L86) controls the future event
  offset used for labels.
- [`SignalValidationConfig::flat_price_threshold`](src/evaluation/validation.rs#L88) prevents tiny price changes
  from being counted as directional.
- [`SignalValidationConfig::min_confidence_bps`](src/evaluation/validation.rs#L90) filters weak directional
  predictions from accuracy scoring.
- [`SignalValidationConfig::store_samples`](src/evaluation/validation.rs#L92) retains per-event
  [`SignalValidationSample`](src/evaluation/validation.rs#L176) values for deeper review.
- [`SignalValidationReport::json_summary`](src/evaluation/validation.rs#L258) returns dependency-free JSON for
  Python, notebooks, dashboards, or CI artifacts.
- [`SignalValidationReport::json_report`](src/evaluation/validation.rs#L313) returns the versioned complete report,
  including config, all counters, optional samples, and structured warnings,
  without changing the compact summary schema.

### C, Python, and Java validation facade

The portable facade is intentionally offline and additive. Callers select a
built-in descriptor id, provide typed descriptor parameters, and pass ordered
analytics observations. Native code validates the config, constructs the
registered signal, evaluates each observation before reading its future
markout, and returns schema-versioned JSON. It does not mutate a live
`of_runtime::Engine`, submit orders, or add work to per-tick evaluation.

- C: `of_validate_signal_config_json` and
  `of_validate_signal_replay_json` use caller-owned config/event arrays and a
  library-owned report released with `of_string_free`.
- Python: [`SignalConfig`](src/models/registry.rs#L214), [`SignalConfigParameter`](src/models/registry.rs#L177), `SignalValidationEvent`, and
  [`validate_signal_replay`](src/evaluation/validation.rs#L460) provide the primary parsed research interface.
- Java: [`SignalConfig`](src/models/registry.rs#L214), typed parameter factories, `SignalValidationEvent`, and
  `OrderflowEngine.validateSignalReplay` return an operationally parsed summary
  while retaining the complete JSON for samples and warnings.

Rust custom [`SignalModule`](src/contracts/foundation.rs#L24) implementations continue to use
[`validate_signal_replay`](src/evaluation/validation.rs#L460) directly. The portable facade constructs registered
built-ins only because Rust trait objects and borrowed custom factories are not
a stable cross-language ABI.

## Calibration And Outcome Tracking

[`SignalOutcomeTracker`](src/evaluation/calibration.rs#L421) converts retained validation samples or live/post-trade
outcome records into calibration reports. This helps operators answer a
different question from raw accuracy: when a signal says it is 70% confident,
does it behave like a 70% signal over realized markouts?

The implementation is intentionally lightweight:

- confidence values are basis points (`0..=10_000`), matching the existing
  [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28) convention;
- [`SignalCalibrationReport`](src/evaluation/calibration.rs#L267) uses binned empirical accuracy and expected
  calibration error (ECE);
- [`SignalCalibrationCurve`](src/evaluation/calibration.rs#L98) can map raw heuristic confidence into calibrated
  confidence before reporting;
- [`SignalCalibrationDriftReport`](src/evaluation/calibration.rs#L361) compares a current report to a baseline;
- [`SignalRegimeSummary`](src/evaluation/calibration.rs#L251) keeps per-regime accuracy and confidence summaries;
- no ML, dataframe, or serialization dependency is added to the signal hot
  path.

Example from replay validation:

```rust
use of_core::AnalyticsSnapshot;
use of_signals::{
    validate_signal_replay, DeltaMomentumSignal, SignalCalibrationConfig,
    SignalCalibrationReport, SignalValidationConfig,
};

let mut signal = DeltaMomentumSignal::new(10);
let events = vec![
    AnalyticsSnapshot {
        delta: 20,
        last_price: 100,
        ..Default::default()
    },
    AnalyticsSnapshot {
        delta: -20,
        last_price: 90,
        ..Default::default()
    },
    AnalyticsSnapshot {
        delta: -20,
        last_price: 80,
        ..Default::default()
    },
];

let validation = validate_signal_replay(
    &mut signal,
    &events,
    SignalValidationConfig::new(1).with_store_samples(true),
);
let calibration = SignalCalibrationReport::from_validation_report(
    &validation,
    SignalCalibrationConfig::new(1_000),
);

assert_eq!(calibration.scored_records, 2);
assert_eq!(calibration.accuracy_bps(), Some(5_000));
assert!(calibration.expected_calibration_error_bps > 0);
```

Example with an explicit tracker and drift comparison:

```rust
use of_signals::{
    SignalCalibrationConfig, SignalCalibrationDriftReport,
    SignalMarkoutDirection, SignalOutcomeRecord, SignalOutcomeTracker,
};

let config = SignalCalibrationConfig::new(1_000)
    .with_min_samples_per_bin(1)
    .with_drift_alert_threshold_bps(500);
let mut baseline_tracker = SignalOutcomeTracker::new(config);
baseline_tracker.record(
    SignalOutcomeRecord::new(
        "delta_momentum_v1",
        of_core::SignalState::LongBias,
        8_000,
        Some(SignalMarkoutDirection::Up),
        SignalMarkoutDirection::Up,
        Some(true),
    )
    .with_regime("trend"),
);

let baseline = baseline_tracker.calibration_report();
let mut current_tracker = SignalOutcomeTracker::new(config);
current_tracker.record(
    SignalOutcomeRecord::new(
        "delta_momentum_v1",
        of_core::SignalState::LongBias,
        8_000,
        Some(SignalMarkoutDirection::Up),
        SignalMarkoutDirection::Down,
        Some(false),
    )
    .with_regime("trend"),
);

let drift: SignalCalibrationDriftReport =
    current_tracker.drift_report(&baseline);
assert!(drift.significant);
```

Use calibration reports for research, deployment review, model governance, and
drift monitoring. Do not treat them as an automatic trading permission system:
the strategy host should still apply data-quality, risk, OMS, and venue-health
gates before order submission.

## Ensemble Framework

[`CompositeSignal`](src/models/builtin.rs#L610) remains the simple built-in majority-vote module. The
ensemble framework is a separate additive policy evaluator for strategy hosts
that need more control over how child signal outputs become one decision.

Supported policies:

- [`SignalEnsembleDecisionRule::Majority`](src/models/ensemble.rs#L20) selects the side with more
  directional child votes.
- [`SignalEnsembleDecisionRule::Quorum`](src/models/ensemble.rs#L22) requires a minimum number of votes on
  a side.
- [`SignalEnsembleDecisionRule::Weighted`](src/models/ensemble.rs#L27) uses confidence multiplied by child
  weight, which lets a risk model or slower context model carry more influence.
- [`SignalEnsembleVetoPolicy`](src/models/ensemble.rs#L49) decides whether a blocked/veto child is ignored,
  forces neutral, or forces blocked.
- [`SignalEnsembleConflictPolicy`](src/models/ensemble.rs#L36) handles long/short conflicts with neutral,
  highest-confidence, or highest-weighted-score behavior.

The hot-path input is [`SignalEnsembleVote`](src/models/ensemble.rs#L131), a small copyable value derived
from a [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28). Explanation aggregation is
separate because it owns child [`SignalExplanation`](src/evaluation/explanation.rs#L281) values and is intended for
audit/replay/UI paths.

Majority example:

```rust
use of_core::SignalState;
use of_signals::{
    evaluate_signal_ensemble, SignalEnsemblePolicy, SignalEnsembleVote,
};

let votes = [
    SignalEnsembleVote::new("delta_momentum_v1", SignalState::LongBias, 7_000),
    SignalEnsembleVote::new("volume_imbalance_v1", SignalState::ShortBias, 8_000),
    SignalEnsembleVote::new("cumulative_delta_v1", SignalState::LongBias, 6_000),
];

let decision = evaluate_signal_ensemble(
    "ensemble_v1",
    &votes,
    SignalEnsemblePolicy::majority(),
);

assert_eq!(decision.snapshot.state, SignalState::LongBias);
assert_eq!(decision.metrics.long_votes, 2);
assert_eq!(decision.metrics.short_votes, 1);
```

Weighted and veto-aware example:

```rust
use of_core::{DataQualityFlags, SignalState};
use of_signals::{
    evaluate_signal_ensemble, SignalEnsemblePolicy, SignalEnsembleVote,
    SignalEnsembleVetoPolicy,
};

let votes = [
    SignalEnsembleVote::new("fast_signal", SignalState::LongBias, 6_000)
        .with_weight_bps(2_000),
    SignalEnsembleVote::new("slow_signal", SignalState::ShortBias, 9_000)
        .with_weight_bps(10_000),
    SignalEnsembleVote::new("risk_veto", SignalState::Blocked, 0)
        .with_quality_flags(DataQualityFlags::STALE_FEED.bits()),
];

let blocked = evaluate_signal_ensemble(
    "ensemble_v1",
    &votes,
    SignalEnsemblePolicy::weighted(8_000),
);
assert_eq!(blocked.snapshot.state, SignalState::Blocked);

let ignored_veto = evaluate_signal_ensemble(
    "ensemble_v1",
    &votes,
    SignalEnsemblePolicy::weighted(8_000)
        .with_veto_policy(SignalEnsembleVetoPolicy::Ignore),
);
assert_eq!(ignored_veto.snapshot.state, SignalState::ShortBias);
```

Explanation aggregation example:

```rust
use of_core::SignalState;
use of_signals::{
    evaluate_signal_ensemble_explanations, SignalEnsemblePolicy,
    SignalExplanation, SignalReasonCode,
};

let children = vec![
    SignalExplanation::new(
        "delta_momentum_v1",
        SignalState::LongBias,
        8_000,
        0,
        SignalReasonCode::DeltaMomentumPositive,
        "delta_above_threshold",
    ),
    SignalExplanation::new(
        "volume_imbalance_v1",
        SignalState::LongBias,
        7_000,
        0,
        SignalReasonCode::BuyVolumeImbalance,
        "buy_volume_imbalance",
    ),
];

let ensemble = evaluate_signal_ensemble_explanations(
    "ensemble_v1",
    children,
    &[10_000, 5_000],
    SignalEnsemblePolicy::majority(),
);
let explanation = ensemble.explanation();

assert_eq!(ensemble.decision.snapshot.state, SignalState::LongBias);
assert_eq!(explanation.reason_code, SignalReasonCode::EnsembleLongSelected);
```

Recommended use:

- use [`CompositeSignal`](src/models/builtin.rs#L610) when a simple built-in majority signal is enough;
- use [`evaluate_signal_ensemble`](src/models/ensemble.rs#L313) when host code already owns child snapshots and
  needs explicit policy control;
- keep veto semantics conservative for live trading paths;
- log [`SignalEnsembleMetrics`](src/models/ensemble.rs#L218) when reviewing why an ensemble changed state;
- use explanation aggregation outside the low-latency path.

## Persistence And Shadow Mode

Production hosts often need deterministic signal restarts and safe live testing
for candidate signals. `of_signals` now exposes the primitives for that without
forcing persistence, serialization, threading, or OMS responsibilities into the
signal crate.

Checkpointing:

- [`SignalCheckpoint`](src/persistence/checkpoint.rs#L25) stores versioned checkpoint metadata plus opaque
  signal-owned payload bytes.
- [`SignalCheckpointRestorePolicy`](src/persistence/checkpoint.rs#L142) describes what a host expects before
  restore is allowed.
- [`validate_signal_checkpoint_restore`](src/persistence/checkpoint.rs#L325) checks schema version, signal id,
  signal version, config hash, symbol, calibration id, and timestamp ordering.
- [`CheckpointableSignal`](src/persistence/checkpoint.rs#L313) is an optional extension trait for custom signal
  implementations that can save and restore state.

Checkpoint example:

```rust
use of_core::SignalState;
use of_signals::{
    validate_signal_checkpoint_restore, SignalCheckpoint,
    SignalCheckpointRestorePolicy,
};

let checkpoint = SignalCheckpoint::new(
    "custom_signal_v1",
    "1",
    SignalState::LongBias,
)
.with_config_hash(42)
.with_timestamps(1_000, 2_000)
.with_payload(vec![1, 2, 3]);

let policy = SignalCheckpointRestorePolicy::new()
    .with_signal("custom_signal_v1", "1")
    .with_config_hash(42)
    .with_min_last_update_ns(1_500);

let report = validate_signal_checkpoint_restore(&checkpoint, &policy);
assert!(report.valid);
```

Run modes:

- [`SignalRunMode::Active`](src/evaluation/shadow.rs#L21) computes output and allows strategy/risk consumers
  to use it.
- [`SignalRunMode::Shadow`](src/evaluation/shadow.rs#L23) computes and records output but marks it
  non-trading.
- [`SignalRunMode::RecordOnly`](src/evaluation/shadow.rs#L25) records inputs/features but lets hosts skip an
  expensive candidate signal.
- [`SignalRunMode::Disabled`](src/evaluation/shadow.rs#L27) does not evaluate or record.

Shadow comparison example:

```rust
use of_core::{SignalSnapshot, SignalState};
use of_signals::{
    SignalMarkoutDirection, SignalShadowComparisonConfig, SignalShadowRecorder,
    SignalShadowSample,
};

let production = SignalSnapshot {
    module_id: "production_v1",
    state: SignalState::LongBias,
    confidence_bps: 6_000,
    quality_flags: 0,
    reason: "prod_long".to_string(),
};
let candidate = SignalSnapshot {
    module_id: "candidate_v2",
    state: SignalState::ShortBias,
    confidence_bps: 8_000,
    quality_flags: 0,
    reason: "candidate_short".to_string(),
};

let mut recorder = SignalShadowRecorder::new(
    SignalShadowComparisonConfig::new().with_store_samples(true),
);
recorder.record(
    SignalShadowSample::compare(0, production, candidate)
        .with_markout(SignalMarkoutDirection::Down),
);

let report = recorder.report();
assert_eq!(report.state_disagreements, 1);
assert_eq!(report.candidate_accuracy_bps(), Some(10_000));
```

Operational guidance:

- validate checkpoint metadata before calling custom restore code;
- fail closed and warm up from live/replay data when validation fails;
- keep shadow output out of strategy/risk/OMS decisions;
- compare shadow output asynchronously when latency isolation matters;
- treat A/B reports as evidence for promotion, not automatic promotion logic.

## Feature Vectors And Model Metadata

`of_signals` exposes a dependency-free feature-vector contract for advanced
analytics and optional model-backed signals. It does not ship an ML runtime or
force an ONNX/TensorRT dependency into the default crate. Optional crates or
host applications can implement inference using the metadata and traits here.

Feature-vector building blocks:

- [`FeatureDescriptor`](src/contracts/features.rs#L113) describes one ordered feature id, value kind, unit,
  missing-value policy, range, and freshness.
- [`FeatureSchema`](src/contracts/features.rs#L182) names and versions the ordered feature set consumed by a
  signal or model.
- [`FeatureVectorView`](src/contracts/features.rs#L236) borrows values and quality flags in schema order.
- [`FeatureQualityFlags`](src/contracts/features.rs#L16) records missing, stale, out-of-range, imputed, and
  degraded values.
- [`validate_feature_vector`](src/contracts/features.rs#L349) checks length, missing-value policy, ranges,
  freshness, and aggregate quality.

Feature-vector example:

```rust
use of_signals::{
    validate_feature_vector, FeatureDescriptor, FeatureQualityFlags,
    FeatureSchema, FeatureValueKind, FeatureVectorView,
};

let schema = FeatureSchema::new("orderflow_features", "1")
    .with_feature(
        FeatureDescriptor::new("delta", FeatureValueKind::Integer)
            .with_unit("contracts")
            .with_range(-10_000.0, 10_000.0),
    )
    .with_feature(
        FeatureDescriptor::new("imbalance_bps", FeatureValueKind::BasisPoints)
            .with_unit("bps")
            .with_range(-10_000.0, 10_000.0)
            .with_freshness_ns(1_000),
    );

let values = [125.0, 2_500.0];
let quality = [FeatureQualityFlags::NONE, FeatureQualityFlags::NONE];
let view = FeatureVectorView::new(&schema, &values, &quality, 1_000);

let report = validate_feature_vector(&view, Some(1_500));
assert!(report.valid);
assert_eq!(view.value("delta"), Some(125.0));
```

Model metadata:

- [`SignalModelMetadata`](src/models/models.rs#L49) tracks model id/version, model kind, expected feature
  schema id/version, artifact hash, training window, calibration id, output
  kind, and determinism.
- [`SignalModelInputBinding`](src/models/models.rs#L132) checks whether ordered model inputs exist in a
  schema.
- [`SignalModelOutput`](src/models/models.rs#L159) is a dependency-free output carrier for state,
  confidence, optional score, and reason.
- [`ModelBackedSignal`](src/models/models.rs#L199) is an optional extension trait for crates or hosts that
  run inference.

Model metadata example:

```rust
use of_signals::{
    FeatureDescriptor, FeatureSchema, FeatureValueKind, SignalModelInputBinding,
    SignalModelKind, SignalModelMetadata, SignalModelOutputKind,
};

let schema = FeatureSchema::new("orderflow_features", "1")
    .with_feature(FeatureDescriptor::new("delta", FeatureValueKind::Integer))
    .with_feature(FeatureDescriptor::new("vwap", FeatureValueKind::Price));

let metadata = SignalModelMetadata::new(
    "microstructure_model",
    "2026-07-15",
    "orderflow_features",
    "1",
)
.with_model_kind(SignalModelKind::Onnx)
.with_artifact_hash("sha256:abc")
.with_output_kind(SignalModelOutputKind::DirectionalProbabilities);

let binding = SignalModelInputBinding::new(
    "features",
    vec!["delta".to_string(), "vwap".to_string()],
);

assert!(binding.is_compatible_with(&schema));
assert_eq!(metadata.feature_schema_id, "orderflow_features");
```

Operational guidance:

- keep feature ids stable and version schema changes explicitly;
- validate feature vectors before inference;
- include timestamps to avoid point-in-time leakage in replay and training;
- keep heavy model runtimes in optional crates or host applications;
- record model metadata with shadow reports and checkpoints when promoting a
  candidate signal.

Custom descriptor example:

```rust
use of_signals::{
    SignalDescriptor, SignalInputMask, SignalOutputSemantics,
    SignalParameterDescriptor, SignalWarmupRequirement,
};

const PARAMS: &[SignalParameterDescriptor] = &[
    SignalParameterDescriptor::integer(
        "lookback_events",
        "Number of events used by the custom signal.",
        Some(32),
        Some(1),
        Some(10_000),
    ),
];

let descriptor = SignalDescriptor::new(
    "custom_signal_v1",
    "Custom Signal",
    "1",
    "Example custom signal descriptor.",
)
.with_required_inputs(SignalInputMask::ANALYTICS | SignalInputMask::DATA_QUALITY)
.with_warmup(SignalWarmupRequirement::Events(32))
.with_parameters(PARAMS)
.with_output_semantics(SignalOutputSemantics::DirectionalBias)
.with_checkpointable(true);

assert_eq!(descriptor.id, "custom_signal_v1");
```

## Signal Lifecycle And Warmup

[`SignalLifecycle`](src/contracts/foundation.rs#L392) is a small utility for production wrappers that need to
avoid using a signal before enough data has arrived.

It is not automatically wired into existing built-ins because that would change
runtime behavior. Instead, it gives host applications and future contextual
signal wrappers a deterministic lifecycle model.

Lifecycle example:

```rust
use of_signals::{
    SignalLifecycle, SignalLifecycleState, SignalWarmupRequirement,
};

let mut lifecycle = SignalLifecycle::new(SignalWarmupRequirement::Events(2));
assert_eq!(lifecycle.state(), SignalLifecycleState::WarmingUp);

lifecycle.record_event();
assert_eq!(lifecycle.state(), SignalLifecycleState::WarmingUp);

lifecycle.record_event();
assert_eq!(lifecycle.state(), SignalLifecycleState::Active);
```

Lifecycle states:

- `Initializing`: object exists but is not evaluating yet.
- `WarmingUp`: data is flowing, but the warmup requirement is not met.
- `Active`: output can be consumed normally.
- `Degraded`: output exists but should be treated cautiously.
- `Blocked`: output must not be used for trading decisions.
- `CoolingDown`: output is intentionally suppressing rapid transitions.
- `Disabled`: evaluation is configured off.

## Constructor Parameter Reference

- [`DeltaMomentumSignal::new`](src/models/builtin.rs#L26) takes an absolute `delta` threshold.
- [`VolumeImbalanceSignal::new`](src/models/builtin.rs#L113) takes an absolute session `buy_volume - sell_volume` threshold.
- [`CumulativeDeltaSignal::new`](src/models/builtin.rs#L213) takes an absolute `cumulative_delta` threshold.
- [`AbsorptionSignal::new`](src/models/builtin.rs#L304) takes:
  - `threshold`: directional pressure required before checking for absorption
  - `price_band`: max distance from POC/value location used by the heuristic
- [`ExhaustionSignal::new`](src/models/builtin.rs#L410) takes an absolute delta threshold for stalled reversal detection.
- [`SweepDetectionSignal::new`](src/models/builtin.rs#L510) takes:
  - `threshold`: directional delta threshold
  - `breakout_ticks`: minimum break outside value area
- [`CompositeSignal::new`](src/models/builtin.rs#L616) takes owned child modules and aggregates their votes.

## Delta Momentum Strategy

[`DeltaMomentumSignal`](src/models/builtin.rs#L19) is a reference implementation that:

- emits `LongBias` when `delta >= threshold`
- emits `ShortBias` when `delta <= -threshold`
- emits `Neutral` otherwise
- emits `Blocked` in runtime when quality gate fails

## Volume Imbalance Strategy

[`VolumeImbalanceSignal`](src/models/builtin.rs#L106) is a reference implementation that:

- compares session `buy_volume - sell_volume` against an absolute threshold
- emits `LongBias` when buy pressure dominates
- emits `ShortBias` when sell pressure dominates
- remains `Neutral` while the session imbalance stays inside the configured band

## Cumulative Delta Strategy

[`CumulativeDeltaSignal`](src/models/builtin.rs#L206) is a session-bias module that:

- compares `cumulative_delta` against an absolute threshold
- emits `LongBias` when session delta remains strongly positive
- emits `ShortBias` when session delta remains strongly negative
- remains `Neutral` while cumulative delta stays inside the configured band

## Absorption Strategy

[`AbsorptionSignal`](src/models/builtin.rs#L296) is a heuristic module that:

- looks for strong directional delta that fails to move price away from POC
- emits `LongBias` on sell absorption near POC
- emits `ShortBias` on buy absorption near POC

## Exhaustion Strategy

[`ExhaustionSignal`](src/models/builtin.rs#L403) is a heuristic reversal module that:

- looks for strong directional delta that stalls back near POC
- emits `ShortBias` when buying appears exhausted
- emits `LongBias` when selling appears exhausted

## Sweep Detection Strategy

[`SweepDetectionSignal`](src/models/builtin.rs#L502) is a breakout module that:

- looks for strong delta alongside a break outside value area
- emits `LongBias` on upside sweeps
- emits `ShortBias` on downside sweeps

## Composite Strategy

[`CompositeSignal`](src/models/builtin.rs#L610) combines multiple child modules and:

- updates each child on the same analytics snapshot
- emits the majority directional view when one side has more votes
- remains `Neutral` when there is no directional majority

## Output Interpretation

All built-in modules return [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28), which downstream runtimes and bindings expose unchanged.

- `state` is the durable directional state
- `confidence` is a normalized score chosen by the module
- `reason` is short human-readable rationale
- `quality_flags` echoes the quality context that contributed to blocking or caution

Built-in modules are intentionally heuristic rather than venue-specific alpha models.
They are meant as production-ready references and defaults, not as the only strategy approach.

## Quick Example

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{DeltaMomentumSignal, SignalModule};

let mut signal = DeltaMomentumSignal::new(100);
signal.on_analytics(&AnalyticsSnapshot {
    delta: 150,
    ..Default::default()
});

let snapshot = signal.snapshot();
assert!(matches!(snapshot.state, SignalState::LongBias));
```

## Alternative Module Example

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{SignalModule, VolumeImbalanceSignal};

let mut signal = VolumeImbalanceSignal::new(100);
signal.on_analytics(&AnalyticsSnapshot {
    buy_volume: 350,
    sell_volume: 200,
    ..Default::default()
});

let snapshot = signal.snapshot();
assert!(matches!(snapshot.state, SignalState::LongBias));
```

## Composite Example

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{
    CompositeSignal, CumulativeDeltaSignal, DeltaMomentumSignal, SignalModule,
    VolumeImbalanceSignal,
};

let mut signal = CompositeSignal::new(vec![
    Box::new(DeltaMomentumSignal::new(100)),
    Box::new(VolumeImbalanceSignal::new(100)),
    Box::new(CumulativeDeltaSignal::new(150)),
]);
signal.on_analytics(&AnalyticsSnapshot {
    delta: 200,
    cumulative_delta: 250,
    buy_volume: 400,
    sell_volume: 100,
    ..Default::default()
});

let snapshot = signal.snapshot();
assert!(matches!(snapshot.state, SignalState::LongBias));
```

## Quality Gate Example

```rust
use of_core::DataQualityFlags;
use of_signals::{DeltaMomentumSignal, SignalGateDecision, SignalModule};

let signal = DeltaMomentumSignal::default();
let gate = signal.quality_gate(DataQualityFlags::SEQUENCE_GAP);
assert_eq!(gate, SignalGateDecision::Block);
```

## Implementing Your Own Signal Module

Implement [`SignalModule`](src/contracts/foundation.rs#L24) and keep it:

- deterministic (important for replay parity)
- explicit about confidence and reason fields
- strict about quality gating for unsafe feed states
- compatible with the stable [`SignalSnapshot`](../of_core/src/analytics/quality.rs#L28) contract so bindings and FFI callers keep working

## Real-World Use Cases

### 1. Gate entries on feed quality

Even a simple threshold signal becomes materially safer when [`SignalModule::quality_gate`](src/contracts/foundation.rs#L30)
blocks action during stale, gap, or degraded feed states.

### 2. Build multi-factor orderflow strategies

Use several modules together to express:

- context: [`CumulativeDeltaSignal`](src/models/builtin.rs#L206)
- trigger: [`SweepDetectionSignal`](src/models/builtin.rs#L502)
- reversal filter: [`AbsorptionSignal`](src/models/builtin.rs#L296) or [`ExhaustionSignal`](src/models/builtin.rs#L403)

### 3. Keep strategy logic deterministic in replay

Because modules consume normalized analytics instead of live provider payloads,
the same module can be replayed over historical sessions and compared to live
behavior with much less drift.

## Strategy Pattern: Composite Confirmation

A practical strategy stack often looks like:

1. [`CumulativeDeltaSignal`](src/models/builtin.rs#L206) for directional regime bias
2. [`VolumeImbalanceSignal`](src/models/builtin.rs#L106) for immediate orderflow pressure
3. [`SweepDetectionSignal`](src/models/builtin.rs#L502) for breakout confirmation
4. [`CompositeSignal`](src/models/builtin.rs#L610) to require majority confirmation

## Detailed Example: Build A Composite Intraday Bias Module

```rust
use of_core::{AnalyticsSnapshot, DataQualityFlags, SignalState};
use of_signals::{
    CompositeSignal, CumulativeDeltaSignal, SweepDetectionSignal, SignalGateDecision,
    SignalModule, VolumeImbalanceSignal,
};

fn main() {
    let mut signal = CompositeSignal::new(vec![
        Box::new(CumulativeDeltaSignal::new(400)),
        Box::new(VolumeImbalanceSignal::new(150)),
        Box::new(SweepDetectionSignal::new(200, 4)),
    ]);

    let analytics = AnalyticsSnapshot {
        buy_volume: 900,
        sell_volume: 500,
        delta: 400,
        cumulative_delta: 650,
        last_price: 505_075,
        point_of_control: 505_000,
        value_area_low: 504_750,
        value_area_high: 505_050,
        ..Default::default()
    };

    if signal.quality_gate(DataQualityFlags::NONE) == SignalGateDecision::Pass {
        signal.on_analytics(&analytics);
        let snapshot = signal.snapshot();
        if matches!(snapshot.state, SignalState::LongBias) {
            println!("long bias: {}", snapshot.reason);
        }
    }
}
```

## Detailed Example: Write Your Own Signal Module

```rust
use of_core::{AnalyticsSnapshot, DataQualityFlags, SignalSnapshot, SignalState};
use of_signals::{SignalGateDecision, SignalModule};

struct POCReclaimSignal {
    last: SignalSnapshot,
}

impl Default for POCReclaimSignal {
    fn default() -> Self {
        Self {
            last: SignalSnapshot {
                module_id: "poc_reclaim_v1",
                state: SignalState::Neutral,
                confidence_bps: 0,
                quality_flags: 0,
                reason: "init".to_string(),
            },
        }
    }
}

impl SignalModule for POCReclaimSignal {
    fn on_analytics(&mut self, analytics: &AnalyticsSnapshot) {
        let state = if analytics.delta > 200 && analytics.point_of_control >= analytics.value_area_low {
            SignalState::LongBias
        } else if analytics.delta < -200 && analytics.point_of_control <= analytics.value_area_high {
            SignalState::ShortBias
        } else {
            SignalState::Neutral
        };

        self.last = SignalSnapshot {
            module_id: "poc_reclaim_v1",
            state,
            confidence_bps: 7000,
            reason: "POC reclaim heuristic".to_string(),
            quality_flags: 0,
        };
    }

    fn snapshot(&self) -> SignalSnapshot {
        self.last.clone()
    }

    fn quality_gate(&self, flags: DataQualityFlags) -> SignalGateDecision {
        if flags.intersects(
            DataQualityFlags::STALE_FEED
                | DataQualityFlags::SEQUENCE_GAP
                | DataQualityFlags::ADAPTER_DEGRADED,
        ) {
            SignalGateDecision::Block
        } else {
            SignalGateDecision::Pass
        }
    }
}
```

## Source organization

| Area | Source and Tests | Responsibility |
| --- | --- | --- |
| Public facade and tests | [`src/lib.rs`](src/lib.rs), [`src/testing/tests.rs`](src/testing/tests.rs) | Re-exports the public contracts and modules; includes the crate's unit-test suite. |
| Signal contracts | [`src/contracts/foundation.rs`](src/contracts/foundation.rs) | Defines the signal traits, context, gate decisions, lifecycle and warmup contracts, descriptors, and legacy adapter. |
| Feature and model contracts | [`src/contracts/features.rs`](src/contracts/features.rs), [`src/models/models.rs`](src/models/models.rs) | Defines feature schemas/vectors and model metadata, bindings, outputs, and model-backed signal contracts. |
| Built-in signal models | [`src/models/builtin.rs`](src/models/builtin.rs) | Implements the built-in directional signals, their descriptors, parameters, and shared construction/validation helpers. |
| Registry and configuration | [`src/models/registry.rs`](src/models/registry.rs) | Validates signal configuration, registers factories, discovers descriptors, and constructs configured modules. |
| Explainability and stabilization | [`src/evaluation/explanation.rs`](src/evaluation/explanation.rs), [`src/evaluation/stabilizer.rs`](src/evaluation/stabilizer.rs) | Defines structured explanations, reason codes, thresholds, parameter metadata, hysteresis, debounce, and cooldown behavior. |
| Replay validation | [`src/evaluation/validation.rs`](src/evaluation/validation.rs) | Scores replayed signals against future-event markouts and reports warnings, samples, and summaries. |
| Calibration and outcomes | [`src/evaluation/calibration.rs`](src/evaluation/calibration.rs) | Tracks realized outcomes, confidence calibration curves, regime summaries, and calibration drift. |
| Ensembles | [`src/models/ensemble.rs`](src/models/ensemble.rs) | Combines child snapshots using weighted, quorum, majority, or veto-aware decision policies and explanations. |
| Shadow evaluation | [`src/evaluation/shadow.rs`](src/evaluation/shadow.rs) | Records candidate outputs and compares them with production signal outputs. |
| Checkpoint contracts | [`src/persistence/checkpoint.rs`](src/persistence/checkpoint.rs) | Defines versioned signal checkpoint metadata and restore-validation contracts. |
| Built-in checkpoint codec | [`src/persistence/builtin_checkpoint/mod.rs`](src/persistence/builtin_checkpoint/mod.rs), [`wire.rs`](src/persistence/builtin_checkpoint/wire.rs), [`independent.rs`](src/persistence/builtin_checkpoint/independent.rs) | Encodes and validates native threshold-signal state, then reconstructs independent models for restore. |
| Checkpoint integration tests | [`tests/persistence/builtin_checkpoint.rs`](tests/persistence/builtin_checkpoint.rs) | Verifies built-in checkpoint round trips, validation failures, and state-preserving restore behavior. |

## Restoring native threshold signals

Delta momentum, volume imbalance, cumulative delta, absorption, exhaustion and
sweep detection implement [`CheckpointableSignal`](src/persistence/checkpoint.rs#L313) and expose [`DeltaMomentumSignal::try_checkpoint`](src/persistence/builtin_checkpoint/mod.rs#L93).
Their discovery descriptors now report checkpoint capability. The six concrete
types are cloneable; existing constructors, evaluation and quality policy remain
unchanged. Dynamic composite/custom modules still need their own state contract;
[`CompositeSignal`](src/models/builtin.rs#L610) does not advertise checkpoint support.

```rust
use of_core::AnalyticsSnapshot;
use of_signals::{CheckpointableSignal, DeltaMomentumSignal, SignalModule};
let mut original = DeltaMomentumSignal::new(100);
original.on_analytics(&AnalyticsSnapshot { delta: 200, ..Default::default() });
let checkpoint = original.try_checkpoint()?;
let mut restored = DeltaMomentumSignal::new(100);
restored.restore_checkpoint(&checkpoint).unwrap();
assert_eq!(original.snapshot().state, restored.snapshot().state);
# Ok::<(), of_signals::BuiltinCheckpointError>(())
```

The fixed 83/91-byte little-endian payload includes its own schema version,
exact constructor parameters and all eight native analytics fields. Restore
checks the existing outer metadata schema, exact module/version, configuration
fingerprint **and actual parameter bytes**, then validates model arithmetic and
recomputes state, confidence, quality and reason on an independent candidate.
Only a matching candidate replaces the receiver. Every returned restore error
preserves its prior state/configuration. Active and inactive arithmetic branches
follow the model's existing short-circuit rules, including zero thresholds.

Use [`DeltaMomentumSignal::try_checkpoint`](src/persistence/builtin_checkpoint/mod.rs#L93) for explicit invalid-state or payload-reservation errors. [`CheckpointableSignal::restore_checkpoint`](src/persistence/checkpoint.rs#L318) restores validated state.
Negative configuration and unsafe evaluation arithmetic cannot produce restorable
state. The existing infallible trait method returns a `Blocked` checkpoint with
reason `unsupported_builtin_checkpoint` and an empty payload when capture fails;
restoring that marker returns `UnsupportedPayload`. Capture never changes the
model. Calibration/lifecycle-bearing payloads are unsupported by these six models.

The fingerprint detects configuration mismatch; it is not authentication.
Hosts must validate symbol/timestamp/WAL/recovery context and durable checksums
separately. Native checkpoints contain model state before runtime quality gating;
per-symbol runtime caches and enforced consumer readiness are separate owners.
The sealed `NativeCheckpointSignal` trait independently reconstructs these six
models from validated checkpoints under the receiver's exact parameters. It
constructs a fresh model without evaluating or cloning the receiver's current
analytics. This supports detached complete-runtime restoration in `of_runtime`;
custom/composite models remain unsupported by that runtime contract.
[`NativeCheckpointSignal::fresh_configured`](src/persistence/builtin_checkpoint/independent.rs#L27) also exposes initial independent model state for an explicitly
acknowledged analytics reset. It copies exact parameters without evaluating
current observations; fallible checkpoint capture/restore validates parameters.
