# Operations and Compatibility

This section explains how Orderflow behaves in an operating system: what
readiness means, what evidence recovery requires, how provider profiles are
evaluated, and which compatibility promises apply when upgrading.

It is written for application integrators and operators. It describes runtime
contracts, observable outcomes, and the decisions that remain with the host
application. It does not treat a successful build, a live connection, a passing
simulation, or a local replay as proof of provider certification or production
safety.

## Topics

- Startup and readiness: connect, synchronize, recover, publish readiness, and
  gate downstream work.
- Persistence and recovery: use checkpoints and logs to reconstruct state and
  understand when external reconciliation is required.
- Provider profiles and certification evidence: distinguish implemented
  protocol support, profile-specific validation, and venue certification.
- Deployment, capacity, and performance: understand workload bounds, queue
  budgets, latency evidence, and deployment responsibilities.
- Security boundaries: identify which credentials, network controls, and
  permissions belong to the host environment.
- Versions, ABI, and migration: understand compatibility across Rust APIs,
  language bindings, serialized formats, and configuration.

## Pages

- [Startup and Readiness](startup-and-readiness.md)
- [Persistence and Recovery](persistence-and-recovery.md)
- [Provider Profiles and Certification Evidence](provider-profiles-and-certification.md)
- [Deployment, Capacity, and Performance](deployment-capacity-and-performance.md)
- [Profile Evidence Bundles](profile-evidence/README.md)
- [Security Boundaries](security-boundaries.md)
- [Versions, ABI, and Migration](versions-abi-and-migration.md)

## Related references

- [Sequence, quality, readiness, and recovery concepts](../concepts/sequences-quality-readiness-recovery.md)
- [Persistence, replay, and evidence concepts](../concepts/persistence-replay-and-evidence.md)
- [Runtime engine and market-data ingestion](../api-reference/runtime-engine.md)
- [Readiness admission](../api-reference/readiness-admission.md)
