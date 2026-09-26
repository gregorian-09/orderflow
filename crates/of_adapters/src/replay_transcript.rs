//! Bounded deterministic replay evidence for adapter profiles.
//!
//! The transcript recorder observes caller-owned input and output values. It
//! does not retain packet bytes, decode protocol messages, or decide whether a
//! venue's recovery behavior is correct. Those responsibilities remain with
//! the profile and its host. The recorder exists to make a repeatable control-
//! plane fingerprint available without allocating on the observation path.

/// Error returned when a transcript reaches its fixed observation capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterReplayTranscriptError {
    /// The caller attempted to record more observations than the transcript
    /// can represent.
    CapacityExceeded {
        /// Maximum number of input, output, and rejection observations.
        capacity: usize,
        /// Number of observations already recorded.
        observations: usize,
    },
}

/// Non-cryptographic deterministic fingerprint and counters for one replay.
///
/// The digests use FNV-1a over domain-separated length-delimited values. They
/// are useful for comparing two local runs and are not a replacement for a
/// cryptographic hash when an evidence artifact must be authenticated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AdapterReplayTranscriptSummary {
    /// Exact profile identifier supplied when the recorder was created.
    pub profile_id: &'static str,
    /// Scenario identifier supplied when the recorder was created.
    pub scenario_id: &'static str,
    /// Number of all observations recorded in order.
    pub observations: usize,
    /// Number of input payload observations.
    pub input_records: usize,
    /// Number of normalized output observations.
    pub output_records: usize,
    /// Number of rejected or recovery-failure observations.
    pub rejection_records: usize,
    /// Fingerprint of the input sequence and payload bytes.
    pub input_digest: u64,
    /// Fingerprint of the output sequence, kind, and caller-provided fields.
    pub output_digest: u64,
    /// Fingerprint of accepted and rejected outcome ordering.
    pub outcome_digest: u64,
}

/// Fixed-capacity recorder for deterministic adapter replay evidence.
///
/// CAPACITY limits the total number of observations, not the byte size of a
/// payload. Payload bytes are borrowed only for the duration of a recording
/// call and are folded into the digest immediately. After construction, the
/// normal recording path performs only integer arithmetic and never allocates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterReplayTranscript<const CAPACITY: usize> {
    profile_id: &'static str,
    scenario_id: &'static str,
    observations: usize,
    input_records: usize,
    output_records: usize,
    rejection_records: usize,
    input_digest: u64,
    output_digest: u64,
    outcome_digest: u64,
}

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

impl<const CAPACITY: usize> AdapterReplayTranscript<CAPACITY> {
    /// Creates an empty transcript for one exact profile and scenario.
    pub const fn new(profile_id: &'static str, scenario_id: &'static str) -> Self {
        Self {
            profile_id,
            scenario_id,
            observations: 0,
            input_records: 0,
            output_records: 0,
            rejection_records: 0,
            input_digest: FNV_OFFSET_BASIS,
            output_digest: FNV_OFFSET_BASIS,
            outcome_digest: FNV_OFFSET_BASIS,
        }
    }

    /// Records one caller-owned wire input without retaining its bytes.
    ///
    /// The sequence must be the value used by the profile's relevant delivery
    /// domain. The transcript does not validate that domain; the profile's
    /// sequence tracker remains authoritative.
    pub fn record_input(
        &mut self,
        sequence: u64,
        payload: &[u8],
    ) -> Result<(), AdapterReplayTranscriptError> {
        self.reserve_observation()?;
        self.input_digest = hash_record(self.input_digest, b'I', sequence, payload);
        self.outcome_digest = hash_record(self.outcome_digest, b'I', sequence, &[]);
        self.observations += 1;
        self.input_records += 1;
        Ok(())
    }

    /// Records one normalized output or accepted profile transition.
    ///
    /// The kind is a profile-owned stable event code. Fields should contain
    /// the deterministic scalar evidence needed to distinguish two outputs;
    /// they are borrowed and not retained.
    pub fn record_output(
        &mut self,
        sequence: u64,
        kind: u16,
        fields: &[u8],
    ) -> Result<(), AdapterReplayTranscriptError> {
        self.reserve_observation()?;
        let mut record = [0_u8; 2];
        record.copy_from_slice(&kind.to_le_bytes());
        self.output_digest = hash_record(self.output_digest, b'O', sequence, &record);
        self.output_digest = hash_bytes(self.output_digest, &(fields.len() as u64).to_le_bytes());
        self.output_digest = hash_bytes(self.output_digest, fields);
        self.outcome_digest = hash_record(self.outcome_digest, b'O', sequence, &record);
        self.observations += 1;
        self.output_records += 1;
        Ok(())
    }

    /// Records one rejected input or recovery failure without retaining data.
    pub fn record_rejection(
        &mut self,
        sequence: u64,
        error_kind: u16,
    ) -> Result<(), AdapterReplayTranscriptError> {
        self.reserve_observation()?;
        let mut record = [0_u8; 2];
        record.copy_from_slice(&error_kind.to_le_bytes());
        self.outcome_digest = hash_record(self.outcome_digest, b'R', sequence, &record);
        self.observations += 1;
        self.rejection_records += 1;
        Ok(())
    }

    /// Returns a copyable summary of the observations recorded so far.
    pub const fn summary(&self) -> AdapterReplayTranscriptSummary {
        AdapterReplayTranscriptSummary {
            profile_id: self.profile_id,
            scenario_id: self.scenario_id,
            observations: self.observations,
            input_records: self.input_records,
            output_records: self.output_records,
            rejection_records: self.rejection_records,
            input_digest: self.input_digest,
            output_digest: self.output_digest,
            outcome_digest: self.outcome_digest,
        }
    }

    /// Clears observations and retains the recorder's fixed storage footprint.
    pub const fn reset(&mut self) {
        self.observations = 0;
        self.input_records = 0;
        self.output_records = 0;
        self.rejection_records = 0;
        self.input_digest = FNV_OFFSET_BASIS;
        self.output_digest = FNV_OFFSET_BASIS;
        self.outcome_digest = FNV_OFFSET_BASIS;
    }

    fn reserve_observation(&self) -> Result<(), AdapterReplayTranscriptError> {
        if self.observations == CAPACITY {
            return Err(AdapterReplayTranscriptError::CapacityExceeded {
                capacity: CAPACITY,
                observations: self.observations,
            });
        }
        Ok(())
    }
}

fn hash_record(mut digest: u64, domain: u8, sequence: u64, fields: &[u8]) -> u64 {
    digest = hash_bytes(digest, &[domain]);
    digest = hash_bytes(digest, &sequence.to_le_bytes());
    digest = hash_bytes(digest, &(fields.len() as u64).to_le_bytes());
    hash_bytes(digest, fields)
}

fn hash_bytes(mut digest: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        digest ^= u64::from(*byte);
        digest = digest.wrapping_mul(FNV_PRIME);
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_observations_have_the_same_summary() {
        let mut left = AdapterReplayTranscript::<4>::new("profile", "scenario");
        let mut right = AdapterReplayTranscript::<4>::new("profile", "scenario");
        for transcript in [&mut left, &mut right] {
            transcript.record_input(10, b"packet").unwrap();
            transcript.record_output(10, 7, &[1, 2]).unwrap();
            transcript.record_rejection(11, 9).unwrap();
        }
        assert_eq!(left.summary(), right.summary());
        assert_ne!(left.summary().input_digest, FNV_OFFSET_BASIS);
    }

    #[test]
    fn capacity_failure_does_not_mutate_the_transcript() {
        let mut transcript = AdapterReplayTranscript::<1>::new("profile", "scenario");
        transcript.record_input(1, b"one").unwrap();
        let before = transcript.summary();
        assert_eq!(
            transcript.record_output(1, 1, &[]),
            Err(AdapterReplayTranscriptError::CapacityExceeded {
                capacity: 1,
                observations: 1,
            })
        );
        assert_eq!(transcript.summary(), before);
    }

    #[test]
    fn reset_reuses_the_same_transcript_identity() {
        let mut transcript = AdapterReplayTranscript::<2>::new("profile", "scenario");
        transcript.record_rejection(5, 2).unwrap();
        transcript.reset();
        assert_eq!(
            transcript.summary(),
            AdapterReplayTranscript::<2>::new("profile", "scenario").summary()
        );
    }
}
