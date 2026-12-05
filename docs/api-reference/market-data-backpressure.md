# Market-Data Persistence Backpressure

The backpressure API evaluates one candidate persistence record against writer
health and configured limits. It returns a decision; it does not resize a
queue, drop a queued record, stop the feed, or change trading state. The host
must carry out the returned action and report updated health on the next call.

## Configure bounds and policy

[`MarketDataBackpressurePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L297)
contains [`max_queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L299),
[`max_records_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L301),
[`max_lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L303),
[`max_bytes_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L305),
[`drop_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L307),
[`protected_criticality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L309),
and [`failure_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L311).
Zero disables each numeric bound. Start with
[`reject_new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L316), then set
limits with [`with_max_records_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L329),
[`with_max_lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L335), and
[`with_max_bytes_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L341).
Select behavior with [`with_drop_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L347),
[`with_protected_criticality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L353),
and [`with_failure_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L362).

[`MarketDataRecordCriticality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L221)
orders candidates as low, normal, high, and critical. At or above the protected
level, an active capacity limit rejects the new candidate without applying the
drop policy. [`MarketDataBackpressureDropPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L236)
can reject, drop the candidate, request dropping the oldest or lowest-priority
queued item, or preserve trades. Queue mutation remains the host queue's job.

## Evaluate and apply a decision

Pass [`MarketDataPersistenceHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L141),
the candidate's [`MarketDataWalRecordKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/common.rs#L55),
and criticality to
[`evaluate_market_data_backpressure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/retention.rs#L924).
The evaluator checks degraded health first, followed by queue depth, record
lag, time lag, and pending bytes. Only the first active reason is reported.
When degraded, the configured persistence failure action takes precedence;
otherwise protected criticality selects `Reject`, and lower criticality uses
the drop policy.

The result is [`MarketDataBackpressureDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L380):
[`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L382),
[`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L384),
[`backpressured`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L386),
[`accepts_current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L388),
[`drops_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L390), and
[`preserves_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L392).
Use [`is_stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L397) to detect
the explicit stop-market-data, stop-trading, or fail-process actions. The
decision's booleans describe the selected action; they do not confirm that a
queue mutation or process-level response has already happened.

Construct [`MarketDataPersistenceHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L141)
from writer counters with
[`from_wal_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L168), then
attach queue depth, record/time lag, and pending bytes with
[`with_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L184). Use
[`with_dropped_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L199)
and [`with_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L206) to mark
loss or failure explicitly. Dropped records and error text make the snapshot
degraded; [`is_healthy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L213)
requires enabled and non-degraded persistence. A zero-valued default health
snapshot is disabled, not healthy.

[`MarketDataBackpressureReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L253)
identifies queue depth, record lag, time lag, pending bytes, or degraded health.
[`MarketDataBackpressureAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/storage/policy.rs#L272)
can accept, reject, drop the current record, request a queued-record drop,
stop market data, stop trading, fail the process, or switch to memory-only
retention. The returned action is a recommendation for the host; it must apply
that action before treating the record as accepted or the affected service as
stopped.

## Example

```rust
use of_persist::{
    evaluate_market_data_backpressure, MarketDataBackpressurePolicy,
    MarketDataPersistenceHealth, MarketDataRecordCriticality, MarketDataWalRecordKind,
};

let policy = MarketDataBackpressurePolicy::reject_new(256)
    .with_max_bytes_pending(8 * 1024 * 1024);
let health = MarketDataPersistenceHealth::default();
let decision = evaluate_market_data_backpressure(
    policy,
    &health,
    MarketDataWalRecordKind::TradePrint,
    MarketDataRecordCriticality::Critical,
);
assert!(decision.accepts_current);
```

See [bounded WAL writer](bounded-market-data-writer.md) for an owned bounded
writer, and [runtime persistence](runtime-persistence.md) for runtime-level
failure policy and observability.
