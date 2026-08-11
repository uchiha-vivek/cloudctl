//! The [`Provider`] trait: the single seam between the cloud-agnostic core
//! and any concrete cloud implementation (Azure today; AWS, GCP,
//! Kubernetes, DigitalOcean, Hetzner in the future).

use async_trait::async_trait;
use cloudctl_errors::CloudctlResult;
use cloudctl_models::Resource;

use crate::scope::DiscoveryScope;

/// The outcome of a discovery run: everything that was found, plus every
/// namespace that could not be enumerated.
///
/// Cloud permissions are granted per-namespace, so a credential that can
/// read VMs and networks but not managed identities is normal rather than
/// exceptional. Discovery therefore returns *partial* results with the gaps
/// named, instead of failing the whole run — but the gaps are carried in
/// the type so no caller can mistake "could not read" for "does not exist".
#[derive(Debug, Default, Clone)]
pub struct Discovery {
    /// Every resource successfully discovered.
    pub resources: Vec<Resource>,
    /// One entry per namespace that failed. Empty on a complete run.
    pub failures: Vec<DiscoveryFailure>,
}

/// A single namespace that could not be enumerated during discovery.
#[derive(Debug, Clone)]
pub struct DiscoveryFailure {
    /// Provider-native target, e.g. `"Microsoft.ManagedIdentity/userAssignedIdentities"`.
    pub target: String,
    /// The resource kinds now known to be incomplete. One namespace can
    /// back more than one kind (an Azure VNet listing yields both
    /// `virtual_network` and `subnet`).
    pub incomplete_kinds: Vec<&'static str>,
    /// Human-readable cause, e.g. the underlying authorization error.
    pub reason: String,
}

impl Discovery {
    /// A complete run with no gaps.
    pub fn complete(resources: Vec<Resource>) -> Self {
        Self {
            resources,
            failures: Vec::new(),
        }
    }

    /// `true` when at least one namespace failed to enumerate.
    pub fn is_partial(&self) -> bool {
        !self.failures.is_empty()
    }

    /// Every incomplete kind across all failures, deduplicated and sorted.
    ///
    /// This is what gets recorded in snapshot metadata and handed to the
    /// diff engine to suppress unprovable removals.
    pub fn incomplete_kinds(&self) -> Vec<String> {
        let mut kinds: Vec<String> = self
            .failures
            .iter()
            .flat_map(|failure| failure.incomplete_kinds.iter().map(|k| k.to_string()))
            .collect();
        kinds.sort();
        kinds.dedup();
        kinds
    }

    /// Fold one namespace's result in: extend on success, record a
    /// [`DiscoveryFailure`] on error. Never propagates the error, so one
    /// namespace failing cannot abort the others.
    pub fn absorb(
        &mut self,
        result: CloudctlResult<Vec<Resource>>,
        target: &str,
        kinds: &[&'static str],
    ) {
        match result {
            Ok(resources) => self.resources.extend(resources),
            Err(error) => self.failures.push(DiscoveryFailure {
                target: target.to_string(),
                incomplete_kinds: kinds.to_vec(),
                reason: error.to_string(),
            }),
        }
    }
}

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
    /// normalized [`Discovery`].
    ///
    /// Returning `Err` is reserved for failures that make the whole run
    /// meaningless — credentials that cannot be acquired at all, or every
    /// namespace failing. A failure confined to some namespaces must come
    /// back as `Ok` with those namespaces listed in
    /// [`Discovery::failures`], so callers still get the resources that
    /// *were* readable.
    async fn discover(&self, scope: &DiscoveryScope) -> CloudctlResult<Discovery>;
}
