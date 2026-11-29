//! Versioned JSON discovery for the exact wire-profile registry.
//!
//! Key declarations and helpers are `wire_profile_inventory_json`, `wire_profile_json`,
//! `profile_value`. The file is grouped under `crates/of_runtime/src/observability` beside
//! `metrics`; the enclosing directory separates this responsibility from adjacent module concerns.

use of_adapters::{
    adapter_protocol_profile_descriptors, describe_adapter_protocol_profile, AdapterEvidenceKind,
    AdapterProtocolProfileDescriptor, SequenceDomain, TimestampUnit, UnknownMessagePolicy,
};
use serde_json::{json, Value};

/// Returns schema-version-1 inventory JSON for all exact wire profiles.
///
/// `profiles` includes feature-disabled entries; `compiled_count` reports the
/// current build, while `total_count` counts all entries. Descriptor fields keep
/// their registry names, optional values are JSON null, and enum values use
/// stable lowercase identifiers. Metadata includes evidence and explicit limits;
/// compiled availability is not live connectivity, factory support or certification.
/// This control-plane query allocates an owned string and performs no I/O.
/// It does not change the legacy provider inventory or `ProviderKind` enum.
///
/// # Example
/// ```
/// let inventory: serde_json::Value =
///     serde_json::from_str(&of_runtime::wire_profile_inventory_json())?;
/// assert_eq!(inventory["schema_version"], 1);
/// assert!(inventory["profiles"].as_array().unwrap().iter()
///     .any(|profile| profile["provider_id"] == "cme"));
/// # Ok::<(), serde_json::Error>(())
/// ```
pub fn wire_profile_inventory_json() -> String {
    let profiles = adapter_protocol_profile_descriptors();
    json!({
        "schema_version": 1,
        "profiles": profiles.iter().map(profile_value).collect::<Vec<_>>(),
        "total_count": profiles.len(),
        "compiled_count": profiles.iter().filter(|profile| profile.compiled).count(),
    })
    .to_string()
}

/// Returns schema-version-1 lookup JSON for an exact, case-sensitive profile ID.
///
/// The envelope is `{"schema_version":1,"profile":{...}}`; unknown identifiers
/// return `profile: null`. Known but feature-disabled profiles retain their
/// descriptor and `compiled: false`. IDs are not trimmed or case-folded. This
/// allocates an owned string, performs no I/O and changes no runtime state.
///
/// # Example
/// ```
/// let missing: serde_json::Value =
///     serde_json::from_str(&of_runtime::wire_profile_json("unknown-profile"))?;
/// assert!(missing["profile"].is_null());
/// # Ok::<(), serde_json::Error>(())
/// ```
pub fn wire_profile_json(profile_id: &str) -> String {
    json!({
        "schema_version": 1,
        "profile": describe_adapter_protocol_profile(profile_id).as_ref().map(profile_value),
    })
    .to_string()
}

fn profile_value(profile: &AdapterProtocolProfileDescriptor) -> Value {
    let unknown = match profile.unknown_message_policy {
        UnknownMessagePolicy::Reject => "reject",
        UnknownMessagePolicy::Skip => "skip",
        UnknownMessagePolicy::Preserve => "preserve",
    };
    let sequence = profile.sequence_domain.map(|domain| match domain {
        SequenceDomain::Packet => "packet",
        SequenceDomain::Message => "message",
        SequenceDomain::Channel => "channel",
        SequenceDomain::Partition => "partition",
        SequenceDomain::Instrument => "instrument",
    });
    let timestamp = profile.wire_timestamp_unit.map(|unit| match unit {
        TimestampUnit::Seconds => "seconds",
        TimestampUnit::Milliseconds => "milliseconds",
        TimestampUnit::Microseconds => "microseconds",
        TimestampUnit::Nanoseconds => "nanoseconds",
        _ => "unknown",
    });
    let evidence: Vec<_> = profile
        .evidence
        .iter()
        .map(|item| {
            let kind = match item.kind {
                AdapterEvidenceKind::Specification => "specification",
                AdapterEvidenceKind::FixtureReplay => "fixture_replay",
                AdapterEvidenceKind::Conformance => "conformance",
                AdapterEvidenceKind::Benchmark => "benchmark",
                AdapterEvidenceKind::ProductionObservation => "production_observation",
                _ => "unknown",
            };
            json!({"kind": kind, "reference": item.reference, "summary": item.summary})
        })
        .collect();
    json!({
        "profile_id": profile.profile_id,
        "provider_id": profile.provider_id,
        "display_name": profile.display_name,
        "feature": profile.feature,
        "compiled": profile.compiled,
        "protocol": profile.protocol,
        "transport": profile.transport,
        "specification_version": profile.specification_version,
        "quality": profile.quality.id(),
        "supported_message_types": profile.supported_message_types,
        "unknown_message_policy": unknown,
        "sequence_domain": sequence,
        "wire_timestamp_unit": timestamp,
        "wire_price_decimal_places": profile.wire_price_decimal_places,
        "wire_size_decimal_places": profile.wire_size_decimal_places,
        "supports_snapshot_recovery": profile.supports_snapshot_recovery,
        "supports_replay": profile.supports_replay,
        "evidence": evidence,
        "limitations": profile.limitations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_and_lookup_preserve_registry_metadata_and_build_availability() {
        let inventory: Value = serde_json::from_str(&wire_profile_inventory_json()).unwrap();
        let profiles = inventory["profiles"].as_array().unwrap();
        let registry = adapter_protocol_profile_descriptors();
        assert_eq!(inventory["schema_version"], 1);
        assert_eq!(inventory["total_count"], registry.len());
        assert_eq!(
            inventory["compiled_count"],
            registry.iter().filter(|p| p.compiled).count()
        );
        assert_eq!(profiles.len(), registry.len());
        for (encoded, original) in profiles.iter().zip(registry) {
            let lookup: Value =
                serde_json::from_str(&wire_profile_json(original.profile_id)).unwrap();
            assert_eq!(&lookup["profile"], encoded);
            assert_eq!(encoded["profile_id"], original.profile_id);
            assert_eq!(encoded["compiled"], original.compiled);
            assert_eq!(encoded["quality"], original.quality.id());
            assert_eq!(encoded["supports_replay"], original.supports_replay);
            assert_eq!(
                encoded["supports_snapshot_recovery"],
                original.supports_snapshot_recovery
            );
            assert_eq!(
                encoded["evidence"].as_array().unwrap().len(),
                original.evidence.len()
            );
            assert_eq!(encoded["limitations"], json!(original.limitations));
        }
        let nasdaq = &profiles[0];
        assert_eq!(nasdaq["provider_id"], "nasdaq");
        assert_eq!(nasdaq["wire_price_decimal_places"], 4);
        assert_eq!(nasdaq["sequence_domain"], "message");
        assert_eq!(nasdaq["wire_timestamp_unit"], "nanoseconds");
        let cme = profiles.iter().find(|p| p["provider_id"] == "cme").unwrap();
        assert!(cme["feature"].is_null());
        assert!(cme["wire_price_decimal_places"].is_null());
        assert_eq!(cme["supported_message_types"], json!(["46"]));
        assert_eq!(cme["unknown_message_policy"], "reject");
        for id in [
            "",
            "unknown",
            "CME-MDP3-CHANNEL310-MBP-TEMPLATE46",
            " cme-mdp3-channel310-mbp-template46",
            "用户\"\n",
        ] {
            let lookup: Value = serde_json::from_str(&wire_profile_json(id)).unwrap();
            assert_eq!(lookup, json!({"schema_version": 1, "profile": null}));
        }
    }

    #[test]
    fn descriptor_strings_are_json_escaped_without_changing_their_values() {
        let mut profile = adapter_protocol_profile_descriptors()[0].clone();
        profile.display_name = "quoted \"value\"\\path\nUnicode é";
        let encoded = profile_value(&profile).to_string();
        let decoded: Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded["display_name"], profile.display_name);
        assert_eq!(decoded.as_object().unwrap().len(), 19);
    }
}
