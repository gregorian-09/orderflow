# Owned Nasdaq runtime recovery

Enable `of_runtime/nasdaq-recovery` to use `NasdaqRecoveryDriver<C>` with a real
`ItchMarketDataAdapter<C>` and `IsolatedRuntime<S>`. The feature forwards
`nasdaq-itch` and the adapter's optional concrete source-readiness bindings.
Existing defaults, legacy runtime paths and C/binding exports are unchanged.
This implements the Nasdaq portion of R11; the opt-in CME recovery owner is
documented in [`cme-runtime-recovery.md`](cme-runtime-recovery.md).

## Configure explicit ownership

1. Configure the source's day/session, canonical locate/stock mapping, scales,
   classifier, bounded transport budgets and snapshot trade-history policy.
   Connect and subscribe it. The source must not already have recovery evidence
   enabled; the driver reserves that evidence exactly once.
2. Register and start unused native scopes with
   `IsolationSequencePolicy::SourceValidated`. Use compatible numeric/book limits
   for the configured scales. Bind every active source subscription exactly once,
   under one runtime source and canonical venue `NASDAQ`. Construction rejects
   used native scopes and closed resource parents before native mutation.
3. Transfer the source and an owned `ItchMetadataState` to
   `NasdaqRecoveryDriver::new_resetting_at_snapshots`, with all scope handles and
   an accepted payload capacity in 1 through 65,536. This acknowledges deliberate
   analytics loss at cold/bootstrap snapshots, later snapshot gaps and explicit
   reset restarts. The source's `AllowBookRecovery` policy must separately permit
   later snapshot gaps; the driver does not relax a rejecting source policy.
4. Supply each bound profile's independent `NasdaqRecoveryPermissions` through
   `set_permissions`. The host authenticates entitlements and chooses trading
   policy, including the economic interpretation of known halts, Reg SHO and
   MWCB observations. Metadata completeness does not itself grant permission.
   Both permission flags false explicitly disable that consumer scope.
5. Call `poll_at(runtime, authority, received_ns, max_work)` regularly, with an
   authority owning those exact scopes. Receipt/admission samples, authority
   deadlines and metadata ages must share one nondecreasing host epoch. Native
   clocks are separately configured through the runtime. `max_work` bounds live
   draining and can also process other eligible runtime scopes. Source socket
   work, retention and deadlines have their own explicit limits. Snapshot replay
   is additionally bounded by the existing per-scope native reconstruction limits.

Keep exclusive ownership of source polling, bound native ingress and recovery
publication. Consumers may independently check readiness and dispatch stamps;
the driver holds no lock across their code. A copied stamp is not permission
after its epoch closes. Arbitrary user classifier effects cannot be rolled back
or preempted; classifiers must obey their synchronous bounded-work contract.

## Preserve continuous history directly

Source recovery stages and validates the complete accepted book/replay batch
before publishing canonical output. The driver skips its batch-wide baseline
quote prefix and appends only the newly accepted canonical tail. Native queues
retain any previously accepted but unapplied input, in order. They may finish
draining their verified prefix while transport recovery is unavailable. Native
state is not copied, reset or restored for ordinary contiguous batches or
continuous retransmission, so analytics and resource work counters survive.

The first source hole closes every instrument on the shared application channel,
including a hole filled by a later packet inside the same source poll. Metadata
updates likewise revoke before their source publication. Consumer evidence is
published only when that instrument's native queue is empty, its resource parents
are open, the source image is still current and its owned metadata/permission
validate. Peers with independent native faults do not prevent scheduling other
instruments; a shared channel hole necessarily closes every channel instrument.

## Reset only at explicit snapshot boundaries

Cold start, `SnapshotGap` and `restart_resetting_analytics` seed the complete
subscribed baseline from the actual source image. They acknowledge discarded
trades through its real snapshot sequence, skip the global baseline event prefix,
and replay available later events using contiguous ephemeral normalized journal
ordinals starting at one. Provider sequences remain unchanged. No durable WAL,
storage seal or lost trade reconstruction is claimed.

The existing R15 native reset stages a separate candidate with the same model
parameters, configuration, deployment identity, numeric and shape limits. It
validates observed sequence coverage and rechecks source ownership/revision before
atomic native publication. A failed candidate preserves the old paused native
domain; it does not reopen permission. Reports count committed resets, applied
tail events and discarded *previously accumulated trade counts*, not volume.
Available post-baseline trades are retained in the new analytics.

No continuous batch automatically repairs a native queue, numeric, work or model
failure. Explicit native parent closure also stays closed until the host removes
the parent fence and requests a real validated recovery. Parent reopening alone
does not reopen child resources or consumer permission.

## Own real metadata and its age

Every accepted supported application payload, including messages with no canonical
output, enters the owned metadata state at its actual channel sequence. Its first
receipt remains the observation timestamp; the poll sample is the separate
monotonic admission timestamp. Reordered retransmission does not refresh old
directory/control evidence. Publication uses the actual metadata generation and
revision, the canonical wire locate/padded stock, and the accepted channel anchor.
Its exclusive deadline is the minimum of required metadata expiry and independent
permission expiry. The authority rechecks expiry at publication and consumption.

A fresh metadata owner starts at the snapshot's next application sequence with
empty facts; snapshots do not fabricate directory/control observations. A
preseeded owner must match the source session and the exact first snapshot
boundary. Later snapshot-covered gaps reset every metadata fact under a strictly
newer generation because missing messages may include administrative changes.
An explicit restart also clears metadata if source acceptance advanced beyond
the driver's handoff before interruption, even if source replay stays continuous.
Native book recovery can therefore succeed while consumers remain closed for
missing metadata. Metadata admission failure invalidates its whole readiness;
partially observed facts remain diagnostic, never permission.

Use `replace_metadata` to transfer an independently authenticated rebuilt owner
when required metadata cannot be recovered from the accepted tail. Its policy
must match, generation must strictly increase, and every bound locate must be
ready, name the configured stock and represent the exact current accepted source
session/anchor. Invalid replacements preserve the previous owner and admission.
Successful replacement closes old epochs without resetting analytics. Read-only
`metadata()` exposes the underlying provenance and readiness diagnostics.

## Failure and consumer behavior

Native faults and metadata/permission failures are reported per instrument in
`last_error` and the poll report. Source/projection inconsistencies, transport
errors and classifier panics close every binding and require explicit restart.
Classifiers are caught at the owned driver boundary; source unwind also revokes
permission. Host authority clock panic closes its affected scope while peers
remain schedulable. Replacing that scope's permission permits a new validated
publication attempt; it never resets native state.

`cancel` revokes consumers before releasing source sockets. Raw transport-token
cancellation is cooperative and is observed at the next poll. Driver drop closes
its consumers and owned sockets. Restart acknowledges a new analytics reset and
cannot reuse an old accepted source book without actual recovery. Source effects,
revocation and earlier completed native turns are not rolled back.

Reopening readiness never restamps cached signal output. Ingest a fresh actual
trade after publication to produce a newly admitted signal. Old queued OMS stamps
stay invalid through recovery. The new integration journeys cover bootstrap and
queued tails, real retransmission, same-poll gap closure, snapshot gap/reset,
missing/replaced metadata, seeded provenance, expiry, peer queue faults, callback
panic, parent fences, explicit restart, cancellation and drop. These are component
and local transport checks, not venue certification or production performance
evidence for E07/E08.
