# Adapter Configuration and Discovery

`of_adapters` has two related but separate public surfaces:

- [`create_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_factory.rs#L11)
  constructs one of the providers supported by the generic factory.
- The discovery functions describe declared provider capabilities and evaluate
  them against quality requirements. A discovery report does not construct,
  connect, certify, or test a provider.

## Generic factory configuration

[`AdapterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L11)
is the input to the generic factory. Its public fields are
[`provider`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L13),
optional [`credentials`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L15),
optional [`endpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L17),
and optional [`app_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L19).
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L22)
selects `ProviderKind::Mock` and leaves credentials, endpoint, and app name
unset.

[`CredentialsRef`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L35)
contains environment-variable names, not secret values:
[`key_id_env`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L37)
names the key/user variable and
[`secret_env`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L39)
names the secret/password variable. Provider constructors decide whether and
how those names are used. Do not put credential values directly into
`AdapterConfig` or `endpoint`.

## Factory-supported providers

[`ProviderKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L10)
currently has four variants: [`Mock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L12),
[`Rithmic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L14),
[`Cqg`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L16), and
[`Binance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L18). Its
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L23)
method returns the stable lowercase identifier used in diagnostics.
[`create_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_factory.rs#L11)
returns a boxed [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
for these kinds:

| Provider | Required Cargo feature | Current factory behavior |
| --- | --- | --- |
| Mock | none | Creates the in-memory [`MockAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L11). |
| Rithmic | [`rithmic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L21) | Calls [`RithmicAdapter::from_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L105); without the feature, returns [`AdapterError::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L27). |
| CQG | [`cqg`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L22) | Calls [`CqgAdapter::from_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/mod.rs#L60); without the feature, returns [`AdapterError::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L27). |
| Binance | [`binance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L24) | Calls [`BinanceAdapter::from_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/mod.rs#L189); without the feature, returns [`AdapterError::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L27). |

The crate manifest declares `default = []`, so only the mock factory path is
available by default under [`default = []`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L18).
Enable a provider feature on the `of_adapters` dependency to compile its
factory path. [`cqg_proto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L23) enables
`cqg`.

The generic factory does **not** currently select CME or Nasdaq ITCH with
`ProviderKind`. CME runtime adapter components are exported directly; for
example, [`CmeMdpRuntimeAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L146)
is created with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L173)
as a host-driven bridge. The Nasdaq ITCH bridge is available with
[`nasdaq_itch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L27); its
[`ItchMarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L50)
is created with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L73)
and uses an explicit trade classifier. Follow the [adapter extension guide](../guides/add-a-market-data-adapter.md).
The `nasdaq_itch` feature enables the crate's SoupBinTCP and MoldUDP64 protocol
features as well.

## Constructing the default mock adapter

```rust
use of_adapters::{create_adapter, AdapterConfig, AdapterResult, MarketDataAdapter, ProviderKind};

fn main() -> AdapterResult<()> {
    let config = AdapterConfig {
        provider: ProviderKind::Mock,
        ..AdapterConfig::default()
    };
    let mut adapter: Box<dyn MarketDataAdapter> = create_adapter(&config)?;
    adapter.connect()?;
    Ok(())
}
```

The factory returns an adapter object; the caller or runtime still owns its
lifecycle, subscriptions, polling, and shutdown behavior.

## Discovery descriptors

[`AdapterDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L97)
is a static capability declaration. Its fields cover provider identity,
compiled feature, maturity, live/replay support, trades and book/depth output,
reconnect and gap handling, backpressure, raw capture, fixture replay, stale
detection, latency metrics, polling, evidence references, and operator notes.
It is `#[non_exhaustive]`; construct or inspect descriptors without assuming
that downstream code can initialize every field directly.

The descriptor's fields map to those capabilities as follows:

| Fields | Meaning |
| --- | --- |
| [`provider`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L99), [`provider_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L101), [`display_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L103) | Typed provider identity, stable identifier, and user-facing name. |
| [`feature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L105), [`compiled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L107) | Optional Cargo feature name and whether the current binary includes it. |
| [`quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L109) | Advertised maturity level. |
| [`supports_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L111), [`supports_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L113) | Declared live endpoint and deterministic replay support. |
| [`supports_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L115), [`supports_order_book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L117), [`supports_level2`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L119) | Declared normalized trade, book, and depth support. |
| [`supports_reconnect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L121), [`supports_gap_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L123) | Declared reconnect and sequence-gap recovery behavior. |
| [`supports_backpressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L125), [`supports_raw_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L127), [`supports_fixture_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L129) | Declared queue-pressure, raw-message capture, and fixture replay capabilities. |
| [`supports_stale_detection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L131), [`supports_latency_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L133), [`supports_polling`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L135) | Declared freshness, latency measurement, and runtime polling support. |
| [`certification_evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L137), [`production_evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L139), [`notes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L141) | Optional evidence reference and operator-facing note. |

[`AdapterQualityLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L36)
labels maturity with [`Experimental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L38),
[`Simulation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L40),
[`Scaffold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L42),
[`SimulatedCertified`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L44),
[`Functional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L46),
[`PaperTrading`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L48),
[`ProductionCandidate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L50),
[`Certified`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L52), and
[`ProductionObserved`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L54). Its
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L59) is the
stable string; [`rank`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L74)
and [`meets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L89)
provide the ordering used by conformance reports. Labels and flags are declared
metadata; they do not establish live venue certification or production safety.

[`adapter_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L421)
returns descriptors for all known factory providers.
[`compiled_adapter_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L426)
filters that list to providers compiled into the current binary.
[`describe_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L435)
returns the descriptor for a known [`ProviderKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L10),
and [`adapter_feature_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L444)
returns its `compiled` value.

## Conformance requirements and reports

[`AdapterConformanceRequirement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L147)
enumerates [`AdvertisedQuality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L149),
[`Compiled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L151),
[`LiveEndpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L153),
[`ReplayOrSimulation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L155),
[`MarketDataEvents`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L157),
[`PollingContract`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L159),
[`Reconnect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L161),
[`GapRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L163),
[`Backpressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L165),
[`StaleDetection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L167),
[`LatencyMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L169),
[`RawCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L171),
[`FixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L173),
[`CertificationEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L175), and
[`ProductionEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L177).
Its [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L182)
method returns the stable lowercase identifier used in reports.
[`adapter_quality_requirements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L303)
returns the configured requirement set for a requested quality level.

Each [`AdapterConformanceFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L205)
contains the failed [`requirement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L207)
and stable operator-facing [`message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L209).

[`evaluate_adapter_conformance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L452)
evaluates a supplied descriptor. [`adapter_conformance_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L486)
looks up a known provider and evaluates it at the requested level. The result
[`AdapterConformanceReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L214)
contains [`provider`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L216),
[`provider_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L218),
[`advertised_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L220),
[`target_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L222),
[`checked_requirements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L224),
and [`failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L226).
Its [`passed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L231)
method is true when the failure list is empty.

These functions evaluate the metadata currently present in the descriptor.
They do not open a network connection, run provider certification, inspect
external evidence URLs, or make an adapter safe for live orders.

## See also

- [Market-Data Adapter Contract](market-data-adapter-contract.md)
- [Add a Market-Data Adapter](../guides/add-a-market-data-adapter.md)
- [Workspace and Crate Responsibilities](../architecture/workspace-and-crate-responsibilities.md)
