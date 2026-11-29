//! Shared deterministic ITCH wire fixtures and recovery-state observations.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `binance_snapshot_fixture`, `cme`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_adapters::{ItchOrder, ItchOrderBookRecovery, RecoveryState, SequenceDomain};

pub fn add(reference: u64) -> Vec<u8> {
    let mut wire = vec![0; 11];
    wire[0] = b'A';
    wire[2] = 1; // Stock locate 1, big endian.
    wire.extend_from_slice(&reference.to_be_bytes());
    wire.push(b'B');
    wire.extend_from_slice(&100_u32.to_be_bytes());
    wire.extend_from_slice(b"AAPL    ");
    wire.extend_from_slice(&100_000_u32.to_be_bytes());
    wire
}

pub fn cancel(reference: u64) -> Vec<u8> {
    let mut wire = vec![0; 11];
    wire[0] = b'X';
    wire[2] = 1;
    wire.extend_from_slice(&reference.to_be_bytes());
    wire.extend_from_slice(&25_u32.to_be_bytes());
    wire
}

pub fn order(reference: u64, shares: u32) -> ItchOrder {
    ItchOrder {
        order_reference_number: reference,
        stock_locate: 1,
        buy_sell_indicator: b'B',
        shares,
        stock: *b"AAPL    ",
        price: 100_000,
        attribution: [b' '; 4],
        has_attribution: false,
    }
}

pub fn coordinator(capacity: usize) -> ItchOrderBookRecovery {
    ItchOrderBookRecovery::new(SequenceDomain::Channel, 8, capacity).unwrap()
}

#[derive(Debug, PartialEq, Eq)]
pub struct RecoverySnapshot {
    state: RecoveryState,
    last_sequence: Option<u64>,
    next_expected: Option<u64>,
    pending: usize,
    orders: Vec<ItchOrder>,
}

pub fn state(recovery: &ItchOrderBookRecovery) -> RecoverySnapshot {
    RecoverySnapshot {
        state: recovery.state(),
        last_sequence: recovery.last_sequence(),
        next_expected: recovery.next_expected(),
        pending: recovery.buffered_incrementals(),
        orders: recovery.order_book().iter().copied().collect(),
    }
}
