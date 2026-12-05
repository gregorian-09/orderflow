# Nasdaq TotalView-ITCH 5.0 over SoupBinTCP evidence

## Profile contract

- **ID:** `nasdaq-totalview-itch5-soupbintcp`
- **Wire:** TotalView-ITCH 5.0 dated 2015-03-06 over SoupBinTCP 3.0.
- **Supported:** the catalogued ITCH message set (`S R H Y L V W K A F E C X
  D U P Q B I`), bounded framing/session validation, snapshot messages and
  terminal GLIMPSE marker, borrowed ITCH decoding, fixed-capacity displayed
  order state, and the composed canonical normalizer when used by the
  `ItchMarketDataAdapter`.
- **Rejected or outside the boundary:** unknown message types fail closed;
  credentials, TCP/TLS endpoint policy, reconnect scheduling, multicast
  membership, and licensed market-data access remain host-owned.

## Hashes

| Input | SHA-256 |
| --- | --- |
| Local profile catalog, [`wire_profile.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs) | `ed839d7e26834c7367285fb21a4c9fda5342f3b862893663239bf13db99391bb` |
| ITCH 5.0 codec, [`itch.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs) | `c9593bf41ed08fff9cef9f28d9c39a9eccf8fb059f7b4c3d2d0a4e8d297f7807` |
| SoupBinTCP session profile, [`itch_soupbintcp.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs) | `e7518cff735cdd0f2be4032c7e126f72f88c0586f447508190672c18e3bcbc3b` |
| Benchmark configuration, [`.toml`](nasdaq-totalview-itch5-soupbintcp.toml) | `6fdf1350571172ef8af69eb8918057613e86de5e3ade362b2c25a8124da21d24` |
| Synthetic eight-message GLIMPSE snapshot ITCH payloads, 288 bytes | `a7118c47518a9e8bd7e8a51ccf9689dca7ad7dcf34865506a49cf4a9f632ba10` |
| Local GLIMPSE/SoupBinTCP fixture writer, [`nasdaq_service.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/support/nasdaq_service.rs) | `8638b704be8f334b39b0ff889600d93d4df14e1627c5ede93491677c6b6d82bf` |

The official profile authority is the
[Nasdaq TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf).
This bundle pins the repository's declared version and implementation hashes;
it does not claim a hash of a licensed or downloaded vendor capture.

## Scenario evidence

- [`itch_recovery_service.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_recovery_service.rs)
  covers login/snapshot bootstrap, buffered live tails, gap requests, reordered
  retransmission, GLIMPSE fallback, malformed and late failures, capacity
  overflow, cancellation, reconnect deadlines, TLS verification, and stale
  snapshot rejection.
- [`itch_runtime_bridge.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_runtime_bridge.rs)
  covers ITCH-to-order-state-to-canonical-event paths, atomic failure behavior,
  mapping/scaling, trade policy, and reconnect history rules.
- The `nasdaq-runtime` profile mode admits an eight-message synthetic GLIMPSE
  snapshot and records its aggregate canonical event plus loopback retransmit
  recovery. It measures the composed adapter; it does not certify live TCP/TLS
  performance.

## Compatibility and limits

This bundle documents local test coverage and does not change the adapter
contract. The profile is experimental and has no Nasdaq vendor certification
claim. Production TLS, credentials, transport scheduling, licensed-environment
validation, and deployment-specific budgets remain host responsibilities. See
the [provider profile and certification reference](../provider-profiles-and-certification.md)
for the evidence boundary.
