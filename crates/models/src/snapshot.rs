//! The on-disk snapshot format (`snapshot.yaml`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::resource::Resource;

/// Version of the snapshot file format itself (not the `cloudctl` binary).
/// Bump this when [`Snapshot`]'s shape changes in a backwards-incompatible way.
pub const SNAPSHOT_FORMAT_VERSION: u32 = 2;

/// Metadata describing when and how a snapshot was generated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    /// Snapshot file format version, for forward-compatible migrations.
    pub format_version: u32,
    /// Cloud provider name, e.g. `"azure"`.
    pub provider: String,
    /// Subscription (or account/project) the snapshot was taken from.
    pub subscription_id: String,
    /// Resource group (or equivalent scope) the snapshot was taken from.
    pub resource_group: String,
    /// UTC timestamp the snapshot was generated at.
    pub generated_at: DateTime<Utc>,
    /// `cloudctl` version that produced this snapshot.
    pub tool_version: String,
    /// Resource kinds discovery cannoy fully emureate
    /// For eg `["managed_identity"]`.Empty = complete scan
    #[serde(default)]
    pub incomplete_kinds: Vec<String>,
}

/// A point-in-time capture of every discovered resource in a scope.
///
/// Resources are always stored in a deterministic order (see
/// [`Resource::sort_key`]) so that two snapshots of an unchanged
/// environment serialize to byte-identical YAML.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub metadata: SnapshotMetadata,
    pub resources: Vec<Resource>,
}

impl Snapshot {
    /// Construct a snapshot, sorting `resources` into deterministic order.
    pub fn new(metadata: SnapshotMetadata, mut resources: Vec<Resource>) -> Self {
        resources.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        Self {
            metadata,
            resources,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::{ResourceMeta, VirtualMachine};

    fn vm(id: &str, name: &str) -> Resource {
        Resource::VirtualMachine(VirtualMachine {
            meta: ResourceMeta {
                id: id.to_string(),
                name: name.to_string(),
                location: "eastus".to_string(),
                tags: Default::default(),
            },
            vm_size: "Standard_D4s_v5".to_string(),
            os_type: "Linux".to_string(),
            network_interface_ids: vec![],
            managed_identity_ids: vec![],
            extensions: None,
        })
    }

    fn metadata() -> SnapshotMetadata {
        SnapshotMetadata {
            format_version: SNAPSHOT_FORMAT_VERSION,
            provider: "azure".to_string(),
            subscription_id: "sub-1".to_string(),
            resource_group: "rg-prod".to_string(),
            generated_at: DateTime::<Utc>::from_timestamp(0, 0).unwrap(),
            tool_version: "0.1.0".to_string(),
            incomplete_kinds: Vec::new(),
        }
    }

    #[test]
    fn new_sorts_resources_deterministically_by_id() {
        let unsorted = vec![vm("vm-b", "b"), vm("vm-a", "a"), vm("vm-c", "c")];
        let snapshot = Snapshot::new(metadata(), unsorted);
        let ids: Vec<&str> = snapshot
            .resources
            .iter()
            .map(|r| r.meta().id.as_str())
            .collect();
        assert_eq!(ids, vec!["vm-a", "vm-b", "vm-c"]);
    }

    #[test]
    fn ordering_is_stable_regardless_of_input_order() {
        let a = Snapshot::new(metadata(), vec![vm("vm-b", "b"), vm("vm-a", "a")]);
        let b = Snapshot::new(metadata(), vec![vm("vm-a", "a"), vm("vm-b", "b")]);
        assert_eq!(
            serde_yaml::to_string(&a).unwrap(),
            serde_yaml::to_string(&b).unwrap()
        );
    }
}
