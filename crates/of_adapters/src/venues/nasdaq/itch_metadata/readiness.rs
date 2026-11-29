//! Copied provenance snapshots and owner-bound readiness handoff barriers.
//!
//! Key declarations and helpers are `ItchMetadataSnapshot`, `ItchMetadataReadyBarrier`. The file is
//! grouped under `crates/of_adapters/src/venues/nasdaq/itch_metadata` beside `admission`,
//! `contracts`; the enclosing directory separates this responsibility from adjacent module
//! concerns.

use super::*;
use crate::{
    ItchInstrument, ItchMwcbLevel, ItchMwcbLevelsObservation, ItchMwcbStatusObservation,
    ItchRegShoAction, ItchRegShoObservation, ItchSystemEventKind, ItchSystemEventObservation,
    ItchTradingActionObservation, ItchTradingState,
};
use std::sync::Arc;

/// Copied observations for one locate and a single generation/session provenance.
/// No field is synthesized when its source component is absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItchMetadataSnapshot {
    policy: ItchMetadataPolicy,
    generation: Option<ItchMetadataGeneration>,
    stock_locate: u16,
    through_sequence: Option<u64>,
    as_of_ns: u64,
    readiness: ItchMetadataReadiness,
    directory: Option<ItchObservedMetadata<ItchInstrument>>,
    trading: Option<ItchObservedMetadata<ItchTradingActionObservation>>,
    reg_sho: Option<ItchObservedMetadata<ItchRegShoObservation>>,
    system: Option<ItchObservedMetadata<ItchSystemEventObservation>>,
    levels: Option<ItchObservedMetadata<ItchMwcbLevelsObservation>>,
    status: Option<ItchObservedMetadata<ItchMwcbStatusObservation>>,
}

impl ItchMetadataSnapshot {
    /// Returns the exact completeness/freshness policy used to interpret readiness.
    pub const fn policy(self) -> ItchMetadataPolicy {
        self.policy
    }
    /// Returns the common generation/session identity for every present observation.
    pub const fn generation(self) -> Option<ItchMetadataGeneration> {
        self.generation
    }
    /// Returns the queried day-scoped stock locate.
    pub const fn stock_locate(self) -> u16 {
        self.stock_locate
    }
    /// Returns the last application sequence admitted, including nonmetadata payloads.
    pub const fn through_sequence(self) -> Option<u64> {
        self.through_sequence
    }
    /// Returns the host-supplied monotonic query time used for freshness checks.
    pub const fn as_of_ns(self) -> u64 {
        self.as_of_ns
    }
    /// Returns the earliest representable exclusive receive-age expiry of a ready snapshot.
    /// Required observations remain fresh at the inclusive configured age; this
    /// returns the following nanosecond. Optional components impose no age expiry.
    /// `None` covers unavailable readiness, disabled age expiry, or expiry beyond
    /// the representable clock range. It grants no readiness or permission.
    /// Recheck the owner-bound barrier and combine with independent host deadlines.
    pub fn freshness_deadline_ns(self) -> Option<u64> {
        if self.readiness != ItchMetadataReadiness::Ready {
            return None;
        }
        let age = self.policy.max_age_ns()?.get();
        let facts = self.facts();
        ItchMetadataComponent::ALL
            .into_iter()
            .filter(|component| self.policy.requires(*component))
            .filter_map(|component| {
                facts[component.index()]
                    .and_then(|(received, _)| received.checked_add(age))
                    .and_then(|inclusive| inclusive.checked_add(1))
            })
            .min()
    }
    /// Returns metadata completeness/freshness; it is not trading permission.
    pub const fn readiness(self) -> ItchMetadataReadiness {
        self.readiness
    }
    /// Returns raw directory attributes with their own sequence/receive evidence.
    pub const fn directory(self) -> Option<ItchObservedMetadata<ItchInstrument>> {
        self.directory
    }
    /// Returns the observed trading state/reason, including known halts and pauses.
    pub const fn trading_action(
        self,
    ) -> Option<ItchObservedMetadata<ItchTradingActionObservation>> {
        self.trading
    }
    /// Returns the observed Reg SHO state, without fabricating an unrestricted default.
    pub const fn reg_sho(self) -> Option<ItchObservedMetadata<ItchRegShoObservation>> {
        self.reg_sho
    }
    /// Returns the last session-wide System Event, preserving unknown bytes.
    pub const fn system_event(self) -> Option<ItchObservedMetadata<ItchSystemEventObservation>> {
        self.system
    }
    /// Returns the observed MWCB raw prices; no economic inference is performed.
    pub const fn mwcb_levels(self) -> Option<ItchObservedMetadata<ItchMwcbLevelsObservation>> {
        self.levels
    }
    /// Returns an observed breach; `None` is not evidence that no breach occurred.
    pub const fn mwcb_status(self) -> Option<ItchObservedMetadata<ItchMwcbStatusObservation>> {
        self.status
    }

    fn facts(&self) -> [Option<(u64, bool)>; ItchMetadataComponent::ALL.len()] {
        [
            self.directory.map(|v| (v.provenance.received_ns, false)),
            self.trading.map(|v| {
                (
                    v.provenance.received_ns,
                    matches!(v.value.state(), ItchTradingState::Unknown(_)),
                )
            }),
            self.reg_sho.map(|v| {
                (
                    v.provenance.received_ns,
                    matches!(v.value.action(), ItchRegShoAction::Unknown(_)),
                )
            }),
            self.system.map(|v| {
                (
                    v.provenance.received_ns,
                    matches!(v.value.kind(), ItchSystemEventKind::Unknown(_)),
                )
            }),
            self.levels.map(|v| (v.provenance.received_ns, false)),
            self.status.map(|v| {
                (
                    v.provenance.received_ns,
                    matches!(v.value.level(), ItchMwcbLevel::Unknown(_)),
                )
            }),
        ]
    }

    fn evaluate(&self, owner: &ItchMetadataState) -> ItchMetadataReadiness {
        use ItchMetadataReadiness as Ready;
        if self.generation.is_none() {
            return Ready::AwaitingGeneration;
        }
        if let Some(reason) = owner.invalidated {
            return Ready::Invalidated(reason);
        }
        if self.as_of_ns < owner.last_admitted_ns {
            return Ready::ClockRegressed;
        }
        let facts = self.facts();
        for component in ItchMetadataComponent::ALL {
            let required = owner.policy.requires(component);
            let Some((received, unknown)) = facts[component.index()] else {
                if required {
                    return Ready::Missing(component);
                } else {
                    continue;
                }
            };
            if required
                && owner
                    .policy
                    .max_age_ns()
                    .is_some_and(|age| self.as_of_ns - received > age.get())
            {
                return Ready::Stale(component);
            }
            if unknown
                && (required
                    || owner.policy.unknown_policy() == ItchMetadataUnknownPolicy::BlockObserved)
            {
                return Ready::Unknown(component);
            }
        }
        if let Some(directory) = self.directory {
            if self
                .trading
                .is_some_and(|v| v.value.stock() != directory.value.stock())
            {
                return Ready::SymbolMismatch(ItchMetadataComponent::TradingAction);
            }
            if self
                .reg_sho
                .is_some_and(|v| v.value.stock() != directory.value.stock())
            {
                return Ready::SymbolMismatch(ItchMetadataComponent::RegSho);
            }
        }
        Ready::Ready
    }
}

/// Checked metadata handoff evidence bound to one owner, generation and metadata revision.
///
/// Cloning preserves identity. Any new metadata observation conservatively makes
/// prior barriers obsolete, including updates to another symbol. Nonmetadata
/// continuity alone does not obsolete a barrier. Validation always rechecks
/// current receive-time freshness and generation health.
#[derive(Debug, Clone)]
pub struct ItchMetadataReadyBarrier {
    policy: ItchMetadataPolicy,
    context: Arc<()>,
    generation: ItchMetadataGeneration,
    stock_locate: u16,
    metadata_sequence: Option<u64>,
    through_sequence: u64,
}
impl ItchMetadataReadyBarrier {
    /// Returns the required-component/freshness contract proven by this barrier.
    /// Consumers must ensure this policy meets their own handoff requirements.
    pub const fn policy(&self) -> ItchMetadataPolicy {
        self.policy
    }
    /// Returns the generation/session identity under which readiness was checked.
    pub const fn generation(&self) -> ItchMetadataGeneration {
        self.generation
    }
    /// Returns the exact symbol locate covered by the barrier.
    pub const fn stock_locate(&self) -> u16 {
        self.stock_locate
    }
    /// Returns the complete application-stream anchor observed at barrier issuance.
    pub const fn through_sequence(&self) -> u64 {
        self.through_sequence
    }
    /// Returns the actual most recent metadata application sequence at issuance.
    /// Unlike the complete stream anchor, nonmetadata input does not advance it.
    pub const fn metadata_revision(&self) -> Option<u64> {
        self.metadata_sequence
    }
}

impl ItchMetadataState {
    fn observed<T>(
        &self,
        component: ItchMetadataComponent,
        stock_locate: u16,
        value: Option<(T, u64)>,
    ) -> Option<ItchObservedMetadata<T>> {
        let generation = self.generation?;
        let (value, sequence) = value?;
        let index = component.index();
        let received_ns = if index < 3 {
            self.receive_times[index][stock_locate as usize]
        } else {
            self.global_receive_times[index - 3]
        };
        Some(ItchObservedMetadata {
            value,
            provenance: ItchMetadataProvenance {
                generation_id: generation.id(),
                sequence,
                received_ns,
            },
        })
    }

    /// Copies raw observations/provenance and evaluates one symbol's metadata readiness.
    ///
    /// Old records remain inspectable after invalidation, but cannot establish a
    /// ready barrier. Unknown controls and mismatched symbols remain explicit.
    /// Required receive-age expiry is inclusive at the limit. Querying never
    /// mutates state, refreshes evidence, allocates or contacts a service.
    pub fn snapshot(&self, stock_locate: u16, now_ns: u64) -> ItchMetadataSnapshot {
        use ItchMetadataComponent as C;
        let mut snapshot = ItchMetadataSnapshot {
            policy: self.policy,
            generation: self.generation,
            stock_locate,
            through_sequence: self.last_sequence,
            as_of_ns: now_ns,
            readiness: ItchMetadataReadiness::AwaitingGeneration,
            directory: self.observed(
                C::Directory,
                stock_locate,
                self.directory
                    .get(stock_locate)
                    .copied()
                    .map(|v| (v, self.directory_sequences[stock_locate as usize])),
            ),
            trading: self.observed(
                C::TradingAction,
                stock_locate,
                self.trading
                    .get(stock_locate)
                    .copied()
                    .map(|v| (v, v.sequence())),
            ),
            reg_sho: self.observed(
                C::RegSho,
                stock_locate,
                self.reg_sho
                    .get(stock_locate)
                    .copied()
                    .map(|v| (v, v.sequence())),
            ),
            system: self.observed(
                C::SystemEvent,
                stock_locate,
                self.system.last().map(|v| (v, v.sequence())),
            ),
            levels: self.observed(
                C::MwcbLevels,
                stock_locate,
                self.mwcb.levels().map(|v| (v, v.sequence())),
            ),
            status: self.observed(
                C::MwcbStatus,
                stock_locate,
                self.mwcb.status().map(|v| (v, v.sequence())),
            ),
        };
        snapshot.readiness = snapshot.evaluate(self);
        snapshot
    }

    /// Issues an owner-bound handoff token only when current required metadata is ready.
    ///
    /// # Errors
    /// Returns the current blocking readiness reason without changing any state.
    pub fn ready_barrier(
        &self,
        stock_locate: u16,
        now_ns: u64,
    ) -> Result<ItchMetadataReadyBarrier, ItchMetadataError> {
        let snapshot = self.snapshot(stock_locate, now_ns);
        if snapshot.readiness != ItchMetadataReadiness::Ready {
            return Err(ItchMetadataError::NotReady(snapshot.readiness));
        }
        // Directory is always required, so Ready proves a generation and admitted sequence.
        Ok(ItchMetadataReadyBarrier {
            policy: self.policy,
            context: Arc::clone(&self.context),
            generation: snapshot.generation.expect("ready generation"),
            stock_locate,
            metadata_sequence: self.last_metadata_sequence,
            through_sequence: self.last_sequence.expect("ready stream anchor"),
        })
    }

    /// Rechecks owner/generation/revision and current policy before a barrier is consumed.
    ///
    /// # Errors
    /// Foreign/rebuilt/obsolete barriers or currently unready metadata are rejected.
    /// No failed or successful validation mutates readiness or stored observations.
    pub fn validate_barrier(
        &self,
        barrier: &ItchMetadataReadyBarrier,
        now_ns: u64,
    ) -> Result<(), ItchMetadataError> {
        if !Arc::ptr_eq(&self.context, &barrier.context)
            || self.last_metadata_sequence != barrier.metadata_sequence
        {
            return Err(ItchMetadataError::ObsoleteBarrier);
        }
        match self.snapshot(barrier.stock_locate, now_ns).readiness {
            ItchMetadataReadiness::Ready => Ok(()),
            reason => Err(ItchMetadataError::NotReady(reason)),
        }
    }
}
