//! Canonical runtime bridge for the owned Nasdaq recovery service.
//!
//! Key declarations and helpers are `contracts`, `normalizer`, `publication`, `readiness`,
//! `ItchMarketDataAdapter`, plus related private support code. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_bridge` beside `contracts`, `publication`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

mod contracts;
mod normalizer;
mod publication;
#[cfg(feature = "source-readiness")]
mod readiness;
use crate::{
    itch_service::{ServiceCommit, ServiceMessage, ServiceObserver},
    transport::TransportCancellation,
    AdapterConnectionState, AdapterError, AdapterHealth, AdapterOperationalStatus, AdapterResult,
    AdapterRuntimeMode, FixedPointScale, ItchOrderBook, ItchOrderBookTransition,
    ItchRecoveryService, ItchServiceConfig, ItchServiceError, ItchServiceState, ItchServiceStatus,
    MarketDataAdapter, RawEvent, SubscribeReq,
};
pub use contracts::*;
use of_core::SymbolId;
pub use publication::{ItchAcceptedPayload, ItchRecoveryImage};
use std::{
    fmt,
    net::SocketAddr,
    time::{SystemTime, UNIX_EPOCH},
};

/// Nasdaq MarketDataAdapter with explicit identity, scaling, and trade provenance.
///
/// The owned recovery service stages a full snapshot and replay. This bridge
/// validates its snapshot baseline, then aggregates each order transition into
/// price-ranked quotes and classifies trades in original application order.
/// No successful prefix reaches the caller or accepted service book after a
/// normalization error. Output/provenance/state commit only after the complete
/// candidate and output capacity are admitted. Classifier external effects are
/// outside rollback. Unknown locates, stock conflicts, inexact/overflowing
/// conversions, unsupported corrections, and forbidden trade-history gaps fail
/// closed until explicit reconnect.
///
/// ITCH P indicators and resting E/C sides remain evidence, never automatic
/// aggressor classifications. The default classifier records observations but
/// emits no TradePrint. Applications supply an explicit classifier to enable
/// trade publication. Non-printable C messages still mutate quotes. Broken
/// trades cannot be represented by RawEvent and require host analytics rebuild.
/// Snapshot baseline quotes use exchange time zero to denote unavailable
/// per-level time; subsequent mutations use the host-resolved source-midnight UTC epoch anchor.
/// Metadata freshness and execution permission remain separate N13/R17 contracts.
pub struct ItchMarketDataAdapter<C = ItchNoAggressor> {
    // Drops before transport/classifier fields, closing admission first.
    readiness: crate::source_readiness::SourceReadiness,
    service_config: ItchServiceConfig,
    service: Option<ItchRecoveryService>,
    normalizer: normalizer::Normalizer,
    classifier: C,
    last_received: Option<u64>,
    last_error: Option<String>,
}
impl<C> fmt::Debug for ItchMarketDataAdapter<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ItchMarketDataAdapter")
            .field("service", &self.service_status())
            .field("normalization", &self.normalizer.status())
            .finish_non_exhaustive()
    }
}
impl<C> ItchMarketDataAdapter<C> {
    /// Allocates bounded canonical staging without opening sockets.
    ///
    /// # Errors
    /// Returns configuration/allocation failure without publishing an adapter.
    pub fn new(
        service_config: ItchServiceConfig,
        normalization: ItchNormalizationConfig,
        classifier: C,
    ) -> Result<Self, ItchNormalizationError> {
        let normalizer =
            normalizer::Normalizer::new(normalization, service_config.order_capacity())?;
        Ok(Self {
            readiness: Default::default(),
            service_config,
            service: None,
            normalizer,
            classifier,
            last_received: None,
            last_error: None,
        })
    }
    /// Returns owned-service readiness/occupancy without granting consumer permission.
    pub fn service_status(&self) -> Option<ItchServiceStatus> {
        self.service.as_ref().map(ItchRecoveryService::status)
    }
    /// Returns canonical counters from successful batches only.
    pub fn normalization_status(&self) -> ItchNormalizationStatus {
        self.normalizer.status()
    }
    /// Returns provenance of the last successful canonical publication.
    pub fn last_batch(&self) -> Option<ItchNormalizedBatch> {
        self.normalizer.batch()
    }
    /// Borrows classified, unclassified, and non-printable trade observations.
    ///
    /// The last successful batch remains available across a failed poll.
    pub fn trade_observations(&self) -> &[ItchTradeObservation] {
        self.normalizer.published_observations()
    }
    /// Returns the current live UDP bind address after connection.
    pub fn live_address(&self) -> Option<SocketAddr> {
        self.service.as_ref().map(ItchRecoveryService::live_address)
    }
    /// Returns the retransmission UDP bind address after connection.
    pub fn recovery_address(&self) -> Option<SocketAddr> {
        self.service
            .as_ref()
            .map(ItchRecoveryService::recovery_address)
    }
    /// Returns a cancellation token for the current owned-service generation.
    ///
    /// A cancelled generation closes on its next poll and requires reconnect;
    /// reconnect issues a fresh token rather than resetting an old one.
    pub fn cancellation_token(&self) -> Option<TransportCancellation> {
        self.service
            .as_ref()
            .map(ItchRecoveryService::cancellation_token)
    }
    /// Releases owned sockets and closes readiness; canonical diagnostics remain.
    pub fn close(&mut self) {
        self.readiness.revoke_all();
        if let Some(service) = &mut self.service {
            service.close();
        }
    }
}
struct Observer<'a, C> {
    readiness: &'a crate::source_readiness::SourceReadiness,
    state: &'a mut normalizer::Normalizer,
    classifier: &'a C,
    out: &'a mut Vec<RawEvent>,
}
impl<C: ItchTradeClassifier> Observer<'_, C> {
    fn admit(
        &mut self,
        result: Result<(), ItchNormalizationError>,
    ) -> Result<(), ItchServiceError> {
        result.map_err(|error| self.state.reject(error))
    }
}
impl<C: ItchTradeClassifier> ServiceObserver for Observer<'_, C> {
    fn unavailable(&mut self) {
        self.readiness.revoke_all();
    }
    fn begin(&mut self, commit: ServiceCommit) -> Result<(), ItchServiceError> {
        let result = self.state.begin(commit);
        self.admit(result)
    }
    fn baseline(&mut self, book: &ItchOrderBook) -> Result<(), ItchServiceError> {
        let result = self.state.baseline(book);
        self.admit(result)
    }
    fn message(
        &mut self,
        wire: ServiceMessage,
        payload: &[u8],
        transition: Option<ItchOrderBookTransition>,
    ) -> Result<(), ItchServiceError> {
        // These messages invalidate metadata barriers even when book continuity
        // is intact. Close before any new metadata can become accepted evidence.
        if matches!(
            payload.first(),
            Some(b'S' | b'R' | b'H' | b'Y' | b'V' | b'W')
        ) {
            self.unavailable();
        }
        let result = self
            .state
            .message(wire, payload, transition, self.classifier);
        self.admit(result)
    }
    fn book(&mut self, book: &ItchOrderBook, sequence: u64) -> Result<(), ItchServiceError> {
        let result = self
            .state
            .final_book(book)
            .and_then(|_| self.state.finalize(sequence, self.out));
        self.admit(result)
    }
}
impl<C: ItchTradeClassifier> ItchMarketDataAdapter<C> {
    /// Polls using an explicit host receipt epoch sample for deterministic tests/replay.
    ///
    /// Retained messages preserve their first delivery sample. Regressing host
    /// samples fail before consuming transport input. Other errors close readiness;
    /// output contents and canonical publication state remain unchanged. Output
    /// reservation may increase caller capacity before a later rejected batch.
    ///
    /// # Errors
    /// Returns disconnection, service errors, or canonical admission failures.
    pub fn poll_at(&mut self, out: &mut Vec<RawEvent>, received_ns: u64) -> AdapterResult<usize> {
        #[cfg(feature = "source-readiness")]
        let _unwind = self.readiness.revoke_on_unwind();
        if self.last_received.is_some_and(|last| received_ns < last) {
            return Err(AdapterError::Other(
                ItchNormalizationError::Timestamp.to_string(),
            ));
        }
        let service = self.service.as_mut().ok_or(AdapterError::Disconnected)?;
        if service.status().state == ItchServiceState::Closed {
            if let Some(error) = &self.last_error {
                return Err(AdapterError::Other(error.clone()));
            }
        }
        self.normalizer.abort();
        let mut observer = Observer {
            readiness: &self.readiness,
            state: &mut self.normalizer,
            classifier: &self.classifier,
            out,
        };
        if let Err(error) = service.poll_observed(received_ns, &mut observer) {
            let message = observer
                .state
                .error()
                .map_or_else(|| error.to_string(), |error| error.to_string());
            observer.state.abort();
            self.last_error = Some(message.clone());
            return Err(AdapterError::Other(message));
        }
        if observer.state.dirty() && !observer.state.staged() {
            if let (Some(book), Some(status)) = (service.book(), Some(service.status())) {
                let sequence = status.last_sequence.ok_or(AdapterError::Disconnected)?;
                let batch = observer.state.batch();
                let result = (|| {
                    observer.begin(ServiceCommit {
                        session: batch.map_or([b' '; 10], |b| b.session),
                        generation: status.generation,
                        previous: Some(sequence),
                        snapshot: sequence,
                        received_ns,
                    })?;
                    observer.baseline(book)?;
                    observer.book(book, sequence)
                })();
                if let Err(error) = result {
                    observer.unavailable();
                    service.close();
                    let message = observer
                        .state
                        .error()
                        .map_or_else(|| error.to_string(), |e| e.to_string());
                    observer.state.abort();
                    self.last_error = Some(message.clone());
                    return Err(AdapterError::Other(message));
                }
            }
        }
        let count = observer.state.finish(observer.out);
        self.last_received = Some(received_ns);
        self.last_error = None;
        Ok(count)
    }
}
impl<C: ItchTradeClassifier> MarketDataAdapter for ItchMarketDataAdapter<C> {
    fn connect(&mut self) -> AdapterResult<()> {
        if self
            .service_status()
            .is_some_and(|status| status.state != ItchServiceState::Closed)
        {
            return Ok(());
        }
        self.readiness.revoke_all();
        match &mut self.service {
            Some(service) => service.restart(TransportCancellation::default()),
            None => ItchRecoveryService::connect(
                self.service_config.clone(),
                TransportCancellation::default(),
            )
            .map(|service| {
                self.service = Some(service);
            }),
        }
        .map_err(|error| AdapterError::Other(error.to_string()))?;
        self.last_received = None;
        self.last_error = None;
        Ok(())
    }
    fn subscribe(&mut self, request: SubscribeReq) -> AdapterResult<()> {
        if request.depth_levels == 0 || !self.readiness.allows(&request.symbol) {
            return Err(AdapterError::Other(
                ItchNormalizationError::Configuration.to_string(),
            ));
        }
        self.readiness.revoke_symbol(&request.symbol);
        self.normalizer
            .subscription(&request.symbol, request.depth_levels)
            .map_err(|e| AdapterError::Other(e.to_string()))
    }
    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        self.readiness.revoke_symbol(&symbol);
        self.normalizer
            .subscription(&symbol, 0)
            .map_err(|e| AdapterError::Other(e.to_string()))
    }
    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|duration| u64::try_from(duration.as_nanos()).ok())
            .ok_or_else(|| AdapterError::Other(ItchNormalizationError::Timestamp.to_string()))?;
        self.poll_at(out, now)
    }
    fn health(&self) -> AdapterHealth {
        let live = self
            .service_status()
            .is_some_and(|s| s.state == ItchServiceState::Live);
        AdapterHealth {
            connected: live,
            degraded: !live,
            last_error: self.last_error.clone(),
            protocol_info: Some(
                "Nasdaq ITCH 5.0 canonical bridge; explicit trade classification".into(),
            ),
        }
    }
    fn operational_status(&self) -> AdapterOperationalStatus {
        let status = self.service_status();
        AdapterOperationalStatus::new(
            AdapterRuntimeMode::Live,
            if status.is_some_and(|s| s.state == ItchServiceState::Live) {
                AdapterConnectionState::Streaming
            } else if status.is_some_and(|s| s.state != ItchServiceState::Closed) {
                if status.is_some_and(|s| s.generation == 1 && s.last_sequence.is_none()) {
                    AdapterConnectionState::Connecting
                } else {
                    AdapterConnectionState::Reconnecting
                }
            } else {
                AdapterConnectionState::Disconnected
            },
        )
        .with_subscribed_symbols(self.normalizer.symbols())
        .with_queue(status.map_or(0, |s| s.retained_messages), None)
    }
}
