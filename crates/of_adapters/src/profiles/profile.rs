//! Static protocol-profile capability and evidence descriptors.
//!
//! Key declarations and helpers are `AdapterEvidenceKind`, `AdapterEvidence`,
//! `AdapterProfileDescriptor`, `MOCK_MESSAGE_TYPES`, `RITHMIC_MESSAGE_TYPES`, plus related private
//! support code. The file is grouped under `crates/of_adapters/src/profiles` beside
//! `profile_conformance_matrix`, `wire_profile`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;

/// Evidence category attached to one adapter protocol profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterEvidenceKind {
    /// A provider or standards-body specification that defines the wire contract.
    Specification,
    /// A deterministic fixture or replay test covering the profile.
    FixtureReplay,
    /// A conformance or certification result for the profile.
    Conformance,
    /// A benchmark or allocation measurement for the profile.
    Benchmark,
    /// An operator-owned record of behavior observed in production.
    ProductionObservation,
}

/// Non-secret reference supporting one profile capability claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterEvidence {
    /// Category of the supporting artifact.
    pub kind: AdapterEvidenceKind,
    /// Stable URL, document identifier, test name, or artifact path.
    pub reference: &'static str,
    /// Short explanation of what the artifact proves.
    pub summary: &'static str,
}

/// Static rules-of-engagement descriptor for one provider protocol profile.
///
/// A provider can expose multiple profiles with different transports, schema
/// revisions, sequence scopes, and recovery contracts. This descriptor keeps
/// those facts separate from [`AdapterDescriptor`], which describes the
/// provider-level adapter maturity and factory surface.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdapterProfileDescriptor {
    /// Stable profile identifier suitable for configuration and diagnostics.
    pub profile_id: &'static str,
    /// Provider that owns this profile.
    pub provider: ProviderKind,
    /// Stable provider identifier shared with [`AdapterDescriptor`].
    pub provider_id: &'static str,
    /// Human-readable profile name.
    pub display_name: &'static str,
    /// Cargo feature required for the profile, or `None` when always available.
    pub feature: Option<&'static str>,
    /// Whether this profile is available in the current build.
    pub compiled: bool,
    /// Protocol family or message encoding.
    pub protocol: &'static str,
    /// Transport and session stack expected by the profile.
    pub transport: &'static str,
    /// Exact provider or internal contract version used by the descriptor.
    pub specification_version: &'static str,
    /// Conservative maturity label for this profile.
    pub quality: AdapterQualityLevel,
    /// Message identifiers the current profile understands.
    pub supported_message_types: &'static [&'static str],
    /// Behavior for a framed message identifier not in `supported_message_types`.
    pub unknown_message_policy: UnknownMessagePolicy,
    /// Sequence scope used by the profile, when the wire contract provides one.
    pub sequence_domain: Option<SequenceDomain>,
    /// Source timestamp unit before conversion to canonical nanoseconds.
    pub wire_timestamp_unit: Option<TimestampUnit>,
    /// Decimal places used for wire prices, or `None` when already normalized.
    pub wire_price_decimal_places: Option<u8>,
    /// Decimal places used for wire sizes, or `None` when already normalized.
    pub wire_size_decimal_places: Option<u8>,
    /// Whether the profile has a documented snapshot or retransmission path
    /// that the current adapter can invoke.
    pub supports_snapshot_recovery: bool,
    /// Whether deterministic profile-specific replay is available.
    pub supports_replay: bool,
    /// Evidence supporting the descriptor claims.
    pub evidence: &'static [AdapterEvidence],
    /// Explicit limitations that operators must see before selecting the profile.
    pub limitations: &'static [&'static str],
}

impl AdapterProfileDescriptor {
    /// Returns true when the profile declares support for `message_type`.
    pub fn supports_message_type(&self, message_type: &str) -> bool {
        self.supported_message_types.contains(&message_type)
    }

    /// Returns true when at least one evidence item has `kind`.
    pub fn has_evidence(&self, kind: AdapterEvidenceKind) -> bool {
        self.evidence.iter().any(|evidence| evidence.kind == kind)
    }

    /// Returns the number of evidence items attached to this profile.
    pub const fn evidence_count(&self) -> usize {
        self.evidence.len()
    }

    /// Returns true when the advertised profile quality reaches `target`.
    pub const fn meets_quality(&self, target: AdapterQualityLevel) -> bool {
        self.quality.meets(target)
    }
}

const MOCK_MESSAGE_TYPES: &[&str] = &["book", "trade"];
const RITHMIC_MESSAGE_TYPES: &[&str] = &["heartbeat", "subscribed", "error", "book", "trade"];
const CQG_MESSAGE_TYPES: &[&str] = &["heartbeat", "subscription_ack", "book", "trade"];
const BINANCE_MESSAGE_TYPES: &[&str] = &["result", "error", "aggTrade", "depthUpdate"];

const MOCK_EVIDENCE: &[AdapterEvidence] = &[AdapterEvidence {
    kind: AdapterEvidenceKind::FixtureReplay,
    reference: "crates/of_adapters/src/testing/adapter_tests.rs",
    summary: "deterministic in-memory lifecycle and event contract tests",
}];
const RITHMIC_EVIDENCE: &[AdapterEvidence] = &[];
const CQG_EVIDENCE: &[AdapterEvidence] = &[];
const BINANCE_EVIDENCE: &[AdapterEvidence] = &[AdapterEvidence {
    kind: AdapterEvidenceKind::FixtureReplay,
    reference: "crates/of_adapters/src/venues/binance/mod.rs#tests",
    summary: "live parser, reconnect, gap, backpressure, and fixture replay tests",
}];

const MOCK_LIMITATIONS: &[&str] = &["does not connect to a venue"];
const RITHMIC_LIMITATIONS: &[&str] = &[
    "provider transport and certification remain host responsibilities",
    "profile is a scaffold and is not a production-readiness claim",
];
const CQG_LIMITATIONS: &[&str] = &[
    "provider certification evidence is not bundled",
    "recovery evidence remains venue-session specific",
];
const BINANCE_LIMITATIONS: &[&str] = &[
    "the profile covers the implemented JSON WebSocket streams, not every Binance API",
    "venue credentials, endpoint selection, and production validation remain host responsibilities",
];

const PROFILE_DESCRIPTORS: [AdapterProfileDescriptor; 4] = [
    AdapterProfileDescriptor {
        profile_id: "mock-normalized-events",
        provider: ProviderKind::Mock,
        provider_id: "mock",
        display_name: "Mock normalized event profile",
        feature: None,
        compiled: true,
        protocol: "Orderflow normalized events",
        transport: "in-memory",
        specification_version: "of_adapters 0.5 normalized event contract",
        quality: AdapterQualityLevel::Simulation,
        supported_message_types: MOCK_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Reject,
        sequence_domain: None,
        wire_timestamp_unit: None,
        wire_price_decimal_places: None,
        wire_size_decimal_places: None,
        supports_snapshot_recovery: false,
        supports_replay: true,
        evidence: MOCK_EVIDENCE,
        limitations: MOCK_LIMITATIONS,
    },
    AdapterProfileDescriptor {
        profile_id: "rithmic-json-bridge",
        provider: ProviderKind::Rithmic,
        provider_id: "rithmic",
        display_name: "Rithmic JSON bridge profile",
        feature: Some("rithmic"),
        compiled: cfg!(feature = "rithmic"),
        protocol: "provider JSON bridge",
        transport: "WebSocket/TLS",
        specification_version: "Orderflow Rithmic bridge contract",
        quality: AdapterQualityLevel::Scaffold,
        supported_message_types: RITHMIC_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Skip,
        sequence_domain: Some(SequenceDomain::Channel),
        wire_timestamp_unit: Some(TimestampUnit::Nanoseconds),
        wire_price_decimal_places: None,
        wire_size_decimal_places: None,
        supports_snapshot_recovery: false,
        supports_replay: false,
        evidence: RITHMIC_EVIDENCE,
        limitations: RITHMIC_LIMITATIONS,
    },
    AdapterProfileDescriptor {
        profile_id: "cqg-webapi-protobuf",
        provider: ProviderKind::Cqg,
        provider_id: "cqg",
        display_name: "CQG WebAPI protobuf profile",
        feature: Some("cqg"),
        compiled: cfg!(feature = "cqg"),
        protocol: "CQG WebAPI protobuf",
        transport: "WebSocket/TLS",
        specification_version: "Orderflow CQG WebAPI contract",
        quality: AdapterQualityLevel::Functional,
        supported_message_types: CQG_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Skip,
        sequence_domain: Some(SequenceDomain::Channel),
        wire_timestamp_unit: Some(TimestampUnit::Nanoseconds),
        wire_price_decimal_places: None,
        wire_size_decimal_places: None,
        supports_snapshot_recovery: false,
        supports_replay: false,
        evidence: CQG_EVIDENCE,
        limitations: CQG_LIMITATIONS,
    },
    AdapterProfileDescriptor {
        profile_id: "binance-json-websocket-market",
        provider: ProviderKind::Binance,
        provider_id: "binance",
        display_name: "Binance JSON WebSocket market profile",
        feature: Some("binance"),
        compiled: cfg!(feature = "binance"),
        protocol: "Binance JSON market streams",
        transport: "WebSocket/TLS",
        specification_version: "Binance WebSocket market stream contract",
        quality: AdapterQualityLevel::Scaffold,
        supported_message_types: BINANCE_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Skip,
        sequence_domain: Some(SequenceDomain::Instrument),
        wire_timestamp_unit: Some(TimestampUnit::Milliseconds),
        wire_price_decimal_places: Some(6),
        wire_size_decimal_places: Some(3),
        supports_snapshot_recovery: false,
        supports_replay: true,
        evidence: BINANCE_EVIDENCE,
        limitations: BINANCE_LIMITATIONS,
    },
];

/// Returns descriptors for every known provider protocol profile.
pub fn adapter_profile_descriptors() -> &'static [AdapterProfileDescriptor] {
    &PROFILE_DESCRIPTORS
}

/// Returns only profiles compiled into the current feature set.
pub fn compiled_adapter_profile_descriptors() -> Vec<AdapterProfileDescriptor> {
    PROFILE_DESCRIPTORS
        .iter()
        .filter(|profile| profile.compiled)
        .cloned()
        .collect()
}

/// Finds one profile by its stable identifier.
pub fn describe_adapter_profile(profile_id: &str) -> Option<AdapterProfileDescriptor> {
    PROFILE_DESCRIPTORS
        .iter()
        .find(|profile| profile.profile_id == profile_id)
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_ids_are_unique_and_provider_identity_matches() {
        let profiles = adapter_profile_descriptors();
        for (index, profile) in profiles.iter().enumerate() {
            assert_eq!(
                describe_adapter_profile(profile.profile_id),
                Some(profile.clone())
            );
            assert_eq!(profile.provider.id(), profile.provider_id);
            assert!(profiles[index + 1..]
                .iter()
                .all(|other| other.profile_id != profile.profile_id));
        }
    }

    #[test]
    fn profile_capabilities_and_evidence_are_queryable_without_construction() {
        let profile = describe_adapter_profile("binance-json-websocket-market").unwrap();
        assert!(profile.supports_message_type("depthUpdate"));
        assert!(!profile.supports_message_type("unknown"));
        assert!(profile.has_evidence(AdapterEvidenceKind::FixtureReplay));
        assert_eq!(profile.evidence_count(), 1);
        assert!(profile.meets_quality(AdapterQualityLevel::Scaffold));
        assert_eq!(
            profile.wire_timestamp_unit,
            Some(TimestampUnit::Milliseconds)
        );
        assert_eq!(profile.wire_price_decimal_places, Some(6));
    }

    #[test]
    fn compiled_profiles_follow_feature_flags() {
        let compiled = compiled_adapter_profile_descriptors();
        assert!(compiled
            .iter()
            .any(|profile| profile.provider == ProviderKind::Mock));
        assert_eq!(
            compiled
                .iter()
                .any(|profile| profile.provider == ProviderKind::Binance),
            cfg!(feature = "binance")
        );
        assert_eq!(
            compiled
                .iter()
                .any(|profile| profile.provider == ProviderKind::Cqg),
            cfg!(feature = "cqg")
        );
        assert_eq!(
            compiled
                .iter()
                .any(|profile| profile.provider == ProviderKind::Rithmic),
            cfg!(feature = "rithmic")
        );
    }
}
