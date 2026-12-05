# API Reference

This reference describes the public interfaces exposed by the Orderflow
workspace. Each page follows a public workflow or contract, links symbols and
fields inline to their declarations, and explains units, defaults, state
changes, error behavior, and important limits. Examples use the APIs directly
so readers can copy them into their own application.

## Core domain and analytics

- [Market-data domain values](core-domain-values.md) — identities, sides,
  trades, book updates and snapshots, analytics snapshots, and book utilities.
- [Analytics accumulator](analytics-accumulator.md) — trade aggregation,
  session and rolling summaries, resets, and optional tickbar support.
- [Core analytics trackers and state types](core-analytics-state.md) — spread,
  book-event, flow, pattern, statistical, specialized instrument, and
  checkpointed analytics declarations.
- [Core market trackers and checkpoints](core-trackers-and-checkpoints.md) —
  book-flow rates, trade classification, volatility/impact estimates,
  replay-clock patterns, and bounded accumulator-state restore.
- [Analytics feature schemas and vectors](analytics-feature-schemas.md) —
  stable feature IDs, units, schema ordering, missing-value quality, and
  fixed-capacity feature-vector extraction.
- [Market and execution quality](market-and-execution-quality.md) — quoted
  and effective spreads, stale quotes, slippage, adverse selection, and
  fill-quality scoring.
- [Liquidity depth and flow](liquidity-depth-and-flow.md) — level depth,
  imbalance, book pressure, target sweepability, replenishment, depletion, and
  liquidity-drought tracking.
- [Market impact and pre-trade estimation](market-impact-and-estimation.md) —
  cumulative observed-impact measures, calibrated participation estimates, and
  decay-adjusted expected price movement.
- [Child-order impact attribution](child-order-impact-attribution.md) —
  side-aware child slippage, post-fill marks, impact decay, and parent-weighted
  attribution.
- [Queue position and fill estimates](queue-position-and-fill-estimates.md) —
  estimated quantity ahead, trade/cancel/amend updates, and horizon-based
  fill heuristics.
- [Queue-based execution decisions](queue-based-execution-decisions.md) —
  passive edge, aggressive cost, replacement trade-offs, and host-side action
  boundaries.
- [Liquidity resiliency](liquidity-resiliency.md) — threshold-based shock
  detection, recovery duration, liquidity extrema, and score behavior.
- [Toxicity and VPIN](toxicity-and-vpin.md) — fixed-capacity volume buckets,
  side-aware markout, quote fade, informed-flow proxy, and burst thresholds.
- [Volatility and noise](volatility-and-noise.md) — rolling returns, OHLC
  estimators, borrowed signature points, and intraday seasonality buckets.
- [Market regime classification](market-regime-classification.md) — ordered
  threshold classification for quiet, normal, volatile, toxic, and illiquid
  conditions.
- [Composite regime classification](composite-regime-classification.md) —
  independent trend, liquidity, spread, session, and volatility labels.
- [Pattern-risk classification](pattern-risk-classification.md) — heuristic
  quote-event, imbalance, execution, and price-move risk indicators.
- [Detailed pattern analysis](detailed-pattern-analysis.md) — price-level
  refresh, signed accumulation, stacked imbalance, absorption, and breakout
  measures.
- [Venue route tracking](venue-route-tracking.md) — send/fill/reject/cancel
  counts, quantities, route rates, and latency summaries.
- [Venue route quality](venue-route-quality.md) — multi-factor route score,
  latency and reliability components, baseline drift, and degradation flag.
- [Cross-asset lead/lag tracking](cross-asset-lead-lag.md) — paired price
  returns, correlation-style similarity, beta, divergence, and basis pressure.
- [Cross-asset diagnostics](cross-asset-diagnostics.md) — timestamp skew,
  synchronization-adjusted correlation, divergence, and relationship health.
- [Option flow and futures basis](option-flow-and-futures-basis.md) — put/call
  ratios, premium-weighted volatility flow, gamma exposure, and basis measures.
- [Derivatives diagnostics](derivatives-diagnostics.md) — surface skew and
  term structure, gamma pressure, basis stress, and aggregate stress flags.
- [Feed-quality tracking](feed-quality-tracking.md) — sequence, timestamp,
  freshness, book flags, cumulative rates, and health scoring.
- [Replay quality reports](replay-quality-reports.md) — configurable replay
  acceptance gates, issue rates, severity selection, and operator review.

## Runtime and readiness

- [Runtime adapter supervision](runtime-supervision.md) — synchronous and
  optional Tokio supervisors, aggregate health, bounded reconnect, and events.
- [Runtime configuration reload](runtime-config-reload.md) — the supported
  prepare/commit boundary for live audit and JSONL retention settings.
- [Runtime configuration, clocks, and owned shutdown](runtime-config-clocks-shutdown.md)
  — file loading and startup validation, nanosecond clock semantics, and
  bounded-wait shutdown ownership and durability reports.
- [Runtime provider recovery](runtime-provider-recovery.md) — owned Binance,
  CME, and Nasdaq recovery drivers, permissions, reset boundaries, and reports.
- [Readiness Admission](readiness-admission.md) — exact consumer scopes,
  trusted evidence, two-phase publication, epoch revocation, and final-dispatch
  validation.
- [Runtime Engine and Market-Data Ingestion](runtime-engine.md) — construction,
  lifecycle, readiness, subscriptions, adapter polling, external ingestion,
  and state queries.
- [Runtime Subscription Batches](runtime-subscriptions.md) — prepare/apply
  workflow, invalidation, audit admission, partial outcomes, and reconciliation.
- [Runtime Analytics and Signal Queries](runtime-analytics.md) — per-symbol
  trade, book, liquidity, volatility, specialized, and signal snapshots.
- [Runtime Observability](runtime-observability.md) — adapter status, health,
  counters, latency histograms, source queues, recovery telemetry, and replay
  state hashes.
- [Runtime Source and Instrument Isolation](runtime-isolation.md) — static
  hierarchical reservations, isolated ingress/draining, scoped diagnostics,
  and complete native recovery boundaries.
- [Signal Contracts and Built-ins](signal-contracts-and-builtins.md) — signal
  module traits, contextual inputs, descriptors, warmup, registry validation,
  and built-in models.
- [Signal Feature and Model Contracts](signal-feature-model-contracts.md) —
  ordered feature schemas, quality and freshness validation, model metadata,
  input bindings, and model-backed signal outputs.
- [Signal Stabilization and Explanations](signal-stabilization-and-explanations.md)
  — hysteresis, debounce, cooldown, suppression results, and structured
  diagnostic output.
- [Signal Replay Validation](signal-replay-validation.md) — event-horizon
  markouts, confidence filtering, validation metrics, samples, and warnings.
- [Signal Calibration and Outcomes](signal-calibration-and-outcomes.md) —
  confidence mapping, calibration bins and ECE, regime reports, and drift
  tracking.
- [Signal Shadow Comparison](signal-shadow-comparison.md) — active and shadow
  run modes, production-versus-candidate comparisons, markouts, and reports.
- [Signal Ensembles](signal-ensembles.md) — vote rules, confidence and weight
  handling, tie resolution, vetoes, aggregate metrics, and explanations.
- [Signal Checkpoints](signal-checkpoints.md) — signal-state payloads,
  compatibility validation, built-in capture, and staged restore.

## Persistence and replay

- [Rolling JSONL Store](rolling-jsonl-store.md) — append, read, merge, range
  filter, discovery, and age/size retention for normalized book and trade rows.
- [Normalized Market-Data WAL](normalized-market-data-wal.md) — single-file
  frames, sequences, filters, checksums, durability, metrics, and replay.
- [Segmented Market-Data WAL](segmented-market-data-wal.md) — segment rotation,
  global checksum linkage, sync cadence, manifest rebuilding, and integrity
  inspection.
- [Raw Provider Capture](raw-provider-capture.md) — versioned provider-native
  envelopes, timestamp provenance, ownership-preserving bounded capture, and
  replay conversion.
- [Market-Data Capture and Fixture Replay](market-data-capture-and-replay.md)
  — bounded datagram/stream/WebSocket containers, host-clock scheduling,
  complete-message replay, and deterministic adapter transcripts.
- [Bounded Market-Data WAL Writer](bounded-market-data-writer.md) — queue and
  payload admission limits, ownership-preserving rejection, background writes,
  metrics, flush barriers, and shutdown.
- [Normalized Event Codec](normalized-event-codec.md) — versioned canonical
  book/trade payloads, bounded decoding, quality flags, and typed replay.
- [Market-Data Retention and Cold Export](market-data-retention-and-export.md)
  — JSONL partitions, export manifests, conservative hot-WAL planning, and the
  host-owned deletion boundary.
- [Market-Data Persistence Backpressure](market-data-backpressure.md) — queue,
  lag, and byte bounds, criticality, deterministic decisions, and host actions.
- [Parquet Cold Export](parquet-cold-export.md) — bounded Arrow batching,
  partition and provenance metadata, verified file publication, and retention
  proof boundaries.
- [Bounded WAL Replay](bounded-wal-replay.md) — trusted anchors, scan and
  materialization budgets, immutable snapshot checks, and fail-closed replay.
- [Market-Data Checkpoints and Recovery Plans](checkpoints-and-recovery.md) —
  opaque payload persistence, bounded loading, integrity validation, retention,
  and deterministic host recovery actions.
- [Runtime WAL and Market-Data Checkpoints](runtime-persistence.md) — normalized
  WAL lifecycle, failure actions, persistence health, durability barriers, and
  caller-owned opaque checkpoint payloads.
- [Native Runtime Checkpoints and Restore](runtime-native-checkpoints.md) —
  typed complete-state frames, bounded WAL replay, independent staging, and
  guarded restore publication.

## Execution and OMS

- [Execution Core WAL Frames](execution-core-wal.md) — binary frame identity,
  borrowed records, bounded encoding, strict replay sequencing, and integrity
  errors.
- [Execution Order Contracts](execution-order-contracts.md) — fixed-width
  identities, requests, reports, state transitions, and canonical order units.
- [Execution Risk Contracts](execution-risk-contracts.md) — risk contexts,
  structured rejection reasons, deterministic basic limits, and host-owned
  exposure inputs.
- [Execution Engine and Routes](execution-engine-and-routes.md) — adapter
  contract, capabilities, order lifecycle, journaling boundaries, reconciliation,
  and host control responsibilities.
- [Execution Checkpoints and Recovery](execution-recovery.md) — checkpoint
  persistence, WAL replay plans, restored OMS state, and fail-closed restart
  readiness.
- [Execution Algorithms](execution-algorithms.md) — parent/child contracts,
  bounded decisions, risk evaluation, strategy planners, checkpoints, and
  simulated outcomes.
- [Execution Algorithm Families](execution-algorithm-families.md) — TWAP,
  POV, VWAP, iceberg, passive queue, liquidity seeking, shortfall, SOR, sweep,
  basket, spread, market-making, and deterministic replay planners.
- [Execution-algorithm shared contracts](execution-algorithm-contracts.md) —
  parent/child values, bounded decisions, risk evaluation, simulation,
  checkpoint recovery, and TCA metrics.
- [Production Risk and Kill-Switch Contracts](production-risk-and-kill-switch.md)
  — scoped risk policy evaluation, fail-closed journaling, switch certainty,
  bounded cancel tracking, and final-dispatch admission.
- [Execution Ledger, Drop Copy, and Reconciliation](execution-ledger-and-drop-copy.md)
  — command/report idempotency, independent drop-copy correlation, fixed-point
  positions, checkpoints, and external state comparison.
- [Execution command and report idempotency](execution-idempotency.md) —
  stable command keys, durable lifecycle transitions, checkpointing, and
  independent report deduplication.
- [OMS order intents and child lifecycle](execution-order-intents.md) — parent
  constraints, child allocation/replacement, report folding, cancellation, and
  recovery snapshots.
- [OMS evidence and reconciliation](execution-oms-reconciliation.md) — source
  watermarks, fail-closed findings, bounded comparison, and resume policy.
- [Execution Operations and Evidence](execution-operations.md) — SLO
  collection, operator command authorization/audit, deterministic venue
  certification scenarios, and integrity-checked incident bundles.
- [Concurrent Execution Commands](concurrent-execution.md) — bounded command
  and report channels, queue backpressure, readiness revalidation, and shutdown.
- [FIX Execution Adapter](fix-execution-adapter.md) — injected transport,
  time/profile/journal contracts, bounded live session behavior, and recovery.
- [FIX Codec and Session Contracts](fix-codec-and-session.md) — borrowed frame
  views, parsing and encoding, message profiles, sequence tracking, resend
  planning, and bounded transcripts.
- [FIX typed order/admin messages](fix-message-contracts.md) — typed borrowed
  builders, common FIX order messages, reject views, and encoding boundaries.
- [FIX session state machine](fix-session-state-machine.md) — lifecycle,
  timer-driven liveness, sequence actions, and host transmission obligations.
- [FIX sequence, resend, and transcript persistence](fix-persistence.md) —
  durable snapshots/logs, bounded resend retention, and diagnostic capture.
- [FIX Order Mapping](fix-order-mapping.md) — session IDs, fixed-point scales,
  canonical request encoding, execution/cancel-reject parsing, and OMS mapping.
- [FIX Certification Harness](fix-certification.md) — scenario/capability
  assertions, transcript comparison, external latency/allocation evidence, and
  scripted transport/clock support with explicit non-certification boundaries.

## C ABI and language bindings

- [C ABI Runtime and Market Data](c-abi-runtime.md) — opaque ownership,
  subscriptions, ingestion, persistence controls, JSON outputs, and tickbars.
- [C ABI Execution and Algorithms](c-abi-execution.md) — synchronous and
  concurrent OMS handles, event buffers, read-only recovery inspection, and
  TWAP planner lifecycle.
- [C ABI Analytics Queries](c-abi-analytics.md) — JSON buffer negotiation,
  book/quality/derived snapshots, specialized calculators, candles, and tickbars.
- [Python Runtime API](python-runtime.md) — engine lifecycle, callback
  subscriptions, external ingestion, analytics queries, and diagnostics.
- [Python Execution API](python-execution.md) — synchronous and concurrent
  order handling, typed requests/reports, offline recovery inspection, and TWAP.
- [Java Runtime API](java-runtime.md) — native lifecycle, subscriptions,
  ingestion, persistence controls, and JSON snapshots.
- [Java Execution API](java-execution.md) — typed order calls, concurrent
  commands/reports, TWAP parent planning, and offline recovery inspection.

## Market-data adapters and protocols

- [Binance Spot adapter](binance-spot.md) — legacy normalized WebSocket path,
  caller-managed price-keyed depth reconciliation, service-managed REST
  snapshot recovery, bounded replay, and readiness semantics.
- [CME MDP components](cme-mdp.md) — packet and channel sequencing, SBE
  decoding, instrument definitions and price metadata, MBP/MBO books, and
  bounded snapshot recovery components.
- [CME channel admission and MBP book state](cme-channel-and-mbp.md) —
  redundant-feed sequence admission, reset boundaries, schema-driven MBP
  decoding, and atomic fixed-capacity book updates.
- [CME instrument definitions](cme-instrument-definitions.md) — schema-13
  futures/options/spread/repo/FX decoders, borrowed group views, exact price
  metadata, and ordered fixed-capacity directory updates.
- [Nasdaq TotalView-ITCH APIs](nasdaq-itch.md) — ITCH decoding, locate
  directory, order books, instrument metadata, feed state, recovery, and
  normalized event publication.
- [CQG and Rithmic adapters](cqg-and-rithmic.md) — configuration, lifecycle,
  protocol and transport boundaries, mock/live distinctions, and host-owned
  recovery responsibilities.
- [Market-Data Adapter Contract](market-data-adapter-contract.md) — event
  handoff, lifecycle, polling, errors, health, and operational status.
- [Adapter Configuration and Discovery](adapter-configuration-and-discovery.md)
  — generic factory, compile-time features, provider metadata, and conformance
  reports.
- [Socket Transports](socket-transports.md) — bounded stream and datagram
  operations, TLS, cancellation, and socket lifecycle.
- [HTTP Transport](http-transport.md) — bounded HTTP/1 request and response
  construction, framing, limits, and errors.
- [Binary Decoding and Stream Framing](binary-framing.md) — checked cursors,
  byte order, bounded incremental framing, and end-of-input validation.
- [SBE Message and Group Decoding](sbe-decoding.md) — message headers,
  schema-selected byte order, fixed blocks, repeating groups, and variable data.
- [Sequence Tracking and Snapshot Recovery](sequence-and-snapshot-recovery.md)
  — sequence classification, host-owned replay queues, recovery transitions,
  and snapshot barriers.
- [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md) — feature-gated
  datagram and stream envelopes, packet sequencing, login, and session state.
- [REST Snapshot Recovery for Range-Based Streams](rest-snapshot-recovery.md)
  — inclusive update ranges, snapshot overlap, replay, and live recovery.
- [Recovery Deadlines](recovery-deadlines.md) — fixed monotonic budgets for
  host-managed recovery attempts.
- [Adapter Timestamp and Fixed-Point Normalization](adapter-normalization.md)
  — lossless timestamp conversion and checked decimal parsing/formatting.
- [Exact Adapter Wire Profiles](adapter-wire-profiles.md) — provider/protocol
  combinations, feature availability, declared evidence, and maturity audits.
- [Provider Adapter Profiles](provider-adapter-profiles.md) — provider-level
  protocol declarations, feature flags, evidence, and operator limitations.
- [Composable Adapter SDK](adapter-sdk.md) — bounded transport/processor
  composition, lifecycle, staged effects, host ownership, and failure behavior.
- [WebSocket session policy](websocket-policy.md) — deterministic connection
  age, control-rate and stream limits, plus borrowed fixture Close validation.
- [Binary Message Length and Unknown-ID Policy](message-policy.md) — bounded
  payload lengths and explicit reject, skip, or preserve behavior.

## API indexes and tooling

- [Symbol index](symbol-index.md) — public entry points grouped by their
  caller-facing workflow and detailed reference page.
- [Feature index](feature-index.md) — Cargo feature gates, their dependency
  effects, and the APIs they enable.
- [Error index](error-index.md) — major error surfaces with declaration links
  and recovery-contract references.
- [Command-line and reference-generation tools](tools-and-cli.md) — persisted
  JSONL replay, synthetic performance modes, C ABI and binding parity, Rust
  inventories, and documentation build checks with their limits.

## Reference map

The workspace is documented by responsibility. These links open each crate's
public entry point alongside the detailed contract pages above:

| Reference area | Public crate entry point |
| --- | --- |
| Market-data adapters, provider protocols, and transports | [`of_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/lib.rs#L1) |
| Runtime lifecycle, ingestion, readiness, and queries | [`of_runtime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_runtime/src/lib.rs#L1) |
| Signal contracts and built-in models | [`of_signals`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_signals/src/lib.rs#L1) |
| Additional analytics calculators | [`of_analytics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_analytics/src/lib.rs#L1) |
| Readiness evidence and admission | [`of_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_readiness/src/lib.rs#L1) |
| Persistence, replay, capture, and checkpoints | [`of_persist`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist/src/lib.rs#L1) |
| Parquet export | [`of_persist_parquet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_persist_parquet/src/lib.rs#L1) |
| Canonical order types and lifecycle contracts | [`of_execution_core`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/lib.rs#L1) |
| Execution engine, routing, risk, and recovery | [`of_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/lib.rs#L1) |
| Child-order planning | [`of_execution_algos`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_algos/src/lib.rs#L1) |
| FIX protocol and session primitives | [`of_fix`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/lib.rs#L1) |
| Execution venue adapters | [`of_execution_adapters`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_adapters/src/lib.rs#L1) |
| C ABI and language bindings | [`of_ffi_c`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/lib.rs#L1), [Python](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/README.md), [Java](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/README.md) |

The crate entry points are navigation aids. They do not replace the contract
and behavior explanations on the detailed reference pages.

## Generated source inventories

These generated tables are lookup aids for locating declarations and checking
the workspace surface. The detailed pages above explain what those APIs mean
and when to use them.

- [Workspace package and feature matrix](generated/package-matrix.md)
- [Rust public declaration inventory](generated/rust-surface.md)
- [Rust fields, variants, constants, and aliases](generated/rust-values.md)
- [C ABI function inventory](generated/bindings/api-inventory.md)
- [Python and Java declaration inventory](generated/bindings/surface-audit.md)
- [Generated per-crate declaration pages](generated/crates/of_core.md), with
  adjacent pages for the other workspace crates.
