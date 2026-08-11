//! Provider-agnostic resource models.
//!
//! These structs describe *what* a resource is, never *how* it was
//! discovered. Provider crates (e.g. `cloudctl-provider-azure`) are
//! responsible for mapping their SDK/API responses into these types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Resource tags. A `BTreeMap` keeps key ordering deterministic so
/// serialized snapshots never depend on hash-map iteration order.
pub type Tags = BTreeMap<String, String>;

/// Canonical form of a provider resourceId,for use as map key or whenever two Id's are compared for the identity
///
/// Azure ARM resources are case-insensitvie , and ARM is not consistent
/// about the casing it returns - the same resource may come back as
/// `/resourcegroups/` from one endpoint  and `/resourceGroups/` from another
/// the raw id is still vebratim in [`ResourceMeta::id`] for display, so nothing user-visible changes
///
/// ASCII only lowercasing: ARM ID's are ASCII, and this avoids
/// locale-dependent Unicode casing suprises
pub fn canonical_id(id: &str) -> String {
    id.trim_end_matches('/').to_ascii_lowercase()
}

/// Fields shared by every resource type, regardless of provider or kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceMeta {
    /// Fully qualified provider resource ID (e.g. an Azure ARM resource ID).
    pub id: String,
    /// Short display name of the resource.
    pub name: String,
    /// Provider region/location the resource lives in.
    pub location: String,
    /// User-assigned tags.
    #[serde(default)]
    pub tags: Tags,
}

/// A VM extension attached to a [`VirtualMachine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VmExtension {
    pub name: String,
    pub extension_type: String,
    pub publisher: String,
    pub type_handler_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualMachine {
    pub meta: ResourceMeta,
    pub vm_size: String,
    pub os_type: String,
    #[serde(default)]
    pub network_interface_ids: Vec<String>,
    #[serde(default)]
    pub managed_identity_ids: Vec<String>,
    /// `None` = extensions were not readable this run (403/ Forbidden error)
    #[serde(default)]
    pub extensions: Option<Vec<VmExtension>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedDisk {
    pub meta: ResourceMeta,
    pub disk_size_gb: u32,
    pub sku: String,
    #[serde(default)]
    pub attached_to_vm_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub meta: ResourceMeta,
    #[serde(default)]
    pub subnet_id: Option<String>,
    #[serde(default)]
    pub public_ip_id: Option<String>,
    #[serde(default)]
    pub nsg_id: Option<String>,
    #[serde(default)]
    pub private_ip: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicIp {
    pub meta: ResourceMeta,
    pub allocation_method: String,
    #[serde(default)]
    pub ip_address: Option<String>,
}

/// A single inbound/outbound rule inside a [`NetworkSecurityGroup`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityRule {
    pub name: String,
    pub direction: String,
    pub access: String,
    pub protocol: String,
    pub source: String,
    pub destination: String,
    pub destination_port_range: String,
    pub priority: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkSecurityGroup {
    pub meta: ResourceMeta,
    #[serde(default)]
    pub rules: Vec<SecurityRule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subnet {
    pub meta: ResourceMeta,
    pub address_prefix: String,
    #[serde(default)]
    pub nsg_id: Option<String>,
    pub vnet_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualNetwork {
    pub meta: ResourceMeta,
    #[serde(default)]
    pub address_space: Vec<String>,
    #[serde(default)]
    pub subnet_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedIdentity {
    pub meta: ResourceMeta,
    #[serde(default)]
    pub principal_id: Option<String>,
    pub identity_type: String,
}

/// The discovery-time union of every resource kind cloudctl understands.
///
/// Adding a new kind means adding a variant here and a matching arm in the
/// helper methods below (and, separately, teaching a provider how to
/// produce it) — no other crate needs to change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Resource {
    VirtualMachine(VirtualMachine),
    ManagedDisk(ManagedDisk),
    NetworkInterface(NetworkInterface),
    PublicIp(PublicIp),
    NetworkSecurityGroup(NetworkSecurityGroup),
    VirtualNetwork(VirtualNetwork),
    Subnet(Subnet),
    ManagedIdentity(ManagedIdentity),
}

impl Resource {
    /// Common metadata for whichever variant this resource is.
    pub fn meta(&self) -> &ResourceMeta {
        match self {
            Resource::VirtualMachine(r) => &r.meta,
            Resource::ManagedDisk(r) => &r.meta,
            Resource::NetworkInterface(r) => &r.meta,
            Resource::PublicIp(r) => &r.meta,
            Resource::NetworkSecurityGroup(r) => &r.meta,
            Resource::VirtualNetwork(r) => &r.meta,
            Resource::Subnet(r) => &r.meta,
            Resource::ManagedIdentity(r) => &r.meta,
        }
    }

    /// Stable, lowercase kind name used for sorting, filtering, and display.
    pub fn kind(&self) -> &'static str {
        match self {
            Resource::VirtualMachine(_) => "virtual_machine",
            Resource::ManagedDisk(_) => "managed_disk",
            Resource::NetworkInterface(_) => "network_interface",
            Resource::PublicIp(_) => "public_ip",
            Resource::NetworkSecurityGroup(_) => "network_security_group",
            Resource::VirtualNetwork(_) => "virtual_network",
            Resource::Subnet(_) => "subnet",
            Resource::ManagedIdentity(_) => "managed_identity",
        }
    }

    /// Key used to produce a stable, deterministic ordering of resources
    /// within a snapshot: sort by kind first, then by resource ID.
    pub fn sort_key(&self) -> (&'static str, String) {
        (self.kind(), canonical_id(&self.meta().id))
    }
}
