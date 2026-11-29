//! Malformed schema cases independent of complete-frame integrity validation.
//!
//! Test cases include `canonical_maps_reject_duplicate_and_reversed_keys`,
//! `forged_counts_tags_and_identifiers_fail_before_materialization`,
//! `collection_and_heap_quotas_reject_valid_encodings`. The file is grouped under
//! `crates/of_runtime/src/persistence/domain_checkpoint/testing` beside `domain`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use of_core::SymbolId;

fn decode<T: Field>(bytes: &[u8]) -> Result<T, RuntimeRestoreError> {
    let mut reader = Reader::new(bytes, RuntimeCheckpointLimits::default(), "test")?;
    let value = T::read(&mut reader)?;
    if reader.at != bytes.len() {
        return Err(RuntimeRestoreError::InvalidState);
    }
    Ok(value)
}

#[test]
fn canonical_maps_reject_duplicate_and_reversed_keys() {
    // Two u16 keys with u8 values: count=2, (1,7), (2,9).
    let canonical = [2, 0, 0, 0, 1, 0, 7, 2, 0, 9];
    let decoded = decode::<HashMap<u16, u8>>(&canonical).unwrap();
    assert_eq!(decoded.get(&1), Some(&7));
    assert_eq!(decoded.get(&2), Some(&9));
    let mut out = Writer::new(RuntimeCheckpointLimits::default());
    decoded.write(&mut out).unwrap();
    assert_eq!(out.bytes, canonical);
    assert_eq!(decode::<BTreeMap<u16, u8>>(&canonical).unwrap().len(), 2);
    for key in [0, 1] {
        let mut malformed = canonical;
        malformed[7] = key;
        assert_eq!(
            decode::<HashMap<u16, u8>>(&malformed),
            Err(RuntimeRestoreError::InvalidState)
        );
        assert_eq!(
            decode::<BTreeMap<u16, u8>>(&malformed),
            Err(RuntimeRestoreError::InvalidState)
        );
    }
}

#[test]
fn forged_counts_tags_and_identifiers_fail_before_materialization() {
    let count = u32::MAX.to_le_bytes();
    assert_eq!(
        decode::<Vec<u64>>(&count),
        Err(RuntimeRestoreError::InvalidState)
    );
    assert_eq!(
        decode::<HashMap<u16, u8>>(&count),
        Err(RuntimeRestoreError::InvalidState)
    );
    assert_eq!(
        decode::<HashMap<SymbolId, u8>>(&count),
        Err(RuntimeRestoreError::Capacity)
    );
    for tag in [2, 127, 255] {
        assert_eq!(
            decode::<bool>(&[tag]),
            Err(RuntimeRestoreError::InvalidState)
        );
        assert_eq!(
            decode::<Option<u64>>(&[tag]),
            Err(RuntimeRestoreError::InvalidState)
        );
    }
    assert_eq!(
        decode::<String>(&[1, 0, 0, 0, 255]),
        Err(RuntimeRestoreError::InvalidState)
    );
    let mut identifier = 257u32.to_le_bytes().to_vec();
    identifier.extend_from_slice(&[b'x'; 257]);
    // Reject the oversized first component without even requiring a second.
    assert_eq!(
        decode::<SymbolId>(&identifier),
        Err(RuntimeRestoreError::Capacity)
    );
    for end in 0..identifier.len() - 1 {
        assert!(decode::<SymbolId>(&identifier[..end]).is_err());
    }
}

#[test]
fn collection_and_heap_quotas_reject_valid_encodings() {
    let bytes = [2, 0, 0, 0, 1, 0, 7, 2, 0, 9];
    for limits in [
        RuntimeCheckpointLimits::new(256, 1, 1, 4096, 0).unwrap(),
        RuntimeCheckpointLimits::new(256, 1, 10, 1, 0).unwrap(),
    ] {
        let mut reader = Reader::new(&bytes, limits, "test").unwrap();
        assert_eq!(
            HashMap::<u16, u8>::read(&mut reader),
            Err(RuntimeRestoreError::Capacity)
        );
        let mut reader = Reader::new(&bytes, limits, "test").unwrap();
        assert_eq!(
            BTreeMap::<u16, u8>::read(&mut reader),
            Err(RuntimeRestoreError::Capacity)
        );
    }
}
