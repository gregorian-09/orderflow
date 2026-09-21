#![doc = include_str!("../README.md")]

mod config;
mod engine;

pub use config::{
    load_engine_config_from_path, load_engine_config_report_from_path, validate_startup_config,
    ConfigCompatibilityMode, ConfigLoadReport,
};
pub use engine::{
    adapter_inventory_json, build_default_engine, signal_descriptor_inventory_json,
    AdapterAggregateHealth, AdapterHandle, AdapterRestartPolicy, AdapterRestartStatus,
    AdapterSupervisor, AdapterSupervisorConfig, AdapterSupervisorError, AdapterSupervisorSnapshot,
    DefaultEngine, Engine, EngineConfig, ExternalFeedPolicy, IngressPolicy, ManualRuntimeClock,
    PrometheusTextExporter, RuntimeAdapterStatus, RuntimeCheckpointReport, RuntimeClock,
    RuntimeError, RuntimeLatencyHistogramSnapshot, RuntimeMetricsExporter, RuntimeMetricsSnapshot,
    RuntimeReadiness, SupervisedAdapterEvent, SupervisedAdapterState, SupervisedAdapterStatus,
    SystemRuntimeClock, RUNTIME_LATENCY_BUCKETS_NS,
};
#[cfg(feature = "async-supervisor")]
pub use engine::{
    AsyncAdapterSupervisor, AsyncAdapterSupervisorConfig, AsyncAdapterSupervisorHandle,
    AsyncEventPollError, AsyncSupervisorError, AsyncSupervisorShutdownReport,
};

#[cfg(test)]
pub(crate) use engine::rotated_path;

#[cfg(test)]
include!("tests.rs");
