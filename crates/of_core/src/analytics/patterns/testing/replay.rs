//! Bounded deterministic eviction and native counter failure boundaries.
//!
//! Test cases include `stable_eviction_uses_key_order_for_scalar_and_side_qualified_maps`,
//! `stall_counter_and_negative_delta_overflow_are_nonmutating`. The file is grouped under
//! `crates/of_core/src/analytics/patterns/testing`; the enclosing directory separates this
//! responsibility from adjacent module concerns.

use super::*;

#[test]
fn stable_eviction_uses_key_order_for_scalar_and_side_qualified_maps() {
    for order in [[5, 2, 8], [8, 5, 2], [2, 8, 5]] {
        let mut map: HashMap<_, _> = order.into_iter().map(|key| (key, 1)).collect();
        prune::<true, _, _>(&mut map, 2);
        assert_eq!(map.len(), 2);
        assert!(!map.contains_key(&2));
        prune::<true, _, _>(&mut map, 0);
        assert!(map.is_empty());
    }
    let mut sides: HashMap<_, _> = [((1, -100), 1), ((0, 50), 2), ((0, 20), 3)]
        .into_iter()
        .collect();
    prune::<true, _, _>(&mut sides, 2);
    assert!(!sides.contains_key(&(0, 20)));
    assert!(sides.contains_key(&(1, -100)));
}
#[test]
fn stall_counter_and_negative_delta_overflow_are_nonmutating() {
    let mut detector = PatternDetector::new();
    detector.prior_price = 100;
    detector.price_stall_count = u32::MAX;
    let saved = detector.checkpoint().unwrap();
    assert_eq!(
        detector.try_on_trade_replay(100, 1, 1, 0),
        Err(PatternReplayError::ArithmeticOverflow)
    );
    assert_eq!(detector.checkpoint().unwrap(), saved);
    detector.last_significant_delta_value = i64::MAX;
    let saved = detector.checkpoint().unwrap();
    assert_eq!(
        detector.try_on_trade_replay(101, 1, 1, -1),
        Err(PatternReplayError::ArithmeticOverflow)
    );
    assert_eq!(detector.checkpoint().unwrap(), saved);
}
