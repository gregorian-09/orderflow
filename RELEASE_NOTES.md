# Orderflow Release Notes

This file summarizes changes that matter when selecting or upgrading an
Orderflow release. It records the latest tagged repository release and points
to the cumulative development history. Package versions can differ within one
repository release; check the manifest and the package you use before
upgrading.

## Candidate release: `0.6.0` (unpublished)

This is the reviewed scope for the coordinated candidate; it is not yet a
published release. It includes CME market-data recovery and normalization,
scoped runtime recovery and readiness, native checkpoint support, owned
shutdown, and wire profile discovery. The detailed item-by-item history is in
the [cumulative changelog](CHANGELOG.md).

The base C ABI advances from `1.0` to `1.1` for the additive wire-profile
discovery functions. The execution ABI remains `1.0` in this candidate.

### Candidate package versions

| Package group | Candidate version | Packages |
| --- | ---: | --- |
| Platform | `0.6.0` | `of_core`, `of_runtime`, `of_persist`, `of_signals`, `of_adapters`, `of_ffi_c` |
| New readiness crate | `0.1.0` | `of_readiness` |
| Analytics, updated for the `of_core 0.6.0` line | `0.2.0` | `of_analytics` |
| Parquet, updated for the `of_persist 0.6.0` line | `0.2.0` | `of_persist_parquet` |
| Execution updates | `0.2.1` | `of_execution`, `of_execution_adapters` |
| Native and language artifacts | `0.6.0` | C SDK, Python binding, Java binding |

The candidate leaves `of_execution_core`, `of_fix`, and
`of_execution_algos` at their current versions because their published
dependency requirements do not need to change. The Rust workspace tools are
not registry packages.

The Rust package compatibility checks against `v0.5.0` found no detected
breaking API changes. `of_readiness` passed its first-publication review and
`cargo package` verification; it has no previously published version to compare
against. Workspace CI, documentation checks, binding validation, package
inspection, and Linux/macOS/Windows native builds passed on the reviewed
candidate base. The candidate remains untagged and unpublished. Run the release
gates again against the final release commit, then obtain release-owner approval
before creating `v0.6.0` or publishing packages.

### Scope and validation boundary

The CME channel-310 recovery and normalization components, including the
host-driven runtime adapter path, are implemented and included in this
candidate. Independent authorized schema-13 wire evidence was not available
for validation, and acquisition of a trusted implied-book baseline remains a
host responsibility. Synthetic fixtures and local tests do not establish CME
venue behavior or vendor certification. The candidate makes no such claim.

## Latest tagged release: `v0.5.0`

The repository's latest release tag is `v0.5.0`. The coordinated release
contains additive work across market-data processing, analytics, persistence,
execution, and language bindings. It builds on the published `0.4.0` line.

### Highlights

- **Market-data capture and recovery:** bounded normalized and raw capture,
  segmented WALs, checksummed checkpoints, replay filters, and explicit
  recovery plans.
- **Cold storage:** an optional Parquet package exports verified, bounded
  batches and produces evidence for retention decisions.
- **Order management and execution:** multi-route order ownership, bounded
  command/report processing, journaling and recovery, risk controls,
  reconciliation, operator controls, and execution metrics.
- **FIX support:** transport-independent FIX framing and session state, plus a
  transport-injected execution adapter. The host remains responsible for
  sockets, credentials, clocks, and venue certification.
- **Execution algorithms:** deterministic child-order planners for common
  execution strategies. A planner produces a plan; the host submits it through
  the OMS and its safety checks.
- **Signals and analytics:** additive signal lifecycle, configuration,
  explanation, calibration, replay, and checkpoint capabilities, with advanced
  analytics available in a separate optional crate.
- **Adapter operations:** provider descriptors, conformance reporting,
  operational status, endpoint redaction, and additional Binance continuity and
  recovery support.
- **Bindings and ABI tooling:** a shared API manifest validates native exports
  and generates low-level Python and Java signatures. Existing analytics
  binding calls remain available.

These are infrastructure components, not turnkey exchange connectivity or
authorization to trade. Provider behavior, counterparty certification,
deployment configuration, credentials, and live-trading approval remain the
integrator's responsibility. Simulation and local certification evidence do
not establish venue behavior.

### Version and compatibility notes

`v0.5.0` is a coordinated repository tag, not a promise that every package has
version `0.5.0`. The release manifest records the package versions and
publication order. The established platform crates and C/Python/Java artifacts
use the `0.5.0` line; companion analytics, FIX, persistence, and execution
crates have their own versions.

The C ABI version is independent of Cargo package versions. Install Python and
Java bindings with a compatible native library, and check both ABI version
values and required symbols during startup. Persisted WALs, checkpoints, and
execution journals also have independent format versions; a package upgrade
does not automatically migrate stored data.

Before upgrading, inventory the artifacts and persisted formats in use, review
the changes for those exact packages, preserve stored data, validate recovery
on copies, and keep order submission behind the application's readiness and
reconciliation gates. See
[Versions, ABI, and Migration](docs/operations-and-compatibility/versions-abi-and-migration.md)
for the detailed compatibility procedure.

### Release metadata

- [Release manifest](release.toml): coordinated tag, package versions, and
  publication order.
- [Cumulative changelog](CHANGELOG.md): released history and changes currently
  under `Unreleased`.
- [Operations and compatibility reference](docs/operations-and-compatibility/README.md):
  startup, recovery, deployment, security, and versioning guidance.

## Unreleased changes

Work added after the current `0.6.0` candidate scope belongs under `Unreleased`
in [`CHANGELOG.md`](CHANGELOG.md). It is not part of this candidate unless it
is deliberately added during preparation and its affected gates are rerun.
