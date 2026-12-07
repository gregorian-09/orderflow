# Orderflow Python Binding (`orderflow-gregorian09`)

[![PyPI version](https://img.shields.io/pypi/v/orderflow-gregorian09.svg)](https://pypi.org/project/orderflow-gregorian09/)
[![Python versions](https://img.shields.io/pypi/pyversions/orderflow-gregorian09.svg)](https://pypi.org/project/orderflow-gregorian09/)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

Production-focused Python API for the Orderflow runtime.  
This package wraps the stable `of_ffi_c` ABI via `ctypes` and provides a typed,
high-level interface for lifecycle management, subscriptions, snapshots, and
external feed ingestion.
The package includes a PEP 561 `py.typed` marker so type checkers can consume
the inline annotations shipped with the binding.

The binding also exposes an additive execution API through [`ExecutionEngine`](orderflow/api.py#L1171).
Execution uses a separate native handle from analytics and returns typed
execution events rather than JSON on the order path.

The README is intentionally API-complete so the PyPI page can be used as a
single reference, similar to high-signal package pages such as TA-Lib and
FastAPI.

## What's New in 0.6.1

Version 0.6.1 refreshes the package reference for the coordinated Orderflow
release. It contains no Python API or runtime behavior changes. The compatible
native `of_ffi_c` library remains at version `0.6.0`. See the repository
[release notes](../../RELEASE_NOTES.md) for the package matrix and publication
status.

## What's New in 0.6.0

Version 0.6.0 adds exact wire-profile discovery through the module-level
[`wire_profile_inventory()`](orderflow/api.py#L228) and [`wire_profile(profile_id)`](orderflow/api.py#L244) functions. These
queries report compiled availability and evidence without opening an engine or
claiming live connectivity or provider certification. The Python package and
matching native `of_ffi_c` artifact are version `0.6.0`. See the repository
[release notes](../../RELEASE_NOTES.md) for publication status and compatibility
details.

The exact descriptor lookup accepts a case-sensitive profile id and returns
`None` for unknown ids. Non-string ids raise `TypeError`; empty ids, embedded
NUL, and invalid Unicode raise `ValueError` before library loading. The JSON
envelopes expose profile specifications, supported messages, sequence and
timestamp metadata, evidence, limitations, and conservative capabilities.
Disabled profiles remain visible with `compiled=False`. Compiled availability
describes protocol components; the existing adapter inventory and provider
configuration path remain unchanged. These queries open no engine or live
connection and do not claim provider certification.

```python
from orderflow import wire_profile_inventory, wire_profile

inventory = wire_profile_inventory(library_path="target/debug/libof_ffi_c.so")
profile = wire_profile(
    "cme-mdp3-channel310-mbp-template46",
    library_path="target/debug/libof_ffi_c.so",
)
assert inventory["schema_version"] == 1
assert profile["provider_id"] == "cme"
```

## 0.5.0 Release Highlights (previous release)

`0.5.0` keeps the existing Python market-data and execution APIs intact while
adding production persistence lifecycle, typed adapter diagnostics,
config-driven signal replay validation, and deterministic TWAP parent control.

Highlights:

- additive simulated execution APIs: [`ExecutionEngine`](orderflow/api.py#L1171),
  [`ConcurrentExecutionEngine`](orderflow/api.py#L1446), [`OrderRequest`](orderflow/api.py#L566), [`CancelRequest`](orderflow/api.py#L586), [`AmendRequest`](orderflow/api.py#L600),
  [`RiskLimits`](orderflow/api.py#L542), [`RouteConfig`](orderflow/api.py#L554), and execution event dataclasses
- multi-route execution construction for multi-symbol order flow
- bounded concurrent execution worker for many producers and one deterministic
  native order-state owner
- typed execution events and command reports instead of JSON on the order path
- route/account/symbol-scoped risk checks before adapter routing
- offline WAL and checkpoint-store diagnostics for recovery checks without
  opening an execution engine
- adapter inventory/status helpers for provider capability discovery before
  connecting a feed
- signal descriptor discovery through [`signal_descriptors()`](orderflow/api.py#L269) and
  [`Engine.signal_descriptors()`](orderflow/api.py#L2083) for dashboard/configuration inventory
- signal explanation discovery through [`Engine.signal_explanation(symbol)`](orderflow/api.py#L2092) for
  audit and dashboard diagnostics
- signal metrics through [`Engine.signal_metrics()`](orderflow/api.py#L2104) for state counts,
  confidence, quality, and explanation coverage diagnostics
- offline config-driven signal validation through [`SignalConfig`](orderflow/api.py#L288),
  [`validate_signal_config()`](orderflow/api.py#L408), and [`validate_signal_replay()`](orderflow/api.py#L427) with parsed reports,
  retained samples, and replay-order warnings
- manifest/header-driven low-level `ctypes` signature generation with CI drift
  checks, while typed high-level wrappers remain manually designed
- analytics-to-execution examples in this README and the [signal evaluation](../../docs/guides/evaluate-a-signal.md) and [order submission](../../docs/guides/submit-and-reconcile-an-order.md) guides
- continued PEP 561 `py.typed` support and bundled native library lookup

Version policy:

- Python package: `0.6.1` (coordinated release version)
- compatible native `of_ffi_c` library/header: `0.6.0`
- `of_execution 0.2.1`, `of_execution_core 0.2.1`, and their independently
  versioned execution companions behind the native ABI (`of_execution_algos`
  is `0.1.1`, `of_execution_adapters` is `0.2.1`, and `of_fix` is `0.1.1`)

Install the Python package with a native runtime that provides the required C
ABI and symbols; the `0.6.1` Python package is compatible with the `0.6.0`
native library. Execution users should pin `of_execution_core` and
`of_execution` to compatible `0.2.x` versions, and use matching `0.1.x`
algorithm/adapter companion releases when they build custom native providers.

### Execution quick start

```python
from orderflow import (
    ConcurrentExecutionEngine, ExecutionEngine, ExecutionOrderType, ExecutionSide, ExecutionTimeInForce,
    OrderRequest, RiskLimits, RouteConfig,
)

limits = RiskLimits(False, 100, 1_000_000, 10, 10_000_000, 0)
routes = [
    RouteConfig("SIM", "ACC", "SIM", "ES", True, limits),
    RouteConfig("SIM", "ACC", "SIM", "NQ", True, limits),
]

with ExecutionEngine(routes) as execution:
    events = execution.submit_order(OrderRequest(
        "C1", "ACC", "SIM", "STRAT", "SIM", "ES",
        ExecutionSide.BUY, ExecutionOrderType.LIMIT, ExecutionTimeInForce.DAY,
        10, 5000,
    ))
```

Deterministic TWAP planning remains separate from OMS submission:

```python
from orderflow import TwapConfig, TwapExecutionAlgo

config = TwapConfig(
    "parent-1", "ACC", "SIM", "TWAP", "SIM", "ES",
    ExecutionSide.BUY, ExecutionOrderType.LIMIT, ExecutionTimeInForce.DAY,
    100, 5000, 1_000, 11_000, 10, 25, 2_000,
)
with ExecutionEngine(routes) as execution, TwapExecutionAlgo(config) as twap:
    child = twap.plan(1_000, "child-1", "order-1", 1_001)
    if child is not None:
        events = execution.submit_order(child.request)
        twap.commit_pending()
        for event in events:
            twap.record_execution(event.last_qty, event.leaves_qty, event.order_status)
```

[`TwapExecutionAlgo.plan(...)`](orderflow/api.py#L1057) is retry-stable while a
child is pending. Call [`commit_pending()`](orderflow/api.py#L1100) only after
OMS submission succeeds, or [`discard_pending()`](orderflow/api.py#L1108) when
submission did not occur. Apply fills and status updates through
[`record_execution(...)`](orderflow/api.py#L1116). The planner itself cannot
bypass OMS risk, journaling, or adapters.

[`ExecutionEngine(route)`](orderflow/api.py#L1171) remains supported for
single-symbol integrations. When you pass a route list, native risk accounting
is scoped per route/account/symbol.

Use [`ConcurrentExecutionEngine(routes)`](orderflow/api.py#L1446) when multiple producer threads need to
queue commands into one deterministic native worker. Command methods return a
sequence number; [`try_recv_report()`](orderflow/api.py#L1537) returns completed command reports without
blocking. The method is declared at [`ConcurrentExecutionEngine.try_recv_report()`](orderflow/api.py#L1537).

### Binding manifest policy

Low-level native symbols are tracked in `bindings/api_manifest.toml`. The
manifest controls membership, ordering, ownership metadata, and exposure. The
validated `orderflow.h` supplies exact parameter and return types to
`tools/generate_binding_signatures.py`, which commits
`orderflow/_generated_signatures.py`. `orderflow/_ffi.py` defines structure
layouts and library loading, then delegates function registration to that
generated private module. CI runs the generator with `--check` and compiles the
result.

Do not edit `_generated_signatures.py` directly. After an additive C ABI change,
update the header and manifest, run:

```bash
python3 tools/check_api_manifest.py
python3 tools/generate_binding_signatures.py
python3 tools/test_generate_binding_signatures.py
python3 tools/check_binding_parity.py
```

Generation does not replace the hand-written [`Engine`](orderflow/api.py#L1558), [`ExecutionEngine`](orderflow/api.py#L1171), and
[`ConcurrentExecutionEngine`](orderflow/api.py#L1446) wrappers. Context managers, dataclasses, typed
requests/events, automatic buffers, exceptions, and Python naming remain manual
because they express user-facing ownership and ergonomics rather than C types.

### Signal descriptor discovery

```python
from orderflow import signal_descriptors

inventory = signal_descriptors()
for descriptor in inventory.get("signals", []):
    print(descriptor["id"], descriptor["required_inputs"], descriptor["output_semantics"])
```

The descriptor inventory is read-only metadata. It helps dashboards and config
tools list built-in signals, required inputs, warmup, parameters, and output
semantics without constructing a live strategy or submitting orders.

After a signal has evaluated for a symbol,
[`Engine.signal_explanation(symbol)`](orderflow/api.py#L2092) returns the latest
explanation payload with reason code, observed inputs,
thresholds, and confidence contributors. This is a diagnostics surface; order
submission decisions should still flow through explicit strategy/risk/OMS code.

[`Engine.signal_metrics()`](orderflow/api.py#L2104) returns a compact runtime summary of the current
signal cache: state counts, directional count, average confidence, quality
flagged signals, and explanation coverage.

### Config-driven replay validation

Use the offline facade to validate a built-in signal without creating a live
engine. Parameters are checked against the selected descriptor before native
construction. Each observation is evaluated before its future markout is read,
and optional exchange timestamps are checked for backward movement.

| Type | Contract fields |
|---|---|
| [`SignalConfigParameter`](orderflow/api.py#L280) | [`name`](orderflow/api.py#L283), [`value`](orderflow/api.py#L284) |
| [`SignalConfig`](orderflow/api.py#L288) | [`signal_id`](orderflow/api.py#L291), [`parameters`](orderflow/api.py#L292) |
| [`SignalValidationConfig`](orderflow/api.py#L296) | [`markout_horizon_events`](orderflow/api.py#L299), [`flat_price_threshold`](orderflow/api.py#L300), [`min_confidence_bps`](orderflow/api.py#L301), [`store_samples`](orderflow/api.py#L302), [`check_monotonic_timestamps`](orderflow/api.py#L303) |
| [`SignalValidationEvent`](orderflow/api.py#L307) | [`delta`](orderflow/api.py#L310), [`cumulative_delta`](orderflow/api.py#L311), [`buy_volume`](orderflow/api.py#L312), [`sell_volume`](orderflow/api.py#L313), [`last_price`](orderflow/api.py#L314), [`point_of_control`](orderflow/api.py#L315), [`value_area_low`](orderflow/api.py#L316), [`value_area_high`](orderflow/api.py#L317), [`ts_exchange_ns`](orderflow/api.py#L318) |
| [`SignalValidationReport`](orderflow/api.py#L322) | [`module_id`](orderflow/api.py#L325), [`config`](orderflow/api.py#L326), [`evaluated_events`](orderflow/api.py#L327), [`labeled_events`](orderflow/api.py#L328), [`directional_accuracy_bps`](orderflow/api.py#L339), [`label_coverage_bps`](orderflow/api.py#L340), [`samples`](orderflow/api.py#L341), [`warnings`](orderflow/api.py#L342), [`raw`](orderflow/api.py#L343), [`from_dict(...)`](orderflow/api.py#L346) |

```python
from orderflow import (
    SignalConfig,
    SignalConfigParameter,
    SignalValidationConfig,
    SignalValidationEvent,
    validate_signal_config,
    validate_signal_replay,
)

signal = SignalConfig(
    "delta_momentum_v1",
    (SignalConfigParameter("threshold", 10),),
)

config_result = validate_signal_config(signal)
if not config_result["valid"]:
    raise ValueError(config_result["error"])

events = [
    SignalValidationEvent(delta=20, last_price=100, ts_exchange_ns=1),
    SignalValidationEvent(delta=-20, last_price=90, ts_exchange_ns=2),
    SignalValidationEvent(delta=-20, last_price=80, ts_exchange_ns=3),
]
report = validate_signal_replay(
    signal,
    events,
    SignalValidationConfig(
        markout_horizon_events=1,
        flat_price_threshold=0,
        min_confidence_bps=0,
        store_samples=True,
        check_monotonic_timestamps=True,
    ),
)

print(report.directional_accuracy_bps, report.label_coverage_bps)
for sample in report.samples:
    print(sample["event_index"], sample["predicted_direction"], sample["correct"])
for warning in report.warnings:
    print(warning["code"])
```

[`SignalValidationReport.raw`](orderflow/api.py#L343) retains the full schema-versioned native document.
An invalid registry id, duplicate/unknown parameter, type mismatch, or
descriptor range violation raises [`OrderflowArgError`](orderflow/api.py#L158) from
[`validate_signal_replay`](orderflow/api.py#L427); use [`validate_signal_config`](orderflow/api.py#L408) first when a UI or config
service needs a non-throwing validation result. This path is for research,
replay review, and CI. It does not alter live [`Engine`](orderflow/api.py#L1558) signal state or send OMS
orders.

## Architecture

The [workspace and crate responsibilities](../../docs/architecture/workspace-and-crate-responsibilities.md)
page explains where the Python binding sits in the runtime, and the
[market-data processing path](../../docs/architecture/market-data-processing-path.md)
traces the data flow it exposes.

## Installation

```bash
pip install orderflow-gregorian09
```

### Python support

- Python 3.10+

### Native runtime requirement

The Python package is a wrapper. A compatible `libof_ffi_c` shared library must
be available at runtime. Binary wheels can bundle this library under
`orderflow/native/`; source installs can still use an externally-built runtime.

Library resolution order:

1. `library_path=` passed to [`Engine(...)`](orderflow/api.py#L1558)
2. `ORDERFLOW_LIBRARY_PATH` environment variable
3. bundled wheel library (`orderflow/native/libof_ffi_c.*`)
4. default local debug path (`target/debug/libof_ffi_c.*`)

```bash
export ORDERFLOW_LIBRARY_PATH=/absolute/path/to/libof_ffi_c.so
```

## Quick Start

```python
from orderflow import DataQualityFlags, Engine, EngineConfig, Symbol, StreamKind

with Engine(EngineConfig(instance_id="py-client")) as eng:
    sym = Symbol("CME", "ESM6", depth_levels=10)
    eng.subscribe(sym, StreamKind.ANALYTICS)
    eng.poll_once(DataQualityFlags.NONE)
    print("api_version", eng.api_version)
    print("build_info", eng.build_info)
    print("analytics", eng.analytics_snapshot(sym))
    print("derived", eng.derived_analytics_snapshot(sym))
    print("signal", eng.signal_snapshot(sym))
    print("metrics", eng.metrics())
```

### Production normalized market-data WAL

```python
from orderflow import (
    Engine,
    EngineConfig,
    MarketDataPersistenceFailureAction,
    MarketDataWalConfig,
    MarketDataWalSyncPolicy,
)

eng = Engine(EngineConfig(instance_id="capture"))
eng.configure_market_data_wal(MarketDataWalConfig(
    root_path="data/normalized-wal",
    queue_capacity=8192,
    max_queued_payload_bytes=128 * 1024 * 1024,
    sync_policy=MarketDataWalSyncPolicy.EVERY_RECORDS,
    sync_every_records=1000,
    failure_action=MarketDataPersistenceFailureAction.STOP_TRADING,
))
eng.start()
try:
    # subscribe/poll or configure external ingest here
    print(eng.market_data_persistence_health())
    eng.flush_market_data_wal()  # blocking control-plane barrier
finally:
    eng.stop()
    eng.shutdown_market_data_wal()
    eng.close()
```

Event admission is bounded and nonblocking; native worker-side encoding keeps
filesystem work and JSON formatting off the calling thread. Flush and shutdown
block and belong on a control-plane thread. The health payload exposes queue
depth and high-water marks, event-time backlog, rejected/abandoned records,
write/sync failures, and last written/durable sequence.

## Complete End-To-End Example

This example uses deterministic external ingest and simulated execution. It is
safe for documentation, CI smoke tests, and first user experiments because it
does not connect to a broker.

```python
from orderflow import (
    BookAction,
    DataQualityFlags,
    Engine,
    EngineConfig,
    ExecutionEngine,
    ExecutionOrderType,
    ExecutionSide,
    ExecutionTimeInForce,
    ExternalFeedPolicy,
    OrderRequest,
    RiskLimits,
    RouteConfig,
    Side,
    StreamKind,
    Symbol,
)


def signal_allows_long(analytics: dict, signal: dict) -> bool:
    quality = int(analytics.get("quality_flags", 0))
    delta = int(analytics.get("delta", 0))
    cumulative_delta = float(analytics.get("cumulative_delta", 0.0))
    confidence = float(signal.get("confidence", 0.0))
    return (
        quality == DataQualityFlags.NONE
        and delta > 0
        and cumulative_delta > 0.0
        and confidence >= 0.50
    )


sym = Symbol("SIM", "ES", 10)
limits = RiskLimits(False, 5, 1_000_000, 1, 1_000_000, 0)
routes = [RouteConfig("SIM", "ACC", "SIM", "ES", True, limits)]

with Engine(EngineConfig(instance_id="py-end-to-end")) as market, ExecutionEngine(routes) as execution:
    market.configure_external_feed(ExternalFeedPolicy(2_000, True))
    market.subscribe(sym, StreamKind.ANALYTICS)
    market.subscribe(sym, StreamKind.SIGNALS)

    market.ingest_book(sym, Side.BID, 0, 500_000, 100, BookAction.UPSERT, sequence=1)
    market.ingest_book(sym, Side.ASK, 0, 500_025, 120, BookAction.UPSERT, sequence=2)
    market.ingest_trade(sym, 500_025, 2, Side.ASK, sequence=3)
    market.poll_once(DataQualityFlags.NONE)

    analytics = market.analytics_snapshot(sym)
    signal = market.signal_snapshot(sym)

    if signal_allows_long(analytics, signal):
        events = execution.submit_order(OrderRequest(
            "PY-0001",
            "ACC",
            "SIM",
            "DOCS",
            "SIM",
            "ES",
            ExecutionSide.BUY,
            ExecutionOrderType.LIMIT,
            ExecutionTimeInForce.DAY,
            1,
            500_025,
        ))
        print("events", events)
        print("state", execution.order_state("PY-0001"))
        print("execution metrics", execution.execution_metrics())
    else:
        print("blocked", {"analytics": analytics, "signal": signal})
```

Production applications add durable persistence, execution journaling, provider
adapter ownership, reconnect/recovery policy, and monitoring around this shape.

## Public API Reference

### Constants

#### [`StreamKind`](orderflow/api.py#L63)

| Name | Value | Meaning |
|---|---:|---|
| [`BOOK`](orderflow/api.py#L66) | 1 | Level-2 book update stream |
| [`TRADES`](orderflow/api.py#L67) | 2 | Trade print stream |
| [`ANALYTICS`](orderflow/api.py#L68) | 3 | Analytics snapshot stream |
| [`SIGNALS`](orderflow/api.py#L69) | 4 | Signal snapshot stream |
| [`HEALTH`](orderflow/api.py#L70) | 5 | Health transition stream |
| [`BOOK_SNAPSHOT`](orderflow/api.py#L71) | 6 | Materialized book snapshot stream after book changes |
| [`DERIVED_ANALYTICS`](orderflow/api.py#L72) | 7 | Derived analytics stream after trade-driven analytics changes |

#### [`Side`](orderflow/api.py#L75)

| Name | Value | Meaning |
|---|---:|---|
| [`BID`](orderflow/api.py#L78) | 0 | Bid / buy side |
| [`ASK`](orderflow/api.py#L79) | 1 | Ask / sell side |

#### [`BookAction`](orderflow/api.py#L82)

| Name | Value | Meaning |
|---|---:|---|
| [`UPSERT`](orderflow/api.py#L85) | 0 | Insert or update price level |
| [`DELETE`](orderflow/api.py#L86) | 1 | Delete price level |

#### [`DataQualityFlags`](orderflow/api.py#L89)

| Name | Value | Meaning |
|---|---:|---|
| [`NONE`](orderflow/api.py#L92) | `0` | No quality issues |
| [`STALE_FEED`](orderflow/api.py#L93) | `1 << 0` | Feed became stale |
| [`SEQUENCE_GAP`](orderflow/api.py#L94) | `1 << 1` | Sequence gap detected |
| [`CLOCK_SKEW`](orderflow/api.py#L95) | `1 << 2` | Clock skew detected |
| [`DEPTH_TRUNCATED`](orderflow/api.py#L96) | `1 << 3` | Depth truncation occurred |
| [`OUT_OF_ORDER`](orderflow/api.py#L97) | `1 << 4` | Out-of-order sequence detected |
| [`ADAPTER_DEGRADED`](orderflow/api.py#L98) | `1 << 5` | Adapter/feed degraded |

### Exceptions

| Exception | Purpose |
|---|---|
| [`OrderflowError`](orderflow/api.py#L146) | Base binding/runtime failure |
| [`OrderflowStateError`](orderflow/api.py#L152) | Invalid lifecycle/state transition |
| [`OrderflowArgError`](orderflow/api.py#L158) | Invalid argument passed to native API |
| [`OrderflowRiskError`](orderflow/api.py#L164) | Rejected execution command with the associated typed execution events |

### Data Classes

#### [`Symbol(venue: str, symbol: str, depth_levels: int = 10)`](orderflow/api.py#L494)

- venue/instrument descriptor used by subscribe/snapshot/ingest APIs.

| Field | Meaning |
|---|---|
| [`venue`](orderflow/api.py#L497) | Venue or provider identifier. |
| [`symbol`](orderflow/api.py#L498) | Instrument identifier as expected by the selected provider. |
| [`depth_levels`](orderflow/api.py#L499) | Requested book depth; defaults to ten levels. |

#### [`EngineConfig(...)`](orderflow/api.py#L503)

[`EngineConfig`](orderflow/api.py#L503) fields:

| Field | Type | Default | Notes |
|---|---|---|---|
| [`instance_id`](orderflow/api.py#L506) | `str` | `"python"` | Runtime instance id |
| [`config_path`](orderflow/api.py#L507) | `str` | `""` | Optional runtime config file path |
| [`log_level`](orderflow/api.py#L508) | `int` | `0` | Reserved log-level field |
| [`enable_persistence`](orderflow/api.py#L509) | `bool` | `False` | Enable local persistence |
| [`audit_max_bytes`](orderflow/api.py#L510) | `int` | `10*1024*1024` | Per-file audit size before rotation |
| [`audit_max_files`](orderflow/api.py#L511) | `int` | `5` | Number of rotated audit files |
| [`audit_redact_tokens_csv`](orderflow/api.py#L512) | `str` | `"secret,password,token,api_key"` | Redaction tokens |
| [`data_retention_max_bytes`](orderflow/api.py#L513) | `int` | `10*1024*1024` | Persistence retention limit |
| [`data_retention_max_age_secs`](orderflow/api.py#L514) | `int` | `7*24*60*60` | Max retention age |

#### [`ExternalFeedPolicy(stale_after_ms: int = 15000, enforce_sequence: bool = True)`](orderflow/api.py#L518)

- external ingest supervision policy for stale and sequence validation.

| Field | Meaning |
|---|---|
| [`stale_after_ms`](orderflow/api.py#L521) | Maximum accepted age before an external feed is considered stale. |
| [`enforce_sequence`](orderflow/api.py#L522) | Whether the runtime applies monotonic sequence checks to external events. |

#### [`MarketDataWalConfig`](orderflow/api.py#L526)

Configures the runtime's bounded segmented normalized market-data WAL. Zero
limits select the native default for that field.

| Field | Meaning |
|---|---|
| [`root_path`](orderflow/api.py#L529) | WAL directory. |
| [`max_segment_bytes`](orderflow/api.py#L530), [`max_payload_bytes`](orderflow/api.py#L531) | Segment rotation and maximum encoded event size. |
| [`sync_policy`](orderflow/api.py#L532), [`sync_every_records`](orderflow/api.py#L533), [`sync_manifest`](orderflow/api.py#L534) | Durability policy and synchronization cadence. |
| [`queue_capacity`](orderflow/api.py#L535), [`max_queued_payload_bytes`](orderflow/api.py#L536) | Bounds on queued event count and memory. |
| [`failure_action`](orderflow/api.py#L537) | Runtime action after a persistence failure. |
| [`writer_thread_name`](orderflow/api.py#L538) | Optional name for the writer thread. |

[`MarketDataWalSyncPolicy`](orderflow/api.py#L101) selects segment-seal,
per-record, or periodic synchronization. [`MarketDataPersistenceFailureAction`](orderflow/api.py#L110)
selects whether a WAL failure degrades operation or stops trading.

| [`MarketDataWalSyncPolicy`](orderflow/api.py#L101) value | Meaning |
|---|---|
| [`ON_SEGMENT_SEAL`](orderflow/api.py#L104) | Sync when a segment is sealed. |
| [`NEVER`](orderflow/api.py#L105) | Do not request explicit synchronization. |
| [`EVERY_RECORD`](orderflow/api.py#L106) | Sync after each record. |
| [`EVERY_RECORDS`](orderflow/api.py#L107) | Sync after the configured record count. |

| [`MarketDataPersistenceFailureAction`](orderflow/api.py#L110) value | Meaning |
|---|---|
| [`MARK_DEGRADED`](orderflow/api.py#L113) | Mark persistence degraded and continue. |
| [`STOP_MARKET_DATA`](orderflow/api.py#L114) | Stop market-data admission. |
| [`STOP_TRADING`](orderflow/api.py#L115) | Stop trading after a persistence failure. |
| [`FAIL_PROCESS`](orderflow/api.py#L116) | Request process failure. |
| [`MEMORY_ONLY`](orderflow/api.py#L117) | Continue without durable WAL admission. |

### [`Engine`](orderflow/api.py#L1558) API

#### Constructor and properties

| Signature | Description |
|---|---|
| [`Engine(config: EngineConfig, library_path: Optional[str] = None)`](orderflow/api.py#L1558) | Creates native engine handle |
| [`engine.api_version -> int`](orderflow/api.py#L1613) | Returns native ABI version |
| [`engine.build_info -> str`](orderflow/api.py#L1618) | Returns native build descriptor |

#### Lifecycle and session

| Signature | Description |
|---|---|
| [`start() -> None`](orderflow/api.py#L1623) | Starts runtime |
| [`stop() -> None`](orderflow/api.py#L1630) | Stops runtime |
| [`close() -> None`](orderflow/api.py#L1680) | Unsubscribes and destroys native handle |
| context-manager (`with Engine(...)`) | Calls [`start()`](orderflow/api.py#L1623) / [`close()`](orderflow/api.py#L1680) automatically |

#### Subscription and polling

| Signature | Description |
|---|---|
| [`subscribe(symbol, stream_kind=StreamKind.ANALYTICS, callback=None)`](orderflow/api.py#L1691) | Registers stream subscription with optional callback |
| [`unsubscribe(symbol)`](orderflow/api.py#L1724) | Unsubscribes all streams for symbol |
| [`poll_once(quality_flags=DataQualityFlags.NONE)`](orderflow/api.py#L1718) | Drains adapter/runtime once |
| [`reset_symbol_session(symbol)`](orderflow/api.py#L1731) | Resets per-symbol session/profile state |

#### Adapter discovery

| Signature | Description |
|---|---|
| [`adapter_inventory(library_path=None)`](orderflow/api.py#L211) | Returns native build adapter descriptor inventory |
| [`wire_profile_inventory(library_path=None)`](orderflow/api.py#L228) | Returns exact wire-profile inventory, including feature-disabled profiles |
| [`wire_profile(profile_id, library_path=None)`](orderflow/api.py#L244) | Returns an exact profile descriptor, or `None` when unknown |
| [`available_adapters(library_path=None)`](orderflow/api.py#L221) | Returns the inventory `adapters` list |
| [`engine.adapter_inventory()`](orderflow/api.py#L2057) | Returns adapter inventory with this engine's active provider marked |
| [`engine.adapter_status()`](orderflow/api.py#L2072) | Returns configured adapter descriptor plus current health |

Adapter inventory records include provider metadata and additive capability
flags such as `supports_backpressure`, `supports_raw_capture`,
`supports_fixture_replay`, `supports_stale_detection`, and
`supports_latency_metrics` when exposed by the native runtime.

[`engine.adapter_status()`](orderflow/api.py#L2072) also returns additive operational fields: `mode`,
`connection_state`, `endpoint_redacted`, `app_name`, `reconnect_attempt`,
`subscription_count`, sorted `subscribed_symbols`, queue depth/capacity,
drop/gap counters, stale state, raw-capture utilization, and optional activity
ages. Endpoint output contains only scheme and authority; user information,
paths, queries, and fragments are omitted. Consumers should tolerate future
additive keys and treat `null` as unavailable rather than zero.

#### External feed supervision

| Signature | Description |
|---|---|
| [`configure_external_feed(policy)`](orderflow/api.py#L1738) | Sets stale/sequence policy |
| [`set_external_reconnecting(reconnecting)`](orderflow/api.py#L1748) | Marks reconnect/degraded state |
| [`external_health_tick()`](orderflow/api.py#L1756) | Re-evaluates stale status without ingest |

#### External ingest

| Signature | Description |
|---|---|
| [`ingest_trade(symbol, price, size, aggressor_side, sequence=0, ts_exchange_ns=0, ts_recv_ns=0, quality_flags=DataQualityFlags.NONE)`](orderflow/api.py#L1777) | Injects one external trade |
| [`ingest_book(symbol, side, level, price, size, action=BookAction.UPSERT, sequence=0, ts_exchange_ns=0, ts_recv_ns=0, quality_flags=DataQualityFlags.NONE)`](orderflow/api.py#L1806) | Injects one external book update |

#### Snapshots and metrics

| Signature | Description | Return |
|---|---|---|
| [`book_snapshot(symbol)`](orderflow/api.py#L1839) | Current book snapshot | `dict[str, Any]` |
| [`analytics_snapshot(symbol)`](orderflow/api.py#L2001) | Current analytics snapshot | `dict[str, Any]` |
| [`derived_analytics_snapshot(symbol)`](orderflow/api.py#L2005) | Current derived analytics snapshot | `dict[str, Any]` |
| [`session_candle_snapshot(symbol)`](orderflow/api.py#L2009) | Current session candle snapshot | `dict[str, Any]` |
| [`interval_candle_snapshot(symbol, window_ns)`](orderflow/api.py#L2013) | Current rolling interval candle snapshot | `dict[str, Any]` |
| [`signal_snapshot(symbol)`](orderflow/api.py#L2021) | Current signal snapshot | `dict[str, Any]` |
| [`metrics()`](orderflow/api.py#L2033) | Runtime metrics | `dict[str, Any]` |
| [`market_data_persistence_health()`](orderflow/api.py#L2046) | Production WAL health/backlog | `dict[str, Any]` |

WAL lifecycle methods are [`configure_market_data_wal(config)`](orderflow/api.py#L1637),
[`flush_market_data_wal()`](orderflow/api.py#L1664), and [`shutdown_market_data_wal()`](orderflow/api.py#L1672).

[`book_snapshot(symbol)`](orderflow/api.py#L1839) returns a dictionary with:

- `venue`
- [`symbol`](orderflow/api.py#L498)
- `bids`
- `asks`
- `last_sequence`
- `ts_exchange_ns`
- `ts_recv_ns`

The Python wrapper retries automatically if the native snapshot payload is larger than the initial buffer.

#### Tick bars, signals, and derived analytics

[`Engine.set_tickbar_interval(interval_ns)`](orderflow/api.py#L1762) enables
optional fixed-interval bar aggregation. Query completed bars with
[`Engine.bar_series(symbol)`](orderflow/api.py#L2025); it returns an empty list
when aggregation is not configured for that symbol. The native library must
include the `tickbar` feature.

Signal state is available through
[`Engine.signal_snapshot(symbol)`](orderflow/api.py#L2021), while
[`Engine.signal_descriptors()`](orderflow/api.py#L2083),
[`Engine.signal_explanation(symbol)`](orderflow/api.py#L2092), and
[`Engine.signal_metrics()`](orderflow/api.py#L2104) expose read-only model
metadata and diagnostics. The module-level
[`signal_descriptors(library_path=None)`](orderflow/api.py#L269) returns the
same registry inventory without constructing an engine.

Advanced configuration uses [`OfAnalyticsConfig`](orderflow/_ffi.py#L57)
with [`Engine.set_analytics_config(config)`](orderflow/api.py#L1994).

The [`Engine`](orderflow/api.py#L1558) wrapper also exposes these focused analytics calculators:

| Question | Methods |
|---|---|
| Book quality and execution cost | [`book_analytics_snapshot`](orderflow/api.py#L1843), [`weighted_average_price`](orderflow/api.py#L1847), [`depth_slope`](orderflow/api.py#L1859), [`mid_price`](orderflow/api.py#L1870), [`effective_spread_bps`](orderflow/api.py#L1874), [`half_spread_cost_bps`](orderflow/api.py#L1878), [`realised_spread_bps`](orderflow/api.py#L1886), [`book_event_analytics`](orderflow/api.py#L1894), [`resiliency_snapshot`](orderflow/api.py#L1902) |
| Flow toxicity, impact, and patterns | [`vpin_snapshot`](orderflow/api.py#L1906), [`kyle_lambda_snapshot`](orderflow/api.py#L1910), [`amihud_snapshot`](orderflow/api.py#L1914), [`cvd_enhancement_snapshot`](orderflow/api.py#L1918), [`pattern_snapshot`](orderflow/api.py#L1922) |
| Volatility and market regime | [`volatility_snapshot`](orderflow/api.py#L1926), [`noise_snapshot`](orderflow/api.py#L1930), [`hasbrouck_snapshot`](orderflow/api.py#L1934), [`almgren_chriss_snapshot`](orderflow/api.py#L1938), [`spread_decomp_snapshot`](orderflow/api.py#L1942), [`acd_snapshot`](orderflow/api.py#L1946), [`regime_snapshot`](orderflow/api.py#L1950), [`kinetic_energy_snapshot`](orderflow/api.py#L1954) |
| Cross-market and participant flow | [`dark_pool_snapshot`](orderflow/api.py#L1958), [`options_flow_snapshot`](orderflow/api.py#L1962), [`futures_snapshot`](orderflow/api.py#L1966), [`vol_signature_snapshot`](orderflow/api.py#L1970), [`agent_type_snapshot`](orderflow/api.py#L1974), [`dark_lit_correlation_snapshot`](orderflow/api.py#L1978), [`institutional_flow_snapshot`](orderflow/api.py#L1982), [`oi_analysis_snapshot`](orderflow/api.py#L1986), [`lob_features`](orderflow/api.py#L1990) |

Each calculator returns a JSON-derived dictionary. The method names identify
the calculation; field semantics, optional native features, and feature
availability are defined by the native analytics API.

[`session_candle_snapshot(symbol)`](orderflow/api.py#L2009) returns a dictionary with:

- `open`
- `high`
- `low`
- `close`
- `trade_count`
- `first_ts_exchange_ns`
- `last_ts_exchange_ns`

[`interval_candle_snapshot(symbol, window_ns)`](orderflow/api.py#L2013) returns a dictionary with:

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

### Execution API Reference

Execution objects use typed dataclasses and separate native handles from the
analytics runtime.

#### Execution constants

| Class | Values |
|---|---|
| [`ExecutionSide`](orderflow/api.py#L120) | [`BUY`](orderflow/api.py#L123), [`SELL`](orderflow/api.py#L124) |
| [`ExecutionOrderType`](orderflow/api.py#L127) | [`MARKET`](orderflow/api.py#L130), [`LIMIT`](orderflow/api.py#L131), [`STOP`](orderflow/api.py#L132), [`STOP_LIMIT`](orderflow/api.py#L133) |
| [`ExecutionTimeInForce`](orderflow/api.py#L136) | [`DAY`](orderflow/api.py#L139), [`GTC`](orderflow/api.py#L140), [`IOC`](orderflow/api.py#L141), [`FOK`](orderflow/api.py#L142), [`GTD`](orderflow/api.py#L143) |

#### Execution dataclasses

| Dataclass | Purpose |
|---|---|
| [`RiskLimits`](orderflow/api.py#L542) | Per-route pre-trade limits: kill switch, max quantity, max notional, max open orders, max open notional, price band |
| [`RouteConfig`](orderflow/api.py#L554) | Route/account/venue/instrument binding plus [`RiskLimits`](orderflow/api.py#L542) |
| [`OrderRequest`](orderflow/api.py#L566) | New-order command |
| [`CancelRequest`](orderflow/api.py#L586) | Cancel command with new cancel id and original client id |
| [`AmendRequest`](orderflow/api.py#L600) | Cancel/replace command |
| [`ExecutionEvent`](orderflow/api.py#L616) | Typed native execution event |
| [`ExecutionOrderState`](orderflow/api.py#L641) | Current native order state for one client order id |
| [`ExecutionHealth`](orderflow/api.py#L659) | Connected/degraded/sequence health snapshot |
| [`ExecutionMetrics`](orderflow/api.py#L668) | Submitted/cancelled/amended/events/risk/adapter/recovery counters |
| [`ExecutionWalIntegrityReport`](orderflow/api.py#L681) | Offline WAL scan summary for operator diagnostics |
| [`ExecutionSegmentedWalIntegrityReport`](orderflow/api.py#L695) | Offline segmented WAL directory scan summary |
| [`ExecutionCheckpointStoreIntegrityReport`](orderflow/api.py#L709) | Offline checkpoint store scan summary |
| [`ExecutionRecoveryReplay`](orderflow/api.py#L723) | Validated WAL byte/record/sequence range consumed by recovery |
| [`ExecutionRecoveryReport`](orderflow/api.py#L733) | Bounded read-only OMS reconstruction summary and resume gates |
| [`ConcurrentExecutionConfig`](orderflow/api.py#L751) | Command/report/event-buffer capacities |
| [`ExecutionCommandReport`](orderflow/api.py#L760) | Concurrent command result, sequence, result code, and events |
| [`TwapConfig`](orderflow/api.py#L771) | Parent ticket, clip bounds, schedule, and slice interval |
| [`AlgoChildPlan`](orderflow/api.py#L795) | Owned child id, parent id, due time, and canonical [`OrderRequest`](orderflow/api.py#L566) |
| [`AlgoProgress`](orderflow/api.py#L805) | Target/released/completed/open quantities and child counters |

#### [`TwapExecutionAlgo`](orderflow/api.py#L1002)

| Signature | Description |
|---|---|
| [`TwapExecutionAlgo(config, library_path=None)`](orderflow/api.py#L1002) | Creates a validated native parent handle |
| [`plan(now_ns, child_order_id, client_order_id, ts_recv_ns)`](orderflow/api.py#L1057) | Returns [`AlgoChildPlan`](orderflow/api.py#L795) or `None` without advancing progress |
| [`commit_pending()`](orderflow/api.py#L1100) | Advances released/open quantity after successful OMS submission |
| [`discard_pending()`](orderflow/api.py#L1108) | Clears an unsubmitted child plan |
| [`record_execution(last_qty, leaves_qty, order_status)`](orderflow/api.py#L1116) | Folds canonical child execution progress |
| [`progress()`](orderflow/api.py#L1131) | Returns [`AlgoProgress`](orderflow/api.py#L805) |
| [`close()`](orderflow/api.py#L1051) | Destroys the native handle |

#### [`ExecutionEngine`](orderflow/api.py#L1171)

| Signature | Description |
|---|---|
| [`ExecutionEngine(route_or_routes, library_path=None)`](orderflow/api.py#L1171) | Creates a simulated execution engine for one route or a route list |
| [`start()`](orderflow/api.py#L1209) | Starts adapter/session |
| [`stop()`](orderflow/api.py#L1215) | Stops adapter/session |
| [`close()`](orderflow/api.py#L1221) | Destroys native execution handle |
| [`submit_order(request)`](orderflow/api.py#L1227) | Submits a new order and returns `list[ExecutionEvent]` |
| [`cancel_order(request)`](orderflow/api.py#L1239) | Cancels an order and returns `list[ExecutionEvent]` |
| [`amend_order(request)`](orderflow/api.py#L1251) | Amends an order and returns `list[ExecutionEvent]` |
| [`poll_execution()`](orderflow/api.py#L1263) | Polls execution adapter and returns `list[ExecutionEvent]` |
| [`order_state(client_order_id)`](orderflow/api.py#L1272) | Returns [`ExecutionOrderState`](orderflow/api.py#L641) |
| [`execution_health()`](orderflow/api.py#L1295) | Returns [`ExecutionHealth`](orderflow/api.py#L659) |
| [`execution_metrics()`](orderflow/api.py#L1307) | Returns [`ExecutionMetrics`](orderflow/api.py#L668) |

#### [`ConcurrentExecutionEngine`](orderflow/api.py#L1446)

| Signature | Description |
|---|---|
| [`ConcurrentExecutionEngine(routes, config=ConcurrentExecutionConfig(), library_path=None)`](orderflow/api.py#L1446) | Creates a bounded worker |
| [`submit_order(request)`](orderflow/api.py#L1484) | Queues submit and returns command sequence |
| [`cancel_order(request)`](orderflow/api.py#L1495) | Queues cancel and returns command sequence |
| [`amend_order(request)`](orderflow/api.py#L1506) | Queues amend and returns command sequence |
| [`poll_execution()`](orderflow/api.py#L1517) | Queues poll and returns command sequence |
| [`try_recv_report()`](orderflow/api.py#L1537) | Returns [`ExecutionCommandReport`](orderflow/api.py#L760) or `None` without blocking |
| [`stop()`](orderflow/api.py#L1527) | Queues worker stop and returns command sequence |

#### Top-level execution helpers

| Signature | Description |
|---|---|
| [`inspect_execution_wal(path, library_path=None)`](orderflow/api.py#L817) | Inspects a single execution WAL file without creating an execution engine |
| [`inspect_execution_segmented_wal(root, library_path=None)`](orderflow/api.py#L850) | Inspects a segmented execution WAL directory without creating an execution engine |
| [`inspect_execution_checkpoint_store(root, library_path=None)`](orderflow/api.py#L885) | Inspects an execution checkpoint store directory without creating an execution engine |
| [`inspect_execution_recovery(wal_root, checkpoint_root=None, require_checkpoint=True, library_path=None)`](orderflow/api.py#L922) | Reconstructs OMS state from existing roots without mutating them |

#### Recovery integrity diagnostics

Use [`inspect_execution_wal()`](orderflow/api.py#L817) and [`inspect_execution_segmented_wal()`](orderflow/api.py#L850) before
recovery drills, after crash restart, or in an operations health check. Both
helpers read bytes outside the order path and return counts, byte position,
optional sequence range, checksum/sequence failure counts, and validity flags.
Use the segmented helper for production rotated WAL roots.

Use [`inspect_execution_checkpoint_store()`](orderflow/api.py#L885) with the same restart workflow to
validate checkpoint files before selecting a restart point. It reports
discovered, valid, and invalid checkpoint counts, total checkpoint bytes, and
the latest valid checkpoint id, covered WAL sequence, and creation timestamp.
Corrupt checkpoint files do not raise when the root can be listed; they return a
report with `valid == False` so operators can inspect the failure and fall back
to the latest valid checkpoint. Missing or unreadable roots raise the mapped
native I/O error.

After the integrity checks, call [`inspect_execution_recovery()`](orderflow/api.py#L922) to prove that
the selected checkpoint and WAL tail can reconstruct deterministic OMS state.
The default requires a valid checkpoint. Pass `require_checkpoint=False` only
for a deliberate full-WAL replay; legacy command-only frames cannot safely
recreate missing orders and therefore fail closed. The helper performs no
writes, opens no venue session, and returns no order identifiers. A successful
report still requires venue reconciliation and keeps submissions disabled.

```python
from orderflow import (
    inspect_execution_checkpoint_store,
    inspect_execution_recovery,
    inspect_execution_segmented_wal,
    inspect_execution_wal,
)

single = inspect_execution_wal("execution-wal/wal-000000000001.ofwal")
segmented = inspect_execution_segmented_wal("execution-wal")
checkpoints = inspect_execution_checkpoint_store("execution-checkpoints")
if not single.valid or not segmented.valid or not checkpoints.valid:
    raise RuntimeError("unsafe execution recovery inputs")
if checkpoints.latest_checkpoint_id is None:
    raise RuntimeError("no valid checkpoint available")

recovery = inspect_execution_recovery(
    "execution-wal",
    checkpoint_root="execution-checkpoints",
)
if not recovery.venue_reconciliation_required or recovery.submissions_enabled:
    raise RuntimeError("invalid fail-closed recovery gates")
# Reconcile recovery.open_orders against venue/drop-copy truth before the host
# creates or resumes any live execution engine.
```

## Usage Patterns

### Poll-only flow (no callback)

```python
from orderflow import DataQualityFlags, Engine, EngineConfig, Symbol, StreamKind

with Engine(EngineConfig(instance_id="poll-only")) as eng:
    sym = Symbol("CME", "ESM6", 10)
    eng.subscribe(sym, StreamKind.ANALYTICS, callback=None)
    eng.poll_once(DataQualityFlags.NONE)
    snap = eng.analytics_snapshot(sym)
    print("delta", snap.get("delta"))
```

### Callback flow

```python
from orderflow import Engine, EngineConfig, Symbol, StreamKind

def on_analytics(ev: dict) -> None:
    print("analytics event:", ev)

with Engine(EngineConfig(instance_id="cb-flow")) as eng:
    sym = Symbol("CME", "ESM6", 10)
    eng.subscribe(sym, StreamKind.ANALYTICS, callback=on_analytics)
    eng.poll_once()
```

### External ingest + quality gating

```python
from orderflow import (
    BookAction,
    DataQualityFlags,
    Engine,
    EngineConfig,
    ExternalFeedPolicy,
    Side,
    Symbol,
    StreamKind,
)

sym = Symbol("BINANCE", "BTCUSDT", depth_levels=20)

with Engine(EngineConfig(instance_id="external-ingest")) as eng:
    eng.configure_external_feed(
        ExternalFeedPolicy(stale_after_ms=2_000, enforce_sequence=True)
    )
    eng.subscribe(sym, StreamKind.HEALTH, callback=lambda ev: print("health:", ev))

    eng.ingest_book(sym, Side.BID, 0, 62500000, 1000, BookAction.UPSERT, sequence=1)
    eng.ingest_trade(sym, 62510000, 200, Side.ASK, sequence=2)
    eng.poll_once(DataQualityFlags.NONE)
```

## Operational Notes

- callbacks fire during [`Engine.poll_once(...)`](orderflow/api.py#L1718) and
  [`Engine.ingest_trade(...)`](orderflow/api.py#L1777) or
  [`Engine.ingest_book(...)`](orderflow/api.py#L1806) calls.
- callback handlers should remain non-blocking.
- snapshot APIs decode runtime JSON and return Python `dict`.
- [`OrderflowStateError`](orderflow/api.py#L152) with the message `engine is closed`
  means [`Engine.close()`](orderflow/api.py#L1680) was already called.

## Troubleshooting

### `FileNotFoundError: Orderflow shared library not found`

- build native runtime (`cargo build -p of_ffi_c`) or provide explicit path.
- verify `ORDERFLOW_LIBRARY_PATH` points to the correct platform library.

### [`OrderflowArgError`](orderflow/api.py#L158) from subscribe/ingest

- validate symbol fields (`venue`, [`symbol`](orderflow/api.py#L498) not empty).
- validate enum-like integer constants ([`Side`](orderflow/api.py#L75), [`BookAction`](orderflow/api.py#L82), [`StreamKind`](orderflow/api.py#L63)).

### No callback events

- ensure subscription callback is not `None`.
- call [`Engine.poll_once(...)`](orderflow/api.py#L1718) regularly if using adapter-driven mode.

## Source organization

| Area | Source and tests | Responsibility |
|---|---|---|
| Public package facade | [`orderflow/__init__.py`](orderflow/__init__.py) | Defines supported package imports and the `__all__` export list. |
| Runtime, analytics, and execution API | [`orderflow/api.py`](orderflow/api.py#L1558) | Implements public dataclasses, validation helpers, analytics and execution engines, and recovery inspection functions. |
| Native loading and ABI layouts | [`orderflow/_ffi.py`](orderflow/_ffi.py#L24) | Defines ctypes layouts, loads the shared library, and resolves native symbols. |
| Generated native signatures | [`orderflow/_generated_signatures.py`](orderflow/_generated_signatures.py) | Contains generated low-level ctypes function signatures; regenerate from the manifest and header instead of editing directly. |
| Type-checker marker | [`orderflow/py.typed`](orderflow/py.typed) | Marks the installed package as providing inline typing information (PEP 561). |
| Usage programs | [`examples/basic.py`](examples/basic.py), [`examples/external_ingest.py`](examples/external_ingest.py), [`examples/health_example.py`](examples/health_example.py) | Copyable examples for runtime startup, external events, and health callbacks. |
| Tests | [`tests/test_subscribe_null_callback.py`](tests/test_subscribe_null_callback.py) | Exercises callback argument handling with a stub native library. |
| Package and build metadata | [`pyproject.toml`](pyproject.toml) | Declares package metadata, supported Python, build configuration, and wheel contents. |

## Documentation and Links

- [Python integration guide](../../docs/guides/integrate-with-c-python-or-java.md)
- [Python runtime reference](../../docs/api-reference/python-runtime.md)
- [Signal evaluation guide](../../docs/guides/evaluate-a-signal.md)
- [Order submission guide](../../docs/guides/submit-and-reconcile-an-order.md)
- [Changelog](../../CHANGELOG.md)
