//! Checked rows can mutate only a private event candidate.
//!
//! Key declarations and helpers are `CmeMdpMatchEventApplication`. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_match_event` beside `contracts`, `decoder`; the enclosing
//! directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::{CmeMdpBufferedError, CmeMdpMboBook, CmeMdpMboOrder, CmeMdpMboUpdate, CmeMdpMbpEntry};

/// Private-message transaction passed to the complete semantic decoder.
///
/// Validate every field, group and tail before returning success. Route every
/// registered instrument's row through `observe_entry`. Out-of-scope rows may
/// be skipped only after full wire/semantic validation. Never publish externally:
/// the owner cannot roll back callback side effects. An entry error is sticky,
/// preventing callers from committing by swallowing a rejected row.
pub struct CmeMdpMatchEventApplication<'a, const CAPACITY: usize> {
    pub(super) sessions: &'a mut [CmeMdpMbpRecoverySession<CAPACITY>],
    pub(super) mbo_books: Option<&'a mut [CmeMdpMboBook<128>]>,
    pub(super) sequence: u32,
    pub(super) updates: &'a mut usize,
    pub(super) mbo_updates: &'a mut usize,
    pub(super) maximum: usize,
    pub(super) permits_rows: bool,
    pub(super) error: Option<CmeMdpMatchEventError>,
}
impl<const CAPACITY: usize> CmeMdpMatchEventApplication<'_, CAPACITY> {
    pub(super) fn reject(&mut self, error: CmeMdpMatchEventError) {
        if self.error.is_none() {
            self.error = Some(error);
        }
    }

    /// Returns whether this owner tracks a SecurityID.
    pub fn contains_instrument(&self, security_id: i32) -> bool {
        self.sessions
            .binary_search_by_key(&security_id, |s| s.security_id())
            .is_ok()
    }

    /// Applies one row with its message's exchange timestamp to private staging.
    ///
    /// # Errors
    /// Rejects unknown instruments, duplicate/missing/exhausted RptSeq, malformed
    /// rows, illegal books and rows in non-event templates. A failure poisons this
    /// transaction; neither earlier completed events in this packet nor this
    /// candidate can publish. Quiet instruments retain their own RptSeq/time.
    pub fn observe_entry(
        &mut self,
        entry: CmeMdpMbpEntry,
        transact_time_ns: u64,
    ) -> Result<(), CmeMdpMatchEventError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let result = self.apply(entry, transact_time_ns);
        if let Err(error) = result {
            self.reject(error);
        }
        result
    }

    pub(super) fn observe_implied_entry(
        &mut self,
        entry: CmeMdpMbpEntry,
        transact_time_ns: u64,
    ) -> Result<(), CmeMdpMatchEventError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let result = self.apply_implied_entry(entry, transact_time_ns);
        if let Err(error) = result {
            self.reject(error);
        }
        result
    }

    pub(super) fn observe_mbo_update(&mut self) -> Result<(), CmeMdpMatchEventError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let result = if !self.permits_rows {
            Err(
                CmeMdpBufferedError::ProtocolRejected("non-event template cannot apply MBO rows")
                    .into(),
            )
        } else if self
            .updates
            .checked_add(*self.mbo_updates)
            .is_none_or(|updates| updates >= self.maximum)
        {
            Err(CmeMdpMatchEventError::BudgetExceeded("event updates"))
        } else {
            *self.mbo_updates += 1;
            Ok(())
        };
        if let Err(error) = result {
            self.reject(error);
        }
        result
    }

    pub(super) fn observe_mbo_order_update(
        &mut self,
        update: CmeMdpMboUpdate,
    ) -> Result<(), CmeMdpMatchEventError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let result = self.apply_mbo_order_update(update);
        if let Err(error) = result {
            self.reject(error);
        }
        result
    }

    fn apply_mbo_order_update(
        &mut self,
        update: CmeMdpMboUpdate,
    ) -> Result<(), CmeMdpMatchEventError> {
        if !self.permits_rows {
            return Err(CmeMdpBufferedError::ProtocolRejected(
                "non-event template cannot apply MBO rows",
            )
            .into());
        }
        if self
            .updates
            .checked_add(*self.mbo_updates)
            .is_none_or(|updates| updates >= self.maximum)
        {
            return Err(CmeMdpMatchEventError::BudgetExceeded("event updates"));
        }
        if let Some(books) = self.mbo_books.as_deref_mut() {
            let index = books
                .binary_search_by_key(&update.security_id, |book| book.security_id())
                .map_err(|_| CmeMdpBufferedError::UnknownInstrument(update.security_id))?;
            books[index]
                .apply(update)
                .map_err(CmeMdpMatchEventError::Mbo)?;
        }
        *self.mbo_updates += 1;
        Ok(())
    }

    pub(super) fn find_mbo_order(&self, order_id: u64) -> Option<CmeMdpMboOrder> {
        self.mbo_books
            .as_deref()?
            .iter()
            .find_map(|book| book.get_by_order_id(order_id).copied())
    }

    pub(super) fn has_mbo_state(&self) -> bool {
        self.mbo_books.is_some()
    }

    fn apply(&mut self, entry: CmeMdpMbpEntry, time: u64) -> Result<(), CmeMdpMatchEventError> {
        if !self.permits_rows {
            return Err(CmeMdpBufferedError::ProtocolRejected(
                "non-event template cannot apply book rows",
            )
            .into());
        }
        if self
            .updates
            .checked_add(*self.mbo_updates)
            .is_none_or(|updates| updates >= self.maximum)
        {
            return Err(CmeMdpMatchEventError::BudgetExceeded("event updates"));
        }
        let index = self
            .sessions
            .binary_search_by_key(&entry.security_id, |s| s.security_id())
            .map_err(|_| CmeMdpBufferedError::UnknownInstrument(entry.security_id))?;
        let session = &mut self.sessions[index];
        let expected = session
            .recovery()
            .last_rpt_seq()
            .and_then(|seq| seq.checked_add(1));
        if expected != Some(entry.rpt_seq) {
            return Err(CmeMdpBufferedError::InstrumentGap {
                security_id: entry.security_id,
                expected,
                received: entry.rpt_seq,
            }
            .into());
        }
        let update = entry.into_update().map_err(CmeMdpBufferedError::from)?;
        let decision = session
            .observe_incremental(self.sequence, entry.rpt_seq, time, update)
            .map_err(CmeMdpBufferedError::from)?;
        if !decision.is_applied() {
            return Err(CmeMdpBufferedError::ApplicationNotAccepted.into());
        }
        *self.updates += 1;
        Ok(())
    }

    fn apply_implied_entry(
        &mut self,
        entry: CmeMdpMbpEntry,
        time: u64,
    ) -> Result<(), CmeMdpMatchEventError> {
        if !self.permits_rows {
            return Err(CmeMdpBufferedError::ProtocolRejected(
                "non-event template cannot apply implied rows",
            )
            .into());
        }
        if self
            .updates
            .checked_add(*self.mbo_updates)
            .is_none_or(|updates| updates >= self.maximum)
        {
            return Err(CmeMdpMatchEventError::BudgetExceeded("event updates"));
        }
        let index = self
            .sessions
            .binary_search_by_key(&entry.security_id, |session| session.security_id())
            .map_err(|_| CmeMdpBufferedError::UnknownInstrument(entry.security_id))?;
        let update = entry.into_update().map_err(CmeMdpBufferedError::from)?;
        let decision = self.sessions[index]
            .observe_implied_incremental(self.sequence, entry.rpt_seq, time, update)
            .map_err(CmeMdpBufferedError::from)?;
        if !decision.is_applied() {
            return Err(CmeMdpBufferedError::ApplicationNotAccepted.into());
        }
        *self.updates += 1;
        Ok(())
    }
}
