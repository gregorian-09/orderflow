//! Coordinated, generation-scoped ITCH directory and administrative controls.
//!
//! Key declarations and helpers are `admission`, `contracts`, `readiness`, `ItchMetadataState`. The
//! file is grouped under `crates/of_adapters/src/venues/nasdaq` beside `itch`, `itch_directory`;
//! the enclosing directory separates this responsibility from adjacent module concerns.

use std::{fmt, sync::Arc};

use crate::{
    itch::{decode_itch5, ItchMessage},
    ItchMwcbTracker, ItchRegShoTable, ItchStockLocateDirectory, ItchSystemEventTracker,
    ItchTradingActionTable, ITCH_STOCK_LOCATE_CAPACITY,
};

#[path = "itch_metadata/admission.rs"]
mod admission;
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
    last_admitted_ns: u64,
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
            last_admitted_ns: 0,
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
    /// With separate observation receipts, this anchors the host admission clock;
    /// retained observations can be older while preserving their original age.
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
        self.last_admitted_ns = received_ns;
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
}
