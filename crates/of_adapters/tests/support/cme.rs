//! Canonical CME packet framing with the existing explicit synthetic MBP layout.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/support` beside `binance_snapshot_fixture`, `itch`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_adapters::{
    CmeMdpBufferedError, CmeMdpChannel310BookProfile, CmeMdpMbpEntryLayout, CmeMdpMbpIncremental,
    CmeMdpMbpIncrementalLayout, CmeMdpPacketApplication, CmeMdpRetainedPacket, SbeGroupLimits,
};

#[derive(Clone, Copy)]
pub struct Row {
    pub id: i32,
    pub rpt: u32,
    pub qty: i32,
    pub level: u8,
    pub action: u8,
}
pub fn row(id: i32, rpt: u32, qty: i32) -> Row {
    Row {
        id,
        rpt,
        qty,
        level: 1,
        action: 1,
    }
}
pub fn message(time: u64, rows: &[Row]) -> Vec<u8> {
    let mut bytes = vec![0; 2];
    for value in [16_u16, 46, 1, 13] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&time.to_le_bytes());
    bytes.extend_from_slice(&[128, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend_from_slice(&32_u16.to_le_bytes());
    bytes.extend_from_slice(&u16::try_from(rows.len()).unwrap().to_le_bytes());
    for row in rows {
        let mut raw = [0; 32];
        let price: i64 = if row.id == 7 { 100 } else { 200 };
        raw[0..8].copy_from_slice(&price.to_le_bytes());
        raw[8..12].copy_from_slice(&row.qty.to_le_bytes());
        raw[12..16].copy_from_slice(&row.id.to_le_bytes());
        raw[16..20].copy_from_slice(&row.rpt.to_le_bytes());
        raw[20..24].copy_from_slice(&1_i32.to_le_bytes());
        raw[24] = row.level;
        raw[25] = row.action;
        raw[26] = b'0';
        bytes.extend_from_slice(&raw);
    }
    let size = u16::try_from(bytes.len()).unwrap(); // CME MsgSize includes its own bytes.
    bytes[..2].copy_from_slice(&size.to_le_bytes());
    bytes
}
pub fn packet(sequence: u32, messages: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&sequence.to_le_bytes());
    bytes.extend_from_slice(&(u64::from(sequence) * 100).to_le_bytes());
    for message in messages {
        bytes.extend_from_slice(message);
    }
    bytes
}
pub fn update(sequence: u32) -> Vec<u8> {
    packet(
        sequence,
        &[message(
            u64::from(sequence) * 100,
            &[
                row(7, sequence, sequence as i32),
                row(9, sequence + 10, sequence as i32),
            ],
        )],
    )
}
pub fn decode<const CAPACITY: usize>(
    packet: CmeMdpRetainedPacket<'_>,
    app: &mut CmeMdpPacketApplication<'_, CAPACITY>,
) -> Result<(), CmeMdpBufferedError> {
    decode_entries(packet, app, false)
}
pub fn decode_scoped<const CAPACITY: usize>(
    packet: CmeMdpRetainedPacket<'_>,
    app: &mut CmeMdpPacketApplication<'_, CAPACITY>,
) -> Result<(), CmeMdpBufferedError> {
    decode_entries(packet, app, true)
}
fn decode_entries<const CAPACITY: usize>(
    packet: CmeMdpRetainedPacket<'_>,
    app: &mut CmeMdpPacketApplication<'_, CAPACITY>,
    scoped: bool,
) -> Result<(), CmeMdpBufferedError> {
    let mut count = 0;
    for message in packet.packet().wire_messages() {
        let refresh = CmeMdpMbpIncremental::decode(
            message?,
            CmeMdpChannel310BookProfile::new(),
            CmeMdpMbpIncrementalLayout::new(
                16,
                0,
                8,
                CmeMdpMbpEntryLayout::new(32, 0, 8, 12, 16, 20, 24, 25, 26),
            ),
            SbeGroupLimits::new(32, 1024).unwrap(),
        )?;
        for entry in refresh.entries() {
            let entry = entry?;
            if !scoped || app.contains_instrument(entry.security_id) {
                app.observe_entry(entry, refresh.transact_time_ns())?;
            }
        }
        count += 1;
    }
    if count == 0 {
        return Err(CmeMdpBufferedError::ProtocolRejected("empty book packet"));
    }
    Ok(())
}
