# Orderflow Java Binding (`orderflow-java-binding`)

[![Maven Central](https://img.shields.io/maven-central/v/io.github.gregorian-09/orderflow-java-binding.svg)](https://search.maven.org/artifact/io.github.gregorian-09/orderflow-java-binding)
[![JavaDoc](https://javadoc.io/badge2/io.github.gregorian-09/orderflow-java-binding/javadoc.svg)](https://javadoc.io/doc/io.github.gregorian-09/orderflow-java-binding)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)

Production-oriented Java SDK for Orderflow using JNA over the stable `of_ffi_c`
ABI. Designed for low-latency analytics workflows, deterministic replay, and
external feed bridges.

The binding also includes an additive execution API through
[`OrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L14). Execution uses a separate native handle from
analytics and returns typed execution events rather than JSON on the order path.

This README is intentionally API-complete so Maven users can understand the
entire public surface from one place.

## Latest Published Maven Coordinates

```xml
<dependency>
  <groupId>io.github.gregorian-09</groupId>
  <artifactId>orderflow-java-binding</artifactId>
  <version>0.5.0</version>
</dependency>
```

## What's New in 0.6.0

Version 0.6.0 adds exact wire-profile discovery through the static
[`OrderflowEngine.wireProfileInventory(nativePath)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L101) and
[`OrderflowEngine.wireProfile(profileId, nativePath)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L124) methods. These queries
report compiled availability and evidence without opening an engine or
claiming live connectivity or provider certification. The Java artifact and
matching native `of_ffi_c` artifact are version `0.6.0`. Java publication is
pending completion of the Maven Central authentication setup. See the repository
[release notes](../../RELEASE_NOTES.md) for publication status and compatibility
details.

### Exact wire profiles

```java
String inventory = OrderflowEngine.wireProfileInventory(nativeLibraryPath);
String profile = OrderflowEngine.wireProfile(
    "cme-mdp3-channel310-mbp-template46", nativeLibraryPath);
```

These static queries return schema-version-1 JSON without creating an engine.
Inventory contains `profiles`, `total_count` and `compiled_count`; lookup contains
`profile`, which is `null` when the exact ID is unknown. Disabled profiles retain
their descriptor and `compiled:false`. Matching is case-sensitive without
trimming. Null/empty IDs, embedded NUL and unpaired surrogates raise
`IllegalArgumentException` before loading a library. The new queries load scalar
string arguments explicitly as UTF-8, and native allocations are released after
decoding. Existing default library loading is unchanged.

Metadata includes specifications, supported messages, sequence/timestamp/precision
fields, evidence, limitations and conservative capabilities. Compiled availability
describes protocol components; legacy engine construction still uses provider
configuration. The native `nasdaq_itch` feature controls Nasdaq availability.
Discovery adds no profile handles or live connection/credential operations and
leaves existing adapter inventory unchanged. Run
[`WireProfileDiscoveryExample`](src/main/java/com/orderflow/examples/WireProfileDiscoveryExample.java#L6)
with a native library path and optional expected Nasdaq boolean to check a build.

## 0.5.0 Release Highlights (previous release)

`0.5.0` keeps the existing Java market-data and execution APIs intact while
adding production persistence lifecycle, typed adapter diagnostics,
config-driven signal replay validation, and deterministic TWAP parent control.

Highlights:

- additive simulated execution APIs: [`OrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L14),
  [`ConcurrentOrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L15), [`OrderRequest`](src/main/java/com/orderflow/bindings/OrderRequest.java#L4), [`CancelRequest`](src/main/java/com/orderflow/bindings/CancelRequest.java#L4),
  [`AmendRequest`](src/main/java/com/orderflow/bindings/AmendRequest.java#L4), [`RiskLimits`](src/main/java/com/orderflow/bindings/RiskLimits.java#L4), [`RouteConfig`](src/main/java/com/orderflow/bindings/RouteConfig.java#L4), and typed execution event
  classes
- multi-route execution construction for multi-symbol order flow
- bounded concurrent execution worker for many producers and one deterministic
  native order-state owner
- typed execution events and command reports instead of JSON on the order path
- route/account/symbol-scoped risk checks before adapter routing
- offline WAL and checkpoint-store diagnostics for recovery checks without
  opening an execution engine
- adapter inventory/status helpers for provider capability discovery before
  connecting a feed
- signal descriptor discovery through [`OrderflowEngine.signalDescriptors(String)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L143)
  and [`OrderflowEngine.signalDescriptors()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L678) for dashboard/configuration inventory
- signal explanation discovery through [`OrderflowEngine.signalExplanation(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L605) for
  audit and dashboard diagnostics
- signal metrics through [`OrderflowEngine.signalMetrics()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L615) for state counts,
  confidence, quality, and explanation coverage diagnostics
- offline config-driven signal validation through [`SignalConfig`](src/main/java/com/orderflow/bindings/SignalConfig.java#L7),
  [`OrderflowEngine.validateSignalConfig`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L156), and
  [`OrderflowEngine.validateSignalReplay`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L184)
- manifest/header-driven JNA declaration generation with CI drift checks,
  while typed high-level wrappers and lifecycle ownership remain manual
- analytics-to-execution examples in this README and the [signal evaluation](../../docs/guides/evaluate-a-signal.md) and [order submission](../../docs/guides/submit-and-reconcile-an-order.md) guides
- existing native resolution behavior remains available: explicit path,
  `ORDERFLOW_LIBRARY_PATH`, then local debug library

Version policy:

- Java artifact: `0.6.0` (Maven Central publication pending authentication)
- compatible native `of_ffi_c` library/header: `0.6.0`
- `of_execution 0.2.1`, `of_execution_core 0.2.1`, and their independently
  versioned execution companions behind the native ABI (`of_execution_algos`
  is `0.1.0`, `of_execution_adapters` is `0.2.1`, and `of_fix` is `0.1.1`)

Keep the Java artifact and native runtime on the same release version. If you
build custom native execution providers, pin `of_execution_core` and
`of_execution` to compatible `0.2.x` versions and use the matching `0.1.x`
algorithm/adapter companion releases while those traits mature.

### Execution quick start

```java
import java.util.List;

RiskLimits limits = new RiskLimits(false, 100, 1_000_000, 10, 10_000_000, 0);
List<RouteConfig> routes = List.of(
    new RouteConfig("SIM", "ACC", "SIM", "ES", true, limits),
    new RouteConfig("SIM", "ACC", "SIM", "NQ", true, limits)
);

try (OrderflowExecutionEngine execution = new OrderflowExecutionEngine(null, routes)) {
    execution.start();
    execution.submitOrder(new OrderRequest(
        "C1", "ACC", "SIM", "STRAT", "SIM", "ES",
        ExecutionSide.BUY, ExecutionOrderType.LIMIT, ExecutionTimeInForce.DAY,
        10, 5000, 0, 1, 2
    ));
}
```

Deterministic TWAP planning remains separate from OMS submission:

```java
TwapConfig config = new TwapConfig(
    "parent-1", "ACC", "SIM", "TWAP", "SIM", "ES",
    ExecutionSide.BUY, ExecutionOrderType.LIMIT, ExecutionTimeInForce.DAY,
    100, 5000, 0, 1_000, 11_000, 10, 25, 0, 2_000
);
try (OrderflowExecutionEngine execution = new OrderflowExecutionEngine(null, routes);
     TwapExecutionAlgo twap = new TwapExecutionAlgo(null, config)) {
    execution.start();
    twap.plan(1_000, "child-1", "order-1", 1_001).ifPresent(child -> {
        List<ExecutionEvent> events = execution.submitOrder(child.request);
        twap.commitPending();
        events.forEach(event ->
            twap.recordExecution(event.lastQty, event.leavesQty, event.orderStatus));
    });
}
```

[`TwapExecutionAlgo.plan(...)`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L26)
is retry-stable while a child is pending. Call
[`commitPending()`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L51)
only after OMS submission succeeds; use
[`discardPending()`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L57)
for an abandoned plan so the same quantity can be planned again. Apply fills
and status updates through
[`recordExecution(...)`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L63).
The planner itself cannot bypass OMS risk, journaling, or adapters.

[`OrderflowExecutionEngine(String, RouteConfig)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L26)
remains supported for single-symbol integrations. The
[`OrderflowExecutionEngine(String, List<RouteConfig>)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L42)
constructor configures one engine for multi-symbol routing with native
route/account/symbol-scoped risk checks.

Use [`ConcurrentOrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L15) when multiple producer threads need to
queue commands into one deterministic native worker. Command methods return a
sequence number;
[`tryRecvReport()`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L88)
returns completed command reports without blocking.

### Binding manifest policy

Low-level native symbols are tracked in [`bindings/api_manifest.toml`](../api_manifest.toml). The
manifest controls membership, ordering, ownership metadata, and exposure. The
validated [`orderflow.h`](../../crates/of_ffi_c/include/orderflow.h) supplies exact parameter and return types to
[`generate_binding_signatures.py`](../../tools/generate_binding_signatures.py), which generates the
[`OrderflowNative`](src/main/java/com/orderflow/bindings/OrderflowNative.java#L17) interface. Context-sensitive mappings preserve JNA
arrays, `Memory`, opaque `Pointer` handles, pointer references, callbacks, and
integer-width reference types. CI runs the generator with `--check`, unit-tests
the mappings, and compiles the Java binding.

Do not edit [`OrderflowNative`](src/main/java/com/orderflow/bindings/OrderflowNative.java#L17) directly. After an additive C ABI change,
update the header and manifest, run:

```bash
python3 tools/check_api_manifest.py
python3 tools/generate_binding_signatures.py
python3 tools/test_generate_binding_signatures.py
python3 tools/check_binding_parity.py
```

Generation does not replace hand-written `AutoCloseable` lifecycle, typed
request/event classes, exception translation, buffer growth, or Java naming.
Those high-level contracts remain manual because they define user-facing
ownership and ergonomics rather than native function types.

### Signal descriptor discovery

```java
String inventory = OrderflowEngine.signalDescriptors(null);
System.out.println(inventory);
```

The descriptor inventory is read-only metadata. It helps dashboards and config
tools list built-in signals, required inputs, warmup, parameters, and output
semantics without constructing a live strategy or submitting orders.

After a signal has evaluated for a symbol,
[`engine.signalExplanation(symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L605)
returns the latest explanation payload with reason code, observed inputs,
thresholds, and confidence contributors. This is a diagnostics surface; order
submission decisions should still flow through explicit strategy/risk/OMS code.

[`engine.signalMetrics()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L615)
returns a compact runtime summary of the current
signal cache: state counts, directional count, average confidence, quality
flagged signals, and explanation coverage.

### Config-driven replay validation

The static validation facade does not require a live [`OrderflowEngine`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L26). It
validates descriptor parameters, constructs the selected built-in natively,
evaluates ordered observations, and parses the operational report summary.

```java
import com.orderflow.bindings.OrderflowEngine;
import com.orderflow.bindings.SignalConfig;
import com.orderflow.bindings.SignalConfigParameter;
import com.orderflow.bindings.SignalValidationConfig;
import com.orderflow.bindings.SignalValidationEvent;
import java.util.List;

SignalConfig signal = new SignalConfig(
    "delta_momentum_v1",
    List.of(SignalConfigParameter.integer("threshold", 10L))
);

var configResult = OrderflowEngine.validateSignalConfig(signal, null);
if (!configResult.valid) {
    throw new IllegalArgumentException(configResult.error);
}

var report = OrderflowEngine.validateSignalReplay(
    signal,
    List.of(
        new SignalValidationEvent(20, 20, 20, 0, 100, 100, 99, 101, 1L),
        new SignalValidationEvent(-20, 0, 20, 20, 90, 95, 89, 101, 2L),
        new SignalValidationEvent(-20, -20, 20, 40, 80, 90, 79, 101, 3L)
    ),
    new SignalValidationConfig(1, 0, 0, true, true),
    null
);

System.out.println(report.directionalAccuracyBps);
System.out.println(report.labelCoverageBps);
System.out.println(report.rawJson); // config, samples, and structured warnings
```

[`SignalValidationReport`](src/main/java/com/orderflow/bindings/SignalValidationReport.java#L4) parses fixed operational counters and retains the
complete versioned JSON in [`SignalValidationReport.rawJson`](src/main/java/com/orderflow/bindings/SignalValidationReport.java#L21). Invalid registry construction throws
[`OrderflowArgException`](src/main/java/com/orderflow/bindings/OrderflowArgException.java#L4); call [`OrderflowEngine.validateSignalConfig`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L156) first for a non-throwing
configuration result. Replay validation is a research/CI path and does not
mutate live engine state or submit OMS orders.

## Java Version

- Java 17+

## Native Runtime Requirement

The Java artifact is a wrapper. You also need a compatible `libof_ffi_c`
dynamic library at runtime.

Native library resolution order:

1. explicit constructor path in [`OrderflowEngine(String, EngineConfig)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L39)
2. `ORDERFLOW_LIBRARY_PATH` environment variable
3. default local path `target/debug/<mapped-lib-name>`

## Quick Start

```java
import com.orderflow.bindings.DataQualityFlags;
import com.orderflow.bindings.EngineConfig;
import com.orderflow.bindings.OrderflowEngine;
import com.orderflow.bindings.StreamKind;
import com.orderflow.bindings.Symbol;

EngineConfig cfg = EngineConfig.defaults();
try (OrderflowEngine eng = new OrderflowEngine(null, cfg)) {
    eng.start();
    Symbol sym = new Symbol("CME", "ESM6", 10);
    eng.subscribe(sym, StreamKind.ANALYTICS);
    eng.pollOnce(DataQualityFlags.NONE);
    System.out.println("apiVersion=" + eng.apiVersion());
    System.out.println("buildInfo=" + eng.buildInfo());
    System.out.println("analytics=" + eng.analyticsSnapshot(sym));
    System.out.println("derived=" + eng.derivedAnalyticsSnapshot(sym));
    System.out.println("signal=" + eng.signalSnapshot(sym));
    System.out.println("metrics=" + eng.metricsJson());
    eng.stop();
}
```

### Production normalized market-data WAL

```java
import com.orderflow.bindings.*;

try (OrderflowEngine eng = new OrderflowEngine(null, EngineConfig.defaults())) {
    MarketDataWalConfig wal = new MarketDataWalConfig(
        "data/normalized-wal",
        0,
        0,
        MarketDataWalSyncPolicy.EVERY_RECORDS,
        1_000,
        true,
        8_192,
        128L * 1024L * 1024L,
        MarketDataPersistenceFailureAction.STOP_TRADING,
        "orderflow-market-data-wal");
    eng.configureMarketDataWal(wal);
    eng.start();
    try {
        // Subscribe/poll or configure external ingest here.
        System.out.println(eng.marketDataPersistenceHealthJson());
        eng.flushMarketDataWal(); // blocking control-plane barrier
    } finally {
        eng.stop();
        eng.shutdownMarketDataWal();
    }
}
```

Native event admission is bounded and nonblocking. Encoding and filesystem
writes happen on the single WAL worker. Flush and shutdown block and belong on
a control-plane thread. `close()` performs best-effort shutdown, while explicit
shutdown surfaces errors to the application.

## Complete End-To-End Example

This example uses deterministic external ingest and simulated execution. It is
safe for documentation, CI smoke tests, and first user experiments because it
does not connect to a broker.

```java
import java.util.List;

import com.orderflow.bindings.*;

public final class EndToEndExample {
    private static boolean signalAllowsLong(String analyticsJson, String signalJson) {
        return analyticsJson.contains("\"quality_flags\":0")
            && analyticsJson.contains("\"delta\":")
            && signalJson.contains("\"confidence\"");
    }

    public static void main(String[] args) {
        Symbol sym = new Symbol("SIM", "ES", 10);
        RiskLimits limits = new RiskLimits(false, 5, 1_000_000, 1, 1_000_000, 0);
        List<RouteConfig> routes = List.of(
            new RouteConfig("SIM", "ACC", "SIM", "ES", true, limits)
        );

        try (OrderflowEngine market = new OrderflowEngine(null, EngineConfig.defaults());
             OrderflowExecutionEngine execution = new OrderflowExecutionEngine(null, routes)) {
            market.start();
            execution.start();

            market.configureExternalFeed(2_000, true);
            market.subscribe(sym, StreamKind.ANALYTICS);
            market.subscribe(sym, StreamKind.SIGNALS);

            market.ingestBook(sym, Side.BID, 0, 500_000L, 100L, BookAction.UPSERT, 1L, 0L, 0L, DataQualityFlags.NONE);
            market.ingestBook(sym, Side.ASK, 0, 500_025L, 120L, BookAction.UPSERT, 2L, 0L, 0L, DataQualityFlags.NONE);
            market.ingestTrade(sym, 500_025L, 2L, Side.ASK, 3L, 0L, 0L, DataQualityFlags.NONE);
            market.pollOnce(DataQualityFlags.NONE);

            String analytics = market.analyticsSnapshot(sym);
            String signal = market.signalSnapshot(sym);

            if (signalAllowsLong(analytics, signal)) {
                List<ExecutionEvent> events = execution.submitOrder(new OrderRequest(
                    "JAVA-0001",
                    "ACC",
                    "SIM",
                    "DOCS",
                    "SIM",
                    "ES",
                    ExecutionSide.BUY,
                    ExecutionOrderType.LIMIT,
                    ExecutionTimeInForce.DAY,
                    1,
                    500_025L,
                    0L,
                    0L,
                    4L
                ));
                ExecutionOrderState state = execution.orderState("JAVA-0001");
                ExecutionMetrics metrics = execution.executionMetrics();

                System.out.println("events=" + events);
                System.out.println("state=" + state.clientOrderId + " status=" + state.status);
                System.out.println("submitted=" + metrics.submitted);
            } else {
                System.out.println("blocked analytics=" + analytics + " signal=" + signal);
            }
        }
    }
}
```

Use your preferred JSON parser for real decision logic. The example keeps JSON
inspection minimal so the binding remains dependency-light.

## Public API Reference

### Constants

#### [`StreamKind`](src/main/java/com/orderflow/bindings/StreamKind.java#L4)

| Name | Value | Meaning |
|---|---:|---|
| [`StreamKind.BOOK`](src/main/java/com/orderflow/bindings/StreamKind.java#L8) | 1 | Level-2 book stream |
| [`StreamKind.TRADES`](src/main/java/com/orderflow/bindings/StreamKind.java#L10) | 2 | Trade stream |
| [`StreamKind.ANALYTICS`](src/main/java/com/orderflow/bindings/StreamKind.java#L12) | 3 | Analytics stream |
| [`StreamKind.SIGNALS`](src/main/java/com/orderflow/bindings/StreamKind.java#L14) | 4 | Signal stream |
| [`StreamKind.HEALTH`](src/main/java/com/orderflow/bindings/StreamKind.java#L16) | 5 | Health transition stream |
| [`StreamKind.BOOK_SNAPSHOT`](src/main/java/com/orderflow/bindings/StreamKind.java#L18) | 6 | Materialized book snapshot stream after book changes |
| [`StreamKind.DERIVED_ANALYTICS`](src/main/java/com/orderflow/bindings/StreamKind.java#L20) | 7 | Derived analytics stream after trade-driven analytics changes |

#### [`Side`](src/main/java/com/orderflow/bindings/Side.java#L4)

| Name | Value | Meaning |
|---|---:|---|
| [`Side.BID`](src/main/java/com/orderflow/bindings/Side.java#L8) | 0 | Bid / buy side |
| [`Side.ASK`](src/main/java/com/orderflow/bindings/Side.java#L10) | 1 | Ask / sell side |

#### [`BookAction`](src/main/java/com/orderflow/bindings/BookAction.java#L4)

| Name | Value | Meaning |
|---|---:|---|
| [`BookAction.UPSERT`](src/main/java/com/orderflow/bindings/BookAction.java#L8) | 0 | Insert/update level |
| [`BookAction.DELETE`](src/main/java/com/orderflow/bindings/BookAction.java#L10) | 1 | Delete level |

#### [`DataQualityFlags`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L4)

| Name | Value | Meaning |
|---|---:|---|
| [`DataQualityFlags.NONE`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L8) | `0` | No quality issues |
| [`DataQualityFlags.STALE_FEED`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L10) | `1 << 0` | Feed stale |
| [`DataQualityFlags.SEQUENCE_GAP`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L12) | `1 << 1` | Sequence gap |
| [`DataQualityFlags.CLOCK_SKEW`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L14) | `1 << 2` | Clock skew |
| [`DataQualityFlags.DEPTH_TRUNCATED`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L16) | `1 << 3` | Depth truncation |
| [`DataQualityFlags.OUT_OF_ORDER`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L18) | `1 << 4` | Out-of-order sequence |
| [`DataQualityFlags.ADAPTER_DEGRADED`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L20) | `1 << 5` | Adapter/feed degraded |

### Core Data Types

#### [`EngineConfig`](src/main/java/com/orderflow/bindings/EngineConfig.java#L4)

Immutable runtime configuration:

| Field | Type | Meaning |
|---|---|---|
| [`EngineConfig.instanceId`](src/main/java/com/orderflow/bindings/EngineConfig.java#L6) | `String` | Runtime instance identifier |
| [`EngineConfig.configPath`](src/main/java/com/orderflow/bindings/EngineConfig.java#L8) | `String` | Optional config file path |
| [`EngineConfig.logLevel`](src/main/java/com/orderflow/bindings/EngineConfig.java#L10) | `int` | Reserved log-level field |
| [`EngineConfig.enablePersistence`](src/main/java/com/orderflow/bindings/EngineConfig.java#L12) | `boolean` | Enables persistence |
| [`EngineConfig.auditMaxBytes`](src/main/java/com/orderflow/bindings/EngineConfig.java#L14) | `long` | Audit file rotation threshold |
| [`EngineConfig.auditMaxFiles`](src/main/java/com/orderflow/bindings/EngineConfig.java#L16) | `int` | Rotated audit files retained |
| [`EngineConfig.auditRedactTokensCsv`](src/main/java/com/orderflow/bindings/EngineConfig.java#L18) | `String` | Redaction token list |
| [`EngineConfig.dataRetentionMaxBytes`](src/main/java/com/orderflow/bindings/EngineConfig.java#L20) | `long` | Retention byte cap |
| [`EngineConfig.dataRetentionMaxAgeSecs`](src/main/java/com/orderflow/bindings/EngineConfig.java#L22) | `long` | Retention age cap |

Factory:

- [`EngineConfig.defaults()`](src/main/java/com/orderflow/bindings/EngineConfig.java#L63)

#### [`Symbol`](src/main/java/com/orderflow/bindings/Symbol.java#L4)

[`Symbol(String venue, String symbol, int depthLevels)`](src/main/java/com/orderflow/bindings/Symbol.java#L19) identifies a venue instrument and requested book depth.

#### [`OrderflowEvent`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L4)

Callback event envelope fields:

- [`OrderflowEvent.tsExchangeNs`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L6), [`OrderflowEvent.tsRecvNs`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L8)
- [`OrderflowEvent.kind`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L10), [`OrderflowEvent.schemaId`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L12), [`OrderflowEvent.qualityFlags`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L14)
- [`OrderflowEvent.payloadJson`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L16)

#### [`EventListener`](src/main/java/com/orderflow/bindings/EventListener.java#L4)

- [`EventListener.onEvent(OrderflowEvent event)`](src/main/java/com/orderflow/bindings/EventListener.java#L10)

### Exceptions

| Exception | Purpose |
|---|---|
| [`OrderflowException`](src/main/java/com/orderflow/bindings/OrderflowException.java#L4) | Base runtime/binding failure |
| [`OrderflowStateException`](src/main/java/com/orderflow/bindings/OrderflowStateException.java#L4) | Invalid lifecycle/state usage |
| [`OrderflowArgException`](src/main/java/com/orderflow/bindings/OrderflowArgException.java#L4) | Invalid argument passed to native API |

### [`OrderflowEngine`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L26) API

#### Constructor and metadata

| Signature | Description |
|---|---|
| [`OrderflowEngine(String nativePath, EngineConfig config)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L39) | Creates native runtime wrapper |
| [`int apiVersion()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L66) | Returns ABI version |
| [`String buildInfo()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L75) | Returns native build info |

#### Lifecycle

| Signature | Description |
|---|---|
| [`void start()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L226) | Starts runtime |
| [`void stop()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L236) | Stops runtime |
| [`void close()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L688) | Releases subscriptions and native handle |

#### Subscription and polling

| Signature | Description |
|---|---|
| [`void subscribe(Symbol symbol, int streamKind)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L290) | Subscribe without listener |
| [`void subscribe(Symbol symbol, int streamKind, EventListener listener)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L301) | Subscribe with listener |
| [`void pollOnce(int qualityFlags)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L338) | Poll runtime/adapter once |
| [`void unsubscribe(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L348) | Remove symbol subscriptions |
| [`void resetSymbolSession(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L360) | Reset symbol session state |

#### Adapter discovery

| Signature | Description |
|---|---|
| [`static String adapterInventory(String nativePath)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L85) | Returns native build adapter descriptor inventory JSON |
| [`String adapterInventory()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L659) | Returns native build adapter descriptor inventory JSON |
| [`String adapterStatus()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L668) | Returns configured adapter descriptor plus current health JSON |

Adapter inventory JSON includes provider metadata and additive capability flags
such as `supports_backpressure`, `supports_raw_capture`,
`supports_fixture_replay`, `supports_stale_detection`, and
`supports_latency_metrics` when the native runtime exposes them.

[`adapterStatus()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L668)
also returns additive operational fields: `mode`,
`connection_state`, `endpoint_redacted`, `app_name`, `reconnect_attempt`,
`subscription_count`, sorted `subscribed_symbols`, queue depth/capacity,
drop/gap counters, stale state, raw-capture utilization, and optional activity
ages. Endpoint output contains only scheme and authority; user information,
paths, queries, and fragments are omitted. JSON consumers should tolerate
future additive keys and treat `null` as unavailable rather than zero.

#### External feed supervision

| Signature | Description |
|---|---|
| [`void configureExternalFeed(long staleAfterMs, boolean enforceSequence)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L373) | Configure stale/sequence checks |
| [`void setExternalReconnecting(boolean reconnecting)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L387) | Set reconnect/degraded state |
| [`void externalHealthTick()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L414) | Trigger health reevaluation |

#### External ingest

| Signature | Description |
|---|---|
| [`void ingestTrade(Symbol symbol, long price, long size, int aggressorSide)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L427) | Trade ingest convenience overload |
| [`void ingestTrade(Symbol symbol, long price, long size, int aggressorSide, long sequence, long tsExchangeNs, long tsRecvNs, int qualityFlags)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L443) | Full trade ingest |
| [`void ingestBook(Symbol symbol, int side, int level, long price, long size)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L474) | Book ingest convenience overload |
| [`void ingestBook(Symbol symbol, int side, int level, long price, long size, int action, long sequence, long tsExchangeNs, long tsRecvNs, int qualityFlags)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L502) | Full book ingest |

#### Snapshots and metrics

| Signature | Description |
|---|---|
| [`String bookSnapshot(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L534) | Book snapshot JSON |
| [`String bookAnalyticsSnapshot(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L544) | Book-event analytics JSON for the current book |
| [`String analyticsSnapshot(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L554) | Analytics snapshot JSON |
| [`String derivedAnalyticsSnapshot(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L564) | Derived analytics snapshot JSON |
| [`String sessionCandleSnapshot(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L574) | Session candle snapshot JSON |
| [`String intervalCandleSnapshot(Symbol symbol, long windowNs)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L585) | Rolling interval candle snapshot JSON |
| [`String signalSnapshot(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L595) | Signal snapshot JSON |
| [`String signalExplanation(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L605) | Latest signal explanation JSON, or an empty object before evaluation |
| [`String signalMetrics()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L615) | Signal state, confidence, quality, and explanation-coverage metrics |
| [`String barSeries(Symbol symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L629) | Completed tickbar series JSON; requires the native `tickbar` feature |
| [`String metricsJson()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L638) | Runtime metrics JSON |
| [`void configureMarketDataWal(MarketDataWalConfig config)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L250) | Opens an engine-owned bounded segmented WAL |
| [`void flushMarketDataWal()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L273) | Blocking durability barrier for prior records |
| [`void shutdownMarketDataWal()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L279) | Drains, synchronizes, and disables persistence |
| [`String marketDataPersistenceHealthJson()`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L648) | Queue, durability, and failure health JSON |

#### Tickbar configuration

| Signature | Description |
|---|---|
| [`void setTickbarInterval(long intervalNs)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L406) | Configures per-symbol bar aggregation; zero or negative disables it and native `tickbar` support is required. |

#### Advanced analytics queries

These convenience methods return JSON strings. [`halfSpreadCostBps(Symbol, int)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L973) and [`realisedSpreadBps(Symbol, int)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L978) accept an event-count parameter; [`bookEventAnalytics(Symbol, long)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L983) accepts a nanosecond window. [`lobFeatures(Symbol, double, double, double)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1037) combines native book state with host-supplied flow rates.

| Method | Output |
|---|---|
| [`midPrice(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L967) | Mid-price snapshot. |
| [`effectiveSpreadBps(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L970) | Effective spread in basis points. |
| [`halfSpreadCostBps(Symbol, int)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L973) | Average half-spread cost over a trade window. |
| [`realisedSpreadBps(Symbol, int)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L978) | Realised spread after a hold-tick interval. |
| [`bookEventAnalytics(Symbol, long)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L983) | Book-event analytics for a time window. |
| [`resiliencySnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L988) | Liquidity resiliency. |
| [`vpinSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L990) | Volume-synchronized probability of informed trading. |
| [`kyleLambdaSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L992) | Kyle lambda impact estimate. |
| [`amihudSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L994) | Amihud illiquidity estimate. |
| [`cvdEnhancementSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L996) | Cumulative-volume-delta enhancement metrics. |
| [`patternSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L999) | Detected market-pattern summary. |
| [`volatilitySnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1002) | Realised-volatility estimate. |
| [`noiseSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1004) | Microstructure-noise estimate. |
| [`hasbrouckSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1006) | Hasbrouck impact estimate. |
| [`almgrenChrissSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1008) | Almgren–Chriss execution-cost estimate. |
| [`spreadDecompSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1010) | Spread decomposition. |
| [`acdSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1012) | Autoregressive conditional duration estimate. |
| [`regimeSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1014) | Market-regime classification. |
| [`kineticEnergySnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1017) | Order-book kinetic-energy features. |
| [`darkPoolSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1019) | Dark-pool flow analytics. |
| [`optionsFlowSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1021) | Options-flow analytics. |
| [`futuresSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1023) | Futures basis and roll analytics. |
| [`volSignatureSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1026) | Volatility-signature diagnostics. |
| [`agentTypeSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1028) | Agent-type estimate. |
| [`darkLitCorrelationSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1030) | Dark-lit flow correlation. |
| [`institutionalFlowSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1032) | Institutional-flow analytics. |
| [`oiAnalysisSnapshot(Symbol)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1034) | Open-interest analysis. |
| [`lobFeatures(Symbol, double, double, double)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1037) | LOB features from book state and supplied flow metrics. |
| [`setAnalyticsConfig(Pointer)`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1050) | Applies native analytics configuration or resets defaults with `null`. |

`bookSnapshot(Symbol symbol)` returns JSON with:

- `venue`
- `symbol`
- `bids`
- `asks`
- `last_sequence`
- `ts_exchange_ns`

`sessionCandleSnapshot(Symbol symbol)` returns JSON with:

- `open`
- `high`
- `low`
- `close`
- `trade_count`
- `first_ts_exchange_ns`
- `last_ts_exchange_ns`

`intervalCandleSnapshot(Symbol symbol, long windowNs)` returns JSON with:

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

The Java binding retries automatically with a larger native buffer when a snapshot payload exceeds the initial allocation.

### Execution API Reference

Execution objects use typed Java classes and separate native handles from the
analytics runtime.

#### Execution constants

| Class | Values |
|---|---|
| [`ExecutionSide`](src/main/java/com/orderflow/bindings/ExecutionSide.java#L4) | [`ExecutionSide.BUY`](src/main/java/com/orderflow/bindings/ExecutionSide.java#L6), [`ExecutionSide.SELL`](src/main/java/com/orderflow/bindings/ExecutionSide.java#L8) |
| [`ExecutionOrderType`](src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L4) | [`ExecutionOrderType.MARKET`](src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L6), [`ExecutionOrderType.LIMIT`](src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L8), [`ExecutionOrderType.STOP`](src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L10), [`ExecutionOrderType.STOP_LIMIT`](src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L12) |
| [`ExecutionTimeInForce`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L4) | [`ExecutionTimeInForce.DAY`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L6), [`ExecutionTimeInForce.GTC`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L8), [`ExecutionTimeInForce.IOC`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L10), [`ExecutionTimeInForce.FOK`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L12), [`ExecutionTimeInForce.GTD`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L14) |

#### Execution classes

| Class | Purpose |
|---|---|
| [`RiskLimits`](src/main/java/com/orderflow/bindings/RiskLimits.java#L4) | Per-route pre-trade limits: kill switch, max quantity, max notional, max open orders, max open notional, price band |
| [`RouteConfig`](src/main/java/com/orderflow/bindings/RouteConfig.java#L4) | Route/account/venue/instrument binding plus [`RiskLimits`](src/main/java/com/orderflow/bindings/RiskLimits.java#L4) |
| [`OrderRequest`](src/main/java/com/orderflow/bindings/OrderRequest.java#L4) | New-order command |
| [`CancelRequest`](src/main/java/com/orderflow/bindings/CancelRequest.java#L4) | Cancel command with new cancel id and original client id |
| [`AmendRequest`](src/main/java/com/orderflow/bindings/AmendRequest.java#L4) | Cancel/replace command |
| [`ExecutionEvent`](src/main/java/com/orderflow/bindings/ExecutionEvent.java#L4) | Typed native execution event |
| [`ExecutionOrderState`](src/main/java/com/orderflow/bindings/ExecutionOrderState.java#L4) | Current native order state for one client order id |
| [`ExecutionHealth`](src/main/java/com/orderflow/bindings/ExecutionHealth.java#L4) | Connected/degraded/sequence health snapshot |
| [`ExecutionMetrics`](src/main/java/com/orderflow/bindings/ExecutionMetrics.java#L4) | Submitted/cancelled/amended/events/risk/adapter/recovery counters |
| [`ExecutionWalIntegrityReport`](src/main/java/com/orderflow/bindings/ExecutionWalIntegrityReport.java#L4) | Offline WAL scan summary for operator diagnostics |
| [`ExecutionSegmentedWalIntegrityReport`](src/main/java/com/orderflow/bindings/ExecutionSegmentedWalIntegrityReport.java#L4) | Offline segmented WAL directory scan summary |
| [`ExecutionCheckpointStoreIntegrityReport`](src/main/java/com/orderflow/bindings/ExecutionCheckpointStoreIntegrityReport.java#L4) | Offline checkpoint store scan summary |
| [`ExecutionRecoveryReplay`](src/main/java/com/orderflow/bindings/ExecutionRecoveryReplay.java#L4) | Validated WAL byte/record/sequence range consumed by recovery |
| [`ExecutionRecoveryReport`](src/main/java/com/orderflow/bindings/ExecutionRecoveryReport.java#L4) | Bounded read-only OMS reconstruction summary and resume gates |
| [`ConcurrentExecutionConfig`](src/main/java/com/orderflow/bindings/ConcurrentExecutionConfig.java#L4) | Command/report/event-buffer capacities |
| [`ExecutionCommandReport`](src/main/java/com/orderflow/bindings/ExecutionCommandReport.java#L6) | Concurrent command result, sequence, result code, and events |
| [`TwapConfig`](src/main/java/com/orderflow/bindings/TwapConfig.java#L4) | Parent ticket, clip bounds, schedule, and slice interval |
| [`AlgoChildPlan`](src/main/java/com/orderflow/bindings/AlgoChildPlan.java#L4) | Owned child id, parent id, due time, and canonical [`OrderRequest`](src/main/java/com/orderflow/bindings/OrderRequest.java#L4) |
| [`AlgoProgress`](src/main/java/com/orderflow/bindings/AlgoProgress.java#L4) | Target/released/completed/open quantities and child counters |

#### [`TwapExecutionAlgo`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L10)

| Signature | Description |
|---|---|
| [`TwapExecutionAlgo(String nativePath, TwapConfig config)`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L15) | Creates a validated native parent handle |
| [`Optional<AlgoChildPlan> plan(...)`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L26) | Plans without advancing released quantity |
| [`void commitPending()`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L51) | Commits a successfully submitted child |
| [`void discardPending()`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L57) | Clears an unsubmitted child plan |
| [`void recordExecution(...)`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L63) | Folds canonical fill/status progress |
| [`AlgoProgress progress()`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L72) | Returns current progress |
| [`void close()`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L86) | Destroys the native handle |

#### [`OrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L14)

| Signature | Description |
|---|---|
| [`OrderflowExecutionEngine(String nativePath, RouteConfig route)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L26) | Creates a single-route simulated execution engine |
| [`OrderflowExecutionEngine(String nativePath, List<RouteConfig> routes)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L42) | Creates a multi-route simulated execution engine |
| [`void start()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L218) | Starts adapter/session |
| [`void stop()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L224) | Stops adapter/session |
| [`void close()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L232) | Destroys native execution handle |
| [`List<ExecutionEvent> submitOrder(OrderRequest request)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L240) | Submits a new order |
| [`List<ExecutionEvent> cancelOrder(CancelRequest request)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L252) | Cancels an order |
| [`List<ExecutionEvent> amendOrder(AmendRequest request)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L264) | Amends an order |
| [`List<ExecutionEvent> pollExecution()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L276) | Polls execution adapter |
| [`ExecutionOrderState orderState(String clientOrderId)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L286) | Returns current order state |
| [`ExecutionHealth executionHealth()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L309) | Returns execution health |
| [`ExecutionMetrics executionMetrics()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L319) | Returns execution metrics |
| [`static ExecutionWalIntegrityReport inspectWal(String nativePath, String walPath)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L67) | Inspects a single execution WAL file without creating an execution engine |
| [`static ExecutionSegmentedWalIntegrityReport inspectSegmentedWal(String nativePath, String walRoot)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L96) | Inspects a segmented execution WAL directory without creating an execution engine |
| [`static ExecutionCheckpointStoreIntegrityReport inspectCheckpointStore(String nativePath, String checkpointRoot)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L125) | Inspects an execution checkpoint store directory without creating an execution engine |
| [`static ExecutionRecoveryReport inspectRecovery(String nativePath, String walRoot, String checkpointRoot)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L160) | Reconstructs OMS state read-only and requires a valid checkpoint |
| [`static ExecutionRecoveryReport inspectRecovery(String nativePath, String walRoot, String checkpointRoot, boolean requireCheckpoint)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L209) | Reconstructs with an explicit checkpoint policy |

#### [`ConcurrentOrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L15)

| Signature | Description |
|---|---|
| [`ConcurrentOrderflowExecutionEngine(String nativePath, List<RouteConfig> routes)`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L22) | Creates a bounded worker with defaults |
| [`ConcurrentOrderflowExecutionEngine(String nativePath, List<RouteConfig> routes, ConcurrentExecutionConfig config)`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L27) | Creates a bounded worker with explicit capacities |
| [`long submitOrder(OrderRequest request)`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L42) | Queues submit and returns command sequence |
| [`long cancelOrder(CancelRequest request)`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L52) | Queues cancel and returns command sequence |
| [`long amendOrder(AmendRequest request)`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L62) | Queues amend and returns command sequence |
| [`long pollExecution()`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L72) | Queues poll and returns command sequence |
| [`Optional<ExecutionCommandReport> tryRecvReport()`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L88) | Receives a command report without blocking |
| [`long stop()`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L80) | Queues worker stop and returns command sequence |

#### Recovery integrity diagnostics

Use [`OrderflowExecutionEngine.inspectWal()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L67) and
[`OrderflowExecutionEngine.inspectSegmentedWal()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L96) before recovery drills, after
crash restart, or in an operations health check. Both helpers read bytes
outside the order path and return counts, byte position, optional sequence
range, checksum/sequence failure counts, and validity flags. Use the segmented
helper for production rotated WAL roots.

Use [`OrderflowExecutionEngine.inspectCheckpointStore()`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L125) with the same restart
workflow to validate checkpoint files before selecting a restart point. It
reports discovered, valid, and invalid checkpoint counts, total checkpoint
bytes, and the latest valid checkpoint id, covered WAL sequence, and creation
timestamp. Corrupt checkpoint files do not throw when the root can be listed;
they return a report with `valid == false` so operators can inspect the failure
and fall back to the latest valid checkpoint. Missing or unreadable roots throw
the mapped native I/O exception.

After integrity inspection, call
[`inspectRecovery(...)`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L160)
to validate actual OMS
reconstruction. The three-argument overload requires a checkpoint. The explicit
boolean overload permits checkpoint-free full-WAL drills, but recovery fails
closed if a required legacy command frame lacks its complete request. Both
overloads are read-only, omit order identifiers from the report, keep
submissions disabled, and require venue reconciliation.

```java
import com.orderflow.bindings.ExecutionCheckpointStoreIntegrityReport;
import com.orderflow.bindings.ExecutionSegmentedWalIntegrityReport;
import com.orderflow.bindings.ExecutionRecoveryReport;
import com.orderflow.bindings.ExecutionWalIntegrityReport;
import com.orderflow.bindings.OrderflowExecutionEngine;

ExecutionWalIntegrityReport report =
    OrderflowExecutionEngine.inspectWal(null, "execution-wal/wal-000000000001.ofwal");
ExecutionSegmentedWalIntegrityReport segmented =
    OrderflowExecutionEngine.inspectSegmentedWal(null, "execution-wal");
ExecutionCheckpointStoreIntegrityReport checkpoints =
    OrderflowExecutionEngine.inspectCheckpointStore(null, "execution-checkpoints");
if (!report.valid || !segmented.valid || !checkpoints.valid) {
    throw new IllegalStateException("unsafe execution recovery inputs");
}
if (checkpoints.latestCheckpointId == null) {
    throw new IllegalStateException("no valid checkpoint available");
}

ExecutionRecoveryReport recovery = OrderflowExecutionEngine.inspectRecovery(
    null,
    "execution-wal",
    "execution-checkpoints"
);
if (!recovery.venueReconciliationRequired || recovery.submissionsEnabled) {
    throw new IllegalStateException("invalid fail-closed recovery gates");
}
// Reconcile recovery.openOrders against venue/drop-copy truth before creating
// or resuming a live execution engine.
```

## Usage Patterns

### Listener-based flow

```java
import com.orderflow.bindings.*;

try (OrderflowEngine eng = new OrderflowEngine(null, EngineConfig.defaults())) {
    eng.start();
    Symbol sym = new Symbol("CME", "ESM6", 10);
    eng.subscribe(sym, StreamKind.HEALTH, ev -> System.out.println("health=" + ev.payloadJson));
    eng.subscribe(sym, StreamKind.ANALYTICS, ev -> System.out.println("analytics=" + ev.payloadJson));
    eng.pollOnce(DataQualityFlags.NONE);
}
```

### External ingest flow

```java
import com.orderflow.bindings.*;

try (OrderflowEngine eng = new OrderflowEngine(null, EngineConfig.defaults())) {
    eng.start();
    Symbol sym = new Symbol("BINANCE", "BTCUSDT", 20);
    eng.configureExternalFeed(2_000, true);
    eng.ingestBook(sym, Side.BID, 0, 62500000L, 1000L, BookAction.UPSERT, 1L, 0L, 0L, DataQualityFlags.NONE);
    eng.ingestTrade(sym, 62510000L, 200L, Side.ASK, 2L, 0L, 0L, DataQualityFlags.NONE);
    System.out.println(eng.signalSnapshot(sym));
}
```

## Operational Guidance

- keep listener callbacks fast and non-blocking.
- listeners are invoked from runtime callback context during `pollOnce(...)` and
  `ingest*` paths.
- snapshot methods return JSON strings; parse with your preferred JSON library.

## Troubleshooting

### Native load failure

- verify `ORDERFLOW_LIBRARY_PATH`.
- verify architecture match (JVM arch must match native library arch).
- verify file permissions and dependency resolution for shared objects.

### State exceptions

- `OrderflowStateException("engine is closed")` means `close()` was already called.
- start engine before poll/subscribe/ingest calls.

### No events

- ensure subscription stream kind matches expected callback channel.
- call `pollOnce(...)` regularly in adapter-driven mode.

## Example Programs

```bash
mvn -q -f bindings/java/pom.xml exec:java -Dexec.mainClass=com.orderflow.examples.BasicExample
mvn -q -f bindings/java/pom.xml exec:java -Dexec.mainClass=com.orderflow.examples.HealthExample
mvn -q -f bindings/java/pom.xml exec:java -Dexec.mainClass=com.orderflow.examples.ExternalIngestExample
```

## Source organization

| Area | Source and Tests | Responsibility |
| --- | --- | --- |
| Runtime facade and JNA API | [`OrderflowEngine`](src/main/java/com/orderflow/bindings/OrderflowEngine.java#L26), [`OrderflowNative`](src/main/java/com/orderflow/bindings/OrderflowNative.java#L17), [`NativeJson`](src/main/java/com/orderflow/bindings/NativeJson.java#L4) | Owns the market-data engine lifecycle, maps native calls, decodes native JSON, and provides static discovery/validation facades. |
| Runtime configuration and market-data values | [`EngineConfig`](src/main/java/com/orderflow/bindings/EngineConfig.java#L4), [`Symbol`](src/main/java/com/orderflow/bindings/Symbol.java#L4), [`StreamKind`](src/main/java/com/orderflow/bindings/StreamKind.java#L4), [`Side`](src/main/java/com/orderflow/bindings/Side.java#L4), [`BookAction`](src/main/java/com/orderflow/bindings/BookAction.java#L4), [`DataQualityFlags`](src/main/java/com/orderflow/bindings/DataQualityFlags.java#L4), [`OrderflowEvent`](src/main/java/com/orderflow/bindings/OrderflowEvent.java#L4), [`EventListener`](src/main/java/com/orderflow/bindings/EventListener.java#L4), [`MarketDataWalConfig`](src/main/java/com/orderflow/bindings/MarketDataWalConfig.java#L4), [`MarketDataWalSyncPolicy`](src/main/java/com/orderflow/bindings/MarketDataWalSyncPolicy.java#L4), [`MarketDataPersistenceFailureAction`](src/main/java/com/orderflow/bindings/MarketDataPersistenceFailureAction.java#L4) | Defines configuration, stream and side constants, normalized event envelopes, callback contracts, and bounded WAL settings. |
| Runtime native DTOs | [`OfEngineConfig`](src/main/java/com/orderflow/bindings/OfEngineConfig.java#L17), [`OfSymbol`](src/main/java/com/orderflow/bindings/OfSymbol.java#L7), [`OfTrade`](src/main/java/com/orderflow/bindings/OfTrade.java#L15), [`OfBook`](src/main/java/com/orderflow/bindings/OfBook.java#L17), [`OfEvent`](src/main/java/com/orderflow/bindings/OfEvent.java#L8), [`OfEventCallback`](src/main/java/com/orderflow/bindings/OfEventCallback.java#L7), [`OfExternalFeedPolicy`](src/main/java/com/orderflow/bindings/OfExternalFeedPolicy.java#L7), [`OfMarketDataWalConfig`](src/main/java/com/orderflow/bindings/OfMarketDataWalConfig.java#L18) | Mirrors C-compatible layouts and callback parameters for JNA; high-level users normally use the Java domain types instead. |
| Signal configuration and replay | [`SignalConfig`](src/main/java/com/orderflow/bindings/SignalConfig.java#L7), [`SignalConfigParameter`](src/main/java/com/orderflow/bindings/SignalConfigParameter.java#L6), [`SignalConfigValidation`](src/main/java/com/orderflow/bindings/SignalConfigValidation.java#L4), [`SignalValidationEvent`](src/main/java/com/orderflow/bindings/SignalValidationEvent.java#L4), [`SignalValidationConfig`](src/main/java/com/orderflow/bindings/SignalValidationConfig.java#L4), [`SignalValidationReport`](src/main/java/com/orderflow/bindings/SignalValidationReport.java#L4) | Represents built-in signal parameters, offline replay observations/configuration, and parsed validation results. |
| Signal native DTOs | [`OfSignalConfigParameter`](src/main/java/com/orderflow/bindings/OfSignalConfigParameter.java#L10), [`OfSignalValidationEvent`](src/main/java/com/orderflow/bindings/OfSignalValidationEvent.java#L12), [`OfSignalValidationConfig`](src/main/java/com/orderflow/bindings/OfSignalValidationConfig.java#L11) | Provides the matching JNA structures passed to the native signal-validation exports. |
| Exceptions | [`OrderflowException`](src/main/java/com/orderflow/bindings/OrderflowException.java#L4), [`OrderflowStateException`](src/main/java/com/orderflow/bindings/OrderflowStateException.java#L4), [`OrderflowArgException`](src/main/java/com/orderflow/bindings/OrderflowArgException.java#L4), [`OrderflowRiskException`](src/main/java/com/orderflow/bindings/OrderflowRiskException.java#L6) | Maps native failures into Java exception types for general, lifecycle, argument, and risk rejection errors. |
| Execution lifecycle and commands | [`OrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L14), [`ConcurrentOrderflowExecutionEngine`](src/main/java/com/orderflow/bindings/ConcurrentOrderflowExecutionEngine.java#L15), [`OrderRequest`](src/main/java/com/orderflow/bindings/OrderRequest.java#L4), [`CancelRequest`](src/main/java/com/orderflow/bindings/CancelRequest.java#L4), [`AmendRequest`](src/main/java/com/orderflow/bindings/AmendRequest.java#L4), [`RouteConfig`](src/main/java/com/orderflow/bindings/RouteConfig.java#L4), [`RiskLimits`](src/main/java/com/orderflow/bindings/RiskLimits.java#L4), [`ConcurrentExecutionConfig`](src/main/java/com/orderflow/bindings/ConcurrentExecutionConfig.java#L4) | Owns separate execution handles and exposes typed submit/cancel/amend/poll commands with route-level risk configuration. |
| Execution outcomes and state | [`ExecutionEvent`](src/main/java/com/orderflow/bindings/ExecutionEvent.java#L4), [`ExecutionOrderState`](src/main/java/com/orderflow/bindings/ExecutionOrderState.java#L4), [`ExecutionHealth`](src/main/java/com/orderflow/bindings/ExecutionHealth.java#L4), [`ExecutionMetrics`](src/main/java/com/orderflow/bindings/ExecutionMetrics.java#L4), [`ExecutionCommandReport`](src/main/java/com/orderflow/bindings/ExecutionCommandReport.java#L6), [`ExecutionSide`](src/main/java/com/orderflow/bindings/ExecutionSide.java#L4), [`ExecutionOrderType`](src/main/java/com/orderflow/bindings/ExecutionOrderType.java#L4), [`ExecutionTimeInForce`](src/main/java/com/orderflow/bindings/ExecutionTimeInForce.java#L4) | Exposes canonical execution events, order state, health, metrics, command results, and order vocabulary. |
| Execution recovery reports | [`ExecutionWalIntegrityReport`](src/main/java/com/orderflow/bindings/ExecutionWalIntegrityReport.java#L4), [`ExecutionSegmentedWalIntegrityReport`](src/main/java/com/orderflow/bindings/ExecutionSegmentedWalIntegrityReport.java#L4), [`ExecutionCheckpointStoreIntegrityReport`](src/main/java/com/orderflow/bindings/ExecutionCheckpointStoreIntegrityReport.java#L4), [`ExecutionRecoveryReplay`](src/main/java/com/orderflow/bindings/ExecutionRecoveryReplay.java#L4), [`ExecutionRecoveryReport`](src/main/java/com/orderflow/bindings/ExecutionRecoveryReport.java#L4) | Carries read-only WAL/checkpoint integrity and OMS recovery evidence for operator review. |
| Execution native DTOs | [`OfExecutionOrderRequest`](src/main/java/com/orderflow/bindings/OfExecutionOrderRequest.java#L7), [`OfExecutionCancelRequest`](src/main/java/com/orderflow/bindings/OfExecutionCancelRequest.java#L7), [`OfExecutionAmendRequest`](src/main/java/com/orderflow/bindings/OfExecutionAmendRequest.java#L7), [`OfExecutionRouteConfig`](src/main/java/com/orderflow/bindings/OfExecutionRouteConfig.java#L7), [`OfExecutionEvent`](src/main/java/com/orderflow/bindings/OfExecutionEvent.java#L7), [`OfExecutionOrderState`](src/main/java/com/orderflow/bindings/OfExecutionOrderState.java#L7), [`OfExecutionHealth`](src/main/java/com/orderflow/bindings/OfExecutionHealth.java#L7), [`OfExecutionMetrics`](src/main/java/com/orderflow/bindings/OfExecutionMetrics.java#L7), [`OfExecutionConcurrentConfig`](src/main/java/com/orderflow/bindings/OfExecutionConcurrentConfig.java#L7), [`OfExecutionCommandReport`](src/main/java/com/orderflow/bindings/OfExecutionCommandReport.java#L7), [`OfExecutionRecoveryConfig`](src/main/java/com/orderflow/bindings/OfExecutionRecoveryConfig.java#L7), [`OfExecutionWalIntegrityReport`](src/main/java/com/orderflow/bindings/OfExecutionWalIntegrityReport.java#L18), [`OfExecutionSegmentedWalIntegrityReport`](src/main/java/com/orderflow/bindings/OfExecutionSegmentedWalIntegrityReport.java#L18), [`OfExecutionCheckpointStoreIntegrityReport`](src/main/java/com/orderflow/bindings/OfExecutionCheckpointStoreIntegrityReport.java#L17) | Mirrors execution C layouts and is used internally by the JNA wrappers. |
| Algorithm wrapper and progress | [`TwapExecutionAlgo`](src/main/java/com/orderflow/bindings/TwapExecutionAlgo.java#L10), [`TwapConfig`](src/main/java/com/orderflow/bindings/TwapConfig.java#L4), [`AlgoChildPlan`](src/main/java/com/orderflow/bindings/AlgoChildPlan.java#L4), [`AlgoProgress`](src/main/java/com/orderflow/bindings/AlgoProgress.java#L4), [`OfExecutionTwapConfig`](src/main/java/com/orderflow/bindings/OfExecutionTwapConfig.java#L12), [`OfExecutionAlgoChildPlan`](src/main/java/com/orderflow/bindings/OfExecutionAlgoChildPlan.java#L12), [`OfExecutionAlgoProgress`](src/main/java/com/orderflow/bindings/OfExecutionAlgoProgress.java#L11) | Provides deterministic native TWAP child planning and the caller-controlled plan/commit/record lifecycle. |
| Examples and package documentation | [`BasicExample`](src/main/java/com/orderflow/examples/BasicExample.java#L9), [`HealthExample`](src/main/java/com/orderflow/examples/HealthExample.java#L10), [`ExternalIngestExample`](src/main/java/com/orderflow/examples/ExternalIngestExample.java#L11), [`BindingSmokeExample`](src/main/java/com/orderflow/examples/BindingSmokeExample.java#L27), [`WireProfileDiscoveryExample`](src/main/java/com/orderflow/examples/WireProfileDiscoveryExample.java#L6), [`overview.html`](src/main/javadoc/overview.html), [`package-info.java`](src/main/java/com/orderflow/bindings/package-info.java), [`examples/package-info.java`](src/main/java/com/orderflow/examples/package-info.java) | Runnable usage programs and generated JavaDoc package overview. Maven has no `src/test/java` tree; the smoke example is compiled with main sources rather than a JUnit suite. |

## Documentation and Links

- JavaDoc: https://javadoc.io/doc/io.github.gregorian-09/orderflow-java-binding
- [Java integration guide](../../docs/guides/integrate-with-c-python-or-java.md)
- [Java runtime reference](../../docs/api-reference/java-runtime.md)
- [Java execution reference](../../docs/api-reference/java-execution.md)
- [Changelog](../../CHANGELOG.md)
