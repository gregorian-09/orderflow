# OMS evidence and reconciliation

[`OmsReconciliationCoordinator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L437)
compares local order/position state with independently supplied recovery
evidence. It classifies differences and calculates a host policy result; it
does not authenticate a source, cancel venue orders, rewrite local orders, or
post position adjustments. Those effects require a separately authorized host
decision.

## Evidence sources and watermarks

[`OmsReconciliationSource`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L24)
names [`LocalOms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L26),
[`WalReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L28),
[`Checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L30),
[`AdapterRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L32),
[`DropCopy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L34),
[`BrokerPositions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L36),
and [`PositionLedger`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L38).
The OMS's local fill-attribution ledger is a separate type, [`PositionLedger`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_safety.rs#L528), used by safety checks; it is not the reconciliation source-set entry above.
Build required masks with [`OmsReconciliationSourceSet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L59):
[`empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L63),
[`all`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L68),
[`one`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L73),
[`with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L78),
[`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L84), and
[`bits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L89).

Each [`OmsEvidenceWatermark`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L114)
reports [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L116),
[`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L118),
complete [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L120),
[`as_of_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L122),
[`order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L124),
and [`position_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L126).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L131) stores a
watermark but does not verify its source. The host must validate evidence
before supplying it. [`OmsEvidenceStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L98)
distinguishes [`Valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L100),
[`Missing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L102),
[`Corrupt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L104),
[`Stale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L106), and
[`Incomplete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L108).

[`OmsReconciliationConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L267)
contains [`required_sources`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L269),
[`max_sequence_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L271),
and [`stale_after_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L273).
The bounds default to disabled with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L278); set them
with [`with_max_sequence_lag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L287)
and [`with_stale_after_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L293).

## Policy and findings

[`OmsReconciliationIssue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L154)
classifies [`Matched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L156),
[`VenueOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L158),
[`LocalOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L160),
[`StatusMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L162),
[`QuantityMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L164),
[`PriceMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L166),
[`PositionMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L168),
[`SourceMissing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L170),
[`SourceCorrupt`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L172),
[`SourceStale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L174),
[`SourceIncomplete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L176),
[`DuplicateEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L178),
and [`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L180).

[`OmsReconciliationPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L218)
maps findings to [`OmsReconciliationAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L193):
[`Noop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L196),
[`FailClosed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L198),
[`AcceptObservedTruth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L200),
[`CancelObservedOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L202),
[`RestateLocal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L204),
or [`RequireOperatorApproval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L206).
The open-order comparison result also carries [`ReconciliationAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L17), which classifies `Matched`, `VenueOnly`, `LocalOnly`, or `RestateFromVenue`; the OMS policy action above is the host's proposed follow-up, not this comparison classification.
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L224)
is the default; [`require_operator_approval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L231)
requires review for discrepancies. Customize with
[`with_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L241)
and query using [`action_for`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L253).
[`blocks_submissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L211)
is true except for `Noop`.

One [`OmsReconciliationFinding`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L314)
contains [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L316),
[`entity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L318),
[`issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L320),
selected [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L322),
optional [`local_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L324),
optional [`observed_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L326),
and optional [`position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L328).
[`OmsReconciliationEntity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L302)
identifies a source, order, or production-position key. Allocate output with
[`OmsReconciliationBuffer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L333)::[`with_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L340),
read it using [`as_slice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L353),
and reuse allocation with [`clear`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L348).
If the buffer is too small, the coordinator returns `BufferFull`; size it for
the largest comparison batch the host permits.

## Run a reconciliation cycle

Create the coordinator with [`OmsReconciliationCoordinator::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L448).
[`begin_cycle`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L477)
requires nonzero cycle ID and expected sequence and no active cycle. Then call
[`observe_source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L509)
once per source. Duplicate observations fail without replacing the first
watermark. Invalid status creates a finding; order or position comparison
requires valid evidence.

[`reconcile_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L564)
compares local and observed order slices by scoped identity. Findings are
deterministic: local rows first, followed by unmatched observed rows. Duplicate
identities are explicit findings. A row-count mismatch marks the source
incomplete rather than comparing a partial snapshot. Forward an existing
position report with
[`observe_position_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L658).
Finally, [`finish`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L705)
emits missing-source findings for required sources and closes the cycle;
[`summary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L734)
reads progress without finishing it.

[`OmsReconciliationSummary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L374)
contains [`cycle_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L376),
[`expected_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L378),
[`matched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L380),
[`mismatched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L382),
[`source_issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L384),
[`order_issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L386),
[`position_issues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L388),
[`observed_sources`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L390),
[`submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L392),
[`operator_approval_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L394),
[`observed_cancels_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L396),
and [`local_restates_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L398).
The host must enforce these results at the execution command boundary; the
summary is not an execution lock. [`OmsReconciliationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/reconciliation.rs#L404)
reports cycle lifecycle, source evidence, and output-capacity failures. No
action performs a venue or ledger mutation.

## Detailed open-order comparison and policy

The lower-level [`reconcile_open_orders_detailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L268)
compares local and venue [`OrderState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution_core/src/contracts/execution_core_orders.rs#L382) values
by client order ID and returns a [`VenueReconciliationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L94).
Each [`ReconciliationDetail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L80)
contains [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L82),
[`issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L84),
optional [`local`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L86), and
optional [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L88).
[`ReconciliationIssueKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L60)
distinguishes [`Matched`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L62),
[`VenueOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L64),
[`LocalOnly`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L66),
[`QuantityMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L68),
[`StatusMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L70),
[`PriceMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L72), and
[`Unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L74).
The report exposes [`details`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L96),
[`is_clean`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L101), and
[`has_discrepancies`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L108).

[`ReconciliationPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L142)
maps each issue to a [`ReconciliationPolicyAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L116):
[`Noop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L119),
[`FailClosed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L121),
[`AcceptVenueTruth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L123),
[`CancelVenueOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L125),
[`RestateVenueOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L127), or
[`RequireOperatorApproval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L129).
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L153) is
the default. Use [`require_operator_approval`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L165)
for review-gated discrepancies; configure individual findings with
[`with_venue_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L177),
[`with_local_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L183),
[`with_quantity_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L189),
[`with_status_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L195),
[`with_price_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L201), and
[`with_unknown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L207).
[`action_for`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L213)
selects the action and [`blocks_submissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L134)
reports whether that action blocks immediate submissions. These are policy outputs;
the host must enforce them and perform any cancellation or restatement.

[`evaluate_reconciliation_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L309)
converts the report and policy into a [`ReconciliationPolicyDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L251).
Its [`items`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L253)
are [`ReconciliationPolicyItem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L235)
rows carrying [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L237),
[`issue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L239),
[`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L241),
[`local`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L243), and
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L245).
Decision-level [`submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L255),
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L257),
[`operator_approval_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L259),
[`venue_cancels_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L261), and
[`local_restates_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L263)
summarize the required host response. This order-level utility does not replace the
cycle-based coordinator above, which additionally validates evidence completeness,
watermarks, sequence expectations, and position reports.

## Field semantics

These field descriptions complement the type and workflow contracts above. Each field name links directly to its declaration.

### [`ReconciliationItem`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L30)

| Field | Meaning |
| --- | --- |
| [`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L32) | Client order id. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L34) | Reconciliation action. |
| [`local`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L36) | Local state when present. |
| [`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L38) | Venue state when present. |

### [`ReconciliationReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L43)

| Field | Meaning |
| --- | --- |
| [`items`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_reconciliation.rs#L45) | Reconciliation items. |

## See also

- [Execution ledger and drop copy](execution-ledger-and-drop-copy.md) — report
  deduplication, independent report correlation, and position ledger.
- [Execution operations](execution-operations.md) — recovery and operator
  controls.
- [OMS order intents](execution-order-intents.md) — child lifecycle and
  cancellation planning.
