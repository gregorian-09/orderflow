# Runtime configuration reload

The runtime reload API changes a deliberately small subset of live settings
without reconstructing the engine. It uses a prepare/commit flow: preparation
validates the candidate and freezes it into a context-bound plan; application
checks that the plan is still current, writes an audit intent when configured,
then publishes the updated in-memory configuration. This API does not reload
credentials, adapters, signal parameters, persistence paths, or WAL policy.

## Supported changes

[`ConfigReloadField`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L18)
identifies the supported mutable values:
[`AuditMaxBytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L20),
[`AuditMaxFiles`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L22),
[`AuditRedactTokens`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L24),
[`DataRetentionMaxBytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L26),
and [`DataRetentionMaxAgeSecs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L28).
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L33) provides their
stable audit identifiers. Audit limits apply to later audit writes and
rotations. JSONL retention is enforced on later appends; applying a plan does
not immediately prune existing files. WAL settings have a separate API.

Other configuration changes require a new engine. Preparation returns
[`ConfigReloadError::RestartRequired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L60)
for changes such as runtime identity, persistence enablement/data root, audit
path, adapter provider/endpoint/app name/credentials, or signal threshold.
Candidates also pass the ordinary startup validation contract.

## Prepare a candidate

Call [`Engine::prepare_config_reload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L227)
with a complete candidate [`EngineConfig`](runtime-engine.md). It does not
mutate the engine or write the audit log. A changed retention field requires
attached JSONL persistence; changed audit fields require an attached audit
sink. Otherwise the method returns
[`TargetUnavailable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L67).
It also rejects revision exhaustion before returning a plan.

The successful [`ConfigReloadPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L128)
owns the validated candidate and binds it to the engine context and current
revision. Inspect [`configuration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L147),
[`base_revision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L151),
and [`changes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L155) if a
review or approval step is part of the host workflow. Its `Debug` output
intentionally omits sensitive configuration values. Plans can be prepared in
parallel, but after one changed plan commits, every earlier plan is stale.
Replacing the backend context also invalidates outstanding plans.

## Apply and interpret the report

Pass the owned plan to [`Engine::apply_config_reload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L347).
This is an exclusive control-plane operation. It does not reconnect the
adapter, reset books or sequences, recalculate analytics, change signals, or
alter readiness. A changed plan increments the configuration revision. If an
audit sink exists, the engine writes `runtime_config_reload_intent` under the
old audit settings before committing; the record contains changed field names
and revisions, not candidate values. After the write succeeds, publication of
the new configuration and backend policies is infallible.

Errors [`WrongContext`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L72),
[`StalePlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L74),
[`RevisionExhausted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L81),
and [`Audit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L83)
preserve in-memory engine configuration and market state. Audit filesystem
effects cannot be rolled back: a failed write may leave a partial record or a
rotation. [`InvalidConfiguration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L65)
wraps startup-validation failure. A no-op plan performs no I/O and does not
advance revision.

[`ConfigReloadReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L162)
returns [`previous_revision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L171),
the resulting [`revision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L175),
the committed [`changes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L179),
and whether [`audit_recorded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L186).
Success means the in-memory configuration changed; it does not mean the new
configuration was durably stored. Applications that require restart-based
settings should persist and deploy those through their normal configuration
management path.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`ConfigReloadError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L58)

| Variant field | Meaning |
| --- | --- |
| [`RestartRequired.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L62) | First incompatible configuration field in validation order. |
| [`TargetUnavailable.target`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L69) | Backend identifier: `audit` or `jsonl_persistence`. |
| [`StalePlan.prepared_revision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L76) | Configuration revision against which the plan was prepared. |
| [`StalePlan.current_revision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs#L78) | Current committed configuration revision. |

## See also

- [Runtime engine](runtime-engine.md) — engine construction and lifecycle.
- [Runtime persistence](runtime-persistence.md) — JSONL and WAL boundaries.
- [Readiness admission](readiness-admission.md) — scoped admission and evidence
  revocation.
