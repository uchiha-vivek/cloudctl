//! Raw ARM JSON shape for `Microsoft.ManagedIdentity/userAssignedIdentities`.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ManagedIdentityDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub tags: BTreeMap<String, String>,
    pub properties: Option<ManagedIdentityProperties>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ManagedIdentityProperties {
    #[serde(rename = "principalId")]
    pub principal_id: Option<String>,
}
