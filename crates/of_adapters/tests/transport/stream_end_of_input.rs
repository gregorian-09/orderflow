//! Tests end-of-input handling for length-framed stream decoding.
//!
//! Every split point is exercised to distinguish complete frames from truncated prefixes, while
//! verifying that errors preserve buffered bytes and parser cursors for retry or diagnosis. These
//! cases cover protocol framing behavior above the shared stream socket transport.

use of_adapters::{BinaryByteOrder, FramingError, LengthPrefixedFramer};

fn append_prefix(bytes: &mut Vec<u8>, length: u64, width: usize, order: BinaryByteOrder) {
    match order {
        BinaryByteOrder::BigEndian => bytes.extend_from_slice(&length.to_be_bytes()[8 - width..]),
        BinaryByteOrder::LittleEndian => bytes.extend_from_slice(&length.to_le_bytes()[..width]),
    }
}

#[test]
fn every_split_detects_truncation_without_consuming_or_corrupting_buffered_frames() {
    for width in [1, 2, 4, 8] {
        for order in [BinaryByteOrder::BigEndian, BinaryByteOrder::LittleEndian] {
            let mut wire = Vec::new();
            for payload in [&b""[..], b"ABC", b"Z"] {
                append_prefix(&mut wire, payload.len() as u64, width, order);
                wire.extend_from_slice(payload);
            }
            let boundaries = [0, width, 2 * width + 3, wire.len()];
            for split in 0..=wire.len() {
                let mut storage = [0xa5; 64];
                let mut framer = LengthPrefixedFramer::new(&mut storage, width, order, 3).unwrap();
                framer.push(&wire[..split]).unwrap();
                let expected = if boundaries.contains(&split) {
                    Ok(())
                } else {
                    let (offset, payload_len) = if split < width {
                        (0, 0)
                    } else if split < 2 * width + 3 {
                        (width, 3)
                    } else {
                        (2 * width + 3, 1)
                    };
                    let available = split - offset;
                    if available < width {
                        Err(FramingError::TruncatedPrefix {
                            offset,
                            available,
                            required: width,
                        })
                    } else {
                        Err(FramingError::TruncatedPayload {
                            offset,
                            available: available - width,
                            required: payload_len,
                        })
                    }
                };
                for _ in 0..2 {
                    assert_eq!(
                        framer.validate_end_of_input(),
                        expected,
                        "width={width} order={order:?} split={split}"
                    );
                    assert_eq!(framer.buffered_len(), split);
                }
                // Completing the same stream must retain every preceding frame.
                framer.push(&wire[split..]).unwrap();
                assert_eq!(framer.validate_end_of_input(), Ok(()));
                for payload in [&b""[..], b"ABC", b"Z"] {
                    assert_eq!(framer.next_frame().unwrap().unwrap().payload(), payload);
                }
                assert!(framer.next_frame().unwrap().is_none());
                assert_eq!(framer.validate_end_of_input(), Ok(()));
            }
        }
    }
}

#[test]
fn errors_use_offsets_relative_to_unconsumed_bytes_after_compaction() {
    let mut storage = [0; 16];
    let mut framer =
        LengthPrefixedFramer::new(&mut storage, 2, BinaryByteOrder::BigEndian, 4).unwrap();
    framer.push(&[0, 1, b'A', 0]).unwrap();
    assert_eq!(
        framer.validate_end_of_input(),
        Err(FramingError::TruncatedPrefix {
            offset: 3,
            available: 1,
            required: 2
        })
    );
    assert_eq!(framer.next_frame().unwrap().unwrap().payload(), b"A");
    assert_eq!(
        framer.validate_end_of_input(),
        Err(FramingError::TruncatedPrefix {
            offset: 0,
            available: 1,
            required: 2
        })
    );
    framer.push(&[2, b'B']).unwrap(); // Compacts the consumed A frame.
    assert_eq!(
        framer.validate_end_of_input(),
        Err(FramingError::TruncatedPayload {
            offset: 0,
            available: 1,
            required: 2
        })
    );
    framer.push(b"C").unwrap();
    assert_eq!(framer.validate_end_of_input(), Ok(()));
    assert_eq!(framer.next_frame().unwrap().unwrap().payload(), b"BC");
    framer.push(&[0]).unwrap();
    framer.reset();
    assert_eq!(framer.validate_end_of_input(), Ok(()));
}

#[test]
fn invalid_lengths_after_complete_frames_take_precedence_over_truncation() {
    let mut storage = [0; 16];
    let mut framer =
        LengthPrefixedFramer::new(&mut storage, 1, BinaryByteOrder::BigEndian, 3).unwrap();
    framer.push(&[1, b'A', 4]).unwrap();
    let oversized = Err(FramingError::FrameTooLarge {
        length: 4,
        max_payload_len: 3,
    });
    assert_eq!(framer.validate_end_of_input(), oversized);
    assert_eq!(framer.next_frame().unwrap().unwrap().payload(), b"A");
    assert_eq!(framer.validate_end_of_input(), oversized);
    assert!(matches!(
        framer.next_frame(),
        Err(FramingError::FrameTooLarge { length: 4, .. })
    ));

    let mut wide_storage = [0; 16];
    let mut wide =
        LengthPrefixedFramer::new(&mut wide_storage, 8, BinaryByteOrder::LittleEndian, 8).unwrap();
    wide.push(&u64::MAX.to_le_bytes()).unwrap();
    let error = wide.validate_end_of_input().unwrap_err();
    assert!(matches!(
        error,
        FramingError::FrameTooLarge { .. } | FramingError::LengthOverflow { .. }
    ));
    assert!(matches!(wide.next_frame(), Err(next) if next == error));
}

#[cfg(feature = "soupbintcp")]
#[test]
fn complete_framing_does_not_certify_soup_packet_semantics() {
    use of_adapters::soupbintcp::{SoupBinTcpDecodeError, SoupBinTcpFramer};

    let mut storage = [0; 4];
    let mut framer = SoupBinTcpFramer::new(&mut storage, 1).unwrap();
    framer.push(&[0, 0]).unwrap(); // Complete length prefix, missing packet type.
    assert_eq!(framer.validate_end_of_input(), Ok(()));
    assert_eq!(
        framer.next_packet(),
        Err(SoupBinTcpDecodeError::EmptyPacket)
    );
}

#[cfg(feature = "soupbintcp")]
#[test]
fn soup_replay_reports_a_truncated_final_packet_then_decodes_after_retry() {
    use of_adapters::soupbintcp::{SoupBinTcpDecodeError, SoupBinTcpFramer, SoupBinTcpPacketType};

    let mut storage = [0; 16];
    let mut framer = SoupBinTcpFramer::new(&mut storage, 3).unwrap();
    // One heartbeat and a sequenced XYZ payload split across one-byte reads.
    for byte in [0, 1, b'H', 0, 4, b'S', b'X', b'Y'] {
        framer.push(&[byte]).unwrap();
    }
    let truncated = Err(SoupBinTcpDecodeError::Framing(
        FramingError::TruncatedPayload {
            offset: 3,
            available: 3,
            required: 4,
        },
    ));
    assert_eq!(framer.validate_end_of_input(), truncated);
    assert_eq!(framer.validate_end_of_input(), truncated);
    let heartbeat = framer.next_packet().unwrap().unwrap();
    assert_eq!(
        heartbeat.packet_type(),
        SoupBinTcpPacketType::ServerHeartbeat
    );
    assert!(framer.next_packet().unwrap().is_none());
    framer.push(b"Z").unwrap();
    assert_eq!(framer.validate_end_of_input(), Ok(()));
    assert_eq!(
        framer
            .next_packet()
            .unwrap()
            .unwrap()
            .sequenced_data()
            .unwrap(),
        b"XYZ"
    );
    assert!(framer.next_packet().unwrap().is_none());
    assert_eq!(framer.validate_end_of_input(), Ok(()));
}
