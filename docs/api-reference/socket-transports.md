# Socket Transports

`of_adapters::transport` supplies bounded, nonblocking socket backends. It
owns socket setup and byte movement; callers own DNS resolution, application
framing, protocol sequencing, retry policy, and conversion to normalized
market-data events. These backends do not reconnect automatically.

## Choosing a backend

| Backend | Use it for | Public types |
| --- | --- | --- |
| TCP or verified TLS byte stream | Length-prefixed or otherwise framed sessions such as SoupBinTCP or WebSocket | [`StreamTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L161), [`StreamLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L17), [`TransportTlsConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L15) |
| UDP or multicast datagrams | Packet-oriented feeds such as MoldUDP64 | [`DatagramTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L68), [`DatagramConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L70), [`MulticastMembership`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L16) |
| HTTP request/response | Bounded REST calls | See the [HTTP transport API](http-transport.md). |

All backends use [`TransportControl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L117)
for an absolute monotonic deadline and cooperative
[`TransportCancellation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L101).
The transport APIs accept resolved socket addresses, so hosts choose DNS
resolver, address-family, and DNS-timeout policy before creating a socket.

## Shared control and errors

[`TransportCancellation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L101)
is cloneable and one-way. Calling
[`cancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L105) sets the
shared cancellation flag; [`is_cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L110)
reads it. A canceled token cannot be reset for a new operation; create a new
token for the next operation. Cancellation is cooperative and does not close a
socket by itself.

[`TransportControl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L117)
holds an absolute deadline and the token. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L135) method rejects
zero durations and durations outside the monotonic clock's representable range.
Cloning a control retains the original deadline. Its
[`remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L153) method
checks cancellation before timeout and performs no I/O.

[`TransportErrorKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L20)
classifies errors with [`InvalidInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L22),
[`LimitExceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L24),
[`TimedOut`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L26),
[`Cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L28),
[`InvalidState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L30),
[`FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L32),
[`Tls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L34), or
[`Io`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L36).
[`TransportError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L44)
does not expose a provider message or endpoint. Inspect
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L73), optional
[`io_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L78), and
[`transferred`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L83).
For stream errors, `transferred` is the number of plaintext bytes positively
accepted by prior writes in the current send. It does not prove that the remote
application received or rejected those bytes.

## TCP and TLS streams

[`StreamLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L17)
requires positive receive and send bounds, each no larger than 16 MiB. Its
[`receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L35) accessor is
the required caller output size for a default read; its
[`send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L40) accessor is the
maximum message accepted by one send operation. The transport preallocates
these buffers before opening the socket.

[`StreamTransport::connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L192)
connects to one resolved unicast [`SocketAddr`](https://doc.rust-lang.org/std/net/struct.SocketAddr.html).
It rejects port zero, unspecified, multicast, and limited-broadcast peers.
It enables nonblocking I/O and TCP_NODELAY. It does not perform DNS, proxy
lookup, plaintext fallback, or reconnect. When TLS is configured, certificate
and hostname verification remain enabled; TLS requires the [`transport-tls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L20)
feature. With that feature disabled, supplying TLS settings returns
[`TransportErrorKind::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L32).

[`StreamState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L47) is
[`Open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L49),
[`Closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L51), or
[`Failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L53). Failed and
closed transports do not reconnect. Read EOF marks the read direction ended
while the write direction can remain usable; inspect the `StreamReceive`
result rather than treating EOF as full socket closure.

### Sending a framed message

[`begin_send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L269)
copies one complete message into transport-owned memory and starts the send
deadline. It performs no socket I/O. Only one message may be pending. Rejected
admission (terminal state, existing send, excessive size, cancellation, or
timeout) preserves the socket and existing queue.

Call [`poll_send`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L293)
until it returns a completed result or an error. A `Pending` result retains the
same bytes and write offset for the next poll. A
[`StreamSend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L69)::[`Complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L74)
reports local socket acceptance only; it is not a peer acknowledgement. A
timeout, cancellation, or fatal error during the active send drops the socket
and moves it to `Failed`. Check `TransportError::transferred` and reconcile
protocol state before retrying a whole request.

The `StreamSend` variants are
[`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L71) and
[`Complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L74). Empty
messages are admitted and complete with zero bytes; application protocols
usually should reject them at their framing layer.

### Receiving bytes

[`try_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L312)
attempts one read up to the configured receive bound. The caller's output
buffer must be at least that large, even if fewer bytes arrive.
[`try_receive_max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L329)
allows a framed consumer to read a smaller positive maximum without
over-reading the current frame budget; the maximum cannot exceed the configured
receive bound and the output buffer must fit it.

[`StreamReceive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L58) is
[`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L60),
[`Data(n)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L62), or
[`Eof`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L64). Pending, EOF,
and errors leave caller output unchanged. Only `Data(n)` copies bytes to the
start of output. A fatal read fails and releases the socket. Cancellation or
deadline detected before reading leaves the connection open.

### Closing and inspecting

[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L248),
[`limits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L253), and
[`pending_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L258)
report lifecycle, configured bounds, and unconfirmed queued plaintext.
[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L377) releases the
socket and pending queue and returns the number of unconfirmed plaintext bytes
abandoned. It is idempotent. It does not send a protocol logout, perform a TLS
close-notify exchange, or guarantee remote rollback.

### TLS configuration

[`TransportTlsConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L15)
validates the server name separately from the resolved peer address. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L39) method accepts an
IP address or an ASCII DNS name with bounded labels; URL syntax and malformed
hostnames are rejected. The connector retains system trust and hostname
verification, supports TLS 1.2 or newer, and does not expose certificate or
identity bytes through `Debug`.

[`add_root_pem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L78) adds one
extra trust root, up to 64 KiB per PEM and 16 roots. Extra roots extend system
trust; they do not disable it. [`set_identity_pkcs12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L100)
sets an optional client identity from PKCS#12 DER, limited to 1 MiB with a
password up to 4 KiB. Both methods preserve existing settings on invalid
material. When TLS support is disabled, these methods return
[`TransportErrorKind::FeatureDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L32).

## UDP and multicast datagrams

[`DatagramConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L70)
is immutable through the transport after binding. Its
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L91)
constructor accepts a resolved local address and positive maximum payload up
to 65,507 bytes. Port zero asks the OS for an ephemeral port. Defaults are
reuse-address disabled, multicast loopback enabled, hop limit one, and
OS-selected outgoing interfaces. IPv6 sockets are IPv6-only.

[`MulticastMembership::ipv4`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L36)
selects a multicast group and local IPv4 interface; an unspecified interface
delegates selection to the OS.
[`MulticastMembership::ipv6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L47)
requires a valid multicast group and nonzero interface index. A config can add
at most 32 distinct memberships with
[`add_membership`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L117).
[`MulticastMembership::group`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L55)
returns the selected group address.
Receive memberships require a wildcard bind and matching address families.
Membership is not source authentication or venue-channel validation.

Configuration methods include
[`set_multicast_interface_v4`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L142),
[`set_multicast_interface_v6`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L157),
[`set_reuse_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L167),
[`set_multicast_loopback`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L172),
and [`set_multicast_hops`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L178).
The read accessors are
[`bind_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L183),
[`max_datagram`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L188),
and [`memberships`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L193).

[`DatagramTransport::bind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L96)
stages socket options and all multicast joins on an unpublished candidate. If
any step fails, the candidate and joined memberships are dropped; the caller's
config remains unchanged. `TransportControl` bounds setup and later I/O.
[`local_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L140)
returns the actual OS-bound socket address and retains that provenance after
close or fatal failure; use it when binding to an ephemeral port.
[`DatagramState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L20)
reports [`Bound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L22),
[`Closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L24), or
[`Failed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L26). Fatal I/O
releases the socket and marks it failed; there is no implicit rebind.

### Receiving a datagram

[`try_receive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L152)
requires an output buffer at least as large as the configured payload maximum.
It performs one receive attempt without allocation or internal retry.
[`DatagramReceive`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L32)
returns [`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L34),
[`Data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L36), or
[`Oversized`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L44).
The `Data` fields are [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L38)
and [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L40). The
`Oversized` fields are [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L46)
and [`at_least`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L48).
`Data` contains the payload length and OS-reported source address; the source
address is not authenticated. A zero-length datagram is valid data, not EOF.

Oversized datagrams are consumed and discarded, and output remains unchanged.
The returned `at_least` is a lower bound; on Windows truncation can hide the
source and original datagram length. The caller must account for packet loss in
the protocol's sequence/recovery policy. Retrying cannot restore that packet.
Admission failures before receive preserve socket state and do not consume a
datagram.

### Sending a datagram

[`try_send_to`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L185)
validates a resolved destination and payload bound, then attempts one atomic
datagram send. [`DatagramSend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L54)
returns [`Pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L56)
when the socket would block or was interrupted; the backend does not retain
the payload. Keep and retry the same payload according to host policy.
[`Sent(n)`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L58) means the
local OS accepted all `n` bytes, not that a remote peer received them.

IPv6 multicast requires an outgoing interface or matching destination scope
index. Destination validation rejects invalid ports, unspecified addresses,
family mismatch, IPv4 broadcast, mapped IPv4, and invalid IPv6 scope/flow
settings. Fatal I/O or unexpected short send fails and releases the socket.

[`close`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L212) releases
the socket and memberships. Kernel-queued datagrams are abandoned; this API
does not report their count.

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`WebSocketPolicyError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L88)

| Variant field | Meaning |
| --- | --- |
| [`ConnectionRotationDue.age_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L100) | Current connection age in milliseconds. |
| [`ConnectionRotationDue.max_age_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs#L102) | Configured maximum age in milliseconds. |

### [`WebSocketClosePayloadError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L14)

| Variant field | Meaning |
| --- | --- |
| [`TooLarge.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L18) | Supplied payload bytes. |
| [`TooLarge.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L20) | Protocol maximum control payload bytes. |
| [`UnsupportedCode.code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L27) | Rejected unsigned status code decoded in network byte order. |

### [`DatagramBatchConfigError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L67)

| Variant field | Meaning |
| --- | --- |
| [`ZeroLimit.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L71) | Name of the invalid limit. |

### [`DatagramBatchError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L90)

| Variant field | Meaning |
| --- | --- |
| [`TooManyDatagrams.count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L94) | Number of supplied datagrams. |
| [`TooManyDatagrams.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L96) | Configured maximum count. |
| [`DatagramTooLarge.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L101) | Zero-based datagram index. |
| [`DatagramTooLarge.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L103) | Supplied datagram length. |
| [`DatagramTooLarge.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L105) | Configured maximum length. |
| [`TotalBytesTooLarge.total`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L112) | Aggregate supplied bytes. |
| [`TotalBytesTooLarge.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L114) | Configured aggregate maximum. |

## See also

- [Market-Data Adapter Contract](market-data-adapter-contract.md)
- [Adapter SDK and processor composition](../guides/add-a-market-data-adapter.md)
- [`MoldUdp64Packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L271) and [`SequenceTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs#L78)
- [Market-data processing path](../architecture/market-data-processing-path.md)
