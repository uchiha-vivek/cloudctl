//! Credential acquisition abstraction, so `provider-azure` (and future
//! provider crates) can be tested without a real credential chain.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cloudctl_errors::CloudctlResult;

/// An opaque bearer token plus its expiry, returned by a [`CredentialProvider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessToken {
    pub token: String,
    pub expires_on: DateTime<Utc>,
}

/// Acquires access tokens for a given set of scopes.
///
/// `cloudctl-auth` provides the real Azure credential-chain implementation;
/// tests provide a static/fake implementation instead.
#[async_trait]
pub trait CredentialProvider: Send + Sync {
    /// Fetch a token valid for the given API scopes
    /// (e.g. `["https://management.azure.com/.default"]`).
    async fn get_token(&self, scopes: &[&str]) -> CloudctlResult<AccessToken>;
}
