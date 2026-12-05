# Composite Regime Classification

[`CompositeRegimeClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L511)
produces independent trend, liquidity, spread, and session labels, plus a
volatility flag and a transition-margin score. It classifies a single supplied
observation. It does not retain prior labels, detect state transitions over
time, or apply a trading policy.

The public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L50). Spread,
volatility, trend, chop, news, hidden-liquidity, and transition values use
basis points. Depth uses the host's quantity scale; session windows use
nanoseconds.

## Configure classification thresholds

[`CompositeRegimeConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L218)
stores [`trend_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L219),
[`chop_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L220),
[`wide_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L221),
[`tight_spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L222),
[`volatile_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L223),
[`thin_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L224),
[`deep_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L225),
[`open_window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L226),
[`close_window_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L227),
[`news_shock_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L228),
and [`hidden_liquidity_threshold_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L229).

Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L240).
Trend, chop, news, and hidden-liquidity thresholds must not exceed 10,000;
thin depth must be nonnegative; deep depth must be at least thin depth; and
tight spread must not exceed wide spread. Zero thresholds and zero session
windows are accepted. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L334)
uses trend/chop thresholds of 6,000 bps, wide/tight spreads of 25/5 bps,
volatility threshold of 75 bps, thin/deep depth of 100/1,000, 15-minute open
and close windows, and 7,000 bps news and hidden-liquidity thresholds.

The configuration accessors are
[`trend_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L279),
[`chop_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L284),
[`wide_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L289),
[`tight_spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L294),
[`volatile_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L299),
[`thin_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L304),
[`deep_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L309),
[`open_window_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L314),
[`close_window_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L319),
[`news_shock_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L324),
and [`hidden_liquidity_threshold_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L329).

## Construct an observation

[`CompositeRegimeInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L354)
contains [`trend_strength_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L355),
[`chop_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L356),
[`spread_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L357),
[`volatility_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L358),
[`displayed_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L359),
[`elapsed_since_open_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L360),
[`remaining_to_close_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L361),
[`auction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L362),
[`news_intensity_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L363),
and [`hidden_liquidity_proxy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L364).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L375) rejects trend,
chop, news, or hidden-liquidity scores above 10,000 and negative displayed
depth. It does not range-check spread or volatility, or reconcile the time
values. Accessors expose the values through
[`trend_strength_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L410),
[`chop_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L415),
[`spread_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L420),
[`volatility_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L425),
[`displayed_depth()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L430),
[`elapsed_since_open_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L435),
[`remaining_to_close_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L440),
[`auction()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L445),
[`news_intensity_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L450),
and [`hidden_liquidity_proxy_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L455).

## Classify and read the result

Create [`CompositeRegimeClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L511)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L517) or
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L577), inspect its
configuration with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L522),
and call [`classify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L527).
The classifier applies these rules independently:

- Trend is [`Chop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L168) when
  chop score reaches its threshold; otherwise it is
  [`Trend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L164) when trend
  strength reaches its threshold; otherwise it is
  [`Range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L166). Chop has
  priority over trend.
- Liquidity is [`Hidden`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L183)
  when hidden-liquidity proxy reaches its threshold; otherwise it is
  [`Thin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L181) at or below
  thin depth, [`Deep`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L177)
  at or above deep depth, or [`Normal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L179)
  between them.
- Spread is [`Wide`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L196)
  at or above the wide threshold, [`Tight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L192)
  at or below the tight threshold, or
  [`Normal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L194) between them.
- Session is [`NewsShock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L213)
  when news intensity reaches its threshold; otherwise
  [`Auction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L207) when the
  auction flag is true; otherwise [`Open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L209)
  within the open window; otherwise [`Close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L211)
  within the close window; otherwise
  [`Continuous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L205).
- The independent `volatile` flag is true when volatility reaches the
  configured volatility threshold. It does not change the trend label.

[`TrendRegimeKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L162),
[`LiquidityRegimeKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L175),
[`SpreadRegimeKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L190),
and [`SessionRegimeKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L203)
are all `#[non_exhaustive]`; downstream matches should include a fallback arm.

[`CompositeRegimeSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L462)
stores [`trend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L463),
[`liquidity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L464),
[`spread`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L465),
[`session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L466),
[`volatile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L467),
[`hidden_liquidity_proxy_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L468),
and [`transition_confidence_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L469).
Read them through [`trend()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L472),
[`liquidity()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L479),
[`spread()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L484),
[`session()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L489),
[`volatile()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L494),
[`hidden_liquidity_proxy_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L499),
and [`transition_confidence_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/regime.rs#L504).

The transition-confidence value is the minimum margin among the selected trend,
liquidity, spread, and session classifications. It describes distance from
relevant configured thresholds; it is not a probability that a future regime
transition will occur.

## Example

This input produces the labels covered by
[`composite_regime_classifier_detects_news_hidden_chop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L508):

```rust
use of_analytics::{
    CompositeRegimeClassifier, CompositeRegimeInput, LiquidityRegimeKind,
    SessionRegimeKind, SpreadRegimeKind, TrendRegimeKind,
};

let classifier = CompositeRegimeClassifier::default();
let input = CompositeRegimeInput::new(
    2_000,                // trend strength
    8_000,                // chop score
    50,                   // spread
    100,                  // volatility
    50,                   // displayed depth
    1_000_000_000,        // elapsed since open
    3_600_000_000_000,    // remaining to close
    false,                // auction
    8_000,                // news intensity
    8_000,                // hidden-liquidity proxy
)?;
let result = classifier.classify(input);

assert_eq!(result.trend(), TrendRegimeKind::Chop);
assert_eq!(result.liquidity(), LiquidityRegimeKind::Hidden);
assert_eq!(result.spread(), SpreadRegimeKind::Wide);
assert_eq!(result.session(), SessionRegimeKind::NewsShock);
assert!(result.volatile());
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related reference

The classifier is stateless and treats all thresholds as exact boundaries.
Applications must decide how to derive each input, select units and session
calendar, smooth changes, and act on a label. For the simpler priority-based
single-label classifier, see [market regime classification](market-regime-classification.md).
