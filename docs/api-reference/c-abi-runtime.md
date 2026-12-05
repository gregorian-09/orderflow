# C ABI: Runtime and Market Data

The C interface in [`orderflow.h`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L1)
wraps the Rust runtime behind opaque handles and fixed-layout C structs. The
header is the caller-facing ABI contract; Rust implementations live in
[`of_ffi_c`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/lib.rs#L1). Check
[`of_api_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L15) before
using the runtime API and use [`of_build_info`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L21)
for diagnostic build identity. Execution handles have a separate version
query, [`of_execution_api_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L27).

## Handles, pointers, and outputs

[`of_engine_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L11) and
[`of_subscription_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L44) are opaque.
Create runtime state with [`of_engine_create`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L15)
and release it with [`of_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L214).
The caller owns the input config and symbol/trade/book structs for the duration
of a call. Null required pointers return an error code; they do not transfer
ownership.

The API has two output styles. Caller-buffer JSON functions take `out_buf` and
`inout_len`; set the length to the buffer capacity before calling. If the
buffer is too small, the function reports failure and writes the required
length so the caller can allocate and retry. Library-allocated JSON helpers
write `out_json` and `out_len`; release the returned string with
[`of_string_free`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/lifecycle.rs#L15). Do not
free library strings with `free`, retain them after `of_string_free`, or pass
the same pointer slot for unrelated outputs.

Common inputs are [`of_engine_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L66),
[`of_symbol_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L100),
[`of_trade_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L170),
[`of_book_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L192),
[`of_event_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L218),
[`of_stream_kind_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L118),
[`of_side_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L126),
[`of_book_action_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L134), and
[`of_data_quality_flags_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L152).
Use the named enum constants from the header instead of hard-coded integer
values. Prices, sizes, and quantities use the integer scales agreed by the
host and its feed; the C ABI does not infer a currency or instrument tick size.

## Lifecycle, subscriptions, and ingestion

[`of_engine_create`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L15)
accepts an [`of_engine_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L66)
and writes an owned engine handle. An all-zero initialized config selects
runtime defaults. Call [`of_engine_start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L90)
before [`of_engine_poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/lifecycle.rs#L26).
Stop with [`of_engine_stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L104),
then destroy with [`of_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L214).
Destroy is the final owner release; do not use the handle or its subscriptions
afterward.

Register symbol/stream delivery through
[`of_subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L224), which may
receive an [`of_event_cb`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L221) and
caller-owned `user_data`. Retain the callback context until the subscription is
inactive. Stop one token with
[`of_unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L274), or remove
all streams for a symbol with
[`of_unsubscribe_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L290).
The stream values include book, trades, analytics, signals, health, book
snapshot, and derived analytics in
[`of_stream_kind_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L118).

External events enter through
[`of_ingest_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L338)
and [`of_ingest_book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L380).
Quality flags use the bit values declared in
[`of_data_quality_flags_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L152).
The runtime also exposes explicit external-feed supervision via
[`of_configure_external_feed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L428),
[`of_external_set_reconnecting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L451),
and [`of_external_health_tick`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L467).
These functions record host-observed state; they do not establish a network
connection.

## Persistence lifecycle

Configure the runtime-owned segmented WAL with
[`of_configure_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L118)
and [`of_market_data_wal_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L90).
Its queue and payload bounds, sync policy, manifest sync, and failure action
define persistence behavior. Call
[`of_flush_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L187)
for a durability barrier, then
[`of_shutdown_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L201)
to drain, synchronize, and close the writer. WAL shutdown does not stop or
destroy the engine.

Override accumulator parameters with
[`of_engine_set_analytics_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/lifecycle.rs#L50)
and [`of_analytics_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L42);
passing null resets the defaults. Reset one symbol's session state with
[`of_reset_symbol_session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L316).
Tickbar configuration is a build-feature-dependent addition through
[`of_engine_set_tickbar_interval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/analytics.rs#L565)
and completed bars are returned by
[`of_get_bar_series`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/analytics.rs#L594).

## Queries and diagnostics

Caller-buffer snapshot families include
[`of_get_book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L738),
[`of_get_book_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L755),
[`of_get_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/analytics.rs#L440),
[`of_get_derived_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/analytics.rs#L469),
[`of_get_interval_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/analytics.rs#L527),
and [`of_get_signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L17).
The optional tickbar query returns JSON array `[]` when no completed bars are
configured for the symbol. Query helpers do not create missing symbol state.

Library-allocated JSON diagnostics include
[`of_get_metrics_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L61),
[`of_get_market_data_persistence_health_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L79),
[`of_get_adapter_inventory_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L97),
[`of_get_active_adapter_status_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L111),
[`of_get_signal_descriptors_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L127),
[`of_get_signal_explanation_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L140),
and [`of_get_signal_metrics_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L165).
Wire-profile inventory and exact-ID lookup are
[`of_get_wire_profile_inventory_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/wire_profiles.rs#L22)
and [`of_get_wire_profile_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/wire_profiles.rs#L44).
All allocated strings require [`of_string_free`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/lifecycle.rs#L15).

Built-in signal inputs can be checked without creating a running engine through
[`of_validate_signal_config_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L183)
and replayed over supplied analytics observations with
[`of_validate_signal_replay_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/signals.rs#L216).
Configuration parameters use
[`of_signal_config_parameter_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L554),
whose `kind` selects which typed value field is read. Replay uses
[`of_signal_validation_event_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L592)
and [`of_signal_validation_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L568);
the event prices and volumes use the host's agreed integer scales, while
`ts_exchange_ns` is nanoseconds when `has_ts_exchange_ns` is nonzero. The
validation config sets the forward markout horizon, flat-price threshold,
minimum confidence in basis points, optional sample retention, and optional
timestamp monotonicity checks.

Both functions return library-allocated JSON through `out_json` and `out_len`;
release it with `of_string_free`. A successful C status means the call produced
a result document. Inspect the document's `valid` and `error` fields to know
whether the signal configuration or replay was accepted. A replay report is
offline validation evidence and does not connect the signal to runtime order
admission.

## Minimal C lifecycle

```c
#include <orderflow.h>

int main(void) {
    of_engine_config_t config = {0};
    of_engine_t *engine = NULL;
    if (of_engine_create(&config, &engine) != OF_OK) return 1;
    if (of_engine_start(engine) != OF_OK) {
        of_engine_destroy(engine);
        return 2;
    }
    (void)of_engine_poll_once(engine, 0);
    (void)of_engine_stop(engine);
    of_engine_destroy(engine);
    return 0;
}
```

The example assumes the native library is linked and the default mock adapter
is suitable for the host process. Production deployments should explicitly
configure a real provider and follow its connection/readiness contract. See
[runtime engine](runtime-engine.md), [runtime persistence](runtime-persistence.md),
and [signal contracts](signal-contracts-and-builtins.md).

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`of_analytics_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L17)

| Field | Meaning |
| --- | --- |
| [`agent_small_trade_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L19) | Trade-size threshold for agent classification. |
| [`institutional_trade_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L21) | Large-trade threshold for institutional-flow classification. |
| [`cancel_arrival_window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L23) | Window for cancel/arrival-rate computation. |
| [`vpin_volume_bucket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L25) | Volume per VPIN bucket. |
| [`vpin_max_buckets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L27) | Max VPIN buckets. |
| [`kyle_lambda_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L29) | Kyle's Lambda rolling window. |
| [`cvd_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L31) | CVD enhancement rolling window. |
| [`vol_estimator_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L33) | Volatility estimator rolling window. |
| [`noise_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L35) | Microstructure noise rolling window. |
| [`hasbrouck_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L37) | Hasbrouck VAR rolling window. |
| [`almgren_chriss_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L39) | Almgren-Chriss rolling window. |
| [`acd_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L41) | ACD model rolling window. |
| [`vol_signature_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L43) | Volatility signature rolling window. |
| [`agent_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L45) | Agent detector rolling window. |
| [`agent_min_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L47) | Minimum samples for agent classification. |
| [`institutional_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L49) | Institutional-flow rolling window. |
| [`resiliency_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L51) | Resiliency tracker rolling window. |
| [`spread_decomp_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L53) | Spread-decomposition rolling window. |
| [`regime_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L55) | Regime detector rolling window. |
| [`event_tracker_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L57) | Book-event tracker capacity. |
| [`spread_tracker_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L59) | Spread tracker capacity. |
| [`default_max_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L61) | Default rolling window for trackers not otherwise specified. |

### [`of_execution_algo_child_plan_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L602)

| Field | Meaning |
| --- | --- |
| [`child_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L604) | Child algorithm identifier. |
| [`parent_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L606) | Parent algorithm identifier. |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L608) | Canonical OMS client order identifier. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L610) | Trading account identifier. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L612) | Execution route identifier. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L614) | Strategy attribution identifier. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L616) | Venue identifier. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L618) | Instrument identifier. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L620) | Canonical execution side. |
| [`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L622) | Canonical order type. |
| [`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L624) | Canonical time in force. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L626) | Planned child quantity. |
| [`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L628) | Planned child limit price. |
| [`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L630) | Planned child stop price. |
| [`due_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L632) | Planned release timestamp. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L634) | OMS receive/create timestamp. |
| [`has_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L636) | Non-zero when a child is due; zero represents a successful no-op. |

### [`of_signal_config_parameter_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L662)

| Field | Meaning |
| --- | --- |
| [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L664) | Parameter name from the selected signal descriptor. |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L666) | Value kind: 1 integer, 2 floating point, 3 boolean, or 4 text. |
| [`integer_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L668) | Integer payload when `kind` is 1. |
| [`float_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L670) | Floating-point payload when `kind` is 2. |
| [`boolean_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L672) | Boolean payload when `kind` is 3; zero is false and one is true. |
| [`text_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L674) | UTF-8 text payload when `kind` is 4. |

### [`of_engine_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L95)

| Field | Meaning |
| --- | --- |
| [`instance_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L97) | Optional runtime instance identifier. |
| [`config_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L99) | Optional config file path loaded by the runtime. |
| [`log_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L101) | Reserved log-level field for host integrations. |
| [`enable_persistence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L103) | Non-zero enables persistence. |
| [`audit_max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L105) | Audit log rotation size threshold in bytes. |
| [`audit_max_files`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L107) | Number of rotated audit log files to retain. |
| [`audit_redact_tokens_csv`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L109) | Comma-separated redaction token list. |
| [`data_retention_max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L111) | Maximum retained persistence bytes (0 disables). |
| [`data_retention_max_age_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L113) | Maximum retained persistence age seconds (0 disables). |

### [`of_market_data_wal_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L118)

| Field | Meaning |
| --- | --- |
| [`root_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L120) | Required WAL directory path. |
| [`max_segment_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L122) | Soft segment size in bytes, or zero for the library default. |
| [`max_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L124) | Maximum encoded payload bytes, or zero for the library default. |
| [`sync_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L126) | Sync policy (`0=segment seal`, `1=never`, `2=every record`, `3=every N`). |
| [`sync_every_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L128) | Record cadence used when `sync_policy` is `3`. |
| [`sync_manifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L130) | Non-zero synchronizes manifest snapshots before atomic rename. |
| [`queue_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L132) | Bounded queue record capacity, or zero for the library default. |
| [`max_queued_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L134) | Bounded aggregate queued payload bytes, or zero for the library default. |
| [`failure_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L136) | Failure action (`0=degrade`, `1=stop data`, `2=stop trading`, `3=fail`, `4=memory`). |
| [`writer_thread_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L138) | Optional native writer thread name. |

### [`of_symbol_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L143)

| Field | Meaning |
| --- | --- |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L145) | Venue or exchange identifier. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L147) | Venue-native symbol identifier. |
| [`depth_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L149) | Requested level-2 depth for subscriptions. |

### [`of_trade_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L154)

| Field | Meaning |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L156) | Trade symbol descriptor. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L158) | Trade price in integer units. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L160) | Trade quantity. |
| [`aggressor_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L162) | Aggressor side (`0=Bid`, `1=Ask`). |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L164) | Venue sequence number. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L166) | Exchange timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L168) | Local receive timestamp in nanoseconds. |

### [`of_book_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L173)

| Field | Meaning |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L175) | Book update symbol descriptor. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L177) | Book side (`0=Bid`, `1=Ask`). |
| [`level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L179) | Price level index from top of book. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L181) | Level price in integer units. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L183) | Level quantity. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L185) | Mutation action (`0=Upsert`, `1=Delete`). |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L187) | Venue sequence number. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L189) | Exchange timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L191) | Local receive timestamp in nanoseconds. |

### [`of_external_feed_policy_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L196)

| Field | Meaning |
| --- | --- |
| [`stale_after_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L198) | Stale threshold in milliseconds. |
| [`enforce_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L200) | Non-zero enables sequence checks. |

### [`of_execution_route_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L229)

| Field | Meaning |
| --- | --- |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L231) | Route identifier. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L233) | Account identifier. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L235) | Venue identifier. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L237) | Instrument identifier. |
| [`enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L239) | Non-zero enables the route. |
| [`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L241) | Non-zero enables the kill switch. |
| [`max_order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L243) | Maximum order quantity; zero disables. |
| [`max_order_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L245) | Maximum order notional; zero disables. |
| [`max_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L247) | Maximum open orders; zero disables. |
| [`max_open_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L249) | Maximum open notional; zero disables. |
| [`price_band_ticks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L251) | Maximum price distance from reference, in ticks; zero disables. |

### [`of_execution_order_request_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L256)

| Field | Meaning |
| --- | --- |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L258) | Client order id. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L260) | Account id. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L262) | Route id. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L264) | Strategy id. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L266) | Venue id. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L268) | Instrument id. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L270) | Side (`1=Buy`, `2=Sell`). |
| [`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L272) | Order type (`1=Market`, `2=Limit`, `3=Stop`, `4=StopLimit`). |
| [`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L274) | Time-in-force (`1=Day`, `2=Gtc`, `3=Ioc`, `4=Fok`, `5=Gtd`). |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L276) | Quantity in integer-normalized units. |
| [`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L278) | Limit price in integer-normalized units, or zero. |
| [`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L280) | Stop price in integer-normalized units, or zero. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L282) | Exchange timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L284) | Local receive/create timestamp in nanoseconds. |

### [`of_execution_cancel_request_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L289)

| Field | Meaning |
| --- | --- |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L291) | Client id for the cancel request. |
| [`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L293) | Last accepted client order id. |
| [`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L295) | Venue order id, if known. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L297) | Account id. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L299) | Route id. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L301) | Venue id. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L303) | Instrument id. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L305) | Local receive/create timestamp in nanoseconds. |

### [`of_execution_amend_request_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L310)

| Field | Meaning |
| --- | --- |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L312) | Client id for the replacement request. |
| [`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L314) | Last accepted client order id. |
| [`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L316) | Venue order id, if known. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L318) | Account id. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L320) | Route id. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L322) | Venue id. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L324) | Instrument id. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L326) | Replacement quantity. |
| [`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L328) | Replacement limit price. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L330) | Local receive/create timestamp in nanoseconds. |

### [`of_execution_event_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L336)

| Field | Meaning |
| --- | --- |
| [`exec_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L338) | Execution type. |
| [`order_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L340) | Current order status. |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L342) | Client order id. |
| [`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L344) | Original client order id. |
| [`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L346) | Venue order id. |
| [`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L348) | Execution id. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L350) | Account id. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L352) | Route id. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L354) | Venue id. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L356) | Instrument id. |
| [`last_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L358) | Last fill quantity. |
| [`last_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L360) | Last fill price. |
| [`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L362) | Cumulative quantity. |
| [`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L364) | Leaves quantity. |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L366) | Average price. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L368) | Exchange timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L370) | Local receive timestamp in nanoseconds. |
| [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L372) | Structured reason code. |
| [`text`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L374) | Bounded diagnostic text. |

### [`of_execution_order_state_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L380)

| Field | Meaning |
| --- | --- |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L382) | Client order id. |
| [`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L384) | Venue order id. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L386) | Account id. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L388) | Route id. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L390) | Venue id. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L392) | Instrument id. |
| [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L394) | Order status. |
| [`order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L396) | Original order quantity. |
| [`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L398) | Cumulative quantity. |
| [`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L400) | Leaves quantity. |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L402) | Average price. |
| [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L404) | Last update timestamp in nanoseconds. |

### [`of_execution_health_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L410)

| Field | Meaning |
| --- | --- |
| [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L412) | Non-zero when connected. |
| [`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L414) | Non-zero when degraded. |
| [`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L416) | Monotonic health sequence. |

### [`of_execution_metrics_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L422)

| Field | Meaning |
| --- | --- |
| [`submitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L424) | Submitted orders accepted locally. |
| [`cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L426) | Cancel commands accepted locally. |
| [`amended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L428) | Amend commands accepted locally. |
| [`events_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L430) | Events applied. |
| [`risk_rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L432) | Risk rejections. |
| [`adapter_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L434) | Adapter errors. |
| [`recovered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L436) | Recovery events applied. |

### [`of_execution_wal_integrity_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L443)

| Field | Meaning |
| --- | --- |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L445) | Number of valid WAL frames decoded before the first fatal frame error. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L447) | Number of encoded bytes consumed by valid records. |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L449) | First decoded WAL sequence, valid when `has_first_sequence != 0`. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L451) | Last decoded WAL sequence, valid when `has_last_sequence != 0`. |
| [`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L453) | Number of checksum failures encountered. |
| [`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L455) | Number of strict sequence failures encountered. |
| [`has_first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L457) | Non-zero when `first_sequence` is meaningful. |
| [`has_last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L459) | Non-zero when `last_sequence` is meaningful. |
| [`truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L461) | Non-zero when the input ended with a partial frame. |
| [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L463) | Non-zero when all bytes decoded cleanly. |

### [`of_execution_segmented_wal_integrity_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L470)

| Field | Meaning |
| --- | --- |
| [`segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L472) | Number of segment files inspected. |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L474) | Number of valid WAL frames decoded before the first fatal frame error. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L476) | Number of encoded bytes consumed by valid records. |
| [`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L478) | First decoded WAL sequence, valid when `has_first_sequence != 0`. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L480) | Last decoded WAL sequence, valid when `has_last_sequence != 0`. |
| [`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L482) | Number of checksum failures encountered. |
| [`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L484) | Number of strict sequence failures encountered. |
| [`has_first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L486) | Non-zero when `first_sequence` is meaningful. |
| [`has_last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L488) | Non-zero when `last_sequence` is meaningful. |
| [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L490) | Non-zero when all inspected segments decoded cleanly. |

### [`of_execution_checkpoint_store_integrity_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L497)

| Field | Meaning |
| --- | --- |
| [`checkpoint_files`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L499) | Number of checkpoint files discovered. |
| [`valid_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L501) | Number of checkpoint files decoded and checksum-validated. |
| [`invalid_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L503) | Number of checkpoint files that failed validation. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L505) | Total bytes across discovered checkpoint files. |
| [`latest_checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L507) | Latest valid checkpoint id, meaningful when `has_latest != 0`. |
| [`latest_last_applied_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L509) | Last WAL sequence covered by the latest valid checkpoint. |
| [`latest_created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L511) | Creation timestamp for the latest valid checkpoint. |
| [`has_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L513) | Non-zero when latest checkpoint fields are meaningful. |
| [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L515) | Non-zero when all discovered checkpoints decoded cleanly. |

### [`of_execution_recovery_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L521)

| Field | Meaning |
| --- | --- |
| [`wal_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L523) | Existing segmented execution WAL root. |
| [`checkpoint_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L526) | Existing checkpoint root, or null/empty when checkpoint-free replay is allowed. |
| [`require_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L528) | Non-zero requires a valid checkpoint before replay. |

### [`of_execution_concurrent_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L534)

| Field | Meaning |
| --- | --- |
| [`command_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L536) | Bounded command queue capacity. |
| [`report_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L538) | Bounded report queue capacity. |
| [`event_buffer_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L540) | Per-command event buffer capacity. |

### [`of_execution_command_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L546)

| Field | Meaning |
| --- | --- |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L548) | Monotonic command sequence. |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L550) | Command kind. |
| [`result_code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L552) | Result code for the command. |
| [`event_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L554) | Number of events copied to the caller event array. |

### [`of_execution_twap_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L560)

| Field | Meaning |
| --- | --- |
| [`parent_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L562) | Parent order identifier. |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L564) | Trading account identifier. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L566) | Default execution route identifier. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L568) | Strategy attribution identifier. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L570) | Venue identifier. |
| [`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L572) | Instrument identifier. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L574) | Canonical execution side. |
| [`order_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L576) | Canonical order type. |
| [`time_in_force`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L578) | Canonical time in force. |
| [`total_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L580) | Total parent quantity. |
| [`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L582) | Child limit price, or zero where not applicable. |
| [`stop_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L584) | Child stop price, or zero where not applicable. |
| [`start_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L586) | Parent schedule start in nanoseconds. |
| [`end_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L588) | Parent schedule end in nanoseconds. |
| [`min_clip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L590) | Minimum child clip. |
| [`max_clip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L592) | Maximum child clip. |
| [`participation_cap_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L594) | Optional participation cap in basis points. |
| [`slice_interval_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L596) | TWAP slice interval in nanoseconds. |

### [`of_execution_algo_progress_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L642)

| Field | Meaning |
| --- | --- |
| [`target_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L644) | Parent target quantity. |
| [`released_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L646) | Quantity committed as submitted child orders. |
| [`completed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L648) | Quantity filled by child orders. |
| [`open_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L650) | Estimated currently open child quantity. |
| [`rejected_children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L652) | Rejected terminal child count. |
| [`terminal_children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L654) | All terminal child count. |
| [`has_pending_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L656) | Non-zero when a planned child awaits commit/discard. |

### [`of_signal_validation_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L680)

| Field | Meaning |
| --- | --- |
| [`markout_horizon_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L682) | Number of future events used for each markout label. |
| [`flat_price_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L684) | Absolute price change at or below which a markout is flat. |
| [`min_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L686) | Minimum directional confidence in basis points. |
| [`store_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L688) | Non-zero retains per-event samples in the returned JSON. |
| [`check_monotonic_timestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L690) | Non-zero checks exchange timestamps for monotonic ordering. |

### [`of_signal_validation_event_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L696)

| Field | Meaning |
| --- | --- |
| [`delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L698) | Session delta. |
| [`cumulative_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L700) | Cumulative session delta. |
| [`buy_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L702) | Total buy-side volume. |
| [`sell_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L704) | Total sell-side volume. |
| [`last_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L706) | Last traded price. |
| [`point_of_control`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L708) | Session point of control. |
| [`value_area_low`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L710) | Session value-area low. |
| [`value_area_high`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L712) | Session value-area high. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L714) | Exchange timestamp in nanoseconds. |
| [`has_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L716) | Non-zero when `ts_exchange_ns` is present. |

### [`of_event_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L750)

| Field | Meaning |
| --- | --- |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L752) | Exchange timestamp in nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L754) | Local receive timestamp in nanoseconds. |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L756) | Stream/event kind value. |
| [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L758) | Pointer to UTF-8 payload bytes. |
| [`payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L760) | Payload byte length. |
| [`schema_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L762) | Payload schema identifier. |
| [`quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/support/types.rs#L764) | Quality flags bitset associated with this event. |
