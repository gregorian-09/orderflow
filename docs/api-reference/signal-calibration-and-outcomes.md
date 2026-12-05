# Signal Calibration and Outcomes

Calibration compares a signal's confidence with observed outcomes. It can
summarize confidence bins, overall accuracy, regime-specific results, and
changes from a baseline. It consumes realized outcome records; it does not fit
a curve automatically or change a live signal unless the host applies a
calibrator.

```mermaid
flowchart LR
    V[Retained validation samples or realized outcomes] --> R[SignalOutcomeRecord]
    R --> B[Confidence bins and regime summaries]
    B --> E[Calibration report and ECE]
    E --> D[Compare current report with baseline]
    C[Host-supplied calibration curve] --> X[Calibrated confidence]
    X --> R
```

## Confidence calibrators

[`SignalConfidenceCalibrator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L61)
maps raw confidence to calibrated confidence through
[`calibrate_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L63).
The trait does not mutate a signal snapshot. Apply its result only where the
application's contract expects calibrated confidence.
The basis-point representation alone does not make confidence a probability.
Interpret ECE as probabilistic calibration only when the signal's confidence
values are intended to estimate the chance of a correct directional outcome.
Neither a calibrated value nor a low ECE establishes profitability or live
execution quality.

[`IdentitySignalCalibrator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L68)
returns the raw confidence capped at 10,000 basis points. For a custom mapping,
provide [`SignalCalibrationPoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L79)
values with raw [`raw_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L81)
and target [`calibrated_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L83),
then build a [`SignalCalibrationCurve`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L98)
with [`SignalCalibrationCurve::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L104).
The constructor caps both coordinates at 10,000 and sorts by raw confidence.

The curve uses piecewise-linear interpolation between adjacent points, with
integer division. Values below the first point use its calibrated value;
values above the last point use the last calibrated value. An empty curve acts
like identity confidence after capping. The implementation does not require
the calibrated points to increase monotonically, so hosts should validate the
curve they supply if monotonic output is required. Read points through
[`SignalCalibrationCurve::points`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L114).
The concrete mapping is the curve's
[`calibrate_confidence_bps` implementation](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L120);
the identity implementation is at
[`IdentitySignalCalibrator::calibrate_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L71).

## Record realized outcomes

[`SignalOutcomeRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L157)
stores the [`module_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L159),
signal [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L161),
raw [`confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L163),
[`calibrated_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L165),
optional [`predicted_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L167),
realized [`markout_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L169),
optional [`correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L171),
and optional [`regime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L173).

Create records with [`SignalOutcomeRecord::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L182).
It caps raw confidence at 10,000 and initially copies it into calibrated
confidence. Replace that value with
[`with_calibrated_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L216)
after applying a calibrator. Add an optional regime label with
[`with_regime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L222).

[`SignalOutcomeRecord::from_validation_sample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L204)
copies a [`SignalValidationSample`](signal-replay-validation.md) into a record;
it preserves the raw confidence and uses it as the initial calibrated value.
Only records whose [`correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L171)
is `Some(true)` or `Some(false)` are included in calibration scoring. A flat
markout or non-directional/low-confidence sample generally has `correct: None`
and is ignored by the report.

## Configure and read a calibration report

[`SignalCalibrationConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L18)
contains [`bin_width_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L20),
[`min_samples_per_bin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L22),
and [`drift_alert_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L24).
[`SignalCalibrationConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L29)
sets the width, requires one sample per bin for ECE, and uses a 500 bps drift
threshold. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L54)
uses a 1,000 bps bin width. Configure the minimum count with
[`with_min_samples_per_bin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L38)
and the threshold with
[`with_drift_alert_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L44).

The requested bin width is clamped internally to 1–10,000 bps. The report keeps
the original config value, so a requested width of zero still appears as zero
even though the calculation uses a width of one. Confidence bins partition
0–10,000 bps into inclusive lower and upper bounds. The final bin includes
10,000.

Build [`SignalCalibrationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L267)
from [`SignalOutcomeRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L157)
values using [`from_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L288),
or from retained validation samples using
[`from_validation_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L293).
The latter reads the validation report's `samples` vector. If validation ran
with sample storage disabled, it has no rows to convert and the resulting
calibration report is empty; use `with_store_samples(true)` before validation
or provide outcome records directly.

The report exposes:

| Field | Meaning |
| --- | --- |
| [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L269) | Requested calibration settings. |
| [`total_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L271) | All supplied records, including those with no correctness label. |
| [`scored_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L273), [`ignored_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L275) | Records with `correct: Some(_)` and records without a score. |
| [`correct_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L277) | Scored records with `correct: Some(true)`. |
| [`expected_calibration_error_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L279) | Sample-weighted absolute gap between eligible-bin calibrated confidence and empirical accuracy. |
| [`bins`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L281) | Per-confidence-bin summaries. |
| [`regimes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L283) | Per-regime summaries for scored records. |

Each [`SignalCalibrationBin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L231)
has inclusive [`lower_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L233)
and [`upper_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L235),
[`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L237),
[`correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L239),
[`average_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L241),
optional empirical [`accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L243),
and optional [`calibration_error_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L245).
Empirical accuracy is correct divided by samples. Calibration error is the
absolute difference between that accuracy and the bin's average calibrated
confidence. The minimum-sample setting affects whether a bin contributes to
ECE; it does not hide the bin or suppress its reported accuracy.

ECE is the sample-weighted mean error over bins meeting the minimum count. Bins
below that count are omitted from both the weighted sum and denominator. If no
bin qualifies, ECE is zero. Therefore, zero ECE can mean no eligible evidence;
inspect `scored_records`, bin sample counts, and `accuracy_bps` before treating
it as a well-supported calibration result. The overall
[`accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L306)
returns `None` when there are no scored records.

A [`SignalRegimeSummary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L251)
groups scored outcomes by its [`regime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L253)
label and reports [`samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L255),
[`correct`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L257),
[`average_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L259),
and optional [`accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L261).
Records without a regime use the label `default`. Regimes do not change the
global confidence bins or ECE.

[`json_summary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L311)
exports aggregate counts, accuracy, ECE, and the number of bins and regimes.
It does not serialize each bin or regime row; use the typed report for those
details.

## Compare calibration drift

[`SignalCalibrationDriftReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L361)::[`compare`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L376)
compares a baseline and current
[`SignalCalibrationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L267)
using an explicit drift threshold. Its
[`baseline_ece_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L363)
and [`current_ece_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L365)
are the report ECE values;
[`ece_delta_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L367)
is current minus baseline; and
[`significant`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L369)
is true when the absolute delta is greater than or equal to the threshold.
[`bin_drifts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L371)
contains the per-bin comparisons.

Each [`SignalCalibrationBinDrift`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L341)
includes [`lower_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L343),
[`upper_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L345),
[`baseline_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L347),
[`current_samples`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L349),
optional [`baseline_accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L351),
optional [`current_accuracy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L353),
and optional [`accuracy_delta_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L355)
when both accuracies exist. The comparison
emits rows for current bins only and matches baseline bins by exact lower and
upper bounds. A missing matching baseline bin has zero baseline samples and no
baseline accuracy. Use the same bin configuration for baseline and current
reports to make the per-bin comparison meaningful. ECE significance is still
computed from the report-level ECE values supplied.

## Track outcomes over time

[`SignalOutcomeTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L421)
collects records for repeated reporting. Create it with
[`SignalOutcomeTracker::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L428),
append records with [`record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L446),
or import retained validation samples with
[`extend_validation_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L451).
Read its config with [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L436)
and records with [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L441).
[`calibration_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L461)
builds a fresh summary; [`drift_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L466)
compares against a baseline using the tracker's configured threshold.
[`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/evaluation/calibration.rs#L476)
removes stored records but keeps the configuration. The tracker has no retention
bound or automatic expiry: its vector grows with every recorded outcome until
the host clears or replaces it.

```rust
use of_core::SignalState;
use of_signals::{
    SignalCalibrationConfig, SignalCalibrationCurve, SignalCalibrationPoint,
    SignalCalibrationReport, SignalConfidenceCalibrator, SignalMarkoutDirection,
    SignalOutcomeRecord,
};

fn main() {
    // This example curve is assumed to have been fitted from separate historical data.
    let curve = SignalCalibrationCurve::new(vec![
        SignalCalibrationPoint::new(0, 0),
        SignalCalibrationPoint::new(10_000, 7_000),
    ]);
    let raw_confidence_bps = 6_000;
    let calibrated_bps = curve.calibrate_confidence_bps(raw_confidence_bps);

    let outcome = SignalOutcomeRecord::new(
        "example_signal_v1",
        SignalState::LongBias,
        raw_confidence_bps,
        Some(SignalMarkoutDirection::Up),
        SignalMarkoutDirection::Up,
        Some(true),
    )
    .with_calibrated_confidence_bps(calibrated_bps)
    .with_regime("high_volatility");

    let config = SignalCalibrationConfig::new(1_000).with_min_samples_per_bin(1);
    let report = SignalCalibrationReport::from_records(&[outcome], config);
    println!("{}", report.json_summary());
}
```

This separates the supplied curve from the outcome being summarized. A
production calibration workflow should fit a curve on one dataset and assess
it against appropriate held-out outcomes to avoid evaluating a mapping on the
same evidence used to construct it.

## See also

- [Signal Replay Validation](signal-replay-validation.md) for producing
  future-markout samples and validation warnings.
- [Signal Stabilization and Explanations](signal-stabilization-and-explanations.md)
  for raw model confidence and diagnostic explanations.
- [Signal Contracts and Built-ins](signal-contracts-and-builtins.md) for
  signal traits and model metadata.
