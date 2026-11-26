# `of_ffi_c` Reference

> Generated from `crates/of_ffi_c/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.5.0`<br>
**Description:** C ABI facade for the Orderflow runtime<br>
**Source:** [`crates/of_ffi_c/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_ffi_c/src)<br>
**Generated Rustdoc:** [open `of_ffi_c` Rustdoc](https://docs.rs/of_ffi_c/0.5.0/of_ffi_c/)

This page is the crate-level index. The source links and generated
Rustdoc are authoritative for exact signatures, conditional compilation,
multiline declarations, and implementation-specific detail.

## Features

- `default`: empty feature
- `rithmic`: `of_adapters/rithmic`
- `cqg`: `of_adapters/cqg`
- `cqg_proto`: `of_adapters/cqg_proto`
- `binance`: `of_adapters/binance`
- `tickbar`: `of_core/tickbar`, `of_runtime/tickbar`
- `nasdaq_itch`: `of_adapters/nasdaq_itch`

## Local Dependencies

- [`of_adapters`](./of_adapters.md)
- [`of_core`](./of_core.md)
- [`of_execution`](./of_execution.md)
- [`of_execution_algos`](./of_execution_algos.md)
- [`of_execution_core`](./of_execution_core.md)
- [`of_persist`](./of_persist.md)
- [`of_runtime`](./of_runtime.md)
- [`of_signals`](./of_signals.md)

## Public Declaration Index

| Kind | Name | Summary | Source | Docs marker |
| --- | --- | --- | --- | --- |
| `struct` | `of_analytics_config_t` | Analytics configuration passed to [`of_engine_set_analytics_config`] | [`crates/of_ffi_c/src/support/types.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L6) | `present` |
| `struct` | `of_engine_config_t` | Engine configuration passed to [`of_engine_create`] | [`crates/of_ffi_c/src/support/types.rs:84`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L84) | `present` |
| `struct` | `of_market_data_wal_config_t` | Engine-owned segmented market-data WAL configuration | [`crates/of_ffi_c/src/support/types.rs:107`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L107) | `present` |
| `struct` | `of_symbol_t` | Symbol descriptor used by subscription and snapshot functions | [`crates/of_ffi_c/src/support/types.rs:132`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L132) | `present` |
| `struct` | `of_trade_t` | External trade payload accepted by [`of_ingest_trade`] | [`crates/of_ffi_c/src/support/types.rs:143`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L143) | `present` |
| `struct` | `of_book_t` | External order-book payload accepted by [`of_ingest_book`] | [`crates/of_ffi_c/src/support/types.rs:162`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L162) | `present` |
| `struct` | `of_external_feed_policy_t` | External-feed quality policy configured via [`of_configure_external_feed`] | [`crates/of_ffi_c/src/support/types.rs:185`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L185) | `present` |
| `enum` | `of_error_t` | Error codes returned by C ABI functions | [`crates/of_ffi_c/src/support/types.rs:195`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L195) | `present` |
| `struct` | `of_execution_route_config_t` | Execution route and risk configuration | [`crates/of_ffi_c/src/support/types.rs:218`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L218) | `present` |
| `struct` | `of_execution_order_request_t` | Execution order request | [`crates/of_ffi_c/src/support/types.rs:245`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L245) | `present` |
| `struct` | `of_execution_cancel_request_t` | Execution cancel request | [`crates/of_ffi_c/src/support/types.rs:278`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L278) | `present` |
| `struct` | `of_execution_amend_request_t` | Execution amend request | [`crates/of_ffi_c/src/support/types.rs:299`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L299) | `present` |
| `struct` | `of_execution_event_t` | Execution event returned by execution C APIs | [`crates/of_ffi_c/src/support/types.rs:325`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L325) | `present` |
| `struct` | `of_execution_order_state_t` | Execution order state returned by state query | [`crates/of_ffi_c/src/support/types.rs:369`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L369) | `present` |
| `struct` | `of_execution_health_t` | Execution health snapshot | [`crates/of_ffi_c/src/support/types.rs:399`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L399) | `present` |
| `struct` | `of_execution_metrics_t` | Execution metrics snapshot | [`crates/of_ffi_c/src/support/types.rs:411`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L411) | `present` |
| `struct` | `of_execution_wal_integrity_report_t` | Execution WAL integrity report returned by [`of_execution_wal_integrity_report`] | [`crates/of_ffi_c/src/support/types.rs:432`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L432) | `present` |
| `struct` | `of_execution_segmented_wal_integrity_report_t` | Segmented execution WAL integrity report returned by [`of_execution_segmented_wal_integrity_report`] | [`crates/of_ffi_c/src/support/types.rs:459`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L459) | `present` |
| `struct` | `of_execution_checkpoint_store_integrity_report_t` | Execution checkpoint store integrity report returned by [`of_execution_checkpoint_store_integrity_report`] | [`crates/of_ffi_c/src/support/types.rs:486`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L486) | `present` |
| `struct` | `of_execution_recovery_config_t` | Read-only execution recovery report configuration | [`crates/of_ffi_c/src/support/types.rs:510`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L510) | `present` |
| `struct` | `of_execution_concurrent_config_t` | Concurrent execution worker configuration | [`crates/of_ffi_c/src/support/types.rs:523`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L523) | `present` |
| `struct` | `of_execution_command_report_t` | Concurrent execution command report | [`crates/of_ffi_c/src/support/types.rs:535`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L535) | `present` |
| `struct` | `of_execution_twap_config_t` | Parent-order configuration for a deterministic TWAP algorithm | [`crates/of_ffi_c/src/support/types.rs:549`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L549) | `present` |
| `struct` | `of_execution_algo_child_plan_t` | Owned child-order plan produced by a deterministic execution algorithm | [`crates/of_ffi_c/src/support/types.rs:591`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L591) | `present` |
| `struct` | `of_execution_algo_progress_t` | Aggregate progress snapshot for an execution algorithm | [`crates/of_ffi_c/src/support/types.rs:631`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L631) | `present` |
| `struct` | `of_signal_config_parameter_t` | Tagged signal configuration parameter used by registry-based binding calls | [`crates/of_ffi_c/src/support/types.rs:651`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L651) | `present` |
| `struct` | `of_signal_validation_config_t` | Replay-validation policy passed to the signal validation facade | [`crates/of_ffi_c/src/support/types.rs:669`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L669) | `present` |
| `struct` | `of_signal_validation_event_t` | One analytics observation consumed by the signal replay validator | [`crates/of_ffi_c/src/support/types.rs:685`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L685) | `present` |
| `struct` | `of_engine` | Opaque engine handle | [`crates/of_ffi_c/src/support/types.rs:709`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L709) | `present` |
| `struct` | `of_execution_engine` | Opaque execution engine handle | [`crates/of_ffi_c/src/support/types.rs:715`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L715) | `present` |
| `struct` | `of_execution_concurrent_engine` | Opaque concurrent execution engine handle | [`crates/of_ffi_c/src/support/types.rs:720`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L720) | `present` |
| `struct` | `of_execution_twap_algo` | Opaque deterministic TWAP algorithm handle | [`crates/of_ffi_c/src/support/types.rs:725`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L725) | `present` |
| `struct` | `of_subscription` | Opaque subscription token | [`crates/of_ffi_c/src/support/types.rs:733`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L733) | `present` |
| `struct` | `of_event_t` | Event envelope dispatched to subscription callbacks | [`crates/of_ffi_c/src/support/types.rs:739`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L739) | `present` |
| `type` | `of_event_cb` | C callback signature for subscription delivery | [`crates/of_ffi_c/src/support/types.rs:757`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L757) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `field` | `of_analytics_config_t` | `agent_small_trade_threshold` | `: f64` | [`crates/of_ffi_c/src/support/types.rs:8`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L8) |
| `field` | `of_analytics_config_t` | `institutional_trade_threshold` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:10`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L10) |
| `field` | `of_analytics_config_t` | `cancel_arrival_window_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L12) |
| `field` | `of_analytics_config_t` | `vpin_volume_bucket` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:14`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L14) |
| `field` | `of_analytics_config_t` | `vpin_max_buckets` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:16`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L16) |
| `field` | `of_analytics_config_t` | `kyle_lambda_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L18) |
| `field` | `of_analytics_config_t` | `cvd_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:20`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L20) |
| `field` | `of_analytics_config_t` | `vol_estimator_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:22`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L22) |
| `field` | `of_analytics_config_t` | `noise_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L24) |
| `field` | `of_analytics_config_t` | `hasbrouck_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:26`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L26) |
| `field` | `of_analytics_config_t` | `almgren_chriss_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:28`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L28) |
| `field` | `of_analytics_config_t` | `acd_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:30`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L30) |
| `field` | `of_analytics_config_t` | `vol_signature_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:32`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L32) |
| `field` | `of_analytics_config_t` | `agent_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:34`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L34) |
| `field` | `of_analytics_config_t` | `agent_min_samples` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:36`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L36) |
| `field` | `of_analytics_config_t` | `institutional_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:38`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L38) |
| `field` | `of_analytics_config_t` | `resiliency_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:40`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L40) |
| `field` | `of_analytics_config_t` | `spread_decomp_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:42`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L42) |
| `field` | `of_analytics_config_t` | `regime_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:44`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L44) |
| `field` | `of_analytics_config_t` | `event_tracker_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L46) |
| `field` | `of_analytics_config_t` | `spread_tracker_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:48`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L48) |
| `field` | `of_analytics_config_t` | `default_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:50`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L50) |
| `field` | `of_engine_config_t` | `instance_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:86`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L86) |
| `field` | `of_engine_config_t` | `config_path` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:88`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L88) |
| `field` | `of_engine_config_t` | `log_level` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:90`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L90) |
| `field` | `of_engine_config_t` | `enable_persistence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:92`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L92) |
| `field` | `of_engine_config_t` | `audit_max_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L94) |
| `field` | `of_engine_config_t` | `audit_max_files` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:96`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L96) |
| `field` | `of_engine_config_t` | `audit_redact_tokens_csv` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:98`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L98) |
| `field` | `of_engine_config_t` | `data_retention_max_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:100`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L100) |
| `field` | `of_engine_config_t` | `data_retention_max_age_secs` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:102`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L102) |
| `field` | `of_market_data_wal_config_t` | `root_path` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:109`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L109) |
| `field` | `of_market_data_wal_config_t` | `max_segment_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:111`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L111) |
| `field` | `of_market_data_wal_config_t` | `max_payload_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:113`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L113) |
| `field` | `of_market_data_wal_config_t` | `sync_policy` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:115`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L115) |
| `field` | `of_market_data_wal_config_t` | `sync_every_records` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:117`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L117) |
| `field` | `of_market_data_wal_config_t` | `sync_manifest` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:119`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L119) |
| `field` | `of_market_data_wal_config_t` | `queue_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:121`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L121) |
| `field` | `of_market_data_wal_config_t` | `max_queued_payload_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:123`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L123) |
| `field` | `of_market_data_wal_config_t` | `failure_action` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:125`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L125) |
| `field` | `of_market_data_wal_config_t` | `writer_thread_name` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:127`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L127) |
| `field` | `of_symbol_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:134`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L134) |
| `field` | `of_symbol_t` | `symbol` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L136) |
| `field` | `of_symbol_t` | `depth_levels` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:138`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L138) |
| `field` | `of_trade_t` | `symbol` | `: of_symbol_t` | [`crates/of_ffi_c/src/support/types.rs:145`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L145) |
| `field` | `of_trade_t` | `price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:147`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L147) |
| `field` | `of_trade_t` | `size` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:149`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L149) |
| `field` | `of_trade_t` | `aggressor_side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:151`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L151) |
| `field` | `of_trade_t` | `sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:153`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L153) |
| `field` | `of_trade_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:155`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L155) |
| `field` | `of_trade_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:157`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L157) |
| `field` | `of_book_t` | `symbol` | `: of_symbol_t` | [`crates/of_ffi_c/src/support/types.rs:164`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L164) |
| `field` | `of_book_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:166`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L166) |
| `field` | `of_book_t` | `level` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:168`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L168) |
| `field` | `of_book_t` | `price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:170`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L170) |
| `field` | `of_book_t` | `size` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:172`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L172) |
| `field` | `of_book_t` | `action` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:174`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L174) |
| `field` | `of_book_t` | `sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:176`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L176) |
| `field` | `of_book_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:178`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L178) |
| `field` | `of_book_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:180`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L180) |
| `field` | `of_external_feed_policy_t` | `stale_after_ms` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:187`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L187) |
| `field` | `of_external_feed_policy_t` | `enforce_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:189`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L189) |
| `variant` | `of_error_t` | `OF_OK` | `OF_OK = 0` | [`crates/of_ffi_c/src/support/types.rs:197`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L197) |
| `variant` | `of_error_t` | `OF_ERR_INVALID_ARG` | `OF_ERR_INVALID_ARG = 1` | [`crates/of_ffi_c/src/support/types.rs:199`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L199) |
| `variant` | `of_error_t` | `OF_ERR_STATE` | `OF_ERR_STATE = 2` | [`crates/of_ffi_c/src/support/types.rs:201`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L201) |
| `variant` | `of_error_t` | `OF_ERR_IO` | `OF_ERR_IO = 3` | [`crates/of_ffi_c/src/support/types.rs:203`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L203) |
| `variant` | `of_error_t` | `OF_ERR_AUTH` | `OF_ERR_AUTH = 4` | [`crates/of_ffi_c/src/support/types.rs:205`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L205) |
| `variant` | `of_error_t` | `OF_ERR_BACKPRESSURE` | `OF_ERR_BACKPRESSURE = 5` | [`crates/of_ffi_c/src/support/types.rs:207`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L207) |
| `variant` | `of_error_t` | `OF_ERR_DATA_QUALITY` | `OF_ERR_DATA_QUALITY = 6` | [`crates/of_ffi_c/src/support/types.rs:209`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L209) |
| `variant` | `of_error_t` | `OF_ERR_RISK` | `OF_ERR_RISK = 7` | [`crates/of_ffi_c/src/support/types.rs:211`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L211) |
| `variant` | `of_error_t` | `OF_ERR_INTERNAL` | `OF_ERR_INTERNAL = 255` | [`crates/of_ffi_c/src/support/types.rs:213`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L213) |
| `field` | `of_execution_route_config_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:220`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L220) |
| `field` | `of_execution_route_config_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:222`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L222) |
| `field` | `of_execution_route_config_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:224`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L224) |
| `field` | `of_execution_route_config_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:226`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L226) |
| `field` | `of_execution_route_config_t` | `enabled` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:228`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L228) |
| `field` | `of_execution_route_config_t` | `kill_switch` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:230`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L230) |
| `field` | `of_execution_route_config_t` | `max_order_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:232`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L232) |
| `field` | `of_execution_route_config_t` | `max_order_notional` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:234`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L234) |
| `field` | `of_execution_route_config_t` | `max_open_orders` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:236`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L236) |
| `field` | `of_execution_route_config_t` | `max_open_notional` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:238`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L238) |
| `field` | `of_execution_route_config_t` | `price_band_ticks` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:240`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L240) |
| `field` | `of_execution_order_request_t` | `client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:247`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L247) |
| `field` | `of_execution_order_request_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:249`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L249) |
| `field` | `of_execution_order_request_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:251`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L251) |
| `field` | `of_execution_order_request_t` | `strategy_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:253`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L253) |
| `field` | `of_execution_order_request_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:255`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L255) |
| `field` | `of_execution_order_request_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:257`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L257) |
| `field` | `of_execution_order_request_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:259`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L259) |
| `field` | `of_execution_order_request_t` | `order_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:261`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L261) |
| `field` | `of_execution_order_request_t` | `time_in_force` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:263`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L263) |
| `field` | `of_execution_order_request_t` | `quantity` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:265`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L265) |
| `field` | `of_execution_order_request_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:267`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L267) |
| `field` | `of_execution_order_request_t` | `stop_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:269`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L269) |
| `field` | `of_execution_order_request_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:271`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L271) |
| `field` | `of_execution_order_request_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:273`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L273) |
| `field` | `of_execution_cancel_request_t` | `client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:280`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L280) |
| `field` | `of_execution_cancel_request_t` | `orig_client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:282`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L282) |
| `field` | `of_execution_cancel_request_t` | `venue_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:284`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L284) |
| `field` | `of_execution_cancel_request_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:286`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L286) |
| `field` | `of_execution_cancel_request_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:288`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L288) |
| `field` | `of_execution_cancel_request_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:290`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L290) |
| `field` | `of_execution_cancel_request_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:292`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L292) |
| `field` | `of_execution_cancel_request_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:294`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L294) |
| `field` | `of_execution_amend_request_t` | `client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:301`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L301) |
| `field` | `of_execution_amend_request_t` | `orig_client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:303`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L303) |
| `field` | `of_execution_amend_request_t` | `venue_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:305`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L305) |
| `field` | `of_execution_amend_request_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:307`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L307) |
| `field` | `of_execution_amend_request_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:309`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L309) |
| `field` | `of_execution_amend_request_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:311`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L311) |
| `field` | `of_execution_amend_request_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:313`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L313) |
| `field` | `of_execution_amend_request_t` | `quantity` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:315`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L315) |
| `field` | `of_execution_amend_request_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:317`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L317) |
| `field` | `of_execution_amend_request_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:319`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L319) |
| `field` | `of_execution_event_t` | `exec_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:327`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L327) |
| `field` | `of_execution_event_t` | `order_status` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:329`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L329) |
| `field` | `of_execution_event_t` | `client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:331`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L331) |
| `field` | `of_execution_event_t` | `orig_client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:333`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L333) |
| `field` | `of_execution_event_t` | `venue_order_id` | `: [c_char; 49]` | [`crates/of_ffi_c/src/support/types.rs:335`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L335) |
| `field` | `of_execution_event_t` | `execution_id` | `: [c_char; 49]` | [`crates/of_ffi_c/src/support/types.rs:337`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L337) |
| `field` | `of_execution_event_t` | `account_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:339`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L339) |
| `field` | `of_execution_event_t` | `route_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:341`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L341) |
| `field` | `of_execution_event_t` | `venue` | `: [c_char; 17]` | [`crates/of_ffi_c/src/support/types.rs:343`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L343) |
| `field` | `of_execution_event_t` | `instrument` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:345`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L345) |
| `field` | `of_execution_event_t` | `last_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:347`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L347) |
| `field` | `of_execution_event_t` | `last_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:349`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L349) |
| `field` | `of_execution_event_t` | `cumulative_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:351`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L351) |
| `field` | `of_execution_event_t` | `leaves_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:353`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L353) |
| `field` | `of_execution_event_t` | `average_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:355`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L355) |
| `field` | `of_execution_event_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:357`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L357) |
| `field` | `of_execution_event_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:359`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L359) |
| `field` | `of_execution_event_t` | `reason` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:361`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L361) |
| `field` | `of_execution_event_t` | `text` | `: [c_char; 129]` | [`crates/of_ffi_c/src/support/types.rs:363`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L363) |
| `field` | `of_execution_order_state_t` | `client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:371`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L371) |
| `field` | `of_execution_order_state_t` | `venue_order_id` | `: [c_char; 49]` | [`crates/of_ffi_c/src/support/types.rs:373`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L373) |
| `field` | `of_execution_order_state_t` | `account_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:375`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L375) |
| `field` | `of_execution_order_state_t` | `route_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:377`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L377) |
| `field` | `of_execution_order_state_t` | `venue` | `: [c_char; 17]` | [`crates/of_ffi_c/src/support/types.rs:379`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L379) |
| `field` | `of_execution_order_state_t` | `instrument` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:381`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L381) |
| `field` | `of_execution_order_state_t` | `status` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:383`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L383) |
| `field` | `of_execution_order_state_t` | `order_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:385`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L385) |
| `field` | `of_execution_order_state_t` | `cumulative_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:387`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L387) |
| `field` | `of_execution_order_state_t` | `leaves_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:389`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L389) |
| `field` | `of_execution_order_state_t` | `average_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:391`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L391) |
| `field` | `of_execution_order_state_t` | `updated_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:393`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L393) |
| `field` | `of_execution_health_t` | `connected` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:401`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L401) |
| `field` | `of_execution_health_t` | `degraded` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:403`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L403) |
| `field` | `of_execution_health_t` | `health_seq` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:405`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L405) |
| `field` | `of_execution_metrics_t` | `submitted` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:413`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L413) |
| `field` | `of_execution_metrics_t` | `cancelled` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:415`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L415) |
| `field` | `of_execution_metrics_t` | `amended` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:417`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L417) |
| `field` | `of_execution_metrics_t` | `events_applied` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:419`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L419) |
| `field` | `of_execution_metrics_t` | `risk_rejected` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:421`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L421) |
| `field` | `of_execution_metrics_t` | `adapter_errors` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:423`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L423) |
| `field` | `of_execution_metrics_t` | `recovered` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:425`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L425) |
| `field` | `of_execution_wal_integrity_report_t` | `records` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:434`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L434) |
| `field` | `of_execution_wal_integrity_report_t` | `bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:436`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L436) |
| `field` | `of_execution_wal_integrity_report_t` | `first_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:438`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L438) |
| `field` | `of_execution_wal_integrity_report_t` | `last_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:440`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L440) |
| `field` | `of_execution_wal_integrity_report_t` | `checksum_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:442`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L442) |
| `field` | `of_execution_wal_integrity_report_t` | `sequence_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:444`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L444) |
| `field` | `of_execution_wal_integrity_report_t` | `has_first_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:446`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L446) |
| `field` | `of_execution_wal_integrity_report_t` | `has_last_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:448`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L448) |
| `field` | `of_execution_wal_integrity_report_t` | `truncated_tail` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:450`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L450) |
| `field` | `of_execution_wal_integrity_report_t` | `valid` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:452`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L452) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `segments` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:461`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L461) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `records` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:463`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L463) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:465`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L465) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `first_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:467`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L467) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `last_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:469`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L469) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `checksum_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:471`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L471) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `sequence_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:473`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L473) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `has_first_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:475`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L475) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `has_last_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:477`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L477) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `valid` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:479`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L479) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `checkpoint_files` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:488`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L488) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `valid_checkpoints` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:490`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L490) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `invalid_checkpoints` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:492`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L492) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:494`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L494) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `latest_checkpoint_id` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:496`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L496) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `latest_last_applied_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:498`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L498) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `latest_created_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:500`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L500) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `has_latest` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:502`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L502) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `valid` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:504`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L504) |
| `field` | `of_execution_recovery_config_t` | `wal_root` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:512`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L512) |
| `field` | `of_execution_recovery_config_t` | `checkpoint_root` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:515`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L515) |
| `field` | `of_execution_recovery_config_t` | `require_checkpoint` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:517`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L517) |
| `field` | `of_execution_concurrent_config_t` | `command_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:525`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L525) |
| `field` | `of_execution_concurrent_config_t` | `report_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:527`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L527) |
| `field` | `of_execution_concurrent_config_t` | `event_buffer_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:529`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L529) |
| `field` | `of_execution_command_report_t` | `sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:537`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L537) |
| `field` | `of_execution_command_report_t` | `kind` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:539`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L539) |
| `field` | `of_execution_command_report_t` | `result_code` | `: i32` | [`crates/of_ffi_c/src/support/types.rs:541`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L541) |
| `field` | `of_execution_command_report_t` | `event_count` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:543`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L543) |
| `field` | `of_execution_twap_config_t` | `parent_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:551`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L551) |
| `field` | `of_execution_twap_config_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:553`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L553) |
| `field` | `of_execution_twap_config_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:555`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L555) |
| `field` | `of_execution_twap_config_t` | `strategy_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:557`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L557) |
| `field` | `of_execution_twap_config_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:559`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L559) |
| `field` | `of_execution_twap_config_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:561`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L561) |
| `field` | `of_execution_twap_config_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:563`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L563) |
| `field` | `of_execution_twap_config_t` | `order_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:565`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L565) |
| `field` | `of_execution_twap_config_t` | `time_in_force` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:567`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L567) |
| `field` | `of_execution_twap_config_t` | `total_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:569`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L569) |
| `field` | `of_execution_twap_config_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:571`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L571) |
| `field` | `of_execution_twap_config_t` | `stop_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:573`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L573) |
| `field` | `of_execution_twap_config_t` | `start_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:575`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L575) |
| `field` | `of_execution_twap_config_t` | `end_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:577`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L577) |
| `field` | `of_execution_twap_config_t` | `min_clip` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:579`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L579) |
| `field` | `of_execution_twap_config_t` | `max_clip` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:581`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L581) |
| `field` | `of_execution_twap_config_t` | `participation_cap_bps` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:583`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L583) |
| `field` | `of_execution_twap_config_t` | `slice_interval_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:585`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L585) |
| `field` | `of_execution_algo_child_plan_t` | `child_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:593`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L593) |
| `field` | `of_execution_algo_child_plan_t` | `parent_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:595`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L595) |
| `field` | `of_execution_algo_child_plan_t` | `client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:597`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L597) |
| `field` | `of_execution_algo_child_plan_t` | `account_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:599`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L599) |
| `field` | `of_execution_algo_child_plan_t` | `route_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:601`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L601) |
| `field` | `of_execution_algo_child_plan_t` | `strategy_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:603`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L603) |
| `field` | `of_execution_algo_child_plan_t` | `venue` | `: [c_char; 17]` | [`crates/of_ffi_c/src/support/types.rs:605`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L605) |
| `field` | `of_execution_algo_child_plan_t` | `instrument` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:607`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L607) |
| `field` | `of_execution_algo_child_plan_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:609`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L609) |
| `field` | `of_execution_algo_child_plan_t` | `order_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:611`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L611) |
| `field` | `of_execution_algo_child_plan_t` | `time_in_force` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:613`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L613) |
| `field` | `of_execution_algo_child_plan_t` | `quantity` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:615`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L615) |
| `field` | `of_execution_algo_child_plan_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:617`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L617) |
| `field` | `of_execution_algo_child_plan_t` | `stop_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:619`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L619) |
| `field` | `of_execution_algo_child_plan_t` | `due_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:621`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L621) |
| `field` | `of_execution_algo_child_plan_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:623`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L623) |
| `field` | `of_execution_algo_child_plan_t` | `has_plan` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:625`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L625) |
| `field` | `of_execution_algo_progress_t` | `target_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:633`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L633) |
| `field` | `of_execution_algo_progress_t` | `released_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:635`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L635) |
| `field` | `of_execution_algo_progress_t` | `completed_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:637`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L637) |
| `field` | `of_execution_algo_progress_t` | `open_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:639`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L639) |
| `field` | `of_execution_algo_progress_t` | `rejected_children` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:641`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L641) |
| `field` | `of_execution_algo_progress_t` | `terminal_children` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:643`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L643) |
| `field` | `of_execution_algo_progress_t` | `has_pending_plan` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:645`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L645) |
| `field` | `of_signal_config_parameter_t` | `name` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:653`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L653) |
| `field` | `of_signal_config_parameter_t` | `kind` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:655`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L655) |
| `field` | `of_signal_config_parameter_t` | `integer_value` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:657`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L657) |
| `field` | `of_signal_config_parameter_t` | `float_value` | `: f64` | [`crates/of_ffi_c/src/support/types.rs:659`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L659) |
| `field` | `of_signal_config_parameter_t` | `boolean_value` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:661`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L661) |
| `field` | `of_signal_config_parameter_t` | `text_value` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:663`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L663) |
| `field` | `of_signal_validation_config_t` | `markout_horizon_events` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:671`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L671) |
| `field` | `of_signal_validation_config_t` | `flat_price_threshold` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:673`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L673) |
| `field` | `of_signal_validation_config_t` | `min_confidence_bps` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:675`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L675) |
| `field` | `of_signal_validation_config_t` | `store_samples` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:677`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L677) |
| `field` | `of_signal_validation_config_t` | `check_monotonic_timestamps` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:679`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L679) |
| `field` | `of_signal_validation_event_t` | `delta` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:687`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L687) |
| `field` | `of_signal_validation_event_t` | `cumulative_delta` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:689`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L689) |
| `field` | `of_signal_validation_event_t` | `buy_volume` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:691`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L691) |
| `field` | `of_signal_validation_event_t` | `sell_volume` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:693`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L693) |
| `field` | `of_signal_validation_event_t` | `last_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:695`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L695) |
| `field` | `of_signal_validation_event_t` | `point_of_control` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:697`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L697) |
| `field` | `of_signal_validation_event_t` | `value_area_low` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:699`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L699) |
| `field` | `of_signal_validation_event_t` | `value_area_high` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:701`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L701) |
| `field` | `of_signal_validation_event_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:703`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L703) |
| `field` | `of_signal_validation_event_t` | `has_ts_exchange_ns` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:705`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L705) |
| `field` | `of_event_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:741`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L741) |
| `field` | `of_event_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:743`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L743) |
| `field` | `of_event_t` | `kind` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:745`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L745) |
| `field` | `of_event_t` | `payload` | `: *const c_void` | [`crates/of_ffi_c/src/support/types.rs:747`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L747) |
| `field` | `of_event_t` | `payload_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:749`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L749) |
| `field` | `of_event_t` | `schema_id` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:751`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L751) |
| `field` | `of_event_t` | `quality_flags` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:753`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L753) |
| `type` | `-` | `of_event_cb` | `= extern "C" fn(*const of_event_t, *mut c_void)` | [`crates/of_ffi_c/src/support/types.rs:757`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L757) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
