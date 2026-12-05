# `of_ffi_c` Reference

> Generated from `crates/of_ffi_c/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.6.0`<br>
**Description:** C ABI facade for the Orderflow runtime<br>
**Source:** [`crates/of_ffi_c/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_ffi_c/src)<br>
**Generated Rustdoc:** [open `of_ffi_c` Rustdoc](https://docs.rs/of_ffi_c/0.6.0/of_ffi_c/)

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
| `struct` | `of_analytics_config_t` | Analytics configuration passed to [`of_engine_set_analytics_config`] | [`crates/of_ffi_c/src/support/types.rs:17`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L17) | `present` |
| `struct` | `of_engine_config_t` | Engine configuration passed to [`of_engine_create`] | [`crates/of_ffi_c/src/support/types.rs:95`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L95) | `present` |
| `struct` | `of_market_data_wal_config_t` | Engine-owned segmented market-data WAL configuration | [`crates/of_ffi_c/src/support/types.rs:118`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L118) | `present` |
| `struct` | `of_symbol_t` | Symbol descriptor used by subscription and snapshot functions | [`crates/of_ffi_c/src/support/types.rs:143`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L143) | `present` |
| `struct` | `of_trade_t` | External trade payload accepted by [`of_ingest_trade`] | [`crates/of_ffi_c/src/support/types.rs:154`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L154) | `present` |
| `struct` | `of_book_t` | External order-book payload accepted by [`of_ingest_book`] | [`crates/of_ffi_c/src/support/types.rs:173`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L173) | `present` |
| `struct` | `of_external_feed_policy_t` | External-feed quality policy configured via [`of_configure_external_feed`] | [`crates/of_ffi_c/src/support/types.rs:196`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L196) | `present` |
| `enum` | `of_error_t` | Error codes returned by C ABI functions | [`crates/of_ffi_c/src/support/types.rs:206`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L206) | `present` |
| `struct` | `of_execution_route_config_t` | Execution route and risk configuration | [`crates/of_ffi_c/src/support/types.rs:229`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L229) | `present` |
| `struct` | `of_execution_order_request_t` | Execution order request | [`crates/of_ffi_c/src/support/types.rs:256`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L256) | `present` |
| `struct` | `of_execution_cancel_request_t` | Execution cancel request | [`crates/of_ffi_c/src/support/types.rs:289`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L289) | `present` |
| `struct` | `of_execution_amend_request_t` | Execution amend request | [`crates/of_ffi_c/src/support/types.rs:310`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L310) | `present` |
| `struct` | `of_execution_event_t` | Execution event returned by execution C APIs | [`crates/of_ffi_c/src/support/types.rs:336`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L336) | `present` |
| `struct` | `of_execution_order_state_t` | Execution order state returned by state query | [`crates/of_ffi_c/src/support/types.rs:380`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L380) | `present` |
| `struct` | `of_execution_health_t` | Execution health snapshot | [`crates/of_ffi_c/src/support/types.rs:410`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L410) | `present` |
| `struct` | `of_execution_metrics_t` | Execution metrics snapshot | [`crates/of_ffi_c/src/support/types.rs:422`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L422) | `present` |
| `struct` | `of_execution_wal_integrity_report_t` | Execution WAL integrity report returned by [`of_execution_wal_integrity_report`] | [`crates/of_ffi_c/src/support/types.rs:443`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L443) | `present` |
| `struct` | `of_execution_segmented_wal_integrity_report_t` | Segmented execution WAL integrity report returned by [`of_execution_segmented_wal_integrity_report`] | [`crates/of_ffi_c/src/support/types.rs:470`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L470) | `present` |
| `struct` | `of_execution_checkpoint_store_integrity_report_t` | Execution checkpoint store integrity report returned by [`of_execution_checkpoint_store_integrity_report`] | [`crates/of_ffi_c/src/support/types.rs:497`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L497) | `present` |
| `struct` | `of_execution_recovery_config_t` | Read-only execution recovery report configuration | [`crates/of_ffi_c/src/support/types.rs:521`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L521) | `present` |
| `struct` | `of_execution_concurrent_config_t` | Concurrent execution worker configuration | [`crates/of_ffi_c/src/support/types.rs:534`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L534) | `present` |
| `struct` | `of_execution_command_report_t` | Concurrent execution command report | [`crates/of_ffi_c/src/support/types.rs:546`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L546) | `present` |
| `struct` | `of_execution_twap_config_t` | Parent-order configuration for a deterministic TWAP algorithm | [`crates/of_ffi_c/src/support/types.rs:560`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L560) | `present` |
| `struct` | `of_execution_algo_child_plan_t` | Owned child-order plan produced by a deterministic execution algorithm | [`crates/of_ffi_c/src/support/types.rs:602`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L602) | `present` |
| `struct` | `of_execution_algo_progress_t` | Aggregate progress snapshot for an execution algorithm | [`crates/of_ffi_c/src/support/types.rs:642`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L642) | `present` |
| `struct` | `of_signal_config_parameter_t` | Tagged signal configuration parameter used by registry-based binding calls | [`crates/of_ffi_c/src/support/types.rs:662`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L662) | `present` |
| `struct` | `of_signal_validation_config_t` | Replay-validation policy passed to the signal validation facade | [`crates/of_ffi_c/src/support/types.rs:680`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L680) | `present` |
| `struct` | `of_signal_validation_event_t` | One analytics observation consumed by the signal replay validator | [`crates/of_ffi_c/src/support/types.rs:696`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L696) | `present` |
| `struct` | `of_engine` | Opaque engine handle | [`crates/of_ffi_c/src/support/types.rs:720`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L720) | `present` |
| `struct` | `of_execution_engine` | Opaque execution engine handle | [`crates/of_ffi_c/src/support/types.rs:726`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L726) | `present` |
| `struct` | `of_execution_concurrent_engine` | Opaque concurrent execution engine handle | [`crates/of_ffi_c/src/support/types.rs:731`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L731) | `present` |
| `struct` | `of_execution_twap_algo` | Opaque deterministic TWAP algorithm handle | [`crates/of_ffi_c/src/support/types.rs:736`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L736) | `present` |
| `struct` | `of_subscription` | Opaque subscription token | [`crates/of_ffi_c/src/support/types.rs:744`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L744) | `present` |
| `struct` | `of_event_t` | Event envelope dispatched to subscription callbacks | [`crates/of_ffi_c/src/support/types.rs:750`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L750) | `present` |
| `type` | `of_event_cb` | C callback signature for subscription delivery | [`crates/of_ffi_c/src/support/types.rs:768`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L768) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `field` | `of_analytics_config_t` | `agent_small_trade_threshold` | `: f64` | [`crates/of_ffi_c/src/support/types.rs:19`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L19) |
| `field` | `of_analytics_config_t` | `institutional_trade_threshold` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L21) |
| `field` | `of_analytics_config_t` | `cancel_arrival_window_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L23) |
| `field` | `of_analytics_config_t` | `vpin_volume_bucket` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L25) |
| `field` | `of_analytics_config_t` | `vpin_max_buckets` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L27) |
| `field` | `of_analytics_config_t` | `kyle_lambda_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:29`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L29) |
| `field` | `of_analytics_config_t` | `cvd_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L31) |
| `field` | `of_analytics_config_t` | `vol_estimator_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:33`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L33) |
| `field` | `of_analytics_config_t` | `noise_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:35`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L35) |
| `field` | `of_analytics_config_t` | `hasbrouck_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L37) |
| `field` | `of_analytics_config_t` | `almgren_chriss_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L39) |
| `field` | `of_analytics_config_t` | `acd_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:41`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L41) |
| `field` | `of_analytics_config_t` | `vol_signature_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:43`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L43) |
| `field` | `of_analytics_config_t` | `agent_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:45`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L45) |
| `field` | `of_analytics_config_t` | `agent_min_samples` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:47`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L47) |
| `field` | `of_analytics_config_t` | `institutional_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:49`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L49) |
| `field` | `of_analytics_config_t` | `resiliency_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:51`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L51) |
| `field` | `of_analytics_config_t` | `spread_decomp_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:53`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L53) |
| `field` | `of_analytics_config_t` | `regime_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:55`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L55) |
| `field` | `of_analytics_config_t` | `event_tracker_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:57`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L57) |
| `field` | `of_analytics_config_t` | `spread_tracker_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:59`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L59) |
| `field` | `of_analytics_config_t` | `default_max_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:61`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L61) |
| `field` | `of_engine_config_t` | `instance_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:97`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L97) |
| `field` | `of_engine_config_t` | `config_path` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:99`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L99) |
| `field` | `of_engine_config_t` | `log_level` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:101`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L101) |
| `field` | `of_engine_config_t` | `enable_persistence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:103`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L103) |
| `field` | `of_engine_config_t` | `audit_max_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:105`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L105) |
| `field` | `of_engine_config_t` | `audit_max_files` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:107`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L107) |
| `field` | `of_engine_config_t` | `audit_redact_tokens_csv` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:109`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L109) |
| `field` | `of_engine_config_t` | `data_retention_max_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:111`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L111) |
| `field` | `of_engine_config_t` | `data_retention_max_age_secs` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:113`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L113) |
| `field` | `of_market_data_wal_config_t` | `root_path` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:120`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L120) |
| `field` | `of_market_data_wal_config_t` | `max_segment_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:122`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L122) |
| `field` | `of_market_data_wal_config_t` | `max_payload_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:124`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L124) |
| `field` | `of_market_data_wal_config_t` | `sync_policy` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:126`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L126) |
| `field` | `of_market_data_wal_config_t` | `sync_every_records` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:128`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L128) |
| `field` | `of_market_data_wal_config_t` | `sync_manifest` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:130`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L130) |
| `field` | `of_market_data_wal_config_t` | `queue_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:132`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L132) |
| `field` | `of_market_data_wal_config_t` | `max_queued_payload_bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:134`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L134) |
| `field` | `of_market_data_wal_config_t` | `failure_action` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:136`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L136) |
| `field` | `of_market_data_wal_config_t` | `writer_thread_name` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:138`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L138) |
| `field` | `of_symbol_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:145`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L145) |
| `field` | `of_symbol_t` | `symbol` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:147`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L147) |
| `field` | `of_symbol_t` | `depth_levels` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:149`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L149) |
| `field` | `of_trade_t` | `symbol` | `: of_symbol_t` | [`crates/of_ffi_c/src/support/types.rs:156`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L156) |
| `field` | `of_trade_t` | `price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:158`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L158) |
| `field` | `of_trade_t` | `size` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:160`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L160) |
| `field` | `of_trade_t` | `aggressor_side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:162`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L162) |
| `field` | `of_trade_t` | `sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:164`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L164) |
| `field` | `of_trade_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:166`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L166) |
| `field` | `of_trade_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:168`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L168) |
| `field` | `of_book_t` | `symbol` | `: of_symbol_t` | [`crates/of_ffi_c/src/support/types.rs:175`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L175) |
| `field` | `of_book_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:177`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L177) |
| `field` | `of_book_t` | `level` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:179`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L179) |
| `field` | `of_book_t` | `price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:181`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L181) |
| `field` | `of_book_t` | `size` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:183`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L183) |
| `field` | `of_book_t` | `action` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:185`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L185) |
| `field` | `of_book_t` | `sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:187`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L187) |
| `field` | `of_book_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:189`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L189) |
| `field` | `of_book_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:191`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L191) |
| `field` | `of_external_feed_policy_t` | `stale_after_ms` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:198`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L198) |
| `field` | `of_external_feed_policy_t` | `enforce_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:200`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L200) |
| `variant` | `of_error_t` | `OF_OK` | `OF_OK = 0` | [`crates/of_ffi_c/src/support/types.rs:208`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L208) |
| `variant` | `of_error_t` | `OF_ERR_INVALID_ARG` | `OF_ERR_INVALID_ARG = 1` | [`crates/of_ffi_c/src/support/types.rs:210`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L210) |
| `variant` | `of_error_t` | `OF_ERR_STATE` | `OF_ERR_STATE = 2` | [`crates/of_ffi_c/src/support/types.rs:212`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L212) |
| `variant` | `of_error_t` | `OF_ERR_IO` | `OF_ERR_IO = 3` | [`crates/of_ffi_c/src/support/types.rs:214`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L214) |
| `variant` | `of_error_t` | `OF_ERR_AUTH` | `OF_ERR_AUTH = 4` | [`crates/of_ffi_c/src/support/types.rs:216`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L216) |
| `variant` | `of_error_t` | `OF_ERR_BACKPRESSURE` | `OF_ERR_BACKPRESSURE = 5` | [`crates/of_ffi_c/src/support/types.rs:218`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L218) |
| `variant` | `of_error_t` | `OF_ERR_DATA_QUALITY` | `OF_ERR_DATA_QUALITY = 6` | [`crates/of_ffi_c/src/support/types.rs:220`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L220) |
| `variant` | `of_error_t` | `OF_ERR_RISK` | `OF_ERR_RISK = 7` | [`crates/of_ffi_c/src/support/types.rs:222`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L222) |
| `variant` | `of_error_t` | `OF_ERR_INTERNAL` | `OF_ERR_INTERNAL = 255` | [`crates/of_ffi_c/src/support/types.rs:224`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L224) |
| `field` | `of_execution_route_config_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:231`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L231) |
| `field` | `of_execution_route_config_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:233`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L233) |
| `field` | `of_execution_route_config_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:235`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L235) |
| `field` | `of_execution_route_config_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:237`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L237) |
| `field` | `of_execution_route_config_t` | `enabled` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:239`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L239) |
| `field` | `of_execution_route_config_t` | `kill_switch` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:241`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L241) |
| `field` | `of_execution_route_config_t` | `max_order_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:243`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L243) |
| `field` | `of_execution_route_config_t` | `max_order_notional` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:245`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L245) |
| `field` | `of_execution_route_config_t` | `max_open_orders` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:247`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L247) |
| `field` | `of_execution_route_config_t` | `max_open_notional` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:249`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L249) |
| `field` | `of_execution_route_config_t` | `price_band_ticks` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:251`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L251) |
| `field` | `of_execution_order_request_t` | `client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:258`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L258) |
| `field` | `of_execution_order_request_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:260`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L260) |
| `field` | `of_execution_order_request_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:262`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L262) |
| `field` | `of_execution_order_request_t` | `strategy_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:264`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L264) |
| `field` | `of_execution_order_request_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:266`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L266) |
| `field` | `of_execution_order_request_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:268`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L268) |
| `field` | `of_execution_order_request_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:270`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L270) |
| `field` | `of_execution_order_request_t` | `order_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:272`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L272) |
| `field` | `of_execution_order_request_t` | `time_in_force` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:274`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L274) |
| `field` | `of_execution_order_request_t` | `quantity` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:276`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L276) |
| `field` | `of_execution_order_request_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:278`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L278) |
| `field` | `of_execution_order_request_t` | `stop_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:280`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L280) |
| `field` | `of_execution_order_request_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:282`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L282) |
| `field` | `of_execution_order_request_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:284`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L284) |
| `field` | `of_execution_cancel_request_t` | `client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:291`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L291) |
| `field` | `of_execution_cancel_request_t` | `orig_client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:293`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L293) |
| `field` | `of_execution_cancel_request_t` | `venue_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:295`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L295) |
| `field` | `of_execution_cancel_request_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:297`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L297) |
| `field` | `of_execution_cancel_request_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:299`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L299) |
| `field` | `of_execution_cancel_request_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:301`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L301) |
| `field` | `of_execution_cancel_request_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:303`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L303) |
| `field` | `of_execution_cancel_request_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:305`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L305) |
| `field` | `of_execution_amend_request_t` | `client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:312`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L312) |
| `field` | `of_execution_amend_request_t` | `orig_client_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:314`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L314) |
| `field` | `of_execution_amend_request_t` | `venue_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:316`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L316) |
| `field` | `of_execution_amend_request_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:318`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L318) |
| `field` | `of_execution_amend_request_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:320`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L320) |
| `field` | `of_execution_amend_request_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:322`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L322) |
| `field` | `of_execution_amend_request_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:324`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L324) |
| `field` | `of_execution_amend_request_t` | `quantity` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:326`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L326) |
| `field` | `of_execution_amend_request_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:328`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L328) |
| `field` | `of_execution_amend_request_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:330`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L330) |
| `field` | `of_execution_event_t` | `exec_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:338`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L338) |
| `field` | `of_execution_event_t` | `order_status` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:340`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L340) |
| `field` | `of_execution_event_t` | `client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:342`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L342) |
| `field` | `of_execution_event_t` | `orig_client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:344`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L344) |
| `field` | `of_execution_event_t` | `venue_order_id` | `: [c_char; 49]` | [`crates/of_ffi_c/src/support/types.rs:346`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L346) |
| `field` | `of_execution_event_t` | `execution_id` | `: [c_char; 49]` | [`crates/of_ffi_c/src/support/types.rs:348`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L348) |
| `field` | `of_execution_event_t` | `account_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:350`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L350) |
| `field` | `of_execution_event_t` | `route_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:352`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L352) |
| `field` | `of_execution_event_t` | `venue` | `: [c_char; 17]` | [`crates/of_ffi_c/src/support/types.rs:354`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L354) |
| `field` | `of_execution_event_t` | `instrument` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:356`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L356) |
| `field` | `of_execution_event_t` | `last_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:358`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L358) |
| `field` | `of_execution_event_t` | `last_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:360`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L360) |
| `field` | `of_execution_event_t` | `cumulative_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:362`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L362) |
| `field` | `of_execution_event_t` | `leaves_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:364`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L364) |
| `field` | `of_execution_event_t` | `average_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:366`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L366) |
| `field` | `of_execution_event_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:368`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L368) |
| `field` | `of_execution_event_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:370`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L370) |
| `field` | `of_execution_event_t` | `reason` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:372`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L372) |
| `field` | `of_execution_event_t` | `text` | `: [c_char; 129]` | [`crates/of_ffi_c/src/support/types.rs:374`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L374) |
| `field` | `of_execution_order_state_t` | `client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:382`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L382) |
| `field` | `of_execution_order_state_t` | `venue_order_id` | `: [c_char; 49]` | [`crates/of_ffi_c/src/support/types.rs:384`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L384) |
| `field` | `of_execution_order_state_t` | `account_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:386`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L386) |
| `field` | `of_execution_order_state_t` | `route_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:388`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L388) |
| `field` | `of_execution_order_state_t` | `venue` | `: [c_char; 17]` | [`crates/of_ffi_c/src/support/types.rs:390`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L390) |
| `field` | `of_execution_order_state_t` | `instrument` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:392`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L392) |
| `field` | `of_execution_order_state_t` | `status` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:394`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L394) |
| `field` | `of_execution_order_state_t` | `order_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:396`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L396) |
| `field` | `of_execution_order_state_t` | `cumulative_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:398`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L398) |
| `field` | `of_execution_order_state_t` | `leaves_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:400`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L400) |
| `field` | `of_execution_order_state_t` | `average_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:402`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L402) |
| `field` | `of_execution_order_state_t` | `updated_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:404`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L404) |
| `field` | `of_execution_health_t` | `connected` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:412`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L412) |
| `field` | `of_execution_health_t` | `degraded` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:414`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L414) |
| `field` | `of_execution_health_t` | `health_seq` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:416`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L416) |
| `field` | `of_execution_metrics_t` | `submitted` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:424`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L424) |
| `field` | `of_execution_metrics_t` | `cancelled` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:426`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L426) |
| `field` | `of_execution_metrics_t` | `amended` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:428`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L428) |
| `field` | `of_execution_metrics_t` | `events_applied` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:430`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L430) |
| `field` | `of_execution_metrics_t` | `risk_rejected` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:432`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L432) |
| `field` | `of_execution_metrics_t` | `adapter_errors` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:434`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L434) |
| `field` | `of_execution_metrics_t` | `recovered` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:436`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L436) |
| `field` | `of_execution_wal_integrity_report_t` | `records` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:445`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L445) |
| `field` | `of_execution_wal_integrity_report_t` | `bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:447`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L447) |
| `field` | `of_execution_wal_integrity_report_t` | `first_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:449`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L449) |
| `field` | `of_execution_wal_integrity_report_t` | `last_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:451`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L451) |
| `field` | `of_execution_wal_integrity_report_t` | `checksum_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:453`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L453) |
| `field` | `of_execution_wal_integrity_report_t` | `sequence_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:455`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L455) |
| `field` | `of_execution_wal_integrity_report_t` | `has_first_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:457`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L457) |
| `field` | `of_execution_wal_integrity_report_t` | `has_last_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:459`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L459) |
| `field` | `of_execution_wal_integrity_report_t` | `truncated_tail` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:461`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L461) |
| `field` | `of_execution_wal_integrity_report_t` | `valid` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:463`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L463) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `segments` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:472`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L472) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `records` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:474`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L474) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:476`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L476) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `first_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:478`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L478) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `last_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:480`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L480) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `checksum_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:482`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L482) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `sequence_failures` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:484`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L484) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `has_first_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:486`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L486) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `has_last_sequence` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:488`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L488) |
| `field` | `of_execution_segmented_wal_integrity_report_t` | `valid` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:490`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L490) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `checkpoint_files` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:499`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L499) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `valid_checkpoints` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:501`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L501) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `invalid_checkpoints` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:503`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L503) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `bytes` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:505`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L505) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `latest_checkpoint_id` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:507`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L507) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `latest_last_applied_sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:509`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L509) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `latest_created_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:511`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L511) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `has_latest` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:513`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L513) |
| `field` | `of_execution_checkpoint_store_integrity_report_t` | `valid` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:515`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L515) |
| `field` | `of_execution_recovery_config_t` | `wal_root` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:523`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L523) |
| `field` | `of_execution_recovery_config_t` | `checkpoint_root` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:526`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L526) |
| `field` | `of_execution_recovery_config_t` | `require_checkpoint` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:528`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L528) |
| `field` | `of_execution_concurrent_config_t` | `command_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:536`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L536) |
| `field` | `of_execution_concurrent_config_t` | `report_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:538`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L538) |
| `field` | `of_execution_concurrent_config_t` | `event_buffer_capacity` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:540`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L540) |
| `field` | `of_execution_command_report_t` | `sequence` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:548`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L548) |
| `field` | `of_execution_command_report_t` | `kind` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:550`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L550) |
| `field` | `of_execution_command_report_t` | `result_code` | `: i32` | [`crates/of_ffi_c/src/support/types.rs:552`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L552) |
| `field` | `of_execution_command_report_t` | `event_count` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:554`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L554) |
| `field` | `of_execution_twap_config_t` | `parent_order_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:562`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L562) |
| `field` | `of_execution_twap_config_t` | `account_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:564`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L564) |
| `field` | `of_execution_twap_config_t` | `route_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:566`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L566) |
| `field` | `of_execution_twap_config_t` | `strategy_id` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:568`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L568) |
| `field` | `of_execution_twap_config_t` | `venue` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:570`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L570) |
| `field` | `of_execution_twap_config_t` | `instrument` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:572`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L572) |
| `field` | `of_execution_twap_config_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:574`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L574) |
| `field` | `of_execution_twap_config_t` | `order_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:576`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L576) |
| `field` | `of_execution_twap_config_t` | `time_in_force` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:578`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L578) |
| `field` | `of_execution_twap_config_t` | `total_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:580`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L580) |
| `field` | `of_execution_twap_config_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:582`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L582) |
| `field` | `of_execution_twap_config_t` | `stop_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:584`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L584) |
| `field` | `of_execution_twap_config_t` | `start_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:586`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L586) |
| `field` | `of_execution_twap_config_t` | `end_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:588`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L588) |
| `field` | `of_execution_twap_config_t` | `min_clip` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:590`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L590) |
| `field` | `of_execution_twap_config_t` | `max_clip` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:592`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L592) |
| `field` | `of_execution_twap_config_t` | `participation_cap_bps` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:594`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L594) |
| `field` | `of_execution_twap_config_t` | `slice_interval_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:596`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L596) |
| `field` | `of_execution_algo_child_plan_t` | `child_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:604`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L604) |
| `field` | `of_execution_algo_child_plan_t` | `parent_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:606`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L606) |
| `field` | `of_execution_algo_child_plan_t` | `client_order_id` | `: [c_char; 41]` | [`crates/of_ffi_c/src/support/types.rs:608`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L608) |
| `field` | `of_execution_algo_child_plan_t` | `account_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:610`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L610) |
| `field` | `of_execution_algo_child_plan_t` | `route_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:612`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L612) |
| `field` | `of_execution_algo_child_plan_t` | `strategy_id` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:614`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L614) |
| `field` | `of_execution_algo_child_plan_t` | `venue` | `: [c_char; 17]` | [`crates/of_ffi_c/src/support/types.rs:616`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L616) |
| `field` | `of_execution_algo_child_plan_t` | `instrument` | `: [c_char; 33]` | [`crates/of_ffi_c/src/support/types.rs:618`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L618) |
| `field` | `of_execution_algo_child_plan_t` | `side` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:620`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L620) |
| `field` | `of_execution_algo_child_plan_t` | `order_type` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:622`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L622) |
| `field` | `of_execution_algo_child_plan_t` | `time_in_force` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:624`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L624) |
| `field` | `of_execution_algo_child_plan_t` | `quantity` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:626`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L626) |
| `field` | `of_execution_algo_child_plan_t` | `limit_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:628`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L628) |
| `field` | `of_execution_algo_child_plan_t` | `stop_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:630`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L630) |
| `field` | `of_execution_algo_child_plan_t` | `due_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:632`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L632) |
| `field` | `of_execution_algo_child_plan_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:634`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L634) |
| `field` | `of_execution_algo_child_plan_t` | `has_plan` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:636`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L636) |
| `field` | `of_execution_algo_progress_t` | `target_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:644`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L644) |
| `field` | `of_execution_algo_progress_t` | `released_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:646`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L646) |
| `field` | `of_execution_algo_progress_t` | `completed_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:648`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L648) |
| `field` | `of_execution_algo_progress_t` | `open_qty` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:650`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L650) |
| `field` | `of_execution_algo_progress_t` | `rejected_children` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:652`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L652) |
| `field` | `of_execution_algo_progress_t` | `terminal_children` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:654`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L654) |
| `field` | `of_execution_algo_progress_t` | `has_pending_plan` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:656`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L656) |
| `field` | `of_signal_config_parameter_t` | `name` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:664`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L664) |
| `field` | `of_signal_config_parameter_t` | `kind` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:666`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L666) |
| `field` | `of_signal_config_parameter_t` | `integer_value` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:668`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L668) |
| `field` | `of_signal_config_parameter_t` | `float_value` | `: f64` | [`crates/of_ffi_c/src/support/types.rs:670`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L670) |
| `field` | `of_signal_config_parameter_t` | `boolean_value` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:672`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L672) |
| `field` | `of_signal_config_parameter_t` | `text_value` | `: *const c_char` | [`crates/of_ffi_c/src/support/types.rs:674`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L674) |
| `field` | `of_signal_validation_config_t` | `markout_horizon_events` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:682`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L682) |
| `field` | `of_signal_validation_config_t` | `flat_price_threshold` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:684`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L684) |
| `field` | `of_signal_validation_config_t` | `min_confidence_bps` | `: u16` | [`crates/of_ffi_c/src/support/types.rs:686`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L686) |
| `field` | `of_signal_validation_config_t` | `store_samples` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:688`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L688) |
| `field` | `of_signal_validation_config_t` | `check_monotonic_timestamps` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:690`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L690) |
| `field` | `of_signal_validation_event_t` | `delta` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:698`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L698) |
| `field` | `of_signal_validation_event_t` | `cumulative_delta` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:700`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L700) |
| `field` | `of_signal_validation_event_t` | `buy_volume` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:702`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L702) |
| `field` | `of_signal_validation_event_t` | `sell_volume` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:704`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L704) |
| `field` | `of_signal_validation_event_t` | `last_price` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:706`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L706) |
| `field` | `of_signal_validation_event_t` | `point_of_control` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:708`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L708) |
| `field` | `of_signal_validation_event_t` | `value_area_low` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:710`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L710) |
| `field` | `of_signal_validation_event_t` | `value_area_high` | `: i64` | [`crates/of_ffi_c/src/support/types.rs:712`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L712) |
| `field` | `of_signal_validation_event_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:714`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L714) |
| `field` | `of_signal_validation_event_t` | `has_ts_exchange_ns` | `: u8` | [`crates/of_ffi_c/src/support/types.rs:716`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L716) |
| `field` | `of_event_t` | `ts_exchange_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:752`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L752) |
| `field` | `of_event_t` | `ts_recv_ns` | `: u64` | [`crates/of_ffi_c/src/support/types.rs:754`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L754) |
| `field` | `of_event_t` | `kind` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:756`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L756) |
| `field` | `of_event_t` | `payload` | `: *const c_void` | [`crates/of_ffi_c/src/support/types.rs:758`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L758) |
| `field` | `of_event_t` | `payload_len` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:760`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L760) |
| `field` | `of_event_t` | `schema_id` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:762`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L762) |
| `field` | `of_event_t` | `quality_flags` | `: u32` | [`crates/of_ffi_c/src/support/types.rs:764`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L764) |
| `type` | `-` | `of_event_cb` | `= extern "C" fn(*const of_event_t, *mut c_void)` | [`crates/of_ffi_c/src/support/types.rs:768`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L768) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
