//! Controlled source callbacks and native/consumer setup without filesystem effects.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_runtime/tests/lifecycle/shutdown_owned` beside `concurrency`, `durability`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

pub(super) enum Step {
    Events(Vec<RawEvent>),
    Error(Vec<RawEvent>),
    WrongCount,
    Panic,
    DropPanic,
    Block(mpsc::SyncSender<()>, mpsc::Receiver<()>, Vec<RawEvent>),
}
pub(super) struct Adapter {
    steps: VecDeque<Step>,
    polls: Arc<AtomicUsize>,
    released: Arc<AtomicBool>,
    drop_panic: bool,
}
impl MarketDataAdapter for Adapter {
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
        self.polls.fetch_add(1, Ordering::SeqCst);
        match self.steps.pop_front().unwrap_or(Step::Events(vec![])) {
            Step::Events(events) => out.extend(events),
            Step::Error(events) => {
                out.extend(events);
                return Err(AdapterError::Other("private source detail".into()));
            }
            Step::WrongCount => {
                out.push(trade(1));
                return Ok(0);
            }
            Step::Panic => panic!("source callback failed"),
            Step::DropPanic => self.drop_panic = true,
            Step::Block(entered, release, events) => {
                entered.send(()).unwrap();
                release.recv().unwrap();
                out.extend(events);
            }
        }
        Ok(out.len())
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: true,
            degraded: false,
            last_error: None,
            protocol_info: None,
        }
    }
}
impl Drop for Adapter {
    fn drop(&mut self) {
        self.released.store(true, Ordering::SeqCst);
        assert!(!self.drop_panic, "adapter destructor failed");
    }
}
pub(super) fn symbol() -> SymbolId {
    SymbolId {
        venue: "TEST".into(),
        symbol: "ONE".into(),
    }
}
pub(super) fn trade(sequence: u64) -> RawEvent {
    RawEvent::Trade(TradePrint {
        symbol: symbol(),
        price: 101,
        size: sequence as i64,
        aggressor_side: Side::Ask,
        sequence,
        ts_exchange_ns: sequence,
        ts_recv_ns: sequence,
    })
}
pub(super) fn policy(polls: usize, events: usize) -> RuntimeShutdownPolicy {
    RuntimeShutdownPolicy::new(Duration::from_secs(10), polls, events).unwrap()
}
pub(super) fn engine(
    steps: Vec<Step>,
) -> (
    Engine<Adapter, DeltaMomentumSignal>,
    Arc<AtomicBool>,
    Arc<AtomicUsize>,
) {
    let released = Arc::new(AtomicBool::new(false));
    let polls = Arc::new(AtomicUsize::new(0));
    let adapter = Adapter {
        steps: steps.into(),
        polls: polls.clone(),
        released: released.clone(),
        drop_panic: false,
    };
    let mut engine = Engine::new(
        EngineConfig::default(),
        adapter,
        DeltaMomentumSignal::new(1),
    )
    .with_clock(ManualRuntimeClock::new(100));
    engine
        .configure_runtime_checkpoints([7; 32], RuntimeCheckpointLimits::default())
        .unwrap();
    (engine, released, polls)
}
pub(super) fn finish(task: &mut RuntimeShutdownTask) -> RuntimeShutdownReport {
    let limit = Instant::now() + Duration::from_secs(5);
    loop {
        let report = task.wait(Duration::from_millis(10));
        if report.worker_finished {
            return report;
        }
        assert!(
            Instant::now() < limit,
            "shutdown did not finish: {report:?}"
        );
        std::thread::yield_now();
    }
}
pub(super) fn gated(
    engine: &mut Engine<Adapter, DeltaMomentumSignal>,
) -> (ReadinessAuthority, ReadinessScope) {
    let mut authority = ReadinessAuthority::new(1, || 100).unwrap();
    let gate = authority
        .add_scope(
            ReadinessScopeDefinition::new("source", "partition", "TEST", "ONE", "pinned").unwrap(),
        )
        .unwrap();
    engine
        .configure_consumer_gate(&[(symbol(), gate.clone())])
        .unwrap();
    (authority, gate)
}
pub(super) fn open(authority: &ReadinessAuthority, gate: &ReadinessScope) {
    let ticket = authority.begin_recovery(gate).unwrap();
    let evidence = ReadinessEvidence::new(gate, "pinned", 1, 1, 10_000, 1, true, true).unwrap();
    authority
        .publish(authority.prepare(&ticket, evidence).unwrap())
        .unwrap();
}
