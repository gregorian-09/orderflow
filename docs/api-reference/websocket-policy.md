# WebSocket session policy

This reference covers the small, deterministic policy state used to apply
provider connection age, control-message rate, and active-stream limits. It is
useful when a host owns a WebSocket transport and wants policy decisions to be
testable independently of network I/O. The policy does not open sockets, send
ping frames, reconnect, authenticate, or decide when market data is ready.

## Configure provider limits

[`WebSocketPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L20)
is an immutable value with three positive limits: maximum connection age,
application control messages admitted in a rolling one-second window, and
active provider streams per connection. Use
[`WebSocketPolicy::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L33)
for provider-specific values. It rejects zero age, rate, or stream capacity
with [`WebSocketPolicyError::ZeroConnectionAge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L90),
[`ZeroControlRate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L92),
or [`ZeroStreamLimit`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L94).
The accessors [`max_connection_age`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L69),
[`max_control_messages_per_second`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L75),
and [`max_streams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L80)
return those configured limits.

[`WebSocketPolicy::binance_spot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L60)
provides the repository's conservative Binance Spot values: rotation at 23
hours 50 minutes, four application control messages per second, and 1,024
streams. It is a preset for this component's policy calculations; the venue
adapter and host still own connection rotation and must verify current provider
limits for their deployment.

## Drive a session state

[`WebSocketPolicyState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L157)
tracks one logical connection using caller-provided monotonic
[`Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html) values.
Construct disconnected state with
[`WebSocketPolicyState::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L167),
then call [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L188)
when the host establishes a new socket generation. That resets the one-second
control budget and active-stream count. Call
[`disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L196)
when the generation ends; it clears connection and stream accounting. Changing
policy with [`set_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L183)
preserves current session state, so the new limit applies to the existing
generation immediately.

[`connection_age`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L204)
returns `None` while disconnected and otherwise computes a saturating elapsed
duration. [`rotation_due`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L211)
becomes true when that duration reaches the configured maximum. The policy
does not close or replace the socket: the caller must stop admitting controls,
perform any provider-required handoff, and establish the next generation.

## Admit control traffic and streams

[`admit_control`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L222)
reserves one control-message slot. It returns
[`NotConnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L96)
if the host has not marked a connection active,
[`ConnectionRotationDue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L98)
when the connection age reached its limit, or
[`ControlRateLimited`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L105)
when the current window is full. The rate-limit error carries
[`retry_after_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L107),
an estimate until the next slot can be admitted. A call that returns an error
does not consume a control slot.

[`reserve_streams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L229)
combines one control admission with a checked reservation for the requested
additional stream count. If the requested total exceeds the limit, it returns
[`StreamLimitExceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L110),
whose [`active`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L112),
[`requested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L114),
and [`max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L116)
fields explain the rejected reservation. Since the check occurs before either
counter changes, a rejected reservation consumes no control-message slot.
[`release_streams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L248)
also consumes one control slot, then subtracts the requested release with
saturating arithmetic. Releasing more than the currently active count sets the
count to zero; it does not fail. Read the count through
[`active_streams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L217).

Each operation accepts its decision time from the caller. The state has no
clock, locks, allocations, or I/O, so a host can use one clock source for
connection rotation and rate limiting. The implementation uses fixed
one-second windows beginning at connection time and then at the instant each
expired window is first examined. If a provider defines rate windows or
connection activity differently, the host must adapt the policy integration.

## Validate a captured Close payload

[`WebSocketFixtureClose`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L87)
is a borrowed view for a complete fixture Close control payload. Its
[`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L98)
method accepts an empty payload as “no status and no reason”; otherwise it
requires a supported network-byte-order status code followed by valid UTF-8.
The result borrows the reason bytes and does not copy or modify the fixture.
Read the optional code using [`code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L127)
and the reason using [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L132).

Decode failures use [`WebSocketClosePayloadError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L14):
[`TooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L16),
[`IncompleteCode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L23),
[`UnsupportedCode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L25),
and [`InvalidReason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L30).
The payload limit includes the two status bytes. Successful decoding validates
fixture data only; it does not establish that a WebSocket close handshake
completed, that the transport reached EOF, or that the host should reconnect.

## See also

- [Binance Spot adapter](binance-spot.md) — integration of the connection policy
  into the Spot stream path.
- [Market-data capture and replay](market-data-capture-and-replay.md) — stored
  WebSocket messages and lifecycle transcripts.
- [Socket transports](socket-transports.md) — host-owned bounded I/O and
  cancellation.
- [Composable Adapter SDK](adapter-sdk.md) — custom transports and venue
  processors.
