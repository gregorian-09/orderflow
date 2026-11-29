//! Schema-selected group dimensions, rollback, and CME composition.
//!
//! Test cases include
//! `counts_use_the_selected_width_and_byte_order_without_consuming_the_next_group`,
//! `every_truncated_prefix_and_both_budget_failures_preserve_a_nonzero_cursor`,
//! `maximum_counts_and_zero_width_entries_remain_bounded_by_entry_count`,
//! `empty_group_leaves_following_data_untouched`, among related boundary cases. The file is grouped
//! under `crates/of_adapters/tests/protocols`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use of_adapters::{
    BinaryByteOrder as Order, ByteCursor, CmeMdpChannel310BookProfile, CmeMdpMbpEntryLayout,
    CmeMdpMbpIncremental, CmeMdpMbpIncrementalLayout, CmeMdpUdpPacket, SbeDecodeError,
    SbeGroupCountWidth as Width, SbeGroupLimits, SbeRepeatingGroup, SbeRepeatingGroupCursor,
    SbeVariableData, SbeVariableDataLength,
};

fn dimensions(block: u16, count: u16, width: Width, order: Order) -> Vec<u8> {
    let mut bytes = match order {
        Order::LittleEndian => block.to_le_bytes().to_vec(),
        Order::BigEndian => block.to_be_bytes().to_vec(),
    };
    match width {
        Width::U8 => bytes.push(u8::try_from(count).unwrap()),
        Width::U16 => bytes.extend_from_slice(&match order {
            Order::LittleEndian => count.to_le_bytes(),
            Order::BigEndian => count.to_be_bytes(),
        }),
        _ => unreachable!(),
    }
    bytes
}

#[test]
fn counts_use_the_selected_width_and_byte_order_without_consuming_the_next_group() {
    for order in [Order::LittleEndian, Order::BigEndian] {
        for width in [Width::U8, Width::U16] {
            // The first payload byte must never become the high count byte.
            let mut bytes = dimensions(2, 2, width, order);
            let entry_start = bytes.len();
            bytes.extend_from_slice(&[0x88, 0x99, 0xaa, 0xbb]);
            bytes.extend_from_slice(&dimensions(1, 1, width, order));
            bytes.push(42);
            let mut cursor = ByteCursor::new(&bytes);
            let limits = SbeGroupLimits::new(2, 4).unwrap();
            let first =
                SbeRepeatingGroup::decode_with_count_width(&mut cursor, order, limits, width)
                    .unwrap();
            let mut entries = first.entries();
            let entry = entries.next().unwrap();
            assert_eq!(entry.bytes(), &[0x88, 0x99]);
            assert_eq!(entry.bytes().as_ptr(), bytes[entry_start..].as_ptr());
            assert_eq!(entries.next().unwrap().bytes(), &[0xaa, 0xbb]);
            assert!(entries.next().is_none());
            let second =
                SbeRepeatingGroup::decode_with_count_width(&mut cursor, order, limits, width)
                    .unwrap();
            assert_eq!(second.entries().next().unwrap().bytes(), &[42]);
            assert!(cursor.is_empty());
        }
    }
}

#[test]
fn every_truncated_prefix_and_both_budget_failures_preserve_a_nonzero_cursor() {
    for width in [Width::U8, Width::U16] {
        let mut bytes = vec![99];
        bytes.extend_from_slice(&dimensions(2, 2, width, Order::LittleEndian));
        bytes.extend_from_slice(&[1, 2, 3, 4]);
        for end in 1..bytes.len() {
            let mut cursor = ByteCursor::new(&bytes[..end]);
            cursor.skip(1).unwrap();
            assert!(
                SbeRepeatingGroup::decode_with_count_width(
                    &mut cursor,
                    Order::LittleEndian,
                    SbeGroupLimits::new(2, 4).unwrap(),
                    width,
                )
                .is_err(),
                "accepted truncated prefix {end} for {width:?}"
            );
            assert_eq!(cursor.position(), 1);
            assert_eq!(cursor.remaining_bytes(), &bytes[1..end]);
        }
        for limits in [
            SbeGroupLimits::new(1, 4).unwrap(),
            SbeGroupLimits::new(2, 3).unwrap(),
        ] {
            let mut cursor = ByteCursor::new(&bytes);
            cursor.skip(1).unwrap();
            assert!(matches!(
                SbeRepeatingGroup::decode_with_count_width(
                    &mut cursor,
                    Order::LittleEndian,
                    limits,
                    width,
                ),
                Err(SbeDecodeError::GroupLimitExceeded { .. })
            ));
            assert_eq!(cursor.position(), 1);
        }
    }
}

#[test]
fn maximum_counts_and_zero_width_entries_remain_bounded_by_entry_count() {
    for (width, count) in [(Width::U8, 255), (Width::U16, 65535)] {
        let bytes = dimensions(0, count, width, Order::LittleEndian);
        let mut cursor = ByteCursor::new(&bytes);
        let group = SbeRepeatingGroup::decode_with_count_width(
            &mut cursor,
            Order::LittleEndian,
            SbeGroupLimits::new(usize::from(count), 1).unwrap(),
            width,
        )
        .unwrap();
        assert_eq!(group.len(), usize::from(count));
        assert_eq!(group.entries().count(), usize::from(count));
        assert!(cursor.is_empty());
        let mut cursor = ByteCursor::new(&bytes);
        assert!(SbeRepeatingGroup::decode_with_count_width(
            &mut cursor,
            Order::LittleEndian,
            SbeGroupLimits::new(usize::from(count) - 1, 1).unwrap(),
            width,
        )
        .is_err());
        assert_eq!(cursor.position(), 0);
    }
}

#[test]
fn empty_group_leaves_following_data_untouched() {
    for width in [Width::U8, Width::U16] {
        let mut bytes = dimensions(32, 0, width, Order::LittleEndian);
        bytes.push(77);
        let mut cursor = ByteCursor::new(&bytes);
        let group = SbeRepeatingGroup::decode_with_count_width(
            &mut cursor,
            Order::LittleEndian,
            SbeGroupLimits::new(1, 1).unwrap(),
            width,
        )
        .unwrap();
        assert!(group.is_empty());
        assert_eq!(cursor.remaining_bytes(), &[77]);
    }
}

#[test]
fn nested_group_and_variable_tails_keep_their_own_count_widths() {
    let bytes = [
        1, 0, 2, // outer: uint8 count, one fixed byte per entry
        7, 1, 0, 1, 0, 42, 1, b'A', // uint16 nested count, then variable data
        8, 1, 0, 1, 0, 43, 0, // second entry
        99,
    ];
    let limits = SbeGroupLimits::new(2, 8).unwrap();
    let mut outer = SbeRepeatingGroupCursor::decode_with_count_width(
        &bytes,
        Order::LittleEndian,
        limits,
        Width::U8,
    )
    .unwrap();
    for (fixed, nested_value, variable) in [(7, 42, &b"A"[..]), (8, 43, &b""[..])] {
        assert_eq!(outer.next_fixed().unwrap().unwrap().bytes(), &[fixed]);
        let mut tail = outer.entry_tail_cursor().unwrap();
        let nested = SbeRepeatingGroup::decode_with_count_width(
            &mut tail,
            Order::LittleEndian,
            limits,
            Width::U16,
        )
        .unwrap();
        assert_eq!(nested.entries().next().unwrap().bytes(), &[nested_value]);
        assert_eq!(
            SbeVariableData::decode(&mut tail, Order::LittleEndian, SbeVariableDataLength::U8, 1,)
                .unwrap()
                .bytes(),
            variable
        );
        outer.finish_entry(tail.position()).unwrap();
    }
    assert!(outer.is_complete());
    assert_eq!(outer.into_cursor().unwrap().remaining_bytes(), &[99]);
}

#[test]
fn legacy_decode_preserves_its_uint16_count_and_error_cursor_contract() {
    let bytes = [1, 0, 1, 0, 42];
    let mut cursor = ByteCursor::new(&bytes);
    assert_eq!(
        SbeRepeatingGroup::decode(
            &mut cursor,
            Order::LittleEndian,
            SbeGroupLimits::new(1, 1).unwrap(),
        )
        .unwrap()
        .entries()
        .next()
        .unwrap()
        .bytes(),
        &[42]
    );
    let mut cursor = ByteCursor::new(&bytes[..4]);
    assert!(SbeRepeatingGroup::decode(
        &mut cursor,
        Order::LittleEndian,
        SbeGroupLimits::new(1, 1).unwrap(),
    )
    .is_err());
    assert_eq!(cursor.position(), 4);
}

// Explicit synthetic schema layout; this is not a captured CME deployment fixture.
fn cme_message(width: Width) -> Vec<u8> {
    let mut bytes = vec![0; 2];
    for field in [16_u16, 46, 1, 13] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(&123_u64.to_le_bytes());
    bytes.extend_from_slice(&[0x80, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend_from_slice(&dimensions(32, 1, width, Order::LittleEndian));
    bytes.extend_from_slice(&5000_i64.to_le_bytes());
    bytes.extend_from_slice(&7_i32.to_le_bytes());
    bytes.extend_from_slice(&42_i32.to_le_bytes());
    bytes.extend_from_slice(&11_u32.to_le_bytes());
    bytes.extend_from_slice(&2_i32.to_le_bytes());
    bytes.extend_from_slice(&[1, 0, b'0', 0, 0, 0, 0, 0]);
    // A following group is deliberately retained for a separate MBO decoder.
    bytes.extend_from_slice(&[24, 0, 0]);
    let len = u16::try_from(bytes.len()).unwrap();
    bytes[..2].copy_from_slice(&len.to_le_bytes());
    bytes
}

fn layout() -> CmeMdpMbpIncrementalLayout {
    CmeMdpMbpIncrementalLayout::new(
        16,
        0,
        8,
        CmeMdpMbpEntryLayout::new(32, 0, 8, 12, 16, 20, 24, 25, 26),
    )
}

#[test]
fn cme_canonical_packet_decodes_uint8_groups_without_consuming_mbo_or_next_message() {
    let mut bytes = 10_u32.to_le_bytes().to_vec();
    bytes.extend_from_slice(&130_u64.to_le_bytes());
    bytes.extend_from_slice(&cme_message(Width::U8));
    bytes.extend_from_slice(&cme_message(Width::U8));
    let packet = CmeMdpUdpPacket::decode(&bytes).unwrap();
    let mut count = 0;
    for message in packet.wire_messages() {
        let message = message.unwrap();
        let refresh = CmeMdpMbpIncremental::decode_with_count_width(
            message,
            CmeMdpChannel310BookProfile::new(),
            layout(),
            SbeGroupLimits::new(4, 128).unwrap(),
            Width::U8,
        )
        .unwrap();
        assert_eq!(refresh.match_event_indicator(), 0x80);
        assert_eq!(refresh.transact_time_ns(), 123);
        assert_eq!(refresh.len(), 1);
        let entry = refresh.entries().next().unwrap().unwrap();
        assert_eq!(entry.security_id, 42);
        assert_eq!(entry.rpt_seq, 11);
        assert_eq!(entry.into_update().unwrap().value.quantity, 7);
        assert_eq!(refresh.trailing_bytes(), &[24, 0, 0]);
        assert!(CmeMdpMbpIncremental::decode(
            message,
            CmeMdpChannel310BookProfile::new(),
            layout(),
            SbeGroupLimits::new(4, 128).unwrap(),
        )
        .is_err());
        count += 1;
    }
    assert_eq!(count, 2);
}
