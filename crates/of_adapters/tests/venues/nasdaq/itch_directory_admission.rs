//! Tests atomic admission of Nasdaq ITCH stock-directory updates.
//!
//! Malformed field shapes are submitted through both public admission paths to ensure they cannot
//! create or partially overwrite directory entries. Valid decoded directory data supplies symbol
//! and market context to later ITCH normalization and subscription admission.

#![cfg(feature = "nasdaq_itch")]

use of_adapters::itch::{decode_itch5, ItchMessage, ItchMessageType, ItchStockDirectory};
use of_adapters::{ItchDirectoryError, ItchStockLocateDirectory};

fn payload(locate: u16, stock: &[u8; 8], subtype: &[u8; 2]) -> [u8; 39] {
    let mut bytes = [b' '; 39];
    bytes[0] = b'R';
    bytes[1..3].copy_from_slice(&locate.to_be_bytes());
    bytes[3..11].fill(0);
    bytes[11..19].copy_from_slice(stock);
    bytes[19] = b'Q';
    bytes[20] = b'N';
    bytes[21..25].copy_from_slice(&100_u32.to_be_bytes());
    bytes[25] = b'N';
    bytes[26] = b'A';
    bytes[27..29].copy_from_slice(subtype);
    bytes[29] = b'P';
    bytes[30..32].fill(b'N');
    bytes[32] = b'1';
    bytes[33] = b'N';
    bytes[34..38].fill(0);
    bytes[38] = b'N';
    bytes
}

fn decoded(bytes: &[u8]) -> ItchStockDirectory<'_> {
    let ItchMessage::StockDirectory(directory) = decode_itch5(bytes).unwrap() else {
        panic!("expected R");
    };
    directory
}

#[test]
fn invalid_shapes_preserve_new_and_existing_entries_through_both_public_paths() {
    let mut map = ItchStockLocateDirectory::new();
    let original = payload(7, b"AAPL    ", b"  ");
    let other = payload(9, b"MSFT    ", b"ZZ");
    map.apply(&decoded(&original)).unwrap();
    map.apply(&decoded(&other)).unwrap();
    let accepted = *map.get(7).unwrap();
    let unrelated = *map.get(9).unwrap();
    for locate in [7, u16::MAX] {
        for via_message in [false, true] {
            for (field, expected, wrong_values) in [
                ("stock", 8, [&b""[..], b"ABCDEFG", b"ABCDEFGHI"]),
                ("issue_sub_type", 2, [&b""[..], b"A", b"ABC"]),
            ] {
                for value in wrong_values {
                    let mut candidate = decoded(&original);
                    candidate.header.stock_locate = locate;
                    if field == "stock" {
                        candidate.stock = value;
                    } else {
                        candidate.issue_sub_type = value;
                    }
                    let result = if via_message {
                        map.apply_message(&ItchMessage::StockDirectory(candidate))
                    } else {
                        map.apply(&candidate)
                    };
                    assert_eq!(
                        result,
                        Err(ItchDirectoryError::InvalidFieldLength {
                            field,
                            expected,
                            actual: value.len()
                        })
                    );
                    assert_eq!(map.len(), 2);
                    assert_eq!(map.get(7), Some(&accepted));
                    assert_eq!(map.get(9), Some(&unrelated));
                    assert_eq!(map.get(u16::MAX), None);
                }
            }
        }
    }
    // Rejecting malformed candidates cannot leave a phantom populated slot.
    map.apply(&decoded(&payload(u16::MAX, b"NVDA    ", b"  ")))
        .unwrap();
    assert_eq!(map.len(), 3);
    assert_eq!(map.remove(u16::MAX).unwrap().symbol(), b"NVDA");
    assert_eq!(map.len(), 2);
    assert_eq!(map.iter().count(), map.len());
}

#[test]
fn failed_late_field_copy_can_be_corrected_without_losing_prior_mapping() {
    let mut map = ItchStockLocateDirectory::new();
    let mut receive = payload(7, b"AAPL    ", b"  ");
    map.apply_message(&decode_itch5(&receive).unwrap()).unwrap();
    receive.fill(0xff);
    let accepted = *map.get(7).unwrap();
    assert_eq!(accepted.stock(), b"AAPL    ");
    assert_eq!(accepted.issue_sub_type(), b"  ");
    let replacement = payload(7, b"MSFT    ", b"ZZ");
    let mut candidate = decoded(&replacement);
    candidate.issue_sub_type = b"Z";
    assert_eq!(
        map.apply(&candidate),
        Err(ItchDirectoryError::InvalidFieldLength {
            field: "issue_sub_type",
            expected: 2,
            actual: 1
        })
    );
    assert_eq!(map.get(7), Some(&accepted));
    assert_eq!(map.len(), 1);
    candidate.issue_sub_type = b"ZZ";
    map.apply_message(&ItchMessage::StockDirectory(candidate))
        .unwrap();
    let current = map.get(7).unwrap();
    assert_eq!(current.symbol(), b"MSFT");
    assert_eq!(current.issue_sub_type(), b"ZZ");
    assert_eq!(current.round_lot_size, 100);
    assert_eq!(map.len(), 1);
    map.remove(7).unwrap();
    assert!(map.is_empty());
    map.apply(&decoded(&payload(7, b"NVDA    ", b"  ")))
        .unwrap();
    assert_eq!(map.len(), 1);
    assert_eq!(map.get(7).unwrap().symbol(), b"NVDA");
}

#[test]
fn reserved_locate_priority_and_unsupported_variant_errors_remain_unchanged() {
    let mut map = ItchStockLocateDirectory::new();
    let bytes = payload(7, b"AAPL    ", b"  ");
    map.apply(&decoded(&bytes)).unwrap();
    let before = *map.get(7).unwrap();
    let mut candidate = decoded(&bytes);
    candidate.header.stock_locate = 0;
    candidate.stock = b"";
    candidate.issue_sub_type = b"";
    assert_eq!(
        map.apply(&candidate),
        Err(ItchDirectoryError::InvalidStockLocate { stock_locate: 0 })
    );
    assert_eq!(
        map.apply_message(&ItchMessage::StockDirectory(candidate)),
        Err(ItchDirectoryError::InvalidStockLocate { stock_locate: 0 })
    );
    let mut system = [0; 12];
    system[0] = b'S';
    system[11] = b'O';
    assert_eq!(
        map.apply_message(&decode_itch5(&system).unwrap()),
        Err(ItchDirectoryError::UnsupportedMessageType {
            message_type: ItchMessageType::SystemEvent
        })
    );
    assert_eq!(map.len(), 1);
    assert_eq!(map.get(0), None);
    assert_eq!(map.get(7), Some(&before));
}
