# Readiness Admission

[`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs#L1) provides a bounded,
host-controlled gate for signal and order consumers. A scope starts closed;
only its [`ReadinessAuthority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L24)
can publish trusted readiness evidence. Consumer handles may admit or revoke,
but cannot open the gate themselves.

The authority validates metadata and recovery evidence. It does not authenticate
artifacts, establish venue entitlements, drive network recovery, or certify a
provider decoder. The host must derive evidence from its actual pinned-profile
owner and completed snapshot/replay barrier.

## Bind one consumer scope

[`ReadinessScopeDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L52)
binds a source, partition, venue, instrument, and expected profile. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L64) constructor
requires five nonempty ASCII identity components, each at most 128 bytes and
without whitespace or control characters. Read them through
[`source()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L86),
[`partition()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L90),
[`venue()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L94),
[`instrument()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L98), and
[`profile()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L102).

[`ReadinessAuthority::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L36)
requires a positive maximum scope count and a nondecreasing clock in the same
time domain as evidence deadlines. Registration through
[`add_scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L59) fails for
duplicate source/partition/venue/instrument tuples or when capacity is full.
The profile is not part of duplicate detection because each identity tuple
represents one scope with one immutable pinned profile.

## Recover and publish

Recovery starts with
[`begin_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L100),
which revokes prior admissions and returns a fresh
[`ReadinessRecoveryTicket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L12)
for that closed epoch. Construct trusted
[`ReadinessEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L121)
with its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L141)
constructor, then pass it to
[`prepare`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L116). Evidence
binds the ticket's exact scope and epoch to a profile, nonzero metadata
generation and revision, expiry deadline, recovery anchor, and separate signal
and order permissions. Preparation validates without publishing or changing
accepted evidence. [`publish`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L173)
revalidates the candidate and atomically opens that epoch only if no concurrent
revocation made the plan obsolete. The opaque
[`ReadinessPublication`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L18)
value is created by `prepare` and consumed by `publish`; its private ticket and
evidence prevent callers from manufacturing a plan or editing validated
evidence between phases.

The evidence deadline is expired when `clock() >= deadline`. Metadata generation
must not regress; within the same generation, revision and recovery anchor must
not regress. A newer generation can begin a new session with a lower sequence
anchor. Revoke before changing the source, session, subscription, metadata, or
permissions.

## Admit consumer work

The registered
[`ReadinessScope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L45) exposes its
immutable binding through [`definition()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L112).
An [`admit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L147) call validates
current epoch, expiry, and permission for
[`ReadinessAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L110)::[`Signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L112)
or [`ReadinessAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L110)::[`Order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L114).
The returned short-lived
[`ReadinessAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L85) holds no
lock across consumer code or I/O. Copy its immutable
[`ReadinessStamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60) with
[`stamp()`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L91) and validate it
again using [`admit_stamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L187)
immediately before dispatching work that waited in a queue.

An already admitted operation may finish after revocation. A copied stamp is
invalidated by a later epoch. Expiry revokes the epoch, so a backwards clock
step cannot revive old evidence. Dropping the authority revokes all its scopes.
Epoch exhaustion permanently closes admission. Panics while an admission is
held or while a clock callback runs also revoke future admissions.

## Example

The following uses an injected monotonic clock. A production host should use a
clock tied to the evidence deadline's origin and should derive evidence from
validated recovery state.

```rust
use of_readiness::{
    ReadinessAction, ReadinessAuthority, ReadinessError, ReadinessEvidence,
    ReadinessScopeDefinition,
};

let mut authority = ReadinessAuthority::new(1, || 100)?;
let scope = authority.add_scope(ReadinessScopeDefinition::new(
    "feed", "partition", "SIM", "ES", "profile.v1",
)?)?;
let ticket = authority.begin_recovery(&scope)?;
let evidence = ReadinessEvidence::new(&scope, "profile.v1", 1, 1, 200, 10, true, true)?;
let publication = authority.prepare(&ticket, evidence)?;
authority.publish(publication)?;

let admission = scope.admit(ReadinessAction::Order)?;
let queued_stamp = admission.stamp();
drop(admission);
scope.admit_stamp(&queued_stamp, ReadinessAction::Order)?;
# Ok::<(), ReadinessError>(())
```

## Errors and limits

[`ReadinessError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L17) is
non-exhaustive. It distinguishes invalid configuration, capacity and allocation
failure, foreign scope, closed or expired readiness, denied permission, profile
mismatch, evidence regression, obsolete epoch, poisoned state, and epoch
exhaustion. Treat every error as a closed admission result; retry only after
resolving the relevant stale evidence or recovery condition.

This gate authorizes admission at a point in time. It does not make queued work
safe by itself: validate a copied stamp again at final dispatch, and define
host-level cancellation for already-running operations. See the
[runtime readiness workflow](runtime-engine.md) and the
[native checkpoint restore flow](runtime-native-checkpoints.md).

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`ReadinessSignalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs#L14)

| Field | Meaning |
| --- | --- |
| [`signal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs#L16) | Signal evaluated under the stamped readiness epoch. |
| [`stamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs#L18) | Pass this stamp to execution's guarded submit/amend API. |
