//! Azure authentication for `cloudctl`.
//!
//! Wraps the Azure SDK's `DefaultAzureCredential` chain (environment
//! variables, managed identity, Azure CLI, workload identity, ...) behind
//! [`cloudctl_core::CredentialProvider`], so `provider-azure` never talks
//! to `azure_identity` directly and can be tested against a fake
//! implementation instead.

use std::sync::Arc;

use async_trait::async_trait;
use azure_core::auth::TokenCredential;
use chrono::{DateTime, Utc};
use cloudctl_core::{AccessToken, CredentialProvider};
use cloudctl_errors::{CloudctlError, CloudctlResult};

/// [`CredentialProvider`] backed by Azure's default credential chain.
///
/// The chain tries, in order: environment variables, workload identity,
/// managed identity, and the Azure CLI's cached login — whichever succeeds
/// first is used for every subsequent token request.
pub struct AzureCredentialProvider {
    inner: Arc<dyn TokenCredential>,
}

impl AzureCredentialProvider {
    /// Build a provider using Azure's default credential chain.
    pub fn from_default_chain() -> CloudctlResult<Self> {
        let inner = azure_identity::create_default_credential()
            .map_err(|e| CloudctlError::Authentication(e.to_string()))?;
        Ok(Self { inner })
    }
}

#[async_trait]
impl CredentialProvider for AzureCredentialProvider {
    async fn get_token(&self, scopes: &[&str]) -> CloudctlResult<AccessToken> {
        let token = self
            .inner
            .get_token(scopes)
            .await
            .map_err(|e| CloudctlError::Authentication(e.to_string()))?;

        let expires_on = DateTime::<Utc>::from_timestamp(token.expires_on.unix_timestamp(), 0)
            .unwrap_or_else(Utc::now);

        Ok(AccessToken {
            token: token.token.secret().to_string(),
            expires_on,
        })
    }
}

/// The ARM management-plane token scope used for every Azure Resource
/// Manager call.
pub const ARM_DEFAULT_SCOPE: &str = "https://management.azure.com/.default";
