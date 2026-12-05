# CQG and Rithmic adapters

CQG and Rithmic implement the shared [`MarketDataAdapter`](market-data-adapter-contract.md) contract, but they have different protocol maturity and lifecycle behavior. CQG is decomposed into a protobuf/session/transport pipeline with bounded control queues. Rithmic currently provides a generic WebSocket-shaped adapter and deterministic mock path. Neither adapter page should be read as venue certification or proof that the configured endpoint and credentials are accepted by a provider.

## CQG configuration and lifecycle

[`CqgConfig::from_adapter_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L37) resolves the endpoint and credential environment references from [`AdapterConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/contracts/adapter_config.rs#L11). It also supplies defaults for private label, heartbeat, reconnect delays, and maximum in-flight protocol requests. [`CqgConfig::validate_runtime`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L77) rejects inverted reconnect bounds, zero request capacity, and a heartbeat timeout shorter than the ping interval. Credentials are resolved into the runtime config; avoid logging the config or exposing its password field.

[`CqgAdapter::from_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/mod.rs#L60) validates the resolved config and selects a mock or WebSocket transport. The adapter transitions through [`CqgSessionState`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L14) while performing logon, symbol resolution, subscription acknowledgment, streaming, and degradation. Market-data subscriptions may not be active immediately after `subscribe`: the session must resolve the symbol and receive a matching acknowledgment. The adapter's `poll` path drives transport input, heartbeat/reconnect supervision, pending subscription commands, and normalized event delivery through the shared contract.

## CQG transport and protocol boundary

[`CqgTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/transport.rs#L18) separates the session from frame I/O. An implementation connects, sends owned protobuf frames, and returns the next available frame. [`MockTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/transport.rs#L29) supports deterministic test injection; [`WsProtobufTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/transport.rs#L65) implements the socket-backed transport and bounded worker channels. In this repository, live WebSocket use is opt-in through `OF_ENABLE_LIVE_WS=1`; without it, the WebSocket transport simulates heartbeat behavior. A successful simulated connection is not evidence of provider connectivity.

[`CqgOutbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L10) and [`CqgInbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L27) represent the protocol messages consumed by the adapter. [`encode_outbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L462) and [`decode_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L567) provide the serialization boundary. [`map_inbound_to_raw`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/mapper.rs#L13) maps supported inbound market-data updates to normalized `RawEvent` values. Book sequence classification is handled by [`BookSequencer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/book.rs#L12), whose [`SequenceStatus`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/book.rs#L39) distinguishes normal, duplicate/out-of-order, and gap cases. Sequence degradation does not itself fetch a snapshot; recovery remains a host/provider integration task.

[`CqgMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L9) is a descriptive counter snapshot. It tracks WebSocket connect attempts/failures, logon success/rejection, symbol resolution, market-data subscription success/failure/ack mismatch, decode errors, sequence gaps, and reconnect count. The fields are [`ws_connect_attempts`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L10), [`ws_connect_failures`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L11), [`logon_success`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L12), [`logon_reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L13), [`symbol_resolve_success`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L14), [`symbol_resolve_fail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L15), [`md_subscribe_success`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L16), [`md_subscribe_fail`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L17), [`md_subscribe_ack_mismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L18), [`decode_errors`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L19), [`sequence_gaps`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L20), and [`reconnect_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/metrics.rs#L21). These values help operations diagnose behavior; they do not trigger retries or prove provider health.

The per-session and per-symbol protocol queues are bounded. Queue admission failures and mismatched acknowledgments degrade session health and are surfaced through adapter status/metrics. The adapter does not promise that a request accepted into a local queue was accepted by CQG.

### Session correlation state

[`CqgSession::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L39) starts with [`CqgSessionState::Disconnected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L15) and request IDs beginning at one. The host-facing lifecycle state is read and changed with [`state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L52) and [`set_state`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L57); these methods only store the state and do not connect a transport or validate legal transitions. [`next_request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L62) advances with saturating arithmetic, so request IDs stop increasing at `u64::MAX` rather than wrapping.

After the transport accepts an information request, [`track_symbol_resolution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L69) records its request ID, symbol, and requested depth. [`has_pending_symbol_resolution`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L77), [`in_flight_request_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L82), and [`has_pending_work`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L111) expose the outstanding local correlations. A matching [`on_symbol_resolved`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L87) removes the resolution request, stores the contract ID, and returns the symbol with its requested depth (defaulting to one if no depth entry remains). An unknown request ID returns `None` and leaves the other requests untouched.

The subscription leg is tracked separately: [`queue_subscription_ack`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L100) associates a request ID with a symbol and contract, and [`on_subscription_ack`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L106) removes and returns that pair only for the matching ID. [`upsert_requested_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L123) changes the desired depth. [`remove_symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L128) removes that symbol from the contract map, depth map, and pending correlations; [`clear_transient`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L116) clears reconnect-sensitive pending requests while retaining established contract mappings and requested depths.

### Codec mode and deterministic protocol frames

[`wire_mode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L664) reports whether this build uses the optional protobuf codec or the fallback text codec. [`pb_schema_version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L468) reports the protobuf schema version when `cqg_proto` is enabled and zero otherwise. The public [`encode_inbound_for_test`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L499) helper encodes an inbound message in the active codec for deterministic transport and codec tests; it is not a substitute for a provider encoder or a certification fixture. [`is_ping_outbound_frame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L652) classifies encoded ping frames according to the active codec. These helpers expose the build's codec behavior and do not establish interoperability with a live CQG endpoint.

## Rithmic configuration and adapter behavior

[`RithmicConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L21)::[`from_adapter_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L30) requires a `ws://`, `wss://`, or `mock://` endpoint and credential environment references. [`RithmicAdapter::from_config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L105) builds either the mock or WebSocket transport and initializes disconnected state. Its mock mode synthesizes deterministic book/trade events after subscription for integration exercises; those events do not model venue execution or establish live-feed correctness.

The adapter implements connect, subscribe, poll, health and operational-status methods through its [`MarketDataAdapter` implementation](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/rithmic.rs#L439). It maintains local sequence numbers, bounded event queue behavior, reconnect timing, heartbeat observations, and normalized `BookUpdate`/`TradePrint` projection. Review those health fields separately from provider-side sequence guarantees: the local counter is not an exchange sequence number.

## Safe integration checklist

1. Resolve credentials from a secret manager into the configured environment variables; do not place credential values in source or logs.
2. Supply a provider-approved endpoint and network policy. The generic `ws`/`wss` validation does not certify a provider-specific URL.
3. Start the adapter through the host runtime, and gate use on the actual session state, feed quality, and application readiness policy.
4. Treat locally queued subscribe commands as pending until protocol responses confirm them.
5. Define explicit recovery behavior for gaps, stale data, reconnects, and rejected subscriptions. These adapters do not independently provide a complete provider recovery guarantee.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`MockTransport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/transport.rs#L29)

| Field | Meaning |
| --- | --- |
| [`sent_frames`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/transport.rs#L31) | Frames sent through the mock transport, retained for deterministic inspection. |

### [`CqgConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L12)

| Field | Meaning |
| --- | --- |
| [`endpoint`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L14) | CQG websocket endpoint (`wss://`, `ws://`, or `mock://`). |
| [`username`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L20) | CQG username resolved from credential environment reference. |
| [`password`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L22) | CQG password resolved from credential environment reference. |
| [`private_label`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L16) | CQG private label/account namespace. |
| [`client_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L18) | CQG client identifier (typically application id). |
| [`ping_interval_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L24) | Ping interval used for keepalive checks. |
| [`heartbeat_timeout_secs`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L26) | Max heartbeat silence before degraded detection. |
| [`reconnect_min_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L28) | Minimum reconnect backoff in milliseconds. |
| [`reconnect_max_ms`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L30) | Maximum reconnect backoff in milliseconds. |
| [`max_inflight_requests`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/config.rs#L32) | Maximum concurrently in-flight protocol requests. |

### [`CqgSession`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L27)

| Field | Meaning |
| --- | --- |
| [`requested_depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L34) | Public field; use the enclosing type contract to interpret this value. |
| [`symbol_to_contract`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/session.rs#L30) | Maps canonical symbols to resolved CQG contract identifiers. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`CqgOutbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L10)

| Variant field | Meaning |
| --- | --- |
| [`InformationRequest.request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L13) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`InformationRequest.symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L14) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataSubscription.request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L17) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataSubscription.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L19) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataSubscription.contract_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L18) | Named field of this enum variant; interpret it with the variant contract. |

### [`CqgInbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L27)

| Variant field | Meaning |
| --- | --- |
| [`LogonResult.success`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L29) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`LogonResult.message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L30) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`SymbolResolution.request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L33) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`SymbolResolution.symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L35) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataIncremental.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L39) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataIncremental.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L40) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataIncremental.size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L41) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`MarketDataIncremental.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L42) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`TradeUpdate.sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L48) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`TradeUpdate.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L49) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`TradeUpdate.size`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L50) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`SubscriptionAck.request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L54) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`SubscriptionAck.accepted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L56) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`Reject.request_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L59) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`Reject.reason`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L60) | Named value carried by this variant; its meaning is specific to the matched outcome. |
| [`SymbolResolution.contract_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L34) | Named field of this enum variant; interpret it with the variant contract. |
| [`MarketDataIncremental.contract_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L38) | Named field of this enum variant; interpret it with the variant contract. |
| [`MarketDataIncremental.is_bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L43) | Named field of this enum variant; interpret it with the variant contract. |
| [`MarketDataIncremental.is_delete`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L44) | Named field of this enum variant; interpret it with the variant contract. |
| [`TradeUpdate.contract_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L47) | Named field of this enum variant; interpret it with the variant contract. |
| [`TradeUpdate.aggressor_is_buy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L51) | Named field of this enum variant; interpret it with the variant contract. |
| [`SubscriptionAck.contract_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cqg/proto.rs#L55) | Named field of this enum variant; interpret it with the variant contract. |

## See also

- [Market-data adapter contract](market-data-adapter-contract.md)
- [Adapter configuration and discovery](adapter-configuration-and-discovery.md)
- [Market-data backpressure](market-data-backpressure.md)
- [Readiness admission](readiness-admission.md)
