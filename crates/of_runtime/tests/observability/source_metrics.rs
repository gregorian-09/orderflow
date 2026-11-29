//! Source-specific latency, recovery, loss and async delivery accounting.
//!
//! Test cases include
//! `engine_measures_owned_queue_receive_and_processing_stages_without_changing_legacy_metrics`,
//! `incompatible_missing_and_disabled_receive_times_never_create_zero_latency_samples`,
//! `unsafe_adapter_prefix_and_overload_are_discarded_not_successfully_processed`,
//! `processing_error_counts_the_attempt_separately_from_its_unprocessed_suffix`, among related
//! boundary cases. The file is grouped under `crates/of_runtime/tests/observability`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_adapters::{
    AdapterError, AdapterHealth, AdapterOperationalStatus, AdapterResult, MarketDataAdapter,
    RawEvent, SubscribeReq,
};
use of_core::{AnalyticsSnapshot, DataQualityFlags, Side, SignalSnapshot, SymbolId, TradePrint};
use of_runtime::{
    AdapterSupervisor, Engine, EngineConfig, IngressPolicy, ManualRuntimeClock, RuntimeFault,
    RuntimeFaultPlan, RuntimeLatencyStage as Stage, RuntimeSourceReadiness as Ready,
};
use of_signals::{DeltaMomentumSignal, SignalGateDecision, SignalModule};
use std::collections::VecDeque;

fn trade(sequence: u64, received: u64) -> TradePrint {
    TradePrint {
        symbol: SymbolId {
            venue: "SECRET_VENUE".into(),
            symbol: "SECRET_SYMBOL".into(),
        },
        price: 100,
        size: 1,
        aggressor_side: Side::Bid,
        sequence,
        ts_exchange_ns: received,
        ts_recv_ns: received,
    }
}
struct Batch {
    count: u64,
    fail: bool,
    poll_ns: u64,
}
struct Adapter {
    clock: ManualRuntimeClock,
    batches: VecDeque<Batch>,
    connect_failures: usize,
    connected: bool,
}
impl Adapter {
    fn new(clock: &ManualRuntimeClock, batches: Vec<Batch>) -> Self {
        Self {
            clock: clock.clone(),
            batches: batches.into(),
            connect_failures: 0,
            connected: false,
        }
    }
}
impl MarketDataAdapter for Adapter {
    fn connect(&mut self) -> AdapterResult<()> {
        if self.connect_failures > 0 {
            self.connect_failures -= 1;
            self.connected = false;
            return Err(AdapterError::Other("SECRET_CONNECT_FAILURE".into()));
        }
        self.connected = true;
        Ok(())
    }
    fn subscribe(&mut self, _: SubscribeReq) -> AdapterResult<()> {
        Ok(())
    }
    fn unsubscribe(&mut self, _: SymbolId) -> AdapterResult<()> {
        Ok(())
    }
    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        let Some(batch) = self.batches.pop_front() else {
            return Ok(0);
        };
        self.clock.advance_ns(batch.poll_ns);
        for sequence in 1..=batch.count {
            out.push(RawEvent::Trade(trade(sequence, 90)));
        }
        if batch.fail {
            self.connected = false;
            Err(AdapterError::Other("SECRET_POLL_FAILURE".into()))
        } else {
            Ok(batch.count as usize)
        }
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: self.connected,
            ..AdapterHealth::default()
        }
    }
    fn operational_status(&self) -> AdapterOperationalStatus {
        AdapterOperationalStatus::default()
            .with_queue(4, Some(8))
            .with_loss_counters(7, 3)
            .with_endpoint(Some(
                "https://user:SECRET_TOKEN@example.invalid/SECRET_PATH",
            ))
    }
}
struct Signals {
    inner: DeltaMomentumSignal,
    clock: ManualRuntimeClock,
}
impl SignalModule for Signals {
    fn on_analytics(&mut self, snapshot: &AnalyticsSnapshot) {
        self.inner.on_analytics(snapshot);
        self.clock.advance_ns(5);
    }
    fn snapshot(&self) -> SignalSnapshot {
        self.inner.snapshot()
    }
    fn quality_gate(&self, flags: DataQualityFlags) -> SignalGateDecision {
        self.inner.quality_gate(flags)
    }
}
fn engine(clock: &ManualRuntimeClock, batches: Vec<Batch>) -> Engine<Adapter, Signals> {
    Engine::new(
        EngineConfig::default(),
        Adapter::new(clock, batches),
        Signals {
            inner: DeltaMomentumSignal::default(),
            clock: clock.clone(),
        },
    )
    .with_clock(clock.clone())
    .with_max_events_per_poll(None)
    .with_circuit_breaker(0, 0)
}

#[test]
fn engine_measures_owned_queue_receive_and_processing_stages_without_changing_legacy_metrics() {
    let clock = ManualRuntimeClock::new(100);
    let mut engine = engine(
        &clock,
        vec![Batch {
            count: 2,
            fail: false,
            poll_ns: 20,
        }],
    )
    .with_receive_latency_metrics(true);
    engine.start().unwrap();
    assert_eq!(engine.poll_once(DataQualityFlags::NONE).unwrap(), 2);
    let source = engine.source_metrics();
    assert_eq!(
        (
            source.event_attempts,
            source.event_successes,
            source.event_errors
        ),
        (2, 2, 0)
    );
    assert_eq!((source.batch_queue_depth, source.batch_queue_peak), (0, 2));
    assert_eq!(source.histogram(Stage::AdapterPoll).sum_ns, 20);
    assert_eq!(source.histogram(Stage::IngressQueue).sum_ns, 5);
    assert_eq!(source.histogram(Stage::ReceiveToIngest).sum_ns, 65);
    assert_eq!(source.histogram(Stage::EventProcessing).sum_ns, 10);
    assert_eq!(source.histogram(Stage::IngressQueue).count, 2);
    assert_eq!(
        (source.adapter_queue_depth, source.adapter_queue_capacity),
        (4, Some(8))
    );
    assert_eq!(
        (source.adapter_dropped_events, source.adapter_gap_count),
        (7, 3)
    );
    assert_eq!(source.readiness, Ready::Synchronizing);
    let legacy = engine.runtime_metrics();
    assert_eq!(legacy.processed_events, 2);
    assert_eq!(
        &legacy.event_processing_latency,
        source.histogram(Stage::EventProcessing)
    );
    assert!(!engine
        .metrics_prometheus()
        .contains("orderflow_runtime_source_"));
    let before = engine.state_hash();
    let text = engine.source_metrics_prometheus();
    assert_eq!(engine.state_hash(), before);
    assert!(text.contains("owner=\"engine\",source_slot=\"0\",stage=\"ingress_queue\""));
    for secret in ["SECRET", "example.invalid", "user:", "symbol=", "sequence="] {
        assert!(!text.contains(secret), "leaked {secret}");
    }
    assert!(text.contains("# TYPE orderflow_runtime_source_adapter_reported_drops gauge"));
}

#[test]
fn incompatible_missing_and_disabled_receive_times_never_create_zero_latency_samples() {
    let clock = ManualRuntimeClock::new(100);
    let mut engine = engine(&clock, vec![]);
    engine.start().unwrap();
    engine
        .ingest_trade(trade(1, 90), DataQualityFlags::NONE)
        .unwrap();
    let mut engine = engine.with_receive_latency_metrics(true);
    engine
        .ingest_trade(trade(2, 0), DataQualityFlags::NONE)
        .unwrap();
    engine
        .ingest_trade(trade(3, 1000), DataQualityFlags::NONE)
        .unwrap();
    engine
        .ingest_trade(trade(4, 115), DataQualityFlags::NONE)
        .unwrap();
    let source = engine.source_metrics();
    assert_eq!(source.receive_timing_unavailable, 2);
    assert_eq!(source.invalid_timing_observations, 1);
    assert_eq!(source.histogram(Stage::ReceiveToIngest).count, 1);
    assert_eq!(source.histogram(Stage::ReceiveToIngest).sum_ns, 0); // Real equal timestamps.
    assert_eq!(source.event_successes, 4);
}

#[test]
fn unsafe_adapter_prefix_and_overload_are_discarded_not_successfully_processed() {
    let clock = ManualRuntimeClock::new(100);
    let mut failing = engine(
        &clock,
        vec![Batch {
            count: 2,
            fail: true,
            poll_ns: 20,
        }],
    );
    failing.start().unwrap();
    assert!(failing.poll_once(DataQualityFlags::NONE).is_err());
    let source = failing.source_metrics();
    assert_eq!(
        (
            source.discarded_events,
            source.event_attempts,
            source.poll_errors
        ),
        (2, 0, 1)
    );
    assert_eq!((source.batch_queue_depth, source.batch_queue_peak), (0, 2));
    assert_eq!(source.histogram(Stage::AdapterPoll).count, 1);
    let mut overloaded = engine(
        &clock,
        vec![Batch {
            count: 3,
            fail: false,
            poll_ns: 20,
        }],
    )
    .with_max_events_per_poll(Some(1))
    .with_ingress_policy(IngressPolicy::FailClosed);
    overloaded.start().unwrap();
    overloaded.begin_recovery().unwrap();
    assert!(overloaded
        .poll_once(DataQualityFlags::NONE)
        .unwrap_err()
        .is_backpressure());
    let source = overloaded.source_metrics();
    assert_eq!((source.discarded_events, source.event_attempts), (3, 0));
    assert_eq!(source.readiness, Ready::FailedClosed);
    assert_eq!(source.recoveries_cancelled, 1);
    assert_eq!(source.histogram(Stage::MarketDataRecovery).count, 0);
    assert_eq!(source.batch_queue_depth, 0);
}

#[test]
fn processing_error_counts_the_attempt_separately_from_its_unprocessed_suffix() {
    let clock = ManualRuntimeClock::new(100);
    let mut engine = engine(
        &clock,
        vec![Batch {
            count: 3,
            fail: false,
            poll_ns: 20,
        }],
    )
    .with_fault_plan(
        RuntimeFaultPlan::new()
            .with_fault(1, RuntimeFault::PersistenceFailure)
            .unwrap(),
    );
    engine.start().unwrap();
    assert!(engine.poll_once(DataQualityFlags::NONE).is_err());
    let source = engine.source_metrics();
    assert_eq!(
        (
            source.event_attempts,
            source.event_successes,
            source.event_errors,
            source.discarded_events
        ),
        (1, 0, 1, 2)
    );
    assert_eq!(source.batch_queue_depth, 0);
    assert_eq!(source.histogram(Stage::EventProcessing).count, 1);
    assert_eq!(source.poll_errors, 0);
}

#[test]
fn recovery_retries_preserve_the_original_start_and_fail_closed_does_not_complete_it() {
    let clock = ManualRuntimeClock::new(100);
    let mut engine = engine(&clock, vec![]);
    engine.start().unwrap();
    engine.begin_recovery().unwrap();
    clock.set_now_ns(120);
    engine.begin_recovery().unwrap();
    assert_eq!(engine.source_metrics().recovery_age_ns, Some(20));
    clock.set_now_ns(180);
    engine.mark_market_data_ready().unwrap();
    let source = engine.source_metrics();
    assert_eq!(
        (source.recoveries_started, source.recoveries_completed),
        (1, 1)
    );
    assert_eq!(source.histogram(Stage::MarketDataRecovery).sum_ns, 80);
    assert_eq!(source.readiness, Ready::MarketDataReady);
    clock.set_now_ns(190);
    engine.begin_recovery().unwrap();
    clock.set_now_ns(200);
    engine.fail_closed().unwrap();
    let source = engine.source_metrics();
    assert_eq!(source.recoveries_cancelled, 1);
    assert_eq!(source.histogram(Stage::MarketDataRecovery).count, 1);
    assert_eq!(source.active_recovery, None);
    assert_eq!(source.readiness, Ready::FailedClosed);
}

#[test]
fn shutdown_drain_uses_the_same_processing_metrics_without_changing_legacy_poll_counts() {
    let clock = ManualRuntimeClock::new(100);
    let mut engine = engine(
        &clock,
        vec![Batch {
            count: 2,
            fail: false,
            poll_ns: 20,
        }],
    );
    engine.start().unwrap();
    engine.begin_recovery().unwrap();
    engine.stop();
    let source = engine.source_metrics();
    assert_eq!(source.event_successes, 2);
    assert_eq!(source.histogram(Stage::AdapterPoll).count, 1);
    assert_eq!(source.histogram(Stage::IngressQueue).sum_ns, 5);
    assert_eq!(
        (source.batch_queue_depth, source.recoveries_cancelled),
        (0, 1)
    );
    assert_eq!(source.readiness, Ready::Stopped);
    assert_eq!(engine.runtime_metrics().polls, 0); // Legacy counter excludes stop's drain poll.
}

#[test]
fn supervisor_sources_have_independent_poll_loss_and_transport_recovery_evidence() {
    let clock = ManualRuntimeClock::new(100);
    let mut first = Adapter::new(
        &clock,
        vec![Batch {
            count: 2,
            fail: true,
            poll_ns: 20,
        }],
    );
    first.connect_failures = 2;
    let second = Adapter::new(
        &clock,
        vec![Batch {
            count: 1,
            fail: false,
            poll_ns: 30,
        }],
    );
    let mut supervisor = AdapterSupervisor::new()
        .with_clock(clock.clone())
        .with_receive_latency_metrics(true);
    supervisor
        .add_adapter("SECRET_SOURCE_A", Box::new(first))
        .unwrap();
    supervisor
        .add_adapter("SECRET_SOURCE_B", Box::new(second))
        .unwrap();
    supervisor.connect_all();
    clock.set_now_ns(110);
    supervisor.connect_all();
    clock.set_now_ns(130);
    supervisor.connect_all();
    let recovered = supervisor.source_metrics();
    assert_eq!(recovered[0].histogram(Stage::TransportRecovery).sum_ns, 30);
    assert_eq!(
        (
            recovered[0].recoveries_started,
            recovered[0].recoveries_completed
        ),
        (1, 1)
    );
    assert_eq!(recovered[0].readiness, Ready::TransportReady);
    assert_eq!(recovered[1].histogram(Stage::TransportRecovery).count, 0);
    let mut events = Vec::new();
    supervisor.poll_all(&mut events);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].adapter.index(), 1);
    let sources = supervisor.source_metrics();
    assert_eq!(
        (
            sources[0].discarded_events,
            sources[0].event_attempts,
            sources[0].poll_errors
        ),
        (2, 0, 1)
    );
    assert_eq!(sources[0].readiness, Ready::Degraded);
    assert_eq!(sources[0].active_recovery, Some(Stage::TransportRecovery));
    assert_eq!(sources[0].histogram(Stage::AdapterPoll).sum_ns, 20);
    assert_eq!(sources[1].histogram(Stage::AdapterPoll).sum_ns, 30);
    assert_eq!(sources[1].event_successes, 1);
    assert_eq!(sources[1].readiness, Ready::TransportReady);
    assert_eq!(sources[1].histogram(Stage::MarketDataRecovery).count, 0);
    assert!(!supervisor.source_metrics_prometheus().contains("SECRET"));
}

#[cfg(feature = "async-supervisor")]
mod asynchronous {
    use super::*;
    use of_runtime::{AsyncAdapterSupervisor, AsyncAdapterSupervisorConfig};
    use std::time::Duration;

    async fn receive(actor: &mut AsyncAdapterSupervisor) -> of_runtime::SupervisedAdapterEvent {
        tokio::time::timeout(Duration::from_secs(3), actor.recv_event())
            .await
            .unwrap()
            .unwrap()
    }

    async fn actor(clock: &ManualRuntimeClock) -> AsyncAdapterSupervisor {
        let mut supervisor = AdapterSupervisor::new().with_clock(clock.clone());
        supervisor
            .add_adapter(
                "SECRET_ASYNC",
                Box::new(Adapter::new(
                    clock,
                    vec![Batch {
                        count: 3,
                        fail: false,
                        poll_ns: 0,
                    }],
                )),
            )
            .unwrap();
        supervisor.connect_all();
        AsyncAdapterSupervisor::start(supervisor, AsyncAdapterSupervisorConfig::new(1, 8, 1))
            .unwrap()
    }
    async fn backpressured(
        actor: &AsyncAdapterSupervisor,
    ) -> Vec<of_runtime::RuntimeSourceMetricsSnapshot> {
        tokio::time::timeout(Duration::from_secs(3), async {
            loop {
                let metrics = actor.handle().source_metrics().await.unwrap();
                if metrics[0].async_queue.channel_depth == 1 {
                    return metrics;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn channel_backpressure_exposes_staging_and_original_queue_age_until_receipt() {
        let clock = ManualRuntimeClock::new(100);
        let mut actor = actor(&clock).await;
        let initial = backpressured(&actor).await;
        assert_eq!(initial[0].async_queue.outstanding, 3);
        assert_eq!(initial[0].async_queue.channel_capacity, Some(1));
        assert_eq!(initial[0].histogram(Stage::AsyncQueue).count, 0);
        clock.advance_ns(90);
        for _ in 0..3 {
            receive(&mut actor).await;
        }
        let metrics = actor.handle().source_metrics().await.unwrap();
        assert_eq!(metrics[0].histogram(Stage::AsyncQueue).count, 3);
        assert_eq!(metrics[0].histogram(Stage::AsyncQueue).sum_ns, 270);
        assert_eq!(metrics[0].async_queue.outstanding, 0);
        assert_eq!(metrics[0].async_queue.received_events, 3);
        let report = actor.shutdown().await.unwrap();
        assert_eq!(report.source_metrics[0].async_queue.abandoned_events, 0);
    }

    #[tokio::test]
    async fn shutdown_reconciles_unread_channel_and_unsent_suffix_without_fake_latency() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AsyncAdapterSupervisor>();
        let clock = ManualRuntimeClock::new(100);
        let actor = actor(&clock).await;
        backpressured(&actor).await;
        let report = actor.shutdown().await.unwrap();
        let source = report.source_metrics[0];
        assert_eq!(report.events_emitted, 1); // Legacy meaning: sent to channel.
        assert_eq!(report.events_abandoned, 2); // Legacy meaning: unsent suffix.
        assert_eq!(source.async_queue.abandoned_events, 3); // Includes unread channel entry.
        assert_eq!(
            (
                source.async_queue.outstanding,
                source.async_queue.channel_depth
            ),
            (0, 0)
        );
        assert_eq!(source.histogram(Stage::AsyncQueue).count, 0);
    }

    #[tokio::test]
    async fn async_age_includes_waiting_for_another_source_in_the_same_poll_cycle() {
        let clock = ManualRuntimeClock::new(100);
        let mut supervisor = AdapterSupervisor::new().with_clock(clock.clone());
        supervisor
            .add_adapter(
                "fast",
                Box::new(Adapter::new(
                    &clock,
                    vec![Batch {
                        count: 1,
                        fail: false,
                        poll_ns: 0,
                    }],
                )),
            )
            .unwrap();
        supervisor
            .add_adapter(
                "slow",
                Box::new(Adapter::new(
                    &clock,
                    vec![Batch {
                        count: 1,
                        fail: false,
                        poll_ns: 30,
                    }],
                )),
            )
            .unwrap();
        supervisor.connect_all();
        let mut actor =
            AsyncAdapterSupervisor::start(supervisor, AsyncAdapterSupervisorConfig::new(1, 8, 4))
                .unwrap();
        assert_eq!(receive(&mut actor).await.adapter.index(), 0);
        assert_eq!(receive(&mut actor).await.adapter.index(), 1);
        let metrics = actor.handle().source_metrics().await.unwrap();
        assert_eq!(metrics[0].histogram(Stage::AsyncQueue).sum_ns, 30);
        assert_eq!(metrics[1].histogram(Stage::AsyncQueue).sum_ns, 0);
        assert_eq!(metrics[0].async_queue.received_events, 1);
        assert_eq!(metrics[1].async_queue.received_events, 1);
        actor.shutdown().await.unwrap();
    }

    #[tokio::test]
    async fn stopping_an_actor_cancels_unfinished_recovery_without_reporting_readiness() {
        let clock = ManualRuntimeClock::new(100);
        let mut failing = Adapter::new(&clock, vec![]);
        failing.connect_failures = 1;
        let mut supervisor = AdapterSupervisor::new().with_clock(clock.clone());
        supervisor
            .add_adapter("unavailable", Box::new(failing))
            .unwrap();
        supervisor.connect_all();
        let actor =
            AsyncAdapterSupervisor::start(supervisor, AsyncAdapterSupervisorConfig::new(1, 8, 1))
                .unwrap();
        let before = actor.handle().source_metrics().await.unwrap();
        assert_eq!(before[0].active_recovery, Some(Stage::TransportRecovery));
        let report = actor.shutdown().await.unwrap();
        let source = report.source_metrics[0];
        assert_eq!(source.readiness, Ready::Stopped);
        assert_eq!(source.recoveries_cancelled, 1);
        assert_eq!(source.recoveries_completed, 0);
        assert_eq!(source.active_recovery, None);
        assert_eq!(source.histogram(Stage::TransportRecovery).count, 0);
    }
}
