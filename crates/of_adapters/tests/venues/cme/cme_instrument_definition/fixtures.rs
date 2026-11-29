//! Synthetic schema-13 messages shared by the integration test modules.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/venues/cme/cme_instrument_definition` beside `decoding`, `pricing`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

pub(super) fn definition(security_id: i32, update_time_ns: u64) -> CmeMdpInstrumentDefinition {
    CmeMdpInstrumentDefinition::new(security_id, 7, 2, 10, update_time_ns, 17).unwrap()
}

pub(super) fn definition_message(
    template_id: u16,
    root_block_length: usize,
    action: u8,
    feed: &[u8],
    trailing_groups: &[u16],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    for field in [root_block_length as u16, template_id, 1, 13] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    let mut root = vec![0_u8; root_block_length];
    root[5] = action;
    root[6..14].copy_from_slice(&1234_u64.to_le_bytes());
    root[14] = 17;
    root[15..17].copy_from_slice(&7_i16.to_le_bytes());
    root[17] = 2;
    root[35..39].copy_from_slice(b"ESM6");
    root[39..55].fill(b' ');
    root[55..59].copy_from_slice(&42_i32.to_le_bytes());
    bytes.extend_from_slice(&root);
    bytes.extend_from_slice(&[9, 0, 0]); // NoEvents
    bytes.extend_from_slice(&[4, 0, 1]); // One NoMDFeedTypes entry
    bytes.extend_from_slice(feed);
    bytes.extend_from_slice(&[4, 0, 0]); // NoInstAttrib
    bytes.extend_from_slice(&[5, 0, 0]); // NoLotTypeRules
    for block_length in trailing_groups {
        bytes.extend_from_slice(&block_length.to_le_bytes());
        bytes.push(0);
    }
    bytes
}

pub(super) fn definition_with_eligibility(flags: u32) -> Vec<u8> {
    let mut wire = futures_definition(b'A', b"GBX\x0a");
    let root_length = usize::from(u16::from_le_bytes([wire[0], wire[1]]));
    let attributes_offset = 8 + root_length + 10;
    wire[attributes_offset + 2] = 1;
    wire.splice(
        attributes_offset + 3..attributes_offset + 3,
        flags.to_le_bytes(),
    );
    wire
}

pub(super) fn option_definition_with_underlying() -> Vec<u8> {
    let mut wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    let underlyings_offset = 8 + 221 + 3 + 7 + 3 + 3;
    wire[underlyings_offset + 2] = 1;
    let mut entry = Vec::with_capacity(24);
    entry.extend_from_slice(&901_i32.to_le_bytes());
    entry.extend_from_slice(b"ESH7                ");
    wire.splice(underlyings_offset + 3..underlyings_offset + 3, entry);
    wire
}

pub(super) fn spread_definition_with_leg() -> Vec<u8> {
    let mut wire = definition_message(56, 255, b'A', b"GBX\x0a", &[18]);
    let legs_offset = 8 + 255 + 3 + 7 + 3 + 3;
    wire[legs_offset + 2] = 1;
    let mut entry = Vec::with_capacity(18);
    entry.extend_from_slice(&902_i32.to_le_bytes());
    entry.extend_from_slice(&[2, 3]); // sell three leg contracts
    entry.extend_from_slice(&(-125_i64).to_le_bytes());
    entry.extend_from_slice(&1500_i32.to_le_bytes());
    wire.splice(legs_offset + 3..legs_offset + 3, entry);
    wire
}

pub(super) fn repo_definition_with_related_instrument() -> Vec<u8> {
    let mut wire = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    let related_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3;
    wire[related_offset + 2] = 1;
    let mut entry = Vec::with_capacity(32);
    entry.extend_from_slice(&903_i32.to_le_bytes());
    entry.extend_from_slice(b"REPO-AON            ");
    entry.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
    wire.splice(related_offset + 3..related_offset + 3, entry);
    wire
}

pub(super) fn repo_definition_with_underlying() -> Vec<u8> {
    let mut wire = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    let underlyings_offset = 8 + 276 + 3 + 7 + 3 + 3;
    wire[underlyings_offset + 2] = 1;
    let mut entry = vec![b' '; 118];
    entry[0..5].copy_from_slice(b"TBOND");
    entry[20..24].copy_from_slice(&905_i32.to_le_bytes());
    entry[24..36].copy_from_slice(b"US91282CJL63");
    entry[36..40].copy_from_slice(&4_i32.to_le_bytes());
    entry[40..52].copy_from_slice(b"UST 4.5 2033");
    entry[70..76].copy_from_slice(b"TBOND ");
    entry[78..80].copy_from_slice(b"US");
    entry[80..102].copy_from_slice(b"UNITED STATES TREASURY");
    entry[105] = 30;
    entry[106..108].copy_from_slice(&45_u16.to_le_bytes());
    entry[108..116].copy_from_slice(&0x2122_2324_2526_2728_u64.to_le_bytes());
    entry[116..118].copy_from_slice(&20_000_u16.to_le_bytes());
    wire.splice(underlyings_offset + 3..underlyings_offset + 3, entry);
    wire
}

pub(super) fn repo_definition_with_broken_date() -> Vec<u8> {
    let mut wire = repo_definition_with_related_instrument();
    let broken_dates_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3 + 3 + 32;
    wire[broken_dates_offset + 2] = 1;
    let mut entry = Vec::with_capacity(16);
    entry.extend_from_slice(&0x1112_1314_1516_1718_u64.to_le_bytes());
    entry.extend_from_slice(&904_i32.to_le_bytes());
    entry.extend_from_slice(&20_000_u16.to_le_bytes());
    entry.extend_from_slice(&20_030_u16.to_le_bytes());
    wire.splice(broken_dates_offset + 3..broken_dates_offset + 3, entry);
    wire
}

pub(super) fn futures_definition(action: u8, feed: &[u8]) -> Vec<u8> {
    definition_message(54, 224, action, feed, &[])
}
