//! State integration tests for CME definitions.
//!
//! Test cases include `maps_wire_actions_and_rejects_zero_depth`,
//! `applies_initial_modify_and_delete_updates`, `stale_and_unknown_updates_fail_without_mutation`,
//! `fixed_capacity_and_rehash_preserve_definitions`. The file is grouped under
//! `crates/of_adapters/tests/venues/cme/cme_instrument_definition` beside `decoding`, `fixtures`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use super::fixtures::*;
use super::*;

#[test]
fn maps_wire_actions_and_rejects_zero_depth() {
    assert_eq!(
        CmeMdpInstrumentDefinitionAction::from_wire(b'M'),
        Some(CmeMdpInstrumentDefinitionAction::Modify)
    );
    assert_eq!(
        CmeMdpInstrumentDefinitionAction::from_wire(b'D'),
        Some(CmeMdpInstrumentDefinitionAction::Delete)
    );
    assert_eq!(
        CmeMdpInstrumentDefinitionAction::from_wire(b'A'),
        Some(CmeMdpInstrumentDefinitionAction::Initial)
    );
    assert_eq!(CmeMdpInstrumentDefinitionAction::from_wire(b'X'), None);
    assert_eq!(CmeMdpInstrumentDefinitionAction::Initial.wire_value(), None);
    assert_eq!(
        CmeMdpInstrumentDefinition::new(1, 1, 1, 0, 1, 17),
        Err(CmeMdpInstrumentDefinitionError::InvalidMarketDepth)
    );
}

#[test]
fn applies_initial_modify_and_delete_updates() {
    let mut table = CmeMdpInstrumentDefinitionTable::<8>::new().unwrap();
    let initial = definition(123, 10);
    assert_eq!(
        table
            .apply(CmeMdpInstrumentDefinitionAction::Initial, initial)
            .unwrap(),
        CmeMdpInstrumentDefinitionApply::Inserted
    );
    assert_eq!(table.get(123), Some(initial));
    assert_eq!(table.len(), 1);

    let modified = CmeMdpInstrumentDefinition {
        market_depth: 5,
        last_update_time_ns: 11,
        ..initial
    };
    assert!(matches!(
        table.apply(CmeMdpInstrumentDefinitionAction::Modify, modified),
        Ok(CmeMdpInstrumentDefinitionApply::Updated { previous }) if previous == initial
    ));
    assert_eq!(table.get(123), Some(modified));
    assert!(matches!(
        table.apply(
            CmeMdpInstrumentDefinitionAction::Delete,
            definition(123, 12)
        ),
        Ok(CmeMdpInstrumentDefinitionApply::Deleted { previous }) if previous == modified
    ));
    assert!(!table.contains(123));
    assert!(table.is_empty());
}

#[test]
fn stale_and_unknown_updates_fail_without_mutation() {
    let mut table = CmeMdpInstrumentDefinitionTable::<4>::new().unwrap();
    let current = definition(9, 20);
    table
        .apply(CmeMdpInstrumentDefinitionAction::Initial, current)
        .unwrap();
    assert_eq!(
        table.apply(CmeMdpInstrumentDefinitionAction::Modify, definition(9, 19)),
        Err(CmeMdpInstrumentDefinitionError::StaleUpdate {
            security_id: 9,
            existing_time_ns: 20,
            received_time_ns: 19,
        })
    );
    assert_eq!(table.get(9), Some(current));
    assert_eq!(
        table.apply(
            CmeMdpInstrumentDefinitionAction::Modify,
            CmeMdpInstrumentDefinition {
                market_depth: 5,
                ..current
            }
        ),
        Err(CmeMdpInstrumentDefinitionError::AmbiguousUpdate {
            security_id: 9,
            update_time_ns: 20,
        })
    );
    assert_eq!(
        table.apply(CmeMdpInstrumentDefinitionAction::Modify, definition(10, 21)),
        Err(CmeMdpInstrumentDefinitionError::MissingDefinition { security_id: 10 })
    );
}

#[test]
fn fixed_capacity_and_rehash_preserve_definitions() {
    let mut table = CmeMdpInstrumentDefinitionTable::<2>::new().unwrap();
    let first = definition(0, 1);
    let second = definition(2, 1);
    table
        .apply(CmeMdpInstrumentDefinitionAction::Initial, first)
        .unwrap();
    table
        .apply(CmeMdpInstrumentDefinitionAction::Initial, second)
        .unwrap();
    assert!(matches!(
        table.apply(CmeMdpInstrumentDefinitionAction::Initial, definition(4, 1)),
        Err(CmeMdpInstrumentDefinitionError::CapacityExceeded { .. })
    ));
    assert_eq!(table.remove(0).unwrap(), first);
    assert_eq!(table.get(2), Some(second));
    assert_eq!(table.iter().count(), 1);
    table.reset();
    assert!(table.is_empty());
}
