//! Decoding integration tests for CME definitions.
//!
//! Test cases include `decodes_v13_futures_definition_using_gbx_depth`,
//! `price_metadata_uses_the_template_specific_v13_root_offsets`,
//! `malformed_price_display_attribute_preserves_decode_failure`,
//! `decoded_definition_applies_to_the_existing_identity_directory`, among related boundary cases.
//! The file is grouped under `crates/of_adapters/tests/venues/cme/cme_instrument_definition` beside
//! `fixtures`, `pricing`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::fixtures::*;
use super::*;

#[test]
fn decodes_v13_futures_definition_using_gbx_depth() {
    let wire = futures_definition(b'A', b"GBX\x0a");
    let message = SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap();
    assert_eq!(
        decode_cme_mdp_futures_definition(message),
        Ok(CmeMdpDecodedInstrumentDefinition {
            action: CmeMdpInstrumentDefinitionAction::Initial,
            definition: CmeMdpInstrumentDefinition::new(42, 7, 2, 10, 1234, 17).unwrap(),
        })
    );
}

#[test]
fn price_metadata_uses_the_template_specific_v13_root_offsets() {
    let mut cases = [
        (
            definition_message(54, 224, b'A', b"GBX\x0a", &[]),
            91,
            99,
            false,
        ),
        (
            definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]),
            111,
            127,
            true,
        ),
        (
            definition_message(56, 255, b'A', b"GBX\x0a", &[18]),
            94,
            102,
            true,
        ),
        (
            definition_message(57, 338, b'A', b"GBX\x0a", &[]),
            86,
            94,
            true,
        ),
        (
            definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]),
            86,
            94,
            false,
        ),
        (
            definition_message(63, 337, b'A', b"GBX\x0a", &[18]),
            89,
            97,
            false,
        ),
    ];
    for (index, (wire, increment_offset, factor_offset, optional)) in cases.iter_mut().enumerate() {
        if wire[2..4] == 63_u16.to_le_bytes() {
            let lot_rules_offset = 8 + 337 + 3 + 7 + 3;
            wire[lot_rules_offset] = 9;
        }
        let root = &mut wire[8..];
        let increment = 123_456_000_i64 + index as i64;
        let factor = 1_000_000_000_i64 + index as i64;
        root[*increment_offset..*increment_offset + 8].copy_from_slice(&increment.to_le_bytes());
        root[*factor_offset..*factor_offset + 8].copy_from_slice(&factor.to_le_bytes());
        let decoded = decode_cme_mdp_instrument_definition_with_price_metadata(
            SbeMessage::decode(wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(
            decoded.price.min_price_increment_mantissa,
            Some(increment),
            "template {}",
            wire[2]
        );
        assert_eq!(decoded.price.display_factor_mantissa, factor);
        assert_eq!(*optional, matches!(wire[2], 55..=57));
        let display = decode_cme_mdp_instrument_definition_with_price_display(
            SbeMessage::decode(wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(display.display_format, CmeMdpPriceDisplayFormat::Unknown);
    }

    let mut optional_null = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    optional_null[8 + 111..8 + 119].copy_from_slice(&i64::MAX.to_le_bytes());
    assert_eq!(
        decode_cme_mdp_instrument_definition_with_price_metadata(
            SbeMessage::decode(&optional_null, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap()
        .price
        .min_price_increment_mantissa,
        None
    );
}

#[test]
fn malformed_price_display_attribute_preserves_decode_failure() {
    let mut wire = definition_with_eligibility(1 << 11);
    wire.truncate(wire.len() - 4);
    assert!(matches!(
        decode_cme_mdp_instrument_definition_with_price_display(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap()
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
    ));
}

#[test]
fn decoded_definition_applies_to_the_existing_identity_directory() {
    let wire = futures_definition(b'A', b"GBX\x0a");
    let decoded = decode_cme_mdp_futures_definition_with_symbol(
        SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.symbol, &wire[8 + 35..8 + 55]);
    let mut directory = CmeMdpInstrumentDirectory::<4, 16>::new().unwrap();
    assert_eq!(
        decoded.apply_to_directory(&mut directory),
        Ok(CmeMdpInstrumentDirectoryApply::Inserted)
    );
    let identity = directory.get(42).unwrap();
    assert_eq!(identity.symbol(), b"ESM6");
    assert_eq!(identity.definition().market_depth, 10);

    let mut modify_wire = futures_definition(b'M', b"GBX\x0c");
    modify_wire[8 + 6..8 + 14].copy_from_slice(&1235_u64.to_le_bytes());
    let modify = decode_cme_mdp_futures_definition_with_symbol(
        SbeMessage::decode(&modify_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        modify.apply_to_directory(&mut directory),
        Ok(CmeMdpInstrumentDirectoryApply::Updated { .. })
    ));
    assert_eq!(directory.get(42).unwrap().definition().market_depth, 12);

    let mut delete_wire = futures_definition(b'D', b"GBX\x0c");
    delete_wire[8 + 6..8 + 14].copy_from_slice(&1236_u64.to_le_bytes());
    let delete = decode_cme_mdp_futures_definition_with_symbol(
        SbeMessage::decode(&delete_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        delete.apply_to_directory(&mut directory),
        Ok(CmeMdpInstrumentDirectoryApply::Deleted { .. })
    ));
    assert!(directory.get(42).is_none());
}

#[test]
fn decodes_option_and_spread_templates_with_their_trailing_groups() {
    let option_wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    let option = decode_cme_mdp_option_definition_with_symbol(
        SbeMessage::decode(&option_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(option.symbol, &option_wire[8 + 35..8 + 55]);
    assert_eq!(option.decoded.definition.security_id, 42);
    assert_eq!(option.decoded.definition.market_depth, 10);

    let mut spread_wire = definition_message(56, 255, b'M', b"GBX\x0c", &[18]);
    spread_wire[8 + 6..8 + 14].copy_from_slice(&1235_u64.to_le_bytes());
    let decoded = decode_cme_mdp_spread_definition_with_symbol(
        SbeMessage::decode(&spread_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(
        decoded.decoded.action,
        CmeMdpInstrumentDefinitionAction::Modify
    );
    assert_eq!(decoded.decoded.definition.market_depth, 12);

    let mut directory = CmeMdpInstrumentDirectory::<4, 16>::new().unwrap();
    assert_eq!(
        option.apply_to_directory(&mut directory),
        Ok(CmeMdpInstrumentDirectoryApply::Inserted)
    );
    assert!(matches!(
        decoded.apply_to_directory(&mut directory),
        Ok(CmeMdpInstrumentDirectoryApply::Updated { .. })
    ));
    assert_eq!(directory.get(42).unwrap().symbol(), b"ESM6");
}

#[test]
fn option_decoder_preserves_borrowed_underlying_id_and_symbol() {
    let wire = option_definition_with_underlying();
    let decoded = decode_cme_mdp_option_definition_with_underlyings(
        SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.definition.decoded.definition.security_id, 42);
    assert_eq!(decoded.underlyings.len(), 1);
    let underlying = decoded.underlyings.get(0).unwrap();
    assert_eq!(underlying.security_id, 901);
    assert_eq!(underlying.symbol, b"ESH7                ");
    assert!(decoded.underlyings.get(1).is_none());

    let empty = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    assert!(decode_cme_mdp_option_definition_with_underlyings(
        SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap()
    .underlyings
    .is_empty());
}

#[test]
fn option_underlying_decoder_rejects_short_or_truncated_rows() {
    let mut short_group = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    let underlyings_offset = 8 + 221 + 3 + 7 + 3 + 3;
    short_group[underlyings_offset..underlyings_offset + 2].copy_from_slice(&23_u16.to_le_bytes());
    assert!(matches!(
        decode_cme_mdp_option_definition_with_underlyings(
            SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
            declared: 23,
            minimum: 24,
        })
    ));

    let mut truncated = option_definition_with_underlying();
    truncated.truncate(truncated.len() - 10);
    assert!(decode_cme_mdp_option_definition_with_underlyings(
        SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .is_err());
}

#[test]
fn spread_decoder_preserves_leg_values_and_null_sentinels() {
    let wire = spread_definition_with_leg();
    let decoded = decode_cme_mdp_spread_definition_with_legs(
        SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.definition.decoded.definition.security_id, 42);
    assert_eq!(decoded.legs.len(), 1);
    assert_eq!(
        decoded.legs.get(0),
        Some(CmeMdpSpreadLeg {
            security_id: 902,
            side: 2,
            ratio_quantity: Some(3),
            price_mantissa: Some(-125),
            option_delta_mantissa: Some(1500),
        })
    );
    assert!(decoded.legs.get(1).is_none());

    let mut null_leg = spread_definition_with_leg();
    let legs_offset = 8 + 255 + 3 + 7 + 3 + 3;
    let entry_offset = legs_offset + 3;
    null_leg[entry_offset + 5] = u8::MAX;
    null_leg[entry_offset + 6..entry_offset + 14].copy_from_slice(&i64::MIN.to_le_bytes());
    null_leg[entry_offset + 14..entry_offset + 18].copy_from_slice(&i32::MIN.to_le_bytes());
    assert_eq!(
        decode_cme_mdp_spread_definition_with_legs(
            SbeMessage::decode(&null_leg, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap()
        .legs
        .get(0),
        Some(CmeMdpSpreadLeg {
            security_id: 902,
            side: 2,
            ratio_quantity: None,
            price_mantissa: None,
            option_delta_mantissa: None,
        })
    );
}

#[test]
fn spread_leg_decoder_rejects_short_or_truncated_rows() {
    let mut short_group = definition_message(56, 255, b'A', b"GBX\x0a", &[18]);
    let legs_offset = 8 + 255 + 3 + 7 + 3 + 3;
    short_group[legs_offset..legs_offset + 2].copy_from_slice(&17_u16.to_le_bytes());
    assert!(matches!(
        decode_cme_mdp_spread_definition_with_legs(
            SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
            declared: 17,
            minimum: 18,
        })
    ));

    let mut truncated = spread_definition_with_leg();
    truncated.truncate(truncated.len() - 8);
    assert!(decode_cme_mdp_spread_definition_with_legs(
        SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .is_err());
}

#[test]
fn repo_decoder_preserves_related_instrument_id_symbol_and_guid() {
    let wire = repo_definition_with_related_instrument();
    let decoded = decode_cme_mdp_repo_definition_with_related_instruments(
        SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.definition.decoded.definition.security_id, 42);
    assert_eq!(decoded.related_instruments.len(), 1);
    assert_eq!(
        decoded.related_instruments.get(0),
        Some(CmeMdpRepoRelatedInstrument {
            security_id: 903,
            symbol: b"REPO-AON            ",
            instrument_guid: Some(0x0102_0304_0506_0708),
        })
    );
    assert!(decoded.related_instruments.get(1).is_none());

    let mut null_guid = repo_definition_with_related_instrument();
    let related_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3;
    null_guid[related_offset + 3 + 24..related_offset + 3 + 32]
        .copy_from_slice(&u64::MAX.to_le_bytes());
    assert_eq!(
        decode_cme_mdp_repo_definition_with_related_instruments(
            SbeMessage::decode(&null_guid, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap()
        .related_instruments
        .get(0)
        .unwrap()
        .instrument_guid,
        None
    );

    let empty = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    assert!(decode_cme_mdp_repo_definition_with_related_instruments(
        SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap()
    .related_instruments
    .is_empty());
}

#[test]
fn repo_related_instrument_decoder_rejects_short_or_truncated_rows() {
    let mut short_group = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    let related_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3;
    short_group[related_offset..related_offset + 2].copy_from_slice(&31_u16.to_le_bytes());
    assert!(matches!(
        decode_cme_mdp_repo_definition_with_related_instruments(
            SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
            declared: 31,
            minimum: 32,
        })
    ));

    let mut truncated = repo_definition_with_related_instrument();
    truncated.truncate(truncated.len() - 8);
    assert!(decode_cme_mdp_repo_definition_with_related_instruments(
        SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .is_err());
}

#[test]
fn repo_definition_relationship_decoder_preserves_broken_dates() {
    let wire = repo_definition_with_broken_date();
    let decoded = decode_cme_mdp_repo_definition_with_relationships(
        SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.related_instruments.len(), 1);
    assert_eq!(decoded.broken_dates.len(), 1);
    assert_eq!(
        decoded.broken_dates.get(0),
        Some(CmeMdpRepoBrokenDate {
            guid: 0x1112_1314_1516_1718,
            security_id: 904,
            start_date_days: 20_000,
            end_date_days: 20_030,
        })
    );
    assert!(decoded.broken_dates.get(1).is_none());

    let empty = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    assert!(decode_cme_mdp_repo_definition_with_relationships(
        SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap()
    .broken_dates
    .is_empty());
}

#[test]
fn repo_broken_date_decoder_rejects_short_or_truncated_rows() {
    let mut short_group = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    let broken_dates_offset = 8 + 276 + 3 + 7 + 3 + 3 + 3 + 3;
    short_group[broken_dates_offset..broken_dates_offset + 2]
        .copy_from_slice(&15_u16.to_le_bytes());
    assert!(matches!(
        decode_cme_mdp_repo_definition_with_relationships(
            SbeMessage::decode(&short_group, CME_MDP_BYTE_ORDER).unwrap(),
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::GroupBlockTooShort {
            declared: 15,
            minimum: 16,
        })
    ));

    let mut truncated = repo_definition_with_broken_date();
    truncated.truncate(truncated.len() - 4);
    assert!(decode_cme_mdp_repo_definition_with_relationships(
        SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .is_err());
}

#[test]
fn repo_decoder_preserves_collateral_instrument_details() {
    let wire = repo_definition_with_underlying();
    let decoded = decode_cme_mdp_repo_definition_with_underlyings(
        SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.underlyings.len(), 1);
    let mut full_name = [b' '; 30];
    full_name[..12].copy_from_slice(b"UST 4.5 2033");
    let mut issuer = [b' '; 25];
    issuer[..22].copy_from_slice(b"UNITED STATES TREASURY");
    assert_eq!(
        decoded.underlyings.get(0),
        Some(CmeMdpRepoUnderlying {
            security_id: Some(905),
            symbol: b"TBOND               ",
            alternate_id: b"US91282CJL63",
            alternate_id_source: 4,
            full_name: &full_name,
            security_type: b"TBOND   ",
            country_of_issue: b"US",
            issuer: &issuer,
            max_lifetime_years: Some(30),
            min_days_to_maturity: Some(45),
            instrument_guid: Some(0x2122_2324_2526_2728),
            maturity_date_days: Some(20_000),
        })
    );

    let empty = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    let empty = decode_cme_mdp_repo_definition_with_underlyings(
        SbeMessage::decode(&empty, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert!(empty.underlyings.is_empty());
    assert_eq!(empty.underlyings.get(0), None);
}

#[test]
fn repo_underlying_decoder_preserves_schema_nulls_and_rejects_bad_rows() {
    let mut nulls = repo_definition_with_underlying();
    let row = 8 + 276 + 3 + 7 + 3 + 3;
    nulls[row + 3 + 20..row + 3 + 24].copy_from_slice(&i32::MIN.to_le_bytes());
    nulls[row + 3 + 105] = u8::MAX;
    nulls[row + 3 + 106..row + 3 + 108].copy_from_slice(&u16::MAX.to_le_bytes());
    nulls[row + 3 + 108..row + 3 + 116].copy_from_slice(&u64::MAX.to_le_bytes());
    nulls[row + 3 + 116..row + 3 + 118].copy_from_slice(&u16::MAX.to_le_bytes());
    let decoded = decode_cme_mdp_repo_definition_with_underlyings(
        SbeMessage::decode(&nulls, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    let underlying = decoded.underlyings.get(0).unwrap();
    assert_eq!(underlying.security_id, None);
    assert_eq!(underlying.max_lifetime_years, None);
    assert_eq!(underlying.min_days_to_maturity, None);
    assert_eq!(underlying.instrument_guid, None);
    assert_eq!(underlying.maturity_date_days, None);

    let mut short_block = definition_message(58, 276, b'A', b"GBX\x0a", &[118, 32, 16]);
    let group = 8 + 276 + 3 + 7 + 3 + 3;
    short_block[group..group + 2].copy_from_slice(&117_u16.to_le_bytes());
    assert!(decode_cme_mdp_repo_definition_with_underlyings(
        SbeMessage::decode(&short_block, CME_MDP_BYTE_ORDER).unwrap()
    )
    .is_err());

    let mut truncated = repo_definition_with_underlying();
    truncated.truncate(truncated.len() - 1);
    assert!(decode_cme_mdp_repo_definition_with_underlyings(
        SbeMessage::decode(&truncated, CME_MDP_BYTE_ORDER).unwrap()
    )
    .is_err());
}

#[test]
fn option_and_spread_decoders_reject_missing_schema_groups() {
    let mut option = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    option.truncate(option.len() - 3);
    assert!(matches!(
        decode_cme_mdp_option_definition(SbeMessage::decode(&option, CME_MDP_BYTE_ORDER).unwrap()),
        Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
    ));

    let spread = definition_message(56, 255, b'A', b"GBX\x0a", &[]);
    assert!(matches!(
        decode_cme_mdp_spread_definition(SbeMessage::decode(&spread, CME_MDP_BYTE_ORDER).unwrap()),
        Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
    ));
}

#[test]
fn decodes_fixed_income_and_repo_templates_with_v13_group_tails() {
    let fixed_income = definition_message(57, 338, b'A', b"GBX\x0a", &[]);
    let fixed_income = decode_cme_mdp_fixed_income_definition(
        SbeMessage::decode(&fixed_income, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(fixed_income.definition.security_id, 42);
    assert_eq!(fixed_income.definition.market_depth, 10);

    let repo_wire = definition_message(58, 276, b'A', b"GBX\x0c", &[118, 32, 16]);
    let repo = decode_cme_mdp_repo_definition_with_symbol(
        SbeMessage::decode(&repo_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(repo.symbol, &repo_wire[8 + 35..8 + 55]);
    assert_eq!(repo.decoded.definition.market_depth, 12);
}

#[test]
fn repo_decoder_rejects_missing_broken_date_group() {
    let repo = definition_message(58, 276, b'A', b"GBX\x0c", &[118, 32]);
    assert!(matches!(
        decode_cme_mdp_repo_definition(SbeMessage::decode(&repo, CME_MDP_BYTE_ORDER).unwrap()),
        Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
    ));
}

#[test]
fn decodes_fx_template_and_bounds_its_trading_sessions() {
    let mut fx_wire = definition_message(63, 337, b'A', b"GBX\x0a", &[18]);
    let lot_type_rules_block_length = 8 + 337 + 3 + 7 + 3;
    fx_wire[lot_type_rules_block_length] = 9;
    let sessions_group_offset = lot_type_rules_block_length + 3;
    fx_wire[sessions_group_offset + 2] = 1;
    let mut session = [b' '; 18];
    session[0..2].copy_from_slice(&20_000_u16.to_le_bytes());
    session[2..4].copy_from_slice(&u16::MAX.to_le_bytes());
    session[4..6].copy_from_slice(&20_100_u16.to_le_bytes());
    session[6..18].copy_from_slice(b"US1234567890");
    fx_wire.extend_from_slice(&session);

    let decoded = decode_cme_mdp_fx_definition_with_sessions(
        SbeMessage::decode(&fx_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.symbol, &fx_wire[8 + 35..8 + 55]);
    assert_eq!(decoded.decoded.definition.appl_id, 7);
    assert_eq!(decoded.trading_sessions.len(), 1);
    assert_eq!(
        decoded.trading_sessions.get(0),
        Some(CmeMdpFxTradingSession {
            trade_date: Some(20_000),
            settlement_date: None,
            maturity_date: Some(20_100),
            security_alt_id: b"US1234567890",
        })
    );
    assert_eq!(decoded.trading_sessions.get(1), None);

    let mut malformed = definition_message(63, 337, b'A', b"GBX\x0a", &[18]);
    malformed[lot_type_rules_block_length] = 9;
    malformed.truncate(malformed.len() - 3);
    assert!(matches!(
        decode_cme_mdp_fx_definition(SbeMessage::decode(&malformed, CME_MDP_BYTE_ORDER).unwrap()),
        Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
    ));
}

#[test]
fn rejects_wrong_profile_missing_gbx_and_malformed_group_tail() {
    let mut wrong_profile = futures_definition(b'A', b"GBX\x0a");
    wrong_profile[2..4].copy_from_slice(&55_u16.to_le_bytes());
    assert_eq!(
        decode_cme_mdp_futures_definition(
            SbeMessage::decode(&wrong_profile, CME_MDP_BYTE_ORDER).unwrap()
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)
    );

    let missing_gbx = futures_definition(b'A', b"GBI\x02");
    assert_eq!(
        decode_cme_mdp_futures_definition(
            SbeMessage::decode(&missing_gbx, CME_MDP_BYTE_ORDER).unwrap()
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::MissingGbxDepth)
    );

    let mut malformed_tail = futures_definition(b'A', b"GBX\x0a");
    malformed_tail.pop();
    assert!(matches!(
        decode_cme_mdp_futures_definition(
            SbeMessage::decode(&malformed_tail, CME_MDP_BYTE_ORDER).unwrap()
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::Sbe(_))
    ));
}
