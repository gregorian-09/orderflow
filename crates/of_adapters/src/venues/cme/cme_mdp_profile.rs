//! Exact CME MDP 3.0 channel and SBE book-profile validation.
//!
//! CME publishes one core SBE schema for its Globex market-data channels, but
//! the channel guide assigns products to individual channels and the schema
//! can evolve. This module binds the currently documented CME MDP Premium
//! channel 310 book profile to schema identifier 1, schema version 13, and
//! the two documented MBP/MBOFD incremental-refresh templates. It validates
//! wire identity before a caller passes a message to book or recovery state.
//!
//! The profile is intentionally not a socket, multicast, or complete schema
//! decoder. The host owns transport setup and supplies the minimum fixed block
//! length obtained from the exact CME `templates.xml` used by its deployment.
//! Keeping that value explicit prevents a stale compile-time assumption from
//! silently accepting a changed schema while retaining a zero-allocation hot
//! path.

use std::error::Error;
use std::fmt;

use crate::{BinaryByteOrder, SbeDecodeError, SbeMessage, SbeMessageHeader};

/// CME MDP Premium channel carrying CME Globex E-mini S&P 500 futures.
pub const CME_MDP_CHANNEL_310: u16 = 310;

/// Core Globex SBE schema identifier used by the CME MDP profile.
pub const CME_MDP_CORE_SCHEMA_ID: u16 = 1;

/// Core Globex SBE schema version documented for channel 310.
pub const CME_MDP_CHANNEL_310_SCHEMA_VERSION: u16 = 13;

/// CME template for combined MBOFD and MBP incremental book updates.
pub const CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID: u16 = 46;

/// CME template for MBOFD-only incremental book updates.
pub const CME_MDP_MBOFD_ONLY_TEMPLATE_ID: u16 = 47;

/// Book template recognized by [`CmeMdpChannel310BookProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpBookTemplate {
    /// Template 46, which can carry combined MBP and MBOFD updates.
    MboMbpCombined,
    /// Template 47, which carries MBOFD-only updates.
    MboFullDepth,
}

impl CmeMdpBookTemplate {
    /// Converts a CME SBE template identifier into a supported book template.
    pub const fn from_template_id(template_id: u16) -> Option<Self> {
        match template_id {
            CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID => Some(Self::MboMbpCombined),
            CME_MDP_MBOFD_ONLY_TEMPLATE_ID => Some(Self::MboFullDepth),
            _ => None,
        }
    }

    /// Returns the CME SBE template identifier for this book template.
    pub const fn template_id(self) -> u16 {
        match self {
            Self::MboMbpCombined => CME_MDP_MBOFD_MBP_COMBINED_TEMPLATE_ID,
            Self::MboFullDepth => CME_MDP_MBOFD_ONLY_TEMPLATE_ID,
        }
    }
}

/// Failure returned when a message does not belong to the exact channel-310
/// book profile or violates its supplied structural bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CmeMdpProfileError {
    /// The SBE schema identifier differs from the channel profile.
    SchemaIdMismatch {
        /// Identifier required by the profile.
        expected: u16,
        /// Identifier carried by the message.
        actual: u16,
    },
    /// The SBE schema version differs from the channel profile.
    SchemaVersionMismatch {
        /// Version required by the profile.
        expected: u16,
        /// Version carried by the message.
        actual: u16,
    },
    /// The message template is not one of the book templates covered here.
    UnsupportedTemplate {
        /// Template identifier carried by the message.
        template_id: u16,
    },
    /// The fixed block-length minimum supplied from the deployment schema is
    /// zero and therefore cannot protect any field boundary.
    ZeroMinimumBlockLength,
    /// The message's fixed block is shorter than the selected schema requires.
    BlockLengthBelowMinimum {
        /// Template whose root block was checked.
        template_id: u16,
        /// Length carried by the SBE header.
        declared: u16,
        /// Minimum from the deployment's exact schema.
        minimum: u16,
    },
    /// The message body ends before the fixed block declared by its header.
    BlockLengthExceedsBody {
        /// Template whose root block was checked.
        template_id: u16,
        /// Length carried by the SBE header.
        declared: usize,
        /// Bytes available after the SBE header.
        available: usize,
    },
    /// The shared SBE decoder rejected the supplied frame.
    Sbe(SbeDecodeError),
}

impl fmt::Display for CmeMdpProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SchemaIdMismatch { expected, actual } => write!(
                formatter,
                "CME MDP schema identifier mismatch: expected {expected}, received {actual}"
            ),
            Self::SchemaVersionMismatch { expected, actual } => write!(
                formatter,
                "CME MDP schema version mismatch: expected {expected}, received {actual}"
            ),
            Self::UnsupportedTemplate { template_id } => {
                write!(formatter, "CME MDP book template {template_id} is unsupported")
            }
            Self::ZeroMinimumBlockLength => {
                formatter.write_str("CME MDP minimum block length must be positive")
            }
            Self::BlockLengthBelowMinimum {
                template_id,
                declared,
                minimum,
            } => write!(
                formatter,
                "CME MDP template {template_id} block length {declared} is below minimum {minimum}"
            ),
            Self::BlockLengthExceedsBody {
                template_id,
                declared,
                available,
            } => write!(
                formatter,
                "CME MDP template {template_id} block length {declared} exceeds {available} body bytes"
            ),
            Self::Sbe(error) => write!(formatter, "CME MDP SBE validation failed: {error}"),
        }
    }
}

impl Error for CmeMdpProfileError {}

impl From<SbeDecodeError> for CmeMdpProfileError {
    fn from(value: SbeDecodeError) -> Self {
        Self::Sbe(value)
    }
}

/// Stateless validator for the currently documented CME channel-310 book
/// profile.
///
/// The value is zero-sized and can be copied into a feed handler without
/// allocation or synchronization. It validates the message header and fixed
/// root block before the caller applies any instrument sequence or book state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CmeMdpChannel310BookProfile;

impl CmeMdpChannel310BookProfile {
    /// Creates the channel-310 book-profile validator.
    pub const fn new() -> Self {
        Self
    }

    /// Returns the CME MDP channel selected by this profile.
    pub const fn channel_id(self) -> u16 {
        CME_MDP_CHANNEL_310
    }

    /// Returns the SBE schema identifier selected by this profile.
    pub const fn schema_id(self) -> u16 {
        CME_MDP_CORE_SCHEMA_ID
    }

    /// Returns the SBE schema version selected by this profile.
    pub const fn schema_version(self) -> u16 {
        CME_MDP_CHANNEL_310_SCHEMA_VERSION
    }

    /// Returns the little-endian byte order required by the CME profile.
    pub const fn byte_order(self) -> BinaryByteOrder {
        BinaryByteOrder::LittleEndian
    }

    /// Classifies a supported template identifier without parsing its body.
    pub const fn template(self, template_id: u16) -> Option<CmeMdpBookTemplate> {
        CmeMdpBookTemplate::from_template_id(template_id)
    }

    /// Validates an SBE header against this profile and a schema-provided
    /// minimum root block length.
    ///
    /// The minimum is supplied by the deployment's exact CME `templates.xml`.
    /// CME permits appended schema extensions to increase block lengths while
    /// retaining a template identifier, so the profile validates a minimum
    /// rather than hard-coding a stale length into the transport boundary.
    pub fn validate_header(
        self,
        header: SbeMessageHeader,
        minimum_block_length: u16,
    ) -> Result<CmeMdpBookTemplate, CmeMdpProfileError> {
        if minimum_block_length == 0 {
            return Err(CmeMdpProfileError::ZeroMinimumBlockLength);
        }
        if header.schema_id() != self.schema_id() {
            return Err(CmeMdpProfileError::SchemaIdMismatch {
                expected: self.schema_id(),
                actual: header.schema_id(),
            });
        }
        if header.version() != self.schema_version() {
            return Err(CmeMdpProfileError::SchemaVersionMismatch {
                expected: self.schema_version(),
                actual: header.version(),
            });
        }
        let template =
            self.template(header.template_id())
                .ok_or(CmeMdpProfileError::UnsupportedTemplate {
                    template_id: header.template_id(),
                })?;
        if header.block_length() < minimum_block_length {
            return Err(CmeMdpProfileError::BlockLengthBelowMinimum {
                template_id: header.template_id(),
                declared: header.block_length(),
                minimum: minimum_block_length,
            });
        }
        Ok(template)
    }

    /// Validates a borrowed SBE message before profile state is mutated.
    pub fn validate_message(
        self,
        message: SbeMessage<'_>,
        minimum_block_length: u16,
    ) -> Result<CmeMdpBookTemplate, CmeMdpProfileError> {
        let template = self.validate_header(message.header(), minimum_block_length)?;
        if let Err(error) = message.fixed_body() {
            return match error {
                SbeDecodeError::BlockLengthExceedsBody {
                    declared,
                    available,
                } => Err(CmeMdpProfileError::BlockLengthExceedsBody {
                    template_id: message.header().template_id(),
                    declared,
                    available,
                }),
                other => Err(other.into()),
            };
        }
        Ok(template)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMUM_BLOCK_LENGTH: u16 = 4;

    fn profile() -> CmeMdpChannel310BookProfile {
        CmeMdpChannel310BookProfile::new()
    }

    fn header(template_id: u16, block_length: u16, version: u16) -> SbeMessageHeader {
        SbeMessageHeader::new(block_length, template_id, CME_MDP_CORE_SCHEMA_ID, version)
    }

    #[test]
    fn exposes_pinned_channel_and_schema_contract() {
        let profile = profile();
        assert_eq!(profile.channel_id(), 310);
        assert_eq!(profile.schema_id(), 1);
        assert_eq!(profile.schema_version(), 13);
        assert_eq!(profile.byte_order(), BinaryByteOrder::LittleEndian);
        assert_eq!(
            profile.template(46),
            Some(CmeMdpBookTemplate::MboMbpCombined)
        );
        assert_eq!(profile.template(47), Some(CmeMdpBookTemplate::MboFullDepth));
        assert_eq!(profile.template(99), None);
    }

    #[test]
    fn validates_supported_template_and_minimum_block_length() {
        assert_eq!(
            profile()
                .validate_header(header(46, MINIMUM_BLOCK_LENGTH, 13), MINIMUM_BLOCK_LENGTH)
                .unwrap(),
            CmeMdpBookTemplate::MboMbpCombined
        );
        assert_eq!(
            profile()
                .validate_header(header(47, 8, 13), MINIMUM_BLOCK_LENGTH)
                .unwrap(),
            CmeMdpBookTemplate::MboFullDepth
        );
    }

    #[test]
    fn rejects_wrong_schema_version_identity_template_and_minimum() {
        assert!(matches!(
            profile().validate_header(header(46, 4, 12), 4),
            Err(CmeMdpProfileError::SchemaVersionMismatch {
                expected: 13,
                actual: 12
            })
        ));
        assert!(matches!(
            profile().validate_header(SbeMessageHeader::new(4, 46, 2, 13), 4),
            Err(CmeMdpProfileError::SchemaIdMismatch {
                expected: 1,
                actual: 2
            })
        ));
        assert!(matches!(
            profile().validate_header(header(48, 4, 13), 4),
            Err(CmeMdpProfileError::UnsupportedTemplate { template_id: 48 })
        ));
        assert!(matches!(
            profile().validate_header(header(46, 3, 13), 4),
            Err(CmeMdpProfileError::BlockLengthBelowMinimum {
                template_id: 46,
                declared: 3,
                minimum: 4
            })
        ));
        assert!(matches!(
            profile().validate_header(header(46, 4, 13), 0),
            Err(CmeMdpProfileError::ZeroMinimumBlockLength)
        ));
    }

    #[test]
    fn validates_body_bound_before_book_state_can_change() {
        let frame = [4, 0, 46, 0, 1, 0, 13, 0, 1, 2, 3, 4];
        let message = SbeMessage::decode(&frame, BinaryByteOrder::LittleEndian).unwrap();
        assert_eq!(
            profile().validate_message(message, 4).unwrap(),
            CmeMdpBookTemplate::MboMbpCombined
        );

        let truncated = [8, 0, 46, 0, 1, 0, 13, 0, 1, 2, 3, 4];
        let message = SbeMessage::decode(&truncated, BinaryByteOrder::LittleEndian).unwrap();
        assert!(matches!(
            profile().validate_message(message, 4),
            Err(CmeMdpProfileError::BlockLengthExceedsBody {
                template_id: 46,
                declared: 8,
                available: 4
            })
        ));
    }
}
