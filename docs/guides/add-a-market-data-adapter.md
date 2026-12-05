# Add a Market-Data Adapter

A market-data adapter owns the provider-facing connection and translates
provider messages into Orderflow's normalized event contract. The
[`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
trait defines five required operations: [`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L51),
[`subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L53),
[`unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L55),
[`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L57), and
[`health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L59).

## Implement the boundary

| Operation | Adapter responsibility |
| --- | --- |
| [`MarketDataAdapter::connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L51) | Establish the provider session and report failure instead of claiming a connection that did not occur. |
| [`MarketDataAdapter::subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L53) | Translate the requested symbol and depth into provider-specific subscriptions. |
| [`MarketDataAdapter::unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L55) | Release the provider subscription and its local state. |
| [`MarketDataAdapter::poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L57) | Drain ready normalized events into the caller's output vector in source order. |
| [`MarketDataAdapter::health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L59) | Return the latest transport health without hiding degraded or reconnecting state. |

The runtime passes a [`SubscribeReq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L12)
with a [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L14)
and [`depth_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L16).
The [`AdapterHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L21)
contract reports connection and degradation state. Events leave the adapter as
[`RawEvent::Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L16)
or [`RawEvent::Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L14).

## Venue integrations in this workspace

The workspace contains several kinds of venue support. A protocol decoder,
host-driven bridge, and self-connecting live adapter are different integration
surfaces; the presence of source code does not mean a provider is certified or
ready for live capital.

| Venue | Surface | What the host must know |
| --- | --- | --- |
| Binance Spot | [`BinanceAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/mod.rs#L147), gated by [`binance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L24) | WebSocket trades/depth, bounded queueing, reconnect and gap handling exist. Its descriptor reports `Scaffold` and has no certification or production evidence ([descriptor](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L394)). |
| CQG | [`CqgAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/mod.rs#L40), gated by [`cqg`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L22) | Session, heartbeat, reconnect, and resubscribe behavior exist. Its descriptor reports `Functional`, with no certification or production evidence ([descriptor](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L370)). |
| Rithmic | [`RithmicAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L85), gated by [`rithmic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L21) | Treat as a scaffold. Its descriptor explicitly calls for validating provider behavior ([descriptor](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L346)). |
| Nasdaq TotalView ITCH 5.0 | [`ItchMarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L50), gated by [`nasdaq_itch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L27) | The bridge owns live/recovery service and canonical normalization, but the host supplies day-scoped symbol mappings, source-day time anchor, venue endpoints, licensed credentials, and any trade classifier. |
| CME MDP 3.0 | [`CmeMdpRuntimeAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L146) | This is a host-driven bridge: the host obtains and validates the recovery baseline and receives datagrams, then supplies them through [`on_datagram`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L375). It does not open or join a CME multicast feed itself. |
| Local deterministic source | [`MockAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L11) | Useful for tests and demonstrations; it does not connect to a venue. |

The static [`ProviderKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L10)
and [`AdapterDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L97)
catalog currently lists Mock, Rithmic, CQG, and Binance. CME and Nasdaq have
public bridge APIs but are not entries in that provider factory catalog. Check
the enabled crate features and provider-specific quality/evidence before
constructing a deployment.

Normalize at the point where provider data becomes a domain event. The
following small function shows the trade mapping; replace its scalar arguments
with values validated and decoded by your provider implementation.

```rust
use of_adapters::RawEvent;
use of_core::{Side, SymbolId, TradePrint};

fn normalize_trade(
    symbol: SymbolId,
    price: i64,
    size: i64,
    aggressor_side: Side,
    sequence: u64,
    ts_exchange_ns: u64,
    ts_recv_ns: u64,
) -> RawEvent {
    RawEvent::Trade(TradePrint {
        symbol,
        price,
        size,
        aggressor_side,
        sequence,
        ts_exchange_ns,
        ts_recv_ns,
    })
}
```

The normalized [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93)
fields preserve instrument identity, provider sequence, price/size scale, and
both timestamps. Map those values from actual provider metadata; do not invent
continuity or timestamp precision. For depth, use
[`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42) and its
[`BookAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L33) to represent each
level mutation.

## Connect it to the runtime

The generic runtime [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47)
owns a [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
and a [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24).
Its [`Engine::start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L457) method
connects the adapter, and [`Engine::subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L614)
forwards a subscription. [`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95)
polls and applies a batch.

Before enabling a provider feature, establish its required configuration,
sequence scope, timestamp origin, queue bound, reconnect behavior, and recovery
baseline. A trait implementation that only compiles is not provider
certification. See the [Adapter SDK reference](../api-reference/adapter-sdk.md)
for the reusable builder, processor, transport, and lifecycle contracts, and
[Provider Profiles and Certification Evidence](../operations-and-compatibility/provider-profiles-and-certification.md)
for the evidence boundary.

## Integrate a live venue adapter

The following pattern wires the existing Nasdaq live/recovery bridge into the
runtime. It leaves feed endpoints, session credentials, and the session-day
anchor in host configuration; do not hard-code venue secrets or infer the
source date. Build [`ItchServiceConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L191)
from the venue-issued live multicast source, retransmission peer, GLIMPSE
endpoint, and bounded [`ItchServiceLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L59).
Configure the live socket's multicast membership with
[`DatagramConfig::add_membership`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L117).
For GLIMPSE, use verified TLS when required by the venue profile; the
[`transport-tls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L20) feature enables it.
The following helper builds the real service contract from values supplied by
the host's licensed feed configuration and secret store. It does not guess
provider addresses or embed credentials.

```rust
use of_adapters::{
    ItchGlimpseEndpoint, ItchServiceConfig, ItchServiceLimits,
    transport::{DatagramConfig, MulticastMembership, TransportTlsConfig},
};
use std::{error::Error, net::SocketAddr, net::Ipv4Addr};

fn build_itch_service(
    live_bind: SocketAddr,
    live_group: Ipv4Addr,
    local_interface: Ipv4Addr,
    live_source: SocketAddr,
    recovery_bind: SocketAddr,
    recovery_peer: SocketAddr,
    glimpse_peer: SocketAddr,
    session: [u8; 10],
    username: &[u8],
    password: &[u8],
    tls: Option<TransportTlsConfig>,
) -> Result<ItchServiceConfig, Box<dyn Error>> {
    let mut live = DatagramConfig::new(live_bind, 8_192)?;
    live.add_membership(MulticastMembership::ipv4(live_group, local_interface)?)?;
    let recovery = DatagramConfig::new(recovery_bind, 8_192)?;
    let glimpse = ItchGlimpseEndpoint::new(
        glimpse_peer,
        session,
        username,
        password,
        tls,
    )?;

    Ok(ItchServiceConfig::new(
        live,
        live_source,
        recovery,
        recovery_peer,
        glimpse,
        ItchServiceLimits::new(4_096, 4_096, 1_048_576)?,
    )?)
}
```

[`DatagramConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L91)
sets a local bind and maximum datagram size;
[`MulticastMembership::ipv4`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L36)
selects the venue group and receiving interface. The
[`ItchGlimpseEndpoint::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L167)
constructor validates the resolved peer and fixed-width login fields. Load
the login values from a secret store, and create TLS with
[`TransportTlsConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L35)
when required by the selected profile. Never log credentials or serialize
this configuration to diagnostics.

```rust
use of_adapters::{
    FixedPointScale, ItchMarketDataAdapter, ItchNoAggressor,
    ItchNormalizationConfig, ItchServiceConfig, ItchSymbolMapping,
};
use of_core::{DataQualityFlags, SymbolId};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;
use std::error::Error;

fn run_nasdaq_session(
    service: ItchServiceConfig,
    source_midnight_epoch_ns: u64,
    stock_locate: u16,
    stock: [u8; 8],
) -> Result<(), Box<dyn Error>> {
    let symbol = SymbolId {
        venue: "NASDAQ".to_owned(),
        symbol: "AAPL".to_owned(),
    };
    let mapping = ItchSymbolMapping::new(
        stock_locate,              // Resolve from the current session directory.
        stock,                     // Eight-byte, right-padded ITCH stock field.
        symbol.clone(),
        FixedPointScale::new(4)?,   // Preserve the wire price precision.
        FixedPointScale::new(0)?,   // Shares are whole units.
    )?;
    let normalization =
        ItchNormalizationConfig::new(vec![mapping], source_midnight_epoch_ns, 10, 4096)?;
    let adapter = ItchMarketDataAdapter::new(service, normalization, ItchNoAggressor)?;

    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::new(1),
    );
    engine.start()?;
    engine.subscribe(symbol.clone(), 10)?;

    // Run this poll and snapshot work from the host's supervised event loop.
    let _events = engine.poll_once(DataQualityFlags::NONE)?;
    let analytics = engine.analytics_snapshot(&symbol);
    println!("analytics={analytics:?}");
    engine.stop();
    Ok(())
}
```

The runtime owns adapter lifecycle: do not call `connect`, `subscribe`, or
`poll` on the adapter after moving it into [`Engine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L95).
Call [`Engine::subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L614)
once the engine starts, then call
[`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95)
from the application's existing scheduling loop. The example uses
[`ItchNoAggressor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L279),
which deliberately emits no trade prints without an application-supplied
classification rule. A production signal that needs trade direction must
provide an [`ItchTradeClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L265)
based on its documented, validated evidence; do not infer aggressor side from
the ITCH indicator alone.

The session is assembled by
[`ItchSymbolMapping::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L65),
[`FixedPointScale::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L123),
[`ItchNormalizationConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L143),
and [`ItchMarketDataAdapter::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L73).
The runtime then owns the adapter through
[`Engine::start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L457),
[`Engine::subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L614),
and [`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95).

This integration is production-oriented wiring, not a certification claim.
Before live use, validate the licensed venue profile, network and multicast
configuration, source-day clock, symbol directory freshness, recovery behavior,
trade-classification policy, and failure runbook. The adapter crate's
[Nasdaq bridge reference](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/README.md#nasdaq-canonical-runtime-bridge)
and [service reference](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/README.md#nasdaq-live-and-recovery-service)
document the detailed wire and recovery contracts.

## Construct a factory-supported provider

For Rithmic, CQG, and Binance, the built-in
[`create_adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_factory.rs#L11)
factory selects an implementation from [`AdapterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L11).
The endpoint and credential environment-variable references belong to host
configuration. This example shows the runtime wiring for a Binance market-data
endpoint supplied by that configuration; it does not embed provider credentials
or assume a universal endpoint.

```rust
use of_adapters::{create_adapter, AdapterConfig, ProviderKind};
use of_core::{DataQualityFlags, SymbolId};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;
use std::error::Error;

fn run_configured_provider(endpoint: String) -> Result<(), Box<dyn Error>> {
    let adapter_config = AdapterConfig {
        provider: ProviderKind::Binance,
        credentials: None,
        endpoint: Some(endpoint),
        app_name: Some("orderflow-market-data".to_owned()),
    };
    let adapter = create_adapter(&adapter_config)?;
    let symbol = SymbolId {
        venue: "BINANCE".to_owned(),
        symbol: "BTCUSDT".to_owned(),
    };
    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::new(1),
    );
    engine.start()?;
    engine.subscribe(symbol.clone(), 10)?;

    // The host calls poll_once from its supervised market-data loop.
    let _events = engine.poll_once(DataQualityFlags::NONE)?;
    let analytics = engine.analytics_snapshot(&symbol);
    println!("analytics={analytics:?}");
    engine.stop();
    Ok(())
}
```

The feature must be enabled when compiling the adapter crate:
[`binance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L24),
[`cqg`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L22), or
[`rithmic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L21). The factory returns
[`AdapterError::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L20)
when its selected provider was not compiled in; the variant is declared at
[`AdapterError::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L27).
The Nasdaq and CME adapters are not constructed by this factory: configure Nasdaq through
[`ItchMarketDataAdapter::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L73),
and construct the CME bridge with
[`CmeMdpRuntimeAdapter::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L173)
after installing its trusted baseline.

## Extend the SDK for another venue

For a new wire protocol, keep byte I/O separate from venue state. Reuse
[`StreamTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L181)
or [`DatagramTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L68)
when its socket model fits. Implement
[`AdapterProcessor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L243)
for the venue's frame decoder, session, sequence rules, recovery, and
normalization. Implement
[`AdapterTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L204)
only when the built-in transports do not meet the feed's I/O contract. The
processor must clone to an independent candidate state. Stage network writes
through [`AdapterCommands`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L112),
and normalized output through
[`AdapterEvents`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L38).

This factory composes your completed transport and processor with explicit
per-operation bounds. It returns a normal
[`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49),
so the runtime can own its lifecycle without a new provider enum or special
runtime path.

```rust
use of_adapters::sdk::{
    AdapterBuilder, AdapterLimits, AdapterProcessor, AdapterTransport,
    ComposedAdapter, SdkError,
};
use std::time::Duration;

fn compose_provider<T, P>(
    transport: T,
    processor: P,
) -> Result<ComposedAdapter<T, P>, SdkError>
where
    T: AdapterTransport,
    P: AdapterProcessor,
{
    AdapterBuilder::new(transport, processor)
        .with_limits(AdapterLimits::new(1_024, 64, 16, 65_536)?)
        .with_timeout(Duration::from_millis(250))
        .build()
}
```

The processor implements
[`on_connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L248),
[`on_subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L253),
[`on_unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L262), and
[`on_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L273). Stream input
may stop in the middle of a venue frame, so keep framing state bounded across
calls. On malformed sequences, unrepresentable events, or consumed input loss,
return an error instead of publishing a partial batch or silently advancing
state. Do not perform network writes directly from processor callbacks: staged
commands can have irreversible effects, so an admitted write failure closes
the adapter session.

[`AdapterBuilder::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L57),
[`AdapterBuilder::with_limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L67),
[`AdapterBuilder::with_timeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L73),
and [`AdapterBuilder::build`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L88)
compose the implementation. Pass the result to
[`Engine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L95), start
the runtime, and subscribe. Use this extension point for a new venue; for
existing CME or Nasdaq integrations, use their documented bridge instead of
rebuilding their feed handlers.
