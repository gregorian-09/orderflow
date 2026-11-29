//! Independent price-map oracle for stateful order lifecycle normalization.
//!
//! Key declarations and helpers are `recovery_evidence`, `symbol`, `config`, `header`, `add`, plus
//! related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer` beside `book`, `publication`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use std::collections::BTreeMap;
#[path = "testing/recovery_evidence.rs"]
mod recovery_evidence;
fn symbol() -> SymbolId {
    SymbolId {
        venue: "NASDAQ".into(),
        symbol: "AAPL".into(),
    }
}
fn config(events: usize) -> ItchNormalizationConfig {
    ItchNormalizationConfig::new(
        vec![ItchSymbolMapping::new(
            1,
            *b"AAPL    ",
            symbol(),
            FixedPointScale::new(4).unwrap(),
            FixedPointScale::new(0).unwrap(),
        )
        .unwrap()],
        0,
        3,
        events,
    )
    .unwrap()
}
fn header(kind: u8) -> Vec<u8> {
    let mut b = vec![0; 11];
    b[0] = kind;
    b[2] = 1;
    b
}
fn add(reference: u64, side: u8, price: u32, shares: u32) -> Vec<u8> {
    let mut b = header(b'A');
    b.extend_from_slice(&reference.to_be_bytes());
    b.push(side);
    b.extend_from_slice(&shares.to_be_bytes());
    b.extend_from_slice(b"AAPL    ");
    b.extend_from_slice(&price.to_be_bytes());
    b
}
#[test]
fn checked_scaling_rejects_precision_loss_and_overflow_without_saturation() {
    for (raw, source, target, expected) in [
        (
            100_001,
            10_000,
            2,
            Err(ItchNormalizationError::InexactScale),
        ),
        (100_000, 10_000, 6, Ok(10_000_000)),
        (u64::MAX, 1, 18, Err(ItchNormalizationError::Overflow)),
        (i64::MAX as u64, 1, 0, Ok(i64::MAX)),
        (
            i64::MAX as u64 + 1,
            1,
            0,
            Err(ItchNormalizationError::Overflow),
        ),
    ] {
        assert_eq!(
            Normalizer::scaled(raw, source, FixedPointScale::new(target).unwrap()),
            expected
        );
    }
}
#[test]
fn duplicate_identity_and_invalid_epoch_are_rejected_before_construction() {
    let mapping = config(32).mappings.remove(0);
    assert!(
        ItchNormalizationConfig::new(vec![mapping.clone(), mapping.clone()], 0, 3, 32).is_err()
    );
    assert!(ItchNormalizationConfig::new(vec![mapping.clone()], 18_000_000_000_000, 3, 32).is_ok());
    assert!(ItchNormalizationConfig::new(vec![mapping.clone()], u64::MAX, 3, 32).is_err());
    assert!(ItchNormalizationConfig::new(vec![mapping], 0, 0, 32).is_err());
}
#[test]
fn generated_lifecycles_match_an_independent_per_price_reference_after_every_message() {
    let mut state = Normalizer::new(config(256), 16).unwrap();
    state.subscription(&symbol(), 3).unwrap();
    let mut source = ItchOrderBook::new(16).unwrap();
    let mut orders = BTreeMap::<u64, (u8, u32, u32)>::new();
    let mut consumer = BTreeMap::<(usize, u16), (i64, i64)>::new();
    for sequence in 1..=120u64 {
        let payload = if orders.len() >= 8 || (sequence % 3 == 0 && !orders.is_empty()) {
            let reference = *orders.keys().next().unwrap();
            orders.remove(&reference);
            let mut wire = header(b'D');
            wire.extend_from_slice(&reference.to_be_bytes());
            wire
        } else {
            let side = if sequence % 2 == 0 { b'B' } else { b'S' };
            let price = 100_000 + (sequence % 7) as u32 * 100;
            let shares = 1 + (sequence % 9) as u32;
            orders.insert(sequence, (side, price, shares));
            add(sequence, side, price, shares)
        };
        state
            .begin(ServiceCommit {
                session: *b"SESSION001",
                generation: 1,
                previous: Some(sequence - 1),
                snapshot: sequence - 1,
                received_ns: sequence,
            })
            .unwrap();
        state.baseline(&source).unwrap();
        let transition = source
            .apply_message_detailed(&decode_itch5(&payload).unwrap())
            .unwrap();
        state
            .message(
                ServiceMessage {
                    sequence,
                    received_ns: sequence,
                    retransmission: false,
                },
                &payload,
                Some(transition),
                &ItchNoAggressor,
            )
            .unwrap();
        let mut out = Vec::new();
        state.final_book(&source).unwrap();
        state.finalize(sequence, &mut out).unwrap();
        state.finish(&mut out);
        for event in out {
            let RawEvent::Book(book) = event else {
                panic!("order-only scenario emitted a trade")
            };
            assert_eq!(book.sequence, sequence);
            let key = (usize::from(book.side == Side::Ask), book.level);
            if book.action == BookAction::Delete {
                consumer.remove(&key);
            } else {
                consumer.insert(key, (book.price, book.size));
            }
        }
        let mut prices = [BTreeMap::<u32, u64>::new(), BTreeMap::<u32, u64>::new()];
        for (side, price, shares) in orders.values() {
            *prices[usize::from(*side == b'S')]
                .entry(*price)
                .or_default() += u64::from(*shares);
        }
        let mut expected = BTreeMap::new();
        for (rank, (price, size)) in prices[0].iter().rev().take(3).enumerate() {
            expected.insert((0, rank as u16), (i64::from(*price), *size as i64));
        }
        for (rank, (price, size)) in prices[1].iter().take(3).enumerate() {
            expected.insert((1, rank as u16), (i64::from(*price), *size as i64));
        }
        assert_eq!(consumer, expected, "after application sequence {sequence}");
    }
}
