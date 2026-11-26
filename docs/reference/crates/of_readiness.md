# `of_readiness` Reference

> Generated from `crates/of_readiness/Cargo.toml`, `rust-surface.md`, and `rust-values.md`.

**Version:** `0.5.0`<br>
**Description:** Scoped readiness admission contracts shared by Orderflow consumers<br>
**Source:** [`crates/of_readiness/src`](https://github.com/gregorian-09/orderflow/tree/main/crates/of_readiness/src)<br>
**Generated Rustdoc:** [open `of_readiness` Rustdoc](https://docs.rs/of_readiness/0.5.0/of_readiness/)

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
| `struct` | `ReadinessRecoveryTicket` | Recovery ticket bound to one closed scope epoch and its controller | [`crates/of_readiness/src/gate/authority.rs:6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L6) | `present` |
| `struct` | `ReadinessPublication` | Validated candidate; preparation does not permit consumer side effects | [`crates/of_readiness/src/gate/authority.rs:12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L12) | `present` |
| `struct` | `ReadinessAuthority` | Trusted control-plane owner of a bounded set of consumer scopes | [`crates/of_readiness/src/gate/authority.rs:18`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L18) | `present` |
| `fn` | `new` | Reserves a positive scope bound and installs a clock without opening admission | [`crates/of_readiness/src/gate/authority.rs:30`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L30) | `present` |
| `fn` | `add_scope` | Registers one immutable scope, initially closed | [`crates/of_readiness/src/gate/authority.rs:53`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L53) | `present` |
| `fn` | `begin_recovery` | Revokes admission and returns the exact fresh closed recovery epoch | [`crates/of_readiness/src/gate/authority.rs:94`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L94) | `present` |
| `fn` | `prepare` | Validates trusted-host evidence without opening the scope | [`crates/of_readiness/src/gate/authority.rs:110`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L110) | `present` |
| `fn` | `publish` | Publishes only when owner, scope, epoch, profile and freshness still match | [`crates/of_readiness/src/gate/authority.rs:167`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L167) | `present` |
| `enum` | `ReadinessError` | Admission failure; errors never authorize consumer side effects | [`crates/of_readiness/src/gate/contracts.rs:11`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L11) | `present` |
| `struct` | `ReadinessScopeDefinition` | Exact immutable source/partition/venue/instrument/profile binding | [`crates/of_readiness/src/gate/contracts.rs:46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L46) | `present` |
| `fn` | `new` | Validates five nonempty ASCII components without whitespace or controls | [`crates/of_readiness/src/gate/contracts.rs:58`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L58) | `present` |
| `fn` | `source` | Returns the configured source identity | [`crates/of_readiness/src/gate/contracts.rs:80`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L80) | `present` |
| `fn` | `partition` | Returns the configured partition identity | [`crates/of_readiness/src/gate/contracts.rs:84`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L84) | `present` |
| `fn` | `venue` | Returns the canonical venue identity | [`crates/of_readiness/src/gate/contracts.rs:88`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L88) | `present` |
| `fn` | `instrument` | Returns the canonical instrument identity | [`crates/of_readiness/src/gate/contracts.rs:92`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L92) | `present` |
| `fn` | `profile` | Returns the expected pinned profile identity | [`crates/of_readiness/src/gate/contracts.rs:96`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L96) | `present` |
| `enum` | `ReadinessAction` | Consumer permission evaluated independently of metadata completeness | [`crates/of_readiness/src/gate/contracts.rs:104`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L104) | `present` |
| `struct` | `ReadinessEvidence` | Trusted host attestation bound to one scope and its current recovery epoch | [`crates/of_readiness/src/gate/contracts.rs:115`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L115) | `present` |
| `fn` | `new` | Attests metadata and permissions after `begin_recovery` for a closed epoch | [`crates/of_readiness/src/gate/contracts.rs:135`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L135) | `present` |
| `struct` | `ReadinessScope` | Cloneable consumer handle; it may revoke admission but cannot publish readiness | [`crates/of_readiness/src/gate/mod.rs:39`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L39) | `present` |
| `struct` | `ReadinessStamp` | Immutable owner/scope/epoch stamp for signal provenance or queued dispatch | [`crates/of_readiness/src/gate/mod.rs:54`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L54) | `present` |
| `struct` | `ReadinessAdmission` | Short-lived admission; a panic while held revokes subsequent consumers | [`crates/of_readiness/src/gate/mod.rs:79`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L79) | `present` |
| `fn` | `stamp` | Copies this admission's owner, scope and epoch for downstream validation | [`crates/of_readiness/src/gate/mod.rs:85`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L85) | `present` |
| `fn` | `definition` | Borrows the exact immutable source/profile binding | [`crates/of_readiness/src/gate/mod.rs:106`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L106) | `present` |
| `fn` | `revoke` | Immediately revokes new admissions, old queued stamps and publication plans | [`crates/of_readiness/src/gate/mod.rs:113`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L113) | `present` |
| `fn` | `admit` | Acquires permission under consistently sampled metadata and recovery epoch | [`crates/of_readiness/src/gate/mod.rs:141`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L141) | `present` |
| `fn` | `admit_stamp` | Revalidates an intent stamp at final dispatch, including after queue residence | [`crates/of_readiness/src/gate/mod.rs:181`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L181) | `present` |

## Constants, Aliases, Fields, and Variants

| Kind | Owner | Name | Declared type/value | Source |
| --- | --- | --- | --- | --- |
| `variant` | `ReadinessError` | `InvalidConfiguration` | `InvalidConfiguration` | [`crates/of_readiness/src/gate/contracts.rs:13`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L13) |
| `variant` | `ReadinessError` | `Capacity` | `Capacity` | [`crates/of_readiness/src/gate/contracts.rs:15`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L15) |
| `variant` | `ReadinessError` | `AllocationFailed` | `AllocationFailed` | [`crates/of_readiness/src/gate/contracts.rs:17`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L17) |
| `variant` | `ReadinessError` | `ForeignScope` | `ForeignScope` | [`crates/of_readiness/src/gate/contracts.rs:19`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L19) |
| `variant` | `ReadinessError` | `NotReady` | `NotReady` | [`crates/of_readiness/src/gate/contracts.rs:21`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L21) |
| `variant` | `ReadinessError` | `Expired` | `Expired` | [`crates/of_readiness/src/gate/contracts.rs:23`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L23) |
| `variant` | `ReadinessError` | `PermissionDenied` | `PermissionDenied` | [`crates/of_readiness/src/gate/contracts.rs:25`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L25) |
| `variant` | `ReadinessError` | `ProfileMismatch` | `ProfileMismatch` | [`crates/of_readiness/src/gate/contracts.rs:27`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L27) |
| `variant` | `ReadinessError` | `EvidenceRegression` | `EvidenceRegression` | [`crates/of_readiness/src/gate/contracts.rs:29`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L29) |
| `variant` | `ReadinessError` | `Obsolete` | `Obsolete` | [`crates/of_readiness/src/gate/contracts.rs:31`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L31) |
| `variant` | `ReadinessError` | `Poisoned` | `Poisoned` | [`crates/of_readiness/src/gate/contracts.rs:33`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L33) |
| `variant` | `ReadinessError` | `EpochExhausted` | `EpochExhausted` | [`crates/of_readiness/src/gate/contracts.rs:35`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L35) |
| `variant` | `ReadinessAction` | `Signal` | `Signal` | [`crates/of_readiness/src/gate/contracts.rs:106`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L106) |
| `variant` | `ReadinessAction` | `Order` | `Order` | [`crates/of_readiness/src/gate/contracts.rs:108`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L108) |

## Audit Requirements

The semantic review for this crate must additionally document every
public item's purpose, invariants, defaults, errors, ownership,
thread-safety, allocation/blocking behavior, persistence implications,
feature availability, introduction version, and tested usage.

- [Rust public surface audit](../rust-surface.md)
- [Rust values and layout audit](../rust-values.md)
- [Package and feature matrix](../package-matrix.md)
