# Provider Adapter Profiles

[`AdapterProfileDescriptor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L46)
records the broad protocol and maturity declaration for each provider already
represented by [`ProviderKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L10).
It complements the provider capability descriptor in
[Adapter Configuration and Discovery](adapter-configuration-and-discovery.md).
For exact transport/schema combinations such as Nasdaq over SoupBinTCP versus
MoldUDP64, use the separate [Exact Adapter Wire Profiles](adapter-wire-profiles.md)
registry.

## Provider profiles declared today

[`adapter_profile_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L236)
returns all four static entries. [`compiled_adapter_profile_descriptors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L241)
allocates and returns owned clones whose `compiled` field is true.
[`describe_adapter_profile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L250)
does an exact, case-sensitive lookup by the stable profile ID.

| Profile ID | Provider, protocol, transport | Quality / feature | Declared boundaries |
| --- | --- | --- | --- |
| `mock-normalized-events` | Mock normalized Orderflow events / in-memory | Simulation / always compiled | `book`, `trade`; no wire sequence or scale; replay supported; no venue connection. |
| `rithmic-json-bridge` | Rithmic provider JSON bridge / WebSocket TLS | Scaffold / `rithmic` | `heartbeat`, `subscribed`, `error`, `book`, `trade`; channel sequence; nanosecond timestamps; no declared replay or snapshot recovery. |
| `cqg-webapi-protobuf` | CQG WebAPI protobuf / WebSocket TLS | Functional / `cqg` | `heartbeat`, `subscription_ack`, `book`, `trade`; channel sequence; nanosecond timestamps; no declared replay or snapshot recovery. |
| `binance-json-websocket-market` | Binance JSON market streams / WebSocket TLS | Scaffold / `binance` | `result`, `error`, `aggTrade`, `depthUpdate`; instrument sequence; millisecond timestamps; six price and three size decimal places; replay declared, snapshot recovery not declared. |

These are the values currently stored in the registry, not a runtime probe.
The `compiled` bit follows the Cargo feature configuration. In particular,
`Functional` is a maturity label, not a statement that CQG provider
certification evidence is bundled; the CQG profile currently has no evidence
entries and notes that certification and recovery remain provider/session
responsibilities.

## Descriptor fields

The descriptor is `#[non_exhaustive]`. Its fields declare:

| Field | Meaning |
| --- | --- |
| [`profile_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L48) | Stable key for configuration and diagnostics. |
| [`provider`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L50), [`provider_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L52), [`display_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L54) | Existing provider enum value, stable string ID, and human-readable name. |
| [`feature`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L56), [`compiled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L58) | Optional feature name and whether the current binary includes it. |
| [`protocol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L60), [`transport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L62), [`specification_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L64) | Protocol family, transport/session stack, and selected contract revision. |
| [`quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L66) | Declared [`AdapterQualityLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L36), ordered for comparison by [`rank`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L74) and [`meets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L89). |
| [`supported_message_types`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L68) and [`unknown_message_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L70) | Declared message identifiers and policy for unknown framed identifiers. |
| [`sequence_domain`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L72), [`wire_timestamp_unit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L74) | Sequence scope and source timestamp unit, when known. |
| [`wire_price_decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L76), [`wire_size_decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L78) | Fixed precision for wire values, if established; `None` means no fixed precision is declared. |
| [`supports_snapshot_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L81), [`supports_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L83) | Whether this provider profile declares those capabilities. |
| [`evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L85), [`limitations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L87) | Supporting references and explicit operator-visible constraints. |

[`supports_message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L92)
performs exact string membership on `supported_message_types`.
[`has_evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L97)
checks for any evidence entry with the requested
[`AdapterEvidenceKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L14).
[`evidence_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L102)
returns the number of references, and
[`meets_quality`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs#L107)
delegates to the maturity ordering. These are descriptor queries; they do not
open endpoints, inspect evidence artifacts, or test the adapter.

## Interpreting evidence and limitations

The mock profile has one fixture/replay reference for its deterministic
lifecycle and event contract. Binance has one fixture/replay reference for
parser, reconnect, gap, backpressure, and replay tests. Rithmic and CQG have
empty evidence lists in this registry. An empty list says no evidence is
attached here; it does not assert that no other tests or documents exist.

Profile limitations are part of the selection contract:

- Mock does not connect to any venue.
- Rithmic remains a scaffold; provider transport and certification are host
  responsibilities.
- CQG does not bundle provider certification evidence, and its recovery
  evidence is session-specific.
- Binance covers the implemented JSON WebSocket market streams only. The host
  owns credentials, endpoint selection, and production validation.

This provider-level registry does not run a conformance audit. The separate
[`AdapterProtocolProfileConformanceReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs#L56)
evaluates metadata for exact wire profiles, while the provider-level
[`AdapterConformanceReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_discovery.rs#L214)
is documented with the adapter capability registry.

## Copyable lookup

```rust
use of_adapters::describe_adapter_profile;

fn inspect_profile(profile_id: &str) {
    match describe_adapter_profile(profile_id) {
        Some(profile) => {
            println!("{}: {:?}", profile.display_name, profile.quality);
            println!("compiled: {}", profile.compiled);
            println!("limitations: {:?}", profile.limitations);
        }
        None => eprintln!("unknown adapter profile: {profile_id}"),
    }
}
```

Use the returned descriptor to inform configuration and operator review. The
lookup does not construct an adapter; the generic factory and direct venue
constructors are described in [Adapter Configuration and Discovery](adapter-configuration-and-discovery.md).

## See also

- [Adapter Configuration and Discovery](adapter-configuration-and-discovery.md)
- [Exact Adapter Wire Profiles](adapter-wire-profiles.md)
- [Adapter Timestamp and Fixed-Point Normalization](adapter-normalization.md)
