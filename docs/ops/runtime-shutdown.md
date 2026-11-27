# Owned checkpoint-aware shutdown

`Engine::shutdown_owned(policy)` transfers an engine to one shutdown worker.
`shutdown_owned_with_checkpoint(policy, store)` additionally saves a complete
native checkpoint after its final owned-WAL barrier. Both are additive Rust APIs;
`stop`, `shutdown_gracefully`, configuration layouts and C/binding exports retain
their existing behavior. The async supervisor remains a separate lifecycle owner.

## Start and retain ownership of the task

Quiesce other host recovery/permission publishers before shutdown. Start from an
exclusively scheduled engine; source ingress subsequently belongs to the worker
and the caller cannot concurrently mutate the moved engine. Existing consumer
scopes revoke synchronously before handoff, invalidating cached signals and queued
order stamps. Subscription plans and native restore plans are invalidated too.
This does not authenticate a host publisher's later unrelated attestation.

Construct `RuntimeShutdownPolicy::new(timeout, max_polls, max_events)` with total
poll/event bounds in 1 through 1,000,000. Zero timeout means immediate expiry for
new drain/checkpoint work. The engine's existing per-poll event cap also applies.
For example, after ordinary engine configuration/start:

```rust,ignore
let policy = RuntimeShutdownPolicy::new(Duration::from_secs(5), 32, 4096)?;
let mut shutdown = engine.shutdown_owned(policy)?;
let cancellation = shutdown.cancellation_token();
// Another control owner can call cancellation.cancel().
let report = shutdown.wait(Duration::from_millis(20));
if !report.worker_finished {
    // Retain the task and observe later completion in the host event loop.
}
```

`RuntimeShutdownStartError::into_engine` returns ownership after rejected
preflight or thread creation. No adapter/model/clock/persistence callback runs
on that launch path. Invalid deadline, missing native checkpoint configuration,
missing owned WAL or unsynced store preserve native state and admission. An OS
spawn failure also preserves them: the thread starts without capturing the
engine, then receives it through a one-slot handoff. A failed handoff returns the
engine with native state preserved and consumer admission closed.

The methods require owned `'static` adapter/signal values for the new worker;
existing generic engine methods have no additional bounds. The ordinary shutdown
supports custom signal modules. Native checkpoint shutdown uses the existing
sealed `NativeCheckpointSignal` models and configured reconstruction limits.

## Distinguish caller bounds from cooperative cleanup

`report()` samples atomics and joins only a thread already confirmed finished.
`wait(max_wait)` waits at most that duration and the remaining shutdown deadline,
and returns immediately after cancellation. Neither method runs provider,
signal, clock, filesystem or destructor callbacks. A worker notification can
arrive before thread-local cleanup ends; the report remains unfinished until the
thread actually terminates.

A blocking third-party callback, `fsync`, filesystem operation or destructor
cannot safely be killed by Rust. Deadline/cancellation stops *new* native drain
and checkpoint work at control boundaries. Already running work may finish later;
owned WAL/resource cleanup continues. Reports explicitly keep `worker_finished`
and `engine_released` false until their respective completion is confirmed. A
timeout or cancellation reason alone never means resources are released or files
are durable. This is a bounded-wait control protocol, not a real-time OS guarantee.

Retain the task to observe late cleanup. Dropping it requests cancellation and
detaches its one worker without waiting. That worker can still perform cleanup
I/O; do not assume successful release/durability after detaching. There is no
second engine owner or automatic retry spawning more workers for that engine.
Cancellation does not roll back earlier native turns or filesystem effects.

## Drain and count actual input

The worker polls ready canonical input until a successful empty batch, a total
poll/event budget, cancellation/deadline or error. It validates returned counts
and rejects a complete over-budget batch before native or persistence admission.
The same atomic rejection applies to the engine's existing per-poll cap. Input
is processed through ordinary native ingestion, preserving its sequence, quality
and persistence contracts. Already stopped engines admit no new native input.

`observed_events` counts complete canonical records returned by source polls.
`applied_events` counts ingestion calls that returned success. Their difference
is `unconfirmed_events`, including unattempted records and a failed native call
that might already have partial effects. This is not a rollback claim. A panic
inside a source callback can leave its private partial batch uncounted; no such
unvalidated prefix is ingested. Unknown upstream/socket backlog is never invented
as a zero count. `drain_complete` means an empty immediately ready poll was
observed, not an exchange-confirmed end-of-stream or logout acknowledgement.

Source/native callback panics are caught on the worker. Engine destruction happens
after that unwind has ended, so a later destructor panic is separately reported.
The report identifies typed redacted failures rather than exposing provider or
filesystem error strings. Consumer epochs close again before resource release.

## One final WAL barrier and optional native checkpoint

After drain stops, native ingress closes. An engine-owned WAL stops producer
admission, drains accepted submissions, synchronizes and joins its writer. Only a
successful barrier sets `wal_synced`; final metrics expose stopped status, written
and abandoned records and the actual synchronized global sequence. Host-owned
producers stay host-owned and report `ExternalWal`, without false durability proof.
With no normalized WAL, ordinary shutdown can finish with `wal_synced == false`.

The report also exposes runtime-rejected submissions and memory-only mode.
These produce `WalInputLoss` even if the accepted WAL prefix synchronized. A full
native checkpoint can preserve the current complete native state at that anchor,
including memory-only analytics, but it does not retroactively complete the
independent journal. That shutdown therefore remains a failed/partial journal
result, with the actual checkpoint available for controlled recovery.

For native shutdown, configure runtime checkpoints and an owned normalized WAL
first; the store must have `sync_on_save == true`. The native prefix must already
be attested through the existing source/readiness contract. Shutdown never calls
`mark_market_data_ready` to promote unknown or poisoned data. The complete native
frame uses the stopped writer's actual synchronized ordinal. Its inner and outer
anchors match, with no second flush or later audit append advancing them.

The existing checkpoint store syncs file data before atomic rename. Its filesystem
namespace/power-loss guarantees are unchanged; this API does not claim additional
directory synchronization or provider certification. Capture/storage failure can
leave the WAL synchronized while `checkpoint` remains absent. An in-flight save
may finish after timeout; only the final report can confirm its manifest.

## Decide from the complete report

A clean ready-input shutdown has `reason == Drained`, `failure == None`,
`worker_finished == true` and `engine_released == true`. Check `wal_synced` and the
checkpoint manifest separately when those were configured/requested. A native
save can contain the last safe prefix after budget/source failure, while the
overall result still records the incomplete drain. `BudgetReached`, `NotRunning`,
`Cancelled`, `TimedOut` and `Failed` never imply a clean ready-input drain.

Tests cover real worker handoff, cancellation and deadline while callbacks remain
blocked, late-batch rejection, nonblocking detach, existing limits, source/count/
native/destructor failures, preflight ownership/admission preservation, host WAL
ownership, memory-only loss, exact stopped-WAL/checkpoint anchors, actual restored
tail analytics and failed capture/storage. Miri covers pure threaded control
journeys; sanitizers cover the full persistence journeys. Production profile
performance, filesystem/platform evidence and venue certification remain E07/E08
and the external maturity gates.
