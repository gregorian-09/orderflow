# CME Instrument Definitions

This page describes the schema 13 Security Definition decoders and the bounded
reference-data types they return. These APIs decode SBE message bodies; they do
not subscribe to a definition feed, persist a directory, or decide whether an
instrument is tradable. The host owns message acquisition, channel sequencing,
freshness policy, and the lifetime of every borrowed message buffer.

## Decode one definition

Start with the [`SbeMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L267)
from the CME packet decoder. A template-specific decoder checks the schema and
template identity, the required root fields, repeating-group dimensions, and
the definition's runtime invariants before returning a value. The fixed
template identifiers are
[`CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L19),
[`CME_MDP_OPTION_DEFINITION_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L21),
[`CME_MDP_SPREAD_DEFINITION_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L23),
[`CME_MDP_FIXED_INCOME_DEFINITION_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L25),
[`CME_MDP_REPO_DEFINITION_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L27),
and [`CME_MDP_FX_DEFINITION_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L29).
They pin the decoder to the currently implemented channel-310 schema profile;
they are not negotiated dynamically.

The basic entry points are
[`decode_cme_mdp_futures_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L113),
[`decode_cme_mdp_option_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L153),
[`decode_cme_mdp_spread_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L355),
[`decode_cme_mdp_fixed_income_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L389),
[`decode_cme_mdp_repo_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L423),
and [`decode_cme_mdp_fx_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L455).
Each returns a copyable
[`CmeMdpDecodedInstrumentDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L54)
containing an [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L56)
and the validated scalar [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L58).
The scalar value,
[`CmeMdpInstrumentDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L21),
has the host-independent fields
[`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L23),
[`appl_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L25),
[`market_segment_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L27),
[`market_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L29),
[`last_update_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L31),
and [`trading_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L33).
`market_depth` must be positive. `last_update_time_ns` is the tag 779 UTC
timestamp in nanoseconds; `trading_status` preserves the raw venue value and
does not encode a project-wide tradability decision.

[`CmeMdpInstrumentDefinitionAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L19)
maps wire bytes through
[`from_wire`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L33):
`A` becomes [`Initial`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L21),
`M` becomes [`Modify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L23),
and `D` becomes [`Delete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L25).
[`wire_value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L43)
returns no byte for `Initial`, because the initial action is represented by
replay/snapshot context rather than a supported incremental value.

## Preserve the symbol and richer metadata

Use a `with_symbol` decoder when the result must be applied to an instrument
directory:
[`decode_cme_mdp_futures_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L129),
[`decode_cme_mdp_option_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L164),
[`decode_cme_mdp_spread_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L366),
[`decode_cme_mdp_fixed_income_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L400),
[`decode_cme_mdp_repo_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L434),
and [`decode_cme_mdp_fx_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L466).
They return
[`CmeMdpDecodedInstrumentDefinitionWithSymbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L63):
[`decoded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L65)
owns the scalar value, while [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L67)
borrows the fixed-width tag 55 bytes, including padding. The message storage
must remain alive until the caller finishes using that slice or copies it into
owned storage.

For scale-aware consumers,
[`decode_cme_mdp_instrument_definition_with_price_metadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L515)
returns [`CmeMdpDecodedInstrumentDefinitionWithPriceMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L82).
Its [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L84)
contains the scalar fields and borrowed symbol; [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L86)
contains [`min_price_increment_mantissa`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L75)
and [`display_factor_mantissa`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L77)
at the schema's Decimal9 scale. The `min_price_increment_mantissa` may be
`None` for a schema null sentinel; neither mantissa is a decimal floating-point
value.

[`decode_cme_mdp_instrument_definition_with_price_display`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L575)
adds a [`display_format`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L110)
to [`CmeMdpDecodedInstrumentDefinitionWithPriceDisplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L104).
The value is [`Fractional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L94),
[`NonFractional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L97),
or [`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L99)
according to the tag 872 eligibility bit. Its [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L106) and [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L108) fields retain the common decoded value and exact mantissas. `NonFractional` does not imply a uniform tick rule.

## Option, spread, repo, and FX groups

The richer decoders return borrowed repeating-group views. Their indexed
accessors let callers inspect rows without allocating a `Vec`; an out-of-range
index returns `None`. These views
borrow the `SbeMessage` bytes, so do not retain them after releasing that
buffer.

| Definition | Result and row view | Meaning |
| --- | --- | --- |
| Options | [`CmeMdpDecodedOptionDefinitionWithUnderlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L425), [`CmeMdpOptionUnderlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L158), [`CmeMdpOptionUnderlying`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L149) | Borrowed tag 309 SecurityID and tag 311 symbol rows. The wrapper has [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L427) and [`underlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L429); the view exposes [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L164), [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L169), and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L174). Each row has [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L151) and [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L153). |
| Spreads | [`CmeMdpDecodedSpreadDefinitionWithLegs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L233), [`CmeMdpSpreadLegs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L200), [`CmeMdpSpreadLeg`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L185) | The wrapper has [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L235) and [`legs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L237); the view exposes [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L206), [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L211), and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L216). Each leg has [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L187), [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L189), optional [`ratio_quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L191), [`price_mantissa`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L193), and [`option_delta_mantissa`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L195). Side is raw tag 624: 1 is buy and 2 is sell. |
| Repo related instruments | [`CmeMdpDecodedRepoDefinitionWithRelatedInstruments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L282), [`CmeMdpRepoRelatedInstruments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L253), [`CmeMdpRepoRelatedInstrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L242) | The wrapper has [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L284) and [`related_instruments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L286); the view exposes [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L259), [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L264), and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L269). Rows carry [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L244), [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L246), and [`instrument_guid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L248). |
| Repo collateral | [`CmeMdpDecodedRepoDefinitionWithUnderlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L363), [`CmeMdpRepoUnderlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L320), [`CmeMdpRepoUnderlying`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L291) | The wrapper has [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L365) and [`underlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L367); the view exposes [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L326), [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L331), and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L336). Rows contain optional [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L293), padded identifiers/names, classifications, issuer/country, optional lifetime/maturity values, and GUID. The remaining fields are [`alternate_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L297), [`alternate_id_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L299), [`full_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L301), [`security_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L303), [`country_of_issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L305), [`issuer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L307), [`max_lifetime_years`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L309), [`min_days_to_maturity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L311), [`instrument_guid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L313), and [`maturity_date_days`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L315). |
| Repo broken dates | [`CmeMdpDecodedRepoDefinitionWithRelationships`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L414), [`CmeMdpRepoBrokenDates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L385), [`CmeMdpRepoBrokenDate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L372) | The wrapper has [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L416), [`related_instruments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L418), and [`broken_dates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L420). The view exposes [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L391), [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L396), and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L401). A row's [`guid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L374), [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L376), [`start_date_days`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L378), and [`end_date_days`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L380) are fixed-width values; dates count days since the Unix epoch. |
| FX sessions | [`CmeMdpDecodedFxInstrumentDefinitionWithSessions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L482), [`CmeMdpFxTradingSessions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L447), [`CmeMdpFxTradingSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L434) | The wrapper has [`decoded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L484), [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L486), and [`trading_sessions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L488). The view exposes [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L453), [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L458), and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L463). Rows contain optional [`trade_date`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L436), [`settlement_date`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L438), [`maturity_date`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L440), and borrowed [`security_alt_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L442). |

The corresponding entry points are
[`decode_cme_mdp_option_definition_with_underlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L188),
[`decode_cme_mdp_spread_definition_with_legs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L216),
[`decode_cme_mdp_repo_definition_with_related_instruments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L241),
[`decode_cme_mdp_repo_definition_with_underlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L266),
[`decode_cme_mdp_repo_definition_with_relationships`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L288),
and [`decode_cme_mdp_fx_definition_with_sessions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L482).
Option-specific wrappers add pricing or tick interpretation through
[`decode_cme_mdp_option_definition_with_tick_rule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L606),
[`decode_cme_mdp_option_definition_with_pricing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L632),
and [`decode_cme_mdp_option_definition_with_pricing_and_underlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L648).
Futures display metadata is available from
[`decode_cme_mdp_futures_definition_with_price_display`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L669).

[`CmeMdpDecodedOptionDefinitionWithTickRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L115) contains [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L117) and [`tick_rule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L119). [`CmeMdpDecodedOptionDefinitionWithPricing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L124) adds [`strike_price_mantissa`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L128), and [`CmeMdpDecodedOptionDefinitionWithPricingAndUnderlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L133) combines [`pricing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L135) with [`underlyings`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L137). [`CmeMdpDecodedFuturesDefinitionWithPriceDisplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L142) wraps the common display result for futures.

Exact-integer conversion uses [`CmeMdpDecimalPriceScale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L19), [`CmeMdpOptionTickRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L204), and [`CmeMdpVariableTickTable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L232). Create an output scale with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L29) or [`for_display_format`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L45); the latter accepts only non-fractional display. [`normalize_globex_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L74) and [`normalize_globex_tick`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L95) apply the display factor without floating point or rounding. [`CmeMdpVariableTickTable::from_code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L242) rejects unsupported codes; [`tick_mantissa_for_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L262) selects a band using the original Decimal9 price; [`normalize_tick_for_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L342) applies the display factor and output scale. [`normalize_cme_mdp_option_strike`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L420) requires exactly one option underlying and a matching futures SecurityID. It returns explicit [`CmeMdpPriceNormalizationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L119) or [`CmeMdpOptionStrikeNormalizationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L358) for unsupported scale/rule, precision loss, mismatch, or overflow; it does not silently round.

## Apply actions to a bounded directory

[`CmeMdpInstrumentDefinitionTable<CAPACITY>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L178)
owns a fixed-capacity array of scalar definitions. Create it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L185);
[`capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L196),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L201),
and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L206)
describe occupancy. [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L211),
[`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L217),
and [`iter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L226)
query by [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L23). [`apply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L238)
inserts an initial definition, replaces a newer one, treats an identical
same-time value as a duplicate, and rejects stale or ambiguous same-time
changes. [`remove`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L286)
deletes by ID; [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L303)
clears all entries.

A host can decode and apply a futures update as one bounded step. The
[`decode_cme_mdp_futures_definition_with_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L129)
result exposes the action and scalar definition for
[`CmeMdpInstrumentDefinitionTable::apply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L238); the
borrowed symbol remains valid only as long as the message buffer remains alive.

```rust
use of_adapters::{
    CmeMdpDecodedInstrumentDefinitionApply, CmeMdpInstrumentDefinitionDecodeError,
    CmeMdpInstrumentDefinitionTable, SbeMessage,
    decode_cme_mdp_futures_definition_with_symbol,
};
use std::error::Error;

fn apply_futures_update<const CAPACITY: usize>(
    message: SbeMessage<'_>,
    table: &mut CmeMdpInstrumentDefinitionTable<CAPACITY>,
) -> Result<CmeMdpInstrumentDefinitionApply, Box<dyn Error>> {
    let decoded = decode_cme_mdp_futures_definition_with_symbol(message)?;
    Ok(table.apply(decoded.decoded.action, decoded.decoded.definition)?)
}
```

The caller supplies an already framed SBE message and applies its channel
sequencing policy before calling this function. The table mutates only after
the message has decoded and passed schema/runtime validation.

When the host needs an owned symbol directory instead of the scalar table, call
[`CmeMdpDecodedInstrumentDefinitionWithSymbol::apply_to_directory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L501). It copies the borrowed tag 55 value into the directory's configured symbol storage and applies the same initial/modify/delete action. Directory validation occurs before publication; on error, the directory remains unchanged.

Results are [`Inserted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L71),
[`Updated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L73),
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L78),
or [`Deleted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L80)
through [`CmeMdpInstrumentDefinitionApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L69).
The table's [`CmeMdpInstrumentDefinitionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L89)
distinguishes [`ZeroCapacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L91),
[`CapacityExceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L93),
[`InvalidMarketDepth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L100),
[`MissingDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L102),
[`StaleUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L107),
and [`AmbiguousUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L116).

The decoder returns
[`CmeMdpInstrumentDefinitionDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L38)
for [`WrongProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L40),
malformed [`Sbe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L42)
input, [`GroupBlockTooShort`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L44),
[`TrailingBytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L51),
[`InvalidAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L56),
[`MissingGbxDepth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L58),
or [`InvalidDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L60).
All these failures occur before a decoded value is returned. Applying a valid
result to a table or directory is a separate operation with its own capacity
and ordering errors.

## Related references

- [CME MDP adapter components](cme-mdp.md) covers packet parsing, channel
  admission, books, recovery, and the runtime adapter.
- [SBE message and group decoding](sbe-decoding.md) explains the borrowed
  message and repeating-group cursor contracts used by these decoders.
- [Adapter timestamp and fixed-point normalization](adapter-normalization.md)
  describes checked host-side unit conversion.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`CmeMdpInstrumentDirectoryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L123)

| Variant field | Meaning |
| --- | --- |
| [`SymbolTooLong.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L133) | Supplied symbol length. |
| [`SymbolTooLong.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L135) | Configured symbol storage width. |
| [`NonAsciiSymbol.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L140) | Zero-based byte index. |
| [`NonAsciiSymbol.byte`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L142) | Rejected byte value. |
| [`CapacityExceeded.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L149) | Instrument that could not be inserted. |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L151) | Configured table capacity. |
| [`MissingDefinition.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L156) | Instrument that was not found. |
| [`StaleUpdate.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L161) | Instrument being updated. |
| [`AmbiguousUpdate.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L170) | Instrument being updated. |
| [`AmbiguousUpdate.update_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L172) | Shared tag 779 value. |
| [`StaleUpdate.existing_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L163) | Existing tag 779 value. |
| [`StaleUpdate.received_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L165) | Received tag 779 value. |

### [`CmeMdpInstrumentDefinitionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L89)

| Variant field | Meaning |
| --- | --- |
| [`CapacityExceeded.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L95) | Instrument that could not be inserted. |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L97) | Configured table capacity. |
| [`MissingDefinition.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L104) | Instrument that was not found. |
| [`StaleUpdate.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L109) | Instrument being updated. |
| [`AmbiguousUpdate.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L118) | Instrument being updated. |
| [`AmbiguousUpdate.update_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L120) | Shared tag 779 value. |
| [`StaleUpdate.existing_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L111) | Existing tag 779 value. |
| [`StaleUpdate.received_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L113) | Received tag 779 value. |

### [`CmeMdpOptionStrikeNormalizationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L358)

| Variant field | Meaning |
| --- | --- |
| [`UnderlyingCount.count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L362) | Number of underlyings declared by the option definition. |
| [`UnderlyingSecurityIdMismatch.expected_security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L367) | SecurityID required by the option definition. |
| [`UnderlyingSecurityIdMismatch.actual_security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L369) | SecurityID in the supplied future definition. |

### [`CmeMdpInstrumentDirectoryApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L232)

| Variant field | Meaning |
| --- | --- |
| [`Updated.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L238) | Identity that was present before the update. |
| [`Deleted.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L245) | Identity that was removed. |

### [`CmeMdpInstrumentDefinitionApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L69)

| Variant field | Meaning |
| --- | --- |
| [`Updated.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L75) | Definition that was present before the update. |
| [`Deleted.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L82) | Definition that was removed. |

### [`CmeMdpPriceNormalizationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L119)

| Variant field | Meaning |
| --- | --- |
| [`InvalidScale.decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L123) | Requested number of fractional decimal places. |
| [`UnsupportedVariableTickRule.code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L140) | Unrecognized CME tag-6350 code. |

### [`CmeMdpOptionTickRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L204)

| Variant field | Meaning |
| --- | --- |
| [`Variable.code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L212) | CME's tick-rule code, retained as sent on the wire. |

### [`CmeMdpInstrumentDefinitionDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L38)

| Variant field | Meaning |
| --- | --- |
| [`GroupBlockTooShort.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L46) | Block length carried by the definition group. |
| [`GroupBlockTooShort.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L48) | Minimum block length required by the pinned schema. |
| [`TrailingBytes.remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L53) | Unconsumed bytes after the complete definition group sequence. |
