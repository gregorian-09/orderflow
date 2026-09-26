//! Cross-component CME MDP conformance scenarios.
//!
//! These tests intentionally exercise the public profile boundaries together
//! instead of testing private fields. They are deterministic evidence for the
//! documented channel-310 assumptions: schema extensions are bounded by a
//! minimum block length, unknown templates fail closed, redundant duplicates
//! are discarded, packet gaps stop application, and a channel restart clears
//! the previous sequence evidence.

use super::*;

fn packet(sequence: u32, value: u8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(23);
    bytes.extend_from_slice(&sequence.to_le_bytes());
    bytes.extend_from_slice(&1_000_u64.to_le_bytes());
    bytes.extend_from_slice(&[11, 0, 2, 0, 7, 0, 9, 0, value, value + 1, value + 2]);
    bytes
}

fn sbe_frame(template_id: u16, block_length: u16, body_len: usize) -> Vec<u8> {
    let mut frame = Vec::with_capacity(8 + body_len);
    frame.extend_from_slice(&block_length.to_le_bytes());
    frame.extend_from_slice(&template_id.to_le_bytes());
    frame.extend_from_slice(&CME_MDP_CORE_SCHEMA_ID.to_le_bytes());
    frame.extend_from_slice(&CME_MDP_CHANNEL_310_SCHEMA_VERSION.to_le_bytes());
    frame.resize(8 + body_len, 0);
    frame
}

#[test]
fn cme_profile_accepts_bounded_schema_growth_and_rejects_unknown_templates() {
    let profile = CmeMdpChannel310BookProfile::new();
    let extended = sbe_frame(46, 8, 8);
    let message = SbeMessage::decode(&extended, BinaryByteOrder::LittleEndian).unwrap();
    assert_eq!(
        profile.validate_message(message, 4).unwrap(),
        CmeMdpBookTemplate::MboMbpCombined
    );

    let unknown = sbe_frame(99, 8, 8);
    let message = SbeMessage::decode(&unknown, BinaryByteOrder::LittleEndian).unwrap();
    assert!(matches!(
        profile.validate_message(message, 4),
        Err(CmeMdpProfileError::UnsupportedTemplate { template_id: 99 })
    ));
}

#[test]
fn cme_channel_duplicate_and_loss_matrix_is_fail_closed() {
    let mut channel = CmeMdpChannelSequencer::new();
    let first = packet(100, 1);
    let duplicate = packet(100, 2);
    let after_gap = packet(102, 3);
    let while_recovering = packet(101, 4);

    assert!(matches!(
        channel.admit_bytes(CmeMdpFeed::A, &first),
        Ok(CmeMdpChannelAdmission::First { .. })
    ));
    assert!(matches!(
        channel.admit_bytes(CmeMdpFeed::B, &duplicate),
        Ok(CmeMdpChannelAdmission::Duplicate {
            source: CmeMdpFeed::B,
            sequence: 100,
            expected: 101,
        })
    ));
    assert!(matches!(
        channel.admit_bytes(CmeMdpFeed::A, &after_gap),
        Ok(CmeMdpChannelAdmission::Gap {
            expected: 101,
            received: 102,
            missing: 1,
            ..
        })
    ));
    assert!(matches!(
        channel.admit_bytes(CmeMdpFeed::B, &while_recovering),
        Ok(CmeMdpChannelAdmission::AwaitingRecovery {
            expected: 101,
            received: 101,
            ..
        })
    ));
    assert_eq!(channel.duplicate_count(), 1);
    assert_eq!(channel.gap_count(), 1);
}

#[test]
fn cme_channel_restart_discards_previous_sequence_and_fault_evidence() {
    let mut channel = CmeMdpChannelSequencer::new();
    let first = packet(7, 1);
    let gap = packet(9, 2);

    channel.admit_bytes(CmeMdpFeed::A, &first).unwrap();
    channel.admit_bytes(CmeMdpFeed::A, &gap).unwrap();
    assert!(channel.recovery_required());

    channel.reset();
    assert_eq!(channel.next_sequence(), None);
    assert_eq!(channel.last_sequence(), None);
    assert_eq!(channel.duplicate_count(), 0);
    assert_eq!(channel.gap_count(), 0);
    assert!(!channel.recovery_required());
    assert!(matches!(
        channel.admit_bytes(CmeMdpFeed::B, &packet(1, 3)),
        Ok(CmeMdpChannelAdmission::First { .. })
    ));
}

#[test]
fn cme_fault_matrix_replay_has_a_stable_bounded_transcript() {
    let mut transcript = AdapterReplayTranscript::<8>::new(
        "cme-mdp3-channel310-mbp-template46",
        "channel-duplicate-gap-restart",
    );
    let mut channel = CmeMdpChannelSequencer::new();
    let observations = [
        (CmeMdpFeed::A, 100, 1_u16),
        (CmeMdpFeed::B, 100, 2_u16),
        (CmeMdpFeed::A, 102, 3_u16),
        (CmeMdpFeed::B, 101, 4_u16),
    ];

    for (feed, sequence, output_kind) in observations {
        let bytes = packet(sequence, output_kind as u8);
        transcript
            .record_input(u64::from(sequence), &bytes)
            .unwrap();
        let admission = channel.admit_bytes(feed, &bytes).unwrap();
        if admission.is_admitted() {
            transcript
                .record_output(u64::from(sequence), output_kind, &[1])
                .unwrap();
        } else {
            transcript
                .record_rejection(u64::from(sequence), output_kind)
                .unwrap();
        }
    }

    let summary = transcript.summary();
    assert_eq!(summary.input_records, 4);
    assert_eq!(summary.output_records, 1);
    assert_eq!(summary.rejection_records, 3);
    assert_ne!(summary.outcome_digest, 0);
}
