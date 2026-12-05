# Nasdaq TotalView-ITCH 5.0 over MoldUDP64 evidence

## Profile contract

- **ID:** `nasdaq-totalview-itch5-moldupd64`
- **Wire:** TotalView-ITCH 5.0 dated 2015-03-06 over MoldUDP64 1.00.
- **Supported:** the catalogued ITCH message set (`S R H Y L V W K A F E C X D
  U P Q B I`), bounded MoldUDP64 packet and message validation, packet-sequence
  gaps/duplicates, fixed-capacity displayed-order state, and composed snapshot,
  retransmission, recovery replay, normalization, and canonical polling through
  `ItchMarketDataAdapter`.
- **Rejected or outside the boundary:** unknown message types and malformed or
  conflicting packets fail closed. UDP socket setup, multicast membership,
  credentials, feed entitlement, and deployment-specific packet-loss
  behavior are host-owned.

## Hashes

| Input | SHA-256 |
| --- | --- |
| Local profile catalog, [`wire_profile.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs) | `ed839d7e26834c7367285fb21a4c9fda5342f3b862893663239bf13db99391bb` |
| ITCH 5.0 codec, [`itch.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs) | `c9593bf41ed08fff9cef9f28d9c39a9eccf8fb059f7b4c3d2d0a4e8d297f7807` |
| MoldUDP64 profile, [`itch_moldupd64.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs) | `f5b990d826d63774fb6f512c6764d08ca1b112ea676b2b2eb88ac58bb02ed1d5` |
| Benchmark configuration, [`.toml`](nasdaq-totalview-itch5-moldupd64.toml) | `592602713e6fa12c236935fc753f2bbc6cc593a9c7ee3e7120ddd4cff6b2f68b` |
| Synthetic 79-byte MoldUDP64 add/delete packet | `8a24097691cc52a5061657b04938c8433518b55c3fb87988cd7d290bbb6f6a65` |
| Shared deterministic ITCH/Soup/Mold fixture builders, [`nasdaq_bridge.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/support/nasdaq_bridge.rs) | `98967088405bdbba9762e13cf32643336a538f7da32fac2f253d5f8059404532` |

The official profile authority is the
[Nasdaq TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification_5.0.pdf).
The fixture is synthetic and deterministic, not a licensed or vendor-supplied
capture.

## Scenario evidence

- [`itch_recovery_service.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_recovery_service.rs)
  covers packet sequencing, missing-range retransmission, reordered responses,
  fallback snapshots, retained-input overflow, unsolicited traffic rejection,
  cancellation, restart boundaries, and service deadlines.
- [`itch_runtime_bridge.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_runtime_bridge.rs)
  covers order state, rank aggregation, normalization, trade provenance, and
  atomic rejection without publishing successful prefixes.
- [`nasdaq_recovery.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/recovery/nasdaq_recovery.rs)
  covers runtime source fencing, retransmission recovery, fresh metadata, and
  native event replay across the owned source boundary.
- The `nasdaq-runtime` profile mode processed 20,000 add/delete packets,
  recovered an injected one-message gap from loopback retransmission, then
  drained an eight-packet burst into canonical events.

## Compatibility and limits

This bundle documents local test coverage and does not change the adapter
contract. The profile is experimental, and local fixtures are not Nasdaq
certification. Production multicast loss/burst validation, provider
certification, and deployment-specific performance budgets remain separate
responsibilities. See the [provider profile and certification reference](../provider-profiles-and-certification.md)
for the evidence boundary.
