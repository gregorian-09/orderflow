use of_adapters::{
    normalize_cme_mdp_futures_book_entry, CmeMdpDecimalPriceScale,
    CmeMdpDecodedFuturesDefinitionWithPriceDisplay, CmeMdpDecodedInstrumentDefinition,
    CmeMdpDecodedInstrumentDefinitionWithPriceDisplay, CmeMdpDecodedInstrumentDefinitionWithSymbol,
    CmeMdpInstrumentDefinition, CmeMdpInstrumentDefinitionAction, CmeMdpInstrumentDirectoryEntry,
    CmeMdpInstrumentPriceMetadata, CmeMdpMbpBookEntry, CmeMdpMbpBookKind, CmeMdpMbpEntry,
    CmeMdpMbpSide, CmeMdpMbpUpdateAction, CmeMdpPriceDisplayFormat, CmeMdpRuntimeEventError,
    RawEvent,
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
