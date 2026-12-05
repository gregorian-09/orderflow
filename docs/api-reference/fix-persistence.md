# FIX sequence, resend, and transcript persistence

FIX protocol state and resend history survive process restarts only when the
host stores them. This page covers the provided snapshot and durable resend
store contracts. They do not create a transaction with a socket write: the
host must order sequence assignment, durable record, and transmission so a
crash cannot make an already-used sequence reusable.

## Session identity and sequence snapshots

[`FixSessionId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L122) is a
borrowed session identity containing FIX version, sender, target, and optional
qualifier. Build it with [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L135)
or [`with_qualifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L148); its
accessors [`version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L166),
[`sender_comp_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L171),
[`target_comp_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L176), and
[`qualifier`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L181) identify the
session boundary. [`FixOwnedSessionId`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L240)
copies this identity for stored/restart state; use
[`from_borrowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L287) and
[`as_borrowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L301) to convert
without changing its meaning.

[`FixSequenceSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L188)
stores session identity, next inbound/outbound counters, and trading day.
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L201) validates its
one-based counters. Read [`session_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L217),
[`next_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L222),
[`next_outbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L227), and
[`trading_day`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L232).
[`FixOwnedSequenceSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L334)
is the owned representation; construct it with
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L348) or
[`from_borrowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L368), then
convert back with [`as_borrowed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L385).
Its [`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L415) is checked
by [`validate_checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L420).

Implement [`FixSequenceSnapshotStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L531)
to supply another storage backend. The contract consists of
[`save_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L537) and
[`load_latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L548).
[`FileFixSequenceSnapshotStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L553)
is the atomic-file implementation. Configure it with
[`FixSequenceStoreConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L428):
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L435) selects the root and
[`with_sync_on_save`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L443)
controls file synchronization before publication. The store writes a
temporary snapshot and renames it into place; optional sync improves local
durability but does not guarantee filesystem/device power-loss semantics.
[`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L563),
[`config`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L569), and
[`snapshot_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L574) expose the
store. A [`FixSequenceSnapshotManifest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L462)
reports [`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L464),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L466),
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L468),
[`next_inbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L470), and
[`next_outbound`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L472).
Failures use [`FixSequenceStoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L478): filesystem [`Io`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L480), invalid snapshot [`Encode`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L482), [`InvalidMagic`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L484), [`UnsupportedVersion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L486), [`Truncated`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L488), [`InvalidVersion`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L490), [`FieldTooLarge`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L492), or [`ChecksumMismatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L494). A failed load/save must be handled as unavailable or invalid session state; it is not a signal to reset sequence numbers.

## Resend message retention

A requested range is represented by [`FixResendRange`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L41), whose [`begin_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L43) and [`end_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L45) are inclusive. The inbound tracker returns the sequence decision as [`FixSequenceAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L51); when its [`Gap`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L68) variant appears, the session layer may issue a resend request for that range.

[`FixSentMessageKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L634)
classifies outbound application, administrative, and reject messages;
[`replayable`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L646) determines
whether the FIX resend response replays the stored frame or gap-fills its
sequence. [`FixResendStoreConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L653)
sets maximum retained messages and bytes using
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L663),
[`max_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L671), and
[`max_bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L676). The in-memory
[`FixResendStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L19) accepts
sequenced sent frames through
[`record_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L78), exposes
[`messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L57) and [`get`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L62),
and builds deterministic ranges with
[`plan_resend_range`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L146).
Capacity eviction is observable in [`metrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/resend.rs#L215), which returns [`FixResendStoreMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1097). Each [`FixStoredMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1042) exposes its sequence, kind, raw frame, and replayability; [`FixResendRetention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1072) reports whether a new frame was retained and how much older data was evicted. The in-memory store alone is not restart-durable.

## Durable resend log

[`FixDurableResendMessageStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L882)
defines [`record_sent`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L888)
and [`load_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L901).
[`FixDurableResendStoreConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L726)
selects a log [`path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L747) and
whether to [`sync_on_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L752);
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L733) and
[`with_sync_on_record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L741)
construct that policy. [`FileFixDurableResendStore`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L909)
validates existing frames on [`open`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L928),
appends each frame, flushes it, and optionally synchronizes data before
returning success. Its [`inspect_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L965)
checks a log without opening it for append.

Each [`FixDurableResendAppend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L760)
reports [`seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L762),
[`kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L764),
[`offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L766),
[`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L768), and
[`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L770). Loading returns
[`FixDurableResendReplayReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L776)
with record/byte counts, first/last sequence, chain checksum, and counts
retained or dropped by the target in-memory store; its fields are declared at
lines 778–790. A sequence regression, malformed frame, checksum mismatch, or
I/O failure is reported by
[`FixDurableResendStoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L796).
Do not truncate or rewrite a log after uncertain transmission without first
reconciling the peer's sequence state. Appends can fail with
[`FixResendStoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L693) for a zero
sequence or regression. A resend response is an ordered sequence of
[`FixResendAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1155) values:
[`Replay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1157) carries the original
frame, while [`GapFill`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1164)
represents a skipped interval. [`FixResendPlanSummary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1174)
counts replay and gap-fill messages and skipped sequence numbers.

## Bounded diagnostic transcripts

[`FixTranscriptMsgType`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L35) stores a bounded fixed-size copy of the message type instead of borrowing a possibly short-lived decoder buffer. Its [`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L55) constructor returns [`FixTranscriptError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L138) when the type exceeds the stored capacity.

[`FixTranscriptConfig`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L89)
sets maximum record/raw-byte retention and whether original frames are kept.
[`FixTranscriptCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L336)
records decoded metadata and optional raw frames through
[`record_message`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L386) or
[`record_frame`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L408).
[`FixTranscriptRecord`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L163)
provides ordinal, timestamp, direction, sequence, message type, raw length,
checksums/hashes, and optional retained bytes via accessors at lines 178–224.
[`FixTranscriptMetrics`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L262)
and [`FixTranscriptRetention`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/transcript.rs#L231)
report captured/dropped/evicted data and raw-frame retention. The rolling hash
is diagnostic, not a cryptographic signature, and transcript presence does
not certify a venue session.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`FixDurableResendReplayReport`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L776)

| Field | Meaning |
| --- | --- |
| [`records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L778) | Durable records decoded. |
| [`bytes`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L780) | Encoded durable bytes consumed. |
| [`checksum`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L786) | Rolling checksum after the last decoded record. |
| [`retained_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L788) | Messages retained by the target in-memory resend store. |
| [`first_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L782) | First decoded outbound sequence number. |
| [`last_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L784) | Last decoded outbound sequence number. |
| [`dropped_messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L790) | Messages dropped by the target in-memory resend store. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`FixSequenceAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L51)

| Variant field | Meaning |
| --- | --- |
| [`Accept.seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L56) | Accepted inbound sequence number. |
| [`Duplicate.seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L62) | Duplicate inbound sequence number. |
| [`Duplicate.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L64) | Current expected inbound sequence number. |
| [`Gap.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L70) | Current expected inbound sequence number. |
| [`Gap.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L72) | Received inbound sequence number. |
| [`Gap.resend`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L74) | Missing range to request. |
| [`TooLow.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L79) | Current expected inbound sequence number. |
| [`TooLow.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L81) | Received inbound sequence number. |

### [`FixSequenceError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L88)

| Variant field | Meaning |
| --- | --- |
| [`SequenceResetWouldDecrease.current`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L96) | Current expected inbound sequence number. |
| [`SequenceResetWouldDecrease.requested`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L98) | Requested new expected inbound sequence number. |

### [`FixSequenceStoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L478)

| Variant field | Meaning |
| --- | --- |
| [`ChecksumMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L496) | Checksum stored in the snapshot file. |
| [`ChecksumMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L498) | Checksum recomputed from the decoded snapshot payload. |

### [`FixResendStoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L693)

| Variant field | Meaning |
| --- | --- |
| [`SequenceRegression.latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L700) | Latest retained or observed outbound sequence. |
| [`SequenceRegression.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L702) | Sequence number supplied by the caller. |

### [`FixDurableResendStoreError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L796)

| Variant field | Meaning |
| --- | --- |
| [`SequenceRegression.latest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L814) | Latest decoded outbound sequence. |
| [`SequenceRegression.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L816) | Sequence number supplied by the durable frame. |
| [`RawHashMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L821) | Hash stored in the durable frame. |
| [`RawHashMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L823) | Hash recomputed from the raw FIX frame bytes. |
| [`PreviousChecksumMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L828) | Previous checksum stored in the durable frame. |
| [`PreviousChecksumMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L830) | Checksum produced by the previous decoded frame. |
| [`FrameChecksumMismatch.expected`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L835) | Checksum stored in the durable frame. |
| [`FrameChecksumMismatch.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L837) | Checksum recomputed from the durable frame payload. |

### [`FixResendAction`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1155)

| Variant field | Meaning |
| --- | --- |
| [`Replay.seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1159) | Original outbound sequence number. |
| [`Replay.raw`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1161) | Retained raw FIX frame. |
| [`GapFill.begin_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1166) | First skipped sequence number. |
| [`GapFill.end_seq_no`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_fix/src/session/sequence.rs#L1168) | Last skipped sequence number. |

## See also

- [FIX session state machine](fix-session-state-machine.md) — sequence owner
  and session lifecycle.
- [FIX codec and session contracts](fix-codec-and-session.md) — resend
  planning and frame codec behavior.
- [Execution operations](execution-operations.md) — host journal and recovery
  evidence responsibilities.
