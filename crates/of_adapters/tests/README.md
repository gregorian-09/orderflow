# Adapter integration tests

Integration tests are grouped by responsibility:

- `venues/binance/`, `venues/cme/`, and `venues/nasdaq/`: venue-specific behavior.
- `capture/`: capture containers, deterministic replay, and timing.
- `transport/`: stream, TLS, HTTP, and datagram backends.
- `websocket/`: WebSocket control behavior.
- `recovery/`: shared recovery deadlines.
- `sdk/`: transport and venue composition.
- `support/`: shared fixtures and TLS credentials for local test servers.

Long venue suites may use a same-named subdirectory to separate decoding,
pricing, state, and shared fixtures. The CME Security Definition suite follows
this layout under `venues/cme/cme_instrument_definition/`; its target remains
`cme_instrument_definition`.

The `cme_runtime_adapter` target covers the public host-driven adapter lifecycle,
including definition updates, event normalization, output bounds, and recovery.

The crate manifest declares each test with its original target name. For example,
`cargo test -p of_adapters --all-features --test binance_snapshot_service` still
runs the same suite. Add a `[[test]]` entry when introducing a new integration
suite; automatic test discovery is disabled so directory layout is explicit.
