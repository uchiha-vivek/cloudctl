//! Shared resource/snapshot fixtures for `cloudctl` crate test suites.
//!
//! Kept as a real (if `publish = false`) crate rather than duplicated
//! `#[cfg(test)]` helpers, so integration tests and scenario tests can use
//! the exact same fixture data as unit tests do.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use cloudctl_models::{
    ManagedDisk, NetworkInterface, NetworkSecurityGroup, PublicIp, Resource, ResourceMeta,
    SecurityRule, Snapshot, SnapshotMetadata, Subnet, VirtualMachine, VirtualNetwork,
    SNAPSHOT_FORMAT_VERSION,
};

fn meta(id: &str, name: &str) -> ResourceMeta {
    ResourceMeta {
        id: id.to_string(),
        name: name.to_string(),
        location: "eastus".to_string(),
        tags: BTreeMap::new(),
    }
}

/// A small, internally-consistent "simple VM" environment: one VM, its
/// disk, NIC, public IP, NSG, VNet, and subnet — wired together the same
/// way `cloudctl graph` expects (`VM -> NIC -> Subnet -> VNet`).
pub fn simple_vm_resources() -> Vec<Resource> {
    vec![
        Resource::VirtualMachine(VirtualMachine {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines/web-1",
                "web-1",
            ),
            vm_size: "Standard_D4s_v5".to_string(),
            os_type: "Linux".to_string(),
            network_interface_ids: vec![
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/networkInterfaces/web-1-nic".to_string(),
            ],
            managed_identity_ids: vec![],
            extensions: Some(vec![]),
        }),
        Resource::ManagedDisk(ManagedDisk {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/disks/web-1-osdisk",
                "web-1-osdisk",
            ),
            disk_size_gb: 128,
            sku: "Premium_LRS".to_string(),
            attached_to_vm_id: Some(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Compute/virtualMachines/web-1".to_string(),
            ),
        }),
        Resource::NetworkInterface(NetworkInterface {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/networkInterfaces/web-1-nic",
                "web-1-nic",
            ),
            subnet_id: Some(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/virtualNetworks/vnet-prod/subnets/default".to_string(),
            ),
            public_ip_id: Some(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/publicIPAddresses/web-1-ip".to_string(),
            ),
            nsg_id: Some(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/networkSecurityGroups/web-1-nsg".to_string(),
            ),
            private_ip: Some("10.0.0.4".to_string()),
        }),
        Resource::PublicIp(PublicIp {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/publicIPAddresses/web-1-ip",
                "web-1-ip",
            ),
            allocation_method: "Static".to_string(),
            ip_address: Some("20.1.2.3".to_string()),
        }),
        Resource::NetworkSecurityGroup(NetworkSecurityGroup {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/networkSecurityGroups/web-1-nsg",
                "web-1-nsg",
            ),
            rules: vec![SecurityRule {
                name: "AllowHttps".to_string(),
                direction: "Inbound".to_string(),
                access: "Allow".to_string(),
                protocol: "Tcp".to_string(),
                source: "Internet".to_string(),
                destination: "*".to_string(),
                destination_port_range: "443".to_string(),
                priority: 100,
            }],
        }),
        Resource::VirtualNetwork(VirtualNetwork {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/virtualNetworks/vnet-prod",
                "vnet-prod",
            ),
            address_space: vec!["10.0.0.0/16".to_string()],
            subnet_ids: vec![
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/virtualNetworks/vnet-prod/subnets/default".to_string(),
            ],
        }),
        Resource::Subnet(Subnet {
            meta: meta(
                "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/virtualNetworks/vnet-prod/subnets/default",
                "default",
            ),
            address_prefix: "10.0.0.0/24".to_string(),
            nsg_id: None,
            vnet_id: "/subscriptions/sub-1/resourceGroups/rg-prod/providers/Microsoft.Network/virtualNetworks/vnet-prod".to_string(),
        }),
    ]
}

/// A [`Snapshot`] wrapping [`simple_vm_resources`], with fixed metadata so
/// serialized fixtures are byte-stable across test runs.
pub fn simple_vm_snapshot() -> Snapshot {
    Snapshot::new(
        SnapshotMetadata {
            format_version: SNAPSHOT_FORMAT_VERSION,
            provider: "azure".to_string(),
            subscription_id: "sub-1".to_string(),
            resource_group: "rg-prod".to_string(),
            generated_at: fixed_timestamp(),
            tool_version: "0.1.0".to_string(),
            incomplete_kinds: Vec::new(),
        },
        simple_vm_resources(),
    )
}

/// A fixed UTC timestamp (2024-01-01T00:00:00Z) for deterministic fixtures.
pub fn fixed_timestamp() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2024-01-01T00:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_vm_snapshot_serializes_deterministically() {
        let a = serde_yaml::to_string(&simple_vm_snapshot()).unwrap();
        let b = serde_yaml::to_string(&simple_vm_snapshot()).unwrap();
        assert_eq!(a, b);
    }
}
