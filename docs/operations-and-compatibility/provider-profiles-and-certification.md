# Provider Profiles and Certification Evidence

Provider support has several different meanings. A decoder may understand a
declared message set, a profile may pass local fixture checks, and a provider
may still require its own certification before production access. Treat those
as separate claims. A profile name or a passing metadata report does not
establish that a venue has approved an integration.

This page explains how to read Orderflow's profile declarations and evidence,
and how to judge whether the available evidence is sufficient for a particular
deployment.

## The evidence path

The stages below describe increasingly strong evidence. They do not happen
automatically, and completing one stage does not grant approval for the next.

```mermaid
flowchart LR
    A[Profile declaration] --> B[Build includes required feature]
    B --> C[Specification and schema pinned]
    C --> D[Deterministic fixture or replay checks]
    D --> E[Profile conformance evidence]
    E --> F[Measured workload evidence]
    F --> G[Provider certification and deployment observation]
```

The declaration in [`AdapterProtocolProfileDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L23)
identifies an exact provider, protocol, transport, and schema combination.
[`AdapterProfileDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L46)
describes a broader provider profile. Neither type constructs a connection or
proves that the implementation matches a live venue. The `compiled` field
([exact profile](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L33),
[provider profile](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L58)) says
whether a Cargo feature is present in this build; it is not a runtime
connectivity check.

## What each evidence category supports

[`AdapterEvidenceKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L14)
defines the evidence categories attached to profile metadata. An
[`AdapterEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L29)
contains a category, a reference, and a short summary. These references are
descriptive pointers; the profile registry does not fetch, hash, or independently
validate their contents.

| Evidence | What it can support | What it does not establish by itself |
| --- | --- | --- |
| Specification | Which protocol or schema revision the implementation targets | Correct decoding of every message or an active provider approval |
| Fixture or replay | Deterministic behavior for the recorded input and covered cases | Behavior for untested messages, real network conditions, or venue-origin data |
| Conformance | Results from a defined set of protocol checks | Provider certification unless the result is issued or accepted by that provider |
| Benchmark | Resource or latency measurements for a stated workload and environment | Capacity or latency under a different host, network, build, or production load |
| Production observation | Behavior observed by the deploying operator in a stated environment | General behavior across accounts, venues, sessions, or future versions |

An evidence record is useful only when its scope is clear. Preserve the exact
profile ID, source revision, build features, schema/specification revision,
fixture or capture identity, test or benchmark command, environment, result,
and known exclusions alongside the reference. Do not put credentials,
entitlement tokens, or licensed raw market data in public evidence bundles.

## Reading a conformance report

[`adapter_protocol_profile_conformance_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L169)
looks up an exact profile ID and audits its declared metadata against a target
quality. [`adapter_protocol_profile_quality_requirements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L122)
provides the requirements for that target, and
[`evaluate_adapter_protocol_profile_conformance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L142)
evaluates a supplied descriptor. The returned
[`AdapterProtocolProfileConformanceReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L56)
lists checked requirements and failures;
[`passed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L73)
means only that none of those metadata checks failed.

The audit checks advertised quality, build availability, and whether evidence
categories are present for the requested level. It does not execute fixtures,
inspect artifact contents, run a benchmark, contact a venue, or authenticate a
certification document. The report is therefore a useful completeness check
for profile metadata, not a live-readiness decision.

## Current exact-profile evidence

The exact-profile registry currently declares two Nasdaq TotalView-ITCH 5.0
transports and one CME MDP 3.0 channel-310 profile. Their evidence bundles
record local schema and implementation inputs, deterministic synthetic
fixtures, scenarios, and limits:

| Profile | Current local evidence | Remaining boundary |
| --- | --- | --- |
| `nasdaq-totalview-itch5-soupbintcp` | [SoupBinTCP evidence bundle](profile-evidence/nasdaq-totalview-itch5-soupbintcp.md) | Local tests and fixtures do not constitute Nasdaq certification or deployment acceptance. |
| `nasdaq-totalview-itch5-moldupd64` | [MoldUDP64 evidence bundle](profile-evidence/nasdaq-totalview-itch5-moldupd64.md) | Local tests and fixtures do not constitute Nasdaq certification or deployment acceptance. |
| `cme-mdp3-channel310-mbp-template46` | [CME evidence bundle](profile-evidence/cme-mdp3-channel310-mbp-template46.md) | Independent schema-13 capture evidence, venue certification, and deployment-specific measurements remain separate gates. |

These are local engineering evidence bundles. Their hashes identify pinned
inputs; a hash does not prove that a capture originated from a venue or that a
provider approved the implementation. For the CME profile, the bundle
explicitly records that authorized independent packet evidence remains
unavailable and that the bundle is not CME AutoCert+ certification.

The broader provider registry also includes mock, Rithmic, CQG, and Binance
profiles. Their quality labels and attached evidence are documented in
[Provider Adapter Profiles](../api-reference/provider-adapter-profiles.md).
For example, the registry labels the CQG provider profile `Functional`, but
its evidence list is empty and its descriptor says provider certification is
not bundled. A maturity label must be read with the profile's limitations and
evidence, not on its own.

## Before relying on a profile

For an integration or deployment decision, check the following against the
specific venue account and environment:

1. **Select the exact profile.** Confirm provider, protocol, transport,
   schema version, channel or product, and stable profile ID. Similar profile
   names may imply different sequence scopes or recovery behavior.
2. **Check the declared contract.** Review supported message types, unknown
   message policy, sequence domain, timestamp unit, fixed-point scales, replay
   and snapshot-recovery declarations, and every listed limitation. These
   fields are linked from the [exact profile reference](../api-reference/adapter-wire-profiles.md).
3. **Confirm this binary.** Verify that the required feature is compiled and
   that the selected implementation is the one actually configured. A
   descriptor lookup does not connect or choose a transport for the host.
4. **Inspect the evidence itself.** Open each referenced specification,
   fixture, conformance result, and benchmark. Confirm revision, provenance,
   coverage, and reproducibility instead of relying only on the category name.
5. **Exercise recovery and failure paths.** Validate gaps, duplicates,
   disconnects, stale baselines, malformed messages, overload, restart, and
   any provider-specific snapshot or retransmission workflow that the
   deployment depends on.
6. **Meet provider requirements.** Complete the provider's required test
   environment, account permissions, certification process, and written
   approval where applicable. Keep the provider-issued result distinct from
   Orderflow's local test evidence.
7. **Measure the deployment.** Run with the intended host, network, event rate,
   redundancy, and operational limits. Record the exact build and conditions;
   the local [performance harness documentation](deployment-capacity-and-performance.md)
   describes what its measurements include and exclude.
8. **Gate live use with host policy.** Decide which evidence is required
   before connecting, admitting events, publishing readiness, or enabling
   downstream trading. Orderflow's metadata audit does not make that decision
   for the application.

## See also

- [Provider Adapter Profiles](../api-reference/provider-adapter-profiles.md)
- [Exact Adapter Wire Profiles](../api-reference/adapter-wire-profiles.md)
- [Startup and Readiness](startup-and-readiness.md)
- [Persistence and Recovery](persistence-and-recovery.md)
- [Profile evidence bundle index](profile-evidence/README.md)
- [Provider recovery drivers](../api-reference/runtime-provider-recovery.md)
