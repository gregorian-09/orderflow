# Execution Checkpoints and Recovery

The execution recovery API captures OMS state at a WAL sequence, validates
checkpoint files, replays later records, and evaluates whether restart evidence
permits submissions. It returns reconstructed state and readiness findings; the
host still owns venue reconciliation, external position truth, operator
approval, and final dispatch gating.

## Build and store a checkpoint

[`CheckpointPosition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L21)
associates a [`key`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L23)
with a [`position`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L25).
[`ExecutionCheckpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L31)
captures [`schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L33),
[`checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L35),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L37), the
last fully applied [`last_applied_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L39),
host-selected [`route_config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L41),
[`open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L43),
[`positions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L45),
[`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L47), and
payload [`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L49).
Construct it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L54)
and set optional state with
[`with_route_config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L71),
[`with_open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L78),
[`with_positions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L85), and
[`with_kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L92).
Each builder refreshes the checksum; use
[`validate_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L104)
after decoding or direct public-field changes.

[`CheckpointPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L112)
describes host scheduling as
[`Manual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L115),
[`EveryNWalRecords`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L117),
[`EveryDurationNs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L119),
[`AfterRiskBoundary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L121),
or [`OnShutdown`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L123).
This policy is metadata; the store does not schedule checkpoints itself.
[`CheckpointConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L128)
sets the root, sync-on-save behavior, retention, and policy through
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L137),
[`with_sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L147),
[`with_max_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L153),
and [`with_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L159).
The default syncs before rename, retains eight files, and uses manual policy.
Read settings with [`root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L165),
[`sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L170),
[`max_retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L175),
and [`policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L180).

The [`ExecutionCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L239)
contract exposes [`save_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L241),
[`load_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L247),
[`list_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L250),
[`validate_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L253),
and [`prune_old`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L256).
[`FileExecutionCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L261)
implements it with [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L272),
[`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L279), and
[`checkpoint_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L284).
Installation uses a temporary file and rename; pruning can fail after a new
checkpoint was installed, so callers must inspect the store after an error.
For an existing root without creating an append handle, use
[`inspect_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L307)
or [`load_latest_from_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L319).

[`CheckpointManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L188)
reports [`checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L190),
[`last_applied_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L192),
[`created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L194),
[`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L196),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L198), and
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L200).
Read-only [`inspect_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L307)
returns [`CheckpointStoreIntegrityReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L206)
with discovered/valid/invalid file counts, total bytes, optional latest valid
checkpoint metadata, and an overall validity flag. Inspection does not create,
delete, or repair files.

The report fields are [`checkpoint_files`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L208),
[`valid_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L210),
[`invalid_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L212),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L214),
[`latest_checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L216),
[`latest_last_applied_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L218),
[`latest_created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L220),
and [`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L222).
The latest fields are `None` when no valid checkpoint is present.

## Replay after a checkpoint

[`RecoveryPlan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L444)
starts at a caller-selected sequence with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L454), or immediately
after a checkpoint with
[`from_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L465).
Builders set the expected WAL head, corruption handling, venue reconciliation
policy, and whether submissions remain disabled through
[`with_expected_latest_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L470),
[`with_corruption_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L479),
[`with_venue_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L485),
and [`with_submissions_disabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L491).
Read the resolved plan through [`replay_from`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L497),
[`expected_latest_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L502),
[`corruption_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L507),
[`venue_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L512),
and [`submissions_disabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L517).
[`RecoveryCorruptionPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L424)::[`FailClosed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L427)
stops on unusable WAL data. [`RecoveryVenuePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L433)
defaults to [`RequireReconciliation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L436);
[`HostControlled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L438)
leaves that requirement to the host. Submissions stay disabled by default.

[`RecoveredOmsState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L531)
is an immutable view of checkpoint and replay state. Construct it from a
checkpoint with [`from_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L546),
then query [`checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L557),
[`route_config_hash`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L562),
[`kill_switch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L567),
[`orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L572),
[`open_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L577),
[`open_order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L586),
and [`positions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L594).
[`RecoveryResult`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L602)
combines the [`plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L604),
reconstructed [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L606),
WAL [`replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L608),
[`commands_seen`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L610),
[`events_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L612),
[`venue_reconciliation_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L614),
and [`submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L616).
Its
[`json_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L626)
omits individual order/account/symbol identifiers.
[`recover_oms_state_from_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L961)
applies already-decoded journal events; command records are counted but do not
change order state. [`recover_oms_state_from_segmented_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L1011)
replays from an open segmented journal, while
[`recover_oms_state_from_segmented_wal_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L1029)
reads existing files without creating an append handle. The higher-level
[`recover_latest_checkpoint_from_segmented_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L1210)
loads through an [`ExecutionCheckpointStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L239);
[`recover_latest_checkpoint_from_segmented_wal_roots`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L1238)
performs strict WAL/checkpoint-root inspection and can require a checkpoint.
These functions reconstruct local state; they do not authenticate venue state
or publish runtime readiness.

## Gate restart readiness

[`RecoveryReadinessBlocker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L672)
classifies WAL integrity failure, missing or corrupt checkpoints, replay short
of the WAL head, disabled submissions, missing/blocked reconciliation,
operator approval, venue cancels, and local restatements. The non-exhaustive
blockers are [`WalIntegrityFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L674),
[`CheckpointMissing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L676),
[`CheckpointIntegrityFailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L678),
[`RecoveryDidNotReachLatestWal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L680),
[`RecoverySubmissionsDisabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L682),
[`VenueReconciliationMissing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L684),
[`ReconciliationPolicyBlocks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L686),
[`OperatorApprovalRequired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L688),
[`VenueCancelsRequired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L690),
and [`LocalRestatesRequired`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L692).
[`requires_operator_attention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L697)
identifies only the subset explicitly marked for human attention.

[`RecoveryReadinessConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L712)::[`strict`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L724)
requires valid WAL, a valid checkpoint store, replay through the latest WAL,
recovery-enabled submissions, and the required reconciliation evidence and
policy. Builder methods [`with_require_valid_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L737),
[`with_require_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L743),
[`with_require_valid_checkpoint_store`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L749),
[`with_require_recovery_latest_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L758),
[`with_require_recovery_submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L767),
[`with_require_reconciliation_when_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L776),
and [`with_require_reconciliation_policy_allows_submissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L785)
change individual requirements. Read the active settings through
[`require_valid_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L795),
[`require_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L800),
[`require_valid_checkpoint_store`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L805),
[`require_recovery_latest_wal`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L810),
[`require_recovery_submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L815),
[`require_reconciliation_when_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L820),
and [`require_reconciliation_policy_allows_submissions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L825).
[`evaluate_recovery_readiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L872)
returns [`RecoveryReadinessDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L839)
with [`submissions_enabled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L841),
[`fail_closed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L843),
[`operator_attention_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L845),
[`latest_wal_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L847),
[`latest_checkpoint_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L849),
[`latest_recovered_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L851),
[`reconciliation_items`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L853),
and [`blockers`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L855). Use
[`is_ready`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L860)
or [`has_blocker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/oms/oms_recovery.rs#L865);
the host must still enforce the decision at final dispatch.

```rust
use of_execution::{
    CheckpointConfig, ExecutionCheckpoint, ExecutionCheckpointStore,
    FileExecutionCheckpointStore, RecoveryReadinessConfig, WalSequence,
};

let store = FileExecutionCheckpointStore::open(
    CheckpointConfig::new("state/checkpoints").with_max_retained(8),
)?;
let checkpoint = ExecutionCheckpoint::new(7, WalSequence(128), 1_700_000_000_000);
let manifest = store.save_checkpoint(&checkpoint)?;
assert_eq!(manifest.last_applied_sequence, WalSequence(128));
let readiness = RecoveryReadinessConfig::strict();
assert!(readiness.require_checkpoint());
# Ok::<(), of_execution::ExecutionError>(())
```

For the lower-level binary frame contract, see [Execution Core WAL Frames](execution-core-wal.md).
