//! Evidence gates for exact adapter wire profiles.
//!
//! A profile descriptor says what the implementation intends to support. This
//! module adds a control-plane audit that checks whether the descriptor carries
//! enough evidence for a requested maturity level. It does not connect to a
//! venue and cannot turn local tests into provider certification.

use crate::{AdapterEvidenceKind, AdapterProtocolProfileDescriptor, AdapterQualityLevel};

/// Evidence requirement used by an exact wire-profile maturity audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterProtocolProfileConformanceRequirement {
    /// The descriptor advertises at least the maturity requested by the caller.
    AdvertisedQuality,
    /// The profile's Cargo feature is compiled into the current binary.
    Compiled,
    /// The profile has a pinned protocol or venue specification reference.
    SpecificationEvidence,
    /// The profile has deterministic fixture or replay evidence.
    FixtureReplayEvidence,
    /// The profile has conformance or certification evidence.
    ConformanceEvidence,
    /// The profile has benchmark or allocation evidence.
    BenchmarkEvidence,
    /// The profile has an operator-owned production observation.
    ProductionEvidence,
}

impl AdapterProtocolProfileConformanceRequirement {
    /// Returns the stable identifier used by reports and tooling.
    pub const fn id(self) -> &'static str {
        match self {
            Self::AdvertisedQuality => "advertised_quality",
            Self::Compiled => "compiled",
            Self::SpecificationEvidence => "specification_evidence",
            Self::FixtureReplayEvidence => "fixture_replay_evidence",
            Self::ConformanceEvidence => "conformance_evidence",
            Self::BenchmarkEvidence => "benchmark_evidence",
            Self::ProductionEvidence => "production_evidence",
        }
    }
}

/// One evidence requirement that an exact profile did not satisfy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterProtocolProfileConformanceFailure {
    /// Requirement that failed.
    pub requirement: AdapterProtocolProfileConformanceRequirement,
    /// Stable explanation suitable for a CLI, dashboard, or log.
    pub message: &'static str,
}

/// Static conformance audit for one exact wire profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProtocolProfileConformanceReport {
    /// Exact profile identifier that was evaluated.
    pub profile_id: &'static str,
    /// Stable provider identifier supplied by the profile descriptor.
    pub provider_id: &'static str,
    /// Maturity advertised by the profile.
    pub advertised_quality: AdapterQualityLevel,
    /// Maturity level requested by the caller.
    pub target_quality: AdapterQualityLevel,
    /// Number of requirements evaluated.
    pub checked_requirements: usize,
    /// Requirements that the descriptor failed.
    pub failures: Vec<AdapterProtocolProfileConformanceFailure>,
}

impl AdapterProtocolProfileConformanceReport {
    /// Returns true when every requirement passed.
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }
}

const EXPERIMENTAL_REQUIREMENTS: &[AdapterProtocolProfileConformanceRequirement] = &[
    AdapterProtocolProfileConformanceRequirement::AdvertisedQuality,
    AdapterProtocolProfileConformanceRequirement::Compiled,
    AdapterProtocolProfileConformanceRequirement::SpecificationEvidence,
];
const SIMULATION_REQUIREMENTS: &[AdapterProtocolProfileConformanceRequirement] = &[
    AdapterProtocolProfileConformanceRequirement::AdvertisedQuality,
    AdapterProtocolProfileConformanceRequirement::Compiled,
    AdapterProtocolProfileConformanceRequirement::SpecificationEvidence,
    AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence,
];
const SIMULATED_CERTIFIED_REQUIREMENTS: &[AdapterProtocolProfileConformanceRequirement] = &[
    AdapterProtocolProfileConformanceRequirement::AdvertisedQuality,
    AdapterProtocolProfileConformanceRequirement::Compiled,
    AdapterProtocolProfileConformanceRequirement::SpecificationEvidence,
    AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence,
    AdapterProtocolProfileConformanceRequirement::ConformanceEvidence,
];
const FUNCTIONAL_REQUIREMENTS: &[AdapterProtocolProfileConformanceRequirement] = &[
    AdapterProtocolProfileConformanceRequirement::AdvertisedQuality,
    AdapterProtocolProfileConformanceRequirement::Compiled,
    AdapterProtocolProfileConformanceRequirement::SpecificationEvidence,
    AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence,
    AdapterProtocolProfileConformanceRequirement::ConformanceEvidence,
];
const PRODUCTION_CANDIDATE_REQUIREMENTS: &[AdapterProtocolProfileConformanceRequirement] = &[
    AdapterProtocolProfileConformanceRequirement::AdvertisedQuality,
    AdapterProtocolProfileConformanceRequirement::Compiled,
    AdapterProtocolProfileConformanceRequirement::SpecificationEvidence,
    AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence,
    AdapterProtocolProfileConformanceRequirement::ConformanceEvidence,
    AdapterProtocolProfileConformanceRequirement::BenchmarkEvidence,
];
const PRODUCTION_OBSERVED_REQUIREMENTS: &[AdapterProtocolProfileConformanceRequirement] = &[
    AdapterProtocolProfileConformanceRequirement::AdvertisedQuality,
    AdapterProtocolProfileConformanceRequirement::Compiled,
    AdapterProtocolProfileConformanceRequirement::SpecificationEvidence,
    AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence,
    AdapterProtocolProfileConformanceRequirement::ConformanceEvidence,
    AdapterProtocolProfileConformanceRequirement::BenchmarkEvidence,
    AdapterProtocolProfileConformanceRequirement::ProductionEvidence,
];

/// Returns the evidence requirements for `target_quality`.
pub const fn adapter_protocol_profile_quality_requirements(
    target_quality: AdapterQualityLevel,
) -> &'static [AdapterProtocolProfileConformanceRequirement] {
    match target_quality {
        AdapterQualityLevel::Experimental | AdapterQualityLevel::Scaffold => {
            EXPERIMENTAL_REQUIREMENTS
        }
        AdapterQualityLevel::Simulation => SIMULATION_REQUIREMENTS,
        AdapterQualityLevel::SimulatedCertified => SIMULATED_CERTIFIED_REQUIREMENTS,
        AdapterQualityLevel::Functional | AdapterQualityLevel::PaperTrading => {
            FUNCTIONAL_REQUIREMENTS
        }
        AdapterQualityLevel::ProductionCandidate | AdapterQualityLevel::Certified => {
            PRODUCTION_CANDIDATE_REQUIREMENTS
        }
        AdapterQualityLevel::ProductionObserved => PRODUCTION_OBSERVED_REQUIREMENTS,
    }
}

/// Audits one exact wire-profile descriptor against a target maturity.
pub fn evaluate_adapter_protocol_profile_conformance(
    profile: &AdapterProtocolProfileDescriptor,
    target_quality: AdapterQualityLevel,
) -> AdapterProtocolProfileConformanceReport {
    let requirements = adapter_protocol_profile_quality_requirements(target_quality);
    let mut failures = Vec::new();

    for requirement in requirements {
        if let Some(message) = profile_requirement_failure(profile, *requirement, target_quality) {
            failures.push(AdapterProtocolProfileConformanceFailure {
                requirement: *requirement,
                message,
            });
        }
    }

    AdapterProtocolProfileConformanceReport {
        profile_id: profile.profile_id,
        provider_id: profile.provider_id,
        advertised_quality: profile.quality,
        target_quality,
        checked_requirements: requirements.len(),
        failures,
    }
}

/// Audits a known exact wire profile by stable identifier.
pub fn adapter_protocol_profile_conformance_report(
    profile_id: &str,
    target_quality: AdapterQualityLevel,
) -> Option<AdapterProtocolProfileConformanceReport> {
    crate::describe_adapter_protocol_profile(profile_id)
        .map(|profile| evaluate_adapter_protocol_profile_conformance(&profile, target_quality))
}

fn profile_requirement_failure(
    profile: &AdapterProtocolProfileDescriptor,
    requirement: AdapterProtocolProfileConformanceRequirement,
    target_quality: AdapterQualityLevel,
) -> Option<&'static str> {
    match requirement {
        AdapterProtocolProfileConformanceRequirement::AdvertisedQuality
            if !profile.quality.meets(target_quality) =>
        {
            Some("advertised profile quality is below the requested target quality")
        }
        AdapterProtocolProfileConformanceRequirement::Compiled if !profile.compiled => {
            Some("profile feature is not compiled into this binary")
        }
        AdapterProtocolProfileConformanceRequirement::SpecificationEvidence
            if !profile.has_evidence(AdapterEvidenceKind::Specification) =>
        {
            Some("profile has no specification evidence")
        }
        AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence
            if !profile.has_evidence(AdapterEvidenceKind::FixtureReplay) =>
        {
            Some("profile has no fixture or replay evidence")
        }
        AdapterProtocolProfileConformanceRequirement::ConformanceEvidence
            if !profile.has_evidence(AdapterEvidenceKind::Conformance) =>
        {
            Some("profile has no conformance or certification evidence")
        }
        AdapterProtocolProfileConformanceRequirement::BenchmarkEvidence
            if !profile.has_evidence(AdapterEvidenceKind::Benchmark) =>
        {
            Some("profile has no benchmark or allocation evidence")
        }
        AdapterProtocolProfileConformanceRequirement::ProductionEvidence
            if !profile.has_evidence(AdapterEvidenceKind::ProductionObservation) =>
        {
            Some("profile has no production-observation evidence")
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experimental_profile_requires_compilation_and_specification() {
        let profile =
            crate::describe_adapter_protocol_profile("cme-mdp3-channel310-mbp-template46").unwrap();
        let report = evaluate_adapter_protocol_profile_conformance(
            &profile,
            AdapterQualityLevel::Experimental,
        );
        assert!(report.passed());
        assert_eq!(report.checked_requirements, 3);
    }

    #[test]
    fn production_candidate_fails_closed_without_fixture_and_benchmark_evidence() {
        let profile =
            crate::describe_adapter_protocol_profile("cme-mdp3-channel310-mbp-template46").unwrap();
        let report = adapter_protocol_profile_conformance_report(
            profile.profile_id,
            AdapterQualityLevel::ProductionCandidate,
        )
        .unwrap();
        assert!(!report.passed());
        assert!(report.failures.iter().any(|failure| {
            failure.requirement
                == AdapterProtocolProfileConformanceRequirement::FixtureReplayEvidence
        }));
        assert!(report.failures.iter().any(|failure| {
            failure.requirement == AdapterProtocolProfileConformanceRequirement::AdvertisedQuality
        }));
        assert!(report.failures.iter().any(|failure| {
            failure.requirement == AdapterProtocolProfileConformanceRequirement::BenchmarkEvidence
        }));
    }

    #[test]
    fn unknown_profile_is_not_reinterpreted_as_a_default() {
        assert!(adapter_protocol_profile_conformance_report(
            "does-not-exist",
            AdapterQualityLevel::Experimental,
        )
        .is_none());
    }
}
