# Market Regime Classification

[`RegimeClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L98)
assigns one threshold-based label to a market observation and returns a stress
score. It is a stateless classifier: it does not smooth labels over time,
collect measurements, or select a trading action.

The types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Spread,
volatility, toxicity, imbalance, and stress values use basis-point scales.

## Input

[`RegimeInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L33)
contains [`spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L34),
[`volatility_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L35),
[`toxicity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L36), and
[`imbalance_abs_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L37).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L42)
and read values through [`spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L57),
[`volatility_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L62),
[`toxicity_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L67), and
[`imbalance_abs_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L72).
This value constructor does not validate ranges or require values to be
normalized to 10,000 bps.

## Classify a snapshot

[`RegimeClassifier::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L108)
accepts thresholds for quiet volatility, volatile volatility, wide spread,
toxicity, and absolute imbalance. It performs no threshold validation. The
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L152)
thresholds are 5, 50, 25, 7,500, and 7,500 bps, respectively. Call
[`classify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L125) to produce a
[`RegimeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L79), which
stores [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L80) and
[`stress_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L81), accessible
through [`kind()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L84) and
[`stress_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L91).

[`RegimeKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L18) is
`#[non_exhaustive]`; downstream Rust matches need a fallback arm. The
classifier applies labels in this strict priority order:

1. [`Toxic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L26) when toxicity
   is at least the toxicity threshold.
2. [`Illiquid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L28) when
   spread is at least the wide-spread threshold **or** absolute imbalance is
   at least its threshold.
3. [`Volatile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L24) when
   volatility is at least the volatile threshold.
4. [`Quiet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L20) when
   volatility is at most the quiet threshold **and** spread is exactly zero.
5. [`Normal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L22) otherwise.

Because this is an ordered decision, a toxic input is labelled toxic even when
it also meets the illiquid or volatile conditions. `stress_bps` takes the
maximum of volatility capped at 10,000, toxicity, absolute imbalance, and
spread capped at 10,000. The toxicity and imbalance inputs themselves are not
capped by this method, so their `u16` values can cause the returned stress
score to exceed 10,000.

## Example

The priority behavior below is covered by
[`regime_classifier_prioritizes_toxicity_and_illiquidity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L488):

```rust
use of_analytics::{RegimeClassifier, RegimeInput, RegimeKind};

let classifier = RegimeClassifier::default();
let toxic = classifier.classify(RegimeInput::new(1, 10, 8_000, 0));
assert_eq!(toxic.kind(), RegimeKind::Toxic);

let illiquid = classifier.classify(RegimeInput::new(50, 10, 0, 0));
assert_eq!(illiquid.kind(), RegimeKind::Illiquid);

let volatile = classifier.classify(RegimeInput::new(1, 100, 0, 0));
assert_eq!(volatile.kind(), RegimeKind::Volatile);
```

## Limits and related references

Callers own the meaning, timing, and normalization of the inputs. A single
classification has no hysteresis, prior-state requirement, or confidence
interval. For a richer set of independent trend, liquidity, spread, and session
labels, see [composite regime classification](composite-regime-classification.md).

- [Toxicity and VPIN](toxicity-and-vpin.md) documents one possible source of
  toxicity input.
- [Volatility and noise](volatility-and-noise.md) describes volatility
  estimators whose values can feed this classifier.
