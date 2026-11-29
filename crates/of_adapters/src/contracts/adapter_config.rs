//! Provider-neutral adapter configuration and credential references.
//!
//! [`AdapterConfig`] carries the provider choice, endpoint, and optional credential/TLS references
//! used by the built-in factory. Secret values are resolved separately from configuration identity,
//! and provider-specific adapters validate their own required settings after factory selection.

use super::*;

/// Generic adapter factory configuration.
#[derive(Debug, Clone)]
pub struct AdapterConfig {
    /// Provider selection.
    pub provider: ProviderKind,
    /// Optional credentials env-key references.
    pub credentials: Option<CredentialsRef>,
    /// Provider endpoint URI.
    pub endpoint: Option<String>,
    /// Optional client/app name.
    pub app_name: Option<String>,
}

impl Default for AdapterConfig {
    fn default() -> Self {
        Self {
            provider: ProviderKind::Mock,
            credentials: None,
            endpoint: None,
            app_name: None,
        }
    }
}

/// Credential environment-variable references for adapter auth bootstrap.
#[derive(Debug, Clone)]
pub struct CredentialsRef {
    /// Environment variable name for key id/user id.
    pub key_id_env: String,
    /// Environment variable name for secret/password.
    pub secret_env: String,
}

#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
#[derive(Debug, Clone, Default)]
pub(crate) struct TlsFileConfig {
    pub(crate) ca_file: Option<String>,
    pub(crate) client_cert_file: Option<String>,
    pub(crate) client_chain_file: Option<String>,
    pub(crate) client_key_file: Option<String>,
    pub(crate) client_key_password_env: Option<String>,
}

#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
impl TlsFileConfig {
    pub(crate) fn from_env(provider: &str) -> AdapterResult<Self> {
        let ca_file = tls_env(provider, "CA_FILE");
        let client_cert_file = tls_env(provider, "CLIENT_CERT_FILE");
        let client_chain_file = tls_env(provider, "CLIENT_CHAIN_FILE");
        let client_key_file = tls_env(provider, "CLIENT_KEY_FILE");
        let client_key_password_env = tls_env(provider, "CLIENT_KEY_PASSWORD_ENV");

        if client_cert_file.is_some() != client_key_file.is_some() {
            return Err(AdapterError::NotConfigured(
                "TLS client certificate and private key must be configured together",
            ));
        }
        if let Some(password_env) = &client_key_password_env {
            if env::var_os(password_env).is_none() {
                return Err(AdapterError::Other(format!(
                    "TLS private-key password env var is not set: {password_env}"
                )));
            }
        }

        for (name, path) in [
            ("CA file", ca_file.as_deref()),
            ("client certificate file", client_cert_file.as_deref()),
            (
                "client certificate chain file",
                client_chain_file.as_deref(),
            ),
            ("client private key file", client_key_file.as_deref()),
        ] {
            if let Some(path) = path {
                if !Path::new(path).is_file() {
                    return Err(AdapterError::Other(format!(
                        "TLS {name} does not exist or is not a file: {path}"
                    )));
                }
            }
        }

        Ok(Self {
            ca_file,
            client_cert_file,
            client_chain_file,
            client_key_file,
            client_key_password_env,
        })
    }
}

#[cfg(any(feature = "binance", feature = "cqg", feature = "rithmic"))]
fn tls_env(provider: &str, suffix: &str) -> Option<String> {
    let provider_name = provider.to_ascii_uppercase();
    let scoped = format!("ORDERFLOW_{provider_name}_TLS_{suffix}");
    env::var(&scoped)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            env::var(format!("ORDERFLOW_TLS_{suffix}"))
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
}
