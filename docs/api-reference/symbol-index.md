# Symbol index

Use this page to locate a public entry point by task. Each linked symbol opens its declaration; the adjacent reference link explains when to use it, what state it changes, and what failures mean. This is a navigation index, not an exhaustive generated listing of every private helper or every re-export alias. The [crate entry-point map](README.md#reference-map) shows package ownership; the [feature index](feature-index.md) identifies optional APIs.

## Core market-data types and calculations

| Symbol | Declared in | Reference |
| --- | --- | --- |
| [`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15), [`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24) | `of_core` | [Market-data domain values](core-domain-values.md) |
| [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93), [`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42), [`BookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L76) | `of_core` | [Market-data domain values](core-domain-values.md) |
| [`AnalyticsAccumulator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/accumulator.rs#L22) | `of_core` | [Analytics accumulator](analytics-accumulator.md) |
| [`AnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L112) | `of_core` | [Analytics accumulator](analytics-accumulator.md) |
| [`FeatureVector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/features.rs#L277) | `of_analytics` | [Analytics feature schemas and vectors](analytics-feature-schemas.md) |
| [`MarketQualityTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L193) | `of_analytics` | [Market and execution quality](market-and-execution-quality.md) |

## Market-data ingestion and recovery

| Symbol | Declared in | Reference |
| --- | --- | --- |
| [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49), [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12) | `of_adapters` | [Market-data adapter contract](market-data-adapter-contract.md) |
| [`AdapterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L11), [`ProviderKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L10) | `of_adapters` | [Adapter configuration and discovery](adapter-configuration-and-discovery.md) |
| [`BinanceAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/mod.rs#L147), [`BinanceSnapshotAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service.rs#L86) | Binance Spot | [Binance Spot adapter](binance-spot.md) |
| [`CmeMdpRuntimeAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L146), [`CmeMdpMbpBook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L296) | CME MDP | [CME MDP components](cme-mdp.md) |
| [`NasdaqItch5Codec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L675), [`ItchOrderBook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L564), [`ItchMarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L50) | Nasdaq ITCH | [Nasdaq ITCH](nasdaq-itch.md) |
| [`CqgAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/mod.rs#L40), [`RithmicAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L85) | CQG/Rithmic | [CQG and Rithmic](cqg-and-rithmic.md) |
| [`SbeMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L267), [`MoldUdp64Packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L271) | `of_adapters` | [SBE decoding](sbe-decoding.md), [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md) |

## Runtime, readiness, signals, and persistence

| Symbol | Declared in | Reference |
| --- | --- | --- |
| [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47) | `of_runtime` | [Runtime engine](runtime-engine.md) |
| [`ReadinessScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L45), [`ReadinessStamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60) | `of_readiness` | [Readiness admission](readiness-admission.md) |
| [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24), [`SignalRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L388) | `of_signals` | [Signal contracts and built-ins](signal-contracts-and-builtins.md) |
| [`RollingStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/rolling.rs#L21) | `of_persist` | [Rolling JSONL store](rolling-jsonl-store.md) |
| [`MarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/wal.rs#L14) | `of_persist` | [Segmented market-data WAL](segmented-market-data-wal.md) |
| [`MarketDataParquetWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/storage/parquet_writer.rs#L15) | `of_persist_parquet` | [Parquet cold export](parquet-cold-export.md) |

## Execution and order management

| Symbol | Declared in | Reference |
| --- | --- | --- |
| [`OrderRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L191), [`ExecutionEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L290) | `of_execution_core` | [Execution order contracts](execution-order-contracts.md) |
| [`ExecutionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_engine.rs#L16), [`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239) | `of_execution` | [Execution engine and routes](execution-engine-and-routes.md) |
| [`ProductionRiskEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L777), [`KillSwitchRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L719) | `of_execution` | [Production risk and kill-switch contracts](production-risk-and-kill-switch.md) |
| [`ProductionPositionLedger`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L642), [`DropCopyReconciler`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L677) | `of_execution` | [Execution ledger, drop copy, and reconciliation](execution-ledger-and-drop-copy.md) |
| [`TwapSlicePlanner`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/slicing.rs#L16), [`SorPlanner`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/strategies/sor.rs#L472) | `of_execution_algos` | [Execution algorithm families](execution-algorithm-families.md) |
| [`FixSessionEngine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/session.rs#L495), [`FixTransportExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/fix/live.rs#L806) | FIX | [FIX execution adapter](fix-execution-adapter.md), [FIX codec and session contracts](fix-codec-and-session.md) |

## Foreign-function interfaces

| Symbol | Language surface | Reference |
| --- | --- | --- |
| [`of_engine_create`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L15), [`of_get_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/analytics.rs#L440) | C ABI | [C ABI runtime](c-abi-runtime.md), [C ABI analytics](c-abi-analytics.md) |
| [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1558) | Python | [Python runtime](python-runtime.md), [Python execution](python-execution.md) |
| [`OrderflowEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L26) | Java | [Java runtime](java-runtime.md), [Java execution](java-execution.md) |

For ABI ownership, exact signatures, error statuses, and mapping of fields to declarations, use the language-specific pages above; matching method names do not imply identical lifecycle or ownership rules.
