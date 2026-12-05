# Security Boundaries

Orderflow processes provider data, retains market records, and can expose order
operations through native bindings. Its APIs provide bounded transport and
state contracts, but the integrating application still controls credentials,
network policy, evidence trust, data access, and deployment permissions.

Use this page to identify which security decisions are enforced by the
library and which must be enforced by the host environment.

## Trust and ownership path

```mermaid
flowchart LR
    H[Host secrets and network policy] --> T[Orderflow transport]
    V[Provider or venue] --> T
    T --> D[Protocol validation and normalization]
    D --> R[Runtime and bounded persistence]
    R --> G[Host-attested readiness gate]
    G --> C[Signal or order consumer]
    H -. controls access and deployment policy .-> G
    H -. controls retained data and storage .-> R
```

The path separates several different checks. TLS authenticates a server
certificate against configured trust and verifies the expected peer name.
Protocol validation checks whether received bytes match a supported message
contract. Sequence and recovery logic checks continuity within the provider's
declared sequence domain. Readiness evaluates host-provided metadata and
permissions. None of these checks substitutes for the others.

## Credentials, endpoints, and transport security

The host selects provider endpoints, resolves DNS, supplies credentials, and
decides which network interfaces and routes the process can use. Orderflow's
socket transports accept resolved addresses; for example,
[`StreamTransport::connect`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs#L192)
does not perform DNS or proxy discovery. Resolve names under the host's
approved resolver and timeout policy, and keep credentials in a secret store or
equivalent protected runtime configuration. Do not place secrets in source
control, command-line arguments, diagnostics, or captured configuration.

For TCP streams, [`TransportTlsConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L15)
keeps system trust and hostname verification enabled and requires TLS 1.2 or
newer. [`TransportTlsConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L39)
validates the expected server name separately from the resolved peer address.
[`add_root_pem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L78) adds an
additional trust root; it extends the system roots rather than replacing them.
[`set_identity_pkcs12`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/tls.rs#L100)
configures an optional client identity. The configuration's `Debug`
implementation omits certificate and identity bytes, and the constructor does
not retain the original identity input buffer or password. The host remains
responsible for protecting files and secret material before passing them to
the library.

TLS is optional at build time through the
[`transport-tls` feature](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/Cargo.toml#L20). Supplying
TLS settings when the feature is absent fails explicitly; there is no plaintext
fallback. Keep the expected server name tied to the intended provider endpoint
and do not disable certificate or hostname checks in the surrounding
connection setup.

UDP source addresses and multicast membership do not authenticate a sender.
[`DatagramReceive::Data`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs#L36)
reports the OS source address, but a source address is only an observation.
[`MulticastMembership`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs#L16)
selects the group and interface; joining a group does not prove that a packet
came from the venue. Apply network ACLs and interface policy at the host, then
validate protocol framing, sequence continuity, and provider identity in the
adapter.

[`TransportError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/control.rs#L44)
exposes stable error categories and an optional OS error category without
including endpoint text or the original potentially sensitive error message.
Preserve that redaction if host logging adds contextual details.

## Readiness evidence and permissions

[`ReadinessEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/contracts.rs#L121)
is a host attestation bound to a scope, profile, metadata generation and
revision, expiry, recovery anchor, and separate signal and order permissions.
The evidence contract explicitly does not authenticate the underlying
artifacts or establish venue entitlement. The host must verify those facts
before constructing the evidence.

[`ReadinessAuthority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/authority.rs#L24)
checks scope identity, profile match, evidence freshness, generation and anchor
regression, and revocation epoch. It controls admission after the host has
supplied evidence; it does not contact a provider, check an account's trading
permissions, or decide that a strategy is safe. Publish only the permissions
the host has independently approved. Use separate signal and order permission
values rather than treating market-data health as permission to submit orders.

Revoke a scope when its source, profile, metadata, permissions, or recovery
state changes. A copied [`ReadinessStamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L60)
must be revalidated with [`admit_stamp`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/gate/mod.rs#L187)
immediately before dispatch if work waited in a queue. An operation that was
already admitted may finish after revocation; cancellation of in-flight host
work remains the host's responsibility. See the detailed
[Readiness Admission reference](../api-reference/readiness-admission.md).

## Captured and retained data

Raw provider capture contains the original provider bytes before normalization.
Those bytes may be licensed, commercially sensitive, contain session details,
or reveal instruments and activity. Restrict access and retention at the
storage and deployment layer, and confirm the provider's terms before storing
or sharing captures.

[`RawCaptureFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L53)
includes [`COMPRESSED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L57),
[`ENCRYPTED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L59),
[`REDACTED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L61), and
[`TRUNCATED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L63)
representation flags. They describe handling performed by the caller; setting
a flag does not compress, encrypt, redact, or truncate the bytes. In particular,
[`BoundedRawCaptureWriter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/market_data/raw_capture.rs#L543)
provides bounded capture and WAL writing, not encryption at rest or automatic
secret removal. Apply encryption, access control, secure deletion, and
retention policy through the host's storage environment. The
[Raw Provider Capture reference](../api-reference/raw-provider-capture.md)
describes the envelope and ownership contract.

The runtime's [`audit_redact_tokens`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L38)
setting applies the configured patterns through
[`redact_tokens`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs#L529); it
is not a general-purpose secret scanner. Review which data is written to
audit, application, crash, and provider logs, and avoid logging raw payloads or
credential-bearing settings.

## Native binding ownership

The C ABI uses opaque pointers such as [`of_engine_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L11).
The caller must keep each handle valid for every call, avoid concurrent use
unless the API explicitly permits it, and destroy each allocated handle once
with [`of_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/runtime.rs#L214).
Library-allocated strings must be released with
[`of_string_free`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/lifecycle.rs#L15).
Do not retain pointers into caller-owned structures after the function returns
unless that API explicitly documents retained ownership. These rules prevent
use-after-free and double-free errors; they do not isolate native code from a
host process that passes invalid pointers.

The Python and Java wrappers add their own lifecycle conveniences, but the
native library still executes in the application's process. Keep native
libraries and binding packages from trusted builds, restrict who can load or
replace them, and use the binding-specific ownership descriptions in the
[Python](../api-reference/python-runtime.md),
[Java](../api-reference/java-runtime.md), and [C ABI](../api-reference/c-abi-runtime.md)
references.

## Operational review

Before enabling a provider in a deployment, confirm that:

1. Endpoint resolution, egress rules, multicast interfaces, and DNS behavior
   match the intended environment.
2. Credentials and client identities come from a protected secret source and
   are absent from logs, command history, and capture artifacts.
3. TLS verification uses the intended server name and trust roots; UDP feeds
   have separate network and protocol-level validation.
4. Capture access, encryption, retention, export, and deletion follow the
   applicable provider license and organizational policy.
5. Host-attested readiness evidence reflects verified metadata, recovery, and
   permissions, and queued actions revalidate their stamps before dispatch.
6. Native handles, shared libraries, and binding versions are managed as
   trusted executable code within the host process.

## See also

- [Socket Transports](../api-reference/socket-transports.md)
- [Raw Provider Capture](../api-reference/raw-provider-capture.md)
- [Readiness Admission](../api-reference/readiness-admission.md)
- [Provider Profiles and Certification Evidence](provider-profiles-and-certification.md)
- [Persistence and Recovery](persistence-and-recovery.md)
