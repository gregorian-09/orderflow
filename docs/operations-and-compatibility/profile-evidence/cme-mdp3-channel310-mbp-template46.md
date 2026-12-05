# CME channel-310 MBP template-46 evidence

## Profile contract

- **ID:** `cme-mdp3-channel310-mbp-template46`
- **Wire:** CME MDP 3.0, channel 310, core SBE schema 1/version 13, MBP
  incremental template 46.
- **Supported:** validated redundant-feed packet sequencing, the documented
  template-46 MBP row layout and event boundary, host-registered futures
  identity and price metadata, bounded book mutation, exact fixed-point
  normalization, and canonical `RawEvent` publication.
- **Rejected or outside the boundary:** unknown templates and malformed or
  incomplete groups fail closed. Other channels, schemas, templates, full MBO
  support, and provider-owned transport/configuration are not advertised by
  this profile.

## Hashes

| Input | SHA-256 |
| --- | --- |
| CME production schema-1/version-13 mirror recorded in the adapter ledger | `f45ebadf65ccb1a2d416f00ee755480072ecff030970cc170a78540541d78d60` |
| Local profile catalog, [`wire_profile.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs) | `ed839d7e26834c7367285fb21a4c9fda5342f3b862893663239bf13db99391bb` |
| Local channel-310 validator, [`cme_mdp_profile.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs) | `492576fe3ce35030b3847be372b170bcf88c20b2c5e317c1143fa2d918a15ca0` |
| Local template-46 decoder, [`decoder.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/decoder.rs) | `166fc08ae2c748176dd77dd62d5f9ce6ecc38561b60e1e0dd0d126c75fc9a890` |
| Benchmark configuration, [`.toml`](cme-mdp3-channel310-mbp-template46.toml) | `3b3663db9f29a6d24ee69fe1be802085bc57dbbc2f5835b37682db12554cff95` |
| Synthetic 76-byte template-46 datagram | `3ce4dde3dc6d4766de63e8ac0b4c91085eb9fe500765e5afb0be55eaff6b55ed` |
| Shared deterministic packet fixture builder, [`cme.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/support/cme.rs) | `72862b288478ddbee53773fc6eb75de7897b808977b769f62d7a92365d578679` |

The official schema mirror digest pins a local copy identified in the status
ledger; it does not prove that the current production venue feed used those
bytes.

## Scenario evidence

- [`cme_runtime_adapter.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_runtime_adapter.rs)
  covers definition and baseline composition, complete event publication,
  packet gaps, definition invalidation, capacity failure, and unchanged accepted
  output on rejection.
- [`cme_recovery_snapshot.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_recovery_snapshot.rs)
  covers schema-13 snapshot decoding and bounded replay.
- [`cme_match_event.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_match_event.rs)
  covers packet-spanning events, MBP/MBO group validation, and atomic event
  publication failures.
- [`cme_recovery_channel_progress.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_recovery_channel_progress.rs)
  and [`cme_buffered.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_buffered.rs)
  cover channel reset, retained payloads, and recovery boundaries.
- [`cme_recovery.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/recovery/cme_recovery.rs)
  covers runtime source-loss fencing, stale baseline rejection, scoped reset,
  readiness barriers, and continued admission of an unrelated peer.
- The [`cme-runtime` profile mode](../deployment-capacity-and-performance.md#complete-pinned-profile-adapter-paths)
  exercised 200,000 packet decode/state/normalize/poll operations, a four-packet
  burst, a fail-closed overflow, and a newer host-baseline restart.

## Compatibility and limits

The profile catalog and public adapter contract are described in the
[exact wire profile reference](../../api-reference/adapter-wire-profiles.md).
The benchmark uses a local harness and does not alter or certify the C ABI,
Python/Java bindings, default features, or public signatures.

Independent schema-13 packet evidence and a trusted implied-book baseline are
not included in this bundle. CME controls entitlement to its sample PCAP
service. Socket membership, snapshot acquisition, credentials, provider
certification, and deployment performance acceptance remain host
responsibilities. This bundle is local conformance evidence, not CME AutoCert+
certification.
