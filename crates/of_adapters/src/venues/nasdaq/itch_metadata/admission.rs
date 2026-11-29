//! Contiguous admission with independent observation age and host processing time.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/nasdaq/itch_metadata` beside `contracts`, `readiness`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;

impl ItchMetadataState {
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
        self.admit_observed_payload(sequence, received_ns, received_ns, payload)
    }

    /// Admits a sequenced payload with its original receipt and a separate host clock.
    ///
    /// `observed_ns` is the original first receipt used for metadata age and
    /// provenance. It may precede other retained observations or the generation's
    /// admission-clock anchor. `admitted_ns` is the nondecreasing host admission
    /// time and must not precede this observation. All timestamps use the same
    /// host epoch; this method does not translate exchange or source-day time.
    /// Delayed replay never refreshes metadata simply because it is processed now.
    /// Duplicates retain the existing idempotence and change no stored timestamp.
    /// Sequence, component and lifecycle rules match `admit_payload`.
    ///
    /// # Errors
    /// Rejects unavailable generations, malformed/component-invalid payloads,
    /// regressing admission clocks, future observations and stale sequences
    /// without changing state. Valid discontinuities return invalidation outcomes.
    pub fn admit_observed_payload(
        &mut self,
        sequence: u64,
        observed_ns: u64,
        admitted_ns: u64,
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
        if admitted_ns < self.last_admitted_ns {
            return Err(ItchMetadataError::ClockRegressed);
        }
        if observed_ns > admitted_ns {
            return Err(ItchMetadataError::ObservationAfterAdmission);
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
                self.receive_times[index][message.header().stock_locate as usize] = observed_ns;
            } else {
                self.global_receive_times[index - 3] = observed_ns;
            }
            self.last_metadata_sequence = Some(sequence);
        }
        self.last_sequence = Some(sequence);
        self.last_admitted_ns = admitted_ns;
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
