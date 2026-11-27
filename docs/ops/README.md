# Operations Docs

Runbooks, deployment settings, and observability dashboards are documented here.

- [Runtime checkpoints](runtime-checkpoints.md): bounded native reconstruction,
  WAL replay, publication and admission recovery.
- [Runtime shutdown](runtime-shutdown.md): owned drain, bounded caller waits,
  cancellation, final native checkpoint and explicit unfinished-work reports.
- [Runtime isolation](runtime-isolation.md): source/partition/instrument resource
  reservations, fair draining, independent closure and recovery controls.
- [Binance runtime recovery](binance-runtime-recovery.md): owned REST/stream
  recovery, explicit analytics reset and scoped consumer publication.
- [Nasdaq runtime recovery](nasdaq-runtime-recovery.md): owned source/metadata,
  preserved continuous history, explicit snapshot resets and scoped permission.

- [Adapter platform status](adapter-platform-status.md): reconciled capability
  ledger, remaining implementation packages, external maturity gates, and
  deferred expansion for the adapter SDK and its runtime dependencies.
- `release-0.5.0.md`: release-candidate notes and upgrade guidance for `0.5.0`.
- `release-policy.md`: release cadence, compatibility, stabilization, approval,
  publication, and recovery policy.
- `release-versioning.md`: coordinated release manifest, package-family
  versions, dependency order, and validation rules.
- `release-0.4.0.md`: user-facing release notes and upgrade guidance for `0.4.0`.
- `release-0.3.0.md`: user-facing release notes and upgrade guidance for `0.3.0`.
- `release-0.2.0.md`: user-facing release notes and upgrade guidance for `0.2.0`.
- `performance.md`: benchmark and soak harness usage.
- `nasdaq-totalview-itch5.md`: deployment, sequence recovery, snapshot handoff,
  capacity, and operational boundaries for the experimental Nasdaq TotalView-ITCH 5.0 profile.
- `deployment_templates.md`: production deployment templates for simulation,
  paper trading, shadow mode, live trading, capture, replay, and disaster
  recovery drills.
- `provider_certification.md`: provider readiness checks.
- `cme-mdp3-channel310.md`: deployment and recovery runbook for the experimental CME MDP 3.0 channel-310 MBP profile.
- `release_checklist.md`: release and publishing checklist.
