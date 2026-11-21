//! Coordinated, generation-scoped ITCH directory and administrative controls.

use std::{fmt, sync::Arc};

use crate::{
    itch::{decode_itch5, ItchMessage},
    ItchMwcbTracker, ItchRegShoTable, ItchStockLocateDirectory, ItchSystemEventTracker,
    ItchTradingActionTable, ITCH_STOCK_LOCATE_CAPACITY,
};

#[path = "itch_metadata/contracts.rs"]
mod contracts;
#[path = "itch_metadata/readiness.rs"]
mod readiness;
pub use contracts::*;
pub use readiness::*;

/// Single-owner coordinator for one explicitly anchored ITCH application stream.
///
/// Construction preallocates full `u16` locate tables and receive-time/sequence
/// provenance. Admission and snapshots allocate nothing; generation reset clears
/// every table together. Supply **every** supported application payload, including
/// nonmetadata messages, after transport sequencing. This is not a transport,
/// book-recovery owner, trading-permission check or autonomous metadata fetcher.
/// Metadata readiness follows an immutable host-selected policy.
pub struct ItchMetadataState {
    policy: ItchMetadataPolicy,
    generation: Option<ItchMetadataGeneration>,
    context: Arc<()>,
    directory: ItchStockLocateDirectory,
    trading: ItchTradingActionTable,
    reg_sho: ItchRegShoTable,
    system: ItchSystemEventTracker,
    mwcb: ItchMwcbTracker,
    directory_sequences: Vec<u64>,
    receive_times: [Vec<u64>; 3],
    global_receive_times: [u64; 3],
    last_sequence: Option<u64>,
    last_metadata_sequence: Option<u64>,
    last_received_ns: u64,
    last_payload: [u8; 50],
    last_payload_len: usize,
    invalidated: Option<ItchMetadataInvalidation>,
}

impl fmt::Debug for ItchMetadataState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ItchMetadataState")
            .field("policy", &self.policy)
            .field("generation", &self.generation)
            .field("last_sequence", &self.last_sequence)
            .field("directory_count", &self.directory.len())
            .field("invalidated", &self.invalidated)
            .finish_non_exhaustive()
    }
}

impl ItchMetadataState {
    /// Allocates bounded locate tables without installing a generation or doing I/O.
    pub fn new(policy: ItchMetadataPolicy) -> Self {
        Self {
            policy,
            generation: None,
            context: Arc::new(()),
            directory: ItchStockLocateDirectory::new(),
            trading: ItchTradingActionTable::new(),
            reg_sho: ItchRegShoTable::new(),
            system: ItchSystemEventTracker::new(),
            mwcb: ItchMwcbTracker::new(),
            directory_sequences: vec![0; ITCH_STOCK_LOCATE_CAPACITY],
            receive_times: std::array::from_fn(|_| vec![0; ITCH_STOCK_LOCATE_CAPACITY]),
            global_receive_times: [0; 3],
            last_sequence: None,
            last_metadata_sequence: None,
            last_received_ns: 0,
            last_payload: [0; 50],
            last_payload_len: 0,
            invalidated: None,
        }
    }

    /// Returns the immutable readiness policy.
    pub const fn policy(&self) -> ItchMetadataPolicy {
        self.policy
    }

    /// Returns the active or invalidated generation descriptor, if installed.
    pub const fn generation(&self) -> Option<ItchMetadataGeneration> {
        self.generation
    }

    /// Installs an explicit new generation and resets every metadata owner together.
    ///
    /// The ID must strictly increase even when the source session is unchanged.
    /// `received_ns` anchors the new generation's monotonic receive clock; times
    /// across distinct generations are not compared. No old mapping, control,
    /// timestamp, duplicate fingerprint or readiness barrier survives the reset.
    ///
    /// # Errors
    /// Non-increasing IDs preserve all previous state and barriers unchanged.
    pub fn begin_generation(
        &mut self,
        generation: ItchMetadataGeneration,
        received_ns: u64,
    ) -> Result<(), ItchMetadataError> {
        if self
            .generation
            .is_some_and(|old| generation.id() <= old.id())
        {
            return Err(ItchMetadataError::InvalidGeneration);
        }
        let context = Arc::new(());
        self.directory.reset();
        self.trading.reset();
        self.reg_sho.reset();
        self.system.reset();
        self.mwcb.reset();
        self.directory_sequences.fill(0);
        for times in &mut self.receive_times {
            times.fill(0);
        }
        self.global_receive_times = [0; 3];
        self.last_sequence = None;
        self.last_metadata_sequence = None;
        self.last_received_ns = received_ns;
        self.last_payload_len = 0;
        self.invalidated = None;
        self.generation = Some(generation);
        self.context = context;
        Ok(())
    }

    /// Closes the generation after host-observed transport/recovery discontinuity.
    /// Stored observations remain available as historical evidence. Only a new
    /// generation can reopen admission/readiness; this call is idempotent.
    pub fn invalidate(&mut self) {
        if self.invalidated.is_none() {
            self.invalidated = Some(ItchMetadataInvalidation::ExternalDiscontinuity);
        }
    }

    fn close(&mut self, reason: ItchMetadataInvalidation) -> ItchMetadataUpdate {
        self.invalidated = Some(reason);
        ItchMetadataUpdate::Invalidated(reason)
    }

    /// Admits one complete supported ITCH payload at its contiguous application sequence.
    ///
    /// Exact immediate duplicates are idempotent and never refresh timestamps.
    /// Valid nonmetadata payloads advance continuity but do not refresh metadata.
    /// Gaps, conflicting repeats, directory remaps and sequence exhaustion return
    /// explicit invalidation outcomes without applying that offending payload.
    /// Valid late `O` and terminal `C` observations are retained, then close the
    /// generation. No discontinuity implicitly resets one constituent table.
    ///
    /// # Errors
    /// Missing/closed generation, decode/component validation, stale sequence or
    /// regressing receive time rejects without changing any state. After malformed
    /// input, hosts may explicitly invalidate before recovery. The caller owns
    /// transport-level reordering, retention and replay before this boundary.
    pub fn admit_payload(
        &mut self,
        sequence: u64,
        received_ns: u64,
        payload: &[u8],
    ) -> Result<ItchMetadataUpdate, ItchMetadataError> {
        let generation = self
            .generation
            .filter(|_| self.invalidated.is_none())
            .ok_or(ItchMetadataError::GenerationUnavailable)?;
        if payload.len() > self.last_payload.len() {
            return Err(ItchMetadataError::PayloadTooLong);
        }
        let message = decode_itch5(payload).map_err(ItchMetadataError::Decode)?;
        if received_ns < self.last_received_ns {
            return Err(ItchMetadataError::ClockRegressed);
        }
        if self.last_sequence == Some(sequence) {
            return Ok(if payload == &self.last_payload[..self.last_payload_len] {
                ItchMetadataUpdate::Duplicate
            } else {
                self.close(ItchMetadataInvalidation::ConflictingRepeat)
            });
        }
        // MAX is never accepted, so this addition cannot overflow.
        let expected = self
            .last_sequence
            .map_or(generation.first_sequence(), |last| last + 1);
        if sequence < expected {
            return Err(ItchMetadataError::StaleSequence);
        }
        if sequence > expected {
            return Ok(self.close(ItchMetadataInvalidation::SequenceGap {
                expected,
                received: sequence,
            }));
        }
        if sequence == u64::MAX {
            return Ok(self.close(ItchMetadataInvalidation::SequenceExhausted));
        }
        let had_messages = self.last_sequence.is_some();
        let component = match &message {
            ItchMessage::StockDirectory(value) => {
                if value.stock.iter().all(|byte| *byte == b' ') {
                    return Err(ItchMetadataError::EmptyDirectorySymbol);
                }
                if self
                    .directory
                    .get(value.header.stock_locate)
                    .is_some_and(|old| old.stock() != value.stock)
                {
                    return Ok(self.close(ItchMetadataInvalidation::DirectoryRemap));
                }
                self.directory
                    .apply(value)
                    .map_err(ItchMetadataError::Directory)?;
                self.directory_sequences[value.header.stock_locate as usize] = sequence;
                Some(ItchMetadataComponent::Directory)
            }
            ItchMessage::StockTradingAction(value) => {
                self.trading
                    .observe(sequence, value)
                    .map_err(ItchMetadataError::TradingAction)?;
                Some(ItchMetadataComponent::TradingAction)
            }
            ItchMessage::RegShoRestriction(value) => {
                self.reg_sho
                    .observe(sequence, value)
                    .map_err(ItchMetadataError::RegSho)?;
                Some(ItchMetadataComponent::RegSho)
            }
            ItchMessage::SystemEvent(value) => {
                self.system
                    .observe(sequence, value)
                    .map_err(ItchMetadataError::SystemEvent)?;
                Some(ItchMetadataComponent::SystemEvent)
            }
            ItchMessage::MwcbDeclineLevel(_) | ItchMessage::MwcbStatus(_) => {
                self.mwcb
                    .observe_message(sequence, &message)
                    .map_err(ItchMetadataError::Mwcb)?;
                Some(if matches!(message, ItchMessage::MwcbDeclineLevel(_)) {
                    ItchMetadataComponent::MwcbLevels
                } else {
                    ItchMetadataComponent::MwcbStatus
                })
            }
            _ => None,
        };
        if let Some(component) = component {
            let index = component.index();
            if index < 3 {
                self.receive_times[index][message.header().stock_locate as usize] = received_ns;
            } else {
                self.global_receive_times[index - 3] = received_ns;
            }
            self.last_metadata_sequence = Some(sequence);
        }
        self.last_sequence = Some(sequence);
        self.last_received_ns = received_ns;
        self.last_payload[..payload.len()].copy_from_slice(payload);
        self.last_payload_len = payload.len();
        if let ItchMessage::SystemEvent(value) = message {
            if value.event_code == b'C' {
                return Ok(self.close(ItchMetadataInvalidation::EndMessages));
            }
            if value.event_code == b'O' && had_messages {
                return Ok(self.close(ItchMetadataInvalidation::RestartObserved));
            }
        }
        Ok(component.map_or(ItchMetadataUpdate::Ignored, ItchMetadataUpdate::Applied))
    }
}
