# C ABI: Execution and Algorithms

The execution C API is an additive surface over `of_execution` and
`of_execution_algos`. It uses opaque engine/algorithm handles and fixed-layout
request/event structs. The current exported constructors build simulated
execution adapters; they do not connect to a venue. A live host must connect a
real [`ExecutionAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_execution/src/engine/execution_contract.rs#L239)
through Rust or another explicitly supported native integration.

## Synchronous execution engine

Create an engine with one route using
[`of_execution_engine_create`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L138)
or a route array using
[`of_execution_engine_create_multi`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L155).
[`of_execution_route_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L269)
selects route/account/symbol policy and
[`of_execution_order_request_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L287)
describes a canonical submit. Use
[`of_execution_engine_start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L331)
before operations; stop and free with
[`of_execution_engine_stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L341)
and [`of_execution_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L350).

Submit with [`of_execution_submit_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L536),
cancel with [`of_execution_cancel_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L565),
amend with [`of_execution_amend_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L594),
and drain adapter reports with
[`of_execution_poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L623).
Each takes caller-owned [`of_execution_event_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L336)
storage and an in/out event count. Set the count to capacity before calling.
The API returns the number written on success; if capacity is insufficient,
the function reports the required length through the count. Keep request/event
memory valid for the full call. Query order state and health with
[`of_execution_get_order_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L647),
[`of_execution_health`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L671),
and [`of_execution_metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L691).

The synchronous API performs an operation and writes immediate events into
the supplied array. It does not make a remote venue accept an order; simulated
adapter acknowledgements are local behavior. See
[execution order contracts](execution-order-contracts.md) and
[execution engine and routes](execution-engine-and-routes.md) for the actual
OMS state and risk boundaries.

## Concurrent command engine

[`of_execution_concurrent_engine_create_multi`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L185)
creates and starts one deterministic execution worker with bounded queues,
configured through [`of_execution_concurrent_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L460).
[`of_execution_concurrent_submit_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L245),
[`of_execution_concurrent_cancel_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L263),
[`of_execution_concurrent_amend_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L281),
and [`of_execution_concurrent_poll`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L299)
enqueue commands and return their command sequence. That sequence reports
admission/order in the worker queue, not command completion. Poll or receive
reports with [`of_execution_concurrent_try_recv_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L312),
which is non-blocking and writes a
[`of_execution_command_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L472)
plus associated event array. A full queue is an explicit backpressure/error
result; retry policy belongs to the caller.

Request orderly shutdown through
[`of_execution_concurrent_stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L226),
then release the opaque worker using
[`of_execution_concurrent_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L213).
Do not treat a successful stop enqueue as proof all earlier reports were
consumed; drain according to the worker/report contract before discarding
results.

## TWAP child planning

[`of_execution_twap_algo_create`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L361)
creates a deterministic parent planner from
[`of_execution_twap_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L494).
[`of_execution_twap_algo_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L389)
returns an optional [`of_execution_algo_child_plan_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L515)
for the supplied monotonic time and child identifiers. Planning is
retry-stable while a plan is pending. Submit its request through the OMS, then
call [`of_execution_twap_algo_commit_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L439)
only after OMS acceptance; call
[`of_execution_twap_algo_discard_pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L456)
when submission was abandoned. Feed fills/leaves/status back with
[`of_execution_twap_algo_record_execution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L469)
and inspect [`of_execution_twap_algo_progress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L510).
Destroy the planner with
[`of_execution_twap_algo_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L526).
The planner never submits a child order itself.

## Offline recovery inspection

Read-only checks can inspect a single WAL via
[`of_execution_wal_integrity_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L33),
a segmented root via
[`of_execution_segmented_wal_integrity_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L56),
or a checkpoint store via
[`of_execution_checkpoint_store_integrity_report`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L78).
[`of_execution_recovery_report_json`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/execution.rs#L106)
returns a library-allocated summary string; release it with
[`of_string_free`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/src/exports/lifecycle.rs#L15).
These inspection functions report evidence and recovery findings; they do not
open an engine, mutate files, or publish a recovered OMS state.

## Shared records and returned snapshots

The execution calls use the shared [`of_error_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L243)
status values. In particular, `OF_ERR_RISK` means local pre-trade checks
rejected a command and `OF_ERR_BACKPRESSURE` means bounded admission failed;
neither result is a venue acknowledgement. Other error values describe invalid
arguments, state, I/O, authorization, data quality, or an internal failure.

The [`of_execution_cancel_request_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L299)
identifies the requested order through
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L291) and
[`orig_client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L292), with
optional venue identity in
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L293). Its
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L294),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L295),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L296), and
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L297) scope the
request; [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L298) is the
host-supplied local timestamp. The
[`of_execution_amend_request_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L313)
uses the same identity fields and adds replacement
[`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L310) and
[`limit_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L311). All string
pointers are borrowed for the duration of the call and must point to valid
NUL-terminated strings.

[`of_execution_order_state_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L352)
is the point-in-time result of
[`of_execution_get_order_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L628).
Its fixed-size identity buffers include
[`client_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L340),
[`venue_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L341),
[`account_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L342),
[`route_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L343),
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L344), and
[`instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L345). The numeric
state comprises [`status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L346),
[`order_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L347),
[`cumulative_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L348),
[`leaves_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L349),
[`average_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L350), and
[`updated_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L351). The result is a
snapshot, not a live view; query again after applying new events.

[`of_execution_health_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L359)
contains [`connected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L356),
[`degraded`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L357), and monotonic
[`health_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L358). The
[`of_execution_metrics_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L370)
counter snapshot exposes locally
[`submitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L363),
[`cancelled`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L364), and
[`amended`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L365) commands, plus
[`events_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L366),
[`risk_rejected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L367),
[`adapter_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L368), and
[`recovered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L369). These counters
describe this engine instance and do not imply external venue acceptance.

The offline report calls write fixed-layout output structs. A single-file
[`of_execution_wal_integrity_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L394)
reports [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L375),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L377),
[`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L379),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L381),
[`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L383),
[`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L385),
[`has_first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L387),
[`has_last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L389),
[`truncated_tail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L391), and
[`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L393). The segmented variant
[`of_execution_segmented_wal_integrity_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L418)
reports [`segments`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L399),
[`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L401),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L403),
[`first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L405),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L407),
[`checksum_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L409),
[`sequence_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L411),
[`has_first_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L413),
[`has_last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L415), and
[`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L417); it omits a
truncated-tail flag. The checkpoint report
[`of_execution_checkpoint_store_integrity_report_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L440)
reports [`checkpoint_files`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L423),
[`valid_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L425),
[`invalid_checkpoints`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L427),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L429),
[`latest_checkpoint_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L431),
[`latest_last_applied_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L433),
[`latest_created_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L435),
[`has_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L437), and
[`valid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L439). For every report,
read sequence or latest-checkpoint values only when its corresponding presence
flag is non-zero; `valid == 0` is diagnostic evidence, not permission to repair
or replay the store.

[`of_execution_recovery_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L450)
provides borrowed [`wal_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L445)
and optional [`checkpoint_root`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L447)
paths. [`require_checkpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L449)
sets whether a valid checkpoint must exist for the read-only recovery report.
The function does not apply the report to an engine.

For TWAP progress,
[`of_execution_algo_progress_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L526)
returns [`target_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L519),
[`released_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L520),
[`completed_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L521),
[`open_qty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L522),
[`rejected_children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L523),
[`terminal_children`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L524), and
[`has_pending_plan`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L525).
These values distinguish planned/released work from filled work; a pending plan
still requires the caller to submit through the OMS and then commit or discard
the plan.

The market-data C API can also accept an
[`of_external_feed_policy_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L200)
through [`of_configure_external_feed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L700).
Its [`stale_after_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L197) sets the
host's stale threshold and [`enforce_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L199)
enables sequence checks; this policy configures feed supervision and does not
change execution route risk settings.

## Buffer pattern

```c
of_execution_event_t events[16] = {0};
uint32_t event_count = 16; /* input capacity */
int32_t status = of_execution_submit_order(engine, &request, events, &event_count);
if (status == OF_OK) {
    /* events[0..event_count] contains caller-owned event values */
} else {
    /* inspect the documented error code; on capacity errors, event_count may
       contain the required capacity before retrying with a larger array */
}
```

The count is a `uint32_t` capacity/count pair. Check the return code before
reading output structs, and validate that a reported required size fits the
host's allocation policy before retrying. Struct fields and enum values are
specified in [`orderflow.h`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L1).
