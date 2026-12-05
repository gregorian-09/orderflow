# Venue Route Tracking

[`VenueRouteTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L175)
accumulates route-level send, fill, reject, cancel, quantity, and latency
observations. The host supplies lifecycle events; this tracker does not route
orders, reconcile them with an OMS, or infer missing venue reports.

The public types are re-exported from the
[`of_analytics` crate root](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L62). Quantity
uses the host's order quantity units. Latencies use nanoseconds and rate/health
metrics use basis points.

## Event contract

[`VenueRouteEventKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L18)
classifies [`Sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L20),
[`Fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L22),
[`Reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L24), or
[`Cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L26) events. It is
`#[non_exhaustive]`, so downstream matches should include a fallback.

[`VenueRouteEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L31)
contains [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L32),
[`qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L33),
[`quote_to_fill_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L34),
and [`market_data_to_order_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L35).
Create it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L44);
quantity must be nonnegative, while zero latency is allowed and treated as
missing by the averages. The accessors are [`kind()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L62),
[`qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L67),
[`quote_to_fill_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L72),
and [`market_data_to_order_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L77).

## Accumulate events

Create a tracker with [`VenueRouteTracker::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L192)
or [`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L291). Add each
event with [`on_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L210).
The tracker increments counts for every event, accumulates quantity only for
`Sent` and `Fill`, records quote-to-fill latency only for `Fill`, and records
market-data-to-order latency for any event with nonzero latency. All counts
and quantity totals use saturating addition. Zero latency values do not enter
the average or maximum.

Call [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L228) to get a
[`VenueRouteSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L84).
It stores [`sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L85),
[`fills`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L86),
[`rejects`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L87),
[`cancels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L88),
[`sent_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L89),
[`filled_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L90),
[`fill_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L91),
[`reject_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L92),
[`cancel_rate_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L93),
[`avg_quote_to_fill_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L94),
[`max_quote_to_fill_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L95),
[`avg_market_data_to_order_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L96),
[`max_market_data_to_order_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L97),
and [`route_health_bps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L98).
Read them through the correspondingly named methods:
[`sent()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L101),
[`fills()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L108),
[`rejects()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L113),
[`cancels()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L118),
[`sent_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L123),
[`filled_qty()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L128),
[`fill_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L133),
[`reject_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L138),
[`cancel_rate_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L143),
[`avg_quote_to_fill_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L148),
[`max_quote_to_fill_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L153),
[`avg_market_data_to_order_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L158),
[`max_market_data_to_order_latency_ns()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L163),
and [`route_health_bps()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L168).

Rates use terminal events `fills + rejects + cancels` as their denominator,
with a minimum denominator of one; they are not divided by sends. The fill,
reject, and cancel rates are individually capped at 10,000 bps. Route health
is fill rate minus half the reject rate and one quarter of the cancel rate,
with saturating subtraction. With no terminal events, all rates and route
health are zero. Reset accumulated state with
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/context/route.rs#L264); the tracker
retains no event history.

## Example

This flow matches
[`venue_route_tracker_computes_rates_and_latency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/testing/tests.rs#L1004):

```rust
use of_analytics::{VenueRouteEvent, VenueRouteEventKind, VenueRouteTracker};

let mut tracker = VenueRouteTracker::new();
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Sent, 100, 0, 10)?);
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Fill, 60, 100, 20)?);
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Reject, 0, 0, 30)?);
tracker.on_event(VenueRouteEvent::new(VenueRouteEventKind::Cancel, 40, 0, 40)?);

let route = tracker.snapshot();
assert_eq!(route.fill_rate_bps(), 3_333);
assert_eq!(route.avg_quote_to_fill_latency_ns(), 100);
assert_eq!(route.max_market_data_to_order_latency_ns(), 40);
# Ok::<(), of_analytics::AnalyticsError>(())
```

## Related reference

- [Venue route quality analysis](venue-route-quality.md) combines this
  lifecycle snapshot with venue liquidity, toxicity, fill quality, and a
  baseline health score.
