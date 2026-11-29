//! Bounded subscription transactions with explicit partial-success semantics.
//!
//! Key declarations and helpers are `MAX_SUBSCRIPTION_BATCH_ITEMS`,
//! `MAX_SUBSCRIPTION_COMPONENT_BYTES`, `SubscriptionChange`, `audit_tests`,
//! `SubscriptionBatchPolicy`, plus related private support code. The file is grouped under
//! `crates/of_runtime/src/engine` beside `clock`, `engine`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use std::{collections::HashSet, error::Error, fmt, sync::Arc};

use super::{
    DataQualityFlags, Engine, MarketDataAdapter, RuntimeError, SignalModule, SubscribeReq, SymbolId,
};

/// Maximum commands accepted by subscription batch preparation.
pub const MAX_SUBSCRIPTION_BATCH_ITEMS: usize = 1024;
/// Maximum UTF-8 bytes per venue/symbol component accepted by batch preparation.
pub const MAX_SUBSCRIPTION_COMPONENT_BYTES: usize = 256;

/// One ordered command; subscription depth zero retains adapter-specific semantics.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum SubscriptionChange {
    /// Starts or updates a subscription through the existing adapter contract.
    Subscribe(SubscribeReq),
    /// Stops a subscription through the existing adapter contract.
    Unsubscribe(SymbolId),
}

#[cfg(test)]
#[path = "../testing/subscription_audit_tests.rs"]
mod audit_tests;

impl SubscriptionChange {
    /// Borrows the affected symbol, including its venue.
    pub fn symbol(&self) -> &SymbolId {
        match self {
            Self::Subscribe(request) => &request.symbol,
            Self::Unsubscribe(symbol) => symbol,
        }
    }
}

/// Explicit partial-success policy for adapters without remote rollback guarantees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SubscriptionBatchPolicy {
    /// Stops on adapter or post-action audit failure; remaining commands are unattempted.
    StopOnError,
    /// Attempts every command and reports failures independently.
    ContinueOnError,
}

/// Preparation/admission failure; no subscription command has been submitted.
///
/// Audit admission can leave filesystem prefixes/rotations. Post-admission
/// adapter side effects are reported in successful API results, never hidden
/// inside this error type.
#[derive(Debug)]
#[non_exhaustive]
pub enum SubscriptionBatchError {
    /// Command count exceeds [`MAX_SUBSCRIPTION_BATCH_ITEMS`].
    TooManyItems,
    /// A blank or oversized component was found at this zero-based command index.
    InvalidSymbol(usize),
    /// This command repeats an earlier exact venue/symbol pair.
    DuplicateSymbol(usize),
    /// Engine identity, subscription/lifecycle context, configuration or backend changed.
    InvalidatedPlan,
    /// Audit intent failed before any adapter command was submitted.
    AuditAdmission(RuntimeError),
}

impl fmt::Display for SubscriptionBatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyItems => write!(
                f,
                "subscription batch exceeds {MAX_SUBSCRIPTION_BATCH_ITEMS} items"
            ),
            Self::InvalidSymbol(index) => write!(f, "invalid subscription symbol at index {index}"),
            Self::DuplicateSymbol(index) => {
                write!(f, "duplicate subscription symbol at index {index}")
            }
            Self::InvalidatedPlan => f.write_str("subscription plan context is no longer current"),
            Self::AuditAdmission(error) => {
                write!(f, "subscription batch admission failed: {error}")
            }
        }
    }
}

impl Error for SubscriptionBatchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::AuditAdmission(error) => Some(error),
            _ => None,
        }
    }
}

/// Frozen commands bound to one engine's current control-plane context.
///
/// Another batch, even a failed attempt, individual subscribe/unsubscribe,
/// start/stop, changed reload or backend replacement invalidates earlier plans.
/// Adapter polling may still change remote state: plans contain commands, not
/// remote subscription snapshots. Preparation performs no adapter calls or I/O.
#[derive(Debug)]
#[must_use = "prepared subscription commands take effect only when applied"]
pub struct SubscriptionBatchPlan {
    context: Arc<()>,
    backend_context: Arc<()>,
    config_revision: u64,
    changes: Vec<SubscriptionChange>,
    policy: SubscriptionBatchPolicy,
}

impl SubscriptionBatchPlan {
    /// Borrows the frozen commands in submission order.
    pub fn changes(&self) -> &[SubscriptionChange] {
        &self.changes
    }
    /// Returns the explicit partial-success policy.
    pub const fn policy(&self) -> SubscriptionBatchPolicy {
        self.policy
    }
}

/// Observed outcome of one command; remote rollback is never inferred.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum SubscriptionOutcome {
    /// Adapter and subsequent audit operations returned success.
    Applied,
    /// Adapter returned an error; its remote/local side effects are unknown.
    AdapterFailed(RuntimeError),
    /// Adapter succeeded but subsequent audit failed; the command remains applied.
    AppliedAuditFailed(RuntimeError),
    /// Stop-on-error policy prevented submission of this command.
    NotAttempted,
}

/// One owned command and its observed outcome.
#[derive(Debug, Clone)]
pub struct SubscriptionItemResult {
    change: SubscriptionChange,
    outcome: SubscriptionOutcome,
}

impl SubscriptionItemResult {
    /// Borrows the original command.
    pub fn change(&self) -> &SubscriptionChange {
        &self.change
    }
    /// Borrows the observed adapter/audit outcome.
    pub fn outcome(&self) -> &SubscriptionOutcome {
        &self.outcome
    }
}

/// Ordered accounting for every prepared command, including unattempted commands.
///
/// Successful API return means admission succeeded and accounting is available;
/// hosts must inspect each result to determine which commands succeeded.
#[derive(Debug, Clone)]
pub struct SubscriptionBatchReport {
    policy: SubscriptionBatchPolicy,
    results: Vec<SubscriptionItemResult>,
    audit_recorded: bool,
}

impl SubscriptionBatchReport {
    /// Returns the policy used during submission.
    pub const fn policy(&self) -> SubscriptionBatchPolicy {
        self.policy
    }
    /// Borrows exactly one outcome per command, in original input order.
    pub fn results(&self) -> &[SubscriptionItemResult] {
        &self.results
    }
    /// Reports whether admission intent was written; empty plans write nothing.
    pub const fn audit_recorded(&self) -> bool {
        self.audit_recorded
    }
}

pub(super) enum AttemptError {
    Adapter(RuntimeError),
    Audit(RuntimeError),
}

impl AttemptError {
    pub(super) fn into_runtime(self) -> RuntimeError {
        match self {
            Self::Adapter(error) | Self::Audit(error) => error,
        }
    }
}

impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    pub(super) fn invalidate_subscription_plans(&mut self) {
        self.subscription_context = Arc::new(());
    }

    pub(super) fn apply_subscription_change(
        &mut self,
        change: &SubscriptionChange,
    ) -> Result<(), AttemptError> {
        let symbol = change.symbol();
        let (event, details) = match change {
            SubscriptionChange::Subscribe(request) => {
                self.adapter
                    .subscribe(request.clone())
                    .map_err(|e| AttemptError::Adapter(RuntimeError::Adapter(e.to_string())))?;
                (
                    "subscription_added",
                    format!(
                        "{{\"venue\":{},\"symbol\":{},\"depth_levels\":{}}}",
                        serde_json::json!(symbol.venue),
                        serde_json::json!(symbol.symbol),
                        request.depth_levels
                    ),
                )
            }
            SubscriptionChange::Unsubscribe(symbol) => {
                self.revoke_consumer_symbol(symbol);
                self.adapter
                    .unsubscribe(symbol.clone())
                    .map_err(|e| AttemptError::Adapter(RuntimeError::Adapter(e.to_string())))?;
                (
                    "subscription_removed",
                    format!(
                        "{{\"venue\":{},\"symbol\":{}}}",
                        serde_json::json!(symbol.venue),
                        serde_json::json!(symbol.symbol)
                    ),
                )
            }
        };
        self.audit_event(event, &details)
            .map_err(AttemptError::Audit)?;
        self.update_health_state(DataQualityFlags::NONE);
        Ok(())
    }

    /// Validates and freezes commands without contacting the adapter or writing files.
    ///
    /// Commands execute in order, with at most one per exact venue/symbol pair.
    /// Components must be nonblank and at most 256 UTF-8 bytes; at most 1024
    /// commands are accepted. Depth zero is forwarded unchanged. No previous
    /// subscription state or compensation is inferred. Empty plans are allowed
    /// and apply without I/O or invalidating other plans.
    ///
    /// # Errors
    /// Returns count, symbol or duplicate errors. All engine state is unchanged.
    pub fn prepare_subscription_batch(
        &self,
        changes: &[SubscriptionChange],
        policy: SubscriptionBatchPolicy,
    ) -> Result<SubscriptionBatchPlan, SubscriptionBatchError> {
        if changes.len() > MAX_SUBSCRIPTION_BATCH_ITEMS {
            return Err(SubscriptionBatchError::TooManyItems);
        }
        let mut seen = HashSet::with_capacity(changes.len());
        for (index, change) in changes.iter().enumerate() {
            let symbol = change.symbol();
            if [&symbol.venue, &symbol.symbol].iter().any(|value| {
                value.trim().is_empty() || value.len() > MAX_SUBSCRIPTION_COMPONENT_BYTES
            }) {
                return Err(SubscriptionBatchError::InvalidSymbol(index));
            }
            if !seen.insert(symbol) {
                return Err(SubscriptionBatchError::DuplicateSymbol(index));
            }
        }
        Ok(SubscriptionBatchPlan {
            context: Arc::clone(&self.subscription_context),
            backend_context: Arc::clone(&self.reload_context),
            config_revision: self.reload_revision,
            changes: changes.to_vec(),
            policy,
        })
    }

    /// Admits and submits a plan with explicit per-command partial-success accounting.
    ///
    /// Requires exclusive engine access. Audit intent precedes adapter calls.
    /// Once admitted, failures appear in the report: stop-on-error marks remaining
    /// commands unattempted; continue-on-error submits all. Adapter errors can
    /// have side effects, and audit errors follow successful adapter actions.
    /// No automatic rollback/retry is performed; reconcile uncertain remote state
    /// before retrying. Success does not assert feed readiness.
    ///
    /// # Errors
    /// Invalid context or audit admission failure submits no commands and preserves
    /// engine market/configuration state. Audit filesystem effects cannot be rolled
    /// back. Post-admission failures are returned in reports, never as `Err`.
    pub fn apply_subscription_batch(
        &mut self,
        plan: SubscriptionBatchPlan,
    ) -> Result<SubscriptionBatchReport, SubscriptionBatchError> {
        if !Arc::ptr_eq(&self.subscription_context, &plan.context)
            || !Arc::ptr_eq(&self.reload_context, &plan.backend_context)
            || self.reload_revision != plan.config_revision
        {
            return Err(SubscriptionBatchError::InvalidatedPlan);
        }
        let mut results = Vec::with_capacity(plan.changes.len());
        if plan.changes.is_empty() {
            return Ok(SubscriptionBatchReport {
                policy: plan.policy,
                results,
                audit_recorded: false,
            });
        }
        let details = serde_json::json!({"count": plan.changes.len(), "policy": match plan.policy {
            SubscriptionBatchPolicy::StopOnError => "stop_on_error",
            SubscriptionBatchPolicy::ContinueOnError => "continue_on_error",
        }})
        .to_string();
        self.audit_event("subscription_batch_intent", &details)
            .map_err(SubscriptionBatchError::AuditAdmission)?;
        let audit_recorded = self.audit.is_some();
        self.invalidate_subscription_plans();
        let mut stopped = false;
        for change in plan.changes {
            let outcome = if stopped {
                SubscriptionOutcome::NotAttempted
            } else {
                match self.apply_subscription_change(&change) {
                    Ok(()) => SubscriptionOutcome::Applied,
                    Err(error) => {
                        stopped = plan.policy == SubscriptionBatchPolicy::StopOnError;
                        match error {
                            AttemptError::Adapter(error) => {
                                SubscriptionOutcome::AdapterFailed(error)
                            }
                            AttemptError::Audit(error) => {
                                SubscriptionOutcome::AppliedAuditFailed(error)
                            }
                        }
                    }
                }
            };
            results.push(SubscriptionItemResult { change, outcome });
        }
        Ok(SubscriptionBatchReport {
            policy: plan.policy,
            results,
            audit_recorded,
        })
    }
}
