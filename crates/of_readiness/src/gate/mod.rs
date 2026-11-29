//! Atomic revocation and admission without holding locks across consumer work.
//!
//! Key declarations and helpers are `authority`, `contracts`, `Clock`, `Accepted`, `Cell`, plus
//! related private support code. The file is grouped under `crates/of_readiness/src/gate` beside
//! `authority`, `contracts`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

mod authority;
mod contracts;
#[cfg(test)]
mod tests;
pub use authority::*;
pub use contracts::*;
use std::{
    fmt,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, RwLock,
    },
};

type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;
#[derive(Clone, Copy, Default)]
struct Accepted {
    word: u64,
    generation: u64,
    revision: u64,
    deadline: u64,
    anchor: u64,
    signals: bool,
    orders: bool,
}
struct Cell {
    context: Arc<()>,
    index: usize,
    definition: ReadinessScopeDefinition,
    word: AtomicU64,
    exhausted: AtomicBool,
    accepted: RwLock<Accepted>,
    clock: Clock,
}

/// Cloneable consumer handle; it may revoke admission but cannot publish readiness.
#[derive(Clone)]
pub struct ReadinessScope {
    inner: Arc<Cell>,
}
// Clock callbacks are panic-fenced and no mutable evidence lock spans user code.
impl std::panic::UnwindSafe for ReadinessScope {}
impl std::panic::RefUnwindSafe for ReadinessScope {}
impl fmt::Debug for ReadinessScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadinessScope")
            .field("definition", &self.inner.definition)
            .finish_non_exhaustive()
    }
}
/// Immutable owner/scope/epoch stamp for signal provenance or queued dispatch.
#[derive(Clone)]
pub struct ReadinessStamp {
    context: Arc<()>,
    index: usize,
    word: u64,
}
impl fmt::Debug for ReadinessStamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadinessStamp")
            .field("scope", &self.index)
            .field("epoch", &(self.word >> 1))
            .finish_non_exhaustive()
    }
}
impl PartialEq for ReadinessStamp {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.context, &other.context)
            && self.index == other.index
            && self.word == other.word
    }
}
impl Eq for ReadinessStamp {}
/// Short-lived admission; a panic while held revokes subsequent consumers.
/// Holds no lock across caller code or I/O. Already admitted operations may
/// finish after revocation; revalidate copied stamps at final queued dispatch.
#[derive(Debug)]
pub struct ReadinessAdmission<'a> {
    scope: &'a ReadinessScope,
    stamp: ReadinessStamp,
}
impl ReadinessAdmission<'_> {
    /// Copies this admission's owner, scope and epoch for downstream validation.
    pub fn stamp(&self) -> ReadinessStamp {
        self.stamp.clone()
    }
}
impl Drop for ReadinessAdmission<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = self.scope.revoke();
        }
    }
}
struct PanicFence<'a>(&'a ReadinessScope);
impl Drop for PanicFence<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = self.0.revoke();
        }
    }
}
impl ReadinessScope {
    /// Borrows the exact immutable source/profile binding.
    pub fn definition(&self) -> &ReadinessScopeDefinition {
        &self.inner.definition
    }
    /// Immediately revokes new admissions, old queued stamps and publication plans.
    ///
    /// # Errors
    /// Epoch exhaustion closes permanently; epochs never wrap or reopen.
    pub fn revoke(&self) -> Result<(), ReadinessError> {
        self.revoke_epoch().map(|_| ())
    }
    fn revoke_epoch(&self) -> Result<u64, ReadinessError> {
        let mut old = self.inner.word.load(Ordering::Acquire);
        loop {
            if old >> 1 == u64::MAX >> 1 {
                self.inner.exhausted.store(true, Ordering::Release);
                self.inner.word.fetch_and(!1, Ordering::AcqRel);
                return Err(ReadinessError::EpochExhausted);
            }
            let next = ((old >> 1) + 1) << 1;
            match self.inner.word.compare_exchange_weak(
                old,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return Ok(next),
                Err(now) => old = now,
            }
        }
    }
    /// Acquires permission under consistently sampled metadata and recovery epoch.
    ///
    /// # Errors
    /// Rejects closed, expired, disallowed, poisoned or exhausted scopes. Expiry
    /// revokes the epoch so clock backsteps cannot revive accepted evidence.
    pub fn admit(&self, action: ReadinessAction) -> Result<ReadinessAdmission<'_>, ReadinessError> {
        let _fence = PanicFence(self);
        if self.inner.exhausted.load(Ordering::Acquire) {
            return Err(ReadinessError::EpochExhausted);
        }
        let word = self.inner.word.load(Ordering::Acquire);
        if word & 1 == 0 {
            return Err(ReadinessError::NotReady);
        }
        let accepted = *self
            .inner
            .accepted
            .read()
            .map_err(|_| ReadinessError::Poisoned)?;
        if word != accepted.word || word != self.inner.word.load(Ordering::Acquire) {
            return Err(ReadinessError::Obsolete);
        }
        if (self.inner.clock)() >= accepted.deadline {
            let _ = self.revoke();
            return Err(ReadinessError::Expired);
        }
        if !match action {
            ReadinessAction::Signal => accepted.signals,
            ReadinessAction::Order => accepted.orders,
        } {
            return Err(ReadinessError::PermissionDenied);
        }
        Ok(ReadinessAdmission {
            scope: self,
            stamp: ReadinessStamp {
                context: self.inner.context.clone(),
                index: self.inner.index,
                word,
            },
        })
    }
    /// Revalidates an intent stamp at final dispatch, including after queue residence.
    ///
    /// # Errors
    /// Rejects foreign/stale stamps and every ordinary admission failure.
    pub fn admit_stamp(
        &self,
        stamp: &ReadinessStamp,
        action: ReadinessAction,
    ) -> Result<ReadinessAdmission<'_>, ReadinessError> {
        let admission = self.admit(action)?;
        if admission.stamp != *stamp {
            return Err(ReadinessError::Obsolete);
        }
        Ok(admission)
    }
}
