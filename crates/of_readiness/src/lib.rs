//! Scoped readiness admission shared by runtime signals and execution.
//!
//! Key declarations and helpers are `gate`. The file is grouped under `crates/of_readiness/src`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

#![doc = include_str!("../README.md")]

mod gate;
pub use gate::*;
