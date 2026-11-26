//! Exact wire-profile discovery without widening the legacy provider enum.
//!
//! [`AdapterDescriptor`](crate::AdapterDescriptor) and
//! [`AdapterProfileDescriptor`](crate::AdapterProfileDescriptor) describe the
//! existing provider/factory registry. This module describes protocol and
//! transport combinations whose provider is identified by a string. Keeping
//! this registry separate means adding Nasdaq, CME, or another venue profile
//! does not add a variant to the existing public `ProviderKind` enum, which
//! would break downstream exhaustive matches.

use crate::{
    AdapterEvidence, AdapterEvidenceKind, AdapterQualityLevel, SequenceDomain, TimestampUnit,
    UnknownMessagePolicy,
};

/// Static description of one exact provider wire and transport profile.
///
/// The descriptor is control-plane metadata. It does not open a connection,
/// load credentials, or make a claim that a remote endpoint is reachable.
/// `provider_id` is intentionally a string so one provider can expose several
/// profiles without changing the legacy [`crate::ProviderKind`] enum.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdapterProtocolProfileDescriptor {
    /// Stable exact profile identifier for configuration and diagnostics.
    pub profile_id: &'static str,
    /// Stable provider identifier, such as `nasdaq` or `cme`.
    pub provider_id: &'static str,
    /// Human-readable profile name.
    pub display_name: &'static str,
    /// Cargo feature required to compile the profile, or `None` when always available.
    pub feature: Option<&'static str>,
    /// Whether this profile is available in the current build.
    pub compiled: bool,
    /// Encoding or message protocol implemented by the profile.
    pub protocol: &'static str,
    /// Transport and session stack expected by the profile.
    pub transport: &'static str,
    /// Exact provider or standards revision selected by the profile.
    pub specification_version: &'static str,
    /// Conservative maturity level for the profile.
    pub quality: AdapterQualityLevel,
    /// Message identifiers validated by the current profile.
    pub supported_message_types: &'static [&'static str],
    /// Policy applied to a framed message identifier outside that list.
    pub unknown_message_policy: UnknownMessagePolicy,
    /// Sequence scope represented by the profile's primary delivery boundary.
    pub sequence_domain: Option<SequenceDomain>,
    /// Wire timestamp unit before conversion to canonical nanoseconds.
    pub wire_timestamp_unit: Option<TimestampUnit>,
    /// Fixed wire price precision, when established by the profile.
    pub wire_price_decimal_places: Option<u8>,
    /// Fixed wire size precision, when established by the profile.
    pub wire_size_decimal_places: Option<u8>,
    /// Whether the current profile can invoke its documented snapshot path.
    pub supports_snapshot_recovery: bool,
    /// Whether deterministic profile-specific replay is implemented.
    pub supports_replay: bool,
    /// Non-secret evidence supporting the descriptor's claims.
    pub evidence: &'static [AdapterEvidence],
    /// Explicit boundaries that operators must consider.
    pub limitations: &'static [&'static str],
}

impl AdapterProtocolProfileDescriptor {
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

    /// Returns true when the profile's quality reaches `target`.
    pub const fn meets_quality(&self, target: AdapterQualityLevel) -> bool {
        self.quality.meets(target)
    }
}

const NASDAQ_ITCH_MESSAGE_TYPES: &[&str] = &[
    "S", "R", "H", "Y", "L", "V", "W", "K", "A", "F", "E", "C", "X", "D", "U", "P", "Q", "B", "I",
];
const CME_MDP_MESSAGE_TYPES: &[&str] = &["46"];

const NASDAQ_ITCH_EVIDENCE: &[AdapterEvidence] = &[
    AdapterEvidence {
        kind: AdapterEvidenceKind::Specification,
        reference: "https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf",
        summary: "Nasdaq TotalView-ITCH 5.0 message layouts and stock-locate semantics",
    },
    AdapterEvidence {
        kind: AdapterEvidenceKind::FixtureReplay,
        reference: "crates/of_adapters/src/profiles/profile_conformance_matrix.rs#nasdaq_fixture_replay_produces_bounded_evidence",
        summary: "deterministic big-endian Add Order fixture with borrowed-field and transcript checks",
    },
    AdapterEvidence {
        kind: AdapterEvidenceKind::Conformance,
        reference: "crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#tests; crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#tests",
        summary: "deterministic session, datagram, sequence, malformed-input, order-state, and recovery tests",
    },
];

const CME_MDP_EVIDENCE: &[AdapterEvidence] = &[
    AdapterEvidence {
        kind: AdapterEvidenceKind::Specification,
        reference:
            "https://www.cmegroup.com/confluence/display/EPICSANDBOX/CME+MDP+3.0+Market+Data",
        summary: "CME MDP 3.0 channel and message-contract reference",
    },
    AdapterEvidence {
        kind: AdapterEvidenceKind::FixtureReplay,
        reference: "crates/of_adapters/src/venues/cme/cme_conformance.rs",
        summary: "bounded deterministic packet transcript covering schema, duplicate, loss, and restart outcomes",
    },
    AdapterEvidence {
        kind: AdapterEvidenceKind::Conformance,
        reference: "crates/of_adapters/src/venues/cme/cme_conformance.rs",
        summary:
            "channel-310 schema-growth, unknown-template, duplicate, loss, and restart scenarios",
    },
];

const NASDAQ_LIMITATIONS: &[&str] = &[
    "the profile owns no socket, login credentials, multicast membership, or reconnect scheduler",
    "the host must provide the selected SoupBinTCP or MoldUDP64 transport and licensed feed access",
    "the profile is experimental and does not claim Nasdaq certification or production readiness",
];
const CME_LIMITATIONS: &[&str] = &[
    "the profile covers the documented channel-310 MBP boundary and template 46, not every CME channel or schema",
    "the host owns multicast sockets, channel configuration, recovery endpoints, credentials, and retained payloads",
    "the profile is experimental and local conformance is not CME AutoCert+ certification",
];

const PROTOCOL_PROFILES: [AdapterProtocolProfileDescriptor; 3] = [
    AdapterProtocolProfileDescriptor {
        profile_id: "nasdaq-totalview-itch5-soupbintcp",
        provider_id: "nasdaq",
        display_name: "Nasdaq TotalView-ITCH 5.0 over SoupBinTCP 3.0",
        feature: Some("nasdaq_itch"),
        compiled: cfg!(feature = "nasdaq_itch"),
        protocol: "Nasdaq TotalView-ITCH 5.0",
        transport: "SoupBinTCP 3.0 over TCP/TLS (host-owned)",
        specification_version: "Nasdaq TotalView-ITCH 5.0 (2015-03-06) + SoupBinTCP 3.0",
        quality: AdapterQualityLevel::Experimental,
        supported_message_types: NASDAQ_ITCH_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Reject,
        sequence_domain: Some(SequenceDomain::Message),
        wire_timestamp_unit: Some(TimestampUnit::Nanoseconds),
        wire_price_decimal_places: Some(4),
        wire_size_decimal_places: None,
        supports_snapshot_recovery: false,
        supports_replay: false,
        evidence: NASDAQ_ITCH_EVIDENCE,
        limitations: NASDAQ_LIMITATIONS,
    },
    AdapterProtocolProfileDescriptor {
        profile_id: "nasdaq-totalview-itch5-moldupd64",
        provider_id: "nasdaq",
        display_name: "Nasdaq TotalView-ITCH 5.0 over MoldUDP64 1.00",
        feature: Some("nasdaq_itch"),
        compiled: cfg!(feature = "nasdaq_itch"),
        protocol: "Nasdaq TotalView-ITCH 5.0",
        transport: "MoldUDP64 1.00 over UDP/multicast (host-owned)",
        specification_version: "Nasdaq TotalView-ITCH 5.0 (2015-03-06) + MoldUDP64 1.00",
        quality: AdapterQualityLevel::Experimental,
        supported_message_types: NASDAQ_ITCH_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Reject,
        sequence_domain: Some(SequenceDomain::Packet),
        wire_timestamp_unit: Some(TimestampUnit::Nanoseconds),
        wire_price_decimal_places: Some(4),
        wire_size_decimal_places: None,
        supports_snapshot_recovery: false,
        supports_replay: false,
        evidence: NASDAQ_ITCH_EVIDENCE,
        limitations: NASDAQ_LIMITATIONS,
    },
    AdapterProtocolProfileDescriptor {
        profile_id: "cme-mdp3-channel310-mbp-template46",
        provider_id: "cme",
        display_name: "CME MDP 3.0 channel 310 MBP template 46",
        feature: None,
        compiled: true,
        protocol: "CME MDP 3.0 SBE",
        transport: "UDP/multicast redundant Feed A/B (host-owned)",
        specification_version: "CME MDP 3.0 channel 310, core SBE schema 1 version 13",
        quality: AdapterQualityLevel::Experimental,
        supported_message_types: CME_MDP_MESSAGE_TYPES,
        unknown_message_policy: UnknownMessagePolicy::Reject,
        sequence_domain: Some(SequenceDomain::Packet),
        wire_timestamp_unit: Some(TimestampUnit::Nanoseconds),
        wire_price_decimal_places: None,
        wire_size_decimal_places: None,
        supports_snapshot_recovery: false,
        supports_replay: false,
        evidence: CME_MDP_EVIDENCE,
        limitations: CME_LIMITATIONS,
    },
];

/// Returns every exact wire profile, including feature-disabled profiles.
pub fn adapter_protocol_profile_descriptors() -> &'static [AdapterProtocolProfileDescriptor] {
    &PROTOCOL_PROFILES
}

/// Returns owned descriptors for profiles compiled into the current binary.
pub fn compiled_adapter_protocol_profile_descriptors() -> Vec<AdapterProtocolProfileDescriptor> {
    PROTOCOL_PROFILES
        .iter()
        .filter(|profile| profile.compiled)
        .cloned()
        .collect()
}

/// Finds an exact wire profile by its stable identifier.
pub fn describe_adapter_protocol_profile(
    profile_id: &str,
) -> Option<AdapterProtocolProfileDescriptor> {
    PROTOCOL_PROFILES
        .iter()
        .find(|profile| profile.profile_id == profile_id)
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_profile_ids_and_provider_ids_are_stable() {
        let profiles = adapter_protocol_profile_descriptors();
        assert_eq!(profiles.len(), 3);
        assert_eq!(profiles[0].provider_id, "nasdaq");
        assert_eq!(profiles[1].provider_id, "nasdaq");
        assert_eq!(profiles[2].provider_id, "cme");
        for (index, profile) in profiles.iter().enumerate() {
            assert_eq!(
                describe_adapter_protocol_profile(profile.profile_id),
                Some(profile.clone())
            );
            assert!(profiles[index + 1..]
                .iter()
                .all(|other| other.profile_id != profile.profile_id));
        }
    }

    #[test]
    fn discovery_does_not_overclaim_profile_maturity_or_recovery() {
        let cme = describe_adapter_protocol_profile("cme-mdp3-channel310-mbp-template46").unwrap();
        assert_eq!(cme.quality, AdapterQualityLevel::Experimental);
        assert!(cme.supports_message_type("46"));
        assert!(!cme.supports_message_type("47"));
        assert!(!cme.supports_snapshot_recovery);
        assert!(cme.has_evidence(AdapterEvidenceKind::Conformance));

        let nasdaq = describe_adapter_protocol_profile("nasdaq-totalview-itch5-moldupd64").unwrap();
        assert_eq!(nasdaq.sequence_domain, Some(SequenceDomain::Packet));
        assert!(nasdaq.supports_message_type("A"));
        assert!(!nasdaq.supports_snapshot_recovery);
    }

    #[test]
    fn compiled_profiles_follow_the_nasdaq_feature() {
        let compiled = compiled_adapter_protocol_profile_descriptors();
        assert!(compiled.iter().any(|profile| profile.provider_id == "cme"));
        assert_eq!(
            compiled
                .iter()
                .any(|profile| profile.provider_id == "nasdaq"),
            cfg!(feature = "nasdaq_itch")
        );
    }
}
