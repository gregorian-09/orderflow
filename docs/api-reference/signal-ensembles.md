# Signal Ensembles

An ensemble combines independent signal outputs into one decision using
explicit vote, conflict, and veto policies. It consumes snapshots or
explanations that the host already evaluated. The output uses the shared
[`SignalState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L15) variants
[`LongBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L19),
[`ShortBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L21),
[`Neutral`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L17), or
[`Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L23). The evaluator
does not run child models,
validate their quality, stabilize their outputs, or submit orders.

```mermaid
flowchart LR
    A[Child signal snapshots] --> V[Normalize votes and weights]
    V --> F[Filter blocked and low-confidence votes]
    F --> P{Veto policy}
    P -->|veto present| O[Neutral or Blocked]
    P -->|no veto| R{Majority, quorum, or weighted rule}
    R --> C[Resolve conflict]
    C --> D[SignalEnsembleDecision]
    D --> X[Optional child and aggregate explanations]
```

## Build votes

Each [`SignalEnsembleVote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L131)
has a child [`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L133),
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L135),
[`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L137),
[`weight_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L139),
[`quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L141), and
explicit [`veto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L143) flag.
[`SignalEnsembleVote::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L148)
defaults weight to 10,000 bps, flags to zero, and marks a blocked state as a
veto. [`from_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L160)
and [`from_explanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L172)
copy the corresponding signal identity, state, confidence, and quality flags;
both default the weight and set veto when the child is blocked.

Adjust a vote with [`with_weight_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L184),
[`with_quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L190),
or [`with_veto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L196). During
evaluation, confidence and weight are each capped at 10,000 bps. Weight affects
weighted scores only; majority and quorum rules count each eligible directional
vote once, even if its weight is zero.

## Configure the decision

[`SignalEnsemblePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L62)
contains [`rule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L64),
[`conflict_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L66),
[`veto_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L68), and
[`min_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L70).
Use [`majority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L75),
[`quorum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L85), or
[`weighted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L93), then adjust
policies with [`with_conflict_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L101),
[`with_veto_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L110), and
[`with_min_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L116).
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L122) is majority
with neutral-on-tie conflict handling, block-on-veto, and no confidence floor.

The [`SignalEnsembleDecisionRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L17)
variants are [`Majority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L20),
[`Quorum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L22), and
[`Weighted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L27):

- **Majority** selects the side with more eligible directional votes. Neutral
  votes do not count toward either side.
- **Quorum** selects a side only if it has at least `min_votes` and at least
  one vote. If both sides meet quorum, the conflict policy resolves the
  evidence. A zero quorum still requires a nonzero side count.
- **Weighted** compares each side's sum of `confidence_bps * weight_bps / 10_000`
  using integer division. A side must have a nonzero score and meet
  `min_score_bps`; if both sides meet it, the larger score wins.

When both directional sides tie, the
[`SignalEnsembleConflictPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L36)
selects [`NeutralOnTie`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L39),
[`HighestConfidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L41), or
[`HighestWeightedScore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L43).
Highest confidence compares the maximum single-child confidence on each side;
an equal maximum remains neutral. Highest weighted score compares the side
score sums. Under the weighted decision rule, score comparison already picks a
strictly larger side before conflict resolution, so a true weighted-score tie
remains neutral under all three policies.

The [`SignalEnsembleVetoPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L49)
variants are [`Ignore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L51),
[`NeutralOnVeto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L53), and
[`BlockOnVeto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L56). The default
blocks when any vote has `veto: true`. Veto detection happens before directional
selection and is independent of confidence eligibility: a low-confidence or
blocked child marked as a veto still activates a veto-aware policy. `Ignore`
leaves the vote in `veto_votes` metrics but continues to normal selection.

## Evaluation behavior

Call [`evaluate_signal_ensemble`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L313)
with a static ensemble [`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L314),
the vote slice, and policy. The result is
[`SignalEnsembleDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L248),
which contains [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L250),
[`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L252),
[`conflict`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L254), and
[`veto_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L256).

An empty vote slice returns neutral with zero confidence and reason
`ensemble_no_votes`. With a veto applied, the result uses the configured
neutral or blocked state, zero confidence, the OR of all child quality flags,
conflict `Veto`, and `veto_applied: true`. Otherwise the selected snapshot's
quality flags are also the bitwise OR of every child's flags, including blocked
and confidence-filtered votes.

The snapshot's confidence is not the weighted selection score. A long or short
result uses the arithmetic mean confidence of eligible votes on that side. A
neutral result uses the mean confidence of eligible neutral votes when any
exist; otherwise it uses the mean confidence across all eligible votes. A
blocked result has zero confidence. The free-form `reason` contains the chosen
rule, long/short counts and scores, and conflict label; use the typed result
fields for program logic rather than parsing that string.

[`SignalEnsembleMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L218)
reports [`total_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L220),
[`eligible_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L222),
[`long_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L224),
[`short_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L226),
[`neutral_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L228),
[`blocked_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L230),
[`veto_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L232),
[`aggregate_quality_flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L234),
[`long_weighted_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L236),
[`short_weighted_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L238),
[`neutral_weighted_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L240),
and [`average_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L242).
Blocked votes are counted but not eligible. Votes below the confidence floor
are also ineligible, while their quality flags and explicit veto flags are
still included in the aggregate metrics.

[`SignalEnsembleConflict`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L205)
classifies [`None`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L208),
[`Tie`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L210), or
[`Veto`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L212). `Tie` is used
when a conflict remains unresolved as neutral; a conflict resolved to a
directional side reports `None`.

## Explanations

For child explanations, use
[`evaluate_signal_ensemble_explanations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L374).
It converts each explanation to a vote and applies the corresponding entry in
`weights_bps`; missing weight entries default to 10,000 bps and extra entries
are unused. The input explanations are retained in order.

The result is [`SignalEnsembleExplanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L262),
with a [`decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L264) and
the original [`children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L266).
Construct one directly with
[`SignalEnsembleExplanation::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L271).
Its [`explanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L276)
method returns a compact [`SignalExplanation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L281)
with reason codes [`EnsembleLongSelected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L116),
[`EnsembleShortSelected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L118),
[`EnsembleVetoApplied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L122),
or [`EnsembleNoSelection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/explanation.rs#L120).
It adds total, eligible, long, short, and veto vote counts plus average child
confidence. The detailed child explanations remain available separately in
`children`.

```rust
use of_core::SignalState;
use of_signals::{
    evaluate_signal_ensemble, SignalEnsemblePolicy, SignalEnsembleVote,
};

fn main() {
    let votes = [
        SignalEnsembleVote::new("fast_a", SignalState::LongBias, 6_000),
        SignalEnsembleVote::new("fast_b", SignalState::LongBias, 6_000),
        SignalEnsembleVote::new("risk_model", SignalState::ShortBias, 9_000),
    ];
    let policy = SignalEnsemblePolicy::weighted(8_000);
    let decision = evaluate_signal_ensemble("combined_v1", &votes, policy);

    assert_eq!(decision.snapshot.state, SignalState::LongBias);
    assert_eq!(decision.metrics.long_weighted_score_bps, 12_000);
    assert_eq!(decision.snapshot.confidence_bps, 6_000);
}
```

The two long votes produce a weighted score of 12,000 bps, which exceeds the
single short score of 9,000 bps. The output confidence remains the long side's
mean child confidence of 6,000 bps.

## Host responsibilities

Ensemble evaluation is a pure transformation of the supplied votes. It does
not call child `SignalModule` implementations, apply a child's quality gate,
check runtime readiness, or add hysteresis/debounce/cooldown. The host must
collect current child outputs in the intended order, decide what child quality
flags mean, apply any required readiness and admission checks, and use the
ensemble snapshot as input to its own downstream policy. An ensemble decision
is not itself an execution instruction.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`SignalEnsembleDecisionRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L17)

| Variant field | Meaning |
| --- | --- |
| [`Quorum.min_votes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L24) | Minimum directional votes required to select a side. |
| [`Weighted.min_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/models/ensemble.rs#L29) | Minimum weighted score in basis-point units. |

## See also

- [Signal Contracts and Built-ins](signal-contracts-and-builtins.md) for child
  model contracts and registry configuration.
- [Signal Stabilization and Explanations](signal-stabilization-and-explanations.md)
  for transition filtering and structured reason data.
- [Signal Replay Validation](signal-replay-validation.md) for replay-based
  scoring of output snapshots.
