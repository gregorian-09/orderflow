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
