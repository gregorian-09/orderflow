# Signal Replay Validation

Replay validation measures how a signal's directional outputs compare with
later prices in an ordered historical sequence. It is a scoring harness, not a
trade simulator: it does not model order submission, fills, fees, slippage,
market impact, venue behavior, or future market conditions.

```mermaid
flowchart LR
    E[Ordered analytics event i] --> S[Feed event to signal]
    S --> O[Capture current SignalSnapshot]
    E --> L[Read price at i + horizon]
    L --> M[Label future markout]
    O --> C[Compare directional prediction and label]
    M --> C
    C --> R[Counts, optional samples, warnings]
```

The harness first updates the signal with the current event and captures its
[`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28). It then
uses the price from a future event as the markout label. This ordering keeps
future prices out of the signal input at the time of prediction.

## Input and horizon

Use [`validate_signal_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L460)
when the input is a slice of [`AnalyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L112)
values. For timestamp checks, wrap analytics in
[`SignalReplayEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L53)
and call [`validate_signal_replay_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L471).
Each replay event's [`analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L55)
is fed to the signal; optional [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L57)
provides the exchange timestamp used for monotonicity checks. Build events with
[`SignalReplayEvent::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L62)
or [`with_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L70).

[`SignalValidationConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L84)
controls scoring:

| Field | Meaning |
| --- | --- |
| [`markout_horizon_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L86) | Number of events ahead used as the outcome price. It is not a time duration. |
| [`flat_price_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L88) | Absolute price change at or below which the outcome is labeled flat. Negative values are treated as zero. |
| [`min_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L90) | Confidence floor for considering a long or short output a directional prediction. |
| [`store_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L92) | Whether per-event `SignalValidationSample` values are retained. |
| [`check_monotonic_timestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L94) | Whether supplied exchange timestamps are checked for backward movement. |

[`SignalValidationConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L99)
sets the horizon and defaults the flat threshold and minimum confidence to zero,
sample retention to false, and timestamp checking to true. The
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L141)
configuration uses a one-event horizon. Set options with
[`with_flat_price_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L110),
[`with_min_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L116),
[`with_store_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L122),
and [`with_check_monotonic_timestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L128).

For event index `i` and normalized horizon `h`, the harness evaluates the
signal at `i` and labels it using `last_price` at `i + h`. A configured horizon
of zero is normalized to one event and adds a
[`ZeroMarkoutHorizon`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L154)
warning. The original zero remains visible in the report's config. With `N`
events and horizon `h`, the final `min(h, N)` events do not have future labels;
each increments the missing-markout count and receives a
[`MissingMarkout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L156)
warning. An empty input produces an
[`EmptyInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L152)
warning and zero evaluated events.

Prices and thresholds use the same integer price units as the supplied
analytics. They are host-defined. Validation does not infer a tick size or
convert currencies.

## Markout labels and predictions

[`SignalMarkoutDirection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L18)
is [`Up`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L20),
[`Down`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L22), or
[`Flat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L24). Given
`change = future_price - entry_price` and `t = max(flat_price_threshold, 0)`,
[`from_price_change`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L29)
labels `Up` when `change > t`, `Down` when `change < -t`, and `Flat` at either
boundary or between them. [`as_str`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L41)
returns the lowercase labels.

Only [`SignalState::LongBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L19)
and [`SignalState::ShortBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L21)
can produce a directional prediction. They map to `Up` and `Down` respectively
when confidence meets `min_confidence_bps`. A
[`Neutral`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L17) or
[`Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L23) state, or a
directional state below the confidence floor, has no prediction. Flat outcomes
also have no boolean correctness result, even when the signal made a
directional prediction.

## Samples and report

When sample retention is enabled,
[`SignalValidationSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L176)
contains the source [`event_index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L178),
future [`markout_event_index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L180),
signal [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L182),
[`entry_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L184),
[`markout_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L186),
[`price_change`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L188),
[`markout_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L190),
optional [`predicted_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L192),
and optional [`correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L194).
Samples are stored only for events with a future markout. Set `store_samples`
false to keep aggregate counts without retaining each output and price pair.

[`SignalValidationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L200)
provides the following fields:

| Field | Meaning |
| --- | --- |
| [`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L202) | ID from the first snapshot, if at least one event was evaluated. |
| [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L204) | Configuration supplied to this run, including a zero horizon before normalization. |
| [`evaluated_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L206), [`labeled_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L208), [`missing_markouts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L210) | Evaluation, successful label, and unavailable future-label counts. |
| [`directional_predictions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L212), [`long_predictions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L214), [`short_predictions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L216) | Directional outputs included by the confidence threshold and their sides. |
| [`neutral_predictions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L218), [`blocked_predictions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L220) | Non-directional signal states observed. |
| [`correct_directional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L222), [`incorrect_directional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L224) | Directional predictions matching or disagreeing with a non-flat label. |
| [`flat_markouts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L226) | Labeled outcomes inside the flat threshold. |
| [`average_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L228) | Integer average across every evaluated snapshot, including those without a markout. |
| [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L230), [`warnings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L232) | Retained scored samples and run warnings. |

[`directional_accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L237)
returns `None` when there are no directional predictions; otherwise it returns
`correct_directional / directional_predictions` in basis points, using integer
division. The denominator includes directional predictions whose markout was
flat, while flat outcomes do not increment either the correct or incorrect
counter. Read [`flat_markouts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L226)
alongside this score. [`label_coverage_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L245)
is `labeled_events / evaluated_events` in basis points and returns `None` when
no events were evaluated. [`has_warnings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L253)
reports whether the warnings vector is nonempty.

The report carries [`SignalValidationWarning`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L150)
values. [`EmptyInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L152)
and [`ZeroMarkoutHorizon`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L154)
describe run-level inputs; [`MissingMarkout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L156)
records unavailable future labels. The warning enum also includes
[`NonMonotonicTimestamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L163),
which records the event index and both timestamps. A timestamp decrease adds a
warning and validation continues; it does not reject or reorder events. The
plain analytics-slice function has no timestamp values to inspect, even though
the config defaults timestamp checking on. Use replay events with timestamps
when you need that check. Equal timestamps are accepted.

## Harness lifecycle and JSON output

[`SignalValidationHarness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L409)
stores a copy of [`SignalValidationConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L84).
Use [`SignalValidationHarness::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L415),
[`validate_signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L430),
or [`validate_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L439)
when reusing a configured harness. The free functions are convenient for a
single replay.

Validation mutates the supplied signal and leaves it in the state reached after
the final replay event. It does not clone or reset the module. Use a fresh
signal instance for independent replay runs, or explicitly reset the module
through its own API where available. Input order is used as given; timestamp
warnings do not sort or repair it.

[`json_summary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L258)
returns compact aggregate JSON. [`json_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L313)
returns schema-versioned JSON with configuration, aggregate counts, retained
samples, and warning details. Its `valid: true` indicates that the report
payload was produced; it is not a pass/fail claim about the model. These
serializations are convenient for notebooks and bindings, while the typed
report remains the Rust contract.

```rust
use of_core::AnalyticsSnapshot;
use of_signals::{
    validate_signal_replay, DeltaMomentumSignal, SignalValidationConfig,
};

fn main() {
    let events = [
        AnalyticsSnapshot { delta: 120, last_price: 100, ..Default::default() },
        AnalyticsSnapshot { delta: 140, last_price: 102, ..Default::default() },
        AnalyticsSnapshot { delta: 160, last_price: 101, ..Default::default() },
    ];
    let mut signal = DeltaMomentumSignal::default();
    let config = SignalValidationConfig::new(1)
        .with_flat_price_threshold(0)
        .with_store_samples(true);
    let report = validate_signal_replay(&mut signal, &events, config);

    assert_eq!(report.evaluated_events, 3);
    assert_eq!(report.labeled_events, 2);
    assert_eq!(report.missing_markouts, 1);
}
```

The example evaluates all three snapshots and retains two samples. The final
snapshot has no event one step ahead to label. The example demonstrates the
harness's counts only; it does not establish that the model is profitable or
ready for live use.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`SignalValidationWarning`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L150)

| Variant field | Meaning |
| --- | --- |
| [`MissingMarkout.event_index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L158) | Event index without enough future observations. |
| [`NonMonotonicTimestamp.event_index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L165) | Event index where non-monotonic time was detected. |
| [`MissingMarkout.requested_horizon_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L160) | Requested future horizon in events. |
| [`NonMonotonicTimestamp.previous_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L167) | Previous exchange timestamp. |
| [`NonMonotonicTimestamp.current_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L169) | Current exchange timestamp. |

## See also

- [Signal Contracts and Built-ins](signal-contracts-and-builtins.md) for the
  signal module contract and built-in model definitions.
- [Signal Stabilization and Explanations](signal-stabilization-and-explanations.md)
  for transition filtering and structured reasons.
- [Runtime Analytics and Signal Queries](runtime-analytics.md) for signal
  evaluation in the runtime.
