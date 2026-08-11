//! Converts raw ARM DTOs ([`crate::dto`]) into provider-agnostic
//! [`cloudctl_models`] resources.

use cloudctl_models::{
    ManagedDisk, ManagedIdentity, NetworkInterface, NetworkSecurityGroup, PublicIp, Resource,
    ResourceMeta, SecurityRule, Subnet, VirtualMachine, VirtualNetwork, VmExtension,
};

use crate::dto::compute::{ManagedDiskDto, VirtualMachineDto, VmExtensionDto};
use crate::dto::identity::ManagedIdentityDto;
use crate::dto::network::{
    NetworkInterfaceDto, NetworkSecurityGroupDto, PublicIpDto, VirtualNetworkDto,
};

fn meta(
    id: String,
    name: String,
    location: String,
    tags: std::collections::BTreeMap<String, String>,
) -> ResourceMeta {
    ResourceMeta {
        id,
        name,
        location,
        tags,
    }
}

/// Map a VM DTO plus its already-fetched extensions into a [`Resource::VirtualMachine`].
///
/// `extensions` is `None` when the extensions endpoint could not be read for
/// this VM; that unknown-ness is preserved rather than flattened to an empty
/// list, so the diff engine can skip the field instead of reporting removals.
pub fn map_virtual_machine(
    dto: VirtualMachineDto,
    extensions: Option<Vec<VmExtensionDto>>,
) -> Resource {
    let properties = dto.properties.unwrap_or_default();
    let vm_size = properties
        .hardware_profile
        .and_then(|h| h.vm_size)
        .unwrap_or_else(|| "unknown".to_string());
    let os_type = properties
        .storage_profile
        .and_then(|s| s.os_disk)
        .and_then(|d| d.os_type)
        .unwrap_or_else(|| "unknown".to_string());
    let network_interface_ids = properties
        .network_profile
        .map(|n| n.network_interfaces.into_iter().map(|nic| nic.id).collect())
        .unwrap_or_default();

    let managed_identity_ids = dto
        .identity
        .map(|identity| identity.user_assigned_identities.into_keys().collect())
        .unwrap_or_default();

    let extensions = extensions.map(|dtos| {
        dtos.into_iter()
            .map(|e| {
                let props = e.properties.unwrap_or_default();
                VmExtension {
                    name: e.name,
                    extension_type: props.extension_type.unwrap_or_default(),
                    publisher: props.publisher.unwrap_or_default(),
                    type_handler_version: props.type_handler_version.unwrap_or_default(),
                }
            })
            .collect()
    });

    Resource::VirtualMachine(VirtualMachine {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        vm_size,
        os_type,
        network_interface_ids,
        managed_identity_ids,
        extensions,
    })
}

pub fn map_managed_disk(dto: ManagedDiskDto) -> Resource {
    let disk_size_gb = dto
        .properties
        .and_then(|p| p.disk_size_gb)
        .unwrap_or_default();
    let sku = dto
        .sku
        .and_then(|s| s.name)
        .unwrap_or_else(|| "unknown".to_string());

    Resource::ManagedDisk(ManagedDisk {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        disk_size_gb,
        sku,
        attached_to_vm_id: dto.managed_by,
    })
}

pub fn map_network_interface(dto: NetworkInterfaceDto) -> Resource {
    let properties = dto.properties.unwrap_or_default();
    let nsg_id = properties.network_security_group.map(|r| r.id);
    let first_ip_config = properties
        .ip_configurations
        .into_iter()
        .next()
        .and_then(|c| c.properties);

    let (subnet_id, public_ip_id, private_ip) = match first_ip_config {
        Some(props) => (
            props.subnet.map(|r| r.id),
            props.public_ip_address.map(|r| r.id),
            props.private_ip_address,
        ),
        None => (None, None, None),
    };

    Resource::NetworkInterface(NetworkInterface {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        subnet_id,
        public_ip_id,
        nsg_id,
        private_ip,
    })
}

pub fn map_public_ip(dto: PublicIpDto) -> Resource {
    let properties = dto.properties.unwrap_or_default();
    Resource::PublicIp(PublicIp {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        allocation_method: properties
            .allocation_method
            .unwrap_or_else(|| "Dynamic".to_string()),
        ip_address: properties.ip_address,
    })
}

pub fn map_network_security_group(dto: NetworkSecurityGroupDto) -> Resource {
    let properties = dto.properties.unwrap_or_default();
    let rules = properties
        .security_rules
        .into_iter()
        .map(|rule| {
            let props = rule.properties.unwrap_or_default();
            SecurityRule {
                name: rule.name,
                direction: props.direction.unwrap_or_default(),
                access: props.access.unwrap_or_default(),
                protocol: props.protocol.unwrap_or_default(),
                source: props.source_address_prefix.unwrap_or_default(),
                destination: props.destination_address_prefix.unwrap_or_default(),
                destination_port_range: props.destination_port_range.unwrap_or_default(),
                priority: props.priority.unwrap_or_default(),
            }
        })
        .collect();

    Resource::NetworkSecurityGroup(NetworkSecurityGroup {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        rules,
    })
}

/// Map a VNet DTO into a `(VirtualNetwork, subnets)` pair — subnets are
/// nested inside the VNet's ARM response, so this also returns the
/// [`Resource::Subnet`]s discovered alongside it.
pub fn map_virtual_network(dto: VirtualNetworkDto) -> (Resource, Vec<Resource>) {
    let properties = dto.properties.unwrap_or_default();
    let address_space = properties
        .address_space
        .map(|a| a.address_prefixes)
        .unwrap_or_default();

    let subnet_ids = properties.subnets.iter().map(|s| s.id.clone()).collect();

    let subnets = properties
        .subnets
        .into_iter()
        .map(|subnet| {
            let props = subnet.properties.unwrap_or_default();
            Resource::Subnet(Subnet {
                meta: meta(
                    subnet.id,
                    subnet.name,
                    dto.location.clone(),
                    Default::default(),
                ),
                address_prefix: props.address_prefix.unwrap_or_default(),
                nsg_id: props.network_security_group.map(|r| r.id),
                vnet_id: dto.id.clone(),
            })
        })
        .collect();

    let vnet = Resource::VirtualNetwork(VirtualNetwork {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        address_space,
        subnet_ids,
    });

    (vnet, subnets)
}

pub fn map_managed_identity(dto: ManagedIdentityDto) -> Resource {
    Resource::ManagedIdentity(ManagedIdentity {
        meta: meta(dto.id, dto.name, dto.location, dto.tags),
        principal_id: dto.properties.and_then(|p| p.principal_id),
        identity_type: "UserAssigned".to_string(),
    })
}
