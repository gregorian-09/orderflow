# Binance scoped runtime recovery

Enable the additive `of_runtime/binance-recovery` feature to use
`BinanceRecoveryDriver`. It exclusively owns an already connected/subscribed
`BinanceSnapshotAdapter` and drives its actual bounded WebSocket collection,
HTTP snapshot requests, retries, gap detection and retained depth replay. Each
configured instrument maps to one immutable isolated runtime scope. All adapter
subscriptions must be represented, with distinct symbols below the same source.
The existing adapter factory, runtime defaults and C ABI are unchanged.
The runtime feature also enables `of_adapters/source-readiness` and installs
immutable source-level scope bindings. Actual symbol loss revokes consumer
epochs inside source input handling, before HTTP scheduling or post-poll runtime
synchronization. The unaffected peer keeps its stamp. Shared failure, reset,
cancellation and source destruction revoke all bound scopes before cleanup.
These operations use concrete scope atomics without clocks, callbacks or I/O;
they cannot publish permission. Async transport changes still require polling
to be observed. No background coordinator is implied.
HTTPS REST endpoints additionally require `of_adapters/transport-tls`; transport
authorization, hostname verification and the service's HTTP/TLS bounds remain
unchanged, with no plaintext fallback.

## Declare analytics loss explicitly

Construct the driver through `new_resetting_analytics`. Binance depth snapshots
recover books; they do not recover missing trades. This constructor deliberately
acknowledges that each new source recovery generation resets all prior analytics,
auxiliary observations, pending bars, model observations and cached signals.
Canonical trades observed during the recovery poll are also discarded. The final
accepted book is the baseline, and subsequent live trades start fresh analytics.
No recovered trade history or durable journal is claimed. The baseline uses
ordinal zero in an empty ephemeral normalized journal; the service itself performs
bounded depth replay before exposing the validated accepted image.

The driver enables `enable_strict_trade_ingress` on its source. Enabling this
irreversible path begins new source recovery generations and discards queued
legacy output before runtime admission. Mandatory typed aggregate-trade fields
include exact positive price/size, actual positive per-symbol aggregate ID,
exchange timestamp and buyer-maker direction. No fallback quantity, receipt-time
substitution or local trade counter is used. Identical duplicate IDs do not
increase analytics; conflicting or regressing IDs fail their symbol. Missing
live IDs begin scoped recovery even when depth is consecutive. Further missing
IDs while already recovering cannot extend the original deadline. One cached
canonical trade per subscription bounds continuity state. The legacy adapter and
default snapshot-service trade parser retain their existing behavior.
The decoded fields follow Binance's [aggregate-trade stream schema](https://developers.binance.com/docs/binance-spot-api-docs/web-socket-streams).
Requiring consecutive aggregate IDs is an explicit conservative local policy:
the field schema alone does not establish complete trade delivery. A skipped ID
therefore closes analytics and requires a reset rather than assuming continuity.

Use `IsolationSequencePolicy::SourceValidated` for these scopes because the source
owner validates actual provider update ranges and multiple book ranks can share
one provider counter. Select native numeric and book bounds that cover canonical
integer scales and the subscribed projection. Snapshot images copy only requested
ranks; hidden retained service levels remain upstream and can later be promoted.
An empty projected book still retains its actual provider counter and timestamps.

`BinanceRecoveryImage` is immutable and bound to the actual service owner,
instrument generation and accepted projected book. A foreign owner, new recovery
generation, committed book change, gap, cancellation or lost connection invalidates
the image. Numeric generation values alone cannot establish owner identity.

## Publish independently checked permission

Start the isolated runtime, then transfer the connected/subscribed adapter and
exact scope handles into the driver. Construction validates all bindings and
reserves control storage before closing instrument admission. The source is
consumed on constructor rejection. Pure binding/policy/allocation rejection
preserves existing runtime resources and consumer gates. After that preflight,
native scopes close before strict source activation can reset/cancel transport;
activation failure leaves them closed and preserves diagnostic native domain
state. External network effects and permission revocation cannot be rolled back.
Hosts retain runtime scheduling and authority ownership.
If a transferred source already owns readiness scopes, its destruction on
rejection also closes those scopes. Direct source configuration rejects invalid
bindings without changing existing admission or installing a partial mapping.

Supply each scope's real pinned metadata through `set_metadata` using
`BinanceRecoveryMetadata`: exact profile, metadata generation/revision, freshness
deadline and independent signal/order permissions. The host must authenticate
these facts; no placeholder metadata is inferred from a healthy socket or book.
Metadata expiry uses the authority's nondecreasing clock. Metadata replacement
revokes admission without resetting native analytics. A source-session rollback
cannot bypass the runtime's observed high-water marks; rebuild the pinned owner
and runtime when a new sequence domain is required.

Call `poll(&mut runtime, &authority, max_work)` regularly. It checks source state
and generation before and after service polling, closes affected scopes before
native input admission, observes discarded input coverage, then independently
stages and atomically publishes each recovered book baseline. Generation checks
also detect a recovery completed entirely inside one poll. Peers continue normal
processing and retain their stamped signals.

After native publication, the driver validates trusted metadata against the
actual recovered book anchor and publishes a per-scope readiness barrier. Metadata
refresh uses that committed recovery anchor, independently of newer queued live
input. A fresh trade must evaluate a new signal afterward; old output is never
restamped. Failed metadata publication is attempted again only after explicit
metadata replacement or a new recovery generation. Expired metadata, foreign
authority, profile mismatch and caught control-clock panic keep admission closed.

## Bounds, failures and lifecycle

Adapter policy bounds requests, attempts, complete recovery deadlines, raw input,
retained replay and book storage. Runtime leaf and parent budgets independently
bound native queue/state/work. `max_work` bounds each drain, including other
eligible scopes in the same runtime. An invalid bound rejects before source
polling. Host-owned metadata, transport allocations and staging scratch retain
their existing separate accounting boundaries.

Per-scope failure is available through `last_error`; `BinanceRecoveryPollReport`
counts observed/applied input, resets, readiness publications, discarded batch
trades and discarded prior analytics. A live queue/native/epoch failure stays
closed in the same source generation: the driver cannot reset its way around a
resource limit. A new actual source recovery generation can attempt fresh scoped
reconstruction under the unchanged limits. Parent fences still require explicit
host reopening. `restart_scope` explicitly closes one instrument and restarts its
original subscription, allowing operator recovery after a symbol's HTTP failure
or attempt exhaustion while peers keep trading. A rejected restart cannot reuse
the old accepted book to reopen consumers. Terminal shared-service failure or a
permanent REST ban still requires source reconstruction. The driver introduces
no unbounded retries.

Global source failure closes every bound scope. External network effects and
earlier successful native turns are not rolled back. Preparation and failed
native publication retain the existing atomic restore guarantees. Native/clock
panics and permission errors close the affected consumer while peers continue.
`cancel` revokes all bound consumers before cancelling/joining the service; drop
also revokes them before transport destruction. Native diagnostic state remains.
Polling cadence and metadata expiry govern failure observation; there is no
background coordinator or scheduler preemption.

Real local HTTP/WebSocket journeys cover initial bootstrap, later symbol gaps,
peer trading, explicit analytics loss, fresh signal admission, metadata expiry,
control-clock panic/retry, resource exhaustion, cancellation and drop. Pure tests
cover owner/generation/image validation, subscription projection, constructor
rollback, foreign runtime handles and repeated closed-poll epoch stability.
Nasdaq continuous-history orchestration and CME snapshot recovery use their own
source-specific owners. Together, the Binance, Nasdaq and CME drivers complete
R11's owned scoped recovery boundary; provider certification remains E08/X01.
