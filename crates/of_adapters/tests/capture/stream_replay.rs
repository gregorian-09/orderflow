//! Tests replay of captured stream chunks through bounded receive buffers.
//!
//! The cases verify byte order, chunk boundaries, partial delivery, independent cloning/rewinding,
//! and unchanged caller-buffer tails. They exercise the in-memory replay source used by stream
//! fixture workflows rather than a live network socket.

use of_adapters::{
    DatagramBatch, DatagramBatchLimits, StreamFixtureReplay, StreamReplayBufferError,
};

fn batch<'a, 'b>(chunks: &'a [&'b [u8]]) -> DatagramBatch<'a, 'b> {
    DatagramBatch::new(chunks, DatagramBatchLimits::new(16, 64, 128).unwrap()).unwrap()
}

#[test]
fn every_receive_width_preserves_chunks_bytes_and_untouched_buffer_tails() {
    let chunks: &[&[u8]] = &[b"", b"abcde", b"", b"fg", b"hijk", b""];
    for width in 1..=12 {
        let mut replay = StreamFixtureReplay::new(batch(chunks));
        let mut delivered = Vec::new();
        let mut bytes_left = 11;
        for (index, chunk) in chunks.iter().enumerate() {
            let mut offset = 0;
            loop {
                let mut buffer = [0xa5; 12];
                let expected = width.min(chunk.len() - offset);
                assert_eq!(replay.next_into(&mut buffer[..width]), Ok(Some(expected)));
                assert_eq!(&buffer[..expected], &chunk[offset..offset + expected]);
                assert!(buffer[expected..].iter().all(|byte| *byte == 0xa5));
                delivered.extend_from_slice(&buffer[..expected]);
                bytes_left -= expected;
                offset += expected;
                assert_eq!(replay.remaining_bytes(), bytes_left);
                assert_eq!(
                    replay.remaining_chunks(),
                    chunks.len() - index - usize::from(offset == chunk.len())
                );
                if offset == chunk.len() {
                    break;
                }
            }
        }
        assert_eq!(delivered, b"abcdefghijk");
        for _ in 0..2 {
            let mut buffer = [0xa5; 12];
            assert_eq!(replay.next_into(&mut buffer), Ok(None));
            assert_eq!(buffer, [0xa5; 12]);
        }
    }
}

#[test]
fn empty_buffer_errors_preserve_start_and_partial_cursor_for_retry() {
    let chunks: &[&[u8]] = &[b"", b"abc", b""];
    let mut replay = StreamFixtureReplay::new(batch(chunks));
    assert_eq!(replay.next_into(&mut []), Ok(Some(0)));
    for expected in b"abc" {
        let state = (replay.remaining_chunks(), replay.remaining_bytes());
        assert_eq!(replay.next_into(&mut []), Err(StreamReplayBufferError));
        assert_eq!((replay.remaining_chunks(), replay.remaining_bytes()), state);
        let mut buffer = [0];
        assert_eq!(replay.next_into(&mut buffer), Ok(Some(1)));
        assert_eq!(buffer[0], *expected);
    }
    assert_eq!(replay.remaining_bytes(), 0);
    assert_eq!(replay.remaining_chunks(), 1);
    assert_eq!(replay.next_into(&mut []), Ok(Some(0)));
    assert_eq!(replay.next_into(&mut []), Ok(None));
    let mut empty = StreamFixtureReplay::new(batch(&[]));
    assert_eq!(empty.next_into(&mut []), Ok(None));
    empty.rewind();
    assert_eq!(empty.next_into(&mut []), Ok(None));
}

#[test]
fn clone_and_rewind_are_independent_even_with_a_partially_delivered_chunk() {
    let chunks: &[&[u8]] = &[b"abcd", b"ef"];
    let mut replay = StreamFixtureReplay::new(batch(chunks));
    assert_eq!(replay.next_into(&mut [0; 2]), Ok(Some(2)));
    let mut cloned = replay.clone();
    replay.rewind();
    assert_eq!(replay.remaining_bytes(), 6);
    assert_eq!(replay.remaining_chunks(), 2);
    let mut buffer = [0; 8];
    assert_eq!(cloned.next_into(&mut buffer), Ok(Some(2)));
    assert_eq!(&buffer[..2], b"cd");
    assert_eq!(cloned.next_into(&mut buffer), Ok(Some(2)));
    assert_eq!(&buffer[..2], b"ef");
    assert_eq!(cloned.next_into(&mut buffer), Ok(None));
    assert_eq!(replay.next_into(&mut buffer), Ok(Some(4)));
    assert_eq!(&buffer[..4], b"abcd");
    cloned.rewind();
    assert_eq!(cloned.next_into(&mut buffer), Ok(Some(4)));
    assert_eq!(&buffer[..4], b"abcd");
    assert_eq!(replay.remaining_bytes(), 2);
}

#[cfg(feature = "soupbintcp")]
#[test]
fn every_stream_split_and_receive_width_reassembles_soup_packets() {
    use of_adapters::soupbintcp::{SoupBinTcpFramer, SoupBinTcpPacketType};

    // Sequenced "ABC", heartbeat, sequenced "Z"; some chunks coalesce packets.
    let wire = b"\x00\x04SABC\x00\x01H\x00\x02SZ";
    for split in 0..=wire.len() {
        let chunks: &[&[u8]] = &[&wire[..split], b"", &wire[split..]];
        for width in 1..=wire.len() {
            let mut replay = StreamFixtureReplay::new(batch(chunks));
            let mut scratch = [0; 32];
            let mut framer = SoupBinTcpFramer::new(&mut scratch, 16).unwrap();
            let mut receive = [0; 16];
            let mut packets = Vec::new();
            while let Some(length) = replay.next_into(&mut receive[..width]).unwrap() {
                framer.push(&receive[..length]).unwrap();
                while let Some(packet) = framer.next_packet().unwrap() {
                    packets.push((packet.packet_type(), packet.payload().to_vec()));
                }
            }
            framer.validate_end_of_input().unwrap();
            assert_eq!(
                packets,
                [
                    (SoupBinTcpPacketType::SequencedData, b"ABC".to_vec()),
                    (SoupBinTcpPacketType::ServerHeartbeat, vec![]),
                    (SoupBinTcpPacketType::SequencedData, b"Z".to_vec()),
                ]
            );
        }
    }
}

#[cfg(feature = "soupbintcp")]
#[test]
fn replay_eof_leaves_truncation_detection_and_repair_to_the_framer() {
    use of_adapters::{
        soupbintcp::{SoupBinTcpDecodeError, SoupBinTcpFramer},
        FramingError,
    };

    let chunks: &[&[u8]] = &[b"\x00\x04SAB", b""];
    let mut replay = StreamFixtureReplay::new(batch(chunks));
    let mut scratch = [0; 16];
    let mut framer = SoupBinTcpFramer::new(&mut scratch, 8).unwrap();
    let mut receive = [0; 2];
    while let Some(length) = replay.next_into(&mut receive).unwrap() {
        framer.push(&receive[..length]).unwrap();
        assert!(framer.next_packet().unwrap().is_none());
    }
    assert_eq!(
        framer.validate_end_of_input(),
        Err(SoupBinTcpDecodeError::Framing(
            FramingError::TruncatedPayload {
                offset: 0,
                available: 3,
                required: 4,
            }
        ))
    );
    framer.push(b"C").unwrap();
    assert_eq!(framer.next_packet().unwrap().unwrap().payload(), b"ABC");
    framer.validate_end_of_input().unwrap();
    assert_eq!(replay.next_into(&mut receive), Ok(None));
}
