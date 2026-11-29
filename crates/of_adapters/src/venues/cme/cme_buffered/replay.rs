//! Complete candidate snapshot/replay batches; no partial publication or byte release.
//!
//! It contains the implementation helpers for this module responsibility. The file is grouped under
//! `crates/of_adapters/src/venues/cme/cme_buffered` beside `application`, `contracts`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use super::*;
use crate::CmeMdpMbpRecoveryDecision;

impl<const CAPACITY: usize> CmeMdpBufferedRecovery<CAPACITY> {
    /// Stages all configured snapshots and replays retained packets atomically.
    ///
    /// The decoder contract is the same as [`Self::on_packet_with`]. It runs once
    /// for capture-boundary validation and again for packets newer than the
    /// minimum accepted snapshot. Different per-instrument anchors are respected;
    /// snapshot-covered rows do not mutate books. Newer packets must be contiguous.
    /// Only complete successful replay publishes books/channel and releases bytes.
    /// Pending snapshots and every error retain the whole queue and previous books.
    ///
    /// # Errors
    /// Wrong phase/context/snapshot coverage, bad decode/book/sequence/time evidence
    /// or incomplete replay rejects without publishing any candidate state. External
    /// callback effects are not rolled back; decoders must avoid such publication.
    pub fn recover_with_snapshots<F>(
        &mut self,
        snapshots: &[CmeMdpPreparedBookSnapshot<'_>],
        mut decode: F,
    ) -> Result<CmeMdpBufferedReplay, CmeMdpBufferedError>
    where
        F: FnMut(
            CmeMdpRetainedPacket<'_>,
            &mut CmeMdpPacketApplication<'_, CAPACITY>,
        ) -> Result<(), CmeMdpBufferedError>,
    {
        use CmeMdpBufferedError as Error;
        if self.phase != CmeMdpBufferedState::Capturing {
            return Err(Error::InvalidPhase);
        }
        if snapshots.len() != self.sessions.len() {
            return Err(Error::IncompleteSnapshots);
        }
        self.stage_current();
        self.progress.fill(Progress::default());
        for snapshot in snapshots {
            if !Arc::ptr_eq(&self.context, &snapshot.context) {
                return Err(Error::ForeignSnapshot);
            }
            let index = self
                .scratch
                .binary_search_by_key(&snapshot.boundary.security_id(), |s| s.security_id())
                .map_err(|_| Error::UnknownInstrument(snapshot.boundary.security_id()))?;
            if self.progress[index].snapshot_sequence.is_some() {
                return Err(Error::IncompleteSnapshots);
            }
            self.progress[index].snapshot_sequence =
                Some(snapshot.boundary.last_msg_seq_num_processed());
        }
        let through = self
            .store
            .last_sequence()
            .unwrap_or(self.committed_packet_sequence());
        for index in 0..self.store.len() {
            let packet = self.store.view(index).expect("retained index");
            let mut transaction = CmeMdpPacketApplication {
                sessions: &mut self.scratch,
                progress: &mut self.progress,
                sequence: packet.packet().sequence(),
                mode: Mode::Capture,
                error: None,
            };
            decode(packet, &mut transaction)?;
            transaction.finish()?;
        }
        for snapshot in snapshots {
            let index = self
                .scratch
                .binary_search_by_key(&snapshot.boundary.security_id(), |s| s.security_id())
                .expect("snapshot identity validated");
            if snapshot.boundary.last_msg_seq_num_processed() > through {
                return Ok(CmeMdpBufferedReplay::Pending {
                    security_id: snapshot.boundary.security_id(),
                    required: snapshot.boundary.last_msg_seq_num_processed(),
                    reached: through,
                });
            }
            if self.progress[index]
                .boundary_time
                .is_some_and(|time| time != snapshot.boundary.transact_time_ns())
            {
                return Err(Error::SnapshotTimeConflict(snapshot.boundary.security_id()));
            }
            let decision = self.scratch[index].observe_snapshot(
                snapshot.boundary,
                snapshot.bids,
                snapshot.offers,
            )?;
            if !matches!(
                decision.recovery_decision(),
                CmeMdpMbpRecoveryDecision::SnapshotAccepted { .. }
            ) {
                return Err(Error::ApplicationNotAccepted);
            }
            self.scratch[index].complete_snapshot_installation()?;
            self.progress[index].rpt_seq = snapshot.boundary.rpt_seq();
            self.progress[index].time = snapshot.boundary.transact_time_ns();
        }
        let floor = self
            .progress
            .iter()
            .filter_map(|p| p.snapshot_sequence)
            .min()
            .expect("nonempty complete snapshots");
        let mut replayed_through = floor;
        let mut covered_packets = 0;
        let mut replayed_packets = 0;
        for index in 0..self.store.len() {
            let packet = self.store.view(index).expect("retained index");
            let sequence = packet.packet().sequence();
            if sequence <= floor {
                covered_packets += 1;
                continue;
            }
            let expected = replayed_through.checked_add(1);
            if expected != Some(sequence) {
                return Err(Error::ReplayGap {
                    expected,
                    received: sequence,
                });
            }
            let mut transaction = CmeMdpPacketApplication {
                sessions: &mut self.scratch,
                progress: &mut self.progress,
                sequence,
                mode: Mode::Replay,
                error: None,
            };
            decode(packet, &mut transaction)?;
            transaction.finish()?;
            replayed_through = sequence;
            replayed_packets += 1;
        }
        if replayed_through < through {
            return Err(Error::ReplayGap {
                expected: replayed_through.checked_add(1),
                received: through,
            });
        }
        for (session, progress) in self.scratch.iter_mut().zip(&self.progress) {
            session.complete_recovery(through, progress.rpt_seq, progress.time)?;
        }
        self.sessions.copy_from_slice(&self.scratch);
        self.channel.reset_after_recovery(through);
        self.store.clear();
        self.phase = CmeMdpBufferedState::Live;
        Ok(CmeMdpBufferedReplay::Complete {
            through_packet: through,
            covered_packets,
            replayed_packets,
        })
    }
}
