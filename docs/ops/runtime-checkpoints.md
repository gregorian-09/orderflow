# Native runtime checkpoint recovery

R13 provides an opt-in complete native-domain contract. Supported models are
delta momentum, volume imbalance, cumulative delta, absorption, exhaustion and
sweep detection. Custom/composite signal modules cannot implement the sealed
independent-construction trait. Existing model APIs, default runtime behavior,
native checkpoint schemas, C layouts and exports remain compatible.

## Deployment and save

1. Derive a nonzero SHA-256 deployment identity from validated, pinned source,
   partition, profile owners and symbol bindings. Configure checkpoints while the
   engine is stopped and empty, before the first event. The host authenticates
   those owners; runtime compares the identity exactly.
2. Start ingestion and explicitly attest a complete native prefix through
   `mark_market_data_ready`. Quality-blocked or failed ingestion invalidates
   checkpoint eligibility. A native processing failure poisons checkpoint mode,
   revokes consumers and requires validated restoration before reuse.
3. With an engine-owned normalized WAL, call `save_runtime_state_checkpoint`.
   It establishes one flush/durability barrier and uses that exact sequence in
   both outer checkpoint metadata and the inner frame. No audit or second
   barrier advances the anchor after capture. Store failures can leave filesystem
   effects; they do not publish a restore candidate.
4. With a host-owned WAL, coordinate its durable complete prefix before supplying
   the corresponding trusted anchor to `capture_runtime_state`. Capture neither
   drains bars nor modifies live domain state.

Checkpoint metadata uses kind `RuntimeState`, venue `ORDERFLOW_RUNTIME`, symbol
equal to the configured instance ID, payload version 1 and the native event
counter. This counter excludes physical segment seals.

## Load, replay and publication

Load the expected checkpoint through `load_checkpoint_bounded`, with an explicit
payload cap. Supply immutable durable WAL segment snapshots in manifest order and
the trusted first `MarketDataWalReadAnchor`. The anchor includes both next sequence
and preceding checksum. Never derive a retained segment root from its untrusted
header. Readers verify complete files, including records before the checkpoint;
the requested target must equal the verified complete tail. Missing files,
truncation, growth, corruption and discontinuities fail closed. Files must remain
immutable during reads; the reader is not a writer lock or authenticity service.

`prepare_stored_runtime_restore_from_wal_segments` checks outer/inner anchors,
namespace, schema and event count, then reconstructs and replays independent
owners. The in-memory variants require records already checksum-validated by the
trusted WAL owner. Global sequences must cover checkpoint+1 through target
exactly. Only native book/trade payloads with zero quality flags and empty,
zero-metadata storage seals are supported. Seals consume WAL sequences but never
become market events. Gap/reset/raw/other controls require a separately validated
source snapshot; the runtime never silently skips them.

Preparation has no live adapter callbacks, persistence writes, admission changes
or live-domain mutations. Native processing/query panics are contained in the
candidate. Wrong identity/configuration, unsupported versions, malformed nested
state, unsafe arithmetic and budget failures discard that candidate.

Enter recovery before publication. `commit_runtime_restore` rejects a plan from
another engine or an earlier domain revision, changed configuration, stopped or
reconnecting state, or unhealthy transport. Clock/health callbacks run before
publication. Once checks pass, native state is replaced, local market-data
readiness is published and recovery telemetry completes. No adapter/persistence
I/O follows publication. Old owners are sealed native types without host-defined
destructors. Every cached admission stamp is cleared/revoked: hosts must publish
fresh scoped profile, metadata, permission and recovery evidence, then produce a
fresh signal. Merely reopening the authority cannot revive saved cached output.

Adapters, connections, persistence handles, clocks, authorities and permissions
remain live resources. This operation does not restore them. Source-driven scoped
recovery orchestration, graceful shutdown and live resource isolation remain the
separate R11, R12 and R15 packages.

## State and wire contract

The frame contains full books, accumulator profiles/turnover/candles/history,
pending/completed tickbar reconstruction input, six supported native model state,
cached signal snapshots/explanations, processed count, last observed event batch,
all 25 auxiliary owners, recorded pattern clocks, previous trade timestamps,
analytics/tickbar settings and external trade/book sequence/provenance state.
Effective configuration is bound by an explicit field-wise fingerprint, including
all engine/adapter settings and credential environment-variable references.

The schema-1 frame begins with 88 bytes: `OFRTST\0\0` (8), schema `u16`, flags
`u16` (1), body length `u32`, deployment identity (32), configuration SHA-256 (32),
and WAL sequence `u64`. A 32-byte SHA-256 trailer covers header and body. Integers
are little endian; floats preserve bits, booleans/option tags are 0 or 1, lengths
are `u32`. Maps encode strictly ordered unique keys. Native accumulator/auxiliary
frames retain their independently versioned formats. Frozen exhaustive native
field lists require deliberate schema review when owners change. SHA-256 detects
corruption; it does not authenticate checkpoints or manifest ownership.

`last_events` preserves its saved physical batch if no native event is replayed;
otherwise it contains the final replayed native event, matching single-record
replay. The WAL does not encode original poll batch boundaries. Market state and
future continuation are reconstructed; original batch grouping is not invented.
Pattern updates use recorded clocks, ordered bounded eviction and stable profile
reductions. Tickbar reconstruction disables empty-gap filling and retains the
original bar grid; explicit retention and numeric checks reject unsafe growth.

## Limits and failure guarantees

Defaults cap encoded bytes and total scanned WAL bytes at 16 MiB, unique symbols
at 1,024, aggregate native rows at 1,048,576, accounted heap at 256 MiB, replay WAL
records at 100,000, retained tickbar inputs per owner at 16,384 and files at 256.
Constructors permit explicitly bounded alternatives; retained tickbar inputs and
configured native windows share the row/storage policy. Scalar tags, identifier
lengths, declared counts and exact file lengths are checked before materializing
their corresponding collections. Checkpoint framing is validated before copying.

Heap accounting conservatively charges reconstructed state, configured windows,
scratch and replay growth. It excludes caller-owned input, encoded buffers, the
existing live engine and allocator overhead; it is not a resident-memory cap.
Conservative preflight can reject work whose actual allocations would fit.
Underlying allocator exhaustion can still abort the process where standard
containers provide no fallible allocation operation. There is no claim of global
live-memory isolation. Guarded accumulator arithmetic and reservations precede
semantic mutation; failed live runtime processing instead closes and poisons the
prefix. Strong restore guarantees apply to detached preparation and publication:
returned failure preserves live native state and consumer admission.

Verification lives in the public runtime checkpoint and bounded persistence
reader journeys, native accumulator/signal continuation suites and private
all-owner/schema tests. They exercise six models, 25 owners, tickbars, malformed
frames, every byte mutation of WAL fixtures, truncation/oversized lengths,
rotating WAL seals, quotas, stale plans, failed native arithmetic and fresh scoped
admission. Miri and AddressSanitizer complement the native feature matrices;
they do not establish production venue certification or latency/soak acceptance.
