# Contributing to Orderflow

This file is the tracked, public contributor contract for Orderflow. Contributors
do not need local-only `AGENTS.md`, `CLAUDE.md`, or other private maintainer
instructions to understand the project's requirements.

Orderflow is a multi-language library for normalized market data, analytics,
signals, persistence and replay, order management, execution algorithms, FIX,
provider adapters, and C, Python, and Java bindings. Contributions affect
contracts used by downstream applications. Correctness, compatibility,
operational behavior, documentation, and failure handling are part of the
change.

## What a complete contribution includes

A contribution is ready for review when it:

1. solves one clear problem at the correct ownership boundary;
2. preserves existing behavior and compatibility unless a breaking change is
   explicitly approved;
3. covers the changed behavior and its relevant failure cases;
4. updates public documentation and generated references where needed;
5. describes allocation, blocking, ordering, and recovery effects where they
   matter;
6. includes verification evidence appropriate to the change; and
7. is understandable as a focused diff.

## Getting oriented

The [Contributors section](docs/contributors/README.md) provides a codebase
learning path, package and test map, verification guidance, and documentation
workflow. Start with [System and Data Flow](docs/concepts/system-and-data-flow.md)
and [Workspace and Crate Responsibilities](docs/architecture/workspace-and-crate-responsibilities.md),
then follow the relevant [guide](docs/guides/README.md) and
[API Reference](docs/api-reference/README.md).

The workspace currently uses the Rust edition, minimum supported compiler,
package versions, and feature defaults declared in the root and crate
[`Cargo.toml` files](Cargo.toml). Those values can change; consult the
manifests rather than copying them into a separate version table.

The workspace includes these primary ownership boundaries:

| Package | Owns |
| --- | --- |
| `of_core` | Provider-neutral market-data values, analytics state, snapshots, and quality flags |
| `of_analytics` | Reusable advanced market-quality, liquidity, execution, and related analytics |
| `of_adapters` | Market-data adapter contracts, provider decoding, normalization, transports, and recovery components |
| `of_signals` | Signal contracts, built-in models, validation, explanations, and calibration |
| `of_readiness` | Scoped host evidence and signal/order admission contracts |
| `of_persist` | Market-data storage, raw capture, WALs, checkpoints, and replay |
| `of_persist_parquet` | Verified cold-storage export and readback |
| `of_runtime` | Polling, lifecycle, per-symbol state, supervision, persistence integration, and diagnostics |
| `of_execution_core` | Canonical order, report, risk, state, and WAL-frame contracts |
| `of_execution` | OMS routing, journals, idempotency, reconciliation, positions, and safety controls |
| `of_execution_algos` | Deterministic parent/child order planning |
| `of_fix` | Reusable FIX framing, codec, validation, sequencing, and session primitives |
| `of_execution_adapters` | Execution-provider and FIX integration components |
| `of_ffi_c` | Stable C ABI, opaque handles, buffers, callbacks, and native exports |

Python and Java wrappers live under `bindings/`. The `replay_cli` and
`perf_harness` workspace packages are operational tools, not published library
crates. See the [full codebase and test map](docs/contributors/codebase-map-and-learning-path.md)
for source entry points and representative test files.

## Rules for contributions

### Choose the right boundary and keep scope small

- Change the crate or binding that owns the behavior. Keep provider protocols
  out of `of_core`, strategy policy out of adapters, OMS state out of venue
  bridges, and language-specific convenience behavior out of domain crates.
- Prefer a small complete change to a broad feature bundle. Do not add a new
  layer, configuration option, abstraction, or dependency unless the behavior
  needs it and its owner is clear.
- Keep modules cohesive. Each new source or test file should have an obvious
  responsibility and make behavior easier to find.
- Avoid unrelated cleanup in a behavior change. Separate independent work so
  reviewers can understand and validate each result.

### Preserve compatibility by default

Treat downstream users as compatibility consumers, including while a package
is pre-1.0. Prefer additive APIs and opt-in features. Do not silently change:

- public Rust names, signatures, trait obligations, field meaning, error
  behavior, or feature defaults;
- C symbols, calling convention, `repr(C)` layout, enum values, error codes,
  pointer ownership, callback rules, or buffer semantics;
- Python or Java names, argument behavior, exceptions, native loading, or
  lifecycle behavior;
- configuration keys, environment variables, CLI flags, output schemas, or
  defaults that applications may depend on;
- serialized fields, record order, sequence meaning, checkpoint identity, or
  persisted-format versions.

If a breaking change is necessary, explain why an additive path is unsuitable,
identify every affected surface, provide migration guidance, and obtain the
project's compatibility decision before implementing the break. Use
[`cargo semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks) for
public Rust API changes when a valid baseline is available; it does not check
the C ABI, bindings, serialized data, or operational behavior.

The coordinated release, package, C ABI, binding, and data-format versions are
separate identifiers. Consult [Versions, ABI, and Migration](docs/operations-and-compatibility/versions-abi-and-migration.md)
and the authoritative [`release.toml`](release.toml), Cargo manifests,
[`bindings/versions.toml`](bindings/versions.toml), and
[`bindings/api_manifest.toml`](bindings/api_manifest.toml).

### Make errors and state changes explicit

- Validate provider-controlled, persisted, configured, and FFI input before it
  affects state.
- Use typed errors when callers need to distinguish invalid input, capacity,
  I/O, protocol, lifecycle, permission, or recovery failures.
- Document whether failure leaves state unchanged, may follow a partial
  external side effect, or requires reconciliation before retry.
- Validate and reserve before mutation when practical. Do not claim rollback
  for socket writes, filesystem effects, callbacks, or venue actions that
  cannot be undone.
- Preserve deterministic ordering where callers or serialized output can
  observe it. Do not hide uncertainty behind a successful status or an
  unmarked fallback.

### Preserve numeric and time meaning

Prices and quantities use integer-normalized values in core and execution
contracts unless an API explicitly defines a statistical floating-point
boundary. For numeric conversions:

- state source units, destination units, scales, and denominators;
- define rounding direction and overflow behavior;
- reject values that cannot be represented exactly when exactness is required;
- test zero, minimum, maximum, negative, and boundary inputs as applicable; and
- preserve tick size, lot size, multiplier, and currency metadata.

Keep exchange, provider, receive, monotonic, journal, and state-application
timestamps distinct. Use monotonic time for elapsed durations. Do not substitute
one timestamp for another without documenting the quality consequence.

Deterministic state transitions must not depend on wall-clock reads, random
identifiers, network timing, locale-dependent parsing, hidden environment
values, or unordered iteration when output order is observable.

### Keep hot paths bounded

Before changing polling, ingest, analytics, risk, order-state, or planning
paths, consider whether the change allocates, grows a collection, locks, blocks,
performs I/O, reads a clock, formats strings, clones a large frame, or does work
proportional to unbounded history. Every provider-controlled queue, frame, and
retained history needs a bound and explicit overflow behavior.

Move serialization, checkpoint writes, metrics export, reconciliation,
diagnostic formatting, schema migration, and cold export to explicit
control-plane operations when possible. Performance claims should include the
workload, build and host conditions, sample policy, latency distribution,
allocation observations, and queue behavior. Do not describe a local synthetic
measurement as provider certification or a production service-level guarantee.

### Market-data adapter requirements

An adapter translates provider behavior into normalized
[`RawEvent`](crates/of_adapters/src/contracts/adapter_contract.rs#L12) values
for the runtime. Changes to `of_adapters` should define, as applicable:

- provider capabilities, supported messages, depth, authentication, and
  subscription behavior;
- sequence domain, duplicate and out-of-order policy, snapshot/delta ordering,
  and gap recovery;
- price, quantity, and timestamp normalization;
- bounded frames, queues, retained data, and overload behavior;
- health, reconnect, resubscription, and lifecycle transitions; and
- unsupported behavior and evidence limits.

Use [`SubscribeReq`](crates/of_adapters/src/contracts/adapter_status.rs#L12)
for canonical symbol/depth requests. Preserve provider sequences and timestamps.
Do not invent precision, infer an aggressor side without evidence, or claim
more depth or recovery behavior than the implementation supports. The
[adapter guide](docs/guides/add-a-market-data-adapter.md),
[Adapter SDK reference](docs/api-reference/adapter-sdk.md), and
[provider profile reference](docs/api-reference/provider-adapter-profiles.md)
describe current contracts.

### Execution, OMS, and FIX requirements

Execution adapters implement the shared
[`ExecutionAdapter`](crates/of_execution/src/engine/execution_contract.rs#L239)
contract and translate canonical commands and provider reports. They do not
own the authoritative OMS state. A successful send is not an acknowledgement;
a successful cancel request is not proof that the venue canceled the order.
Reconcile uncertain outcomes before retrying commands that may have reached a
venue.

Keep order identity, state transitions, idempotency, risk, journals, report
deduplication, positions, recovery, and operator controls in their owning
execution layers. Risk decisions should fail closed when required context is
missing.

[`of_fix`](crates/of_fix/src/lib.rs#L1) owns reusable FIX framing, tags, codec,
validation, sequencing, resend, and session primitives.
[`of_execution_adapters::fix`](crates/of_execution_adapters/src/fix/mod.rs#L1)
owns venue-specific FIX profiles, command/report mapping, and live composition.
Do not duplicate a FIX parser or generic session state machine inside a venue
bridge. The
[Execution and OMS Path](docs/architecture/execution-and-oms-path.md),
[FIX reference](docs/api-reference/fix-codec-and-session.md), and
[execution adapter guide](docs/guides/submit-and-reconcile-an-order.md)
explain these boundaries.

FIX transport injection uses
[`FixFrameTransport`](crates/of_execution_adapters/src/fix/live.rs#L66),
[`FixTimeSource`](crates/of_execution_adapters/src/fix/live.rs#L125), and
[`FixOutboundJournal`](crates/of_execution_adapters/src/fix/live.rs#L140).

### C ABI and language bindings

The C ABI is a stable public contract. Preserve exported symbol names,
`repr(C)` field order and types, alignment, enum values, ownership, handle
lifecycle, null and invalid-handle behavior, buffer negotiation, string
termination, callback lifetime, and error mapping. Add new functions or types
instead of changing existing signatures or layouts. Never unwind across the C
boundary.

When changing the C surface, keep the Rust export, canonical
[`orderflow.h`](crates/of_ffi_c/include/orderflow.h), API manifest, generated
signatures, Python declarations, Java declarations, export checks, tests, and
documentation in sync. Caller-owned buffers must report required capacity
without writing a partial success result.

Python's low-level ctypes layer owns native signatures and loading; its high-level
API owns Python lifecycle, exceptions, and user-facing values. Java's JNA
interface owns native signatures; its wrappers own Java lifecycle, exceptions,
and user-facing objects. Use exact native widths and size types. Preserve
existing exception and lifecycle behavior. Document callback thread and
lifetime rules.

### Persistence and schema changes

For every persisted format change, define the format version, record kinds,
required and optional fields, units, defaults, ordering, sequence guarantees,
unknown-field behavior, atomicity, durability, corruption handling, retention,
and migration path. Readers must reject malformed or unsupported input without
publishing partial recovered state. Test old fixtures and deterministic replay
where compatibility is required.

`of_persist` owns normalized history and replay contracts. `of_persist_parquet`
is a cold-export boundary; do not make hot-path processing depend on columnar
storage.

## Testing and verification

Tests should establish externally observable behavior, not mirror private
implementation steps. Cover relevant success and failure paths, including
empty input, bounds, malformed input, duplicates, ordering, backpressure,
disconnect, reconnect, timeout, reset, shutdown, replay, uncertain outcomes,
and public error mapping.

Use bounded deadlines for worker and callback tests. Stop and join workers
owned by a test. Keep test fixtures deterministic and clearly identify synthetic,
licensed, or provider-origin inputs. A local fixture cannot establish provider
certification.

Start with the narrowest relevant checks, then expand based on affected
features and compatibility surfaces. These commands are a guide; use the full
[Build and Verification reference](docs/contributors/build-and-verification.md)
and CI configuration for the current matrix.

### Rust

```bash
cargo test -p <changed-crate>
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

For shared behavior or feature-gate changes, include the relevant feature and
no-default-feature checks. The workspace matrix includes:

```bash
cargo test --workspace --all-features
cargo test --workspace --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
cargo +1.88.0 check --workspace --all-features
```

When changing dependencies, also check the applicable license, security, and
duplicate-dependency policies with `cargo deny check` and `cargo audit`.

### Providers

Run the supported adapter feature tests relevant to the change. Examples of
current feature checks are:

```bash
cargo test -p of_adapters --features rithmic
cargo test -p of_adapters --features cqg
cargo test -p of_adapters --features "cqg cqg_proto"
cargo test -p of_adapters --features binance
```

Provider conformance commands and live-environment requirements are described
in the provider guide and the [profile evidence reference](docs/operations-and-compatibility/provider-profiles-and-certification.md).
Do not use private credentials or licensed data in ordinary CI fixtures.

### C ABI and bindings

For a native surface change, run the checks supported by the host platform and
build configuration. On Linux, a typical set is:

```bash
cargo build -p of_ffi_c
python3 tools/check_api_manifest.py
./tools/check_ffi_exports.sh target/debug/libof_ffi_c.so
python3 tools/generate_binding_signatures.py --check
python3 tools/check_binding_parity.py
```

For binding changes, run the language-specific suites against the matching
native library:

```bash
PYTHONPATH=bindings/python python3 -m unittest discover -s bindings/python/tests -v
mvn -q -f bindings/java/pom.xml test
```

The shared-library filename and export inspection command may differ by
operating system. The C header, C ABI reference, and binding guides describe
ownership and buffer contracts.

### Documentation and generated files

Update affected reference, guide, section index, and release documentation.
Generated inventories and signatures must be changed through their owning
tools, not by hand. The existing generated-reference checks include:

```bash
python3 tools/docs_coverage.py --enforce
python3 tools/generate_docs_inventory.py --check
python3 tools/generate_rust_surface.py --check
python3 tools/generate_rust_values.py --check
python3 tools/generate_binding_surface.py --check
python3 tools/generate_api_inventory.py --check
python3 tools/generate_package_matrix.py --check
python3 tools/generate_crate_pages.py --check
bash tools/check_docs.sh
```

The MkDocs build and `tools/check_docs.sh` validate the `docs/` reference.
Review changed pages' links, source targets, diagrams, and rendered output as
well; a successful build cannot verify that prose and examples are accurate.
See the [documentation workflow](docs/contributors/documentation-and-release-workflow.md)
for the page-writing and release process.

## Security and sensitive data

Treat provider messages, configuration, persisted files, dashboard input, and
C pointers as untrusted. Validate lengths, enum values, timestamps, sequences,
symbols, prices, quantities, capacities, encodings, and pagination before
using them.

Never commit credentials, API keys, tokens, private certificates, customer
data, restricted specifications, or unredacted provider transcripts. Do not
log secrets or disable TLS certificate and hostname validation in defaults or
examples. Apply encryption, access control, retention, and deletion policy to
captured or persisted data at the appropriate host/storage boundary. See
[Security Boundaries](docs/operations-and-compatibility/security-boundaries.md).

## Suggested contribution workflow

The steps below are one useful route, not a required branch, tool, or sequence.
Contributors may use their usual workflow if the change meets the rules above
and remains easy to review.

1. Read the relevant user-facing behavior and inspect the working-tree state.
   Preserve changes already present in the workspace.
2. Identify the owning contract, implementation, tests, and documentation.
3. State one acceptance boundary and keep the implementation focused.
4. Add or update behavior and tests at the owning layer.
5. Update public docs and generated references as required.
6. Run focused checks, then expand to the relevant feature and compatibility
   matrix.
7. Review the final diff for unrelated changes, compatibility gaps, secrets,
   generated churn, and inaccurate claims.
8. Open a pull request with the user-visible behavior, affected contracts,
   failure/recovery semantics, and verification evidence.

The [Codebase Map and Learning Path](docs/contributors/codebase-map-and-learning-path.md)
shows how to trace market-data and execution flows through source and tests.

## Pull request checklist

- [ ] The change has a clear owner and a bounded acceptance scope.
- [ ] Existing Rust, C ABI, binding, configuration, and data contracts were
  reviewed for compatibility where applicable.
- [ ] Success, failure, bounds, and recovery behavior are covered.
- [ ] Public documentation explains relevant units, ownership, errors, and
  operational limits.
- [ ] Generated files were refreshed with their owning tools.
- [ ] Hot-path allocation, blocking, and ordering effects were considered.
- [ ] No secrets, local state, customer data, or restricted provider material
  are included.
- [ ] Verification commands and results are reported accurately.
- [ ] The diff is focused and understandable.

## Commit and release notes

Focused commits make changes easier to review and revert. Conventional commit
messages are recommended, for example:

```text
feat(of_adapters): add bounded recovery policy
fix(of_core): reject unrepresentable quantity conversion
docs: explain provider profile evidence
test(of_runtime): cover scoped recovery expiry
```

Use the repository's release metadata and migration guidance when a change
affects a public contract or published artifact. Contributors can prepare and
review release notes and validation evidence; creating a release tag or
publishing artifacts is a maintainer-controlled operation.

## Definition of done

A reviewer should be able to identify the behavior changed, the contract that
owns it, the failure guarantees, the tests and documentation that cover it, and
the compatibility implications without having to infer those facts from a
large diff. If a public contract is unclear, clarify it in the implementation
and documentation before treating the contribution as complete.
