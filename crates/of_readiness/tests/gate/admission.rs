//! Owner, scope and epoch fencing across real recovery/admission transitions.
//!
//! Test cases include `prepare_is_closed_expiry_is_sticky_and_recovery_invalidates_cached_stamps`,
//! `evidence_and_publications_are_bound_to_owner_scope_epoch_and_profile`,
//! `permissions_and_panics_are_scoped_and_authority_drop_closes_all_consumers`,
//! `cross_thread_revocation_rejects_old_intents_after_reopening`, among related boundary cases. The
//! file is grouped under `crates/of_readiness/tests/gate`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_readiness::*;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

fn setup() -> (
    ReadinessAuthority,
    ReadinessScope,
    ReadinessScope,
    Arc<AtomicU64>,
) {
    let clock = Arc::new(AtomicU64::new(100));
    let observed = clock.clone();
    let mut owner = ReadinessAuthority::new(2, move || observed.load(Ordering::Relaxed)).unwrap();
    let one = owner.add_scope(definition("ONE")).unwrap();
    let two = owner.add_scope(definition("TWO")).unwrap();
    (owner, one, two, clock)
}
fn definition(name: &str) -> ReadinessScopeDefinition {
    ReadinessScopeDefinition::new("feed", "p", "SIM", name, "v1").unwrap()
}
fn proof(scope: &ReadinessScope, revision: u64) -> ReadinessEvidence {
    ReadinessEvidence::new(scope, "v1", 1, revision, 200, revision, true, true).unwrap()
}
fn open(owner: &ReadinessAuthority, scope: &ReadinessScope, revision: u64) {
    let ticket = owner.begin_recovery(scope).unwrap();
    owner
        .publish(owner.prepare(&ticket, proof(scope, revision)).unwrap())
        .unwrap();
}
#[test]
fn prepare_is_closed_expiry_is_sticky_and_recovery_invalidates_cached_stamps() {
    let (owner, scope, _, clock) = setup();
    assert!(scope.admit(ReadinessAction::Signal).is_err());
    let ticket = owner.begin_recovery(&scope).unwrap();
    let plan = owner.prepare(&ticket, proof(&scope, 1)).unwrap();
    assert!(scope.admit(ReadinessAction::Order).is_err());
    owner.publish(plan).unwrap();
    let stamp = scope.admit(ReadinessAction::Signal).unwrap().stamp();
    assert!(scope.admit_stamp(&stamp, ReadinessAction::Order).is_ok());
    clock.store(200, Ordering::Relaxed);
    assert!(matches!(
        scope.admit(ReadinessAction::Order),
        Err(ReadinessError::Expired)
    ));
    clock.store(100, Ordering::Relaxed);
    assert!(scope.admit(ReadinessAction::Order).is_err());
    open(&owner, &scope, 2);
    assert!(matches!(
        scope.admit_stamp(&stamp, ReadinessAction::Order),
        Err(ReadinessError::Obsolete)
    ));
}
#[test]
fn evidence_and_publications_are_bound_to_owner_scope_epoch_and_profile() {
    let (owner, one, two, _) = setup();
    let first = owner.begin_recovery(&one).unwrap();
    let old = proof(&one, 1);
    let other = owner.begin_recovery(&two).unwrap();
    assert!(matches!(
        owner.prepare(&other, old.clone()),
        Err(ReadinessError::ForeignScope)
    ));
    let plan = owner.prepare(&first, old.clone()).unwrap();
    let next = owner.begin_recovery(&one).unwrap();
    assert!(matches!(
        owner.prepare(&next, old),
        Err(ReadinessError::Obsolete)
    ));
    assert!(matches!(owner.publish(plan), Err(ReadinessError::Obsolete)));
    let wrong = ReadinessEvidence::new(&one, "wrong", 1, 1, 200, 1, true, true).unwrap();
    assert!(matches!(
        owner.prepare(&next, wrong),
        Err(ReadinessError::ProfileMismatch)
    ));
    let (foreign, _, _, _) = setup();
    assert!(matches!(
        foreign.begin_recovery(&one),
        Err(ReadinessError::ForeignScope)
    ));
    open(&owner, &one, 2);
    open(&owner, &two, 1);
    let stamp = one.admit(ReadinessAction::Order).unwrap().stamp();
    assert!(matches!(
        two.admit_stamp(&stamp, ReadinessAction::Order),
        Err(ReadinessError::Obsolete)
    ));
    let ticket = owner.begin_recovery(&one).unwrap();
    assert!(matches!(
        owner.prepare(&ticket, proof(&one, 1)),
        Err(ReadinessError::EvidenceRegression)
    ));
    assert!(two.admit(ReadinessAction::Order).is_ok());
}
#[test]
fn permissions_and_panics_are_scoped_and_authority_drop_closes_all_consumers() {
    let (owner, one, two, _) = setup();
    open(&owner, &two, 1);
    let ticket = owner.begin_recovery(&one).unwrap();
    let limited = ReadinessEvidence::new(&one, "v1", 1, 1, 200, 1, true, false).unwrap();
    owner
        .publish(owner.prepare(&ticket, limited).unwrap())
        .unwrap();
    assert!(matches!(
        one.admit(ReadinessAction::Order),
        Err(ReadinessError::PermissionDenied)
    ));
    assert!(std::panic::catch_unwind(|| {
        let _guard = one.admit(ReadinessAction::Signal).unwrap();
        panic!("consumer failed");
    })
    .is_err());
    assert!(one.admit(ReadinessAction::Signal).is_err());
    assert!(two.admit(ReadinessAction::Order).is_ok());
    drop(owner);
    assert!(two.admit(ReadinessAction::Order).is_err());
}
#[test]
fn cross_thread_revocation_rejects_old_intents_after_reopening() {
    let (owner, one, _, _) = setup();
    open(&owner, &one, 1);
    let stamp = one.admit(ReadinessAction::Signal).unwrap().stamp();
    let scope = one.clone();
    std::thread::spawn(move || scope.revoke().unwrap())
        .join()
        .unwrap();
    assert!(one.admit_stamp(&stamp, ReadinessAction::Order).is_err());
    open(&owner, &one, 2);
    assert!(one.admit_stamp(&stamp, ReadinessAction::Order).is_err());
    assert!(one.admit(ReadinessAction::Order).is_ok());
}
#[test]
fn bounded_registration_failure_preserves_existing_admission() {
    let (mut owner, one, _, _) = setup();
    open(&owner, &one, 1);
    assert!(matches!(
        owner.add_scope(definition("THREE")),
        Err(ReadinessError::Capacity)
    ));
    assert!(ReadinessScopeDefinition::new("", "p", "v", "s", "v1").is_err());
    assert!(one.admit(ReadinessAction::Order).is_ok());
}

#[test]
fn publication_rechecks_deadline_and_only_new_metadata_generation_allows_anchor_reset() {
    let (owner, scope, _, clock) = setup();
    let ticket = owner.begin_recovery(&scope).unwrap();
    let plan = owner.prepare(&ticket, proof(&scope, 10)).unwrap();
    clock.store(200, Ordering::Relaxed);
    assert!(matches!(owner.publish(plan), Err(ReadinessError::Expired)));
    assert!(scope.admit(ReadinessAction::Order).is_err());
    clock.store(100, Ordering::Relaxed);
    open(&owner, &scope, 10);
    let ticket = owner.begin_recovery(&scope).unwrap();
    let reset = ReadinessEvidence::new(&scope, "v1", 2, 1, 200, 0, true, true).unwrap();
    owner
        .publish(owner.prepare(&ticket, reset).unwrap())
        .unwrap();
    assert!(scope.admit(ReadinessAction::Order).is_ok());
    let ticket = owner.begin_recovery(&scope).unwrap();
    assert!(matches!(
        owner.prepare(&ticket, proof(&scope, 20)),
        Err(ReadinessError::EvidenceRegression)
    ));
}
