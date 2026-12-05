# Signal Shadow Comparison

Shadow comparison records what a production signal and a candidate signal would have emitted for the same event, then summarizes agreement, confidence difference, and optional markout outcomes. It is useful for evaluating a model change before routing candidate output into a strategy. This API does not execute either signal, coordinate event alignment, publish a trading decision, or establish that a candidate is safe to deploy.

## Run modes

[`SignalRunMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L18) describes the host's intended treatment of a signal result:

| Mode | Evaluate | Publish for trading | Record input | Record output |
| --- | --- | --- | --- | --- |
| [`Active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L21) | Yes | Yes | Yes | Yes |
| [`Shadow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L23) | Yes | No | Yes | Yes |
| [`RecordOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L25) | No | No | Yes | No |
| [`Disabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L27) | No | No | No | No |

[`SignalRunModeDecision::from_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L48) turns a mode into those four Boolean behaviors. This is a description for the host to apply; it does not itself run, record, or suppress a signal. In particular, a host must ensure a [`Shadow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L23) output cannot flow into order authorization.

## Construct a comparison sample

[`SignalShadowSample::compare`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L112) takes the event index and the two already-produced [`SignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L28)s. It sets [`disagreement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L99) when the snapshots' [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L32)s differ and computes [`confidence_delta_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L101) as candidate [`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L34) minus production confidence. Default modes are [`Active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L21) for production and [`Shadow`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L23) for the candidate. The sample initially has no [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L89) or [`markout_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L103) label.

Add an exchange timestamp with [`with_ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L136), override the recorded modes with [`with_modes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L142), and score later against a [`SignalMarkoutDirection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L18) using [`with_markout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L153). Markout scoring follows [`score_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L719): [`LongBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L19) predicts [`Up`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L20), [`ShortBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L21) predicts [`Down`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L22), and [`Neutral`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L17) or [`Blocked`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L23) has no directional prediction. A [`Flat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/validation.rs#L24) markout produces no correctness result, so it is not counted as a correct or incorrect directional call.

```rust
use of_signals::{SignalMarkoutDirection, SignalShadowSample, SignalSnapshot};

fn compare_event(
    event_index: usize,
    production: SignalSnapshot,
    candidate: SignalSnapshot,
) -> SignalShadowSample {
    SignalShadowSample::compare(event_index, production, candidate)
        .with_ts_exchange_ns(1_735_689_600_000_000_000)
        .with_markout(SignalMarkoutDirection::Up)
}
```

The snapshots must refer to the same event horizon and compatible input context. This helper records the supplied index and timestamp; it does not verify that both snapshots were generated from identical market data.

## Configure retention and record samples

[`SignalShadowComparisonConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L170) controls whether the final report includes individual samples. Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L177) constructor and [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L190) set [`store_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L172) to `false`. Enable it through [`with_store_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L184) when sample details should be retained.

[`SignalShadowRecorder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L290) provides incremental collection. Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L297), append samples with [`record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L315), inspect the slice through [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L310), produce a report with [`report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L320), or discard the collection with [`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L325). The recorder stores samples in an ordinary `Vec`; it has no size limit, time window, automatic flush, or external persistence. Hosts collecting long-running streams should rotate or clear the recorder at a bounded interval.

```rust
use of_signals::{SignalShadowComparisonConfig, SignalShadowRecorder};

let config = SignalShadowComparisonConfig::new().with_store_samples(true);
let mut recorder = SignalShadowRecorder::new(config);
// After constructing each sample from aligned snapshots:
// recorder.record(sample);
// let report = recorder.report();
```

## Read a comparison report

For already-retained samples, [`SignalShadowComparisonReport::from_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L232)
builds the report directly under [`SignalShadowComparisonConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L170). It recomputes aggregate agreement/accuracy from the supplied slice; it does not verify sample provenance or sequence completeness.

[`SignalShadowComparisonReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L199) counts each supplied sample as one comparison. Thus [`total_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L203) and [`compared_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L205) are currently equal. Agreement and disagreement use the sample's recorded [`disagreement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L99) Boolean. Directional counts classify [`LongBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L19) and [`ShortBias`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L21); they do not require an attached markout. [`production_correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L105) and [`candidate_correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L107) count only when their values are `Some(true)`. “Only correct” counters require the other side to be explicitly `Some(false)`; missing labels do not count as an error.

| Report value | Meaning |
| --- | --- |
| [`state_agreements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L207), [`state_disagreements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L209) | Same or different state, based on the sample's `disagreement` value. |
| [`production_directional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L211), [`candidate_directional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L213) | Number of directional states for each side. |
| [`both_directional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L215) | Samples where both sides are directional. |
| [`production_correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L217), [`candidate_correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L219) | Number of labeled samples where that side matched the markout. |
| [`production_only_correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L221), [`candidate_only_correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L223) | Samples where one side is correct and the other is explicitly incorrect. |
| [`average_confidence_delta_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L225) | Integer average of candidate-minus-production confidence over all samples. |
| [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L227) | Copies of input samples only when `store_samples` is enabled. |

[`agreement_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L240) divides agreements by compared samples. [`production_accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L245) and [`candidate_accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L250) divide correct labeled predictions by that side's directional prediction count. Each returns `None` when its denominator is zero. The confidence delta is signed; positive means candidate confidence averaged higher, not that the candidate was more accurate.

[`json_summary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L255) exports totals, disagreement count, rates, exclusive correctness counts, and average confidence delta. It omits retained sample details and several full-report counters. Use the report fields when those details are needed.

## Example: stage a candidate comparison

The host evaluates both modules against the same analytics event, records a sample, and attaches the chosen outcome label once its markout horizon is available. This function handles the collection step after the host has obtained both snapshots:

```rust
use of_signals::{
    SignalMarkoutDirection, SignalShadowComparisonConfig, SignalShadowRecorder,
    SignalShadowSample, SignalSnapshot,
};

fn record_comparison(
    recorder: &mut SignalShadowRecorder,
    index: usize,
    ts_exchange_ns: u64,
    production: SignalSnapshot,
    candidate: SignalSnapshot,
    later_markout: Option<SignalMarkoutDirection>,
) {
    let mut sample = SignalShadowSample::compare(index, production, candidate)
        .with_ts_exchange_ns(ts_exchange_ns);
    if let Some(direction) = later_markout {
        sample = sample.with_markout(direction);
    }
    recorder.record(sample);
}

fn main() {
    let mut recorder = SignalShadowRecorder::new(
        SignalShadowComparisonConfig::new().with_store_samples(true),
    );
    // The host calls record_comparison when aligned snapshots and, later,
    // the selected markout outcome are available.
    let report = recorder.report();
    println!("{}", report.json_summary());
}
```

This is a report workflow, not a strategy promotion rule. Deployment still requires the host's independent safety checks, operational review, and chosen evaluation criteria.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`SignalRunModeDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L33)

| Field | Meaning |
| --- | --- |
| [`mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L35) | Run mode that produced this decision. |
| [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L37) | Whether the signal should be evaluated. |
| [`record_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L41) | Whether input/features should be recorded. |
| [`record_output`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L43) | Whether output should be recorded. |
| [`publish_for_trading`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L39) | Whether signal output may affect trading decisions. |

### [`SignalShadowSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L85)

| Field | Meaning |
| --- | --- |
| [`event_index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L87) | Event index where both signals were compared. |
| [`production`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L91) | Production signal snapshot. |
| [`candidate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L93) | Candidate/shadow signal snapshot. |
| [`production_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L95) | Production run mode. |
| [`candidate_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L97) | Candidate run mode. |

### [`SignalShadowComparisonReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L199)

| Field | Meaning |
| --- | --- |
| [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/shadow.rs#L201) | Report configuration. |

## See also

- [Signal replay validation](signal-replay-validation.md) — construct forward markout labels and review sample-level validation warnings.
- [Signal calibration and outcomes](signal-calibration-and-outcomes.md) — map confidence values to empirical outcomes and inspect calibration drift.
- [Signal stabilization and explanations](signal-stabilization-and-explanations.md) — filter transitions and inspect reasons behind emitted states.
