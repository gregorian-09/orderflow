# Performance Harness

`examples/perf_harness` provides benchmark, exact-profile benchmark, and soak
modes to validate throughput, p99 poll latency, and memory trend.

## Build

```bash
cargo build --release -p perf_harness
```

## Benchmark mode

Runs a fixed synthetic replay and reports summary stats.

```bash
cargo run --release -p perf_harness -- benchmark --events=200000
```

Outputs:
- processed events
- elapsed ms
- events/sec
- poll p99 latency (us)
- RSS memory (KB)

## Reproducible result bundles

Every mode accepts an additive `--bundle=<path>` option. Without that option,
the existing line-oriented stdout format is unchanged. With it, the harness
writes one pretty-printed JSON document after the measured work completes:

```bash
cargo run --release -p perf_harness -- \
  cme-profile --events=200000 --bundle=/tmp/cme-profile.json
```

The bundle has `schema_version: 1` and contains:

| Section | Contents | Why it matters |
| --- | --- | --- |
| `mode` and `profile` | Selected harness mode and exact profile identifier | Prevents a codec-only result from being mistaken for a complete venue result |
| `command` and `parameters` | Original arguments, event count, batch size, warmup policy, and latency-sampling policy | Makes the run reproducible and exposes that this harness performs no implicit warmup |
| `counters` | Processed, admitted, decoded, validated, or completed operation counts | Lets a reviewer verify that the run did the intended amount of work |
| `measurements` | Explicitly named values such as `elapsed_ms`, throughput, p99 latency, and `rss_kb` | Keeps units attached to each reported metric |
| `environment` | Package/build profile, target, enabled features, verbose `rustc` version, source revision, kernel, CPU model when available, allowed CPU list, and `Cargo.lock` SHA-256 | Identifies toolchain, binary, dependency, and scheduler context |
| `fixture` | Fixture kind, description, byte length, and SHA-256 | Detects changes to the synthetic wire input or deterministic scenario descriptor |

The writer runs only after the timed loop, so JSON serialization, hashing,
process metadata, and filesystem I/O are excluded from the latency and
throughput measurements. The bundle is evidence about one local invocation,
not a claim that the host had a dedicated core, stable frequency, isolated
NUMA node, or venue certification. `allowed_cpus` records the process mask;
operators who require CPU isolation should apply it externally, for example
with Linux [`taskset`](https://man7.org/linux/man-pages/man1/taskset.1.html),
and retain the resulting bundle with the command record.

The benchmark uses a fixed synthetic input and one latency sample per measured
operation. It does not perform a warmup phase. This is intentional and visible
in `parameters`; it means comparisons should use the same release profile,
event count, compiler, CPU affinity, scheduler conditions, and fixture hash.
The bundle does not include wall-clock timestamps, credentials, endpoints, raw
licensed captures, or private certificates.

The fixture hash is an integrity identifier, not a cryptographic proof of venue
behavior. For production evidence, retain the bundle with the exact fixture or
transcript artifact, a cryptographic hash of any raw capture, and the provider
or venue certification record. [Criterion's analysis model](https://criterion-rs.github.io/book/analysis.html)
uses warmup and repeated samples for statistical microbenchmarks; this harness intentionally
remains a small deterministic command-line measurement tool for protocol
boundaries, so its output should not be compared directly with Criterion
confidence intervals.

## Allocation evidence

Allocation tracking is opt-in because it replaces the benchmark executable's
global allocator with a wrapper around Rust's `System` allocator. The library
crates do not receive this allocator and do not acquire a new dependency or a
runtime allocation counter. Build the private harness with the
`allocation-metrics` feature and add `--allocations` to a mode:

```bash
cargo run --release -p perf_harness --features allocation-metrics -- \
  cme-profile --events=200000 --allocations \
  --bundle=/tmp/cme-profile-allocations.json
```

The harness first performs its ordinary timed run, then constructs a fresh
workload and replays the same deterministic number of operations with counting
enabled. Engine, adapter, codec, sequencer, and fixture setup occurs before the
counted window. Latency sample storage, process metadata, result maps, JSON
serialization, and file output are outside it. Soak mode replays the same
number of poll calls observed in the timed soak rather than starting a second
wall-clock-duration loop.

The optional stdout fields and version-2 bundle counters are:

| Name | Meaning |
| --- | --- |
| `alloc_calls`, `alloc_bytes` | Successful `alloc` and `alloc_zeroed` calls and their requested bytes |
| `realloc_calls`, `realloc_bytes` | Successful reallocations and requested new sizes |
| `dealloc_calls`, `dealloc_bytes` | Deallocation calls and the original requested sizes |
| `allocation_failures` | Failed allocation or reallocation requests observed during the count pass |
| `allocation_pass_operations` | Replayed events, packets, messages, or poll calls used as the denominator |
| `allocation_calls_per_<operation>` | Combined successful allocation and reallocation calls per operation |
| `allocated_bytes_per_<operation>` | Combined requested allocation and reallocation bytes per operation |

The allocator wrapper counts process-wide allocator calls during the measurement
window, including any worker-thread allocations if a future harness workload
uses worker threads. Current modes execute their measured workload
synchronously. Counts are observations for this compiler, target, build, and
input, not a stable contract: Rust's [`GlobalAlloc` documentation](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
notes that optimization can remove or move allocations, so source-level
allocation expressions do not guarantee allocator calls. The wrapper observes
requests routed through Rust's global allocator; it cannot count allocations
that a library or runtime performs directly through a platform allocator or
`System` without using that global path.

The counter increments are excluded from the timed workload, but the
feature-enabled binary still uses a wrapper that checks whether tracking is
active at each allocator entry. Do not compare its latency or throughput values
directly with a build that does not enable `allocation-metrics`. For latency
baselines, use the default build; use the allocation-enabled run for allocator
evidence. Both runs should use identical source revision, release settings,
toolchain, fixture, CPU affinity, and operation count. A bundle with allocator
evidence has `schema_version: 2`; ordinary runs retain schema version 1 and the
existing stdout format.

## Soak mode

Runs continuous replay and prints CSV-like per-second telemetry.

```bash
cargo run --release -p perf_harness -- soak --duration=300 --batch=2000
```

Columns:
- second
- processed_total
- poll_p99_us
- rss_kb

Use soak mode to detect memory growth, latency drift, or throughput collapse under long runs.

## Exact CME profile mode

The `cme-profile` mode exercises the pinned channel-310 path directly: it
reuses one caller-owned synthetic UDP packet, admits it through the redundant
feed sequence boundary, decodes the borrowed size-prefixed SBE message, and
validates template 46 against the channel profile. The measured loop does not
allocate packet storage or retain decoded messages. The harness allocates only
the latency sample vector used for the report.

```bash
cargo run --release -p perf_harness -- cme-profile --events=200000
```

The output includes admitted packets, validated messages, elapsed time,
packets per second, p99 packet-path latency, and resident memory. This is
local implementation evidence, not a CME certification result. For a useful
comparison, keep the compiler, CPU affinity, operating-system scheduler,
feature set, event count, and build profile fixed, and record the complete
output with the fixture or transcript summary.

The profile benchmark intentionally excludes socket receive, multicast
membership, kernel scheduling, NIC timestamps, TCP recovery, and book mutation.
Those are deployment-specific dimensions and must be measured by the host
under the exact network and entitlement configuration. CME's official
[AutoCert+ MDP 3.0 documentation](https://www.cmegroup.com/tools-information/webhelp/autocert-mdp3/Content/GettingStarted.html)
defines certification scenarios; the repository benchmark must not be read as
evidence that those scenarios were completed.

## Exact Nasdaq ITCH codec mode

The `nasdaq-itch` mode measures the pinned TotalView-ITCH 5.0 payload decoder
against a fixed Add Order message. It exercises message-type and exact-length
validation, big-endian scalar decoding, six-byte timestamp decoding, and
borrowed ASCII-field views. The message buffer is reused for every iteration;
only the latency sample vector is allocated by the harness.

```bash
cargo run --release -p perf_harness -- nasdaq-itch --events=200000
```

This measures the codec boundary only. It does not include SoupBinTCP framing,
MoldUDP64 packet admission, multicast, TCP/TLS, GLIMPSE recovery, stock-locate
directory mutation, or order-book updates. Those components have different
state and failure contracts and must be benchmarked with their own exact
fixtures. Nasdaq's [TotalView-ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification.pdf)
is the authority for the wire layouts; a local throughput result is not Nasdaq
certification or a production latency guarantee.
