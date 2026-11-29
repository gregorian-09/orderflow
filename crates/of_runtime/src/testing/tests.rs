/// Unit tests for runtime supervision, lifecycle, and orchestration contracts.
///
/// Deterministic adapters and signals exercise health aggregation, event routing, restart budgets,
/// and other engine behavior through controlled inputs. Venue-specific recovery journeys live in
/// dedicated integration tests.
///
/// Test cases include `adapter_supervisor_aggregates_health_and_routes_events`,
/// `adapter_supervisor_rejects_duplicate_and_empty_ids`,
/// `adapter_supervisor_applies_deterministic_restart_budget`,
/// `adapter_supervisor_resets_restart_budget_after_reconnect`, among related boundary cases. The
/// file is grouped under `crates/of_runtime/src/testing` beside `subscription_audit_tests`; the
/// enclosing directory separates this responsibility from adjacent module concerns.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use of_adapters::{
        AdapterConfig, AdapterConnectionState, AdapterError, AdapterHealth, AdapterResult,
        AdapterRuntimeMode, CredentialsRef, MarketDataAdapter, MockAdapter, ProviderKind, RawEvent,
        SubscribeReq,
    };
    use of_core::{BookAction, BookUpdate, DataQualityFlags, Side, SignalState, SymbolId, TradePrint};
    use of_persist::{
        BoundedMarketDataWalWriter, BoundedMarketDataWriterConfig,
        FileMarketDataCheckpointStore, MarketDataCheckpoint, MarketDataCheckpointConfig,
        MarketDataCheckpointKind, MarketDataPersistenceFailureAction, MarketDataWalRecordKind,
        MarketDataWalSequence, MarketDataWalSyncPolicy, RollingStore, SegmentedMarketDataWal,
        SegmentedMarketDataWalConfig, StoredEvent,
    };
    use of_signals::DeltaMomentumSignal;

    use super::*;

    #[test]
    fn adapter_supervisor_aggregates_health_and_routes_events() {
        let mut primary = MockAdapter::default();
        primary.push_event(RawEvent::Trade(TradePrint {
            symbol: SymbolId {
                venue: "CME".to_owned(),
                symbol: "ESM6".to_owned(),
            },
            price: 5_000,
            size: 1,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1,
            ts_recv_ns: 2,
        }));
        let mut supervisor = AdapterSupervisor::with_config(
            AdapterSupervisorConfig::new().with_minimum_healthy(2),
        );
        let primary_handle = supervisor
            .add_adapter("primary", Box::new(primary))
            .expect("add primary");
        let failing_handle = supervisor
            .add_adapter("secondary", Box::new(FailingAdapter::default()))
            .expect("add secondary");

        let connected = supervisor.connect_all();
        assert_eq!(connected.aggregate, AdapterAggregateHealth::Healthy);
        assert_eq!(connected.healthy_adapters, 2);
        assert!(connected.is_available());

        let mut events = Vec::new();
        let polled = supervisor.poll_all(&mut events);
        assert_eq!(polled.aggregate, AdapterAggregateHealth::Unavailable);
        assert_eq!(polled.healthy_adapters, 1);
        assert!(!polled.is_available());
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].adapter, primary_handle);
        assert!(matches!(events[0].event, RawEvent::Trade(_)));
        let secondary = &polled.adapters[failing_handle.index()];
        assert_eq!(secondary.state, SupervisedAdapterState::Degraded);
        assert_eq!(secondary.poll_errors, 1);
        assert_eq!(supervisor.adapter_id(primary_handle), Some("primary"));
    }

    #[test]
    fn adapter_supervisor_rejects_duplicate_and_empty_ids() {
        let mut supervisor = AdapterSupervisor::new();
        assert_eq!(
            supervisor.add_adapter(" ", Box::new(MockAdapter::default())),
            Err(AdapterSupervisorError::EmptyId)
        );
        supervisor
            .add_adapter("primary", Box::new(MockAdapter::default()))
            .expect("add primary");
        assert_eq!(
            supervisor.add_adapter("primary", Box::new(MockAdapter::default())),
            Err(AdapterSupervisorError::DuplicateId("primary".to_owned()))
        );
    }

    #[test]
    fn adapter_supervisor_applies_deterministic_restart_budget() {
        let clock = ManualRuntimeClock::new(0);
        let policy = AdapterRestartPolicy::new(2, 10, 20);
        assert_eq!(policy.delay_ms_for_attempt(1), Some(10));
        assert_eq!(policy.delay_ms_for_attempt(2), Some(20));
        assert_eq!(policy.delay_ms_for_attempt(3), None);

        let mut supervisor = AdapterSupervisor::new()
            .with_restart_policy(policy)
            .with_clock(clock.clone());
        supervisor
            .add_adapter("unavailable", Box::new(ConnectFailAdapter))
            .expect("add adapter");

        let initial = supervisor.connect_all();
        assert_eq!(initial.aggregate, AdapterAggregateHealth::Unavailable);
        assert_eq!(initial.restart_statuses[0].restart_attempts, 1);
        assert_eq!(initial.restart_statuses[0].next_restart_ns, Some(10_000_000));

        let mut events = Vec::new();
        supervisor.poll_all(&mut events);
        assert_eq!(supervisor.snapshot().restart_statuses[0].restart_attempts, 1);

        clock.set_now_ns(10_000_000);
        supervisor.poll_all(&mut events);
        assert_eq!(supervisor.snapshot().restart_statuses[0].restart_attempts, 2);
        assert_eq!(supervisor.snapshot().restart_statuses[0].next_restart_ns, Some(30_000_000));

        clock.set_now_ns(30_000_000);
        let exhausted = supervisor.poll_all(&mut events);
        assert!(exhausted.restart_statuses[0].restart_exhausted);
        assert_eq!(exhausted.restart_statuses[0].next_restart_ns, None);
        assert_eq!(exhausted.restart_exhausted_adapters, 1);
    }

    #[test]
    fn adapter_supervisor_resets_restart_budget_after_reconnect() {
        let clock = ManualRuntimeClock::new(0);
        let policy = AdapterRestartPolicy::new(2, 10, 20);
        let mut supervisor = AdapterSupervisor::new()
            .with_restart_policy(policy)
            .with_clock(clock.clone());
        supervisor
            .add_adapter(
                "eventually-available",
                Box::new(ConnectOnceFailAdapter {
                    failures_remaining: 1,
                    connected: false,
                }),
            )
            .expect("add adapter");

        let initial = supervisor.connect_all();
        assert_eq!(initial.restart_statuses[0].restart_attempts, 1);
        assert_eq!(initial.adapters[0].state, SupervisedAdapterState::Failed);

        clock.set_now_ns(10_000_000);
        let mut events = Vec::new();
        let reconnected = supervisor.poll_all(&mut events);
        assert_eq!(reconnected.adapters[0].state, SupervisedAdapterState::Streaming);
        assert_eq!(reconnected.restart_statuses[0].restart_attempts, 0);
        assert_eq!(reconnected.restart_statuses[0].next_restart_ns, None);
        assert!(!reconnected.restart_statuses[0].restart_exhausted);
    }

    #[test]
    fn engine_preserves_unwind_safety_auto_traits() {
        fn assert_unwind_safe<T: std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}

        assert_unwind_safe::<Engine<MockAdapter, DeltaMomentumSignal>>();
    }

    #[test]
    fn runtime_readiness_requires_an_explicit_market_data_barrier() {
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        assert_eq!(engine.readiness(), RuntimeReadiness::Stopped);
        engine.start().expect("start");
        assert_eq!(engine.readiness(), RuntimeReadiness::Synchronizing);
        assert!(engine.health_json().contains("\"runtime_readiness\":\"synchronizing\""));

        engine.mark_market_data_ready().expect("ready barrier");
        assert_eq!(engine.readiness(), RuntimeReadiness::MarketDataReady);

        engine.begin_recovery().expect("begin recovery");
        assert_eq!(engine.readiness(), RuntimeReadiness::Recovering);
        engine.mark_market_data_ready().expect("recovery barrier");
        assert_eq!(engine.readiness(), RuntimeReadiness::MarketDataReady);

        engine.fail_closed().expect("fail closed");
        assert_eq!(engine.readiness(), RuntimeReadiness::FailedClosed);
        assert!(matches!(
            engine.poll_once(DataQualityFlags::NONE),
            Err(RuntimeError::NotStarted)
        ));

        engine.start().expect("restart");
        assert_eq!(engine.readiness(), RuntimeReadiness::Synchronizing);
    }

    #[test]
    fn quality_flags_demote_market_data_readiness() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start");
        engine.mark_market_data_ready().expect("ready barrier");
        engine
            .ingest_trade(
                TradePrint {
                    symbol,
                    price: 505000,
                    size: 1,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 2,
                },
                DataQualityFlags::SEQUENCE_GAP,
            )
            .expect("trade ingest");

        assert_eq!(engine.readiness(), RuntimeReadiness::Degraded);
        assert!(engine
            .health_json()
            .contains("\"runtime_readiness\":\"degraded\""));
        engine.begin_recovery().expect("begin recovery");
        assert_eq!(engine.readiness(), RuntimeReadiness::Recovering);
        assert!(engine.mark_market_data_ready().is_err());
    }

    #[test]
    fn manual_runtime_clock_makes_stale_supervision_deterministic() {
        let clock = ManualRuntimeClock::new(1_000_000_000);
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        )
        .with_clock(clock.clone());

        engine.start().expect("start");
        engine
            .configure_external_feed(ExternalFeedPolicy {
                stale_after_ms: 1_000,
                enforce_sequence: true,
            })
            .expect("configure external feed");
        engine
            .ingest_trade(
                TradePrint {
                    symbol,
                    price: 505000,
                    size: 1,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 2,
                },
                DataQualityFlags::NONE,
            )
            .expect("trade ingest");

        assert_eq!(engine.current_quality_flags_bits(), 0);
        clock.advance_ns(1_000_000_001);
        engine.external_health_tick().expect("health tick");
        assert_ne!(
            engine.current_quality_flags_bits() & DataQualityFlags::STALE_FEED.bits(),
            0
        );
    }

    #[test]
    fn manual_runtime_clock_controls_circuit_breaker_cooldown() {
        let clock = ManualRuntimeClock::new(10_000_000_000);
        let mut engine = Engine::new(
            EngineConfig::default(),
            FailingAdapter::default(),
            DeltaMomentumSignal::new(5),
        )
        .with_clock(clock.clone())
        .with_circuit_breaker(1, 1_000);

        engine.start().expect("start");
        engine
            .subscribe(
                SymbolId {
                    venue: "CME".to_string(),
                    symbol: "ESM6".to_string(),
                },
                10,
            )
            .expect("subscribe");
        assert!(!engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("adapter failure")
            .is_circuit_open());
        assert!(engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("circuit should be open")
            .is_circuit_open());

        clock.advance_ns(1_000_000_001);
        assert!(!engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("adapter should be tried after cooldown")
            .is_circuit_open());
    }

    #[test]
    fn engine_processes_trade_and_updates_snapshots() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };

        let mut adapter = MockAdapter::default();
        adapter.push_event(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price: 505000,
            size: 10,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1,
            ts_recv_ns: 2,
        }));

        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine.poll_once(DataQualityFlags::NONE).expect("poll failed");

        let analytics = engine.analytics_snapshot(&symbol).expect("analytics missing");
        assert_eq!(analytics.delta, 10);

        let signal = engine.signal_snapshot(&symbol).expect("signal missing");
        assert_eq!(signal.state, SignalState::LongBias);

        let explanation = engine
            .signal_explanation_json(&symbol)
            .expect("signal explanation missing");
        assert!(explanation.contains("\"module_id\":\"delta_momentum_v1\""));
        assert!(explanation.contains("\"state\":\"long_bias\""));
        assert!(explanation.contains("\"reason_code\":\"delta_momentum_positive\""));
        assert!(explanation.contains("\"inputs\":[{\"name\":\"delta\",\"value\":10}]"));

        let metrics = engine.signal_metrics_json();
        assert!(metrics.contains("\"schema_version\":1"));
        assert!(metrics.contains("\"signal_symbols\":1"));
        assert!(metrics.contains("\"explanation_symbols\":1"));
        assert!(metrics.contains("\"long_bias\":1"));
        assert!(metrics.contains("\"directional\":1"));
        assert!(metrics.contains("\"average_confidence_bps\":500"));
        assert!(metrics.contains("\"latest_explanation_coverage_bps\":10000"));
    }

    #[test]
    fn runtime_metrics_capture_poll_processing_and_prometheus_export() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = MockAdapter::default();
        adapter.push_event(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price: 505000,
            size: 1,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1,
            ts_recv_ns: 2,
        }));

        let clock = ManualRuntimeClock::new(10_000);
        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        )
        .with_clock(clock);
        engine.start().expect("start");
        engine.subscribe(symbol, 10).expect("subscribe");
        assert_eq!(engine.poll_once(DataQualityFlags::NONE).expect("poll"), 1);

        let snapshot = engine.runtime_metrics();
        assert_eq!(snapshot.polls, 1);
        assert_eq!(snapshot.poll_errors, 0);
        assert_eq!(snapshot.processed_events, 1);
        assert_eq!(snapshot.event_processing_latency.count, 1);
        assert_eq!(snapshot.poll_latency.count, 1);
        assert_eq!(snapshot.event_processing_latency.buckets[0], 1);
        assert_eq!(snapshot.poll_latency.buckets[0], 1);

        let prometheus = engine.metrics_prometheus();
        assert!(prometheus.contains("orderflow_runtime_processed_events_total 1"));
        assert!(prometheus.contains(
            "orderflow_runtime_event_processing_latency_nanoseconds_bucket{le=\"+Inf\"} 1"
        ));
        assert!(!prometheus.contains("symbol="));
        assert!(!prometheus.contains("sequence="));
    }

    #[test]
    fn deterministic_fault_plan_injects_duplicate_batch_and_reports_it() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = MockAdapter::default();
        adapter.push_event(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price: 505000,
            size: 1,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1,
            ts_recv_ns: 2,
        }));
        let plan = RuntimeFaultPlan::new()
            .with_fault(1, RuntimeFault::DuplicateEvents)
            .expect("valid fault plan");
        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        )
        .with_fault_plan(plan);
        engine.start().expect("start");
        engine.subscribe(symbol, 10).expect("subscribe");

        assert_eq!(engine.poll_once(DataQualityFlags::NONE).expect("poll"), 2);
        let report = engine.fault_injection_report();
        assert_eq!(report.polls, 1);
        assert_eq!(report.faults_applied, 1);
        assert_eq!(report.duplicated_events, 1);
        assert_eq!(engine.runtime_metrics().processed_events, 2);
    }

    #[test]
    fn state_hash_is_stable_and_excludes_runtime_clock_observations() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let build_engine = |clock_ns| {
            let mut adapter = MockAdapter::default();
            adapter.push_event(RawEvent::Trade(TradePrint {
                symbol: symbol.clone(),
                price: 505000,
                size: 1,
                aggressor_side: Side::Ask,
                sequence: 1,
                ts_exchange_ns: 1,
                ts_recv_ns: 2,
            }));
            let mut engine = Engine::new(
                EngineConfig::default(),
                adapter,
                DeltaMomentumSignal::new(5),
            )
            .with_clock(ManualRuntimeClock::new(clock_ns));
            engine.start().expect("start");
            engine.subscribe(symbol.clone(), 10).expect("subscribe");
            engine.poll_once(DataQualityFlags::NONE).expect("poll");
            engine
        };

        let first = build_engine(100);
        let second = build_engine(200);
        assert_eq!(first.state_hash(), second.state_hash());
        assert_eq!(first.state_hash().to_hex().len(), 64);
        assert_eq!(first.state_hash_hex(), first.state_hash().to_hex());
    }

    #[test]
    fn fault_plan_rejects_ambiguous_zero_values() {
        assert_eq!(
            RuntimeFaultPlan::new().with_fault(0, RuntimeFault::AdapterPollFailure),
            Err(RuntimeFaultPlanError::ZeroPoll)
        );
        assert_eq!(
            RuntimeFaultPlan::new().with_fault(
                1,
                RuntimeFault::SequenceGap { advance_by: 0 }
            ),
            Err(RuntimeFaultPlanError::ZeroSequenceAdvance)
        );
        assert_eq!(
            RuntimeFaultPlan::new().with_fault(
                1,
                RuntimeFault::StaleTimestamp { age_ns: 0 }
            ),
            Err(RuntimeFaultPlanError::ZeroStaleAge)
        );
    }

    #[test]
    fn engine_ingests_external_events_and_updates_snapshots() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .ingest_book(
                BookUpdate {
                    symbol: symbol.clone(),
                    side: Side::Bid,
                    level: 0,
                    price: 504900,
                    size: 20,
                    action: BookAction::Upsert,
                    sequence: 1,
                    ts_exchange_ns: 10,
                    ts_recv_ns: 11,
                },
                DataQualityFlags::NONE,
            )
            .expect("book ingest failed");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505000,
                    size: 7,
                    aggressor_side: Side::Ask,
                    sequence: 2,
                    ts_exchange_ns: 12,
                    ts_recv_ns: 13,
                },
                DataQualityFlags::ADAPTER_DEGRADED,
            )
            .expect("trade ingest failed");

        let analytics = engine.analytics_snapshot(&symbol).expect("analytics missing");
        assert_eq!(analytics.delta, 7);
        let signal = engine.signal_snapshot(&symbol).expect("signal missing");
        assert_eq!(signal.state, SignalState::Blocked);
        assert_eq!(signal.quality_flags, DataQualityFlags::ADAPTER_DEGRADED.bits());
        assert_eq!(signal.reason, "blocked_by_quality_gate");
        assert_eq!(engine.last_events().len(), 1);
    }

    #[test]
    fn engine_materializes_book_snapshot_from_updates() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .ingest_book(
                BookUpdate {
                    symbol: symbol.clone(),
                    side: Side::Bid,
                    level: 0,
                    price: 504900,
                    size: 20,
                    action: BookAction::Upsert,
                    sequence: 1,
                    ts_exchange_ns: 10,
                    ts_recv_ns: 11,
                },
                DataQualityFlags::NONE,
            )
            .expect("bid ingest failed");
        engine
            .ingest_book(
                BookUpdate {
                    symbol: symbol.clone(),
                    side: Side::Ask,
                    level: 1,
                    price: 505100,
                    size: 12,
                    action: BookAction::Upsert,
                    sequence: 2,
                    ts_exchange_ns: 12,
                    ts_recv_ns: 13,
                },
                DataQualityFlags::NONE,
            )
            .expect("ask ingest failed");
        engine
            .ingest_book(
                BookUpdate {
                    symbol: symbol.clone(),
                    side: Side::Bid,
                    level: 0,
                    price: 0,
                    size: 0,
                    action: BookAction::Delete,
                    sequence: 3,
                    ts_exchange_ns: 14,
                    ts_recv_ns: 15,
                },
                DataQualityFlags::NONE,
            )
            .expect("delete ingest failed");

        let snapshot = engine.book_snapshot(&symbol).expect("book snapshot missing");
        assert!(snapshot.bids.is_empty());
        assert_eq!(snapshot.asks.len(), 1);
        assert_eq!(snapshot.asks[0].level, 1);
        assert_eq!(snapshot.asks[0].price, 505100);
        assert_eq!(snapshot.asks[0].size, 12);
        assert_eq!(snapshot.last_sequence, 3);
        assert_eq!(snapshot.ts_exchange_ns, 14);
        assert_eq!(snapshot.ts_recv_ns, 15);
        assert!(engine.metrics_json().contains("\"symbols\":1"));
    }

    #[test]
    fn engine_exposes_derived_analytics_snapshot() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505000,
                    size: 10,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 2,
                },
                DataQualityFlags::NONE,
            )
            .expect("trade 1");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 504900,
                    size: 5,
                    aggressor_side: Side::Bid,
                    sequence: 2,
                    ts_exchange_ns: 3,
                    ts_recv_ns: 4,
                },
                DataQualityFlags::NONE,
            )
            .expect("trade 2");

        let derived = engine
            .derived_analytics_snapshot(&symbol)
            .expect("derived analytics missing");
        assert_eq!(derived.total_volume, 15);
        assert_eq!(derived.trade_count, 2);
        assert_eq!(derived.average_trade_size, 7);
        assert_eq!(derived.vwap, 504966);
        assert_eq!(derived.imbalance_bps, 3333);
    }

    #[test]
    fn engine_exposes_session_candle_snapshot() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505000,
                    size: 10,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 10,
                    ts_recv_ns: 11,
                },
                DataQualityFlags::NONE,
            )
            .expect("trade 1");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 504900,
                    size: 5,
                    aggressor_side: Side::Bid,
                    sequence: 2,
                    ts_exchange_ns: 20,
                    ts_recv_ns: 21,
                },
                DataQualityFlags::NONE,
            )
            .expect("trade 2");

        let candle = engine
            .session_candle_snapshot(&symbol)
            .expect("session candle missing");
        assert_eq!(candle.open, 505000);
        assert_eq!(candle.high, 505000);
        assert_eq!(candle.low, 504900);
        assert_eq!(candle.close, 504900);
        assert_eq!(candle.trade_count, 2);
        assert_eq!(candle.first_ts_exchange_ns, 10);
        assert_eq!(candle.last_ts_exchange_ns, 20);
    }

    #[test]
    fn engine_exposes_interval_candle_snapshot() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        for (price, size, side, seq, ts) in [
            (505000, 10, Side::Ask, 1u64, 10u64),
            (504900, 5, Side::Bid, 2u64, 40u64),
            (505100, 8, Side::Ask, 3u64, 100u64),
        ] {
            engine
                .ingest_trade(
                    TradePrint {
                        symbol: symbol.clone(),
                        price,
                        size,
                        aggressor_side: side,
                        sequence: seq,
                        ts_exchange_ns: ts,
                        ts_recv_ns: ts + 1,
                    },
                    DataQualityFlags::NONE,
                )
                .expect("trade ingest");
        }

        let candle = engine
            .interval_candle_snapshot(&symbol, 70)
            .expect("interval candle missing");
        assert_eq!(candle.window_ns, 70);
        assert_eq!(candle.open, 504900);
        assert_eq!(candle.high, 505100);
        assert_eq!(candle.low, 504900);
        assert_eq!(candle.close, 505100);
        assert_eq!(candle.trade_count, 2);
        assert_eq!(candle.total_volume, 13);
        assert_eq!(candle.vwap, 505023);
        assert_eq!(candle.first_ts_exchange_ns, 40);
        assert_eq!(candle.last_ts_exchange_ns, 100);
    }

    #[test]
    fn external_supervisor_sets_sequence_and_order_flags() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .configure_external_feed(ExternalFeedPolicy {
                stale_after_ms: 0,
                enforce_sequence: true,
            })
            .expect("configure external feed");

        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505000,
                    size: 1,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 1,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest seq1");
        let s1 = engine.signal_snapshot(&symbol).expect("signal 1");
        assert_eq!(s1.quality_flags, 0);

        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505001,
                    size: 1,
                    aggressor_side: Side::Ask,
                    sequence: 3,
                    ts_exchange_ns: 2,
                    ts_recv_ns: 2,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest seq3");
        let s2 = engine.signal_snapshot(&symbol).expect("signal 2");
        assert!(s2.quality_flags & DataQualityFlags::SEQUENCE_GAP.bits() != 0);

        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505002,
                    size: 1,
                    aggressor_side: Side::Ask,
                    sequence: 2,
                    ts_exchange_ns: 3,
                    ts_recv_ns: 3,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest seq2");
        let s3 = engine.signal_snapshot(&symbol).expect("signal 3");
        assert!(s3.quality_flags & DataQualityFlags::OUT_OF_ORDER.bits() != 0);
    }

    #[test]
    fn external_supervisor_reconnecting_and_stale_flags_affect_health() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .configure_external_feed(ExternalFeedPolicy {
                stale_after_ms: 1,
                enforce_sequence: true,
            })
            .expect("configure external feed");

        engine
            .set_external_reconnecting(true)
            .expect("set reconnecting true");
        let degraded = engine.health_json();
        assert!(degraded.contains(&format!(
            "\"quality_flags\":{}",
            DataQualityFlags::ADAPTER_DEGRADED.bits()
        )));
        assert!(degraded.contains("\"quality_flags_detail\":[\"ADAPTER_DEGRADED\"]"));
        assert!(degraded.contains("\"external_feed_reconnecting\":true"));

        engine
            .set_external_reconnecting(false)
            .expect("set reconnecting false");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 505000,
                    size: 1,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 1,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest");
        std::thread::sleep(std::time::Duration::from_millis(3));
        engine.external_health_tick().expect("health tick");
        let stale = engine.health_json();
        assert!(stale.contains(&format!(
            "\"quality_flags\":{}",
            DataQualityFlags::STALE_FEED.bits()
        )));
        assert!(stale.contains("\"quality_flags_detail\":[\"STALE_FEED\"]"));
        assert!(stale.contains("\"external_last_ingest_ns\":"));
    }

    #[test]
    fn default_builder_wires_mock_provider() {
        let cfg = EngineConfig {
            adapter: AdapterConfig {
                provider: ProviderKind::Mock,
                ..AdapterConfig::default()
            },
            ..EngineConfig::default()
        };
        let mut engine = build_default_engine(cfg).expect("build should work");
        engine.start().expect("start should work");
        let metrics = engine.metrics_json();
        assert!(metrics.contains("\"started\":true"));
        assert!(metrics.contains("\"adapter_protocol_info\""));
        assert!(metrics.contains("\"health_seq\":"));
        assert!(metrics.contains("\"quality_flags_detail\":"));
        assert!(metrics.contains("\"adapters\":[{"));
        assert!(metrics.contains("\"provider_id\":\"mock\""));
        assert!(metrics.contains("\"healthy\":true"));
        assert!(metrics.contains("\"capabilities\":{"));
    }

    #[test]
    fn adapter_inventory_and_status_expose_active_provider() {
        let mut engine = build_default_engine(EngineConfig {
            adapter: AdapterConfig {
                endpoint: Some(
                    "mock://user:secret@local-adapter/private?token=hidden".to_string(),
                ),
                app_name: Some("status-test".to_string()),
                ..AdapterConfig::default()
            },
            ..EngineConfig::default()
        })
        .expect("build should work");
        let inventory = engine.adapter_inventory_json();
        assert!(inventory.contains("\"schema_version\":1"));
        assert!(inventory.contains("\"provider_id\":\"mock\""));
        assert!(inventory.contains("\"compiled_count\":"));
        assert!(inventory.contains("\"active\":true"));
        assert!(inventory.contains("\"supports_backpressure\":"));
        assert!(inventory.contains("\"supports_raw_capture\":"));
        assert!(inventory.contains("\"supports_fixture_replay\":"));
        assert!(inventory.contains("\"supports_stale_detection\":"));
        assert!(inventory.contains("\"supports_latency_metrics\":"));

        let status = engine.adapter_status();
        assert_eq!(status.descriptor.provider, ProviderKind::Mock);
        assert!(!status.started);
        assert!(!status.health.connected);
        assert_eq!(status.operational.mode, AdapterRuntimeMode::Mock);
        assert_eq!(
            status.operational.connection_state,
            AdapterConnectionState::Disconnected
        );
        assert_eq!(
            status.operational.endpoint_redacted.as_deref(),
            Some("mock://local-adapter")
        );

        engine.start().expect("start should work");
        let active = engine.active_adapter_status_json();
        assert!(active.contains("\"provider_id\":\"mock\""));
        assert!(active.contains("\"started\":true"));
        assert!(active.contains("\"connected\":true"));
        assert!(active.contains("\"healthy\":true"));
        assert!(active.contains("\"mode\":\"mock\""));
        assert!(active.contains("\"connection_state\":\"streaming\""));
        assert!(active.contains("\"endpoint_redacted\":\"mock://local-adapter\""));
        assert!(active.contains("\"app_name\":\"status-test\""));
        assert!(active.contains("\"subscribed_symbols\":[]"));
        assert!(!active.contains("secret"));
        assert!(!active.contains("token"));
        assert!(!active.contains("private"));
        assert!(active.contains("\"capabilities\":{"));
        assert!(active.contains("\"supports_backpressure\":"));
        assert!(active.contains("\"supports_raw_capture\":"));
    }

    #[test]
    fn global_adapter_inventory_json_lists_known_adapters() {
        let inventory = adapter_inventory_json();
        assert!(inventory.contains("\"total_count\":4"));
        assert!(inventory.contains("\"provider_id\":\"mock\""));
        assert!(inventory.contains("\"provider_id\":\"rithmic\""));
        assert!(inventory.contains("\"provider_id\":\"cqg\""));
        assert!(inventory.contains("\"provider_id\":\"binance\""));
    }

    #[test]
    fn signal_descriptor_inventory_json_lists_built_ins() {
        let inventory = signal_descriptor_inventory_json();
        assert!(inventory.contains("\"schema_version\":1"));
        assert!(inventory.contains("\"signals\":["));
        assert!(inventory.contains("\"id\":\"delta_momentum_v1\""));
        assert!(inventory.contains("\"output_semantics\":\"directional_bias\""));

        let engine = build_default_engine(EngineConfig::default()).expect("build should work");
        assert_eq!(engine.signal_descriptor_inventory_json(), inventory);
    }

    #[test]
    fn health_and_metrics_include_additive_observability_fields() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );

        engine.start().expect("start failed");
        engine.subscribe(symbol.clone(), 10).expect("sub failed");
        engine
            .configure_external_feed(ExternalFeedPolicy {
                stale_after_ms: 15_000,
                enforce_sequence: true,
            })
            .expect("configure external feed");
        engine
            .ingest_trade(
                TradePrint {
                    symbol,
                    price: 505000,
                    size: 2,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 11,
                    ts_recv_ns: 12,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest trade");

        let health = engine.health_json();
        assert!(health.contains("\"tracked_symbols\":1"));
        assert!(health.contains("\"processed_events\":1"));
        assert!(health.contains("\"external_feed_enabled\":true"));
        assert!(health.contains("\"external_sequence_enforced\":true"));
        assert!(health.contains("\"quality_flags_detail\":[]"));

        let metrics = engine.metrics_json();
        assert!(metrics.contains("\"book_symbols\":0"));
        assert!(metrics.contains("\"analytics_symbols\":1"));
        assert!(metrics.contains("\"signal_symbols\":1"));
        assert!(metrics.contains("\"external_trade_sequence_symbols\":1"));
        assert!(metrics.contains("\"external_book_sequence_symbols\":0"));
        assert!(metrics.contains("\"external_last_ingest_ns\":"));
    }

    #[test]
    fn parses_toml_file_config() {
        let path = write_temp_file(
            "runtime_cfg.toml",
            r#"
instance_id = "from_toml"
enable_persistence = true
signal_threshold = 250
provider = "mock"
data_root = "data_local"
audit_log_path = "audit/local.log"
"#,
        );

        let cfg = load_engine_config_from_path(path.to_str().expect("valid path"))
            .expect("toml parse should work");
        assert_eq!(cfg.instance_id, "from_toml");
        assert!(cfg.enable_persistence);
        assert_eq!(cfg.signal_threshold, 250);
        assert_eq!(cfg.data_root, "data_local");
        assert_eq!(cfg.audit_log_path, "audit/local.log");
        assert!(matches!(cfg.adapter.provider, ProviderKind::Mock));
    }

    #[test]
    fn validates_non_mock_requires_env_refs() {
        let cfg = EngineConfig {
            adapter: AdapterConfig {
                provider: ProviderKind::Cqg,
                endpoint: Some("cqg://example".to_string()),
                credentials: Some(CredentialsRef {
                    key_id_env: "OF_TEST_MISSING_KEY".to_string(),
                    secret_env: "OF_TEST_MISSING_SECRET".to_string(),
                }),
                ..AdapterConfig::default()
            },
            ..EngineConfig::default()
        };

        let err = validate_startup_config(&cfg).expect_err("missing env vars should fail");
        assert!(format!("{err}").contains("missing required env var"));
    }

    #[test]
    fn parses_binance_provider_without_credentials() {
        let path = write_temp_file(
            "runtime_cfg_binance.toml",
            r#"
instance_id = "from_toml_binance"
provider = "binance"
endpoint = "mock://binance"
"#,
        );
        let cfg = load_engine_config_from_path(path.to_str().expect("valid path"))
            .expect("toml parse should work");
        assert!(matches!(cfg.adapter.provider, ProviderKind::Binance));
        validate_startup_config(&cfg).expect("binance should not require creds");
    }

    #[test]
    fn parses_nested_toml_config_strictly() {
        let path = write_temp_file(
            "runtime_cfg_nested.toml",
            r#"
instance_id = "strict_toml"
enable_persistence = true
signal_threshold = 300
data_root = "strict_data"
audit_log_path = "audit/strict.log"
audit_redact_tokens = ["secret", "token"]

[adapter]
provider = "cqg"
endpoint = "wss://demoapi.cqg.com/feed"
app_name = "strict-runtime"

[adapter.credentials]
key_id_env = "OF_STRICT_KEY"
secret_env = "OF_STRICT_SECRET"
"#,
        );

        let cfg = load_engine_config_from_path(path.to_str().expect("valid path"))
            .expect("strict toml parse should work");
        assert_eq!(cfg.instance_id, "strict_toml");
        assert!(cfg.enable_persistence);
        assert_eq!(cfg.signal_threshold, 300);
        assert_eq!(cfg.audit_redact_tokens, vec!["secret", "token"]);
        assert!(matches!(cfg.adapter.provider, ProviderKind::Cqg));
        assert_eq!(
            cfg.adapter.endpoint.as_deref(),
            Some("wss://demoapi.cqg.com/feed")
        );
        assert_eq!(cfg.adapter.app_name.as_deref(), Some("strict-runtime"));
        let creds = cfg.adapter.credentials.expect("credentials");
        assert_eq!(creds.key_id_env, "OF_STRICT_KEY");
        assert_eq!(creds.secret_env, "OF_STRICT_SECRET");

        let report = load_engine_config_report_from_path(path.to_str().expect("valid path"))
            .expect("strict report should work");
        assert_eq!(report.format, "toml");
        assert_eq!(report.compatibility_mode, ConfigCompatibilityMode::Strict);
        assert!(!report.used_legacy_fallback());
        assert!(report.warning.is_none());
    }

    #[test]
    fn parses_nested_json_config_strictly() {
        let path = write_temp_file(
            "runtime_cfg_nested.json",
            r#"{
  "instance_id": "strict_json",
  "signal_threshold": 175,
  "audit_redact_tokens": ["secret", "password"],
  "adapter": {
    "provider": "binance",
    "endpoint": "wss://stream.binance.com:9443/ws",
    "app_name": "strict-json-runtime"
  }
}"#,
        );

        let cfg = load_engine_config_from_path(path.to_str().expect("valid path"))
            .expect("strict json parse should work");
        assert_eq!(cfg.instance_id, "strict_json");
        assert_eq!(cfg.signal_threshold, 175);
        assert_eq!(cfg.audit_redact_tokens, vec!["secret", "password"]);
        assert!(matches!(cfg.adapter.provider, ProviderKind::Binance));
        assert_eq!(
            cfg.adapter.endpoint.as_deref(),
            Some("wss://stream.binance.com:9443/ws")
        );
        assert_eq!(cfg.adapter.app_name.as_deref(), Some("strict-json-runtime"));

        let report = load_engine_config_report_from_path(path.to_str().expect("valid path"))
            .expect("strict report should work");
        assert_eq!(report.format, "json");
        assert_eq!(report.compatibility_mode, ConfigCompatibilityMode::Strict);
        assert!(!report.used_legacy_fallback());
        assert!(report.warning.is_none());
    }

    #[test]
    fn legacy_fallback_still_accepts_flat_json_like_shape() {
        let path = write_temp_file(
            "runtime_cfg_legacy.json",
            "{\n\"instance_id\": \"legacy_json\",\n\"provider\": \"mock\",\n\"signal_threshold\": \"250\",\n\"audit_redact_tokens\": \"secret,token\"\n}\n",
        );

        let cfg = load_engine_config_from_path(path.to_str().expect("valid path"))
            .expect("legacy fallback should still work");
        assert_eq!(cfg.instance_id, "legacy_json");
        assert!(matches!(cfg.adapter.provider, ProviderKind::Mock));
        assert_eq!(cfg.signal_threshold, 250);
        assert_eq!(cfg.audit_redact_tokens, vec!["secret", "token"]);

        let report = load_engine_config_report_from_path(path.to_str().expect("valid path"))
            .expect("legacy report should still work");
        assert_eq!(report.format, "json");
        assert_eq!(report.compatibility_mode, ConfigCompatibilityMode::LegacyFallback);
        assert!(report.used_legacy_fallback());
        assert!(report.warning.as_deref().unwrap_or("").contains("legacy json fallback"));
    }

    #[test]
    fn audit_log_rotates_and_redacts() {
        let base = temp_dir("audit_rotate");
        let audit_path = base.join("audit.log");
        let data_root = base.join("data");

        let mut engine = build_default_engine(EngineConfig {
            instance_id: "audit-test".to_string(),
            enable_persistence: false,
            data_root: data_root.to_string_lossy().to_string(),
            audit_log_path: audit_path.to_string_lossy().to_string(),
            audit_max_bytes: 300,
            audit_max_files: 2,
            audit_redact_tokens: vec!["token".to_string()],
            data_retention_max_bytes: 1024,
            data_retention_max_age_secs: 60,
            adapter: AdapterConfig::default(),
            signal_threshold: 100,
        })
        .expect("engine build should work");

        engine.start().expect("start should work");
        for i in 0..12 {
            engine
                .subscribe(
                    SymbolId {
                        venue: "CME".to_string(),
                        symbol: format!("ES_token_{i}"),
                    },
                    10,
                )
                .expect("subscribe should work");
        }
        engine.stop();

        let current = fs::read_to_string(&audit_path).expect("current audit must exist");
        assert!(current.contains("[REDACTED]"));
        assert!(rotated_path(&audit_path, 1).exists());
    }

    #[test]
    fn reset_symbol_session_clears_analytics() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = MockAdapter::default();
        adapter.push_event(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price: 505000,
            size: 10,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 1,
            ts_recv_ns: 2,
        }));

        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        );
        engine.start().expect("start");
        engine.subscribe(symbol.clone(), 10).expect("subscribe");
        engine.poll_once(DataQualityFlags::NONE).expect("poll");
        let pre = engine.analytics_snapshot(&symbol).expect("pre");
        assert!(pre.cumulative_delta > 0);

        engine
            .reset_symbol_session(symbol.clone())
            .expect("reset session");
        let post = engine.analytics_snapshot(&symbol).expect("post");
        assert_eq!(post.delta, 0);
        assert_eq!(post.cumulative_delta, 0);
        assert_eq!(post.point_of_control, 0);
    }

    #[test]
    fn poll_backpressure_limit_marks_health_and_counts_drops() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = MockAdapter::default();
        for sequence in 1..=3 {
            adapter.push_event(RawEvent::Trade(TradePrint {
                symbol: symbol.clone(),
                price: 505000,
                size: 1,
                aggressor_side: Side::Ask,
                sequence,
                ts_exchange_ns: sequence,
                ts_recv_ns: sequence + 1,
            }));
        }

        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        )
        .with_max_events_per_poll(Some(2));

        engine.start().expect("start");
        engine.subscribe(symbol.clone(), 10).expect("subscribe");
        let err = engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("poll should report backpressure");

        assert!(err.is_backpressure());
        assert_eq!(
            err.to_string(),
            "adapter error: backpressure: drained_events=3 processed_events=2 dropped_events=1 max_events_per_poll=2"
        );
        assert_eq!(engine.last_events().len(), 2);
        let analytics = engine.analytics_snapshot(&symbol).expect("analytics");
        assert_eq!(analytics.buy_volume, 2);
        assert_eq!(engine.current_quality_flags_bits(), DataQualityFlags::ADAPTER_DEGRADED.bits());
        let metrics = engine.metrics_json();
        assert!(metrics.contains("\"max_events_per_poll\":2"));
        assert!(metrics.contains("\"backpressure_dropped_events\":1"));
    }

    #[test]
    fn fail_closed_ingress_rejects_over_limit_batch_without_partial_processing() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = MockAdapter::default();
        for sequence in 1..=3 {
            adapter.push_event(RawEvent::Trade(TradePrint {
                symbol: symbol.clone(),
                price: 505000,
                size: 1,
                aggressor_side: Side::Ask,
                sequence,
                ts_exchange_ns: sequence,
                ts_recv_ns: sequence,
            }));
        }

        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        )
        .with_max_events_per_poll(Some(2))
        .with_ingress_policy(IngressPolicy::FailClosed);

        assert_eq!(engine.ingress_policy(), IngressPolicy::FailClosed);
        engine.start().expect("start");
        engine.subscribe(symbol.clone(), 10).expect("subscribe");

        let error = engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("over-limit batch should fail closed");
        assert!(error.is_backpressure());
        assert_eq!(engine.readiness(), RuntimeReadiness::FailedClosed);
        assert!(engine.last_events().is_empty());
        assert!(engine.analytics_snapshot(&symbol).is_none());
        assert!(engine.health_json().contains("\"started\":false"));
        assert!(engine
            .health_json()
            .contains("\"runtime_readiness\":\"failed_closed\""));
        assert!(engine
            .metrics_json()
            .contains("\"backpressure_dropped_events\":3"));
    }

    #[test]
    fn stop_drains_adapter_events_before_disabling_runtime() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut adapter = MockAdapter::default();
        adapter.push_event(RawEvent::Book(BookUpdate {
            symbol: symbol.clone(),
            side: Side::Bid,
            level: 0,
            price: 505000,
            size: 12,
            action: BookAction::Upsert,
            sequence: 1,
            ts_exchange_ns: 10,
            ts_recv_ns: 11,
        }));
        adapter.push_event(RawEvent::Trade(TradePrint {
            symbol: symbol.clone(),
            price: 505000,
            size: 3,
            aggressor_side: Side::Ask,
            sequence: 1,
            ts_exchange_ns: 12,
            ts_recv_ns: 13,
        }));

        let mut engine = Engine::new(
            EngineConfig::default(),
            adapter,
            DeltaMomentumSignal::new(5),
        );
        engine.start().expect("start");
        engine.subscribe(symbol.clone(), 10).expect("subscribe");

        engine.stop();

        assert_eq!(engine.last_events().len(), 1);
        match &engine.last_events()[0] {
            RawEvent::Trade(trade) => {
                assert_eq!(trade.symbol, symbol);
                assert_eq!(trade.price, 505000);
                assert_eq!(trade.size, 3);
            }
            RawEvent::Book(_) => panic!("book event should have been replaced by the trade event"),
        }
        assert_eq!(engine.analytics_snapshot(&symbol).unwrap().delta, 3);
        assert_eq!(engine.book_snapshot(&symbol).unwrap().bids[0].size, 12);
        assert!(engine.health_json().contains("\"started\":false"));
    }

    #[test]
    fn circuit_breaker_opens_after_repeated_adapter_failures() {
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            FailingAdapter::default(),
            DeltaMomentumSignal::new(5),
        )
        .with_circuit_breaker(1, 60_000);

        engine.start().expect("start");
        engine.subscribe(symbol, 10).expect("subscribe");
        let first = engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("first poll should fail from adapter");
        assert!(!first.is_circuit_open());

        let second = engine
            .poll_once(DataQualityFlags::NONE)
            .expect_err("second poll should hit open circuit");
        assert!(second.is_circuit_open());
        assert_eq!(engine.current_quality_flags_bits(), DataQualityFlags::ADAPTER_DEGRADED.bits());

        let health = engine.health_json();
        assert!(health.contains("\"adapter_total_count\":1"));
        assert!(health.contains("\"adapter_healthy_count\":0"));
        assert!(health.contains("\"runtime_health_status\":\"degraded\""));
        assert!(health.contains("\"circuit_breaker_enabled\":true"));
        assert!(health.contains("\"circuit_breaker_open\":true"));
        assert!(health.contains("\"circuit_breaker_consecutive_failures\":1"));
        assert!(health.contains("\"circuit_breaker_opened_count\":1"));

        let metrics = engine.metrics_json();
        assert!(metrics.contains("\"adapter_total_count\":1"));
        assert!(metrics.contains("\"adapter_healthy_count\":0"));
        assert!(metrics.contains("\"circuit_breaker_open\":true"));
    }

    #[test]
    fn persisted_events_replay_to_matching_runtime_state() {
        let root = temp_dir("e2e_persist_replay");
        let symbol = SymbolId {
            venue: "CME".to_string(),
            symbol: "ESM6".to_string(),
        };

        let persistence = RollingStore::new(&root).expect("store");
        let mut live = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        )
        .with_persistence(Some(persistence.clone()));
        live.start().expect("live start");
        live.subscribe(symbol.clone(), 10).expect("live subscribe");
        live.ingest_book(
            BookUpdate {
                symbol: symbol.clone(),
                side: Side::Bid,
                level: 0,
                price: 504900,
                size: 20,
                action: BookAction::Upsert,
                sequence: 1,
                ts_exchange_ns: 10,
                ts_recv_ns: 11,
            },
            DataQualityFlags::NONE,
        )
        .expect("live book");
        for (sequence, price, size, side) in [
            (2, 505000, 10, Side::Ask),
            (3, 504900, 4, Side::Bid),
            (4, 505100, 7, Side::Ask),
        ] {
            live.ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price,
                    size,
                    aggressor_side: side,
                    sequence,
                    ts_exchange_ns: sequence * 10,
                    ts_recv_ns: sequence * 10 + 1,
                },
                DataQualityFlags::NONE,
            )
            .expect("live trade");
        }

        let replay_events = persistence
            .read_events(&symbol.venue, &symbol.symbol)
            .expect("read persisted events");
        assert_eq!(replay_events.len(), 4);

        let mut replay = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        replay.start().expect("replay start");
        replay.subscribe(symbol.clone(), 10).expect("replay subscribe");
        for event in replay_events {
            match event {
                StoredEvent::Book(book) => replay
                    .ingest_book(
                        BookUpdate {
                            symbol: symbol.clone(),
                            side: book.side,
                            level: book.level,
                            price: book.price,
                            size: book.size,
                            action: book.action,
                            sequence: book.sequence,
                            ts_exchange_ns: 0,
                            ts_recv_ns: 0,
                        },
                        DataQualityFlags::NONE,
                    )
                    .expect("replay book"),
                StoredEvent::Trade(trade) => replay
                    .ingest_trade(
                        TradePrint {
                            symbol: symbol.clone(),
                            price: trade.price,
                            size: trade.size,
                            aggressor_side: trade.aggressor_side,
                            sequence: trade.sequence,
                            ts_exchange_ns: 0,
                            ts_recv_ns: 0,
                        },
                        DataQualityFlags::NONE,
                    )
                    .expect("replay trade"),
            }
        }

        let live_analytics = live.analytics_snapshot(&symbol).expect("live analytics");
        let replay_analytics = replay
            .analytics_snapshot(&symbol)
            .expect("replay analytics");
        assert_eq!(replay_analytics.delta, live_analytics.delta);
        assert_eq!(
            replay_analytics.cumulative_delta,
            live_analytics.cumulative_delta
        );
        assert_eq!(replay_analytics.buy_volume, live_analytics.buy_volume);
        assert_eq!(replay_analytics.sell_volume, live_analytics.sell_volume);
        assert_eq!(replay_analytics.last_price, live_analytics.last_price);
        assert_eq!(
            replay_analytics.point_of_control,
            live_analytics.point_of_control
        );

        let live_signal = live.signal_snapshot(&symbol).expect("live signal");
        let replay_signal = replay.signal_snapshot(&symbol).expect("replay signal");
        assert_eq!(replay_signal.state, live_signal.state);
        assert_eq!(replay_signal.confidence_bps, live_signal.confidence_bps);

        let live_book = live.book_snapshot(&symbol).expect("live book snapshot");
        let replay_book = replay.book_snapshot(&symbol).expect("replay book snapshot");
        assert_eq!(replay_book.bids, live_book.bids);
        assert_eq!(replay_book.asks, live_book.asks);
    }

    #[test]
    fn bounded_wal_live_replay_preserves_state_and_quality() {
        let root = temp_dir("bounded_wal_e2e");
        let wal_config = SegmentedMarketDataWalConfig::new(&root)
            .with_sync_policy(MarketDataWalSyncPolicy::Never)
            .with_sync_manifest(false);
        let writer = BoundedMarketDataWalWriter::start(
            wal_config.clone(),
            BoundedMarketDataWriterConfig::new()
                .with_queue_capacity(16)
                .with_max_queued_payload_bytes(16 * 1024),
        )
        .expect("start WAL writer");
        let symbol = SymbolId {
            venue: "CME".to_owned(),
            symbol: "ESM6".to_owned(),
        };
        let mut live = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        )
        .with_market_data_wal_producer(
            writer.producer(),
            MarketDataPersistenceFailureAction::StopTrading,
        );
        live.start().expect("live start");
        live.ingest_book(
            BookUpdate {
                symbol: symbol.clone(),
                side: Side::Bid,
                level: 0,
                price: 504_900,
                size: 20,
                action: BookAction::Upsert,
                sequence: 1,
                ts_exchange_ns: 10,
                ts_recv_ns: 11,
            },
            DataQualityFlags::NONE,
        )
        .expect("live book");
        live.ingest_trade(
            TradePrint {
                symbol: symbol.clone(),
                price: 505_000,
                size: 7,
                aggressor_side: Side::Ask,
                sequence: 2,
                ts_exchange_ns: 20,
                ts_recv_ns: 21,
            },
            DataQualityFlags::ADAPTER_DEGRADED,
        )
        .expect("live trade");
        let live_analytics = live.analytics_snapshot(&symbol).expect("live analytics");
        let live_signal = live.signal_snapshot(&symbol).expect("live signal");
        assert_eq!(live_signal.state, SignalState::Blocked);

        let final_metrics = writer.shutdown().expect("writer shutdown");
        assert_eq!(final_metrics.accepted_records, 2);
        assert_eq!(final_metrics.written_records, 2);
        assert_eq!(final_metrics.latest_accepted_ts_recv_ns, 21);
        assert_eq!(final_metrics.latest_written_ts_recv_ns, 21);
        assert_eq!(final_metrics.event_time_lag_ns, 0);
        assert_eq!(final_metrics.last_synced_sequence.map(|value| value.0), Some(2));

        let wal = SegmentedMarketDataWal::open(wal_config).expect("reopen WAL");
        let mut records = Vec::new();
        wal.replay(&mut records).expect("replay records");
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].kind, MarketDataWalRecordKind::BookUpdate);
        assert_eq!(records[1].kind, MarketDataWalRecordKind::TradePrint);

        let mut replay = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        replay.start().expect("replay start");
        for record in &records {
            replay
                .replay_normalized_wal_record(record)
                .expect("replay normalized record");
        }
        let replay_analytics = replay
            .analytics_snapshot(&symbol)
            .expect("replay analytics");
        let replay_signal = replay.signal_snapshot(&symbol).expect("replay signal");
        assert_eq!(replay_analytics.delta, live_analytics.delta);
        assert_eq!(replay_analytics.cumulative_delta, live_analytics.cumulative_delta);
        assert_eq!(replay_signal.state, live_signal.state);
        assert_eq!(replay_signal.quality_flags, live_signal.quality_flags);
        assert_eq!(replay_signal.reason, live_signal.reason);
        fs::remove_dir_all(root).expect("remove temp WAL root");
    }

    #[test]
    fn engine_owned_wal_flushes_and_shuts_down_explicitly() {
        let root = temp_dir("engine_owned_wal");
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        engine
            .configure_market_data_wal(
                SegmentedMarketDataWalConfig::new(&root)
                    .with_sync_policy(MarketDataWalSyncPolicy::Never),
                BoundedMarketDataWriterConfig::new()
                    .with_queue_capacity(4)
                    .with_max_queued_payload_bytes(4096),
                MarketDataPersistenceFailureAction::StopTrading,
            )
            .expect("configure owned WAL");
        assert!(engine
            .configure_market_data_wal(
                SegmentedMarketDataWalConfig::new(&root),
                BoundedMarketDataWriterConfig::new(),
                MarketDataPersistenceFailureAction::StopTrading,
            )
            .is_err());
        engine.start().expect("start");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: SymbolId {
                        venue: "CME".to_owned(),
                        symbol: "RTYM6".to_owned(),
                    },
                    price: 2_145_000,
                    size: 3,
                    aggressor_side: Side::Bid,
                    sequence: 9,
                    ts_exchange_ns: 90,
                    ts_recv_ns: 91,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest");
        engine
            .flush_market_data_persistence()
            .expect("flush owned WAL");
        let metrics = engine
            .shutdown_market_data_persistence()
            .expect("shutdown owned WAL")
            .expect("configured metrics");
        assert_eq!(metrics.accepted_records, 1);
        assert_eq!(metrics.written_records, 1);
        assert_eq!(metrics.last_synced_sequence.map(|value| value.0), Some(1));
        assert!(!engine.market_data_persistence_health().enabled);
        assert!(engine
            .shutdown_market_data_persistence()
            .expect("idempotent shutdown")
            .is_none());

        let wal = SegmentedMarketDataWal::open(SegmentedMarketDataWalConfig::new(&root))
            .expect("reopen WAL");
        let mut records = Vec::new();
        wal.replay(&mut records).expect("replay");
        assert_eq!(records.len(), 1);
        fs::remove_dir_all(root).expect("remove WAL root");
    }

    #[test]
    fn runtime_checkpoint_uses_owned_wal_durability_barrier() {
        let wal_root = temp_dir("runtime_checkpoint_wal");
        let checkpoint_root = temp_dir("runtime_checkpoint_store");
        let checkpoint_store = FileMarketDataCheckpointStore::open(
            MarketDataCheckpointConfig::new(&checkpoint_root).with_sync_on_save(true),
        )
        .expect("open checkpoint store");
        let symbol = SymbolId {
            venue: "CME".to_owned(),
            symbol: "ESM6".to_owned(),
        };
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        engine
            .configure_market_data_wal(
                SegmentedMarketDataWalConfig::new(&wal_root)
                    .with_sync_policy(MarketDataWalSyncPolicy::Never),
                BoundedMarketDataWriterConfig::new(),
                MarketDataPersistenceFailureAction::StopTrading,
            )
            .expect("configure WAL");
        engine.start().expect("start");
        engine
            .ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 5_000,
                    size: 2,
                    aggressor_side: Side::Ask,
                    sequence: 10,
                    ts_exchange_ns: 1,
                    ts_recv_ns: 2,
                },
                DataQualityFlags::NONE,
            )
            .expect("ingest");

        let report = engine
            .save_market_data_checkpoint(
                &checkpoint_store,
                &MarketDataCheckpoint::new(
                    MarketDataCheckpointKind::BookAndAnalytics,
                    &symbol.venue,
                    &symbol.symbol,
                    MarketDataWalSequence(999),
                    b"runtime-state-v1".to_vec(),
                ),
            )
            .expect("save checkpoint");
        assert!(report.persistence_flushed);
        assert_eq!(report.wal_sequence, MarketDataWalSequence(1));
        assert_eq!(report.manifest.wal_sequence, MarketDataWalSequence(1));
        assert_eq!(engine.last_checkpoint(), Some(&report));
        let loaded = checkpoint_store
            .load_checkpoint(&symbol.venue, &symbol.symbol, report.manifest.id)
            .expect("load checkpoint");
        assert_eq!(loaded.wal_sequence, MarketDataWalSequence(1));
        assert_eq!(loaded.payload, b"runtime-state-v1");

        engine
            .shutdown_market_data_persistence()
            .expect("shutdown WAL");
        fs::remove_dir_all(wal_root).expect("remove WAL root");
        fs::remove_dir_all(checkpoint_root).expect("remove checkpoint root");
    }

    #[test]
    fn runtime_checkpoint_preserves_explicit_anchor_without_runtime_wal() {
        let checkpoint_root = temp_dir("runtime_checkpoint_without_wal");
        let store = FileMarketDataCheckpointStore::open(MarketDataCheckpointConfig::new(
            &checkpoint_root,
        ))
        .expect("open checkpoint store");
        let mut engine = Engine::new(
            EngineConfig::default(),
            MockAdapter::default(),
            DeltaMomentumSignal::new(5),
        );
        let report = engine
            .save_market_data_checkpoint(
                &store,
                &MarketDataCheckpoint::new(
                    MarketDataCheckpointKind::RuntimeState,
                    "CME",
                    "NQM6",
                    MarketDataWalSequence(42),
                    b"host-state".to_vec(),
                ),
            )
            .expect("save checkpoint");
        assert!(!report.persistence_flushed);
        assert_eq!(report.wal_sequence, MarketDataWalSequence(42));
        fs::remove_dir_all(checkpoint_root).expect("remove checkpoint root");
    }

    #[test]
    fn runtime_persistence_failure_policies_are_deterministic() {
        let symbol = SymbolId {
            venue: "CME".to_owned(),
            symbol: "NQM6".to_owned(),
        };
        for (index, action, returns_error, blocks_trading, memory_only, rejected) in [
            (
                0,
                MarketDataPersistenceFailureAction::MarkDegraded,
                false,
                false,
                false,
                1,
            ),
            (
                1,
                MarketDataPersistenceFailureAction::StopTrading,
                false,
                true,
                false,
                1,
            ),
            (
                2,
                MarketDataPersistenceFailureAction::StopMarketData,
                true,
                true,
                false,
                0,
            ),
            (
                3,
                MarketDataPersistenceFailureAction::FailProcess,
                true,
                true,
                false,
                0,
            ),
            (
                4,
                MarketDataPersistenceFailureAction::MemoryOnly,
                false,
                false,
                true,
                1,
            ),
        ] {
            let root = temp_dir(&format!("runtime_wal_policy_{index}"));
            let writer = BoundedMarketDataWalWriter::start(
                SegmentedMarketDataWalConfig::new(&root),
                BoundedMarketDataWriterConfig::new(),
            )
            .expect("start writer");
            let producer = writer.producer();
            writer.shutdown().expect("stop writer before attach");

            let mut engine = Engine::new(
                EngineConfig::default(),
                MockAdapter::default(),
                DeltaMomentumSignal::new(5),
            )
            .with_market_data_wal_producer(producer, action);
            engine.start().expect("engine start");
            let result = engine.ingest_trade(
                TradePrint {
                    symbol: symbol.clone(),
                    price: 100,
                    size: 7,
                    aggressor_side: Side::Ask,
                    sequence: 1,
                    ts_exchange_ns: 10,
                    ts_recv_ns: 11,
                },
                DataQualityFlags::NONE,
            );
            assert_eq!(result.is_err(), returns_error, "action={action:?}");
            assert_eq!(
                engine.market_data_persistence_blocks_trading(),
                blocks_trading,
                "action={action:?}"
            );
            let health = engine.market_data_persistence_health();
            assert!(health.degraded);
            assert_eq!(health.dropped_records, rejected);
            let json = engine.market_data_persistence_health_json();
            assert!(json.contains("\"schema_version\":1"));
            assert!(json.contains(&format!("\"rejected_records\":{rejected}")));
            assert_eq!(json.contains("\"memory_only\":true"), memory_only);
            assert!(engine.metrics_json().contains("\"market_data_persistence\":"));
            assert!(engine.health_json().contains("\"market_data_persistence\":"));
            fs::remove_dir_all(root).expect("remove policy WAL root");
        }
    }

    fn write_temp_file(name: &str, content: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        let nonce = format!(
            "{}_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock ok")
                .as_nanos(),
            name
        );
        path.push(nonce);
        fs::write(&path, content).expect("temp file write should work");
        path
    }

    fn temp_dir(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "{}_{}_{}",
            std::process::id(),
            name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock ok")
                .as_nanos()
        ));
        fs::create_dir_all(&path).expect("temp dir create should work");
        path
    }

    #[derive(Debug, Default)]
    struct FailingAdapter {
        connected: bool,
    }

    #[derive(Debug)]
    struct ConnectFailAdapter;

    impl MarketDataAdapter for ConnectFailAdapter {
        fn connect(&mut self) -> AdapterResult<()> {
            Err(AdapterError::Other("forced connect failure".to_string()))
        }

        fn subscribe(&mut self, _req: SubscribeReq) -> AdapterResult<()> {
            Err(AdapterError::Disconnected)
        }

        fn unsubscribe(&mut self, _symbol: SymbolId) -> AdapterResult<()> {
            Err(AdapterError::Disconnected)
        }

        fn poll(&mut self, _out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
            Err(AdapterError::Disconnected)
        }

        fn health(&self) -> AdapterHealth {
            AdapterHealth {
                connected: false,
                degraded: true,
                last_error: Some("forced connect failure".to_string()),
                protocol_info: Some("connect_fail_adapter".to_string()),
            }
        }
    }

    #[derive(Debug)]
    struct ConnectOnceFailAdapter {
        failures_remaining: u32,
        connected: bool,
    }

    impl MarketDataAdapter for ConnectOnceFailAdapter {
        fn connect(&mut self) -> AdapterResult<()> {
            if self.failures_remaining > 0 {
                self.failures_remaining -= 1;
                return Err(AdapterError::Other("forced transient failure".to_string()));
            }
            self.connected = true;
            Ok(())
        }

        fn subscribe(&mut self, _req: SubscribeReq) -> AdapterResult<()> {
            if self.connected {
                Ok(())
            } else {
                Err(AdapterError::Disconnected)
            }
        }

        fn unsubscribe(&mut self, _symbol: SymbolId) -> AdapterResult<()> {
            if self.connected {
                Ok(())
            } else {
                Err(AdapterError::Disconnected)
            }
        }

        fn poll(&mut self, _out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
            if self.connected {
                Ok(0)
            } else {
                Err(AdapterError::Disconnected)
            }
        }

        fn health(&self) -> AdapterHealth {
            AdapterHealth {
                connected: self.connected,
                degraded: false,
                last_error: None,
                protocol_info: Some("connect_once_fail_adapter".to_string()),
            }
        }
    }

    impl MarketDataAdapter for FailingAdapter {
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

        fn poll(&mut self, _out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
            Err(AdapterError::Other("forced poll failure".to_string()))
        }

        fn health(&self) -> AdapterHealth {
            AdapterHealth {
                connected: self.connected,
                degraded: false,
                last_error: None,
                protocol_info: Some("failing_adapter".to_string()),
            }
        }
    }
}
