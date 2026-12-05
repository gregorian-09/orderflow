# REST Snapshot Recovery for Range-Based Streams

[`RestSnapshotRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L229)
coordinates a snapshot response with incrementals that carry inclusive update
identifier ranges. It is useful when a stream update reports both a first
identifier and a final identifier and the host must bridge a REST snapshot to
the live stream. It stores only sequence metadata and bounded counters. The
host owns the HTTP request, authentication, decoded snapshot and incremental
payloads, book construction, queue, and readiness decision.

## Inclusive update ranges

[`UpdateRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L21)
represents an inclusive pair `(first, last)`. Its fields are private, so use
[`UpdateRange::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L33)
to reject reversed ranges. [`first`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L41),
[`last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L46), and
[`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L51)
expose the validated range. [`UpdateRangeError::Reversed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L61)
returns both invalid endpoints. The type does not prove that every identifier
inside a range corresponds to a distinct payload operation; that meaning
comes from the provider's update contract.

## Coordinator setup and diagnostics

[`RestSnapshotRecovery::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L236)
requires a [`SequenceDomain`](sequence-and-snapshot-recovery.md#sequence-domains-and-observations)
and a nonzero maximum number of buffered incrementals. It starts in
`AwaitingSnapshot`. A zero capacity is returned as
[`RestSnapshotRecoveryError::Recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L86)
wrapping the underlying [`ZeroBufferCapacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L54).

The accessors [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L250),
[`domain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L255),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L260),
[`next_expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L265),
[`max_buffered_incrementals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L270),
[`buffered_incrementals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L275),
and [`first_buffered_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L280)
report state without changing it. The first buffered ID is set from the first
retained range's `first()` value and remains available until replay completes
or the coordinator is reset.

## Snapshot-backed stream workflow

The host should connect to the stream and retain bounded update payloads while
obtaining a snapshot. Pass each incoming range to
[`observe_incremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L309).
Before a snapshot is installed, it returns `Buffered` and reserves one replay
slot; the host must retain the corresponding payload and ordering metadata.
The coordinator never copies those payloads.

After the host receives and validates a snapshot, call
[`install_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L384)
with the snapshot's final update identifier. If it is less than the first
buffered range's `first()` value, installation returns
[`SnapshotBehindFirstUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L91)
and leaves the recovery controller unchanged. Fetch a newer snapshot and
retry; do not apply the stale snapshot to the canonical book.

Successful installation enters `Replaying` and sets the scalar boundary to
the snapshot ID. Feed retained ranges back through `observe_incremental` in
arrival order:

- If a range's `last()` is at or before the snapshot boundary, the decision is
  [`Discarded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L161).
  Remove the payload from the host queue without applying it; the decision
  decrements the replay barrier.
- If a range covers the next expected identifier, including a range that
  overlaps the snapshot boundary, it returns
  [`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L154).
  Apply the payload once to the canonical state. The last identifier becomes
  the new sequence boundary and the replay count decreases.
- If a range starts after the expected identifier during replay, the method
  returns [`ReplayGap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L101)
  without advancing the sequence boundary. Discard that recovery attempt and
  obtain a fresh snapshot; the coordinator does not repair the missing range.

When every retained item has been applied or discarded, call
[`complete_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L401).
It enters `Live` only when the underlying replay count is zero, then clears
`first_buffered_update_id`. If incrementals remain, the wrapped recovery error
is [`ReplayPending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L68)
and the barrier remains active.

## Live range classification

While live, each range is checked against the last accepted final identifier.
[`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L154)
means the range overlaps or begins at the next expected identifier and may be
applied. [`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L168)
means its final ID is at or before the current boundary; it is not applied.
[`OutOfOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L175)
means an older range that is not an exact duplicate boundary. [`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L182)
means the range skips the next expected identifier; the coordinator counts it
as retained and closes the live path pending recovery.
[`Exhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L191)
means the sequence cannot advance beyond `u64::MAX`.

[`RestSnapshotRecoveryDecision::is_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L201)
is the concise check for the only decision that permits applying a payload.
[`range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L206)
returns the input range for every decision. Its variants are
[`Buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L147),
[`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L154),
[`Discarded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L161),
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L168),
[`OutOfOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L175),
[`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L182), and
[`Exhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L191).
The enum is non-exhaustive; downstream matches need a fallback arm.

## Authoritative streams without REST snapshots

For a provider whose first range is explicitly authoritative, call
[`observe_live_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L361).
Its first call enters live mode and observes that range. Later ranges use the
same overlap and gap rules. This shortcut is not suitable for a stream that
needs reconciliation with a separate snapshot.

[`start_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L289)
and [`mark_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L294)
are lower-level ways to establish live state from an authoritative stream or
known scalar boundary. [`request_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L299)
moves a detected gap back to the snapshot-waiting phase; it does not perform a
network request. [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L408)
clears state and the first buffered ID. The host must clear its own payload
queue at the same time.

## Errors

[`RestSnapshotRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L84)
wraps [`Recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L86)
state/capacity errors and reports
[`SnapshotBehindFirstUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L91)
or [`ReplayGap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L101).
The enum is non-exhaustive. A snapshot-behind error is retryable by fetching a
newer snapshot. A replay gap requires a new recovery attempt. A wrapped buffer
capacity error fails the underlying controller closed; use `reset` only after
the host has reconciled its retained payload queue.

## Copyable snapshot/replay workflow

The example uses a snapshot that represents update 102 and a retained stream
range that overlaps it. The host must apply the snapshot to its book before
feeding the retained range through this coordinator.

```rust
use of_adapters::{
    RestSnapshotRecovery, RestSnapshotRecoveryDecision, SequenceDomain, UpdateRange,
};

fn replay_one_range() -> Result<(), Box<dyn std::error::Error>> {
    let mut recovery = RestSnapshotRecovery::new(SequenceDomain::Instrument, 16)?;
    let updates = UpdateRange::new(101, 103)?;
    let first = recovery.observe_incremental(updates)?;
    assert!(matches!(first, RestSnapshotRecoveryDecision::Buffered { .. }));

    // Fetch, validate, and apply the snapshot through the host's own code.
    recovery.install_snapshot(102)?;
    let replay = recovery.observe_incremental(updates)?;
    assert!(replay.is_applied());
    // Apply the retained update payload once, then release it from the host queue.
    recovery.complete_replay()?;
    Ok(())
}
```

This coordinator's result is an admission decision, not proof that the host
mutated the book, persisted the update, or published readiness. Keep those
steps ordered with the payload queue and snapshot transaction.

## See also

- [Sequence Tracking and Snapshot Recovery](sequence-and-snapshot-recovery.md)
- [HTTP Transport](http-transport.md)
- [Recovery Deadlines](recovery-deadlines.md)
