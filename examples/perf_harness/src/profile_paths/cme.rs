//! Full channel-310 packet, book, normalization, and polling benchmark.
//!
//! Key declarations and helpers are `CME_PROFILE`, `CME_BASELINE_PACKET`, `run_cme`,
//! `apply_cme_packet`, `cme_adapter`, plus related private support code. The file is grouped under
//! `examples/perf_harness/src/profile_paths` beside `nasdaq`; the enclosing directory separates
//! this responsibility from adjacent module concerns.

use super::super::*;
use of_adapters::{
    CmeMdpDecimalPriceScale, CmeMdpMatchEventLimits, CmeMdpMbpRecoverySession, CmeMdpRuntimeAdapter,
};

const CME_PROFILE: &str = "cme-mdp3-channel310-mbp-template46";
const CME_BASELINE_PACKET: u32 = 10;

pub(super) fn run_cme(events: usize, bundle_path: Option<&str>, measure_allocations: bool) {
    assert!(events > 0 && events < u32::MAX as usize - CME_BASELINE_PACKET as usize);
    let (mut adapter, mut packet) = cme_adapter();
    let mut output = Vec::with_capacity(4);
    let mut latencies = Vec::with_capacity(events);
    let started = Instant::now();
    let mut completed = 0usize;

    for offset in 1..=events {
        let sequence = CME_BASELINE_PACKET + offset as u32;
        set_cme_packet_sequence(&mut packet, sequence);
        let packet_started = Instant::now();
        apply_cme_packet(&mut adapter, &packet, sequence, &mut output);
        latencies.push(packet_started.elapsed().as_nanos());
        completed += output.len();
        output.clear();
    }

    let elapsed = started.elapsed();
    let recovery_started = Instant::now();
    let recovery_sequence = CME_BASELINE_PACKET + events as u32 + 1;
    let baseline = cme_session(recovery_sequence - 1, recovery_sequence - 1);
    adapter
        .restart_after_recovery(2, recovery_sequence - 1, &[baseline])
        .expect("newer trusted CME baseline must restart the adapter");
    let recovery_time = recovery_started.elapsed();
    let p99_us = p99_ns(latencies) as f64 / 1_000.0;
    let rss_kb = current_rss_kb();
    let (burst_packets, burst_events) = cme_burst_probe();
    let overflow_rejected = cme_overflow_probe();

    let allocation_pass = measure_allocations.then(|| {
        let (mut allocation_adapter, mut allocation_packet) = cme_adapter();
        let mut allocation_output = Vec::with_capacity(4);
        allocation_metrics::measure_if_requested(true, || {
            let mut applied = 0usize;
            for offset in 1..=events {
                let sequence = CME_BASELINE_PACKET + offset as u32;
                set_cme_packet_sequence(&mut allocation_packet, sequence);
                apply_cme_packet(
                    &mut allocation_adapter,
                    &allocation_packet,
                    sequence,
                    &mut allocation_output,
                );
                applied += allocation_output.len();
                allocation_output.clear();
            }
            applied
        })
    });
    let allocation_pass = allocation_pass.flatten();
    if let Some((allocation_completed, _)) = &allocation_pass {
        assert_eq!(*allocation_completed, completed);
    }

    let mut counters = BTreeMap::new();
    counters.insert("packets".to_owned(), events as u64);
    counters.insert("canonical_events".to_owned(), completed as u64);
    counters.insert("recovery_generation".to_owned(), 2);
    counters.insert("burst_packets".to_owned(), burst_packets as u64);
    counters.insert("burst_events".to_owned(), burst_events as u64);
    counters.insert(
        "bounded_overflow_rejected".to_owned(),
        u64::from(overflow_rejected),
    );
    let mut measurements = BTreeMap::new();
    measurements.insert("elapsed_ms".to_owned(), elapsed.as_secs_f64() * 1_000.0);
    measurements.insert(
        "packets_per_sec".to_owned(),
        events as f64 / elapsed.as_secs_f64(),
    );
    measurements.insert("packet_p99_us".to_owned(), p99_us);
    measurements.insert(
        "recovery_restart_ms".to_owned(),
        recovery_time.as_secs_f64() * 1_000.0,
    );
    measurements.insert("rss_kb".to_owned(), rss_kb as f64);
    measurements.insert("burst_packets_per_batch".to_owned(), burst_packets as f64);
    add_allocation_report(
        allocation_pass.map(|(_, counts)| counts),
        events,
        "packet",
        &mut counters,
        &mut measurements,
    );

    println!("mode=cme-runtime");
    println!("profile={CME_PROFILE}");
    println!("packets={events}");
    println!("canonical_events={completed}");
    println!("packets_per_sec={:.0}", measurements["packets_per_sec"]);
    println!("packet_p99_us={p99_us:.3}");
    println!(
        "recovery_restart_ms={:.3}",
        recovery_time.as_secs_f64() * 1_000.0
    );
    println!("burst_packets={burst_packets}");
    println!("burst_events={burst_events}");
    println!("bounded_overflow_rejected={overflow_rejected}");
    println!("rss_kb={rss_kb}");
    let profile_packet = cme_packet(CME_BASELINE_PACKET + 1);
    write_bundle_if_requested(bundle_path, || {
        bundle(
            "cme-runtime",
            Some(CME_PROFILE),
            allocation_parameters(
                fixed_sample_parameters(
                    "packets",
                    events,
                    "one sample per complete adapter packet",
                ),
                measure_allocations,
            ),
            counters,
            measurements,
            wire_fixture(
                "Synthetic CME schema-13 template-46 MBP datagram".to_owned(),
                &profile_packet,
            ),
        )
    });
}

fn apply_cme_packet(
    adapter: &mut CmeMdpRuntimeAdapter<4, 16>,
    packet: &[u8],
    sequence: u32,
    output: &mut Vec<RawEvent>,
) {
    adapter
        .on_datagram(
            CmeMdpFeed::A,
            packet,
            u64::from(sequence) * 1_000,
            u64::from(sequence) * 1_000,
        )
        .expect("synthetic CME packet must decode, apply, and normalize");
    adapter
        .poll(output)
        .expect("CME event output must be admitted");
    assert_eq!(output.len(), 1, "one MBP row produces one canonical update");
}

fn cme_adapter() -> (CmeMdpRuntimeAdapter<4, 16>, Vec<u8>) {
    cme_adapter_with_output(4)
}

fn cme_adapter_with_output(output_capacity: usize) -> (CmeMdpRuntimeAdapter<4, 16>, Vec<u8>) {
    let mut adapter =
        CmeMdpRuntimeAdapter::new(CmeMdpDecimalPriceScale::new(2).unwrap(), output_capacity)
            .unwrap();
    adapter.apply_definition_message(&cme_definition()).unwrap();
    adapter
        .install_baseline(
            1,
            CME_BASELINE_PACKET,
            &[cme_session(CME_BASELINE_PACKET, CME_BASELINE_PACKET)],
            CmeMdpMatchEventLimits::new(4096, 8192, 16, 8, 32, 4, 4, 100).unwrap(),
        )
        .unwrap();
    adapter.connect().unwrap();
    adapter
        .subscribe(SubscribeReq {
            symbol: SymbolId {
                venue: "CME".to_owned(),
                symbol: "ESM6".to_owned(),
            },
            depth_levels: 1,
        })
        .unwrap();
    (adapter, cme_packet(CME_BASELINE_PACKET + 1))
}

fn cme_burst_probe() -> (usize, usize) {
    const BURST_PACKETS: usize = 4;
    let (mut adapter, mut packet) = cme_adapter();
    for offset in 1..=BURST_PACKETS {
        let sequence = CME_BASELINE_PACKET + offset as u32;
        set_cme_packet_sequence(&mut packet, sequence);
        adapter
            .on_datagram(
                CmeMdpFeed::A,
                &packet,
                u64::from(sequence) * 1_000,
                u64::from(sequence) * 1_000,
            )
            .expect("bounded CME burst must be staged without polling");
    }
    let mut output = Vec::with_capacity(BURST_PACKETS);
    adapter.poll(&mut output).expect("CME burst must drain");
    assert_eq!(output.len(), BURST_PACKETS);
    (BURST_PACKETS, output.len())
}

fn cme_overflow_probe() -> bool {
    let (mut adapter, mut packet) = cme_adapter_with_output(1);
    for sequence in [CME_BASELINE_PACKET + 1, CME_BASELINE_PACKET + 2] {
        set_cme_packet_sequence(&mut packet, sequence);
        if adapter
            .on_datagram(
                CmeMdpFeed::A,
                &packet,
                u64::from(sequence) * 1_000,
                u64::from(sequence) * 1_000,
            )
            .is_err()
        {
            assert!(!adapter.is_ready(), "CME overflow must fail closed");
            return true;
        }
    }
    false
}

fn cme_session(packet: u32, rpt: u32) -> CmeMdpMbpRecoverySession<4> {
    let mut session = CmeMdpMbpRecoverySession::new(7, 2).unwrap();
    session
        .mark_live(packet, rpt, u64::from(rpt) * 1_000)
        .unwrap();
    session
}

fn cme_definition() -> Vec<u8> {
    let mut message = Vec::with_capacity(300);
    for value in [224_u16, 54, 1, 13] {
        message.extend_from_slice(&value.to_le_bytes());
    }
    let mut root = vec![0_u8; 224];
    root[5] = b'A';
    root[6..14].copy_from_slice(&1_000_u64.to_le_bytes());
    root[14] = 17;
    root[15..17].copy_from_slice(&7_i16.to_le_bytes());
    root[17] = 2;
    root[35..55].fill(b' ');
    root[35..39].copy_from_slice(b"ESM6");
    root[55..59].copy_from_slice(&7_i32.to_le_bytes());
    root[91..99].copy_from_slice(&25_000_000_i64.to_le_bytes());
    root[99..107].copy_from_slice(&10_000_000_i64.to_le_bytes());
    message.extend_from_slice(&root);
    message.extend_from_slice(&[9, 0, 0, 4, 0, 1]);
    message.extend_from_slice(b"GBX\x0a");
    message.extend_from_slice(&[4, 0, 1]);
    message.extend_from_slice(&0_u32.to_le_bytes());
    message.extend_from_slice(&[5, 0, 0]);
    message
}

fn cme_packet(sequence: u32) -> Vec<u8> {
    let mut packet = vec![0_u8; 12 + 64];
    set_cme_packet_sequence(&mut packet, sequence);
    packet[4..12].copy_from_slice(&(u64::from(sequence) * 10_000).to_le_bytes());
    let message = &mut packet[12..];
    message[..2].copy_from_slice(&64_u16.to_le_bytes());
    for (offset, value) in [(2, 11_u16), (4, 46), (6, 1), (8, 13)] {
        message[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    message[10..18].copy_from_slice(&(u64::from(sequence) * 1_000).to_le_bytes());
    message[18..21].copy_from_slice(&[0x80, 0, 0]);
    message[21..24].copy_from_slice(&[32, 0, 1]);
    message[24..32].copy_from_slice(&120_000_000_000_i64.to_le_bytes());
    message[32..36].copy_from_slice(&5_i32.to_le_bytes());
    message[36..40].copy_from_slice(&7_i32.to_le_bytes());
    message[40..44].copy_from_slice(&sequence.to_le_bytes());
    message[44..48].copy_from_slice(&1_i32.to_le_bytes());
    message[48..51].copy_from_slice(&[1, 0, b'0']);
    message[56..64].copy_from_slice(&[24, 0, 0, 0, 0, 0, 0, 0]);
    packet
}

fn set_cme_packet_sequence(packet: &mut [u8], sequence: u32) {
    packet[..4].copy_from_slice(&sequence.to_le_bytes());
    packet[12 + 10..12 + 18].copy_from_slice(&(u64::from(sequence) * 1_000).to_le_bytes());
    let price = 120_000_000_000_i64 + i64::from(sequence) * 1_000_000_000;
    packet[12 + 24..12 + 32].copy_from_slice(&price.to_le_bytes());
    packet[12 + 24 + 16..12 + 24 + 20].copy_from_slice(&sequence.to_le_bytes());
}
