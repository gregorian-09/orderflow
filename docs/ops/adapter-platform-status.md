# Adapter platform reconciliation

Audit date: 2026-11-09. Audit source baseline: `cf87724` on local `main`.

Implementation updates: W05's opt-in Binance Spot reconciler is committed in
`e3d1514`; R14's reusable runtime poll input storage and retention budget are
committed in `3354181`. Existing default Binance parsing is retained for
compatibility; its reconciled path must be explicitly configured. The audit
baseline above remains historical.

E07's full local CME/Nasdaq adapter-path harness is committed in `e621488`.
The release baseline, allocation counts, bounded burst/overflow outcomes,
recovery timings, host environment and exact source revision are recorded in
[performance.md](performance.md). No production SLA was supplied; X02 remains
the deployment acceptance gate. Harness tests, strict Clippy, formatting and
offline build checks pass; the test binary also passes AddressSanitizer with
LeakSanitizer disabled because this container blocks its ptrace-based scan.

E08's three exact-profile evidence bundles now pin the CME channel-310 MBP
template-46 path and both Nasdaq ITCH 5.0 transports. Each bundle records its
specification/source/manifest/fixture hashes, service journeys, compatibility
boundary and maturity limits. These local bundles do not close X01 or M11/M12's
independent CME capture requirement.

T03 now provides bounded versioned datagram, stream and decoded WebSocket
message/session capture files with injected elapsed-time replay. Session-event
replay is committed in `cb24512`; session capture adds finite-container loading,
prevalidated writing and native file-to-reconnect-policy evidence. Truncation,
reopen/restart, repeated replay, clock/buffer rollback and existing format/API
regressions are covered. T03 is complete within this bounded fixture workflow.
Host recording hooks, connection identity/direction, wall-clock mapping, live
transport ownership, retry policy and deployment certification remain separate
responsibilities (T01/T02, E07/E08 and X01/X02 as applicable).

I01 exact wire-profile discovery is now complete across Rust, C, Python and Java.
Native discovery is committed in `921efa5`; high-level facades and real-library
parity checks preserve the legacy provider inventory. Enabled/disabled Nasdaq
builds, unknown exact IDs, conservative metadata, C allocation/free contracts and
malformed-input rollback are covered. This is discovery metadata, without new
protocol ownership handles or live adapter factory selection.

R18 now supports staged Rust-host reload of audit rotation/redaction and JSONL
retention at an exclusive control-plane boundary. Startup validation, frozen
candidates, engine/backend ownership and monotonic revision checks precede
application. Audit admission failure preserves in-memory settings and market
state; incompatible identity/adapter/signal/path changes require restart.
Audit filesystem effects cannot be rolled back; commits are not durable config
storage. File loading and actual subsequent audit/JSONL behavior are tested.

This is the authoritative status ledger for the **adapter-platform design and
its runtime dependencies**, reconciled against source, test definitions,
runbooks and local commit history. It supersedes unchecked bullets and earlier
status prose in the local `new_features_for_adapters.md`. It does not audit the
separate analytics wish list in `features.md`, nor recertify the completed OMS
plan in `new_features.md`.

## Counts and counting rules

| Status | Work packages |
| --- | ---: |
| Complete within its stated component boundary | 70 |
| Partial: implemented foundation with named missing work | 4 |
| Not started in the audited surfaces | 0 |
| External maturity gates | 2 |
| Deferred expansion | 6 |
| **Total inventoried** | **82** |

**4 implementation work packages remain** (4 partial + 0 not started).
There are also 2 external maturity gates and 6 deferred expansion packages.
These are planning units with explicit acceptance boundaries, not estimates of
atomic commits or equal-sized features. No production-readiness percentage is
implied. Dependencies and repeated mentions count once by stable ID.

“Complete” means implemented for the bounded contract in that row, with source
and test evidence. It does not mean live-certified, universally reusable, or
complete for every protocol in the family. “Partial” is counted as remaining.
“Not started” refers to the named deliverable, even when adjacent helpers exist.
External and deferred items are excluded from the implementation backlog.

M11 and M12 are a user-accepted exception to package counting: their source
implementations and local semantic tests are closed for the 21-package
objective, while their independent schema-13 wire-capture validation remains
explicitly blocked. Their Complete status does not claim those unavailable
fixtures were verified, nor does it close CME certification or deployment gates.

The former nine unmarked entries reconcile to **six completed component/test
requirements and three partial workflows**. They never represented the full
backlog. The corrected runtime priority list's ten delivered slices are also
not the whole runtime recovery/shutdown/restore scope.

## Evidence ledger

Source links resolve from this document. Module tests are `#[cfg(test)]` tests
in the linked source unless a separate integration test is named. Tests were
inspected for the original documentation-only audit without rerunning suites.
The later W05 implementation passed adapter suites with all and
no default features, strict Clippy, formatting, rustdoc and its API doctest.
All nine focused tests passed under Miri, including the 200-update independent
price-map/consumer journey. An injected live-poll/disconnect integration test
also passed. All 15 pre-existing public Binance signatures and default feature
settings were checked for preservation; C/binding files were unchanged.
`cargo-semver-checks` is unavailable, so API compatibility was reviewed manually.
The earlier W05 all-feature caller compile passed with a pre-existing clock
`fetch_update` deprecation warning. R14 now applies a local documented allowance
because `try_update` requires Rust 1.95, above the workspace's Rust 1.88 MSRV;
clock behavior is unchanged. R14 passed all-feature/no-default-feature runtime
suites, formatting, rustdoc warnings denied, strict Clippy, and all six focused
public-API tests under Miri. Polling was split into a child module without
changing existing method signatures, last-event behavior, or state-hash schema.
The 2026-11-10 datagram capture slice passed nine native tests, including file
I/O, and eight in-memory tests under Miri. The filesystem case is native-only.
Adapter feature suites, strict Clippy, formatting and rustdoc/doctests also pass.
Read failures publish no capture; reader consumption and I/O write prefixes are
explicitly outside rollback guarantees. Format and public API additions require
no dependency, default-feature, existing-signature or C/binding changes.
No external certification was performed.

### Shared foundation

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| F01 | Bounded byte readers and endian decoding | Complete | [binary.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/binary.rs); module tests | Within the stated component boundary. |
| F02 | Incremental framing and checked EOF | Complete | [framing.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/framing.rs), [soupbintcp.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs); [stream_end_of_input.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/transport/stream_end_of_input.rs) | Within the stated component boundary. |
| F03 | Bounded datagrams and deterministic in-memory packet replay | Complete | [datagram.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs), [datagram_replay.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_replay.rs); [datagram_fixture_replay.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/capture/datagram_fixture_replay.rs) | Within the stated component boundary. |
| F04 | Message-length, unknown-message, and borrowed-view contracts | Complete | [message_policy.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs); module tests | Within the stated component boundary. |
| F05 | Explicit sequence domains and duplicate/gap classification | Complete | [sequence.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/sequence.rs); module tests | Within the stated component boundary. |
| F06 | Bounded SBE headers, groups, nested tails, and variable data | Complete | [sbe.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs), [sbe_group.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_group.rs), [sbe_variable.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe_variable.rs); module tests | Within the stated component boundary. |
| F07 | Scalar snapshot/incremental and REST update-range coordination | Complete | [recovery.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery.rs), [rest_snapshot.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/rest_snapshot.rs); module tests | No HTTP requests or owned snapshot/book payloads are implied; see W04. |
| F08 | Checked fixed-point and timestamp conversions | Complete | [normalization.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/normalization.rs); module tests | Generic helpers, not a full venue normalizer; see N15/M14. |
| F09 | Rust profile discovery and conservative evidence gates | Complete | [profile.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile.rs), [wire_profile.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs), [wire_profile_conformance.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile_conformance.rs); module tests | Exact profiles remain experimental; cross-language exact-profile discovery is I01. |

### Transport and WebSocket

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| W01 | Shared bounded WebSocket transport for existing providers | Complete | [websocket.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket.rs), [transport.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/transport.rs); loopback handshake/frame/overload tests | Internal synchronous text/binary transport; no public interchangeable transport SDK is implied. |
| W02 | Binance reconnect, resubscribe, control-rate and lifetime policy | Complete | [websocket_policy.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_policy.rs), [binance.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/mod.rs); module tests | Implemented provider policy, not every venue-specific session policy. |
| W03 | Binance raw JSON capture and deterministic parser replay | Complete | [binance.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/mod.rs); fixture_replay_uses_live_parser_with_deterministic_receive_time | In-memory messages; file loading and arrival timing belong to T03. |
| W05 | Opt-in price-keyed Binance Spot depth reconciliation | Complete | [depth.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/depth.rs), [reconciled.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/reconciled.rs), [binance_depth.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/binance/binance_depth.rs); injected live-poll test in binance.rs | Explicitly configured path: supplied JSON snapshots and sparse deltas produce atomic rank batches with capacity/sequence/precision validation, hidden-level promotion, readiness invalidation, and subscription cleanup. Legacy defaults are preserved; automatic REST fetching/pre-snapshot buffering remains W04. |

### Nasdaq components

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| N01 | Pinned ITCH codec and canonical/legacy H length handling | Complete | [itch.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs); [itch_trading_action.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_trading_action.rs) | Exact supported payload layouts; no universal ITCH-family compatibility. |
| N02 | SoupBinTCP framing, sessions, and ITCH profile composition | Complete | [soupbintcp.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/soupbintcp.rs), [itch_soupbintcp.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs); module tests | Socket I/O and reconnect scheduling are T02/N14. |
| N03 | MoldUDP64 parsing, sequencing, re-request encoding, and profile | Complete | [moldupd64.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs), [itch_moldupd64.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs); module tests | Encoding a request does not send it; service orchestration is N14. |
| N04 | Owned day-scoped directory and atomic checked admission | Complete | [itch_directory.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs); [itch_directory_admission.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_directory_admission.rs) | Within the stated component boundary. |
| N05 | Bounded displayed-order lifecycle and atomic snapshot installation | Complete | [itch_order_book.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs); module lifecycle/snapshot tests | Displayed orders only, not a full price-level runtime adapter. |
| N06 | Wire-semantic event projection and ordered profile callbacks | Complete | [itch_projection.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs), [itch_soupbintcp.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs), [itch_moldupd64.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs); module tests | Order-level events preserve wire meaning; core RawEvent normalization is N15. |
| N07 | GLIMPSE decoding and terminal-marker-sealed order assembly | Complete | [itch_glimpse.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs), [itch_glimpse_snapshot.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs); [itch_glimpse_snapshot.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_glimpse_snapshot.rs) | A service client, metadata bootstrap, and trusted session workflow are N14/N13. |
| N08 | Owned bounded recovery, overlap discard, replay and explicit deadlines | Complete | [itch_recovery.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs), [itch_buffered_recovery.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs), [recovery_deadline.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/recovery/recovery_deadline.rs); corresponding public integration tests | Host schedules deadlines and supplies service inputs; no automatic timer or network cancellation. |
| N09 | Day-scoped trading-action observations | Complete | [itch_trading_action.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs); [itch_trading_action_state.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_trading_action_state.rs) | Within the stated component boundary. |
| N10 | Session-wide System Event observations | Complete | [itch_system_event.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs); [itch_system_event.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_system_event.rs) | Within the stated component boundary. |
| N11 | MWCB level/status observations with separate provenance | Complete | [itch_mwcb_state.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs); [itch_mwcb_state.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_mwcb_state.rs) | Within the stated component boundary. |
| N12 | Day-scoped Reg SHO observations | Complete | [itch_reg_sho.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs); [itch_reg_sho.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_reg_sho.rs) | Observation tables do not grant permission or prove freshness; see N13/R17. |
| N13 | Coordinated metadata generation, freshness and readiness | Complete | [coordinator](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata.rs), [contracts](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs), [snapshots/barriers](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs), [wire journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_metadata.rs) | One anchored application-stream owner composes directory/H/Y/S/V/W state with coordinated monotonic generations/reset, explicit missing/unknown/receive-age policies, copied component provenance and owner/generation/revision-bound per-locate barriers. Valid gaps/conflicts/remaps/lifecycle discontinuities close readiness until rebuild; returned input errors preserve every owner. Wire-to-barrier, malformed rollback, independent symbols/provenance, duplicate freshness, session expiry, generation rebuild, legacy H compatibility and exhaustion are tested. Metadata completeness does not assert trading permission, normalized-book readiness or live recovery service ownership (N14/N15/R17). |

### CME components

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| M01 | UDP packet/SBE boundaries, redundant A/B arbitration and channel admission | Complete | [cme_mdp.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs), [cme_channel.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs); module and cme_conformance tests | Sockets, retained datagrams and reset-control composition remain separate (M10/M13). |
| M02 | Per-instrument RptSeq ordering and recovery boundary | Complete | [cme_instrument_sequence.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs); module tests | Within the stated component boundary. |
| M03 | Bounded MBP state and New/Change/Delete/Overlay actions | Complete | [cme_mbp.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs); module tests | Within the stated component boundary. |
| M04 | Bounded Security Definition reference-data state | Complete | [cme_instrument_definition.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition.rs); module tests | Caller supplies decoded definitions; wire ingestion is M11. |
| M05 | Pinned channel-310/schema/template identity and block validation | Complete | [cme_mdp_profile.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs); module and cme_conformance tests | Bounded validator, not a generated complete schema implementation; deployment supplies exact layout artifacts. |
| M06 | Borrowed template-46 MBP incremental decoding | Complete | [cme_incremental.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs); module tests | Caller-supplied validated schema offsets; raw MatchEventIndicator is exposed, not grouped publication (M12). |
| M07 | SecurityID/symbol registry and checked clock attribution | Complete | [cme_identity.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs); module tests | Within the stated component boundary. |
| M08 | Atomic MBP snapshot/replay state and explicit readiness | Complete | [cme_recovery.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs), [cme_recovery_session.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs); module tests | Accepts decoded snapshots/updates; no packet ownership or provider recovery client. |
| M09 | CME schema-13 recovery snapshot ingestion and bounded replay composition | Complete | [template-52 decoder and wire journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs), [owner integration](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs), [tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_recovery_snapshot.rs), [CME recovery guide](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457672425/MDP+3.0+-+MBP+and+MBOFD+Market+Recovery) | Decodes the exact core schema-1/version-13/template-52 root and bounded entry group; caller-owned level buffers are validated before write, then owner/generation-bound plans enter atomic multi-instrument replay. Recovery deadlines use `RecoveryDeadline`; explicit reconnect/rebaseline uses `reset_from_live` with a trusted newer generation. CME endpoint selection, sockets/scheduling, entitlement, production packet capture and certification remain host/external evidence (T02/E08). |
| M10 | Owned bounded CME post-gap payload retention | Complete | [owner](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs), [storage](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/storage.rs), [application](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/application.rs), [replay](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/replay.rs), [wire framing](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs), [wire/book journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_buffered.rs) | Preallocated bounded complete packets preserve first/observed A/B source evidence and sorted backfill. Count/byte overflow and conflicting retained copies close the generation without dropping prior data. Registered real MBP sessions, channel progress and owner-bound snapshot plans stage whole-batch replay; only accepted complete application publishes books/anchor and releases bytes. Quiet instruments, different snapshot floors, RptSeq gaps, boundary timestamps, rollback/retry, poisoned checked-entry errors, reset/foreign contexts and canonical MsgSize validation are tested. Host decoders must process all applicable rows without external publication; CME endpoint selection/sockets/scheduling are host responsibilities (T02), and runtime normalization is M14. |
| M13 | CME channel-reset control workflow | Complete | [template-4 decoder](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs), [atomic reset/rebaseline owner](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs), [reset journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_buffered.rs), [CME runbook](../ops/cme-mdp3-channel310.md) | The exact schema-13 reset is decoded from a canonical one-message datagram. Matching resets close all registered books, clear obsolete retained packets and capture a required sequence boundary. A newer generation, boundary strictly beyond reset, and complete unchanged instrument set are required to reopen. CME recovery transport/data and certification remain host/external responsibilities; daily statistics are preserved. |

### Runtime components

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| R01 | Drain already-ready adapter events before stopping | Complete | [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [tests.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/tests.rs); stop_drains_adapter_events_before_disabling_runtime | Best-effort existing API; bounded shutdown protocol is R12. |
| R02 | Explicit legacy versus reject/fail-closed ingress policy | Complete | [engine_types.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [tests.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/tests.rs); fail_closed_ingress_rejects_over_limit_batch_without_partial_processing | Not all originally suggested pause/recover/drop modes; scoped recovery/isolation are R11/R15. |
| R03 | Typed readiness and explicit recovery/ready transitions | Complete | [engine_types.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_types.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [tests.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/tests.rs) | Host establishes continuity; automatic downstream enforcement is R17. |
| R04 | Injected monotonic/replay supervision clocks | Complete | [clock.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/clock.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [supervisor.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs); clock and runtime tests | Within the stated component boundary. |
| R05 | Checkpoint save with owned-WAL durability barrier | Complete | [checkpoint.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/persistence/checkpoint.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [tests.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/tests.rs); runtime_checkpoint_uses_owned_wal_durability_barrier | Host supplies checkpoint payload; restoring/versioning engine state is R13. |
| R06 | Multiple adapter supervision and aggregate health | Complete | [supervisor.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs); module tests | Adapter-level supervision is not per-partition/symbol resource isolation (R15). |
| R07 | Restart budgets, backoff, jitter and half-open probing | Complete | [supervisor.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs); restart policy tests | Within the stated component boundary. |
| R08 | Optional asynchronous supervisor | Complete | [async_supervisor.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs); module tests | Opt-in async boundary; binary codecs do not require Tokio. |
| R09 | Fixed-bucket processing/poll latency metrics and exporters | Complete | [metrics.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/metrics.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [tests.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/tests.rs) | The original label-free processing/poll contract remains intact; R19 adds source/stage telemetry. |
| R10 | Deterministic poll faults and canonical state hashes | Complete | [validation.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/validation/validation.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [tests.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/tests.rs) | Not a claim that every proposed network/persistence fault scenario has a fixture; see E08. |
| R12 | Bounded checkpoint-aware graceful shutdown | Complete | [owned shutdown worker](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lifecycle/shutdown), [shutdown journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/lifecycle/shutdown_owned.rs), [runbook](runtime-shutdown.md) | `shutdown_owned` bounds drain by deadline, poll and event budgets; reports cancellation, unfinished callbacks and confirmed release. The checkpoint variant shuts down the owned WAL once, then stores the native checkpoint at that synced anchor. Dropping a pending task requests cancellation and detaches; it does not prove later cleanup or durability. Existing `stop` remains best effort. |
| R14 | Reusable engine poll input storage and retained-slot budget | Complete | [engine_poll.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs), [engine_core.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_core.rs), [poll_buffer.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/engine/poll_buffer.rs) | Empty input storage is reused within a configurable actual-capacity budget (4,096 slots by default, zero disables); oversized allocations are released after success/error and when lowering the limit. Warm-up/growth probes, failed-poll cleanup, burst release, and fault/state-hash equivalence are tested. This does not bound transient adapter allocations, payloads, last_events or analytics; E07/R15 remain separate. |
| R16 | Transactional batch subscription plans | Complete | [subscriptions.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/subscriptions.rs), [public journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/subscriptions/subscription_batch.rs), [audit failure tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/testing/subscription_audit_tests.rs) | Validated bounded owned commands use explicit stop-on-error/continue-on-error partial-success policies, pre-action audit admission and ordered per-command outcomes. Stale/foreign/lifecycle/backend/config contexts reject before submission. Adapter failures remain explicitly uncertain; successful actions with audit failures are distinguished. Limits, mixed commands, zero depth, failed side effects, admission retry, post-action audit failure and legacy compatibility are tested. No remote rollback or readiness guarantee is inferred from the existing adapter trait. |
| R18 | Configuration hot reload at a control-plane boundary | Complete | [config_reload.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/config/config_reload.rs), [public API journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/config/config_reload.rs), [runtime guide](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/README.md#staged-configuration-hot-reload) | Validated owned candidates stage audit rotation/redaction and JSONL byte/age retention. Exclusive apply rejects restart-required fields, stale/foreign/replaced-backend plans and exhausted revisions. Audit failure preserves all in-memory settings/state; later writes/appends use new policies, with no sequence/readiness reset. File-to-live, stopped-engine, pruning, rollback and overflow tests cover the boundary. Audit filesystem effects and durable config storage, watchers, WAL reconfiguration and other-language control APIs remain outside this opt-in scope. |
| R19 | Queue, ingest and recovery latency/health telemetry | Complete | [source telemetry](https://github.com/gregorian-09/orderflow/tree/main/crates/of_runtime/src/observability/source_metrics), [Engine/poll hooks](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/engine/engine_poll.rs), [supervisor](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/supervisor.rs), [async ownership](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/supervision/async_supervisor.rs), [public journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/observability/source_metrics.rs); concurrent queue unit test | Fixed-memory stage histograms and configured-source-slot labels now cover batch waiting, compatible-clock receive age, processing, explicit market-data recovery, transport recovery and async staging/channel residence. Independent source readiness, queue depths/peaks/capacities, loss, attempts/errors/discards and original recovery ages are exposed. Clock mismatches/missing times produce diagnostics rather than false zero samples. Async RAII envelopes reconcile unsent/unread abandonment, including final shutdown diagnostics; concurrent snapshots keep histogram buckets/count consistent. Provider-resettable counters are gauges. Legacy metric/event/JSON/binding APIs and defaults are preserved. Metrics recording creates no event-derived series; snapshot/export allocations and batch-sized async envelope storage are explicit. Readiness enforcement is the separate R17 contract; per-symbol resource isolation, provider-internal sub-stages and performance/certification remain R15/E07/E08. |
| R17 | Enforced readiness handoff to signals and OMS/execution | Complete | [shared admission authority](https://github.com/gregorian-09/orderflow/tree/main/crates/of_readiness), [runtime signal gate](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/safety/consumer_gate.rs), [execution gate](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/safety/consumer_gate.rs), [queued dispatch](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_concurrent.rs), [public cross-plane journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/safety/consumer_gate.rs) | Opt-in immutable source/partition/instrument/profile scopes start closed. Trusted-host metadata/permission and recovery attestations are owner/scope/epoch bound; freshness and nonregressing metadata/anchor evidence are rechecked at publication and admission. Runtime callbacks/cached signals and OMS submit/amend dispatch enforce admission; old cached signals and queued stamps cannot revive after recovery. Scoped quality/reset/unsubscribe and global transport/stale/reconnect/lifecycle failures revoke consumers. Cancellation/reconciliation remain available, with typed diagnostics and runbook route availability. Rejection precedes journal/OMS/output/adapter mutation; panic and epoch-exhaustion paths fail closed, with no locks across user callbacks/I/O. Native feature matrices, strict Clippy, Miri, ASan, docs and unchanged C exports verify this contract. Hosts still authenticate profiles, derive evidence from actual owners and drive recovery; R11/R15/M11/E07/E08 are not inferred complete. |
| R13 | Runtime checkpoint restoration and state serialization contract | Complete | [native runtime schema and staging](https://github.com/gregorian-09/orderflow/tree/main/crates/of_runtime/src/persistence/domain_checkpoint), [public restore journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/persistence/runtime_checkpoint.rs), [bounded readers](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/recovery/bounded_replay.rs), [runbook](runtime-checkpoints.md) | Opt-in schema 1 captures books, complete accumulators/tickbars, all 25 auxiliary owners, six sealed native models, cached outputs, clocks and sequence state. Exact configuration/host deployment identity, SHA-256 and contiguous WAL anchors precede bounded independent reconstruction/replay and revision-bound atomic publication. Owned saves use one actual durability barrier; immutable retained segment chains verify all frames and consume storage seals without inventing native events. Invalid native ingress closes checkpoint eligibility; restoration repairs poisoned prefixes. Preparation and returned publication errors preserve live domain/admission, including native/callback panic paths; successful publication revokes stamps and requires fresh scoped evidence plus a fresh signal. Native/minimal/release tests, Clippy, Miri, ASan, strict docs and API/export checks cover this boundary. Trust roots are host-attested, memory accounting is conservative rather than RSS, and original physical poll batch boundaries are absent from WAL. Custom/composite model restoration is unsupported; source-driven recovery remains R11, graceful shutdown is R12, and opt-in live scoped isolation is R15. |
| R15 | Resource isolation below the adapter boundary | Complete | [scoped runtime](https://github.com/gregorian-09/orderflow/tree/main/crates/of_runtime/src/isolation), [public isolation and OMS journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/isolation/runtime_isolation.rs), [hostile-state invariants](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/testing/invariants.rs), [runbook](runtime-isolation.md) | Opt-in immutable source/partition/instrument reservations cover compact queues, conservative native state and independent work quotas at every level. Independent native signal/analytics owners and persistent round-robin turns prevent a hot scope from borrowing a peer’s allowance. Numeric, book/profile/window/epoch/tickbar bounds close only the affected scope; caught native/clock failures leave peers schedulable. Parent closure invalidates child plans; parent reopening never reopens instruments or admission. Full recovery checks all offered sequence watermarks, late input, exact derived owner/policy identity, leaf shape and all 25 effective native owner configurations before replay/publication. Explicit source-validated mode preserves multi-row/sparse provider sequences while retaining typed quality and global WAL checks. Fresh evidence plus a fresh signal is required after restore; a real OMS journey proves closed-route rejection and peer dispatch. Native/minimal/release suites, strict Clippy, Miri, ASan/leaks, docs and unchanged API/export checks cover this boundary. This consumes host-bound normalized input; transport allocation/callback deadlines, host control-plane staging and automatic venue recovery remain explicit R11/E07/E08 responsibilities. Native reservations are conservative accounting, not RSS or an allocator sandbox. |

### Evidence components

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| E01 | Bounded replay transcript fingerprints | Complete | [replay_transcript.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs), [cme_conformance.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_conformance.rs); module tests | Fingerprints are not payload archives or cryptographic certifications. |
| E02 | Independent cross-profile deterministic conformance matrix | Complete | [profile_conformance_matrix.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/profile_conformance_matrix.rs), [cme_conformance.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_conformance.rs); test modules | Component conformance only; integrated service matrices are E08. |
| E03 | CME profile and Nasdaq codec benchmark modes | Complete | [main.rs](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs) | Microbenchmark tooling; full path measurements are E07. |
| E04 | Separate allocation-count measurement pass | Complete | [allocation_metrics.rs](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/allocation_metrics.rs), [main.rs](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs) | Measurements cover selected harness modes, not the complete production stack. |
| E05 | Reproducible benchmark JSON bundles and fixture/lock hashes | Complete | [main.rs](https://github.com/gregorian-09/orderflow/blob/main/examples/perf_harness/src/main.rs) | Artifact generation exists; certified deployment measurements are X01/X02. |
| E06 | Separate Nasdaq and CME operational runbooks | Complete | [nasdaq-totalview-itch5.md](../ops/nasdaq-totalview-itch5.md), [cme-mdp3-channel310.md](../ops/cme-mdp3-channel310.md) | Runbooks document host obligations; they do not implement them. |
| T03 | Capture-file and timed raw fixture replay workflow | Complete | [datagram capture/tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/capture/datagram_capture.rs), [stream capture/tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/capture/stream_capture.rs), [session replay](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs), [session capture](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs), [session capture tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/capture/websocket_session_capture.rs), [control tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/websocket/websocket_control.rs) | Bounded versioned raw datagram/stream and decoded WebSocket message/session fixtures preserve payloads, types and injected elapsed offsets. Truncated/hostile containers fail before publication; writer validation precedes output, with explicit I/O-prefix limits. Native file-to-CME/SoupBinTCP/reconnect-policy and Binance dispatch, truncation/reopen/rewind, late/burst/retry and format regression evidence are present. Host recording hooks, provenance, live transport/retry integration and deployment evidence remain outside this fixture boundary. |
| I01 | Exact wire-profile discovery across C/Python/Java | Complete | [runtime JSON](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/observability/wire_discovery.rs), [C ABI](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/wire_profiles.rs), [manifest](https://github.com/gregorian-09/orderflow/blob/main/bindings/api_manifest.toml), [Python facade](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py), [Java facade](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java), [C smoke](https://github.com/gregorian-09/orderflow/blob/main/tools/smoke_wire_profiles.c), [Python/parity smoke](https://github.com/gregorian-09/orderflow/blob/main/tools/smoke_wire_profiles.py), [Java smoke](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/examples/WireProfileDiscoveryExample.java) | Versioned inventory/exact-ID query includes feature-disabled entries, compiled flags, specifications, supported messages, evidence and limitations. Unknown IDs return a null profile; malformed C inputs preserve outputs, and both language facades free native allocations. Generated signatures/header/exports and native C/Python/Java feature-matrix parity are verified. Legacy provider inventory, ABI version/signatures/layouts remain compatible; protocol ownership handles and live factory selection are separate scopes. |

### SDK, transports and WebSocket services

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| T01 | Public composable adapter SDK/builder | Complete | [SDK builder/lifecycle](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/adapter.rs), [transport/processor contracts](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/contracts.rs), [bounded effects](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/effects.rs), [backend composition](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/sdk/io.rs), [custom venue journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/sdk/sdk_transport.rs), [runtime analytics journey](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/composition/sdk_composition.rs); deterministic SDK tests | Typed AdapterBuilder combines an open reusable TCP/verified TLS/UDP transport and an independently cloned venue processor into the existing MarketDataAdapter contract. A processor owns its codec/framer/session/profile/recovery composition; no provider enum extension or legacy factory change is needed. Preallocated poisoned command/event sinks, bounded subscriptions/identifiers, shared controls, sorted depth/subscription filtering and explicit lifecycle protect local publication. Admitted failures close I/O, retain published state and caller output; consumed input/earlier writes remain irreversible. Clone independence, plugin-private bounds/readiness and side effects are explicit host contracts. A synthetic checked length-framed venue proves TCP/TLS/UDP reuse, late input, packet sequence-gap rollback and real runtime analytics. Venue-specific service/client work remains W04/N14/N15/M11/M12/M14; M09's bounded host-owned wire recovery workflow is complete. No exchange certification is inferred. |
| T02 | Reusable binary TCP/TLS, UDP/multicast and HTTP transport backends | Complete | [stream backend](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/stream.rs), [UDP/multicast](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram.rs), [membership/config](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/datagram_config.rs), [HTTP executor/parser](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/transport/http.rs), [stream journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/transport/stream_transport.rs), [datagram journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/transport/datagram_transport.rs), [HTTP journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/transport/http_transport.rs) | Resolved typed TCP/optional verified TLS, UDP/multicast and single-request HTTP/HTTPS now own bounded buffers, shared deadlines/cancellation, redacted diagnostics and explicit lifecycle. Stable stream partial writes and capped reads preserve caller output; consumed oversized datagrams report loss/source explicitly. UDP joins stage atomically, with Linux shared-port group isolation. HTTP validates length/chunked/interim/bodyless/trailer semantics, aggregate metadata/count/body/wire budgets and returns only complete schema-free bytes. Plain HTTP supports close framing; HTTPS content requires explicit length/chunked framing because portable native TLS cannot prove authenticated EOF. No hidden redirects/retries/proxies/DNS/decompression. Loopback failure/success, TLS verification, malformed/truncated responses, cancellation/deadline and byte limits are covered. Venue recovery services remain W04/N14; CME endpoint selection/scheduling remains host-owned. IPv6 multicast traffic and other OS environments remain deployment evidence. Existing provider/config/default APIs are preserved. |
| W04 | Actual Binance REST snapshot/bootstrap and gap recovery | Complete | [service facade](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service.rs), [capture/candidates](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service/capture.rs), [recovery/retry](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service/recovery.rs), [scheduler/lifecycle](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service/controller.rs), [HTTP worker](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/snapshot_service/worker.rs), [atomic replay](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/binance/reconciled/replay.rs), [HTTP/HTTPS/WebSocket journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/binance/binance_snapshot_service.rs); deterministic state tests | Opt-in BinanceSnapshotAdapter owns bounded pre-snapshot/live capture, one HTTP/HTTPS worker, first-capture stale guards, attempts/deadlines, automatic bridge/replay and later gap recovery. Live books stage across bounded inbound batches so a late gap cannot publish an un-emitted prefix. Symbol failure/readiness is scoped; shared connection/budget/worker errors fail closed. Subscribe/unsubscribe/reconnect/cancel revoke old HTTP generations; cleanup joins the bounded request. IP-wide numeric Retry-After gates all REST symbols; ambiguous/unusable directives block REST instead of guessing early retries. Exact original generation deadlines survive request preflight, HTTP execution and replay. Real local bootstrap/stale retry, subsequent gaps, two-symbol fairness, global backoff, reconnect, cancel/socket release, input/output caps and HTTPS hostname verification are tested. Legacy factory, provider/config and supplied-snapshot behavior stay unchanged. Hosts supply resolved authorized endpoints, canonical symbols and sufficient known-level capacity; other-process IP quotas, unobserved depth beyond snapshot limits and live deployment certification remain host/external evidence. |

### Open Nasdaq integration

N14 now has an allocation-free atomic GLIMPSE snapshot/replay transaction in
[`transaction.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/transaction.rs).
Caller-owned matching scratch holds every tentative mutation. Late replay gaps,
order errors, capacity failures, invalid snapshots, and incompatible scratch
preserve the destination and its entire retained queue. Integration evidence is
[`itch_atomic_replay.rs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_atomic_replay.rs).
N14 now composes this transaction with owned live/retransmission UDP and
GLIMPSE SoupBinTCP service I/O. Its configured lifecycle is documented in
[Nasdaq live and recovery service](nasdaq-recovery-service.md). Twenty-five
native service journeys pass, including verified TLS and wrong-host rejection;
the same journeys pass under ASan/LeakSanitizer. Three independent retained-
buffer tests pass under Miri. Adapter/runtime/C ABI all-feature and no-default
regressions pass (717/431 tests, 14 existing ignored doctests each); updated
adapter doctests pass separately (54 tests, 14 ignored). Strict Clippy with
all features and Nasdaq without TLS, rustdoc warnings denied, documentation
coverage, generated references, and 103 C ABI export/manifest checks also pass.
Public API review confirms additive types/methods, unchanged feature defaults,
no new dependencies, and no C/binding or existing public-signature changes.
External certification and runtime canonical event integration are E08/N15.

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| N14 | Nasdaq retransmission/GLIMPSE service orchestration | Complete | [service owner](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/mod.rs), [contracts](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs), [scheduler/replay](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/controller.rs), [GLIMPSE connection](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/glimpse.rs), [retained ordering](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/pending.rs), [TCP/UDP/TLS journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_recovery_service.rs); [runbook](nasdaq-recovery-service.md) | Opt-in ItchRecoveryService owns configured MoldUDP64 live/retransmission sockets and SoupBinTCP GLIMPSE login/snapshot transport, with pinned session/source identity, packet-wide bounded unique retention, missing-range requests/retries, fresh-snapshot fallback, original generation/attempt deadlines, cancellation/socket cleanup, and atomic complete-book replay. GLIMPSE disconnect/truncation reconnects under bounded attempts; explicit restart preserves the prior accepted anchor and observed high-water mark before fresh recovery. Bootstrap, reordered responses, fallback, source/session conflicts, malformed/late book errors, overflow, heartbeat gaps, fragmentation, expiry, restart, exhaustion and verified TLS are tested. Hosts poll regularly and authorize network endpoints; metadata completeness, normalized runtime events, permission and external certification remain N13/N15/R17/E08 contracts. |
| N15 | Nasdaq normalization and runtime adapter bridge | Complete | [adapter](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs), [identity/classification contracts](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs), [rank aggregation](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer/book.rs), [trade conversion](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/normalizer/trades.rs), [native journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/nasdaq/itch_runtime_bridge.rs), [runtime composition](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/composition/nasdaq_composition.rs); [runbook](nasdaq-canonical-bridge.md) | Opt-in ItchMarketDataAdapter owns the N14 service and stages canonical identity/scaling/time conversion before either service or caller publication. Snapshot baselines and each order transition aggregate into ranked quotes, including hidden promotion and idle subscription reprojection; E/C/P/Q trade evidence stays in application order. Only explicit application classifications emit TradePrint; no ITCH indicator/resting side is inferred as an aggressor. Unclassified/non-printable observations, session/generation/match/order/cross/receipt provenance and trade-history coverage are exposed. Unknown/conflicting identities, inexact/overflowed values, unsupported retractions, capacity errors and forbidden snapshot-covered trade gaps fail closed, including across reconnect. Native Engine books/analytics/signals and independent price-map oracle tests pass. Defaults/factory/C ABI are unchanged; runtime nasdaq-itch forwarding is additive. Metadata freshness, enforced consumer permission, broader telemetry/performance/certification remain N13/R17/R19/E07/E08. |

N15 passed 16 native canonical adapter journeys plus one owned-transport Engine
composition journey, also under ASan/LeakSanitizer. Miri passed three numeric/
identity/120-step independent price-map model tests, nine atomic replay journeys,
and four retention/receipt tests. Adapter/runtime/C ABI matrices passed 739
all-feature and 432 no-default-feature tests (14 existing ignored doctests each).
Strict Clippy, formatting, rustdoc/missing-doc coverage, generated references,
strict docs build and C ABI manifest/103 export checks passed. Compatibility
review confirms unchanged existing signatures/layouts/defaults, no dependencies
added, and one additive runtime feature; no factory provider was repurposed.

### CME integration evidence disposition

#### Independent fixture blocker disposition (2026-11-28)

The local source search is closed: CME's public byte-level SBE example is
schema 9/template 50, so it cannot verify the schema-13 template-46 M12 decoder
or the schema-13 M11 definition templates. CME's PCAP dataset documentation
says sample captures require an S3 account and a request to CME Data Sales.
No equivalent public schema-13 wire capture was found. This is now classified
as an **external evidence gate**, rather than an unresolved local research or
implementation blocker. Do not substitute synthetic schema-built messages for
independent capture evidence or claim the capture gate is closed. The user has
explicitly accepted M11/M12 as Complete for this implementation objective
because the remaining fixture cannot be verified or accessed here. An authorized
owner can later clear the separate evidence gate by supplying a provenance-
recorded schema-13 PCAP covering template 46 and the supported definition
templates, then adding checksum-pinned cases to the offline test fixtures.
M12's trusted implied-book baseline acquisition remains a separate host-owned
item.

Sources: CME [SBE decoding example](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457638169/MDP+3.0+-+SBE+Decoding+Example) and [PCAP dataset access](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457323061/Packet+Capture+Dataset).

#### Public-source recheck (2026-11-29)

The CME DataMine page still directs sample-PCAP seekers to create an S3 account
and contact Data Sales. The public Databento `glbx-all` sample directory lists
only `20230716` and `20230717`; both dates predate CME's schema-13 rollout,
which started October 13, 2024. The publicly downloadable Databento sample is
therefore not a substitute for this exact-schema evidence. Structure's public
MDP capture is explicitly synthetic, so it also cannot close the independent
capture gate. No new authorized schema-13 fixture was found. CME's page says
sample captures require Data Sales entitlement; Databento describes only a
small public sample slice and directs requests for additional captures to its
sales channel. The wire-evidence state is unchanged; the accepted package-count
exception is recorded in the ledger rows below.

Sources: [CME PCAP dataset requirements](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457323061/Packet+Capture+Dataset), [CME schema-13 rollout notice](https://www.cmegroup.com/notices/electronic-trading/2024/08/20240826.html), [Databento PCAP sample and access notes](https://databento.com/pcaps), [public Databento CME sample directory](https://sample-pcaps-dl.databento.com/glbx-all/), and [Structure's synthetic MDP sample description](https://structure.fi/guides/cme-mdp3/).

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| M11 | CME Security Definition wire ingestion | Complete | [schema-13 definition decoders](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs), [focused definition tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_instrument_definition/decoding.rs), [reference-data state](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs), [CME production template directory](https://www.cmegroup.com/ftp/SBEFix/Production/Templates/) | Futures 54, options 55, spreads 56, fixed-income 57, repo 58 and FX 63 validate schema/template identity, decode A/M/D, obtain positive depth only from the GBX feed entry, validate schema-ordered repeating-group bounds, and apply the borrowed symbol/action through the existing identity directory. Additive decoders expose exact tag-969 MinPriceIncrement and tag-9787 DisplayFactor mantissas at exponent -9 for all six templates. FX 63 exposes its per-date settlement/maturity schedule and borrowed ISIN rows. Option 55 exposes tag-309 underlying SecurityIDs and fixed-width tag-311 symbols; spread 56 exposes tag-602 leg IDs, tag-624 sides, tag-623 ratios, and optional price/delta mantissas; repo 58 exposes collateral tags 311/309/458/459/2720/310/592/306/37717/37718/37519/542, related tag-1650 IDs/symbols/GUIDs, and broken-date GUID/ID/date rows through allocation-free typed views. Schema source mirror SHA-256: `f45ebadf65ccb1a2d416f00ee755480072ecff030970cc170a78540541d78d60` (schema id 1, version 13, description 20230411). Independent wire validation remains blocked by fixture access; counted Complete for this objective under the explicit blocked-fixture exception. CME PCAP samples require an entitled S3 account/Data Sales request. |
| M12 | CME match-event grouping and atomic publication | Complete | [schema-bound decoder](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/decoder.rs), [bounded MBO state](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs), [workflow tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_match_event.rs), [CME template processing](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457095907), [CME implied-book processing](https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/457422235) | Bounded host-decoder workflow groups across packets and atomically publishes complete events; an additive channel-310 schema-13 template-46 decoder pins the root/MBP offsets and CME null sentinels, validates aligned 8-byte MBO dimensions/actions, and poisons staging on swallowed decoder errors. MBP and MBO rows share the event update budget, while completed-event evidence reports their counts separately. With a matching MBO baseline, ReferenceID rows resolve to the MBP SecurityID/side/price and order-level snapshots publish at the same event boundary. Implied `E`/`F` rows resolve to separate two-level implied books carried in each recovery session; they require an explicit trusted implied baseline, share instrument RptSeq, and publish with the outright/MBO state at the same event boundary. A late failure preserves prior published state and revokes every completed prefix from that packet. Independent schema-13 capture fixtures remain unavailable without CME entitlement, and implied-baseline acquisition remains host-owned. Counted Complete for this objective under the explicit blocked-fixture exception; neither external condition is claimed verified. |
| M14 | CME normalization and runtime adapter bridge | Complete | [host-driven MarketDataAdapter](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs), [end-to-end adapter lifecycle tests](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/tests/venues/cme/cme_runtime_adapter.rs), [exact Decimal9 mapper](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs), [template-46 event decoder](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/decoder.rs) | The public adapter contract now composes transactional schema-13 futures definition updates, host-supplied trusted complete-event MBP baselines, redundant-feed packet sequencing, template-46 decode and event readiness, exact-price snapshot-delta normalization, subscription-depth filtering, and bounded `RawEvent` polling. Definition changes invalidate the prior book generation; packet, conversion, or output-capacity failures close publication without exposing a partial event batch. Recovery accepts a newer host baseline covering every observed packet and can update the instrument set. The bridge is explicitly host-driven: socket membership, CME recovery requests/snapshots, credentials, and independent entitled wire captures remain host/evidence responsibilities. |

### Runtime integration

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| R11 | Scoped live snapshot/replay recovery orchestration | Complete | [scoped runtime recovery](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/isolation/cme_recovery/mod.rs), [CME runtime recovery journey](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/recovery/cme_recovery.rs), [runtime recovery guide](cme-runtime-recovery.md), [adapter baseline images](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs) | Scoped native checkpoint restore and explicit book-only snapshot reset provide detached bounded staging, acknowledged analytics loss, observed-input coverage and atomic fenced publication; [reset journeys](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/tests/isolation/snapshot_reset.rs) cover malformed images, replay, late input, peers and fresh admission. The owned Binance and Nasdaq drivers cover their actual REST/stream and retransmission/metadata recovery paths. The opt-in CME driver binds every subscribed channel-310 futures instrument to an unused source-validated scope, installs exact normalized baseline images, closes every bound consumer on source loss or definition changes, discards failed-generation output, and requires a newer packet-covering baseline to reset native books. Bounded polling applies the accepted post-baseline event tail; readiness checks adapter generation, exact definition update-time revision, profile, permission, freshness and native observed-sequence coverage. The runtime journey verifies gap fencing, stale-boundary rejection, fresh barrier publication, subsequent packet application and continued admission of an unrelated peer. Socket and snapshot acquisition remain host-owned. |

### Open bindings and evidence

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| E07 | Full adapter/recovery performance evidence | Complete | [runtime harness](https://github.com/gregorian-09/orderflow/tree/main/examples/perf_harness/src/profile_paths), [local baseline and commands](performance.md#complete-pinned-profile-adapter-paths), [pinned profile manifests](profile-certification/README.md) | Complete decode/state/normalize/poll paths, host-owned baseline restart, retransmission recovery, p99, allocation counts, RSS observations, burst and fail-closed overflow were measured for CME channel 310 and both Nasdaq transports. Exact commands, fixtures, toolchain, kernel, CPU mask, lockfile hash and source revision are recorded. This is a reproducible local baseline only: no deployment target or maintainer-approved absolute SLA exists; X02 remains the production budget gate. |
| E08 | Complete independent profile evidence bundles | Complete | [CME bundle](profile-certification/cme-mdp3-channel310-mbp-template46.md), [Nasdaq SoupBinTCP bundle](profile-certification/nasdaq-totalview-itch5-soupbintcp.md), [Nasdaq MoldUDP64 bundle](profile-certification/nasdaq-totalview-itch5-moldupd64.md); [bundle index](profile-certification/README.md) | Each of the three exact profiles records supported/rejected semantics, specification and local source hashes, a pinned workload manifest and synthetic fixture hash, recovery/reconnect/overload journeys, compatibility evidence and limits. These are local independent evidence bundles, not licensed vendor certification. X01 remains external; M11/M12's unavailable fixture limitation remains documented separately and is not presented as verified. |

### External maturity gates

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| X01 | Licensed network/sandbox and provider certification evidence | External | [provider_certification.md](../ops/provider_certification.md), [nasdaq-totalview-itch5.md](../ops/nasdaq-totalview-itch5.md), [cme-mdp3-channel310.md](../ops/cme-mdp3-channel310.md) | Operator supplies entitled environments, current artifacts and recorded provider-specific acceptance results; no such claim follows from local tests. |
| X02 | Deployment-specific production performance/operations evidence | External | [performance.md](../ops/performance.md), [provider_certification.md](../ops/provider_certification.md) | Record fixed hardware/NIC/kernel/CPU policy, real loss/burst/recovery behavior and approved production observations before raising maturity. |

### Deferred expansion

| ID | Capability | Status | Source / test evidence | Completion boundary or missing acceptance |
| --- | --- | --- | --- | --- |
| D01 | Cboe PITCH venue profile | Deferred | [lib.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs) | Section 9 is a design example; schedule a separately pinned codec/session/spin-recovery implementation after the current two-profile scope. |
| D02 | Eurex/T7 EMDI/MDI/RDI/FAST and EOBI profiles | Deferred | [lib.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs) | Future separately versioned reference-data, partition and redundant-service profiles; not required to finish the selected Nasdaq/CME baseline. |
| D03 | OUCH and additional execution-protocol adapters | Deferred | [lib.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs); section 4.4 of the local design | Execution-platform/FIX facilities elsewhere in the repository do not constitute a new OUCH venue adapter; keep execution expansion separate. |
| D04 | QUIC/HTTP3 transport | Deferred | [lib.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs) | Explicit future transport option in section 3.1, not a current acceptance gate. |
| D05 | Additional Nasdaq products, compressed delivery and semantic controls | Deferred | [itch.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs), [wire_profile.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs) | Codec views for additional message kinds are not full IPO/NOII/participant-control workflows. Select a concrete product/control requirement before scheduling further observations; do not add endless control tables as a substitute for N13–N15. |
| D06 | Additional CME channels, schemas and MBO profiles | Deferred | [cme_mdp_profile.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs), [wire_profile.rs](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/profiles/wire_profile.rs) | Template recognition or validation is not an MBO book implementation; keep expansion beyond channel-310 MBP template 46 separately scoped. |

## Reconciliation of the former nine open bullets

| Old checklist entry | Reconciled status | Canonical ledger IDs |
| --- | --- | --- |
| WebSocket depth update continuity | Complete for opt-in price-keyed reconstruction and configured automatic snapshot/bootstrap/recovery | W05 and W04; external certification remains separate |
| WebSocket fixture replay | Complete within bounded message/session fixture workflows | W03 and T03; live recording hooks and transport/retry policy remain host-owned |
| Parse variable-length ITCH messages safely | Complete for supported bounded frames/payloads | F02, N01 |
| Maintain order-level state | Complete for bounded displayed orders | N05 |
| Map stock-locate and symbols | Complete for day-scoped wire directory and configured canonical runtime identities | N04 and N15 |
| Emit canonical book/trade events | Complete for configured canonical quotes and explicitly classified trade publication | N06 and N15; unclassified evidence is preserved without an invented side |
| Test order/trade/system/directory messages | Complete for implemented codec/book/observation contracts | N01–N12 and their tests |
| Test duplicate/gap/malformed/unknown/reconnect/recovery paths | Native configured-service and canonical bridge journeys complete; independent certification bundles remain partial | N02/N03/N08/N14/N15/E02 complete; E08 remains |
| Keep transport and payload tests separate | Complete in current module/integration organization | N01, N02, N03, W01 |

## Scope and stale-claim corrections

- Sections 9 and 18.6 of the local design repeat capabilities; never add both
  sets of bullets to obtain a total. Sections 15/18.8 are acceptance criteria,
  not extra independent features.
- The old REST-bootstrap completion note described an identifier-range
  coordinator, not HTTP fetching. Opt-in supplied-snapshot price-keyed depth
  reconciliation is now complete (W05); automatic fetching/buffering is W04.
- The old “canonical event” note described `ItchProjectedEvent`; the projector
  explicitly refuses to invent core `RawEvent` semantics.
- CME recovery completion meant atomic scalar/book reconciliation of decoded
  inputs. M09 adds schema-13 snapshot ingestion and owner-bound replay; M10 owns
  packets. Provider endpoints and recovery-service scheduling remain host-owned.
- “Checkpoint integration” means the save/durability barrier R05; runtime
  native state restoration is now R13. R12 adds a separate owned bounded
  shutdown protocol; legacy `stop` and async-supervisor shutdown remain distinct.
- The old runtime “not yet present” list was historical: supervisor, aggregate
  adapter health, readiness, clocks, checkpoint save, restart policy, async
  supervision, processing/poll metrics and fault/hash helpers exist.
- Exact-profile discovery is Rust-only. Existing bindings are compatible, but
  no C/Python/Java exact-profile inventory was found in the audited surfaces.
- Exact profile descriptors still advertise experimental maturity and do not
  claim service recovery/replay merely because primitives or fixture tools exist.
- The examples for PITCH/Eurex/OUCH and optional transports are expansion
  candidates, not implicit promises that every venue family is in progress.
- Historical Stage 7 entries say what remained at each commit. Later entries
  supersede older mentions of missing payload storage/deadlines/control tables.
- Feature availability follows Cargo/source, not the proposed names in the
  design: Nasdaq modules use `nasdaq_itch`; the audited CME foundation modules
  are currently unconditional. The proposed `codec-*`/`transport-*` inventory
  is not a list of implemented Cargo features.

## Coverage of the design requirements

This crosswalk accounts for the entire adapter design without turning repeated
requirements, illustrative APIs, or research observations into extra features.

| Local design section | Reconciled ownership |
| --- | --- |
| 1. Problem statement | Foundation F01–F09; SDK/transport T01–T03; venue/runtime integration W04/W05, N13–N15, M09–M14, R11–R19 |
| 2. Research findings | Context supporting exact profile boundaries; no independent implementation count |
| 3. Layered architecture | F01–F09, W01–W03, T01/T02, N01–N15, M01–M14; optional QUIC is D04 |
| 4. Protocol families | Current Nasdaq/CME/WebSocket scopes are inventoried; PITCH, Eurex/FAST, additional execution and products are D01–D06 |
| 5. Composition API | T01/T02; supported typed SDK uses explicit transport + venue-processor composition; individual codec/session type names in plan examples remain illustrative |
| 6. Control/data plane | Existing bounded component contracts F01–F09, N01–N12, M01–M08; integrated budgets/ownership T02, M10, R14/R15 and measurement E07 |
| 7. Capability/discovery | F09 complete in Rust; I01 for exact-profile cross-language discovery; E08/X01/X02 for justified maturity |
| 8. Recovery states | F07, N08, M08 and R03 complete as components; W04, N13/N14, M09/M10/M13, R11/R17 for composed workflows |
| 9. Provider examples | Summaries only; map to the same W/N/M/D IDs, never count a second time |
| 10. Testing/certification | Component tests in F/W/N/M/R rows and E01/E02; integrated scenarios/bundles E08 and external gates X01/X02 |
| 11. Security/credentials | Existing WebSocket TLS/host credential boundary W01; generalized backend validation/redaction T02 and integrated evidence E08; entitled artifacts remain X01 |
| 12. Feature-gate strategy | Proposed future SDK packaging applies to T01/T02/I01; existing Cargo availability must stay compatible, not be inferred from the proposal |
| 13. Compatibility | A constraint on every future package; E08 includes API/binding/ABI evidence, not a separately counted new feature |
| 14. Delivery sequence | Completed bounded slices are F/W/N/M/R/E rows; remaining dependencies are the open packages below, not another checklist |
| 15. Acceptance criteria | T01/T02 for reuse/selection; F01–F09 for bounded contracts; R03/R11/R17 for health/readiness; I01 for discovery; E07/E08/X01/X02 for credible evidence |
| 16. Final design position | Scope constraint: composable SDK and exact supported venues; no universal compatibility claim |
| 17. Runtime audit | Runtime R01–R19 scopes retain separate acceptance boundaries; R11 now has owned CME, Binance and Nasdaq recovery integration |
| 18. Research, plans, cost and go/no-go gates | Foundation/profile components mapped above; cost estimates are historical planning context; evidence gates E07/E08/X01/X02 remain open |

The original reconciliation corrected tracking without closing implementation
or external maturity gates. The subsequent W05 implementation adds an
explicitly enabled implementation; it does not change default parsing or close
the W04 service workflow or any external maturity gate.

## Recommended implementation order

The CME count-width prerequisite (`301f708`) is now composed with a bounded
match-event publication owner and multi-instrument failure/restart tests.
The workflow accepts a complete host semantic decoder and explicit schema-13
template bindings; it does not authenticate the deployment artifact or supply
all production template decoders. M11 now decodes version-13 futures 54, options
55, spreads 56, fixed-income 57, repo 58 and FX 63 into the existing scalar
contract, validates their ordered group boundaries, and applies borrowed symbols
through the existing identity directory. FX exposes trading dates and borrowed
ISINs through an allocation-free typed view; options expose underlying IDs and
symbols, and spreads expose leg IDs, sides, ratios, and optional pricing
mantissas, and repos expose related repo IDs, symbols, optional GUIDs, and
broken dates. Further collateral-detail expansion is outside this bounded
decoder slice; independent wire fixtures remain an external evidence gate.
CME sample PCAP access requires external entitlement. M12 now has a concrete
schema-bound template-46 MBP/MBO event decoder with ReferenceID resolution,
separate two-deep implied books, and event-aligned publication. Both M11 and M12
are counted Complete for the implementation objective under the explicit
blocked-fixture exception; independent version-13 wire evidence remains blocked,
and M12's implied-baseline acquisition remains host-owned.
R12's owned bounded shutdown
implementation is complete after lifecycle, durability, compatibility and ASan
verification. M14 is now complete with the host-driven CME `MarketDataAdapter`
bridge, CME isolated-runtime recovery, and end-to-end normalization/recovery tests.
The objective now has 21/21 packages closed. M11 and M12 are counted Complete
under the explicit exception for inaccessible/unverified fixtures; their
independent schema-13 wire-evidence gate remains blocked and is not claimed
validated. E07 and E08 are complete within local baseline and evidence
boundaries. Production performance acceptance remains external X02, and venue
certification remains external X01.

1. W04/W05 are complete in their explicitly enabled paths. Preserve their legacy
   defaults and include their composed recovery evidence in E07/E08.
2. N13/N14/N15 are complete. Include their owned recovery and canonical-runtime
   journeys in E07/E08 rather than counting their components a second time.
3. M09, M10, M11, M12, M13 and M14 are closed for this implementation
   objective. M11/M12's independent schema-13 fixture validation remains an
   external evidence gate and must be cleared before claiming wire validation
   or venue certification.
4. R11–R19 runtime scopes have separately documented acceptance boundaries.
   Assemble E07/E08 from completed runtime and adapter paths without widening
   existing configuration layouts or changing legacy defaults.
5. T01/T02/T03 and I01 are complete. Assemble E07/E08 before attempting external
   gates X01/X02.

These dependencies overlap; the order is a planning guide, not another set of
counted features. Reconcile this ledger whenever a work package reaches its
acceptance boundary, and record the implementing commit/evidence before
changing its status. Decompose a row only deliberately, updating counts and
explaining the new boundary. Do not mark a row complete solely because one
helper or one happy-path fixture exists.
