# Orderflow Release Notes

This file summarizes changes that matter when selecting or upgrading an
Orderflow release. It records the latest tagged repository release and points
to the cumulative development history. Package versions can differ within one
repository release; check the manifest and the package you use before
upgrading.

## Orderflow `0.6.1` (`v0.6.1`)

This coordinated release publishes the platform crates that were omitted from
the first upload, along with the Java binding. It also includes three
independently versioned execution crates, the Python binding, and the C SDK
archives. These are package-version and publication updates; they contain no
Rust API, Java API, Python API, or runtime behavior changes.

| Package | Version | Publication and scope |
| --- | ---: | --- |
| `of_core`, `of_runtime`, `of_persist`, `of_signals`, `of_adapters`, `of_ffi_c` | `0.6.1` | Published on crates.io; compatible patch releases of the platform family. |
| `of_execution_core` | `0.2.1` | Published on crates.io; package reference update only. |
| `of_fix` | `0.1.1` | Published on crates.io; package reference update only. |
| `of_execution_algos` | `0.1.1` | Published on crates.io; package reference update only. |
| `orderflow-gregorian09` (Python) | `0.6.1` | Published on PyPI; compatible with `of_ffi_c 0.6.1`. |
| `orderflow-java-binding` (Java) | `0.6.1` | Published on Maven Central; package version update only. |
| C SDK archives | `0.6.1` | Linux x86_64, macOS arm64, and Windows x86_64 assets attached to the GitHub release. |

## Orderflow `0.6.0` (`v0.6.0`)

The coordinated `v0.6.0` release includes CME market-data recovery and
normalization, scoped runtime recovery and readiness, native checkpoint
support, owned shutdown, and wire-profile discovery. The detailed item-by-item
history is in the [cumulative changelog](CHANGELOG.md).

The base C ABI advances from `1.0` to `1.1` for the additive wire-profile
discovery functions. The execution ABI remains `1.0`.

### Package versions and publication status

| Package group | Version | Packages and status |
| --- | ---: | --- |
| Platform crates | `0.6.0` | `of_core`, `of_runtime`, `of_persist`, `of_signals`, `of_adapters`, and `of_ffi_c` are published on crates.io. |
| Readiness | `0.1.0` | `of_readiness` is published on crates.io. |
| Analytics | `0.2.0` | `of_analytics` is published on crates.io. |
| Parquet | `0.2.0` | `of_persist_parquet` is published on crates.io. |
| Execution updates | `0.2.1` | `of_execution` and `of_execution_adapters` are published on crates.io. |
| Unchanged execution crates | `0.1.0` / `0.2.0` | `of_fix`, `of_execution_algos`, and `of_execution_core` were already published at these versions and are unchanged in this release. |
| Python binding | `0.6.0` | `orderflow-gregorian09` is published on PyPI. |
| Java binding | `0.6.0` | Published on Maven Central. |
| Native binaries | `0.6.0` | Linux and Windows artifacts built; the macOS job was cancelled, so GitHub release assets have not been attached. |

The release leaves `of_execution_core`, `of_fix`, and `of_execution_algos` at
their current versions because their published dependency requirements do not
need to change. The Rust workspace tools are not registry packages.

The Rust package compatibility checks against `v0.5.0` found no detected
breaking API changes. `of_readiness` passed its first-publication review and
`cargo package` verification; it has no previously published version to compare
against. Workspace CI, documentation checks, binding validation, package
inspection, and the Rust and Python publication workflows passed for the
release. The Java binding is now available on Maven Central.
Linux and Windows native artifacts built, but the macOS job was cancelled and
the GitHub release has not been created.

### Scope and validation boundary

The CME channel-310 recovery and normalization components, including the
host-driven runtime adapter path, are implemented and included in this
release. Independent authorized schema-13 wire evidence was not available
for validation, and acquisition of a trusted implied-book baseline remains a
host responsibility. Synthetic fixtures and local tests do not establish CME
venue behavior or vendor certification. The release makes no such claim.

## Previous tagged release: `v0.5.0`

The `v0.5.0` release contained additive work across market-data processing,
analytics, persistence, execution, and language bindings. It built on the
published `0.4.0` line.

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

Work added after the `0.6.0` release belongs under `Unreleased` in
[`CHANGELOG.md`](CHANGELOG.md). It is not part of this release unless it is
deliberately added during preparation and its affected gates are rerun.
