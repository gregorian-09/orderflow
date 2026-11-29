//! Finite-epoch and unwind boundaries requiring private state injection.
//!
//! Key declarations and helpers are `exhausted_epoch_permanently_closes_without_wrapping`,
//! `clock_callback_panic_revokes_previously_published_evidence`,
//! `revocation_during_publication_validation_defeats_the_prepared_plan`. The file is grouped under
//! `crates/of_readiness/src/gate` beside `authority`, `contracts`; the enclosing directory
//! separates this responsibility from adjacent module concerns.

use super::*;

#[test]
fn exhausted_epoch_permanently_closes_without_wrapping() {
    let mut owner = ReadinessAuthority::new(1, || 1).unwrap();
    let scope = owner
        .add_scope(ReadinessScopeDefinition::new("feed", "p", "SIM", "ONE", "v1").unwrap())
        .unwrap();
    scope.inner.word.store(u64::MAX, Ordering::Release);
    assert_eq!(scope.revoke(), Err(ReadinessError::EpochExhausted));
    assert_eq!(scope.inner.word.load(Ordering::Acquire), u64::MAX - 1);
    assert!(matches!(
        scope.admit(ReadinessAction::Order),
        Err(ReadinessError::EpochExhausted)
    ));
    assert!(matches!(
        owner.begin_recovery(&scope),
        Err(ReadinessError::EpochExhausted)
    ));
}

#[test]
fn clock_callback_panic_revokes_previously_published_evidence() {
    let fail = Arc::new(AtomicBool::new(false));
    let observed = fail.clone();
    let mut owner = ReadinessAuthority::new(1, move || {
        assert!(!observed.load(Ordering::Relaxed));
        1
    })
    .unwrap();
    let scope = owner
        .add_scope(ReadinessScopeDefinition::new("feed", "p", "SIM", "ONE", "v1").unwrap())
        .unwrap();
    let ticket = owner.begin_recovery(&scope).unwrap();
    let proof = ReadinessEvidence::new(&scope, "v1", 1, 1, 10, 1, true, true).unwrap();
    owner
        .publish(owner.prepare(&ticket, proof).unwrap())
        .unwrap();
    fail.store(true, Ordering::Relaxed);
    assert!(std::panic::catch_unwind(|| {
        let _ = scope.admit(ReadinessAction::Order);
    })
    .is_err());
    fail.store(false, Ordering::Relaxed);
    assert!(matches!(
        scope.admit(ReadinessAction::Order),
        Err(ReadinessError::NotReady)
    ));
}

#[test]
fn revocation_during_publication_validation_defeats_the_prepared_plan() {
    let hook = Arc::new(std::sync::Mutex::new(None::<ReadinessScope>));
    let observed = hook.clone();
    let mut owner = ReadinessAuthority::new(1, move || {
        if let Some(scope) = observed.lock().unwrap().take() {
            scope.revoke().unwrap();
        }
        1
    })
    .unwrap();
    let scope = owner
        .add_scope(ReadinessScopeDefinition::new("feed", "p", "SIM", "ONE", "v1").unwrap())
        .unwrap();
    let ticket = owner.begin_recovery(&scope).unwrap();
    let plan = owner
        .prepare(
            &ticket,
            ReadinessEvidence::new(&scope, "v1", 1, 1, 10, 1, true, true).unwrap(),
        )
        .unwrap();
    *hook.lock().unwrap() = Some(scope.clone());
    assert!(matches!(owner.publish(plan), Err(ReadinessError::Obsolete)));
    assert!(scope.admit(ReadinessAction::Order).is_err());
}
