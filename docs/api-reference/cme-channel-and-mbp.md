# CME Channel Admission and MBP Book State

The CME channel sequencer and MBP book are separate boundaries. Channel
admission decides whether a datagram is the first or next contiguous packet
that the application may decode. The MBP decoder turns a profile-validated
SBE template into borrowed level updates, and the fixed-capacity book applies
those updates atomically. The host owns multicast sockets, snapshot acquisition,
instrument metadata, recovery policy, and the decision to publish readiness.

## Admit redundant channel packets

[`CmeMdpChannelSequencer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L208)
tracks one CME channel sequence across redundant
[`CmeMdpFeed::A`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L40)
and [`CmeMdpFeed::B`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L42)
sources. Start a new session with
[`CmeMdpChannelSequencer::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L214).
[`admit_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L227)
decodes the packet header before changing sequence state, then classifies the
packet. Use [`admit_wire_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_wire.rs#L104)
when embedded message framing must be validated before a packet may affect
channel sequencing. [`admit_packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L237)
accepts an already decoded borrowed packet.

Only [`CmeMdpChannelAdmission::First`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L135)
and [`Applied`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L140)
carry a [`CmeMdpAdmittedPacket`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L84)
whose messages may be decoded and applied. A
[`Duplicate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L145)
is discardable. [`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L154)
and [`AwaitingRecovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L165)
must stop book mutation. The result's
[`is_admitted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L185),
[`packet`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L177), and
[`source`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L190)
helpers expose that distinction without re-running sequence logic.

Inspect [`next_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L289),
[`last_sequence`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L294),
[`recovery_required`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L299),
[`gap_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L304), and
[`duplicate_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L309)
for diagnostics. After an external recovery procedure proves a new boundary,
call [`reset_after_recovery`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L279)
with its last applied packet sequence. This resets sequence state; it does not
fetch or validate a snapshot. [`reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L284)
clears the channel for a new session and discards accumulated counters.

The separate
[`decode_cme_mdp_channel_reset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L416)
decodes the channel-reset control template into a borrowed
[`CmeMdpChannelReset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L321).
Its application list describes reset scope; it is not an instruction to
blindly reset every local instrument or claim that a snapshot is complete.
Malformed control data returns
[`CmeMdpChannelResetDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_channel.rs#L355).

## Decode MBP incremental entries

The template-46 MBP decoder requires a
[`CmeMdpChannel310BookProfile`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mdp_profile.rs#L166),
a root [`CmeMdpMbpIncrementalLayout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L170),
an entry [`CmeMdpMbpEntryLayout`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L57),
and explicit [`SbeGroupLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/sbe.rs#L346).
The entry layout records schema-derived byte offsets and minimum block size.
Its [`with_null_values`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L99)
builder allows profile-specific null sentinels; default sentinels are defined
by [`CmeMdpMbpNullValues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L26).
Offsets must come from the exact schema artifact selected for deployment.

[`CmeMdpMbpIncremental::decode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L506)
validates the profile, root fields, group bounds, and template. The
[`decode_with_count_width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L528)
variant uses the schema's selected group-count width. The view borrows the SBE
message and exposes entries lazily; each
[`CmeMdpMbpEntry::into_update`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L448)
validates its wire side, action, price, size, order count, and level before
producing a [`CmeMdpMbpUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L83).
Malformed rows return a typed entry/decode error. A message-level decode can
succeed while a later row fails, so callers should finish validating the
complete message or stage its updates before publishing partial book changes.

Use [`entries`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L589)
for the established outright-book iteration, or
[`entries_with_book_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L603)
to retain the distinction between outright and implied
[`CmeMdpMbpBookKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L426)
rows. Implied rows must not be merged into outright state without an explicit
host policy. [`CmeMdpMbpBookEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L435)
preserves that book-kind tag alongside its update.

## Apply to bounded book state

[`CmeMdpMbpBook<CAPACITY>`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L296)
stores a fixed number of aggregate levels for one `SecurityID`. Construct it
with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L305), which
rejects zero capacity and depth outside `1..=CAPACITY`. Bids are best-to-worst
and offers worst-to-best. Read levels using
[`bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L346),
[`offer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L351),
[`best_bid`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L356), and
[`best_offer`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L361).
[`CmeMdpMbpLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L60)
contains integer price, aggregate quantity, and order count; price scale comes
from instrument metadata and is not inferred by this book.

Apply one normalized update with
[`apply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L371). The update
uses [`CmeMdpMbpSide`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L14)
and [`CmeMdpMbpUpdateAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L24):
`New` inserts and shifts, `Change` replaces an existing level's aggregate,
`Delete` removes and compacts, and `Overlay` replaces without shifting.
[`CmeMdpMbpApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L118)
reports the exact operation and any evicted/removed/previous level.

The book validates the instrument id, level bounds, existence, contiguous
insertion, price identity, unique prices, and bid/offer price order before
mutation. A validation error leaves the book unchanged. Install a complete
snapshot with [`install_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L426);
it validates both sides and their ordering before replacing state. The host
must coordinate the snapshot boundary with channel sequencing and buffered
replay. [`CmeMdpMbpBookError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L150)
identifies invalid capacity/depth, instrument mismatch, invalid or missing
levels, duplicate prices, ordering violations, and invalid snapshots.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`CmeMdpMbpNullValues`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L26)

| Field | Meaning |
| --- | --- |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L28) | Wire value representing a missing price. |
| [`signed_quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L30) | Wire value representing a missing quantity or order count. |

### [`CmeMdpMbpEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L402)

| Field | Meaning |
| --- | --- |
| [`index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L404) | Zero-based row index in the SBE group. |
| [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L406) | CME tag 48 `SecurityID`. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L412) | Bid or offer from CME tag 269 `MDEntryType`. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L414) | CME tag 279 `MDUpdateAction`. |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L416) | CME tag 270 `MDEntryPx`, absent when its schema null sentinel is used. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L418) | CME tag 271 `MDEntrySize`, absent when its schema null sentinel is used. |
| [`order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L420) | CME tag 346 `NumberOfOrders`, absent when its schema null sentinel is used. |
| [`rpt_seq`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L408) | CME tag 83 `RptSeq`. |
| [`price_level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L410) | CME tag 1023 `MDPriceLevel`, retained as one-based level. |

## Enum variant field semantics

Named fields on enum variants are documented here with a link to the exact field declaration. They are available only when the containing variant is matched.

### [`CmeMdpMbpBookError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L150)

| Variant field | Meaning |
| --- | --- |
| [`InvalidDepth.depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L156) | Advertised depth. |
| [`InvalidDepth.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L158) | Compile-time storage capacity. |
| [`SecurityMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L163) | Book instrument identifier. |
| [`SecurityMismatch.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L165) | Update instrument identifier. |
| [`InvalidLevel.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L170) | One-based level supplied by the update. |
| [`InvalidLevel.depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L172) | Configured instrument depth. |
| [`MissingLevel.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L177) | One-based level requested. |
| [`MissingLevel.action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L179) | Action that required the level. |
| [`NonContiguousLevel.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L184) | One-based level that cannot be inserted yet. |
| [`PriceMismatch.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L189) | One-based level requested. |
| [`PriceMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L191) | Existing price at the level. |
| [`PriceMismatch.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L193) | Price supplied by the update. |
| [`DuplicatePrice.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L198) | Side containing the duplicate. |
| [`DuplicatePrice.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L200) | Duplicate price. |
| [`PriceOrderViolation.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L205) | Side whose ordering would be invalid. |
| [`PriceOrderViolation.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L207) | One-based level being changed. |
| [`PriceOrderViolation.price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L209) | Price supplied by the update. |
| [`SnapshotTooDeep.levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L218) | Number of supplied levels. |
| [`SnapshotTooDeep.depth`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L220) | Configured depth. |
| [`SnapshotNotSorted.side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L225) | Side with the invalid ordering. |
| [`SnapshotNotSorted.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L227) | Zero-based position of the later level. |
| [`PriceOrderViolation.better`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L211) | Neighbor at the better-price side, if present. |
| [`PriceOrderViolation.worse`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L213) | Neighbor at the worse-price side, if present. |

### [`CmeMdpMbpBookEntry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L435)

| Field | Meaning |
| --- | --- |
| [`entry`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L437) | Decoded row fields and instrument sequence. |
| [`book_kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L439) | Whether the row updates the outright or implied book. |

### [`CmeMdpMbpLevel`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L60)

| Field | Meaning |
| --- | --- |
| [`price`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L63) | Price represented by the level in the normalized integer scale selected by the CME instrument profile. |
| [`quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L65) | Aggregate quantity available at the price. |
| [`order_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L67) | Number of orders represented by the aggregate quantity. |

### [`CmeMdpMbpUpdate`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L83)

| Field | Meaning |
| --- | --- |
| [`security_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L85) | Instrument identifier from tag 48 `SecurityID`. |
| [`side`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L87) | Bid, offer, or a profile-specific aggregate side. |
| [`action`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L89) | The action from tag 279 `MDUpdateAction`. |
| [`level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L91) | One-based level from tag 1023 `MDPriceLevel`. |
| [`value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L93) | The decoded level payload. |

### [`CmeMdpMbpDecodeError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L234)

| Variant field | Meaning |
| --- | --- |
| [`InvalidLayout.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L242) | Name of the invalid layout component. |
| [`RootBlockLengthBelowMinimum.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L247) | Root block length carried by the wire header. |
| [`RootBlockLengthBelowMinimum.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L249) | Minimum root block length required by the layout. |
| [`EntryBlockLengthBelowMinimum.declared`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L254) | Group entry block length carried by the wire dimensions. |
| [`EntryBlockLengthBelowMinimum.minimum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L256) | Minimum entry block length required by the layout. |
| [`FieldOutOfBounds.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L261) | Name of the field whose range is invalid. |
| [`FieldOutOfBounds.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L263) | Field offset from the containing block. |
| [`FieldOutOfBounds.width`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L265) | Field width in bytes. |
| [`FieldOutOfBounds.block_length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L267) | Containing block length. |
| [`TemplateNotMbp.template_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L272) | Unsupported template identifier. |

### [`CmeMdpMbpEntryError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L332)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedEntryType.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L338) | Wire value carried by tag 269. |
| [`UnsupportedUpdateAction.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L343) | Wire value carried by tag 279. |
| [`MissingField.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L350) | Field that was null. |
| [`NegativeQuantity.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L355) | Signed wire quantity. |
| [`NegativeOrderCount.value`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_incremental.rs#L360) | Signed wire order count. |

### [`CmeMdpMbpApply`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L118)

| Variant field | Meaning |
| --- | --- |
| [`Inserted.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L122) | One-based level changed. |
| [`Inserted.evicted`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L124) | A level evicted beyond the configured depth, if any. |
| [`Changed.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L129) | One-based level changed. |
| [`Deleted.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L134) | One-based level removed. |
| [`Deleted.removed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L136) | The level that was removed. |
| [`Overlaid.level`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L141) | One-based level replaced. |
| [`Overlaid.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbp.rs#L143) | The level before replacement. |

### [`CmeMdpMboBookError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L86)

| Variant field | Meaning |
| --- | --- |
| [`WrongInstrument.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L90) | Instrument configured for this book. |
| [`WrongInstrument.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L92) | Instrument present in the update. |
| [`DuplicateOrder.order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L97) | Reused order identifier. |
| [`UnknownOrder.order_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L102) | Missing order identifier. |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L107) | Maximum orders retained by this book. |
| [`NegativeDisplayQuantity.quantity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/venues/cme/cme_mbo.rs#L112) | Invalid quantity from the update. |

## See also

- [CME MDP components](cme-mdp.md) — packet decoding, instrument definitions,
  pricing metadata, runtime adapter, and recovery components.
- [Sequence tracking and snapshot recovery](sequence-and-snapshot-recovery.md)
  — generic recovery state and snapshot barrier boundaries.
- [SBE message and group decoding](sbe-decoding.md) — bounded borrowed SBE
  group decoding.
