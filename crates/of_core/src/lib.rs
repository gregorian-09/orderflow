//! Core domain types and bounded streaming analytics for Orderflow.
//!
//! This crate owns provider-neutral market events and the accumulator state machine used by runtime
//! and analytical consumers. It intentionally contains no network adapters or persistence backends;
//! those crates depend on these stable domain values. See the domain and analytics modules for
//! event contracts and aggregation behavior.
//!
//! Key declarations and helpers are `owner_state`, `accumulator`, `domain`, `patterns`, `quality`,
//! plus related private support code. The file is grouped under `crates/of_core/src`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

#![doc = include_str!("../README.md")]

pub(crate) use std::collections::HashMap;
pub(crate) use std::fmt;
pub(crate) use std::hash::Hash;
pub(crate) use std::ops::BitOr;

#[path = "analytics/owner_state/mod.rs"]
mod owner_state;
pub use owner_state::*;

#[path = "analytics/accumulator.rs"]
mod accumulator;
#[path = "domain/domain.rs"]
mod domain;
#[path = "analytics/patterns.rs"]
mod patterns;
#[path = "analytics/quality.rs"]
mod quality;
#[path = "analytics/specialized.rs"]
mod specialized;
#[path = "analytics/statistics.rs"]
mod statistics;
#[path = "support/support.rs"]
mod support;
#[path = "analytics/tracking.rs"]
mod tracking;

pub use accumulator::*;
pub use domain::*;
pub use patterns::*;
pub use quality::*;
pub use specialized::*;
pub use statistics::*;
pub(crate) use support::*;
pub use tracking::*;

include!("testing/tests.rs");
