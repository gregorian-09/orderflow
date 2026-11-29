//! Staged control-plane changes for live audit and JSONL retention settings.
//!
//! Key declarations and helpers are `ConfigReloadField`, `ConfigReloadError`, `ConfigReloadPlan`,
//! `ConfigReloadReport`, `credential_refs`. The file is grouped under
//! `crates/of_runtime/src/config` beside `config`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use std::{error::Error, fmt, sync::Arc};

use super::{
    AuditLog, Engine, EngineConfig, MarketDataAdapter, RetentionPolicy, RuntimeError, SignalModule,
};
use crate::validate_startup_config;

/// A setting supported by the runtime's opt-in hot-reload boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigReloadField {
    /// Audit rotation byte threshold, applied on subsequent audit writes.
    AuditMaxBytes,
    /// Number of rotated audit files retained on subsequent rotations.
    AuditMaxFiles,
    /// Audit redaction tokens, using the existing audit redaction contract.
    AuditRedactTokens,
    /// JSONL payload retention byte budget, enforced after subsequent appends.
    DataRetentionMaxBytes,
    /// JSONL file retention age in seconds, enforced after subsequent appends.
    DataRetentionMaxAgeSecs,
}

impl ConfigReloadField {
    /// Returns the existing configuration field's stable identifier.
    pub const fn id(self) -> &'static str {
        match self {
            Self::AuditMaxBytes => "audit_max_bytes",
            Self::AuditMaxFiles => "audit_max_files",
            Self::AuditRedactTokens => "audit_redact_tokens",
            Self::DataRetentionMaxBytes => "data_retention_max_bytes",
            Self::DataRetentionMaxAgeSecs => "data_retention_max_age_secs",
        }
    }

    fn is_retention(self) -> bool {
        matches!(
            self,
            Self::DataRetentionMaxBytes | Self::DataRetentionMaxAgeSecs
        )
    }
}

/// Failure preparing/applying a reload; returned errors leave engine state unchanged.
///
/// Audit I/O can consume/write/rotate filesystem data before failing; filesystem
/// effects are not rolled back. No adapter, signal or market-data operation is
/// performed by this API. Errors describe field names, without candidate values.
#[derive(Debug)]
#[non_exhaustive]
pub enum ConfigReloadError {
    /// A changed field requires reconstructing the configured dependency/identity.
    RestartRequired {
        /// First incompatible configuration field in validation order.
        field: &'static str,
    },
    /// The candidate violates the existing startup validation contract.
    InvalidConfiguration(RuntimeError),
    /// The changed setting has no attached backend to apply it to.
    TargetUnavailable {
        /// Backend identifier: `audit` or `jsonl_persistence`.
        target: &'static str,
    },
    /// The plan belongs to another engine or its backend ownership was replaced.
    WrongContext,
    /// Another reload committed after this plan was prepared.
    StalePlan {
        /// Configuration revision against which the plan was prepared.
        prepared_revision: u64,
        /// Current committed configuration revision.
        current_revision: u64,
    },
    /// A changed configuration cannot advance the revision without wrapping.
    RevisionExhausted,
    /// Writing the intent through the current audit configuration failed.
    Audit(RuntimeError),
}

impl fmt::Display for ConfigReloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RestartRequired { field } => {
                write!(f, "configuration field {field} requires restart")
            }
            Self::InvalidConfiguration(error) => {
                write!(f, "invalid reload configuration: {error}")
            }
            Self::TargetUnavailable { target } => {
                write!(f, "reload target {target} is not attached")
            }
            Self::WrongContext => {
                f.write_str("reload plan belongs to another engine or replaced backend context")
            }
            Self::StalePlan { prepared_revision, current_revision } => write!(
                f,
                "reload plan revision {prepared_revision} is stale; current revision is {current_revision}"
            ),
            Self::RevisionExhausted => f.write_str("configuration reload revision is exhausted"),
            Self::Audit(error) => write!(f, "reload audit intent failed: {error}"),
        }
    }
}

impl Error for ConfigReloadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidConfiguration(error) | Self::Audit(error) => Some(error),
            _ => None,
        }
    }
}

/// Validated owned candidate bound to one engine context and configuration revision.
///
/// Preparation performs no writes or engine mutation. Its frozen candidate is
/// inspectable through [`Self::configuration`]; Debug output omits configuration
/// values, including redaction tokens and adapter references. Applying consumes
/// the plan. Preparing several plans is allowed; the first changed commit makes
/// earlier plans stale. Replacing a backend invalidates all previous plans.
#[must_use = "a prepared configuration takes effect only when applied"]
pub struct ConfigReloadPlan {
    context: Arc<()>,
    base_revision: u64,
    candidate: EngineConfig,
    changes: Vec<ConfigReloadField>,
    audit: Option<AuditLog>,
}

impl fmt::Debug for ConfigReloadPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigReloadPlan")
            .field("base_revision", &self.base_revision)
            .field("changes", &self.changes)
            .finish_non_exhaustive()
    }
}

impl ConfigReloadPlan {
    /// Borrows the frozen candidate, including caller-supplied redaction tokens.
    pub fn configuration(&self) -> &EngineConfig {
        &self.candidate
    }
    /// Returns the revision captured during preparation.
    pub const fn base_revision(&self) -> u64 {
        self.base_revision
    }
    /// Lists changed reloadable fields in deterministic configuration order.
    pub fn changes(&self) -> &[ConfigReloadField] {
        &self.changes
    }
}

/// Successful reload outcome, with no candidate values or secret tokens retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigReloadReport {
    previous_revision: u64,
    revision: u64,
    changes: Vec<ConfigReloadField>,
    audit_recorded: bool,
}

impl ConfigReloadReport {
    /// Returns the revision before applying the plan.
    pub const fn previous_revision(&self) -> u64 {
        self.previous_revision
    }
    /// Returns the committed revision; no-op plans leave it unchanged.
    pub const fn revision(&self) -> u64 {
        self.revision
    }
    /// Lists fields committed by this plan, empty for a no-op.
    pub fn changes(&self) -> &[ConfigReloadField] {
        &self.changes
    }
    /// Returns whether an intent was written to an attached audit sink.
    ///
    /// No-op plans write nothing. The record is an admission intent, not a
    /// durability guarantee for the in-memory configuration after process exit.
    pub const fn audit_recorded(&self) -> bool {
        self.audit_recorded
    }
}

fn credential_refs(config: &EngineConfig) -> Option<(&str, &str)> {
    config
        .adapter
        .credentials
        .as_ref()
        .map(|value| (value.key_id_env.as_str(), value.secret_env.as_str()))
}

impl<A: MarketDataAdapter, S: SignalModule> Engine<A, S> {
    /// Borrows the currently committed engine configuration.
    ///
    /// This includes caller-configured redaction tokens; callers control how to
    /// display it. It does not expose mutable adapter, signal or backend handles.
    pub fn configuration(&self) -> &EngineConfig {
        &self.cfg
    }

    /// Returns the committed hot-reload revision, initially zero.
    pub const fn config_reload_revision(&self) -> u64 {
        self.reload_revision
    }

    /// Validates and stages a complete candidate without changing live state.
    ///
    /// Supports audit size/file limits/redaction and JSONL byte/age retention.
    /// Changes to identity, paths, persistence enablement, adapter configuration
    /// or signal threshold require restart. Existing startup validation applies,
    /// including environment checks for configured credential references. The
    /// candidate is owned by the plan; subsequent caller changes cannot alter it.
    /// Preparation allocates metadata but creates no files and contacts no adapter.
    /// Existing audit/JSONL backends must be attached for their settings to change.
    ///
    /// # Errors
    /// Returns the first restart-required field, startup validation failure,
    /// unavailable target or revision exhaustion. Engine/dependency state is
    /// unchanged on every result. No-op plans need no backend or revision increment.
    pub fn prepare_config_reload(
        &self,
        candidate: EngineConfig,
    ) -> Result<ConfigReloadPlan, ConfigReloadError> {
        let old = &self.cfg;
        for (changed, field) in [
            (old.instance_id != candidate.instance_id, "instance_id"),
            (
                old.enable_persistence != candidate.enable_persistence,
                "enable_persistence",
            ),
            (old.data_root != candidate.data_root, "data_root"),
            (
                old.audit_log_path != candidate.audit_log_path,
                "audit_log_path",
            ),
            (
                old.adapter.provider != candidate.adapter.provider,
                "adapter.provider",
            ),
            (
                old.adapter.endpoint != candidate.adapter.endpoint,
                "adapter.endpoint",
            ),
            (
                old.adapter.app_name != candidate.adapter.app_name,
                "adapter.app_name",
            ),
            (
                credential_refs(old) != credential_refs(&candidate),
                "adapter.credentials",
            ),
            (
                old.signal_threshold != candidate.signal_threshold,
                "signal_threshold",
            ),
        ] {
            if changed {
                return Err(ConfigReloadError::RestartRequired { field });
            }
        }
        validate_startup_config(&candidate).map_err(ConfigReloadError::InvalidConfiguration)?;
        let mut changes = Vec::new();
        for (changed, field) in [
            (
                old.audit_max_bytes != candidate.audit_max_bytes,
                ConfigReloadField::AuditMaxBytes,
            ),
            (
                old.audit_max_files != candidate.audit_max_files,
                ConfigReloadField::AuditMaxFiles,
            ),
            (
                old.audit_redact_tokens != candidate.audit_redact_tokens,
                ConfigReloadField::AuditRedactTokens,
            ),
            (
                old.data_retention_max_bytes != candidate.data_retention_max_bytes,
                ConfigReloadField::DataRetentionMaxBytes,
            ),
            (
                old.data_retention_max_age_secs != candidate.data_retention_max_age_secs,
                ConfigReloadField::DataRetentionMaxAgeSecs,
            ),
        ] {
            if changed {
                changes.push(field);
            }
        }
        let audit_changed = changes.iter().any(|field| !field.is_retention());
        let retention_changed = changes.iter().any(|field| field.is_retention());
        if retention_changed && self.persistence.is_none() {
            return Err(ConfigReloadError::TargetUnavailable {
                target: "jsonl_persistence",
            });
        }
        let audit = if audit_changed {
            let current = self
                .audit
                .as_ref()
                .ok_or(ConfigReloadError::TargetUnavailable { target: "audit" })?;
            Some(AuditLog {
                path: current.path.clone(),
                max_bytes: candidate.audit_max_bytes,
                max_files: candidate.audit_max_files,
                redact_tokens: candidate.audit_redact_tokens.clone(),
            })
        } else {
            None
        };
        if !changes.is_empty() && self.reload_revision == u64::MAX {
            return Err(ConfigReloadError::RevisionExhausted);
        }
        Ok(ConfigReloadPlan {
            context: Arc::clone(&self.reload_context),
            base_revision: self.reload_revision,
            candidate,
            changes,
            audit,
        })
    }

    /// Applies a prepared candidate at an exclusive control-plane boundary.
    ///
    /// Works while started or stopped, without reconnecting or resetting books,
    /// sequences, analytics, signals, readiness or persistence writers. An attached
    /// audit sink writes `runtime_config_reload_intent` under the old settings
    /// before commit. The intent records field names/revisions, not values. After
    /// that write succeeds, configuration/backend-policy assignment is infallible.
    /// New audit policy applies to later writes; JSONL retention to later appends.
    /// JSONL files are not pruned merely by staging/applying a plan; the intent
    /// still follows current audit rotation. WAL settings have their own API and
    /// are not changed by JSONL retention reload.
    ///
    /// # Errors
    /// Wrong context, stale revision, exhaustion or audit failure leaves all
    /// engine configuration, policies and market state unchanged. Audit I/O can
    /// still leave a prefix/rotation on disk; filesystem effects are not rolled
    /// back. No-op plans perform no I/O and preserve the revision. Reported
    /// success is in-memory commit, not durable configuration storage.
    pub fn apply_config_reload(
        &mut self,
        plan: ConfigReloadPlan,
    ) -> Result<ConfigReloadReport, ConfigReloadError> {
        if !Arc::ptr_eq(&self.reload_context, &plan.context) {
            return Err(ConfigReloadError::WrongContext);
        }
        if self.reload_revision != plan.base_revision {
            return Err(ConfigReloadError::StalePlan {
                prepared_revision: plan.base_revision,
                current_revision: self.reload_revision,
            });
        }
        let previous_revision = self.reload_revision;
        if plan.changes.is_empty() {
            return Ok(ConfigReloadReport {
                previous_revision,
                revision: previous_revision,
                changes: plan.changes,
                audit_recorded: false,
            });
        }
        let revision = previous_revision
            .checked_add(1)
            .ok_or(ConfigReloadError::RevisionExhausted)?;
        let fields: Vec<_> = plan.changes.iter().map(|field| field.id()).collect();
        let details = serde_json::json!({
            "previous_revision": previous_revision,
            "revision": revision,
            "fields": fields,
        })
        .to_string();
        self.audit_event("runtime_config_reload_intent", &details)
            .map_err(ConfigReloadError::Audit)?;
        let audit_recorded = self.audit.is_some();
        if plan.changes.iter().any(|field| field.is_retention()) {
            let policy = RetentionPolicy {
                max_total_bytes: plan.candidate.data_retention_max_bytes,
                max_age_secs: plan.candidate.data_retention_max_age_secs,
            };
            self.persistence = self
                .persistence
                .take()
                .map(|store| store.with_retention(Some(policy)));
        }
        if let Some(audit) = plan.audit {
            self.audit = Some(audit);
        }
        self.cfg = plan.candidate;
        self.reload_revision = revision;
        Ok(ConfigReloadReport {
            previous_revision,
            revision,
            changes: plan.changes,
            audit_recorded,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use of_adapters::MockAdapter;
    use of_signals::DeltaMomentumSignal;

    #[test]
    fn revision_exhaustion_rejects_changes_but_allows_noop() {
        let cfg = EngineConfig::default();
        let mut engine = Engine::new(
            cfg.clone(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(100),
        )
        .with_audit(Some(AuditLog {
            path: "unused-reload-test-path".into(),
            max_bytes: cfg.audit_max_bytes,
            max_files: cfg.audit_max_files,
            redact_tokens: cfg.audit_redact_tokens.clone(),
        }));
        engine.reload_revision = u64::MAX;
        let mut candidate = cfg.clone();
        candidate.audit_max_files += 1;
        assert!(matches!(
            engine.prepare_config_reload(candidate),
            Err(ConfigReloadError::RevisionExhausted)
        ));
        let noop = engine.prepare_config_reload(cfg).unwrap();
        let report = engine.apply_config_reload(noop).unwrap();
        assert_eq!(report.revision(), u64::MAX);
        assert!(!report.audit_recorded());
    }

    #[test]
    fn replacing_audit_owner_invalidates_prepared_plans() {
        let cfg = EngineConfig::default();
        let mut engine = Engine::new(
            cfg.clone(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(100),
        );
        let plan = engine.prepare_config_reload(cfg).unwrap();
        engine = engine.with_audit(None);
        assert!(matches!(
            engine.apply_config_reload(plan),
            Err(ConfigReloadError::WrongContext)
        ));
    }
}
