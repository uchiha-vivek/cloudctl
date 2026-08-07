//! Raw ARM JSON shapes for `Microsoft.Compute` resources.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::common::IdentityDto;

#[derive(Debug, Deserialize)]
pub struct VirtualMachineDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    #[serde(default)]
    pub identity: Option<IdentityDto>,
    pub properties: Option<VmProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct VmProperties {
    #[serde(rename = "hardwareProfile")]
    pub hardware_profile: Option<HardwareProfile>,
    #[serde(rename = "storageProfile")]
    pub storage_profile: Option<StorageProfile>,
    #[serde(rename = "networkProfile")]
    pub network_profile: Option<NetworkProfile>,
}

#[derive(Debug, Deserialize)]
pub struct HardwareProfile {
    #[serde(rename = "vmSize")]
    pub vm_size: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StorageProfile {
    #[serde(rename = "osDisk")]
    pub os_disk: Option<OsDiskRef>,
}

#[derive(Debug, Deserialize)]
pub struct OsDiskRef {
    #[serde(rename = "osType")]
    pub os_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NetworkProfile {
    #[serde(rename = "networkInterfaces", default)]
    pub network_interfaces: Vec<NicReference>,
}

#[derive(Debug, Deserialize)]
pub struct NicReference {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct VmExtensionDto {
    pub name: String,
    pub properties: Option<VmExtensionProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct VmExtensionProperties {
    #[serde(rename = "type")]
    pub extension_type: Option<String>,
    pub publisher: Option<String>,
    #[serde(rename = "typeHandlerVersion")]
    pub type_handler_version: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ManagedDiskDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    pub sku: Option<DiskSku>,
    #[serde(rename = "managedBy")]
    pub managed_by: Option<String>,
    pub properties: Option<DiskProperties>,
}

#[derive(Debug, Deserialize)]
pub struct DiskSku {
    pub name: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct DiskProperties {
    #[serde(rename = "diskSizeGB")]
    pub disk_size_gb: Option<u32>,
}
