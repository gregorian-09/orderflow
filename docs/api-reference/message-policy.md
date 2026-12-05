# Binary Message Length and Unknown-ID Policy

[`MessagePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L209)
is a small borrowed table for validating decoded message identifiers and
payload lengths. It is useful after a transport codec has already identified
one message boundary. It does not parse the transport frame, decode message
fields, or mutate provider/session state. A protocol profile must explicitly
use the policy; storing an [`UnknownMessagePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L13)
in a profile descriptor does not apply it automatically.

## Length rules

[`MessageLengthRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L24)
sets inclusive minimum and maximum payload lengths for one `u32` message ID.
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L32)
rejects a minimum larger than the maximum with
[`MessagePolicyError::InvalidRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L72).
Use [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L52),
[`min_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L57),
and [`max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L62)
to inspect the rule. Its fields are private, so constructed values always
satisfy `min_payload_len <= max_payload_len`.

A zero-to-zero rule accepts only an empty payload. Bounds are byte counts for
the payload after the identifier and any enclosing transport or frame fields.
The rule does not validate payload contents or semantic field values.

## Unknown identifier behavior

[`UnknownMessagePolicy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L13)
selects how `MessagePolicy::classify` handles an ID without a rule:

- [`Reject`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L15)
  returns [`MessagePolicyError::UnknownMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L104).
- [`Skip`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L17)
  returns [`MessageDisposition::UnknownSkipped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L178)
  with the ID and no view of its payload.
- [`Preserve`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L19)
  returns [`MessageDisposition::UnknownPreserved`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L183)
  with an opaque borrowed view.

All three policies are applied only after the caller has established the
message boundary. `Skip` does not mean that malformed framing may be ignored;
it means that an unknown but bounded payload can be discarded at this layer.
`Preserve` is suitable for diagnostics or a caller-owned replay path, but this
API does not persist the payload.

## Construct and classify

[`MessagePolicy::new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L216)
borrows a caller-owned slice of rules and rejects duplicate IDs with
[`DuplicateRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L81).
The rule slice must outlive the policy. Construction allocates nothing and
performs a pairwise duplicate check, so the check is quadratic in the number
of rules. Classification then performs a linear scan; this is intended for
small per-profile tables. Larger schemas can use their own indexed lookup and
apply the same length validation at the selected rule.

[`unknown_policy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L231)
returns the configured unknown-ID behavior and
[`rule_count`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L236)
returns the number of entries. [`classify`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L241)
takes one already-decoded identifier and a borrowed payload. A known payload
is accepted when its byte length is between the rule bounds, inclusive. A
short or long known payload returns
[`PayloadTooShort`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L86)
or [`PayloadTooLong`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L95).
On unknown IDs it follows the selected policy. It does not copy the payload or
change the rule table.

## Results and borrowed views

[`MessageDisposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L174)
is non-exhaustive and represents [`Known`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L176),
[`UnknownSkipped`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L178),
or [`UnknownPreserved`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L183).
[`view`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L188)
returns a view for known or preserved payloads, and `None` for a skipped ID.
[`is_known`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L196)
is true only for `Known`; preserving an unknown payload does not make its ID
known.

[`MessageView`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L139)
contains the decoded [`id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L151)
and borrowed [`payload`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L156).
[`new`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L146)
constructs a view but does not validate the identifier or payload; the policy
uses it only after its own checks. [`len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L161)
and [`is_empty`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L166)
describe the payload bytes. The view cannot outlive the input slice.

[`MessagePolicyError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L70)
is non-exhaustive and covers invalid rules, duplicate IDs, known payloads
outside their bounds, and rejected unknown IDs. Its variants include
[`InvalidRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L72),
[`DuplicateRule`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L81),
[`PayloadTooShort`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L86),
[`PayloadTooLong`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L95),
and [`UnknownMessage`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L104).
Errors identify the relevant ID, actual length, and required bound so callers
can log a precise protocol failure without parsing display strings.

## Copyable policy workflow

```rust
use of_adapters::{
    MessageDisposition, MessageLengthRule, MessagePolicy, UnknownMessagePolicy,
};

fn validate_message(id: u32, payload: &[u8]) -> Result<bool, of_adapters::MessagePolicyError> {
    let rules = [MessageLengthRule::new(7, 2, 4)?];
    let policy = MessagePolicy::new(&rules, UnknownMessagePolicy::Preserve)?;
    match policy.classify(id, payload)? {
        MessageDisposition::Known(view) => Ok(view.len() >= 2),
        MessageDisposition::UnknownPreserved(view) => {
            // The host may log or retain this borrowed payload for later inspection.
            let _opaque_bytes = view.payload();
            Ok(false)
        }
        MessageDisposition::UnknownSkipped { .. } => Ok(false),
    }
}
```

The boolean in this example is application policy for whether to process a
message. The library's `Known` result means only that the identifier was
registered and the payload length passed its configured bound.

## Enum variant field semantics

Each named field is available when its containing enum variant is matched. The links target the individual field declarations.

### [`MessagePolicyError`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L70)

| Variant field | Meaning |
| --- | --- |
| [`InvalidRule.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L74) | Message identifier with the invalid rule. |
| [`InvalidRule.min_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L76) | Supplied minimum payload length. |
| [`InvalidRule.max_payload_len`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L78) | Supplied maximum payload length. |
| [`DuplicateRule.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L83) | Duplicated message identifier. |
| [`PayloadTooShort.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L88) | Message identifier. |
| [`PayloadTooShort.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L90) | Actual payload length. |
| [`PayloadTooShort.min`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L92) | Required minimum length. |
| [`PayloadTooLong.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L97) | Message identifier. |
| [`PayloadTooLong.actual`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L99) | Actual payload length. |
| [`PayloadTooLong.max`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L101) | Allowed maximum length. |
| [`UnknownMessage.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L106) | Unregistered message identifier. |

### [`MessageDisposition`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L174)

| Variant field | Meaning |
| --- | --- |
| [`UnknownSkipped.id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_adapters/src/protocols/message_policy.rs#L180) | Unregistered message identifier. |

## See also

- [Exact Adapter Wire Profiles](adapter-wire-profiles.md)
- [Binary Decoding and Stream Framing](binary-framing.md)
- [SBE Message and Group Decoding](sbe-decoding.md)
