# Runtime Subscription Batches

The subscription batch API validates an ordered group of subscribe and
unsubscribe commands before making any adapter calls, then reports the result
of every command after admission. Use it when configuration reloads or startup
reconciliation needs an explicit policy for partial success. It does not take
a snapshot of current remote subscriptions and cannot roll back a provider
action.

For one-at-a-time changes, the runtime's
[`Engine::subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L614)
and [`Engine::unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs#L624)
methods remain the direct interface.

## Commands and policy

[`SubscriptionChange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L23)
is a non-exhaustive command enum. Its
[`Subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L25)
variant owns a [`SubscribeReq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L12);
[`Unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L27)
owns a [`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15). The
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L36) accessor
borrows the affected venue/symbol pair. Preparation accepts at most
[`MAX_SUBSCRIPTION_BATCH_ITEMS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L16)
commands, with each venue and symbol component nonblank and no longer than
[`MAX_SUBSCRIPTION_COMPONENT_BYTES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L18)
UTF-8 bytes. A batch cannot contain the same exact venue/symbol pair twice,
even if one command subscribes and another unsubscribes it. Depth zero is
forwarded unchanged so its meaning remains adapter-specific.

[`SubscriptionBatchPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L47)
chooses what happens after the first failure:

| Policy | Later commands after a failure | What the caller receives |
| --- | --- | --- |
| [`StopOnError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L49) | Not submitted | Each remaining command has [`NotAttempted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L140). |
| [`ContinueOnError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L51) | Still submitted in original order | Each command has its own observed outcome. |

Neither option provides a remote transaction. The adapter or venue may have
changed state even when an operation reports an error.

## Prepare, inspect, apply

[`Engine::prepare_subscription_batch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L256)
validates and copies commands into an owned
[`SubscriptionBatchPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L110).
It does not call the adapter, write audit records, or mutate engine market
state. Invalid count, symbol, or duplicate input returns
[`SubscriptionBatchError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L61)
with [`TooManyItems`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L63),
[`InvalidSymbol(index)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L65),
or [`DuplicateSymbol(index)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L67).

The plan's [`changes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L120)
and [`policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L124)
accessors let a caller inspect the frozen order and selected policy. A plan is
bound to the originating engine and its current subscription/configuration
context. Applying a nonempty valid batch, making an individual subscription
change, starting/stopping, changing configuration through reload, or replacing
the backend invalidates earlier plans. Adapter polling does not invalidate a
plan, because it may change remote state and the plan is not a remote-state
snapshot.

[`Engine::apply_subscription_batch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L298)
requires exclusive mutable access to the engine. It checks plan validity and
writes an audit intent before calling the adapter. A stale plan returns
[`InvalidatedPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L69)
without submitting commands. If the intent audit fails, it returns
[`AuditAdmission(error)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L71)
and no adapter command is submitted. Audit-file prefixes or rotation may
already have occurred and cannot be undone.

```mermaid
flowchart TD
    C[Ordered changes] --> P[prepare_subscription_batch]
    P -->|invalid input| E[Return validation error; no adapter calls]
    P -->|valid| PLAN[SubscriptionBatchPlan]
    PLAN --> I[Inspect frozen commands and policy]
    I --> A[apply_subscription_batch]
    A -->|invalidated or audit admission fails| N[No command submitted]
    A -->|admitted| LOOP[Submit in original order]
    LOOP --> R[SubscriptionBatchReport: one result per command]
```

An empty plan is valid. Applying it returns an empty report without adapter
I/O, audit intent, or invalidating other plans.

## Per-command outcomes

After intent admission, `apply_subscription_batch` returns a report even if
adapter or per-command audit operations fail. Each
[`SubscriptionItemResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L145)
preserves the original change through [`change`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L152)
and records one [`SubscriptionOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L132)
through [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L156).
The outcomes are:

- [`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L134): the adapter and follow-up audit operation returned success.
- [`AdapterFailed(error)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L136): the adapter returned an error; its side effects are unknown.
- [`AppliedAuditFailed(error)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L138): the adapter succeeded, but the following audit failed. The command remains applied.
- [`NotAttempted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L140): stop-on-error prevented submission.

[`SubscriptionBatchReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L166)
exposes the selected [`policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L174),
ordered [`results`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L178),
and [`audit_recorded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L182)
flag. `audit_recorded` means an intent record was written for a nonempty batch;
it does not mean every command's outcome was successful. Inspect every result
before proceeding.

The batch reports attempted actions and makes no compensating call. An
unsubscribe also revokes that symbol's consumer scope before calling the
adapter; if the adapter then fails, the report exposes the failed command but
does not restore the revoked scope. If an adapter error or post-action audit
error leaves remote state uncertain, reconcile against the provider before
preparing a retry. A successful report only means the accounting call
completed; it does not establish market-data readiness.

## Copyable call shape

The application supplies its own symbols and adapter policy. A minimal batch
can be assembled and applied as follows:

```rust
use of_adapters::SubscribeReq;
use of_core::SymbolId;
use of_runtime::{
    Engine, SubscriptionBatchPolicy, SubscriptionChange,
};

fn subscribe_one<A, S>(engine: &mut Engine<A, S>, symbol: SymbolId)
    -> Result<(), Box<dyn std::error::Error>>
where
    A: of_adapters::MarketDataAdapter,
    S: of_signals::SignalModule,
{
    let changes = [SubscriptionChange::Subscribe(SubscribeReq {
        symbol,
        depth_levels: 10,
    })];
    let plan = engine.prepare_subscription_batch(
        &changes,
        SubscriptionBatchPolicy::StopOnError,
    )?;
    let report = engine.apply_subscription_batch(plan)?;
    for item in report.results() {
        println!("{:?}: {:?}", item.change(), item.outcome());
    }
    Ok(())
}
```

The example returns `Ok(())` once admission and reporting succeeded; callers
must still inspect each [`outcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs#L156)
to determine whether the provider applied the corresponding command.

## See also

- [Runtime Engine and Market-Data Ingestion](runtime-engine.md)
- [Market-Data Adapter Contract](market-data-adapter-contract.md)
- [Composable Adapter SDK](adapter-sdk.md)
- [Sequences, Quality, Readiness, and Recovery](../concepts/sequences-quality-readiness-recovery.md)
