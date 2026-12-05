# Composable Adapter SDK

The adapter SDK connects a bounded byte transport to a venue-owned processor
and exposes the result through the existing [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
contract. It is useful when a provider needs its own framing, schema, session,
sequence, or recovery policy without adding a new built-in provider-factory
variant. The public facade is [`of_adapters::sdk`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L158).

The SDK does not decode a venue protocol or decide when a venue book is ready.
It bounds and stages local effects, enforces adapter lifecycle, and performs
the byte I/O supplied by a transport implementation.

## Responsibility boundary

```mermaid
flowchart LR
    H[Host: resolve, open, configure, replace] --> T[AdapterTransport: bounded byte I/O]
    T -->|stream chunks or datagrams| P[AdapterProcessor: framing, codec, session, sequence, recovery]
    P -->|AdapterEvents| A[ComposedAdapter: validate, filter, publish]
    A --> R[Runtime: normalized RawEvent values]
    P -->|AdapterCommands| T
```

The host opens the backend and owns reconnection policy. The transport handles
one bounded receive or send under a shared [`TransportControl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L117).
The processor composes venue logic, commonly from the framing, SBE, sequence,
snapshot, and provider APIs described in the [protocol references](README.md).
The [`ComposedAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L142)
connects these parts with static generic dispatch and implements
[`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49).

## Build and start

[`AdapterBuilder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L25)::[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L57)
takes ownership of an already-open [`AdapterTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L204)
and an [`AdapterProcessor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L243).
It defaults to [`AdapterLimits::default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L131),
a five-second timeout for legacy adapter methods, and live runtime mode.
[`with_limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L67),
[`with_timeout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L73), and
[`with_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L78) configure those
values. The mode must describe the actual source, including deterministic
replay.

[`build`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L88) performs no network
I/O. It checks that the transport is open and has no foreign pending send,
requires a fixed receive capacity from 1 byte through 16 MiB, validates the
timeout, and allocates scratch/effect/subscription storage. If preparation
fails, it closes the owned transport. A successful build returns the adapter
in [`AdapterState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L144)::[`Prepared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L146);
the session is not active until connect succeeds.

```rust
use of_adapters::{
    AdapterRuntimeMode, MarketDataAdapter,
    sdk::{AdapterBuilder, AdapterLimits, AdapterProcessor, AdapterTransport, SdkError},
};
use std::time::Duration;

fn prepare_adapter<T, P>(transport: T, processor: P)
    -> Result<impl MarketDataAdapter, SdkError>
where
    T: AdapterTransport,
    P: AdapterProcessor,
{
    AdapterBuilder::new(transport, processor)
        .with_limits(AdapterLimits::new(1024, 64, 16, 65_536)?)
        .with_timeout(Duration::from_secs(2))
        .with_mode(AdapterRuntimeMode::Live)
        .build()
}
```

This prepares a type for the host's runtime. Application code still needs to
implement the processor for its venue and start the session by calling
[`connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L51) or
[`connect_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L201) before
subscribe/poll operations. [`StreamTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L161)
and [`DatagramTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L68)
implement the transport contract; other bounded host transports can implement
it as well.

## Transport and processor contracts

[`AdapterTransport::receive_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L206)
is fixed after build and bounded to 16 MiB. A receive operation must be
nonblocking with respect to its supplied control and preserve the output buffer
on non-data outcomes. [`AdapterReceive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L158)
distinguishes [`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L160),
positive-length [`Stream`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L162)
chunks, [`Datagram`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L164), and
[`Eof`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L171). A stream chunk is
not a protocol message: incremental framing belongs to the processor.
Datagrams are complete packets; their OS-reported source is provenance, not
authentication. An oversized consumed datagram is input loss.

[`AdapterInput::bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L191)
borrows the input only for the callback. Its
[`datagram_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L195) is
`None` for streams. A [`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L160)
receive calls the processor with `None`, allowing it to advance bounded idle
or deadline work. It does not imply that the venue is synchronized or ready.

[`AdapterProcessor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L243)
provides `on_connect`, `on_subscribe`, `on_unsubscribe`, and `on_input`; its
default [`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L280)
returns `false`. Implementations own schema validation, source/channel
authorization, timestamp and price scaling, sequence continuity, snapshot
recovery, readiness, and plugin-private memory/work bounds. They must not do
network I/O directly from callbacks: outbound bytes go through the staged
command sink.

The processor must implement `Clone` as an independent logical snapshot:
cloning cannot share mutable state or perform external side effects. The SDK
prepares a candidate with `clone_from` and commits it only when the callback,
effect checks, and command writes all succeed. Reusing bounded storage in
`clone_from` helps control per-operation cost. Panics are not caught, and the
SDK cannot bound allocations or side effects hidden inside a processor.

## Bounded staged effects

[`AdapterLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L76) sets
positive caps. Defaults are 1,024 events, 64 subscriptions, 16 commands, and
65,536 aggregate command bytes. The hard maxima are 65,536 events and
subscriptions, 1,024 commands, and 16 MiB of command bytes. Each symbol
component is limited to 256 UTF-8 bytes and may not be blank or contain control
characters. These limits cover SDK-owned effects; processor-private state has
its own host-defined budget.

The processor emits normalized [`RawEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L12)
values through [`AdapterEvents`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L38)::[`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L67).
The sink checks the event budget, symbol, and nonnegative book size or positive
trade size. It does not validate venue sequence, timestamp provenance, price
scale, side meaning, or readiness. A failed push poisons the entire operation;
ignoring its returned error cannot publish the earlier staged events.

Outbound commands use [`AdapterCommands`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L112)::[`send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L140)
for stream writes and [`send_to`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs#L148)
for datagrams. Payload bytes are copied into bounded SDK storage and sent in
staging order only after the callback and sink checks succeed. Command payloads
are not included in debug output. A transport write may still have external
effects before reporting failure; later successful writes cannot roll them
back.

## Lifecycle and operation behavior

The lifecycle is [`Prepared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L146),
[`Active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L148),
[`Closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L150), or
[`Failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L152). Connect activates
a prepared adapter after its callback and startup commands succeed; calling it
again while active is a no-op. Subscribe adds or changes a bounded depth.
Repeating an identical request is a no-op. Unsubscribe of a valid absent symbol
is a no-op. Removed-symbol input is still processed so the venue processor can
maintain sequence continuity, but resulting events are filtered. Poll filters
events for inactive symbols and book levels at or beyond requested depth.

The typed [`connect_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L201),
[`subscribe_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L225),
[`unsubscribe_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L260), and
[`poll_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L291) methods accept
one shared [`TransportControl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L117)
so a host can apply a single absolute deadline and cancellation policy. The
legacy [`MarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_contract.rs#L49)
methods create per-operation controls from the configured timeout.

For poll, the adapter reserves caller output capacity before consuming input.
On success, staged events append without a further allocation. On any returned
error, the caller's existing vector contents remain unchanged. Preflight
errors—invalid arguments, wrong lifecycle state, cancelled/expired control,
or failed output reservation—do not consume transport input and do not alter
the last committed processor state. After an operation is admitted, receive,
processor, sink, command, deadline, or EOF errors close the transport, discard
staged local effects, preserve the last committed processor/subscription state,
and move the adapter to `Failed`. Consumed input and already-sent remote
commands are irreversible; retrying the same operation is not safe. Build a
new adapter generation explicitly after host-directed recovery.

[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L189) releases the
transport and is safe to repeat. Dropping the adapter also closes it.
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L170),
[`last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L174),
[`processor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L179), and
[`filtered_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs#L184) expose
read-only diagnostics. [`SdkError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L37)
is copyable and redacts endpoints, symbols, payloads, and arbitrary plugin
text; its [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L50) reports
a stable category, while [`transport_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L54)
may preserve confirmed write-prefix details. Neither value implies a retry is
safe.

The category is [`SdkErrorKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L19):
[`InvalidInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L21) covers
invalid requests or normalized events,
[`Capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L23) covers a
bounded resource refusal,
[`InvalidState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L25) covers a
lifecycle mismatch, [`Transport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L27)
retains transport failure details,
[`InputLost`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L29) means a
consumed input could not be safely processed, and
[`Protocol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L31) identifies a
processor or protocol failure. [`SdkError::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L43)
creates a redacted non-transport error; conversion from
[`TransportError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L44)
preserves that typed transport detail.

[`AdapterLimits::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L89)
validates event, active-subscription, command-count, and aggregate command-byte
budgets before build. Its accessors are
[`events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L114),
[`subscriptions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L118),
[`commands`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L122), and
[`command_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L126);
[`Default`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L130) supplies the
documented starting caps. These limits govern SDK-owned staged effects, not
processor memory, transport buffers, or provider-side quotas.

For implementors, the exact callback surface is declared on
[`AdapterProcessor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L243):
[`on_connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L248),
[`on_subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L253),
[`on_unsubscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L262),
[`on_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L273), and
[`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L280). The input
callback receives an optional borrowed
[`AdapterInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L177), and writes
events/commands only through the SDK sinks. The transport implementor surface
is [`AdapterTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L204):
[`receive_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L206),
[`is_open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L208),
[`receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L213),
[`send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L224), and
[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L231). These methods
are synchronous and receive the shared control object where an operation may
wait; implementations must honor its cancellation and deadline contract.

## Wiring into the runtime

The built adapter implements the existing interface and can be passed to the
generic runtime just like a built-in adapter. The host remains responsible for
opening the backend before build and for replacing a terminal generation.
Choose a truthful [`AdapterRuntimeMode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_status.rs#L35)
and let the processor's `degraded` state reflect venue-specific health. SDK
health reports connection/lifecycle status and filtered-event accounting; it
does not independently prove venue readiness.

The repository's [synthetic SDK processor](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/support/sdk_venue.rs#L1)
shows a test fixture composing a framer, codec, symbol mapping, and sequence
policy across TCP, TLS, and UDP. It is a local example protocol, not an
exchange-certified implementation. For a production adapter, use the actual
venue specification and evidence, and connect the processor's readiness and
recovery decisions to the runtime's explicit readiness boundary.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`AdapterReceive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L158)

| Variant field | Meaning |
| --- | --- |
| [`Datagram.bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L166) | Bytes written into the supplied output slice. |
| [`Datagram.source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs#L168) | Sender address from the operating system. |

## See also

- [Market-Data Adapter Contract](market-data-adapter-contract.md)
- [Socket Transports](socket-transports.md)
- [Add a Market-Data Adapter](../guides/add-a-market-data-adapter.md)
- [Sequence Tracking and Snapshot Recovery](sequence-and-snapshot-recovery.md)
- [Ownership, Concurrency, and Failure Boundaries](../architecture/ownership-concurrency-and-failure-boundaries.md)
