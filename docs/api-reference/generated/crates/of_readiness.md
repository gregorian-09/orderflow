# `of_readiness` Reference

> Generated from `crates/of_readiness/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.1.0`<br>
**Description:** Scoped readiness admission contracts shared by Orderflow consumers<br>
**Source:** [`crates/of_readiness/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_readiness/src)<br>
**Generated Rustdoc:** [open `of_readiness` Rustdoc](https://docs.rs/of_readiness/0.1.0/of_readiness/)

This page is the crate-level index. The source links and generated
Rustdoc are authoritative for exact signatures, conditional compilation,
multiline declarations, and implementation-specific detail.

## Features

- No crate-defined features.

## Local Dependencies

- No local workspace dependencies.

## Public Declaration Index

| Kind | Name | Summary | Source | Docs marker |
| --- | --- | --- | --- | --- |
| `struct` | `ReadinessRecoveryTicket` | Recovery ticket bound to one closed scope epoch and its controller | [`crates/of_readiness/src/gate/authority.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L12) | `present` |
| `struct` | `ReadinessPublication` | Validated candidate; preparation does not permit consumer side effects | [`crates/of_readiness/src/gate/authority.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L18) | `present` |
| `struct` | `ReadinessAuthority` | Trusted control-plane owner of a bounded set of consumer scopes | [`crates/of_readiness/src/gate/authority.rs:24`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L24) | `present` |
| `fn` | `new` | Reserves a positive scope bound and installs a clock without opening admission | [`crates/of_readiness/src/gate/authority.rs:36`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L36) | `present` |
| `fn` | `add_scope` | Registers one immutable scope, initially closed | [`crates/of_readiness/src/gate/authority.rs:59`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L59) | `present` |
| `fn` | `begin_recovery` | Revokes admission and returns the exact fresh closed recovery epoch | [`crates/of_readiness/src/gate/authority.rs:100`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L100) | `present` |
| `fn` | `prepare` | Validates trusted-host evidence without opening the scope | [`crates/of_readiness/src/gate/authority.rs:116`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L116) | `present` |
| `fn` | `publish` | Publishes only when owner, scope, epoch, profile and freshness still match | [`crates/of_readiness/src/gate/authority.rs:173`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L173) | `present` |
| `enum` | `ReadinessError` | Admission failure; errors never authorize consumer side effects | [`crates/of_readiness/src/gate/contracts.rs:17`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L17) | `present` |
| `struct` | `ReadinessScopeDefinition` | Exact immutable source/partition/venue/instrument/profile binding | [`crates/of_readiness/src/gate/contracts.rs:52`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L52) | `present` |
| `fn` | `new` | Validates five nonempty ASCII components without whitespace or controls | [`crates/of_readiness/src/gate/contracts.rs:64`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L64) | `present` |
| `fn` | `source` | Returns the configured source identity | [`crates/of_readiness/src/gate/contracts.rs:86`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L86) | `present` |
| `fn` | `partition` | Returns the configured partition identity | [`crates/of_readiness/src/gate/contracts.rs:90`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L90) | `present` |
| `fn` | `venue` | Returns the canonical venue identity | [`crates/of_readiness/src/gate/contracts.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L94) | `present` |
| `fn` | `instrument` | Returns the canonical instrument identity | [`crates/of_readiness/src/gate/contracts.rs:98`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L98) | `present` |
| `fn` | `profile` | Returns the expected pinned profile identity | [`crates/of_readiness/src/gate/contracts.rs:102`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L102) | `present` |
| `enum` | `ReadinessAction` | Consumer permission evaluated independently of metadata completeness | [`crates/of_readiness/src/gate/contracts.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L110) | `present` |
| `struct` | `ReadinessEvidence` | Trusted host attestation bound to one scope and its current recovery epoch | [`crates/of_readiness/src/gate/contracts.rs:121`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L121) | `present` |
| `fn` | `new` | Attests metadata and permissions after `begin_recovery` for a closed epoch | [`crates/of_readiness/src/gate/contracts.rs:141`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L141) | `present` |
| `struct` | `ReadinessScope` | Cloneable consumer handle; it may revoke admission but cannot publish readiness | [`crates/of_readiness/src/gate/mod.rs:45`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L45) | `present` |
| `struct` | `ReadinessStamp` | Immutable owner/scope/epoch stamp for signal provenance or queued dispatch | [`crates/of_readiness/src/gate/mod.rs:60`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60) | `present` |
| `struct` | `ReadinessAdmission` | Short-lived admission; a panic while held revokes subsequent consumers | [`crates/of_readiness/src/gate/mod.rs:85`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L85) | `present` |
| `fn` | `stamp` | Copies this admission's owner, scope and epoch for downstream validation | [`crates/of_readiness/src/gate/mod.rs:91`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L91) | `present` |
| `fn` | `definition` | Borrows the exact immutable source/profile binding | [`crates/of_readiness/src/gate/mod.rs:112`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L112) | `present` |
| `fn` | `revoke` | Immediately revokes new admissions, old queued stamps and publication plans | [`crates/of_readiness/src/gate/mod.rs:119`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L119) | `present` |
| `fn` | `admit` | Acquires permission under consistently sampled metadata and recovery epoch | [`crates/of_readiness/src/gate/mod.rs:147`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L147) | `present` |
| `fn` | `admit_stamp` | Revalidates an intent stamp at final dispatch, including after queue residence | [`crates/of_readiness/src/gate/mod.rs:187`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L187) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `variant` | `ReadinessError` | `InvalidConfiguration` | `InvalidConfiguration` | [`crates/of_readiness/src/gate/contracts.rs:19`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L19) |
| `variant` | `ReadinessError` | `Capacity` | `Capacity` | [`crates/of_readiness/src/gate/contracts.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L21) |
| `variant` | `ReadinessError` | `AllocationFailed` | `AllocationFailed` | [`crates/of_readiness/src/gate/contracts.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L23) |
| `variant` | `ReadinessError` | `ForeignScope` | `ForeignScope` | [`crates/of_readiness/src/gate/contracts.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L25) |
| `variant` | `ReadinessError` | `NotReady` | `NotReady` | [`crates/of_readiness/src/gate/contracts.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L27) |
| `variant` | `ReadinessError` | `Expired` | `Expired` | [`crates/of_readiness/src/gate/contracts.rs:29`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L29) |
| `variant` | `ReadinessError` | `PermissionDenied` | `PermissionDenied` | [`crates/of_readiness/src/gate/contracts.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L31) |
| `variant` | `ReadinessError` | `ProfileMismatch` | `ProfileMismatch` | [`crates/of_readiness/src/gate/contracts.rs:33`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L33) |
| `variant` | `ReadinessError` | `EvidenceRegression` | `EvidenceRegression` | [`crates/of_readiness/src/gate/contracts.rs:35`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L35) |
| `variant` | `ReadinessError` | `Obsolete` | `Obsolete` | [`crates/of_readiness/src/gate/contracts.rs:37`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L37) |
| `variant` | `ReadinessError` | `Poisoned` | `Poisoned` | [`crates/of_readiness/src/gate/contracts.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L39) |
| `variant` | `ReadinessError` | `EpochExhausted` | `EpochExhausted` | [`crates/of_readiness/src/gate/contracts.rs:41`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L41) |
| `variant` | `ReadinessAction` | `Signal` | `Signal` | [`crates/of_readiness/src/gate/contracts.rs:112`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L112) |
| `variant` | `ReadinessAction` | `Order` | `Order` | [`crates/of_readiness/src/gate/contracts.rs:114`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L114) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
