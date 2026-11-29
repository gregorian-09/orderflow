//! Groups the runtime engine implementation and its focused private modules.
//!
//! This module declares and re-exports the engine core, public types, and diagnostic helpers while
//! keeping lifecycle and processing behavior in separate files. The engine composes adapter,
//! analytics, signal, and persistence boundaries; individual modules own their respective state
//! transitions.
//!
//! Key declarations and helpers are `checkpoint`, `async_supervisor`, `metrics`, `source_metrics`,
//! `supervisor`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/engine` beside `clock`, `engine_core`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use std::collections::{BTreeMap, HashMap, HashSet};
pub(crate) use std::error::Error;
pub(crate) use std::fmt;
pub(crate) use std::fs::{self, create_dir_all, OpenOptions};
pub(crate) use std::io::Write;
pub(crate) use std::path::{Path, PathBuf};

pub(crate) use crate::config::config_hash;
pub(crate) use crate::validate_startup_config;
#[path = "../persistence/checkpoint.rs"]
mod checkpoint;
pub use checkpoint::*;
#[cfg(feature = "async-supervisor")]
#[path = "../supervision/async_supervisor.rs"]
mod async_supervisor;
#[path = "../observability/metrics.rs"]
mod metrics;
#[path = "../observability/source_metrics/mod.rs"]
mod source_metrics;
pub(crate) use source_metrics::SourceTelemetry;
#[cfg(feature = "async-supervisor")]
pub(crate) use source_metrics::TimedSupervisedEvent;
pub use source_metrics::*;
#[path = "../supervision/supervisor.rs"]
mod supervisor;
#[path = "../validation/validation.rs"]
mod validation;
#[cfg(feature = "async-supervisor")]
pub use async_supervisor::*;
pub(crate) use metrics::RuntimeMetrics;
pub use metrics::{
    PrometheusTextExporter, RuntimeLatencyHistogramSnapshot, RuntimeMetricsExporter,
    RuntimeMetricsSnapshot, RUNTIME_LATENCY_BUCKETS_NS,
};
pub(crate) use of_adapters::{
    adapter_descriptors, create_adapter, describe_adapter, AdapterConfig, AdapterConnectionState,
    AdapterDescriptor, AdapterHealth, AdapterOperationalStatus, AdapterRuntimeMode,
    MarketDataAdapter, ProviderKind, RawEvent, SubscribeReq,
};
#[cfg(feature = "tickbar")]
pub(crate) use of_core::CompletedBar;
pub(crate) use of_core::{
    compute_book_analytics, compute_depth_slope, compute_effective_spread_bps,
    compute_lob_features, compute_mid_price, compute_weighted_average_price, ACDModel, ACDSnapshot,
    AgentTypeDetector, AgentTypeSnapshot, AlmgrenChriss, AlmgrenChrissSnapshot, AmihudSnapshot,
    AmihudTracker, AnalyticsAccumulator, AnalyticsConfig, AnalyticsSnapshot, BookAnalyticsSnapshot,
    BookEventAnalyticsSnapshot, BookEventTracker, BookLevel, BookSnapshot, BookUpdate,
    ClassificationVote, CvdEnhancementSnapshot, CvdEnhancements, DarkLitCorrelationSnapshot,
    DarkLitCorrelator, DarkPoolSnapshot, DarkPoolTracker, DataQualityFlags,
    DerivedAnalyticsSnapshot, FuturesSnapshot, FuturesTracker, HasbrouckSnapshot, HasbrouckVAR,
    InstitutionalFlowSnapshot, InstitutionalFlowTracker, IntervalCandleSnapshot,
    KineticEnergySnapshot, KineticEnergyTracker, KyleLambdaSnapshot, KyleLambdaTracker,
    LOBFeatureSnapshot, MicrostructureNoise, NoiseSnapshot, OIAnalysisSnapshot, OIAnalyzer,
    OptionsFlowSnapshot, OptionsFlowTracker, PatternDetector, PatternSnapshot, RegimeDetector,
    RegimeSnapshot, ResiliencySnapshot, ResiliencyTracker, SessionCandleSnapshot, SignalSnapshot,
    SignalState, SpreadDecomposition, SpreadDecompositionSnapshot, SpreadTracker, SymbolId,
    TradeClassifier, TradePrint, VolatilityEstimator, VolatilitySignature,
    VolatilitySignatureSnapshot, VolatilitySnapshot, VpinSnapshot, VpinTracker,
};
pub(crate) use of_persist::{
    decode_normalized_market_data_record, BoundedMarketDataWalWriter,
    BoundedMarketDataWriterConfig, BoundedMarketDataWriterMetrics, FileMarketDataCheckpointStore,
    MarketDataCheckpoint, MarketDataPersistenceFailureAction, MarketDataPersistenceHealth,
    MarketDataPersistenceMode, MarketDataPersistencePolicy, MarketDataWalProducer,
    MarketDataWalRecord, MarketDataWalSequence, NormalizedMarketDataRecordInput, RetentionPolicy,
    RollingStore, SegmentedMarketDataWalConfig,
};
pub(crate) use of_signals::{
    SignalExplanation, SignalGateDecision, SignalModule, SignalReasonCode,
};
pub use supervisor::*;
pub(crate) use validation::{injected_poll_error, RuntimeFaultController, RuntimeStateHasher};
pub use validation::{
    RuntimeFault, RuntimeFaultPlan, RuntimeFaultPlanError, RuntimeFaultReport, RuntimeStateHash,
    RUNTIME_STATE_HASH_SCHEMA_VERSION,
};

#[path = "clock.rs"]
mod clock;
#[path = "engine_core.rs"]
mod core;
#[path = "engine_diagnostics.rs"]
mod diagnostics;
#[path = "engine_types.rs"]
mod types;

pub use clock::*;
pub use core::*;
pub(crate) use diagnostics::*;
pub use types::*;
