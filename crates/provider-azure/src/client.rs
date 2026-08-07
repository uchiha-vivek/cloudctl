//! A minimal Azure Resource Manager (ARM) HTTP client: authentication,
//! pagination, and retry/backoff on 429/5xx.
//!
//! Deliberately talks to ARM over plain REST (rather than the generated
//! `azure_mgmt_*` SDKs) so requests can be pointed at a `wiremock` server
//! in tests and so retry/pagination behavior is fully under our control.

use std::sync::Arc;
use std::time::Duration;

use cloudctl_core::CredentialProvider;
use cloudctl_errors::{CloudctlError, CloudctlResult};
use serde::de::DeserializeOwned;
use serde::Deserialize;

use cloudctl_auth::ARM_DEFAULT_SCOPE;

/// Maximum number of retry attempts for a rate-limited or transiently
/// failing ARM request.
const MAX_RETRIES: u32 = 5;

/// ARM list endpoints wrap their payload in `{ "value": [...], "nextLink": ... }`.
#[derive(Debug, Deserialize)]
struct ArmListResponse<T> {
    value: Vec<T>,
    #[serde(rename = "nextLink")]
    next_link: Option<String>,
}

/// Talks to Azure Resource Manager on behalf of [`crate::AzureProvider`].
pub struct ArmClient {
    http: reqwest::Client,
    credential: Arc<dyn CredentialProvider>,
    /// Overridable in tests to point at a `wiremock` server instead of
    /// `https://management.azure.com`.
    base_url: String,
}

impl ArmClient {
    /// Construct a client against the real Azure Resource Manager endpoint.
    pub fn new(credential: Arc<dyn CredentialProvider>) -> Self {
        Self::with_base_url(credential, "https://management.azure.com".to_string())
    }

    /// Construct a client against a custom ARM endpoint (used by tests to
    /// target a `wiremock` mock server).
    pub fn with_base_url(credential: Arc<dyn CredentialProvider>, base_url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            credential,
            base_url,
        }
    }

    /// Base URL requests are issued against, e.g. `https://management.azure.com`.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Fetch every page of an ARM list endpoint (`GET .../{resourceType}?api-version=...`).
    pub async fn list_paginated<T: DeserializeOwned>(&self, path: &str) -> CloudctlResult<Vec<T>> {
        let mut url = format!("{}{}", self.base_url, path);
        let mut items = Vec::new();

        loop {
            let page: ArmListResponse<T> = self.get_json(&url).await?;
            items.extend(page.value);

            match page.next_link {
                Some(next) => url = next,
                None => break,
            }
        }

        Ok(items)
    }

    /// Fetch a single ARM resource (`GET .../{resourceType}/{name}?api-version=...`).
    pub async fn get_single<T: DeserializeOwned>(&self, path: &str) -> CloudctlResult<T> {
        let url = format!("{}{}", self.base_url, path);
        self.get_json(&url).await
    }

    async fn get_json<T: DeserializeOwned>(&self, url: &str) -> CloudctlResult<T> {
        let mut attempt = 0;

        loop {
            let token = self.credential.get_token(&[ARM_DEFAULT_SCOPE]).await?;
            let response = self
                .http
                .get(url)
                .bearer_auth(&token.token)
                .send()
                .await
                .map_err(|e| CloudctlError::provider("azure", e.to_string()))?;

            let status = response.status();

            if status.is_success() {
                return response.json::<T>().await.map_err(|e| {
                    CloudctlError::provider("azure", format!("invalid ARM response body: {e}"))
                });
            }

            match status.as_u16() {
                401 | 403 => {
                    return Err(CloudctlError::Unauthorized(format!(
                        "azure request to {url} was rejected ({status})"
                    )))
                }
                404 => {
                    return Err(CloudctlError::NotFound(format!(
                        "azure resource not found: {url}"
                    )))
                }
                429 if attempt < MAX_RETRIES => {
                    let retry_after = response
                        .headers()
                        .get("Retry-After")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(1);
                    tracing::warn!(retry_after, attempt, "azure ARM rate limited, retrying");
                    tokio::time::sleep(Duration::from_secs(retry_after)).await;
                    attempt += 1;
                }
                500..=599 if attempt < MAX_RETRIES => {
                    let backoff = 2u64.pow(attempt);
                    tracing::warn!(backoff, attempt, status = %status, "azure ARM server error, retrying");
                    tokio::time::sleep(Duration::from_secs(backoff)).await;
                    attempt += 1;
                }
                _ => {
                    let body = response.text().await.unwrap_or_default();
                    return Err(CloudctlError::provider(
                        "azure",
                        format!("request to {url} failed with {status}: {body}"),
                    ));
                }
            }
        }
    }
}
