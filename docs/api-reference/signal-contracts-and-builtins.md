# Signal Contracts and Built-ins

Signals turn analytics into a typed interpretation of market state. A signal
module consumes ordered analytics updates, keeps its own evaluation state, and
returns a snapshot. The host decides whether the result passes quality and
readiness policy and whether any strategy should act on it. Signal modules do
not submit orders.

```mermaid
flowchart LR
    A[AnalyticsSnapshot] --> M[SignalModule]
    Q[DataQualityFlags] --> G[Signal quality gate]
    M --> S[SignalSnapshot]
    G --> H[Host applies gate and readiness policy]
    S --> H
    C[Optional SignalContext] --> CM[ContextualSignalModule]
    CM --> S
```

## The core module contract

Implement [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24)
for a signal consumed by the current runtime. The host calls
[`on_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L26)
with each new [`AnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L112),
then reads the current result with
[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L28).
[`quality_gate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L30)
returns [`SignalGateDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L16)::[`Pass`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L18)
or [`SignalGateDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L16)::[`Block`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L20).
The trait requires `Send + Sync`; mutation still occurs through `&mut self`,
so a host must preserve safe ownership and update ordering when sharing modules.

[`latest_explanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L36)
is an optional diagnostic method that defaults to `None`. Keep
[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L28) as the
hot-path result; fetch explanations for audit, replay, dashboard, or diagnostic
work.

The returned [`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28)
contains a stable [`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L30),
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L32),
[`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L34),
[`quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L36), and
human-readable [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L38).
The [`SignalState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L15)
variants are [`Neutral`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L17),
[`LongBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L19),
[`ShortBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L21), and
[`Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L23).
`confidence_bps` is expressed in basis points, where 10,000 bps conventionally
represents 100%; it is model output, not a calibrated probability unless the
signal's calibration contract says so. Custom modules should enforce any
desired upper bound themselves.

The default built-in gate blocks these [`DataQualityFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L43):
[`STALE_FEED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L49),
[`SEQUENCE_GAP`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L51),
[`OUT_OF_ORDER`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L57), and
[`ADAPTER_DEGRADED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L59). Its implementation is
[`default_quality_gate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L805).
Custom modules can use different policy. Returning `Block` is a decision; the
host that called the gate is responsible for enforcing it. The runtime's
integration is described in [Runtime Analytics and Signal Queries](runtime-analytics.md).

## Contextual modules

[`ContextualSignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L139)
is an additive contract for hosts that can supply more than analytics. It
receives a borrowed [`SignalContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L65):
[`analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L67),
[`data_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L69),
optional [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L71),
[`book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L73),
exchange and receive timestamps
([`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L75),
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L77)),
optional [`lifecycle_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L79),
and [`extension_tags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L81).
The lifecycle value uses [`SignalLifecycleState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L309)
when the host has one.
The timestamps are nanoseconds when present. The references are borrowed for
the call; the context does not clone a book or symbol.

Build a context with [`SignalContext::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L86),
then add fields using [`with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L100),
[`with_book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L106),
[`with_timestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L112),
[`with_lifecycle_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L123),
or [`with_extension_tags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L129).
These builder methods preserve the borrowed lifetimes.

The runtime's current generic signal contract is `SignalModule`. If a legacy
module needs to run inside a contextual host, wrap it in
[`LegacySignalAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L164).
[`LegacySignalAdapter::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L172)
assigns a one-event warmup and no descriptor;
[`LegacySignalAdapter::with_descriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L181)
uses the descriptor's warmup. This adapter goes from the legacy trait to the
contextual trait; it does not make a contextual-only module usable as a
`SignalModule`.
Use [`inner_mut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L195)
to reach the wrapped legacy module, or consume the wrapper with
[`into_inner`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L200).
[`reset_lifecycle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L210)
clears wrapper warmup progress without resetting the wrapped model's own state;
coordinate both resets when restarting a model.

## Descriptors, inputs, and warmup

[`SignalDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L125)
is static metadata, not an evaluation result. Its fields describe the stable
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L127) and
[`version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L131), human-readable
[`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L129) and
[`description`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L133),
[`required_inputs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L135),
[`warmup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L137),
[`parameters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L139),
[`output_semantics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L141),
[`deterministic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L143), and
[`checkpointable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L145).
The stable id should match `SignalSnapshot::module_id`.

[`SignalOutputSemantics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L17)
labels output as [`DirectionalBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L19),
[`CompositeBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L21),
[`Informational`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L23), or
[`Veto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L25). Parameters are
described by [`SignalParameterDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L59):
its [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L61),
[`description`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L63),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L65), optional
[`default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L67), inclusive
[`min`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L69), and inclusive
[`max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L71). The kind is one of
[`SignalParameterKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L45)::[`Integer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L47),
[`Float`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L49),
[`Boolean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L51), or
[`Text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L53); defaults and bounds
use [`SignalParameterValue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L31).

[`SignalInputMask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L240)
describes required capabilities: [`ANALYTICS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L246),
[`DATA_QUALITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L248),
[`BOOK`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L250),
[`ADVANCED_ANALYTICS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L252),
[`MARKET_REGIME`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L254),
[`POSITION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L256), and
[`RISK`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L258). Combine masks
with [`union`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L281) or
`|`; [`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L271)
checks whether a host has all required bits. The registry's
[`descriptors_matching_inputs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L437)
filters metadata using that test. It does not verify that the host's actual
inputs are fresh or valid.

A [`SignalWarmupRequirement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L361)
can require [`None`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L364),
[`Events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L366),
[`MarketTimeNs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L368),
[`CompletedBars`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L370),
or every child condition in [`All`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L372).
[`SignalWarmupProgress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L329)
contains [`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L331),
[`market_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L333),
and [`completed_bars`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L335).
[`is_satisfied_by`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L377)
checks the requirement against those counters.

[`SignalLifecycle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L392)
is an explicit helper for wrappers and hosts. It starts in
[`Active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L315) for a
satisfied requirement and otherwise in
[`WarmingUp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L313).
Other states are [`Initializing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L311),
[`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L317),
[`Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L319),
[`CoolingDown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L321), and
[`Disabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L323). Its
record/update methods advance progress, while
[`degrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L460),
[`block`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L467),
[`cool_down`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L474), and
[`disable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L481) set
operator or policy state. A descriptor's `warmup` value is metadata: registry
construction does not automatically create or update a `SignalLifecycle`.
The host or a wrapper must track progress and decide how lifecycle state affects
admission.

Lifecycle progress is advanced with [`record_completed_bar`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L442),
[`set_market_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L448),
or wholesale [`update_progress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L454).
Each method rechecks activation. [`reset_warmup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L486)
clears progress and returns to the state required by the warmup contract;
[`activate_if_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L496)
performs the guarded transition from initializing/warming-up to active. Calling
it does not reactivate a blocked, degraded, cooling-down, or disabled signal.

## Registry and configuration

[`SignalRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L388)
supports discovery and startup-time construction. Start with
[`SignalRegistry::with_built_ins`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L401),
or create an empty registry with
[`SignalRegistry::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L394)
and add [`SignalRegistration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L362)
values using [`register`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L408).
Duplicate IDs return [`SignalRegistryError::DuplicateSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L254).

[`SignalConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L214)
contains a signal [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L216)
and borrowed [`parameters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L218).
Represent each named setting with
[`SignalConfigParameter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L177)
and a [`SignalConfigValue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L151)
of [`Integer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L153),
[`Float`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L155),
[`Boolean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L157), or borrowed
[`Text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L159) kind. The convenience constructors
[`SignalConfigParameter::integer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L191),
[`float`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L196),
[`boolean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L201), and
[`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L206) keep the value kind
explicit.

Registry operations return
[`SignalRegistryResult<T>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L354),
an alias for `Result<T, E>` where `E` is [`SignalRegistryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L247). A registration's optional
[`SignalFactory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L357) is a
function pointer that builds a boxed [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24)
from validated [`SignalConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L214).
Factories are plain function pointers and cannot capture application state.

Call [`validate_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L452)
before construction when you want to report configuration errors separately.
[`create_signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L482)
validates again before invoking the registered factory. Errors include unknown
signal IDs ([`UnknownSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L249)),
duplicate registrations ([`DuplicateSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L254)),
duplicate parameters ([`DuplicateParameter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L259)),
unknown parameters ([`UnknownParameter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L266)),
type mismatches ([`InvalidParameterType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L273)),
values below or above inclusive bounds
([`ParameterBelowMinimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L284),
[`ParameterAboveMaximum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L295)),
and registrations without a factory
([`MissingFactory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L306)); all are
variants of [`SignalRegistryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L247).
[`validate_config_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L466)
returns a diagnostic JSON object, while
[`descriptors_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L501)
exports registry metadata. These are compact strings, not typed serialization
contracts.

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{SignalConfig, SignalConfigParameter, SignalRegistry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parameters = [SignalConfigParameter::integer("threshold", 250)];
    let config = SignalConfig::with_parameters("delta_momentum_v1", &parameters);
    let registry = SignalRegistry::with_built_ins();
    let mut signal = registry.create_signal(&config)?;

    let analytics = AnalyticsSnapshot { delta: 300, ..Default::default() };
    signal.on_analytics(&analytics);
    assert_eq!(signal.snapshot().state, SignalState::LongBias);
    Ok(())
}
```

The example constructs a model and evaluates one snapshot. A production host
must also define quality handling, readiness/lifecycle policy, state ownership,
and how signals are allowed to influence execution.

## Built-in signal modules

The crate provides seven built-in models. Their static descriptors expose stable
IDs, defaults, input needs, deterministic status, and checkpoint support through
[`built_in_signal_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L1007),
[`describe_signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L1017),
or the [`SignalRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L388).
All built-ins currently declare analytics and data-quality inputs and a
one-event warmup. Numeric thresholds use the same host-defined integer scales
as the analytics values; `breakout_ticks` is documented by its descriptor as
an integer price distance.

Use [`built_in_signal_registrations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L1012)
when the host needs descriptors paired with constructors, or
[`built_in_signal_descriptors_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L1024)
for a compact discovery payload. The JSON helper allocates a `String` and
reports metadata only; it does not construct or evaluate any signal.

| Module | Behavior | Built-in configuration |
| --- | --- | --- |
| [`DeltaMomentumSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L19) | Latest delta crossing an absolute threshold. | ID `delta_momentum_v1`; threshold default 100; [`DELTA_MOMENTUM_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L877). |
| [`VolumeImbalanceSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L106) | Session buy volume minus sell volume crossing a threshold. | ID `volume_imbalance_v1`; threshold default 100; [`VOLUME_IMBALANCE_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L891). |
| [`CumulativeDeltaSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L206) | Session cumulative delta crossing a threshold. | ID `cumulative_delta_v1`; threshold default 250; [`CUMULATIVE_DELTA_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L905). |
| [`AbsorptionSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L296) | Directional flow near point of control suggests absorption/reversal. | ID `absorption_v1`; threshold default 150, price band default 2; [`ABSORPTION_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L919). |
| [`ExhaustionSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L403) | Directional flow stalls near point of control. | ID `exhaustion_v1`; threshold default 150; [`EXHAUSTION_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L933). |
| [`SweepDetectionSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L502) | Flow accompanies a break beyond the value area. | ID `sweep_detection_v1`; threshold default 150, breakout distance default 1; [`SWEEP_DETECTION_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L947). |
| [`CompositeSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L610) | Aggregates child directional votes; a tie or no directional vote produces neutral. | ID `composite_v1`; no parameters; [`COMPOSITE_DESCRIPTOR`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L961). |

Built-in constructors can be used directly when application configuration is
static. For runtime-selected models or user-supplied configuration, use the
registry so descriptor bounds and types are validated consistently. A
composite's default children are visible in its
[`Default` implementation](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L658);
construct it explicitly with [`CompositeSignal::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L616)
when the application needs a different set of children. The composite averages
child confidence and counts only long and short states as votes; neutral and
blocked states do not vote. Its quality gate blocks if any child blocks.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`SignalRegistryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L247)

| Variant field | Meaning |
| --- | --- |
| [`UnknownSignal.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L251) | Requested signal id. |
| [`DuplicateSignal.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L256) | Duplicate signal id. |
| [`DuplicateParameter.name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L263) | Duplicate parameter name. |
| [`UnknownParameter.name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L270) | Unknown parameter name. |
| [`InvalidParameterType.name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L277) | Parameter name. |
| [`InvalidParameterType.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L279) | Expected kind. |
| [`InvalidParameterType.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L281) | Actual kind. |
| [`ParameterBelowMinimum.name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L288) | Parameter name. |
| [`ParameterBelowMinimum.min`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L290) | Minimum allowed value. |
| [`ParameterBelowMinimum.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L292) | Supplied value. |
| [`ParameterAboveMaximum.name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L299) | Parameter name. |
| [`ParameterAboveMaximum.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L301) | Maximum allowed value. |
| [`ParameterAboveMaximum.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L303) | Supplied value. |
| [`DuplicateParameter.signal_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L261) | Signal id being validated. |
| [`UnknownParameter.signal_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L268) | Signal id being validated. |
| [`InvalidParameterType.signal_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L275) | Signal id being validated. |
| [`ParameterBelowMinimum.signal_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L286) | Signal id being validated. |
| [`ParameterAboveMaximum.signal_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L297) | Signal id being validated. |
| [`MissingFactory.signal_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L308) | Signal id being constructed. |

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`FeatureSchema`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L182)

| Field | Meaning |
| --- | --- |
| [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L184) | Stable schema id. |
| [`version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L186) | Schema version. |
| [`config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L188) | Host-defined config hash for the schema. |
| [`features`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L190) | Ordered feature descriptors. |

### [`FeatureVectorValidationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L332)

| Field | Meaning |
| --- | --- |
| [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L334) | Whether validation passed. |
| [`issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L336) | Validation issues. |
| [`aggregate_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/features.rs#L338) | Aggregate quality flags observed in the vector. |

### [`SignalModelMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L49)

| Field | Meaning |
| --- | --- |
| [`artifact_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L61) | Optional model artifact hash. |
| [`calibration_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L67) | Optional calibration id. |
| [`deterministic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L71) | Whether inference should be deterministic for identical input vectors. |

### [`SignalModelOutput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L159)

| Field | Meaning |
| --- | --- |
| [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L161) | Signal state produced by the model. |
| [`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L163) | Confidence in basis points. |
| [`score`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L165) | Optional continuous model score. |
| [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/models.rs#L167) | Human-readable model reason. |

### [`SignalConfigParameter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L177)

| Field | Meaning |
| --- | --- |
| [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L179) | Stable parameter name. |
| [`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L181) | Supplied parameter value. |

### [`SignalRegistration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L362)

| Field | Meaning |
| --- | --- |
| [`descriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L364) | Static signal descriptor. |
| [`factory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L366) | Optional factory for constructing the signal from config. |

## See also

- [Runtime Analytics and Signal Queries](runtime-analytics.md) for how the
  runtime updates and exposes the configured signal.
- [Runtime Observability](runtime-observability.md) for signal counts and
  source-level runtime metrics.
- [Market-Data Domain Values](core-domain-values.md) for analytics snapshots,
  signal states, and quality flags.
