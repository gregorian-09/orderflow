# Python Runtime API

The Python package exports a typed wrapper over `of_ffi_c` through
[`orderflow`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/__init__.py#L1). Its public
runtime facade is [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1558): it
loads the shared library, owns one native engine handle, converts values to
ctypes structs, and turns native JSON snapshots into Python dictionaries.
Install a matching native library or pass its path as `library_path`; the
loader and generated function signatures are internal implementation details.

## Configuration and identifiers

[`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L503) is immutable and
contains [`instance_id`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L506),
[`config_path`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L507),
[`log_level`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L508),
[`enable_persistence`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L509),
[`audit_max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L510),
[`audit_max_files`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L511),
[`audit_redact_tokens_csv`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L512),
[`data_retention_max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L513), and
[`data_retention_max_age_secs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L514).
An empty
config path uses native defaults. [`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L494)
holds [`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L497),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L498), and optional
[`depth_levels`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L499). Symbol strings
are identifiers, not price/quantity formatting rules.

[`StreamKind`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L63),
[`Side`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L75),
[`BookAction`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L82), and
[`DataQualityFlags`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L89) expose the
integer constants mirrored by the C header. Use these names when choosing a
subscription stream, book side/action, or quality bit. These are constant
containers, not Python `Enum` classes.

## Lifecycle and event delivery

Construct an [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1558) with
[`__init__`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1570), then call
[`start`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1623). The context-manager
[`__enter__`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1603) returns the same
engine; [`__exit__`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1608) closes it.
[`stop`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1630) stops runtime processing;
[`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1680) releases the native
handle and is safe to use for final cleanup. Read native compatibility/build
identity with [`api_version`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1613)
and [`build_info`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1618).

Subscribe using [`subscribe`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1691)
with a [`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L494), selected
[`StreamKind`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L63), and optional
callback. Callbacks receive decoded event dictionaries and execute during
native callback dispatch; keep callback work short and move blocking work to a
host queue. Retain the subscription until
[`unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1724). The context
manager does not start the engine automatically.

## Ingest and supervision

[`poll_once`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1718) polls the configured
adapter once and dispatches pending events. For host-owned feeds, use
[`ingest_trade`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1777) and
[`ingest_book`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1806). Their prices,
quantities, timestamps, side, action, and sequence values follow the native
struct contract and host-selected integer scales; no float conversion is
performed by the wrapper.

Set feed policy using [`ExternalFeedPolicy`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L518)
with [`stale_after_ms`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L521) and
[`enforce_sequence`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L522), then apply it
with [`configure_external_feed`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1738).
The host reports reconnect transitions through
[`set_external_reconnecting`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1748)
and triggers stale evaluation with
[`external_health_tick`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1756).
These calls do not connect or reconnect a provider. Reset one symbol's
accumulated session context through
[`reset_symbol_session`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1731).

Optional normalized WAL persistence is configured with
[`MarketDataWalConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L526), including
[`root_path`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L529),
[`max_segment_bytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L530),
[`max_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L531),
[`sync_policy`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L532),
[`sync_every_records`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L533),
[`sync_manifest`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L534),
[`queue_capacity`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L535),
[`max_queued_payload_bytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L536),
[`failure_action`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L537), and
[`writer_thread_name`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L538).
Apply it with [`configure_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1637),
then use [`flush_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1664)
for a durability barrier and
[`shutdown_market_data_wal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1672)
before final engine close when orderly persistence shutdown is required.

## Snapshots and diagnostics

All query methods require a live handle and return Python dictionaries decoded
from native JSON. Core queries are
[`book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1839),
[`book_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1843),
[`analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2001),
[`derived_analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2005),
[`session_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2009),
[`interval_candle_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2013),
[`signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2021), and
[`bar_series`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2025). The bar query
depends on a native `tickbar` build and configured per-symbol aggregation;
[`set_tickbar_interval`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1762)
configures future accumulators.

Book/market calculators include
[`weighted_average_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1847),
[`depth_slope`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1859),
[`mid_price`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1870),
[`effective_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1874),
[`half_spread_cost_bps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1878),
[`realised_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1886), and
[`book_event_analytics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1894).
Specialized queries include [`resiliency_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1902),
[`vpin_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1906),
[`kyle_lambda_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1910),
[`amihud_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1914),
[`cvd_enhancement_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1918),
[`pattern_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1922),
[`volatility_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1926),
[`noise_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1930),
[`hasbrouck_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1934),
[`almgren_chriss_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1938),
[`spread_decomp_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1942),
[`acd_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1946),
[`regime_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1950),
[`kinetic_energy_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1954),
[`dark_pool_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1958),
[`options_flow_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1962),
[`futures_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1966),
[`vol_signature_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1970),
[`agent_type_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1974),
[`dark_lit_correlation_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1978),
[`institutional_flow_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1982),
[`oi_analysis_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1986),
and [`lob_features`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1990). Each corresponds to a separate
native query and preserves that calculator's configured semantics.

Operational inventory and observability methods include
[`metrics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2033),
[`market_data_persistence_health`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2046),
[`adapter_inventory`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2057),
[`adapter_status`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2072),
[`signal_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2083),
[`signal_explanation`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2092),
and [`signal_metrics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2104).
They return observations or metadata; a listed adapter/profile is not proof of
venue certification.

Module-level metadata and offline validation helpers are
[`adapter_inventory`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L211),
[`available_adapters`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L221),
[`wire_profile_inventory`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L228),
[`wire_profile`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L244),
[`signal_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L269),
[`validate_signal_config`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L408), and
[`validate_signal_replay`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L427).
They inspect the native build/profile registry or run built-in signal checks
without creating a live engine. The structured reports are JSON-backed;
validation is not a guarantee that a signal is profitable or suitable for live
trading.

## Example

```python
from orderflow import Engine, EngineConfig, StreamKind, Symbol

with Engine(EngineConfig(instance_id="research")) as engine:
    engine.start()
    symbol = Symbol("CME", "ESM6", depth_levels=10)
    engine.subscribe(symbol, StreamKind.ANALYTICS)
    engine.poll_once()
    snapshot = engine.analytics_snapshot(symbol)
    print(snapshot)
```

The wrapper owns the native handle, not an externally supplied adapter
connection. For order commands and their distinct ownership/lifecycle, see
[Python Execution API](python-execution.md); for the binary boundary, see
[C ABI Runtime and Market Data](c-abi-runtime.md).
