# Exact Adapter Wire Profiles

An [`AdapterProtocolProfileDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L23)
describes one exact provider, protocol, transport, and schema combination.
It is control-plane metadata: it does not create an adapter, connect to a
venue, validate external evidence, or certify production behavior. The
provider-level [`AdapterDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L97)
and [`AdapterProfileDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L46)
describe the broader factory/provider surfaces; exact wire profiles remain a
separate registry so adding transport or protocol variants does not add cases
to the legacy [`ProviderKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L10)
enum.

## Profiles currently declared

[`adapter_protocol_profile_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L207)
returns all declared profiles, including those disabled by the build feature.
The current static registry contains:

| Stable profile ID | Protocol and transport | Feature / sequence scope | Declared limits |
| --- | --- | --- | --- |
| `nasdaq-totalview-itch5-soupbintcp` | Nasdaq TotalView-ITCH 5.0 over SoupBinTCP 3.0 / host-owned TCP or TLS | `nasdaq_itch`; message sequence | Experimental; supports message types `S R H Y L V W K A F E C X D U P Q B I`; nanosecond timestamps and four wire price decimal places. |
| `nasdaq-totalview-itch5-moldupd64` | Nasdaq TotalView-ITCH 5.0 over MoldUDP64 1.00 / host-owned UDP multicast | `nasdaq_itch`; packet sequence | Experimental; same ITCH message set, timestamp unit, and price precision as the SoupBinTCP profile. |
| `cme-mdp3-channel310-mbp-template46` | CME MDP 3.0 SBE, channel 310, MBP template 46 / host-owned redundant Feed A/B multicast | No optional Cargo feature; packet sequence | Experimental; message type `46`; nanosecond timestamps; no fixed price or size precision declared. |

The registry records [`supports_snapshot_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L55)
and [`supports_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L57)
as `false` for all three exact profiles. This is what the profile registry
currently claims about these compositions; it does not make a statement about
every separately available transport, capture, replay, or provider-specific
recovery component.

## Descriptor contract

The descriptor is `#[non_exhaustive]`. Consumers should read it through the
registry and tolerate future fields. Its public fields are:

| Field | Meaning |
| --- | --- |
| [`profile_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L25) | Stable exact-profile key for configuration and diagnostics. |
| [`provider_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L27) and [`display_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L29) | Stable provider key and human-readable profile title. |
| [`feature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L31) and [`compiled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L33) | Cargo feature needed to compile the profile, if any, and whether this build includes it. |
| [`protocol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L35), [`transport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L37), [`specification_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L39) | Encoding, transport/session stack, and exact reference revision. |
| [`quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L41) | Conservative [`AdapterQualityLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L36) label, not a test result. |
| [`supported_message_types`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L43) and [`unknown_message_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L45) | Declared identifiers and policy for a framed identifier outside that set. |
| [`sequence_domain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L47) and [`wire_timestamp_unit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L49) | Primary sequence scope and source timestamp unit, when defined. |
| [`wire_price_decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L51) and [`wire_size_decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L53) | Fixed wire precision only when established by the profile; `None` means the profile does not declare a fixed scale. |
| [`supports_snapshot_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L55) and [`supports_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L57) | Whether this exact composition advertises an invocable snapshot/retransmission path and deterministic profile-specific replay. |
| [`evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L59) and [`limitations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L61) | Non-secret supporting references and operator-visible boundaries. |

[`UnknownMessagePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L13)
can [`Reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L15),
[`Skip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L17), or
[`Preserve`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L19)
an unrecognized framed message. The setting is metadata until a decoder or
session explicitly applies it; it does not alter protocol behavior by itself.

[`AdapterProtocolProfileDescriptor::supports_message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L66)
checks exact string membership in the declared list.
[`has_evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L71)
searches for an evidence category;
[`evidence_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L76)
returns the number of attached references; and
[`meets_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L81)
uses the maturity ordering from `AdapterQualityLevel`. None of these methods
opens a referenced URL or evaluates the artifact's contents.

## Looking up profiles

[`compiled_adapter_protocol_profile_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L212)
returns an owned `Vec` containing clones for profiles whose `compiled` flag is
true. Its allocation is suitable for configuration and diagnostics, not a
per-message path. [`describe_adapter_protocol_profile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs#L221)
looks up an exact, case-sensitive `profile_id` and returns an owned clone or
`None`. The all-profiles function returns a borrowed static slice and does not
allocate.

The protocol/profile registry is not a factory. In particular, it does not
construct Nasdaq or CME transports. Use the direct venue APIs and host-owned
transport described in the [provider guides](../guides/add-a-market-data-adapter.md)
and the [MoldUDP64/SoupBinTCP reference](moldupd64-and-soupbintcp.md).

## Evidence records and maturity checks

[`AdapterEvidenceKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L14)
categorizes evidence as [`Specification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L16),
[`FixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L18),
[`Conformance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L20),
[`Benchmark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L22), or
[`ProductionObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L24).
Each [`AdapterEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L29)
contains a [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L31),
stable [`reference`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L33),
and [`summary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L35).
References may identify URLs, local artifacts, or test names. They are not
fetched or cryptographically checked by the conformance evaluator.

[`AdapterProtocolProfileConformanceRequirement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L13)
lists the conditions used by the maturity audit:
[`AdvertisedQuality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L15),
[`Compiled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L17),
[`SpecificationEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L19),
[`FixtureReplayEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L21),
[`ConformanceEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L23),
[`BenchmarkEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L25),
and [`ProductionEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L27).
The quality-specific sets are intentionally cumulative in practice:

| Target quality | Requirements checked |
| --- | --- |
| Experimental or Scaffold | Advertised quality, compiled, specification evidence. |
| Simulation | Above, plus fixture/replay evidence. |
| SimulatedCertified | Above, plus conformance evidence. |
| Functional or PaperTrading | Advertised quality, compiled, specification, fixture/replay, and conformance evidence. |
| ProductionCandidate or Certified | Functional set plus benchmark evidence. |
| ProductionObserved | Production-candidate set plus production-observation evidence. |

[`adapter_protocol_profile_quality_requirements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L122)
returns the selected static requirement slice.
[`evaluate_adapter_protocol_profile_conformance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L142)
checks a supplied descriptor and records each failed requirement.
[`adapter_protocol_profile_conformance_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L169)
performs the same audit by exact profile ID and returns `None` for an unknown
ID. The report's [`profile_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L58),
[`provider_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L60),
[`advertised_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L62),
[`target_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L64),
[`checked_requirements`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L66),
and [`failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L68)
show what the metadata audit evaluated. Each
[`AdapterProtocolProfileConformanceFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L47)
contains the failed [`requirement`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L49)
and stable [`message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L51).
[`passed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L73)
is true only when `failures` is empty.

This report is an audit of declared metadata and evidence categories. It does
not run fixtures, benchmark, contact a venue, verify certification documents,
or establish that a system is ready to admit live traffic.

## Copyable lookup and audit workflow

```rust
use of_adapters::{
    adapter_protocol_profile_conformance_report,
    describe_adapter_protocol_profile,
    AdapterQualityLevel,
};

fn inspect_cme_profile() {
    let id = "cme-mdp3-channel310-mbp-template46";
    if let Some(profile) = describe_adapter_protocol_profile(id) {
        println!("{}: {:?}", profile.display_name, profile.quality);
    }
    if let Some(report) = adapter_protocol_profile_conformance_report(
        id,
        AdapterQualityLevel::Experimental,
    ) {
        println!("metadata requirements passed: {}", report.passed());
    }
}
```

Use the result to guide configuration review and evidence collection. Apply
separate operational gates before connecting a provider or publishing
readiness.

## See also

- [Adapter Configuration and Discovery](adapter-configuration-and-discovery.md)
- [Adapter Timestamp and Fixed-Point Normalization](adapter-normalization.md)
- [Sequence Tracking and Snapshot Recovery](sequence-and-snapshot-recovery.md)
- [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md)
