//! Bounded message-length and unknown-message policy for binary profiles.
//!
//! Key declarations and helpers are `UnknownMessagePolicy`, `MessageLengthRule`,
//! `MessagePolicyError`, `MessageView`, `MessageDisposition`, plus related private support code.
//! The file is grouped under `crates/of_adapters/src/protocols` beside `binary`, `datagram`; the
//! enclosing directory separates this responsibility from adjacent module concerns.

use std::error::Error;
use std::fmt;

/// Policy applied when a decoded message identifier has no registered rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownMessagePolicy {
    /// Reject the message and let the session/recovery layer decide what to do.
    Reject,
    /// Ignore the message after validating the enclosing frame boundary.
    Skip,
    /// Return the message as a borrowed opaque view for diagnostics or replay.
    Preserve,
}

/// Inclusive payload-length bounds for one message identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageLengthRule {
    id: u32,
    min_payload_len: usize,
    max_payload_len: usize,
}

impl MessageLengthRule {
    /// Creates a rule for `id` with inclusive payload bounds.
    pub const fn new(
        id: u32,
        min_payload_len: usize,
        max_payload_len: usize,
    ) -> Result<Self, MessagePolicyError> {
        if min_payload_len > max_payload_len {
            return Err(MessagePolicyError::InvalidRule {
                id,
                min_payload_len,
                max_payload_len,
            });
        }
        Ok(Self {
            id,
            min_payload_len,
            max_payload_len,
        })
    }

    /// Returns the message identifier governed by this rule.
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Returns the minimum accepted payload length.
    pub const fn min_payload_len(&self) -> usize {
        self.min_payload_len
    }

    /// Returns the maximum accepted payload length.
    pub const fn max_payload_len(&self) -> usize {
        self.max_payload_len
    }
}

/// Error returned when a message policy or message payload violates its contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MessagePolicyError {
    /// The minimum bound is greater than the maximum bound.
    InvalidRule {
        /// Message identifier with the invalid rule.
        id: u32,
        /// Supplied minimum payload length.
        min_payload_len: usize,
        /// Supplied maximum payload length.
        max_payload_len: usize,
    },
    /// Two rules use the same message identifier.
    DuplicateRule {
        /// Duplicated message identifier.
        id: u32,
    },
    /// A known message is shorter than its minimum bound.
    PayloadTooShort {
        /// Message identifier.
        id: u32,
        /// Actual payload length.
        actual: usize,
        /// Required minimum length.
        min: usize,
    },
    /// A known message is longer than its maximum bound.
    PayloadTooLong {
        /// Message identifier.
        id: u32,
        /// Actual payload length.
        actual: usize,
        /// Allowed maximum length.
        max: usize,
    },
    /// An unknown message was rejected by policy.
    UnknownMessage {
        /// Unregistered message identifier.
        id: u32,
    },
}

impl fmt::Display for MessagePolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule {
                id,
                min_payload_len,
                max_payload_len,
            } => write!(
                f,
                "message rule {id} has minimum {min_payload_len} above maximum {max_payload_len}"
            ),
            Self::DuplicateRule { id } => write!(f, "message policy repeats identifier {id}"),
            Self::PayloadTooShort { id, actual, min } => write!(
                f,
                "message {id} payload has {actual} bytes, minimum is {min}"
            ),
            Self::PayloadTooLong { id, actual, max } => write!(
                f,
                "message {id} payload has {actual} bytes, maximum is {max}"
            ),
            Self::UnknownMessage { id } => write!(f, "message identifier {id} is not registered"),
        }
    }
}

impl Error for MessagePolicyError {}

/// Borrowed view of a decoded message payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageView<'a> {
    id: u32,
    payload: &'a [u8],
}

impl<'a> MessageView<'a> {
    /// Creates a borrowed message view after the enclosing profile validates its identifier.
    pub const fn new(id: u32, payload: &'a [u8]) -> Self {
        Self { id, payload }
    }

    /// Returns the decoded message identifier.
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Returns the borrowed message payload.
    pub const fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// Returns the payload length in bytes.
    pub const fn len(&self) -> usize {
        self.payload.len()
    }

    /// Returns whether the message payload is empty.
    pub const fn is_empty(&self) -> bool {
        self.payload.is_empty()
    }
}

/// Result of applying an unknown-message policy to one decoded identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MessageDisposition<'a> {
    /// The identifier has a registered length rule and the payload is valid.
    Known(MessageView<'a>),
    /// The identifier was unknown and policy explicitly discarded it.
    UnknownSkipped {
        /// Unregistered message identifier.
        id: u32,
    },
    /// The identifier was unknown and policy retained an opaque borrowed view.
    UnknownPreserved(MessageView<'a>),
}

impl<'a> MessageDisposition<'a> {
    /// Returns the borrowed view when the message is known or preserved.
    pub const fn view(self) -> Option<MessageView<'a>> {
        match self {
            Self::Known(view) | Self::UnknownPreserved(view) => Some(view),
            Self::UnknownSkipped { .. } => None,
        }
    }

    /// Returns whether the identifier was registered in the policy.
    pub const fn is_known(self) -> bool {
        matches!(self, Self::Known(_))
    }
}

/// Borrowed policy table for message lengths and unknown identifiers.
///
/// The policy stores a caller-owned rule slice. Construction validates rule
/// ordering constraints without allocating; classification performs a bounded
/// linear lookup appropriate for the small message tables normally used by one
/// protocol profile. A profile with a larger schema can build its own indexed
/// lookup and pass the resulting rule to the same length checks.
#[derive(Debug, Clone, Copy)]
pub struct MessagePolicy<'a> {
    rules: &'a [MessageLengthRule],
    unknown: UnknownMessagePolicy,
}

impl<'a> MessagePolicy<'a> {
    /// Creates a policy and rejects duplicate message identifiers.
    pub fn new(
        rules: &'a [MessageLengthRule],
        unknown: UnknownMessagePolicy,
    ) -> Result<Self, MessagePolicyError> {
        for (index, rule) in rules.iter().enumerate() {
            for other in rules.iter().skip(index + 1) {
                if rule.id == other.id {
                    return Err(MessagePolicyError::DuplicateRule { id: rule.id });
                }
            }
        }
        Ok(Self { rules, unknown })
    }

    /// Returns the configured unknown-message behavior.
    pub const fn unknown_policy(&self) -> UnknownMessagePolicy {
        self.unknown
    }

    /// Returns the number of registered message rules.
    pub const fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Classifies one decoded identifier and validates its borrowed payload length.
    pub fn classify<'payload>(
        &self,
        id: u32,
        payload: &'payload [u8],
    ) -> Result<MessageDisposition<'payload>, MessagePolicyError> {
        if let Some(rule) = self.rules.iter().find(|rule| rule.id == id) {
            if payload.len() < rule.min_payload_len {
                return Err(MessagePolicyError::PayloadTooShort {
                    id,
                    actual: payload.len(),
                    min: rule.min_payload_len,
                });
            }
            if payload.len() > rule.max_payload_len {
                return Err(MessagePolicyError::PayloadTooLong {
                    id,
                    actual: payload.len(),
                    max: rule.max_payload_len,
                });
            }
            return Ok(MessageDisposition::Known(MessageView::new(id, payload)));
        }

        match self.unknown {
            UnknownMessagePolicy::Reject => Err(MessagePolicyError::UnknownMessage { id }),
            UnknownMessagePolicy::Skip => Ok(MessageDisposition::UnknownSkipped { id }),
            UnknownMessagePolicy::Preserve => Ok(MessageDisposition::UnknownPreserved(
                MessageView::new(id, payload),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy<'a>(
        unknown: UnknownMessagePolicy,
        rules: &'a [MessageLengthRule],
    ) -> MessagePolicy<'a> {
        MessagePolicy::new(rules, unknown).unwrap()
    }

    #[test]
    fn validates_known_message_lengths_without_copying_payloads() {
        let rules = [MessageLengthRule::new(7, 2, 4).unwrap()];
        let policy = policy(UnknownMessagePolicy::Reject, &rules);
        let payload = [1_u8, 2, 3];
        let disposition = policy.classify(7, &payload).unwrap();
        assert!(disposition.is_known());
        assert_eq!(disposition.view().unwrap().payload(), &payload);
        assert_eq!(disposition.view().unwrap().len(), 3);
    }

    #[test]
    fn rejects_short_long_and_unknown_messages_when_configured_to_fail_closed() {
        let rules = [MessageLengthRule::new(7, 2, 4).unwrap()];
        let policy = policy(UnknownMessagePolicy::Reject, &rules);
        assert!(matches!(
            policy.classify(7, &[1]),
            Err(MessagePolicyError::PayloadTooShort {
                id: 7,
                actual: 1,
                min: 2
            })
        ));
        assert!(matches!(
            policy.classify(7, &[1, 2, 3, 4, 5]),
            Err(MessagePolicyError::PayloadTooLong {
                id: 7,
                actual: 5,
                max: 4
            })
        ));
        assert_eq!(
            policy.classify(8, &[]),
            Err(MessagePolicyError::UnknownMessage { id: 8 })
        );
    }

    #[test]
    fn skip_and_preserve_policies_are_distinct() {
        let rules = [MessageLengthRule::new(7, 0, 0).unwrap()];
        let skipped = policy(UnknownMessagePolicy::Skip, &rules)
            .classify(8, &[1, 2])
            .unwrap();
        assert_eq!(skipped, MessageDisposition::UnknownSkipped { id: 8 });
        assert!(skipped.view().is_none());

        let payload = [1_u8, 2];
        let preserved = policy(UnknownMessagePolicy::Preserve, &rules)
            .classify(8, &payload)
            .unwrap();
        assert_eq!(preserved.view().unwrap().payload(), &payload);
        assert!(!preserved.is_known());
    }

    #[test]
    fn rejects_duplicate_rules_and_inverted_bounds() {
        assert!(matches!(
            MessageLengthRule::new(7, 4, 3),
            Err(MessagePolicyError::InvalidRule {
                id: 7,
                min_payload_len: 4,
                max_payload_len: 3
            })
        ));
        let rules = [
            MessageLengthRule::new(7, 0, 1).unwrap(),
            MessageLengthRule::new(7, 2, 3).unwrap(),
        ];
        assert!(matches!(
            MessagePolicy::new(&rules, UnknownMessagePolicy::Reject),
            Err(MessagePolicyError::DuplicateRule { id: 7 })
        ));
    }
}
