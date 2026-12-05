# Evaluate a Signal

Use the runtime when a signal should update as market events arrive. The
[`Engine`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L47) owns a market
adapter and a signal implementation. Its [`Engine::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L95)
constructor takes an [`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L24),
an adapter, and a [`SignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L24).

This example uses the built-in
[`MockAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L11)
and [`DeltaMomentumSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L19),
constructed with [`DeltaMomentumSignal::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/builtin.rs#L26).
It ingests one external trade directly, then reads the symbol's analytics and
signal snapshots.

```rust
use of_adapters::MockAdapter;
use of_core::{DataQualityFlags, Side, SymbolId, TradePrint};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new(
        EngineConfig::default(),
        MockAdapter::default(),
        DeltaMomentumSignal::new(1),
    );
    engine.start()?;

    let symbol = SymbolId {
        venue: "SIM".to_owned(),
        symbol: "ES".to_owned(),
    };
    engine.ingest_trade(
        TradePrint {
            symbol: symbol.clone(),
            price: 5_000,
            size: 2,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1_000_000_000,
            ts_recv_ns: 1_000_000_010,
        },
        DataQualityFlags::NONE,
    )?;

    let analytics = engine.analytics_snapshot(&symbol).expect("trade was ingested");
    let signal = engine.signal_snapshot(&symbol).expect("signal was evaluated");
    println!("delta={} signal={:?}", analytics.delta, signal.state);
    engine.stop();
    Ok(())
}
```

The direct-ingest path calls [`Engine::ingest_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L707).
The runtime applies it to analytics and evaluates the configured signal; the
consumer reads the results through
[`Engine::analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L768)
and [`Engine::signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1192).
[`DataQualityFlags::NONE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L47)
means no quality flags were supplied for this example; it is not source
certification or trading permission.

[`Side::Ask`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L28) currently increases
the accumulator's buy volume and delta, despite the brief
[`Side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L24) enum comment describing
Ask as the sell side. Verify the provider
mapping before relying on directional signals. The signal itself only reports
model state: it does not submit an order or evaluate an execution route.

For an adapter-driven path, replace direct ingest with
[`Engine::subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L614)
and [`Engine::poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs#L95).
Continue to [Submit and Reconcile an Order](submit-and-reconcile-an-order.md)
only after the host has defined its policy for turning a signal into order
intent.
