//! Runtime engine for composing adapters, analytics, signals, persistence, and safety.
//!
//! The crate owns lifecycle and orchestration across provider-neutral market events, analytics
//! state, signal evaluation, recovery, and operational controls. Adapter and signal implementations
//! are supplied through their public contracts; this crate coordinates them but does not own venue
//! sockets or exchange credentials.
//!
//! Key declarations and helpers are `config`, `engine`, `wire_discovery`. The file is grouped under
//! `crates/of_runtime/src`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

#![doc = include_str!("../README.md")]

#[path = "config/config.rs"]
mod config;
#[path = "engine/engine.rs"]
mod engine;
#[path = "observability/wire_discovery.rs"]
mod wire_discovery;

pub use wire_discovery::{wire_profile_inventory_json, wire_profile_json};

pub use config::{
    load_engine_config_from_path, load_engine_config_report_from_path, validate_startup_config,
    ConfigCompatibilityMode, ConfigLoadReport,
};
pub use engine::{
    adapter_inventory_json, build_default_engine, signal_descriptor_inventory_json,
    AdapterAggregateHealth, AdapterHandle, AdapterRestartPolicy, AdapterRestartStatus,
    AdapterSupervisor, AdapterSupervisorConfig, AdapterSupervisorError, AdapterSupervisorSnapshot,
    ConfigReloadError, ConfigReloadField, ConfigReloadPlan, ConfigReloadReport, DefaultEngine,
    Engine, EngineConfig, ExternalFeedPolicy, IngressPolicy, ManualRuntimeClock,
    PrometheusTextExporter, RuntimeAdapterStatus, RuntimeCheckpointReport, RuntimeClock,
    RuntimeError, RuntimeFault, RuntimeFaultPlan, RuntimeFaultPlanError, RuntimeFaultReport,
    RuntimeLatencyHistogramSnapshot, RuntimeMetricsExporter, RuntimeMetricsSnapshot,
    RuntimeReadiness, RuntimeStateHash, SubscriptionBatchError, SubscriptionBatchPlan,
    SubscriptionBatchPolicy, SubscriptionBatchReport, SubscriptionChange, SubscriptionItemResult,
    SubscriptionOutcome, SupervisedAdapterEvent, SupervisedAdapterState, SupervisedAdapterStatus,
    SystemRuntimeClock, MAX_SUBSCRIPTION_BATCH_ITEMS, MAX_SUBSCRIPTION_COMPONENT_BYTES,
    RUNTIME_LATENCY_BUCKETS_NS, RUNTIME_STATE_HASH_SCHEMA_VERSION,
};
#[cfg(feature = "async-supervisor")]
pub use engine::{
    AsyncAdapterSupervisor, AsyncAdapterSupervisorConfig, AsyncAdapterSupervisorHandle,
    AsyncEventPollError, AsyncSupervisorError, AsyncSupervisorShutdownReport,
};

// Additive source telemetry; legacy metrics snapshots and exporters are unchanged.
pub use engine::{
    source_metrics_prometheus, RuntimeAsyncQueueSnapshot, RuntimeLatencyStage, RuntimeSourceKind,
    RuntimeSourceMetricsSnapshot, RuntimeSourceReadiness,
};

#[cfg(test)]
pub(crate) use engine::rotated_path;

/// Shared scoped readiness admission contracts.
pub use of_readiness as readiness;

/// Signal output carrying its readiness epoch for execution admission.
pub use engine::ReadinessSignalSnapshot;

/// Complete native runtime checkpoint capture and isolated restore contracts.
pub use engine::{
    RuntimeCheckpointLimits, RuntimeRestoreError, RuntimeRestorePlan, RuntimeRestoreReport,
    RuntimeStateCheckpoint, RUNTIME_CHECKPOINT_SCHEMA_VERSION,
};

/// Independent source/partition/instrument reservations and native processing.
pub use engine::{
    IsolatedRuntime, IsolationBudget, IsolationDrainReport, IsolationError, IsolationGroupSnapshot,
    IsolationPartition, IsolationRecoveryTicket, IsolationRestorePlan, IsolationScope,
    IsolationScopeLimits, IsolationScopeSnapshot, IsolationSequencePolicy, IsolationSource,
    IsolationState,
};

/// Explicit bounded snapshot baselines that discard incomplete analytics history.
pub use engine::{
    IsolationSnapshotResetBoundary, IsolationSnapshotResetPlan, IsolationSnapshotResetReport,
};

/// Owned bounded-wait shutdown and explicit drain/durability diagnostics.
pub use engine::{
    RuntimeShutdownFailure, RuntimeShutdownPhase, RuntimeShutdownPolicy, RuntimeShutdownReason,
    RuntimeShutdownReport, RuntimeShutdownStartError, RuntimeShutdownStartFailure,
    RuntimeShutdownTask,
};

/// Owned Binance REST/stream recovery driving and scoped native publication.
#[cfg(feature = "binance-recovery")]
pub use engine::{
    BinanceRecoveryDriver, BinanceRecoveryMetadata, BinanceRecoveryPollReport,
    BinanceRuntimeRecoveryError,
};

/// Owned CME recovery driving and scoped native publication.
#[cfg(feature = "cme-recovery")]
pub use engine::{
    CmeMdpRecoveryDriver, CmeRecoveryMetadata, CmeRecoveryPollReport, CmeRuntimeRecoveryError,
};

/// Owned Nasdaq recovery, metadata admission and scoped consumer publication.
#[cfg(feature = "nasdaq-recovery")]
pub use engine::{
    NasdaqRecoveryDriver, NasdaqRecoveryPermissions, NasdaqRecoveryPollReport,
    NasdaqRuntimeRecoveryError,
};

#[cfg(test)]
include!("testing/tests.rs");
