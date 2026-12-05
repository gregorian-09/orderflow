# Execution ledger, drop copy, and reconciliation

Order state, venue reports, drop-copy feeds, and accounting positions are separate evidence streams. The APIs in this page preserve those distinctions: idempotency prevents repeated command/report application, the drop-copy reconciler classifies independent reports, the position ledger applies fills and adjustments, and reconciliation compares local state with external snapshots. A matching report is evidence to evaluate; it is not automatically an accounting or trading decision.

## Command and report idempotency

[`IdempotencyKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L42) scopes one client command identity. [`IdempotentExecutionCommand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L78), [`IdempotencyState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L155), and [`IdempotencyDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L232) model command admission, in-progress work, duplicate delivery, and terminal completion. [`IdempotencyRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L469) has explicit capacity and checkpoint support through [`IdempotencyCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L350); a bounded registry must fail explicitly when the configured capacity is exhausted rather than silently evicting identities that may be retried.

Execution reports use a separate key and [`ExecutionReportDeduplicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1150). Its [`ExecutionReportDisposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L977) distinguishes a new report from a duplicate or conflicting reuse. The report source identifier is part of the identity boundary: do not merge independent venue/drop-copy namespaces into one source ID. Checkpoint and restore the deduplication state consistently with the order journal.

The command registry exposes [`IdempotencyMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L256): [`accepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L258), [`duplicates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L260), [`parameter_mismatches`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L262), command/client-order/adapter ID collisions ([`command_id_collisions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L264), [`client_order_id_collisions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L266), [`adapter_id_collisions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L268)), [`capacity_rejections`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L270), successful [`transitions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L272), [`recovery_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L274), and [`retired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L276). The independent report window returns [`ExecutionReportDedupMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L987), counting [`fresh`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L989), [`duplicates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L991), and evicted [`evicted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L993) identities. Its [`ExecutionReportDedupError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L999) variants are [`MissingIdentity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1001), [`InvalidCapacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1003), [`InvalidCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1005), and [`CheckpointBufferTooSmall`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1007), which carries required and available byte counts.

## Drop-copy ingestion

[`DropCopyAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L299) is a host-implemented source contract; [`InMemoryDropCopyAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L330) is a deterministic in-memory implementation. [`DropCopyReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L35) carries the report and source identity, while [`DropCopySourceHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L213) distinguishes source connectivity/health from OMS state.

[`DropCopyReconciler`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L677) compares incoming reports against local order context and retains bounded duplicate/correlation state. Its [`DropCopyObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L543) contains the classification; [`DropCopyCorrelation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L448), [`DropCopyDisposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L432), and [`DropCopyIssueFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L462) identify correlation quality and discrepancies. Configure [`DropCopyLateReportPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L419) deliberately: a late report may need review or a policy-specific state update. An in-memory adapter is not durable and must not be mistaken for a production venue feed.

### Report identity, source health, and bounded polling

[`DropCopySourceId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L23)
and [`DropCopyReportId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L25)
use fixed ASCII storage capped by
[`DROP_COPY_SOURCE_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L18)
and [`DROP_COPY_REPORT_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L20).
[`DropCopyReport::from_ids`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L67)
validates those identifiers before building a canonical report. Deduplication
uses report ID within its source namespace when present; otherwise it uses a
nonzero source sequence within that namespace. If both are absent, the report
is accepted with a missing-key issue and cannot be reliably deduplicated.

The host implements [`DropCopyAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L299)
and writes into [`DropCopyReportBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L127).
[`with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L134)
sets a hard count limit; [`push`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L146)
returns `BufferFull` without appending when full. The adapter's returned poll
count must describe the reports appended. [`DropCopySourceHealth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L213)
keeps transport state separate from order evidence. Its
[`with_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L236),
[`with_report_progress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L243),
and [`with_last_error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L254)
construct health snapshots; [`is_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L290)
is true only for the ready source state. A health snapshot is reported by the
adapter and does not authenticate its source.

The source [`DropCopySourceState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L194)
enumerates [`Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L197),
[`Connecting`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L199),
[`Ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L201),
[`Degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L203),
[`Recovering`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L205), and
[`Stopped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L207). Recovering represents
sequence-gap or replay work; it is not equivalent to readiness for reports.

### Observation results and capacity behavior

[`DropCopyReconciler::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L690)
sets duplicate-key capacity, local-order capacity, and late-report policy.
Refresh OMS correlation inputs with
[`replace_local_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L711);
this replaces local indexes but preserves duplicate and fill-progress history.
[`observe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L732)
deduplicates, checks timestamp and cumulative-fill progression, correlates by
venue order ID then client/original client ID, and returns a
[`DropCopyObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L543).
Its [`disposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L545),
[`correlation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L547),
[`issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L549),
[`local_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L551),
and [`lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L553)
separate recommended handling, state agreement, issue flags, matched identity,
and receive-minus-exchange latency. Use
[`reconciliation_eligible`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L558)
before passing an observation into any state-changing workflow; it does not
apply the drop-copy event to the OMS.

[`DropCopyIssueFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L462)
reports identity/account/route/symbol/status/quantity/price mismatches, invalid
fill totals, late timestamps, regressive fills, missing duplicate keys, and
tracking-capacity exhaustion. Operational flags such as late time are distinct
from state mismatches; [`has_state_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L566)
only tests the correlation result. Consumers should tolerate future issue bits.

[`DropCopyMetricsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L574)
reports received, unique, duplicate, late, matched, mismatched, venue-only,
fill, missing-key, capacity-exhaustion, and lag counts. Read it through
[`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L817).
[`reset_stream_history`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L823)
clears duplicate and progression history while retaining local-order
correlation indexes. Call it only when the source session's identity domain is
known to have reset; otherwise replayed reports can be treated as new.

## Position ledger

[`ProductionPositionLedger`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L642) applies typed [`LedgerFill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L147), [`LedgerAdjustment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L297), and [`LedgerMark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L389) values to a [`ProductionPosition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L420) identified by [`ProductionPositionKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L41). Fill identities are separate from adjustment IDs, so corrections and administrative entries can be idempotently addressed without mutating a previously accepted fill. Quantities and money use fixed-point integer representations; currency scale and FX-rate interpretation are explicit in [`LedgerCurrency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L34) and [`LedgerFxRate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L107).

Use [`ProductionPositionLedgerConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L481) to establish symbol/account/currency and capacity bounds. Apply methods return [`LedgerApplyResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L530) with [`LedgerApplyStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L520); errors use [`PositionLedgerError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L546). Do not treat a duplicate as a new fill or silently discard a rejected adjustment. Checkpoint state through [`PositionLedgerCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1083), [`PositionLedgerCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1331), and the file-backed implementation. Checkpoint publication and WAL coordination belong to the host's recovery transaction.

### Fill attribution and checkpoint identity

[`LedgerExecutionIdentity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L72)
deduplicates a fill within its [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L74),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L76),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L78), and
provider [`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L80)
namespace. [`LedgerExecutionIdentity::from_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L85)
derives the identity from a [`LedgerFill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L147).
Adjustments use [`LedgerAdjustmentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L36),
scoped to a [`ProductionPositionKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L41)
by [`LedgerScopedAdjustmentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L98).
This prevents an adjustment identifier from colliding across accounts, symbols, or
currencies. [`LedgerAdjustmentKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L281)
classifies [`OpeningBalance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L283),
[`TradeCorrection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L285),
[`CorporateAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L287),
[`Manual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L289), or
[`Cash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L291) mutations; the kind
describes provenance and does not itself authorize the mutation.

The bounded recent-mutation window retains [`LedgerFillAttribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L248):
the host/WAL [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L250),
execution [`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L252),
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L254),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L256),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L258),
position [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L260),
fill [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L262),
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L264),
[`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L266),
[`realized_pnl_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L268),
[`commission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L270),
[`fees`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L272), and local
[`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L274).
These records are bounded attribution history, not a substitute for the durable fill
journal.

[`PositionLedgerCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1083)
stores [`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1085),
caller-selected [`checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1087),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1089),
covered [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1091),
deterministically ordered [`positions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1093),
retained [`mutation_identities`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1095),
recent [`recent_attributions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1097), and
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1099).
[`refresh_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1104)
recomputes the canonical payload checksum; [`validate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1109)
checks schema and checksum before restore. Each retained identity is a
[`LedgerCheckpointIdentity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1045)
variant: [`Fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1047)
contains the scoped venue execution identity, and
[`Adjustment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1049)
contains the position-scoped adjustment identity. A checkpoint position row is
[`LedgerCheckpointPosition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1073),
linking its [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1075)
to the authoritative [`position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1077).

### File-backed position checkpoints

[`PositionLedgerCheckpointConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1255)
sets the storage [`root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1292),
whether [`sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1297)
syncs the file and parent directory before success, the automatic
[`max_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1302)
count, and [`max_checkpoint_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1307).
Defaults are established by [`PositionLedgerCheckpointConfig::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1264);
the builder methods [`with_sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1274),
[`with_max_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1280), and
[`with_max_checkpoint_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1286)
return the updated configuration. A zero retention limit disables automatic pruning.

[`FilePositionLedgerCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1350)
is opened with [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1360)
and exposes its [`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1366).
It implements [`PositionLedgerCheckpointStore::save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1333),
[`load_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1339),
[`list`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1342), and
[`prune`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1345).
Saving rejects invalid checksums, oversized encodings, and duplicate checkpoint IDs;
the resulting [`PositionLedgerCheckpointManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1315)
reports [`checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1317),
covered [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1319),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1321),
installed [`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1323),
encoded [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1325), and
payload [`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1327).
The store persists a checkpoint; the host still coordinates it with the ledger WAL
and decides which checkpoint is safe to publish for recovery.

### Bounded position reconciliation output

[`reconcile_production_positions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2038)
writes comparisons into a caller-owned [`PositionReconciliationBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1970).
[`with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1977)
sets the maximum row count, [`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1985)
reuses its allocation, [`as_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1990)
exposes the current rows, and [`capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1995)
returns the configured limit. Exceeding that limit returns
[`PositionLedgerError::ReconciliationBufferFull`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L589)
instead of dropping comparisons.

Each [`PositionReconciliationItem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1957)
links a [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1959)
to optional local [`local`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1961)
and external [`external`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1963)
positions, and classifies differences with
[`PositionReconciliationIssueFlags`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1907).
Its public flags are [`LOCAL_ONLY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1911),
[`EXTERNAL_ONLY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1913),
[`NET_QUANTITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1915),
[`AVERAGE_PRICE`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1917),
[`CONTRACT_MULTIPLIER`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1919),
[`REALIZED_PNL`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1921),
[`COMMISSIONS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1923),
[`FEES`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1925), and
[`DUPLICATE_EXTERNAL_KEY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1927).
The bitset can be constructed with [`empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1930),
inspected with [`bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1935),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1940), and
[`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1945).
Unknown bits should be preserved by consumers when forwarding the value.

## Block-fill allocation

[`AllocationGroup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L83)
contains an [`AllocationMethod`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L17)
and destination [`legs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L87).
The non-exhaustive method is either
[`Proportional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L20),
which distributes by configured weights, or
[`Priority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L22),
which fills target quantities in ascending priority order. An
[`AllocationLeg`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L28)
identifies [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L30),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L32),
[`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L34),
[`weight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L36),
[`target_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L38), and
[`priority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L40).
Construct proportional legs with
[`AllocationLeg::proportional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L45)
or target-limited priority legs with
[`AllocationLeg::priority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L62),
then assemble the group with [`AllocationGroup::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L92).

[`allocate_block_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L163)
returns an [`AllocationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L116)
of destination [`AllocationFill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L100)
records. Every fill preserves destination identity and carries allocated
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L108) and
[`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L110).
Proportional rounding assigns leftover units by largest remainder, then lower
priority, then original leg order; priority mode allocates in ascending
priority and leaves quantity unallocated when all finite targets are reached.
The report's [`balanced`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L126)
and [`unallocated_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L128)
make incomplete allocation explicit; compute the allocated sum with
[`allocated_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L133).
It rejects an empty group, non-positive block quantity, or a proportional group
whose total weight is zero through
[`AllocationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L141):
[`EmptyGroup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L143),
[`EmptyBlock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L145), and
[`ZeroTotalWeight`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L147).

Compare expected with actual fills using
[`reconcile_allocations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L323).
Each [`AllocationReconciliationDetail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L290)
records destination identity in
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L292),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L294),
and [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L296),
an [`issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L298), and
optional [`expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L300)
and [`actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L302)
fills. [`AllocationReconciliationIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L274)
classifies [`Matched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L276),
[`MissingActual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L278),
[`UnexpectedActual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L280),
[`QuantityMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L282),
and [`PriceMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L284).
The resulting [`AllocationReconciliationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L308)
exposes all [`details`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L310)
and [`is_clean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L315).
Reconciliation reports differences; it does not post ledger entries or decide
which allocation is authoritative.

## External reconciliation

[`ExternalPositionSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1820) is an externally observed position set. [`PositionReconciliationTolerance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1877) states allowed differences; [`reconcile_production_positions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2038) returns a [`PositionReconciliationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2011) with bounded items and issue flags. Reconciliation identifies discrepancies; it does not automatically post a ledger adjustment or declare either source authoritative.

The OMS-level coordinator additionally models evidence sources and watermarks through [`OmsReconciliationCoordinator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L437), [`OmsReconciliationSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L24), and [`OmsEvidenceWatermark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L114). Policy maps a finding to a suggested [`OmsReconciliationAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L193). The host owns source authentication, watermark freshness, operator review, and applying any resulting correction.

### Ledger and drop-copy operations

[`LedgerFill::from_execution_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L186)
converts a normalized trade event into a ledger fill under the caller's supplied
scale/configuration. Read position aggregates through
[`net_realized_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L460),
[`total_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L468), and
[`total_pnl_in_base`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L473);
the last requires a validated FX rate and does not fetch exchange-rate data.
[`ProductionPositionLedger::apply_fill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L702),
[`apply_adjustment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L772),
and [`apply_mark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L866)
apply mutations through the same sequence/idempotency/capacity boundary. A mark
updates valuation fields but is not a fill and does not alter fill identity history.

[`DropCopyReportBuffer::remaining_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L180)
reports available poll output slots. [`DropCopyReconciler::pending_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L367)
reports tracked report/correlation work, and
[`mark_degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L372)
marks the independent source degraded while retaining its diagnostic error.
Degraded state does not discard the reports already observed; the host chooses
whether to stop admission and obtain a fresh source snapshot.

### Reconciliation flags and ledger format constants

[`DropCopyReconciliationFlags::MISSING_DUPLICATE_KEY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L468), [`CLIENT_ORDER_ID_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L470), [`VENUE_ORDER_ID_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L472), [`ACCOUNT_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L474), [`ROUTE_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L476), [`SYMBOL_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L478), [`STATUS_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L480), [`CUMULATIVE_QTY_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L482), [`LEAVES_QTY_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L484), [`AVERAGE_PRICE_MISMATCH`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L486), [`INVALID_FILL_TOTAL`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L488), [`LATE_TIMESTAMP`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L490), [`REGRESSIVE_FILL`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L492), and [`TRACKING_CAPACITY_EXHAUSTED`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L494) are independent bit flags carried by reconciliation output. Combine or inspect them as flags; do not compare their numeric values as an ordered severity scale.

The position ledger fixes identifier storage with [`LEDGER_CURRENCY_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L22) and [`LEDGER_ADJUSTMENT_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L24). File-backed checkpoint compatibility is labeled by [`POSITION_LEDGER_CHECKPOINT_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L26); a version change requires the corresponding restore compatibility policy.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`DropCopyMetricsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L574)

| Field | Meaning |
| --- | --- |
| [`max_lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L598) | Maximum receive-minus-exchange latency observed. |
| [`reports_received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L576) | All reports presented to the reconciler. |
| [`unique_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L578) | Reports accepted as unique. |
| [`duplicate_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L580) | Reports suppressed as duplicates. |
| [`late_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L582) | Reports with late timestamp or regressive fill evidence. |
| [`matched_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L584) | Reports whose local state matched. |
| [`mismatched_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L586) | Reports whose local state differed. |
| [`venue_only_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L588) | Reports with no correlated local order. |
| [`fill_reports`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L590) | Unique trade/fill reports observed. |
| [`reports_without_duplicate_key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L592) | Reports that could not be deduplicated. |
| [`tracking_capacity_exhaustions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L594) | New order identities omitted because progress capacity was full. |
| [`current_lag_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L596) | Most recent receive-minus-exchange latency. |
| [`last_received_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/drop_copy.rs#L600) | Latest caller-supplied local receive timestamp. |

### [`LedgerScopedAdjustmentId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L98)

| Field | Meaning |
| --- | --- |
| [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L100) | Position key receiving the adjustment. |
| [`adjustment_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L102) | Host adjustment id. |

### [`LedgerFill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L147)

| Field | Meaning |
| --- | --- |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L149) | Globally ordered host/WAL mutation sequence. |
| [`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L151) | Venue execution id used for duplicate suppression. |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L153) | Current client order id. |
| [`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L155) | Venue order id when known. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L157) | Route producing the fill. |
| [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L159) | Position key. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L161) | Fill side. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L163) | Positive last-fill quantity. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L165) | Positive last-fill price in normalized ticks/money units. |
| [`commission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L169) | Non-negative commission in the key currency. |
| [`fees`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L171) | Non-negative exchange, clearing, regulatory, and other fees. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L173) | Exchange timestamp when available. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L175) | Local receive timestamp. |
| [`contract_multiplier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L167) | Positive contract multiplier; use `1` for spot/equity units. |

### [`LedgerAdjustment`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L297)

| Field | Meaning |
| --- | --- |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L299) | Globally ordered host/WAL mutation sequence. |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L303) | Adjustment classification. |
| [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L305) | Position key. |
| [`realized_pnl_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L311) | Gross realized PnL delta. |
| [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L321) | Host timestamp. |
| [`adjustment_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L301) | Stable adjustment id used for duplicate suppression. |
| [`quantity_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L307) | Signed quantity delta. |
| [`average_price_override`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L309) | Optional positive average-price replacement after quantity adjustment. |
| [`commission_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L313) | Commission delta; negative values permit audited corrections. |
| [`fee_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L315) | Fee delta; negative values permit audited corrections. |
| [`cash_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L317) | Cash-balance delta in key currency. |
| [`contract_multiplier_override`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L319) | Positive multiplier replacement, or zero to retain current value. |

### [`ProductionPosition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L420)

| Field | Meaning |
| --- | --- |
| [`buy_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L424) | Cumulative bought quantity. |
| [`sell_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L426) | Cumulative sold quantity. |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L428) | Average cost of the open net position. |
| [`realized_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L436) | Gross realized PnL before commission and fees. |
| [`fees`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L442) | Cumulative non-commission fees. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L448) | Last applied global ledger sequence. |
| [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L450) | Last fill/adjustment/mark timestamp. |
| [`net_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L422) | Net signed quantity. |
| [`open_cost`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L430) | Exact absolute normalized cost basis of the open position. |
| [`mark_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L432) | Last mark price, or zero when unavailable. |
| [`contract_multiplier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L434) | Positive contract multiplier. |
| [`unrealized_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L438) | Mark-to-market unrealized PnL. |
| [`commissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L440) | Cumulative commissions. |
| [`cash_balance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L444) | Cash adjustments such as dividends, funding, or interest. |
| [`gross_traded_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L446) | Cumulative gross traded notional. |

### [`ProductionPositionLedgerConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L481)

| Field | Meaning |
| --- | --- |
| [`position_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L483) | Maximum distinct position keys. |
| [`mutation_identity_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L485) | Maximum fill/adjustment identities retained for session deduplication. |
| [`attribution_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L487) | Number of recent fill attribution records retained for inspection. |

### [`ExternalPositionSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1820)

| Field | Meaning |
| --- | --- |
| [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1822) | Position key. |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1826) | Average open price. |
| [`realized_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1830) | Gross realized PnL when supplied by the source. |
| [`fees`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1834) | Cumulative other fees when supplied by the source. |
| [`as_of_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1836) | Source as-of timestamp. |
| [`net_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1824) | Signed net quantity. |
| [`contract_multiplier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1828) | Positive contract multiplier. |
| [`commissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1832) | Cumulative commissions when supplied by the source. |

### [`PositionReconciliationTolerance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1877)

| Field | Meaning |
| --- | --- |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1879) | Allowed average-price difference. |
| [`realized_pnl`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1881) | Allowed realized-PnL difference. |
| [`fees`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1885) | Allowed fee difference. |
| [`commissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1883) | Allowed commission difference. |

### [`PositionReconciliationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2011)

| Field | Meaning |
| --- | --- |
| [`compared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2013) | Compared output rows, including explicit duplicate-source rows. |
| [`matched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2015) | Keys with no issue. |
| [`mismatched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2017) | Keys with one or more issues. |
| [`local_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2019) | Local-only keys. |
| [`external_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2021) | External-only keys. |
| [`duplicate_external_keys`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2023) | Duplicate external input rows. |
| [`external_as_of_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L2025) | Latest external as-of timestamp observed. |

### [`Position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L502)

| Field | Meaning |
| --- | --- |
| [`buy_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L506) | Buy quantity. |
| [`sell_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L508) | Sell quantity. |
| [`gross_notional`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L510) | Gross traded notional. |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L512) | Average price of the current net position. |
| [`net_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L504) | Net signed quantity. |

### [`AllocationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L116)

| Field | Meaning |
| --- | --- |
| [`method`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L118) | Allocation method used. |
| [`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L122) | Average block price. |
| [`fills`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L124) | Allocation fills. |
| [`block_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L120) | Original block quantity. |

### [`OmsChildCancelTarget`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L401)

| Field | Meaning |
| --- | --- |
| [`child_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L403) | Child id. |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L405) | Current client order id. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L407) | Route for cancel dispatch. |
| [`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L409) | Remaining quantity at selection time. |

### [`OrderIntentRecoverySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L442)

| Field | Meaning |
| --- | --- |
| [`parent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L444) | Parent aggregate state. |
| [`children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/order_intent.rs#L446) | Child rows sorted by child id. |

### [`ExecutionReportDedupCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1034)

| Field | Meaning |
| --- | --- |
| [`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1036) | Checkpoint schema version. |
| [`keys`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1038) | Retained identities in eviction order. |
| [`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1040) | Deterministic checksum over schema and identities. |

### [`ProductionPositionKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L41)

| Field | Meaning |
| --- | --- |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L43) | Trading account. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L45) | Strategy attribution. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L47) | Venue-native symbol. |
| [`currency`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L49) | Settlement/reporting currency for all money fields. |

### [`LedgerMark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L389)

| Field | Meaning |
| --- | --- |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L391) | Globally ordered host/WAL mutation sequence. |
| [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L393) | Position key. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L395) | Positive mark price. |
| [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L397) | Mark timestamp. |

### [`LedgerApplyResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L530)

| Field | Meaning |
| --- | --- |
| [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L532) | Apply/duplicate classification. |
| [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L534) | Position key. |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L536) | Mutation sequence. |
| [`realized_pnl_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L538) | Gross realized PnL delta. |
| [`position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L540) | Position after the mutation, or unchanged position for a duplicate. |

### [`PositionReconciliationItem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1957)

| Field | Meaning |
| --- | --- |
| [`issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L1965) | Compact issue classification. |

### [`PositionKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L517)

| Field | Meaning |
| --- | --- |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L519) | Account id. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L521) | Strategy id. |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L523) | Symbol. |

### [`AllocationGroup`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L83)

| Field | Meaning |
| --- | --- |
| [`method`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L85) | Allocation method. |

### [`AllocationFill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L100)

| Field | Meaning |
| --- | --- |
| [`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L102) | Destination account. |
| [`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L104) | Destination route. |
| [`strategy_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_allocation.rs#L106) | Destination strategy. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`PositionLedgerError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L546)

| Variant field | Meaning |
| --- | --- |
| [`SequenceRegression.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L566) | Last successfully applied sequence. |
| [`SequenceRegression.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/position_ledger.rs#L568) | Regressing or repeated sequence received. |

## See also

- [Execution order contracts](execution-order-contracts.md)
- [Execution engine and routes](execution-engine-and-routes.md)
- [Runtime persistence](runtime-persistence.md)
- [Readiness admission](readiness-admission.md)
