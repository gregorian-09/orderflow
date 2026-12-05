# Sequences, Quality Flags, Readiness, and Recovery

These concepts describe different questions:

- **Sequence:** where an event belongs in a source-defined ordering.
- **Quality:** what the consumer knows about the event or feed condition.
- **Readiness:** whether a specific consumer action is currently admitted under
  scoped evidence and permissions.
- **Recovery:** how state is rebuilt or resumed after a gap, restart, or other
  loss of continuity.

One does not imply the others. A connected feed may have a sequence gap; a
quality flag does not repair it; a completed replay does not automatically
authorize order submission.

## Sequence numbers

Trade and book events can carry a sequence value. Its scope and meaning are
source-specific: it may count messages, packets, instruments, channels, or
another unit. Provider documentation and adapter behavior determine whether
numbers are contiguous, can reset, can wrap, or require a separate snapshot
baseline.

The runtime or adapter can detect some sequence conditions, but a sequence
value by itself is not proof of continuity. Do not compare sequence values from
different sources or scopes unless the source contract defines that comparison.

## Quality flags

[`DataQualityFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L43) is a
bitset used to carry conditions such as
[`STALE_FEED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L49),
[`SEQUENCE_GAP`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L51),
[`CLOCK_SKEW`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L53),
[`DEPTH_TRUNCATED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L55),
[`OUT_OF_ORDER`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L57), and
[`ADAPTER_DEGRADED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L59).
Multiple flags can be combined. The flags summarize known conditions; they do
not repair source data or independently establish which consumer actions are
safe.

Signals may use quality information to block or modify their result. The
application must understand the policy for each flag and must not treat
[`DataQualityFlags::NONE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/analytics/quality.rs#L47)
as provider certification or permission to trade.

## Readiness

[`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs) provides scoped
admission through
[`ReadinessAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L110):
[`ReadinessAction::Signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L112)
evaluation or publication, and
[`ReadinessAction::Order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L114)
submission or amendment. A
[`ReadinessScopeDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L52)
binds source, partition, venue, instrument, and profile identities. A host
creates [`ReadinessEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L121)
from its actual pinned owners and permissions, and the readiness authority
checks that evidence against the current scope and recovery epoch.

Readiness is a gate over host-supplied evidence. It does not authenticate a
provider, inspect arbitrary external metadata, obtain a book snapshot, or
perform recovery. The host remains responsible for deriving truthful evidence
and revoking it when its assumptions change.

## Recovery

Recovery may involve reconnecting a source, obtaining a snapshot, replaying
records after an anchor, rebuilding books or analytics, checking metadata, and
publishing fresh evidence. Which steps are required depends on the provider and
the state being recovered.

Orderflow provides recovery and replay components, but the host/runtime owns
the decision to reconstruct domain state and declare consumers ready. A replay
that validates stored records is not automatically a complete runtime restore.
State that was not captured or replayed must be acknowledged as lost or rebuilt
from another trusted source.

## Practical sequence

```mermaid
flowchart TD
    Gap["Gap or restart"] --> Close["Close affected consumer admission"]
    Close --> Baseline["Obtain source baseline and replay required records"]
    Baseline --> Validate["Validate state, identity, metadata, and permissions"]
    Validate --> Publish["Publish fresh scoped evidence for the new recovery epoch"]
```

Do not reopen a consumer solely because a transport reconnect succeeded or a
replay function returned success. For the admission API, see the
[readiness reference](../api-reference/readiness-admission.md). For recovery
operations, see [Persistence and Recovery](../operations-and-compatibility/persistence-and-recovery.md).
Provider-specific runtime behavior is described in the
[runtime recovery driver reference](../api-reference/runtime-provider-recovery.md).
