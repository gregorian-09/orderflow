# Versions, ABI, and Migration

Orderflow publishes several kinds of artifacts: Rust crates, a native C
library, Python and Java bindings, operational tools, and persisted data
formats. They do not all share one version number. An upgrade is compatible
only when the versions and contracts for the artifacts a deployment uses are
compatible with one another.

This page explains which version identifies each boundary and how to plan an
upgrade without confusing a crate release with a C ABI or storage-format
version.

## The version boundaries

```mermaid
flowchart TD
    R[Coordinated repository release] --> P[Individual package versions]
    P --> B[Native library and language bindings]
    B --> A[C ABI version and symbol contract]
    R --> D[Persisted data formats]
    D --> S[Independent schema or frame versions]
```

| Boundary | What it identifies | Where to check it |
| --- | --- | --- |
| Coordinated release | A reviewed Orderflow repository release and tag | [`release.toml`](https://github.com/gregorian-09/orderflow/blob/main/release.toml) |
| Rust package | The compatibility version of one crate | That crate's `Cargo.toml`; workspace versions are summarized by the [release manifest](https://github.com/gregorian-09/orderflow/blob/main/release.toml) |
| C SDK and bindings | Native and wrapper artifacts installed by an application | [`bindings/versions.toml`](https://github.com/gregorian-09/orderflow/blob/main/bindings/versions.toml), [`of_ffi_c/Cargo.toml`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/Cargo.toml), [Python package metadata](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/pyproject.toml), [Java package metadata](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/pom.xml), and the native build identity |
| C ABI | The callable symbols, struct layouts, enum values, ownership, and error behavior | [`orderflow.h`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h) and [`api_manifest.toml`](https://github.com/gregorian-09/orderflow/blob/main/bindings/api_manifest.toml) |
| Persisted format | The encoding and schema of a stored file or record family | The specific [persistence reference pages](../api-reference/README.md#persistence-and-replay) and the format's own header/schema |

The coordinated release does not force all crates to use the same package
version. For example, the platform and execution families can have separate
package histories while appearing in one tested repository release. Read the
version from the artifact you depend on; do not infer it from the root release
tag.

## Check the native library and bindings

The C ABI exposes separate version queries:

- [`of_api_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L15)
  identifies the runtime/analytics ABI.
- [`of_execution_api_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L27)
  identifies the execution ABI.
- [`of_build_info`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L21)
  returns the native package/build identity for diagnostics.

The ABI values use a major/minor integer encoding: the major occupies the high
16 bits and the minor occupies the low 16 bits. They are not Cargo package
versions, and equal values do not prove that a separately installed Python or
Java wrapper matches the library. Bindings should be released and tested with
the native library they load. Python and Java can query the native version
through their wrappers:
[`Engine.api_version`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1613),
[`ExecutionEngine.api_version`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1205),
[`OrderflowEngine.apiVersion`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L66),
and [`OrderflowExecutionEngine.apiVersion`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowExecutionEngine.java#L56).

Before loading a native library, compare both ABI values with the values your
application supports. If either value is unsupported, stop initialization and
install a compatible native library and binding set. Record
[`of_build_info`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L21) in
diagnostics so an incident report identifies the library that actually loaded.
Version checks do not replace verifying that required symbols exist or that
the header and wrapper layouts match.

The installed header is the C caller contract. The machine-readable
[`api_manifest.toml`](https://github.com/gregorian-09/orderflow/blob/main/bindings/api_manifest.toml) inventories symbols,
ownership categories, and introduction metadata. A C ABI change can be
breaking even when all Rust crates still compile: changing a struct layout,
enum value, ownership rule, or function behavior can invalidate an existing
native caller.

## Persisted files have their own schemas

A crate package version or C ABI version does not identify a file format.
Each persisted family has its own framing or schema contract. For example,
the normalized market-data WAL and its checkpoints use versioned file
headers, while execution journals and checkpoints have their own record and
checkpoint schemas. Read the format-specific reference before upgrading a
writer or reader:

| Data family | Upgrade reference |
| --- | --- |
| Rolling JSONL records | [Rolling JSONL Store](../api-reference/rolling-jsonl-store.md) |
| Normalized WAL and segments | [Normalized Market-Data WAL](../api-reference/normalized-market-data-wal.md) and [Segmented Market-Data WAL](../api-reference/segmented-market-data-wal.md) |
| Raw provider capture | [Raw Provider Capture](../api-reference/raw-provider-capture.md) |
| Market-data and runtime checkpoints | [Market-Data Checkpoints](../api-reference/checkpoints-and-recovery.md) and [Native Runtime Checkpoints](../api-reference/runtime-native-checkpoints.md) |
| Execution journal and recovery state | [Execution Recovery](../api-reference/execution-recovery.md) and [Execution Core WAL](../api-reference/execution-core-wal.md) |

Do not assume a newer reader migrates an older file, or that a checksum-valid
file is semantically compatible with the current deployment. A format reader
may reject an unsupported version or schema. Preserve the original files,
validate copies with the appropriate integrity reader, and use an explicitly
documented migration path when one exists. If there is no migration path,
retain a compatible reader or reconstruct from a trusted source rather than
editing version bytes or silently skipping records.

The [Persistence and Recovery guide](persistence-and-recovery.md) explains how
to validate file integrity, select anchors, stage restored state, and decide
when provider or venue reconciliation is still required.

## Upgrade procedure

For a service that uses multiple Orderflow artifacts, perform the upgrade as a
coordinated change:

1. **Inventory the running set.** Record the coordinated release, each Rust
   package or native artifact version, both C ABI values, binding package
   versions, enabled Cargo features, and persisted format versions in use.
2. **Read the changes for the exact artifacts.** Review release notes and
   migration notes for each crate, binding, CLI, and persisted format your
   application consumes. A change in one package does not imply that unrelated
   packages changed.
3. **Check the native pairing.** Install a Python or Java binding only with a
   native library whose ABI values and symbols it supports. Confirm the
   loaded build identity at startup and retain it with deployment diagnostics.
4. **Protect existing state.** Stop or fence writers as required by the
   applicable format. Preserve a copy of WALs, checkpoints, captures, and
   configuration before running a new reader or migration tool.
5. **Validate on copies.** Run the format's integrity and recovery checks on
   copied data, then stage a restore or replay in an isolated environment.
   Confirm identity, schema, sequence continuity, and any external order or
   position reconciliation required by the application.
6. **Deploy behind the normal readiness gate.** Keep signal and order
   consumers closed while the new version connects, validates its data, and
   establishes fresh readiness evidence. Recheck the applicable
   [`ReadinessStamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60) before
   dispatching queued work.
7. **Keep rollback data usable.** Retain the prior binaries and original data
   until the new build has completed its recovery and operational checks.
   Establish in advance whether the new writer's data can be read by the
   previous version; never assume downgrade compatibility.

## Compatibility expectations

Treat the public contract of each artifact as the compatibility boundary:

- **Rust:** public types, traits, methods, feature names, and error behavior
  can affect downstream compilation and runtime behavior.
- **C ABI:** exported symbols, layouts, enum values, ownership, callbacks,
  error codes, and buffer negotiation are ABI contracts. Do not change them
  based only on a Rust-level compatibility check.
- **Python and Java:** public names, argument behavior, exceptions, native
  loading, callbacks, and close lifecycle are wrapper contracts. A wrapper
  update may be required even when the native ABI is unchanged.
- **Configuration and tools:** configuration keys, CLI flags, output schemas,
  and exit behavior may be consumed by deployment automation.
- **Persisted state:** frame layouts, schema versions, ordering, checksums,
  recovery rules, and migration behavior determine whether old data remains
  readable and safe to restore.

An implementation refactor is transparent to users only when these contracts
and their observed behavior remain compatible. Use the
[C ABI reference](../api-reference/c-abi-runtime.md), language-specific
[Python](../api-reference/python-runtime.md) and
[Java](../api-reference/java-runtime.md) references, and the relevant
format reference when reviewing an upgrade.

## See also

- [Rust workspace packages](../README.md#rust-workspace-packages)
- [C ABI: Runtime and Market Data](../api-reference/c-abi-runtime.md)
- [C ABI: Execution](../api-reference/c-abi-execution.md)
- [Python Runtime](../api-reference/python-runtime.md)
- [Java Runtime](../api-reference/java-runtime.md)
- [Persistence and Recovery](persistence-and-recovery.md)
- [Security Boundaries](security-boundaries.md)
