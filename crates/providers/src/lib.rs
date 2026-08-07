//! Provider registry.
//!
//! The one place in the workspace that knows every concrete provider
//! implementation exists. Adding a new cloud (AWS, GCP, Kubernetes, ...)
//! means adding one match arm here and a new `cloudctl-provider-*` crate —
//! `cli`, `snapshot`, `inventory`, `diff`, and `graph` never change.

use std::sync::Arc;

use cloudctl_core::Provider;
use cloudctl_errors::{CloudctlError, CloudctlResult};

/// Every provider name `cloudctl` currently understands.
pub const SUPPORTED_PROVIDERS: &[&str] = &["azure"];

/// Construct a [`Provider`] implementation by name.
pub fn create_provider(name: &str) -> CloudctlResult<Arc<dyn Provider>> {
    match name {
        "azure" => Ok(Arc::new(
            cloudctl_provider_azure::AzureProvider::from_default_chain()?,
        )),
        other => Err(CloudctlError::InvalidInput(format!(
            "unknown provider '{other}'; supported providers: {}",
            SUPPORTED_PROVIDERS.join(", ")
        ))),
    }
}
