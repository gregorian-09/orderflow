//! Frozen native field lists and concrete owner adapters for runtime schema one.
//!
//! Key declarations and helpers are `owner_error`, `accumulator_error`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint` beside `codec`, `contracts`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::{codec::*, contracts::*, *};
use of_adapters::{AdapterConfig, CredentialsRef, ProviderKind, RawEvent};
use of_core::*;
use of_signals::{SignalCheckpoint, SIGNAL_CHECKPOINT_SCHEMA_VERSION};

macro_rules! fields {
    ($t:ident {$($name:ident:$ft:ty),+ $(,)?}) => {
        impl Field for $t {
            const MIN: usize = 0 $(+ <$ft as Field>::MIN)+;

            fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
                $(
                    let value: &$ft = &self.$name;
                    value.write(out)?;
                )+
                Ok(())
            }

            fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
                $(let $name = <$ft as Field>::read(input)?;)+
                Ok(Self { $($name,)+ })
            }
        }
    };
}
fields!(BookLevel {
    level: u16,
    price: i64,
    size: i64
});
fields!(BookUpdate {
    symbol: SymbolId,
    side: Side,
    level: u16,
    price: i64,
    size: i64,
    action: BookAction,
    sequence: u64,
    ts_exchange_ns: u64,
    ts_recv_ns: u64
});
fields!(TradePrint {
    symbol: SymbolId,
    price: i64,
    size: i64,
    aggressor_side: Side,
    sequence: u64,
    ts_exchange_ns: u64,
    ts_recv_ns: u64
});
fields!(CredentialsRef {
    key_id_env: String,
    secret_env: String
});
fields!(AdapterConfig {
    provider: ProviderKind,
    credentials: Option<CredentialsRef>,
    endpoint: Option<String>,
    app_name: Option<String>
});
fields!(EngineConfig {
    instance_id: String,
    enable_persistence: bool,
    data_root: String,
    audit_log_path: String,
    audit_max_bytes: u64,
    audit_max_files: u32,
    audit_redact_tokens: Vec<String>,
    data_retention_max_bytes: u64,
    data_retention_max_age_secs: u64,
    adapter: AdapterConfig,
    signal_threshold: i64
});

macro_rules! tagged {
    ($t:ty, $($variant:path => $tag:literal),+ $(,)?) => {
        impl Field for $t {
            const MIN: usize = 1;

            fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
                let tag: u8 = match self { $($variant => $tag,)+ };
                tag.write(out)
            }

            fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
                match u8::read(input)? {
                    $($tag => Ok($variant),)+
                    _ => Err(RuntimeRestoreError::InvalidState),
                }
            }
        }
    };
}
tagged!(Side, Side::Bid => 0, Side::Ask => 1);
tagged!(BookAction, BookAction::Upsert => 0, BookAction::Delete => 1);
tagged!(SignalState,
    SignalState::Neutral => 0,
    SignalState::LongBias => 1,
    SignalState::ShortBias => 2,
    SignalState::Blocked => 3,
);
tagged!(ProviderKind,
    ProviderKind::Mock => 0,
    ProviderKind::Rithmic => 1,
    ProviderKind::Cqg => 2,
    ProviderKind::Binance => 3,
);
impl Field for RawEvent {
    const MIN: usize = 1 + if TradePrint::MIN < BookUpdate::MIN {
        TradePrint::MIN
    } else {
        BookUpdate::MIN
    };
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        match self {
            Self::Book(event) => {
                0u8.write(out)?;
                event.write(out)
            }
            Self::Trade(event) => {
                1u8.write(out)?;
                event.write(out)
            }
        }
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        match u8::read(input)? {
            0 => Ok(Self::Book(BookUpdate::read(input)?)),
            1 => Ok(Self::Trade(TradePrint::read(input)?)),
            _ => Err(RuntimeRestoreError::InvalidState),
        }
    }
}
impl Field for BookState {
    const MIN: usize = 32;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        self.bids.write(out)?;
        self.asks.write(out)?;
        self.last_sequence.write(out)?;
        self.ts_exchange_ns.write(out)?;
        self.ts_recv_ns.write(out)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let value = Self {
            bids: Field::read(input)?,
            asks: Field::read(input)?,
            last_sequence: Field::read(input)?,
            ts_exchange_ns: Field::read(input)?,
            ts_recv_ns: Field::read(input)?,
        };
        for side in [&value.bids, &value.asks] {
            let mut total = 0i64;
            for (key, level) in side {
                if *key != level.level || level.size < 0 {
                    return Err(RuntimeRestoreError::InvalidState);
                }
                total = total
                    .checked_add(level.size)
                    .ok_or(RuntimeRestoreError::InvalidState)?;
            }
        }
        super::validation::validate_book_math(&value, None)?;
        Ok(value)
    }
}
impl Field for SignalSnapshot {
    const MIN: usize = 15;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        out.blob(self.module_id.as_bytes())?;
        self.state.write(out)?;
        self.confidence_bps.write(out)?;
        self.quality_flags.write(out)?;
        self.reason.write(out)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let id = String::read(input)?;
        let module_id = if id == input.module_id {
            input.module_id
        } else if id == "runtime.readiness" {
            "runtime.readiness"
        } else {
            return Err(RuntimeRestoreError::Identity);
        };
        let value = Self {
            module_id,
            state: Field::read(input)?,
            confidence_bps: Field::read(input)?,
            quality_flags: Field::read(input)?,
            reason: Field::read(input)?,
        };
        if value.confidence_bps > 10_000 {
            return Err(RuntimeRestoreError::InvalidState);
        }
        Ok(value)
    }
}
impl Field for SignalCheckpoint {
    const MIN: usize = 40;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        if self.symbol.is_some()
            || self.lifecycle_state.is_some()
            || self.calibration_id.is_some()
            || self.created_at_ns != 0
            || self.last_update_ns != 0
        {
            return Err(RuntimeRestoreError::InvalidState);
        }
        self.schema_version.write(out)?;
        self.module_id.write(out)?;
        self.signal_version.write(out)?;
        self.config_hash.write(out)?;
        self.state.write(out)?;
        self.confidence_bps.write(out)?;
        self.quality_flags.write(out)?;
        self.reason.write(out)?;
        out.blob(&self.payload)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let schema_version = u16::read(input)?;
        if schema_version != SIGNAL_CHECKPOINT_SCHEMA_VERSION {
            return Err(RuntimeRestoreError::UnsupportedVersion);
        }
        let module = String::read(input)?;
        let version = String::read(input)?;
        let config_hash = u64::read(input)?;
        let state = SignalState::read(input)?;
        let mut value = Self::new(module, version, state);
        value.schema_version = schema_version;
        value.config_hash = config_hash;
        value.confidence_bps = u16::read(input)?;
        value.quality_flags = u32::read(input)?;
        value.reason = String::read(input)?;
        let payload = input.blob()?;
        input.claim(0, payload.len())?;
        value
            .payload
            .try_reserve_exact(payload.len())
            .map_err(|_| RuntimeRestoreError::AllocationFailed)?;
        value.payload.extend_from_slice(payload);
        Ok(value)
    }
}
macro_rules! owner {
    ($($t:ty),+) => {$(
        impl Field for $t {
            const MIN: usize = 20;

            fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
                let limits = AnalyticsOwnerStateLimits::new(
                    out.limits.bytes, out.limits.rows, out.limits.heap,
                ).map_err(|_| RuntimeRestoreError::Capacity)?;
                let frame = self.capture_owner_state(limits).map_err(owner_error)?;
                out.blob(frame.as_bytes())
            }

            fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
                let bytes = input.blob()?;
                input.claim(0, bytes.len())?;
                let limits = input.owner_limits()?;
                let frame = AnalyticsOwnerState::from_bytes(bytes, limits).map_err(owner_error)?;
                Self::from_owner_state_with_budget(&frame, &mut input.budget).map_err(owner_error)
            }
        }
    )+};
}
owner!(
    SpreadTracker,
    BookEventTracker,
    ResiliencyTracker,
    TradeClassifier,
    VpinTracker,
    KyleLambdaTracker,
    AmihudTracker,
    CvdEnhancements,
    PatternDetector,
    VolatilityEstimator,
    MicrostructureNoise,
    HasbrouckVAR,
    AlmgrenChriss,
    SpreadDecomposition,
    ACDModel,
    RegimeDetector,
    KineticEnergyTracker,
    DarkPoolTracker,
    OptionsFlowTracker,
    FuturesTracker,
    VolatilitySignature,
    AgentTypeDetector,
    DarkLitCorrelator,
    InstitutionalFlowTracker,
    OIAnalyzer
);
fn owner_error(error: AnalyticsOwnerStateError) -> RuntimeRestoreError {
    match error {
        AnalyticsOwnerStateError::Capacity => RuntimeRestoreError::Capacity,
        AnalyticsOwnerStateError::AllocationFailed => RuntimeRestoreError::AllocationFailed,
        _ => RuntimeRestoreError::InvalidState,
    }
}
impl Field for AnalyticsAccumulator {
    const MIN: usize = 167;
    fn write(&self, out: &mut Writer) -> Result<(), RuntimeRestoreError> {
        let limits = AnalyticsStateLimits::new(out.limits.rows, out.limits.tickbar_ticks)
            .map_err(|_| RuntimeRestoreError::Capacity)?;
        let state = self.capture_state(limits).map_err(accumulator_error)?;
        let bytes = state.to_bytes().map_err(accumulator_error)?;
        out.blob(&bytes)
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, RuntimeRestoreError> {
        let bytes = input.blob()?;
        // Conservative temporary/candidate profile, sample and hash-table storage.
        let heap = bytes
            .len()
            .checked_mul(8)
            .and_then(|n| n.checked_add(256))
            .ok_or(RuntimeRestoreError::Capacity)?;
        input.claim(0, heap)?;
        let limits = AnalyticsStateLimits::new(
            (input.limits.rows - input.budget.used_items()).max(1),
            input.limits.tickbar_ticks,
        )
        .map_err(|_| RuntimeRestoreError::Capacity)?;
        let state =
            AnalyticsAccumulatorState::from_bytes(bytes, limits).map_err(accumulator_error)?;
        input.claim(
            state.retained_row_count(),
            if state.has_tickbar_state() {
                input
                    .limits
                    .tickbar_ticks
                    .checked_mul(24)
                    .ok_or(RuntimeRestoreError::Capacity)?
            } else {
                0
            },
        )?;
        let value = Self::from_state(&state, limits).map_err(accumulator_error)?;
        Ok(value)
    }
}
fn accumulator_error(error: AnalyticsStateError) -> RuntimeRestoreError {
    match error {
        AnalyticsStateError::Capacity => RuntimeRestoreError::Capacity,
        AnalyticsStateError::AllocationFailed => RuntimeRestoreError::AllocationFailed,
        AnalyticsStateError::TickbarFeatureDisabled
        | AnalyticsStateError::TickbarRetentionLost
        | AnalyticsStateError::TickbarRetentionRequired => RuntimeRestoreError::Tickbar,
        _ => RuntimeRestoreError::InvalidState,
    }
}

fields!(AnalyticsConfig {
    vpin_volume_bucket: i64,
    vpin_max_buckets: u32,
    kyle_lambda_max_len: u32,
    cvd_max_len: u32,
    vol_estimator_max_len: u32,
    noise_max_len: u32,
    hasbrouck_max_len: u32,
    almgren_chriss_max_len: u32,
    acd_max_len: u32,
    vol_signature_max_len: u32,
    agent_max_len: u32,
    agent_min_samples: u32,
    agent_small_trade_threshold: f64,
    institutional_trade_threshold: i64,
    institutional_max_len: u32,
    resiliency_max_len: u32,
    spread_decomp_max_len: u32,
    regime_max_len: u32,
    cancel_arrival_window_ns: u64,
    event_tracker_max_len: u32,
    spread_tracker_max_len: u32,
    default_max_len: u32
});
