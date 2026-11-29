//! Schema-13 Market Recovery Snapshot wire decoding.
//!
//! Test cases include `decodes_boundary_and_borrowed_book_and_statistics_rows`,
//! `accepts_appended_root_and_entry_extensions_using_wire_stride`,
//! `rejects_wrong_template_truncated_groups_and_trailing_bytes`,
//! `rejects_invalid_book_row_fields_without_rejecting_statistics`, among related boundary cases.
//! The file is grouped under `crates/of_adapters/tests/venues/cme` beside `cme_buffered`,
//! `cme_instrument_definition`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use of_adapters::{
    BinaryByteOrder as Order, CmeMdpBufferedRecovery as Owner, CmeMdpMbpLevel as Level,
    CmeMdpMbpRecoverySession as Session, CmeMdpMbpRecoverySnapshot as Boundary,
    CmeMdpMbpSide as Side, CmeMdpRecoverySnapshotDecodeError as Error,
    CmeMdpRecoverySnapshotMessage as Snapshot, CmeMdpRetentionLimits as Limits, SbeGroupLimits,
    SbeMessage,
};

const ROOT_LENGTH: usize = 59;
const ENTRY_LENGTH: usize = 22;

fn put_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_i32(bytes: &mut [u8], offset: usize, value: i32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_u64(bytes: &mut [u8], offset: usize, value: u64) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

fn entry(kind: u8, level: i8, price: i64, quantity: i32, orders: i32) -> [u8; ENTRY_LENGTH] {
    let mut bytes = [0; ENTRY_LENGTH];
    bytes[0..8].copy_from_slice(&price.to_le_bytes());
    bytes[8..12].copy_from_slice(&quantity.to_le_bytes());
    bytes[12..16].copy_from_slice(&orders.to_le_bytes());
    bytes[16] = level.to_ne_bytes()[0];
    bytes[21] = kind;
    bytes
}

fn message(entries: &[[u8; ENTRY_LENGTH]]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + ROOT_LENGTH + 3 + ENTRY_LENGTH * entries.len());
    put_u16(&mut bytes, ROOT_LENGTH as u16);
    put_u16(&mut bytes, 52);
    put_u16(&mut bytes, 1);
    put_u16(&mut bytes, 13);
    let root_offset = bytes.len();
    bytes.resize(root_offset + ROOT_LENGTH, 0);
    put_u32(&mut bytes, root_offset, 401);
    put_u32(&mut bytes, root_offset + 4, 7);
    put_i32(&mut bytes, root_offset + 8, 12345);
    put_u32(&mut bytes, root_offset + 12, 89);
    put_u64(&mut bytes, root_offset + 16, 1_700_000_000_000_000_000);
    put_u16(&mut bytes, ENTRY_LENGTH as u16);
    bytes.push(u8::try_from(entries.len()).unwrap());
    for row in entries {
        bytes.extend_from_slice(row);
    }
    bytes
}

fn decode(bytes: &[u8]) -> Result<Snapshot<'_>, Error> {
    Snapshot::decode(
        SbeMessage::decode(bytes, Order::LittleEndian).unwrap(),
        SbeGroupLimits::new(16, 4096).unwrap(),
    )
}

#[test]
fn decodes_boundary_and_borrowed_book_and_statistics_rows() {
    let bytes = message(&[
        entry(b'0', 1, 100_000_000_000, 12, 3),
        entry(b'1', 1, 101_000_000_000, 14, 4),
        entry(b'2', 127, i64::MAX, i32::MAX, i32::MAX),
    ]);
    let snapshot = decode(&bytes).unwrap();
    assert_eq!(
        snapshot.boundary(),
        Boundary::new(12345, 401, 89, 1_700_000_000_000_000_000)
    );
    assert_eq!(snapshot.total_reports(), 7);
    assert_eq!(snapshot.len(), 3);

    let mut rows = snapshot.entries();
    let bid = rows.next().unwrap().unwrap();
    assert_eq!(
        bid.into_book_level().unwrap(),
        Some((
            Side::Bid,
            1,
            of_adapters::CmeMdpMbpLevel::new(100_000_000_000, 12, 3)
        ))
    );
    let offer = rows.next().unwrap().unwrap();
    assert_eq!(
        offer.into_book_level().unwrap(),
        Some((
            Side::Offer,
            1,
            of_adapters::CmeMdpMbpLevel::new(101_000_000_000, 14, 4)
        ))
    );
    assert_eq!(rows.next().unwrap().unwrap().into_book_level(), Ok(None));
    assert_eq!(rows.len(), 0);
}

#[test]
fn accepts_appended_root_and_entry_extensions_using_wire_stride() {
    let mut bytes = message(&[entry(b'0', 1, 100, 1, 1)]);
    bytes.splice(8 + ROOT_LENGTH..8 + ROOT_LENGTH, [0xaa, 0xbb]);
    bytes[0..2].copy_from_slice(&61_u16.to_le_bytes());
    bytes[8..10].copy_from_slice(&61_u16.to_le_bytes());
    bytes.splice(
        bytes.len() - ENTRY_LENGTH..bytes.len() - ENTRY_LENGTH,
        [0xcc, 0xdd],
    );
    let entry_length_offset = 8 + 61;
    bytes[entry_length_offset..entry_length_offset + 2].copy_from_slice(&24_u16.to_le_bytes());
    assert!(decode(&bytes).is_ok());
}

#[test]
fn rejects_wrong_template_truncated_groups_and_trailing_bytes() {
    let mut wrong = message(&[]);
    wrong[2..4].copy_from_slice(&46_u16.to_le_bytes());
    assert_eq!(decode(&wrong).unwrap_err(), Error::WrongProfile);

    let mut truncated = message(&[entry(b'0', 1, 1, 1, 1)]);
    truncated.pop();
    assert!(matches!(decode(&truncated), Err(Error::Sbe(_))));

    let mut trailing = message(&[]);
    trailing.push(0);
    assert_eq!(
        decode(&trailing).unwrap_err(),
        Error::TrailingBytes { remaining: 1 }
    );
}

#[test]
fn rejects_invalid_book_row_fields_without_rejecting_statistics() {
    let bytes = message(&[entry(b'0', 0, 1, 1, 1)]);
    let row = decode(&bytes).unwrap().entries().next().unwrap().unwrap();
    assert!(matches!(
        row.into_book_level(),
        Err(Error::InvalidBookLevel { .. })
    ));

    let bytes = message(&[entry(b'0', 1, 1, -1, 1)]);
    let row = decode(&bytes).unwrap().entries().next().unwrap().unwrap();
    assert!(matches!(
        row.into_book_level(),
        Err(Error::NegativeBookField { .. })
    ));

    let bytes = message(&[entry(b'2', 127, i64::MAX, i32::MAX, i32::MAX)]);
    let row = decode(&bytes).unwrap().entries().next().unwrap().unwrap();
    assert_eq!(row.into_book_level(), Ok(None));
}

#[test]
fn wire_snapshot_installs_and_releases_the_bounded_recovery_owner() {
    let mut initial = Session::<4>::new(12345, 4).unwrap();
    initial.mark_live(10, 80, 900).unwrap();
    let mut owner = Owner::new(
        310,
        1,
        10,
        &[initial],
        Limits::new(4, 4096, 1024, 1).unwrap(),
    )
    .unwrap();
    owner.begin_recovery().unwrap();

    let mut bytes = message(&[entry(b'0', 1, 100, 12, 3), entry(b'1', 1, 101, 14, 4)]);
    put_u32(&mut bytes, 8, 10);
    put_i32(&mut bytes, 16, 12345);
    put_u32(&mut bytes, 20, 80);
    put_u64(&mut bytes, 24, 900);
    let wire = decode(&bytes).unwrap();

    let mut bids = [Level::new(0, 0, 0); 4];
    let mut offers = [Level::new(0, 0, 0); 4];
    let plan = owner
        .prepare_wire_snapshot(wire, &mut bids, &mut offers)
        .unwrap();
    assert_eq!(plan.boundary(), Boundary::new(12345, 10, 80, 900));
    owner
        .recover_with_snapshots(&[plan], |_packet, _application| Ok(()))
        .unwrap();

    assert!(owner.sessions()[0].is_ready());
    assert_eq!(
        owner.sessions()[0].book().best_bid(),
        Some(Level::new(100, 12, 3))
    );
    assert_eq!(
        owner.sessions()[0].book().best_offer(),
        Some(Level::new(101, 14, 4))
    );
}

#[test]
fn failed_wire_snapshot_preparation_preserves_caller_buffers() {
    let bytes = message(&[entry(b'0', 1, 100, 12, 3), entry(b'0', 2, 99, 10, 2)]);
    let snapshot = decode(&bytes).unwrap();
    let mut bids = [Level::new(777, 8, 1)];
    let mut offers = [Level::new(888, 9, 2)];
    let before_bids = bids;
    let before_offers = offers;
    assert!(matches!(
        snapshot.copy_book_levels(&mut bids, &mut offers),
        Err(Error::BookBufferTooSmall { .. })
    ));
    assert_eq!(bids, before_bids);
    assert_eq!(offers, before_offers);
}
