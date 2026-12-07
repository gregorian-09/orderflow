//! Parent/child execution algorithm primitives for Orderflow.
//!
//! Key declarations and helpers are `DEFAULT_ALGO_DECISION_CAPACITY`,
//! `DEFAULT_ALGO_RISK_VIOLATION_CAPACITY`, `ALGO_CHECKPOINT_SCHEMA_VERSION`, `liquidity_seeking`,
//! `market_making`, plus related private support code. The file is grouped under
//! `crates/of_execution_algos/src`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use std::error::Error;
use std::fmt;

use of_execution_core::{
    AccountId, ClientOrderId, ExecutionCoreError, ExecutionEvent, ExecutionId, ExecutionSymbol,
    ExecutionText, ExecutionType, FixedAscii, OrderPrice, OrderQty, OrderRequest, OrderSide,
    OrderStatus, OrderType, RiskRejectReason, RouteId, StrategyId, TimeInForce, VenueOrderId,
};

/// Default maximum number of actions retained in an [`AlgoDecision`].
pub const DEFAULT_ALGO_DECISION_CAPACITY: usize = 16;
/// Default maximum number of retained violations in an [`AlgoRiskReport`].
pub const DEFAULT_ALGO_RISK_VIOLATION_CAPACITY: usize = 16;
/// Current algorithm checkpoint schema version.
pub const ALGO_CHECKPOINT_SCHEMA_VERSION: u16 = 1;

#[path = "strategies/liquidity_seeking.rs"]
mod liquidity_seeking;
#[path = "strategies/market_making.rs"]
mod market_making;
#[path = "contracts/model.rs"]
mod model;
#[path = "strategies/passive.rs"]
mod passive;
#[path = "strategies/portfolio.rs"]
mod portfolio;
#[path = "replay/replay.rs"]
mod replay;
#[path = "strategies/shortfall.rs"]
mod shortfall;
#[path = "strategies/slice_support.rs"]
mod slice_support;
#[path = "strategies/slicing.rs"]
mod slicing;
#[path = "strategies/sor.rs"]
mod sor;
#[path = "support/support.rs"]
mod support;
#[path = "strategies/sweep.rs"]
mod sweep;

pub use liquidity_seeking::*;
pub use market_making::*;
pub use model::*;
pub use passive::*;
pub use portfolio::*;
pub use replay::*;
pub use shortfall::*;
pub(crate) use slice_support::finish_child_slice;
pub use slicing::*;
pub use sor::*;
pub(crate) use support::*;
pub use sweep::*;

include!("testing/tests.rs");
