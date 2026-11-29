//! Composes an SDK transport and processor into a market-data adapter.
//!
//! [`AdapterBuilder`] owns composition-time limits and initializes the transport/processor pair;
//! [`ComposedAdapter`] enforces lifecycle, staged effects, subscriptions, and bounded event polling
//! at runtime. It is the bridge from the reusable SDK contracts to the crate's existing adapter
//! API, while venue-specific framing, decoding, and recovery remain in the supplied processor.

use super::{
    effects::{capacity, event_symbol, invalid, storage, valid_symbol},
    AdapterCommands, AdapterEvents, AdapterInput, AdapterLimits, AdapterProcessor, AdapterReceive,
    AdapterState, AdapterTransport, SdkError, SdkErrorKind,
};
use crate::{
    transport::{TransportCancellation, TransportControl},
    AdapterConnectionState, AdapterError, AdapterHealth, AdapterOperationalStatus, AdapterResult,
    AdapterRuntimeMode, MarketDataAdapter, RawEvent, SubscribeReq, SymbolId,
};
use std::{fmt, time::Duration};

/// Typed builder taking ownership of an open transport and an independent venue processor.
/// Build performs no I/O; it preallocates SDK storage and clones processor state.
/// Hosts open/resolve backends explicitly and can assemble a processor from existing
/// framers, codecs, session/profile and recovery types. No legacy provider registration
/// or runtime changes are required. Build errors release the supplied transport.
pub struct AdapterBuilder<T: AdapterTransport, P: AdapterProcessor> {
    transport: T,
    processor: P,
    limits: AdapterLimits,
    timeout: Duration,
    mode: AdapterRuntimeMode,
}
impl<T: AdapterTransport, P: AdapterProcessor> fmt::Debug for AdapterBuilder<T, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdapterBuilder")
            .field("limits", &self.limits)
            .field("timeout", &self.timeout)
            .field("mode", &self.mode)
            .finish()
    }
}
impl<T: AdapterTransport, P: AdapterProcessor> AdapterBuilder<T, P> {
    /// Selects an already open backend and venue processor, with default limits,
    /// a five-second legacy-operation timeout and live runtime mode.
    ///
    /// # Example
    /// ```
    /// use of_adapters::{MarketDataAdapter, sdk::{AdapterBuilder, AdapterLimits,
    ///     AdapterProcessor, AdapterTransport, SdkError}};
    /// fn prepare<T: AdapterTransport, P: AdapterProcessor>(transport: T, venue: P)
    ///     -> Result<impl MarketDataAdapter, SdkError>
    /// {
    ///     AdapterBuilder::new(transport, venue)
    ///         .with_limits(AdapterLimits::new(1024, 64, 16, 65_536)?)
    ///         .build()
    /// }
    /// ```
    pub fn new(transport: T, processor: P) -> Self {
        Self {
            transport,
            processor,
            limits: AdapterLimits::default(),
            timeout: Duration::from_secs(5),
            mode: AdapterRuntimeMode::Live,
        }
    }
    /// Selects validated SDK effect/subscription limits before storage is allocated.
    pub fn with_limits(mut self, limits: AdapterLimits) -> Self {
        self.limits = limits;
        self
    }
    /// Sets the timeout used by legacy trait methods; typed methods accept a shared control.
    /// Build rejects zero or unrepresentable monotonic deadlines.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    /// Sets the host's truthful runtime mode, including custom deterministic replay sources.
    pub fn with_mode(mut self, mode: AdapterRuntimeMode) -> Self {
        self.mode = mode;
        self
    }
    /// Prepares bounded storage and returns the existing runtime adapter contract.
    /// Session startup occurs later through `connect`/`connect_with`.
    ///
    /// # Errors
    /// Rejects closed/foreign-pending transports, receive bounds outside 1..=16 MiB,
    /// invalid timeouts or allocation failure. The owned transport is closed on error.
    pub fn build(mut self) -> Result<ComposedAdapter<T, P>, SdkError> {
        let cancellation = TransportCancellation::default();
        let prepared = (|| {
            TransportControl::new(self.timeout, cancellation.clone())?;
            let bytes = self.transport.receive_capacity();
            if !self.transport.is_open() || bytes == 0 || bytes > 16_777_216 {
                return Err(invalid());
            }
            let mut scratch = storage(bytes)?;
            scratch.resize(bytes, 0);
            Ok((
                scratch,
                AdapterEvents::new(self.limits)?,
                AdapterCommands::new(self.limits)?,
                storage(self.limits.subscriptions)?,
            ))
        })();
        let (scratch, events, commands, subscriptions) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                self.transport.close();
                return Err(error);
            }
        };
        let candidate = self.processor.clone();
        Ok(ComposedAdapter {
            transport: self.transport,
            processor: self.processor,
            candidate,
            limits: self.limits,
            timeout: self.timeout,
            cancellation,
            mode: self.mode,
            scratch,
            events,
            commands,
            subscriptions,
            state: AdapterState::Prepared,
            last_error: None,
            filtered_events: 0,
        })
    }
}

/// Bounded adapter with static transport/processor dispatch and atomic local publication.
///
/// Each operation prepares an independent processor candidate and checked effects.
/// Only complete callback/check/write success publishes processor state, subscriptions
/// and events. Consumed input and remote command effects are irreversible; admitted
/// failures close the transport and retain the previous published state for inspection.
/// Build preallocates SDK scratch/effect/subscription storage. Processor cloning/work
/// and event identifier allocations remain the host's bounded implementation contract.
/// Subscription filtering removes late events after unsubscribe and beyond requested
/// book depth. Runtime mode/health are inspectable through the unchanged legacy trait.
pub struct ComposedAdapter<T: AdapterTransport, P: AdapterProcessor> {
    transport: T,
    processor: P,
    candidate: P,
    limits: AdapterLimits,
    timeout: Duration,
    cancellation: TransportCancellation,
    mode: AdapterRuntimeMode,
    scratch: Vec<u8>,
    events: AdapterEvents,
    commands: AdapterCommands,
    subscriptions: Vec<SubscribeReq>,
    state: AdapterState,
    last_error: Option<SdkError>,
    filtered_events: u64,
}
impl<T: AdapterTransport, P: AdapterProcessor> fmt::Debug for ComposedAdapter<T, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComposedAdapter")
            .field("state", &self.state)
            .field("limits", &self.limits)
            .field("subscriptions", &self.subscriptions.len())
            .field("last_error", &self.last_error)
            .finish()
    }
}
impl<T: AdapterTransport, P: AdapterProcessor> ComposedAdapter<T, P> {
    /// Returns lifecycle state without inspecting the transport or credentials.
    pub fn state(&self) -> AdapterState {
        self.state
    }
    /// Returns the last admitted failure; preflight rejection does not change it.
    pub fn last_error(&self) -> Option<SdkError> {
        self.last_error
    }
    /// Borrows only the last committed venue state for diagnostics/checkpoint inspection.
    /// Processor implementations must not expose shared mutation bypassing their clone contract.
    pub fn processor(&self) -> &P {
        &self.processor
    }
    /// Returns the number of events excluded by subscription/depth filtering.
    /// These are intentional exclusions, rather than transport loss or queue overflow.
    pub fn filtered_events(&self) -> u64 {
        self.filtered_events
    }
    /// Closes transport I/O and clears unpublished effects; repeated close is harmless.
    /// A terminal owner requires explicit replacement, rather than implicit reconnect.
    pub fn close(&mut self) {
        self.transport.close();
        self.events.clear();
        self.commands.clear();
        self.state = AdapterState::Closed;
    }
    /// Starts the venue session on its already-open transport within one shared control.
    /// Repeating startup on an active adapter is an idempotent no-op.
    ///
    /// # Errors
    /// Preflight rejects terminal states/cancelled controls without callbacks. Startup
    /// rejection or command failure preserves published venue state and fails closed.
    pub fn connect_with(&mut self, control: &TransportControl) -> Result<(), SdkError> {
        control.remaining()?;
        if self.state == AdapterState::Active {
            return Ok(());
        }
        if self.state != AdapterState::Prepared {
            return Err(state_error());
        }
        self.prepare();
        let result = self
            .candidate
            .on_connect(&mut self.commands)
            .and_then(|()| self.send_commands(control));
        self.finish(result)?;
        self.commit();
        self.state = AdapterState::Active;
        Ok(())
    }
    /// Adds a subscription or atomically replaces its requested depth.
    /// Identical requests are no-ops; active symbol count and identifiers are bounded.
    ///
    /// # Errors
    /// Invalid/depth-zero/over-capacity requests fail before I/O without state changes.
    /// Admitted callback/write failure closes I/O while preserving prior subscriptions/state.
    pub fn subscribe_with(
        &mut self,
        request: SubscribeReq,
        control: &TransportControl,
    ) -> Result<(), SdkError> {
        self.admit(control)?;
        if !valid_symbol(&request.symbol) || request.depth_levels == 0 {
            return Err(invalid());
        }
        let index = self.subscription_index(&request.symbol);
        if index.is_ok_and(|index| self.subscriptions[index].depth_levels == request.depth_levels) {
            return Ok(());
        }
        if index.is_err() && self.subscriptions.len() >= self.limits.subscriptions {
            return Err(capacity());
        }
        self.prepare();
        let result = self
            .candidate
            .on_subscribe(&request, &mut self.commands)
            .and_then(|()| self.send_commands(control));
        self.finish(result)?;
        self.commit();
        match index {
            Ok(index) => self.subscriptions[index] = request,
            Err(index) => self.subscriptions.insert(index, request),
        }
        Ok(())
    }
    /// Removes a subscription; an absent valid symbol is an idempotent no-op.
    /// Later input for removed symbols is processed for venue continuity but not emitted.
    ///
    /// # Errors
    /// Preflight errors preserve state. Callback/write failure fails closed without
    /// committing the candidate or removing the prior subscription.
    pub fn unsubscribe_with(
        &mut self,
        symbol: &SymbolId,
        control: &TransportControl,
    ) -> Result<(), SdkError> {
        self.admit(control)?;
        if !valid_symbol(symbol) {
            return Err(invalid());
        }
        let Ok(index) = self.subscription_index(symbol) else {
            return Ok(());
        };
        self.prepare();
        let result = self
            .candidate
            .on_unsubscribe(symbol, &mut self.commands)
            .and_then(|()| self.send_commands(control));
        self.finish(result)?;
        self.commit();
        self.subscriptions.remove(index);
        Ok(())
    }
    /// Processes one input chunk/datagram or idle tick and appends accepted events.
    /// Event count is bounded by `AdapterLimits::events`; caller's existing contents
    /// remain unchanged on every returned error (capacity may be reserved in advance).
    ///
    /// # Errors
    /// Preflight/allocation errors perform no input I/O. After admission, receive,
    /// EOF/loss, callback, sink, cancellation/deadline or command errors close I/O,
    /// discard staged effects and preserve last committed processor/subscription state.
    /// Caller output is reserved before consuming input; publication cannot allocate.
    pub fn poll_with(
        &mut self,
        out: &mut Vec<RawEvent>,
        control: &TransportControl,
    ) -> Result<usize, SdkError> {
        self.admit(control)?;
        out.try_reserve(self.limits.events)
            .map_err(|_| capacity())?;
        self.prepare();
        let result = self
            .receive_and_process(control)
            .and_then(|()| self.send_commands(control));
        self.finish(result)?;
        let subscriptions = &self.subscriptions;
        let before = self.events.events.len();
        self.events.events.retain(|event| {
            subscriptions
                .binary_search_by(|request| symbol_order(&request.symbol, event_symbol(event)))
                .is_ok_and(|index| match event {
                    RawEvent::Book(book) => book.level < subscriptions[index].depth_levels,
                    RawEvent::Trade(_) => true,
                })
        });
        self.filtered_events = self
            .filtered_events
            .saturating_add((before - self.events.events.len()) as u64);
        self.commit();
        let count = self.events.events.len();
        out.append(&mut self.events.events);
        Ok(count)
    }
    fn receive_and_process(&mut self, control: &TransportControl) -> Result<(), SdkError> {
        let input = match self.transport.receive(&mut self.scratch, control)? {
            AdapterReceive::Pending => None,
            AdapterReceive::Stream(bytes) if bytes > 0 && bytes <= self.scratch.len() => {
                Some(AdapterInput {
                    bytes: &self.scratch[..bytes],
                    source: None,
                })
            }
            AdapterReceive::Datagram { bytes, source } if bytes <= self.scratch.len() => {
                Some(AdapterInput {
                    bytes: &self.scratch[..bytes],
                    source: Some(source),
                })
            }
            AdapterReceive::Eof => return Err(SdkError::new(SdkErrorKind::InputLost)),
            _ => return Err(SdkError::new(SdkErrorKind::Protocol)),
        };
        self.candidate
            .on_input(input, &mut self.events, &mut self.commands)?;
        if let Some(error) = self.events.failure {
            return Err(error);
        }
        Ok(())
    }
    fn send_commands(&mut self, control: &TransportControl) -> Result<(), SdkError> {
        if let Some(error) = self.commands.failure {
            return Err(error);
        }
        control.remaining()?;
        for command in &self.commands.commands {
            control.remaining()?;
            self.transport.send(
                &self.commands.bytes[command.range.clone()],
                command.destination,
                control,
            )?;
        }
        control.remaining()?;
        Ok(())
    }
    fn admit(&self, control: &TransportControl) -> Result<(), SdkError> {
        if self.state != AdapterState::Active {
            return Err(state_error());
        }
        control.remaining()?;
        Ok(())
    }
    fn prepare(&mut self) {
        self.candidate.clone_from(&self.processor);
        self.events.clear();
        self.commands.clear();
    }
    fn finish(&mut self, result: Result<(), SdkError>) -> Result<(), SdkError> {
        if let Err(error) = result {
            self.transport.close();
            self.events.clear();
            self.commands.clear();
            self.state = AdapterState::Failed;
            self.last_error = Some(error);
        }
        result
    }
    fn commit(&mut self) {
        std::mem::swap(&mut self.processor, &mut self.candidate);
        self.commands.clear();
    }
    fn subscription_index(&self, symbol: &SymbolId) -> Result<usize, usize> {
        self.subscriptions
            .binary_search_by(|request| symbol_order(&request.symbol, symbol))
    }
    fn control(&self) -> Result<TransportControl, SdkError> {
        Ok(TransportControl::new(
            self.timeout,
            self.cancellation.clone(),
        )?)
    }
}
fn symbol_order(left: &SymbolId, right: &SymbolId) -> std::cmp::Ordering {
    (&left.venue, &left.symbol).cmp(&(&right.venue, &right.symbol))
}
fn state_error() -> SdkError {
    SdkError::new(SdkErrorKind::InvalidState)
}
fn legacy(error: SdkError) -> AdapterError {
    AdapterError::Other(error.to_string())
}
impl<T: AdapterTransport, P: AdapterProcessor> Drop for ComposedAdapter<T, P> {
    fn drop(&mut self) {
        self.transport.close();
    }
}
impl<T: AdapterTransport, P: AdapterProcessor> MarketDataAdapter for ComposedAdapter<T, P> {
    fn connect(&mut self) -> AdapterResult<()> {
        let control = self.control().map_err(legacy)?;
        self.connect_with(&control).map_err(legacy)
    }
    fn subscribe(&mut self, request: SubscribeReq) -> AdapterResult<()> {
        let control = self.control().map_err(legacy)?;
        self.subscribe_with(request, &control).map_err(legacy)
    }
    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        let control = self.control().map_err(legacy)?;
        self.unsubscribe_with(&symbol, &control).map_err(legacy)
    }
    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        let control = self.control().map_err(legacy)?;
        self.poll_with(out, &control).map_err(legacy)
    }
    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: self.state == AdapterState::Active,
            degraded: self.state == AdapterState::Failed || self.processor.degraded(),
            last_error: self.last_error.map(|error| error.to_string()),
            protocol_info: Some("composable_adapter".into()),
        }
    }
    fn operational_status(&self) -> AdapterOperationalStatus {
        let state = match self.state {
            AdapterState::Active => AdapterConnectionState::Streaming,
            AdapterState::Prepared => AdapterConnectionState::Connecting,
            _ => AdapterConnectionState::Disconnected,
        };
        AdapterOperationalStatus::new(self.mode, state)
            .with_subscribed_symbols(
                self.subscriptions
                    .iter()
                    .map(|request| request.symbol.clone()),
            )
            .with_queue(0, Some(self.limits.events))
    }
}
