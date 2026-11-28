# Owned CME runtime recovery

Enable `of_runtime/cme-recovery` to use `CmeMdpRecoveryDriver<C, S>` with a
connected, subscribed `CmeMdpRuntimeAdapter<C, S>` and an `IsolatedRuntime`.
The feature is opt-in. The host continues to own multicast sockets, exchange
credentials, snapshot requests, licensed data access and durable WAL.

## Configure ownership

1. Apply the selected schema-13 futures definitions, install one trusted
   complete-event MBP baseline, connect and subscribe the adapter.
2. Register unused CME instrument scopes with
   `IsolationSequencePolicy::SourceValidated`, start the runtime, and ensure all
   scopes share one source. Bind each configured subscription exactly once.
3. Transfer the adapter and scopes to
   `CmeMdpRecoveryDriver::new_resetting_analytics`. Construction closes the
   scopes, imports exact normalized baseline images, and resets analytics at
   those snapshot boundaries. The bounded driver output capacity is explicit.
4. Supply each instrument's host-verified profile, adapter recovery generation,
   active Security Definition update-time revision, expiry, and separate signal
   and order permissions with `set_metadata`. The driver checks those values
   against its live adapter and exact readiness scope before publishing.
5. Call `poll` with a finite `max_work` and pass every host-received datagram to
   `on_datagram`. Call `mark_source_lost` before externally scheduled recovery
   when transport loss is known before another datagram arrives.

## Recovery and failure behavior

Any rejected CME datagram or changed Security Definition closes every bound
instrument before recovery scheduling. The shared channel's sequence and event
publisher remain owned by the adapter. `restart_after_recovery` requires a newer
generation and a baseline through at least every packet the adapter observed.
It discards queued old-generation normalized output, atomically replaces each
native book from the new image, resets analytics, and invalidates prior metadata
and permissions. The host must then provide fresh metadata and permissions.

After the reset, continuous adapter output enters the existing bounded runtime
queues and `drain(max_work)` applies it under the source, partition and leaf
work limits. The adapter's validated packet continuity and exact normalized
book sequence must cover the native scope's observed sequence before its
readiness barrier is published. A new signal is required after readiness; old
signal stamps are never restored.

Native resource failures remain closed until an explicit newer source recovery
generation. An invalid baseline, inadequate sequence floor, timestamp or price
conversion error, output-capacity failure, metadata mismatch, expired deadline,
foreign authority, or control-clock panic does not publish readiness. Failed
restart attempts leave every bound scope closed and can be retried with a valid
newer baseline. No background worker, implicit network call or WAL write is
created.

This runtime owner handles the adapter's supported channel-310 futures MBP
baseline and book deltas. It does not make incomplete upstream definitions,
implied-book baselines, or independent wire-capture certification complete;
those limits remain tracked separately in the adapter-platform status ledger.
