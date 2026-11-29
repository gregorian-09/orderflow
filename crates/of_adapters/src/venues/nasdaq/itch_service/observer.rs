//! Crate-private prepublication observation for canonical adapter composition.
//!
//! Key declarations and helpers are `ServiceCommit`, `ServiceMessage`, `ServiceObserver`, `Ignore`.
//! The file is grouped under `crates/of_adapters/src/venues/nasdaq/itch_service` beside
//! `contracts`, `controller`; the enclosing directory separates this responsibility from adjacent
//! module concerns.

use super::ItchServiceError;
use crate::{ItchOrderBook, ItchOrderBookTransition};

#[derive(Clone, Copy)]
pub(crate) struct ServiceCommit {
    pub generation: u64,
    pub session: [u8; 10],
    pub previous: Option<u64>,
    pub snapshot: u64,
    pub received_ns: u64,
}
#[derive(Clone, Copy)]
pub(crate) struct ServiceMessage {
    pub sequence: u64,
    pub received_ns: u64,
    pub retransmission: bool,
}
/// Stages a canonical consumer alongside a tentative service candidate.
/// Data callbacks must not publish effects: later replay, book, or deadline
/// failure leaves the service uncommitted and the consumer discards staging.
/// `unavailable` may revoke permission immediately; recovery never restores it.
pub(crate) trait ServiceObserver {
    /// Closes consumer admission before recovery work or failure cleanup.
    fn unavailable(&mut self) {}
    fn baseline(&mut self, _book: &ItchOrderBook) -> Result<(), ItchServiceError> {
        Ok(())
    }
    fn begin(&mut self, _commit: ServiceCommit) -> Result<(), ItchServiceError> {
        Ok(())
    }
    fn message(
        &mut self,
        _message: ServiceMessage,
        _payload: &[u8],
        _transition: Option<ItchOrderBookTransition>,
    ) -> Result<(), ItchServiceError> {
        Ok(())
    }
    fn book(&mut self, _book: &ItchOrderBook, _sequence: u64) -> Result<(), ItchServiceError> {
        Ok(())
    }
}
pub(super) struct Ignore;
impl ServiceObserver for Ignore {}
