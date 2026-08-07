//! The [`Provider`] trait: the single seam between the cloud-agnostic core
//! and any concrete cloud implementation (Azure today; AWS, GCP,
//! Kubernetes, DigitalOcean, Hetzner in the future).

use async_trait::async_trait;
use cloudctl_errors::CloudctlResult;
use cloudctl_models::Resource;

use crate::scope::DiscoveryScope;

/// Implemented once per cloud provider. `cloudctl-provider-azure` is the
/// only implementation today, but nothing in `cli`, `snapshot`,
/// `inventory`, `diff`, or `graph` refers to Azure directly — they all
/// depend on this trait instead.
#[async_trait]
pub trait Provider: Send + Sync {
    /// Stable, lowercase provider identifier, e.g. `"azure"`.
    fn name(&self) -> &'static str;

    /// Discover every supported resource within `scope`.
    ///
    /// Implementations are responsible for pagination, retries, and rate
    /// limiting against their backing API; callers only see the final,
    /// normalized resource list (or a [`CloudctlError`](cloudctl_errors::CloudctlError)).
    async fn discover(&self, scope: &DiscoveryScope) -> CloudctlResult<Vec<Resource>>;
}
