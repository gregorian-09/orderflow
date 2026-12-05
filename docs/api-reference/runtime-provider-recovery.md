# Runtime provider recovery drivers

The runtime offers optional owned drivers that connect a provider-specific
recovery service to the scoped native state and the separate readiness
authority. The driver coordinates source recovery, native reconstruction,
sequence coverage, metadata/permission checks, and readiness publication. The
host still owns credentials, deployment identity, durable storage, policy
attestation, and the decision to act on published signals. A ready transport
alone never means a consumer is ready.

All three drivers are built on
[`IsolatedRuntime`](runtime-isolation.md) scopes and the distinct
[`ReadinessScope`](readiness-admission.md) authority. Their constructors named
`new_resetting_*` intentionally establish an explicit history-loss boundary:
snapshot replacement discards previous accumulated trade analytics. Use them
only when that reset behavior is acceptable to the application.

## Binance REST snapshot and stream recovery

The `binance-recovery` runtime feature exposes
[`BinanceRecoveryDriver`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/mod.rs#L43).
[`new_resetting_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/mod.rs#L63)
binds the Binance snapshot service to isolated instrument scopes and a
readiness authority. Supply host-attested
[`BinanceRecoveryMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L14)
through [`set_metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/mod.rs#L151).
Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L28)
constructor requires a bounded profile and nonzero metadata generation,
revision, and expiry; its `signals` and `orders` permissions are independent.
The value records a host claim and does not authenticate the source or the
metadata signer.

Drive bounded progress with
[`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/polling.rs#L32).
It coordinates snapshot-service progress, native queue draining, and scope
publication; one bad scope is reported without allowing readiness to leak to
its peers. The fixed-size
[`BinanceRecoveryPollReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L92)
counts [`observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L94),
[`applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L96),
snapshot [`resets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L98),
discarded [`discarded_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L100),
[`published`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L104),
and [`failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L106).
Inspect the owned adapter using
[`adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/mod.rs#L174)
and per-scope [`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/mod.rs#L178).
[`restart_scope`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/polling.rs#L160)
restarts an individual scope's recovery after explicit host intervention;
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/mod.rs#L188)
terminates the driver and closes its owned source service.

Failures are returned as
[`BinanceRuntimeRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L60):
configuration, provider source failure, native isolation/reconstruction,
readiness authority/metadata, or callback panic. The callback-panic case keeps
consumer admission closed. Rebuild the driver or follow the appropriate
scope-recovery flow after a terminal source failure; do not blindly retry a
poll call that may have consumed provider input.

## CME MDP recovery

The `cme-recovery` feature exposes
[`CmeMdpRecoveryDriver<CAPACITY, SYMBOL_CAPACITY>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L34),
a fixed-capacity owner around the CME MDP runtime adapter and isolated scopes.
[`new_resetting_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L56)
sets up native scope bindings. Attach trusted
[`CmeRecoveryMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L17)
with [`set_metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L168);
its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L31)
requires nonzero baseline generation, metadata revision, and deadline plus a
bounded profile. Those values attest host policy but do not verify CME
entitlements or instrument-definition provenance.

The host forwards source inputs using
[`on_datagram`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L202)
and definition messages using
[`apply_definition_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L227).
On a known source loss, call
[`mark_source_lost`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L246)
to close affected readiness and scope state; after provider recovery,
[`restart_after_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L267)
starts the new source generation. [`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L326)
advances the bounded bridge/native pipeline and publishes readiness only after
the source baseline, native coverage, and current metadata checks pass.

[`CmeRecoveryPollReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L95)
exposes [`observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L97),
[`applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L99),
discarded analytics trades at snapshot reset
([`discarded_analytics_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L101)),
[`published`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L103),
and [`failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L105).
Use [`adapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L414)
for source diagnostics and
[`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs#L419)
for per-scope errors. Error categories are defined by
[`CmeRuntimeRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/contracts.rs#L63):
configuration, source, native, readiness, and callback panic.

## Nasdaq ITCH recovery

The `nasdaq-recovery` feature exposes
[`NasdaqRecoveryDriver<C>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L55),
which coordinates an ITCH adapter, owned instrument metadata, native isolated
scopes, and readiness publication. Its constructor
[`new_resetting_at_snapshots`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L78)
requires a trade classifier and resets analytics at accepted snapshot
boundaries. Grant host-owned profile permissions with
[`NasdaqRecoveryPermissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L13)
using [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L26),
then install them with
[`set_permissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L167).
The permission deadline is interpreted in the readiness clock epoch. This
object does not prove entitlement or authenticate the upstream metadata.

Advance source/native work with
[`poll_at`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/polling.rs#L30),
passing the current readiness time explicitly. The
[`NasdaqRecoveryPollReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L88)
counts [`observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L90),
[`applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L92),
[`resets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L94),
discarded analytics ([`discarded_analytics_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L96)),
[`published`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L98),
and [`failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L100).
Inspect the adapter, current owned
[`metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L191),
and a scope's [`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L195).
[`restart_resetting_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L219)
is an explicit generation restart with a documented analytics reset boundary;
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/mod.rs#L203)
terminates the owned source.

[`NasdaqRuntimeRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L54)
distinguishes configuration/source failures, stale or incomplete
[`Metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/contracts.rs#L60),
native recovery, readiness, and callback panic. A callback panic keeps
publication closed. Metadata invalidation is an explicit part of recovery;
reusing previously accepted permission does not restore a stale metadata
generation.

## Shared operating rules

For Nasdaq metadata refresh, [`replace_metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/nasdaq_recovery/metadata.rs#L20)
replaces the symbol's staged metadata set as one recovery operation. The host
must provide a complete generation-consistent candidate; partial metadata should
not be presented as a successful replacement, and completion does not by itself
open consumer admission.

1. The host establishes provider credentials, source identity, and trusted
   metadata/permissions before opening consumer admission.
2. The driver obtains provider-specific baseline/sequence evidence and applies
   only covered records to native state.
3. The driver publishes exact-scope readiness after freshness, metadata, and
   native-state checks succeed.
4. Consumers must still read through the readiness-aware signal path; the
   runtime driver does not submit orders.

These owners make recovery state explicit, but they do not make an upstream
source certified. Preserve provider evidence and use the related provider
reference for protocol semantics: [Binance](binance-spot.md), [CME MDP](cme-mdp.md),
and [Nasdaq ITCH](nasdaq-itch.md).

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`BinanceRecoveryPollReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L92)

| Field | Meaning |
| --- | --- |
| [`discarded_analytics_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/binance_recovery/contracts.rs#L102) | Previously accumulated trades discarded by snapshot resets in this turn. |
