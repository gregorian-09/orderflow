# `of_readiness`

[![Crates.io](https://img.shields.io/crates/v/of_readiness.svg)](https://crates.io/crates/of_readiness)
[![Docs.rs](https://docs.rs/of_readiness/badge.svg)](https://docs.rs/of_readiness)
[![CI](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/gregorian-09/orderflow/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](https://opensource.org/license/mit)

[`of_readiness`](Cargo.toml#L2) provides a small, dependency-free contract for
deciding when one exact market-data scope may be consumed by signals or order
submission. [`ReadinessAuthority`](src/gate/authority.rs#L24) owns the
control-plane decision. A cloned [`ReadinessScope`](src/gate/mod.rs#L45) can
revoke admission and check consumers, but cannot declare itself ready.
The crate's first publication is version [`0.1.0`](Cargo.toml#L3), introduced
in the [`0.6.0` release candidate](../../RELEASE_NOTES.md).

This crate is integrated by [`of_runtime`](../of_runtime/README.md) and
[`of_execution`](../of_execution/README.md). It does not connect to an exchange,
validate a venue schema, recover a book, or grant trading entitlement. The host
must validate those facts and attest them only after the required metadata and
recovery work has completed.

## When To Use It

Use scoped readiness when a process must keep consumers closed until a specific
feed source, partition, venue, instrument, and pinned profile have passed their
own synchronization and recovery checks. A transport reporting “connected” is
not sufficient: definitions may still be loading, a snapshot may be incomplete,
or a sequence gap may still need repair.

The contract is useful when one application composes the Orderflow crates:

- [`of_adapters`](../of_adapters/README.md) connects providers and decodes their
  messages;
- [`of_persist`](../of_persist/README.md) stores normalized events, snapshots,
  and recovery evidence;
- [`of_runtime`](../of_runtime/README.md) builds analytics and signals from
  admitted market data;
- [`of_execution`](../of_execution/README.md) revalidates readiness before it
  submits or amends an order.

Readiness is optional. Applications that do not configure a consumer gate keep
the existing runtime and execution behavior.

## The Readiness Lifecycle

Every scope begins closed. The trusted host establishes a fresh recovery epoch,
constructs evidence from its validated provider and recovery state, prepares a
publication, and publishes it. Consumers request permission for a specific
action. If an intent waits in a queue, its stamp must be checked again at final
dispatch.

```mermaid
sequenceDiagram
    participant Host as Host recovery controller
    participant Authority as ReadinessAuthority
    participant Scope as ReadinessScope
    participant Runtime as of_runtime
    participant Execution as of_execution
    Host->>Authority: begin_recovery(scope)
    Authority->>Scope: revoke and create closed epoch
    Host->>Host: validate profile, metadata, snapshot and replay barrier
    Host->>Authority: prepare(ticket, evidence)
    Authority-->>Host: ReadinessPublication (still closed)
    Host->>Authority: publish(plan)
    Authority->>Scope: publish permissions and freshness deadline
    Runtime->>Scope: admit(Signal)
    Scope-->>Runtime: admission and epoch stamp
    Runtime-->>Execution: signal snapshot with stamp
    Execution->>Scope: admit_stamp(stamp, Order)
    Scope-->>Execution: permit only if the same epoch is still current
    Host->>Scope: revoke() on source or recovery change
```

`prepare` validates a candidate but leaves the scope closed. Only
[`ReadinessAuthority::publish`](src/gate/authority.rs#L173) opens admission.
Revoking the scope invalidates old tickets, prepared plans, and copied stamps.

## First Working Example

This example shows the complete authority lifecycle for one scope. The constant
clock makes the example deterministic; a service should inject its monotonic
clock, using the same time origin as the metadata deadline.

```rust
fn publish_one_scope() -> Result<(), of_readiness::ReadinessError> {
    use of_readiness::{
        ReadinessAction, ReadinessAuthority, ReadinessEvidence,
        ReadinessScopeDefinition,
    };

    let mut authority = ReadinessAuthority::new(1, || 100)?;
    let scope = authority.add_scope(ReadinessScopeDefinition::new(
        "cqg-primary",
        "channel-310",
        "CME",
        "ESM6",
        "cme-mdp-3.0-channel-310-v1",
    )?)?;

    // Call only after the host has validated current profile metadata and the
    // snapshot/replay barrier through sequence 50.
    let ticket = authority.begin_recovery(&scope)?;
    let evidence = ReadinessEvidence::new(
        &scope,
        "cme-mdp-3.0-channel-310-v1",
        4,      // metadata generation
        18,     // metadata revision
        10_000, // deadline on the authority's clock
        50,     // recovered-through sequence anchor
        true,   // permit signal evaluation
        true,   // permit order submission
    )?;
    let publication = authority.prepare(&ticket, evidence)?;
    authority.publish(publication)?;

    let signal_admission = scope.admit(ReadinessAction::Signal)?;
    let signal_stamp = signal_admission.stamp();
    drop(signal_admission);

    // A queued consumer must validate this stamp when it actually dispatches.
    let _order_admission = scope.admit_stamp(&signal_stamp, ReadinessAction::Order)?;
    scope.revoke()?;
    assert!(scope.admit_stamp(&signal_stamp, ReadinessAction::Order).is_err());
    Ok(())
}
```

The values in this example are illustrative. A production host obtains profile
identity and metadata generation/revision from its pinned-profile and metadata
owners; the recovery anchor comes from its validated snapshot and replay state.
The API cannot establish the truth of those inputs on the host's behalf.

## Connecting Runtime Signals

Configure the runtime binding before [`Engine::start`](../of_runtime/src/engine/engine_core.rs#L457).
The binding must use the same venue and instrument as the scope definition.
After configuration, unknown symbols remain closed and legacy global runtime
readiness calls cannot publish scoped evidence.

```rust,ignore
fn bind_runtime_symbol<A, S>(
    engine: &mut of_runtime::Engine<A, S>,
    symbol: of_core::SymbolId,
    scope: &of_readiness::ReadinessScope,
) -> Result<(), of_readiness::ReadinessError>
where
    A: of_adapters::MarketDataAdapter,
    S: of_signals::SignalModule,
{
    engine.configure_consumer_gate(&[(symbol, scope.clone())])
}
```

The runtime checks [`ReadinessAction::Signal`](src/gate/contracts.rs#L112)
when it evaluates a consumer-gated signal. A caller obtains a current signal
and provenance stamp with
[`Engine::readiness_signal_snapshot`](../of_runtime/src/safety/consumer_gate.rs#L85):

```rust,ignore
fn current_signal<A, S>(
    engine: &of_runtime::Engine<A, S>,
    symbol: &of_core::SymbolId,
) -> Result<of_runtime::ReadinessSignalSnapshot, of_readiness::ReadinessError>
where
    A: of_adapters::MarketDataAdapter,
    S: of_signals::SignalModule,
{
    engine.readiness_signal_snapshot(symbol)
}
```

[`ReadinessSignalSnapshot`](../of_runtime/src/safety/consumer_gate.rs#L14)
contains the [`signal`](../of_runtime/src/safety/consumer_gate.rs#L16) and
[`stamp`](../of_runtime/src/safety/consumer_gate.rs#L18). A signal value by
itself is not authorization to place an order; the stamp identifies the exact
scope and readiness epoch under which that signal was produced.

## Connecting Execution

Bind every execution route to the same scope before starting the execution
engine. Route bindings must cover the engine's configured routes, and each
route's venue and instrument must match the scope. The scope's `orders` evidence
permission must be true for order admission.

```rust,ignore
fn bind_execution_route<A, R, J>(
    engine: &mut of_execution::ExecutionEngine<A, R, J>,
    route: of_execution::RouteKey,
    scope: &of_readiness::ReadinessScope,
) -> Result<(), of_readiness::ReadinessError>
where
    A: of_execution::ExecutionAdapter,
    R: of_execution_core::RiskCheck,
    J: of_execution::ExecutionJournal,
{
    engine.configure_consumer_gate(&[(route, scope.clone())])
}

fn submit_from_current_signal<A, R, J>(
    engine: &mut of_execution::ExecutionEngine<A, R, J>,
    request: of_execution_core::OrderRequest,
    signal: of_runtime::ReadinessSignalSnapshot,
    events: &mut of_execution::ExecutionEventBuffer,
) -> of_execution::ExecutionResult<()>
where
    A: of_execution::ExecutionAdapter,
    R: of_execution_core::RiskCheck,
    J: of_execution::ExecutionJournal,
{
    engine.submit_with_readiness(request, signal.stamp, events)
}
```

[`ExecutionEngine::submit_with_readiness`](../of_execution/src/safety/consumer_gate.rs#L56)
checks the supplied stamp against the route's current scope before risk,
journaling, OMS, output, or adapter effects. If the signal sat in a queue while
the source was revoked or recovered, submission is rejected. Amendments use
[`ExecutionEngine::amend_with_readiness`](../of_execution/src/safety/consumer_gate.rs#L68);
cancels and reconciliation follow their normal execution policies.

## Provider Recovery And Persistence

The host owns the trust boundary. A typical recovery sequence is:

1. Pin the expected provider profile and bind the provider session to the exact
   source and partition identity.
2. Read and validate provider metadata and definitions using the adapter's
   profile-specific decoder.
3. Restore a checkpoint, load a provider snapshot, and replay ordered WAL
   records through the snapshot barrier. [`of_persist`](../of_persist/README.md)
   supplies storage and validation contracts; it does not publish readiness.
4. Confirm the source is live, the recovered book covers the validated event
   sequence, and the metadata remains fresh.
5. Call [`ReadinessAuthority::begin_recovery`](src/gate/authority.rs#L100),
   construct [`ReadinessEvidence`](src/gate/contracts.rs#L121),
   [`prepare`](src/gate/authority.rs#L116), revalidate external state, then
   [`publish`](src/gate/authority.rs#L173).
6. Revoke before changing profiles, source/session identity, metadata, snapshot
   state, subscriptions, or recovery state.

The runtime's provider-specific recovery bridges compose this contract with
actual metadata and snapshot checks. For implementation examples, see the
[CME recovery publisher](../of_runtime/src/isolation/cme_recovery/polling.rs#L35),
[Nasdaq recovery publisher](../of_runtime/src/isolation/nasdaq_recovery/publication.rs#L10),
and [Binance recovery publisher](../of_runtime/src/isolation/binance_recovery/polling.rs#L286).
Those integrations still rely on host-owned profile configuration, credentials,
transport, and provider certification.

## Evidence And Failure Rules

- A scope definition is immutable and identifies source, partition, venue,
  instrument, and expected profile. Each identity component must be nonempty,
  ASCII, at most 128 bytes, and contain no whitespace or control characters.
- One source/partition/venue/instrument identity can be registered once per
  authority. A changed profile requires closing old consumers and creating a
  fresh host/controller configuration; it cannot be substituted into the old
  immutable scope.
- A scope is created closed. It opens only after a current ticket and matching
  evidence are prepared and published by its authority.
- Evidence carries nonzero metadata generation, revision, and deadline. Within
  one generation, revisions and recovery anchors cannot regress. A newer
  generation permits the anchor to restart for a new session.
- The authority clock must be nondecreasing and use the same time origin as the
  supplied deadline. At the exact deadline, evidence is expired and the scope
  closes.
- Permissions are independent: signal evaluation and order submission each
  require their own explicit evidence bit. A valid signal permission does not
  imply order permission.
- [`ReadinessScope::revoke`](src/gate/mod.rs#L119) invalidates current admission
  and old stamps. An operation admitted before a concurrent revocation may
  finish; the host revalidates the stamp at its final side-effect boundary.
- Capacity is fixed when the authority is created. Dropping it revokes all its
  scopes. Epoch exhaustion fails closed permanently rather than wrapping.
- The API does not hold a lock across caller work or I/O. Admission is a short
  check, not a transaction spanning an entire strategy or order lifecycle.

## Public API Reference

Each public contract and member links to its declaration. Runtime and execution
integration links point to their actual method implementations.

### Contracts And Identity

| Symbol | Meaning |
| --- | --- |
| [`ReadinessError`](src/gate/contracts.rs#L17) | Non-exhaustive failure enum: [`InvalidConfiguration`](src/gate/contracts.rs#L19), [`Capacity`](src/gate/contracts.rs#L21), [`AllocationFailed`](src/gate/contracts.rs#L23), [`ForeignScope`](src/gate/contracts.rs#L25), [`NotReady`](src/gate/contracts.rs#L27), [`Expired`](src/gate/contracts.rs#L29), [`PermissionDenied`](src/gate/contracts.rs#L31), [`ProfileMismatch`](src/gate/contracts.rs#L33), [`EvidenceRegression`](src/gate/contracts.rs#L35), [`Obsolete`](src/gate/contracts.rs#L37), [`Poisoned`](src/gate/contracts.rs#L39), [`EpochExhausted`](src/gate/contracts.rs#L41). None of these errors grants admission. |
| [`ReadinessScopeDefinition`](src/gate/contracts.rs#L52) | Immutable identity. Create with [`new`](src/gate/contracts.rs#L64); inspect [`source`](src/gate/contracts.rs#L86), [`partition`](src/gate/contracts.rs#L90), [`venue`](src/gate/contracts.rs#L94), [`instrument`](src/gate/contracts.rs#L98), and [`profile`](src/gate/contracts.rs#L102). |
| [`ReadinessAction`](src/gate/contracts.rs#L110) | Consumer permission: [`Signal`](src/gate/contracts.rs#L112) or [`Order`](src/gate/contracts.rs#L114). |
| [`ReadinessEvidence`](src/gate/contracts.rs#L121) | Host-created attestation scoped to the current recovery epoch; construct with [`new`](src/gate/contracts.rs#L141). Its fields are intentionally not public. |

### Authority And Consumer Admission

| Symbol | Meaning |
| --- | --- |
| [`ReadinessAuthority`](src/gate/authority.rs#L24) | Trusted owner of a fixed number of consumer scopes. Create with [`new`](src/gate/authority.rs#L36), register a closed scope with [`add_scope`](src/gate/authority.rs#L59), invalidate old state and get a new ticket with [`begin_recovery`](src/gate/authority.rs#L100), validate evidence with [`prepare`](src/gate/authority.rs#L116), and open the scope with [`publish`](src/gate/authority.rs#L173). |
| [`ReadinessRecoveryTicket`](src/gate/authority.rs#L12) | Private-field capability for one closed scope epoch. Obtain only from the owning authority's `begin_recovery`. |
| [`ReadinessPublication`](src/gate/authority.rs#L18) | Private-field prepared evidence. Preparation does not open the scope; pass the value to the matching authority's `publish`. |
| [`ReadinessScope`](src/gate/mod.rs#L45) | Cloneable consumer handle. Inspect its [`definition`](src/gate/mod.rs#L112), [`revoke`](src/gate/mod.rs#L119), request [`admit`](src/gate/mod.rs#L147), or validate a queued [`admit_stamp`](src/gate/mod.rs#L187). It cannot publish. |
| [`ReadinessStamp`](src/gate/mod.rs#L60) | Opaque owner/scope/epoch identity copied from an admission; it cannot be constructed or modified by callers. |
| [`ReadinessAdmission<'a>`](src/gate/mod.rs#L85) | Short-lived proof that one action was admitted. Copy its [`stamp`](src/gate/mod.rs#L91) for later dispatch and drop the admission before doing unrelated work. |

### Orderflow Integration

| Symbol | Use |
| --- | --- |
| [`Engine::configure_consumer_gate`](../of_runtime/src/safety/consumer_gate.rs#L54) | Bind runtime symbols to scopes before start. |
| [`Engine::readiness_signal_snapshot`](../of_runtime/src/safety/consumer_gate.rs#L85) | Return the current signal together with its readiness stamp. |
| [`ReadinessSignalSnapshot`](../of_runtime/src/safety/consumer_gate.rs#L14) | Contains a signal and an opaque stamp for downstream dispatch. |
| [`ExecutionEngine::configure_consumer_gate`](../of_execution/src/safety/consumer_gate.rs#L19) | Bind every order route to its exact market scope before execution start. |
| [`ExecutionEngine::submit_with_readiness`](../of_execution/src/safety/consumer_gate.rs#L56) and [`amend_with_readiness`](../of_execution/src/safety/consumer_gate.rs#L68) | Revalidate a signal's stamp at order submission or amendment. |

## Source Organization

| Area | Source and Tests | Responsibility |
| --- | --- | --- |
| Crate facade | [`src/lib.rs`](src/lib.rs) | Crate documentation, private `gate` module declaration, and public re-export of its contracts. |
| Readiness contracts | [`src/gate/contracts.rs`](src/gate/contracts.rs) | Errors, exact scope identity, actions, evidence fields and identity validation. |
| Epoch and authority state | [`src/gate/authority.rs`](src/gate/authority.rs) | Bounded scope registration, recovery tickets, candidate validation, publication, clock checks, and owner-drop revocation. |
| Scope admission | [`src/gate/mod.rs`](src/gate/mod.rs) | Consumer scope, short-lived admissions, opaque stamps, atomic revoke, expiry, and final-dispatch validation. |
| Unit and integration tests | [`src/gate/tests.rs`](src/gate/tests.rs), [`tests/gate/admission.rs`](tests/gate/admission.rs) | Exercise ownership binding, freshness, monotonic evidence, permissions, expiry, stale epochs, panic behavior, and revoke/admit races. |

## Related References

- [Runtime readiness and startup](../../docs_v1/operations-and-compatibility/startup-and-readiness.md)
- [Runtime isolation and recovery](../of_runtime/README.md)
- [Persistence and recovery](../of_persist/README.md)
- [Execution order lifecycle](../of_execution/README.md)
