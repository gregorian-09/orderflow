//! Runs reproducible end-to-end adapter and runtime performance workloads.
//!
//! The command-line harness constructs fixed CME and Nasdaq profiles, processes deterministic event
//! counts, measures latency/throughput and optional allocation activity, and writes a versioned
//! evidence bundle with environment and source identity. Its results are local baselines;
//! deployment SLAs and vendor certification are separate acceptance decisions.
//!
//! Key declarations and helpers are `allocation_metrics`, `profile_paths`, `BUNDLE_SCHEMA_VERSION`,
//! `ALLOCATION_BUNDLE_SCHEMA_VERSION`, `BenchmarkBundle`, plus related private support code. The
//! file is grouped under `examples/perf_harness/src` beside `allocation_metrics`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

mod allocation_metrics;
mod profile_paths;

use allocation_metrics::AllocationCounts;
use of_adapters::itch::{ItchMessage, NasdaqItch5Codec};
use of_adapters::{
    AdapterHealth, AdapterResult, CmeMdpChannel310BookProfile, CmeMdpChannelSequencer, CmeMdpFeed,
    MarketDataAdapter, RawEvent, SubscribeReq, CME_MDP_CHANNEL_310_SCHEMA_VERSION,
    CME_MDP_CORE_SCHEMA_ID, CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID,
};
use of_core::{DataQualityFlags, Side, SymbolId, TradePrint};
use of_runtime::{Engine, EngineConfig};
use of_signals::DeltaMomentumSignal;
use serde::Serialize;
use sha2::{Digest, Sha256};

const BUNDLE_SCHEMA_VERSION: u32 = 1;
const ALLOCATION_BUNDLE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Serialize)]
struct BenchmarkBundle {
    schema_version: u32,
    mode: String,
    profile: Option<String>,
    command: Vec<String>,
    parameters: BTreeMap<String, String>,
    counters: BTreeMap<String, u64>,
    measurements: BTreeMap<String, f64>,
    environment: BenchmarkEnvironment,
    fixture: BenchmarkFixture,
}

#[derive(Debug, Serialize)]
struct BenchmarkEnvironment {
    package_version: &'static str,
    build_profile: &'static str,
    target_os: &'static str,
    target_arch: &'static str,
    enabled_features: Vec<String>,
    rustc_verbose: Option<String>,
    source_revision: Option<String>,
    kernel: Option<String>,
    cpu_model: Option<String>,
    allowed_cpus: Option<String>,
    cargo_lock_sha256: Option<String>,
}

#[derive(Debug, Serialize)]
struct BenchmarkFixture {
    kind: String,
    description: String,
    byte_length: usize,
    sha256: String,
}

#[derive(Debug)]
struct ReplayAdapter {
    connected: bool,
    events: VecDeque<RawEvent>,
}

impl ReplayAdapter {
    fn with_trade_events(symbol: SymbolId, count: usize) -> Self {
        let mut events = VecDeque::with_capacity(count);
        for i in 0..count {
            events.push_back(RawEvent::Trade(TradePrint {
                symbol: symbol.clone(),
                price: 500_000 + (i % 8) as i64,
                size: 1 + (i % 5) as i64,
                aggressor_side: if i % 2 == 0 { Side::Ask } else { Side::Bid },
                sequence: i as u64 + 1,
                ts_exchange_ns: i as u64,
                ts_recv_ns: i as u64,
            }));
        }
        Self {
            connected: false,
            events,
        }
    }
}

impl MarketDataAdapter for ReplayAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        self.connected = true;
        Ok(())
    }

    fn subscribe(&mut self, _req: SubscribeReq) -> AdapterResult<()> {
        Ok(())
    }

    fn unsubscribe(&mut self, _symbol: SymbolId) -> AdapterResult<()> {
        Ok(())
    }

    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        if !self.connected {
            return Err(of_adapters::AdapterError::Disconnected);
        }
        if let Some(ev) = self.events.pop_front() {
            out.push(ev);
            Ok(1)
        } else {
            Ok(0)
        }
    }

    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: self.connected,
            degraded: false,
            last_error: None,
            protocol_info: Some("replay_adapter".to_string()),
        }
    }
}

fn parse_arg_usize(name: &str, default: usize) -> usize {
    let key = format!("--{name}=");
    std::env::args()
        .find_map(|a| a.strip_prefix(&key).map(str::to_string))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(default)
}

fn parse_arg_u64(name: &str, default: u64) -> u64 {
    let key = format!("--{name}=");
    std::env::args()
        .find_map(|a| a.strip_prefix(&key).map(str::to_string))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(default)
}

fn parse_arg_string(name: &str) -> Option<String> {
    let key = format!("--{name}=");
    std::env::args().find_map(|arg| arg.strip_prefix(&key).map(str::to_owned))
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn proc_value(prefix: &str) -> Option<String> {
    let contents = std::fs::read_to_string("/proc/self/status").ok()?;
    contents.lines().find_map(|line| {
        line.strip_prefix(prefix)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

fn cpu_model() -> Option<String> {
    let contents = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    contents.lines().find_map(|line| {
        line.strip_prefix("model name:")
            .or_else(|| line.strip_prefix("Hardware:"))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn file_sha256(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|bytes| sha256_hex(&bytes))
}

fn benchmark_environment() -> BenchmarkEnvironment {
    let mut enabled_features = vec!["of_adapters/nasdaq_itch".to_owned()];
    if cfg!(feature = "allocation-metrics") {
        enabled_features.push("perf_harness/allocation-metrics".to_owned());
    }
    BenchmarkEnvironment {
        package_version: env!("CARGO_PKG_VERSION"),
        build_profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        target_os: std::env::consts::OS,
        target_arch: std::env::consts::ARCH,
        enabled_features,
        rustc_verbose: command_output("rustc", &["-Vv"]),
        source_revision: command_output("git", &["rev-parse", "HEAD"]),
        kernel: command_output("uname", &["-srvm"]),
        cpu_model: cpu_model(),
        allowed_cpus: proc_value("Cpus_allowed_list:"),
        cargo_lock_sha256: file_sha256(Path::new("Cargo.lock")),
    }
}

fn descriptor_fixture(description: String) -> BenchmarkFixture {
    let byte_length = description.len();
    let sha256 = sha256_hex(description.as_bytes());
    BenchmarkFixture {
        kind: "synthetic_descriptor".to_owned(),
        description,
        byte_length,
        sha256,
    }
}

fn wire_fixture(description: String, bytes: &[u8]) -> BenchmarkFixture {
    BenchmarkFixture {
        kind: "synthetic_wire_fixture".to_owned(),
        description,
        byte_length: bytes.len(),
        sha256: sha256_hex(bytes),
    }
}

fn write_bundle_if_requested<F>(path: Option<&str>, build: F)
where
    F: FnOnce() -> BenchmarkBundle,
{
    let Some(path) = path else {
        return;
    };
    let bundle = build();

    let result = serde_json::to_vec_pretty(&bundle)
        .map_err(|error| error.to_string())
        .and_then(|mut bytes| {
            bytes.push(b'\n');
            std::fs::write(path, bytes).map_err(|error| error.to_string())
        });
    match result {
        Ok(()) => println!("bundle_path={path}"),
        Err(error) => {
            eprintln!("failed to write benchmark bundle {path}: {error}");
            std::process::exit(1);
        }
    }
}

fn bundle(
    mode: &str,
    profile: Option<&str>,
    parameters: BTreeMap<String, String>,
    counters: BTreeMap<String, u64>,
    measurements: BTreeMap<String, f64>,
    fixture: BenchmarkFixture,
) -> BenchmarkBundle {
    BenchmarkBundle {
        schema_version: if counters.contains_key("allocation_pass_operations") {
            ALLOCATION_BUNDLE_SCHEMA_VERSION
        } else {
            BUNDLE_SCHEMA_VERSION
        },
        mode: mode.to_owned(),
        profile: profile.map(str::to_owned),
        command: std::env::args().collect(),
        parameters,
        counters,
        measurements,
        environment: benchmark_environment(),
        fixture,
    }
}

fn add_allocation_report(
    report: Option<AllocationCounts>,
    operations: usize,
    operation_unit: &str,
    counters: &mut BTreeMap<String, u64>,
    measurements: &mut BTreeMap<String, f64>,
) {
    let Some(report) = report else {
        return;
    };

    let allocation_calls = report.total_allocation_calls();
    let allocated_bytes = report.total_allocated_bytes();
    counters.insert("allocation_pass_operations".to_owned(), operations as u64);
    counters.insert("alloc_calls".to_owned(), report.alloc_calls);
    counters.insert("alloc_bytes".to_owned(), report.alloc_bytes);
    counters.insert("realloc_calls".to_owned(), report.realloc_calls);
    counters.insert("realloc_bytes".to_owned(), report.realloc_bytes);
    counters.insert("dealloc_calls".to_owned(), report.dealloc_calls);
    counters.insert("dealloc_bytes".to_owned(), report.dealloc_bytes);
    counters.insert("allocation_failures".to_owned(), report.allocation_failures);

    let divisor = operations.max(1) as f64;
    let calls_per_operation = allocation_calls as f64 / divisor;
    let bytes_per_operation = allocated_bytes as f64 / divisor;
    measurements.insert(
        format!("allocation_calls_per_{operation_unit}"),
        calls_per_operation,
    );
    measurements.insert(
        format!("allocated_bytes_per_{operation_unit}"),
        bytes_per_operation,
    );

    println!("allocation_pass_operations={operations}");
    println!("alloc_calls={}", report.alloc_calls);
    println!("alloc_bytes={}", report.alloc_bytes);
    println!("realloc_calls={}", report.realloc_calls);
    println!("realloc_bytes={}", report.realloc_bytes);
    println!("dealloc_calls={}", report.dealloc_calls);
    println!("dealloc_bytes={}", report.dealloc_bytes);
    println!("allocation_failures={}", report.allocation_failures);
    println!("allocation_calls_per_{operation_unit}={calls_per_operation:.6}");
    println!("allocated_bytes_per_{operation_unit}={bytes_per_operation:.6}");
}

fn allocation_parameters(
    mut parameters: BTreeMap<String, String>,
    enabled: bool,
) -> BTreeMap<String, String> {
    if enabled {
        parameters.insert(
            "allocation_measurement".to_owned(),
            "separate deterministic replay; process-wide System allocator wrapper".to_owned(),
        );
    }
    parameters
}

fn benchmark_engine(events: usize) -> Engine<ReplayAdapter, DeltaMomentumSignal> {
    let symbol = SymbolId {
        venue: "CME".to_string(),
        symbol: "ESM6".to_string(),
    };
    let adapter = ReplayAdapter::with_trade_events(symbol.clone(), events);
    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::new(100),
    );
    engine.start().expect("engine start");
    engine.subscribe(symbol, 10).expect("subscribe");
    engine
}

fn poll_engine_events(
    engine: &mut Engine<ReplayAdapter, DeltaMomentumSignal>,
    target_events: usize,
) -> usize {
    let mut processed = 0;
    while processed < target_events {
        let count = engine
            .poll_once(DataQualityFlags::NONE)
            .expect("poll_once should succeed");
        processed += count;
        if count == 0 {
            break;
        }
    }
    processed
}

fn one_parameter(name: &str, value: impl ToString) -> BTreeMap<String, String> {
    let mut parameters = BTreeMap::new();
    parameters.insert(name.to_owned(), value.to_string());
    parameters
}

fn fixed_sample_parameters(
    name: &str,
    value: impl ToString,
    latency_sample: &str,
) -> BTreeMap<String, String> {
    let mut parameters = one_parameter(name, value);
    parameters.insert("warmup".to_owned(), "none".to_owned());
    parameters.insert("latency_sample".to_owned(), latency_sample.to_owned());
    parameters
}

fn parse_mode() -> String {
    std::env::args()
        .nth(1)
        .unwrap_or_else(|| "benchmark".to_string())
}

fn p99_ns(mut v: Vec<u128>) -> u128 {
    if v.is_empty() {
        return 0;
    }
    v.sort_unstable();
    let idx = ((v.len() as f64) * 0.99).floor() as usize;
    v[idx.min(v.len() - 1)]
}

fn current_rss_kb() -> u64 {
    let Ok(s) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest
                .split_whitespace()
                .next()
                .and_then(|x| x.parse::<u64>().ok())
                .unwrap_or(0);
        }
    }
    0
}

fn run_benchmark(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    let mut engine = benchmark_engine(events);
    let start = Instant::now();
    let mut latencies = Vec::with_capacity(events);
    let mut processed = 0usize;

    while processed < events {
        let t0 = Instant::now();
        let n = engine
            .poll_once(DataQualityFlags::NONE)
            .expect("poll_once should succeed");
        latencies.push(t0.elapsed().as_nanos());
        processed += n;
        if n == 0 {
            break;
        }
    }

    let elapsed = start.elapsed();
    let eps = if elapsed.as_secs_f64() > 0.0 {
        (processed as f64) / elapsed.as_secs_f64()
    } else {
        0.0
    };
    let p99_us = p99_ns(latencies) as f64 / 1_000.0;
    let rss_kb = current_rss_kb();
    let allocation_pass = if measure_allocations {
        let mut allocation_engine = benchmark_engine(events);
        allocation_metrics::measure_if_requested(true, || {
            poll_engine_events(&mut allocation_engine, events)
        })
    } else {
        None
    };
    let allocation_operations = allocation_pass.as_ref().map_or(0, |(count, _)| *count);
    let allocation_report = allocation_pass.map(|(allocation_events, counts)| {
        assert_eq!(
            allocation_events, processed,
            "allocation pass must replay the same processed event count"
        );
        counts
    });

    println!("mode=benchmark");
    println!("events={}", processed);
    println!("elapsed_ms={:.3}", elapsed.as_secs_f64() * 1_000.0);
    println!("events_per_sec={:.0}", eps);
    println!("poll_p99_us={p99_us:.3}");
    println!("rss_kb={rss_kb}");

    let mut counters = BTreeMap::new();
    counters.insert("events".to_owned(), processed as u64);
    let mut measurements = BTreeMap::new();
    measurements.insert("elapsed_ms".to_owned(), elapsed.as_secs_f64() * 1_000.0);
    measurements.insert("events_per_sec".to_owned(), eps);
    measurements.insert("poll_p99_us".to_owned(), p99_us);
    measurements.insert("rss_kb".to_owned(), rss_kb as f64);
    add_allocation_report(
        allocation_report,
        allocation_operations,
        "event",
        &mut counters,
        &mut measurements,
    );
    write_bundle_if_requested(bundle_path, || {
        bundle(
            "benchmark",
            None,
            allocation_parameters(
                fixed_sample_parameters("events", events, "one sample per processed event"),
                measure_allocations,
            ),
            counters,
            measurements,
            descriptor_fixture(format!(
                "orderflow-perf-harness|benchmark|v1|events={events}"
            )),
        )
    });
}

fn run_soak(
    duration_secs: u64,
    batch: usize,
    bundle_path: Option<&str>,
    measure_allocations: bool,
) {
    let total_events = (duration_secs as usize) * batch * 10;
    let mut engine = benchmark_engine(total_events);

    println!("mode=soak duration_secs={} batch={}", duration_secs, batch);
    println!("sec,processed_total,poll_p99_us,rss_kb");

    let started = Instant::now();
    let mut since_last = Instant::now();
    let mut sec_lat = Vec::new();
    let mut processed_total = 0usize;
    let mut poll_calls = 0usize;
    let mut last_p99_us = 0.0;

    while started.elapsed() < Duration::from_secs(duration_secs) {
        for _ in 0..batch {
            let t0 = Instant::now();
            let n = engine
                .poll_once(DataQualityFlags::NONE)
                .expect("poll_once should succeed");
            poll_calls += 1;
            sec_lat.push(t0.elapsed().as_nanos());
            processed_total += n;
        }

        if since_last.elapsed() >= Duration::from_secs(1) {
            let sec = started.elapsed().as_secs();
            let p99 = p99_ns(std::mem::take(&mut sec_lat));
            last_p99_us = p99 as f64 / 1_000.0;
            println!(
                "{},{},{:.3},{}",
                sec,
                processed_total,
                last_p99_us,
                current_rss_kb()
            );
            since_last = Instant::now();
        }
    }

    println!("soak_done processed_total={}", processed_total);
    let elapsed = started.elapsed();
    let rss_kb = current_rss_kb();
    let allocation_pass = if measure_allocations {
        let mut allocation_engine = benchmark_engine(total_events);
        allocation_metrics::measure_if_requested(true, || {
            let mut allocation_processed = 0usize;
            for _ in 0..poll_calls {
                allocation_processed += allocation_engine
                    .poll_once(DataQualityFlags::NONE)
                    .expect("allocation replay poll_once should succeed");
            }
            (poll_calls, allocation_processed)
        })
    } else {
        None
    };
    let allocation_operations = allocation_pass
        .as_ref()
        .map_or(0, |((poll_count, _), _)| *poll_count);
    let allocation_report =
        allocation_pass.map(|((allocation_polls, allocation_events), counts)| {
            assert_eq!(
                allocation_polls, poll_calls,
                "allocation pass must replay the same poll count"
            );
            assert_eq!(
                allocation_events, processed_total,
                "allocation pass must process the same event count"
            );
            counts
        });
    let mut counters = BTreeMap::new();
    counters.insert("processed_total".to_owned(), processed_total as u64);
    counters.insert("poll_calls".to_owned(), poll_calls as u64);
    let mut measurements = BTreeMap::new();
    measurements.insert("elapsed_ms".to_owned(), elapsed.as_secs_f64() * 1_000.0);
    measurements.insert("last_poll_p99_us".to_owned(), last_p99_us);
    measurements.insert("rss_kb".to_owned(), rss_kb as f64);
    add_allocation_report(
        allocation_report,
        allocation_operations,
        "poll",
        &mut counters,
        &mut measurements,
    );
    write_bundle_if_requested(bundle_path, || {
        bundle(
            "soak",
            None,
            {
                let mut parameters = BTreeMap::new();
                parameters.insert("duration_secs".to_owned(), duration_secs.to_string());
                parameters.insert("batch".to_owned(), batch.to_string());
                parameters.insert("warmup".to_owned(), "none".to_owned());
                parameters.insert(
                    "latency_sample".to_owned(),
                    "one sample per poll in each one-second window".to_owned(),
                );
                allocation_parameters(parameters, measure_allocations)
            },
            counters,
            measurements,
            descriptor_fixture(format!(
                "orderflow-perf-harness|soak|v1|duration_secs={duration_secs}|batch={batch}"
            )),
        )
    });
}

fn cme_packet(sequence: u32) -> [u8; 30] {
    let mut packet = [0_u8; 30];
    packet[..4].copy_from_slice(&sequence.to_le_bytes());
    packet[4..12].copy_from_slice(&1_000_u64.to_le_bytes());
    packet[12..14].copy_from_slice(&16_u16.to_le_bytes());
    packet[14..16].copy_from_slice(&8_u16.to_le_bytes());
    packet[16..18].copy_from_slice(&CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID.to_le_bytes());
    packet[18..20].copy_from_slice(&CME_MDP_CORE_SCHEMA_ID.to_le_bytes());
    packet[20..22].copy_from_slice(&CME_MDP_CHANNEL_310_SCHEMA_VERSION.to_le_bytes());
    packet[22..30].fill(0);
    packet
}

fn run_cme_profile_benchmark(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    let mut channel = CmeMdpChannelSequencer::new();
    let profile = CmeMdpChannel310BookProfile::new();
    let mut packet = cme_packet(1);
    let mut latencies = Vec::with_capacity(events);
    let started = Instant::now();
    let mut admitted = 0usize;
    let mut validated = 0usize;

    for sequence in 1..=events as u32 {
        packet[..4].copy_from_slice(&sequence.to_le_bytes());
        let started_packet = Instant::now();
        let admission = channel
            .admit_bytes(CmeMdpFeed::A, &packet)
            .expect("synthetic CME packet must decode");
        if let Some(admitted_packet) = admission.packet() {
            admitted += 1;
            for message in admitted_packet.messages() {
                let message = message.expect("synthetic SBE message must decode");
                profile
                    .validate_message(message, 8)
                    .expect("synthetic template must satisfy the pinned profile");
                validated += 1;
            }
        }
        latencies.push(started_packet.elapsed().as_nanos());
    }

    let elapsed = started.elapsed();
    let packets_per_sec = if elapsed.as_secs_f64() > 0.0 {
        (events as f64) / elapsed.as_secs_f64()
    } else {
        0.0
    };
    let p99_us = p99_ns(latencies) as f64 / 1_000.0;
    let rss_kb = current_rss_kb();
    let allocation_pass = if measure_allocations {
        let mut allocation_channel = CmeMdpChannelSequencer::new();
        let mut allocation_packet = cme_packet(1);
        allocation_metrics::measure_if_requested(true, || {
            let mut allocation_admitted = 0usize;
            let mut allocation_validated = 0usize;
            for sequence in 1..=events as u32 {
                allocation_packet[..4].copy_from_slice(&sequence.to_le_bytes());
                let admission = allocation_channel
                    .admit_bytes(CmeMdpFeed::A, &allocation_packet)
                    .expect("synthetic CME packet must decode");
                if let Some(admitted_packet) = admission.packet() {
                    allocation_admitted += 1;
                    for message in admitted_packet.messages() {
                        profile
                            .validate_message(
                                message.expect("synthetic SBE message must decode"),
                                8,
                            )
                            .expect("synthetic template must satisfy the pinned profile");
                        allocation_validated += 1;
                    }
                }
            }
            (allocation_admitted, allocation_validated)
        })
    } else {
        None
    };
    let allocation_operations = allocation_pass.as_ref().map_or(0, |_| events);
    let allocation_report =
        allocation_pass.map(|((allocation_admitted, allocation_validated), counts)| {
            assert_eq!(
                allocation_admitted, admitted,
                "allocation pass must admit the same packet count"
            );
            assert_eq!(
                allocation_validated, validated,
                "allocation pass must validate the same message count"
            );
            counts
        });

    println!("mode=cme-profile");
    println!("profile=cme-mdp3-channel310-mbp-template46");
    println!("events={events}");
    println!("admitted_packets={admitted}");
    println!("validated_messages={validated}");
    println!("elapsed_ms={:.3}", elapsed.as_secs_f64() * 1_000.0);
    println!("packets_per_sec={packets_per_sec:.0}");
    println!("packet_p99_us={p99_us:.3}");
    println!("rss_kb={rss_kb}");

    let mut counters = BTreeMap::new();
    counters.insert("events".to_owned(), events as u64);
    counters.insert("admitted_packets".to_owned(), admitted as u64);
    counters.insert("validated_messages".to_owned(), validated as u64);
    let mut measurements = BTreeMap::new();
    measurements.insert("elapsed_ms".to_owned(), elapsed.as_secs_f64() * 1_000.0);
    measurements.insert("packets_per_sec".to_owned(), packets_per_sec);
    measurements.insert("packet_p99_us".to_owned(), p99_us);
    measurements.insert("rss_kb".to_owned(), rss_kb as f64);
    add_allocation_report(
        allocation_report,
        allocation_operations,
        "packet",
        &mut counters,
        &mut measurements,
    );
    write_bundle_if_requested(bundle_path, || {
        bundle(
            "cme-profile",
            Some("cme-mdp3-channel310-mbp-template46"),
            allocation_parameters(
                fixed_sample_parameters("events", events, "one sample per packet"),
                measure_allocations,
            ),
            counters,
            measurements,
            wire_fixture(
                "CME MDP 3.0 channel-310 template-46 synthetic packet".to_owned(),
                &cme_packet(1),
            ),
        )
    });
}

fn nasdaq_add_order() -> [u8; 36] {
    let mut message = [0_u8; 36];
    message[0] = b'A';
    message[1..3].copy_from_slice(&7_u16.to_be_bytes());
    message[3..5].copy_from_slice(&8_u16.to_be_bytes());
    message[5..11].copy_from_slice(&[0, 0, 0, 1, 2, 3]);
    message[11..19].copy_from_slice(&42_u64.to_be_bytes());
    message[19] = b'B';
    message[20..24].copy_from_slice(&100_u32.to_be_bytes());
    message[24..32].copy_from_slice(b"AAPL    ");
    message[32..36].copy_from_slice(&1_234_500_u32.to_be_bytes());
    message
}

fn run_nasdaq_itch_benchmark(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    let codec = NasdaqItch5Codec::new();
    let message = nasdaq_add_order();
    let mut latencies = Vec::with_capacity(events);
    let started = Instant::now();
    let mut decoded = 0usize;
    let mut add_orders = 0usize;

    for _ in 0..events {
        let started_message = Instant::now();
        let decoded_message = codec
            .decode(&message)
            .expect("synthetic ITCH message must decode");
        if matches!(decoded_message, ItchMessage::AddOrder(_)) {
            add_orders += 1;
        }
        decoded += 1;
        latencies.push(started_message.elapsed().as_nanos());
    }

    let elapsed = started.elapsed();
    let messages_per_sec = if elapsed.as_secs_f64() > 0.0 {
        (decoded as f64) / elapsed.as_secs_f64()
    } else {
        0.0
    };
    let p99_us = p99_ns(latencies) as f64 / 1_000.0;
    let rss_kb = current_rss_kb();
    let allocation_pass = if measure_allocations {
        allocation_metrics::measure_if_requested(true, || {
            let mut allocation_decoded = 0usize;
            for _ in 0..events {
                codec
                    .decode(&message)
                    .expect("synthetic ITCH message must decode");
                allocation_decoded += 1;
            }
            allocation_decoded
        })
    } else {
        None
    };
    let allocation_operations = allocation_pass.as_ref().map_or(0, |(count, _)| *count);
    let allocation_report = allocation_pass.map(|(allocation_decoded, counts)| {
        assert_eq!(
            allocation_decoded, decoded,
            "allocation pass must decode the same message count"
        );
        counts
    });

    println!("mode=nasdaq-itch");
    println!("profile=nasdaq-totalview-itch5-payload");
    println!("events={events}");
    println!("decoded_messages={decoded}");
    println!("add_order_messages={add_orders}");
    println!("elapsed_ms={:.3}", elapsed.as_secs_f64() * 1_000.0);
    println!("messages_per_sec={messages_per_sec:.0}");
    println!("message_p99_us={p99_us:.3}");
    println!("rss_kb={rss_kb}");

    let mut counters = BTreeMap::new();
    counters.insert("events".to_owned(), events as u64);
    counters.insert("decoded_messages".to_owned(), decoded as u64);
    counters.insert("add_order_messages".to_owned(), add_orders as u64);
    let mut measurements = BTreeMap::new();
    measurements.insert("elapsed_ms".to_owned(), elapsed.as_secs_f64() * 1_000.0);
    measurements.insert("messages_per_sec".to_owned(), messages_per_sec);
    measurements.insert("message_p99_us".to_owned(), p99_us);
    measurements.insert("rss_kb".to_owned(), rss_kb as f64);
    add_allocation_report(
        allocation_report,
        allocation_operations,
        "message",
        &mut counters,
        &mut measurements,
    );
    write_bundle_if_requested(bundle_path, || {
        bundle(
            "nasdaq-itch",
            Some("nasdaq-totalview-itch5-payload"),
            allocation_parameters(
                fixed_sample_parameters("events", events, "one sample per message"),
                measure_allocations,
            ),
            counters,
            measurements,
            wire_fixture(
                "Nasdaq TotalView-ITCH 5.0 synthetic Add Order message".to_owned(),
                &message,
            ),
        )
    });
}

fn main() {
    let mode = parse_mode();
    let bundle_path = parse_arg_string("bundle");
    let measure_allocations = std::env::args().any(|arg| arg == "--allocations");
    if measure_allocations && !cfg!(feature = "allocation-metrics") {
        eprintln!(
            "allocation metrics require: cargo run --release -p perf_harness \
             --features allocation-metrics -- {mode} --allocations"
        );
        std::process::exit(2);
    }
    match mode.as_str() {
        "benchmark" => run_benchmark(
            parse_arg_usize("events", 200_000),
            bundle_path.as_deref(),
            measure_allocations,
        ),
        "cme-profile" => run_cme_profile_benchmark(
            parse_arg_usize("events", 200_000),
            bundle_path.as_deref(),
            measure_allocations,
        ),
        "nasdaq-itch" => run_nasdaq_itch_benchmark(
            parse_arg_usize("events", 200_000),
            bundle_path.as_deref(),
            measure_allocations,
        ),
        "cme-runtime" => profile_paths::run_cme(
            parse_arg_usize("events", 200_000),
            bundle_path.as_deref(),
            measure_allocations,
        ),
        "nasdaq-runtime" => profile_paths::run_nasdaq(
            parse_arg_usize("events", 20_000),
            bundle_path.as_deref(),
            measure_allocations,
        ),
        "soak" => run_soak(
            parse_arg_u64("duration", 30),
            parse_arg_usize("batch", 2000),
            bundle_path.as_deref(),
            measure_allocations,
        ),
        _ => {
            eprintln!("usage:");
            eprintln!("  perf_harness benchmark --events=200000");
            eprintln!("  perf_harness cme-profile --events=200000");
            eprintln!("  perf_harness nasdaq-itch --events=200000");
            eprintln!("  perf_harness cme-runtime --events=200000");
            eprintln!("  perf_harness nasdaq-runtime --events=20000");
            eprintln!("  perf_harness soak --duration=30 --batch=2000");
            eprintln!("  append --bundle=/path/to/result.json to any mode");
            eprintln!("  build with --features allocation-metrics to use --allocations");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_fixture_hash_is_stable() {
        let left = descriptor_fixture("synthetic-profile|v1|events=10".to_owned());
        let right = descriptor_fixture("synthetic-profile|v1|events=10".to_owned());

        assert_eq!(left.kind, "synthetic_descriptor");
        assert_eq!(left.byte_length, right.byte_length);
        assert_eq!(left.sha256, right.sha256);
    }

    #[test]
    fn bundle_serialization_preserves_explicit_sections() {
        let mut counters = BTreeMap::new();
        counters.insert("events".to_owned(), 10);
        let mut measurements = BTreeMap::new();
        measurements.insert("elapsed_ms".to_owned(), 1.25);
        let serialized = serde_json::to_value(bundle(
            "test",
            Some("synthetic-profile"),
            fixed_sample_parameters("events", 10, "one sample per event"),
            counters,
            measurements,
            descriptor_fixture("synthetic-profile|v1|events=10".to_owned()),
        ))
        .expect("benchmark bundle must serialize");

        assert_eq!(serialized["schema_version"], 1);
        assert_eq!(serialized["mode"], "test");
        assert_eq!(serialized["profile"], "synthetic-profile");
        assert_eq!(serialized["parameters"]["warmup"], "none");
        assert_eq!(serialized["counters"]["events"], 10);
        assert_eq!(serialized["measurements"]["elapsed_ms"], 1.25);
        assert_eq!(serialized["fixture"]["kind"], "synthetic_descriptor");
    }

    #[test]
    fn allocation_bundle_uses_version_two_and_reports_per_operation_counts() {
        let mut counters = BTreeMap::new();
        let mut measurements = BTreeMap::new();
        add_allocation_report(
            Some(AllocationCounts {
                alloc_calls: 3,
                alloc_bytes: 48,
                realloc_calls: 1,
                realloc_bytes: 64,
                dealloc_calls: 2,
                dealloc_bytes: 32,
                allocation_failures: 0,
            }),
            4,
            "packet",
            &mut counters,
            &mut measurements,
        );
        let serialized = serde_json::to_value(bundle(
            "test",
            Some("synthetic-profile"),
            allocation_parameters(BTreeMap::new(), true),
            counters,
            measurements,
            descriptor_fixture("synthetic-profile|v1|events=4".to_owned()),
        ))
        .expect("allocation bundle must serialize");

        assert_eq!(serialized["schema_version"], 2);
        assert_eq!(serialized["counters"]["alloc_calls"], 3);
        assert_eq!(serialized["counters"]["realloc_calls"], 1);
        assert_eq!(serialized["counters"]["allocation_pass_operations"], 4);
        assert_eq!(
            serialized["measurements"]["allocation_calls_per_packet"],
            1.0
        );
        assert_eq!(
            serialized["measurements"]["allocated_bytes_per_packet"],
            28.0
        );
        assert_eq!(
            serialized["parameters"]["allocation_measurement"],
            "separate deterministic replay; process-wide System allocator wrapper"
        );
    }

    #[test]
    fn allocation_metrics_are_omitted_when_not_requested() {
        let mut counters = BTreeMap::new();
        let mut measurements = BTreeMap::new();
        add_allocation_report(None, 0, "event", &mut counters, &mut measurements);

        assert!(counters.is_empty());
        assert!(measurements.is_empty());
        assert!(allocation_metrics::measure_if_requested(false, || unreachable!()).is_none());
    }
}
