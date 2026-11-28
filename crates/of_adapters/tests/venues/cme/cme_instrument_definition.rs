//! CME Security Definition integration tests, grouped by responsibility.

use of_adapters::*;

#[path = "cme_instrument_definition/decoding.rs"]
mod decoding;
#[path = "cme_instrument_definition/fixtures.rs"]
mod fixtures;
#[path = "cme_instrument_definition/pricing.rs"]
mod pricing;
#[path = "cme_instrument_definition/state.rs"]
mod state;
