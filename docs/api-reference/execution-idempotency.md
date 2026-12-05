# Execution command and report idempotency

The execution stack has two different duplicate boundaries. The
[`IdempotencyRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L469)
protects caller commands from being submitted twice under a stable request
identity. The [`ExecutionReportDeduplicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1150)
protects the state fold from repeated reports from one source. Neither boundary
proves venue acceptance, durable delivery, or safe retry after an uncertain
external effect.

## Idempotent command keys and lifecycle

[`IdempotencyScopeId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L34),
[`AdapterCommandId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L36),
and [`ExecutionReportSourceId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L38)
have fixed capacities declared by
[`IDEMPOTENCY_SCOPE_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L21),
[`ADAPTER_COMMAND_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L23),
and [`EXECUTION_REPORT_SOURCE_ID_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L25).
[`IdempotencyKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L42)
contains [`scope_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L44)
and [`request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L46).
Create it through [`IdempotencyKey::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L56),
which rejects either empty component. A retry reuses the exact same scope and
request identity.

[`IdempotentExecutionCommand`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L78)
wraps submit, cancel, or amend requests. Its
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L89) and
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L98)
expose command classification/identity.
[`semantically_matches`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L111)
ignores receive timestamps but compares economic, routing, ownership, and
order-lifecycle parameters. Reusing a key with different semantics is a
parameter mismatch, not a fresh command.

[`IdempotencyState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L155)
tracks `Reserved`, `Journaled`, `Sent`, `Acknowledged`, `Rejected`,
`FailedDefinitive`, and `RecoveryPending`. The first three represent command
progress; acknowledged/rejected/definitive-failure are terminal according to
[`is_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L174).
`RecoveryPending` means the external outcome is uncertain and must be
reconciled before retry. [`IdempotencyCompletion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L186)
accepts only the three definitive terminal outcomes.

An [`IdempotencyRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L208)
contains [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L210),
[`command_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L212),
[`command`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L214),
[`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L216),
optional [`adapter_command_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L218),
[`send_attempts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L220),
timestamps [`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L222)
and [`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L224),
and mutation [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L226).
[`IdempotencyDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L232)
returns either [`Accepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L234)
or [`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L236);
[`record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L241) retrieves
the existing record from either result and
[`is_duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L248)
indicates whether new command effects must be suppressed.

## Reserve, journal, send, and resolve

Create a fixed-capacity [`IdempotencyRegistry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L469)
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L485).
[`reserve`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L510)
validates key, command, command ID, and uniqueness against current records. A
matching key and semantic command returns a duplicate without allocating a new
command; conflicting parameters or identity collisions are explicit errors.
There is no silent eviction of in-flight commands. Integrate it in this order:

1. Reserve the key and stop if the result is a duplicate.
2. Persist the command through the host's durable execution journal, then call
   [`mark_journaled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L573).
3. Send once with a stable provider command ID, then call
   [`mark_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L594).
4. Apply an authoritative outcome with
   [`complete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L646), or
   record uncertainty using
   [`mark_recovery_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L677).
5. After external reconciliation, use
   [`retry_after_reconciliation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L711)
   only when evidence establishes that retry is appropriate.

Every mutation advances the registry sequence and validates legal transitions.
Timestamps must not regress. [`retire_terminal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L734)
reclaims capacity only for a terminal record under its explicit retention
policy. Query by [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L760)
or [`get_by_command_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L765);
inspect [`capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L773),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L778),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L783),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L788),
and [`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L793).
Metrics distinguish accepted/duplicate requests, mismatches/collisions,
capacity refusal, transitions, recovery-pending records, and retirement.

## Checkpoint the registry

[`IdempotencyCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L350)
stores [`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L352),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L354),
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L356), and
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L358).
[`checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L801)
captures the registry. [`encoded_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L366)
sizes an encoding; [`encode_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L388)
writes into caller storage and reports insufficient capacity without growing
it. [`decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L425)
validates wire version, bounds, and checksum. Restore with
[`IdempotencyRegistry::restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L820)
and an explicit capacity at least as large as its record set. Checkpoint
storage and ordering relative to the command journal are host responsibilities.

Failures use [`IdempotencyError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L282),
including missing identity, invalid command, capacity, parameter/ID collision,
missing record, sequence or timestamp regression, illegal transition,
adapter-ID mismatch, nonterminal retirement, and malformed checkpoint.

## Deduplicate reports independently

[`ExecutionReportKey`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L917)
combines [`source_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L919),
[`execution_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L921),
and [`source_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L923).
Use [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L933) when
provider IDs are available or
[`from_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L958) to
derive identity from a canonical event. Keep each venue/drop-copy session in
its own `source_id` namespace. [`ExecutionReportDisposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L977)
is [`Fresh`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L979) or
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L981).

[`ExecutionReportDeduplicator::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1163)
sets bounded key capacity. [`observe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1181)
classifies a key and may evict an old key according to its fixed-capacity
policy; unlike command idempotency, this bounded cache is not the durable OMS
command ledger. [`contains`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1205),
[`capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1210),
[`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1215),
[`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1220), and
[`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1225) expose
current state. Persist [`ExecutionReportDedupCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1034)
through [`checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1230)
and restore it with [`restore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1247)
when report replay across restart must preserve duplicate decisions.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`IdempotencyError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L282)

| Variant field | Meaning |
| --- | --- |
| [`CheckpointBufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L314) | Required encoded bytes. |
| [`CheckpointBufferTooSmall.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L316) | Available output bytes. |

### [`ExecutionReportDedupError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L999)

| Variant field | Meaning |
| --- | --- |
| [`CheckpointBufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1009) | Required encoded bytes. |
| [`CheckpointBufferTooSmall.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/state/idempotency.rs#L1011) | Available output bytes. |

## See also

- [Execution ledger and drop copy](execution-ledger-and-drop-copy.md) — report
  correlation and accounting boundaries.
- [Execution operations](execution-operations.md) — journaling, recovery, and
  operator controls.
- [Concurrent execution commands](concurrent-execution.md) — bounded command
  and report processing.
