//! Public-API journeys for input storage reuse and unchanged admission semantics.
//!
//! Test cases include `steady_batches_and_empty_polls_reuse_slots_without_replaying_payloads`,
//! `appended_events_from_adapter_errors_are_cleared_and_snapshot_is_preserved`,
//! `processing_error_returns_storage_and_does_not_replay_the_unprocessed_tail`,
//! `oversized_allocations_are_released_on_success_and_error_without_dropping_admitted_events`,
//! among related boundary cases. The file is grouped under `crates/of_runtime/tests/engine`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use of_adapters::{
    AdapterError, AdapterHealth, AdapterResult, MarketDataAdapter, RawEvent, SubscribeReq,
};
use of_core::{BookAction, BookUpdate, DataQualityFlags, Side, SymbolId};
use of_runtime::{
    Engine, EngineConfig, IngressPolicy, ManualRuntimeClock, RuntimeFault, RuntimeFaultPlan,
    RuntimeReadiness,
};
use of_signals::DeltaMomentumSignal;

#[derive(Clone)]
struct Step {
    sequences: Vec<u64>,
    reserve: usize,
    fail: bool,
}

impl Step {
    fn batch(sequences: &[u64]) -> Self {
        Self {
            sequences: sequences.to_vec(),
            reserve: 0,
            fail: false,
        }
    }

    fn failure(sequences: &[u64], reserve: usize) -> Self {
        Self {
            sequences: sequences.to_vec(),
            reserve,
            fail: true,
        }
    }
}

#[derive(Debug)]
struct Observation {
    initial_length: usize,
    initial_capacity: usize,
    growth_needed: bool,
}

type Trace = Arc<Mutex<Vec<Observation>>>;

struct ScriptedAdapter {
    steps: VecDeque<Step>,
    trace: Trace,
}

impl MarketDataAdapter for ScriptedAdapter {
    fn connect(&mut self) -> AdapterResult<()> {
        Ok(())
    }
    fn subscribe(&mut self, _: SubscribeReq) -> AdapterResult<()> {
        Ok(())
    }
    fn unsubscribe(&mut self, _: SymbolId) -> AdapterResult<()> {
        Ok(())
    }

    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        let step = self
            .steps
            .pop_front()
            .expect("unexpected extra adapter poll");
        let requested = step.reserve.max(step.sequences.len());
        self.trace.lock().unwrap().push(Observation {
            initial_length: out.len(),
            initial_capacity: out.capacity(),
            growth_needed: requested > out.capacity(),
        });
        out.reserve_exact(requested.saturating_sub(out.len()));
        let count = step.sequences.len();
        for sequence in step.sequences {
            out.push(RawEvent::Book(BookUpdate {
                symbol: symbol(),
                side: Side::Bid,
                level: 0,
                price: 100,
                size: 1,
                action: BookAction::Upsert,
                sequence,
                ts_exchange_ns: sequence + 100,
                ts_recv_ns: sequence + 100,
            }));
        }
        if step.fail {
            Err(AdapterError::Other("scripted poll failure".into()))
        } else {
            Ok(count)
        }
    }

    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: true,
            ..AdapterHealth::default()
        }
    }
}

fn symbol() -> SymbolId {
    SymbolId {
        venue: "SIM".into(),
        symbol: "TEST".into(),
    }
}

fn engine(
    steps: Vec<Step>,
    retention: usize,
) -> (Engine<ScriptedAdapter, DeltaMomentumSignal>, Trace) {
    let trace = Arc::new(Mutex::new(Vec::new()));
    let adapter = ScriptedAdapter {
        steps: steps.into(),
        trace: trace.clone(),
    };
    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::new(5),
    )
    .with_clock(ManualRuntimeClock::new(0))
    .with_circuit_breaker(100, 1000)
    .with_max_events_per_poll(None)
    .with_poll_buffer_retention(retention);
    engine.start().unwrap();
    engine.subscribe(symbol(), 5).unwrap();
    (engine, trace)
}

fn sequences(engine: &Engine<ScriptedAdapter, DeltaMomentumSignal>) -> Vec<u64> {
    engine
        .last_events()
        .iter()
        .map(|event| match event {
            RawEvent::Book(book) => book.sequence,
            RawEvent::Trade(trade) => trade.sequence,
        })
        .collect()
}

#[test]
fn steady_batches_and_empty_polls_reuse_slots_without_replaying_payloads() {
    let (mut engine, trace) = engine(
        vec![
            Step::batch(&[1, 2, 3, 4]),
            Step::batch(&[5, 6, 7, 8]),
            Step::batch(&[]),
            Step::batch(&[9, 10]),
        ],
        16,
    );
    for expected in [&[1, 2, 3, 4][..], &[5, 6, 7, 8], &[], &[9, 10]] {
        assert_eq!(
            engine.poll_once(DataQualityFlags::NONE).unwrap(),
            expected.len()
        );
        assert_eq!(sequences(&engine), expected);
        assert!(engine.poll_buffer_capacity() <= 16);
    }
    let observations = trace.lock().unwrap();
    assert!(observations.iter().all(|entry| entry.initial_length == 0));
    assert_eq!(
        observations
            .iter()
            .filter(|entry| entry.growth_needed)
            .count(),
        1
    );
    assert_eq!(observations[0].initial_capacity, 0);
    assert!(observations[1..]
        .iter()
        .all(|entry| entry.initial_capacity == observations[1].initial_capacity));
    assert_eq!(engine.runtime_metrics().processed_events, 10);
    assert_eq!(engine.book_snapshot(&symbol()).unwrap().last_sequence, 10);
}

#[test]
fn appended_events_from_adapter_errors_are_cleared_and_snapshot_is_preserved() {
    let (mut engine, trace) = engine(
        vec![
            Step::batch(&[1, 2]),
            Step::failure(&[999], 0),
            Step::batch(&[3]),
        ],
        16,
    );
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    let retained = engine.poll_buffer_capacity();
    assert!(engine.poll_once(DataQualityFlags::NONE).is_err());
    assert_eq!(engine.poll_buffer_capacity(), retained);
    assert_eq!(sequences(&engine), vec![1, 2]);
    assert_eq!(engine.book_snapshot(&symbol()).unwrap().last_sequence, 2);
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    assert_eq!(sequences(&engine), vec![3]);
    assert_eq!(engine.runtime_metrics().processed_events, 3);
    assert_eq!(engine.book_snapshot(&symbol()).unwrap().last_sequence, 3);
    assert!(trace
        .lock()
        .unwrap()
        .iter()
        .all(|entry| entry.initial_length == 0));
}

#[test]
fn processing_error_returns_storage_and_does_not_replay_the_unprocessed_tail() {
    let (mut engine, trace) = engine(vec![Step::batch(&[1, 2, 3]), Step::batch(&[10])], 16);
    engine.set_fault_plan(
        RuntimeFaultPlan::new()
            .with_fault(1, RuntimeFault::PersistenceFailure)
            .unwrap(),
    );
    assert!(engine.poll_once(DataQualityFlags::NONE).is_err());
    // Preserve historical last_events behavior: the admitted batch is visible,
    // even when processing the first event failed before any book mutation.
    assert_eq!(sequences(&engine), vec![1, 2, 3]);
    assert_eq!(engine.book_snapshot(&symbol()), None);
    assert!(engine.poll_buffer_capacity() >= 3);
    engine.set_fault_plan(RuntimeFaultPlan::default());
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    assert_eq!(sequences(&engine), vec![10]);
    assert_eq!(engine.runtime_metrics().processed_events, 1);
    assert_eq!(engine.book_snapshot(&symbol()).unwrap().last_sequence, 10);
    assert_eq!(trace.lock().unwrap()[1].initial_length, 0);
}

#[test]
fn oversized_allocations_are_released_on_success_and_error_without_dropping_admitted_events() {
    let large = (1..=17).collect::<Vec<_>>();
    let (mut engine, trace) = engine(
        vec![
            Step::batch(&large),
            Step::failure(&[999], 128),
            Step::batch(&[18, 19]),
            Step::batch(&[20]),
            Step::batch(&[21]),
        ],
        8,
    );
    assert_eq!(engine.poll_once(DataQualityFlags::NONE).unwrap(), 17);
    assert_eq!(engine.poll_buffer_capacity(), 0);
    assert_eq!(sequences(&engine), large);
    assert!(engine.poll_once(DataQualityFlags::NONE).is_err());
    assert_eq!(engine.poll_buffer_capacity(), 0);
    assert_eq!(engine.book_snapshot(&symbol()).unwrap().last_sequence, 17);
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    assert!((2..=8).contains(&engine.poll_buffer_capacity()));
    let last = sequences(&engine);
    engine.set_poll_buffer_retention(0);
    assert_eq!(engine.poll_buffer_capacity(), 0);
    assert_eq!(sequences(&engine), last);
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    assert_eq!(engine.poll_buffer_capacity(), 0);
    engine.set_poll_buffer_retention(8);
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    assert!((1..=8).contains(&engine.poll_buffer_capacity()));
    assert_eq!(engine.runtime_metrics().processed_events, 21);
    assert!(trace
        .lock()
        .unwrap()
        .iter()
        .all(|entry| entry.initial_capacity == 0));
}

#[test]
fn fail_closed_overflow_returns_clean_storage_for_a_fresh_start() {
    let (engine, trace) = engine(vec![Step::batch(&[1, 2, 3]), Step::batch(&[10])], 16);
    let mut engine = engine
        .with_max_events_per_poll(Some(2))
        .with_ingress_policy(IngressPolicy::FailClosed);
    assert!(engine
        .poll_once(DataQualityFlags::NONE)
        .unwrap_err()
        .is_backpressure());
    assert_eq!(engine.readiness(), RuntimeReadiness::FailedClosed);
    assert!(engine.last_events().is_empty());
    assert_eq!(engine.book_snapshot(&symbol()), None);
    let retained = engine.poll_buffer_capacity();
    assert!(retained >= 3);
    assert!(engine.poll_once(DataQualityFlags::NONE).is_err()); // No new adapter call.
    assert_eq!(trace.lock().unwrap().len(), 1);
    assert_eq!(engine.poll_buffer_capacity(), retained);
    engine.start().unwrap();
    engine.poll_once(DataQualityFlags::NONE).unwrap();
    assert_eq!(sequences(&engine), vec![10]);
    assert_eq!(trace.lock().unwrap()[1].initial_length, 0);
    assert_eq!(engine.runtime_metrics().processed_events, 1);
}

#[test]
fn buffer_policy_does_not_change_fault_backpressure_ordering_or_state_hashes() {
    let steps = vec![
        Step::batch(&[1, 2]),
        Step::batch(&[3, 4, 5]),
        Step::batch(&[6, 7]),
        Step::batch(&[8, 9]),
        Step::batch(&[10]),
        Step::batch(&[]),
    ];
    let plan = RuntimeFaultPlan::new()
        .with_fault(2, RuntimeFault::DuplicateEvents)
        .unwrap()
        .with_fault(3, RuntimeFault::AdapterPollFailure)
        .unwrap()
        .with_fault(4, RuntimeFault::PersistenceFailure)
        .unwrap()
        .with_fault(5, RuntimeFault::OutOfOrderEvents)
        .unwrap();
    let (reuse, trace) = engine(steps.clone(), 16);
    let (fresh, fresh_trace) = engine(steps, 0);
    let mut reuse = reuse
        .with_max_events_per_poll(Some(4))
        .with_fault_plan(plan.clone());
    let mut fresh = fresh
        .with_max_events_per_poll(Some(4))
        .with_fault_plan(plan);
    for _ in 0..7 {
        let actual = reuse
            .poll_once(DataQualityFlags::NONE)
            .map_err(|error| error.to_string());
        let expected = fresh
            .poll_once(DataQualityFlags::NONE)
            .map_err(|error| error.to_string());
        assert_eq!(actual, expected);
        assert_eq!(sequences(&reuse), sequences(&fresh));
        assert_eq!(reuse.state_hash(), fresh.state_hash());
        assert_eq!(
            reuse.fault_injection_report(),
            fresh.fault_injection_report()
        );
    }
    assert!(trace
        .lock()
        .unwrap()
        .iter()
        .all(|entry| entry.initial_length == 0));
    assert!(fresh_trace
        .lock()
        .unwrap()
        .iter()
        .all(|entry| entry.initial_capacity == 0));
}
