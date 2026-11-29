//! Full SoupBinTCP/MoldUDP64, ITCH book, normalization, and recovery benchmark.
//!
//! Key declarations and helpers are `nasdaq_fixture`, `NASDAQ_SOUP_PROFILE`, `NASDAQ_MOLD_PROFILE`,
//! `NASDAQ_BASELINE_PACKET`, `run_nasdaq`, plus related private support code. The file is grouped
//! under `examples/perf_harness/src/profile_paths` beside `cme`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use super::super::*;
use of_adapters::{ItchNoAggressor, ItchServiceState};

#[path = "../../../../crates/of_adapters/tests/support/nasdaq_bridge.rs"]
#[allow(dead_code, unexpected_cfgs)]
mod nasdaq_fixture;

const NASDAQ_SOUP_PROFILE: &str = "nasdaq-totalview-itch5-soupbintcp";
const NASDAQ_MOLD_PROFILE: &str = "nasdaq-totalview-itch5-moldupd64";
const NASDAQ_BASELINE_PACKET: u64 = 10;

pub(super) fn run_nasdaq(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    assert!(events > 0 && events <= 1_000_000);
    let (source, mut adapter, mut output, bootstrap_ms) = nasdaq_adapter();
    let snapshot_events = output.len();
    output.clear();
    let mut latencies = Vec::with_capacity(events);
    let started = Instant::now();
    let mut canonical_events = 0usize;

    for offset in 1..=events {
        let sequence = NASDAQ_BASELINE_PACKET + 1 + (offset as u64 - 1) * 2;
        let packet_started = Instant::now();
        send_nasdaq_pair(&source, &adapter, sequence);
        poll_nasdaq_sequence(&mut adapter, &mut output, sequence + 1);
        latencies.push(packet_started.elapsed().as_nanos());
        canonical_events += output.len();
        output.clear();
    }

    let elapsed = started.elapsed();
    let recovery_ms = measure_nasdaq_retransmission(&source, &mut adapter, &mut output);
    let (burst_packets, burst_events, burst_ms) =
        measure_nasdaq_burst(&source, &mut adapter, &mut output);
    let p99_us = p99_ns(latencies) as f64 / 1_000.0;
    let rss_kb = current_rss_kb();

    let allocation_pass = if measure_allocations {
        let (allocation_source, mut allocation_adapter, mut allocation_output, _) =
            nasdaq_adapter();
        allocation_output.clear();
        allocation_metrics::measure_if_requested(true, || {
            let mut applied = 0usize;
            for offset in 1..=events {
                let sequence = NASDAQ_BASELINE_PACKET + 1 + (offset as u64 - 1) * 2;
                send_nasdaq_pair(&allocation_source, &allocation_adapter, sequence);
                poll_nasdaq_sequence(
                    &mut allocation_adapter,
                    &mut allocation_output,
                    sequence + 1,
                );
                applied += allocation_output.len();
                allocation_output.clear();
            }
            applied
        })
    } else {
        None
    };
    if let Some((allocation_events, _)) = &allocation_pass {
        assert_eq!(*allocation_events, canonical_events);
    }

    let mut counters = BTreeMap::new();
    counters.insert("packets".to_owned(), events as u64);
    counters.insert("canonical_events".to_owned(), canonical_events as u64);
    counters.insert("snapshot_bootstraps".to_owned(), 1);
    counters.insert("snapshot_messages".to_owned(), 8);
    counters.insert(
        "snapshot_canonical_events".to_owned(),
        snapshot_events as u64,
    );
    counters.insert("successful_retransmission_recoveries".to_owned(), 1);
    counters.insert("burst_packets".to_owned(), burst_packets as u64);
    counters.insert("burst_events".to_owned(), burst_events as u64);
    let mut measurements = BTreeMap::new();
    measurements.insert("elapsed_ms".to_owned(), elapsed.as_secs_f64() * 1_000.0);
    measurements.insert(
        "packets_per_sec".to_owned(),
        events as f64 / elapsed.as_secs_f64(),
    );
    measurements.insert("packet_p99_us".to_owned(), p99_us);
    measurements.insert("snapshot_bootstrap_ms".to_owned(), bootstrap_ms);
    measurements.insert("retransmission_recovery_ms".to_owned(), recovery_ms);
    measurements.insert("burst_drain_ms".to_owned(), burst_ms);
    measurements.insert("rss_kb".to_owned(), rss_kb as f64);
    add_allocation_report(
        allocation_pass.map(|(_, counts)| counts),
        events,
        "packet",
        &mut counters,
        &mut measurements,
    );

    println!("mode=nasdaq-runtime");
    println!("profiles={NASDAQ_SOUP_PROFILE},{NASDAQ_MOLD_PROFILE}");
    println!("packets={events}");
    println!("canonical_events={canonical_events}");
    println!("snapshot_messages=8");
    println!("snapshot_canonical_events={snapshot_events}");
    println!("packets_per_sec={:.0}", measurements["packets_per_sec"]);
    println!("packet_p99_us={p99_us:.3}");
    println!("snapshot_bootstrap_ms={bootstrap_ms:.3}");
    println!("retransmission_recovery_ms={recovery_ms:.3}");
    println!("burst_packets={burst_packets}");
    println!("burst_events={burst_events}");
    println!("burst_drain_ms={burst_ms:.3}");
    println!("rss_kb={rss_kb}");
    let fixture_order = 100_000 + NASDAQ_BASELINE_PACKET + 1;
    let fixture_add = nasdaq_add(fixture_order, NASDAQ_BASELINE_PACKET + 1);
    let fixture_delete = nasdaq_delete(fixture_order, NASDAQ_BASELINE_PACKET + 1);
    let fixture_messages = [&fixture_add[..], &fixture_delete[..]];
    let mut fixture = [0_u8; 256];
    let fixture_length = of_adapters::moldupd64::encode_moldupd64_packet(
        nasdaq_fixture::SESSION,
        NASDAQ_BASELINE_PACKET + 1,
        &fixture_messages,
        &mut fixture,
    )
    .expect("synthetic Nasdaq fixture pair must fit");
    write_bundle_if_requested(bundle_path, || {
        bundle(
            "nasdaq-runtime",
            Some("nasdaq-totalview-itch5-soupbintcp+nasdaq-totalview-itch5-moldupd64"),
            allocation_parameters(
                fixed_sample_parameters(
                    "packets",
                    events,
                    "one sample per loopback packet round trip",
                ),
                measure_allocations,
            ),
            counters,
            measurements,
            wire_fixture(
                "Synthetic Nasdaq ITCH add/delete pair in a MoldUDP64 packet".to_owned(),
                &fixture[..fixture_length],
            ),
        )
    });
}

fn nasdaq_adapter() -> (
    nasdaq_fixture::Source,
    of_adapters::ItchMarketDataAdapter,
    Vec<RawEvent>,
    f64,
) {
    let snapshot: Vec<Vec<u8>> = (0..8)
        .map(|index| {
            nasdaq_fixture::add(
                NASDAQ_BASELINE_PACKET + index,
                1,
                (b'B', 100, 100_000),
                b"AAPL    ",
                index + 1,
            )
        })
        .collect();
    let started = Instant::now();
    let (source, mut adapter) = nasdaq_fixture::Source::adapter(
        vec![nasdaq_fixture::Reply::Snapshot(
            NASDAQ_BASELINE_PACKET,
            snapshot,
        )],
        nasdaq_fixture::normalization(16, 6, 2),
        ItchNoAggressor,
    );
    use of_adapters::MarketDataAdapter;
    adapter
        .connect()
        .expect("Nasdaq fixture adapter must connect");
    adapter
        .subscribe(SubscribeReq {
            symbol: nasdaq_fixture::symbol(b"AAPL    "),
            depth_levels: 2,
        })
        .expect("Nasdaq fixture subscription must be accepted");
    let mut output = Vec::with_capacity(64);
    nasdaq_fixture::ready(&mut adapter, &mut output, 100);
    let bootstrap_ms = started.elapsed().as_secs_f64() * 1_000.0;
    (source, adapter, output, bootstrap_ms)
}

fn send_nasdaq_pair(
    source: &nasdaq_fixture::Source,
    adapter: &of_adapters::ItchMarketDataAdapter,
    sequence: u64,
) {
    let order = 100_000 + sequence;
    let add = nasdaq_add(order, sequence);
    let delete = nasdaq_delete(order, sequence);
    send_nasdaq_messages(source, adapter, sequence, &[&add, &delete]);
}

fn send_nasdaq_messages(
    source: &nasdaq_fixture::Source,
    adapter: &of_adapters::ItchMarketDataAdapter,
    sequence: u64,
    messages: &[&[u8]],
) {
    let mut packet = [0_u8; 8192];
    let length = of_adapters::moldupd64::encode_moldupd64_packet(
        nasdaq_fixture::SESSION,
        sequence,
        messages,
        &mut packet,
    )
    .expect("synthetic Nasdaq pair must fit a MoldUDP64 packet");
    source
        .live
        .send_to(&packet[..length], adapter.live_address().unwrap())
        .expect("loopback live datagram must send");
}

fn poll_nasdaq_sequence(
    adapter: &mut of_adapters::ItchMarketDataAdapter,
    output: &mut Vec<RawEvent>,
    sequence: u64,
) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        adapter
            .poll_at(output, sequence.saturating_mul(1_000))
            .expect("synthetic Nasdaq packet must decode and normalize");
        if adapter
            .service_status()
            .and_then(|status| status.last_sequence)
            .is_some_and(|last| last >= sequence)
        {
            return;
        }
        assert!(Instant::now() < deadline, "Nasdaq packet was not accepted");
        std::thread::yield_now();
    }
}

fn measure_nasdaq_retransmission(
    source: &nasdaq_fixture::Source,
    adapter: &mut of_adapters::ItchMarketDataAdapter,
    output: &mut Vec<RawEvent>,
) -> f64 {
    let status = adapter.service_status().expect("service is connected");
    let last = status.last_sequence.expect("snapshot establishes sequence");
    let missing = last + 1;
    let target = last + 2;
    output.clear();
    let started = Instant::now();
    let gap_order = 100_000 + missing;
    let retained_order = 100_000 + target + 1;
    let gap_delete = nasdaq_delete(gap_order, missing);
    let retained_add = nasdaq_add(retained_order, target + 1);
    let retained_delete = nasdaq_delete(retained_order, target + 1);
    send_nasdaq_messages(
        source,
        adapter,
        target,
        &[&gap_delete, &retained_add, &retained_delete],
    );

    let deadline = started + Duration::from_secs(3);
    let mut request = [0_u8; 64];
    loop {
        adapter
            .poll_at(output, target.saturating_mul(1_000))
            .expect("gap packet should enter bounded retransmission recovery");
        match source.recovery.recv_from(&mut request) {
            Ok((20, _)) => {
                assert_eq!(
                    u64::from_be_bytes(request[10..18].try_into().unwrap()),
                    missing
                );
                assert_eq!(u16::from_be_bytes(request[18..20].try_into().unwrap()), 1);
                break;
            }
            Ok((length, _)) => panic!("unexpected recovery request length {length}"),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("recovery request read failed: {error}"),
        }
        assert!(
            Instant::now() < deadline,
            "Nasdaq recovery request timed out"
        );
        std::thread::yield_now();
    }

    let recovery_address = adapter.recovery_address().unwrap();
    let recovery_add = nasdaq_add(gap_order, missing);
    let messages = [&recovery_add[..]];
    let mut packet = [0_u8; 256];
    let length = of_adapters::moldupd64::encode_moldupd64_packet(
        nasdaq_fixture::SESSION,
        missing,
        &messages,
        &mut packet,
    )
    .expect("retransmission fixture must fit");
    source
        .recovery
        .send_to(&packet[..length], recovery_address)
        .expect("loopback retransmission must send");

    loop {
        adapter
            .poll_at(output, target.saturating_mul(1_000))
            .expect("retransmission and retained tail must replay atomically");
        if adapter.service_status().is_some_and(|status| {
            status.state == ItchServiceState::Live && status.last_sequence == Some(target + 2)
        }) {
            return started.elapsed().as_secs_f64() * 1_000.0;
        }
        assert!(
            Instant::now() < deadline,
            "Nasdaq retransmission replay timed out"
        );
        std::thread::yield_now();
    }
}

fn measure_nasdaq_burst(
    source: &nasdaq_fixture::Source,
    adapter: &mut of_adapters::ItchMarketDataAdapter,
    output: &mut Vec<RawEvent>,
) -> (usize, usize, f64) {
    const BURST_PACKETS: usize = 8;
    let last = adapter
        .service_status()
        .and_then(|status| status.last_sequence)
        .expect("recovered service has an accepted sequence");
    let first = last + 1;
    let final_sequence = first + (BURST_PACKETS as u64 * 2) - 1;
    output.clear();
    let started = Instant::now();
    for offset in 0..BURST_PACKETS {
        let sequence = first + offset as u64 * 2;
        send_nasdaq_pair(source, adapter, sequence);
    }

    let deadline = started + Duration::from_secs(3);
    loop {
        adapter
            .poll_at(output, final_sequence.saturating_mul(1_000))
            .expect("bounded Nasdaq burst must decode and normalize");
        if adapter
            .service_status()
            .and_then(|status| status.last_sequence)
            .is_some_and(|accepted| accepted >= final_sequence)
        {
            break;
        }
        assert!(Instant::now() < deadline, "Nasdaq burst drain timed out");
        std::thread::yield_now();
    }
    let elapsed_ms = started.elapsed().as_secs_f64() * 1_000.0;
    assert_eq!(output.len(), BURST_PACKETS * 2);
    (BURST_PACKETS, output.len(), elapsed_ms)
}

fn nasdaq_add(reference: u64, timestamp: u64) -> [u8; 36] {
    let mut message = [0_u8; 36];
    message[0] = b'A';
    message[1..3].copy_from_slice(&1_u16.to_be_bytes());
    message[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    message[11..19].copy_from_slice(&reference.to_be_bytes());
    message[19] = b'B';
    message[20..24].copy_from_slice(&100_u32.to_be_bytes());
    message[24..32].copy_from_slice(b"AAPL    ");
    message[32..36].copy_from_slice(&100_000_u32.to_be_bytes());
    message
}

fn nasdaq_delete(reference: u64, timestamp: u64) -> [u8; 19] {
    let mut message = [0_u8; 19];
    message[0] = b'D';
    message[1..3].copy_from_slice(&1_u16.to_be_bytes());
    message[5..11].copy_from_slice(&timestamp.to_be_bytes()[2..]);
    message[11..19].copy_from_slice(&reference.to_be_bytes());
    message
}
