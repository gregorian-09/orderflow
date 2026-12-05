# Recovery Deadlines

[`RecoveryDeadline`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L68)
represents a fixed monotonic time budget for one recovery attempt. It stores
the start [`Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html)
and positive [`Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html)
budget. It does not sleep, schedule a timer, extend the budget after progress,
or decide whether runtime readiness should be revoked. The host owns the clock
sampling cadence and the action taken on expiry.

## Creating and checking a deadline

[`RecoveryDeadline::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L81)
requires a nonzero timeout. A zero duration returns
[`RecoveryDeadlineError::ZeroTimeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L18).
Construction stores the start and duration without adding them into an
absolute end-time `Instant`, avoiding a platform-clock overflow from a very
large timeout.

[`started_at`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L95)
and [`timeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L100)
return the immutable configuration. [`check`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L111)
compares a caller-supplied monotonic sample to the start. It succeeds only
while elapsed time is strictly less than the timeout. The exact boundary is
expired: `elapsed >= timeout` returns
[`RecoveryDeadlineError::Expired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L22)
with the measured elapsed duration and configured budget.

Every sample must come from the same monotonic clock and must not precede the
start. An earlier sample returns
[`RecoveryDeadlineError::ClockBeforeStart`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L20).
The value is not mutated by checks and does not remember prior samples, so a
later call may use an earlier sample than a previous call as long as it is
still at or after the start. A timeout is fixed for the attempt; construct a
new deadline to begin a deliberate new recovery generation.

## Integrating with recovery

Create the deadline when the host begins a recovery attempt, typically after
the first gap is detected. Check it while waiting for a snapshot, before and
after replay work, and before declaring the feed live. Check at a cadence that
also covers idle periods; calling `check` only when packets arrive cannot
notice a silent stalled provider. On expiry, the host should follow its own
failure policy, such as stopping admission and keeping readiness closed.

The deadline is independent from [`RecoveryController`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L157)
and [`RestSnapshotRecovery`](rest-snapshot-recovery.md). Neither recovery
coordinator checks it automatically, and a deadline error does not reset or
mutate their state.

## Errors

[`RecoveryDeadlineError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L16)
is non-exhaustive and includes [`ZeroTimeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L18),
[`ClockBeforeStart`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L20),
and [`Expired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L22).
All failures are observations only; the deadline remains unchanged and can be
checked again with another valid clock sample.

## Copyable workflow

```rust
use of_adapters::{RecoveryDeadline, RecoveryDeadlineError};
use std::time::{Duration, Instant};

fn check_recovery_budget(
    started_at: Instant,
    now: Instant,
) -> Result<(), RecoveryDeadlineError> {
    let deadline = RecoveryDeadline::new(started_at, Duration::from_secs(5))?;
    deadline.check(now)
}
```

In a long-running host, retain one `RecoveryDeadline` for the attempt and
sample the clock at the required points instead of constructing it for each
check.

## See also

- [Sequence Tracking and Snapshot Recovery](sequence-and-snapshot-recovery.md)
- [REST Snapshot Recovery for Range-Based Streams](rest-snapshot-recovery.md)
- [Readiness and Runtime Recovery](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs#L1)
