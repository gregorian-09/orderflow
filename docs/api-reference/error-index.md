# Error and failure index

This index links to public error types and to the API pages that explain the operation-specific recovery contract. Error names alone do not tell you whether an operation changed state, whether retry is safe, or whether readiness was revoked; follow the linked page before choosing retry behavior. The library's error text is for diagnostics unless a type explicitly documents a stable machine-readable code.

## Core and runtime

| Error surface | Declaration | Contract reference |
| --- | --- | --- |
| Domain analytics validation | [`AnalyticsError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L16) | [Market and execution quality](market-and-execution-quality.md) |
| Adapter lifecycle and polling | [`AdapterError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L21) | [Market-data adapter contract](market-data-adapter-contract.md) |
| Runtime lifecycle and ingestion | [`RuntimeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L74) | [Runtime engine](runtime-engine.md) |
| Subscription batch preparation/application | [`SubscriptionBatchError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L61) | [Runtime subscription batches](runtime-subscriptions.md) |
| Runtime state restore | [`RuntimeRestoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/domain_checkpoint/contracts.rs#L16) | [Native runtime checkpoints](runtime-native-checkpoints.md) |
| Runtime shutdown | [`RuntimeShutdownFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L83) | [Runtime engine](runtime-engine.md) |
| Adapter source supervision | [`AdapterSupervisorError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs#L34) | [Runtime observability](runtime-observability.md) |

## Market-data providers and protocols

| Error surface | Declaration | Contract reference |
| --- | --- | --- |
| Binance incremental depth | [`BinanceDepthError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/depth.rs#L23) | [Binance Spot adapter](binance-spot.md) |
| Binance snapshot service | [`BinanceSnapshotError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service/contracts.rs#L15) | [Binance Spot adapter](binance-spot.md) |
| CME UDP/SBE packet | [`CmeMdpDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L22) | [CME MDP components](cme-mdp.md) |
| CME buffered recovery | [`CmeMdpBufferedError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L212) | [CME MDP components](cme-mdp.md) |
| Nasdaq ITCH decoding | [`ItchDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L191) | [Nasdaq ITCH](nasdaq-itch.md) |
| Nasdaq book application | [`ItchOrderBookError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L118) | [Nasdaq ITCH](nasdaq-itch.md) |
| FIX parsing | [`FixParseError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L77) | [FIX codec and session contracts](fix-codec-and-session.md) |
| FIX profile validation | [`FixProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/contracts/errors.rs#L212) | [FIX codec and session contracts](fix-codec-and-session.md) |

Protocol errors include framing, range, profile, sequence, and capacity failures. For stream parsers, preserve unconsumed bytes after incomplete input; for sequence failures, do not resume live application until the documented recovery barrier is satisfied.

## Persistence and replay

| Error surface | Declaration | Contract reference |
| --- | --- | --- |
| General persistence operations | [`PersistError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L11) | [Rolling JSONL store](rolling-jsonl-store.md) |
| Raw-capture decoding | [`RawCaptureDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L169) | [Raw provider capture](raw-provider-capture.md) |
| Normalized event decoding | [`NormalizedMarketDataCodecError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/normalized_codec.rs#L178) | [Normalized event codec](normalized-event-codec.md) |
| Bounded writer admission | [`MarketDataWriterTryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/market_data_writer.rs#L158) | [Bounded WAL writer](bounded-market-data-writer.md) |
| Bounded replay validation | Typed replay and integrity errors | [Bounded WAL replay](bounded-wal-replay.md), [Market-data checkpoints and recovery](checkpoints-and-recovery.md) |

Persistence errors distinguish malformed data, resource bounds, I/O, integrity, and admission. An admission error usually means no ownership transfer; an I/O error may require inspecting writer health and the last durable barrier before retrying.

## Signals and execution

| Error surface | Declaration | Contract reference |
| --- | --- | --- |
| Signal registry validation | [`SignalRegistryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/registry.rs#L247) | [Signal contracts and built-ins](signal-contracts-and-builtins.md) |
| Signal checkpoint restore | [`SignalCheckpointRestoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/persistence/checkpoint.rs#L302) | [Signal checkpoints](signal-checkpoints.md) |
| Canonical order/execution state | [`ExecutionCoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_foundation.rs#L139) | [Execution order contracts](execution-order-contracts.md) |
| OMS command lifecycle | [`ExecutionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L19) | [Execution engine and routes](execution-engine-and-routes.md) |
| Concurrent command worker | [`ConcurrentExecutionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs#L137) | [Concurrent execution commands](concurrent-execution.md) |
| Production risk policy evaluation | [`ProductionRiskError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/production_risk.rs#L592) | [Production risk and kill-switch contracts](production-risk-and-kill-switch.md) |
| Kill-switch transitions | [`KillSwitchError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/risk/kill_switch.rs#L223) | [Production risk and kill-switch contracts](production-risk-and-kill-switch.md) |
| Position ledger application | [`PositionLedgerError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L546) | [Execution ledger, drop copy, and reconciliation](execution-ledger-and-drop-copy.md) |
| Incident bundle export/verification | [`ExecutionAuditBundleError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/operations/audit_bundle.rs#L580) | [Execution operations and evidence](execution-operations.md) |

## See also

- [Feature index](feature-index.md)
- [API Reference index](README.md)
- [Readiness admission](readiness-admission.md)
