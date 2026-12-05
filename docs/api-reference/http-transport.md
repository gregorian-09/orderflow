# HTTP Transport

`of_adapters::transport::HttpTransport` executes one bounded HTTP/1.0 or
HTTP/1.1 request over a single owned TCP or verified TLS connection. It
validates request syntax, parses a complete bounded response, and then releases
the connection. Hosts own DNS resolution, retry policy, authentication,
redirect handling, and interpretation of status codes.

The implementation does not follow redirects, retry requests, pool sockets,
decompress content, use proxy environment variables, or resolve DNS. HTTP
status codes—including error and redirect statuses—are returned as response
data. HTTPS requires framed response content because TLS EOF is not treated as
proof of authenticated shutdown.

## Endpoint and TLS identity

[`HttpEndpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L172)
binds a resolved [`peer`](https://doc.rust-lang.org/std/net/struct.SocketAddr.html)
to a logical origin authority. Its fields are private so callers use one of
the validating constructors:

- [`http`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L194)
  accepts a resolved peer, validated host name or IP, and nonzero origin port.
  The origin's port may differ from the peer port for explicit host routing.
- [`https`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L209)
  accepts a resolved peer, nonzero origin port, and
  [`TransportTlsConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L15).
  The Host authority and certificate identity use the TLS configuration's
  validated server name.

Both constructors reject unspecified, multicast, broadcast, or port-zero peers.
HTTPS never falls back to plaintext. Without the [`transport-tls`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L20) Cargo feature,
execution with an HTTPS endpoint returns a transport feature-disabled error
before opening a socket.

## Request methods and targets

[`HttpMethod`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L140)
is `#[non_exhaustive]` and supports
[`Get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L142),
[`Head`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L144),
[`Post`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L146),
[`Put`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L148),
[`Patch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L150),
[`Delete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L152),
and [`Options`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L154).
CONNECT, TRACE, and protocol upgrades are unsupported. GET and HEAD cannot
carry request content. POST, PUT, and PATCH explicitly send a Content-Length
even for an empty body; DELETE may carry content; OPTIONS also accepts `*` as
the request target.

[`HttpRequest::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/request.rs#L40)
accepts an origin-form path and optional query, not a full URL or authority.
The target is ASCII, at most 8,192 bytes, has no fragment, whitespace, or
control characters, and must use valid percent escapes.

## Headers and request content

[`HttpRequest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/request.rs#L16)
owns its validated method, target, headers, and optional body. Its `Debug`
implementation redacts target/query, header names and values, and content.

[`add_header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/request.rs#L60)
lowercases and appends one custom header. Duplicate custom headers remain in
insertion order. A name is limited to 256 bytes; an individual value is limited
to 65,536 bytes; the aggregate name/value budget is 65,536 bytes and the field
count is at most 1,024. The method rejects invalid token names, prohibited
control bytes, and fields controlled by the client: `Host`, `Content-Length`,
`Transfer-Encoding`, `Connection`, `Accept-Encoding`, `TE`, `Trailer`,
`Upgrade`, `Expect`, and `Proxy-Connection`. A rejected header leaves the
request unchanged.

[`set_body`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/request.rs#L112)
replaces the owned body atomically, up to 16 MiB. GET and HEAD reject nonempty
content. `HttpLimits` may impose a smaller body limit at execution time.

The client generates the Host, Connection: close, Accept-Encoding: identity,
and applicable Content-Length fields. It does not offer a caller override for
those fields.

## Response budgets

[`HttpLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L81)
sets four explicit budgets through
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L96):

| Argument/accessor | Valid range and meaning |
| --- | --- |
| `metadata` / [`metadata_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L120) | 1 byte through 64 KiB, aggregated across interim heads, final headers, chunk extensions, and trailers. |
| `fields` / [`header_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L124) | 1 through 1,024 aggregate header and trailer fields. |
| `body` / [`body_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L128) | 0 through 16 MiB; applies to response content and outgoing request content. |
| `wire` / [`wire_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L132) | At least the metadata budget and at most 32 MiB of HTTP plaintext. One extra byte may be read to detect close-delimited overflow. |

The parser accepts at most eight interim responses. Invalid, zero, inconsistent,
or over-limit budgets fail before network I/O.

## Executing a request

[`HttpTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/client.rs#L22)
is stateless. [`execute`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/client.rs#L34)
takes an endpoint, validated request, limits, and one
[`TransportControl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L117).
It uses that control's absolute deadline through connect, send, and response
parse; each request opens one connection. It returns a response only after the
whole response is framed and validated.

The parser handles Content-Length, chunked transfer framing, and—in plain HTTP
only—connection-close framing. It rejects ambiguous Content-Length and
Transfer-Encoding combinations, unsupported transfer/content codings, HTTP
protocol upgrades, forbidden trailers, malformed status/header syntax, and
responses exceeding configured budgets. HEAD and statuses 204 and 304 have no
body under this profile. A premature EOF returns an error and no partial
response.

## Responses

[`HttpResponse`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L257)
contains the final [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L275),
ordered [`headers`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L279),
separate [`trailers`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L283),
and complete identity-encoded [`body`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L287).
Repeated response headers are preserved; trailers do not override headers.
Success is not inferred from status, so the host decides how to handle a
redirect or non-2xx response.

Each [`HttpHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L232)
exposes its lowercase [`name`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L246)
and raw permitted [`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L250)
bytes. Its debug representation reveals only byte lengths.

## Errors and retry decisions

[`HttpErrorKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L15)
distinguishes [`InvalidInput`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L17),
[`LimitExceeded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L19),
[`MalformedResponse`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L21),
[`IncompleteResponse`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L23),
[`UnsupportedProtocol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L25),
and [`Transport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L27).
[`HttpError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L35)
provides [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L52),
optional [`transport_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L56),
[`bytes_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L60),
and [`bytes_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http/contracts.rs#L64).
The counts are diagnostics. A failed request may have effects beyond bytes
confirmed as sent, and an error does not establish that retry is safe. The
API has no retry or rollback behavior.

## Copyable GET workflow

This function builds a bounded GET and executes it against a caller-provided
resolved endpoint and deadline:

```rust
use of_adapters::transport::{
    HttpEndpoint, HttpError, HttpLimits, HttpMethod, HttpRequest, HttpResponse,
    HttpTransport, TransportControl,
};
use std::net::SocketAddr;

fn get_resource(
    peer: SocketAddr,
    control: &TransportControl,
) -> Result<HttpResponse, HttpError> {
    let endpoint = HttpEndpoint::http(peer, "api.example.test", 8080)?;
    let request = HttpRequest::new(HttpMethod::Get, "/v1/time")?;
    let limits = HttpLimits::new(8_192, 64, 0, 65_536)?;
    HttpTransport.execute(&endpoint, &request, limits, control)
}
```

The host resolves `peer`, enforces authentication policy when adding allowed
headers, checks the response status, and decides whether another request is
permitted after an error.

## See also

- [Socket Transports](socket-transports.md)
- [Market-data adapter contract](market-data-adapter-contract.md)
- [Store and Replay Market Data](../guides/store-and-replay-market-data.md)
