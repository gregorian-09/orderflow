//! Optional Tokio control plane around the synchronous adapter supervisor.
//!
//! Key declarations and helpers are `AsyncAdapterSupervisorConfig`, `AsyncSupervisorError`,
//! `AsyncEventPollError`, `AsyncSupervisorShutdownReport`, `AsyncAdapterSupervisorHandle`, plus
//! related private support code. The file is grouped under `crates/of_runtime/src/supervision`
//! beside `supervisor`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use super::{
    AdapterHandle, AdapterSupervisor, AdapterSupervisorError, AdapterSupervisorSnapshot,
    MarketDataAdapter, RuntimeSourceMetricsSnapshot, SupervisedAdapterEvent, TimedSupervisedEvent,
};
use std::error::Error;
use std::fmt;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

/// Configuration for [`AsyncAdapterSupervisor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AsyncAdapterSupervisorConfig {
    poll_interval_ms: u64,
    command_capacity: usize,
    event_capacity: usize,
}

impl Default for AsyncAdapterSupervisorConfig {
    fn default() -> Self {
        Self::new(1, 64, 4_096)
    }
}

impl AsyncAdapterSupervisorConfig {
    /// Creates an asynchronous supervisor configuration.
    ///
    /// All capacities are clamped to one because Tokio bounded channels reject
    /// zero capacity. The event channel applies backpressure when full; it
    /// does not silently discard normalized market-data events.
    pub const fn new(
        poll_interval_ms: u64,
        command_capacity: usize,
        event_capacity: usize,
    ) -> Self {
        Self {
            poll_interval_ms: if poll_interval_ms == 0 {
                1
            } else {
                poll_interval_ms
            },
            command_capacity: if command_capacity == 0 {
                1
            } else {
                command_capacity
            },
            event_capacity: if event_capacity == 0 {
                1
            } else {
                event_capacity
            },
        }
    }

    /// Returns the interval between asynchronous supervisor poll attempts.
    pub const fn poll_interval_ms(self) -> u64 {
        self.poll_interval_ms
    }

    /// Returns the bounded command-channel capacity.
    pub const fn command_capacity(self) -> usize {
        self.command_capacity
    }

    /// Returns the bounded event-channel capacity.
    pub const fn event_capacity(self) -> usize {
        self.event_capacity
    }
}

/// Error returned by the optional asynchronous supervisor.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AsyncSupervisorError {
    /// The synchronous supervisor rejected an adapter registration.
    Adapter(AdapterSupervisorError),
    /// The supervisor was started outside a Tokio runtime.
    NoRuntime,
    /// The actor task is no longer accepting commands.
    CommandChannelClosed,
    /// The actor task stopped before returning a command response.
    ResponseChannelClosed,
    /// The actor task terminated unexpectedly.
    TaskFailed(String),
}

impl fmt::Display for AsyncSupervisorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Adapter(error) => write!(formatter, "adapter registration failed: {error}"),
            Self::NoRuntime => formatter.write_str("async supervisor requires a Tokio runtime"),
            Self::CommandChannelClosed => {
                formatter.write_str("async supervisor command channel is closed")
            }
            Self::ResponseChannelClosed => {
                formatter.write_str("async supervisor response channel is closed")
            }
            Self::TaskFailed(message) => {
                write!(formatter, "async supervisor task failed: {message}")
            }
        }
    }
}

impl Error for AsyncSupervisorError {}

impl From<AdapterSupervisorError> for AsyncSupervisorError {
    fn from(error: AdapterSupervisorError) -> Self {
        Self::Adapter(error)
    }
}

/// Result of a nonblocking attempt to receive one asynchronous supervisor event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncEventPollError {
    /// No event is currently queued.
    Empty,
    /// The supervisor task has stopped and will not produce more events.
    Closed,
}

impl fmt::Display for AsyncEventPollError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("no asynchronous supervisor event is ready"),
            Self::Closed => formatter.write_str("asynchronous supervisor event channel is closed"),
        }
    }
}

impl Error for AsyncEventPollError {}

/// Summary returned after an asynchronous supervisor actor drains and stops.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct AsyncSupervisorShutdownReport {
    /// Number of scheduled adapter polls completed by the actor.
    pub polls: u64,
    /// Number of events delivered to the bounded event channel.
    pub events_emitted: u64,
    /// Number of in-flight events abandoned because delivery could not continue.
    pub events_abandoned: u64,
    /// Final synchronous supervisor snapshot at actor shutdown.
    pub final_snapshot: AdapterSupervisorSnapshot,
    /// Final per-source telemetry after both staging and receiver queues are dropped.
    /// Unlike events_abandoned, source counts include unread channel entries.
    pub source_metrics: Vec<RuntimeSourceMetricsSnapshot>,
}

/// Cloneable command handle for an [`AsyncAdapterSupervisor`].
#[derive(Clone)]
pub struct AsyncAdapterSupervisorHandle {
    commands: mpsc::Sender<Command>,
}

impl AsyncAdapterSupervisorHandle {
    /// Registers an adapter through the asynchronous control plane.
    pub async fn add_adapter(
        &self,
        id: impl Into<String>,
        adapter: Box<dyn MarketDataAdapter>,
    ) -> Result<AdapterHandle, AsyncSupervisorError> {
        let (reply, response) = oneshot::channel();
        self.commands
            .send(Command::AddAdapter {
                id: id.into(),
                adapter,
                reply,
            })
            .await
            .map_err(|_| AsyncSupervisorError::CommandChannelClosed)?;
        response
            .await
            .map_err(|_| AsyncSupervisorError::ResponseChannelClosed)?
            .map_err(AsyncSupervisorError::from)
    }

    /// Connects every registered adapter and returns aggregate health.
    pub async fn connect_all(&self) -> Result<AdapterSupervisorSnapshot, AsyncSupervisorError> {
        let (reply, response) = oneshot::channel();
        self.commands
            .send(Command::ConnectAll { reply })
            .await
            .map_err(|_| AsyncSupervisorError::CommandChannelClosed)?;
        response
            .await
            .map_err(|_| AsyncSupervisorError::ResponseChannelClosed)
    }

    /// Queries per-source telemetry, including shared async queue measurements.
    /// This control command remains serviced while output is backpressured.
    ///
    /// # Errors
    /// Returns a channel error when the actor has stopped accepting commands or
    /// cannot deliver the response. Cancelling this query does not change events.
    pub async fn source_metrics(
        &self,
    ) -> Result<Vec<RuntimeSourceMetricsSnapshot>, AsyncSupervisorError> {
        let (reply, response) = oneshot::channel();
        self.commands
            .send(Command::SourceMetrics { reply })
            .await
            .map_err(|_| AsyncSupervisorError::CommandChannelClosed)?;
        response
            .await
            .map_err(|_| AsyncSupervisorError::ResponseChannelClosed)
    }

    /// Returns a clone of the latest aggregate snapshot without polling.
    pub async fn snapshot(&self) -> Result<AdapterSupervisorSnapshot, AsyncSupervisorError> {
        let (reply, response) = oneshot::channel();
        self.commands
            .send(Command::Snapshot { reply })
            .await
            .map_err(|_| AsyncSupervisorError::CommandChannelClosed)?;
        response
            .await
            .map_err(|_| AsyncSupervisorError::ResponseChannelClosed)
    }
}

/// Tokio-backed actor that schedules the synchronous adapter supervisor.
///
/// The existing synchronous [`AdapterSupervisor`] remains the source of truth
/// for connection, polling, health, restart, and event-admission semantics.
/// This type adds bounded asynchronous command and event channels around that
/// owner. Tokio is optional and is enabled only with the `async-supervisor`
/// feature.
pub struct AsyncAdapterSupervisor {
    handle: AsyncAdapterSupervisorHandle,
    events: mpsc::Receiver<TimedSupervisedEvent>,
    task: JoinHandle<ActorExit>,
}

impl AsyncAdapterSupervisor {
    /// Starts an asynchronous supervisor on the currently entered Tokio runtime.
    ///
    /// The actor invokes each adapter's synchronous `poll` method from its
    /// Tokio task. Adapter implementations used here must therefore keep
    /// `poll` bounded and nonblocking; this wrapper does not turn a blocking
    /// provider SDK call into asynchronous I/O. Hosts with blocking SDKs
    /// should isolate those calls in a dedicated adapter thread instead of
    /// placing them on a shared Tokio worker.
    pub fn start(
        mut supervisor: AdapterSupervisor,
        config: AsyncAdapterSupervisorConfig,
    ) -> Result<Self, AsyncSupervisorError> {
        let runtime = Handle::try_current().map_err(|_| AsyncSupervisorError::NoRuntime)?;
        supervisor.configure_async_queue(config.event_capacity());
        let (command_sender, command_receiver) = mpsc::channel(config.command_capacity());
        let (event_sender, event_receiver) = mpsc::channel(config.event_capacity());
        let handle = AsyncAdapterSupervisorHandle {
            commands: command_sender,
        };
        let task = runtime.spawn(run_actor(
            supervisor,
            config,
            command_receiver,
            event_sender,
        ));
        Ok(Self {
            handle,
            events: event_receiver,
            task,
        })
    }

    /// Returns a cloneable handle for asynchronous control-plane commands.
    pub fn handle(&self) -> AsyncAdapterSupervisorHandle {
        self.handle.clone()
    }

    /// Waits for the next routed event, or `None` after actor shutdown.
    pub async fn recv_event(&mut self) -> Option<SupervisedAdapterEvent> {
        self.events.recv().await.map(TimedSupervisedEvent::deliver)
    }

    /// Attempts to receive one routed event without awaiting.
    pub fn try_recv_event(&mut self) -> Result<SupervisedAdapterEvent, AsyncEventPollError> {
        match self.events.try_recv() {
            Ok(event) => Ok(event.deliver()),
            Err(mpsc::error::TryRecvError::Empty) => Err(AsyncEventPollError::Empty),
            Err(mpsc::error::TryRecvError::Disconnected) => Err(AsyncEventPollError::Closed),
        }
    }

    /// Requests graceful actor shutdown and waits for its final report.
    ///
    /// The event channel uses backpressure. Drain queued events before calling
    /// this method when the host needs every already-emitted event; an
    /// in-flight batch is otherwise reported as abandoned when shutdown
    /// interrupts delivery.
    pub async fn shutdown(self) -> Result<AsyncSupervisorShutdownReport, AsyncSupervisorError> {
        let Self {
            handle,
            events: _events,
            task,
        } = self;
        let (reply, response) = oneshot::channel();
        handle
            .commands
            .send(Command::Shutdown { reply })
            .await
            .map_err(|_| AsyncSupervisorError::CommandChannelClosed)?;
        response
            .await
            .map_err(|_| AsyncSupervisorError::ResponseChannelClosed)?;
        let exit = task
            .await
            .map_err(|error| AsyncSupervisorError::TaskFailed(error.to_string()))?;
        drop(_events); // Envelope drops account for unread channel entries first.
        Ok(exit.report())
    }
}

enum Command {
    AddAdapter {
        id: String,
        adapter: Box<dyn MarketDataAdapter>,
        reply: oneshot::Sender<Result<AdapterHandle, AdapterSupervisorError>>,
    },
    ConnectAll {
        reply: oneshot::Sender<AdapterSupervisorSnapshot>,
    },
    Snapshot {
        reply: oneshot::Sender<AdapterSupervisorSnapshot>,
    },
    SourceMetrics {
        reply: oneshot::Sender<Vec<RuntimeSourceMetricsSnapshot>>,
    },
    Shutdown {
        reply: oneshot::Sender<()>,
    },
}

async fn run_actor(
    mut supervisor: AdapterSupervisor,
    config: AsyncAdapterSupervisorConfig,
    mut commands: mpsc::Receiver<Command>,
    events: mpsc::Sender<TimedSupervisedEvent>,
) -> ActorExit {
    let mut ticker = tokio::time::interval(Duration::from_millis(config.poll_interval_ms()));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut pending_events = Vec::new();
    let mut timed_pending = Vec::new();
    let mut polls: u64 = 0;
    let mut events_emitted: u64 = 0;
    let mut events_abandoned: u64 = 0;

    loop {
        tokio::select! {
            command = commands.recv() => {
                let should_stop = match command {
                    Some(command) => handle_command(&mut supervisor, command),
                    None => true,
                };
                if should_stop {
                    break;
                }
            }
            _ = ticker.tick() => {
                polls = polls.saturating_add(1);
                let _ = supervisor.poll_all(&mut pending_events);
                let ready_at = supervisor.now_ns();
                timed_pending.extend(pending_events.drain(..).map(|event| supervisor.timed_event(event, ready_at)));
                if emit_pending_events(
                    &mut supervisor,
                    &mut commands,
                    &events,
                    &mut timed_pending,
                    &mut events_emitted,
                    &mut events_abandoned,
                )
                .await
                {
                    break;
                }
            }
        }
    }

    ActorExit {
        supervisor,
        polls,
        events_emitted,
        events_abandoned,
    }
}

fn handle_command(supervisor: &mut AdapterSupervisor, command: Command) -> bool {
    match command {
        Command::AddAdapter { id, adapter, reply } => {
            let _ = reply.send(supervisor.add_adapter(id, adapter));
            false
        }
        Command::ConnectAll { reply } => {
            let _ = reply.send(supervisor.connect_all().clone());
            false
        }
        Command::Snapshot { reply } => {
            let _ = reply.send(supervisor.snapshot().clone());
            false
        }
        Command::SourceMetrics { reply } => {
            let _ = reply.send(supervisor.source_metrics());
            false
        }
        Command::Shutdown { reply } => {
            let _ = reply.send(());
            true
        }
    }
}

async fn emit_pending_events(
    supervisor: &mut AdapterSupervisor,
    commands: &mut mpsc::Receiver<Command>,
    events: &mpsc::Sender<TimedSupervisedEvent>,
    pending_events: &mut Vec<TimedSupervisedEvent>,
    events_emitted: &mut u64,
    events_abandoned: &mut u64,
) -> bool {
    let mut pending = pending_events.drain(..);
    while let Some(event) = pending.next() {
        let mut event = Some(event);
        loop {
            tokio::select! {
                permit = events.reserve() => match permit {
                    Ok(permit) => {
                        let mut delivered = event.take().expect("pending event exists");
                        delivered.mark_enqueued();
                        permit.send(delivered);
                        *events_emitted = events_emitted.saturating_add(1);
                        break;
                    }
                    Err(_) => {
                        *events_abandoned = events_abandoned
                            .saturating_add(1 + pending.count() as u64);
                        return true;
                    }
                },
                command = commands.recv() => match command {
                    Some(command) => {
                        if handle_command(supervisor, command) {
                            *events_abandoned = events_abandoned
                                .saturating_add(1 + pending.count() as u64);
                            return true;
                        }
                    }
                    None => {
                        *events_abandoned = events_abandoned
                            .saturating_add(1 + pending.count() as u64);
                        return true;
                    }
                }
            }
        }
    }
    false
}

struct ActorExit {
    supervisor: AdapterSupervisor,
    polls: u64,
    events_emitted: u64,
    events_abandoned: u64,
}
impl ActorExit {
    fn report(mut self) -> AsyncSupervisorShutdownReport {
        self.supervisor.cancel_telemetry_recoveries();
        let mut source_metrics = self.supervisor.source_metrics();
        for source in &mut source_metrics {
            source.readiness = crate::RuntimeSourceReadiness::Stopped;
        }
        AsyncSupervisorShutdownReport {
            polls: self.polls,
            events_emitted: self.events_emitted,
            events_abandoned: self.events_abandoned,
            final_snapshot: self.supervisor.snapshot().clone(),
            source_metrics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AdapterSupervisorConfig;
    use of_adapters::MockAdapter;

    #[test]
    fn start_requires_an_entered_tokio_runtime() {
        let result = AsyncAdapterSupervisor::start(
            AdapterSupervisor::new(),
            AsyncAdapterSupervisorConfig::default(),
        );
        assert!(matches!(result, Err(AsyncSupervisorError::NoRuntime)));
    }

    #[test]
    fn async_supervisor_connects_and_shuts_down() {
        use of_adapters::RawEvent;
        use of_core::{Side, SymbolId, TradePrint};

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("build runtime");
        runtime.block_on(async {
            let mut async_supervisor = AsyncAdapterSupervisor::start(
                AdapterSupervisor::with_config(AdapterSupervisorConfig::new()),
                AsyncAdapterSupervisorConfig::new(1, 4, 4),
            )
            .expect("start async supervisor");
            let handle = async_supervisor.handle();
            let mut adapter = MockAdapter::default();
            adapter.push_event(RawEvent::Trade(TradePrint {
                symbol: SymbolId {
                    venue: "CME".to_owned(),
                    symbol: "ESM6".to_owned(),
                },
                price: 5_000,
                size: 1,
                aggressor_side: Side::Ask,
                sequence: 1,
                ts_exchange_ns: 1,
                ts_recv_ns: 2,
            }));
            handle
                .add_adapter("mock", Box::new(adapter))
                .await
                .expect("add adapter");
            let connected = handle.connect_all().await.expect("connect adapters");
            assert!(connected.is_available());

            let routed =
                tokio::time::timeout(Duration::from_secs(1), async_supervisor.recv_event())
                    .await
                    .expect("event timeout")
                    .expect("event stream closed");
            assert_eq!(routed.adapter.index(), 0);
            let report = async_supervisor.shutdown().await.expect("shutdown");
            assert!(report.polls > 0);
            assert_eq!(report.events_emitted, 1);
            assert_eq!(report.events_abandoned, 0);
            assert!(report.final_snapshot.is_available());
        });
    }
}
