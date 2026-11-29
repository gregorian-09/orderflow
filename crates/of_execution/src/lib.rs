//! Execution routing and adapter contracts for Orderflow.
//!
//! Key declarations and helpers are `concurrent`, `contract`, `engine`, `simulation`,
//! `audit_bundle`, plus related private support code. The file is grouped under
//! `crates/of_execution/src`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

#![doc = include_str!("../README.md")]

pub(crate) use std::collections::{HashMap, HashSet};
pub(crate) use std::error::Error;
pub(crate) use std::fmt;
pub(crate) use std::sync::atomic::{AtomicU64, Ordering};
pub(crate) use std::sync::mpsc::{
    self, Receiver, RecvError, RecvTimeoutError, SyncSender, TryRecvError, TrySendError,
};
pub(crate) use std::sync::Arc;
pub(crate) use std::thread::{self, JoinHandle};
pub(crate) use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) use of_execution_core::{
    AccountId, AmendRequest, BasicRiskGate, CancelRequest, ClientOrderId, ExecutionCoreError,
    ExecutionEvent, ExecutionId, ExecutionSymbol, ExecutionText, ExecutionType, OrderPrice,
    OrderQty, OrderRequest, OrderState, OrderStateMachine, OrderStatus, OrderType, RiskCheck,
    RiskContext, RiskLimits, RiskRejectReason, RouteId, TimeInForce, VenueOrderId,
};

#[path = "engine/execution_concurrent.rs"]
mod concurrent;
#[path = "engine/execution_contract.rs"]
mod contract;
#[path = "engine/execution_engine.rs"]
mod engine;
#[path = "engine/execution_sim.rs"]
mod simulation;

#[path = "operations/audit_bundle.rs"]
mod audit_bundle;
#[path = "operations/certification_venue.rs"]
mod certification_venue;
#[path = "state/drop_copy.rs"]
mod drop_copy;
#[path = "operations/execution_slo.rs"]
mod execution_slo;
#[path = "state/idempotency.rs"]
mod idempotency;
#[path = "risk/kill_switch.rs"]
mod kill_switch;
#[path = "oms/oms.rs"]
mod oms;
#[path = "operations/operator_control.rs"]
mod operator_control;
#[path = "state/order_intent.rs"]
mod order_intent;
#[path = "state/position_ledger.rs"]
mod position_ledger;
#[path = "risk/production_risk.rs"]
mod production_risk;
#[path = "state/reconciliation.rs"]
mod reconciliation;

pub use audit_bundle::*;
pub use certification_venue::*;
pub use concurrent::*;
pub use contract::*;
pub use drop_copy::*;
pub use engine::*;
pub use execution_slo::*;
pub use idempotency::*;
pub use kill_switch::*;
pub use oms::*;
pub use operator_control::*;
pub use order_intent::*;
pub use position_ledger::*;
pub use production_risk::*;
pub use reconciliation::*;
pub use simulation::*;

pub(crate) use simulation::{
    build_route_index, execution_price, route_reject, state_matches_route, unix_ts_nanos,
};

/// Shared scoped readiness admission contracts.
pub use of_readiness as readiness;

include!("testing/execution_tests.rs");
