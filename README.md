# Orderflow

[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/gregorian-09/orderflow?display_name=tag&sort=semver)](https://github.com/gregorian-09/orderflow/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)

**Build market-data and execution systems with explicit boundaries.** Orderflow
is a Rust-first toolkit for normalizing market events, maintaining books and
analytics, evaluating signals, and managing order lifecycles. C, Python, and
Java bindings make the native engine available to applications in those
languages.

Orderflow supplies reusable components; the integrating application connects
them and owns strategy decisions, account and instrument policy, credentials,
and permission to trade. A successful build, simulation, or protocol session
does not certify a provider or make a strategy production-safe.

## How the pieces fit

```mermaid
flowchart LR
    FEED[Market-data provider] --> ADAPTER[Adapters and normalization]
    ADAPTER --> RUNTIME[Runtime]
    RUNTIME --> STATE[Books and analytics]
    STATE --> SIGNAL[Signals]
    SIGNAL --> HOST[Your application]
    HOST --> GATE[Readiness and risk]
    GATE --> OMS[Execution and OMS]
    OMS --> VENUE[Execution venue]
    RUNTIME --> STORE[Persistence and replay]
    OMS --> STORE
    STORE -. evidence for review .-> HOST
```

The arrows show responsibility handoffs. Your application decides how to join
inputs, whether a signal becomes an order intent, and when evidence is
sufficient to resume after recovery.

## What you can build

- **Market-data pipelines:** provider adapters, normalized trades and book
  updates, sequence tracking, snapshots, and recovery.
- **Market analytics:** spread and depth, trade flow and VPIN, volatility and
  impact, patterns and regimes, derivatives diagnostics, and execution quality.
- **Signal workflows:** built-in and custom signal modules, replay validation,
  explanations, calibration, and quality gates.
- **Auditable execution:** canonical orders and reports, route and risk checks,
  OMS state, simulated execution, journals, recovery, reconciliation, and
  deterministic parent/child planning.
- **Application integration:** C ABI plus Python `ctypes` and Java JNA
  bindings.

These are composable capabilities, not a turnkey brokerage service. Provider
access, venue-specific behavior, live transport configuration, and certification
remain the responsibility of the integration.

## Try the core analytics

For the latest published release, add `of_core` to a Rust package:

```toml
[dependencies]
of_core = "0.5.0"
```

The example creates a [`SymbolId`](./crates/of_core/src/domain/domain.rs#L15),
feeds a [`TradePrint`](./crates/of_core/src/domain/domain.rs#L93) with a
[`Side`](./crates/of_core/src/domain/domain.rs#L24) into an
[`AnalyticsAccumulator`](./crates/of_core/src/analytics/accumulator.rs#L22),
then reads its [`snapshot`](./crates/of_core/src/analytics/accumulator.rs#L170)
and [`derived_snapshot`](./crates/of_core/src/analytics/accumulator.rs#L175).
The trade is applied by
[`AnalyticsAccumulator::on_trade`](./crates/of_core/src/analytics/accumulator.rs#L71):

```rust
use of_core::{AnalyticsAccumulator, Side, SymbolId, TradePrint};

fn main() {
    let mut analytics = AnalyticsAccumulator::default();
    let trade = TradePrint {
        symbol: SymbolId {
            venue: "SIM".to_owned(),
            symbol: "ES".to_owned(),
        },
        price: 5_000,
        size: 2,
        aggressor_side: Side::Bid,
        sequence: 1,
        ts_exchange_ns: 1_000_000_000,
        ts_recv_ns: 1_000_000_010,
    };

    analytics.on_trade(&trade);
    let snapshot = analytics.snapshot();
    let derived = analytics.derived_snapshot();
    println!(
        "trades={} volume={} last_price={}",
        derived.trade_count,
        derived.total_volume,
        snapshot.last_price,
    );
}
```

It prints `trades=1 volume=2 last_price=5000`. Price and size are integer
values; their scales come from the instrument convention supplied by the host.
For the complete Rust task flow, see [Ingest a Trade and Read Analytics](./docs/guides/ingest-a-trade-and-read-analytics.md).

## Find what you need

| Goal | Start here |
|---|---|
| Understand the model and system boundaries | [Concepts](./docs/concepts/README.md) |
| Follow a task with code | [Guides](./docs/guides/README.md) |
| Trace ownership and data flow | [Architecture](./docs/architecture/README.md) |
| Look up public contracts and behavior | [API Reference](./docs/api-reference/README.md) |
| Operate, recover, and assess compatibility | [Operations and Compatibility](./docs/operations-and-compatibility/README.md) |
| Understand the workspace and contribute | [Contributor Reference](./docs/contributors/README.md) |
| Use the native engine from another language | [C](./docs/guides/integrate-with-c-python-or-java.md#c), [Python](./bindings/python/README.md), or [Java](./bindings/java/README.md) |

The reference links important Rust symbols inline to their declarations or
implementations. The [workspace package map](./docs/README.md#rust-workspace-packages)
shows which crate owns each responsibility.

## Release status

The latest tagged repository release is `v0.5.0`. Release `0.6.0` is being
prepared and has not been tagged or published. Package versions can differ
within one repository release; check the [release notes](./RELEASE_NOTES.md)
for the current package matrix, compatibility scope, and upgrade guidance.

## Build from source

```bash
cargo build --workspace --all-features
```

Run the workspace checks with:

```bash
cargo test --workspace --all-features
```

For binding setup and native library requirements, follow the [Python](./bindings/python/README.md)
and [Java](./bindings/java/README.md) package guides.

## License

Orderflow is distributed under the [MIT License](./LICENSE).
