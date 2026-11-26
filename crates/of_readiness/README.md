# of_readiness

Dependency-free, opt-in consumer admission under exact source, partition,
venue, instrument and pinned profile identities. New scopes start closed.
Only a trusted host controller can publish fresh metadata and recovery evidence.
Cloned consumer handles can admit or revoke; they cannot open scopes.

```rust
use of_readiness::*;
let mut owner = ReadinessAuthority::new(1, || 100)?;
let scope = owner.add_scope(ReadinessScopeDefinition::new(
    "feed", "partition", "SIM", "ES", "profile.v1",
)?)?;
let ticket = owner.begin_recovery(&scope)?;
let evidence = ReadinessEvidence::new(&scope, "profile.v1", 1, 1, 200, 10, true, true)?;
owner.publish(owner.prepare(&ticket, evidence)?)?;
let signal_stamp = scope.admit(ReadinessAction::Signal)?.stamp();
scope.admit_stamp(&signal_stamp, ReadinessAction::Order)?;
scope.revoke()?;
assert!(scope.admit_stamp(&signal_stamp, ReadinessAction::Order).is_err());
# Ok::<(), ReadinessError>(())
```

Evidence is bound to the current closed recovery epoch and its exact owner and
scope. Preparing does not open admission. Publication checks profile identity,
metadata freshness and nonregressing metadata generation/revision/recovery anchor.
A newer metadata generation allows a new session's lower stream anchor. Revoke
before metadata, permission, session, subscription or source changes. Expiry and
epoch exhaustion close admission; old evidence, queued stamps and cached signals
cannot reopen a recovered scope. Dropping the authority revokes its consumers.

The host must derive attestations from actual pinned-profile metadata owners and
validated snapshot/replay barriers. This contract does not authenticate artifacts,
grant venue entitlement, drive network recovery or certify a production decoder.
The injected clock must be nondecreasing and share the deadline origin.

Admission linearizes at a consistent epoch sample. Already admitted operations
may finish after revocation; queue admission alone never authorizes later dispatch.
Revalidate stamps at the final consumer. No lock spans caller code or I/O. Panics
while admitted or validating a clock revoke subsequent admission. Control-plane
registration and publication may allocate; scope count is fixed by the host bound.
