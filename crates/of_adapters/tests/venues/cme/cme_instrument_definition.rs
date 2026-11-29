//! CME Security Definition integration tests, grouped by responsibility.
//!
//! It contains test-only fixtures and assertions for this layer. The file is grouped under
//! `crates/of_adapters/tests/venues/cme` beside `cme_buffered`, `cme_match_event`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use of_adapters::*;

#[path = "cme_instrument_definition/decoding.rs"]
mod decoding;
#[path = "cme_instrument_definition/fixtures.rs"]
mod fixtures;
#[path = "cme_instrument_definition/pricing.rs"]
mod pricing;
#[path = "cme_instrument_definition/state.rs"]
mod state;
