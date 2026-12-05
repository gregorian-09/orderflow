# Exact profile evidence bundles

These bundles reconcile the three profile IDs from
[`wire_profile.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs)
with their specification versions, local schema-contract hashes, reproducible
synthetic fixture hashes, service scenarios, compatibility evidence, and
known limits. They document local engineering evidence. They are not issued by
Nasdaq or CME and do not claim vendor certification.

Each profile has a small benchmark configuration manifest. Its SHA-256 pins
the exact local workload and bounds used for the recorded measurements. Wire-schema
contract hashes pin the implementation inputs; the synthetic fixture hashes
identify exact byte strings. They do not authenticate venue-origin traffic.

## Bundles

| Profile ID | Transport | Evidence |
| --- | --- | --- |
| `nasdaq-totalview-itch5-soupbintcp` | SoupBinTCP 3.0 / GLIMPSE over host-owned TCP/TLS | [SoupBinTCP bundle](nasdaq-totalview-itch5-soupbintcp.md) |
| `nasdaq-totalview-itch5-moldupd64` | MoldUDP64 1.00 over host-owned UDP/multicast | [MoldUDP64 bundle](nasdaq-totalview-itch5-moldupd64.md) |
| `cme-mdp3-channel310-mbp-template46` | CME MDP 3.0 channel 310, SBE schema 1 version 13 | [CME bundle](cme-mdp3-channel310-mbp-template46.md) |

The benchmark manifests are synthetic local configurations, not production
deployment files. Hosts retain ownership of endpoints, credentials,
entitlements, transport setup, and production resource limits.

## Maturity boundary

These bundles describe the checked local scenarios and their limits. They do
not establish independent CME schema-13 packet validation, provider-issued
certification, or deployment-specific performance acceptance. See the
[provider profile and certification reference](../provider-profiles-and-certification.md)
for the distinction between local evidence and those external requirements.
