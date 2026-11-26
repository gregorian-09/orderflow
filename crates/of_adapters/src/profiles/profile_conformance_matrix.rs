//! Cross-profile conformance checks for the exact Nasdaq and CME boundaries.
//!
//! These tests deliberately share only evidence and transcript mechanics. The
//! wire assumptions remain independent so a passing CME scenario cannot mask a
//! Nasdaq endian, message-length, or payload-lifetime regression.

use super::*;

#[cfg(feature = "nasdaq_itch")]
use crate::itch::{ItchMessage, NasdaqItch5Codec};

fn cme_packet(sequence: u32) -> [u8; 30] {
    let mut packet = [0_u8; 30];
    packet[..4].copy_from_slice(&sequence.to_le_bytes());
    packet[4..12].copy_from_slice(&1_000_u64.to_le_bytes());
    packet[12..14].copy_from_slice(&16_u16.to_le_bytes());
    packet[14..16].copy_from_slice(&8_u16.to_le_bytes());
    packet[16..18].copy_from_slice(&CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID.to_le_bytes());
    packet[18..20].copy_from_slice(&CME_MDP_CORE_SCHEMA_ID.to_le_bytes());
    packet[20..22].copy_from_slice(&CME_MDP_CHANNEL_310_SCHEMA_VERSION.to_le_bytes());
    packet[22..30].fill(0);
    packet
}

#[cfg(feature = "nasdaq_itch")]
fn nasdaq_add_order() -> [u8; 36] {
    let mut message = [0_u8; 36];
    message[0] = b'A';
    message[1..3].copy_from_slice(&0x0102_u16.to_be_bytes());
    message[3..5].copy_from_slice(&0x0304_u16.to_be_bytes());
    message[5..11].copy_from_slice(&[0, 0, 0, 1, 2, 3]);
    message[11..19].copy_from_slice(&0x0102_0304_0506_0708_u64.to_be_bytes());
    message[19] = b'B';
    message[20..24].copy_from_slice(&100_u32.to_be_bytes());
    message[24..32].copy_from_slice(b"AAPL    ");
    message[32..36].copy_from_slice(&1_234_500_u32.to_be_bytes());
    message
}

#[test]
fn cme_profile_preserves_little_endian_packet_and_sbe_boundaries() {
    let mut channel = CmeMdpChannelSequencer::new();
    let bytes = cme_packet(10);
    let admission = channel
        .admit_bytes(CmeMdpFeed::A, &bytes)
        .expect("synthetic CME packet must decode");
    let packet = admission.packet().expect("first packet is admitted");
    let message = packet
        .messages()
        .next()
        .expect("one SBE message is present")
        .expect("SBE message must decode");

    assert_eq!(message.header().block_length(), 8);
    assert_eq!(
        message.header().template_id(),
        CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID
    );
    assert_eq!(message.header().schema_id(), CME_MDP_CORE_SCHEMA_ID);
    assert_eq!(
        message.header().version(),
        CME_MDP_CHANNEL_310_SCHEMA_VERSION
    );
    assert_eq!(packet.sequence(), 10);
    assert_eq!(
        CmeMdpChannel310BookProfile::new()
            .validate_message(message, 8)
            .unwrap()
            .template_id(),
        CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID
    );
}

#[cfg(feature = "nasdaq_itch")]
#[test]
fn nasdaq_profile_preserves_big_endian_payload_and_borrowed_fields() {
    let bytes = nasdaq_add_order();
    let decoded = NasdaqItch5Codec::new().decode(&bytes).unwrap();
    let ItchMessage::AddOrder(message) = decoded else {
        panic!("expected ITCH add order");
    };

    assert_eq!(message.header.stock_locate, 0x0102);
    assert_eq!(message.header.tracking_number, 0x0304);
    assert_eq!(message.order_reference_number, 0x0102_0304_0506_0708);
    assert_eq!(message.stock, b"AAPL    ");
    assert_eq!(message.price, 1_234_500);
    assert_eq!(message.stock.as_ptr(), bytes[24..32].as_ptr());
}

#[cfg(feature = "nasdaq_itch")]
#[test]
fn nasdaq_fixture_replay_produces_bounded_evidence() {
    let bytes = nasdaq_add_order();
    let mut transcript =
        AdapterReplayTranscript::<2>::new("nasdaq-totalview-itch5-soupbintcp", "payload-add-order");
    transcript.record_input(1, &bytes).unwrap();
    let message = NasdaqItch5Codec::new().decode(&bytes).unwrap();
    transcript
        .record_output(
            1,
            u16::from(message.message_type().as_byte()),
            message.header().timestamp_ns.to_le_bytes().as_slice(),
        )
        .unwrap();

    let summary = transcript.summary();
    assert_eq!(summary.input_records, 1);
    assert_eq!(summary.output_records, 1);
    assert_eq!(summary.rejection_records, 0);
    assert_ne!(summary.input_digest, 0);
    assert_ne!(summary.output_digest, 0);
}

#[test]
fn exact_profiles_keep_maturity_and_fixture_evidence_independent() {
    let cme = describe_adapter_protocol_profile("cme-mdp3-channel310-mbp-template46").unwrap();
    assert_eq!(cme.quality, AdapterQualityLevel::Experimental);
    assert!(cme.has_evidence(AdapterEvidenceKind::FixtureReplay));
    assert!(cme.has_evidence(AdapterEvidenceKind::Conformance));

    #[cfg(feature = "nasdaq_itch")]
    {
        let nasdaq =
            describe_adapter_protocol_profile("nasdaq-totalview-itch5-soupbintcp").unwrap();
        assert_eq!(nasdaq.quality, AdapterQualityLevel::Experimental);
        assert!(nasdaq.has_evidence(AdapterEvidenceKind::FixtureReplay));
        assert!(nasdaq.has_evidence(AdapterEvidenceKind::Conformance));
    }
}
