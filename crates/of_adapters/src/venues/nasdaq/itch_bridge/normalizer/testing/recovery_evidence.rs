//! Evidence publication, rollback and owner/revision invariants without transport.
//!
//! Test cases include `candidate_evidence_is_independent_and_never_visible_before_finish`,
//! `evidence_ownership_and_revision_exhaustion_do_not_alias_or_wrap`,
//! `invalid_configuration_preserves_an_accepted_projection_and_default_has_no_evidence_buffers`.
//! The file is grouped under `crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer/testing`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

fn baseline() -> (Normalizer, ItchOrderBook) {
    let mut state = Normalizer::new(config(16), 8).unwrap();
    state.subscription(&symbol(), 2).unwrap();
    state.enable_evidence(2).unwrap();
    let mut book = ItchOrderBook::new(8).unwrap();
    book.apply_message_detailed(&decode_itch5(&add(1, b'B', 100_000, 100)).unwrap())
        .unwrap();
    state
        .begin(ServiceCommit {
            session: *b"SESSION001",
            generation: 1,
            previous: None,
            snapshot: 10,
            received_ns: 100,
        })
        .unwrap();
    state.baseline(&book).unwrap();
    (state, book)
}

#[test]
fn candidate_evidence_is_independent_and_never_visible_before_finish() {
    let (mut state, mut book) = baseline();
    assert!(state.publication_revision().is_none());
    assert!(state.payloads().is_empty());
    let mut payload = header(b'E');
    payload.extend_from_slice(&1u64.to_be_bytes());
    payload.extend_from_slice(&25u32.to_be_bytes());
    payload.extend_from_slice(&7u64.to_be_bytes());
    let transition = book
        .apply_message_detailed(&decode_itch5(&payload).unwrap())
        .unwrap();
    state
        .message(
            ServiceMessage {
                sequence: 11,
                received_ns: 90,
                retransmission: true,
            },
            &payload,
            Some(transition),
            &ItchNoAggressor,
        )
        .unwrap();
    let mut output = Vec::new();
    state.final_book(&book).unwrap();
    state.finalize(11, &mut output).unwrap();
    assert!(state.publication_revision().is_none());
    assert!(state.payloads().is_empty());
    assert!(output.is_empty());
    state.finish(&mut output);
    let (baseline, current) = state.evidence_books(&symbol()).unwrap();
    assert_eq!(baseline.bids[0].size, 100);
    assert_eq!(current.bids[0].size, 75);
    assert_eq!(state.baseline_event_count(), 1);
    assert_eq!(state.payloads()[0].as_bytes(), payload);
    assert_eq!(state.payloads()[0].received_ns(), 90);
    assert!(state.payloads()[0].retransmission());
    assert_eq!(state.publication_revision(), Some(1));
    let old_payloads = state.payloads().to_vec();
    let mut staged = Vec::new();
    state
        .begin(ServiceCommit {
            session: *b"SESSION001",
            generation: 1,
            previous: Some(11),
            snapshot: 11,
            received_ns: 200,
        })
        .unwrap();
    state.baseline(&book).unwrap();
    state.finalize(11, &mut staged).unwrap();
    state.abort();
    assert!(staged.is_empty());
    assert_eq!(state.payloads(), old_payloads);
    assert_eq!(state.publication_revision(), Some(1));
    assert_eq!(
        state.evidence_books(&symbol()).unwrap(),
        (baseline, current)
    );
}

#[test]
fn evidence_ownership_and_revision_exhaustion_do_not_alias_or_wrap() {
    let (mut first, book) = baseline();
    let (second, _) = baseline();
    assert!(!std::sync::Arc::ptr_eq(
        first.evidence_context().unwrap(),
        second.evidence_context().unwrap()
    ));
    let mut output = Vec::new();
    first.finalize(10, &mut output).unwrap();
    first.finish(&mut output);
    let old = first.evidence_books(&symbol()).unwrap();
    first.evidence.as_mut().unwrap().revision = u64::MAX;
    assert_eq!(
        first.begin(ServiceCommit {
            session: *b"SESSION001",
            generation: 1,
            previous: Some(10),
            snapshot: 10,
            received_ns: 200
        }),
        Err(ItchNormalizationError::Capacity)
    );
    assert_eq!(first.publication_revision(), Some(u64::MAX));
    assert_eq!(first.evidence_books(&symbol()).unwrap(), old);
    assert_eq!(book.len(), 1);
}

#[test]
fn invalid_configuration_preserves_an_accepted_projection_and_default_has_no_evidence_buffers() {
    let mut state = Normalizer::new(config(16), 8).unwrap();
    assert!(state.evidence.is_none());
    assert!(state.enable_evidence(0).is_err());
    assert!(state.enable_evidence(65_537).is_err());
    assert!(state.evidence.is_none());
    let (mut state, _) = baseline();
    let mut output = Vec::new();
    state.finalize(10, &mut output).unwrap();
    state.finish(&mut output);
    let before = state.evidence_books(&symbol()).unwrap();
    assert!(state.enable_evidence(2).is_err());
    assert_eq!(state.evidence_books(&symbol()).unwrap(), before);
}
