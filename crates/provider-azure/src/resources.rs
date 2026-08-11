//! One fetch-and-map function per ARM resource type.

use cloudctl_core::DiscoveryScope;
use cloudctl_errors::{CloudctlError, CloudctlResult};
use cloudctl_models::Resource;
use futures::future::join_all;

use crate::client::ArmClient;
use crate::dto::compute::{ManagedDiskDto, VirtualMachineDto, VmExtensionDto};
use crate::dto::identity::ManagedIdentityDto;
use crate::dto::network::{
    NetworkInterfaceDto, NetworkSecurityGroupDto, PublicIpDto, VirtualNetworkDto,
};
use crate::mapping;

const COMPUTE_API_VERSION: &str = "2023-09-01";
const DISK_API_VERSION: &str = "2023-04-02";
const NETWORK_API_VERSION: &str = "2023-09-01";
const IDENTITY_API_VERSION: &str = "2023-01-31";

/// Builds the ARM scope path: `/subscriptions/{sub}[/resourceGroups/{rg}]`.
fn scope_path(scope: &DiscoveryScope) -> String {
    match &scope.resource_group {
        Some(rg) => format!(
            "/subscriptions/{}/resourceGroups/{rg}",
            scope.subscription_id
        ),
        None => format!("/subscriptions/{}", scope.subscription_id),
    }
}

/// Discover every virtual machine, including its extensions.
pub async fn discover_virtual_machines(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.Compute/virtualMachines?api-version={COMPUTE_API_VERSION}",
        scope_path(scope)
    );
    let vms: Vec<VirtualMachineDto> = client.list_paginated(&path).await?;

    // `join_all`, not `try_join_all`: one VM's extensions failing must not
    // discard every other VM. This is also a race — a VM can be deleted
    // between the list call above and its extensions fetch below.
    let with_extensions = join_all(vms.into_iter().map(|vm| async {
        let vm_id = vm.id.clone();
        match discover_vm_extensions(client, &vm_id).await {
            Ok(extensions) => Some(mapping::map_virtual_machine(vm, Some(extensions))),
            // 404: the VM was deleted mid-scan. It genuinely no longer
            // exists, so omitting it is the correct answer, not a gap.
            Err(CloudctlError::NotFound(_)) => {
                tracing::debug!(vm = %vm_id, "vm disappeared mid-scan, omitting");
                None
            }
            // Anything else (403, transport): keep the VM, but mark its
            // extensions unknown rather than empty — an empty list would
            // diff as "all extensions removed".
            Err(error) => {
                tracing::warn!(vm = %vm_id, %error, "vm extensions unreadable");
                Some(mapping::map_virtual_machine(vm, None))
            }
        }
    }))
    .await
    .into_iter()
    .flatten()
    .collect();

    Ok(with_extensions)
}

async fn discover_vm_extensions(
    client: &ArmClient,
    vm_id: &str,
) -> CloudctlResult<Vec<VmExtensionDto>> {
    let path = format!("{vm_id}/extensions?api-version={COMPUTE_API_VERSION}");
    client.list_paginated(&path).await
}

/// Discover every managed disk.
pub async fn discover_managed_disks(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.Compute/disks?api-version={DISK_API_VERSION}",
        scope_path(scope)
    );
    let disks: Vec<ManagedDiskDto> = client.list_paginated(&path).await?;
    Ok(disks.into_iter().map(mapping::map_managed_disk).collect())
}

/// Discover every network interface.
pub async fn discover_network_interfaces(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.Network/networkInterfaces?api-version={NETWORK_API_VERSION}",
        scope_path(scope)
    );
    let nics: Vec<NetworkInterfaceDto> = client.list_paginated(&path).await?;
    Ok(nics
        .into_iter()
        .map(mapping::map_network_interface)
        .collect())
}

/// Discover every public IP address.
pub async fn discover_public_ips(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.Network/publicIPAddresses?api-version={NETWORK_API_VERSION}",
        scope_path(scope)
    );
    let ips: Vec<PublicIpDto> = client.list_paginated(&path).await?;
    Ok(ips.into_iter().map(mapping::map_public_ip).collect())
}

/// Discover every network security group.
pub async fn discover_network_security_groups(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.Network/networkSecurityGroups?api-version={NETWORK_API_VERSION}",
        scope_path(scope)
    );
    let nsgs: Vec<NetworkSecurityGroupDto> = client.list_paginated(&path).await?;
    Ok(nsgs
        .into_iter()
        .map(mapping::map_network_security_group)
        .collect())
}

/// Discover every virtual network *and* the subnets nested inside it.
pub async fn discover_virtual_networks_and_subnets(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.Network/virtualNetworks?api-version={NETWORK_API_VERSION}",
        scope_path(scope)
    );
    let vnets: Vec<VirtualNetworkDto> = client.list_paginated(&path).await?;

    let mut resources = Vec::new();
    for vnet in vnets {
        let (vnet_resource, subnets) = mapping::map_virtual_network(vnet);
        resources.push(vnet_resource);
        resources.extend(subnets);
    }
    Ok(resources)
}

/// Discover every user-assigned managed identity.
pub async fn discover_managed_identities(
    client: &ArmClient,
    scope: &DiscoveryScope,
) -> CloudctlResult<Vec<Resource>> {
    let path = format!(
        "{}/providers/Microsoft.ManagedIdentity/userAssignedIdentities?api-version={IDENTITY_API_VERSION}",
        scope_path(scope)
    );
    let identities: Vec<ManagedIdentityDto> = client.list_paginated(&path).await?;
    Ok(identities
        .into_iter()
        .map(mapping::map_managed_identity)
        .collect())
}
