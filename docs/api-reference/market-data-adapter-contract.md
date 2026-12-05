# Market-Data Adapter Contract

The `of_adapters` contract is the boundary between provider-specific transport
and the provider-neutral runtime. An implementation owns provider messages,
decoding, subscription mechanics, and any provider recovery needed to produce
normalized events. The runtime owns application of those events to books,
analytics, signals, and runtime readiness.

## Event types

[`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12)
is the event union returned by an adapter:

- [`RawEvent::Book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L14)
  carries one normalized [`BookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L42).
- [`RawEvent::Trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L16)
  carries one normalized [`TradePrint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L93).

These variants carry no provider-specific envelope. If the runtime needs a
provider sequence, symbol, scale, timestamp, or quality fact, the adapter must
preserve or normalize it into the event before returning it.

## `MarketDataAdapter`

[`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
requires `Send` and does not require `Sync`; its lifecycle and polling methods
receive exclusive mutable access. The required methods are:

| Method | Contract |
| --- | --- |
| [`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L51) | Establish provider session or transport; return an adapter error if configuration, connection, or logon fails. |
| [`subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L53) | Start or update a subscription described by [`SubscribeReq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L12). The trait leaves depth support and duplicate-subscription behavior to the provider implementation. |
| [`unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L55) | Stop a subscription by [`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15). |
| [`poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L57) | Append all currently ready normalized events to the caller's vector and return the number appended by this call. |
| [`health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L59) | Return the adapter's connection/degradation snapshot. |
| [`operational_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L64) | Return typed diagnostics. The derived default for [`AdapterOperationalStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L107) has unknown mode and connection state. |

The trait has no explicit `disconnect` method. Adapter cleanup follows the
implementation's ownership and drop behavior; host code should use the runtime
lifecycle documented in [the processing path](../architecture/market-data-processing-path.md).

### Polling contract and partial effects

`poll` appends to the supplied vector; it must not assume the vector is empty.
Its returned count describes newly appended events, not the vector's total
length. If an implementation appends some events and then returns `Err`, the
trait provides no rollback guarantee. The Orderflow runtime discards that poll
batch on adapter error and marks feed health degraded; earlier provider input
may already have been consumed. Follow the runtime's sequence/recovery path
before assuming the next poll continues without a gap.

## Adapter errors

[`AdapterError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L21)
is the crate-level error enum. [`AdapterResult<T>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L46)
aliases `Result<T, AdapterError>`.

| Variant | Meaning and expected use |
| --- | --- |
| [`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L23) | Operation requires an active connection or session. |
| [`NotConfigured`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L25) | Required settings are absent or incompatible. Its message is a static string. |
| [`FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L27) | The requested provider was not compiled into this crate build. |
| [`Other`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L29) | Provider-specific failure represented by an owned message. |

The enum implements `Display` and `std::error::Error`. The runtime generally
converts adapter errors to its own string-backed runtime error; applications
that need structured recovery decisions should inspect adapter status and
provider-specific state before that boundary.

## Subscription requests and basic health

[`SubscribeReq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L12)
has a [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L14)
and [`depth_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L16).
The depth is a requested level count, not a promise that the provider returns
that depth. The trait does not define what zero means; adapters must document
their own support and report unsupported configurations as errors or status.

[`AdapterHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L21)
provides a small summary: [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L23),
[`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L25),
optional [`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L27),
and optional [`protocol_info`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L29).
It is a snapshot, not a command or readiness grant.

## Typed operational status

[`AdapterRuntimeMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L35)
classifies an instance as mock, live, replay, bridge, or unknown. Its
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L51) method
returns stable lowercase identifiers.
[`AdapterConnectionState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L65)
refines connection progress with disconnected, connecting, streaming,
reconnecting, backoff, replay, and unknown states; its
[`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L85) method
also returns stable lowercase identifiers. Both enums are `#[non_exhaustive]`;
downstream Rust matches should include a wildcard arm.

[`AdapterOperationalStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L107)
is a query-time diagnostic snapshot. Its public fields are:

| Fields | Meaning |
| --- | --- |
| [`mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L109), [`connection_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L111) | Transport and connection classifications. |
| [`endpoint_redacted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L113), [`app_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L115) | Redacted endpoint and non-secret configured application name. |
| [`reconnect_attempt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L117) | Current reconnect attempt count. |
| [`subscription_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L119), [`subscribed_symbols`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L121) | Active subscriptions; builder construction sorts and deduplicates the list. |
| [`queue_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L123), [`queue_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L125) | Provider event queue utilization; capacity is optional when unknown or unbounded. |
| [`dropped_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L127), [`gap_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L129) | Event-loss and detected sequence-gap counters. |
| [`stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L131) | Adapter-specific freshness assessment. |
| [`raw_capture_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L133), [`raw_capture_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L135), [`raw_capture_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L137) | Bounded provider-message capture state. |
| [`last_message_age_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L139), [`last_market_data_age_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L141) | Optional age of last provider message and last normalized event. |

The type is `#[non_exhaustive]` and defaults to unknown/empty/zero fields.
Adapters can construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L146) and
the consuming builders [`with_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L155),
[`with_connection_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L161),
[`with_endpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L167),
[`with_app_name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L173),
[`with_reconnect_attempt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L179),
[`with_subscribed_symbols`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L185),
[`with_queue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L199),
[`with_loss_counters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L206),
[`with_stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L213),
[`with_raw_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L219),
and [`with_activity_ages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L227).
The subscription builder sorts by `(venue, symbol)`, removes duplicates, and
sets the count to the deduplicated length. The capture builder sets
`raw_capture_enabled` when capacity is positive.

[`redact_adapter_endpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L242)
returns only a lowercased URI scheme and authority. It removes user information,
path, query, and fragment; malformed or empty authorities return `None`. It is
a diagnostics redactor, not a full endpoint validator.

The deterministic [`InMemoryAdapter::push_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L21)
hook appends a normalized event for local contract/integration flows. It does
not encode a provider packet or validate sequencing, freshness, or venue state.

## Copyable polling example

This helper polls an existing adapter into a fresh batch and returns the
normalized events to its caller:

```rust
use of_adapters::{AdapterResult, MarketDataAdapter, RawEvent};

fn poll_batch(adapter: &mut dyn MarketDataAdapter) -> AdapterResult<Vec<RawEvent>> {
    let mut events = Vec::new();
    let appended = adapter.poll(&mut events)?;
    debug_assert_eq!(appended, events.len());
    Ok(events)
}
```

When reusing a vector, clear or record its previous length before polling so
the newly appended count is not confused with the total length.

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`MockAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L11)

| Field | Meaning |
| --- | --- |
| [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L13) | Connection state flag. |
| [`subscribed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_mock.rs#L15) | Subscribed symbols for tests. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`TimestampConversionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L60)

| Variant field | Meaning |
| --- | --- |
| [`InvalidSubsecond.nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L71) | Supplied subsecond value, which must be less than one second. |

### [`FixedPointError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L153)

| Variant field | Meaning |
| --- | --- |
| [`InvalidScale.decimal_places`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L157) | Requested number of decimal places. |
| [`InvalidCharacter.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L166) | Zero-based byte offset of the invalid input. |
| [`MultipleDecimalPoints.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L171) | Zero-based byte offset of the second decimal point. |
| [`TooManyFractionalDigits.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L176) | Zero-based byte offset of the excess digit. |
| [`TooManyFractionalDigits.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L178) | Maximum number of fractional digits accepted. |
| [`BufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs#L186) | Number of bytes required, excluding no terminator because formatting does not write one. |

## See also

- [Adapter configuration and discovery](adapter-configuration-and-discovery.md)
- [Add a Market-Data Adapter](../guides/add-a-market-data-adapter.md)
- [Market-data processing path](../architecture/market-data-processing-path.md)
- [Normalized trade and book values](core-domain-values.md)
