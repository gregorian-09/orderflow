# Java Runtime API

[`OrderflowEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L26)
is the Java runtime facade over the native C ABI. It owns one engine handle,
subscription tokens, and strong references to callback objects for the lifetime
of each subscription. It returns snapshot payloads as JSON strings, leaving the
choice of JSON library to the application. Supply the matching native library
path, or use the documented default lookup in
[`OrderflowNative.load`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowNative.java#L19).

## Configuration and symbols

[`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L4)
is immutable. Its fields are [`instanceId`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L6),
[`configPath`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L8),
[`logLevel`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L10),
[`enablePersistence`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L12),
[`auditMaxBytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L14),
[`auditMaxFiles`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L16),
[`auditRedactTokensCsv`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L18),
[`dataRetentionMaxBytes`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L20),
and [`dataRetentionMaxAgeSecs`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L22).
Use [`defaults`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L63)
for the package's local-development values; configure production audit and
retention choices explicitly.

[`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L4)
contains [`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L6),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L8),
and [`depthLevels`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L10).
The constructor is [`Symbol(String, String, int)`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L19).
The wrapper forwards integer price/quantity values; it does not infer exchange
tick sizes or decimal scales.

## Lifecycle and callbacks

Construct the wrapper with
[`OrderflowEngine(String, EngineConfig)`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L39),
then call [`start`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L226).
[`stop`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L236)
stops runtime processing; [`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L688)
releases native resources. The wrapper implements `AutoCloseable`, so
try-with-resources provides deterministic cleanup. Read native identity through
[`apiVersion`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L66)
and [`buildInfo`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L75).

Subscribe with [`subscribe(Symbol, int)`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L290)
or [`subscribe(Symbol, int, EventListener)`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L301).
[`EventListener`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EventListener.java#L4)
receives an [`OrderflowEvent`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEvent.java#L4).
Callbacks are invoked from native dispatch; keep them short and forward
blocking work to an application-owned queue. The wrapper stores callback
references to prevent collection while native code holds their function
pointers. Drive adapter progress with
[`pollOnce`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L338)
and remove symbol subscriptions with
[`unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L348).

## Feed operations and persistence

Inject host-owned trades with
[`ingestTrade`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L427)
or its timestamped overload at
[`ingestTrade`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L443).
Book changes enter through [`ingestBook`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L474)
or the timestamped overload at
[`ingestBook`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L502).
Configure stale/sequence monitoring with
[`configureExternalFeed`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L373),
report reconnect state with
[`setExternalReconnecting`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L387),
and trigger evaluation with
[`externalHealthTick`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L414).
These functions report host state; they do not connect a transport.

The engine-owned WAL is configured by
[`configureMarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L250),
barriered with [`flushMarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L273),
and drained/closed with
[`shutdownMarketDataWal`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L279).
Shutdown persistence before closing the engine when buffered records must be
drained. Tickbar configuration uses
[`setTickbarInterval`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L406);
availability depends on the native build's `tickbar` feature.

## Queries

Snapshots are JSON strings returned by
[`bookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L534),
[`bookAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L544),
[`analyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L554),
[`derivedAnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L564),
[`sessionCandleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L574),
[`intervalCandleSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L585),
[`signalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L595),
and [`barSeries`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L629).
Signal diagnostics are available through
[`signalExplanation`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L605)
and [`signalMetrics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L615).
Runtime health and inventory methods include
[`metricsJson`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L638),
[`marketDataPersistenceHealthJson`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L648),
[`adapterInventory`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L659),
and [`adapterStatus`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L668).
Snapshot strings may be parsed with the host's preferred JSON library.

The engine also exposes specialized JSON accessors:
[`midPrice`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L967),
[`effectiveSpreadBps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L970),
[`halfSpreadCostBps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L973),
[`realisedSpreadBps`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L978),
[`bookEventAnalytics`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L983),
[`resiliencySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L988),
[`vpinSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L990),
[`kyleLambdaSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L992),
[`amihudSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L994),
[`cvdEnhancementSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L996),
[`patternSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L999),
[`volatilitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1002),
[`noiseSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1004),
[`hasbrouckSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1006),
[`almgrenChrissSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1008),
[`spreadDecompSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1010),
[`acdSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1012),
[`regimeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1014),
[`kineticEnergySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1017),
[`darkPoolSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1019),
[`optionsFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1021),
[`futuresSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1023),
[`volSignatureSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1026),
[`agentTypeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1028),
[`darkLitCorrelationSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1030),
[`institutionalFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1032),
[`oiAnalysisSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1034),
and [`lobFeatures`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L1037).
Parameterized accessors interpret windows as trade counts or nanoseconds as
specified by their signatures; the underlying Rust analytics pages describe
the calculator semantics.

Static metadata and offline validation do not require a running engine:
[`wireProfileInventory`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L101),
[`wireProfile`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L124),
[`signalDescriptors`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L143),
[`validateSignalConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L156),
and [`validateSignalReplay`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L184).
They return JSON or typed validation summaries and release native-allocated
strings internally. An advertised or compiled wire profile is not proof of a
connected or certified provider.

## Example

```java
import com.orderflow.bindings.EngineConfig;
import com.orderflow.bindings.OrderflowEngine;
import com.orderflow.bindings.Symbol;

try (OrderflowEngine engine = new OrderflowEngine(null, EngineConfig.defaults())) {
    engine.start();
    Symbol symbol = new Symbol("CME", "ESM6", 10);
    engine.pollOnce(0);
    String snapshotJson = engine.analyticsSnapshot(symbol);
    System.out.println(snapshotJson);
}
```

See [C ABI runtime and market data](c-abi-runtime.md) for ownership and buffer
semantics, and [Java execution API](java-execution.md) for order entry.
