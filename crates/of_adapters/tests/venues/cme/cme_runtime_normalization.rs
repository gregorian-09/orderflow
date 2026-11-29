//! Tests CME runtime normalization from schema-bound state into raw events.
//!
//! The fixtures construct instrument identity, definitions, and MBP recovery state, then verify
//! exact price/quantity conversion, event ordering, and publication readiness. They cover the
//! adapter bridge's local semantic contract; synthetic messages do not establish independent CME
//! wire validation.

use of_adapters::{
    append_cme_mdp_futures_book_snapshot_delta,
    append_cme_mdp_futures_book_snapshot_delta_through_depth, normalize_cme_mdp_futures_book_entry,
    CmeMdpDecimalPriceScale, CmeMdpDecodedFuturesDefinitionWithPriceDisplay,
    CmeMdpDecodedInstrumentDefinition, CmeMdpDecodedInstrumentDefinitionWithPriceDisplay,
    CmeMdpDecodedInstrumentDefinitionWithSymbol, CmeMdpInstrumentDefinition,
    CmeMdpInstrumentDefinitionAction, CmeMdpInstrumentDirectoryEntry,
    CmeMdpInstrumentPriceMetadata, CmeMdpMbpBookEntry, CmeMdpMbpBookKind, CmeMdpMbpEntry,
    CmeMdpMbpLevel, CmeMdpMbpRecoverySession, CmeMdpMbpSide, CmeMdpMbpUpdate,
    CmeMdpMbpUpdateAction, CmeMdpPriceDisplayFormat, CmeMdpRuntimeEventError,
    CmeMdpRuntimeTimestamps, RawEvent,
};
use of_core::{BookAction, Side};

fn identity() -> CmeMdpInstrumentDirectoryEntry<16> {
    CmeMdpInstrumentDirectoryEntry::new(
        CmeMdpInstrumentDefinition::new(7, 1, 1, 5, 1_000, 0).unwrap(),
        b"ESM6",
    )
    .unwrap()
}

fn definition(
    security_id: i32,
    display_format: CmeMdpPriceDisplayFormat,
) -> CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'static> {
    let scalar = CmeMdpInstrumentDefinition::new(security_id, 1, 1, 5, 1_000, 0).unwrap();
    CmeMdpDecodedFuturesDefinitionWithPriceDisplay {
        definition: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay {
            definition: CmeMdpDecodedInstrumentDefinitionWithSymbol {
                decoded: CmeMdpDecodedInstrumentDefinition {
                    action: CmeMdpInstrumentDefinitionAction::Initial,
                    definition: scalar,
                },
                symbol: b"ESM6",
            },
            price: CmeMdpInstrumentPriceMetadata {
                min_price_increment_mantissa: Some(25_000_000),
                display_factor_mantissa: 10_000_000,
            },
            display_format,
        },
    }
}

fn entry(
    security_id: i32,
    action: CmeMdpMbpUpdateAction,
    book_kind: CmeMdpMbpBookKind,
) -> CmeMdpMbpBookEntry {
    CmeMdpMbpBookEntry {
        entry: CmeMdpMbpEntry {
            index: 0,
            security_id,
            rpt_seq: 42,
            price_level: 1,
            side: CmeMdpMbpSide::Bid,
            action,
            price: Some(120_000_000_000),
            quantity: (action != CmeMdpMbpUpdateAction::Delete).then_some(5),
            order_count: (action != CmeMdpMbpUpdateAction::Delete).then_some(2),
        },
        book_kind,
    }
}

fn live_session() -> CmeMdpMbpRecoverySession<4> {
    let mut session = CmeMdpMbpRecoverySession::new(7, 4).unwrap();
    session.mark_live(1, 10, 1_000).unwrap();
    session
}

fn observe_bid(
    session: &mut CmeMdpMbpRecoverySession<4>,
    packet_sequence: u32,
    rpt_seq: u32,
    level: usize,
    action: CmeMdpMbpUpdateAction,
    price: i64,
    quantity: u64,
) {
    session
        .observe_incremental(
            packet_sequence,
            rpt_seq,
            u64::from(rpt_seq) * 1_000,
            CmeMdpMbpUpdate::new(
                7,
                CmeMdpMbpSide::Bid,
                action,
                level,
                CmeMdpMbpLevel::new(price, quantity, 1),
            ),
        )
        .unwrap();
}

#[test]
fn normalizes_outright_future_row_into_runtime_book_event() {
    let event = normalize_cme_mdp_futures_book_entry(
        entry(
            7,
            CmeMdpMbpUpdateAction::Change,
            CmeMdpMbpBookKind::Outright,
        ),
        identity(),
        definition(7, CmeMdpPriceDisplayFormat::NonFractional),
        CmeMdpDecimalPriceScale::new(2).unwrap(),
        2_000,
        2_100,
    )
    .unwrap();

    let RawEvent::Book(book) = event else {
        panic!("futures MBP row must produce a book event");
    };
    assert_eq!(book.symbol.venue, "CME");
    assert_eq!(book.symbol.symbol, "ESM6");
    assert_eq!(book.side, Side::Bid);
    assert_eq!(book.level, 1);
    assert_eq!(book.price, 120);
    assert_eq!(book.size, 5);
    assert_eq!(book.action, BookAction::Upsert);
    assert_eq!(book.sequence, 42);
    assert_eq!(book.ts_exchange_ns, 2_000);
    assert_eq!(book.ts_recv_ns, 2_100);
}

#[test]
fn delete_rows_publish_zero_size_and_delete_action() {
    let event = normalize_cme_mdp_futures_book_entry(
        entry(
            7,
            CmeMdpMbpUpdateAction::Delete,
            CmeMdpMbpBookKind::Outright,
        ),
        identity(),
        definition(7, CmeMdpPriceDisplayFormat::NonFractional),
        CmeMdpDecimalPriceScale::new(2).unwrap(),
        2_000,
        2_100,
    )
    .unwrap();
    let RawEvent::Book(book) = event else {
        panic!("futures MBP delete must produce a book event");
    };
    assert_eq!(book.action, BookAction::Delete);
    assert_eq!(book.size, 0);
}

#[test]
fn snapshot_delta_publishes_only_changed_levels_and_preserves_output_on_error() {
    let previous = live_session();
    let mut current = previous;
    observe_bid(
        &mut current,
        2,
        11,
        1,
        CmeMdpMbpUpdateAction::New,
        120_000_000_000,
        5,
    );
    observe_bid(
        &mut current,
        3,
        12,
        2,
        CmeMdpMbpUpdateAction::New,
        119_000_000_000,
        u64::MAX,
    );

    let mut out = vec![RawEvent::Book(of_core::BookUpdate {
        symbol: of_core::SymbolId {
            venue: "TEST".into(),
            symbol: "KEEP".into(),
        },
        side: Side::Bid,
        level: 1,
        price: 1,
        size: 1,
        action: BookAction::Upsert,
        sequence: 1,
        ts_exchange_ns: 1,
        ts_recv_ns: 1,
    })];
    assert_eq!(
        append_cme_mdp_futures_book_snapshot_delta(
            &previous,
            &current,
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::NonFractional),
            CmeMdpDecimalPriceScale::new(2).unwrap(),
            CmeMdpRuntimeTimestamps {
                exchange_time_ns: 20_000,
                receive_time_ns: 20_100,
            },
            &mut out,
        ),
        Err(CmeMdpRuntimeEventError::QuantityOverflow)
    );
    assert_eq!(out.len(), 1);
    let RawEvent::Book(book) = &out[0] else {
        panic!("failed conversion must preserve the caller's original event");
    };
    assert_eq!(book.symbol.symbol, "KEEP");
    assert_eq!(book.price, 1);
}

#[test]
fn snapshot_delta_uses_upserts_and_deletes_at_the_changed_depth() {
    let previous = live_session();
    let mut with_bid = previous;
    observe_bid(
        &mut with_bid,
        2,
        11,
        1,
        CmeMdpMbpUpdateAction::New,
        120_000_000_000,
        5,
    );
    let mut out = Vec::new();
    assert_eq!(
        append_cme_mdp_futures_book_snapshot_delta(
            &previous,
            &with_bid,
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::NonFractional),
            CmeMdpDecimalPriceScale::new(2).unwrap(),
            CmeMdpRuntimeTimestamps {
                exchange_time_ns: 20_000,
                receive_time_ns: 20_100,
            },
            &mut out,
        ),
        Ok(1)
    );
    let [RawEvent::Book(upsert)] = out.as_slice() else {
        panic!("one added CME level must produce one runtime event");
    };
    assert_eq!(upsert.action, BookAction::Upsert);
    assert_eq!(upsert.price, 120);
    assert_eq!(upsert.size, 5);

    let mut current = with_bid;
    observe_bid(
        &mut current,
        3,
        12,
        1,
        CmeMdpMbpUpdateAction::Delete,
        120_000_000_000,
        0,
    );
    out.clear();

    assert_eq!(
        append_cme_mdp_futures_book_snapshot_delta(
            &with_bid,
            &current,
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::NonFractional),
            CmeMdpDecimalPriceScale::new(2).unwrap(),
            CmeMdpRuntimeTimestamps {
                exchange_time_ns: 20_000,
                receive_time_ns: 20_100,
            },
            &mut out,
        ),
        Ok(1)
    );
    let [RawEvent::Book(book)] = out.as_slice() else {
        panic!("one removed CME level must produce one runtime event");
    };
    assert_eq!(book.action, BookAction::Delete);
    assert_eq!(book.price, 120);
    assert_eq!(book.size, 0);
    assert_eq!(book.sequence, 12);
}

#[test]
fn subscribed_depth_omits_changes_beyond_the_requested_level() {
    let previous = live_session();
    let mut current = previous;
    observe_bid(
        &mut current,
        2,
        11,
        1,
        CmeMdpMbpUpdateAction::New,
        120_000_000_000,
        5,
    );
    observe_bid(
        &mut current,
        3,
        12,
        2,
        CmeMdpMbpUpdateAction::New,
        119_000_000_000,
        4,
    );

    let mut out = Vec::new();
    assert_eq!(
        append_cme_mdp_futures_book_snapshot_delta_through_depth(
            &previous,
            &current,
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::NonFractional),
            CmeMdpDecimalPriceScale::new(2).unwrap(),
            CmeMdpRuntimeTimestamps {
                exchange_time_ns: 20_000,
                receive_time_ns: 20_100,
            },
            1,
            &mut out,
        ),
        Ok(1)
    );
    let [RawEvent::Book(book)] = out.as_slice() else {
        panic!("only the subscribed top-of-book level should be emitted");
    };
    assert_eq!(book.level, 1);
    assert_eq!(book.price, 120);
}

#[test]
fn mismatched_identity_implied_rows_and_unknown_formats_fail_closed() {
    let scale = CmeMdpDecimalPriceScale::new(2).unwrap();
    let mut deleted_definition = definition(7, CmeMdpPriceDisplayFormat::NonFractional);
    deleted_definition.definition.definition.decoded.action =
        CmeMdpInstrumentDefinitionAction::Delete;
    assert!(matches!(
        normalize_cme_mdp_futures_book_entry(
            entry(
                7,
                CmeMdpMbpUpdateAction::Change,
                CmeMdpMbpBookKind::Outright
            ),
            identity(),
            deleted_definition,
            scale,
            2_000,
            2_100,
        ),
        Err(CmeMdpRuntimeEventError::DeletedDefinition)
    ));
    assert!(matches!(
        normalize_cme_mdp_futures_book_entry(
            entry(
                8,
                CmeMdpMbpUpdateAction::Change,
                CmeMdpMbpBookKind::Outright
            ),
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::NonFractional),
            scale,
            2_000,
            2_100,
        ),
        Err(CmeMdpRuntimeEventError::SecurityIdMismatch { .. })
    ));
    assert!(matches!(
        normalize_cme_mdp_futures_book_entry(
            entry(
                7,
                CmeMdpMbpUpdateAction::Change,
                CmeMdpMbpBookKind::Outright
            ),
            identity(),
            definition(8, CmeMdpPriceDisplayFormat::NonFractional),
            scale,
            2_000,
            2_100,
        ),
        Err(CmeMdpRuntimeEventError::SecurityIdMismatch { .. })
    ));
    assert!(matches!(
        normalize_cme_mdp_futures_book_entry(
            entry(7, CmeMdpMbpUpdateAction::Change, CmeMdpMbpBookKind::Implied),
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::NonFractional),
            scale,
            2_000,
            2_100,
        ),
        Err(CmeMdpRuntimeEventError::ImpliedBook)
    ));
    assert!(matches!(
        normalize_cme_mdp_futures_book_entry(
            entry(
                7,
                CmeMdpMbpUpdateAction::Change,
                CmeMdpMbpBookKind::Outright
            ),
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::Unknown),
            scale,
            2_000,
            2_100,
        ),
        Err(CmeMdpRuntimeEventError::Price(
            of_adapters::CmeMdpPriceNormalizationError::UnknownDisplayFormat
        ))
    ));
    assert!(matches!(
        normalize_cme_mdp_futures_book_entry(
            entry(
                7,
                CmeMdpMbpUpdateAction::Change,
                CmeMdpMbpBookKind::Outright
            ),
            identity(),
            definition(7, CmeMdpPriceDisplayFormat::Fractional),
            scale,
            2_000,
            2_100,
        ),
        Err(CmeMdpRuntimeEventError::Price(
            of_adapters::CmeMdpPriceNormalizationError::FractionalProduct
        ))
    ));
}
