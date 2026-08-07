//! [`AzureProvider`]: the `cloudctl_core::Provider` implementation for Azure.

use std::sync::Arc;

use async_trait::async_trait;
use cloudctl_auth::AzureCredentialProvider;
use cloudctl_core::{CredentialProvider, DiscoveryScope, Provider};
use cloudctl_errors::CloudctlResult;
use cloudctl_models::Resource;

use crate::client::ArmClient;
use crate::resources;

/// Discovers Azure resources via the Azure Resource Manager REST API.
///
/// This is the only place in the workspace that knows Azure exists in
/// terms of business logic: everything else programs against
/// [`cloudctl_core::Provider`].
pub struct AzureProvider {
    client: ArmClient,
}

impl AzureProvider {
    /// Build a provider authenticated via Azure's default credential chain
    /// (environment variables, managed identity, workload identity, or the
    /// Azure CLI's cached login).
    pub fn from_default_chain() -> CloudctlResult<Self> {
        let credential: Arc<dyn CredentialProvider> =
            Arc::new(AzureCredentialProvider::from_default_chain()?);
        Ok(Self {
            client: ArmClient::new(credential),
        })
    }

    /// Build a provider against a specific credential and ARM base URL —
    /// used by tests to point at a `wiremock` server.
    pub fn with_client(client: ArmClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl Provider for AzureProvider {
    fn name(&self) -> &'static str {
        "azure"
    }

    async fn discover(&self, scope: &DiscoveryScope) -> CloudctlResult<Vec<Resource>> {
        let (vms, disks, nics, public_ips, nsgs, vnets_and_subnets, identities) = tokio::try_join!(
            resources::discover_virtual_machines(&self.client, scope),
            resources::discover_managed_disks(&self.client, scope),
            resources::discover_network_interfaces(&self.client, scope),
            resources::discover_public_ips(&self.client, scope),
            resources::discover_network_security_groups(&self.client, scope),
            resources::discover_virtual_networks_and_subnets(&self.client, scope),
            resources::discover_managed_identities(&self.client, scope),
        )?;

        let mut all = Vec::new();
        all.extend(vms);
        all.extend(disks);
        all.extend(nics);
        all.extend(public_ips);
        all.extend(nsgs);
        all.extend(vnets_and_subnets);
        all.extend(identities);
        Ok(all)
    }
}
