//! Raw ARM JSON shapes for `Microsoft.Network` resources.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::common::ArmRef;

#[derive(Debug, Deserialize)]
pub struct NetworkInterfaceDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    pub properties: Option<NicProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct NicProperties {
    #[serde(rename = "networkSecurityGroup")]
    pub network_security_group: Option<ArmRef>,
    #[serde(rename = "ipConfigurations", default)]
    pub ip_configurations: Vec<IpConfiguration>,
}

#[derive(Debug, Deserialize)]
pub struct IpConfiguration {
    pub properties: Option<IpConfigurationProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct IpConfigurationProperties {
    #[serde(rename = "privateIPAddress")]
    pub private_ip_address: Option<String>,
    pub subnet: Option<ArmRef>,
    #[serde(rename = "publicIPAddress")]
    pub public_ip_address: Option<ArmRef>,
}

#[derive(Debug, Deserialize)]
pub struct PublicIpDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    pub properties: Option<PublicIpProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct PublicIpProperties {
    #[serde(rename = "publicIPAllocationMethod")]
    pub allocation_method: Option<String>,
    #[serde(rename = "ipAddress")]
    pub ip_address: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NetworkSecurityGroupDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    pub properties: Option<NsgProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct NsgProperties {
    #[serde(rename = "securityRules", default)]
    pub security_rules: Vec<SecurityRuleDto>,
}

#[derive(Debug, Deserialize)]
pub struct SecurityRuleDto {
    pub name: String,
    pub properties: Option<SecurityRuleProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SecurityRuleProperties {
    pub direction: Option<String>,
    pub access: Option<String>,
    pub protocol: Option<String>,
    #[serde(rename = "sourceAddressPrefix")]
    pub source_address_prefix: Option<String>,
    #[serde(rename = "destinationAddressPrefix")]
    pub destination_address_prefix: Option<String>,
    #[serde(rename = "destinationPortRange")]
    pub destination_port_range: Option<String>,
    pub priority: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct VirtualNetworkDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    pub properties: Option<VnetProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct VnetProperties {
    #[serde(rename = "addressSpace")]
    pub address_space: Option<AddressSpace>,
    #[serde(default)]
    pub subnets: Vec<SubnetDto>,
}

#[derive(Debug, Deserialize, Default)]
pub struct AddressSpace {
    #[serde(rename = "addressPrefixes", default)]
    pub address_prefixes: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SubnetDto {
    pub id: String,
    pub name: String,
    pub properties: Option<SubnetProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SubnetProperties {
    #[serde(rename = "addressPrefix")]
    pub address_prefix: Option<String>,
    #[serde(rename = "networkSecurityGroup")]
    pub network_security_group: Option<ArmRef>,
}
