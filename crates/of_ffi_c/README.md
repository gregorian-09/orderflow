# of_ffi_c

`of_ffi_c` exposes a stable C ABI for embedding the Orderflow runtime in non-Rust environments.
It is the native interface used by Python (`ctypes`), Java (JNA), and any C-compatible host runtime.

## ABI Surface

- Engine lifecycle: [`of_engine_create`](include/orderflow.h#L666), [`of_engine_start`](include/orderflow.h#L668), [`of_engine_stop`](include/orderflow.h#L670), [`of_engine_destroy`](include/orderflow.h#L678)
- Subscription: [`of_subscribe`](include/orderflow.h#L681), [`of_unsubscribe`](include/orderflow.h#L690), [`of_unsubscribe_symbol`](include/orderflow.h#L692), [`of_reset_symbol_session`](include/orderflow.h#L694)
- External ingest and supervision: [`of_ingest_trade`](include/orderflow.h#L696), [`of_ingest_book`](include/orderflow.h#L698), [`of_configure_external_feed`](include/orderflow.h#L700), [`of_external_set_reconnecting`](include/orderflow.h#L702), [`of_external_health_tick`](include/orderflow.h#L704)
- Production market-data persistence: [`of_configure_market_data_wal`](include/orderflow.h#L672),
  [`of_flush_market_data_wal`](include/orderflow.h#L674), [`of_shutdown_market_data_wal`](include/orderflow.h#L676),
  [`of_get_market_data_persistence_health_json`](include/orderflow.h#L884)
- Polling and snapshots: [`of_engine_poll_once`](include/orderflow.h#L706), [`of_get_book_snapshot`](include/orderflow.h#L738), [`of_get_analytics_snapshot`](include/orderflow.h#L857), [`of_get_derived_analytics_snapshot`](include/orderflow.h#L859), [`of_get_session_candle_snapshot`](include/orderflow.h#L861), [`of_get_interval_candle_snapshot`](include/orderflow.h#L863), [`of_get_signal_snapshot`](include/orderflow.h#L879)
- Metrics, adapter discovery, and memory management:
  [`of_get_metrics_json`](include/orderflow.h#L882), [`of_get_adapter_inventory_json`](include/orderflow.h#L886),
  [`of_get_active_adapter_status_json`](include/orderflow.h#L906), [`of_get_signal_descriptors_json`](include/orderflow.h#L908),
  [`of_get_signal_explanation_json`](include/orderflow.h#L910), [`of_get_signal_metrics_json`](include/orderflow.h#L912),
  [`of_string_free`](include/orderflow.h#L918)

The machine-readable ABI inventory lives in [`bindings/api_manifest.toml`](../../bindings/api_manifest.toml).
Maintainers should update it whenever they add a C ABI symbol. The manifest is
validated against [`include/orderflow.h`](include/orderflow.h) by `tools/check_api_manifest.py`, and
`tools/check_ffi_exports.sh` reads the same manifest when checking the compiled
shared library. `tools/generate_binding_signatures.py` then emits exact Python
`ctypes` and Java JNA declarations in manifest order from the validated header.
CI runs it with `--check`, so the header, inventory, exports, and generated
declarations cannot drift silently.

## What's New in 0.6.0 Candidate

The `0.6.0` release candidate advances the base C ABI version to `1.1` for
additive wire-profile inventory and exact-profile lookup. The execution ABI
remains at `1.0`. Existing function signatures and `repr(C)` layouts remain
unchanged; see the [release notes](../../RELEASE_NOTES.md) for the coordinated
candidate scope.

Wire-profile queries are available without an engine or network connection.
They report exact protocol/transport profiles, conservative capabilities,
evidence, limitations, and whether each profile is compiled into the build.
The optional `nasdaq_itch` feature enables the Nasdaq profile implementation;
disabled profiles remain discoverable with `compiled: false`.

Execution APIs remain additive and separate from the market-data engine API.
The core C library is versioned `0.6.0` in the candidate, while execution
support crates retain their own package versions and compatibility signals.

## Public ABI Reference

The header is the canonical C calling and layout contract. Each type, field, enum value, and exported function links to its declaration in [`orderflow.h`](include/orderflow.h); function rows also link to the Rust export or export-macro invocation that implements it.

### C types and members

| C type | Meaning | Fields, values, or ownership |
| --- | --- | --- |
| `opaque` [`of_engine_t`](include/orderflow.h#L11) | Opaque runtime engine handle. | Opaque handle; use the matching create/destroy functions. |
| `opaque` [`of_execution_engine_t`](include/orderflow.h#L13) | Opaque execution engine handle. | Opaque handle; use the matching create/destroy functions. |
| `opaque` [`of_execution_concurrent_engine_t`](include/orderflow.h#L15) | Opaque concurrent execution engine handle. | Opaque handle; use the matching create/destroy functions. |
| `opaque` [`of_execution_twap_algo_t`](include/orderflow.h#L17) | Opaque deterministic TWAP algorithm handle. | Opaque handle; use the matching create/destroy functions. |
| `struct` [`of_analytics_config_t`](include/orderflow.h#L19) | Analytics configuration struct — mirrors ofcore::AnalyticsConfig. | [`agent_small_trade_threshold`](include/orderflow.h#L20) — Field `agent_small_trade_threshold`.; [`institutional_trade_threshold`](include/orderflow.h#L21) — Field `institutional_trade_threshold`.; [`cancel_arrival_window_ns`](include/orderflow.h#L22) — Field `cancel_arrival_window_ns`.; [`vpin_volume_bucket`](include/orderflow.h#L23) — Field `vpin_volume_bucket`.; [`vpin_max_buckets`](include/orderflow.h#L24) — Field `vpin_max_buckets`.; [`kyle_lambda_max_len`](include/orderflow.h#L25) — Field `kyle_lambda_max_len`.; [`cvd_max_len`](include/orderflow.h#L26) — Field `cvd_max_len`.; [`vol_estimator_max_len`](include/orderflow.h#L27) — Field `vol_estimator_max_len`.; [`noise_max_len`](include/orderflow.h#L28) — Field `noise_max_len`.; [`hasbrouck_max_len`](include/orderflow.h#L29) — Field `hasbrouck_max_len`.; [`almgren_chriss_max_len`](include/orderflow.h#L30) — Field `almgren_chriss_max_len`.; [`acd_max_len`](include/orderflow.h#L31) — Field `acd_max_len`.; [`vol_signature_max_len`](include/orderflow.h#L32) — Field `vol_signature_max_len`.; [`agent_max_len`](include/orderflow.h#L33) — Field `agent_max_len`.; [`agent_min_samples`](include/orderflow.h#L34) — Field `agent_min_samples`.; [`institutional_max_len`](include/orderflow.h#L35) — Field `institutional_max_len`.; [`resiliency_max_len`](include/orderflow.h#L36) — Field `resiliency_max_len`.; [`spread_decomp_max_len`](include/orderflow.h#L37) — Field `spread_decomp_max_len`.; [`regime_max_len`](include/orderflow.h#L38) — Field `regime_max_len`.; [`event_tracker_max_len`](include/orderflow.h#L39) — Field `event_tracker_max_len`.; [`spread_tracker_max_len`](include/orderflow.h#L40) — Field `spread_tracker_max_len`.; [`default_max_len`](include/orderflow.h#L41) — Field `default_max_len`. |
| `opaque` [`of_subscription_t`](include/orderflow.h#L44) | Opaque subscription handle returned by ofsubscribe. | Opaque handle; use the matching create/destroy functions. |
| `struct` [`of_engine_config_t`](include/orderflow.h#L47) | Engine creation configuration. | [`instance_id`](include/orderflow.h#L49) — Optional instance identifier override.; [`config_path`](include/orderflow.h#L51) — Optional runtime config file path (.toml/.json).; [`log_level`](include/orderflow.h#L53) — Reserved log level field for host integration.; [`enable_persistence`](include/orderflow.h#L55) — Enables persistence when non-zero.; [`audit_max_bytes`](include/orderflow.h#L57) — Max audit log file bytes before rotation.; [`audit_max_files`](include/orderflow.h#L59) — Number of rotated audit files retained.; [`audit_redact_tokens_csv`](include/orderflow.h#L61) — Comma-separated tokens redacted from audit logs.; [`data_retention_max_bytes`](include/orderflow.h#L63) — Max retained persisted bytes (0 disables).; [`data_retention_max_age_secs`](include/orderflow.h#L65) — Max retained persisted age in seconds (0 disables). |
| `struct` [`of_market_data_wal_config_t`](include/orderflow.h#L69) | Engine-owned bounded segmented market-data WAL configuration. | [`root_path`](include/orderflow.h#L71) — Required WAL directory path.; [`max_segment_bytes`](include/orderflow.h#L73) — Soft segment size in bytes, or zero for the library default.; [`max_payload_bytes`](include/orderflow.h#L75) — Maximum encoded payload bytes, or zero for the library default.; [`sync_policy`](include/orderflow.h#L77) — Sync policy: 0=segment seal, 1=never, 2=every record, 3=every N.; [`sync_every_records`](include/orderflow.h#L79) — Record cadence used when syncpolicy is 3.; [`sync_manifest`](include/orderflow.h#L81) — Non-zero synchronizes manifest snapshots before atomic rename.; [`queue_capacity`](include/orderflow.h#L83) — Bounded queue record capacity, or zero for the library default.; [`max_queued_payload_bytes`](include/orderflow.h#L85) — Bounded aggregate queued payload bytes, or zero for the library default.; [`failure_action`](include/orderflow.h#L87) — Failure action: 0=degrade, 1=stop data, 2=stop trading, 3=fail, 4=memory.; [`writer_thread_name`](include/orderflow.h#L89) — Optional native writer thread name. |
| `struct` [`of_symbol_t`](include/orderflow.h#L93) | Symbol descriptor used for subscriptions and snapshots. | [`venue`](include/orderflow.h#L95) — Venue/exchange identifier (e.g.; [`symbol`](include/orderflow.h#L97) — Venue-native symbol string.; [`depth_levels`](include/orderflow.h#L99) — Requested depth levels for book subscriptions. |
| `enum` [`of_stream_kind_t`](include/orderflow.h#L103) | Stream kind identifiers used by subscribe/callback APIs. | [`OF_STREAM_BOOK`](include/orderflow.h#L105) — Order-book updates stream.; [`OF_STREAM_TRADES`](include/orderflow.h#L107) — Trade prints stream.; [`OF_STREAM_ANALYTICS`](include/orderflow.h#L109) — Analytics snapshot stream.; [`OF_STREAM_SIGNALS`](include/orderflow.h#L111) — Signal snapshot stream.; [`OF_STREAM_HEALTH`](include/orderflow.h#L113) — Health transition stream.; [`OF_STREAM_BOOK_SNAPSHOT`](include/orderflow.h#L115) — Materialized order-book snapshot stream emitted after book changes.; [`OF_STREAM_DERIVED_ANALYTICS`](include/orderflow.h#L117) — Derived analytics snapshot stream emitted after trade-driven analytics changes. |
| `enum` [`of_side_t`](include/orderflow.h#L121) | Side constants used by trade/book payloads. | [`OF_SIDE_BID`](include/orderflow.h#L123) — Bid/buy side.; [`OF_SIDE_ASK`](include/orderflow.h#L125) — Ask/sell side. |
| `enum` [`of_book_action_t`](include/orderflow.h#L129) | Book action constants used by book payloads. | [`OF_BOOK_ACTION_UPSERT`](include/orderflow.h#L131) — Insert or update a book level.; [`OF_BOOK_ACTION_DELETE`](include/orderflow.h#L133) — Delete a book level. |
| `enum` [`of_data_quality_flags_t`](include/orderflow.h#L137) | Data-quality bit flags used by ingest, poll, and callbacks. | [`OF_DQ_NONE`](include/orderflow.h#L139) — No quality issues.; [`OF_DQ_STALE_FEED`](include/orderflow.h#L141) — Feed is stale beyond configured threshold.; [`OF_DQ_SEQUENCE_GAP`](include/orderflow.h#L143) — Sequence gap detected.; [`OF_DQ_CLOCK_SKEW`](include/orderflow.h#L145) — Clock skew detected.; [`OF_DQ_DEPTH_TRUNCATED`](include/orderflow.h#L147) — Depth updates were truncated.; [`OF_DQ_OUT_OF_ORDER`](include/orderflow.h#L149) — Out-of-order sequence observed.; [`OF_DQ_ADAPTER_DEGRADED`](include/orderflow.h#L151) — Adapter or external feed is degraded. |
| `struct` [`of_trade_t`](include/orderflow.h#L155) | External trade payload for ofingesttrade. | [`symbol`](include/orderflow.h#L157) — Trade symbol.; [`price`](include/orderflow.h#L159) — Trade price.; [`size`](include/orderflow.h#L161) — Trade size/quantity.; [`aggressor_side`](include/orderflow.h#L163) — Aggressor side (ofsidet).; [`sequence`](include/orderflow.h#L165) — Venue sequence number (0 when unavailable).; [`ts_exchange_ns`](include/orderflow.h#L167) — Exchange timestamp in nanoseconds.; [`ts_recv_ns`](include/orderflow.h#L169) — Local receive timestamp in nanoseconds. |
| `struct` [`of_book_t`](include/orderflow.h#L173) | External book payload for ofingestbook. | [`symbol`](include/orderflow.h#L175) — Book symbol.; [`side`](include/orderflow.h#L177) — Side (ofsidet).; [`level`](include/orderflow.h#L179) — Price level index from top of book.; [`price`](include/orderflow.h#L181) — Level price.; [`size`](include/orderflow.h#L183) — Level size/quantity.; [`action`](include/orderflow.h#L185) — Mutation action (ofbookactiont).; [`sequence`](include/orderflow.h#L187) — Venue sequence number (0 when unavailable).; [`ts_exchange_ns`](include/orderflow.h#L189) — Exchange timestamp in nanoseconds.; [`ts_recv_ns`](include/orderflow.h#L191) — Local receive timestamp in nanoseconds. |
| `struct` [`of_external_feed_policy_t`](include/orderflow.h#L195) | External-feed supervision policy. | [`stale_after_ms`](include/orderflow.h#L197) — Maximum allowed ingest silence before stale flag, in milliseconds.; [`enforce_sequence`](include/orderflow.h#L199) — Non-zero enables sequence-gap/out-of-order checks. |
| `struct` [`of_event_t`](include/orderflow.h#L203) | Generic callback event envelope. | [`ts_exchange_ns`](include/orderflow.h#L205) — Exchange timestamp in nanoseconds (0 for synthetic snapshots).; [`ts_recv_ns`](include/orderflow.h#L207) — Local receive timestamp in nanoseconds (0 for synthetic snapshots).; [`kind`](include/orderflow.h#L209) — Stream/event kind (BOOK, TRADES, ANALYTICS, SIGNALS, HEALTH, BOOKSNAPSHOT, DERIVEDANALYTICS).; [`payload`](include/orderflow.h#L211) — Pointer to UTF-8 JSON payload bytes.; [`payload_len`](include/orderflow.h#L213) — Payload length in bytes.; [`schema_id`](include/orderflow.h#L215) — Payload schema id (currently 1).; [`quality_flags`](include/orderflow.h#L217) — Data-quality flags associated with this callback. |
| `enum` [`of_error_t`](include/orderflow.h#L224) | Error/status codes returned by C ABI calls. | [`OF_OK`](include/orderflow.h#L226) — Operation completed successfully.; [`OF_ERR_INVALID_ARG`](include/orderflow.h#L228) — Invalid argument was supplied.; [`OF_ERR_STATE`](include/orderflow.h#L230) — Invalid engine/subscription state for operation.; [`OF_ERR_IO`](include/orderflow.h#L232) — I/O failure occurred.; [`OF_ERR_AUTH`](include/orderflow.h#L234) — Authentication/authorization failed.; [`OF_ERR_BACKPRESSURE`](include/orderflow.h#L236) — Backpressure condition detected.; [`OF_ERR_DATA_QUALITY`](include/orderflow.h#L238) — Data-quality policy rejected operation.; [`OF_ERR_RISK`](include/orderflow.h#L240) — Pre-trade risk rejected an execution command.; [`OF_ERR_INTERNAL`](include/orderflow.h#L242) — Internal/unknown failure. |
| `struct` [`of_execution_route_config_t`](include/orderflow.h#L246) | Execution route and risk configuration. | [`route_id`](include/orderflow.h#L248) — Route identifier.; [`account_id`](include/orderflow.h#L250) — Account identifier.; [`venue`](include/orderflow.h#L252) — Venue identifier.; [`instrument`](include/orderflow.h#L254) — Instrument identifier.; [`enabled`](include/orderflow.h#L256) — Enables the route when non-zero.; [`kill_switch`](include/orderflow.h#L258) — Enables the kill switch when non-zero.; [`max_order_qty`](include/orderflow.h#L260) — Maximum order quantity; zero disables.; [`max_order_notional`](include/orderflow.h#L262) — Maximum order notional; zero disables.; [`max_open_orders`](include/orderflow.h#L264) — Maximum open orders; zero disables.; [`max_open_notional`](include/orderflow.h#L266) — Maximum open notional; zero disables.; [`price_band_ticks`](include/orderflow.h#L268) — Maximum price distance from reference, in ticks; zero disables. |
| `struct` [`of_execution_order_request_t`](include/orderflow.h#L272) | Execution order request. | [`client_order_id`](include/orderflow.h#L273) — Field `client_order_id`.; [`account_id`](include/orderflow.h#L274) — Field `account_id`.; [`route_id`](include/orderflow.h#L275) — Field `route_id`.; [`strategy_id`](include/orderflow.h#L276) — Field `strategy_id`.; [`venue`](include/orderflow.h#L277) — Field `venue`.; [`instrument`](include/orderflow.h#L278) — Field `instrument`.; [`side`](include/orderflow.h#L279) — Field `side`.; [`order_type`](include/orderflow.h#L280) — Field `order_type`.; [`time_in_force`](include/orderflow.h#L281) — Field `time_in_force`.; [`quantity`](include/orderflow.h#L282) — Field `quantity`.; [`limit_price`](include/orderflow.h#L283) — Field `limit_price`.; [`stop_price`](include/orderflow.h#L284) — Field `stop_price`.; [`ts_exchange_ns`](include/orderflow.h#L285) — Field `ts_exchange_ns`.; [`ts_recv_ns`](include/orderflow.h#L286) — Field `ts_recv_ns`. |
| `struct` [`of_execution_cancel_request_t`](include/orderflow.h#L290) | Execution cancel request. | [`client_order_id`](include/orderflow.h#L291) — Field `client_order_id`.; [`orig_client_order_id`](include/orderflow.h#L292) — Field `orig_client_order_id`.; [`venue_order_id`](include/orderflow.h#L293) — Field `venue_order_id`.; [`account_id`](include/orderflow.h#L294) — Field `account_id`.; [`route_id`](include/orderflow.h#L295) — Field `route_id`.; [`venue`](include/orderflow.h#L296) — Field `venue`.; [`instrument`](include/orderflow.h#L297) — Field `instrument`.; [`ts_recv_ns`](include/orderflow.h#L298) — Field `ts_recv_ns`. |
| `struct` [`of_execution_amend_request_t`](include/orderflow.h#L302) | Execution amend request. | [`client_order_id`](include/orderflow.h#L303) — Field `client_order_id`.; [`orig_client_order_id`](include/orderflow.h#L304) — Field `orig_client_order_id`.; [`venue_order_id`](include/orderflow.h#L305) — Field `venue_order_id`.; [`account_id`](include/orderflow.h#L306) — Field `account_id`.; [`route_id`](include/orderflow.h#L307) — Field `route_id`.; [`venue`](include/orderflow.h#L308) — Field `venue`.; [`instrument`](include/orderflow.h#L309) — Field `instrument`.; [`quantity`](include/orderflow.h#L310) — Field `quantity`.; [`limit_price`](include/orderflow.h#L311) — Field `limit_price`.; [`ts_recv_ns`](include/orderflow.h#L312) — Field `ts_recv_ns`. |
| `struct` [`of_execution_event_t`](include/orderflow.h#L316) | Execution event returned through caller-owned event arrays. | [`exec_type`](include/orderflow.h#L317) — Field `exec_type`.; [`order_status`](include/orderflow.h#L318) — Field `order_status`.; [`client_order_id`](include/orderflow.h#L319) — Field `client_order_id`.; [`orig_client_order_id`](include/orderflow.h#L320) — Field `orig_client_order_id`.; [`venue_order_id`](include/orderflow.h#L321) — Field `venue_order_id`.; [`execution_id`](include/orderflow.h#L322) — Field `execution_id`.; [`account_id`](include/orderflow.h#L323) — Field `account_id`.; [`route_id`](include/orderflow.h#L324) — Field `route_id`.; [`venue`](include/orderflow.h#L325) — Field `venue`.; [`instrument`](include/orderflow.h#L326) — Field `instrument`.; [`last_qty`](include/orderflow.h#L327) — Field `last_qty`.; [`last_price`](include/orderflow.h#L328) — Field `last_price`.; [`cumulative_qty`](include/orderflow.h#L329) — Field `cumulative_qty`.; [`leaves_qty`](include/orderflow.h#L330) — Field `leaves_qty`.; [`average_price`](include/orderflow.h#L331) — Field `average_price`.; [`ts_exchange_ns`](include/orderflow.h#L332) — Field `ts_exchange_ns`.; [`ts_recv_ns`](include/orderflow.h#L333) — Field `ts_recv_ns`.; [`reason`](include/orderflow.h#L334) — Field `reason`.; [`text`](include/orderflow.h#L335) — Field `text`. |
| `struct` [`of_execution_order_state_t`](include/orderflow.h#L339) | Execution order state. | [`client_order_id`](include/orderflow.h#L340) — Field `client_order_id`.; [`venue_order_id`](include/orderflow.h#L341) — Field `venue_order_id`.; [`account_id`](include/orderflow.h#L342) — Field `account_id`.; [`route_id`](include/orderflow.h#L343) — Field `route_id`.; [`venue`](include/orderflow.h#L344) — Field `venue`.; [`instrument`](include/orderflow.h#L345) — Field `instrument`.; [`status`](include/orderflow.h#L346) — Field `status`.; [`order_qty`](include/orderflow.h#L347) — Field `order_qty`.; [`cumulative_qty`](include/orderflow.h#L348) — Field `cumulative_qty`.; [`leaves_qty`](include/orderflow.h#L349) — Field `leaves_qty`.; [`average_price`](include/orderflow.h#L350) — Field `average_price`.; [`updated_ns`](include/orderflow.h#L351) — Field `updated_ns`. |
| `struct` [`of_execution_health_t`](include/orderflow.h#L355) | Execution health snapshot. | [`connected`](include/orderflow.h#L356) — Field `connected`.; [`degraded`](include/orderflow.h#L357) — Field `degraded`.; [`health_seq`](include/orderflow.h#L358) — Field `health_seq`. |
| `struct` [`of_execution_metrics_t`](include/orderflow.h#L362) | Execution metrics snapshot. | [`submitted`](include/orderflow.h#L363) — Field `submitted`.; [`cancelled`](include/orderflow.h#L364) — Field `cancelled`.; [`amended`](include/orderflow.h#L365) — Field `amended`.; [`events_applied`](include/orderflow.h#L366) — Field `events_applied`.; [`risk_rejected`](include/orderflow.h#L367) — Field `risk_rejected`.; [`adapter_errors`](include/orderflow.h#L368) — Field `adapter_errors`.; [`recovered`](include/orderflow.h#L369) — Field `recovered`. |
| `struct` [`of_execution_wal_integrity_report_t`](include/orderflow.h#L373) | Execution WAL integrity snapshot for operator diagnostics. | [`records`](include/orderflow.h#L375) — Number of valid WAL frames decoded before the first fatal frame error.; [`bytes`](include/orderflow.h#L377) — Number of encoded bytes consumed by valid records.; [`first_sequence`](include/orderflow.h#L379) — First decoded WAL sequence; meaningful when hasfirstsequence is non-zero.; [`last_sequence`](include/orderflow.h#L381) — Last decoded WAL sequence; meaningful when haslastsequence is non-zero.; [`checksum_failures`](include/orderflow.h#L383) — Number of checksum failures encountered.; [`sequence_failures`](include/orderflow.h#L385) — Number of strict sequence failures encountered.; [`has_first_sequence`](include/orderflow.h#L387) — Non-zero when firstsequence is meaningful.; [`has_last_sequence`](include/orderflow.h#L389) — Non-zero when lastsequence is meaningful.; [`truncated_tail`](include/orderflow.h#L391) — Non-zero when the file ends with a partial frame.; [`valid`](include/orderflow.h#L393) — Non-zero when all bytes decoded cleanly. |
| `struct` [`of_execution_segmented_wal_integrity_report_t`](include/orderflow.h#L397) | Segmented execution WAL integrity snapshot for operator diagnostics. | [`segments`](include/orderflow.h#L399) — Number of segment files inspected.; [`records`](include/orderflow.h#L401) — Number of valid WAL frames decoded before the first fatal frame error.; [`bytes`](include/orderflow.h#L403) — Number of encoded bytes consumed by valid records.; [`first_sequence`](include/orderflow.h#L405) — First decoded WAL sequence; meaningful when hasfirstsequence is non-zero.; [`last_sequence`](include/orderflow.h#L407) — Last decoded WAL sequence; meaningful when haslastsequence is non-zero.; [`checksum_failures`](include/orderflow.h#L409) — Number of checksum failures encountered.; [`sequence_failures`](include/orderflow.h#L411) — Number of strict sequence failures encountered.; [`has_first_sequence`](include/orderflow.h#L413) — Non-zero when firstsequence is meaningful.; [`has_last_sequence`](include/orderflow.h#L415) — Non-zero when lastsequence is meaningful.; [`valid`](include/orderflow.h#L417) — Non-zero when all inspected segments decoded cleanly. |
| `struct` [`of_execution_checkpoint_store_integrity_report_t`](include/orderflow.h#L421) | Execution checkpoint store integrity snapshot for operator diagnostics. | [`checkpoint_files`](include/orderflow.h#L423) — Number of checkpoint files discovered.; [`valid_checkpoints`](include/orderflow.h#L425) — Number of checkpoint files decoded and checksum-validated.; [`invalid_checkpoints`](include/orderflow.h#L427) — Number of checkpoint files that failed validation.; [`bytes`](include/orderflow.h#L429) — Total bytes across discovered checkpoint files.; [`latest_checkpoint_id`](include/orderflow.h#L431) — Latest valid checkpoint id; meaningful when haslatest is non-zero.; [`latest_last_applied_sequence`](include/orderflow.h#L433) — Last WAL sequence covered by latest valid checkpoint.; [`latest_created_ns`](include/orderflow.h#L435) — Creation timestamp for latest valid checkpoint.; [`has_latest`](include/orderflow.h#L437) — Non-zero when latest checkpoint fields are meaningful.; [`valid`](include/orderflow.h#L439) — Non-zero when all discovered checkpoints decoded cleanly. |
| `struct` [`of_execution_recovery_config_t`](include/orderflow.h#L443) | Read-only execution recovery report configuration. | [`wal_root`](include/orderflow.h#L445) — Existing segmented execution WAL root.; [`checkpoint_root`](include/orderflow.h#L447) — Existing checkpoint root, or NULL/empty for checkpoint-free replay.; [`require_checkpoint`](include/orderflow.h#L449) — Non-zero requires a valid checkpoint before replay. |
| `struct` [`of_execution_concurrent_config_t`](include/orderflow.h#L453) | Concurrent execution worker configuration. | [`command_capacity`](include/orderflow.h#L455) — Bounded command queue capacity; 0 uses default.; [`report_capacity`](include/orderflow.h#L457) — Bounded report queue capacity; 0 uses default.; [`event_buffer_capacity`](include/orderflow.h#L459) — Per-command event buffer capacity; 0 uses default. |
| `struct` [`of_execution_command_report_t`](include/orderflow.h#L463) | Concurrent execution command report. | [`sequence`](include/orderflow.h#L465) — Monotonic command sequence.; [`kind`](include/orderflow.h#L467) — Command kind (1=Submit, 2=Cancel, 3=Amend, 4=Poll, 5=Recover, 6=Stop).; [`result_code`](include/orderflow.h#L469) — Result code for the command.; [`event_count`](include/orderflow.h#L471) — Number of events copied or required. |
| `struct` [`of_execution_twap_config_t`](include/orderflow.h#L475) | Parent-order configuration for a deterministic TWAP algorithm. | [`parent_order_id`](include/orderflow.h#L476) — Field `parent_order_id`.; [`account_id`](include/orderflow.h#L477) — Field `account_id`.; [`route_id`](include/orderflow.h#L478) — Field `route_id`.; [`strategy_id`](include/orderflow.h#L479) — Field `strategy_id`.; [`venue`](include/orderflow.h#L480) — Field `venue`.; [`instrument`](include/orderflow.h#L481) — Field `instrument`.; [`side`](include/orderflow.h#L482) — Field `side`.; [`order_type`](include/orderflow.h#L483) — Field `order_type`.; [`time_in_force`](include/orderflow.h#L484) — Field `time_in_force`.; [`total_qty`](include/orderflow.h#L485) — Field `total_qty`.; [`limit_price`](include/orderflow.h#L486) — Field `limit_price`.; [`stop_price`](include/orderflow.h#L487) — Field `stop_price`.; [`start_ns`](include/orderflow.h#L488) — Field `start_ns`.; [`end_ns`](include/orderflow.h#L489) — Field `end_ns`.; [`min_clip`](include/orderflow.h#L490) — Field `min_clip`.; [`max_clip`](include/orderflow.h#L491) — Field `max_clip`.; [`participation_cap_bps`](include/orderflow.h#L492) — Field `participation_cap_bps`.; [`slice_interval_ns`](include/orderflow.h#L493) — Field `slice_interval_ns`. |
| `struct` [`of_execution_algo_child_plan_t`](include/orderflow.h#L497) | Owned child-order plan produced by a deterministic TWAP algorithm. | [`child_order_id`](include/orderflow.h#L498) — Field `child_order_id`.; [`parent_order_id`](include/orderflow.h#L499) — Field `parent_order_id`.; [`client_order_id`](include/orderflow.h#L500) — Field `client_order_id`.; [`account_id`](include/orderflow.h#L501) — Field `account_id`.; [`route_id`](include/orderflow.h#L502) — Field `route_id`.; [`strategy_id`](include/orderflow.h#L503) — Field `strategy_id`.; [`venue`](include/orderflow.h#L504) — Field `venue`.; [`instrument`](include/orderflow.h#L505) — Field `instrument`.; [`side`](include/orderflow.h#L506) — Field `side`.; [`order_type`](include/orderflow.h#L507) — Field `order_type`.; [`time_in_force`](include/orderflow.h#L508) — Field `time_in_force`.; [`quantity`](include/orderflow.h#L509) — Field `quantity`.; [`limit_price`](include/orderflow.h#L510) — Field `limit_price`.; [`stop_price`](include/orderflow.h#L511) — Field `stop_price`.; [`due_ns`](include/orderflow.h#L512) — Field `due_ns`.; [`ts_recv_ns`](include/orderflow.h#L513) — Field `ts_recv_ns`.; [`has_plan`](include/orderflow.h#L514) — Field `has_plan`. |
| `struct` [`of_execution_algo_progress_t`](include/orderflow.h#L518) | Current aggregate progress of a deterministic execution algorithm. | [`target_qty`](include/orderflow.h#L519) — Field `target_qty`.; [`released_qty`](include/orderflow.h#L520) — Field `released_qty`.; [`completed_qty`](include/orderflow.h#L521) — Field `completed_qty`.; [`open_qty`](include/orderflow.h#L522) — Field `open_qty`.; [`rejected_children`](include/orderflow.h#L523) — Field `rejected_children`.; [`terminal_children`](include/orderflow.h#L524) — Field `terminal_children`.; [`has_pending_plan`](include/orderflow.h#L525) — Field `has_pending_plan`. |
| `enum` [`of_signal_parameter_kind_t`](include/orderflow.h#L529) | Signal configuration parameter value kind. | [`OF_SIGNAL_PARAMETER_INTEGER`](include/orderflow.h#L531) — Signed 64-bit integer value.; [`OF_SIGNAL_PARAMETER_FLOAT`](include/orderflow.h#L533) — IEEE-754 double value.; [`OF_SIGNAL_PARAMETER_BOOLEAN`](include/orderflow.h#L535) — Boolean value encoded as zero or one.; [`OF_SIGNAL_PARAMETER_TEXT`](include/orderflow.h#L537) — Null-terminated UTF-8 text value. |
| `struct` [`of_signal_config_parameter_t`](include/orderflow.h#L541) | Tagged signal configuration parameter for registry-based construction. | [`name`](include/orderflow.h#L543) — Parameter name from the selected signal descriptor.; [`kind`](include/orderflow.h#L545) — Value kind from ofsignalparameterkindt.; [`integer_value`](include/orderflow.h#L547) — Integer payload when kind is OFSIGNALPARAMETERINTEGER.; [`float_value`](include/orderflow.h#L549) — Floating-point payload when kind is OFSIGNALPARAMETERFLOAT.; [`boolean_value`](include/orderflow.h#L551) — Boolean payload when kind is OFSIGNALPARAMETERBOOLEAN.; [`text_value`](include/orderflow.h#L553) — Text payload when kind is OFSIGNALPARAMETERTEXT. |
| `struct` [`of_signal_validation_config_t`](include/orderflow.h#L557) | Replay-validation policy for a constructed signal. | [`markout_horizon_events`](include/orderflow.h#L559) — Number of future events used for each markout label.; [`flat_price_threshold`](include/orderflow.h#L561) — Absolute price change at or below which a markout is flat.; [`min_confidence_bps`](include/orderflow.h#L563) — Minimum directional confidence in basis points.; [`store_samples`](include/orderflow.h#L565) — Non-zero retains per-event samples in the returned JSON.; [`check_monotonic_timestamps`](include/orderflow.h#L567) — Non-zero checks exchange timestamps for monotonic ordering. |
| `struct` [`of_signal_validation_event_t`](include/orderflow.h#L571) | One analytics observation consumed by signal replay validation. | [`delta`](include/orderflow.h#L573) — Session delta.; [`cumulative_delta`](include/orderflow.h#L575) — Cumulative session delta.; [`buy_volume`](include/orderflow.h#L577) — Total buy-side volume.; [`sell_volume`](include/orderflow.h#L579) — Total sell-side volume.; [`last_price`](include/orderflow.h#L581) — Last traded price.; [`point_of_control`](include/orderflow.h#L583) — Session point of control.; [`value_area_low`](include/orderflow.h#L585) — Session value-area low.; [`value_area_high`](include/orderflow.h#L587) — Session value-area high.; [`ts_exchange_ns`](include/orderflow.h#L589) — Exchange timestamp in nanoseconds.; [`has_ts_exchange_ns`](include/orderflow.h#L591) — Non-zero when tsexchangens is present. |

### Exported functions

| Function | C contract | Rust implementation |
| --- | --- | --- |
| [`of_api_version`](include/orderflow.h#L595) | Returns ABI version number. | [`src/exports/execution.rs`](src/exports/execution.rs#L15) |
| [`of_build_info`](include/orderflow.h#L597) | Returns static build info string. | [`src/exports/execution.rs`](src/exports/execution.rs#L21) |
| [`of_execution_api_version`](include/orderflow.h#L599) | Returns execution ABI version number. | [`src/exports/execution.rs`](src/exports/execution.rs#L27) |
| [`of_execution_wal_integrity_report`](include/orderflow.h#L601) | Inspects an execution WAL file and writes an integrity report. | [`src/exports/execution.rs`](src/exports/execution.rs#L33) |
| [`of_execution_segmented_wal_integrity_report`](include/orderflow.h#L603) | Inspects a segmented execution WAL root and writes an integrity report. | [`src/exports/execution.rs`](src/exports/execution.rs#L56) |
| [`of_execution_checkpoint_store_integrity_report`](include/orderflow.h#L605) | Inspects an execution checkpoint store root and writes an integrity report. | [`src/exports/execution.rs`](src/exports/execution.rs#L78) |
| [`of_execution_recovery_report_json`](include/orderflow.h#L607) | Recovers existing roots read-only and returns allocated summary JSON. | [`src/exports/execution.rs`](src/exports/execution.rs#L106) |
| [`of_execution_engine_create`](include/orderflow.h#L610) | Creates a simulated execution engine instance. | [`src/exports/execution.rs`](src/exports/execution.rs#L138) |
| [`of_execution_engine_create_multi`](include/orderflow.h#L612) | Creates a simulated execution engine instance with multiple route/account/symbol configs. | [`src/exports/execution.rs`](src/exports/execution.rs#L155) |
| [`of_execution_engine_start`](include/orderflow.h#L614) | Starts an execution engine. | [`src/exports/execution.rs`](src/exports/execution.rs#L331) |
| [`of_execution_engine_stop`](include/orderflow.h#L616) | Stops an execution engine. | [`src/exports/execution.rs`](src/exports/execution.rs#L341) |
| [`of_execution_engine_destroy`](include/orderflow.h#L618) | Destroys an execution engine. | [`src/exports/execution.rs`](src/exports/execution.rs#L350) |
| [`of_execution_submit_order`](include/orderflow.h#L620) | Submits an execution order and writes events into caller-owned array. | [`src/exports/execution.rs`](src/exports/execution.rs#L536) |
| [`of_execution_cancel_order`](include/orderflow.h#L622) | Cancels an execution order and writes events into caller-owned array. | [`src/exports/execution.rs`](src/exports/execution.rs#L565) |
| [`of_execution_amend_order`](include/orderflow.h#L624) | Amends an execution order and writes events into caller-owned array. | [`src/exports/execution.rs`](src/exports/execution.rs#L594) |
| [`of_execution_poll`](include/orderflow.h#L626) | Polls execution events into caller-owned array. | [`src/exports/execution.rs`](src/exports/execution.rs#L623) |
| [`of_execution_get_order_state`](include/orderflow.h#L628) | Gets current order state by client order id. | [`src/exports/execution.rs`](src/exports/execution.rs#L647) |
| [`of_execution_health`](include/orderflow.h#L630) | Gets execution health. | [`src/exports/execution.rs`](src/exports/execution.rs#L671) |
| [`of_execution_metrics`](include/orderflow.h#L632) | Gets execution metrics. | [`src/exports/execution.rs`](src/exports/execution.rs#L691) |
| [`of_execution_concurrent_engine_create_multi`](include/orderflow.h#L634) | Creates and starts a concurrent simulated execution engine instance. | [`src/exports/execution.rs`](src/exports/execution.rs#L185) |
| [`of_execution_concurrent_engine_destroy`](include/orderflow.h#L636) | Destroys a concurrent execution engine. | [`src/exports/execution.rs`](src/exports/execution.rs#L213) |
| [`of_execution_concurrent_stop`](include/orderflow.h#L638) | Requests concurrent execution worker stop. | [`src/exports/execution.rs`](src/exports/execution.rs#L226) |
| [`of_execution_concurrent_submit_order`](include/orderflow.h#L640) | Sends a non-blocking submit command. | [`src/exports/execution.rs`](src/exports/execution.rs#L245) |
| [`of_execution_concurrent_cancel_order`](include/orderflow.h#L642) | Sends a non-blocking cancel command. | [`src/exports/execution.rs`](src/exports/execution.rs#L263) |
| [`of_execution_concurrent_amend_order`](include/orderflow.h#L644) | Sends a non-blocking amend command. | [`src/exports/execution.rs`](src/exports/execution.rs#L281) |
| [`of_execution_concurrent_poll`](include/orderflow.h#L646) | Sends a non-blocking poll command. | [`src/exports/execution.rs`](src/exports/execution.rs#L299) |
| [`of_execution_concurrent_try_recv_report`](include/orderflow.h#L648) | Attempts to receive one concurrent command report without blocking. | [`src/exports/execution.rs`](src/exports/execution.rs#L312) |
| [`of_execution_twap_algo_create`](include/orderflow.h#L651) | Creates a deterministic TWAP parent algorithm. | [`src/exports/execution.rs`](src/exports/execution.rs#L361) |
| [`of_execution_twap_algo_plan`](include/orderflow.h#L653) | Plans the next due TWAP child without advancing parent progress. | [`src/exports/execution.rs`](src/exports/execution.rs#L389) |
| [`of_execution_twap_algo_commit_pending`](include/orderflow.h#L655) | Commits the currently pending child plan after accepted OMS submission. | [`src/exports/execution.rs`](src/exports/execution.rs#L439) |
| [`of_execution_twap_algo_discard_pending`](include/orderflow.h#L657) | Discards the currently pending child plan after failed/abandoned submission. | [`src/exports/execution.rs`](src/exports/execution.rs#L456) |
| [`of_execution_twap_algo_record_execution`](include/orderflow.h#L659) | Records child execution progress using canonical order-status values. | [`src/exports/execution.rs`](src/exports/execution.rs#L469) |
| [`of_execution_twap_algo_progress`](include/orderflow.h#L661) | Returns the current parent execution progress. | [`src/exports/execution.rs`](src/exports/execution.rs#L510) |
| [`of_execution_twap_algo_destroy`](include/orderflow.h#L663) | Destroys a deterministic TWAP algorithm handle. | [`src/exports/execution.rs`](src/exports/execution.rs#L526) |
| [`of_engine_create`](include/orderflow.h#L666) | Creates a runtime engine instance. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L15) |
| [`of_engine_start`](include/orderflow.h#L668) | Starts engine adapter/session. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L90) |
| [`of_engine_stop`](include/orderflow.h#L670) | Stops engine adapter/session. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L104) |
| [`of_configure_market_data_wal`](include/orderflow.h#L672) | Configures an engine-owned bounded segmented market-data WAL. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L118) |
| [`of_flush_market_data_wal`](include/orderflow.h#L674) | Flushes an engine-owned market-data WAL through a durability barrier. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L187) |
| [`of_shutdown_market_data_wal`](include/orderflow.h#L676) | Drains, synchronizes, and shuts down engine-owned market-data persistence. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L201) |
| [`of_engine_destroy`](include/orderflow.h#L678) | Destroys engine and releases owned resources. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L214) |
| [`of_subscribe`](include/orderflow.h#L681) | Subscribes to a stream kind for a symbol and optional callback delivery. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L224) |
| [`of_unsubscribe`](include/orderflow.h#L690) | Deactivates a subscription token returned by ofsubscribe. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L274) |
| [`of_unsubscribe_symbol`](include/orderflow.h#L692) | Unsubscribes all streams for a symbol at engine level. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L290) |
| [`of_reset_symbol_session`](include/orderflow.h#L694) | Resets per-symbol analytics/session context. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L316) |
| [`of_ingest_trade`](include/orderflow.h#L696) | Injects an external trade event into runtime processing. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L338) |
| [`of_ingest_book`](include/orderflow.h#L698) | Injects an external book event into runtime processing. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L380) |
| [`of_configure_external_feed`](include/orderflow.h#L700) | Configures external-feed supervision policy. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L428) |
| [`of_external_set_reconnecting`](include/orderflow.h#L702) | Marks external feed reconnecting/degraded state. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L451) |
| [`of_external_health_tick`](include/orderflow.h#L704) | Triggers health reevaluation for stale external-feed detection. | [`src/exports/runtime.rs`](src/exports/runtime.rs#L467) |
| [`of_engine_poll_once`](include/orderflow.h#L706) | Polls adapter once and dispatches callbacks/snapshots. | [`src/exports/lifecycle.rs`](src/exports/lifecycle.rs#L26) |
| [`of_engine_set_tickbar_interval`](include/orderflow.h#L718) | Sets tickbar aggregation interval for new per-symbol accumulators. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L565) |
| [`of_get_book_snapshot`](include/orderflow.h#L738) | Returns current book snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L45) |
| [`of_get_book_analytics_snapshot`](include/orderflow.h#L755) | Returns current book analytics snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L60) |
| [`of_compute_weighted_average_price`](include/orderflow.h#L767) | Computes weighted average price for an order of qty by walking the book. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L74) |
| [`of_compute_depth_slope`](include/orderflow.h#L778) | Computes depth slope (average volume decay per level) over first levels levels. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L106) |
| [`of_get_mid_price`](include/orderflow.h#L783) | Returns mid price as JSON: {"mid": N}, or {} if no book data. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L134) |
| [`of_get_effective_spread_bps`](include/orderflow.h#L788) | Returns last effective spread in bps: {"bps": N}. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L160) |
| [`of_get_half_spread_cost_bps`](include/orderflow.h#L793) | Returns average half-spread cost in bps over window trades: {"bps": N}. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L184) |
| [`of_get_realised_spread_bps`](include/orderflow.h#L798) | Returns realised spread in bps for trade holdticks ago: {"bps": N}. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L209) |
| [`of_get_book_event_analytics`](include/orderflow.h#L805) | Returns book-event analytics snapshot JSON over windowns window. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L236) |
| [`of_get_resiliency_snapshot`](include/orderflow.h#L810) | Returns resiliency snapshot JSON (recovery time, depth elasticity). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L261) |
| [`of_get_vpin_snapshot`](include/orderflow.h#L813) | Returns VPIN snapshot JSON (vpin, z-score, mean, std, toxicity). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L269) |
| [`of_get_kyle_lambda_snapshot`](include/orderflow.h#L815) | Returns Kyle's Lambda snapshot JSON (lambda, R², avg lambda). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L277) |
| [`of_get_amihud_snapshot`](include/orderflow.h#L817) | Returns Amihud illiquidity snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L285) |
| [`of_get_cvd_enhancement_snapshot`](include/orderflow.h#L819) | Returns CVD enhancement snapshot JSON (delta ratio, z-score, divergence). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L293) |
| [`of_get_pattern_snapshot`](include/orderflow.h#L821) | Returns pattern detection snapshot JSON (imbalance, iceberg, hidden accumulation/distribution, session type). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L301) |
| [`of_get_volatility_snapshot`](include/orderflow.h#L823) | Returns volatility snapshot JSON (classic RV, Parkinson, Garman-Klass, Yang-Zhang). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L335) |
| [`of_get_noise_snapshot`](include/orderflow.h#L825) | Returns microstructure noise snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L339) |
| [`of_get_hasbrouck_snapshot`](include/orderflow.h#L827) | Returns Hasbrouck VAR snapshot JSON (permanent/temporary impact, information share). | [`src/exports/analytics.rs`](src/exports/analytics.rs#L341) |
| [`of_get_almgren_chriss_snapshot`](include/orderflow.h#L829) | Returns Almgren-Chriss market impact snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L346) |
| [`of_get_spread_decomp_snapshot`](include/orderflow.h#L831) | Returns spread decomposition snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L351) |
| [`of_get_acd_snapshot`](include/orderflow.h#L833) | Returns ACD trade duration model snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L355) |
| [`of_get_regime_snapshot`](include/orderflow.h#L835) | Returns market regime snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L357) |
| [`of_get_kinetic_energy_snapshot`](include/orderflow.h#L837) | Returns kinetic energy snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L362) |
| [`of_get_dark_pool_snapshot`](include/orderflow.h#L839) | Returns dark pool analytics snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L367) |
| [`of_get_options_flow_snapshot`](include/orderflow.h#L841) | Returns options flow snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L372) |
| [`of_get_futures_snapshot`](include/orderflow.h#L843) | Returns futures analytics snapshot JSON. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L377) |
| [`of_get_vol_signature_snapshot`](include/orderflow.h#L846) | Returns volatility signature snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L382) |
| [`of_get_agent_type_snapshot`](include/orderflow.h#L848) | Returns agent type identification snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L387) |
| [`of_get_dark_lit_correlation_snapshot`](include/orderflow.h#L850) | Returns dark-lit correlation snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L392) |
| [`of_get_institutional_flow_snapshot`](include/orderflow.h#L852) | Returns institutional flow snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L397) |
| [`of_get_oi_analysis_snapshot`](include/orderflow.h#L854) | Returns OI analysis snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L402) |
| [`of_get_analytics_snapshot`](include/orderflow.h#L857) | Returns current analytics snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L440) |
| [`of_get_derived_analytics_snapshot`](include/orderflow.h#L859) | Returns current derived analytics snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L469) |
| [`of_get_session_candle_snapshot`](include/orderflow.h#L861) | Returns current session candle snapshot JSON for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L498) |
| [`of_get_interval_candle_snapshot`](include/orderflow.h#L863) | Returns rolling interval candle snapshot JSON for symbol over windowns. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L527) |
| [`of_get_bar_series`](include/orderflow.h#L877) | Returns completed bar series JSON array for symbol. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L594) |
| [`of_get_signal_snapshot`](include/orderflow.h#L879) | Returns current signal snapshot JSON for symbol. | [`src/exports/signals.rs`](src/exports/signals.rs#L17) |
| [`of_get_metrics_json`](include/orderflow.h#L882) | Returns engine metrics JSON allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L61) |
| [`of_get_market_data_persistence_health_json`](include/orderflow.h#L884) | Returns market-data persistence health JSON allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L79) |
| [`of_get_adapter_inventory_json`](include/orderflow.h#L886) | Returns adapter inventory JSON allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L97) |
| [`of_get_wire_profile_inventory_json`](include/orderflow.h#L895) | Returns schema-version-1 exact wire-profile inventory JSON, including disabled profiles. | [`src/exports/wire_profiles.rs`](src/exports/wire_profiles.rs#L22) |
| [`of_get_wire_profile_json`](include/orderflow.h#L904) | Returns schema-version-1 exact-ID lookup JSON; unknown IDs return profile: null. | [`src/exports/wire_profiles.rs`](src/exports/wire_profiles.rs#L44) |
| [`of_get_active_adapter_status_json`](include/orderflow.h#L906) | Returns active adapter status JSON allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L111) |
| [`of_get_signal_descriptors_json`](include/orderflow.h#L908) | Returns built-in signal descriptor inventory JSON allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L127) |
| [`of_get_signal_explanation_json`](include/orderflow.h#L910) | Returns latest signal explanation JSON for symbol allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L140) |
| [`of_get_signal_metrics_json`](include/orderflow.h#L912) | Returns signal metrics JSON allocated by the library. | [`src/exports/signals.rs`](src/exports/signals.rs#L165) |
| [`of_validate_signal_config_json`](include/orderflow.h#L914) | Validates built-in signal configuration and returns library-allocated JSON. | [`src/exports/signals.rs`](src/exports/signals.rs#L183) |
| [`of_validate_signal_replay_json`](include/orderflow.h#L916) | Constructs a built-in signal, validates ordered replay events, and returns library-allocated JSON. | [`src/exports/signals.rs`](src/exports/signals.rs#L216) |
| [`of_string_free`](include/orderflow.h#L918) | Releases strings allocated by JSON-returning helper functions. | [`src/exports/execution.rs`](src/exports/execution.rs#L102) |
| [`of_compute_lob_features`](include/orderflow.h#L921) | Computes LOB feature snapshot from engine book state and flow metrics. | [`src/exports/analytics.rs`](src/exports/analytics.rs#L409) |
| [`of_engine_set_analytics_config`](include/orderflow.h#L924) | Override analytics thresholds and buffer sizes. | [`src/exports/lifecycle.rs`](src/exports/lifecycle.rs#L50) |

### What the public ABI items mean

The opaque `of_engine` and `of_subscription` handles hide Rust ownership from
C callers. The `of_*_t` structs are stable `repr(C)` value layouts: field order,
width, alignment, and meaning are part of the ABI. Input structs are borrowed
for the duration of a call; returned strings and buffers follow the ownership
rules documented in the header and must be released with the matching function.

Lifecycle functions create, start, stop, and destroy an engine. Subscription
and ingest functions submit normalized inputs. Polling advances the caller's
event pump. Snapshot functions materialize one bounded JSON payload using the
capacity-negotiation contract. Metrics, inventory, health, explanation, and
validation functions are diagnostic/control-plane surfaces and may allocate;
they are not zero-allocation hot-path calls.

Every exported function returns a stable integer status. Null pointers,
invalid handles, insufficient capacity, stopped engines, serialization errors,
and invalid values are distinct outcomes where the ABI promises that
distinction. New capabilities must add symbols or structs; existing signatures,
field positions, numeric error values, and callback lifetime rules cannot be
changed without an explicit ABI break.

## Offline Signal Validation

Signal validation is independent of [`of_engine_t`](include/orderflow.h#L11). The caller owns descriptor
parameters and replay-event arrays for the duration of the synchronous call;
the library owns the returned JSON until [`of_string_free`](include/orderflow.h#L918).

```c
of_signal_config_parameter_t threshold = {
  .name = "threshold",
  .kind = OF_SIGNAL_PARAMETER_INTEGER,
  .integer_value = 10,
};
of_signal_validation_event_t events[] = {
  {.delta = 20, .last_price = 100, .ts_exchange_ns = 1, .has_ts_exchange_ns = 1},
  {.delta = -20, .last_price = 90, .ts_exchange_ns = 2, .has_ts_exchange_ns = 1},
  {.delta = -20, .last_price = 80, .ts_exchange_ns = 3, .has_ts_exchange_ns = 1},
};
of_signal_validation_config_t policy = {
  .markout_horizon_events = 1,
  .flat_price_threshold = 0,
  .min_confidence_bps = 0,
  .store_samples = 1,
  .check_monotonic_timestamps = 1,
};
const char* report = NULL;
uint32_t report_len = 0;
int32_t rc = of_validate_signal_replay_json(
  "delta_momentum_v1",
  &threshold,
  1,
  events,
  3,
  &policy,
  &report,
  &report_len
);
if (rc == OF_OK) {
  /* Parse exactly report_len bytes; inspect valid/error before report fields. */
  of_string_free(report);
}
```

[`of_validate_signal_config_json`](include/orderflow.h#L914) returns [`OF_OK`](include/orderflow.h#L226) for a well-formed call even
when descriptor validation rejects the configuration; inspect [`valid`](include/orderflow.h#L393) and
`error`. [`of_validate_signal_replay_json`](include/orderflow.h#L916) uses the same diagnostic envelope for
unknown ids or invalid parameters. Successful reports have `schema_version: 1`
and include config, summary counters, optional samples, and structured
warnings. A zero event horizon is normalized to one by the Rust harness and
reported as a warning. This is a research/replay API, not a live trading or OMS
submission path.

[`of_get_book_snapshot`](include/orderflow.h#L738) returns a materialized JSON snapshot with:

- [`venue`](include/orderflow.h#L95)
- [`symbol`](include/orderflow.h#L97)
- `bids`
- `asks`
- [`last_sequence`](include/orderflow.h#L381)
- [`ts_exchange_ns`](include/orderflow.h#L167)
- [`ts_recv_ns`](include/orderflow.h#L169)

[`of_get_derived_analytics_snapshot`](include/orderflow.h#L859) returns additive session metrics with:

- `total_volume`
- `trade_count`
- `vwap`
- `average_trade_size`
- `imbalance_bps`

[`of_get_session_candle_snapshot`](include/orderflow.h#L861) returns candle-style session state with:

- `open`
- `high`
- `low`
- `close`
- `trade_count`
- `first_ts_exchange_ns`
- `last_ts_exchange_ns`

[`of_get_interval_candle_snapshot`](include/orderflow.h#L863) returns rolling-window candle state for a caller-supplied `window_ns` with:

- `window_ns`
- `open`
- `high`
- `low`
- `close`
- `trade_count`
- `total_volume`
- `vwap`
- `first_ts_exchange_ns`
- `last_ts_exchange_ns`

Subscription stream ids:

- `1`: `BOOK` raw book updates
- `2`: `TRADES` raw trade prints
- `3`: `ANALYTICS` snapshot callbacks
- `4`: `SIGNALS` snapshot callbacks
- `5`: `HEALTH` transition callbacks
- `6`: `BOOK_SNAPSHOT` materialized book snapshot callbacks after book changes
- `7`: `DERIVED_ANALYTICS` session-derived analytics callbacks after trade changes

## C Struct Reference

[`of_engine_config_t`](include/orderflow.h#L47):

- [`instance_id`](include/orderflow.h#L49): optional runtime instance id override
- [`config_path`](include/orderflow.h#L51): optional `.toml` or `.json` runtime config path
- [`log_level`](include/orderflow.h#L53): reserved for host integrations
- [`enable_persistence`](include/orderflow.h#L55): non-zero enables persistence
- [`audit_max_bytes`](include/orderflow.h#L57): audit rotation size
- [`audit_max_files`](include/orderflow.h#L59): audit retention count
- [`audit_redact_tokens_csv`](include/orderflow.h#L61): comma-separated audit redaction tokens
- [`data_retention_max_bytes`](include/orderflow.h#L63): persistence byte cap
- [`data_retention_max_age_secs`](include/orderflow.h#L65): persistence age cap in seconds

[`of_market_data_wal_config_t`](include/orderflow.h#L69) is separate so the established engine config
layout remains unchanged. It configures the WAL root, segment/payload bounds,
sync cadence, manifest sync, record/byte queue bounds, failure action, and
optional writer thread name. Zero size/capacity fields select native defaults.
Configure once before ingest, use [`of_flush_market_data_wal`](include/orderflow.h#L674) only as a blocking
control-plane barrier, and call [`of_shutdown_market_data_wal`](include/orderflow.h#L676) before destroy
when the host must observe shutdown errors. Destroy still performs best-effort
owned-writer shutdown.

[`of_symbol_t`](include/orderflow.h#L93):

- [`venue`](include/orderflow.h#L95): venue/exchange name
- [`symbol`](include/orderflow.h#L97): normalized symbol string
- [`depth_levels`](include/orderflow.h#L99): requested book depth for subscribe calls

[`of_trade_t`](include/orderflow.h#L155):

- [`symbol`](include/orderflow.h#L97): embedded [`of_symbol_t`](include/orderflow.h#L93)
- [`price`](include/orderflow.h#L159), [`size`](include/orderflow.h#L161): integer-normalized trade values
- [`aggressor_side`](include/orderflow.h#L163): one of [`OF_SIDE_BID`](include/orderflow.h#L123) or [`OF_SIDE_ASK`](include/orderflow.h#L125)
- [`sequence`](include/orderflow.h#L165): venue sequence or `0` when unavailable
- [`ts_exchange_ns`](include/orderflow.h#L167), [`ts_recv_ns`](include/orderflow.h#L169): exchange and local timestamps

[`of_book_t`](include/orderflow.h#L173):

- [`symbol`](include/orderflow.h#L97): embedded [`of_symbol_t`](include/orderflow.h#L93)
- [`side`](include/orderflow.h#L177): one of [`OF_SIDE_BID`](include/orderflow.h#L123) or [`OF_SIDE_ASK`](include/orderflow.h#L125)
- [`level`](include/orderflow.h#L179): top-of-book-relative depth index
- [`price`](include/orderflow.h#L159), [`size`](include/orderflow.h#L161): integer-normalized book values
- [`action`](include/orderflow.h#L185): one of [`OF_BOOK_ACTION_UPSERT`](include/orderflow.h#L131) or [`OF_BOOK_ACTION_DELETE`](include/orderflow.h#L133)
- [`sequence`](include/orderflow.h#L165): venue sequence or `0` when unavailable
- [`ts_exchange_ns`](include/orderflow.h#L167), [`ts_recv_ns`](include/orderflow.h#L169): exchange and local timestamps

[`of_external_feed_policy_t`](include/orderflow.h#L195):

- [`stale_after_ms`](include/orderflow.h#L197): max allowed ingest silence before stale status
- [`enforce_sequence`](include/orderflow.h#L199): non-zero enables sequence-gap/out-of-order checks

[`of_event_t`](include/orderflow.h#L203) callback envelope:

- [`kind`](include/orderflow.h#L209): stream kind id
- [`payload`](include/orderflow.h#L211) / [`payload_len`](include/orderflow.h#L213): UTF-8 JSON payload bytes
- [`schema_id`](include/orderflow.h#L215): payload schema id, currently `1`
- [`quality_flags`](include/orderflow.h#L217): `OF_DQ_*` bits associated with the event
- timestamps are copied from the underlying event when available

## Function Family Reference

Lifecycle:

- [`of_engine_create`](include/orderflow.h#L666)
- [`of_engine_start`](include/orderflow.h#L668)
- [`of_engine_stop`](include/orderflow.h#L670)
- [`of_engine_destroy`](include/orderflow.h#L678)

Subscription:

- [`of_subscribe`](include/orderflow.h#L681)
- [`of_unsubscribe`](include/orderflow.h#L690)
- [`of_unsubscribe_symbol`](include/orderflow.h#L692)
- [`of_reset_symbol_session`](include/orderflow.h#L694)

External ingest and supervision:

- [`of_ingest_trade`](include/orderflow.h#L696)
- [`of_ingest_book`](include/orderflow.h#L698)
- [`of_configure_external_feed`](include/orderflow.h#L700)
- [`of_external_set_reconnecting`](include/orderflow.h#L702)
- [`of_external_health_tick`](include/orderflow.h#L704)

Polling and snapshots:

- [`of_engine_poll_once`](include/orderflow.h#L706)
- [`of_get_book_snapshot`](include/orderflow.h#L738)
- [`of_get_analytics_snapshot`](include/orderflow.h#L857)
- [`of_get_derived_analytics_snapshot`](include/orderflow.h#L859)
- [`of_get_session_candle_snapshot`](include/orderflow.h#L861)
- [`of_get_interval_candle_snapshot`](include/orderflow.h#L863)
- [`of_get_signal_snapshot`](include/orderflow.h#L879)

When the runtime backpressure limit is enabled through
`OF_RUNTIME_MAX_EVENTS_PER_POLL`, [`of_engine_poll_once`](include/orderflow.h#L706) returns
[`OF_ERR_BACKPRESSURE`](include/orderflow.h#L236) if a poll drains more events than the configured limit.

Metadata and ownership helpers:

- [`of_api_version`](include/orderflow.h#L595)
- [`of_build_info`](include/orderflow.h#L597)
- [`of_get_adapter_inventory_json`](include/orderflow.h#L886)
- [`of_get_active_adapter_status_json`](include/orderflow.h#L906)
- [`of_execution_wal_integrity_report`](include/orderflow.h#L601)
- [`of_execution_segmented_wal_integrity_report`](include/orderflow.h#L603)
- [`of_execution_checkpoint_store_integrity_report`](include/orderflow.h#L605)
- [`of_execution_recovery_report_json`](include/orderflow.h#L607)
- [`of_get_metrics_json`](include/orderflow.h#L882)
- [`of_string_free`](include/orderflow.h#L918)

Execution recovery diagnostics:

- `of_execution_wal_integrity_report(path, out_report)` reads a single WAL file
  and fills [`of_execution_wal_integrity_report_t`](include/orderflow.h#L373).
- `of_execution_segmented_wal_integrity_report(root, out_report)` reads
  `wal-*.ofwal` files under a segmented WAL root and fills
  [`of_execution_segmented_wal_integrity_report_t`](include/orderflow.h#L397).
- `of_execution_checkpoint_store_integrity_report(root, out_report)` reads
  `.ofchk` checkpoint files under a checkpoint root and fills
  [`of_execution_checkpoint_store_integrity_report_t`](include/orderflow.h#L421).
- It is an offline/operator path, not an order-submission hot-path function.
- Empty WAL files or directories are valid and report no first/last sequence.
- Empty checkpoint directories are valid and report no latest checkpoint.
- Corrupt or truncated bytes return [`OF_OK`](include/orderflow.h#L226) with `valid = 0` so operators can
  inspect the report; missing/unreadable files or directories return
  [`OF_ERR_IO`](include/orderflow.h#L232).
- Checkpoint diagnostics report discovered, valid, and invalid checkpoint file
  counts, total checkpoint bytes, and the latest valid checkpoint id, covered
  WAL sequence, and creation timestamp when one exists.
- `of_execution_recovery_report_json(config, out_json, out_len)` reconstructs
  OMS state from existing segmented-WAL and optional checkpoint roots without
  mutating them. `require_checkpoint = 1` is the production-safe default; set it
  to `0` only for an intentional full-WAL recovery drill.
- Recovery returns bounded, schema-versioned, identifier-free JSON. The caller
  owns the returned string and must release it with [`of_string_free`](include/orderflow.h#L918).
- The report never enables submissions or replaces venue reconciliation. A
  successful report has `submissions_enabled = false` and
  `venue_reconciliation_required = true`.

```c
of_execution_recovery_config_t config = {
    .wal_root = "execution-wal",
    .checkpoint_root = "execution-checkpoints",
    .require_checkpoint = 1,
};
const char* json = NULL;
uint32_t json_len = 0;
int32_t rc = of_execution_recovery_report_json(&config, &json, &json_len);
if (rc == OF_OK) {
  /* Consume exactly json_len UTF-8 bytes before freeing the allocation. */
  of_string_free(json);
}
```

Execution-algorithm facade:

- [`of_execution_twap_algo_create`](include/orderflow.h#L651) validates and owns one parent schedule.
- [`of_execution_twap_algo_plan`](include/orderflow.h#L653) performs allocation-free integer planning and
  returns an owned [`of_execution_algo_child_plan_t`](include/orderflow.h#L497); `has_plan = 0` is a
  successful no-op when no quantity is due.
- Planning does not advance progress. Submit through the OMS, then call
  [`of_execution_twap_algo_commit_pending`](include/orderflow.h#L655); call
  [`of_execution_twap_algo_discard_pending`](include/orderflow.h#L657) if submission did not occur.
- Repeating `plan` with the same identifiers returns the same pending plan.
  Different identifiers while pending fail with [`OF_ERR_STATE`](include/orderflow.h#L230).
- [`of_execution_twap_algo_record_execution`](include/orderflow.h#L659) folds canonical child status/fill
  values into progress; [`of_execution_twap_algo_progress`](include/orderflow.h#L661) returns a
  caller-owned snapshot.
- The handle is single-owner and externally synchronized. Planning never
  submits directly, bypasses risk, reads a clock, performs I/O, or allocates.

## Safety Contract

Callers must:

- pass valid non-null pointers for required pointer arguments
- pass UTF-8 `char*` values where strings are expected
- preserve pointer validity for the full duration of each call
- free owned strings returned by the API using [`of_string_free`](include/orderflow.h#L918)

Additional ownership rules:

- snapshot getters that write into caller buffers do not allocate for the caller
- functions returning owned `char*` require [`of_string_free`](include/orderflow.h#L918)
- callback payload pointers are only valid for the duration of the callback
- opaque engine, subscription, and TWAP handles must be destroyed/unsubscribed
  only through their exported API calls

## Minimal C Example

```c
#include "orderflow.h"

int main(void) {
    of_engine_t* engine = NULL;
    of_engine_config_t cfg = {0};
    cfg.instance_id = "demo";

    int32_t rc = of_engine_create(&cfg, &engine);
    if (rc != OF_OK) return 1;

    rc = of_engine_start(engine);
    if (rc != OF_OK) {
        of_engine_destroy(engine);
        return 2;
    }

    of_engine_stop(engine);
    of_engine_destroy(engine);
    return 0;
}
```

## Error Semantics

Most functions return `int32_t` values mapped from [`of_error_t`](include/orderflow.h#L224):

- [`OF_OK`](include/orderflow.h#L226) for success
- [`OF_ERR_INVALID_ARG`](include/orderflow.h#L228) for invalid pointers/inputs
- [`OF_ERR_STATE`](include/orderflow.h#L230) for lifecycle misuse or invalid runtime state
- [`OF_ERR_IO`](include/orderflow.h#L232), [`OF_ERR_DATA_QUALITY`](include/orderflow.h#L238), and other domain-specific failures

## Snapshot and Callback Payload Contracts

- `of_get_book_snapshot(...)` and `BOOK_SNAPSHOT` callbacks share the same JSON schema
- `of_get_derived_analytics_snapshot(...)` and `DERIVED_ANALYTICS` callbacks share the same JSON schema
- `of_get_session_candle_snapshot(...)` and `of_get_interval_candle_snapshot(...)` are additive snapshot families and do not alter the older analytics/signal contracts
- `inout_len` is both input capacity and output required size; if the buffer is too small, retry with the returned byte count
- payload field names are treated as stable once published; new fields are added additively

## Integration Notes

- Treat engine and subscription handles as opaque; do not cast or inspect internals.
- Keep ABI structs initialized (zero-init is recommended before setting fields).
- Prefer explicit timestamps and sequence numbers for external ingest to maximize quality checks.
- Snapshot functions write the required byte length back through `inout_len`; if the caller buffer is too small, retry with the returned size.
- `BOOK_SNAPSHOT` callbacks emit the same JSON shape as `of_get_book_snapshot(...)`, but only when book state changes for the subscribed symbol.
- `DERIVED_ANALYTICS` callbacks emit the same JSON shape as `of_get_derived_analytics_snapshot(...)`, but only when trade-driven analytics change for the subscribed symbol.

## Real-World Use Cases

### 1. Embed the runtime in a C or C++ trading host

Use the lifecycle, subscription, and polling APIs directly from a native host
process that already owns process supervision and deployment.

### 2. Drive Python or Java bindings from the same native ABI

The Python and Java packages both rely on this ABI, so host-side operators can
reason about one native contract instead of three unrelated APIs.

### 3. Build a custom host-side event pump

Use callbacks for snapshot/event delivery and poll-driven control for host-side
scheduling.

## Detailed Example: Poll And Read Snapshots

```c
#include "orderflow.h"
#include <stdint.h>
#include <stdio.h>

int main(void) {
  of_engine_t* engine = NULL;
  of_engine_config_t cfg = {0};
  cfg.instance_id = "native-demo";

  if (of_engine_create(&cfg, &engine) != OF_OK) return 1;
  if (of_engine_start(engine) != OF_OK) return 2;

  of_symbol_t symbol = {0};
  symbol.venue = "SIM";
  symbol.symbol = "ESM6";
  symbol.depth_levels = 10;

  if (of_subscribe(engine, &symbol, OF_STREAM_ANALYTICS, NULL, NULL, NULL) != OF_OK) return 3;

  if (of_engine_poll_once(engine, OF_DQ_NONE) != OF_OK) return 4;

  char buf[2048];
  uint32_t len = (uint32_t)sizeof(buf);
  if (of_get_analytics_snapshot(engine, &symbol, buf, &len) == OF_OK) {
    printf("analytics: %.*s\n", (int)len, buf);
  }

  len = (uint32_t)sizeof(buf);
  if (of_get_book_snapshot(engine, &symbol, buf, &len) == OF_OK) {
    printf("book: %.*s\n", (int)len, buf);
  }

  of_engine_stop(engine);
  of_engine_destroy(engine);
  return 0;
}
```
- Prefer explicit timestamps and sequence numbers for external ingest to maximize quality checks.
- Snapshot functions write the required byte length back through `inout_len`; if the caller buffer is too small, retry with the returned size.
- `BOOK_SNAPSHOT` callbacks emit the same JSON shape as `of_get_book_snapshot(...)`, but only when book state changes for the subscribed symbol.
- `DERIVED_ANALYTICS` callbacks emit the same JSON shape as `of_get_derived_analytics_snapshot(...)`, but only when trade-driven analytics change for the subscribed symbol.
# Exact wire-profile discovery

[`of_get_wire_profile_inventory_json`](include/orderflow.h#L895) returns every exact protocol/transport
profile, including disabled entries. `of_get_wire_profile_json(profile_id, ...)`
returns an exact-ID descriptor or a successful `profile: null` JSON envelope
when unknown. Both outputs use schema version 1 and include conservative
capabilities, evidence, limitations and current build availability.

These queries require no engine or connection. Output strings are allocated by
the library, lengths exclude NUL, and callers release them with [`of_string_free`](include/orderflow.h#L918).
Null output slots and null/empty/non-UTF-8 lookup IDs return [`OF_ERR_INVALID_ARG`](include/orderflow.h#L228)
without changing output slots. See [`include/orderflow.h`](include/orderflow.h) for pointer contracts.
The additive `nasdaq_itch` feature enables the Nasdaq profile code in this build;
disabled profiles remain discoverable with `compiled: false`. The legacy provider
inventory, existing function signatures/struct layouts and C ABI version remain
unchanged.

## Source organization

[`include/orderflow.h`](include/orderflow.h) is the canonical C ABI declaration
and layout contract. Rust exports are divided by API family; the generated
binding surface and machine-readable manifest must remain aligned with it.

| Area | Source and tests | Responsibility |
| --- | --- | --- |
| Canonical C ABI | [`include/orderflow.h`](include/orderflow.h) | Public function signatures, C struct layouts, enum values, ownership, and buffer contracts. |
| Rust facade | [`src/lib.rs`](src/lib.rs) | Declares export/support modules, shared domain imports, constants, and public re-exports. |
| Engine lifecycle and market data | [`src/exports/lifecycle.rs`](src/exports/lifecycle.rs), [`src/exports/runtime.rs`](src/exports/runtime.rs) | Handle creation/destruction, start/stop, subscriptions, normalized ingest, polling, and persistence configuration. |
| Analytics and signals | [`src/exports/analytics.rs`](src/exports/analytics.rs), [`src/exports/signals.rs`](src/exports/signals.rs) | Snapshot serialization, signal descriptors/explanations/metrics, and replay/config validation exports. |
| Execution ABI | [`src/exports/execution.rs`](src/exports/execution.rs) | Synchronous/concurrent execution handles, order commands, recovery diagnostics, and TWAP exports. |
| Wire-profile discovery | [`src/exports/wire_profiles.rs`](src/exports/wire_profiles.rs) | Profile inventory and exact-ID descriptor queries. |
| FFI support | [`src/support/helpers.rs`](src/support/helpers.rs), [`src/support/support.rs`](src/support/support.rs), [`src/support/types.rs`](src/support/types.rs) | Pointer and string validation, buffer negotiation, conversions, internal state, and C-compatible data types. |
| ABI tests | [`src/testing/tests.rs`](src/testing/tests.rs) | Native library loading and exported-call integration tests; included by [`src/lib.rs`](src/lib.rs). |
| Binding inventory | [`bindings/api_manifest.toml`](../../bindings/api_manifest.toml) | Machine-readable export inventory used to verify the header, shared library, Python `ctypes`, and Java JNA signatures. |
