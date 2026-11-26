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
