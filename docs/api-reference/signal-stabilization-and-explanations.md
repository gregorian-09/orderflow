# Signal Stabilization and Explanations

A signal model can change its requested state on every analytics update. The
optional stabilizer filters rapid or low-confidence transitions and returns
both the request and the value the host should consume. Structured explanations
make model inputs, thresholds, and reasons inspectable on audit or UI paths.

```mermaid
flowchart LR
    M[Signal model snapshot] --> R[Requested state]
    R --> P{Stabilization policies}
    P -->|accepted| O[Emitted requested state]
    P -->|suppressed| H[Previous emitted state or neutral]
    R --> X[Structured explanation]
    O --> C[Host consumer]
    H --> C
```

The stabilizer is an independent helper: the host feeds it snapshots and must
use the returned emitted snapshot. It does not alter the model's own
[`SignalModule::snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L28),
call its quality gate, or submit orders.

## Stabilize transitions

Create [`SignalStabilizer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L15)
with [`SignalStabilizer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L27)
for disabled policies, or configure it with
[`SignalStabilizer::with_policies`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L36).
The policy getters [`hysteresis`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L53),
[`debounce`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L58), and
[`cooldown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L63) return
the values in effect. [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L73)
clears emitted state, pending confirmation, and transition timing.

Pass each requested [`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28)
to [`stabilize`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/stabilizer.rs#L81)
with `now_ns`, a monotonically increasing timestamp in nanoseconds from one
consistent clock. The return value is a
[`StabilizedSignal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L47):
[`requested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L49) is the
model output, [`emitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L51)
is the snapshot the caller should forward,
[`accepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L53)
reports whether the request was emitted,
[`suppression_reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L55)
identifies a filter, and
[`transition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L57)
classifies the request relative to the previously emitted state.

[`SignalTransitionKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L17)
classifies [`None`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L19),
[`Entry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L21),
[`Exit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L23),
[`Reversal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L25), or
[`StateChange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L27).
The class is determined from the last emitted state; a suppressed candidate
does not become the baseline for the next transition.

### Hysteresis

[`HysteresisPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L510)
compares requested confidence with a minimum for entry
([`min_entry_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L512)),
exit ([`min_exit_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L514)),
or direct reversal
([`min_reversal_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L516)).
Configure thresholds with [`HysteresisPolicy::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L521)
or the field-specific builders
[`with_entry_confidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L539),
[`with_exit_confidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L545),
and [`with_reversal_confidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L551).
The default [`disabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L534)
policy sets every threshold to zero. A non-directional state change uses the
entry threshold in the current implementation.

### Debounce

[`DebouncePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L566)
requires a candidate to remain stable for both the configured number of
confirming events
([`confirming_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L568))
and the configured duration in nanoseconds
([`confirming_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L570)).
Use [`DebouncePolicy::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L575)
or [`disabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L583),
which is one confirming event and zero elapsed time. A pending candidate is
matched by module ID and state; changes to its reason or confidence do not
restart the confirmation. A different state or module begins a new pending
candidate.

### Cooldown

[`CooldownPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L602)
defines nanosecond cooldowns after an accepted entry
([`after_entry_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L604)),
exit ([`after_exit_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L606)),
or reversal ([`after_reversal_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L608)).
Set them with [`CooldownPolicy::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L613);
zero durations disable cooldown. The cooldown selected for a subsequent
transition is based on the type of the last accepted transition. Elapsed time
uses saturating subtraction, so a clock value earlier than the stored
transition time does not wrap around.

### Evaluation order and blocking

For each request, the stabilizer classifies its transition and applies
hysteresis, cooldown, then debounce. If a request is suppressed, the emitted
value remains the last accepted snapshot. Before the first accepted snapshot,
the stabilizer emits a neutral-like snapshot with the requested confidence and
quality flags and reason `stabilizer_pending`.

A requested [`SignalState::Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L23)
is accepted immediately and bypasses the three suppression policies. This
preserves an explicit block from a quality or risk gate. Hosts should still
apply their readiness and execution admission checks around the result.

| Suppression result | Meaning |
| --- | --- |
| [`SignalSuppressionReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L33)::[`None`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L35) | The request was accepted. |
| [`Hysteresis`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L37) | Confidence was below the transition threshold. |
| [`CooldownActive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L41) | The previous accepted transition's cooldown has not elapsed. |
| [`DebouncePending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L39) | The candidate has not met both confirmation conditions. |

## Structured explanations

[`SignalExplanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L281)
is an owned diagnostic description of a signal snapshot. It contains
[`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L283),
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L285),
[`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L287),
[`quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L289),
machine-readable [`reason_code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L291),
human-readable [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L293),
observed [`inputs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L295),
configured [`thresholds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L297),
and [`confidence_components`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L299).
It can allocate for strings and vectors, so the built-in modules expose it as
an optional diagnostic path rather than replacing the hot-path snapshot.

[`SignalReasonCode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L68)
provides a stable machine-readable category and
[`SignalReasonCode::as_str`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L135)
returns its string form. Codes include model outcomes such as
[`DeltaMomentumPositive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L72),
gate outcomes such as [`QualityBlocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L124),
and suppression outcomes such as
[`StabilizerHysteresis`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L126).
Use the code for programmatic grouping and the free-form reason for display;
the reason string is not a stable machine key.

Build explanations from a snapshot with
[`SignalExplanation::from_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L326)
or construct one with [`SignalExplanation::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L304).
Append typed evidence using
[`SignalInputValue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L186),
[`SignalThreshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L223),
and [`SignalConfidenceComponent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L260),
then the [`with_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L338),
[`with_threshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L344),
and [`with_confidence_component`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L350)
builders. [`to_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L360)
serializes compact JSON without a JSON library.

A [`SignalInputValue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L186)
stores [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L188) and
[`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L190), with
typed constructors such as [`integer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L200)
and [`float`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L205).
[`SignalThreshold`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L223)
likewise stores [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L225)
and configured [`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L227). A
[`SignalConfidenceComponent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L260)
stores its contributor [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L262)
and [`value_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L264).
These are explanatory records; the stabilizer does not infer them from model
internals.

```rust
use of_core::AnalyticsSnapshot;
use of_signals::{DeltaMomentumSignal, SignalModule};

fn main() {
    let mut signal = DeltaMomentumSignal::default();
    signal.on_analytics(&AnalyticsSnapshot { delta: 125, ..Default::default() });
    let explanation = signal.latest_explanation().expect("built-in explanation");
    println!("{}", explanation.to_json());
}
```

Modules can expose explanations through
[`ExplainableSignalModule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L405).
The base [`SignalModule::latest_explanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/contracts/foundation.rs#L36)
remains optional and defaults to `None`, preserving compatibility for existing
implementations. Built-in explainable modules override it. The runtime's
[`signal_explanation_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L1204)
query returns the latest cached explanation for a symbol when available and
when any configured consumer readiness check permits the query.

[`SignalExplanationMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L370)
lets a host select [`Always`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L373)
or [`TransitionsOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L375).
[`should_emit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L380)
and [`should_emit_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L392)
compare only the signal state. A changed confidence, reason, or explanation
input with the same state does not count as a transition. The mode is a helper;
the host decides when to call it and store or export the explanation.

```rust
use of_core::{AnalyticsSnapshot, SignalState};
use of_signals::{
    CooldownPolicy, DebouncePolicy, DeltaMomentumSignal, HysteresisPolicy,
    SignalModule, SignalStabilizer,
};

fn main() {
    let mut model = DeltaMomentumSignal::default();
    let mut stabilizer = SignalStabilizer::with_policies(
        HysteresisPolicy::new(400, 200, 600),
        DebouncePolicy::new(2, 0),
        CooldownPolicy::new(1_000_000_000, 0, 1_000_000_000),
    );

    for (now_ns, delta) in [(10, 120), (20, 130)] {
        let analytics = AnalyticsSnapshot { delta, ..Default::default() };
        model.on_analytics(&analytics);
        let outcome = stabilizer.stabilize(model.snapshot(), now_ns);
        if outcome.accepted {
            assert_eq!(outcome.emitted.state, SignalState::LongBias);
        }
    }
}
}
```

In the example, the first long request is pending because debounce requires two
matching events. The second matching request is emitted. The caller uses
`outcome.emitted` for downstream decisions and can separately record
`outcome.requested`, `outcome.transition`, and `outcome.suppression_reason` for
diagnostics.

## See also

- [Signal Contracts and Built-ins](signal-contracts-and-builtins.md) for model
  traits, registry configuration, and lifecycle metadata.
- [Runtime Analytics and Signal Queries](runtime-analytics.md) for runtime
  signal updates and per-symbol queries.
- [Runtime Observability](runtime-observability.md) for signal summaries and
  runtime health telemetry.
