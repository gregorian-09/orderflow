# Market-data capture and fixture replay

`of_adapters` separates fixture bytes, capture containers, scheduling, and protocol decoding. Capture readers validate and own bounded fixture input; replay cursors copy that input into caller buffers; timed replay uses a host-supplied monotonic elapsed clock. These utilities do not connect to venues, apply book state, or decide whether captured data is authoritative.

## Shared budgets and datagram batches

[`DatagramBatchLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L13) bounds fixture count, per-item bytes, and total payload bytes. [`DatagramBatch`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L147) borrows caller-owned packet/chunk slices after checking those limits. Construction errors are [`DatagramBatchConfigError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L67) and [`DatagramBatchError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L90); rejected inputs are not partially accepted.

[`DatagramFixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_replay.rs#L65) delivers one complete packet into a reusable buffer. If the buffer is too small, [`DatagramReplayBufferError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_replay.rs#L14) reports required and available byte counts without advancing the cursor. Empty, malformed, duplicate, and out-of-order packets are preserved so a downstream protocol can be tested against them.

[`TimedDatagramFixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L119) pairs each borrowed packet with a nondecreasing `Duration` offset. Each [`poll_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L195) call delivers at most one due packet, reports `Waiting` before the next offset, and rejects a regressed elapsed-time sample through [`TimedDatagramReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L35). Equal offsets represent bursts; poll repeatedly with the same host elapsed sample to drain them. No sleeping or wall clock is used.

## Stream and timed WebSocket fixtures

[`StreamCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_capture.rs#L94) reads validated byte-stream chunks with scheduled offsets from its versioned container. [`STREAM_CAPTURE_MAGIC`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_capture.rs#L24) and [`STREAM_CAPTURE_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_capture.rs#L26) distinguish the format; [`write_stream_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_capture.rs#L170) serializes a bounded batch and offsets. The container retains chunk boundaries and elapsed offsets but not protocol framing or connection metadata. [`StreamCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_capture.rs#L31) distinguishes container/I/O and schedule failures.

[`StreamFixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_replay.rs#L51) replays borrowed chunk data into a buffer, permitting a stream chunk to be consumed over multiple reads. [`TimedStreamFixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L125) adds host-clock scheduling and carries the original offset across partial reads. [`TimedStreamReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L15) distinguishes not-due, delivered-prefix, and end-of-input outcomes; [`TimedStreamReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L35) includes schedule, clock-regression, and empty-buffer failures.

[`StreamFixtureReplay::next_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_replay.rs#L101)
copies the next chunk prefix into the caller's output slice and can be called
again to finish a large chunk over multiple reads. The datagram counterpart,
[`DatagramFixtureReplay::next_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_replay.rs#L98),
requires room for the complete packet and leaves the cursor unchanged when the
destination is too small. Use stream replay for byte-stream partial reads and
datagram replay when packet boundaries must stay intact.

[`WebSocketCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L132) stores complete WebSocket application-message payloads and kind tags; [`write_websocket_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L229), [`WEBSOCKET_CAPTURE_MAGIC`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L49), and [`WEBSOCKET_CAPTURE_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L51) define its file format. Message tags are [`WebSocketFixtureMessageKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L25); text and control payloads are validated before replay. [`TimedWebSocketFixtureReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L202) delivers one due complete message at a time, retaining its application kind separately from payload bytes. It does not model wire masking, fragmentation, automatic Pong, or close-handshake side effects. Errors use [`WebSocketFixtureReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L63).

For lifecycle-aware transcripts, [`WebSocketSessionCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L108) records session events using [`WEBSOCKET_SESSION_CAPTURE_MAGIC`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L27) and [`write_websocket_session_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L209). [`TimedWebSocketSessionReplay`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L179) replays event kinds from [`WebSocketSessionEventKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L23), including the typed close representation [`WebSocketFixtureClose`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/websocket/websocket_close.rs#L87). The container preserves fixture order and event timing; socket negotiation and application response remain outside the replay model.

### Capture files and complete validation

[`DatagramCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L154)
and [`WebSocketSessionCapture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L108)
own fully validated file contents. Load them with
[`DatagramCapture::read_from`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L191)
or [`WebSocketSessionCapture::read_from`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L141),
passing [`DatagramBatchLimits`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/datagram.rs#L13)
to bound record count and aggregate payload bytes. The file readers check
magic, version, declared lengths, nondecreasing elapsed offsets, all records,
and EOF before returning. No partial owned capture escapes on validation
failure, although an arbitrary reader's consumed bytes cannot be rewound by the
API. File opening and finite-reader calls may block; the host owns I/O deadlines
and cancellation.

[`write_datagram_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L244)
and [`write_websocket_session_capture`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L209)
validate count, payload, kind, and timing constraints before writing. They do
not flush, sync, or atomically publish a file. An I/O error can leave a prefix
in an arbitrary writer, so use a temporary artifact and host-managed atomic
publication when partial files must not be visible. Datagram fixtures preserve
packet bytes exactly; WebSocket session fixtures additionally validate each
[`WebSocketSessionEventKind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L23).
They do not record socket addresses, TLS identity, connection direction, or
wall-clock origin.

The shared [`CaptureContainerError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L27)
reports the common framing, version, budget, truncation, timestamp, and trailing
data failures. Facade-specific error types add transport or event validation
context. A syntactically valid fixture does not establish venue authenticity
or prove that the capture contains a complete market-data session.

Capture facades add typed failures around this shared container contract:
[`DatagramCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L31),
[`WebSocketCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L56),
and [`WebSocketSessionCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L34).
Each owned capture exposes record count, emptiness, total payload bytes, limits,
offsets, and borrowed payload iteration. The WebSocket variants additionally
expose message/session event kinds using [`WebSocketCapture::kinds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L206)
and [`WebSocketSessionCapture::kinds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L186).
Retain the capture while using slices from
[`DatagramCapture::datagrams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L229),
[`WebSocketCapture::payloads`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L214),
or [`WebSocketSessionCapture::payloads`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L194).

### Replay decisions and retry behavior

[`StreamReplayBufferError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_replay.rs#L13)
means the next chunk cannot fit in the caller's output slice; the replay cursor
does not consume that chunk on this failure. The stream replay cursor can be
rewound with [`StreamFixtureReplay::rewind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/stream_replay.rs#L80)
and reports remaining chunk/byte counts before reads.

Timed datagram replay returns [`TimedDatagramReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L15)
for delivery/wait/end states and [`TimedDatagramReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L35)
for invalid schedules, regressed elapsed time, or insufficient output capacity.
[`TimedDatagramFixtureReplay::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L134)
binds packet and schedule slices; [`remaining`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L155),
[`next_offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L160),
[`last_elapsed`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L169),
[`rewind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L177), and
[`poll_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L195)
expose the cursor lifecycle. A `Waiting` result has not consumed a packet; retry
with a later nondecreasing elapsed value.

For WebSocket application messages, [`TimedWebSocketReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L41)
distinguishes delivered, waiting, and exhausted states, while
[`WebSocketFixtureReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L63)
describes invalid fixture kinds, time regression, and output capacity. For full
session events, the contracts are
[`WebSocketSessionReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L41)
and [`WebSocketSessionReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L63).
Both replay cursors expose remaining count, next offset, last elapsed time,
rewind, and [`poll_into`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L244);
capacity failure leaves the current event available for retry with a larger
destination. Their source capture and schedule slices must outlive the cursor.

## Deterministic adapter transcript

[`AdapterReplayTranscript`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L57) records bounded counts and FNV-1a fingerprints of caller-observed inputs, normalized outputs, and outcomes. [`record_input`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L93), output observation, and rejection observation fold values into the running summary without retaining payload bytes. Capacity is a maximum observation count; it does not limit the byte size passed to a recording call. [`AdapterReplayTranscriptSummary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L29) reports counts and digests; [`AdapterReplayTranscriptError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L11) reports capacity exhaustion.

The digest is explicitly non-cryptographic. Use it to compare repeatable local adapter runs, not to authenticate evidence. For an artifact requiring provenance, preserve raw fixtures and cryptographic integrity separately. See [Raw provider capture](raw-provider-capture.md), [sequence and snapshot recovery](sequence-and-snapshot-recovery.md), and [Provider adapter profiles](provider-adapter-profiles.md).

[`record_output`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L111)
and [`record_rejection`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L130)
fold caller-observed normalized output and rejection outcomes into the transcript.
They retain only bounded counts and digests, not the payload or rejection text;
capture the original bytes separately when later forensic inspection is required.

### Capture format identifiers and fixture bounds

Datagram capture files begin with [`DATAGRAM_CAPTURE_MAGIC`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L24) and carry [`DATAGRAM_CAPTURE_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L26). WebSocket session captures expose [`WEBSOCKET_SESSION_CAPTURE_VERSION`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L29). The WebSocket fixture parser caps control frames with [`WEBSOCKET_FIXTURE_MAX_CONTROL_PAYLOAD_LEN`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L17); this bound is for fixture validation and does not replace live transport frame limits.

## Field semantics

The following field contracts complement the type and workflow descriptions above. Each field name links directly to its declaration.

### [`AdapterReplayTranscriptSummary`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L29)

| Field | Meaning |
| --- | --- |
| [`profile_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L31) | Exact profile identifier supplied when the recorder was created. |
| [`observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L35) | Number of all observations recorded in order. |
| [`scenario_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L33) | Scenario identifier supplied when the recorder was created. |
| [`input_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L37) | Number of input payload observations. |
| [`output_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L39) | Number of normalized output observations. |
| [`rejection_records`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L41) | Number of rejected or recovery-failure observations. |
| [`input_digest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L43) | Fingerprint of the input sequence and payload bytes. |
| [`output_digest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L45) | Fingerprint of the output sequence, kind, and caller-provided fields. |
| [`outcome_digest`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L47) | Fingerprint of accepted and rejected outcome ordering. |

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`WebSocketCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L56)

| Variant field | Meaning |
| --- | --- |
| [`UnknownKind.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L64) | Zero-based record index. |
| [`UnknownKind.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_capture.rs#L66) | Rejected byte stored in the record header. |

### [`DatagramCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L31)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedVersion.version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L41) | Version found in the file header. |
| [`Truncated.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L46) | Fixed description of the incomplete field. |
| [`Truncated.record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L48) | Zero-based record index, or `None` for the file header. |
| [`InvalidNanoseconds.record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L57) | Zero-based record index. |
| [`InvalidNanoseconds.nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L59) | Rejected nanosecond component. |
| [`ReversedOffset.record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/datagram_capture.rs#L64) | Zero-based index of the first reversed record. |

### [`TimedDatagramReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L15)

| Variant field | Meaning |
| --- | --- |
| [`Waiting.next_offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L19) | Scheduled offset from the host's replay origin. |
| [`Delivered.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L24) | Number of bytes copied, possibly zero. |
| [`Delivered.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L26) | Packet's original scheduled offset, even if polled late. |

### [`TimedDatagramReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L35)

| Variant field | Meaning |
| --- | --- |
| [`ScheduleLength.datagrams`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L39) | Number of datagrams in the validated batch. |
| [`ScheduleLength.offsets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L41) | Number of supplied offsets. |
| [`ReversedSchedule.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L46) | Index of the first offset earlier than its predecessor. |
| [`ClockRegression.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L51) | Last successful elapsed-time sample. |
| [`ClockRegression.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_datagram_replay.rs#L53) | Rejected earlier sample. |

### [`TimedWebSocketReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L41)

| Variant field | Meaning |
| --- | --- |
| [`Waiting.next_offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L45) | Next message's offset relative to the host's replay origin. |
| [`Delivered.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L50) | Copied payload bytes; the destination's remaining tail is unchanged. |
| [`Delivered.kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L52) | Application message type retained independently of its payload. |
| [`Delivered.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L54) | Original scheduled offset, retained when delivery is late. |

### [`WebSocketFixtureReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L63)

| Variant field | Meaning |
| --- | --- |
| [`KindsLength.messages`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L67) | Count of budget-validated payloads. |
| [`KindsLength.kinds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L69) | Count of supplied type tags. |
| [`InvalidText.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L74) | Zero-based index of the first invalid text message. |
| [`InvalidText.error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L76) | UTF-8 failure location and invalid sequence length. |
| [`ControlPayloadTooLarge.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L81) | Zero-based index of the rejected control message. |
| [`ControlPayloadTooLarge.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L83) | Supplied payload bytes. |
| [`ControlPayloadTooLarge.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L85) | Maximum allowed control payload bytes. |
| [`InvalidClose.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L90) | Zero-based index of the rejected Close message. |
| [`InvalidClose.error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_replay.rs#L92) | Structural Close payload validation failure. |

### [`WebSocketSessionReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L41)

| Variant field | Meaning |
| --- | --- |
| [`Waiting.next_offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L45) | Next event's elapsed offset from the host's replay origin. |
| [`Delivered.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L50) | Payload bytes copied; the unused destination tail is unchanged. |
| [`Delivered.kind`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L52) | Message or lifecycle observation retained independently of payload bytes. |
| [`Delivered.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L54) | Recorded offset, retained during late delivery. |

### [`WebSocketSessionReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L63)

| Variant field | Meaning |
| --- | --- |
| [`KindsLength.events`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L67) | Number of validated event payloads. |
| [`KindsLength.kinds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L69) | Number of supplied event kinds. |
| [`ConnectedPayload.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L74) | Zero-based event index. |
| [`ConnectedPayload.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L76) | Rejected payload bytes. |
| [`InvalidDiagnostic.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L81) | Zero-based event index. |
| [`InvalidDiagnostic.error`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_replay.rs#L83) | UTF-8 validation failure. |

### [`CaptureContainerError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L27)

| Variant field | Meaning |
| --- | --- |
| [`UnsupportedVersion.version`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L37) | Version found in the file header. |
| [`Truncated.field`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L42) | Fixed description of the incomplete field. |
| [`Truncated.record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L44) | Zero-based record index, or `None` for the file header. |
| [`InvalidNanoseconds.record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L53) | Zero-based record index. |
| [`InvalidNanoseconds.nanoseconds`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L55) | Rejected nanosecond component. |
| [`ReversedOffset.record`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/capture_container.rs#L60) | Zero-based index of the first reversed record. |

### [`WebSocketSessionCaptureError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L34)

| Variant field | Meaning |
| --- | --- |
| [`UnknownKind.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L42) | Zero-based record index. |
| [`UnknownKind.tag`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/websocket_session_capture.rs#L44) | Rejected byte stored in the record header. |

### [`TimedStreamReplayDecision`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L15)

| Variant field | Meaning |
| --- | --- |
| [`Waiting.next_offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L19) | Next chunk's offset from the host's replay origin. |
| [`Delivered.length`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L24) | Bytes copied; zero consumes a recorded empty chunk. |
| [`Delivered.offset`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L26) | Original chunk offset, retained across partial and late reads. |

### [`TimedStreamReplayError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L35)

| Variant field | Meaning |
| --- | --- |
| [`ScheduleLength.chunks`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L39) | Number of budget-validated chunks. |
| [`ScheduleLength.offsets`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L41) | Number of supplied offsets. |
| [`ReversedSchedule.index`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L46) | Index of the first offset earlier than its predecessor. |
| [`ClockRegression.previous`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L51) | Last successfully accepted elapsed sample. |
| [`ClockRegression.received`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/timed_stream_replay.rs#L53) | Rejected earlier elapsed sample. |

### [`AdapterReplayTranscriptError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L11)

| Variant field | Meaning |
| --- | --- |
| [`CapacityExceeded.capacity`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L16) | Maximum number of input, output, and rejection observations. |
| [`CapacityExceeded.observations`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/capture/replay_transcript.rs#L18) | Number of observations already recorded. |

## See also

- [Normalized event codec](normalized-event-codec.md)
- [MoldUDP64 and SoupBinTCP](moldupd64-and-soupbintcp.md)
- [Socket transports](socket-transports.md)
- [Command-line and reference-generation tools](tools-and-cli.md)
