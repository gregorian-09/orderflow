# Replay Quality Reports

[`ReplayQualityAnalyzer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L709)
turns a cumulative [`FeedQualitySnapshot`](feed-quality-tracking.md) into an
acceptance report for replay or historical-data review. It applies explicit
thresholds to existing counters; it does not validate event payloads again,
repair the sequence, or certify a data provider.

## Configure acceptance gates

[`ReplayQualityConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L535)
contains [`min_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L536),
[`min_health_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L537),
[`max_issue_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L538),
and [`max_sequence_gap_units`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L539).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L549);
health and issue-rate limits must not exceed 10,000 bps. Event and gap limits
are unrestricted. [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L587)
requires one event, 9,000 bps health, at most 100 bps for the worst issue rate,
and zero missing sequence units. Accessors are
[`min_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L567),
[`min_health_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L572),
[`max_issue_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L577),
and [`max_sequence_gap_units()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L582).

## Evaluate a snapshot

Create the analyzer with
[`ReplayQualityAnalyzer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L715)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L779), read
configuration with [`config()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L720),
and call [`evaluate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L725).
It computes each issue rate from the event count, chooses the highest
individual issue rate, checks missing sequence units, and requires all of
these gates for `replay_usable`:

- observed event count is at least the configured minimum;
- total missing sequence units do not exceed their limit;
- feed health meets its minimum; and
- the worst individual issue rate does not exceed its limit.

The report's primary issue is selected by a separate weighted severity policy:
gap rate × 10, out-of-order × 15, duplicate × 5, stale × 8, bad-book × 20,
timestamp-skew × 10, and sequence-reset × 15. Ties keep the earlier issue in
that order. See
[`primary_feed_quality_issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/support/support.rs#L389).
`operator_review_required` is true if replay is unusable **or** any feed flag
is present, even if all numeric acceptance gates pass.

[`ReplayQualityReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L600)
stores [`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L601),
[`min_events_met`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L602),
[`health_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L603),
[`sequence_gap_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L604),
[`out_of_order_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L605),
[`duplicate_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L606),
[`stale_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L607),
[`bad_book_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L608),
[`timestamp_skew_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L609),
[`sequence_reset_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L610),
[`worst_issue_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L611),
[`sequence_gap_units`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L612),
[`sequence_complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L613),
[`primary_issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L614),
[`flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L615),
[`replay_usable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L616),
and [`operator_review_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L617).
Read the report through its accessors: [`events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L620),
[`min_events_met()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L627),
[`health_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L632),
[`sequence_gap_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L637),
[`out_of_order_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L642),
[`duplicate_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L647),
[`stale_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L652),
[`bad_book_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L657),
[`timestamp_skew_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L662),
[`sequence_reset_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L667),
[`worst_issue_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L672),
[`sequence_gap_units()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L677),
[`sequence_complete()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L682),
[`primary_issue()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L687),
[`flags()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L692),
[`replay_usable()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L697), and
[`operator_review_required()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L702).

## Example

This clean-feed example matches
[`replay_quality_report_accepts_clean_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L628):

```rust
use of_analytics::{
    FeedQualityEvent, FeedQualityTracker, ReplayQualityAnalyzer,
};

let mut feed = FeedQualityTracker::default();
feed.on_event(FeedQualityEvent::new(Some(1), 100, 100, Some(99), Some(101))?);
feed.on_event(FeedQualityEvent::new(Some(2), 101, 101, Some(100), Some(102))?);
let report = ReplayQualityAnalyzer::default().evaluate(feed.snapshot());

assert!(report.replay_usable());
assert!(!report.operator_review_required());
assert_eq!(report.primary_issue().bits(), 0);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Limits and related reference

This report summarizes the supplied counters and configured gate. It is not a
provider certification result and does not prove that source timestamps,
sequence semantics, or quote values are correct. See
[feed-quality tracking](feed-quality-tracking.md) for the underlying event
checks and the meaning of each counter.
