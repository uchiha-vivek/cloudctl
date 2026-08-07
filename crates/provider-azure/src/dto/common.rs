//! Fields shared by several ARM resource DTOs.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The `identity` block attached to identity-enabled resources (VMs, ...).
///
/// Only `userAssignedIdentities` is modeled today — system-assigned
/// identities (`type: SystemAssigned`) have no resource ID to expose as a
/// `Resource::ManagedIdentity`, so `principalId`/`type` aren't mapped yet.
#[derive(Debug, Deserialize, Default)]
pub struct IdentityDto {
    #[serde(rename = "userAssignedIdentities", default)]
    pub user_assigned_identities: BTreeMap<String, serde_json::Value>,
}

/// A `{ "id": "..." }` reference to another ARM resource.
#[derive(Debug, Deserialize)]
pub struct ArmRef {
    pub id: String,
}
