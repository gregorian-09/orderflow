//! Host-driven CME channel-310 bridge into the shared market-data adapter API.
//!
//! The host owns multicast sockets, recovery connections, and trusted snapshot acquisition. This
//! adapter joins schema-13 futures definitions, a trusted complete-event MBP baseline, template-46
//! packet decoding, exact price normalization, subscription filtering, and bounded `RawEvent`
//! polling.

use crate::{
    append_cme_mdp_futures_book_snapshot_delta_through_depth, decode_cme_channel_310_template_46,
    decode_cme_mdp_instrument_definition_with_price_display, AdapterConnectionState, AdapterError,
    AdapterHealth, AdapterOperationalStatus, AdapterResult, AdapterRuntimeMode,
    CmeMdpDecodedFuturesDefinitionWithPriceDisplay,
    CmeMdpDecodedInstrumentDefinitionWithPriceDisplay, CmeMdpFeed,
    CmeMdpInstrumentDefinitionAction, CmeMdpInstrumentDefinitionApply,
    CmeMdpInstrumentDefinitionDecodeError, CmeMdpInstrumentDefinitionError,
    CmeMdpInstrumentDefinitionTable, CmeMdpInstrumentDirectory, CmeMdpInstrumentDirectoryApply,
    CmeMdpInstrumentDirectoryError, CmeMdpInstrumentPriceMetadata, CmeMdpMatchEventError,
    CmeMdpMatchEventLimits, CmeMdpMatchEventPublisher, CmeMdpMatchEventTemplate,
    CmeMdpMbpRecoverySession, CmeMdpPriceDisplayFormat, CmeMdpRuntimeEventError,
    CmeMdpRuntimeTimestamps, CmeMdpUdpPacket, RawEvent, SbeMessage, SubscribeReq, SymbolId,
    CME_MDP_BYTE_ORDER, CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID,
    CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID,
};
use of_core::{BookLevel, BookSnapshot};
use std::{error::Error, fmt};

const MAX_SBE_GROUP_ENTRIES: usize = 4096;
const MAX_SBE_GROUP_BYTES: usize = 262_144;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RuntimeDefinition {
    security_id: i32,
    template_id: u16,
    action: CmeMdpInstrumentDefinitionAction,
    price: CmeMdpInstrumentPriceMetadata,
    display_format: CmeMdpPriceDisplayFormat,
}

/// Failure while composing CME schema, recovery, and runtime event boundaries.
#[derive(Debug)]
#[non_exhaustive]
pub enum CmeMdpRuntimeAdapterError {
    /// A definition message did not match a supported schema-13 template.
    DefinitionDecode(CmeMdpInstrumentDefinitionDecodeError),
    /// Identity directory rejected an update.
    Directory(CmeMdpInstrumentDirectoryError),
    /// Scalar definition state rejected an update.
    Definition(CmeMdpInstrumentDefinitionError),
    /// The match-event owner rejected a packet or baseline.
    MatchEvent(CmeMdpMatchEventError),
    /// A completed CME event could not be represented by runtime events.
    Normalization(CmeMdpRuntimeEventError),
    /// A packet or baseline refers to a missing or non-futures definition.
    MissingFuturesDefinition {
        /// CME SecurityID whose futures identity, definition, or baseline metadata is unavailable or unusable.
        security_id: i32,
    },
    /// A packet completed an event without the timestamps needed by `RawEvent`.
    MissingEventTimestamp,
    /// A definition changed while a match event was incomplete.
    DefinitionDuringOpenEvent,
    /// Fixed-capacity staging or pending output was exhausted.
    CapacityExceeded {
        /// Capacity limit reported by the operation, expressed in that resource's units.
        capacity: usize,
    },
    /// The adapter has not installed a trusted baseline.
    BaselineMissing,
    /// An operation requires a connected adapter.
    Disconnected,
    /// The supplied subscription is not a configured CME futures symbol.
    UnknownSubscription,
    /// The ready recovery baseline has no instrument sequence or event time.
    MissingSnapshotBoundary,
    /// A subscription has zero or greater-than-defined depth.
    InvalidSubscriptionDepth,
    /// Runtime output reservation failed.
    AllocationFailed,
    /// The host snapshot receipt timestamp exceeds the runtime timestamp range.
    InvalidSnapshotTimestamp,
}

impl fmt::Display for CmeMdpRuntimeAdapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DefinitionDecode(error) => {
                write!(formatter, "CME definition decode failed: {error}")
            }
            Self::Directory(error) => write!(formatter, "CME identity update failed: {error}"),
            Self::Definition(error) => write!(formatter, "CME definition update failed: {error}"),
            Self::MatchEvent(error) => write!(formatter, "CME match-event failed: {error}"),
            Self::Normalization(error) => {
                write!(formatter, "CME runtime normalization failed: {error}")
            }
            Self::MissingFuturesDefinition { security_id } => {
                write!(
                    formatter,
                    "CME futures definition missing for SecurityID {security_id}"
                )
            }
            Self::MissingEventTimestamp => formatter
                .write_str("CME completed event lacks exchange, gateway, or host receive time"),
            Self::DefinitionDuringOpenEvent => formatter
                .write_str("CME definition update cannot cross an incomplete match-event boundary"),
            Self::CapacityExceeded { capacity } => {
                write!(
                    formatter,
                    "CME runtime adapter capacity {capacity} exceeded"
                )
            }
            Self::BaselineMissing => {
                formatter.write_str("CME runtime adapter has no trusted baseline")
            }
            Self::Disconnected => formatter.write_str("CME runtime adapter is disconnected"),
            Self::UnknownSubscription => {
                formatter.write_str("CME futures symbol is not configured")
            }
            Self::MissingSnapshotBoundary => {
                formatter.write_str("CME baseline lacks an instrument sequence or event time")
            }
            Self::InvalidSubscriptionDepth => {
                formatter.write_str("CME subscription depth is invalid")
            }
            Self::AllocationFailed => formatter.write_str("CME runtime adapter allocation failed"),
            Self::InvalidSnapshotTimestamp => {
                formatter.write_str("CME snapshot receive timestamp exceeds runtime range")
            }
        }
    }
}

impl Error for CmeMdpRuntimeAdapterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::DefinitionDecode(error) => Some(error),
            Self::Directory(error) => Some(error),
            Self::Definition(error) => Some(error),
            Self::MatchEvent(error) => Some(error),
            Self::Normalization(error) => Some(error),
            _ => None,
        }
    }
}

/// Host-driven CME MDP channel-310 futures adapter.
///
/// The adapter implements `MarketDataAdapter` in bridge mode. A host receives
/// CME datagrams and supplies each datagram through [`Self::on_datagram`]; it
/// supplies trusted recovery snapshots through [`Self::install_baseline`].
/// Every complete event is normalized and staged before any output becomes
/// visible. Packet, book, definition, and output capacities are bounded.
pub struct CmeMdpRuntimeAdapter<const CAPACITY: usize, const SYMBOL_CAPACITY: usize> {
    definitions: CmeMdpInstrumentDefinitionTable<CAPACITY>,
    directory: CmeMdpInstrumentDirectory<CAPACITY, SYMBOL_CAPACITY>,
    runtime_definitions: Vec<RuntimeDefinition>,
    scale: crate::CmeMdpDecimalPriceScale,
    publisher: Option<CmeMdpMatchEventPublisher<CAPACITY>>,
    generation: Option<u64>,
    match_event_limits: Option<CmeMdpMatchEventLimits>,
    highest_observed_packet: Option<u32>,
    previous_sessions: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    candidate_sessions: Vec<CmeMdpMbpRecoverySession<CAPACITY>>,
    subscriptions: Vec<SubscribeReq>,
    pending: Vec<RawEvent>,
    staged: Vec<RawEvent>,
    output_capacity: usize,
    group_limits: crate::SbeGroupLimits,
    connected: bool,
}

impl<const CAPACITY: usize, const SYMBOL_CAPACITY: usize>
    CmeMdpRuntimeAdapter<CAPACITY, SYMBOL_CAPACITY>
{
    /// Creates a disconnected CME bridge with fixed definition and output bounds.
    ///
    /// # Errors
    /// Rejects zero instrument, symbol, or output-queue capacities and reports
    /// failed preallocation without returning a partially initialized adapter.
    pub fn new(
        scale: crate::CmeMdpDecimalPriceScale,
        output_capacity: usize,
    ) -> Result<Self, CmeMdpRuntimeAdapterError> {
        let definitions = CmeMdpInstrumentDefinitionTable::new()
            .map_err(CmeMdpRuntimeAdapterError::Definition)?;
        let directory =
            CmeMdpInstrumentDirectory::new().map_err(CmeMdpRuntimeAdapterError::Directory)?;
        let group_limits = crate::SbeGroupLimits::new(MAX_SBE_GROUP_ENTRIES, MAX_SBE_GROUP_BYTES)
            .map_err(|_| CmeMdpRuntimeAdapterError::CapacityExceeded {
            capacity: MAX_SBE_GROUP_ENTRIES,
        })?;
        if output_capacity == 0 {
            return Err(CmeMdpRuntimeAdapterError::CapacityExceeded { capacity: 0 });
        }

        let mut runtime_definitions = Vec::new();
        let mut previous_sessions = Vec::new();
        let mut candidate_sessions = Vec::new();
        let mut subscriptions = Vec::new();
        let mut pending = Vec::new();
        let mut staged = Vec::new();
        runtime_definitions
            .try_reserve_exact(CAPACITY)
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
        previous_sessions
            .try_reserve_exact(CAPACITY)
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
        candidate_sessions
            .try_reserve_exact(CAPACITY)
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
        subscriptions
            .try_reserve_exact(CAPACITY)
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
        pending
            .try_reserve_exact(output_capacity)
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
        staged
            .try_reserve_exact(output_capacity)
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;

        Ok(Self {
            definitions,
            directory,
            runtime_definitions,
            scale,
            publisher: None,
            generation: None,
            match_event_limits: None,
            highest_observed_packet: None,
            previous_sessions,
            candidate_sessions,
            subscriptions,
            pending,
            staged,
            output_capacity,
            group_limits,
            connected: false,
        })
    }

    /// Applies one complete schema-13 Security Definition SBE message.
    ///
    /// Definition and identity tables are updated as a single candidate. A
    /// rejected update leaves both tables and retained price metadata unchanged.
    /// Definitions cannot cross an incomplete match event because that would
    /// make the event's price scale ambiguous.
    ///
    /// # Errors
    /// Rejects malformed/unsupported templates, stale or ambiguous updates,
    /// capacity exhaustion, invalid symbols, and updates during an open event.
    pub fn apply_definition_message(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), CmeMdpRuntimeAdapterError> {
        if self
            .publisher
            .as_ref()
            .is_some_and(CmeMdpMatchEventPublisher::has_pending_event)
        {
            return Err(CmeMdpRuntimeAdapterError::DefinitionDuringOpenEvent);
        }
        let message = SbeMessage::decode(bytes, CME_MDP_BYTE_ORDER).map_err(|error| {
            CmeMdpRuntimeAdapterError::DefinitionDecode(CmeMdpInstrumentDefinitionDecodeError::Sbe(
                error,
            ))
        })?;
        let decoded = decode_cme_mdp_instrument_definition_with_price_display(message)
            .map_err(CmeMdpRuntimeAdapterError::DefinitionDecode)?;
        self.apply_decoded_definition(decoded, message.header().template_id())
    }

    /// Installs a trusted complete-event baseline and its packet boundary.
    ///
    /// CME owns snapshot acquisition; the host must provide all active MBP
    /// sessions at one complete-event boundary. The adapter validates that each
    /// session is backed by an active futures definition before opening readiness.
    ///
    /// # Errors
    /// Rejects missing/mismatched definitions, invalid baselines, invalid event
    /// bounds, repeated installation, or failed publisher allocation.
    pub fn install_baseline(
        &mut self,
        generation: u64,
        through_packet: u32,
        sessions: &[CmeMdpMbpRecoverySession<CAPACITY>],
        limits: CmeMdpMatchEventLimits,
    ) -> Result<(), CmeMdpRuntimeAdapterError> {
        if self.publisher.is_some() {
            return Err(CmeMdpRuntimeAdapterError::MatchEvent(
                CmeMdpMatchEventError::InvalidConfiguration("baseline already installed"),
            ));
        }
        self.validate_baseline(sessions)?;
        self.candidate_sessions.clear();
        self.candidate_sessions.extend_from_slice(sessions);
        self.candidate_sessions
            .sort_unstable_by_key(CmeMdpMbpRecoverySession::security_id);
        let publisher =
            match Self::new_publisher(generation, through_packet, &self.candidate_sessions, limits)
            {
                Ok(publisher) => publisher,
                Err(error) => {
                    self.candidate_sessions.clear();
                    return Err(error);
                }
            };
        self.previous_sessions
            .extend_from_slice(&self.candidate_sessions);
        self.candidate_sessions.clear();
        self.publisher = Some(publisher);
        self.generation = Some(generation);
        self.match_event_limits = Some(limits);
        self.highest_observed_packet = Some(through_packet);
        Ok(())
    }

    /// Replaces a failed generation with a newer trusted complete-event baseline.
    ///
    /// Already accepted runtime events remain pollable. A fresh publisher is
    /// constructed so a trusted snapshot may add or remove instruments. The
    /// generation advances, and the anchor covers every observed packet,
    /// including packets rejected after their UDP header was decoded.
    ///
    /// # Errors
    /// Rejects invalid baselines, stale generations or packet floors, and calls
    /// made before the first publisher installation.
    pub fn restart_after_recovery(
        &mut self,
        generation: u64,
        through_packet: u32,
        sessions: &[CmeMdpMbpRecoverySession<CAPACITY>],
    ) -> Result<(), CmeMdpRuntimeAdapterError> {
        self.validate_baseline(sessions)?;
        let previous_generation = self
            .generation
            .ok_or(CmeMdpRuntimeAdapterError::BaselineMissing)?;
        if generation <= previous_generation
            || self
                .highest_observed_packet
                .is_some_and(|highest| through_packet < highest)
        {
            return Err(CmeMdpRuntimeAdapterError::MatchEvent(
                CmeMdpMatchEventError::StaleRestart,
            ));
        }
        let limits = self
            .match_event_limits
            .ok_or(CmeMdpRuntimeAdapterError::BaselineMissing)?;
        self.candidate_sessions.clear();
        self.candidate_sessions.extend_from_slice(sessions);
        self.candidate_sessions
            .sort_unstable_by_key(CmeMdpMbpRecoverySession::security_id);
        let publisher =
            match Self::new_publisher(generation, through_packet, &self.candidate_sessions, limits)
            {
                Ok(publisher) => publisher,
                Err(error) => {
                    self.candidate_sessions.clear();
                    return Err(error);
                }
            };
        self.publisher = Some(publisher);
        self.generation = Some(generation);
        self.highest_observed_packet = Some(through_packet);
        self.previous_sessions.clear();
        self.previous_sessions
            .extend_from_slice(&self.candidate_sessions);
        self.candidate_sessions.clear();
        Ok(())
    }

    /// Accepts one redundant-feed datagram and stages complete futures-book events.
    ///
    /// A gap, malformed row, incomplete event timeout, conversion failure, or
    /// full output queue closes publication. The host must install a newer
    /// trusted baseline before the bridge can resume.
    ///
    /// # Errors
    /// Rejects disconnected or uninitialized state, malformed packets, sequence
    /// gaps, semantic errors, missing event timestamps, invalid definitions, and
    /// any output that cannot be represented exactly.
    pub fn on_datagram(
        &mut self,
        source: CmeMdpFeed,
        bytes: &[u8],
        monotonic_now_ns: u64,
        receive_time_ns: u64,
    ) -> Result<usize, CmeMdpRuntimeAdapterError> {
        if !self.connected {
            return Err(CmeMdpRuntimeAdapterError::Disconnected);
        }
        if let Ok(packet) = CmeMdpUdpPacket::decode(bytes) {
            self.highest_observed_packet = Some(
                self.highest_observed_packet
                    .map_or(packet.sequence(), |highest| highest.max(packet.sequence())),
            );
        }
        self.staged.clear();
        let publisher = self
            .publisher
            .as_mut()
            .ok_or(CmeMdpRuntimeAdapterError::BaselineMissing)?;
        let result = publisher.on_packet_with_receive_time(
            source,
            bytes,
            monotonic_now_ns,
            receive_time_ns,
            |message, application| {
                decode_cme_channel_310_template_46(message, application, self.group_limits)
            },
        );
        let admission = match result {
            Ok(admission) => admission,
            Err(error) => {
                self.staged.clear();
                return Err(CmeMdpRuntimeAdapterError::MatchEvent(error));
            }
        };
        let completed = match admission {
            crate::CmeMdpMatchEventAdmission::Accepted { completed, .. } => completed,
            crate::CmeMdpMatchEventAdmission::Duplicate => return Ok(0),
        };
        if completed == 0 {
            return Ok(0);
        }

        let staged = self.normalize_completed_events(completed);
        let emitted = match staged {
            Ok(emitted) => emitted,
            Err(error) => {
                self.publisher
                    .as_mut()
                    .expect("publisher exists")
                    .invalidate();
                self.staged.clear();
                self.candidate_sessions.clear();
                return Err(error);
            }
        };
        self.pending.append(&mut self.staged);
        self.previous_sessions
            .copy_from_slice(&self.candidate_sessions);
        self.candidate_sessions.clear();
        Ok(emitted)
    }

    fn normalize_completed_events(
        &mut self,
        completed: usize,
    ) -> Result<usize, CmeMdpRuntimeAdapterError> {
        self.candidate_sessions.clear();
        self.candidate_sessions
            .extend_from_slice(&self.previous_sessions);
        let mut emitted = 0;
        let publisher = self
            .publisher
            .as_ref()
            .expect("publisher was installed above");
        for event_index in 0..completed {
            let (evidence, current) = publisher.completed_event(event_index).ok_or(
                CmeMdpRuntimeAdapterError::MatchEvent(CmeMdpMatchEventError::Failed),
            )?;
            let timestamps = CmeMdpRuntimeTimestamps {
                exchange_time_ns: evidence
                    .exchange_time_ns
                    .or(evidence.gateway_time_ns)
                    .ok_or(CmeMdpRuntimeAdapterError::MissingEventTimestamp)?,
                receive_time_ns: evidence
                    .receive_time_ns
                    .ok_or(CmeMdpRuntimeAdapterError::MissingEventTimestamp)?,
            };
            for (previous, current) in self.candidate_sessions.iter().zip(current) {
                let Some(depth) = self.subscription_depth(previous.security_id()) else {
                    continue;
                };
                let identity = self.directory.get(previous.security_id()).ok_or(
                    CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                        security_id: previous.security_id(),
                    },
                )?;
                let metadata = self
                    .runtime_definition(previous.security_id())
                    .filter(|metadata| {
                        metadata.template_id == CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID
                    })
                    .ok_or(CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                        security_id: previous.security_id(),
                    })?;
                let scalar = self.definitions.get(previous.security_id()).ok_or(
                    CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                        security_id: previous.security_id(),
                    },
                )?;
                let definition = CmeMdpDecodedFuturesDefinitionWithPriceDisplay {
                    definition: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay {
                        definition: crate::CmeMdpDecodedInstrumentDefinitionWithSymbol {
                            decoded: crate::CmeMdpDecodedInstrumentDefinition {
                                action: metadata.action,
                                definition: scalar,
                            },
                            symbol: identity.symbol(),
                        },
                        price: metadata.price,
                        display_format: metadata.display_format,
                    },
                };
                emitted += append_cme_mdp_futures_book_snapshot_delta_through_depth(
                    previous,
                    current,
                    identity,
                    definition,
                    self.scale,
                    timestamps,
                    depth,
                    &mut self.staged,
                )
                .map_err(CmeMdpRuntimeAdapterError::Normalization)?;
            }
            self.candidate_sessions.copy_from_slice(current);
        }
        if self
            .pending
            .len()
            .checked_add(self.staged.len())
            .is_none_or(|len| len > self.output_capacity)
        {
            return Err(CmeMdpRuntimeAdapterError::CapacityExceeded {
                capacity: self.output_capacity,
            });
        }
        Ok(emitted)
    }

    fn validate_baseline(
        &self,
        sessions: &[CmeMdpMbpRecoverySession<CAPACITY>],
    ) -> Result<(), CmeMdpRuntimeAdapterError> {
        if sessions.len() > CAPACITY {
            return Err(CmeMdpRuntimeAdapterError::CapacityExceeded { capacity: CAPACITY });
        }
        for session in sessions {
            let definition = self
                .runtime_definition(session.security_id())
                .filter(|definition| {
                    definition.template_id == CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID
                })
                .ok_or(CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                    security_id: session.security_id(),
                })?;
            let scalar = self.definitions.get(session.security_id()).ok_or(
                CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                    security_id: session.security_id(),
                },
            )?;
            if !session.is_ready() || session.depth() > usize::from(scalar.market_depth) {
                return Err(CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                    security_id: definition.security_id,
                });
            }
        }
        for subscription in &self.subscriptions {
            let mut matches = self.directory.iter().filter(|entry| {
                entry.symbol() == subscription.symbol.symbol.as_bytes()
                    && self
                        .runtime_definition(entry.security_id())
                        .is_some_and(|definition| {
                            definition.template_id == CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID
                        })
            });
            let Some(entry) = matches.next() else {
                return Err(CmeMdpRuntimeAdapterError::UnknownSubscription);
            };
            let available_depth = sessions
                .iter()
                .find(|session| session.security_id() == entry.security_id())
                .map_or(0, CmeMdpMbpRecoverySession::depth);
            if matches.next().is_some() || usize::from(subscription.depth_levels) > available_depth
            {
                return Err(CmeMdpRuntimeAdapterError::UnknownSubscription);
            }
        }
        Ok(())
    }

    /// Returns whether the event publisher has a live complete-event baseline.
    pub fn is_ready(&self) -> bool {
        self.publisher
            .as_ref()
            .is_some_and(CmeMdpMatchEventPublisher::is_ready)
    }

    /// Returns the trusted live recovery generation, if the publisher is ready.
    pub fn recovery_generation(&self) -> Option<u64> {
        self.is_ready().then_some(self.generation).flatten()
    }

    /// Returns the active schema definition's update-time revision for a symbol.
    ///
    /// The value is available only for a uniquely mapped subscribed futures
    /// symbol while its complete-event baseline is ready.
    pub fn definition_revision(&self, symbol: &SymbolId) -> Option<u64> {
        if !self.is_ready() || symbol.venue != "CME" {
            return None;
        }
        let mut identities = self.directory.iter().filter(|entry| {
            entry.symbol() == symbol.symbol.as_bytes()
                && self
                    .runtime_definition(entry.security_id())
                    .is_some_and(|definition| {
                        definition.template_id == CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID
                    })
        });
        let identity = identities.next()?;
        if identities.next().is_some()
            || !self
                .subscriptions
                .iter()
                .any(|subscription| subscription.symbol == *symbol)
        {
            return None;
        }
        self.definitions
            .get(identity.security_id())
            .map(|definition| definition.last_update_time_ns)
    }

    /// Returns pending normalized output awaiting the host's bounded poll.
    pub fn pending_events(&self) -> usize {
        self.pending.len()
    }

    /// Discards completed output already covered by a trusted recovery image.
    ///
    /// This is intended for an exclusive runtime recovery owner after it has
    /// closed consumers and validated that the replacement baseline covers the
    /// queued events. It changes no book or packet-sequence state.
    pub fn discard_pending_events(&mut self) {
        self.pending.clear();
    }

    /// Builds exact normalized recovery snapshots for the configured subscriptions.
    ///
    /// These snapshots are derived only from the adapter's currently installed,
    /// trusted complete-event baseline. The host supplies its receipt timestamp;
    /// no event time or sequence is invented. The result is independent staging:
    /// allocation or conversion failure leaves the adapter and output queue intact.
    ///
    /// # Errors
    /// Rejects a missing baseline, invalid receipt timestamp, missing or ambiguous
    /// subscription identity, missing sequence/timestamp evidence, unsupported
    /// price normalization, and allocation failure.
    pub fn recovery_snapshots(
        &self,
        receive_time_ns: u64,
    ) -> Result<Vec<BookSnapshot>, CmeMdpRuntimeAdapterError> {
        if !self.is_ready() {
            return Err(CmeMdpRuntimeAdapterError::BaselineMissing);
        }
        if receive_time_ns > i64::MAX as u64 {
            return Err(CmeMdpRuntimeAdapterError::InvalidSnapshotTimestamp);
        }

        let mut snapshots = Vec::new();
        snapshots
            .try_reserve_exact(self.subscriptions.len())
            .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
        for subscription in &self.subscriptions {
            let mut identities = self.directory.iter().filter(|entry| {
                entry.symbol() == subscription.symbol.symbol.as_bytes()
                    && self
                        .runtime_definition(entry.security_id())
                        .is_some_and(|definition| {
                            definition.template_id == CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID
                        })
            });
            let identity = identities
                .next()
                .ok_or(CmeMdpRuntimeAdapterError::UnknownSubscription)?;
            if identities.next().is_some() {
                return Err(CmeMdpRuntimeAdapterError::UnknownSubscription);
            }
            let session = self
                .previous_sessions
                .iter()
                .find(|session| session.security_id() == identity.security_id())
                .filter(|session| session.is_ready())
                .ok_or(CmeMdpRuntimeAdapterError::BaselineMissing)?;
            let definition = self.runtime_definition(identity.security_id()).ok_or(
                CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                    security_id: identity.security_id(),
                },
            )?;
            let scalar = self.definitions.get(identity.security_id()).ok_or(
                CmeMdpRuntimeAdapterError::MissingFuturesDefinition {
                    security_id: identity.security_id(),
                },
            )?;
            let sequence = session
                .recovery()
                .last_rpt_seq()
                .ok_or(CmeMdpRuntimeAdapterError::MissingSnapshotBoundary)?;
            let exchange_time_ns = session
                .recovery()
                .last_transact_time_ns()
                .ok_or(CmeMdpRuntimeAdapterError::MissingSnapshotBoundary)?;
            if exchange_time_ns > i64::MAX as u64 {
                return Err(CmeMdpRuntimeAdapterError::MissingSnapshotBoundary);
            }

            let depth = usize::from(subscription.depth_levels);
            if depth > session.depth() || depth > usize::from(scalar.market_depth) {
                return Err(CmeMdpRuntimeAdapterError::UnknownSubscription);
            }
            let mut bids = Vec::new();
            let mut asks = Vec::new();
            bids.try_reserve_exact(depth)
                .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
            asks.try_reserve_exact(depth)
                .map_err(|_| CmeMdpRuntimeAdapterError::AllocationFailed)?;
            for (index, level) in session.book().bids().iter().take(depth).enumerate() {
                if let Some(level) = level {
                    append_snapshot_level(
                        &mut bids,
                        index,
                        *level,
                        self.scale,
                        definition.price.display_factor_mantissa,
                    )?;
                }
            }
            for (index, level) in session.book().offers().iter().take(depth).enumerate() {
                if let Some(level) = level {
                    append_snapshot_level(
                        &mut asks,
                        index,
                        *level,
                        self.scale,
                        definition.price.display_factor_mantissa,
                    )?;
                }
            }
            snapshots.push(BookSnapshot {
                symbol: subscription.symbol.clone(),
                bids,
                asks,
                last_sequence: u64::from(sequence),
                ts_exchange_ns: exchange_time_ns,
                ts_recv_ns: receive_time_ns,
            });
        }
        Ok(snapshots)
    }

    fn apply_decoded_definition(
        &mut self,
        decoded: CmeMdpDecodedInstrumentDefinitionWithPriceDisplay<'_>,
        template_id: u16,
    ) -> Result<(), CmeMdpRuntimeAdapterError> {
        let definition = decoded.definition.decoded.definition;
        let action = decoded.definition.decoded.action;
        let mut definitions = self.definitions;
        let mut directory = self.directory;
        let definition_update = definitions
            .apply(action, definition)
            .map_err(CmeMdpRuntimeAdapterError::Definition)?;
        let identity_update = directory
            .apply(action, definition, Some(decoded.definition.symbol))
            .map_err(CmeMdpRuntimeAdapterError::Directory)?;

        let candidate = RuntimeDefinition {
            security_id: definition.security_id,
            template_id,
            action,
            price: decoded.price,
            display_format: decoded.display_format,
        };
        match self
            .runtime_definitions
            .binary_search_by_key(&candidate.security_id, |item| item.security_id)
        {
            Ok(index) if action == CmeMdpInstrumentDefinitionAction::Delete => {
                self.runtime_definitions.remove(index);
            }
            Ok(index) => {
                let previous_scalar = self
                    .definitions
                    .get(candidate.security_id)
                    .expect("candidate definition existed before update");
                if previous_scalar.last_update_time_ns == definition.last_update_time_ns
                    && self.runtime_definitions[index] != candidate
                {
                    return Err(CmeMdpRuntimeAdapterError::Definition(
                        CmeMdpInstrumentDefinitionError::AmbiguousUpdate {
                            security_id: definition.security_id,
                            update_time_ns: definition.last_update_time_ns,
                        },
                    ));
                }
                self.runtime_definitions[index] = candidate;
            }
            Err(index) if action != CmeMdpInstrumentDefinitionAction::Delete => {
                if self.runtime_definitions.len() == CAPACITY {
                    return Err(CmeMdpRuntimeAdapterError::CapacityExceeded { capacity: CAPACITY });
                }
                self.runtime_definitions.insert(index, candidate);
            }
            Err(_) => {}
        }
        self.definitions = definitions;
        self.directory = directory;
        if !matches!(
            definition_update,
            CmeMdpInstrumentDefinitionApply::Duplicate
        ) || !matches!(identity_update, CmeMdpInstrumentDirectoryApply::Duplicate)
        {
            if let Some(publisher) = &mut self.publisher {
                publisher.invalidate();
            }
        }
        Ok(())
    }

    fn new_publisher(
        generation: u64,
        through_packet: u32,
        sessions: &[CmeMdpMbpRecoverySession<CAPACITY>],
        limits: CmeMdpMatchEventLimits,
    ) -> Result<CmeMdpMatchEventPublisher<CAPACITY>, CmeMdpRuntimeAdapterError> {
        let template =
            CmeMdpMatchEventTemplate::new(CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID, 11, Some(8))
                .and_then(|template| template.with_exchange_time_offset(0))
                .map_err(CmeMdpRuntimeAdapterError::MatchEvent)?;
        CmeMdpMatchEventPublisher::new(generation, through_packet, sessions, &[template], limits)
            .map_err(CmeMdpRuntimeAdapterError::MatchEvent)
    }

    fn runtime_definition(&self, security_id: i32) -> Option<RuntimeDefinition> {
        self.runtime_definitions
            .binary_search_by_key(&security_id, |item| item.security_id)
            .ok()
            .map(|index| self.runtime_definitions[index])
    }

    fn subscription_depth(&self, security_id: i32) -> Option<usize> {
        self.directory.get(security_id).and_then(|entry| {
            self.subscriptions.iter().find_map(|subscription| {
                (subscription.symbol.venue == "CME"
                    && subscription.symbol.symbol.as_bytes() == entry.symbol())
                .then_some(usize::from(subscription.depth_levels))
            })
        })
    }
}

fn append_snapshot_level(
    output: &mut Vec<BookLevel>,
    index: usize,
    level: crate::CmeMdpMbpLevel,
    scale: crate::CmeMdpDecimalPriceScale,
    display_factor_mantissa: i64,
) -> Result<(), CmeMdpRuntimeAdapterError> {
    if level.quantity == 0 {
        return Err(CmeMdpRuntimeAdapterError::Normalization(
            CmeMdpRuntimeEventError::InvalidQuantity,
        ));
    }
    let level_index =
        u16::try_from(index + 1).map_err(|_| CmeMdpRuntimeAdapterError::CapacityExceeded {
            capacity: usize::from(u16::MAX),
        })?;
    let price = scale
        .normalize_globex_price(level.price, display_factor_mantissa)
        .map_err(|error| {
            CmeMdpRuntimeAdapterError::Normalization(CmeMdpRuntimeEventError::Price(error))
        })?;
    let size = i64::try_from(level.quantity).map_err(|_| {
        CmeMdpRuntimeAdapterError::Normalization(CmeMdpRuntimeEventError::QuantityOverflow)
    })?;
    output.push(BookLevel {
        level: level_index,
        price,
        size,
    });
    Ok(())
}

impl<const CAPACITY: usize, const SYMBOL_CAPACITY: usize> crate::MarketDataAdapter
    for CmeMdpRuntimeAdapter<CAPACITY, SYMBOL_CAPACITY>
{
    fn connect(&mut self) -> AdapterResult<()> {
        if self.publisher.is_none() {
            return Err(AdapterError::NotConfigured(
                "CME trusted baseline is missing",
            ));
        }
        self.connected = true;
        Ok(())
    }

    fn subscribe(&mut self, request: SubscribeReq) -> AdapterResult<()> {
        if !self.connected {
            return Err(AdapterError::Disconnected);
        }
        let entry = {
            let mut matches = self.directory.iter().filter(|entry| {
                request.symbol.venue == "CME"
                    && request.symbol.symbol.as_bytes() == entry.symbol()
                    && self
                        .runtime_definition(entry.security_id())
                        .is_some_and(|definition| {
                            definition.template_id == CME_MDP_FUTURES_DEFINITION_TEMPLATE_ID
                        })
            });
            let entry = matches
                .next()
                .ok_or(AdapterError::NotConfigured("unknown CME futures symbol"))?;
            if matches.next().is_some() {
                return Err(AdapterError::NotConfigured("ambiguous CME futures symbol"));
            }
            entry
        };
        if request.depth_levels == 0
            || self
                .definitions
                .get(entry.security_id())
                .is_none_or(|definition| request.depth_levels > definition.market_depth)
        {
            return Err(AdapterError::NotConfigured(
                "invalid CME subscription depth",
            ));
        }
        if self
            .previous_sessions
            .iter()
            .find(|session| session.security_id() == entry.security_id())
            .is_none_or(|session| usize::from(request.depth_levels) > session.depth())
        {
            return Err(AdapterError::NotConfigured(
                "CME subscription depth exceeds the recovered book",
            ));
        }
        if let Some(existing) = self
            .subscriptions
            .iter_mut()
            .find(|existing| existing.symbol == request.symbol)
        {
            *existing = request;
            return Ok(());
        }
        if self.subscriptions.len() == CAPACITY {
            return Err(AdapterError::Other(
                "CME subscription capacity exceeded".into(),
            ));
        }
        self.subscriptions.push(request);
        Ok(())
    }

    fn unsubscribe(&mut self, symbol: SymbolId) -> AdapterResult<()> {
        let Some(index) = self
            .subscriptions
            .iter()
            .position(|subscription| subscription.symbol == symbol)
        else {
            return Ok(());
        };
        self.subscriptions.remove(index);
        Ok(())
    }

    fn poll(&mut self, out: &mut Vec<RawEvent>) -> AdapterResult<usize> {
        if !self.connected {
            return Err(AdapterError::Disconnected);
        }
        out.try_reserve(self.pending.len())
            .map_err(|_| AdapterError::Other("CME output allocation failed".into()))?;
        let count = self.pending.len();
        out.append(&mut self.pending);
        Ok(count)
    }

    fn health(&self) -> AdapterHealth {
        AdapterHealth {
            connected: self.connected,
            degraded: !self.is_ready(),
            last_error: None,
            protocol_info: Some("CME MDP 3.0 channel 310 schema 13 bridge".into()),
        }
    }

    fn operational_status(&self) -> AdapterOperationalStatus {
        AdapterOperationalStatus::new(
            AdapterRuntimeMode::Bridge,
            if self.connected {
                AdapterConnectionState::Streaming
            } else {
                AdapterConnectionState::Disconnected
            },
        )
        .with_subscribed_symbols(
            self.subscriptions
                .iter()
                .map(|subscription| subscription.symbol.clone()),
        )
        .with_queue(self.pending.len(), Some(self.output_capacity))
        .with_loss_counters(0, 0)
    }
}
