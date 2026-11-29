//! Canonical map encoding and rejection of malformed primitive fields.
//!
//! Test cases include `canonical_maps_reject_duplicates_and_wrong_order`,
//! `malformed_tags_and_counts_never_construct_native_values`. The file is grouped under
//! `crates/of_core/src/analytics/owner_state/testing`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;

fn encoder() -> Encoder {
    Encoder {
        bytes: Vec::new(),
        size: 0,
        measuring: false,
        budget: AnalyticsOwnerStateBudget::new(AnalyticsOwnerStateLimits::default()),
    }
}
fn decode<T: Field>(bytes: &[u8]) -> Result<T, AnalyticsOwnerStateError> {
    T::decode(&mut Decoder {
        bytes,
        position: 0,
        budget: AnalyticsOwnerStateBudget::new(AnalyticsOwnerStateLimits::default()),
    })
}
#[test]
fn canonical_maps_reject_duplicates_and_wrong_order() {
    let mut left = HashMap::new();
    let mut right = HashMap::new();
    for k in [-2i64, 0, 5] {
        left.insert(k, k * 10);
    }
    for k in [5i64, 0, -2] {
        right.insert(k, k * 10);
    }
    let mut a = encoder();
    let mut b = encoder();
    left.encode(&mut a).unwrap();
    right.encode(&mut b).unwrap();
    assert_eq!(a.bytes, b.bytes);
    assert_eq!(decode::<HashMap<i64, i64>>(&a.bytes).unwrap(), left);
    for key in [-2i64, -3] {
        let mut bad = a.bytes.clone();
        bad[20..28].copy_from_slice(&key.to_le_bytes());
        assert!(decode::<HashMap<i64, i64>>(&bad).is_err());
    }
    let mut exhausted = Encoder {
        budget: AnalyticsOwnerStateBudget::new(
            AnalyticsOwnerStateLimits::new(1024, 10, 1).unwrap(),
        ),
        ..encoder()
    };
    assert_eq!(
        left.encode(&mut exhausted),
        Err(AnalyticsOwnerStateError::Capacity)
    );
}
#[test]
fn malformed_tags_and_counts_never_construct_native_values() {
    for invalid in [2u8, 128, 255] {
        assert!(decode::<bool>(&[invalid]).is_err());
        assert!(decode::<Option<i64>>(&[invalid]).is_err());
        assert!(decode::<crate::Side>(&[invalid]).is_err());
        assert!(decode::<crate::BookAction>(&[invalid]).is_err());
    }
    assert!(decode::<crate::ClassificationVote>(&[3]).is_err());
    assert!(decode::<Vec<i64>>(&u32::MAX.to_le_bytes()).is_err());
    assert!(decode::<Vec<i64>>(&1u32.to_le_bytes()).is_err());
}
