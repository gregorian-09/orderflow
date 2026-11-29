//! Concrete R/H/Y/S/V/W and nonmetadata wire fixtures for composed metadata tests.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `binance_snapshot_fixture`, `cme`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

pub fn header(kind: u8, locate: u16) -> Vec<u8> {
    let mut bytes = vec![0; 11];
    bytes[0] = kind;
    bytes[1..3].copy_from_slice(&locate.to_be_bytes());
    bytes
}
pub fn directory(locate: u16, stock: &[u8; 8]) -> Vec<u8> {
    let mut bytes = header(b'R', locate);
    bytes.extend_from_slice(stock);
    bytes.extend_from_slice(b"QN");
    bytes.extend_from_slice(&100_u32.to_be_bytes());
    bytes.extend_from_slice(b"NC  PNN1N");
    bytes.extend_from_slice(&1_u32.to_be_bytes());
    bytes.push(b'N');
    assert_eq!(bytes.len(), 39);
    bytes
}
pub fn trading(locate: u16, stock: &[u8; 8], state: u8) -> Vec<u8> {
    let mut bytes = header(b'H', locate);
    bytes.extend_from_slice(stock);
    bytes.extend_from_slice(&[state, b' ']);
    bytes.extend_from_slice(b"T1  ");
    bytes
}
pub fn reg_sho(locate: u16, stock: &[u8; 8], action: u8) -> Vec<u8> {
    let mut bytes = header(b'Y', locate);
    bytes.extend_from_slice(stock);
    bytes.push(action);
    bytes
}
pub fn system(code: u8) -> Vec<u8> {
    let mut bytes = header(b'S', 0);
    bytes.push(code);
    bytes
}
pub fn levels() -> Vec<u8> {
    let mut bytes = header(b'V', 0);
    for price in [91_234_567_890_u64, 86_000_000_000, 80_000_000_000] {
        bytes.extend_from_slice(&price.to_be_bytes());
    }
    bytes
}
pub fn status(code: u8) -> Vec<u8> {
    let mut bytes = header(b'W', 0);
    bytes.push(code);
    bytes
}
pub fn nonmetadata() -> Vec<u8> {
    let mut bytes = header(b'A', 1);
    bytes.extend_from_slice(&1_u64.to_be_bytes());
    bytes.push(b'B');
    bytes.extend_from_slice(&100_u32.to_be_bytes());
    bytes.extend_from_slice(b"AAPL    ");
    bytes.extend_from_slice(&100_000_u32.to_be_bytes());
    bytes
}
