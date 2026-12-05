# Sequence Tracking and Snapshot Recovery

This reference describes the provider-neutral sequence tracker and snapshot
recovery controller in `of_adapters`. They coordinate sequence continuity and
readiness decisions. They do not retain market-data payloads, request a
provider snapshot, rebuild a book, or publish runtime readiness; those duties
remain with the adapter or host that owns the feed and canonical state.

## Sequence domains and observations

[`SequenceDomain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L9)
labels what a sequence number covers:
[`Packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L11),
[`Message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L13),
[`Channel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L15),
[`Partition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L17), or
[`Instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L19).
The domain is descriptive metadata; it does not change the arithmetic or
create a separate tracker automatically. Keep one tracker per independently
sequenced stream.

[`SequenceTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L78)
has no allocation and stores only its domain and last accepted value. Use
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L85) when the first
observation establishes the boundary, or
[`with_last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L90) when a
trusted snapshot or persisted checkpoint supplies it. The
[`domain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L98),
[`last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L103), and
[`next_expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L108)
accessors report the current boundary. `next_expected` returns `None` before
any value is accepted and after `u64::MAX`.

[`observe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L125)
classifies the received number as a
[`First`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L27),
[`Next`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L32),
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L37),
[`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L42),
[`OutOfOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L49), or
[`Exhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L56)
[`SequenceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L25).
Only `First` and `Next` advance `last`. Duplicates, gaps, and older values do
not change the tracker, so the same missing boundary can be retried after
recovery. Once `last` is `u64::MAX`, every further observation is exhausted;
sequence wraparound is not inferred.

[`is_contiguous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L66)
returns true for `First` and `Next`.
[`requires_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L71)
returns true for `Gap` and `Exhausted`; an older out-of-order value is
classified separately and does not by itself request recovery. Callers decide
whether their feed policy should drop, quarantine, or separately investigate
such a value. [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L116)
clears the accepted number while preserving the domain.

## Recovery controller states

[`RecoveryController`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L157)
tracks one domain's recovery state, accepted sequence boundary, and the count
of payloads the owner has retained for replay. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L166) constructor
requires a nonzero incremental buffer capacity and starts in
[`AwaitingSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L17).
The controller stores only a count: the adapter must retain each associated
incremental payload, sequence, and required ordering in its own bounded queue.

The states are [`AwaitingSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L17),
[`Live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L19),
[`GapDetected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L21),
[`Replaying`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L23), and
[`Failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L25). Their
normal transition path is:

```mermaid
stateDiagram-v2
    [*] --> AwaitingSnapshot
    AwaitingSnapshot --> Replaying: install_snapshot(boundary)
    AwaitingSnapshot --> Live: start_live() or mark_live(boundary)
    AwaitingSnapshot --> AwaitingSnapshot: buffer incrementals
    Replaying --> Live: replay all retained incrementals; complete_replay()
    Replaying --> Live: mark_live(boundary), only with no retained items
    Replaying --> GapDetected: another gap
    Replaying --> Replaying: accept or discard retained replay item
    Live --> GapDetected: sequence gap
    GapDetected --> AwaitingSnapshot: request_snapshot()
    GapDetected --> Replaying: install_snapshot(boundary)
    GapDetected --> GapDetected: buffer incrementals
    AwaitingSnapshot --> Failed: owner buffer reaches capacity
    GapDetected --> Failed: owner buffer reaches capacity
    Live --> Failed: sequence exhausted
    Replaying --> Failed: owner buffer reaches capacity or sequence exhausted
    Failed --> AwaitingSnapshot: reset()
```

The diagram omits invalid transitions, which return an error without changing
the state unless noted below. A buffer overflow fails the controller closed;
`reset` is then required before a new recovery attempt.

[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L182),
[`domain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L187),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L192),
[`next_expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L197),
[`max_buffered_incrementals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L202),
and [`buffered_incrementals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L207)
are read-only diagnostics. The controller does not check that its count equals
the host queue length; the caller must update both consistently.

## Establishing a live boundary

Use [`start_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L240)
only when the first observed stream update is the feed's authoritative
starting boundary. It is accepted only from `AwaitingSnapshot` before anything
has been buffered. The first update then produces a `First` observation and
is admitted as contiguous.

Use [`mark_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L217)
when the host already has a trusted sequence boundary but does not need to
install a snapshot through this controller. It can be called from
`AwaitingSnapshot`, or from `Replaying` after all counted replay items have
been applied or discarded. It replaces the tracked boundary and moves to
`Live`. Ordinary snapshot workflows should instead call
[`install_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L268)
and then complete replay.

## Observing incrementals and retaining payloads

[`observe_incremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L321)
returns a [`RecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L110):
[`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L112),
[`Buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L114),
[`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L121),
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L130),
[`OutOfOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L135), or
[`Exhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L142).

- In `AwaitingSnapshot` or `GapDetected`, the controller reserves one replay
  slot and returns `Buffered`. The caller must retain this update.
- In `Live`, a `First` or `Next` observation returns `Applied`; only then is
  the caller permitted to apply that incremental to its canonical state.
- A gap moves the state to `GapDetected`, reserves a slot for the update that
  revealed the gap, and returns the expected and received sequence numbers.
  The caller must retain the payload and begin its provider-specific recovery
  workflow before applying further data.
- A duplicate or out-of-order update is not counted as buffered and must not
  be applied based on that decision.
- Exhaustion moves the state to `Failed`. The sequence space does not wrap.

If reserving a slot exceeds capacity, the call returns
[`RecoveryError::BufferFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L63)
and changes the state to `Failed`. The host must stop admitting updates,
reconcile or discard its retained queue according to its policy, and call
[`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L422) only when it
is ready to start fresh. Reset clears the controller's count and sequence
boundary; it cannot clear the host's payload queue.

When a gap is reported, [`request_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L253)
moves `GapDetected` to `AwaitingSnapshot`; it also succeeds when already
awaiting a snapshot. It does not send a request or clear the buffered count.
After the host obtains and validates a snapshot, call
`install_snapshot` with the last sequence represented by that snapshot. This
sets the boundary and enters `Replaying`, leaving the retained count intact.

During replay, submit retained incrementals in feed order through
`observe_incremental`. A contiguous replay item returns `Applied` and reduces
the controller's outstanding count by one. If the installed snapshot already
represents an item, discard its payload in the host and call
[`discard_replayed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L306)
to decrement the barrier. Do not decrement for an item that the snapshot does
not cover and do not apply an update classified as duplicate or out of order.
Once every retained item has been applied or discarded, call
[`complete_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L284)
to enter `Live`.

## Errors and transition guarantees

[`RecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L52)
includes [`ZeroBufferCapacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L54),
[`InvalidTransition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L56),
[`BufferFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L63),
[`ReplayPending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L68), and
[`NoBufferedReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L73).
`InvalidTransition` carries the current
[`RecoveryState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L15) and
attempted [`RecoveryOperation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L30).
For ordinary invalid transitions, the controller does not perform the
requested transition. `BufferFull` is the deliberate exception: it changes
the state to `Failed` so further updates are not treated as live.

`complete_replay` returns `ReplayPending` and leaves the state unchanged while
the retained count is nonzero. `discard_replayed` returns `NoBufferedReplay`
without changing state when there is nothing left to discard. The operation
enum also names [`BufferIncremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L44)
and [`DiscardReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L46)
for structured transition diagnostics.

## Copyable host workflow

The snippet shows the boundary between the controller and a host-owned
payload queue. `apply_to_book` and queue operations stand for the adapter's
own validated storage and domain update code.

```rust
use of_adapters::{
    RecoveryController, RecoveryDecision, RecoveryState, SequenceDomain,
};

fn ingest(
    recovery: &mut RecoveryController,
    sequence: u64,
) -> Result<bool, Box<dyn std::error::Error>> {
    match recovery.observe_incremental(sequence)? {
        RecoveryDecision::Applied(_) => Ok(true),
        RecoveryDecision::Buffered { .. } | RecoveryDecision::Gap { .. } => {
            // Retain the corresponding payload in a bounded host-owned queue.
            Ok(false)
        }
        RecoveryDecision::Duplicate { .. }
        | RecoveryDecision::OutOfOrder { .. }
        | RecoveryDecision::Exhausted { .. } => Ok(false),
    }
}

fn new_recovery() -> Result<RecoveryController, of_adapters::RecoveryError> {
    RecoveryController::new(SequenceDomain::Channel, 4)
}
```

The return value means “the controller admitted this sequence as contiguous,”
not that the update was persisted or applied to an order book. The caller must
apply it only after the `Applied` decision and coordinate book mutation,
snapshot installation, queue ownership, and readiness publication itself.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`RestSnapshotRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L84)

| Variant field | Meaning |
| --- | --- |
| [`SnapshotBehindFirstUpdate.first_buffered_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L95) | First identifier in the first retained stream update. |
| [`ReplayGap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L103) | Next identifier required by the installed snapshot boundary. |
| [`ReplayGap.first`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L105) | First identifier in the retained update. |
| [`ReplayGap.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L107) | Final identifier in the retained update. |
| [`SnapshotBehindFirstUpdate.snapshot_last_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L93) | Final identifier represented by the snapshot. |

### [`RestSnapshotRecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L145)

| Variant field | Meaning |
| --- | --- |
| [`Buffered.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L149) | Range carried by the retained update. |
| [`Buffered.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L151) | Number of retained updates, including this update. |
| [`Applied.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L156) | Range admitted as contiguous or overlapping the next expected id. |
| [`Applied.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L158) | Scalar sequence observation for the range's final identifier. |
| [`Discarded.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L163) | Range represented by the snapshot. |
| [`Duplicate.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L170) | Repeated range. |
| [`OutOfOrder.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L177) | Older range. |
| [`Gap.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L184) | Range that exposed the gap. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L186) | Next identifier required for continuity. |
| [`Gap.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L188) | Number of retained updates, including this update. |
| [`Exhausted.range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L193) | Range observed after sequence exhaustion. |
| [`Discarded.snapshot_last_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L165) | Final identifier represented by the installed snapshot. |
| [`Duplicate.last_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L172) | Current accepted final identifier. |
| [`OutOfOrder.last_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L179) | Current accepted final identifier. |
| [`Exhausted.last_update_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L195) | Last accepted identifier. |

### [`UpdateRangeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L59)

| Variant field | Meaning |
| --- | --- |
| [`Reversed.first`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L63) | Reported first identifier. |
| [`Reversed.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L65) | Reported final identifier. |

### [`RecoveryDeadlineError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L16)

| Variant field | Meaning |
| --- | --- |
| [`Expired.elapsed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L24) | Elapsed monotonic time since the attempt began. |
| [`Expired.timeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L26) | Configured maximum duration, inclusive at expiry. |

### [`RecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L52)

| Variant field | Meaning |
| --- | --- |
| [`InvalidTransition.state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L58) | Current state at the time of the operation. |
| [`InvalidTransition.operation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L60) | Operation the caller attempted. |
| [`BufferFull.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L65) | Configured maximum number of buffered incrementals. |
| [`ReplayPending.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L70) | Number of incrementals still expected from the caller. |

### [`RecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L110)

| Variant field | Meaning |
| --- | --- |
| [`Buffered.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L116) | Sequence value retained by the caller's bounded buffer. |
| [`Buffered.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L118) | Number of buffered incrementals including this value. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L123) | Next sequence required for continuity. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L125) | Received sequence that exposed the gap. |
| [`Gap.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L127) | Number of incrementals the caller must retain for replay. |
| [`Duplicate.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L132) | Last accepted sequence. |
| [`OutOfOrder.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L137) | Last accepted sequence. |
| [`OutOfOrder.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L139) | Received older sequence. |
| [`Exhausted.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L144) | Last accepted sequence. |
| [`Exhausted.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs#L146) | Received sequence after exhaustion. |

### [`SequenceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L25)

| Variant field | Meaning |
| --- | --- |
| [`First.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L29) | The accepted first value. |
| [`Next.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L34) | The accepted value. |
| [`Duplicate.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L39) | The last accepted value. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L44) | The next value required for continuity. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L46) | The value that was observed. |
| [`OutOfOrder.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L51) | The last accepted value. |
| [`OutOfOrder.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L53) | The value that was observed. |
| [`Exhausted.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L58) | The final accepted value. |
| [`Exhausted.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L60) | The value observed after exhaustion. |

## See also

- [REST snapshot recovery](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs#L21)
- [Recovery deadlines](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs#L16)
- [Binary decoding and stream framing](binary-framing.md)
- [Market-data adapter contract](market-data-adapter-contract.md)
