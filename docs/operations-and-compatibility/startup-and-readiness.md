# Startup and Readiness

Runtime readiness reports whether the host has published a market-data
continuity barrier. It does not decide whether the data is suitable for every
application action. A successful connection is only the start of synchronization:
a feed may still need an initial snapshot, sequence continuity, and acceptable
data-quality state before its events are safe to use.

## Readiness lifecycle

[`Engine::start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L457)
connects the configured adapter and places the runtime in
[`RuntimeReadiness::Synchronizing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L124).
For a live feed, the adapter or its host bridge must establish the provider's
initial state and continuity before the host calls
[`Engine::mark_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L563).
The call is the runtime's readiness publication; it does not fetch a snapshot
or prove provider certification on its own.

```mermaid
stateDiagram-v2
    [*] --> Stopped
    Stopped --> Synchronizing: start connects adapter
    Synchronizing --> MarketDataReady: snapshot and continuity established
    MarketDataReady --> Recovering: gap or recovery trigger
    Recovering --> MarketDataReady: recovery complete and quality clear
    Synchronizing --> FailedClosed: invalid or unsafe state
    Recovering --> FailedClosed: recovery cannot establish continuity
    MarketDataReady --> Degraded: runtime or feed degradation
    Degraded --> Recovering: recovery begins
    FailedClosed --> Synchronizing: fresh start after host remediation
    MarketDataReady --> Stopped: stop call
```

The runtime reports the current state through
[`Engine::readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L534).
The [`RuntimeReadiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L119)
variants describe these operating conditions:

| State | Meaning to the integrating application |
| --- | --- |
| [`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L122) | Runtime processing has not started or has been stopped. |
| [`Synchronizing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L124) | The adapter is connected or starting, but the market-data readiness barrier has not been published. |
| [`MarketDataReady`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L126) | The host has published that the configured market-data recovery and quality conditions are satisfied. |
| [`Recovering`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L128) | The previous continuity claim has been revoked while recovery is in progress. |
| [`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L130) | The runtime is operating with a degraded condition; applications should follow their own policy for affected work. |
| [`FailedClosed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L132) | Runtime admission is closed until the host resolves the condition and starts a fresh lifecycle. |

The enum is non-exhaustive. Applications should treat unknown future states as
not ready, rather than assuming they are equivalent to
[`MarketDataReady`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L126).

## What the readiness state proves

`MarketDataReady` is a host-published runtime state. The runtime does not infer
venue sequence correctness from socket connectivity. It also does not certify
that a provider profile is approved for production or that external credentials
and permissions are valid. The adapter and recovery owner establish their
respective evidence; the host decides when that evidence is sufficient to call
[`mark_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L563).

The runtime can reject readiness publication when it is stopped, in a
failed-closed state, has poisoned checkpoint state, or still has active quality
flags. A host should therefore publish readiness only after all prerequisites
for the selected source and instrument have completed.

For order or signal dispatch that needs a separately scoped evidence check,
`RuntimeReadiness` alone is not the admission mechanism. The
[`ReadinessAuthority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L24)
issues evidence-bound permissions for an immutable
[`ReadinessScopeDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L52).
The host prepares and publishes
[`ReadinessEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L121),
then checks the required
[`ReadinessAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L110)
through [`ReadinessScope::admit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L147).
Work delayed in a queue should revalidate its
[`ReadinessStamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60)
immediately before dispatch with
[`ReadinessScope::admit_stamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L187).

## Responding to a gap or reconnect

When a sequence gap, reconnect, stale snapshot, or other event invalidates the
current continuity claim, call
[`Engine::begin_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L543).
It revokes consumer readiness and changes the runtime state; it does not
request a provider snapshot or rebuild a book. The feed-specific recovery owner
must obtain a valid baseline, apply updates in the provider's required order,
and confirm that the resulting state is continuous. After recovery completes
and quality flags are clear, the host can publish readiness again with
[`Engine::mark_market_data_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L563).

Use [`Engine::fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L603)
when continuing to poll or ingest could make state less trustworthy. It closes
runtime readiness but does not itself disconnect the provider. The host remains
responsible for stopping unsafe downstream work and for deciding what evidence
is needed before restarting.

## Operational checks

Before treating market data as ready, confirm that:

- the expected source, venue, partition, instrument, and provider profile are
  the ones supplying events;
- the provider's initial snapshot or recovery baseline is complete;
- sequence continuity has been established from that baseline;
- no active quality condition invalidates the data needed by the application;
- where scoped readiness admission is used, each consumer has current,
  scope-matched permission evidence;
- where queued work uses readiness stamps, it revalidates the stamp before
  dispatch.

Before resuming after recovery, repeat these checks against the recovered state.
Transport reconnection alone is not a recovery completion signal.

## Shutdown boundary

[`Engine::stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L485)
performs a best-effort poll of already available events and marks the runtime
stopped. Its signature does not return drain or audit errors. Applications that
need owned workers, bounded waits, cancellation outcomes, or final persistence
reports can transfer the engine to
[`Engine::shutdown_owned`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L176)
and inspect its [`RuntimeShutdownReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/contracts.rs#L111).
For a final native checkpoint at the WAL barrier, use
[`Engine::shutdown_owned_with_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown/mod.rs#L195).
See the [runtime clocks and shutdown reference](../api-reference/runtime-config-clocks-shutdown.md)
for deadlines, cancellation, and completion semantics.

## See also

- [Runtime engine and market-data ingestion](../api-reference/runtime-engine.md)
- [Runtime provider recovery](../api-reference/runtime-provider-recovery.md)
- [Readiness admission](../api-reference/readiness-admission.md)
- [Sequence, quality, readiness, and recovery concepts](../concepts/sequences-quality-readiness-recovery.md)
- [Persistence, replay, and evidence concepts](../concepts/persistence-replay-and-evidence.md)
