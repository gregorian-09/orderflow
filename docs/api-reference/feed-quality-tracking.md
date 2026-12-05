# Feed-Quality Tracking

[`FeedQualityTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L338)
checks caller-supplied market-data events for sequence, time, and top-of-book
quality conditions. It reports flags and cumulative counters; it does not repair
gaps, reorder events, or discard data.

The API is re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L52).
Timestamps and freshness/skew limits use nanoseconds. Feed flags are
bit-combinable values.

## Quality flags

[`FeedQualityFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L16)
defines [`OK`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L22),
[`SEQUENCE_GAP`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L24),
[`OUT_OF_ORDER`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L26),
[`DUPLICATE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L28),
[`STALE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L30),
[`LOCKED_BOOK`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L32),
[`CROSSED_BOOK`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L34),
[`TIMESTAMP_SKEW`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L36),
and [`SEQUENCE_RESET`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L38).
Create a value from raw bits with [`from_bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L41),
read the bits through [`bits()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L46),
test for an empty set with [`is_ok()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L51),
test inclusion with [`contains()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L56),
and combine values with [`union()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L61).
`from_bits` preserves unknown bits; `contains(OK)` is always true because OK
has no bits. Use `is_ok()` to test that no known or unknown bits are set.

## Configure event checks

[`FeedQualityConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L76)
contains [`stale_after_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L77),
[`max_timestamp_skew_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L78),
and [`expected_sequence_step`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L79).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L88)
constructor requires a nonzero sequence step, returning
[`AnalyticsError::InvalidQuality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/error.rs#L24)
otherwise. The [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L119)
limits are one second stale age, 100 milliseconds timestamp skew, and sequence
step one. Getters are [`stale_after_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L104),
[`max_timestamp_skew_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L109),
and [`expected_sequence_step()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L114).

[`FeedQualityEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L131)
holds optional [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L132),
[`event_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L133),
[`receive_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L134),
optional [`bid_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L135),
and optional [`ask_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L136).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L146) requires
nonzero timestamps and positive supplied prices. A quote can be converted with
[`from_quote`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L176), using
[`QuoteContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/market/market_quality.rs#L16)
and a local receive timestamp. Read the event with
[`sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L191),
[`event_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L196),
[`receive_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L201),
[`bid_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L206),
and [`ask_price()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L211).

## Track and inspect quality

Construct the tracker with [`FeedQualityTracker::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L357)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L527).
[`on_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L382)
returns the flags for that event and accumulates those flags into the tracker.
Each counter uses saturating addition. The checks are:

- Sequence equal to the last sequence is a duplicate. A lower sequence at or
  below the configured step is classified as a sequence reset and becomes the
  new baseline; another lower sequence is out of order and leaves the baseline
  unchanged. A larger sequence is a gap only when it exceeds `last + step`;
  missing units are `sequence - expected`.
- Event timestamp earlier than the maximum event timestamp seen is out of
  order. The last timestamp remains the maximum observed timestamp.
- Stale is set when `receive_ts - event_ts`, using saturating subtraction,
  strictly exceeds the freshness limit. Timestamp skew is set when the
  absolute difference strictly exceeds its limit.
- When both quote sides are present, bid above ask is crossed and bid equal to
  ask is locked. Missing either side skips the book check.

An event can increment the out-of-order counter twice if both sequence and
timestamp regress. A missing sequence skips sequence checks but does not skip
time or book checks. The tracker does not reject stale or malformed ordering;
it records the event and returns diagnostics.

[`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L394)
returns [`FeedQualitySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L218).
Its fields are [`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L219),
[`sequence_gap_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L220),
[`sequence_gap_units`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L221),
[`out_of_order_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L222),
[`duplicate_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L223),
[`stale_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L224),
[`locked_book_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L225),
[`crossed_book_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L226),
[`timestamp_skew_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L227),
[`sequence_reset_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L228),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L229),
[`last_event_ts_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L230),
[`flags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L231), and
[`health_score_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L232).
Read each via its matching accessor: [`events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L235),
[`sequence_gap_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L242),
[`sequence_gap_units()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L247),
[`out_of_order_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L252),
[`duplicate_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L257),
[`stale_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L262),
[`locked_book_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L267),
[`crossed_book_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L272),
[`timestamp_skew_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L277),
[`sequence_reset_events()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L282),
[`last_sequence()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L287),
[`last_event_ts_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L292),
[`flags()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L297), and
[`health_score_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L302).
The snapshot also exposes issue rates using
[`sequence_gap_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L307),
[`out_of_order_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L312),
[`duplicate_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L317),
[`stale_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L322),
and [`bad_book_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L327).

Health starts at 10,000 bps before any event. Thereafter, each issue event has
a fixed penalty weight: gap 1,000; out of order 1,500; duplicate 500; stale
800; locked book 600; crossed book 2,000; timestamp skew 1,000; sequence reset
1,500. The weighted total is divided by total events and subtracted from
10,000, floored at zero. Reset counters and last-seen state with
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/contracts/quality.rs#L414); the config
is retained.

## Example

This event sequence corresponds to
[`feed_quality_tracks_sequence_and_book_degradation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L575):

```rust
use of_analytics::{FeedQualityConfig, FeedQualityEvent, FeedQualityFlags, FeedQualityTracker};

let config = FeedQualityConfig::new(10, 20, 1)?;
let mut tracker = FeedQualityTracker::new(config);
tracker.on_event(FeedQualityEvent::new(Some(10), 100, 105, Some(99), Some(101))?);
let flags = tracker.on_event(FeedQualityEvent::new(Some(12), 110, 115, Some(100), Some(100))?);

assert!(flags.contains(FeedQualityFlags::SEQUENCE_GAP));
assert!(flags.contains(FeedQualityFlags::LOCKED_BOOK));
assert_eq!(tracker.snapshot().sequence_gap_units(), 1);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Related reference

- [Replay quality reports](replay-quality-reports.md) applies explicit
  acceptance gates to a feed-quality snapshot.
