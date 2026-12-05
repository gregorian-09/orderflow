# Cargo feature index

Cargo features change which APIs compile, which dependencies are included, and which runtime paths are available. A symbol's existence in source is not evidence that it exists in a build: check the owning crate feature here and the exact page for the API's feature-specific behavior. Features are additive unless the crate's manifest says otherwise.

## Adapter features

[`of_adapters` features](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L17) default to none. Provider and protocol gates are:

| Feature | Enables | Related reference |
| --- | --- | --- |
| `source-readiness` | Adapter readiness integration with `of_readiness` | [Provider profiles](provider-adapter-profiles.md), [Readiness admission](readiness-admission.md) |
| `transport-tls` | TLS support for adapter HTTP/WebSocket transport | [Socket transports](socket-transports.md), [HTTP transport](http-transport.md), [Binance Spot](binance-spot.md) |
| `binance` | Binance adapter and JSON parsing dependencies | [Binance Spot adapter](binance-spot.md) |
| `cqg` | CQG adapter and transport dependencies | [CQG and Rithmic](cqg-and-rithmic.md) |
| `cqg_proto` | Compatibility alias enabling `cqg` | [CQG and Rithmic](cqg-and-rithmic.md) |
| `rithmic` | Rithmic adapter and transport dependencies | [CQG and Rithmic](cqg-and-rithmic.md) |
| `nasdaq_itch` | Nasdaq ITCH plus SoupBinTCP and MoldUDP64 | [Nasdaq ITCH](nasdaq-itch.md), [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md) |
| `soupbintcp` | SoupBinTCP framing/session APIs | [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md) |
| `moldupd64` | MoldUDP64 datagram APIs | [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md) |

Provider features generally select compilation support; they do not imply live networking or provider authentication. Live adapter behavior also depends on endpoint configuration, transport policy, and host wiring.

## Analytics features

[`of_analytics` features](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/Cargo.toml#L20) default to `market-quality` and `liquidity`. Other opt-in groups are `impact`, `toxicity`, `volatility`, `regime`, `data-quality`, `feature-vector`, `resiliency`, `queue-fill`, `cross-asset`, `patterns`, `derivatives`, `institutional`, and `ml-features`. The aggregate `all` feature enables these groups together. Start from [analytics feature schemas and vectors](analytics-feature-schemas.md) to see feature IDs, then use the topic links in the [API Reference index](README.md#core-domain-and-analytics) for calculations and output interpretation.

`of_core` defaults to no optional features; its [`tickbar` feature](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/Cargo.toml#L23) enables the optional tickbar aggregation API. See [Analytics accumulator](analytics-accumulator.md) and [C ABI analytics](c-abi-analytics.md) for feature-dependent behavior.

## Runtime, execution, and C ABI features

[`of_runtime` features](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/Cargo.toml#L20) include `binance-recovery`, `cme-recovery`, `nasdaq-itch`, `nasdaq-recovery`, `tickbar`, and `async-supervisor`. `binance-recovery` enables Binance adapter support and `source-readiness`; `nasdaq-recovery` enables Nasdaq ITCH and `source-readiness`. `cme-recovery` is an empty dependency feature that gates the runtime CME recovery module. `nasdaq-itch` forwards protocol support from `of_adapters`; by itself it does not enable the separate Nasdaq recovery service. `async-supervisor` enables the Tokio-backed supervisor. See [Runtime Engine](runtime-engine.md), [Runtime isolation](runtime-isolation.md), and [Adapter configuration and discovery](adapter-configuration-and-discovery.md).

[`of_execution_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/Cargo.toml#L20) defaults to none; `fix` enables the optional FIX integration. [`of_ffi_c` features](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/Cargo.toml#L19) forward Rithmic, CQG, the CQG compatibility alias, Binance, tickbar, and Nasdaq ITCH support through the C ABI crate. The C header declares stable names, but optional functions may return a feature-disabled error when the library was built without their implementation. See [FIX execution adapter](fix-execution-adapter.md), [C ABI runtime](c-abi-runtime.md), and [C ABI execution](c-abi-execution.md).

## Build selection and verification

Use the workspace or crate manifest to choose the feature set explicitly. `--all-features` is useful for API surface coverage but is not representative of a minimal/default build. `--no-default-features` checks the no-optional-feature configuration for the selected package; it does not automatically check every feature combination. A feature matrix should verify supported combinations separately.

## See also

- [Adapter configuration and discovery](adapter-configuration-and-discovery.md)
- [Provider wire profiles](adapter-wire-profiles.md)
- [Command-line and reference-generation tools](tools-and-cli.md)
