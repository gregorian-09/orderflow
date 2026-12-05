# Option Flow and Futures Basis

`of_analytics` provides cumulative option-flow measures and a stateless futures
basis calculator. They accept already-normalized host observations; they do
not parse an options chain, compute implied volatility, identify contract
multiplier conventions, or derive fair value.

Types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Volume,
open interest, premium, gamma exposure, and prices use host-defined scales.
Basis and volatility values are scaled in basis points.

## Cumulative option flow

[`OptionKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L18)
classifies [`Call`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L20)
and [`Put`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L22)
contracts. It is `#[non_exhaustive]`, so downstream Rust matches need a
fallback.

[`OptionFlowSample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L27)
contains [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L28),
[`volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L29),
[`open_interest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L30),
[`premium`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L31),
[`implied_vol_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L32),
and [`gamma_exposure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L33).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L43)
constructor rejects negative volume, open interest, or premium with
[`AnalyticsError::InvalidDerivative`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L38).
Implied volatility can be zero and gamma exposure can be signed. Read fields
with [`kind()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L65),
[`volume()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L70),
[`open_interest()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L75),
[`premium()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L80),
[`implied_vol_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L85),
and [`gamma_exposure()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L90).

Create [`OptionFlowTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L182)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L196) or
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L273), add
observations with [`on_sample`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L211),
and read an [`OptionFlowSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L97)
with [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L238).
All tracked totals use saturating addition. The snapshot stores
[`call_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L98),
[`put_volume`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L99),
[`call_open_interest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L100),
[`put_open_interest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L101),
[`call_premium`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L102),
[`put_premium`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L103),
[`put_call_volume_ratio_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L104),
[`put_call_open_interest_ratio_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L105),
[`put_call_premium_ratio_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L106),
[`volume_open_interest_anomaly_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L107),
[`implied_vol_flow_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L108),
[`net_gamma_exposure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L109),
and [`put_call_pressure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L110).
The corresponding accessors are
[`call_volume()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L113),
[`put_volume()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L118),
[`call_open_interest()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L123),
[`put_open_interest()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L128),
[`call_premium()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L133),
[`put_premium()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L138),
[`put_call_volume_ratio_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L143),
[`put_call_open_interest_ratio_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L148),
[`put_call_premium_ratio_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L153),
[`volume_open_interest_anomaly_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L158),
[`implied_vol_flow_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L163),
[`net_gamma_exposure()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L168),
and [`put_call_pressure_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L173).

Put/call ratios are `put / call * 10,000`; they can exceed 10,000 and become
zero when the call denominator is zero. Volume/open-interest anomaly is total
call-plus-put volume divided by total open interest, also scaled by 10,000.
Implied-volatility flow is premium-weighted across all samples. Put/call
pressure is `(put volume - call volume) / total volume * 10,000`, or zero when
total volume is zero. Call [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L268)
to clear every total before starting a new aggregation period; no window or
sample history is retained.

## Futures basis analysis

[`FuturesBasisInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L281)
contains [`spot_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L282),
[`futures_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L283),
[`fair_value_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L284),
[`near_contract_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L285),
[`far_contract_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L286),
and [`funding_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L287).
Construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L297);
all prices must be positive, while funding can be signed. Accessors are
[`spot_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L324),
[`futures_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L329),
[`fair_value_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L334),
[`near_contract_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L339),
[`far_contract_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L344),
and [`funding_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L349).

Call [`FuturesBasisAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L393)::[`analyze`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L397)
to create a [`FuturesBasisSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L356).
Its [`basis_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L357)
is futures minus spot relative to spot;
[`fair_value_gap_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L358)
is futures minus fair value relative to fair value;
[`calendar_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L359)
is far contract minus near contract relative to near; and
[`roll_pressure_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L360)
is calendar spread minus basis. The
[`funding_basis_divergence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L361)
value is basis minus funding rate. Read the five results using
[`basis_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L364),
[`fair_value_gap_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L369),
[`calendar_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L374),
[`roll_pressure_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L379),
and [`funding_basis_divergence_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/derivatives.rs#L384).

## Example

Both API flows are covered by
[`option_flow_tracker_computes_pressure_iv_and_gamma`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1202)
and [`futures_basis_analyzer_computes_roll_and_funding_divergence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1229):

```rust
use of_analytics::{
    FuturesBasisAnalyzer, FuturesBasisInput, OptionFlowSample, OptionFlowTracker,
    OptionKind,
};

let mut options = OptionFlowTracker::new();
options.on_sample(OptionFlowSample::new(OptionKind::Call, 100, 1_000, 50_000, 2_000, 1_000)?);
options.on_sample(OptionFlowSample::new(OptionKind::Put, 200, 1_500, 150_000, 3_000, -2_000)?);
assert_eq!(options.snapshot().put_call_volume_ratio_bps(), 20_000);
assert_eq!(options.snapshot().implied_vol_flow_bps(), 2_750);

let basis = FuturesBasisAnalyzer::analyze(FuturesBasisInput::new(
    100_000, 101_000, 100_500, 101_000, 102_000, 25,
)?);
assert_eq!(basis.basis_bps(), 100);
assert_eq!(basis.roll_pressure_bps(), -1);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Related reference

- [Derivatives diagnostics](derivatives-diagnostics.md) combines these
  snapshots with a caller-supplied volatility surface and stress thresholds.
