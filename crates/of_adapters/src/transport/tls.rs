//! Configuration for verified TLS connections used by stream transports.
//!
//! The configuration captures peer verification and client identity material without exposing
//! certificate or key bytes through `Debug`. It is consumed by
//! [`StreamTransport`](super::StreamTransport) during connection setup; this module does not open
//! sockets or manage transport lifecycle itself.

use super::{TransportError, TransportErrorKind};
use std::{fmt, net::IpAddr};

/// Verified client TLS settings. Debug never exposes certificate or identity bytes.
///
/// System trust and hostname verification remain enabled. Extra roots extend trust;
/// callers cannot disable verification. TLS 1.2 is the minimum protocol version.
pub struct TransportTlsConfig {
    pub(super) server_name: String,
    roots: usize,
    identity_present: bool,
    #[cfg(feature = "transport-tls")]
    pub(super) connector: native_tls::TlsConnectorBuilder,
}

impl fmt::Debug for TransportTlsConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransportTlsConfig")
            .field("server_name", &self.server_name)
            .field("additional_root_count", &self.roots)
            .field("identity_present", &self.identity_present)
            .finish()
    }
}

impl TransportTlsConfig {
    /// Validates a DNS hostname or IP address, separate from the resolved peer.
    ///
    /// # Errors
    /// Rejects empty, oversized, non-ASCII, malformed or URL-like server names.
    /// Construction is available without TLS; connecting then fails explicitly.
    pub fn new(server_name: &str) -> Result<Self, TransportError> {
        let dns = server_name.len() <= 253
            && server_name.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && label
                        .as_bytes()
                        .first()
                        .is_some_and(u8::is_ascii_alphanumeric)
                    && label
                        .as_bytes()
                        .last()
                        .is_some_and(u8::is_ascii_alphanumeric)
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            });
        if server_name.parse::<IpAddr>().is_err() && !dns {
            return Err(TransportError::new(TransportErrorKind::InvalidInput));
        }
        #[cfg(feature = "transport-tls")]
        let connector = {
            let mut connector = native_tls::TlsConnector::builder();
            connector.min_protocol_version(Some(native_tls::Protocol::Tlsv12));
            connector
        };
        Ok(Self {
            server_name: server_name.to_owned(),
            roots: 0,
            identity_present: false,
            #[cfg(feature = "transport-tls")]
            connector,
        })
    }

    /// Adds one PEM trust certificate, capped at 64 KiB and 16 additional roots.
    ///
    /// # Errors
    /// Rejects excessive/invalid material or disabled TLS before changing settings.
    pub fn add_root_pem(&mut self, pem: &[u8]) -> Result<(), TransportError> {
        if pem.is_empty() || pem.len() > 65_536 || self.roots >= 16 {
            return Err(TransportError::new(TransportErrorKind::LimitExceeded));
        }
        #[cfg(feature = "transport-tls")]
        {
            let root = native_tls::Certificate::from_pem(pem)
                .map_err(|_| TransportError::new(TransportErrorKind::Tls))?;
            self.connector.add_root_certificate(root);
            self.roots += 1;
            Ok(())
        }
        #[cfg(not(feature = "transport-tls"))]
        Err(TransportError::new(TransportErrorKind::FeatureDisabled))
    }

    /// Replaces the optional client identity from password-protected PKCS#12.
    ///
    /// # Errors
    /// Rejects empty or over-1-MiB identity data, over-4-KiB passwords, invalid
    /// identity material or disabled TLS. Failure preserves the existing identity.
    /// Passwords and original input buffers are not retained by this configuration.
    pub fn set_identity_pkcs12(
        &mut self,
        der: &[u8],
        password: &str,
    ) -> Result<(), TransportError> {
        if der.is_empty() || der.len() > 1_048_576 || password.len() > 4096 {
            return Err(TransportError::new(TransportErrorKind::LimitExceeded));
        }
        #[cfg(feature = "transport-tls")]
        {
            let identity = native_tls::Identity::from_pkcs12(der, password)
                .map_err(|_| TransportError::new(TransportErrorKind::Tls))?;
            self.connector.identity(identity);
            self.identity_present = true;
            Ok(())
        }
        #[cfg(not(feature = "transport-tls"))]
        Err(TransportError::new(TransportErrorKind::FeatureDisabled))
    }
}
