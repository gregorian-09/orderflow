//! Pricing integration tests for CME definitions.
//!
//! Test cases include `decimal_price_scale_applies_display_factor_without_rounding`,
//! `decimal_price_scale_preserves_negative_prices_and_optional_ticks`,
//! `decimal_price_scale_rejects_unsupported_or_inexact_values`,
//! `price_display_decoder_reports_fractional_decimal_and_unknown_formats`, among related boundary
//! cases. The file is grouped under `crates/of_adapters/tests/venues/cme/cme_instrument_definition`
//! beside `decoding`, `fixtures`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

use super::fixtures::*;
use super::*;

#[test]
fn decimal_price_scale_applies_display_factor_without_rounding() {
    let cents = CmeMdpDecimalPriceScale::new(2).unwrap();
    assert_eq!(
        cents.normalize_globex_price(113_700 * 1_000_000_000, 10_000_000),
        Ok(113_700)
    );
    assert_eq!(
        cents.normalize_globex_tick(Some(25 * 1_000_000_000), 10_000_000),
        Ok(Some(25))
    );

    let mills = CmeMdpDecimalPriceScale::new(3).unwrap();
    assert_eq!(
        mills.normalize_globex_price(9_886_500_000_000, 10_000_000),
        Ok(98_865)
    );
    assert_eq!(
        mills.normalize_globex_tick(Some(500_000_000), 10_000_000),
        Ok(Some(5))
    );
}

#[test]
fn decimal_price_scale_preserves_negative_prices_and_optional_ticks() {
    let integer = CmeMdpDecimalPriceScale::new(0).unwrap();
    assert_eq!(
        integer.normalize_globex_price(-25_000_000_000, 1_000_000_000),
        Ok(-25)
    );
    assert_eq!(integer.normalize_globex_tick(None, 1_000_000_000), Ok(None));
}

#[test]
fn decimal_price_scale_rejects_unsupported_or_inexact_values() {
    assert_eq!(
        CmeMdpDecimalPriceScale::new(19),
        Err(CmeMdpPriceNormalizationError::InvalidScale { decimal_places: 19 })
    );
    let integer = CmeMdpDecimalPriceScale::new(0).unwrap();
    assert_eq!(
        integer.normalize_globex_price(1, 1_000_000_000),
        Err(CmeMdpPriceNormalizationError::PrecisionLoss)
    );
    assert_eq!(
        CmeMdpDecimalPriceScale::new(18)
            .unwrap()
            .normalize_globex_price(i64::MAX, i64::MAX),
        Err(CmeMdpPriceNormalizationError::Overflow)
    );
    assert_eq!(
        integer.normalize_globex_price(1, 0),
        Err(CmeMdpPriceNormalizationError::InvalidDisplayFactor)
    );
    assert_eq!(
        integer.normalize_globex_tick(Some(0), 1_000_000_000),
        Err(CmeMdpPriceNormalizationError::InvalidTick)
    );
    assert_eq!(
        CmeMdpDecimalPriceScale::for_display_format(2, CmeMdpPriceDisplayFormat::Fractional),
        Err(CmeMdpPriceNormalizationError::FractionalProduct)
    );
    assert_eq!(
        CmeMdpDecimalPriceScale::for_display_format(2, CmeMdpPriceDisplayFormat::Unknown),
        Err(CmeMdpPriceNormalizationError::UnknownDisplayFormat)
    );
}

#[test]
fn price_display_decoder_reports_fractional_decimal_and_unknown_formats() {
    let fractional_wire = definition_with_eligibility(1 << 11);
    let fractional = decode_cme_mdp_instrument_definition_with_price_display(
        SbeMessage::decode(&fractional_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(
        fractional.display_format,
        CmeMdpPriceDisplayFormat::Fractional
    );

    let non_fractional_wire = definition_with_eligibility(1);
    let non_fractional = decode_cme_mdp_instrument_definition_with_price_display(
        SbeMessage::decode(&non_fractional_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(
        non_fractional.display_format,
        CmeMdpPriceDisplayFormat::NonFractional
    );

    let unknown_wire = futures_definition(b'A', b"GBX\x0a");
    let unknown = decode_cme_mdp_instrument_definition_with_price_display(
        SbeMessage::decode(&unknown_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(unknown.display_format, CmeMdpPriceDisplayFormat::Unknown);
}

#[test]
fn option_tick_rule_distinguishes_null_standard_and_vtt_codes() {
    let cases = [
        (u8::MAX, CmeMdpOptionTickRule::NotVttEligible),
        (0, CmeMdpOptionTickRule::Standard),
        (17, CmeMdpOptionTickRule::Variable { code: 17 }),
    ];

    for (wire_value, expected) in cases {
        let mut wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
        wire[8 + 135] = wire_value;
        let decoded = decode_cme_mdp_option_definition_with_tick_rule(
            SbeMessage::decode(&wire, CME_MDP_BYTE_ORDER).unwrap(),
        )
        .unwrap();
        assert_eq!(decoded.tick_rule, expected);
    }

    let wrong_template = futures_definition(b'A', b"GBX\x0a");
    assert!(matches!(
        decode_cme_mdp_option_definition_with_tick_rule(
            SbeMessage::decode(&wrong_template, CME_MDP_BYTE_ORDER).unwrap(),
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)
    ));
}

#[test]
fn option_pricing_decoder_preserves_decimal9_strike_and_null() {
    let mut populated = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    populated[8 + 80..8 + 88].copy_from_slice(&(-12_345_000_000_i64).to_le_bytes());
    let decoded = decode_cme_mdp_option_definition_with_pricing(
        SbeMessage::decode(&populated, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.strike_price_mantissa, Some(-12_345_000_000));

    let mut null = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    null[8 + 80..8 + 88].copy_from_slice(&i64::MAX.to_le_bytes());
    let decoded = decode_cme_mdp_option_definition_with_pricing(
        SbeMessage::decode(&null, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.strike_price_mantissa, None);

    let wrong_template = futures_definition(b'A', b"GBX\x0a");
    assert!(matches!(
        decode_cme_mdp_option_definition_with_pricing(
            SbeMessage::decode(&wrong_template, CME_MDP_BYTE_ORDER).unwrap(),
        ),
        Err(CmeMdpInstrumentDefinitionDecodeError::WrongProfile)
    ));
}

#[test]
fn option_strike_uses_only_the_matching_underlying_future_factor() {
    let mut option_wire = option_definition_with_underlying();
    option_wire[8 + 80..8 + 88].copy_from_slice(&(120_i64 * 1_000_000_000).to_le_bytes());
    let option = decode_cme_mdp_option_definition_with_pricing_and_underlyings(
        SbeMessage::decode(&option_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();

    let mut future_wire = futures_definition(b'A', b"GBX\x0a");
    future_wire[8 + 55..8 + 59].copy_from_slice(&901_i32.to_le_bytes());
    future_wire[8 + 99..8 + 107].copy_from_slice(&10_000_000_i64.to_le_bytes());
    let future = decode_cme_mdp_futures_definition_with_price_display(
        SbeMessage::decode(&future_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();

    assert_eq!(
        normalize_cme_mdp_option_strike(option, future, CmeMdpDecimalPriceScale::new(2).unwrap()),
        Ok(Some(120))
    );

    let mut unrelated_future_wire = future_wire.clone();
    unrelated_future_wire[8 + 55..8 + 59].copy_from_slice(&902_i32.to_le_bytes());
    let unrelated_future = decode_cme_mdp_futures_definition_with_price_display(
        SbeMessage::decode(&unrelated_future_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(
        normalize_cme_mdp_option_strike(
            option,
            unrelated_future,
            CmeMdpDecimalPriceScale::new(2).unwrap()
        ),
        Err(
            CmeMdpOptionStrikeNormalizationError::UnderlyingSecurityIdMismatch {
                expected_security_id: 901,
                actual_security_id: 902,
            }
        )
    );

    let empty_option_wire = definition_message(55, 221, b'A', b"GBX\x0a", &[24, 24]);
    let empty_option = decode_cme_mdp_option_definition_with_pricing_and_underlyings(
        SbeMessage::decode(&empty_option_wire, CME_MDP_BYTE_ORDER).unwrap(),
    )
    .unwrap();
    assert_eq!(
        normalize_cme_mdp_option_strike(
            empty_option,
            future,
            CmeMdpDecimalPriceScale::new(2).unwrap()
        ),
        Err(CmeMdpOptionStrikeNormalizationError::UnderlyingCount { count: 0 })
    );
}

#[test]
fn current_vtt_tables_use_exact_globex_decimal9_boundaries() {
    const SCALE: i64 = 1_000_000_000;
    let cases = [
        (1, 500 * SCALE, 5 * SCALE),
        (1, 500 * SCALE + 1, 10 * SCALE),
        (2, 5 * SCALE, 500_000_000),
        (2, 5 * SCALE + 1, SCALE),
        (3, 10 * SCALE, SCALE),
        (3, 10 * SCALE + 1, 2 * SCALE),
        (4, 500 * SCALE, 5 * SCALE),
        (4, 500 * SCALE + 1, 25 * SCALE),
        (10, 300 * SCALE, 5 * SCALE),
        (10, 300 * SCALE + 1, 25 * SCALE),
        (11, -300 * SCALE, 5 * SCALE),
        (11, -300 * SCALE - 1, 10 * SCALE),
        (12, -5 * SCALE, 250_000_000),
        (12, -5 * SCALE - 1, 500_000_000),
        (13, 25 * SCALE, SCALE),
        (13, 25 * SCALE + 1, 5 * SCALE),
        (14, -25 * SCALE, 2_500_000_000),
        (14, -25 * SCALE - 1, 5 * SCALE),
        (15, 1_000 * SCALE, 5 * SCALE),
        (15, 1_000 * SCALE + 1, 25 * SCALE),
        (16, -5_000 * SCALE, 25 * SCALE),
        (16, -5_000 * SCALE - 1, 50 * SCALE),
        (17, -10_000 * SCALE, 25 * SCALE),
        (17, -2_000 * SCALE, 10 * SCALE),
        (17, -500 * SCALE, 5 * SCALE),
        (17, 500 * SCALE + 1, 10 * SCALE),
        (17, 2_000 * SCALE + 1, 25 * SCALE),
        (17, 10_000 * SCALE + 1, 50 * SCALE),
        (18, -50_000 * SCALE, 50 * SCALE),
        (18, -10_000 * SCALE, 25 * SCALE),
        (18, -500 * SCALE, 5 * SCALE),
        (18, 500 * SCALE + 1, 25 * SCALE),
        (18, 10_000 * SCALE + 1, 50 * SCALE),
        (18, 50_000 * SCALE + 1, 100 * SCALE),
    ];

    for (code, price, expected_tick) in cases {
        let table = CmeMdpVariableTickTable::from_code(code).unwrap();
        assert_eq!(
            table.tick_mantissa_for_price(price),
            Ok(expected_tick),
            "VTT {code} at Decimal9 price {price}"
        );
    }
}

#[test]
fn vtt_table_selection_rejects_codes_without_a_published_table() {
    for code in [0, 5, 9, 19, u8::MAX] {
        assert_eq!(
            CmeMdpVariableTickTable::from_code(code),
            Err(CmeMdpPriceNormalizationError::UnsupportedVariableTickRule { code })
        );
    }
}

#[test]
fn vtt_tick_normalization_uses_globex_price_then_display_factor() {
    let table = CmeMdpVariableTickTable::from_code(1).unwrap();
    assert_eq!(
        table.normalize_tick_for_price(510_000_000_000, 10_000_000, 2),
        Ok(10)
    );
    assert_eq!(
        table.normalize_tick_for_price(510_000_000_000, 0, 2),
        Err(CmeMdpPriceNormalizationError::InvalidDisplayFactor)
    );
}
