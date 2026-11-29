//! Execution adapter infrastructure for Orderflow.
//!
//! Key declarations and helpers are `fix`. The file is grouped under
//! `crates/of_execution_adapters/src`; the enclosing directory separates this responsibility from
//! adjacent module concerns.

#![doc = include_str!("../README.md")]

#[cfg(feature = "fix")]
/// FIX execution adapter integration.
#[path = "fix/mod.rs"]
pub mod fix;
