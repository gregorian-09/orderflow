//! CME Security Definition contracts, pricing, wire decoding, and reference state.
//!
//! The public declarations are re-exported here to preserve the established crate-root API.
//! Implementation units separate borrowed definition contracts, exact price normalization,
//! schema-13 decoding, and fixed-capacity state.

#[path = "cme_instrument_definition/contracts.rs"]
mod contracts;
#[path = "cme_instrument_definition/decoder.rs"]
mod decoder;
#[path = "cme_instrument_definition/pricing.rs"]
mod pricing;
#[path = "cme_instrument_definition/state.rs"]
mod state;

pub use contracts::*;
pub use decoder::*;
pub use pricing::*;
pub use state::*;
