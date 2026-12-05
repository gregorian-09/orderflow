# Nasdaq TotalView-ITCH APIs

The Nasdaq APIs in `of_adapters` are protocol and state components for TotalView-ITCH 5.0. They decode ITCH messages, maintain order-level state, apply directory and regulatory metadata, and provide recovery and normalized publication helpers. They do not create a Nasdaq session or prove a production feed is complete. The host supplies transport, packet/session sequencing, supported symbol configuration, and readiness policy.

## Decode ITCH messages

[`NASDAQ_TOTALVIEW_ITCH_5_SPECIFICATION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L13) records the implemented specification identifier. [`decode_itch5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L723) decodes one framed message into a borrowed [`ItchMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L597). The result variants distinguish system, directory, trading-action, order add/execute/cancel/delete/replace, trade, cross, broken-trade, NOII, and RPII messages. Text and payload fields borrow the input bytes; keep the frame alive while using those values. Unknown message types, invalid lengths, and malformed fields are reported by [`ItchDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L191).

[`NasdaqItch5Codec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L675) provides the codec facade. [`itch5_message_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L693) returns the protocol body length for a message type; [`itch5_wire_message_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L710) includes the type byte. Use the latter when splitting a concatenated ITCH stream into complete wire messages. These helpers do not parse SoupBinTCP or MoldUDP64 envelopes; use the transport/session decoders for those layers.

## Map locate identifiers and build order state

[`ItchStockLocateDirectory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L149) maps numeric stock-locate identifiers to [`ItchInstrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L18). Directory messages update that mapping. Unknown locate behavior is an explicit caller decision; do not treat a locate as a permanent symbol identity across feed sessions without applying current directory updates.

[`ItchOrderBook`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L564) applies order-level events using [`ItchOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L46) identities and [`ItchOrderSide`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L14). Its update and snapshot types distinguish accepted transitions, invalid order references, capacity conditions, and the resulting visible depth. A reset, broken trade, or sequence gap must be routed through host recovery; an order book alone cannot establish whether missing messages occurred.

## Metadata and readiness

[`ItchMetadataState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata.rs#L32) tracks observed metadata components and their source generations. [`ItchMetadataPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L73) defines unknown-component handling, and [`ItchMetadataOrigin`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L125), [`ItchMetadataProvenance`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L184), and [`ItchMetadataReadiness`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L249) preserve source and readiness distinctions. The state is updated through the [`ItchMetadataUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L271) contract; invalidations must be treated as revoking dependent readiness, not as harmless metadata changes.

[`ItchSystemEventTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L193), [`ItchTradingActionTable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L215), [`ItchRegShoTable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L188), and [`ItchMwcbTracker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L221) expose bounded state for feed status and instrument restrictions. These are distinct state machines: a system event applies at feed scope, while trading-action and restriction state applies to instruments or market-wide conditions according to their respective observations. Applications decide which state gates analytics, publication, or order admission.

## Recovery and service composition

[`ItchOrderBookRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L153) models book recovery decisions. [`ItchBufferedOrderBookRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L164) retains bounded messages for replay across a supplied snapshot; its retention and transaction helpers keep candidate state separate until admission succeeds. The host remains responsible for obtaining an authoritative snapshot and for coordinating sequence numbers across the source protocol.

[`ItchRecoveryService`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/mod.rs#L48) composes service configuration, status, and recovery controls, including optional GLIMPSE snapshot input. [`ItchServiceConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L191), [`ItchServiceLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L59), [`ItchServiceState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L243), and [`ItchServiceStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L257) expose the configured bounds and observed lifecycle. Service state is still evidence for the host's policy, not authorization to publish or trade.

## Normalized publication

[`ItchMarketDataAdapter`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L50) maps accepted ITCH content into normalized market-data events. [`ItchNormalizationConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L122) controls symbol mapping and trade policy; [`ItchSymbolMapping`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L49) binds locate IDs to canonical [`SymbolId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_core/src/domain/domain.rs#L15). Trade classification is an extension point through [`ItchTradeClassifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L265), with [`ItchNoAggressor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L279) providing the no-inference implementation. The resulting [`ItchNormalizedBatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L348) and [`ItchNormalizationStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L365) let the caller distinguish accepted output from skipped or unmapped input.

## Message contracts and bounded state results

### Raw ITCH message values

[`ItchMessageType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L21) is the one-byte discriminator. The decoder returns borrowed protocol values: [`ItchHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L257), [`ItchStockDirectory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L281), [`ItchStockTradingAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L317), [`ItchRegShoRestriction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L333), [`ItchMarketParticipantPosition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L345), [`ItchMwcbDeclineLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L363), [`ItchMwcbStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L377), and [`ItchIpoQuotingPeriodUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L387) carry session, directory, status, restriction, and market condition metadata.

Order-flow payloads are [`ItchAddOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L403), [`ItchAddOrderWithMpid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L421), [`ItchOrderExecuted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L441), [`ItchOrderExecutedWithPrice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L455), [`ItchOrderCancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L473), [`ItchOrderDelete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L485), and [`ItchOrderReplace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L495). Trade and auction-related values are [`ItchCrossTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L531), [`ItchBrokenTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L549), [`ItchNoii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L559), and [`ItchRpii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L585). They retain wire-level quantities, prices, locate/order IDs, and flags; conversion to canonical symbol and fixed-point values occurs later. Do not extend the lifetime of any borrowed text field beyond the original frame.

### Regulatory, trading-action, and system observations

[`ItchRegShoAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L18) maps a decoded restriction into a state change. [`ItchRegShoObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L53) carries the symbol and observed state; [`ItchRegShoUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L85) reports the applied update, and [`ItchRegShoError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L103) identifies invalid or capacity-limited input.

Trading status uses [`ItchTradingState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L19), [`ItchTradingActionObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L64), [`ItchTradingActionUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L108), and [`ItchTradingActionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L126). The state table retains observations for the supplied symbol scope; the host decides how a halted, paused, or resumed symbol affects downstream activity. [`ItchDirectoryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L93) reports locate-directory failures.

Feed-wide system status uses [`ItchSystemEventKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L17), [`ItchSystemEventObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L64), [`ItchSystemEventUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L90), and [`ItchSystemEventError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L108). These types keep system lifecycle evidence separate from per-symbol trading status. Market-wide circuit-breaker observations are represented by [`ItchMwcbLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L15), [`ItchMwcbLevelsObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L50), [`ItchMwcbStatusObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L77), [`ItchMwcbUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L103), and [`ItchMwcbError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L128).

### Projected events, book snapshots, and recovery decisions

[`ItchProjectedSymbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L55) retains symbol identity for normalized book projection. [`ItchProjectedBookAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L83) describes a projected book change, and [`ItchProjectedEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L99) packages the event for downstream publication. [`ItchEventProjector`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L253) owns bounded projection state; [`ItchProjectionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L203) reports unsupported or inconsistent projection input.

[`ItchOrderBookConfigError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L89) rejects unusable book limits. Successful incremental state changes are surfaced as [`ItchOrderBookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L323) and [`ItchOrderBookTransition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L379); a detached depth view is [`ItchOrderBookSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L398). Snapshot construction/validation failures are [`ItchOrderBookSnapshotError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L262). [`ItchOrderBookRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L21) reports invalid recovery operations; [`ItchOrderBookRecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L82) tells the caller whether to apply, buffer, discard, or install a snapshot. These decisions do not fetch or authenticate recovery data.

### Snapshot and transport codecs

[`ItchGlimpseDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L21) covers malformed GLIMPSE framing. [`ItchGlimpseMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L75) is the borrowed decoded message and [`NasdaqGlimpse5Codec`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L113) applies the configured format. Snapshot order rows use [`ItchGlimpseOrderSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs#L96); [`ItchGlimpseSnapshotError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs#L17) reports row-level snapshot validation failures.

The MoldUDP64 profile is [`NasdaqItchMoldUdp64Profile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L186), with [`ItchMoldUdp64ProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L28) for invalid profile configuration. Its message-level and packet-level outputs are [`ItchMoldUdp64MessageEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L105) and [`ItchMoldUdp64Event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L119). SoupBinTCP uses [`NasdaqItchSoupBinTcpProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L130), [`ItchSoupBinTcpEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L87), and [`ItchSoupBinTcpProfileError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L28). These are framing/profile contracts; socket ownership, logon credentials, reconnect strategy, and network security remain with the host.

The service endpoint for GLIMPSE is [`ItchGlimpseEndpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L145), and service-level failures are [`ItchServiceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L14). Endpoint parsing and service lifecycle do not establish that the returned snapshot is current or complete; the host must verify the sequence boundary before recovery publication.

### Metadata generations and recovery barrier

[`ItchMetadataComponent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L19)
identifies the metadata source being tracked. [`ItchMetadataUnknownPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L58)
defines how an unrecognized component affects state; a source generation is
represented by [`ItchMetadataGeneration`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L136).
[`ItchObservedMetadata`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L206)
records accepted metadata evidence, while
[`ItchMetadataInvalidation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L224)
revokes previously usable state. Validation or capacity problems are
[`ItchMetadataError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L286).
[`ItchMetadataSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs#L19)
captures the current component/generation view;
[`ItchMetadataReadyBarrier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs#L200)
checks that all required components for the target generation are present.
The barrier is a provider-local readiness input. The host still combines it with
transport, sequencing, book recovery, and application-level policy before
publishing general readiness.

### Trade evidence and normalized batch publication

The bridge configures missing/unmapped source handling with
[`ItchUnmappedPolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L104)
and snapshot-derived trade handling with
[`ItchSnapshotTradePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L113).
Decoded activity is classified by [`ItchTradeKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L198)
and [`ItchAggressorClassification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L210).
[`ItchTradeEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L232)
retains the evidence used for a classification;
[`ItchTradeObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L289)
is one observed trade, and
[`ItchTradeHistory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L326)
provides bounded context for classifier implementations. A classification is
an application policy result, not an exchange-provided aggressor flag. Bridge
normalization failures are [`ItchNormalizationError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L18).

[`ItchAcceptedPayload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L15)
and [`ItchRecoveryImage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L63)
are the publication inputs/results used to connect accepted incremental content
with recovered book state. Keep snapshot installation and incremental publication
in one sequence-consistent host transaction; publishing only one side can expose
a book assembled across incompatible generations.

Buffered session recovery reports [`ItchBufferedRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L25)
for invalid bounds or state transitions, and
[`ItchBufferedReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L108)
for replay/apply outcomes. A decision to replay means the caller's candidate
state may advance; it does not publish that state or mark the provider ready.

### Apply decoded messages and maintain displayed books

The bounded trackers accept complete wire payloads or already-decoded messages. [`ItchRegShoTable::observe_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L233), [`ItchTradingActionTable::observe_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L261), [`ItchSystemEventTracker::observe_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L213), and [`ItchMwcbTracker::observe_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L264) decode and validate their respective `Y`, `H`, system-event, and `V`/`W` messages before changing table state. [`ItchRegShoTable::observe_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L250) and [`ItchMwcbTracker::observe_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L283) accept decoded variants when the caller has already admitted the feed payload. Rejected or stale observations preserve tracker state; these operations do not revoke external readiness themselves.

[`ItchStockLocateDirectory::apply_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L239) dispatches a decoded message to the directory update path and rejects non-directory variants. [`ItchEventProjector::project_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L269) converts a decoded message and, for order lifecycle messages, its matching detailed order transition into copied callback events. The order table's [`ItchOrderBookSnapshot::push_order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L440) and [`push_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L463) collect validated `A`/`F` add-order records; [`install_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L504) installs the completed candidate into a book. For live updates, [`ItchOrderBook::apply_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L629) applies a supported lifecycle message and [`apply_message_detailed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L692) returns copied before/after order state for projection. A complete replacement snapshot is available through [`ItchOrderBook::install_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L718); it validates the full input before resetting current displayed-order state.

The GLIMPSE decoder's [`decode_glimpse5`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L136) handles the 5.0 snapshot-end marker as well as delegated ITCH messages. [`ItchGlimpseSnapshot::push_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs#L163) accumulates copied order rows and seals at a valid marker; [`install_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs#L191) hands the sealed image to the caller's recovery boundary. A sealed collector remains intact after installation, allowing retries against a reset destination.

### Transport profiles and recovery boundaries

[`NasdaqItchSoupBinTcpProfile::install_order_book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L169) installs a validated displayed book without changing the SoupBinTCP session counter or directory. [`on_server_packet_projected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L206) adds copied projected events to the normal server-packet path; [`reset_market_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L297) clears directory/book state while retaining the profile allocations. The matching MoldUDP64 operations are [`NasdaqItchMoldUdp64Profile::install_order_book_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L238), [`on_datagram_projected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L272), [`on_packet_projected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L312), and [`reset_market_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L410). Snapshot installation deliberately preserves transport sequence state: the host must validate the provider's end marker and align the snapshot boundary before replaying incrementals. Projected callbacks run only for accepted contiguous data.

[`ItchMetadataState::begin_generation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata.rs#L109) starts a strictly newer metadata generation and resets the owned metadata tables and readiness barrier together. [`ItchMetadataState::invalidate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata.rs#L144) closes admission after a host-observed discontinuity. Within a generation, [`ItchMetadataState::admit_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/admission.rs#L24) decodes and admits a payload, while [`admit_observed_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/admission.rs#L48) uses a caller-supplied receive observation. [`freshness_deadline_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs#L61) exposes the configured age bound; [`snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs#L264) captures the current evidence; [`ready_barrier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs#L321) builds the scoped readiness candidate and [`validate_barrier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/readiness.rs#L346) checks it against the supplied current time. These checks provide evidence to the host and do not publish runtime readiness.

The buffered controller's [`ItchBufferedOrderBookRecovery::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L175) configures message and byte retention bounds. [`retained_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L193), [`retained_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L198), [`max_retained_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L203), [`max_retained_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L208), and [`front`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L213) expose queue occupancy, limits, and the next retained item. [`mark_live`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L221) enters live tracking; [`observe_payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L233) admits and retains a payload within configured bounds; [`request_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L276) records the recovery request; and [`install_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L286) installs a verified image as a replay candidate. [`replay_next`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L306) advances one retained message, [`check_recovery_deadline`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L362) checks the caller's recovery deadline, [`complete_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L389) completes the replay lifecycle, and [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L396) clears it for a new attempt. [`install_snapshot_replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/transaction.rs#L57) composes snapshot installation and replay transactionally so rejected recovery preserves the caller's live book and boundary.

### Service and normalized-adapter controls

[`ItchRecoveryService::live_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/mod.rs#L182) and [`recovery_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/mod.rs#L186) report the configured live and recovery endpoints. [`ItchServiceConfig::set_timing`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L107) configures retry/backoff durations, and [`set_attempts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L133) bounds attempts. The adapter bridge exposes service and normalization results through [`service_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L91), [`normalization_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L95), [`last_batch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L99), and [`trade_observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L105); [`live_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L109) and [`recovery_address`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/mod.rs#L113) expose the configured endpoint pair. These are observations of local adapter/service state, not proof that a remote session is healthy.

[`ItchSymbolMapping::stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L96) returns its locate key. [`ItchNormalizationConfig::set_unmapped_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L186) chooses how unmapped instruments are handled, while [`set_snapshot_trade_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L190) controls whether snapshot-derived trades are included. Recovery publication values expose [`recovery_identity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L95), [`enable_recovery_evidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L109), [`accepted_payloads`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L117), [`recovery_subscription`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L121), and [`recovery_image`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L129) to bind accepted payloads and images to an identity. [`validates_recovery_image`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/publication.rs#L148) checks that association before host publication. The validated evidence does not make the publication decision on the host's behalf.

### Fixed locate domain and GLIMPSE profile identifier

[`ITCH_STOCK_LOCATE_CAPACITY`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L14) is the complete `u16` locate-code domain size used by the fixed directory and related trackers. [`NASDAQ_GLIMPSE_5_SPECIFICATION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L14) names the GLIMPSE 5.0 format implemented by the snapshot decoder; it identifies the profile and does not certify a source snapshot.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`ItchInstrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L18)

| Field | Meaning |
| --- | --- |
| [`stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L20) | Day-specific stock-locate code. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L22) | Eight-byte right-padded Nasdaq security symbol. |
| [`authenticity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L36) | Live, test, or demo authenticity code. |
| [`market_category`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L24) | Listing market or market-tier code. |
| [`financial_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L26) | Financial status indicator. |
| [`round_lot_size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L28) | Number of shares in one round lot. |
| [`round_lots_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L30) | Whether the issue accepts round lots only. |
| [`issue_classification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L32) | Nasdaq issue classification code. |
| [`issue_sub_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L34) | Two-byte issue subtype code. |
| [`short_sale_threshold_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L38) | Regulation SHO threshold indicator. |
| [`ipo_flag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L40) | IPO flag. |
| [`luld_reference_price_tier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L42) | Limit-up/limit-down reference price tier. |
| [`etp_flag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L44) | Exchange-traded-product flag. |
| [`etp_leverage_factor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L46) | Integral ETP leverage factor. |
| [`inverse_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L48) | Inverse ETP indicator. |

### [`ItchOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L46)

| Field | Meaning |
| --- | --- |
| [`stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L50) | Day-specific locate code for the security. |
| [`shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L54) | Current displayed quantity after executions and cancellations. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L56) | Eight-byte right-padded security symbol. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L58) | Current displayed price with four implied decimal places. |
| [`attribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L60) | Four-byte MPID attribution, when present on the add message. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L48) | Day-unique Nasdaq order reference number. |
| [`buy_sell_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L52) | Raw Nasdaq buy/sell indicator. |
| [`has_attribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L62) | Whether `attribution` contains an MPID from an attributed add message. |

### [`ItchMoldUdp64MessageEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L105)

| Field | Meaning |
| --- | --- |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L107) | Implicit MoldUDP64 sequence assigned to this message block. |
| [`message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L109) | Borrowed typed ITCH message view. |
| [`directory_updated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L111) | Whether the message updated the day-scoped stock directory. |
| [`order_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L113) | Displayed-order transition, when the message changed order state. |

### [`ItchHeader`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L257)

| Field | Meaning |
| --- | --- |
| [`message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L259) | Decoded message type. |
| [`stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L261) | Day-specific stock locate code; zero for non-stock messages. |
| [`timestamp_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L265) | Nanoseconds since midnight in the feed's exchange clock domain. |
| [`tracking_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L263) | Nasdaq internal tracking number. |

### [`ItchSystemEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L271)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L273) | Common ITCH message header. |
| [`event_code`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L275) | System event code, such as `O`, `S`, `Q`, `M`, `E`, or `C`. |

### [`ItchStockDirectory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L281)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L283) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L285) | Eight-byte right-padded security symbol. |
| [`authenticity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L299) | Live, test, or demo authenticity code. |
| [`market_category`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L287) | Listing market or market-tier code. |
| [`financial_status`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L289) | Financial status indicator. |
| [`round_lot_size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L291) | Number of shares in one round lot. |
| [`round_lots_only`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L293) | Whether the issue accepts round lots only. |
| [`issue_classification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L295) | Nasdaq issue classification code. |
| [`issue_sub_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L297) | Two-byte issue subtype code. |
| [`short_sale_threshold_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L301) | Regulation SHO threshold indicator. |
| [`ipo_flag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L303) | IPO flag. |
| [`luld_reference_price_tier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L305) | Limit-up/limit-down reference price tier. |
| [`etp_flag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L307) | Exchange-traded-product flag. |
| [`etp_leverage_factor`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L309) | Integral ETP leverage factor. |
| [`inverse_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L311) | Inverse ETP indicator. |

### [`ItchStockTradingAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L317)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L319) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L321) | Eight-byte right-padded security symbol. |
| [`reserved`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L325) | Reserved field carried by the wire message. |
| [`reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L327) | Four-byte trading-action reason code. |
| [`trading_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L323) | Trading state, such as halted, quotation-only, or trading. |

### [`ItchRegShoRestriction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L333)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L335) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L337) | Eight-byte right-padded security symbol. |
| [`reg_sho_action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L339) | Restriction action: `0`, `1`, or `2`. |

### [`ItchMarketParticipantPosition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L345)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L347) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L351) | Eight-byte right-padded security symbol. |
| [`mpid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L349) | Four-byte market participant identifier. |
| [`primary_market_maker`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L353) | Primary market maker indicator. |
| [`market_maker_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L355) | Market maker mode. |
| [`market_participant_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L357) | Market participant state. |

### [`ItchMwcbDeclineLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L363)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L365) | Common ITCH message header. |
| [`level_one_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L367) | Level-one price encoded with eight implied decimal places. |
| [`level_two_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L369) | Level-two price encoded with eight implied decimal places. |
| [`level_three_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L371) | Level-three price encoded with eight implied decimal places. |

### [`ItchMwcbStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L377)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L379) | Common ITCH message header. |
| [`breached_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L381) | Breached level: `1`, `2`, or `3`. |

### [`ItchIpoQuotingPeriodUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L387)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L389) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L391) | Eight-byte right-padded security symbol. |
| [`ipo_quotation_release_time`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L393) | Release time in seconds since midnight. |
| [`ipo_quotation_release_qualifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L395) | `A` for anticipated release or `C` for canceled/postponed release. |
| [`ipo_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L397) | IPO price encoded with four implied decimal places. |

### [`ItchAddOrder`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L403)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L405) | Common ITCH message header. |
| [`shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L411) | Displayed share quantity. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L413) | Eight-byte right-padded security symbol. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L415) | Display price encoded with four implied decimal places. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L407) | Day-unique order reference number. |
| [`buy_sell_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L409) | Buy/sell indicator, normally `B` or `S`. |

### [`ItchAddOrderWithMpid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L421)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L423) | Common ITCH message header. |
| [`shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L429) | Displayed share quantity. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L431) | Eight-byte right-padded security symbol. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L433) | Display price encoded with four implied decimal places. |
| [`attribution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L435) | Four-byte Nasdaq market participant identifier. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L425) | Day-unique order reference number. |
| [`buy_sell_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L427) | Buy/sell indicator, normally `B` or `S`. |

### [`ItchOrderExecuted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L441)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L443) | Common ITCH message header. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L445) | Reference number of the executed order. |
| [`executed_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L447) | Number of shares executed. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L449) | Day-unique execution match number. |

### [`ItchOrderExecutedWithPrice`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L455)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L457) | Common ITCH message header. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L459) | Reference number of the executed order. |
| [`executed_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L461) | Number of shares executed. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L463) | Day-unique execution match number. |
| [`printable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L465) | `Y` when included in time-and-sales calculations, otherwise `N`. |
| [`execution_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L467) | Execution price encoded with four implied decimal places. |

### [`ItchOrderCancel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L473)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L475) | Common ITCH message header. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L477) | Reference number of the reduced order. |
| [`canceled_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L479) | Number of shares removed from display quantity. |

### [`ItchOrderDelete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L485)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L487) | Common ITCH message header. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L489) | Reference number of the canceled order. |

### [`ItchOrderReplace`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L495)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L497) | Common ITCH message header. |
| [`shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L503) | New total displayed quantity. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L505) | New display price encoded with four implied decimal places. |
| [`original_order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L499) | Reference number of the replaced order. |
| [`new_order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L501) | New reference number used after replacement. |

### [`ItchTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L511)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L513) | Common ITCH message header. |
| [`shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L519) | Number of shares matched. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L521) | Eight-byte right-padded security symbol. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L523) | Match price encoded with four implied decimal places. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L515) | Reference number of the resting order, often zero for non-displayed orders. |
| [`buy_sell_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L517) | Buy/sell indicator supplied by the feed. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L525) | Session-unique match number. |

### [`ItchCrossTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L531)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L533) | Common ITCH message header. |
| [`shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L535) | Number of shares matched in the cross. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L537) | Eight-byte right-padded security symbol. |
| [`cross_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L539) | Cross price encoded with four implied decimal places. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L541) | Day-unique cross match number. |
| [`cross_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L543) | Cross session code, such as opening, closing, or halted/IPO. |

### [`ItchBrokenTrade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L549)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L551) | Common ITCH message header. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L553) | Match number of the previously published execution that was broken. |

### [`ItchNoii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L559)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L561) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L569) | Eight-byte right-padded security symbol. |
| [`paired_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L563) | Shares eligible to match at the current reference price. |
| [`imbalance_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L565) | Shares not paired at the current reference price. |
| [`imbalance_direction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L567) | Imbalance direction: buy, sell, none, or insufficient data. |
| [`far_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L571) | Hypothetical cross-only clearing price, four implied decimals. |
| [`near_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L573) | Hypothetical continuous-and-cross clearing price, four implied decimals. |
| [`current_reference_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L575) | Reference price used to calculate the NOII values, four implied decimals. |
| [`cross_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L577) | Cross session code. |
| [`price_variation_indicator`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L579) | Absolute near-price variation bucket. |

### [`ItchRpii`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L585)

| Field | Meaning |
| --- | --- |
| [`header`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L587) | Common ITCH message header. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L589) | Eight-byte right-padded security symbol. |
| [`interest_flag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L591) | Retail interest flag: buy, sell, both, or none. |

### [`ItchServiceStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L257)

| Field | Meaning |
| --- | --- |
| [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L259) | Current book-continuity lifecycle. |
| [`generation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L261) | Monotonic explicit start/restart generation. |
| [`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L263) | Last atomically published application sequence, if any. |
| [`target`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L265) | Highest observed live/recovery sequence in the current generation. |
| [`retained_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L267) | Retained unique messages awaiting a complete replay boundary. |
| [`retained_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L269) | Retained payload bytes, excluding descriptors and socket buffers. |
| [`requests`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L271) | Sent retransmission requests in the current recovery attempt. |
| [`snapshot_attempts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_service/contracts.rs#L273) | Opened GLIMPSE connection attempts in the current recovery attempt. |

### [`ItchTradeEvidence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L232)

| Field | Meaning |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L234) | Configured core identity, validated against available stock bytes. |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L236) | Wire message family. |
| [`stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L238) | Day-scoped stock locate. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L246) | Normalized integer price. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L248) | Normalized integer quantity. |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L254) | Application sequence. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L256) | Checked UTC epoch exchange nanoseconds. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L258) | Host receipt nanoseconds captured on first retained delivery. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L240) | Match identity supplied by the feed. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L242) | Source order reference for E/C/P; zero P references are retained verbatim. |
| [`cross_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L244) | Raw cross-type code for Q, otherwise None. |
| [`wire_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L250) | Explicit `P` indicator when present, not an aggressor classification. |
| [`resting_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L252) | Resting displayed-order side for E/C, not an inferred aggressor side. |

### [`ItchTradeObservation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L289)

| Field | Meaning |
| --- | --- |
| [`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L291) | Configured canonical identity. |
| [`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L293) | Supported wire message family. |
| [`stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L295) | Day-scoped locate. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L303) | Normalized integer price. |
| [`size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L305) | Normalized integer quantity. |
| [`classification`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L311) | Explicit application decision; None means no TradePrint was emitted. |
| [`sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L315) | Application sequence. |
| [`ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L317) | Checked epoch exchange time. |
| [`ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L319) | First retained host receipt time. |
| [`retransmission`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L321) | True when the retained message first arrived via retransmission. |
| [`match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L297) | Feed match identity. |
| [`order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L299) | Source E/C/P order reference; no reference is invented for crosses. |
| [`cross_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L301) | Raw cross-type code supplied by Q messages. |
| [`wire_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L307) | Preserved P indicator, when supplied. |
| [`resting_side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L309) | Preserved resting E/C side, when known. |
| [`printable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L313) | False for C messages explicitly marked non-printable. |

### [`ItchNormalizedBatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L348)

| Field | Meaning |
| --- | --- |
| [`session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L350) | Exact configured ten-byte source session. |
| [`generation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L352) | Explicit recovery-service generation. |
| [`snapshot_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L356) | Snapshot or prior accepted book used as the replay baseline. |
| [`trade_history`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L358) | Explicit quote/trade-history coverage. |
| [`through_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L354) | Complete accepted channel boundary. |
| [`published_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L360) | Host time at which the complete batch was accepted. |

### [`ItchNormalizationStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L365)

| Field | Meaning |
| --- | --- |
| [`classified_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L367) | TradePrint values accepted with explicit classifications. |
| [`unclassified_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L369) | Printable trades lacking a justified core side. |
| [`nonprintable_trades`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L371) | C messages that explicitly prohibited trade publication. |
| [`unmapped_orders`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L373) | Current accepted snapshot orders excluded by explicit unmapped policy. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`ItchOrderBookUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L323)

| Variant field | Meaning |
| --- | --- |
| [`Added.order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L327) | Copied order with its original displayed quantity. |
| [`Executed.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L332) | Order reference that was executed. |
| [`Executed.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L334) | Locate code from the execution message. |
| [`Executed.executed_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L336) | Executed quantity. |
| [`Executed.match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L340) | Execution match number. |
| [`Executed.execution_price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L342) | Execution price for `C`; `None` for `E`. |
| [`Executed.printable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L344) | Printable flag for `C`; `None` for `E`. |
| [`Canceled.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L349) | Order reference that was canceled. |
| [`Canceled.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L351) | Locate code from the cancellation message. |
| [`Canceled.canceled_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L353) | Canceled quantity. |
| [`Deleted.order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L360) | The complete order state immediately before deletion. |
| [`Replaced.original_order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L365) | Reference retired by the replacement. |
| [`Replaced.order`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L367) | New copied order state. |
| [`Executed.remaining_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L338) | Quantity remaining in the displayed book. |
| [`Canceled.remaining_shares`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L355) | Quantity remaining in the displayed book. |

### [`ItchProjectedSymbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L55)

| Field | Meaning |
| --- | --- |
| [`stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L57) | Day-specific Nasdaq stock-locate code. |
| [`stock`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L59) | Eight-byte right-padded stock symbol. |

### [`ItchOrderBookTransition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L379)

| Field | Meaning |
| --- | --- |
| [`update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L381) | Compact transition classification returned by [`ItchOrderBook::apply_message`]. |
| [`before`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L383) | Copied order state immediately before the transition, when an order existed. |
| [`after`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L385) | Copied order state immediately after the transition, when the order remains active. |

### [`ItchRegShoUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L85)

| Variant field | Meaning |
| --- | --- |
| [`Applied.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L89) | Previous observation, if present. |
| [`Applied.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L91) | Newly accepted observation. |
| [`Duplicate.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L96) | Unchanged accepted observation. |

### [`ItchRegShoError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L103)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L109) | Received message/header type. |
| [`StaleSequence.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L118) | Locate whose observation would be overwritten. |
| [`StaleSequence.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L120) | Last accepted sequence for the locate. |
| [`StaleSequence.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L122) | Rejected older sequence. |
| [`ConflictingSequence.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L127) | Locate whose repeated update conflicts. |
| [`ConflictingSequence.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L129) | Repeated feed sequence. |
| [`SymbolMismatch.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_reg_sho.rs#L134) | Locate whose accepted symbol would change. |

### [`ItchSoupBinTcpEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L87)

| Variant field | Meaning |
| --- | --- |
| [`Debug.payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L91) | Borrowed diagnostic bytes. |
| [`LoginAccepted.session`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L96) | Server session identifier. |
| [`LoginAccepted.next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L98) | First ITCH sequence assigned to the next sequenced packet. |
| [`LoginRejected.reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L103) | Server rejection reason. |
| [`SequencedMessage.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L108) | Sequence assigned by SoupBinTCP's implicit sequenced-data stream. |
| [`SequencedMessage.message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L110) | Borrowed typed ITCH message view. |
| [`SequencedMessage.directory_updated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L112) | Whether the message updated the day-scoped stock directory. |
| [`SequencedMessage.order_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_soupbintcp.rs#L114) | Displayed-order transition, when the message was an order-lifecycle message. |

### [`ItchTradingActionUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L108)

| Variant field | Meaning |
| --- | --- |
| [`Applied.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L112) | Previous accepted observation, if any. |
| [`Applied.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L114) | Newly accepted observation. |
| [`Duplicate.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L119) | Unchanged accepted observation. |

### [`ItchTradingActionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L126)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L132) | Received message/header type. |
| [`InvalidAlphaField.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L139) | Field requiring exactly its documented ASCII width. |
| [`StaleSequence.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L144) | Locate whose observation would be overwritten. |
| [`StaleSequence.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L146) | Current accepted sequence. |
| [`StaleSequence.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L148) | Rejected older sequence. |
| [`ConflictingSequence.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L153) | Locate whose repeated update conflicts. |
| [`ConflictingSequence.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L155) | Repeated feed sequence. |
| [`SymbolMismatch.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_trading_action.rs#L160) | Locate whose accepted symbol would change. |

### [`ItchDirectoryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L93)

| Variant field | Meaning |
| --- | --- |
| [`InvalidStockLocate.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L97) | Invalid locate code. |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L102) | Message type received by `apply_message`. |
| [`InvalidFieldLength.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L110) | Name of the invalid fixed-width field. |
| [`InvalidFieldLength.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L112) | Required number of bytes. |
| [`InvalidFieldLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_directory.rs#L114) | Number of bytes supplied by the caller. |

### [`ItchProjectedEvent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L99)

| Variant field | Meaning |
| --- | --- |
| [`Book.symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L103) | Resolved instrument key. |
| [`Book.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L105) | Buy or sell indicator copied from the displayed order. |
| [`Book.action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L107) | Order-level mutation. |
| [`Book.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L109) | Day-unique displayed-order reference. |
| [`Book.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L111) | Integer price with Nasdaq's four implied decimal places. |
| [`Book.size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L113) | Current displayed shares for `Upsert`, or zero for `Delete`. |
| [`Book.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L115) | ITCH message sequence supplied by the transport profile. |
| [`Book.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L117) | Exchange timestamp in nanoseconds since midnight. |
| [`Book.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L119) | Caller-supplied receive timestamp. |
| [`Trade.symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L124) | Resolved instrument key. |
| [`Trade.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L126) | ITCH buy/sell indicator, not an inferred aggressor side. |
| [`Trade.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L128) | Integer match price with four implied decimal places. |
| [`Trade.size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L130) | Matched shares. |
| [`Trade.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L132) | Resting order reference, which may be zero for non-displayed trades. |
| [`Trade.match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L134) | Session-unique match number. |
| [`Trade.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L136) | ITCH message sequence. |
| [`Trade.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L138) | Exchange timestamp in nanoseconds since midnight. |
| [`Trade.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L140) | Caller-supplied receive timestamp. |
| [`CrossTrade.symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L145) | Resolved instrument key. |
| [`CrossTrade.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L147) | Integer cross price with four implied decimal places. |
| [`CrossTrade.size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L149) | Crossed shares. |
| [`CrossTrade.cross_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L151) | Cross session code. |
| [`CrossTrade.match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L153) | Day-unique cross match number. |
| [`CrossTrade.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L155) | ITCH message sequence. |
| [`CrossTrade.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L157) | Exchange timestamp in nanoseconds since midnight. |
| [`CrossTrade.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L159) | Caller-supplied receive timestamp. |
| [`BrokenTrade.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L164) | Stock locate carried by the message header, or zero when absent. |
| [`BrokenTrade.match_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L166) | Match number whose prior publication was broken. |
| [`BrokenTrade.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L168) | ITCH message sequence. |
| [`BrokenTrade.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L170) | Exchange timestamp in nanoseconds since midnight. |
| [`BrokenTrade.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L172) | Caller-supplied receive timestamp. |
| [`Directory.instrument`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L177) | Copied directory record after application. |
| [`Directory.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L179) | ITCH message sequence. |
| [`Directory.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L181) | Exchange timestamp in nanoseconds since midnight. |
| [`Directory.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L183) | Caller-supplied receive timestamp. |
| [`Control.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L188) | Known ITCH message identifier. |
| [`Control.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L190) | Stock locate from the common message header. |
| [`Control.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L192) | ITCH message sequence. |
| [`Control.ts_exchange_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L194) | Exchange timestamp in nanoseconds since midnight. |
| [`Control.ts_recv_ns`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L196) | Caller-supplied receive timestamp. |

### [`ItchProjectionError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L203)

| Variant field | Meaning |
| --- | --- |
| [`MissingInstrument.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L207) | Locate that was not present in the directory. |
| [`MissingInstrument.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L209) | Message that required the mapping. |
| [`MissingOrderTransition.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L214) | Book message that requires before/after state. |
| [`InvalidSide.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L219) | Message that carried the invalid side. |
| [`InvalidSide.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_projection.rs#L221) | Wire value that failed validation. |

### [`ItchOrderBookConfigError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L89)

| Variant field | Meaning |
| --- | --- |
| [`CapacityNotPowerOfTwo.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L95) | Supplied table capacity. |

### [`ItchOrderBookError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L118)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L122) | Message type passed to [`ItchOrderBook::apply_message`]. |
| [`InvalidStockLocate.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L127) | Message type whose locate was invalid. |
| [`DuplicateOrder.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L132) | Conflicting day-unique order reference number. |
| [`MissingOrder.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L137) | Unknown day-unique order reference number. |
| [`StockLocateMismatch.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L142) | Order reference under validation. |
| [`StockLocateMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L144) | Locate stored with the order. |
| [`StockLocateMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L146) | Locate carried by the update. |
| [`InvalidSide.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L151) | Order reference under validation. |
| [`InvalidSide.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L153) | Invalid wire value. |
| [`InvalidShares.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L158) | Message type whose quantity was invalid. |
| [`InsufficientShares.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L163) | Order reference under validation. |
| [`InsufficientShares.available`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L165) | Current displayed quantity. |
| [`InsufficientShares.requested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L167) | Requested reduction. |
| [`ReplacementOrderExists.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L172) | Conflicting new order reference number. |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L177) | Configured table capacity. |
| [`InvalidFieldLength.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L182) | Field name from the ITCH layout. |
| [`InvalidFieldLength.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L184) | Required byte count. |
| [`InvalidFieldLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L186) | Supplied byte count. |

### [`ItchOrderBookSnapshotError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L262)

| Variant field | Meaning |
| --- | --- |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L268) | Destination or builder capacity. |
| [`CapacityExceeded.required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L270) | Number of orders requested by the snapshot. |
| [`DuplicateOrder.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L275) | Zero-based position of the duplicate order. |
| [`DuplicateOrder.order_reference_number`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L277) | Conflicting day-unique order reference number. |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L282) | Message type supplied to [`ItchOrderBookSnapshot::push_message`]. |
| [`InvalidOrder.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L287) | Zero-based position of the invalid order. |
| [`InvalidOrder.error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_order_book.rs#L289) | Validation failure describing the invalid field. |

### [`ItchSystemEventUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L90)

| Variant field | Meaning |
| --- | --- |
| [`Applied.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L94) | Previous observation, if present. |
| [`Applied.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L96) | Newly accepted observation. |
| [`Duplicate.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L101) | Unchanged accepted observation. |

### [`ItchSystemEventError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L108)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L114) | Received message/header type. |
| [`InvalidStockLocate.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L119) | Rejected nonzero locate. |
| [`StaleSequence.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L124) | Last accepted sequence. |
| [`StaleSequence.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L126) | Rejected older sequence. |
| [`ConflictingSequence.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_system_event.rs#L131) | Repeated sequence whose fields conflict. |

### [`ItchOrderBookRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L21)

| Variant field | Meaning |
| --- | --- |
| [`UncoveredReplaySequence.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L34) | Sequence the caller attempted to discard. |

### [`ItchOrderBookRecoveryDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L82)

| Variant field | Meaning |
| --- | --- |
| [`Applied.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L87) | Sequence classification produced by the recovery controller. |
| [`Applied.transition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L90) | Detailed order transition for a book-changing message. This is `None` for valid ITCH messages that do not mutate displayed orders. |
| [`Buffered.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L96) | Sequence value that the caller must retain. |
| [`Buffered.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L98) | Number of retained incrementals after this admission. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L104) | Sequence value required for continuity. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L106) | Sequence value that exposed the gap. |
| [`Gap.buffered`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L108) | Number of incrementals the caller must retain. |
| [`Duplicate.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L113) | Last accepted sequence. |
| [`OutOfOrder.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L118) | Last accepted sequence. |
| [`OutOfOrder.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L120) | Received older sequence. |
| [`Exhausted.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L125) | Last accepted sequence. |
| [`Exhausted.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_recovery.rs#L127) | Received sequence after exhaustion. |

### [`ItchMoldUdp64Event`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L119)

| Variant field | Meaning |
| --- | --- |
| [`Data.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L124) | Sequence classification for the admitted packet. |
| [`Heartbeat.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L129) | Sequence classification for the heartbeat. |
| [`EndOfSession.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L134) | Sequence classification for the end marker. |
| [`Gap.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L139) | Sequence classification containing the missing range boundary. |
| [`Duplicate.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L144) | Sequence classification for the ignored packet. |
| [`OutOfOrder.observation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_moldupd64.rs#L149) | Sequence classification for the ignored packet. |

### [`ItchMwcbUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L103)

| Variant field | Meaning |
| --- | --- |
| [`LevelsApplied.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L107) | Previous decline-level observation, if present. |
| [`LevelsApplied.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L109) | Newly accepted decline levels. |
| [`StatusApplied.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L114) | Previous status observation, if present. |
| [`StatusApplied.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L116) | Newly accepted status. |
| [`Duplicate.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L121) | Unchanged latest feed sequence. |

### [`ItchMwcbError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L128)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L134) | Rejected message type. |
| [`HeaderTypeMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L139) | Type required by the decoded variant. |
| [`HeaderTypeMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L141) | Type found in the supplied header. |
| [`InvalidStockLocate.stock_locate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L146) | Rejected nonzero stock locate. |
| [`StaleSequence.last`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L151) | Latest accepted sequence across both message kinds. |
| [`StaleSequence.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L153) | Rejected sequence. |
| [`ConflictingSequence.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_mwcb_state.rs#L158) | Repeated sequence. |

### [`ItchGlimpseDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L21)

| Variant field | Meaning |
| --- | --- |
| [`InvalidSnapshotEndLength.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L27) | Required `G` message length. |
| [`InvalidSnapshotEndLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L29) | Supplied payload length. |
| [`InvalidSnapshotSequenceByte.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L34) | Zero-based payload offset of the invalid byte. |
| [`InvalidSnapshotSequenceByte.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L36) | Invalid byte value. |

### [`ItchGlimpseMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L75)

| Variant field | Meaning |
| --- | --- |
| [`SnapshotEnd.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse.rs#L81) | TotalView-ITCH sequence represented when the snapshot was taken. |

### [`ItchDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L191)

| Variant field | Meaning |
| --- | --- |
| [`UnknownMessageType.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L197) | Unrecognized wire identifier. |
| [`InvalidLength.message_type`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L203) | Known message type whose length was checked. |
| [`InvalidLength.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L205) | Legacy expected length in bytes, retained for diagnostic compatibility. |
| [`InvalidLength.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L207) | Supplied frame length in bytes. |
| [`NonAscii.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L212) | Field name from the ITCH specification. |
| [`NonAscii.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L214) | Zero-based byte offset of the invalid byte. |
| [`NonAscii.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch.rs#L216) | Invalid byte value. |

### [`ItchGlimpseSnapshotError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs#L17)

| Variant field | Meaning |
| --- | --- |
| [`AlreadyComplete.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_glimpse_snapshot.rs#L29) | Sequence represented by the accepted terminal marker. |

### [`ItchTradeHistory`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L326)

| Variant field | Meaning |
| --- | --- |
| [`Bootstrap.snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L330) | Last sequence represented by the initial snapshot. |
| [`Continuous.after`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L335) | Last previously represented application sequence. |
| [`SnapshotGap.after`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L340) | Last previously represented application sequence. |
| [`SnapshotGap.snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_bridge/contracts.rs#L342) | Snapshot boundary whose covered trades cannot be reconstructed. |

### [`ItchMetadataInvalidation`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L224)

| Variant field | Meaning |
| --- | --- |
| [`SequenceGap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L230) | Next expected sequence. |
| [`SequenceGap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_metadata/contracts.rs#L232) | Received sequence, whose payload was not applied. |

### [`ItchBufferedRecoveryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L25)

| Variant field | Meaning |
| --- | --- |
| [`MessageCapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L36) | Configured maximum retained message count. |
| [`ByteCapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L41) | Configured maximum retained payload bytes, excluding descriptors. |
| [`ByteCapacityExceeded.retained`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L43) | Payload bytes already retained. |
| [`ByteCapacityExceeded.incoming`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L45) | Payload bytes rejected by this admission. |
| [`ReplayNotActive.state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L62) | Current recovery state. |
| [`ReplayNotContiguous.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L67) | Next required sequence, if representable. |
| [`ReplayNotContiguous.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L69) | Sequence of the retained front entry. |

### [`ItchBufferedReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L108)

| Variant field | Meaning |
| --- | --- |
| [`Replayed.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L112) | Sequence of the released retained entry. |
| [`Replayed.decision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L114) | Accepted transition, including copied order evidence when applicable. |
| [`Discarded.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/nasdaq/itch_buffered_recovery/mod.rs#L119) | Sequence of the released retained entry. |

## See also

- [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md)
- [Sequence and snapshot recovery](sequence-and-snapshot-recovery.md)
- [Readiness admission](readiness-admission.md)
- [Adapter configuration and discovery](adapter-configuration-and-discovery.md)
