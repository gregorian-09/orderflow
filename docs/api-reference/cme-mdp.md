# CME MDP adapter and reference components

The CME-facing APIs are low-level components rather than one turnkey venue session. They cover SBE wire decoding, channel sequencing, instrument definition and price metadata, incremental market-by-price and market-by-order books, recovery, and normalization. Compose them with a host-owned UDP/session layer and explicit runtime policy. The reference does not imply an exchange-certified connection or subscription workflow.

## Packet and message decoding

[`CmeMdpUdpPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L60) borrows one datagram payload after parsing the CME packet header. Its [`messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L98) iterator yields bounded SBE messages; message bytes borrow the input datagram. The 12-byte packet header and little-endian byte order are declared by [`CME_MDP_UDP_PACKET_HEADER_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L14) and [`CME_MDP_BYTE_ORDER`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L17). Malformed framing produces [`CmeMdpDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L22).

[`CmeMdpArbitrator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L218) observes redundant feed packet sequence numbers and produces a [`CmeMdpPacketObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L149), including duplicate, in-order, and gap observations. It is a sequence observer, not a packet retransmission or recovery service.

For channel-level ordering, [`CmeMdpChannelSequencer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L208) admits packet observations against a selected [`CmeMdpFeed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L38), and [`decode_cme_mdp_channel_reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L416) parses reset control messages. The caller remains responsible for choosing the feed, preserving packet arrival context, and responding to a gap or reset.

## Instrument definitions and price interpretation

The [`CmeMdpInstrumentDefinitionTable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L178) applies decoded definitions to bounded symbol state. [`CmeMdpInstrumentDefinition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L21) is the table's stored representation; [`CmeMdpInstrumentDefinitionApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/state.rs#L69) reports whether an update inserts, replaces, deletes, or is ignored. Decoding entry points such as [`decode_cme_mdp_futures_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L113), [`decode_cme_mdp_option_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L153), and [`decode_cme_mdp_spread_definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/decoder.rs#L355) accept SBE message bodies and return typed borrowed or owned definition values. Template identifiers and decode errors are declared alongside the decoder.

Price scale and display are separate concepts. [`CmeMdpDecimalPriceScale`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L19) describes decimal scaling; [`CmeMdpVariableTickTable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L232) models price-dependent tick sizes; [`normalize_cme_mdp_option_strike`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/pricing.rs#L420) converts option strike representation under explicit pricing metadata. Definitions may expose additional price metadata and display forms through [`CmeMdpInstrumentPriceMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L72) and [`CmeMdpPriceDisplayFormat`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L92). Consumers must retain instrument-specific metadata; a universal price scale cannot represent every display convention.

## Incremental book application

The incremental decoder exposes [`CmeMdpMbpIncremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L488) and bounded iterators for message entries and book entries. Decode behavior depends on an explicit [`CmeMdpMbpIncrementalLayout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L170), including null-value and entry-layout semantics. Apply normalized updates to [`CmeMdpMbpBook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L296) for price-level aggregation or [`CmeMdpMboBook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L143) for order-level state. The corresponding update/action/apply enums describe operations and capacity outcomes; capacity exhaustion or an invalid transition must be surfaced to recovery policy rather than silently ignored.

The provided channel-310 profile [`CmeMdpChannel310BookProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L166) defines the supported book template/schema combination. Its constants include channel 310, schema 1, version 13, and template IDs 46 and 47. Check the profile before decoding a template: a structurally valid SBE payload under a different schema version is not automatically compatible.

## Buffered recovery

[`CmeMdpBufferedRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L37) retains bounded packets for recovery and applies a prepared snapshot/replay transition. [`CmeMdpRetentionLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L19) makes retained packet, byte, and replay bounds explicit; admission and replay outcomes are represented by [`CmeMdpBufferedAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L95), [`CmeMdpBufferedReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L137), and [`CmeMdpBufferedError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L212).

For a higher-level MBP session, [`CmeMdpMbpRecoverySession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L124) coordinates bounded live-message retention, snapshot installation, and replay decisions. [`CmeMdpMbpRecoverySessionDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L69) communicates whether callers may apply, retain, discard, or recover. Session state does not perform socket I/O or establish readiness for the overall application.

## Runtime adapter

[`CmeMdpRuntimeAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L146) is a const-capacity adapter over supplied packet bytes and symbol mappings. Its capacities bound queued input and symbol state. It implements the shared market-data contract, but packet reception and recovery transport remain external. [`append_cme_mdp_futures_book_snapshot_delta`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L124) and its depth-limited counterpart project book state into normalized events; [`normalize_cme_mdp_futures_book_entry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L333) maps a decoded entry with explicit symbol capacity. The caller supplies receive timestamps through [`CmeMdpRuntimeTimestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L22).

## Detailed component contracts

### Channel framing and incremental decode

- [`CmeMdpChannelError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L48) reports invalid admission or sequence state. An accepted view is [`CmeMdpAdmittedPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L84), exposing source, sequence, gateway time, borrowed message bytes, message iteration, and the original packet through [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L95), [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L100), [`sending_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L105), [`message_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L110), [`messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L115), and [`packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L120). [`CmeMdpChannelAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L133) distinguishes accepted from ignored/recovery outcomes; inspect [`packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L177), [`is_admitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L185), and [`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L190).
- Reset control data is borrowed in [`CmeMdpChannelReset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L321) and parsed by [`decode_cme_mdp_channel_reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L416); [`CmeMdpChannelResetDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L355) identifies malformed control data. The reset exposes transaction time, match-event indicator, application count, and application IDs.
- [`CmeMdpMbpNullValues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L26), [`CmeMdpMbpEntryLayout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L57), and [`CmeMdpMbpIncrementalLayout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L170) make null sentinels and entry block lengths explicit. [`CmeMdpMbpDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L234) covers malformed message framing; [`CmeMdpMbpEntryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L332) covers invalid entry semantics.
- A decoded [`CmeMdpMbpEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L402) may be classified by [`CmeMdpMbpBookKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L426); [`CmeMdpMbpBookEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L435) validates conversion with [`into_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L448). [`CmeMdpMbpEntryIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L635) and [`CmeMdpMbpBookEntryIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L663) borrow the encoded message. Their yielded views must not outlive the original bytes.
- [`CmeMdpBookTemplate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L38) maps numeric template IDs with [`from_template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L47) and [`template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L56). [`CmeMdpProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L68) reports profile mismatch. [`CmeMdpChannel310BookProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L166) supplies fixed channel/schema/version/byte-order metadata; validate a header or message with [`validate_header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L206) and [`validate_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L242) before decoding under it.
- [`CmeMdpWireMessageIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L27) walks length-prefixed messages. [`remaining_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L33) and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L37) allow the caller to check consumption; [`admit_wire_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L104) and [`admit_wire_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L115) preserve packet boundaries for the normal admission path.

### MBO and recovery snapshots

- [`CmeMdpMboOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L13) retains security ID, order ID, optional priority/display quantity, side, and normalized price. [`CmeMdpMboUpdateAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L31) is `New`, `Change`, or `Delete`, decoded by [`from_wire`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L42). [`CmeMdpMboUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L54) supplies the order values and action. [`CmeMdpMboBook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L143) applies an update as [`Added`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L76), [`Changed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L78), or [`Deleted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L80) via [`CmeMdpMboApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L74). [`CmeMdpMboBookError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L86) reports instrument mismatch, duplicate/unknown IDs, invalid visible size, and fixed-capacity exhaustion.
- [`CmeMdpRecoverySnapshotMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L197) is a borrowed recovery message with boundary metadata, report count, row count, and entry iteration. [`CmeMdpRecoverySnapshotEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L380) carries index, type, optional price, quantity, order count, and level; [`into_book_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L400) converts valid bid/offer rows. [`CmeMdpRecoverySnapshotEntryIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L457) borrows the message; [`copy_book_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L301) copies validated levels into bounded caller storage. Decode and validation failures are [`CmeMdpRecoverySnapshotDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L32).

### Identity, sequence, and recovery state

- [`CmeMdpEventTimestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L21) holds exchange, gateway, and receive clocks. [`gateway_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L44), [`ingress_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L49), and [`end_to_end_latency_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L54) return no duration for reversed clocks; [`is_ordered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L59) checks nondecreasing timestamps.
- [`CmeMdpInstrumentDirectoryEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L73) combines a definition with bounded copied symbol storage. [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L81) validates both; [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L95), [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L100), [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L105), [`symbol_capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L110), and [`last_update_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L115) read the retained identity. [`CmeMdpInstrumentDirectoryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L123) reports invalid IDs/symbols/capacity. [`CmeMdpInstrumentDirectoryApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L232) describes update outcomes, and [`CmeMdpInstrumentDirectory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L263) offers [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L306), [`iter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L312), [`apply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L325), [`remove`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L378), and [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L394).
- [`CmeMdpInstrumentSequenceTable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L107) keeps bounded per-security sequence state. [`CmeMdpInstrumentSequenceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L45) reports observation progress/gaps; [`CmeMdpInstrumentSequenceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L13) reports invalid operations. Its lifecycle is [`observe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L140), [`reset_after_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L189), [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L205), [`recovery_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L211), and [`remove`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L218).
- [`CmeMdpMbpRecoveryState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L14), [`CmeMdpMbpRecoveryOperation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L34), [`CmeMdpMbpRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L56), and [`CmeMdpMbpRecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L183) describe the recovery state machine. [`CmeMdpMbpRecoverySnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L136) carries per-instrument snapshot sequence/time. [`CmeMdpMbpRecoveryCoordinator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L236) observes channel/live/replay progress and gates snapshot installation and completion; it does not fetch a snapshot or access a socket.
- [`CmeMdpMbpRecoverySessionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L20) reports higher-level session failures. [`CmeMdpMbpRecoverySessionDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L69) returns book application and recovery results through [`is_applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L85), [`book_apply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L90), and [`recovery_decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L98). [`CmeMdpMbpRecoverySession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L124) joins bounded book state with that coordinator; it is still not an end-to-end venue session.
- Runtime projection failures use [`CmeMdpRuntimeEventError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L32); adapter lifecycle and readiness failures use [`CmeMdpRuntimeAdapterError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L42). [`CmeMdpMessageIter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L108) exposes [`remaining_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L115) and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L120) for packet-consumption checks; [`CmeMdpSequenceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L189) is the packet-sequence observer's separate error contract.

### Buffered packet and match-event publication

[`CmeMdpRetentionLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L19)
sets count/byte/replay bounds for retained CME packets. Admission failures are
classified by [`CmeMdpRetentionFailure`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L69);
the lifecycle state is [`CmeMdpBufferedState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L83).
[`CmeMdpBufferedAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L95),
[`CmeMdpBufferedChannelResetOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L109),
and [`CmeMdpBufferedEntryOutcome`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L123)
report whether an input packet or decoded entry was admitted, rejected, or marked
for recovery. [`CmeMdpBufferedReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L137)
describes replay progress. [`CmeMdpRetainedPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L161)
owns retained wire bytes, and [`CmeMdpPreparedBookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L195)
is the candidate snapshot used when staging recovery. Failures use
[`CmeMdpBufferedError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L212).
The application boundary is [`CmeMdpPacketApplication`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/application.rs#L31);
it lets the host apply validated packets to its candidate book and control the
commit point. The buffered helper does not publish an installed book as ready.

CME match-event messages are scoped by
[`CmeMdpMatchEventTemplate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L20)
and bounded by [`CmeMdpMatchEventLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L75).
[`CmeMdpMatchEventEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L137)
retains decoded evidence; [`CmeMdpMatchEventAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L170)
reports admission outcome; [`CmeMdpMatchEventError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L186)
reports schema, validation, and capacity failures. The application hook is
[`CmeMdpMatchEventApplication`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/application.rs#L17),
and [`CmeMdpMatchEventPublisher`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L103)
coordinates decoded evidence with that host hook. It does not itself submit
orders, infer a fill beyond decoded exchange evidence, or install a market book.

## Recovery operation details

[`CmeMdpArbitrator::observe_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L247)
classifies packet ordering independently from channel admission. Channel-reset
application IDs are borrowed through
[`CmeMdpChannelReset::application_ids`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L344).
For order lookup inside an MBO book, use
[`CmeMdpMboBook::get_by_order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L194);
the returned order reference remains tied to the book borrow.

The buffered CME owner exposes [`committed_packet_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L165),
[`retained_packets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L176),
[`retained_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L180),
and [`retained_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L184)
for inspecting the committed channel boundary and bounded recovery capture.
[`on_channel_reset_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L240)
accepts one reset control message and starts a capture generation only after
full packet/profile validation. [`on_packet_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L345)
either stages the whole packet or applies it through a caller-provided candidate
transaction; callback success asserts that all applicable rows were accepted.
The candidate snapshot path is [`prepare_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L437)
for already-decoded levels or [`prepare_wire_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L470)
for a borrowed wire message and caller buffers. Both prepare without publishing.
[`reset_from_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered.rs#L496)
replaces a failed/captured generation from a trusted live baseline only after
the new baseline validates; it discards retained packets after that validation.
[`recover_with_snapshots`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/replay.rs#L24)
coordinates candidate snapshot installation and retained-packet replay.

For explicit coordinator use, [`observe_channel_progress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L296)
advances the recovery channel watermark without fabricating an instrument event.
[`mark_recovery_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L352)
fails the instrument closed after a gap. After snapshot acceptance, replay
retained entries with [`observe_replay_incremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L444),
then supply the snapshot boundary using
[`observe_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L487).
The host confirms installation through
[`complete_snapshot_installation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L543)
and returns to live state with
[`complete_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L564)
only after replay is complete. These acknowledgements attest to host actions;
they do not install books or inspect retained payloads themselves.

[`CmeMdpMbpRecoverySession::install_implied_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L182)
installs the separate implied-book baseline. The session forwards channel
progress, recovery-required transitions, live/replay incrementals, and snapshots
through [`mark_recovery_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L215),
[`observe_channel_progress`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L242),
[`observe_implied_incremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L301),
[`observe_replay_incremental`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L343),
and [`observe_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L391).
Complete the two-phase publication with
[`complete_snapshot_installation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L408)
and [`complete_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L415).

[`CmeMdpRuntimeAdapter::install_baseline`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L274)
installs a validated starting channel/book baseline. Inspect its current
[`recovery_generation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L586),
per-symbol [`definition_revision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L594),
and [`pending_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L621).
[`discard_pending_events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L630)
explicitly clears queued output; [`recovery_snapshots`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime_adapter.rs#L645)
returns bounded candidate snapshots for the host recovery workflow. The depth-
limited projection helper is
[`append_cme_mdp_futures_book_snapshot_delta_through_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L160);
it writes only the requested top levels and leaves depth selection to the caller.

Within a packet transaction, [`CmeMdpPacketApplication::contains_instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/application.rs#L42)
checks whether a decoded SecurityID belongs to the registered candidate set;
[`observe_entry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/application.rs#L58)
applies one validated row and poisons the transaction on error. The decoder must
propagate that error instead of claiming full-packet acceptance.

The event publisher's optional MBO path starts with
[`new_with_mbo_baseline`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L212)
and can later restart through
[`restart_with_mbo_baseline`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L498),
which require MBP and MBO instrument sets in identical SecurityID order. Inspect
published state with [`published_sessions`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L263)
and [`published_mbo_books`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L273).
Per-event output is borrowed through [`completed_event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L301)
or [`completed_event_mbo`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L281)
and remains valid only until the next ingest/restart/deadline check. Call
[`check_deadline`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L338)
from the host's monotonic timer; duplicate traffic cannot extend the original
event deadline. Ingest complete datagrams using
[`on_packet_with`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L380)
or preserve the separate UTC receive clock with
[`on_packet_with_receive_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/mod.rs#L407).
The specific schema-13 template-46 projection is
[`decode_cme_channel_310_template_46`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/decoder.rs#L53);
it fails closed on unsupported fields/semantics and does not authenticate the
schema artifact. Configure its optional UTC exchange-time field with
[`with_exchange_time_offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L58),
which rejects offsets beyond the fixed root block.

### CME profile and template identifiers

The supported channel profile is identified by [`CME_MDP_CHANNEL_310`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L21), [`CME_MDP_CORE_SCHEMA_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L24), and [`CME_MDP_CHANNEL_310_SCHEMA_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L27). The MBO/MBP combined message uses [`CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L30), while the MBO-only form uses [`CME_MDP_MBOFD_ONLY_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L33). The channel reset and full-refresh snapshot IDs are [`CME_MDP_CHANNEL_RESET_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L20) and [`CME_MDP_SNAPSHOT_FULL_REFRESH_TEMPLATE_ID`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L18). These constants describe the implemented profile; a provider configuration still needs to match the deployed feed specification.

[`SbeMessageHeader::ENCODED_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L185) is the fixed byte length of an SBE message header. The shared MoldUDP64 profile declares [`MOLDUDP64_SESSION_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/moldupd64.rs#L18) as the required byte length for its session identifier.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`CmeMdpRuntimeTimestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L22)

| Field | Meaning |
| --- | --- |
| [`exchange_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L24) | Exchange transaction time for the event. |
| [`receive_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L26) | Host UTC time at packet ingress. |

### [`CmeMdpRecoverySnapshotEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L380)

| Field | Meaning |
| --- | --- |
| [`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L382) | Zero-based row index in the snapshot group. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L386) | Raw tag 270 `MDEntryPx` mantissa, absent for the schema null sentinel. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L388) | Raw tag 271 `MDEntrySize`, absent for the schema null sentinel. |
| [`order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L390) | Raw tag 346 `NumberOfOrders`, absent for the schema null sentinel. |
| [`entry_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L384) | Raw CME tag 269 `MDEntryType`. |
| [`price_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L392) | CME tag 1023 `MDPriceLevel`, absent for the schema null sentinel. |

### [`CmeMdpMboOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L13)

| Field | Meaning |
| --- | --- |
| [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L15) | Instrument identifier associated through the template's reference row. |
| [`order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L17) | CME order identifier from tag 37. |
| [`priority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L19) | Optional CME order priority from tag 37707. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L23) | Bid or offer side associated with the referenced MBP row. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L25) | Price from the referenced MBP row in the selected normalized scale. |
| [`display_quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L21) | Optional visible quantity from tag 37706. |

### [`CmeMdpMboUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L54)

| Field | Meaning |
| --- | --- |
| [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L56) | Instrument identifier from the referenced MBP entry. |
| [`order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L58) | CME order identifier from tag 37. |
| [`priority`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L60) | Optional order priority from tag 37707; null clears the retained value. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L64) | Side from the referenced MBP entry. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L66) | Price from the referenced MBP entry in the selected normalized scale. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L68) | Action from tag 37708. |
| [`display_quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L62) | Optional visible order quantity from tag 37706; null is preserved. |

### [`CmeMdpEventTimestamps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L21)

| Field | Meaning |
| --- | --- |
| [`exchange_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L23) | Exchange event time, normally tag 60 `TransactTime`. |
| [`gateway_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L25) | CME gateway sending time from the UDP technical header. |
| [`receive_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_identity.rs#L27) | Host receive time captured at datagram ingress. |

### [`CmeMdpMatchEventEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L137)

| Field | Meaning |
| --- | --- |
| [`messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L143) | Event messages, including its final marker-bearing message. |
| [`updates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L145) | Accepted MBP rows in this complete event. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L149) | Event frame bytes, including size prefixes and SBE headers. |
| [`packets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L151) | Distinct channel packets spanned by the event, including intervening heartbeats. |
| [`sources`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L153) | Feed evidence: bit 0 means A, bit 1 means B contributed or duplicated a packet. |
| [`first_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L139) | First channel packet contributing an event message. |
| [`last_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L141) | Packet containing the bit-7 end marker. |
| [`mbo_updates`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L147) | Accepted MBO order rows in this complete event. |
| [`started_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L155) | Monotonic receive time at which the first event message arrived. |
| [`exchange_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L158) | Exchange UTC time from the first event message, when its template binding identifies a timestamp field. |
| [`gateway_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L161) | Gateway UTC time from the packet carrying the first event message, when its template binding identifies a timestamp field. |
| [`receive_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L164) | Host receive UTC time for the first event message when supplied separately from the monotonic deadline clock. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`CmeMdpRuntimeEventError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L32)

| Variant field | Meaning |
| --- | --- |
| [`SecurityIdMismatch.identity_security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L36) | SecurityID stored in the identity directory entry. |
| [`SecurityIdMismatch.entry_security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L38) | SecurityID carried by the MBP row. |
| [`SecurityIdMismatch.definition_security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_runtime.rs#L40) | SecurityID carried by the decoded futures definition. |

### [`CmeMdpMbpRecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L183)

| Variant field | Meaning |
| --- | --- |
| [`Applied.packet_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L187) | Incremental packet sequence. |
| [`Applied.rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L189) | Instrument `RptSeq` carried by the update. |
| [`Buffered.packet_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L194) | Incremental packet sequence. |
| [`Buffered.rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L196) | Instrument `RptSeq` carried by the update. |
| [`Discarded.packet_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L201) | Incremental packet sequence discarded by the caller. |
| [`Discarded.snapshot_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L203) | Snapshot tag 369 boundary. |
| [`SnapshotPending.snapshot_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L208) | Snapshot tag 369 boundary still required. |
| [`SnapshotPending.latest_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L210) | Latest incremental packet seen so far. |
| [`SnapshotAccepted.snapshot_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L223) | Snapshot tag 369 boundary. |
| [`SnapshotAccepted.rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L225) | Snapshot tag 83 boundary. |
| [`SnapshotNeedsNextCycle.snapshot_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L216) | Snapshot tag 60 value. |
| [`SnapshotNeedsNextCycle.incremental_time_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L218) | Incremental tag 60 value. |

### [`CmeMdpBufferedReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L137)

| Variant field | Meaning |
| --- | --- |
| [`Pending.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L141) | Instrument whose snapshot is ahead. |
| [`Pending.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L143) | Snapshot's required packet boundary. |
| [`Pending.reached`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L145) | Greatest channel packet observed so far. |
| [`Complete.through_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L150) | New committed channel boundary. |
| [`Complete.covered_packets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L152) | Retained packets covered by every configured snapshot. |
| [`Complete.replayed_packets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L154) | Retained packets passed through accepted replay application. |

### [`CmeMdpDecodedOptionDefinitionWithPricing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L124)

| Field | Meaning |
| --- | --- |
| [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L126) | Decoded option fields, price metadata, display format, and tick rule. |

### [`CmeMdpDecodedFuturesDefinitionWithPriceDisplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L142)

| Field | Meaning |
| --- | --- |
| [`definition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L144) | Common futures definition, symbol, price metadata, and display format. |

### [`CmeMdpRepoUnderlying`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L291)

| Field | Meaning |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_definition/contracts.rs#L295) | Borrowed fixed-width tag-311 symbol, including padding. |

### [`CmeMdpChannelAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L133)

| Variant field | Meaning |
| --- | --- |
| [`First.packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L137) | The packet admitted from the redundant source. |
| [`Applied.packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L142) | The packet admitted from the redundant source. |
| [`Duplicate.source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L147) | Redundant source of the discarded packet. |
| [`Duplicate.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L149) | Sequence of the discarded packet. |
| [`Duplicate.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L151) | Sequence required for the next application. |
| [`Gap.source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L156) | Redundant source of the packet after the missing range. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L158) | First missing sequence. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L160) | Sequence observed after the missing range. |
| [`Gap.missing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L162) | Number of missing packet sequences. |
| [`AwaitingRecovery.source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L167) | Redundant source of the discarded packet. |
| [`AwaitingRecovery.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L169) | Sequence required after recovery. |
| [`AwaitingRecovery.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L171) | Sequence offered while recovery is pending. |

### [`CmeMdpChannelResetDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L355)

| Variant field | Meaning |
| --- | --- |
| [`GroupBlockTooShort.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L363) | Block length carried by the reset group. |
| [`GroupBlockTooShort.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L365) | Minimum block length required by the pinned schema. |
| [`TrailingBytes.remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L372) | Unconsumed bytes after the complete application group. |

### [`CmeMdpProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L68)

| Variant field | Meaning |
| --- | --- |
| [`SchemaIdMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L72) | Identifier required by the profile. |
| [`SchemaIdMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L74) | Identifier carried by the message. |
| [`SchemaVersionMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L79) | Version required by the profile. |
| [`SchemaVersionMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L81) | Version carried by the message. |
| [`UnsupportedTemplate.template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L86) | Template identifier carried by the message. |
| [`BlockLengthBelowMinimum.template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L94) | Template whose root block was checked. |
| [`BlockLengthBelowMinimum.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L96) | Length carried by the SBE header. |
| [`BlockLengthBelowMinimum.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L98) | Minimum from the deployment's exact schema. |
| [`BlockLengthExceedsBody.template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L103) | Template whose root block was checked. |
| [`BlockLengthExceedsBody.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L105) | Length carried by the SBE header. |
| [`BlockLengthExceedsBody.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L107) | Bytes available after the SBE header. |

### [`CmeMdpRecoverySnapshotDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L32)

| Variant field | Meaning |
| --- | --- |
| [`BlockLengthBelowMinimum.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L40) | Block length carried by the wire. |
| [`BlockLengthBelowMinimum.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L42) | Minimum block length required by the pinned schema. |
| [`TrailingBytes.remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L47) | Unconsumed bytes after the final entry. |
| [`InvalidBookLevel.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L52) | Zero-based row index in the snapshot group. |
| [`InvalidBookLevel.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L54) | Wire value, including the null sentinel when absent. |
| [`MissingBookField.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L59) | Zero-based row index in the snapshot group. |
| [`MissingBookField.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L61) | CME field that used its null sentinel. |
| [`NegativeBookField.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L66) | Zero-based row index in the snapshot group. |
| [`NegativeBookField.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L68) | CME field with a negative value. |
| [`NegativeBookField.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L70) | Negative wire value. |
| [`BookBufferTooSmall.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L75) | Side that exceeded the supplied storage. |
| [`BookBufferTooSmall.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L77) | Number of decoded levels required. |
| [`BookBufferTooSmall.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L79) | Number of levels supplied. |
| [`NonContiguousBookLevel.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L84) | Side whose level numbering is invalid. |
| [`NonContiguousBookLevel.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L86) | Zero-based row index in the snapshot group. |
| [`NonContiguousBookLevel.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L88) | Expected one-based level. |
| [`NonContiguousBookLevel.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L90) | Received one-based level. |
| [`BookPriceOrder.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L95) | Side whose price order is invalid. |
| [`BookPriceOrder.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L97) | Zero-based row index in the snapshot group. |
| [`BookPriceOrder.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L99) | Previous price on this side. |
| [`BookPriceOrder.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_snapshot.rs#L101) | Current price. |

### [`CmeMdpInstrumentSequenceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L13)

| Variant field | Meaning |
| --- | --- |
| [`CapacityExceeded.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L19) | Instrument identifier that could not be admitted. |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L21) | Configured slot count. |

### [`CmeMdpInstrumentSequenceObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L45)

| Variant field | Meaning |
| --- | --- |
| [`First.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L49) | CME `SecurityID` value. |
| [`First.rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L51) | First observed `RptSeq` value. |
| [`Applied.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L56) | CME `SecurityID` value. |
| [`Applied.rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L58) | Accepted `RptSeq` value. |
| [`Duplicate.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L63) | CME `SecurityID` value. |
| [`Duplicate.last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L65) | Last accepted sequence. |
| [`Duplicate.observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L67) | Repeated or older sequence. |
| [`Gap.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L72) | CME `SecurityID` value. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L74) | First missing sequence. |
| [`Gap.observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L76) | Sequence observed after the missing range. |
| [`Gap.missing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L78) | Number of missing sequence values. |
| [`AwaitingRecovery.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L84) | CME `SecurityID` value. |
| [`AwaitingRecovery.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L86) | Sequence that recovery must cover next. |
| [`AwaitingRecovery.observed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_instrument_sequence.rs#L88) | Sequence offered while recovery is pending. |

### [`CmeMdpMbpRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L56)

| Variant field | Meaning |
| --- | --- |
| [`InvalidTransition.state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L60) | Current coordinator state. |
| [`InvalidTransition.operation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L62) | Operation the caller attempted. |
| [`PacketRegression.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L67) | Most recent packet sequence observed. |
| [`PacketRegression.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L69) | Older sequence supplied by the caller. |
| [`SecurityMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L74) | Coordinator instrument identifier. |
| [`SecurityMismatch.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L76) | Snapshot instrument identifier. |
| [`SnapshotAhead.snapshot_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L81) | Snapshot tag 369 value. |
| [`SnapshotAhead.latest_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L83) | Latest accepted incremental packet sequence. |
| [`ReplayBehind.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L90) | Latest packet observed while synchronizing. |
| [`ReplayBehind.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery.rs#L92) | Packet through which the caller says it replayed. |

### [`CmeMdpMbpRecoverySessionDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L69)

| Variant field | Meaning |
| --- | --- |
| [`Applied.packet_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L73) | Incremental packet sequence. |
| [`Applied.rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L75) | Instrument `RptSeq` carried by the update. |
| [`Applied.book`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_recovery_session.rs#L77) | Book mutation result. |

### [`CmeMdpPacketObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L149)

| Variant field | Meaning |
| --- | --- |
| [`First.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L153) | Sequence number accepted as the first packet. |
| [`Applied.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L158) | Sequence number accepted for application. |
| [`Duplicate.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L164) | Duplicate or stale packet sequence. |
| [`Duplicate.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L166) | Next sequence expected before any gap was detected. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L171) | First sequence that was not received. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L173) | Sequence observed after the missing range. |
| [`Gap.missing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L175) | Number of missing sequence values. |
| [`AwaitingRecovery.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L181) | Sequence boundary required to resume application. |
| [`AwaitingRecovery.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L183) | Sequence offered while recovery is pending. |

### [`CmeMdpSequenceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L189)

| Variant field | Meaning |
| --- | --- |
| [`Exhausted.last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp.rs#L193) | Last sequence accepted before exhaustion. |

### [`CmeMdpBufferedError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L212)

| Variant field | Meaning |
| --- | --- |
| [`InstrumentGap.security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L230) | Affected SecurityID. |
| [`InstrumentGap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L232) | Required sequence; `None` means the instrument domain is exhausted. |
| [`InstrumentGap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L234) | Received sequence. |
| [`ReplayGap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L239) | Required channel sequence, if representable. |
| [`ReplayGap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_buffered/contracts.rs#L241) | Received retained sequence/boundary. |

### [`CmeMdpMatchEventAdmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L170)

| Variant field | Meaning |
| --- | --- |
| [`Accepted.completed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L176) | Number of snapshots available through `completed_event` in event order. |
| [`Accepted.pending`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_match_event/contracts.rs#L178) | Whether a subsequent incomplete event remains staged privately. |

## See also

- [CME instrument definitions](cme-instrument-definitions.md) explains each
  schema-13 definition family, its borrowed repeating-group views, decoder
  errors, and bounded table lifecycle.
- [SBE message and group decoding](sbe-decoding.md)
- [Sequence and snapshot recovery](sequence-and-snapshot-recovery.md)
- [Adapter timestamp and fixed-point normalization](adapter-normalization.md)
- [Provider adapter profiles](provider-adapter-profiles.md)
