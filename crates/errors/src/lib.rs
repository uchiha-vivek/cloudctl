//! Centralized error types shared across every `cloudctl` crate.
//!
//! Every crate in the workspace returns [`CloudctlError`] (or converts into
//! it) so the CLI layer has a single place to decide how to present
//! failures to the user.

use thiserror::Error;

/// The single error type returned by all `cloudctl` business logic.
///
/// Provider crates, the snapshot/diff/inventory/graph engines, and the CLI
/// all funnel their failures through this enum via `#[from]` conversions or
/// the `.context(...)`-style helpers on [`CloudctlResult`].
#[derive(Debug, Error)]
pub enum CloudctlError {
    /// A cloud provider call failed (auth, ARM API, throttling, etc).
    #[error("provider error ({provider}): {message}")]
    Provider {
        /// Name of the provider that raised the error, e.g. `"azure"`.
        provider: String,
        /// Human readable description of the failure.
        message: String,
    },

    /// Authentication or credential acquisition failed.
    #[error("authentication error: {0}")]
    Authentication(String),

    /// The requested resource, resource group, or subscription was not found.
    #[error("not found: {0}")]
    NotFound(String),

    /// The caller is not authorized to perform the requested operation.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// The remote service is rate limiting requests.
    #[error("rate limited, retry after {retry_after_secs}s")]
    RateLimited {
        /// Seconds the caller should wait before retrying.
        retry_after_secs: u64,
    },

    /// A snapshot file could not be parsed or written.
    #[error("snapshot error: {0}")]
    Snapshot(String),

    /// Input configuration or CLI arguments were invalid.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// Serialization or deserialization failure.
    #[error("serialization error: {0}")]
    Serialization(#[from] SerializationError),

    /// Filesystem I/O failure.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Catch-all for unexpected internal errors.
    #[error("internal error: {0}")]
    Internal(String),
}

/// Wraps the two serialization formats cloudctl reads/writes so
/// [`CloudctlError`] can carry either without depending on serde crates.
#[derive(Debug, Error)]
pub enum SerializationError {
    /// Failed to encode or decode JSON.
    #[error("json: {0}")]
    Json(String),
    /// Failed to encode or decode YAML.
    #[error("yaml: {0}")]
    Yaml(String),
}

/// Convenience alias used throughout the workspace.
pub type CloudctlResult<T> = Result<T, CloudctlError>;

impl CloudctlError {
    /// Build a [`CloudctlError::Provider`] error.
    pub fn provider(provider: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Provider {
            provider: provider.into(),
            message: message.into(),
        }
    }
}
