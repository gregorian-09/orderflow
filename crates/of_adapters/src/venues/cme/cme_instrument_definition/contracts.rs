//! Public borrowed value types shared by CME definition decoders and consumers.
//!
//! Key declarations and helpers are `CmeMdpInstrumentDefinitionAction`,
//! `CmeMdpDecodedInstrumentDefinition`, `CmeMdpDecodedInstrumentDefinitionWithSymbol`,
//! `CmeMdpInstrumentPriceMetadata`, `CmeMdpDecodedInstrumentDefinitionWithPriceMetadata`, plus
//! related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_instrument_definition` beside `decoder`, `pricing`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::{
    CmeMdpInstrumentDirectory, CmeMdpInstrumentDirectoryApply, CmeMdpInstrumentDirectoryError,
    SbeRepeatingGroup,
};

/// The lifecycle action represented by one validated CME definition update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpInstrumentDefinitionAction {
    /// Add or establish a definition from an instrument replay/snapshot.
    Initial,
    /// Modify an existing definition from an incremental update.
    Modify,
    /// Remove an existing definition from an incremental update.
    Delete,
}

impl CmeMdpInstrumentDefinitionAction {
    /// Decodes the `SecurityUpdateAction` wire value used by CME updates.
    ///
    /// CME uses `A` for an added definition, `M` for modification, and `D` for
    /// deletion. `A` is also used for definitions received from instrument replay.
    pub const fn from_wire(value: u8) -> Option<Self> {
        match value {
            b'A' => Some(Self::Initial),
            b'M' => Some(Self::Modify),
            b'D' => Some(Self::Delete),
            _ => None,
        }
    }

    /// Returns the wire value for an incremental action, if it has one.
    pub const fn wire_value(self) -> Option<u8> {
        match self {
            Self::Initial => None,
            Self::Modify => Some(b'M'),
            Self::Delete => Some(b'D'),
        }
    }
}

/// One decoded channel-310 futures definition and its lifecycle action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinition {
    /// Lifecycle action from CME tag 980 `SecurityUpdateAction`.
    pub action: CmeMdpInstrumentDefinitionAction,
    /// Scalar reference-data fields used by the channel-310 MBP runtime.
    pub definition: CmeMdpInstrumentDefinition,
}

/// A decoded channel-310 definition paired with its borrowed tag 55 symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinitionWithSymbol<'a> {
    /// The decoded scalar definition and lifecycle action.
    pub decoded: CmeMdpDecodedInstrumentDefinition,
    /// Borrowed fixed-width tag 55 symbol, including CME padding bytes.
    pub symbol: &'a [u8],
}

/// Exact fixed-point price metadata retained by a schema-13 CME definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpInstrumentPriceMetadata {
    /// Tag 969 `MinPriceIncrement` mantissa at the schema's fixed exponent -9.
    /// `None` represents the schema null sentinel used by optional templates.
    pub min_price_increment_mantissa: Option<i64>,
    /// Tag 9787 `DisplayFactor` mantissa at the schema's fixed exponent -9.
    pub display_factor_mantissa: i64,
}

/// A decoded definition with its borrowed symbol and exact price metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinitionWithPriceMetadata<'a> {
    /// Common scalar definition, action, and borrowed symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Price conversion metadata from the template-specific root offsets.
    pub price: CmeMdpInstrumentPriceMetadata,
}

/// Price display format indicated by CME tag 872 eligibility bit 11.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpPriceDisplayFormat {
    /// The definition identifies a fractional-display instrument.
    Fractional,
    /// The definition carries eligibility attributes with the fractional bit clear.
    /// This does not establish variable-tick-table eligibility.
    NonFractional,
    /// The definition does not carry eligibility attributes to establish format.
    Unknown,
}

/// A definition with exact price values and its schema-reported display format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'a> {
    /// The decoded scalar fields, lifecycle action, and borrowed symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Exact tag 969 and tag 9787 Decimal9 mantissas.
    pub price: CmeMdpInstrumentPriceMetadata,
    /// Fractional-product eligibility from tag 872 bit 11, when present.
    pub display_format: CmeMdpPriceDisplayFormat,
}

/// An option definition with its display eligibility and tag-6350 tick rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithTickRule<'a> {
    /// Common definition fields, price metadata, and display eligibility.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'a>,
    /// Tag 6350 classification. Variable bands require separate table data.
    pub tick_rule: CmeMdpOptionTickRule,
}

/// An option definition with its exact schema-13 tag-202 strike and tick rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithPricing<'a> {
    /// Decoded option fields, price metadata, display format, and tick rule.
    pub definition: CmeMdpDecodedOptionDefinitionWithTickRule<'a>,
    /// Optional tag-202 Decimal9 strike mantissa; `i64::MAX` is null.
    pub strike_price_mantissa: Option<i64>,
}

/// An option's exact pricing data paired with its borrowed underlying IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithPricingAndUnderlyings<'a> {
    /// Option strike, VTT code, and price display metadata.
    pub pricing: CmeMdpDecodedOptionDefinitionWithPricing<'a>,
    /// Underlying SecurityIDs and symbols from the validated schema group.
    pub underlyings: CmeMdpOptionUnderlyings<'a>,
}

/// A schema-13 futures definition with exact price and display metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedFuturesDefinitionWithPriceDisplay<'a> {
    /// Common futures definition, symbol, price metadata, and display format.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'a>,
}

/// One option underlying from the schema-13 `NoUnderlyings` group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpOptionUnderlying<'a> {
    /// Underlying CME `SecurityID` from tag 309.
    pub security_id: i32,
    /// Borrowed fixed-width underlying symbol from tag 311, including padding.
    pub symbol: &'a [u8],
}

/// Allocation-free view of an option definition's underlying instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpOptionUnderlyings<'a> {
    pub(super) entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpOptionUnderlyings<'a> {
    /// Returns the number of underlying rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether this option has no underlying rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one borrowed underlying row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpOptionUnderlying<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        Some(CmeMdpOptionUnderlying {
            security_id: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            symbol: &bytes[4..24],
        })
    }
}

/// One spread leg from the schema-13 `NoLegs` group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpSpreadLeg {
    /// Leg CME `SecurityID` from tag 602.
    pub security_id: i32,
    /// Raw tag-624 side: 1 means buy and 2 means sell.
    pub side: u8,
    /// Optional tag-623 quantity ratio; 255 is the schema null sentinel.
    pub ratio_quantity: Option<u8>,
    /// Optional tag-566 Decimal9 price mantissa; `i64::MIN` is null.
    pub price_mantissa: Option<i64>,
    /// Optional tag-1017 Decimal32 delta mantissa; `i32::MIN` is null.
    pub option_delta_mantissa: Option<i32>,
}

/// Allocation-free view of a spread definition's legs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpSpreadLegs<'a> {
    pub(super) entries: SbeRepeatingGroup<'a>,
}

impl CmeMdpSpreadLegs<'_> {
    /// Returns the number of spread leg rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the spread has no leg rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one decoded leg without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpSpreadLeg> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        let price_mantissa = i64::from_le_bytes(bytes[6..14].try_into().ok()?);
        let option_delta_mantissa = i32::from_le_bytes(bytes[14..18].try_into().ok()?);
        Some(CmeMdpSpreadLeg {
            security_id: i32::from_le_bytes(bytes[0..4].try_into().ok()?),
            side: bytes[4],
            ratio_quantity: (bytes[5] != u8::MAX).then_some(bytes[5]),
            price_mantissa: (price_mantissa != i64::MIN).then_some(price_mantissa),
            option_delta_mantissa: (option_delta_mantissa != i32::MIN)
                .then_some(option_delta_mantissa),
        })
    }
}

/// A spread definition with its borrowed, typed leg rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedSpreadDefinitionWithLegs<'a> {
    /// Scalar definition, lifecycle action, and borrowed spread symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed leg values from the schema-13 repeating group.
    pub legs: CmeMdpSpreadLegs<'a>,
}

/// One related repo instrument from the schema-13 `NoRelatedInstruments` group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoRelatedInstrument<'a> {
    /// Related CME `SecurityID` from tag 1650.
    pub security_id: i32,
    /// Borrowed fixed-width tag-1649 related symbol, including padding.
    pub symbol: &'a [u8],
    /// Optional tag-37724 instrument GUID; `u64::MAX` is the null sentinel.
    pub instrument_guid: Option<u64>,
}

/// Allocation-free view of a repo definition's related instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoRelatedInstruments<'a> {
    pub(super) entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpRepoRelatedInstruments<'a> {
    /// Returns the number of related repo rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the repo has no related instrument rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one related repo instrument without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpRepoRelatedInstrument<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        let instrument_guid = u64::from_le_bytes(bytes[24..32].try_into().ok()?);
        Some(CmeMdpRepoRelatedInstrument {
            security_id: i32::from_le_bytes(bytes[0..4].try_into().ok()?),
            symbol: &bytes[4..24],
            instrument_guid: (instrument_guid != u64::MAX).then_some(instrument_guid),
        })
    }
}

/// A repo definition with its borrowed related-instrument rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedRepoDefinitionWithRelatedInstruments<'a> {
    /// Scalar definition, lifecycle action, and borrowed repo symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed related repo IDs, symbols, and optional GUIDs.
    pub related_instruments: CmeMdpRepoRelatedInstruments<'a>,
}

/// One collateral instrument from a schema-13 repo `NoUnderlyings` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoUnderlying<'a> {
    /// Optional CME `SecurityID` from tag 309; `i32::MIN` is the null sentinel.
    pub security_id: Option<i32>,
    /// Borrowed fixed-width tag-311 symbol, including padding.
    pub symbol: &'a [u8],
    /// Borrowed fixed-width tag-458 alternate identifier, including padding.
    pub alternate_id: &'a [u8],
    /// Tag 459 alternate-identifier source (1 is CUSIP, 4 is ISIN).
    pub alternate_id_source: i32,
    /// Borrowed fixed-width tag-2720 full name, including padding.
    pub full_name: &'a [u8],
    /// Borrowed fixed-width tag-310 security type, including padding.
    pub security_type: &'a [u8],
    /// Borrowed fixed-width tag-592 country code, including padding.
    pub country_of_issue: &'a [u8],
    /// Borrowed fixed-width tag-306 issuer, including padding.
    pub issuer: &'a [u8],
    /// Optional maximum lifetime in years from tag 37717; 255 is null.
    pub max_lifetime_years: Option<u8>,
    /// Optional minimum days to maturity from tag 37718; 65535 is null.
    pub min_days_to_maturity: Option<u16>,
    /// Optional tag-37519 underlying instrument GUID; `u64::MAX` is null.
    pub instrument_guid: Option<u64>,
    /// Optional tag-542 maturity date as days since the Unix epoch; 65535 is null.
    pub maturity_date_days: Option<u16>,
}

/// Allocation-free view of a repo definition's collateral instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoUnderlyings<'a> {
    pub(super) entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpRepoUnderlyings<'a> {
    /// Returns the number of collateral rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether this repo has no collateral rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one decoded collateral row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpRepoUnderlying<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        let security_id = i32::from_le_bytes(bytes[20..24].try_into().ok()?);
        let alternate_id_source = i32::from_le_bytes(bytes[36..40].try_into().ok()?);
        let min_days_to_maturity = u16::from_le_bytes(bytes[106..108].try_into().ok()?);
        let instrument_guid = u64::from_le_bytes(bytes[108..116].try_into().ok()?);
        let maturity_date_days = u16::from_le_bytes(bytes[116..118].try_into().ok()?);
        Some(CmeMdpRepoUnderlying {
            symbol: &bytes[0..20],
            security_id: (security_id != i32::MIN).then_some(security_id),
            alternate_id: &bytes[24..36],
            alternate_id_source,
            full_name: &bytes[40..70],
            security_type: &bytes[70..78],
            country_of_issue: &bytes[78..80],
            issuer: &bytes[80..105],
            max_lifetime_years: (bytes[105] != u8::MAX).then_some(bytes[105]),
            min_days_to_maturity: (min_days_to_maturity != u16::MAX)
                .then_some(min_days_to_maturity),
            instrument_guid: (instrument_guid != u64::MAX).then_some(instrument_guid),
            maturity_date_days: (maturity_date_days != u16::MAX).then_some(maturity_date_days),
        })
    }
}

/// A repo definition with its borrowed collateral rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedRepoDefinitionWithUnderlyings<'a> {
    /// Scalar definition, lifecycle action, and borrowed repo symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed repo collateral values from the schema-13 repeating group.
    pub underlyings: CmeMdpRepoUnderlyings<'a>,
}

/// One tailor-made repo broken-date contract from the schema-13 group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoBrokenDate {
    /// External broken-date contract identifier from tag 39031.
    pub guid: u64,
    /// CME instrument identifier from tag 39027.
    pub security_id: i32,
    /// Start date from tag 6748 as days since the Unix epoch.
    pub start_date_days: u16,
    /// End date from tag 6741 as days since the Unix epoch.
    pub end_date_days: u16,
}

/// Allocation-free view of a repo definition's broken-date rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpRepoBrokenDates<'a> {
    pub(super) entries: SbeRepeatingGroup<'a>,
}

impl CmeMdpRepoBrokenDates<'_> {
    /// Returns the number of broken-date rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the repo has no broken-date rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one broken-date row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpRepoBrokenDate> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        Some(CmeMdpRepoBrokenDate {
            guid: u64::from_le_bytes(bytes[0..8].try_into().ok()?),
            security_id: i32::from_le_bytes(bytes[8..12].try_into().ok()?),
            start_date_days: u16::from_le_bytes(bytes[12..14].try_into().ok()?),
            end_date_days: u16::from_le_bytes(bytes[14..16].try_into().ok()?),
        })
    }
}

/// A repo definition with its related instruments and broken-date rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedRepoDefinitionWithRelationships<'a> {
    /// Scalar definition, lifecycle action, and borrowed repo symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed related repo IDs, symbols, and optional GUIDs.
    pub related_instruments: CmeMdpRepoRelatedInstruments<'a>,
    /// Borrowed broken-date contract identifiers and date ranges.
    pub broken_dates: CmeMdpRepoBrokenDates<'a>,
}

/// An option definition with its borrowed, typed underlying rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedOptionDefinitionWithUnderlyings<'a> {
    /// Scalar definition, lifecycle action, and borrowed option symbol.
    pub definition: CmeMdpDecodedInstrumentDefinitionWithSymbol<'a>,
    /// Borrowed underlying IDs and symbols from the schema-13 repeating group.
    pub underlyings: CmeMdpOptionUnderlyings<'a>,
}

/// One borrowed FX trading-session row from a schema-13 template-63 definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpFxTradingSession<'a> {
    /// Tag 75 trade date as days since the Unix epoch, or `None` when null.
    pub trade_date: Option<u16>,
    /// Tag 64 settlement date as days since the Unix epoch, or `None` when null.
    pub settlement_date: Option<u16>,
    /// Tag 541 maturity date as days since the Unix epoch, or `None` when null.
    pub maturity_date: Option<u16>,
    /// Borrowed, fixed-width tag 455 ISIN bytes, including padding.
    pub security_alt_id: &'a [u8],
}

/// Allocation-free view of the FX trading-session rows in one definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpFxTradingSessions<'a> {
    pub(super) entries: SbeRepeatingGroup<'a>,
}

impl<'a> CmeMdpFxTradingSessions<'a> {
    /// Returns the number of trading-session rows.
    pub const fn len(self) -> usize {
        self.entries.len()
    }

    /// Returns whether the definition has no trading-session rows.
    pub const fn is_empty(self) -> bool {
        self.entries.is_empty()
    }

    /// Returns one decoded trading-session row without allocating.
    pub fn get(self, index: usize) -> Option<CmeMdpFxTradingSession<'a>> {
        let bytes = self.entries.entries().nth(index)?.bytes();
        // The schema decoder validates the block length before this view is
        // constructed, so each entry contains all 18 bytes used below.
        let date = |offset| {
            let raw = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
            (raw != u16::MAX).then_some(raw)
        };
        Some(CmeMdpFxTradingSession {
            trade_date: date(0),
            settlement_date: date(2),
            maturity_date: date(4),
            security_alt_id: &bytes[6..18],
        })
    }
}

/// An FX definition with its borrowed symbol and typed trading-session view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmeMdpDecodedFxInstrumentDefinitionWithSessions<'a> {
    /// Common scalar definition and lifecycle action.
    pub decoded: CmeMdpDecodedInstrumentDefinition,
    /// Borrowed fixed-width tag 55 symbol, including CME padding bytes.
    pub symbol: &'a [u8],
    /// Borrowed per-trade-date settlement and maturity schedule.
    pub trading_sessions: CmeMdpFxTradingSessions<'a>,
}

impl CmeMdpDecodedInstrumentDefinitionWithSymbol<'_> {
    /// Applies this decoded action to the existing fixed-capacity identity owner.
    ///
    /// Initial/modify actions pass the decoded tag 55 symbol to the directory;
    /// delete ignores it according to the directory contract. The directory
    /// validates timestamp order and stages symbol validation before mutation.
    ///
    /// # Errors
    /// Returns the directory's capacity, symbol, missing-entry, stale-update,
    /// or ambiguous-update failure without partially changing the directory.
    pub fn apply_to_directory<const CAPACITY: usize, const SYMBOL_CAPACITY: usize>(
        &self,
        directory: &mut CmeMdpInstrumentDirectory<CAPACITY, SYMBOL_CAPACITY>,
    ) -> Result<CmeMdpInstrumentDirectoryApply<SYMBOL_CAPACITY>, CmeMdpInstrumentDirectoryError>
    {
        directory.apply(
            self.decoded.action,
            self.decoded.definition,
            Some(self.symbol),
        )
    }
}
