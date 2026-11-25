//! Static composition of reusable transports and venue-owned protocol policy.
//!
//! [`AdapterBuilder`](crate::sdk::AdapterBuilder) produces the existing
//! [`crate::MarketDataAdapter`] contract.
//! A processor can compose any codec, framer, session, profile and recovery owner;
//! the SDK does not interpret venue wire formats or require a provider enum entry.
//! Returned errors preserve published processor/subscription state and caller
//! event contents. Consumed input and sent commands cannot be rolled back: failures
//! after admission close the session, requiring an explicit new adapter generation.

mod adapter;
mod contracts;
mod effects;
mod io;

pub use adapter::{AdapterBuilder, ComposedAdapter};
pub use contracts::{
    AdapterInput, AdapterLimits, AdapterProcessor, AdapterReceive, AdapterState, AdapterTransport,
    SdkError, SdkErrorKind,
};
pub use effects::{AdapterCommands, AdapterEvents};

#[cfg(test)]
mod tests;
