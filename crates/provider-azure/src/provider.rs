//! [`AzureProvider`]: the `cloudctl_core::Provider` implementation for Azure.

use std::sync::Arc;

use async_trait::async_trait;
use cloudctl_auth::AzureCredentialProvider;
use cloudctl_core::{CredentialProvider, Discovery, DiscoveryScope, Provider};
use cloudctl_errors::{CloudctlError, CloudctlResult};

use crate::client::ArmClient;
use crate::resources;

/// How many ARM namespaces [`AzureProvider::discover`] fans out to. Used to
/// recognize the "everything failed" case.
const DISCOVERED_NAMESPACES: usize = 7;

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

    async fn discover(&self, scope: &DiscoveryScope) -> CloudctlResult<Discovery> {
        // `join!`, not `try_join!`: `try_join!` returns on the first error and
        // drops (cancels) the remaining futures, so a single 403 on one
        // namespace threw away the six that succeeded. Azure RBAC is granted
        // per-namespace, so that is a routine condition, not a fatal one.
        let (vms, disks, nics, public_ips, nsgs, vnets_and_subnets, identities) = tokio::join!(
            resources::discover_virtual_machines(&self.client, scope),
            resources::discover_managed_disks(&self.client, scope),
            resources::discover_network_interfaces(&self.client, scope),
            resources::discover_public_ips(&self.client, scope),
            resources::discover_network_security_groups(&self.client, scope),
            resources::discover_virtual_networks_and_subnets(&self.client, scope),
            resources::discover_managed_identities(&self.client, scope),
        );

        // Failing to acquire a token is systemic rather than per-namespace:
        // every call failed for the same reason, so report it once instead of
        // as seven identical partial-discovery warnings.
        for result in [
            &vms,
            &disks,
            &nics,
            &public_ips,
            &nsgs,
            &vnets_and_subnets,
            &identities,
        ] {
            if let Err(CloudctlError::Authentication(message)) = result {
                return Err(CloudctlError::Authentication(message.clone()));
            }
        }

        let mut discovery = Discovery::default();
        discovery.absorb(
            vms,
            "Microsoft.Compute/virtualMachines",
            &["virtual_machine"],
        );
        discovery.absorb(disks, "Microsoft.Compute/disks", &["managed_disk"]);
        discovery.absorb(
            nics,
            "Microsoft.Network/networkInterfaces",
            &["network_interface"],
        );
        discovery.absorb(
            public_ips,
            "Microsoft.Network/publicIPAddresses",
            &["public_ip"],
        );
        discovery.absorb(
            nsgs,
            "Microsoft.Network/networkSecurityGroups",
            &["network_security_group"],
        );
        // One listing backs two kinds: subnets are nested inside the VNet
        // payload, so losing it leaves both incomplete.
        discovery.absorb(
            vnets_and_subnets,
            "Microsoft.Network/virtualNetworks",
            &["virtual_network", "subnet"],
        );
        discovery.absorb(
            identities,
            "Microsoft.ManagedIdentity/userAssignedIdentities",
            &["managed_identity"],
        );

        // Every namespace failing is a systemic problem (wrong subscription,
        // network down, credential with no rights at all) — an empty result
        // plus seven warnings would read as "nothing deployed".
        if discovery.resources.is_empty() && discovery.failures.len() == DISCOVERED_NAMESPACES {
            return Err(CloudctlError::provider(
                "azure",
                format!(
                    "no resource type could be discovered: {}",
                    discovery
                        .failures
                        .iter()
                        .map(|f| format!("{}: {}", f.target, f.reason))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            ));
        }

        for failure in &discovery.failures {
            tracing::warn!(
                target = %failure.target,
                reason = %failure.reason,
                "namespace could not be enumerated; results are partial"
            );
        }

        Ok(discovery)
    }
}
