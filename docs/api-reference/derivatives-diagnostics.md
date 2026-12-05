# Derivatives Diagnostics

[`DerivativesDiagnosticAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L722)
combines option-flow totals, a futures-basis snapshot, and a caller-supplied
volatility-surface summary into component measures and stress flags. It does
not calculate an options surface, price contracts, estimate Greeks, or make a
hedging decision.

The public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). All
volatility, basis, and score values are basis-point scaled. See
[option flow and futures basis](option-flow-and-futures-basis.md) for the
upstream snapshots this analyzer consumes.

## Configure stress thresholds

[`DerivativesDiagnosticConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L426)
contains [`skew_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L427),
[`term_structure_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L428),
[`iv_richness_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L429),
[`gamma_pressure_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L430),
[`basis_stress_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L431),
[`funding_stress_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L432),
and [`stress_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L433).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L443).
Only gamma-pressure and aggregate-stress thresholds are capped at 10,000; the
other `u32` thresholds may be larger. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L502)
uses 500 skew, 500 term structure, 1,000 IV richness, 1,000 gamma pressure,
100 basis, 100 funding/basis, and 2,500 aggregate stress bps. Accessors are
[`skew_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L467),
[`term_structure_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L472),
[`iv_richness_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L477),
[`gamma_pressure_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L482),
[`basis_stress_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L487),
[`funding_stress_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L492),
and [`stress_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L497).

## Supply surface inputs

[`DerivativesVolatilitySurface`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L518)
contains [`atm_iv_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L519),
[`put_wing_iv_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L520),
[`call_wing_iv_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L521),
[`front_expiry_iv_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L522),
[`back_expiry_iv_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L523),
and [`realized_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L524).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L534)
constructor requires each implied-volatility field to be nonzero; realized
volatility may be zero. Values are read with
[`atm_iv_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L561),
[`put_wing_iv_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L566),
[`call_wing_iv_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L571),
[`front_expiry_iv_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L576),
[`back_expiry_iv_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L581),
and [`realized_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L586).

[`DerivativesDiagnosticInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L593)
groups [`option_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L594),
[`futures_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L595),
and [`volatility_surface`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L596).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L601)
constructor stores these values without further validation. Access them using
[`option_snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L614),
[`futures_snapshot()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L619),
and [`volatility_surface()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L624).

## Evaluate and read stress results

Create the analyzer with
[`DerivativesDiagnosticAnalyzer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L728)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L804), read
its thresholds through [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L733),
and call [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L738).
It computes signed diagnostics as follows:

- Skew is put-wing IV minus call-wing IV.
- Term structure is back-expiry IV minus front-expiry IV.
- IV richness is ATM IV minus realized volatility.
- Gamma pressure is net gamma exposure divided by total option premium and
  scaled by 10,000; it is zero when the premium denominator is nonpositive.

Option risk is the mean of absolute put/call pressure, capped volume/open
interest anomaly, absolute skew, absolute IV richness, and absolute gamma
pressure. Futures stress is the mean of absolute futures basis, fair-value gap,
roll pressure, and funding/basis divergence. Aggregate derivatives stress is
the mean of those two scores. Each mean truncates fractional values.

Individual flags compare absolute skew, term structure, IV richness, and gamma
pressure with their thresholds. Basis stress is true when the absolute futures
basis, fair-value gap, or roll pressure meets the basis threshold. Funding
basis stress compares its own divergence. `derivatives_stressed` is true if
aggregate score reaches its threshold or any individual flag is true.

[`DerivativesDiagnosticSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L631)
stores [`skew_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L632),
[`term_structure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L633),
[`iv_richness_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L634),
[`gamma_pressure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L635),
[`options_risk_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L636),
[`futures_stress_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L637),
[`derivatives_stress_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L638),
[`skew_stress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L639),
[`term_structure_stress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L640),
[`iv_richness_stress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L641),
[`gamma_pressure_stress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L642),
[`basis_stress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L643),
[`funding_basis_stress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L644),
and [`derivatives_stressed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L645).
The corresponding getters are
[`skew_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L648),
[`term_structure_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L655),
[`iv_richness_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L660),
[`gamma_pressure_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L665),
[`options_risk_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L670),
[`futures_stress_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L675),
[`derivatives_stress_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L680),
[`skew_stress()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L685),
[`term_structure_stress()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L690),
[`iv_richness_stress()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L695),
[`gamma_pressure_stress()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L700),
[`basis_stress()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L705),
[`funding_basis_stress()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L710),
and [`derivatives_stressed()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L715).

## Example

This example follows the balanced-surface source case
[`derivatives_diagnostics_score_balanced_surface`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1242):

```rust
use of_analytics::{
    DerivativesDiagnosticAnalyzer, DerivativesDiagnosticInput,
    DerivativesVolatilitySurface, FuturesBasisAnalyzer, FuturesBasisInput,
    OptionFlowSample, OptionFlowTracker, OptionKind,
};

let mut options = OptionFlowTracker::new();
options.on_sample(OptionFlowSample::new(OptionKind::Call, 100, 1_000, 100_000, 2_000, 500)?);
options.on_sample(OptionFlowSample::new(OptionKind::Put, 100, 1_000, 100_000, 2_100, -500)?);
let basis = FuturesBasisAnalyzer::analyze(FuturesBasisInput::new(
    100_000, 100_100, 100_100, 100_100, 100_150, 5,
)?);
let surface = DerivativesVolatilitySurface::new(2_000, 2_100, 2_000, 2_000, 2_050, 1_900)?;
let input = DerivativesDiagnosticInput::new(options.snapshot(), basis, surface);
let result = DerivativesDiagnosticAnalyzer::default().evaluate(input);

assert_eq!(result.skew_bps(), 100);
assert_eq!(result.term_structure_bps(), 50);
assert!(!result.derivatives_stressed());
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits

These diagnostic scores depend on caller-supplied units, contracts, premiums,
surface points, and thresholds. They are not option pricing, risk-neutral
probabilities, Greeks, or hedging recommendations. Validate the normalization
and time alignment of the three input snapshots before using stress flags.
